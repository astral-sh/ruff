use crate::dependency::DependencyMetadata;
use crate::lint::{LintRegistry, RuleSelection};
use crate::{AnalysisSettings, PythonVersionWithSource};
#[cfg(any(test, feature = "testing"))]
use ruff_db::diagnostic::Diagnostic;
use ruff_db::files::File;
use ty_python_core::{Db as PythonCoreDb, ProgramFile};

/// Database giving access to semantic information about a Python program.
#[salsa::db]
#[derive(Clone)]
pub struct Db {
    core: PythonCoreDb,
    configuration: &'static dyn FileConfiguration,
    registry: &'static LintRegistry,
    verbosity: Verbosity,
}

/// Resolves per-file configuration (e.g. inline scripts and project overrides).
/// Implementations read their inputs through the semantic database.
pub trait FileConfiguration: Sync + std::panic::RefUnwindSafe {
    fn program_file<'db>(&self, db: &'db Db, file: File) -> ProgramFile<'db>;
    fn python_version_with_source<'db>(
        &self,
        db: &'db Db,
        file: File,
    ) -> &'db PythonVersionWithSource;
    fn analysis_options<'db>(
        &self,
        db: &'db Db,
        file: File,
    ) -> (&'db RuleSelection, &'db AnalysisSettings);
    fn dependency_metadata<'db>(&self, db: &'db Db, file: File) -> Option<&'db DependencyMetadata>;
}

#[salsa::input(heap_size=ruff_memory_usage::heap_size)]
struct Verbosity {
    #[returns(copy)]
    enabled: bool,
}

impl Db {
    pub fn new(
        core: PythonCoreDb,
        configuration: &'static dyn FileConfiguration,
        registry: &'static LintRegistry,
    ) -> Self {
        let verbosity = Verbosity::builder(false)
            .durability(salsa::Durability::MEDIUM)
            .new(&core);
        Self {
            core,
            configuration,
            registry,
            verbosity,
        }
    }

    pub fn program_file(&self, file: File) -> ProgramFile<'_> {
        self.configuration.program_file(self, file)
    }

    pub fn python_version_with_source(&self, file: File) -> &PythonVersionWithSource {
        self.configuration.python_version_with_source(self, file)
    }

    pub(crate) fn rule_selection(&self, file: File) -> &RuleSelection {
        self.configuration.analysis_options(self, file).0
    }

    pub(crate) fn analysis_settings(&self, file: File) -> &AnalysisSettings {
        self.configuration.analysis_options(self, file).1
    }

    pub fn dependency_metadata(&self, file: File) -> Option<&DependencyMetadata> {
        self.configuration.dependency_metadata(self, file)
    }

    pub fn lint_registry(&self) -> &LintRegistry {
        self.registry
    }

    pub(crate) fn verbose(&self) -> bool {
        self.verbosity.enabled(self)
    }

    pub fn set_verbose(&mut self, verbose: bool) {
        use salsa::Setter;
        if self.verbose() != verbose {
            self.verbosity.set_enabled(self).to(verbose);
        }
    }

    pub fn freeze_verbosity(&mut self) {
        use salsa::Setter;
        let verbose = self.verbose();
        self.verbosity
            .set_enabled(self)
            .with_durability(salsa::Durability::NEVER_CHANGE)
            .to(verbose);
    }

    pub fn forget_storage_on_exit(self) {
        self.core.forget_storage_on_exit();
    }
}

#[cfg(any(test, feature = "testing"))]
mod standalone {
    use super::{
        AnalysisSettings, Db, DependencyMetadata, Diagnostic, File, FileConfiguration, ProgramFile,
        PythonCoreDb, PythonVersionWithSource, RuleSelection,
    };

    #[salsa::input(singleton)]
    struct Settings {
        #[returns(ref)]
        rules: RuleSelection,
        #[returns(ref)]
        analysis: AnalysisSettings,
    }
    struct Configuration;
    impl FileConfiguration for Configuration {
        fn program_file<'db>(&self, db: &'db Db, file: File) -> ProgramFile<'db> {
            db.program().program_file(db, file)
        }

        fn python_version_with_source<'db>(
            &self,
            db: &'db Db,
            _: File,
        ) -> &'db PythonVersionWithSource {
            &db.program_settings().python_version
        }

        fn analysis_options<'db>(
            &self,
            db: &'db Db,
            _: File,
        ) -> (&'db RuleSelection, &'db AnalysisSettings) {
            let settings = Settings::get(db);
            (settings.rules(db), settings.analysis(db))
        }

        fn dependency_metadata<'db>(&self, _: &'db Db, _: File) -> Option<&'db DependencyMetadata> {
            None
        }
    }
    impl Db {
        pub fn for_tests(
            source: ruff_db::Db,
            program_settings: ty_python_core::program::ProgramSettings,
        ) -> Self {
            let core = PythonCoreDb::for_tests(source, program_settings);
            let registry = crate::default_lint_registry();
            Settings::new(
                &core,
                RuleSelection::from_registry(registry),
                AnalysisSettings::default(),
            );
            Self::new(core, &Configuration, registry)
        }

        pub fn check_file(&self, file: File) -> Vec<Diagnostic> {
            if self.should_check_file(file) {
                crate::check_file_unwrap(self, self.program_file(file))
            } else {
                Vec::new()
            }
        }
        #[cfg(test)]
        pub(super) fn set_rule_selection(&mut self, rules: RuleSelection) {
            use salsa::Setter;
            Settings::get(self).set_rules(self).to(rules);
        }
    }
}
#[cfg(test)]
pub(crate) mod tests {
    use super::{File, RuleSelection};

    use std::sync::{Arc, Mutex};

    use anyhow::Context;
    use ty_python_core::platform::PythonPlatform;

    use crate::ProgramEnvironment;

    use ruff_db::system::{
        DbWithTestSystem, DbWithWritableSystem as _, SystemPath, SystemPathBuf, TestSystem,
    };

    use ruff_python_ast::PythonVersion;
    use ty_module_resolver::SearchPathSettings;
    use ty_python_core::program::{FallibleStrategy, ProgramSettings};
    use ty_site_packages::{PythonVersionSource, PythonVersionWithSource};

    type Events = Arc<Mutex<Vec<salsa::Event>>>;

    #[salsa::db]
    #[derive(Clone)]
    pub(crate) struct TestDb {
        base: crate::Db,
        events: Events,
    }

    impl TestDb {
        fn new() -> Self {
            let events = Events::default();
            let vendored = ty_vendored::file_system().clone();
            let program_settings = ProgramSettings::empty(&vendored);
            Self {
                base: crate::Db::for_tests(
                    ruff_db::Db::new(
                        salsa::Storage::new(Some(Box::new({
                            let events = events.clone();
                            move |event| {
                                tracing::trace!("event: {event:?}");
                                let mut events = events.lock().unwrap();
                                events.push(event);
                            }
                        }))),
                        TestSystem::default(),
                        vendored,
                    ),
                    program_settings,
                ),
                events,
            }
        }

        pub(crate) fn python_version(&self) -> PythonVersion {
            self.program().python_version(self)
        }

        pub(crate) fn program_environment(&self) -> ProgramEnvironment<'_> {
            ProgramEnvironment::from_program(self.program())
        }

        /// Marks `file` as open in the editor.
        ///
        pub(crate) fn open_file(&mut self, file: File) {
            let mut files = self.open_files().clone();
            files.insert(file);
            self.replace_open_files(files);
        }

        /// Takes the salsa events.
        pub(crate) fn take_salsa_events(&mut self) -> Vec<salsa::Event> {
            let mut events = self.events.lock().unwrap();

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

    impl DbWithTestSystem for TestDb {}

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
                db.set_rule_selection(selection);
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
            db.set_program_settings(program_settings);

            Ok(db)
        }
    }

    pub(crate) fn setup_db() -> TestDb {
        TestDbBuilder::new().build().expect("valid TestDb setup")
    }
}
