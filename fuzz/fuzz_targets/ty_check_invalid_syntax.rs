//! Fuzzer harness that runs the type checker to catch for panics for source code containing
//! syntax errors.

#![no_main]

use std::sync::{Mutex, OnceLock};

use libfuzzer_sys::{Corpus, fuzz_target};

use ruff_db::files::system_path_to_file;
use ruff_db::system::{DbWithTestSystem, DbWithWritableSystem as _, SystemPathBuf, TestSystem};
use ruff_python_parser::{Mode, ParseOptions, parse_unchecked};
use ty_module_resolver::SearchPathSettings;
use ty_python_core::program::{FallibleStrategy, ProgramSettings};
use ty_python_semantic::types::check_types;

/// Database that can be used for testing.
///
/// Uses an in memory filesystem and it stubs out the vendored files by default.
#[salsa::db]
#[derive(Clone)]
struct TestDb {
    base: ty_python_semantic::Db,
}

impl TestDb {
    fn new() -> Self {
        let vendored = ty_vendored::file_system().clone();
        let program_settings = ProgramSettings::empty(&vendored);
        let mut db = Self {
            base: ty_python_semantic::Db::for_tests(
                ruff_db::Db::new(
                    salsa::Storage::new(Some(Box::new({
                        move |event| {
                            tracing::trace!("event: {:?}", event);
                        }
                    }))),
                    TestSystem::default(),
                    vendored,
                ),
                program_settings,
            ),
        };

        let src_root = SystemPathBuf::from("/src");
        db.memory_file_system()
            .create_directory_all(&src_root)
            .unwrap();

        let search_paths = SearchPathSettings::new(vec![src_root])
            .to_search_paths(db.system(), db.vendored(), &FallibleStrategy)
            .expect("Valid search path settings");
        search_paths.try_register_static_roots(&db);
        let mut settings = db.program_settings().clone();
        settings.search_paths = search_paths;
        db.set_program_settings(settings);

        db
    }
}

impl DbWithTestSystem for TestDb {}

static TEST_DB: OnceLock<Mutex<TestDb>> = OnceLock::new();

fn do_fuzz(case: &[u8]) -> Corpus {
    let Ok(code) = std::str::from_utf8(case) else {
        return Corpus::Reject;
    };

    let parsed = parse_unchecked(code, ParseOptions::from(Mode::Module));
    if parsed.has_valid_syntax() {
        return Corpus::Reject;
    }

    let mut db = TEST_DB
        .get_or_init(|| Mutex::new(TestDb::new()))
        .lock()
        .unwrap();

    for path in &["/src/a.py", "/src/a.pyi"] {
        db.write_file(path, code).unwrap();
        let file = system_path_to_file(&*db, path).unwrap();
        check_types(&*db, db.program_file(file));
        db.memory_file_system().remove_file(path).unwrap();
        file.sync(&mut *db);
    }

    Corpus::Keep
}

fuzz_target!(|case: &[u8]| -> Corpus { do_fuzz(case) });
