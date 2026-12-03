//! Fuzzer harness that runs the type checker to catch for panics for source code containing
//! syntax errors.

#![no_main]

use ruff_db::QueryDb;
use std::sync::{Arc, Mutex, OnceLock};

use libfuzzer_sys::{Corpus, fuzz_target};

use ruff_db::Db as SourceDb;
use ruff_db::diagnostic::Diagnostic;
use ruff_db::files::{File, Files, system_path_to_file};
use ruff_db::system::{
    DbWithTestSystem, DbWithWritableSystem as _, System, SystemPathBuf, TestSystem,
};
use ruff_db::vendored::VendoredFileSystem;
use ruff_python_parser::{Mode, ParseOptions, parse_unchecked};
use ty_module_resolver::{Db as ModuleResolverDb, SearchPathSettings};
use ty_python_core::program::{FallibleStrategy, ProgramSettings};
use ty_python_core::{Db as _, ProgramFile, TestProgramDb};
use ty_python_semantic::dependency::DependencyMetadata;
use ty_python_semantic::lint::LintRegistry;
use ty_python_semantic::types::check_types;
use ty_python_semantic::{
    AnalysisSettings, Db as SemanticDb, PythonVersionWithSource, default_lint_registry,
    lint::RuleSelection,
};

/// Database that can be used for testing.
///
/// Uses an in memory filesystem and it stubs out the vendored files by default.
#[salsa::db]
#[derive(Clone, ref_cast::RefCast)]
struct TestDb {
    db: QueryDb,
}
#[derive(Clone)]
struct TestDbState {
    files: Files,
    system: TestSystem,
    vendored: VendoredFileSystem,
    rule_selection: Arc<RuleSelection>,
    analysis_settings: Arc<AnalysisSettings>,
    program_settings: ProgramSettings,
}
ruff_db::query_database!(
    TestDb,
    TestDbState,
    core = ty_python_core::Db,
    semantic = ty_python_semantic::Db,
    test_program = TestProgramDb
);

impl TestDb {
    fn new() -> Self {
        let vendored = ty_vendored::file_system().clone();
        let program_settings = ProgramSettings::empty(&vendored);
        let mut db = Self::from_state(
            salsa::Storage::new(Some(Box::new({
                move |event| {
                    tracing::trace!("event: {:?}", event);
                }
            }))),
            TestDbState {
                system: TestSystem::default(),
                vendored,
                files: Files::default(),
                rule_selection: RuleSelection::from_registry(default_lint_registry()).into(),
                analysis_settings: AnalysisSettings::default().into(),
                program_settings,
            },
        );

        let src_root = SystemPathBuf::from("/src");
        db.memory_file_system()
            .create_directory_all(&src_root)
            .unwrap();

        let search_paths = SearchPathSettings::new(vec![src_root])
            .to_search_paths(db.system(), db.vendored(), &FallibleStrategy)
            .expect("Valid search path settings");
        search_paths.try_register_static_roots(&db);
        db.data_mut().program_settings.search_paths = search_paths;

        db
    }
}

impl SourceDb for TestDb {
    fn vendored(&self) -> &VendoredFileSystem {
        &self.data().vendored
    }

    fn system(&self) -> &dyn System {
        &self.data().system
    }

    fn files(&self) -> &Files {
        &self.data().files
    }
}

impl DbWithTestSystem for TestDb {
    fn test_system(&self) -> &TestSystem {
        &self.data().system
    }

    fn test_system_mut(&mut self) -> &mut TestSystem {
        &mut self.data_mut().system
    }
}

impl ModuleResolverDb for TestDb {}

impl ty_python_core::Db for TestDb {
    fn should_check_file(&self, file: File) -> bool {
        !file.path(self).is_vendored_path()
    }
}

impl SemanticDb for TestDb {
    fn check_file(&self, file: File) -> Vec<Diagnostic> {
        if self.should_check_file(file) {
            ty_python_semantic::check_file_unwrap(self, self.program_file(file))
        } else {
            Vec::new()
        }
    }

    fn program_file(&self, file: File) -> ProgramFile<'_> {
        self.program().program_file(self, file)
    }

    fn python_version_with_source(&self, _file: File) -> &PythonVersionWithSource {
        &self.data().program_settings.python_version
    }

    fn rule_selection(&self, _file: File) -> &RuleSelection {
        &self.data().rule_selection
    }

    fn analysis_settings(&self, _file: File) -> &AnalysisSettings {
        &self.data().analysis_settings
    }

    fn dependency_metadata(&self, _file: File) -> Option<&DependencyMetadata> {
        None
    }

    fn lint_registry(&self) -> &LintRegistry {
        default_lint_registry()
    }

    fn verbose(&self) -> bool {
        false
    }

    fn is_open_file(&self, _file: File) -> bool {
        false
    }
}

impl TestProgramDb for TestDb {
    fn program_settings(&self) -> &ProgramSettings {
        &self.data().program_settings
    }
}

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
