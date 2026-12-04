//! Check which parts of a dependency's semantic index are built as clients use it.

use ruff_db::files::system_path_to_file;
use ruff_db::parsed::parsed_module;
use ruff_db::system::{DbWithWritableSystem as _, SystemPathBuf, TestSystem};
use ruff_db::testing::assert_function_query_was_not_run_by_name;
use ruff_python_trivia::textwrap::dedent;
use salsa::Setter as _;
use ty_python_core::semantic_index;
use ty_python_semantic::{Db as _, HasType, SemanticModel};

use crate::db::testing::TestDb;
use crate::watch::ChangeEvent;
use crate::{CheckMode, Db, ProjectDatabase, ProjectMetadata};

#[test]
fn only_independent_dependency_bodies_are_outlined() -> anyhow::Result<()> {
    let db = check_with_unchecked_dependency(
        r#"
        from typing import AsyncIterator, TYPE_CHECKING

        def ordinary(arg: int = 0) -> int:
            """Mentioning yield in a docstring doesn't make this a generator."""
            local = arg
            return local

        if TYPE_CHECKING:
            def type_only():
                local = 1
                return local

        async def coro():
            local = 1
            return local

        def gen():
            local = [1]
            yield from local

        async def async_gen() -> AsyncIterator[int]:
            local = 1
            yield local

        def nested_gen():
            local = [1]
            yield [item for item in local]

        def importer():
            import collections.abc

        def unimplemented():
            raise NotImplementedError

        class User:
            name: str
            def display(this) -> str:
                local = this.name.upper()
                return local if this.name else ""
        "#,
        r"
        from typing import AsyncIterator, assert_type
        from ty_extensions._internal import Unknown
        from dependency import ordinary, type_only, coro, gen, async_gen

        assert_type(ordinary(), int)
        assert_type(type_only(), Unknown)
        assert_type(gen(), Unknown)
        assert_type(async_gen(), AsyncIterator[int])
        async def check_async() -> None:
            assert_type(await coro(), Unknown)
        ",
    )?;
    let file = db.program_file(system_path_to_file(&db, "/project/dependency.py")?);
    let index = semantic_index(&db, file);
    let module = parsed_module(&db, file.python_file(&db)).load(&db);
    let scope = |name: &str| {
        index
            .scope_ids()
            .find(|s| s.name(&db, &module) == name)
            .expect("function in the dependency")
            .file_scope_id(&db)
    };
    let places = |name: &str| index.outline_place_table(scope(name));
    for name in [
        "ordinary",
        "type_only",
        "coro",
        "gen",
        "async_gen",
        "display",
    ] {
        assert!(places(name).symbol_by_name("local").is_none(), "{name}");
    }
    assert!(places("ordinary").symbol_by_name("arg").is_some());
    assert!(!scope("ordinary").is_generator_function(index));
    for name in ["gen", "async_gen", "nested_gen"] {
        assert!(scope(name).is_generator_function(index), "{name}");
    }
    assert!(places("nested_gen").symbol_by_name("local").is_some());
    assert!(
        places("unimplemented")
            .symbol_by_name("NotImplementedError")
            .is_some()
    );
    assert!(
        index
            .imported_modules()
            .iter()
            .any(|name| name.as_str() == "collections.abc")
    );
    // Repeated receiver reads contribute a single member to the outline.
    assert_eq!(
        places("display")
            .members()
            .map(|member| member.as_instance_attribute())
            .collect::<Vec<_>>(),
        [Some("name")]
    );
    Ok(())
}

fn deferred_body_count(db: &mut ProjectDatabase) -> usize {
    db.salsa_memory_dump()
        .memos
        .into_iter()
        .find(|(name, _)| *name == "deferred_function_body")
        .map_or(0, |(_, memo)| memo.count())
}

#[test]
fn dependency_signatures_and_scopes_do_not_require_method_bodies() -> anyhow::Result<()> {
    let mut db = check_with_unchecked_dependency(
        r#"
        class Box:
            def __init__(self, value: int):
                self.value: int = value

            def read(self, fallback: int) -> int:
                """Return a nonzero value."""
                local: "int" = self.value or fallback
                return local
        "#,
        r"
        from typing import assert_type
        from dependency import Box

        box = Box(1)
        assert_type(box.value, int)
        assert_type(box.read(0), int)
        ",
    )?;
    let file = db.program_file(system_path_to_file(&db, "/project/dependency.py")?);
    let index = semantic_index(&db, file);
    let module = parsed_module(&db, file.python_file(&db)).load(&db);
    let method = index
        .scope_ids()
        .find(|s| s.name(&db, &module) == "read")
        .unwrap();
    let scope = method.file_scope_id(&db);
    assert!(
        index
            .outline_place_table(scope)
            .symbol_by_name("local")
            .is_none()
    );

    let function = method.node(&db).expect_function().node(&module);
    index.expect_single_definition(&db, &function.parameters.args[1]);
    let body = &function.body;
    let docstring = body[0].as_expr_stmt().unwrap();
    let assignment = body[1].as_ann_assign_stmt().unwrap();
    let ret = body[2].as_return_stmt().unwrap();
    assert_eq!(index.expression_scope_id(docstring.value.as_ref()), scope);
    assert_eq!(
        index.annotation_parent_scope_id(&module, assignment.annotation.as_ref()),
        Some(scope)
    );
    assert_eq!(
        index.expression_scope_id(ret.value.as_deref().unwrap()),
        scope
    );
    assert_eq!(deferred_body_count(&mut db), 0);
    Ok(())
}

#[test]
fn opening_an_included_file_reuses_its_index() -> anyhow::Result<()> {
    let root = SystemPathBuf::from("/project");
    let mut db = TestDb::new(ProjectMetadata::new("app", root.clone()));
    let project = db.project();
    project.set_check_mode(&mut db).to(CheckMode::OpenFiles);
    let path = root.join("library.py");
    db.write_file(&path, "def f(x: int) -> int:\n    return x + 1\n")?;
    let file = system_path_to_file(&db, &path)?;

    semantic_index(&db, db.program_file(file));
    db.take_salsa_events();
    project.open_file(&mut db, file);
    semantic_index(&db, db.program_file(file));
    project.close_file(&mut db, file);
    semantic_index(&db, db.program_file(file));
    let events = db.take_salsa_events();
    assert_function_query_was_not_run_by_name(&db, "semantic_index", None, &events);
    Ok(())
}

#[test]
fn deferred_dependency_bodies_follow_edits_and_open_files() -> anyhow::Result<()> {
    let system = TestSystem::default();
    let fs = system.memory_file_system().clone();
    let root = SystemPathBuf::from("/project");
    let client = root.join("client.py");
    let dependency = root.join("dependency.py");
    let source = dedent(
        r"
        def answer():
            value = 42
            return value

        def unused(n: int) -> int:
            flag: bool = n
            local = n
            return local
        ",
    );
    let source = source.as_ref();
    fs.write_files_all([
        (
            root.join("ty.toml"),
            "[analysis]\nreturn-type-inference = 'always'\n",
        ),
        (
            client.clone(),
            "from dependency import answer\nx: int = answer()\n",
        ),
        (dependency.clone(), source),
    ])?;
    let mut db = ProjectDatabase::fallible(ProjectMetadata::discover(&root, &system)?, system)?;
    db.project()
        .set_included_paths(&mut db, vec![client.clone()]);
    let client = system_path_to_file(&db, &client)?;
    let file = system_path_to_file(&db, &dependency)?;
    let lookup = |db: &ProjectDatabase, outlined, expected: &str| {
        let program_file = db.program_file(file);
        let index = semantic_index(db, program_file);
        let module = parsed_module(db, program_file.python_file(db)).load(db);
        let scope = index
            .scope_ids()
            .find(|scope| scope.name(db, &module) == "unused")
            .unwrap();
        assert_eq!(
            index
                .outline_place_table(scope.file_scope_id(db))
                .symbol_by_name("local")
                .is_none(),
            outlined
        );
        let body = &scope.node(db).expect_function().node(&module).body;
        let ret = body.last().unwrap().as_return_stmt().unwrap();
        let value = ret.value.as_ref().unwrap();
        let model = SemanticModel::new(db, program_file);
        let inferred = value.inferred_type(&model).unwrap();
        assert_eq!(
            inferred
                .display(db, &model.program_environment())
                .to_string(),
            expected
        );
    };

    assert!(db.check_file(client).is_empty());
    assert_eq!(deferred_body_count(&mut db), 1);
    lookup(&db, true, "int");
    assert_eq!(deferred_body_count(&mut db), 2);

    let changed = source.replace("42", "'abc'").replace("int", "str");
    fs.write_file_all(&dependency, &changed)?;
    db.apply_changes(&[ChangeEvent::file_content_changed(dependency.clone())]);
    let errors = db.check_file(client);
    assert_eq!(errors.len(), 1, "{errors:#?}");
    assert_eq!(errors[0].id().as_str(), "invalid-assignment");
    lookup(&db, true, "str");

    // Opening the dependency enables diagnostics even for a body already inferred
    // by an editor request. Closing it restores the outline.
    db.project().open_file(&mut db, file);
    let errors = db.check_file(file);
    assert_eq!(errors.len(), 1, "{errors:#?}");
    assert_eq!(errors[0].id().as_str(), "invalid-assignment");
    lookup(&db, false, "str");
    db.project().close_file(&mut db, file);
    assert!(db.check_file(file).is_empty());
    lookup(&db, true, "str");

    fs.write_file_all(
        &dependency,
        source.replace("local = n", "local = (lambda: n)()"),
    )?;
    db.apply_changes(&[ChangeEvent::file_content_changed(dependency.clone())]);
    assert!(db.check_file(client).is_empty());
    lookup(&db, false, "int");
    fs.write_file_all(&dependency, source)?;
    db.apply_changes(&[ChangeEvent::file_content_changed(dependency)]);
    lookup(&db, true, "int");

    db.project().set_included_paths(&mut db, vec![root]);
    lookup(&db, false, "int");
    Ok(())
}

fn check_with_unchecked_dependency(
    dependency: &str,
    client: &str,
) -> anyhow::Result<ProjectDatabase> {
    let system = TestSystem::default();
    let root = SystemPathBuf::from("/project");
    let client_path = root.join("client.py");
    system.memory_file_system().write_files_all([
        (
            root.join("ty.toml"),
            "[analysis]\nreturn-type-inference = 'always'\n",
        ),
        (root.join("dependency.py"), dedent(dependency).as_ref()),
        (client_path.clone(), dedent(client).as_ref()),
    ])?;
    let metadata = ProjectMetadata::discover(&root, &system)?;
    let mut db = ProjectDatabase::fallible(metadata, system)?;
    db.project().set_included_paths(&mut db, vec![client_path]);
    let diagnostics = db.check();
    assert!(diagnostics.is_empty(), "{diagnostics:#?}");
    Ok(db)
}

#[test]
fn outlined_constructors_and_free_functions_with_the_same_name() -> anyhow::Result<()> {
    let db = check_with_unchecked_dependency(
        r"
        class Widget:
            def __new__(cls, value: int):
                instance = super().__new__(cls)
                return instance

            def __init__(self, value: int):
                normalized = abs(value)
                print(normalized)

        def __init__():
            answer = 42
            return answer
        ",
        r"
        from typing import Literal, assert_type
        from dependency import Widget, __init__

        assert_type(Widget(1), Widget)
        assert_type(__init__(), Literal[42])
        ",
    )?;
    let file = db.program_file(system_path_to_file(&db, "/project/dependency.py")?);
    let index = semantic_index(&db, file);
    let module = parsed_module(&db, file.python_file(&db)).load(&db);
    let places = |name: &str, method: bool| {
        let scope = index
            .scope_ids()
            .find(|s| s.name(&db, &module) == name && s.is_method_scope(&db) == method)
            .expect("function in the dependency");
        index.outline_place_table(scope.file_scope_id(&db))
    };
    assert!(places("__new__", true).symbol_by_name("instance").is_none());
    assert!(
        places("__init__", true)
            .symbol_by_name("normalized")
            .is_none()
    );
    assert!(places("__init__", false).symbol_by_name("answer").is_none());
    Ok(())
}

#[test]
fn outlined_functions_are_inferred_on_demand() -> anyhow::Result<()> {
    let mut db = check_with_unchecked_dependency(
        r#"
        from typing import Never, TypeVar, final

        T = TypeVar("T")

        def identity(value: T):
            local = value
            return local

        def require(value: int | None):
            if value is None:
                abort()
            local = value
            return local

        def relay(value: str):
            local = identity(value)
            return local

        def loop(flag: bool):
            current = DEFAULT
            while True:
                if flag:
                    return current
                current = "later"

        @final
        class Box:
            value: int | None

            def read(self, *, fallback: str):
                # The full index sees fallback.strip before the outline's first receiver read.
                fallback = fallback.strip()
                local = self.value
                if local is None:
                    return fallback
                return require(local)

        def unused():
            untouched = 0
            return untouched

        DEFAULT = 42

        def abort() -> Never:
            raise RuntimeError
        "#,
        r#"
        from typing import Literal, assert_type
        from dependency import Box, identity, require, relay, loop

        assert_type(identity(1), Literal[1])
        assert_type(require(1), int)
        assert_type(relay("value"), str)
        assert_type(loop(True), Literal[42, "later"])
        assert_type(Box().read(fallback="missing"), int | str)
        assert_type(Box().value, int | None)
        "#,
    )?;
    let dependency = system_path_to_file(&db, "/project/dependency.py")?;
    let unused = {
        let file = db.program_file(dependency);
        let index = semantic_index(&db, file);
        let module = parsed_module(&db, file.python_file(&db)).load(&db);
        let scope = |name: &str| {
            index
                .scope_ids()
                .find(|s| s.name(&db, &module) == name)
                .expect("function in the dependency")
                .file_scope_id(&db)
        };
        for (name, local) in [
            ("identity", "local"),
            ("require", "local"),
            ("relay", "local"),
            ("loop", "current"),
            ("read", "local"),
            ("unused", "untouched"),
        ] {
            let table = index.outline_place_table(scope(name));
            assert!(table.symbol_by_name(local).is_none(), "{name}");
        }
        // The body must refer to the same parameter definition as the signature.
        let identity = scope("identity");
        let function = index.scope(identity).node().expect_function().node(&module);
        let parameter = index.expect_single_definition(&db, &function.parameters.args[0]);
        assert!(
            index
                .use_def_map(&db, identity)
                .definitions_with_usage()
                .any(|(_, definition, _)| definition == parameter)
        );
        scope("unused")
    };
    let after_check = deferred_body_count(&mut db);
    assert!(after_check > 0);
    // Only this explicit lookup should force the otherwise unused function's body.
    let index = semantic_index(&db, db.program_file(dependency));
    let table = index.place_table(&db, unused);
    assert!(table.symbol_by_name("untouched").unwrap().is_bound());
    assert_eq!(deferred_body_count(&mut db), after_check + 1);
    Ok(())
}

#[test]
fn dependency_methods_preserve_enclosing_class_narrowing() -> anyhow::Result<()> {
    check_with_unchecked_dependency(
        r"
        from typing import final

        def get() -> int | None:
            return None

        x = get()

        @final
        class C:
            if x is None:
                x = 1
            else:
                def method(self):
                    return x
        ",
        r"
        from typing import assert_type
        from dependency import C

        assert_type(C().method(), int)
        ",
    )?;
    Ok(())
}

#[test]
fn deferred_body_nodes_span_index_pages() -> anyhow::Result<()> {
    // Put at least one full 64-node AST page between the narrowing alias and its use.
    let dependency = r#"
        from typing import TypeVar

        T = TypeVar("T")

        def take(*, value: T, label: str) -> T:
            return value

        def build(value: int | None, pair: tuple[str, bytes]):
            present = value is not None
            label, data = pair
            words = []
            words.append(label)
            kwargs = {"value": data, "label": label}
            copied = take(**kwargs)
            hints: "dict[str, int]" = {}
            (PADDING)
            if present:
                narrowed = value
            else:
                narrowed = 0
            return words, copied, hints, narrowed

        def unused():
            return "unused"

        END = "end"
    "#
    .replace("PADDING", &"0,".repeat(64));
    check_with_unchecked_dependency(
        &dependency,
        r#"
        from typing import Literal, assert_type
        from dependency import build, END

        assert_type(build(1, ("x", b"y")), tuple[list[str], bytes, dict[str, int], int])
        assert_type(END, Literal["end"])
        "#,
    )?;
    Ok(())
}

#[test]
fn dependency_bodies_are_deferred_with_and_without_return_inference() -> anyhow::Result<()> {
    let system = TestSystem::default();
    let root = SystemPathBuf::from("/project");
    let client = root.join("client.py");
    let dependency = "def f():\n    answer = 42\n    return answer\n";
    system.memory_file_system().write_files_all([
        (
            root.join("ty.toml"),
            dedent(
                r"
                [[overrides]]
                include = ['inferred.py']
                [overrides.analysis]
                return-type-inference = 'always'
                ",
            )
            .as_ref(),
        ),
        (root.join("ordinary.py"), dependency),
        (root.join("inferred.py"), dependency),
        (
            client.clone(),
            dedent(
                r"
                from typing import Literal, assert_type
                from ty_extensions._internal import Unknown
                import inferred
                import ordinary

                assert_type(ordinary.f(), Unknown)
                assert_type(inferred.f(), Literal[42])
                ",
            )
            .as_ref(),
        ),
    ])?;
    let metadata = ProjectMetadata::discover(&root, &system)?;
    let mut db = ProjectDatabase::fallible(metadata, system)?;
    db.project().set_included_paths(&mut db, vec![client]);
    let diagnostics = db.check();
    assert!(diagnostics.is_empty(), "{diagnostics:#?}");

    // Only the call whose return type is inferred needs its body.
    assert_eq!(deferred_body_count(&mut db), 1);
    for name in ["ordinary.py", "inferred.py"] {
        let file = db.program_file(system_path_to_file(&db, root.join(name))?);
        let index = semantic_index(&db, file);
        let module = parsed_module(&db, file.python_file(&db)).load(&db);
        let scope = index
            .scope_ids()
            .find(|s| s.name(&db, &module) == "f")
            .expect("function in the dependency");
        let table = index.outline_place_table(scope.file_scope_id(&db));
        assert!(table.symbol_by_name("answer").is_none(), "{name}");
    }
    Ok(())
}
