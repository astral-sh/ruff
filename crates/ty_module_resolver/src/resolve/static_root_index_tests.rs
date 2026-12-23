use ruff_db::Db as _;
use ruff_db::files::{FilePath, system_path_to_file};
use ruff_db::system::{DbWithWritableSystem as _, SystemPathBuf};
use ruff_db::testing::assert_function_query_was_not_run;
use ruff_python_ast::PythonVersion;

use crate::db::tests::TestDb;
use crate::module_name::ModuleName;
use crate::resolve::{
    ModuleNameIngredient, ModuleResolveMode, resolve_module_query, static_search_path_index,
};
use crate::settings::SearchPathSettings;
use crate::strategy::FallibleStrategy;
use crate::testing::{MockedTypeshed, TestCase, TestCaseBuilder};

fn resolve_file_path(db: &TestDb, name: &str, mode: ModuleResolveMode) -> Option<FilePath> {
    let key = ModuleNameIngredient::new(
        db,
        ModuleName::new(name).unwrap(),
        mode,
        db.resolver_environment(),
    );
    resolve_module_query(db, key)?
        .file(db)
        .map(|f| f.path(db).clone())
}

#[test]
fn multi_extra_path_indexing_covers_modules_packages_namespaces_and_stubs() {
    let TestCase { db, .. } = TestCaseBuilder::new()
        .with_vendored_typeshed()
        .with_python_version(PythonVersion::PY312)
        .with_extra_path(
            "/extra/p0",
            &[
                ("pkg/__init__.py", ""),
                ("ns/a.py", ""),
                ("dup.py", ""),
                ("dup.pyi", ""),
                ("README.md", ""),
                ("bad-name.py", ""),
                ("fake-stubs", ""),
            ],
        )
        .with_extra_path(
            "/extra/p1",
            &[
                ("ns/b.py", ""),
                ("only_stub.pyi", ""),
                ("overridden-stubs/__init__.pyi", ""),
                ("overridden-stubs/sub.pyi", ""),
            ],
        )
        .with_extra_path(
            "/extra/p2",
            &[
                ("pkg/mod.py", ""),
                ("overridden/__init__.py", ""),
                ("overridden/sub.py", ""),
                ("sys.py", ""),
            ],
        )
        .with_src_files(&[("first_party.py", ""), ("ns/c.py", "")])
        .build();

    assert_eq!(
        resolve_file_path(&db, "pkg", ModuleResolveMode::Typing),
        Some(FilePath::system("/extra/p0/pkg/__init__.py"))
    );
    assert_eq!(
        resolve_file_path(&db, "pkg.mod", ModuleResolveMode::Typing),
        None
    );

    for (module, expected) in [
        ("ns.a", "/extra/p0/ns/a.py"),
        ("ns.b", "/extra/p1/ns/b.py"),
        ("ns.c", "/src/ns/c.py"),
    ] {
        for mode in [ModuleResolveMode::Typing, ModuleResolveMode::Runtime] {
            assert_eq!(
                resolve_file_path(&db, module, mode),
                Some(FilePath::system(expected)),
                "mode={mode:?}, module={module}"
            );
        }
    }

    assert_eq!(
        resolve_file_path(&db, "dup", ModuleResolveMode::Typing),
        Some(FilePath::system("/extra/p0/dup.pyi"))
    );
    assert_eq!(
        resolve_file_path(&db, "dup", ModuleResolveMode::Runtime),
        Some(FilePath::system("/extra/p0/dup.py"))
    );

    assert_eq!(
        resolve_file_path(&db, "only_stub", ModuleResolveMode::Typing),
        Some(FilePath::system("/extra/p1/only_stub.pyi"))
    );
    assert_eq!(
        resolve_file_path(&db, "only_stub", ModuleResolveMode::Runtime),
        None
    );

    assert_eq!(
        resolve_file_path(&db, "overridden.sub", ModuleResolveMode::Typing),
        Some(FilePath::system("/extra/p1/overridden-stubs/sub.pyi"))
    );
    assert_eq!(
        resolve_file_path(&db, "overridden.sub", ModuleResolveMode::Runtime),
        Some(FilePath::system("/extra/p2/overridden/sub.py"))
    );

    assert_eq!(
        resolve_file_path(&db, "first_party", ModuleResolveMode::Typing),
        Some(FilePath::system("/src/first_party.py"))
    );

    // Non-shadowable stdlib module must ignore `/extra/p2/sys.py`.
    let sys_module = crate::resolve_module_confident(
        &db,
        db.resolver_environment(),
        &ModuleName::new_static("sys").unwrap(),
    )
    .unwrap();
    assert!(sys_module.file(&db).unwrap().path(&db).is_vendored_path());

    assert_eq!(
        resolve_file_path(&db, "missing_mod", ModuleResolveMode::Typing),
        None
    );
}

#[test]
fn indexed_static_paths_invalidate_on_file_add_and_skip_rescanning() -> anyhow::Result<()> {
    let TestCase { mut db, .. } = TestCaseBuilder::new()
        .with_vendored_typeshed()
        .with_extra_path("/extra/p0", &[("alpha.py", "")])
        .with_extra_path("/extra/p1", &[("beta.py", "")])
        .with_extra_path("/extra/p2", &[("gamma.py", "")])
        .with_src_files(&[("app.py", "")])
        .build();

    assert_eq!(
        resolve_file_path(&db, "alpha", ModuleResolveMode::Typing),
        Some(FilePath::system("/extra/p0/alpha.py"))
    );

    db.clear_salsa_events();
    assert_eq!(
        resolve_file_path(&db, "beta", ModuleResolveMode::Typing),
        Some(FilePath::system("/extra/p1/beta.py"))
    );
    assert_eq!(
        resolve_file_path(&db, "nonexistent.child", ModuleResolveMode::Typing),
        None
    );
    let events = db.take_salsa_events();
    assert_function_query_was_not_run(
        &db,
        static_search_path_index,
        db.resolver_environment(),
        &events,
    );
    let executed_queries: Vec<String> = events
        .into_iter()
        .filter_map(|event| match event.kind {
            salsa::EventKind::WillExecute { database_key } => Some(format!("{database_key:?}")),
            _ => None,
        })
        .collect();
    assert!(
        !executed_queries
            .iter()
            .any(|name| name.contains("directory_listing_query")),
        "distinct queries should not re-run directory_listing_query: {executed_queries:?}"
    );

    // Adding a new file to an extra path invalidates the index and resolves immediately.
    let late_path = SystemPathBuf::from("/extra/p1/late_added.py");
    db.write_file(&late_path, "x = 1")?;
    assert_eq!(
        resolve_file_path(&db, "late_added", ModuleResolveMode::Typing),
        Some(FilePath::from(late_path))
    );

    Ok(())
}

#[test]
fn shadowed_stdlib_preserves_dynamic_stub_package_ordering_with_static_index() {
    const TYPESHED: MockedTypeshed = MockedTypeshed {
        versions: "",
        stdlib_files: &[],
    };

    let TestCase {
        mut db,
        src,
        stdlib,
        site_packages,
        ..
    } = TestCaseBuilder::new()
        .with_mocked_typeshed(TYPESHED)
        .with_src_files(&[("foo/__init__.py", "")])
        .with_site_packages_files(&[("foo-stubs/__init__.pyi", "")])
        .build();

    let extra = SystemPathBuf::from("/extra/p0");
    db.write_file(extra.join("other.py"), "").unwrap();

    // Placing `stdlib` in `extra_paths` shadows stdlib (`stdlib_path = None`) while `static_paths.len() >= 2`.
    let custom_typeshed = stdlib.parent().unwrap().to_path_buf();
    db.set_search_paths(
        SearchPathSettings {
            extra_paths: vec![extra, stdlib],
            src_roots: vec![src],
            custom_typeshed: Some(custom_typeshed),
            site_packages_paths: vec![site_packages.clone()],
            ..SearchPathSettings::empty()
        }
        .to_search_paths(db.system(), db.vendored(), &FallibleStrategy)
        .expect("valid search path settings"),
    );

    let foo = crate::resolve_module_confident(
        &db,
        db.resolver_environment(),
        &ModuleName::new_static("foo").unwrap(),
    )
    .unwrap();
    assert_eq!(
        Ok(foo.file(&db).unwrap()),
        system_path_to_file(&db, site_packages.join("foo-stubs/__init__.pyi"))
    );
}

#[test]
fn single_static_path_skips_static_root_index() {
    let TestCase { mut db, .. } = TestCaseBuilder::new()
        .with_vendored_typeshed()
        .with_src_files(&[("foo.py", ""), ("bar/baz.py", "")])
        .build();

    db.clear_salsa_events();
    assert_eq!(
        resolve_file_path(&db, "foo", ModuleResolveMode::Typing),
        Some(FilePath::system("/src/foo.py"))
    );
    assert_eq!(
        resolve_file_path(&db, "bar.baz", ModuleResolveMode::Runtime),
        Some(FilePath::system("/src/bar/baz.py"))
    );
    let events = db.take_salsa_events();
    assert_function_query_was_not_run(
        &db,
        static_search_path_index,
        db.resolver_environment(),
        &events,
    );
}
