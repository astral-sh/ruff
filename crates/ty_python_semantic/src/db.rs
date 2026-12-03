use crate::dependency::DependencyMetadata;
use crate::lint::{LintRegistry, RuleSelection};
use crate::{AnalysisSettings, PythonVersionWithSource};
use ruff_db::diagnostic::Diagnostic;
use ruff_db::files::File;
use ty_python_core::{Db as PythonCoreDb, ProgramFile};

/// Database giving access to semantic information about a Python program.
pub trait Db: PythonCoreDb {
    fn check_file(&self, file: File) -> Vec<Diagnostic>;

    /// Returns the program file for `file`.
    fn program_file(&self, file: File) -> ProgramFile<'_>;

    /// Returns the Python version and its configuration source for `file`.
    fn python_version_with_source(&self, file: File) -> &PythonVersionWithSource;

    /// Resolves the rule selection for a given file.
    fn rule_selection(&self, file: File) -> &RuleSelection;

    fn lint_registry(&self) -> &LintRegistry;

    fn analysis_settings(&self, file: File) -> &AnalysisSettings;

    /// Returns the package manager's dependency information for this file.
    fn dependency_metadata(&self, file: File) -> Option<&DependencyMetadata>;

    /// Whether ty is running with logging verbosity INFO or higher (`-v` or more).
    fn verbose(&self) -> bool;

    /// Returns `true` if `file` is open in the editor.
    ///
    /// Expected types for string-literal completions are only collected for open files.
    fn is_open_file(&self, file: File) -> bool;
}

impl Db for ruff_db::QueryDb {
    fn check_file(&self, file: File) -> Vec<Diagnostic> {
        self.view::<dyn Db>(|v| v.semantic).check_file(file)
    }
    fn program_file(&self, file: File) -> ProgramFile<'_> {
        self.view::<dyn Db>(|v| v.semantic).program_file(file)
    }
    fn python_version_with_source(&self, file: File) -> &PythonVersionWithSource {
        self.view::<dyn Db>(|v| v.semantic)
            .python_version_with_source(file)
    }
    fn rule_selection(&self, file: File) -> &RuleSelection {
        self.view::<dyn Db>(|v| v.semantic).rule_selection(file)
    }
    fn lint_registry(&self) -> &LintRegistry {
        self.view::<dyn Db>(|v| v.semantic).lint_registry()
    }
    fn analysis_settings(&self, file: File) -> &AnalysisSettings {
        self.view::<dyn Db>(|v| v.semantic).analysis_settings(file)
    }
    fn dependency_metadata(&self, file: File) -> Option<&DependencyMetadata> {
        self.view::<dyn Db>(|v| v.semantic)
            .dependency_metadata(file)
    }
    fn verbose(&self) -> bool {
        self.view::<dyn Db>(|v| v.semantic).verbose()
    }
    fn is_open_file(&self, file: File) -> bool {
        self.view::<dyn Db>(|v| v.semantic).is_open_file(file)
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    use std::sync::{Arc, Mutex};

    use anyhow::Context;
    use ty_python_core::platform::PythonPlatform;

    use crate::{ProgramEnvironment, check_file_unwrap, default_lint_registry};
    use ruff_db::Db as SourceDb;
    use ruff_db::files::Files;
    use ruff_db::system::{
        DbWithTestSystem, DbWithWritableSystem as _, System, SystemPath, SystemPathBuf, TestSystem,
    };
    use ruff_db::vendored::VendoredFileSystem;
    use ruff_python_ast::PythonVersion;
    use ty_module_resolver::{Db as ModuleResolverDb, SearchPathSettings};
    use ty_python_core::TestProgramDb;
    use ty_python_core::program::{FallibleStrategy, ProgramSettings};
    use ty_site_packages::{PythonVersionSource, PythonVersionWithSource};

    type Events = Arc<Mutex<Vec<salsa::Event>>>;

    #[salsa::db]
    #[derive(Clone, ref_cast::RefCast)]
    pub(crate) struct TestDb {
        db: ruff_db::QueryDb,
    }
    #[derive(Clone)]
    struct TestDbState {
        files: Files,
        system: TestSystem,
        vendored: VendoredFileSystem,
        events: Events,
        rule_selection: Arc<RuleSelection>,
        analysis_settings: Arc<AnalysisSettings>,
        open_files: rustc_hash::FxHashSet<File>,
        program_settings: ProgramSettings,
    }
    ruff_db::query_database!(
        TestDb,
        TestDbState,
        core = ty_python_core::Db,
        semantic = crate::Db,
        test_program = TestProgramDb
    );

    impl TestDb {
        fn new() -> Self {
            let events = Events::default();
            let vendored = ty_vendored::file_system().clone();
            let program_settings = ProgramSettings::empty(&vendored);
            Self::from_state(
                salsa::Storage::new(Some(Box::new({
                    let events = events.clone();
                    move |event| {
                        tracing::trace!("event: {event:?}");
                        let mut events = events.lock().unwrap();
                        events.push(event);
                    }
                }))),
                TestDbState {
                    system: TestSystem::default(),
                    vendored,
                    events,
                    files: Files::default(),
                    rule_selection: Arc::new(RuleSelection::from_registry(default_lint_registry())),
                    analysis_settings: AnalysisSettings::default().into(),
                    open_files: rustc_hash::FxHashSet::default(),
                    program_settings,
                },
            )
        }

        pub(crate) fn python_version(&self) -> PythonVersion {
            self.program().python_version(self)
        }

        pub(crate) fn program_environment(&self) -> ProgramEnvironment<'_> {
            ProgramEnvironment::from_program(self.program())
        }

        /// Marks `file` as open in the editor.
        ///
        /// This is untracked state: open a file before running any queries.
        pub(crate) fn open_file(&mut self, file: File) {
            self.data_mut().open_files.insert(file);
        }

        /// Takes the salsa events.
        pub(crate) fn take_salsa_events(&mut self) -> Vec<salsa::Event> {
            let mut events = self.data().events.lock().unwrap();

            std::mem::take(&mut *events)
        }

        /// Clears the salsa events.
        ///
        /// ## Panics
        /// If there are any pending salsa snapshots.
        pub(crate) fn clear_salsa_events(&mut self) {
            self.take_salsa_events();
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

    impl ty_python_core::Db for TestDb {
        fn should_check_file(&self, file: File) -> bool {
            !file.path(self).is_vendored_path()
        }
    }

    impl TestProgramDb for TestDb {
        fn program_settings(&self) -> &ProgramSettings {
            &self.data().program_settings
        }
    }

    impl Db for TestDb {
        fn check_file(&self, file: File) -> Vec<Diagnostic> {
            if !self.should_check_file(file) {
                return Vec::new();
            }

            check_file_unwrap(self, self.program_file(file))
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

        fn lint_registry(&self) -> &LintRegistry {
            default_lint_registry()
        }

        fn analysis_settings(&self, _file: File) -> &AnalysisSettings {
            &self.data().analysis_settings
        }

        fn dependency_metadata(&self, _file: File) -> Option<&DependencyMetadata> {
            None
        }

        fn verbose(&self) -> bool {
            false
        }

        fn is_open_file(&self, file: File) -> bool {
            self.data().open_files.contains(&file)
        }
    }

    impl ModuleResolverDb for TestDb {}

    pub(crate) struct TestDbBuilder<'a> {
        /// Target Python version
        python_version: PythonVersion,
        /// Target Python platform
        python_platform: PythonPlatform,
        /// Roots containing first-party modules.
        src_roots: Vec<SystemPathBuf>,
        /// Path and content pairs for files that should be present
        files: Vec<(&'a str, &'a str)>,
        /// Whether module resolution should include packages from the synthetic virtual environment.
        third_party_packages: bool,
        rule_selection: Option<RuleSelection>,
    }

    impl<'a> TestDbBuilder<'a> {
        pub(crate) fn new() -> Self {
            Self {
                python_version: PythonVersion::default(),
                python_platform: PythonPlatform::default(),
                src_roots: vec![SystemPathBuf::from("/src")],
                files: vec![],
                third_party_packages: false,
                rule_selection: None,
            }
        }

        pub(crate) fn with_python_version(mut self, version: PythonVersion) -> Self {
            self.python_version = version;
            self
        }

        pub(crate) fn with_python_platform(mut self, platform: PythonPlatform) -> Self {
            self.python_platform = platform;
            self
        }

        pub(crate) fn with_src_roots(mut self, src_roots: Vec<SystemPathBuf>) -> Self {
            self.src_roots = src_roots;
            self
        }

        pub(crate) fn with_rule_selection(mut self, selection: RuleSelection) -> Self {
            self.rule_selection = Some(selection);
            self
        }

        pub(crate) fn with_file(
            mut self,
            path: &'a (impl AsRef<SystemPath> + ?Sized),
            content: &'a str,
        ) -> Self {
            self.files.push((path.as_ref().as_str(), content));
            self
        }

        /// Makes packages installed in the synthetic virtual environment available for imports.
        ///
        /// Files under `/.venv/lib/python3.13/site-packages` are treated as third-party modules,
        /// mirroring the import roots discovered from a project's configured Python environment.
        pub(crate) fn with_third_party_packages(mut self) -> Self {
            self.third_party_packages = true;
            self
        }

        pub(crate) fn build(self) -> anyhow::Result<TestDb> {
            let mut db = TestDb::new();

            if let Some(selection) = self.rule_selection {
                db.data_mut().rule_selection = Arc::new(selection);
            }

            for src_root in &self.src_roots {
                db.memory_file_system().create_directory_all(src_root)?;
            }

            let site_packages = SystemPathBuf::from("/.venv/lib/python3.13/site-packages");
            if self.third_party_packages {
                db.memory_file_system()
                    .create_directory_all(&site_packages)?;
            }

            db.write_files(self.files)
                .context("Failed to write test files")?;

            let search_path_settings = if self.third_party_packages {
                SearchPathSettings {
                    src_roots: self.src_roots,
                    site_packages_paths: vec![site_packages],
                    ..SearchPathSettings::empty()
                }
            } else {
                SearchPathSettings::new(self.src_roots)
            };

            let program_settings = ProgramSettings {
                python_environment: Ok(None),
                python_version: PythonVersionWithSource {
                    version: self.python_version,
                    source: PythonVersionSource::default(),
                },
                python_platform: self.python_platform,
                search_paths: search_path_settings
                    .to_search_paths(db.system(), db.vendored(), &FallibleStrategy)
                    .context("Invalid search path settings")?,
            };
            program_settings.search_paths.try_register_static_roots(&db);
            db.data_mut().program_settings = program_settings;

            Ok(db)
        }
    }

    pub(crate) fn setup_db() -> TestDb {
        TestDbBuilder::new().build().expect("valid TestDb setup")
    }
}
