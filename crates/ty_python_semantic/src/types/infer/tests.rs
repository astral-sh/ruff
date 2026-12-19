use std::assert_matches;
use std::fmt::Write;

use super::builder::TypeInferenceBuilder;
use crate::db::tests::{TestDb, TestDbBuilder, setup_db};
use crate::lint::{LintSource, RuleSelection};
use crate::place::symbol;
use crate::place::{ConsideredDefinitions, Place, PlaceAndQualifiers};
use crate::types::{KnownClass, KnownInstanceType, TypeAndQualifiers, check_types};
use crate::{FixAllResult, fix_all_diagnostics};
use ruff_db::Db as _;
use ruff_db::cancellation::CancellationTokenSource;
use ruff_db::diagnostic::{Diagnostic, DiagnosticId, Severity};
use ruff_db::files::{File, system_path_to_file};
use ruff_db::source::source_text;
use ruff_db::system::DbWithWritableSystem as _;
use ruff_db::testing::{
    assert_function_query_was_not_run, assert_function_query_was_not_run_by_name,
    assert_function_query_was_run, find_will_execute_event_by_name,
};
use ruff_diagnostics::Applicability;
use ruff_python_ast::PythonVersion;
use salsa::Database as _;
use salsa::plumbing::AsId;
use ty_python_core::definition::Definition;
use ty_python_core::program::Program;
use ty_python_core::scope::FileScopeId;
use ty_python_core::{
    ProgramFile, TestProgramDb as _, global_scope, place_table, semantic_index, use_def_map,
};

use super::*;

fn program_file(db: &TestDb, file: File) -> ProgramFile<'_> {
    ProgramFile::new(db, file, db.program_environment().program(db))
}

fn global_symbol<'db>(db: &'db TestDb, file: File, name: &str) -> PlaceAndQualifiers<'db> {
    crate::place::global_symbol(db, program_file(db, file), name)
}

#[track_caller]
fn get_symbol<'db>(
    db: &'db TestDb,
    file_name: &str,
    scopes: &[&str],
    symbol_name: &str,
) -> Place<'db> {
    let file = system_path_to_file(db, file_name).expect("file to exist");
    let file = program_file(db, file);
    let module = parsed_module(db, file.python_file(db)).load(db);
    let index = semantic_index(db, file);
    let mut file_scope_id = FileScopeId::global();
    let mut scope = file_scope_id.to_scope_id(db, file);
    for expected_scope_name in scopes {
        file_scope_id = index
            .child_scopes(file_scope_id)
            .next()
            .unwrap_or_else(|| panic!("scope of {expected_scope_name}"))
            .0;
        scope = file_scope_id.to_scope_id(db, file);
        assert_eq!(scope.name(db, &module), *expected_scope_name);
    }

    symbol(db, scope, symbol_name, ConsideredDefinitions::EndOfScope).place
}

#[track_caller]
fn assert_diagnostic_messages(diagnostics: &[Diagnostic], expected: &[&str]) {
    let messages: Vec<&str> = diagnostics
        .iter()
        .map(Diagnostic::headline_message)
        .collect();
    assert_eq!(&messages, expected);
}

#[track_caller]
fn assert_file_diagnostics(db: &TestDb, filename: &str, expected: &[&str]) {
    let file = system_path_to_file(db, filename).unwrap();
    let diagnostics = check_types(db, program_file(db, file));

    assert_diagnostic_messages(&diagnostics, expected);
}

#[track_caller]
fn assert_revealed_type(db: &TestDb, filename: &str, expected: &str) {
    let file = system_path_to_file(db, filename).unwrap();
    let diagnostics = check_types(db, program_file(db, file));
    assert_eq!(diagnostics.len(), 1, "{diagnostics:#?}");

    let diagnostic = &diagnostics[0];
    assert_eq!(diagnostic.id(), DiagnosticId::RevealedType);
    let expected = format!("`{expected}`");
    assert_eq!(
        diagnostic
            .primary_annotation()
            .and_then(|annotation| annotation.get_message()),
        Some(expected.as_str())
    );
}

#[test]
fn final_without_value_tracks_imported_qualifier() -> anyhow::Result<()> {
    let mut db = setup_db();
    db.write_file("src/qual.py", "from builtins import int as Q")?;
    db.write_file("src/main.py", "from qual import Q\nx: Q")?;
    assert_file_diagnostics(&db, "src/main.py", &[]);

    db.write_file("src/qual.py", "from typing import Final as Q")?;
    assert_file_diagnostics(
        &db,
        "src/main.py",
        &["`Final` symbol `x` is not assigned a value"],
    );

    db.write_file("src/qual.py", "from builtins import int as Q")?;
    assert_file_diagnostics(&db, "src/main.py", &[]);
    Ok(())
}

#[test]
fn same_file_at_different_python_versions() -> anyhow::Result<()> {
    let mut db = TestDbBuilder::new()
        .with_python_version(PythonVersion::PY311)
        .build()?;
    db.write_dedented(
        "src/main.py",
        r#"
        import sys

        from typing import reveal_type
        from zipfile._path import Path

        if sys.version_info >= (3, 12):
            from py312_dependency import value
        else:
            from py311_dependency import value

        type Alias = int

        reveal_type(value)
        "#,
    )?;
    db.write_dedented("src/py311_dependency.py", "value: str = 'py311'")?;
    db.write_dedented("src/py312_dependency.py", "value: int = 312")?;

    let file = system_path_to_file(&db, "src/main.py").expect("file to exist");
    let py311 = db.program().program_file(&db, file);
    let mut settings = db.program_settings().clone();
    settings.python_version.version = PythonVersion::PY312;
    let py312 = Program::from_settings(&db, &settings).program_file(&db, file);

    let check = |file, expected_type, expect_invalid_syntax, expect_import_not_found| {
        let diagnostics = crate::check_file_unwrap(&db, file);

        assert_eq!(
            diagnostics
                .iter()
                .any(|diagnostic| diagnostic.id() == DiagnosticId::InvalidSyntax),
            expect_invalid_syntax,
            "{diagnostics:#?}"
        );
        assert_eq!(
            diagnostics
                .iter()
                .any(|diagnostic| diagnostic.headline_message().contains("zipfile._path")),
            expect_import_not_found,
            "{diagnostics:#?}"
        );

        let revealed = diagnostics
            .iter()
            .find(|diagnostic| diagnostic.id() == DiagnosticId::RevealedType)
            .and_then(Diagnostic::primary_annotation)
            .and_then(|annotation| annotation.get_message());
        assert_eq!(revealed, Some(expected_type), "{diagnostics:#?}");
        assert_eq!(
            diagnostics.len(),
            1 + usize::from(expect_invalid_syntax) + usize::from(expect_import_not_found),
            "{diagnostics:#?}"
        );
    };

    check(py311, "`str`", true, true);
    check(py312, "`int`", false, false);
    check(py311, "`str`", true, true);

    Ok(())
}

#[test]
fn program_file_changes_with_python_version() -> anyhow::Result<()> {
    let db = TestDbBuilder::new()
        .with_python_version(PythonVersion::PY311)
        .with_file("src/main.py", "type Alias = int")
        .build()?;
    let file = system_path_to_file(&db, "src/main.py").expect("file to exist");
    let program = db.program();
    let (program_file_id, py311) = {
        let program_file = program.program_file(&db, file);
        (program_file.as_id(), program_file.python_file(&db).as_id())
    };

    let mut settings = db.program_settings().clone();
    let equivalent_program = Program::from_settings(&db, &settings);
    assert_eq!(program, equivalent_program);
    assert_eq!(
        program_file_id,
        equivalent_program.program_file(&db, file).as_id()
    );

    settings.python_version.version = PythonVersion::PY312;
    let py312_program = Program::from_settings(&db, &settings);

    let program_file = py312_program.program_file(&db, file);
    assert_ne!(program_file_id, program_file.as_id());
    assert_eq!(program_file.python_version(&db), PythonVersion::PY312);
    assert_ne!(py311, program_file.python_file(&db).as_id());
    Ok(())
}

#[test]
fn expected_types_are_collected_only_for_open_files() -> anyhow::Result<()> {
    let has_expected_type = |open_file: bool| -> anyhow::Result<bool> {
        let mut db = setup_db();
        db.write_dedented(
            "src/a.py",
            r#"
            from typing_extensions import Literal

            value: Literal["apple", "banana"] = "app"
            "#,
        )?;

        let file = system_path_to_file(&db, "src/a.py").expect("file to exist");
        if open_file {
            db.open_file(file);
        }

        let module = parsed_module(&db, program_file(&db, file).python_file(&db)).load(&db);
        let assignment = module.syntax().body[1]
            .as_ann_assign_stmt()
            .expect("annotated assignment");
        let string_expr = assignment
            .value
            .as_deref()
            .expect("annotated assignment to have a value")
            .as_string_literal_expr()
            .expect("string literal value");
        let scope = global_scope(&db, program_file(&db, file));

        Ok(infer_complete_scope_types(&db, scope)
            .try_expected_type(ruff_python_ast::ExprRef::from(string_expr))
            .is_some())
    };

    assert!(!has_expected_type(false)?);
    assert!(has_expected_type(true)?);

    Ok(())
}

#[test]
fn functional_class_fields_track_edits_to_their_definitions() -> anyhow::Result<()> {
    let mut db = setup_db();
    db.write_dedented(
        "/src/main.py",
        r#"
        from typing import reveal_type
        from fields import Record, Row

        def read(record: Record, row: Row):
            reveal_type((record["field"], row.field))
        "#,
    )?;

    for value_type in ["int", "str"] {
        db.write_dedented(
            "/src/fields.py",
            &format!(
                r#"
                from typing import NamedTuple, TypedDict

                Record = TypedDict("Record", {{"field": {value_type}}})
                Row = NamedTuple("Row", [("field", {value_type})])
                "#
            ),
        )?;
        assert_revealed_type(
            &db,
            "/src/main.py",
            &format!("tuple[{value_type}, {value_type}]"),
        );
    }
    Ok(())
}

#[test]
fn compact_definition_types_omit_owner() -> anyhow::Result<()> {
    assert!(
        std::mem::size_of::<DefinitionTypes>()
            <= std::mem::size_of::<TypeAndQualifiers>() + std::mem::size_of::<usize>()
    );

    let mut db = setup_db();
    db.write_dedented(
        "/src/definitions.py",
        r#"
        first = 1
        second = 2
        "#,
    )?;

    let file = system_path_to_file(&db, "/src/definitions.py").unwrap();
    let module = parsed_module(&db, program_file(&db, file).python_file(&db)).load(&db);
    let first_assignment = module.syntax().body[0].as_assign_stmt().unwrap();
    let second_assignment = module.syntax().body[1].as_assign_stmt().unwrap();
    let first = semantic_index(&db, program_file(&db, file))
        .expect_single_definition(&db, first_assignment.targets[0].as_name_expr().unwrap());
    let second = semantic_index(&db, program_file(&db, file))
        .expect_single_definition(&db, second_assignment.targets[0].as_name_expr().unwrap());

    let owner_type = Type::unknown();
    let owner = DefinitionTypes::from_parts(first, vec![(first, owner_type)], vec![]);
    assert_matches!(owner, DefinitionTypes::Binding(ty) if ty == owner_type);
    assert_eq!(
        owner.bindings(first).collect::<Vec<_>>(),
        [(first, owner_type)]
    );

    let non_owner = DefinitionTypes::from_parts(first, vec![(second, owner_type)], vec![]);
    assert_matches!(non_owner, DefinitionTypes::Other(_));
    assert_eq!(
        non_owner.bindings(first).collect::<Vec<_>>(),
        [(second, owner_type)]
    );

    Ok(())
}

#[test]
fn not_literal_string() -> anyhow::Result<()> {
    let mut db = setup_db();
    let content = format!(
        r#"
            from typing_extensions import Literal, assert_type

            assert_type(not "{y}", bool)
            assert_type(not 10*"{y}", bool)
            assert_type(not "{y}"*10, bool)
            assert_type(not 0*"{y}", Literal[True])
            assert_type(not (-100)*"{y}", Literal[True])
            "#,
        y = "a".repeat(TypeInferenceBuilder::MAX_STRING_LITERAL_SIZE + 1),
    );
    db.write_dedented("src/a.py", &content)?;

    assert_file_diagnostics(
        &db,
        "src/a.py",
        &[
            "An empty string is always falsy",
            "An empty string is always falsy",
        ],
    );

    Ok(())
}

/// Fixing a mismatched `TypeVar` name clears the diagnostic in one edit even when both
/// the original and replacement literals are long enough to infer `LiteralString`. Since that
/// type doesn't encode the exact string, ty infers `str` for the type variable's `__name__`.
#[test]
fn fix_mismatched_typevar_name_above_literal_size_limit() -> anyhow::Result<()> {
    let mut db = setup_db();
    let target = "T".repeat(TypeInferenceBuilder::MAX_STRING_LITERAL_SIZE + 1);
    let wrong_name = format!("{target}_");
    let source = format!(
        r#"from typing import TypeVar
{target} = TypeVar("{wrong_name}")"#
    );
    db.write_file("src/main.py", &source)?;
    let file = system_path_to_file(&db, "src/main.py")?;
    let diagnostics = db.check_file(file);
    assert_matches!(
        diagnostics.as_slice(),
        [diagnostic] if diagnostic.id().is_lint_named("mismatched-typevar-name")
    );

    let result = fix_all_diagnostics(
        &mut db,
        diagnostics,
        Applicability::Safe,
        &CancellationTokenSource::new().token(),
        None,
    )
    .unwrap();
    assert!(matches!(result, FixAllResult::Fixed { count: 1, errors } if errors.is_empty()));
    assert_eq!(
        &*source_text(&db, file),
        source.replace(&wrong_name, &target)
    );
    assert_matches!(db.check_file(file).as_slice(), []);

    let env = db.program_environment();
    let typevar = global_symbol(&db, file, &target).place.expect_type();
    let name_ty = typevar.member(&db, &env, "__name__").place.expect_type();
    assert_eq!(name_ty, KnownClass::Str.to_instance(&db, &env));
    Ok(())
}

#[test]
fn multiplied_string() -> anyhow::Result<()> {
    let mut db = setup_db();
    let content = format!(
        r#"
            from typing_extensions import Literal, LiteralString, assert_type

            assert_type(2 * "hello", Literal["hellohello"])
            assert_type("goodbye" * 3, Literal["goodbyegoodbyegoodbye"])
            assert_type("a" * {y}, Literal["{a_repeated}"])
            assert_type({z} * "b", LiteralString)
            assert_type(0 * "hello", Literal[""])
            assert_type(-3 * "hello", Literal[""])
            "#,
        y = TypeInferenceBuilder::MAX_STRING_LITERAL_SIZE,
        z = TypeInferenceBuilder::MAX_STRING_LITERAL_SIZE + 1,
        a_repeated = "a".repeat(TypeInferenceBuilder::MAX_STRING_LITERAL_SIZE),
    );
    db.write_dedented("src/a.py", &content)?;

    assert_file_diagnostics(&db, "src/a.py", &[]);

    Ok(())
}

#[test]
fn multiplied_literal_string() -> anyhow::Result<()> {
    let mut db = setup_db();
    let content = format!(
        r#"
            from typing_extensions import Literal, LiteralString, assert_type

            assert_type("{y}", LiteralString)
            assert_type(10*"{y}", LiteralString)
            assert_type("{y}"*10, LiteralString)
            assert_type(0*"{y}", Literal[""])
            assert_type((-100)*"{y}", Literal[""])
            "#,
        y = "a".repeat(TypeInferenceBuilder::MAX_STRING_LITERAL_SIZE + 1),
    );
    db.write_dedented("src/a.py", &content)?;

    assert_file_diagnostics(&db, "src/a.py", &[]);

    Ok(())
}

#[test]
fn concatenated_bytes_literal_size_limit() -> anyhow::Result<()> {
    let mut db = setup_db();
    let limit = TypeInferenceBuilder::MAX_STRING_LITERAL_SIZE;
    let content = format!(
        r#"
            from typing_extensions import Literal, assert_type

            value = b"{prefix}" + b"x"
            assert_type(len(value), Literal[{limit}])
            value += b"x"
            assert_type(value, bytes)

            def concatenate(left: Literal[b"{prefix}", b"a"], right: Literal[b"xx", b"y"]):
                assert_type(left + right, bytes)
            "#,
        prefix = "x".repeat(limit - 1),
    );
    db.write_dedented("src/a.py", &content)?;

    assert_file_diagnostics(&db, "src/a.py", &[]);

    Ok(())
}

#[test]
fn truncated_string_literals_become_literal_string() -> anyhow::Result<()> {
    let mut db = setup_db();
    let content = format!(
        r#"
            from typing_extensions import Literal, LiteralString, assert_type

            assert_type("{y}", LiteralString)
            assert_type("a" + "{z}", LiteralString)

            def concatenate(left: Literal["{z}", "a"], right: Literal["x", "y"]):
                assert_type(left + right, LiteralString)
            "#,
        y = "a".repeat(TypeInferenceBuilder::MAX_STRING_LITERAL_SIZE + 1),
        z = "a".repeat(TypeInferenceBuilder::MAX_STRING_LITERAL_SIZE),
    );
    db.write_dedented("src/a.py", &content)?;

    assert_file_diagnostics(&db, "src/a.py", &[]);

    Ok(())
}

#[test]
fn adding_string_literals_and_literal_string() -> anyhow::Result<()> {
    let mut db = setup_db();
    let content = format!(
        r#"
            from typing_extensions import LiteralString, assert_type

            assert_type("{y}", LiteralString)
            assert_type("{y}" + "a", LiteralString)
            assert_type("a" + "{y}", LiteralString)
            assert_type("{y}" + "{y}", LiteralString)
            "#,
        y = "a".repeat(TypeInferenceBuilder::MAX_STRING_LITERAL_SIZE + 1),
    );
    db.write_dedented("src/a.py", &content)?;

    assert_file_diagnostics(&db, "src/a.py", &[]);

    Ok(())
}

#[test]
fn pep695_type_params() {
    let mut db = setup_db();

    db.write_dedented(
        "src/a.py",
        "
            def f[T, U: A, V: (A, B), W = A, X: A = A1, Y: (int,)]():
                pass

            class A: ...
            class B: ...
            class A1(A): ...
            ",
    )
    .unwrap();

    let env = db.program_environment();
    let check_typevar = |var: &'static str,
                         display: &'static str,
                         upper_bound: Option<&'static str>,
                         constraints: Option<&[&'static str]>,
                         default: Option<&'static str>| {
        let var_ty = get_symbol(&db, "src/a.py", &["f"], var).expect_type();
        assert_eq!(var_ty.display(&db, &env).to_string(), display);

        let expected_name_ty = format!(r#"Literal["{var}"]"#);
        let name_ty = var_ty.member(&db, &env, "__name__").place.expect_type();
        assert_eq!(name_ty.display(&db, &env).to_string(), expected_name_ty);

        let Type::KnownInstance(KnownInstanceType::TypeVar(typevar)) = var_ty else {
            panic!("expected TypeVar");
        };

        assert_eq!(
            typevar
                .upper_bound(&db, &env)
                .map(|ty| ty.display(&db, &env).to_string()),
            upper_bound.map(std::borrow::ToOwned::to_owned)
        );
        assert_eq!(
            typevar.constraints(&db, &env).map(|tys| tys
                .iter()
                .map(|ty| ty.display(&db, &env).to_string())
                .collect::<Vec<_>>()),
            constraints.map(|strings| strings
                .iter()
                .map(std::string::ToString::to_string)
                .collect::<Vec<_>>())
        );
        assert_eq!(
            typevar
                .default_type(&db, &env)
                .map(|ty| ty.display(&db, &env).to_string()),
            default.map(std::borrow::ToOwned::to_owned)
        );
    };

    check_typevar("T", "TypeVar", None, None, None);
    check_typevar("U", "TypeVar", Some("A"), None, None);
    check_typevar("V", "TypeVar", None, Some(&["A", "B"]), None);
    check_typevar("W", "TypeVar", None, None, Some("A"));
    check_typevar("X", "TypeVar", Some("A"), None, Some("A1"));

    // a typevar with less than two constraints is treated as unconstrained
    check_typevar("Y", "TypeVar", None, None, None);
}

#[test]
fn simple_assignment_does_not_enter_salsa_cycle() {
    let mut db = setup_db();
    db.write_dedented("src/a.py", "x = 1; y = x + 1").unwrap();

    assert_file_diagnostics(&db, "src/a.py", &[]);

    let events = db.take_salsa_events();
    let cycles = salsa::attach(&db, || {
        events
            .iter()
            .filter_map(|event| {
                if let salsa::EventKind::WillIterateCycle { database_key, .. } = event.kind {
                    Some(format!("{database_key:?}"))
                } else {
                    None
                }
            })
            .collect::<Vec<_>>()
    });
    assert_eq!(cycles, Vec::<String>::new());
}

/// Mutually dependent loop conditions must not select different fixed points depending on which
/// imported variable is inferred first. Both inputs are `Never`, so neither conditional assignment
/// can execute. Regression test for <https://github.com/astral-sh/ty/issues/4577>.
#[test]
fn loop_variable_types_are_independent_of_file_order() -> anyhow::Result<()> {
    for (x_condition, y_condition) in [
        ("x", "y"),
        ("bool(x)", "bool(y)"),
        ("bool(x or False)", "bool(y or False)"),
        ("bool(bool(x) or False)", "bool(bool(y) or False)"),
        ("x not in (False,)", "y not in (False,)"),
    ] {
        for order in [["x", "y"], ["y", "x"]] {
            let mut db = TestDbBuilder::new()
                .with_python_version(PythonVersion::PY313)
                .build()?;
            db.write_dedented(
                "src/initial.pyi",
                r#"
                from typing import Never

                a: Never
                b: Never
                stop: bool
                "#,
            )?;
            db.write_dedented(
                "src/loop.py",
                &format!(
                    r#"
                    from initial import a, b, stop

                    while True:
                        x = a
                        y = b
                        if {y_condition}:
                            pass
                        else:
                            a = "large"
                        if {x_condition}:
                            pass
                        else:
                            b = True
                        if stop:
                            break
                    "#
                ),
            )?;
            for name in ["x", "y"] {
                db.write_file(
                    format!("src/check_{name}.py"),
                    format!(
                        "from typing import reveal_type\nfrom loop import {name}\nreveal_type({name})\n"
                    ),
                )?;
            }
            for name in order {
                assert_revealed_type(&db, &format!("src/check_{name}.py"), "Never");
            }
        }
    }
    Ok(())
}

/// Reading an attribute through an alias for `self` can make the inferred property
/// type depend on which side of a circular import is checked first.
#[test]
fn aliased_receiver_type_is_independent_of_file_order() -> anyhow::Result<()> {
    for order in [["src/c.py", "src/a.py"], ["src/a.py", "src/c.py"]] {
        let mut db = TestDbBuilder::new()
            .with_python_version(PythonVersion::PY314)
            .build()?;
        db.write_dedented(
            "src/a.py",
            "
            from typing import TYPE_CHECKING, assert_type
            from c import C

            class A[T](C[T]): pass

            if TYPE_CHECKING:
                x: A[str] = A[str]()
                assert_type(x.two, A[str])
            ",
        )?;
        db.write_dedented(
            "src/c.py",
            "
            from __future__ import annotations
            from typing import TYPE_CHECKING

            if TYPE_CHECKING:
                from a import A

            class C[T]:
                def set_v(self, arg: A[T]) -> None:
                    self.v = arg

                @property
                def two(self) -> A[T]:
                    return self.one

                @property
                def one(self) -> A[T]:
                    me = self
                    return me.v
            ",
        )?;

        for file in order {
            assert_file_diagnostics(&db, file, &[]);
        }
    }

    Ok(())
}

#[test]
fn loop_predicate_tracks_changes_to_bool_method() -> anyhow::Result<()> {
    let mut db = setup_db();
    db.write_dedented(
        "/src/main.py",
        r#"
        from typing import reveal_type
        from flags import Flag

        def f(flag: Flag, running: bool) -> None:
            while running:
                if flag:  # ty: ignore[redundant-condition]
                    result = 1
                else:
                    result = 2
                reveal_type(result)
                break
        "#,
    )?;

    for (boolean, expected) in [("True", "Literal[1]"), ("False", "Literal[2]")] {
        db.write_dedented(
            "/src/flags.pyi",
            &format!(
                r#"
                from typing import Literal

                class Flag:
                    def __bool__(self) -> Literal[{boolean}]: ...
                "#
            ),
        )?;
        assert_revealed_type(&db, "/src/main.py", expected);
    }
    Ok(())
}

#[test]
fn loop_with_growing_union_of_classes() -> anyhow::Result<()> {
    // Each iteration discovers one more class without adding any constructor nesting.
    let mut source = String::from("from typing import reveal_type\n");
    for index in 0..206 {
        let next = (index + 1).min(205);
        writeln!(source, "class C{index}:\n    next: C{next}")?;
    }
    source.push_str(
        r#"
def run(more: bool):
    item = C0()
    while more:
        item = item.next
    reveal_type(item)
"#,
    );
    let db = TestDbBuilder::new()
        .with_python_version(PythonVersion::PY314)
        .with_file("src/chain.py", &source)
        .build()?;
    assert_revealed_type(&db, "src/chain.py", "C0 | Unknown");
    Ok(())
}

/// Compare diagnostics from fresh databases with either `C.x` or `C.y` read first.
fn check_attribute_read_orders(
    model: &str,
    read_x: &str,
) -> anyhow::Result<Vec<(&'static str, String)>> {
    let check = |order: [&str; 2]| -> anyhow::Result<_> {
        let mut db = TestDbBuilder::new()
            .with_python_version(PythonVersion::PY314)
            .with_file(
                "src/y.py",
                "from model import C\ndef read(c: C): return c.y\n",
            )
            .build()?;
        db.write_dedented("src/model.py", model)?;
        db.write_dedented("src/x.py", read_x)?;
        let mut diagnostics = Vec::new();
        for path in order {
            let file = system_path_to_file(&db, path)?;
            for diagnostic in check_types(&db, program_file(&db, file)) {
                diagnostics.push((
                    diagnostic.id().as_str(),
                    diagnostic.concise_message().to_string(),
                ));
            }
        }
        Ok(diagnostics)
    };

    let diagnostics = check(["src/x.py", "src/y.py"])?;
    assert_eq!(diagnostics, check(["src/y.py", "src/x.py"])?);
    Ok(diagnostics)
}

#[test]
fn nested_records_are_independent_of_file_order() -> anyhow::Result<()> {
    // Staging a report adds templates once. The original cells stay numeric.
    let diagnostics = check_attribute_read_orders(
        r#"
        ROW = {"name": "Units", "cells": [42], "prior": (42,)}
        TABLE = {"name": "Totals", "rows": [ROW], "prior": (ROW,)}
        DEFAULT = {"name": "Sales", "tables": [TABLE], "prior": (TABLE,)}

        class C:
            def __init__(self):
                self.x = DEFAULT
                self.y = self.x

            def stage(self):
                self.y = self.x | {"templates": [DEFAULT]}

            def commit(self):
                self.x = self.y
        "#,
        r#"
        from model import C

        def read(report: C):
            match report.x:
                case {"tables": [{"rows": [{"cells": [value]}]}]}:
                    return value.strip()
        "#,
    )?;
    assert_matches!(
        diagnostics.as_slice(),
        [("missing-attribute", message)] if message.contains("strip")
    );
    Ok(())
}

#[test]
fn branching_specializations_are_independent_of_file_order() -> anyhow::Result<()> {
    // Each specialization has two successors. The depth limit can hide the
    // difference between them, but subsequent updates still branch in two.
    let diagnostics = check_attribute_read_orders(
        r#"
        from typing import TypeVar

        U = TypeVar("U")
        Wrap = tuple[tuple[tuple[U] | None] | None] | None

        class Box[T]:
            next: Box[Wrap[tuple[T] | None]] | Box[Wrap[list[T] | None]]

        class C:
            def __init__(self):
                self.x = Box[bytes]()

            def update(self, other: C):
                self.x = other.y.next
                self.y = other.x.next
        "#,
        "from model import C\ndef read(c: C): c.x.missing\n",
    )?;
    assert_matches!(diagnostics.as_slice(), [("missing-attribute", _)]);
    Ok(())
}

#[test]
fn finite_attribute_cycle_preserves_deep_arguments() -> anyhow::Result<()> {
    let diagnostics = check_attribute_read_orders(
        r#"
        class A[T]:
            next: B[T]
        class B[T]:
            next: B[T]

        class C:
            def __init__(self, value: A[list[list[list[list[list[int] | bytes] | bytes] | bytes] | bytes]]):
                self.x = value
            def update(self, other: C):
                self.x = other.y.next
                self.y = other.x.next
        "#,
        r#"
        from typing import assert_type
        from model import A, B, C

        type Deep = list[list[list[list[list[int] | bytes] | bytes] | bytes] | bytes]

        def read(c: C):
            assert_type(c.x, A[Deep] | B[Deep])
            assert_type(c.y, B[Deep])
        "#,
    )?;
    assert!(diagnostics.is_empty(), "{diagnostics:?}");
    Ok(())
}

#[test]
fn growing_attribute_types_are_independent_of_file_order() -> anyhow::Result<()> {
    let diagnostics = check_attribute_read_orders(
        r#"
        class Box[T]:
            next: Box[tuple[T]]

        class C:
            def __init__(self):
                self.x = Box[int]()
            def update(self, other: C):
                self.x = other.y.next
                self.y = other.x.next
        "#,
        r#"
        from typing import reveal_type
        from model import C

        def read(c: C):
            reveal_type((c.x, c.y))
            c.x.missing
        "#,
    )?;
    assert_matches!(
        diagnostics.as_slice(),
        [("revealed-type", _), ("missing-attribute", _)]
    );
    Ok(())
}

/// Comparison truthiness widens consistently in expression, statement, and definition inference
/// when an override is present in only one iteration.
///
/// A missing override falls back to the expression type's truthiness. Widening must compare the
/// effective truthiness from both iterations, including this fallback. Discarding an override from
/// the previous iteration could otherwise make a previously ambiguous condition definite again.
///
/// We construct inference results directly because mdtests cannot prescribe intermediate Salsa
/// results. A Python cycle can converge before widening starts, or drop an override without
/// changing any final types or diagnostics. No known Python example exposes the failures checked
/// here, so this is defensive coverage of the widening invariant.
#[test]
fn comparison_truthiness_widens_across_sparse_cycle_results() -> anyhow::Result<()> {
    let mut db = setup_db();
    db.write_dedented("src/comparison.py", "0 < 1 < 2")?;
    let file = program_file(&db, system_path_to_file(&db, "src/comparison.py")?);
    let module = parsed_module(&db, file.python_file(&db)).load(&db);
    let Some(ast::Stmt::Expr(statement)) = module.syntax().body.first() else {
        anyhow::bail!("expected a comparison expression statement");
    };
    let expression = ExpressionNodeKey::from(statement.value.as_ref());
    let scope = global_scope(&db, file);
    let env = ProgramEnvironment::from_scope(scope);
    let inference = |ty, truthiness: Option<Truthiness>| {
        (
            ExpressionInference {
                expressions: [(expression, ty)].into_iter().collect(),
                extra: truthiness.map(|truthiness| {
                    Box::new(ExpressionInferenceExtra {
                        comparison_truthiness: [(expression, truthiness)].into_iter().collect(),
                        ..ExpressionInferenceExtra::default()
                    })
                }),
                #[cfg(debug_assertions)]
                scope,
            },
            StatementInferenceInner {
                expressions: [(expression, ty)].into_iter().collect(),
                bindings: Box::default(),
                declarations: Box::default(),
                extra: truthiness.map(|truthiness| {
                    Box::new(StatementInferenceInnerExtra {
                        comparison_truthiness: [(expression, truthiness)].into_iter().collect(),
                        ..StatementInferenceInnerExtra::default()
                    })
                }),
                #[cfg(debug_assertions)]
                scope,
            },
            DefinitionInference {
                expressions: [(expression, ty)].into_iter().collect(),
                types: DefinitionTypes::Empty,
                extra: truthiness.map(|truthiness| {
                    Box::new(DefinitionInferenceExtra::Other(Box::new(
                        OtherDefinitionInferenceExtra {
                            comparison_truthiness: [(expression, truthiness)].into_iter().collect(),
                            ..OtherDefinitionInferenceExtra::default()
                        },
                    )))
                }),
                #[cfg(debug_assertions)]
                scope,
            },
        )
    };

    for (previous, current, expected) in [
        // A previously widened condition stays ambiguous even when the new result omits its
        // override and has a definite value-type fallback.
        (
            (Type::bool_literal(false), Some(Truthiness::Ambiguous)),
            (Type::bool_literal(false), None),
            Truthiness::Ambiguous,
        ),
        // A new override is compared with the previous result's value-type fallback.
        (
            (Type::bool_literal(true), None),
            (Type::unknown(), Some(Truthiness::AlwaysFalse)),
            Truthiness::Ambiguous,
        ),
        // Matching effective truthiness stays precise. Keep the override even though it agrees
        // with the current type: subsequent type widening can make that fallback ambiguous again.
        (
            (Type::unknown(), Some(Truthiness::AlwaysFalse)),
            (Type::bool_literal(false), None),
            Truthiness::AlwaysFalse,
        ),
    ] {
        let (previous_expression, previous_statement, previous_definition) =
            inference(previous.0, previous.1);
        let (mut current_expression, mut current_statement, mut current_definition) =
            inference(current.0, current.1);
        current_expression.widen_comparison_truthiness(&db, &env, &previous_expression);
        current_statement.widen_comparison_truthiness(&db, &env, &previous_statement);
        current_definition.widen_comparison_truthiness(&db, &env, &previous_definition);
        assert_eq!(
            current_expression.comparison_truthiness(expression),
            Some(expected)
        );
        assert_eq!(
            current_statement
                .extra
                .as_deref()
                .and_then(|extra| extra.comparison_truthiness.get(&expression))
                .copied(),
            Some(expected)
        );
        assert_eq!(
            current_definition
                .extra
                .as_deref()
                .and_then(DefinitionInferenceExtra::comparison_truthiness)
                .and_then(|overrides| overrides.get(&expression))
                .copied(),
            Some(expected)
        );
    }

    Ok(())
}

/// Resolving environment-guard provenance must not re-enter inference of the scope being checked.
/// This lookup runs during scope inference; asking for completed use-site types would create a
/// Salsa cycle. Cycle recovery can hide that mistake in the final diagnostics, so inspect Salsa's
/// events as well as checking that each condition produces a diagnostic.
#[test]
fn redundant_condition_lookup_does_not_reenter_scope_inference() -> anyhow::Result<()> {
    // Cover builtin names, including the numeric-compatibility special cases for `float` and
    // `complex`, and attribute lookup using an already-inferred receiver type.
    for source in [
        "if isinstance({}, dict):\n    pass\n",
        "if isinstance(1.0, float):\n    pass\n",
        "if isinstance(1j, complex):\n    pass\n",
        "class C:\n    flag = (1, 2)\n\nif C.flag:\n    pass\n",
    ] {
        let registry = crate::default_lint_registry();
        let mut rules = RuleSelection::from_registry(registry);
        rules.enable(
            registry.get("redundant-condition-strict")?,
            Severity::Warning,
            LintSource::File,
        );
        let mut db = TestDbBuilder::new()
            .with_file("/src/main.py", source)
            .with_rule_selection(rules)
            .build()?;
        let file = system_path_to_file(&db, "/src/main.py")?;
        let diagnostics = check_types(&db, program_file(&db, file));
        // Require the diagnostic so the cycle check cannot pass merely because the redundant
        // condition was never checked.
        assert_eq!(diagnostics.len(), 1, "{source}\n{diagnostics:#?}");

        let events = db.take_salsa_events();
        let scope_cycles = salsa::attach(&db, || {
            events
                .iter()
                .filter_map(|event| match event.kind {
                    salsa::EventKind::WillIterateCycle { database_key, .. } => {
                        Some(format!("{database_key:?}"))
                    }
                    _ => None,
                })
                .filter(|query| query.starts_with("infer_scope_types_impl("))
                .collect::<Vec<_>>()
        });
        assert!(scope_cycles.is_empty(), "{source}\n{scope_cycles:#?}");
    }
    Ok(())
}

/// Repeated conditions share cached definition and reachability summaries. Reassigned names need
/// different definitions at each read, but share the index of their original assignment guards.
/// Rebuilding that index for every condition would make these examples quadratic even if their
/// diagnostics were unchanged. Attribute fallback lookup also shares its definition summary.
/// Lazy closure reads share both the summary and boundness analysis of their outer bindings.
/// Conditions on distinct names also share the reachability summaries for preceding calls,
/// rather than traversing an increasingly long call prefix for each name.
#[test]
fn repeated_tuple_conditions_share_provenance() -> anyhow::Result<()> {
    let repetitions = 100;
    let names = "value = (1,)\nif value:\n    pass\n".repeat(repetitions);
    let lazy_closure = format!(
        "def outer():\n    def inner():\n{}{}",
        "        if value:\n            pass\n".repeat(repetitions),
        "    value = (1,)\n".repeat(repetitions),
    );
    let attributes = format!(
        "class C:\n{}\n{}",
        "    value = (1,)\n".repeat(repetitions),
        "if C.value:\n    pass\n".repeat(repetitions),
    );
    let mut calls = String::from(
        "def noop() -> None: ...
",
    );
    for index in 0..repetitions {
        writeln!(
            calls,
            "noop()
value_{index} = (1,)
if value_{index}:
    pass"
        )?;
    }

    for (source, query_name, max_queries) in [
        (names, "definition_reachability", 1),
        (lazy_closure, "owning_scope_condition_definition_info", 1),
        (attributes, "attribute_condition_definition_info", 1),
        (
            calls,
            "reachability_contains_special_cased_condition",
            3 * repetitions,
        ),
    ] {
        let mut db = TestDbBuilder::new()
            .with_file("/src/main.py", &source)
            .build()?;
        let file = system_path_to_file(&db, "/src/main.py")?;
        let diagnostics = check_types(&db, program_file(&db, file));
        // Sharing the definition lookup must still leave a diagnostic on every condition.
        assert_eq!(diagnostics.len(), repetitions);

        // Count actual query executions, excluding cache hits. This checks reuse deterministically
        // without a timing threshold, which would depend on the machine running the test.
        let events = db.take_salsa_events();
        let lookups = events
            .iter()
            .filter(|event| {
                matches!(
                    event.kind,
                    salsa::EventKind::WillExecute { database_key }
                        if db.ingredient_debug_name(database_key.ingredient_index()) == query_name
                )
            })
            .count();
        assert!(
            (1..=max_queries).contains(&lookups),
            "{query_name} should be shared across conditions; executed {lookups} queries"
        );
    }
    Ok(())
}

/// Test that a symbol known to be unbound in a scope does not still trigger cycle-causing
/// reachability-constraint checks in that scope.
#[test]
fn unbound_symbol_no_reachability_constraint_check() {
    let mut db = setup_db();

    // If the bug we are testing for is not fixed, what happens is that when inferring the
    // `flag: bool = True` definitions, we look up `bool` as a deferred name (thus from end of
    // scope), and because of the early return its "unbound" binding has a reachability
    // constraint of `~flag`, which we evaluate, meaning we have to evaluate the definition of
    // `flag` -- and we are in a cycle. With the fix, we short-circuit evaluating reachability
    // constraints on "unbound" if a symbol is otherwise not bound.
    db.write_dedented(
        "src/a.py",
        "
            from __future__ import annotations

            def f():
                flag: bool = True
                if flag:
                    return True
            ",
    )
    .unwrap();

    db.clear_salsa_events();
    assert_file_diagnostics(&db, "src/a.py", &[]);
    let events = db.take_salsa_events();
    let cycles = salsa::attach(&db, || {
        events
            .iter()
            .filter_map(|event| {
                if let salsa::EventKind::WillIterateCycle { database_key, .. } = event.kind {
                    Some(format!("{database_key:?}"))
                } else {
                    None
                }
            })
            .collect::<Vec<_>>()
    });
    let expected: Vec<String> = vec![];
    assert_eq!(cycles, expected);
}

const MANY_WIDGETS: usize = 400;
const MANY_NON_TERMINAL_CALLS: usize = 1_100;
const FEW_NON_TERMINAL_CALLS: usize = 80;

#[test]
fn implicit_attribute_after_many_non_terminal_calls() -> anyhow::Result<()> {
    let handle = std::thread::Builder::new()
        .name("implicit-attribute-stack-test".into())
        // Match the stack size used by ty's production worker threads.
        .stack_size(ruff_db::STACK_SIZE)
        .spawn(|| {
            let mut db = setup_db();
            let mut ui = String::from(
                r#"from widgets import Widget

class Ui:
    def setup(self):
"#,
            );

            for index in 0..MANY_WIDGETS {
                write!(
                    ui,
                    concat!(
                        "        self.widget_{index} = Widget()\n",
                        "        self.widget_{index}.configure()\n",
                        "        self.widget_{index}.configure()\n",
                        "        self.widget_{index}.configure()\n",
                    ),
                    index = index,
                )?;
            }
            ui.push_str("        self.target = Widget()\n");

            db.write_files([
                (
                    "/src/widgets.py",
                    r#"class Widget:
    def configure(self) -> None: ...
"#,
                ),
                ("/src/ui.py", &ui),
                (
                    "/src/consumer.py",
                    r#"from typing_extensions import reveal_type
from ui import Ui
from widgets import Widget

class Form(Ui):
    def target_widget(self) -> Widget:
        reveal_type(self.target)
        return self.target
"#,
                ),
            ])?;

            assert_revealed_type(&db, "/src/consumer.py", "Widget");

            Ok(())
        })?;

    handle.join().expect("regression test thread panicked")
}

#[test]
fn nested_implicit_attribute_graphs_do_not_overflow_stack() -> anyhow::Result<()> {
    let handle = std::thread::Builder::new()
        .name("nested-implicit-attribute-stack-test".into())
        .stack_size(ruff_db::STACK_SIZE)
        .spawn(|| {
            let mut db = setup_db();
            let mut inner = String::from(
                r#"from widgets import Widget

class Inner:
    def setup(self):
"#,
            );
            for index in 0..MANY_WIDGETS {
                write!(
                    inner,
                    concat!(
                        "        self.widget_{index} = Widget()\n",
                        "        self.widget_{index}.configure()\n",
                        "        self.widget_{index}.configure()\n",
                        "        self.widget_{index}.configure()\n",
                    ),
                    index = index,
                )?;
            }
            inner.push_str("        self.target = Widget()\n");

            let mut outer = String::from(
                r#"from inner import Inner

def noop() -> None: ...

class Outer:
    def setup(self, inner: Inner, flag: bool):
"#,
            );
            for _ in 0..FEW_NON_TERMINAL_CALLS {
                outer.push_str("        noop()\n");
            }
            outer.push_str(
                r#"        if flag:
            inner.target.configure()
        self.target = inner
"#,
            );

            db.write_files([
                (
                    "/src/widgets.py",
                    r#"class Widget:
    def configure(self) -> None: ...
"#,
                ),
                ("/src/inner.py", &inner),
                ("/src/outer.py", &outer),
                (
                    "/src/consumer.py",
                    r#"from typing_extensions import reveal_type
from inner import Inner
from outer import Outer

class Form(Outer):
    def target_inner(self) -> Inner:
        reveal_type(self.target)
        return self.target
"#,
                ),
            ])?;

            assert_revealed_type(&db, "/src/consumer.py", "Inner");

            Ok(())
        })?;

    handle.join().expect("regression test thread panicked")
}

#[test]
fn implicit_attribute_preserves_terminal_narrowing_after_many_calls() -> anyhow::Result<()> {
    let mut db = setup_db();
    let mut ui = String::from(
        r#"import sys

def noop() -> None: ...

class Ui:
    def setup(self, value: int | None):
"#,
    );
    for _ in 0..MANY_NON_TERMINAL_CALLS {
        ui.push_str("        noop()\n");
    }
    ui.push_str(
        r#"        if value is None:
            sys.exit()
        self.target = value
"#,
    );

    db.write_files([
        ("/src/package/__init__.py", ""),
        ("/src/package/ui.py", &ui),
        (
            "/src/package/consumer.py",
            r#"from typing_extensions import reveal_type
from .ui import Ui

class Form(Ui):
    def target_value(self) -> int:
        reveal_type(self.target)
        return self.target
"#,
        ),
    ])?;

    assert_revealed_type(&db, "/src/package/consumer.py", "int");

    Ok(())
}

#[test]
fn nested_binding_remains_precise_after_many_module_calls() -> anyhow::Result<()> {
    let mut db = setup_db();
    let calls = "noop()\n".repeat(MANY_NON_TERMINAL_CALLS);
    let source = format!(
        r#"def noop() -> None: ...
{calls}value = 1
values = [(value := 'abc') for _ in range(2)]
value.bit_count()
"#
    );
    db.write_file("/src/main.py", &source)?;

    assert_file_diagnostics(
        &db,
        "/src/main.py",
        &["Object of type `str` has no attribute `bit_count`"],
    );

    Ok(())
}

#[test]
fn variadic_and_literal_overload_filters_skip_generic_inference() -> anyhow::Result<()> {
    let mut db = setup_db();
    db.write_dedented(
        "/src/api.pyi",
        r#"
from typing import Literal, overload

@overload
def f(mode: Literal[0, 1], x: int) -> int: ...
@overload
def f[T](mode: Literal[2], x: T) -> T: ...
@overload
def f(mode: Literal[0, 2], *xs: str) -> str: ...
"#,
    )?;
    db.write_dedented(
        "/src/main.py",
        r#"
from api import f

def test(xs: list[int], ys: list[str]) -> tuple[int, int, str]:
    return f(0, *xs), f(1, *xs), f(2, *ys)
"#,
    )?;

    // The variadic overload fails on the element type for mode 0 and on the literal
    // for mode 1. The literal rules out the generic overload in both cases.
    // For mode 2, the variadic match itself rules out the generic overload.
    assert_file_diagnostics(&db, "/src/main.py", &[]);
    let events = db.take_salsa_events();
    assert_function_query_was_not_run_by_name(&db, "infer_generic_arguments", None, &events);

    // If the variadic overload rejects the element type for mode 2, we need generic inference.
    db.write_dedented(
        "/src/fallback.py",
        r#"
from typing_extensions import reveal_type
from api import f

def test(xs: list[bytes]):
    reveal_type(f(2, *xs))
"#,
    )?;
    assert_revealed_type(&db, "/src/fallback.py", "bytes");
    Ok(())
}

#[test]
fn suppressed_call_error_skips_callable_description() -> anyhow::Result<()> {
    let mut db = setup_db();
    let path = "/src/main.py";
    let source = "def f() -> int: return 1\nf(1)";
    let query = "CallableDescription < 'db >::from_overload_";

    db.write_file(
        path,
        format!("{source}  # ty: ignore[too-many-positional-arguments]"),
    )?;
    assert_file_diagnostics(&db, path, &[]);
    let events = db.take_salsa_events();
    assert_function_query_was_not_run_by_name(&db, query, None, &events);

    db.write_file(path, source)?;
    assert_file_diagnostics(
        &db,
        path,
        &["Too many positional arguments to function `f`: expected 0, got 1"],
    );
    let events = db.take_salsa_events();
    assert!(find_will_execute_event_by_name(&db, query, None, &events).is_some());
    Ok(())
}

#[test]
fn redundant_cast_without_closing_parenthesis() -> anyhow::Result<()> {
    let mut db = setup_db();

    // A final newline changes the recovered argument range, so these files deliberately omit it.
    for suffix in ["", " # comment"] {
        let source =
            format!("from typing import cast\n\ndef f(x: int):\n    return cast(int, x{suffix}");
        db.write_file("/src/main.py", &source)?;
        assert_file_diagnostics(&db, "/src/main.py", &["Value is already of type `int`"]);
    }

    Ok(())
}

// Incremental inference tests
#[track_caller]
fn first_public_binding<'db>(db: &'db TestDb, file: File, name: &str) -> Definition<'db> {
    let scope = global_scope(db, program_file(db, file));
    use_def_map(db, scope)
        .end_of_scope_symbol_bindings(place_table(db, scope).symbol_id(name).unwrap())
        .find_map(|b| b.binding.definition())
        .expect("no binding found")
}

#[test]
fn importing_a_function_skips_unconditional_calls() -> anyhow::Result<()> {
    let mut db = setup_db();
    // Include enough calls to trigger eager inference of a block of call predicates.
    let updates = "registry[0].update(y=2)\n".repeat(32);
    let source = format!("registry = {{0: dict(x=1)}}\n{updates}\ndef answer() -> int: ...");
    db.write_files([
        ("/src/main.py", "from dependency import answer"),
        ("/src/dependency.py", &source),
    ])?;
    let main = system_path_to_file(&db, "/src/main.py")?;
    let dependency = system_path_to_file(&db, "/src/dependency.py")?;

    db.clear_salsa_events();
    let answer = global_symbol(&db, main, "answer").place.expect_type();
    assert!(answer.as_function_literal().is_some());
    let import_events = db.take_salsa_events();

    // Only reading the registry itself should force inference of its entries.
    let _ = global_symbol(&db, dependency, "registry");
    let lookup_events = db.take_salsa_events();
    let registry = first_public_binding(&db, dependency, "registry");
    assert_function_query_was_not_run(&db, infer_definition_types, registry, &import_events);
    assert_function_query_was_run(&db, infer_definition_types, registry, &lookup_events);

    // Making the function unreachable locally doesn't change its imported type.
    db.write_file(
        "/src/dependency.py",
        format!("import sys\nsys.exit()\n{source}"),
    )?;
    let answer = global_symbol(&db, main, "answer").place.expect_type();
    assert!(answer.as_function_literal().is_some());
    assert_eq!(
        get_symbol(&db, "/src/dependency.py", &[], "answer").expect_type(),
        Type::Never
    );
    Ok(())
}

#[test]
fn changing_a_conditional_call_updates_imported_bindings() -> anyhow::Result<()> {
    let mut db = setup_db();
    db.write_file(
        "/src/main.py",
        "from typing import reveal_type\nfrom dependency import value\nreveal_type(value)",
    )?;
    db.write_dedented(
        "/src/dependency.py",
        r#"
        from callbacks import callback

        value = 1
        if input():
            value = 2
            callback()
        "#,
    )?;
    for (return_type, expected) in [
        ("None", "Literal[1, 2]"),
        ("Never", "Literal[1]"),
        ("None", "Literal[1, 2]"),
    ] {
        db.write_file(
            "/src/callbacks.pyi",
            format!("from typing import Never\ndef callback() -> {return_type}: ..."),
        )?;
        assert_revealed_type(&db, "/src/main.py", expected);
    }
    Ok(())
}

#[test]
fn star_import_infers_unused_bindings_on_demand() -> anyhow::Result<()> {
    let mut db = setup_db();
    db.write_files([
        ("/src/main.py", "from dependency import *"),
        ("/src/dependency.py", "value: int = 1"),
    ])?;

    let main = system_path_to_file(&db, "/src/main.py")?;
    db.clear_salsa_events();
    assert_file_diagnostics(&db, "/src/main.py", &[]);
    let check_events = db.take_salsa_events();

    let ty = global_symbol(&db, main, "value").place.expect_type();
    assert_eq!(
        ty.display(&db, &db.program_environment()).to_string(),
        "int"
    );
    let lookup_events = db.take_salsa_events();

    let binding = first_public_binding(&db, main, "value");
    assert_function_query_was_not_run(&db, infer_definition_types, binding, &check_events);
    assert_function_query_was_run(&db, infer_definition_types, binding, &lookup_events);
    Ok(())
}

#[test]
fn changing_a_name_use_keeps_imported_places_cached() -> anyhow::Result<()> {
    for (binding, expected) in [("x: int = 1", "int"), ("x = 1", "Literal[1]")] {
        assert_imported_place_stays_cached(binding, expected)?;
    }
    Ok(())
}

fn assert_imported_place_stays_cached(binding: &str, expected: &str) -> anyhow::Result<()> {
    let mut db = setup_db();
    db.write_files([
        ("/src/main.py", "from dependency import x"),
        (
            "/src/dependency.py",
            &format!("{binding}\nlist\ndict\nlist"),
        ),
    ])?;

    let main = system_path_to_file(&db, "/src/main.py")?;
    let assert_imported_type = |db: &TestDb| {
        let ty = global_symbol(db, main, "x").place.expect_type();
        assert_eq!(
            ty.display(db, &db.program_environment()).to_string(),
            expected
        );
    };
    let query_name = "place_by_id";
    db.clear_salsa_events();
    assert_imported_type(&db);
    let events = db.take_salsa_events();
    assert!(
        find_will_execute_event_by_name(&db, query_name, None, &events).is_some(),
        "Expected the first lookup to run {query_name}"
    );

    db.write_file("/src/dependency.py", format!("{binding}\nlist\ndict\ndict"))?;
    db.clear_salsa_events();
    assert_imported_type(&db);
    let events = db.take_salsa_events();
    assert_function_query_was_not_run_by_name(&db, query_name, None, &events);
    Ok(())
}

#[test]
fn project_builtins_follow_file_creation_and_removal() -> anyhow::Result<()> {
    let mut db = setup_db();
    let main = "/src/main.py";
    let builtins = "/src/__builtins__.pyi";
    db.write_file(main, "value = project_value")?;

    let missing = &["Name `project_value` used when not defined"];
    assert_file_diagnostics(&db, main, missing);
    db.write_file(builtins, "project_value: int")?;
    assert_file_diagnostics(&db, main, &[]);
    db.remove_file(builtins)?;
    assert_file_diagnostics(&db, main, missing);
    Ok(())
}

#[test]
fn editing_synthetic_bindings_updates_importers() -> anyhow::Result<()> {
    let mut db = setup_db();
    db.write_file("/src/main.py", "from dependency import value")?;
    let main = system_path_to_file(&db, "/src/main.py")?;
    for (source, expected) in [
        ("value = 1", "Literal[1]"),
        ("value = 1\nfor i in [1, 2]:\n    value += i", "int"),
        ("value = 1", "Literal[1]"),
        (
            "value = 1\ndef update():\n    global value\n    value = 2",
            "Literal[1, 2]",
        ),
        (
            "value = 1\ndef update():\n    global value\n    value = 3",
            "Literal[1, 3]",
        ),
        ("value = 1", "Literal[1]"),
    ] {
        db.write_file("/src/dependency.py", source)?;
        let ty = global_symbol(&db, main, "value").place.expect_type();
        assert_eq!(
            ty.display(&db, &db.program_environment()).to_string(),
            expected
        );
    }
    Ok(())
}

#[test]
fn editing_a_deletion_in_a_loop_updates_boundness() -> anyhow::Result<()> {
    let mut db = setup_db();
    let path = "/src/main.py";
    let binding = "value = 1\nwhile True:\n    value = 2\n    break\nvalue";
    db.write_file(path, binding)?;
    assert_file_diagnostics(&db, path, &[]);
    db.write_file(
        path,
        "value = 1\nwhile True:\n    del value\n    break\nvalue",
    )?;
    assert_file_diagnostics(&db, path, &["Name `value` used when not defined"]);
    db.write_file(path, binding)?;
    assert_file_diagnostics(&db, path, &[]);
    Ok(())
}

#[test]
fn dependency_public_symbol_type_change() -> anyhow::Result<()> {
    let mut db = setup_db();

    db.write_files([
        ("/src/a.py", "from foo import x"),
        ("/src/foo.py", "x: int = 10\ndef foo(): ..."),
    ])?;

    let a = system_path_to_file(&db, "/src/a.py").unwrap();
    let x_ty = global_symbol(&db, a, "x").place.expect_type();

    assert_eq!(
        x_ty.display(&db, &db.program_environment()).to_string(),
        "int"
    );

    // Change `x` to a different value
    db.write_file("/src/foo.py", "x: bool = True\ndef foo(): ...")?;

    let a = system_path_to_file(&db, "/src/a.py").unwrap();

    let x_ty_2 = global_symbol(&db, a, "x").place.expect_type();

    assert_eq!(
        x_ty_2.display(&db, &db.program_environment()).to_string(),
        "bool"
    );

    Ok(())
}

#[test]
fn undefined_reveal_fix_updates_after_source_changes() -> anyhow::Result<()> {
    let mut db = TestDbBuilder::new()
        .with_python_version(PythonVersion::PY311)
        .build()?;

    // Recheck the same file after changing its imports and line endings. Both function
    // scopes should use the current file's import locations and formatting.
    for (prefix, line_ending, fixed_prefix) in [
        (
            "from typing import Any\n\n",
            "\n",
            "from typing import Any, reveal_type\n\n",
        ),
        (
            "from __future__ import annotations\r\n\r\n",
            "\r\n",
            "from __future__ import annotations\r\nfrom typing import reveal_type\r\n\r\n",
        ),
        ("", "\n", "from typing import reveal_type\n"),
    ] {
        let body = "def f():\n    reveal_type(1)\ndef g():\n    reveal_type(2)\n"
            .replace('\n', line_ending);
        let source = format!("{prefix}{body}");
        db.write_file("/src/main.py", &source)?;
        let file = system_path_to_file(&db, "/src/main.py")?;
        let diagnostics = check_types(&db, program_file(&db, file));
        let fixes: Vec<_> = diagnostics
            .iter()
            .filter(|diagnostic| diagnostic.id() == DiagnosticId::lint("undefined-reveal"))
            .filter_map(Diagnostic::fix)
            .collect();
        assert_eq!(fixes.len(), 2);
        for fix in fixes {
            let [edit] = fix.edits() else {
                anyhow::bail!("expected a single import edit");
            };
            let mut fixed = source.clone();
            fixed.replace_range(edit.range().to_std_range(), edit.content().unwrap_or(""));
            assert_eq!(fixed, format!("{fixed_prefix}{body}"));
        }
    }
    Ok(())
}

#[test]
fn redundant_elif_fix_preserves_line_endings_and_checks_cleanly() -> anyhow::Result<()> {
    let registry = crate::default_lint_registry();
    let mut rules = RuleSelection::from_registry(registry);
    rules.enable(
        registry.get("redundant-condition-strict")?,
        Severity::Warning,
        LintSource::File,
    );
    let mut db = TestDbBuilder::new()
        .with_python_version(PythonVersion::PY311)
        .with_rule_selection(rules)
        .build()?;

    // Reuse the file to check that edits use the current imports and source style.
    for (newline, indent, trailing_newline, existing_import) in [
        ("\n", "    ", true, false),
        ("\r\n", "\t", false, true),
        ("\r", "  ", false, false),
    ] {
        let mut source = format!(
            "def f(value: str | int):\n\
            {indent}if isinstance(value, str):\n\
            {indent}{indent}print(value)\n\
            {indent}elif isinstance(value, int):\n\
            {indent}{indent}print(value)  # Inline comment.\n\
            {indent}{indent}# Trailing comment."
        )
        .replace('\n', newline);
        let (import, name) = if existing_import {
            (
                "from typing import assert_never as unreachable",
                "unreachable",
            )
        } else {
            ("from typing import assert_never", "assert_never")
        };
        if existing_import {
            source = format!("{import}{newline}{source}");
        }
        if trailing_newline {
            source.push_str(newline);
        }
        db.write_file("/src/main.py", &source)?;
        let file = system_path_to_file(&db, "/src/main.py")?;
        let diagnostics = check_types(&db, program_file(&db, file));
        let [diagnostic] = diagnostics.as_slice() else {
            anyhow::bail!("expected one diagnostic: {diagnostics:#?}");
        };
        let fix = diagnostic
            .fix()
            .ok_or_else(|| anyhow::anyhow!("expected an autofix"))?;
        let mut fixed = source.clone();
        for edit in fix.edits().iter().rev() {
            fixed.replace_range(edit.range().to_std_range(), edit.content().unwrap_or(""));
        }
        let prefix = if existing_import {
            String::new()
        } else {
            format!("{import}{newline}")
        };
        let separator = if trailing_newline { "" } else { newline };
        assert_eq!(
            fixed,
            format!(
                "{prefix}{source}{separator}{indent}else:{newline}{indent}{indent}{name}(value){newline}"
            )
        );
        db.write_file("/src/main.py", fixed)?;
        assert_file_diagnostics(&db, "/src/main.py", &[]);
    }
    Ok(())
}

#[test]
fn inserting_a_binding_before_a_function_preserves_importer_inference() -> anyhow::Result<()> {
    let mut db = setup_db();
    let function = "def callback() -> int: return 1\n";
    db.write_file("/src/api.py", function)?;
    db.write_dedented(
        "/src/main.py",
        "
        from api import callback

        def get_callback():
            return callback
        ",
    )?;
    assert_file_diagnostics(&db, "/src/main.py", &[]);

    // The new binding changes the callback's place ID, but not its body scope.
    db.write_file("/src/api.py", format!("import os\n{function}"))?;
    db.clear_salsa_events();
    assert_file_diagnostics(&db, "/src/main.py", &[]);
    let events = db.take_salsa_events();
    assert_function_query_was_not_run_by_name(&db, "infer_scope_types_impl", None, &events);
    Ok(())
}

#[test]
fn overload_signatures_track_imported_annotations() -> anyhow::Result<()> {
    let mut db = setup_db();
    db.write_dedented(
        "/src/api.pyi",
        r#"
        from typing import overload
        from payload import Result

        @overload
        def parse(value: int) -> Result: ...
        @overload
        def parse(value: bytes) -> bytes: ...
        "#,
    )?;
    db.write_dedented(
        "/src/main.py",
        r#"
        from typing import reveal_type
        from api import parse

        reveal_type((parse(1), parse(b"x")))
        "#,
    )?;

    for (payload, expected) in [
        ("int", "tuple[int, bytes]"),
        ("str", "tuple[str, bytes]"),
        ("int", "tuple[int, bytes]"),
    ] {
        db.write_file("/src/payload.py", format!("Result = {payload}"))?;
        assert_revealed_type(&db, "/src/main.py", expected);
    }
    Ok(())
}

#[test]
fn parameter_lookup_does_not_infer_unrelated_definitions() -> anyhow::Result<()> {
    let mut db = setup_db();
    db.write_dedented(
        "/src/main.py",
        "
        unrelated = 42
        def f(x: int = 1): y = x
        ",
    )?;
    let file = system_path_to_file(&db, "/src/main.py")?;
    db.clear_salsa_events();
    let place = get_symbol(&db, "/src/main.py", &["f"], "x");
    let ty = place.expect_type();
    assert_eq!(
        ty.display(&db, &db.program_environment()).to_string(),
        "int"
    );
    let events = db.take_salsa_events();
    assert_function_query_was_not_run(
        &db,
        infer_definition_types,
        first_public_binding(&db, file, "unrelated"),
        &events,
    );
    Ok(())
}

#[test]
fn function_inference_regions_are_disjoint() -> anyhow::Result<()> {
    let mut db = setup_db();
    db.write_dedented(
        "/src/main.py",
        r#"
        def f(x: int = 1) -> int: return x
        def annotated(x: int) -> int: return x
        def defaulted(x=1): return x
        "#,
    )?;
    let file = system_path_to_file(&db, "/src/main.py")?;
    db.clear_salsa_events();
    assert_file_diagnostics(&db, "/src/main.py", &[]);
    let events = db.take_salsa_events();
    assert_function_query_was_run(
        &db,
        infer_function_default_types,
        first_public_binding(&db, file, "f"),
        &events,
    );
    assert_function_query_was_not_run(
        &db,
        infer_function_default_types,
        first_public_binding(&db, file, "annotated"),
        &events,
    );
    assert_function_query_was_not_run(
        &db,
        infer_deferred_types,
        first_public_binding(&db, file, "defaulted"),
        &events,
    );

    let definition = first_public_binding(&db, file, "f");
    let module = parsed_module(&db, program_file(&db, file).python_file(&db)).load(&db);
    let DefinitionKind::Function(function) = definition.kind(&db) else {
        anyhow::bail!("expected a function definition");
    };
    let Some(parameter) = function.node(&module).parameters.find("x") else {
        anyhow::bail!("expected parameter x");
    };
    let (Some(annotation), Some(default)) = (parameter.annotation(), parameter.default()) else {
        anyhow::bail!("expected an annotated parameter with a default");
    };

    let annotations = infer_deferred_types(&db, definition);
    assert!(annotations.try_expression_type(annotation).is_some());
    assert!(annotations.try_expression_type(default).is_none());
    let defaults = infer_function_default_types(&db, definition);
    assert!(defaults.try_expression_type(default).is_some());
    assert!(defaults.try_expression_type(annotation).is_none());
    assert_eq!(
        crate::types::definition_expression_type(&db, definition, default),
        defaults.expression_type(default)
    );
    Ok(())
}

#[test]
fn lazy_parameter_defaults() -> anyhow::Result<()> {
    let mut db = setup_db();
    db.write_files([
        ("/src/defaults.py", "def f(x: int = 1) -> int: return x"),
        ("/src/main.py", "from defaults import f\nresult = f()"),
    ])?;
    let source = system_path_to_file(&db, "/src/defaults.py")?;
    let main = system_path_to_file(&db, "/src/main.py")?;
    db.clear_salsa_events();
    let result = global_symbol(&db, main, "result").place.expect_type();
    assert_eq!(
        result.display(&db, &db.program_environment()).to_string(),
        "int"
    );
    let events = db.take_salsa_events();
    assert_function_query_was_not_run(
        &db,
        infer_function_default_types,
        first_public_binding(&db, source, "f"),
        &events,
    );

    // Display needs the actual default, unlike call checking.
    let function = global_symbol(&db, source, "f").place.expect_type();
    assert_eq!(
        function.display(&db, &db.program_environment()).to_string(),
        "def f(x: int = 1) -> int"
    );
    let events = db.take_salsa_events();
    assert_function_query_was_run(
        &db,
        infer_function_default_types,
        first_public_binding(&db, source, "f"),
        &events,
    );

    db.write_file("/src/defaults.py", "def f(x: int = 2) -> int: return x")?;
    db.clear_salsa_events();
    let result = global_symbol(&db, main, "result").place.expect_type();
    assert_eq!(
        result.display(&db, &db.program_environment()).to_string(),
        "int"
    );
    let events = db.take_salsa_events();
    assert_function_query_was_not_run(
        &db,
        infer_definition_types,
        first_public_binding(&db, main, "result"),
        &events,
    );
    let function = global_symbol(&db, source, "f").place.expect_type();
    assert_eq!(
        function.display(&db, &db.program_environment()).to_string(),
        "def f(x: int = 2) -> int"
    );
    Ok(())
}

#[test]
fn parameter_default_presence_invalidates_caller() -> anyhow::Result<()> {
    let mut db = setup_db();
    let with_default = "def f(x: int = 1) -> int: return x";
    db.write_files([
        ("/src/defaults.py", with_default),
        ("/src/main.py", "from defaults import f\nf()"),
    ])?;
    assert_file_diagnostics(&db, "/src/main.py", &[]);

    db.write_file("/src/defaults.py", "def f(x: int) -> int: return x")?;
    assert_file_diagnostics(
        &db,
        "/src/main.py",
        &["No argument provided for required parameter `x` of function `f`"],
    );

    db.write_file("/src/defaults.py", with_default)?;
    assert_file_diagnostics(&db, "/src/main.py", &[]);
    Ok(())
}

#[test]
fn unrelated_edit_preserves_inherited_constructor_queries() -> anyhow::Result<()> {
    let mut db = setup_db();
    let base = "/src/base.py";
    let main = "/src/main.py";
    let source = indoc::indoc! {"
        class Base:
            def __init__(self, x: str) -> None: ...

        def unrelated(): return 1
    "};
    db.write_file(base, source)?;
    db.write_dedented(
        main,
        "
        from typing import Callable
        from base import Base

        class First(Base): ...
        class Second(Base): ...

        first: Callable[..., First] = First
        second: Callable[..., Second] = Second
        ",
    )?;

    let query = "ClassType < 'db >::constructor_callable_";
    db.clear_salsa_events();
    assert_file_diagnostics(&db, main, &[]);
    let events = db.take_salsa_events();
    assert!(find_will_execute_event_by_name(&db, query, None, &events).is_some());

    let source = source.replace("return 1", "return 2");
    db.write_file(base, &source)?;
    db.clear_salsa_events();
    assert_file_diagnostics(&db, main, &[]);
    let events = db.take_salsa_events();
    assert_function_query_was_not_run_by_name(&db, query, None, &events);

    // An explicit receiver requires the full initializer signature again.
    db.write_file(base, source.replace("self,", "self: str,"))?;
    assert_file_diagnostics(
        &db,
        main,
        &[
            "Object of type `<class 'First'>` is not assignable to `(...) -> First`",
            "Object of type `<class 'Second'>` is not assignable to `(...) -> Second`",
        ],
    );
    Ok(())
}

#[test]
fn instance_classification_tracks_ancestor_edits() -> anyhow::Result<()> {
    let mut db = setup_db();
    let main = "/src/main.py";
    db.write_file(main, "from other import C\ndef f(value: C): pass\n")?;
    for base in ["object", "Any", "TypedDict", "object"] {
        db.write_file(
            "/src/other.pyi",
            format!(
                "from typing import Any, TypedDict\nclass Base({base}): ...\nclass C(Base): ...\n"
            ),
        )?;
        let value = get_symbol(&db, main, &["f"], "value").expect_type();
        if base == "TypedDict" {
            assert_matches!(value, Type::TypedDict(_));
        } else {
            assert_matches!(value, Type::NominalInstance(instance)
                if instance.inherits_from_explicit_any() == (base == "Any"));
        }
    }
    Ok(())
}

#[test]
fn inherited_writes_follow_changes_to_frozen_bases() -> anyhow::Result<()> {
    let mut db = setup_db();
    let path = "/src/main.py";
    db.write_file(
        path,
        "\
from base import Base

class Child[T](Base[T]): ...

def update(a: Child[int], b: Child[str]):
    a.value = 42
    del b.value
",
    )?;

    for frozen in [false, true, false] {
        let flag = if frozen { "True" } else { "False" };
        db.write_file(
            "/src/base.py",
            format!(
                "\
from dataclasses import dataclass

@dataclass(frozen={flag})
class Base[T]:
    value: T
"
            ),
        )?;
        if frozen {
            assert_file_diagnostics(
                &db,
                path,
                &[
                    "Property `value` defined in `Child[int]` is read-only",
                    "Cannot delete attribute `value` on type `Child[str]` whose `__delattr__` method returns `Never`/`NoReturn`",
                ],
            );
        } else {
            assert_file_diagnostics(&db, path, &[]);
        }
    }
    Ok(())
}

#[test]
fn dynamic_class_metaclass_updates_after_base_change() -> anyhow::Result<()> {
    let mut db = setup_db();
    let base = "\
class Meta1(type): ...
class Meta2(type): ...
class Base(metaclass=Meta1): ...
";
    db.write_files([
        ("/src/base.py", base),
        (
            "/src/main.py",
            "\
from typing_extensions import reveal_type
from base import Base

C = type('C', (Base,), {})
reveal_type(type(C))
",
        ),
    ])?;
    assert_revealed_type(&db, "/src/main.py", "<class 'Meta1'>");

    db.write_file(
        "/src/base.py",
        base.replace("metaclass=Meta1", "metaclass=Meta2"),
    )?;
    assert_revealed_type(&db, "/src/main.py", "<class 'Meta2'>");

    db.write_file("/src/base.py", base)?;
    assert_revealed_type(&db, "/src/main.py", "<class 'Meta1'>");
    Ok(())
}

#[test]
fn collection_type_follows_edits_to_its_receiver() -> anyhow::Result<()> {
    let mut db = setup_db();
    for (statement, expected) in [
        ("items.append(1)", "list[int]"),
        ("consume(items)", "list[Unknown]"),
        ("items.append('x')", "list[str]"),
    ] {
        db.write_file(
            "/src/main.py",
            format!("from typing_extensions import reveal_type\ndef consume(x: list[int]): ...\nitems = []\n{statement}\nreveal_type(items)"),
        )?;
        assert_revealed_type(&db, "/src/main.py", expected);
    }
    Ok(())
}

#[test]
fn iteration_follows_changes_to_the_iterator() -> anyhow::Result<()> {
    let mut db = setup_db();
    db.write_file(
        "/src/main.py",
        "\
from typing_extensions import reveal_type
from source import Items

def use(items: Items):
    for item in items:
        reveal_type(item)
",
    )?;
    for element in ["int", "str", "int"] {
        db.write_file(
            "/src/source.pyi",
            format!("class Items:\n    def __iter__(self) -> Items: ...\n    def __next__(self) -> {element}: ..."),
        )?;
        assert_revealed_type(&db, "/src/main.py", element);
    }
    Ok(())
}

#[test]
fn field_specifier_default_value_invalidates_caller() -> anyhow::Result<()> {
    let mut db = setup_db();
    let field_source = r#"from typing import Any

def field(*, init: bool = False) -> Any: ...
"#;
    db.write_files([
        ("/src/fields.py", field_source),
        (
            "/src/model.py",
            r#"from typing_extensions import dataclass_transform
from fields import field

@dataclass_transform(field_specifiers=(field,))
class ModelBase: ...

class Model(ModelBase):
    value: int = field()
"#,
        ),
        ("/src/main.py", "from model import Model\nModel()"),
    ])?;
    assert_file_diagnostics(&db, "/src/main.py", &[]);

    // This changes a default's value, not the field specifier's callable signature.
    db.write_file(
        "/src/fields.py",
        field_source.replace("init: bool = False", "init: bool = True"),
    )?;
    assert_file_diagnostics(
        &db,
        "/src/main.py",
        &["No argument provided for required parameter `value`"],
    );

    db.write_file("/src/fields.py", field_source)?;
    assert_file_diagnostics(&db, "/src/main.py", &[]);
    Ok(())
}

#[test]
fn recursive_protocol_materialization_tracks_member_type_changes() -> anyhow::Result<()> {
    // Changing an imported type must invalidate the cached proof even when the protocol and its
    // consumer are unchanged. Cover both direct inspection and the type-parameter proof needed
    // for growing specializations.
    const STATIC: &str = "Payload = int\n";
    const GRADUAL: &str = "from typing import Any\nPayload = Any\n";
    const FAILURE: &str =
        "Static assertion error: argument of type `ConstraintSet[Literal[False]]` is always falsy";

    let mut db = setup_db();
    db.write_dedented(
        "/src/node.py",
        r#"
        from __future__ import annotations
        from typing import Protocol, TypeVar
        from other import Payload

        class Node(Protocol):
            def payload(self) -> Payload: ...
            def edit(self, nodes: list[Node]) -> list[Node]: ...

        T = TypeVar("T", covariant=True)

        class GenericNode(Protocol[T]):
            def child(self) -> GenericNode[tuple[T, T]]: ...
            def read(self: GenericNode[int]) -> int: ...
            def payload(self) -> Payload: ...
        "#,
    )?;
    db.write_dedented(
        "/src/main.py",
        r#"
        from node import GenericNode, Node
        from ty_extensions import Top, static_assert
        from ty_extensions._internal import is_subtype_of

        static_assert(is_subtype_of(Top[Node], Node))
        static_assert(is_subtype_of(Top[GenericNode[int]], GenericNode[int]))
        "#,
    )?;

    for (payload, diagnostics) in [
        (STATIC, &[][..]),
        (GRADUAL, &[FAILURE, FAILURE][..]),
        (STATIC, &[][..]),
    ] {
        db.write_file("/src/other.py", payload)?;
        assert_file_diagnostics(&db, "/src/main.py", diagnostics);
    }

    Ok(())
}

#[test]
fn abstract_methods_track_changes_to_identity_decorators() -> anyhow::Result<()> {
    let mut db = setup_db();
    let module = "/src/main.py";
    db.write_file(
        module,
        "from decorate import decorate\nclass Base:\n    @decorate\n    def method(self) -> int: return 1\nBase()",
    )?;
    let decorator = "/src/decorate.py";
    let identity = "from typing import Callable, TypeVar\nF = TypeVar('F', bound=Callable)\ndef decorate(f: F) -> F: return f";

    db.write_file(decorator, identity)?;
    assert_file_diagnostics(&db, module, &[]);

    db.write_file(decorator, "from abc import abstractmethod as decorate")?;
    assert_file_diagnostics(&db, module, &["Cannot instantiate abstract class `Base`"]);

    db.write_file(decorator, identity)?;
    assert_file_diagnostics(&db, module, &[]);
    Ok(())
}

#[test]
fn dependency_internal_symbol_change() -> anyhow::Result<()> {
    let mut db = setup_db();

    db.write_files([
        ("/src/a.py", "from foo import x"),
        ("/src/foo.py", "x: int = 10\ndef foo(): y = 1"),
    ])?;

    let a = system_path_to_file(&db, "/src/a.py").unwrap();
    let x_ty = global_symbol(&db, a, "x").place.expect_type();

    assert_eq!(
        x_ty.display(&db, &db.program_environment()).to_string(),
        "int"
    );

    db.write_file("/src/foo.py", "x: int = 10\ndef foo(): pass")?;

    let a = system_path_to_file(&db, "/src/a.py").unwrap();

    db.clear_salsa_events();

    let x_ty_2 = global_symbol(&db, a, "x").place.expect_type();

    assert_eq!(
        x_ty_2.display(&db, &db.program_environment()).to_string(),
        "int"
    );

    let events = db.take_salsa_events();

    assert_function_query_was_not_run(
        &db,
        infer_definition_types,
        first_public_binding(&db, a, "x"),
        &events,
    );

    Ok(())
}

#[test]
fn dependency_unrelated_symbol() -> anyhow::Result<()> {
    let mut db = setup_db();

    db.write_files([
        ("/src/a.py", "from foo import x"),
        ("/src/foo.py", "x: int = 10\ny: bool = True"),
    ])?;

    let a = system_path_to_file(&db, "/src/a.py").unwrap();
    let x_ty = global_symbol(&db, a, "x").place.expect_type();

    assert_eq!(
        x_ty.display(&db, &db.program_environment()).to_string(),
        "int"
    );

    db.write_file("/src/foo.py", "x: int = 10\ny: bool = False")?;

    let a = system_path_to_file(&db, "/src/a.py").unwrap();

    db.clear_salsa_events();

    let x_ty_2 = global_symbol(&db, a, "x").place.expect_type();

    assert_eq!(
        x_ty_2.display(&db, &db.program_environment()).to_string(),
        "int"
    );

    let events = db.take_salsa_events();

    assert_function_query_was_not_run(
        &db,
        infer_definition_types,
        first_public_binding(&db, a, "x"),
        &events,
    );
    Ok(())
}

#[test]
fn specialized_alias_values_track_imported_types() -> anyhow::Result<()> {
    let mut db = TestDbBuilder::new()
        .with_python_version(PythonVersion::PY312)
        .build()?;
    db.write_dedented(
        "/src/aliases.py",
        r#"
        from typing import TypeAliasType, TypeVar
        from payload import Payload

        type Declared[T] = tuple[T, Payload]
        T = TypeVar("T")
        Manual = TypeAliasType("Manual", tuple[T, Payload], type_params=(T,))
        "#,
    )?;
    db.write_dedented(
        "/src/main.py",
        r#"
        from typing import reveal_type
        from aliases import Declared, Manual

        def check(declared: Declared[int], manual: Manual[bytes]):
            reveal_type((declared[1], manual[1]))
        "#,
    )?;

    for (payload, expected) in [
        ("int", "tuple[int, int]"),
        ("str", "tuple[str, str]"),
        ("int", "tuple[int, int]"),
    ] {
        db.write_file("/src/payload.py", format!("Payload = {payload}"))?;
        assert_revealed_type(&db, "/src/main.py", expected);
    }
    Ok(())
}

#[test]
fn dependency_implicit_alias_definition() -> anyhow::Result<()> {
    let mut db = setup_db();
    db.write_file(
        "/src/main.py",
        "from aliases import Alias\nvalue: Alias = []",
    )?;
    let main = system_path_to_file(&db, "/src/main.py")?;

    for (alias, unrelated, should_run) in [
        ("list[int]", 1, true),
        // The alias's meaning is unchanged by edits elsewhere in its defining module.
        ("list[int]", 2, false),
        ("list[str]", 2, true),
    ] {
        let source = format!("Alias = {alias}\ndef unrelated(): return {unrelated}");
        db.write_file("/src/aliases.py", source)?;
        db.clear_salsa_events();

        let value = global_symbol(&db, main, "value").place.expect_type();
        assert_eq!(
            value.display(&db, &db.program_environment()).to_string(),
            alias
        );

        let events = db.take_salsa_events();
        let definition = first_public_binding(&db, main, "value");
        if should_run {
            assert_function_query_was_run(&db, infer_definition_types, definition, &events);
        } else {
            assert_function_query_was_not_run(&db, infer_definition_types, definition, &events);
        }
    }
    Ok(())
}

#[test]
fn statement_call_index_survives_unrelated_revisions() -> anyhow::Result<()> {
    let mut db = setup_db();
    // Project files have LOW durability, unlike setup_db's search paths.
    db.files().try_add_root(
        &db,
        ruff_db::system::SystemPath::new("/src/project"),
        ruff_db::files::FileRootKind::Project,
    );
    let source = "def run(callback):\n    callback()\n";
    db.write_file("/src/project/target.py", source)?;
    let file = system_path_to_file(&db, "/src/project/target.py")?;
    semantic_index(&db, program_file(&db, file));

    db.synthetic_write(salsa::Durability::LOW);
    db.clear_salsa_events();
    semantic_index(&db, program_file(&db, file));
    let events = db.take_salsa_events();
    assert_function_query_was_not_run(&db, semantic_index, program_file(&db, file), &events);
    assert!(
        !events.iter().any(|event| matches!(
            event.kind,
            salsa::EventKind::DidValidateInternedValue { key, .. }
                if db.ingredient_debug_name(key.ingredient_index()) == "CallableAndCallExpr"
        )),
        "validating the semantic index depended on an interned call key"
    );

    db.write_file("/src/project/target.py", format!("{source}changed = 1\n"))?;
    semantic_index(&db, program_file(&db, file));
    let events = db.take_salsa_events();
    assert_function_query_was_run(&db, semantic_index, program_file(&db, file), &events);
    Ok(())
}

#[test]
fn declared_instance_attribute_avoids_inferring_method_assignments() -> anyhow::Result<()> {
    let mut db = setup_db();
    db.write_file("/src/dependency.py", "value = 42")?;
    db.write_dedented(
        "/src/model.py",
        r#"
        class Model:
            value: int

            def reset(self):
                from dependency import value
                self.value = value
        "#,
    )?;
    db.write_dedented(
        "/src/main.py",
        r#"
        from model import Model

        def read(model: Model):
            return model.value
        "#,
    )?;

    let dependency = system_path_to_file(&db, "/src/dependency.py")?;
    db.clear_salsa_events();
    assert_file_diagnostics(&db, "/src/main.py", &[]);
    let events = db.take_salsa_events();

    // The declaration determines the result. Looking up `Model.value` should not even
    // index modules that are only used by assignments to it in method bodies.
    assert_function_query_was_not_run(&db, semantic_index, program_file(&db, dependency), &events);

    Ok(())
}

#[test]
fn inherited_annotation_added_and_removed() -> anyhow::Result<()> {
    let mut db = setup_db();
    db.write_file(
        "/src/child.py",
        "from parent import Parent\nclass Child(Parent):\n    items = []\nitems = Child.items",
    )?;

    for (body, expected) in [
        ("pass", "list[Unknown]"),
        ("items: list[int]", "list[int]"),
        ("items: list[str]", "list[str]"),
        ("pass", "list[Unknown]"),
    ] {
        db.write_file("/src/parent.py", format!("class Parent: {body}"))?;
        let child = system_path_to_file(&db, "/src/child.py").unwrap();
        let items = global_symbol(&db, child, "items").place.expect_type();
        assert_eq!(
            items.display(&db, &db.program_environment()).to_string(),
            expected
        );
    }
    Ok(())
}

fn infer_class_body(db: &TestDb, path: &str, name: &str) {
    let file = program_file(db, system_path_to_file(db, path).unwrap());
    let module = parsed_module(db, file.python_file(db)).load(db);
    let scope = semantic_index(db, file)
        .scope_ids()
        .find(|scope| scope.name(db, &module) == name)
        .unwrap();
    infer_complete_scope_types(db, scope);
}

#[test]
fn recursive_inherited_annotation_after_looking_up_subclass_attribute() -> anyhow::Result<()> {
    let mut db = TestDbBuilder::new()
        .with_python_version(PythonVersion::PY312)
        .build()?;
    let path = "/src/main.py";
    db.write_dedented(
        path,
        r#"
        from typing import NamedTuple, Protocol, overload, reveal_type

        class Result:
            type Item = int

        class HasStrKind(Protocol):
            kind: type[str] | None

        class Base:
            kind: type["Selected.Item"] | None

        class Record(NamedTuple):
            item: "Selected.Item"

        @overload
        def choose[T: HasStrKind](cls: type[T]) -> type[T]: ...
        @overload
        def choose(cls: type[Base]) -> type[Result]: ...
        def choose(cls):
            return Result if issubclass(cls, Base) else cls

        class Child(Base, Record):
            kind = int
            Item = kind

        Selected = choose(Child)
        reveal_type(Selected)
        "#,
    )?;

    // Hovering over `kind` can start inference here, before we check the call to `choose`.
    infer_class_body(&db, path, "Child");
    assert_revealed_type(&db, path, "type[Result]");
    Ok(())
}

fn setup_recursive_inheritance() -> anyhow::Result<TestDb> {
    let mut db = TestDbBuilder::new()
        .with_python_version(PythonVersion::PY312)
        .build()?;
    db.write_dedented(
        "/src/choose.py",
        r#"
        from typing import Protocol, overload

        class Fallback:
            type Item = int

        class HasStr(Protocol):
            x: type[str]

        @overload
        def choose[T: HasStr](cls: type[T]) -> type[T]: ...
        @overload
        def choose(cls: type) -> type[Fallback]: ...
        def choose(cls):
            return cls if cls.x is str else Fallback
        "#,
    )?;
    Ok(db)
}

#[test]
fn recursive_inherited_annotation_after_editing_generic_base() -> anyhow::Result<()> {
    let mut db = setup_recursive_inheritance()?;
    let parent = "class Base[T]:\n    x: type[T]\n";
    let child = "/src/child.py";
    db.write_file("/src/parent.py", parent)?;
    db.write_dedented(
        child,
        r#"
        from typing import TypeAlias
        from choose import choose
        from parent import Base

        @choose
        class Child(Base["Selected.Item"]):
            y = 1
            x = str

        class Other(Child):
            x = str
            y = 1
            Item: TypeAlias = x

        Selected = choose(Other)
        "#,
    )?;

    // Hover over Child.x, edit the base, then hover over Other.y.
    infer_class_body(&db, child, "Child");
    db.write_file("/src/parent.py", format!("{parent}\n"))?;
    infer_class_body(&db, child, "Other");
    assert_file_diagnostics(&db, child, &[]);
    Ok(())
}

#[test]
fn recursive_inherited_annotation_with_multiple_assignments() -> anyhow::Result<()> {
    let mut db = setup_recursive_inheritance()?;
    let parent = indoc::indoc! {r#"
        from typing import TYPE_CHECKING
        if TYPE_CHECKING:
            from child import Selected

        class Base[T]: pass
        class OtherBase:
            x: "Selected.Item"
    "#};
    let child = "/src/child.py";
    db.write_file("/src/parent.py", parent)?;
    db.write_dedented(
        child,
        r#"
        from choose import choose
        from parent import Base, OtherBase

        class Child(Base["SelectedOther.Item"]):
            x = 0
            x = 1

        Selected = choose(Child)

        class Other(OtherBase):
            x = 1

        SelectedOther = choose(Other)
        attr = Child.x
        "#,
    )?;

    // Looking up `Child.x` uses the last assignment. Hovering in `Child` infers both.
    let file = system_path_to_file(&db, child)?;
    let attr = global_symbol(&db, file, "attr").place.expect_type();
    assert_eq!(
        attr.display(&db, &db.program_environment()).to_string(),
        "int"
    );
    db.write_file("/src/parent.py", format!("{parent}\n"))?;
    infer_class_body(&db, child, "Child");
    db.write_file(
        "/src/parent.py",
        parent.replace("x: \"Selected.Item\"", "pass"),
    )?;
    assert_file_diagnostics(&db, child, &[]);
    Ok(())
}

#[test]
fn inherited_class_defaults_avoid_inferring_instance_assignments() -> anyhow::Result<()> {
    let mut db = setup_db();
    db.write_file("/src/dependency.py", "value = 'updated'")?;
    db.write_dedented(
        "/src/bases.py",
        r#"
        class First:
            value: int = 0

        class Second:
            value: str = ""

            def reset(self):
                from dependency import value
                self.value = value
        "#,
    )?;
    db.write_dedented(
        "/src/main.py",
        r#"
        from bases import First, Second

        class Child(First, Second): ...
        "#,
    )?;

    let dependency = system_path_to_file(&db, "/src/dependency.py")?;
    db.clear_salsa_events();
    assert_file_diagnostics(
        &db,
        "/src/main.py",
        &["Incompatible inherited attribute `value`"],
    );
    let events = db.take_salsa_events();
    assert_function_query_was_not_run(&db, semantic_index, program_file(&db, dependency), &events);
    Ok(())
}

#[test]
fn dependency_implicit_instance_attribute() -> anyhow::Result<()> {
    fn x_rhs_expression(db: &TestDb) -> Expression<'_> {
        let file_main = system_path_to_file(db, "/src/main.py").unwrap();
        let ast = parsed_module(db, program_file(db, file_main).python_file(db)).load(db);
        // Get the second statement in `main.py` (x = …) and extract the expression
        // node on the right-hand side:
        let x_rhs_node = &ast.syntax().body[1].as_assign_stmt().unwrap().value;

        let index = semantic_index(db, program_file(db, file_main));
        index.expression(x_rhs_node.as_ref())
    }

    let mut db = setup_db();

    db.write_dedented(
        "/src/mod.py",
        r#"
        class C:
            def f(self):
                self.attr: int | None = None
        "#,
    )?;
    db.write_dedented(
        "/src/main.py",
        r#"
        from mod import C
        # multiple targets ensures RHS is a standalone expression, relied on by this test
        x = y = C().attr
        "#,
    )?;

    let file_main = system_path_to_file(&db, "/src/main.py").unwrap();
    let attr_ty = global_symbol(&db, file_main, "x").place.expect_type();
    assert_eq!(
        attr_ty.display(&db, &db.program_environment()).to_string(),
        "int | None"
    );

    // Change the type of `attr` to `str | None`; this should trigger the type of `x` to be re-inferred
    db.write_dedented(
        "/src/mod.py",
        r#"
        class C:
            def f(self):
                self.attr: str | None = None
        "#,
    )?;

    let events = {
        db.clear_salsa_events();
        let attr_ty = global_symbol(&db, file_main, "x").place.expect_type();
        assert_eq!(
            attr_ty.display(&db, &db.program_environment()).to_string(),
            "str | None"
        );
        db.take_salsa_events()
    };
    assert_function_query_was_run(
        &db,
        infer_expression_types_impl,
        InferExpression::Bare(x_rhs_expression(&db)),
        &events,
    );

    // Add a comment; this should not trigger the type of `x` to be re-inferred
    db.write_dedented(
        "/src/mod.py",
        r#"
        class C:
            def f(self):
                # a comment!
                self.attr: str | None = None
        "#,
    )?;

    let events = {
        db.clear_salsa_events();
        let attr_ty = global_symbol(&db, file_main, "x").place.expect_type();
        assert_eq!(
            attr_ty.display(&db, &db.program_environment()).to_string(),
            "str | None"
        );
        db.take_salsa_events()
    };

    assert_function_query_was_not_run(
        &db,
        infer_expression_types_impl,
        InferExpression::Bare(x_rhs_expression(&db)),
        &events,
    );

    Ok(())
}

/// This test verifies that changing a class's declaration in a non-meaningful way (e.g. by adding a comment)
/// doesn't trigger type inference for expressions that depend on the class's members.
#[test]
fn dependency_own_instance_member() -> anyhow::Result<()> {
    fn x_rhs_expression(db: &TestDb) -> Expression<'_> {
        let file_main = system_path_to_file(db, "/src/main.py").unwrap();
        let ast = parsed_module(db, program_file(db, file_main).python_file(db)).load(db);
        // Get the second statement in `main.py` (x = …) and extract the expression
        // node on the right-hand side:
        let x_rhs_node = &ast.syntax().body[1].as_assign_stmt().unwrap().value;

        let index = semantic_index(db, program_file(db, file_main));
        index.expression(x_rhs_node.as_ref())
    }

    let mut db = setup_db();

    db.write_dedented(
        "/src/mod.py",
        r#"
        class C:
            if random.choice([True, False]):
                attr: int = 42
            else:
                attr: None = None
        "#,
    )?;
    db.write_dedented(
        "/src/main.py",
        r#"
        from mod import C
        # multiple targets ensures RHS is a standalone expression, relied on by this test
        x = y = C().attr
        "#,
    )?;

    let file_main = system_path_to_file(&db, "/src/main.py").unwrap();
    let attr_ty = global_symbol(&db, file_main, "x").place.expect_type();
    assert_eq!(
        attr_ty.display(&db, &db.program_environment()).to_string(),
        "int | None"
    );

    // Change the type of `attr` to `str | None`; this should trigger the type of `x` to be re-inferred
    db.write_dedented(
        "/src/mod.py",
        r#"
        class C:
            if random.choice([True, False]):
                attr: str = "42"
            else:
                attr: None = None
        "#,
    )?;

    let events = {
        db.clear_salsa_events();
        let attr_ty = global_symbol(&db, file_main, "x").place.expect_type();
        assert_eq!(
            attr_ty.display(&db, &db.program_environment()).to_string(),
            "str | None"
        );
        db.take_salsa_events()
    };
    assert_function_query_was_run(
        &db,
        infer_expression_types_impl,
        InferExpression::Bare(x_rhs_expression(&db)),
        &events,
    );

    // Add a comment; this should not trigger the type of `x` to be re-inferred
    db.write_dedented(
        "/src/mod.py",
        r#"
        class C:
            # comment
            if random.choice([True, False]):
                attr: str = "42"
            else:
                attr: None = None
        "#,
    )?;

    let events = {
        db.clear_salsa_events();
        let attr_ty = global_symbol(&db, file_main, "x").place.expect_type();
        assert_eq!(
            attr_ty.display(&db, &db.program_environment()).to_string(),
            "str | None"
        );
        db.take_salsa_events()
    };

    assert_function_query_was_not_run(
        &db,
        infer_expression_types_impl,
        InferExpression::Bare(x_rhs_expression(&db)),
        &events,
    );

    Ok(())
}

#[test]
fn dependency_implicit_class_member() -> anyhow::Result<()> {
    fn x_rhs_expression(db: &TestDb) -> Expression<'_> {
        let file_main = system_path_to_file(db, "/src/main.py").unwrap();
        let ast = parsed_module(db, program_file(db, file_main).python_file(db)).load(db);
        // Get the third statement in `main.py` (x = …) and extract the expression
        // node on the right-hand side:
        let x_rhs_node = &ast.syntax().body[2].as_assign_stmt().unwrap().value;

        let index = semantic_index(db, program_file(db, file_main));
        index.expression(x_rhs_node.as_ref())
    }

    let mut db = setup_db();

    db.write_dedented(
        "/src/mod.py",
        r#"
        class C:
            def __init__(self):
                self.instance_attr: str = "24"

            @classmethod
            def method(cls):
                cls.class_attr: int = 42
        "#,
    )?;
    db.write_dedented(
        "/src/main.py",
        r#"
        from mod import C
        C.method()
        # multiple targets ensures RHS is a standalone expression, relied on by this test
        x = y = C().class_attr
        "#,
    )?;

    let file_main = system_path_to_file(&db, "/src/main.py").unwrap();
    let attr_ty = global_symbol(&db, file_main, "x").place.expect_type();
    assert_eq!(
        attr_ty.display(&db, &db.program_environment()).to_string(),
        "int"
    );

    // Change the type of `class_attr` to `str`; this should trigger the type of `x` to be re-inferred
    db.write_dedented(
        "/src/mod.py",
        r#"
        class C:
            def __init__(self):
                self.instance_attr: str = "24"

            @classmethod
            def method(cls):
                cls.class_attr: str = "42"
        "#,
    )?;

    let events = {
        db.clear_salsa_events();
        let attr_ty = global_symbol(&db, file_main, "x").place.expect_type();
        assert_eq!(
            attr_ty.display(&db, &db.program_environment()).to_string(),
            "str"
        );
        db.take_salsa_events()
    };
    assert_function_query_was_run(
        &db,
        infer_expression_types_impl,
        InferExpression::Bare(x_rhs_expression(&db)),
        &events,
    );

    // Add a comment; this should not trigger the type of `x` to be re-inferred
    db.write_dedented(
        "/src/mod.py",
        r#"
        class C:
            def __init__(self):
                self.instance_attr: str = "24"

            @classmethod
            def method(cls):
                # comment
                cls.class_attr: str = "42"
        "#,
    )?;

    let events = {
        db.clear_salsa_events();
        let attr_ty = global_symbol(&db, file_main, "x").place.expect_type();
        assert_eq!(
            attr_ty.display(&db, &db.program_environment()).to_string(),
            "str"
        );
        db.take_salsa_events()
    };

    assert_function_query_was_not_run(
        &db,
        infer_expression_types_impl,
        InferExpression::Bare(x_rhs_expression(&db)),
        &events,
    );

    Ok(())
}

/// Inferring the result of a call-expression shouldn't need to re-run after
/// a trivial change to the function's file (e.g. by adding a docstring to the function).
#[test]
fn call_type_doesnt_rerun_when_only_callee_changed() -> anyhow::Result<()> {
    let mut db = setup_db();

    db.write_dedented(
        "src/foo.py",
        r#"
        def foo() -> int:
            return 5
    "#,
    )?;
    db.write_dedented(
        "src/bar.py",
        r#"
        from foo import foo

        # multiple targets ensures RHS is a standalone expression, relied on by this test
        a = b = foo()
        "#,
    )?;

    let bar = system_path_to_file(&db, "src/bar.py")?;
    let a = global_symbol(&db, bar, "a").place;

    assert_eq!(
        a.expect_type(),
        KnownClass::Int.to_instance(&db, &db.program_environment())
    );
    let events = db.take_salsa_events();

    let module = parsed_module(&db, program_file(&db, bar).python_file(&db)).load(&db);
    let call = &*module.syntax().body[1].as_assign_stmt().unwrap().value;
    let foo_call = semantic_index(&db, program_file(&db, bar)).expression(call);

    assert_function_query_was_run(
        &db,
        infer_expression_types_impl,
        InferExpression::Bare(foo_call),
        &events,
    );

    // Add a docstring to foo to trigger a re-run.
    // The bar-call site of foo should not be re-run because of that
    db.write_dedented(
        "src/foo.py",
        r#"
        def foo() -> int:
            "Computes a value"
            return 5
        "#,
    )?;
    db.clear_salsa_events();

    let a = global_symbol(&db, bar, "a").place;

    assert_eq!(
        a.expect_type(),
        KnownClass::Int.to_instance(&db, &db.program_environment())
    );
    let events = db.take_salsa_events();

    let module = parsed_module(&db, program_file(&db, bar).python_file(&db)).load(&db);
    let call = &*module.syntax().body[1].as_assign_stmt().unwrap().value;
    let foo_call = semantic_index(&db, program_file(&db, bar)).expression(call);

    assert_function_query_was_not_run(
        &db,
        infer_expression_types_impl,
        InferExpression::Bare(foo_call),
        &events,
    );

    Ok(())
}
