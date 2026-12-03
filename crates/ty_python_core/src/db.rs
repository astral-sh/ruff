use ruff_db::files::File;
use ty_module_resolver::Db as ModuleResolverDb;

#[cfg(any(test, feature = "testing"))]
use crate::program::{Program, ProgramSettings};

/// Database giving access to semantic information about a Python program.
pub trait Db: ModuleResolverDb {
    /// Whether indexing and type inference should collect diagnostics for this file.
    /// An editor can collect diagnostics for closed files and report them when opened.
    fn should_check_file(&self, file: File) -> bool;
}

impl Db for ruff_db::QueryDb {
    fn should_check_file(&self, file: File) -> bool {
        self.view::<dyn Db>(|v| v.core).should_check_file(file)
    }
}

#[cfg(any(test, feature = "testing"))]
pub trait TestProgramDb: Db {
    fn program_settings(&self) -> &ProgramSettings;

    // Salsa-cached because interning a program requires hashing all search paths.
    fn program(&self) -> Program<'_>
    where
        Self: Sized + std::ops::Deref<Target = ruff_db::QueryDb>,
    {
        #[salsa::tracked(returns(copy), heap_size=ruff_memory_usage::heap_size)]
        fn program_inner(db: &ruff_db::QueryDb) -> Program<'_> {
            Program::from_settings(
                db,
                db.view::<dyn TestProgramDb>(|v| v.test_program)
                    .program_settings(),
            )
        }

        program_inner(self)
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use std::sync::{Arc, Mutex};

    use anyhow::Context;

    use ruff_db::Db as SourceDb;
    use ruff_db::files::{File, Files};
    use ruff_db::system::{
        DbWithTestSystem, DbWithWritableSystem as _, System, SystemPath, SystemPathBuf, TestSystem,
    };
    use ruff_db::vendored::VendoredFileSystem;
    use ruff_python_ast::PythonVersion;
    use ty_module_resolver::{Db as ModuleResolverDb, FallibleStrategy, SearchPathSettings};
    use ty_site_packages::{PythonVersionSource, PythonVersionWithSource};

    use crate::platform::PythonPlatform;
    use crate::program::ProgramSettings;

    use super::{Db, TestProgramDb};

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
        program_settings: ProgramSettings,
    }
    ruff_db::query_database!(
        TestDb,
        TestDbState,
        core = crate::Db,
        test_program = TestProgramDb
    );

    impl TestDb {
        fn new() -> Self {
            let events = Events::default();
            let vendored = ty_vendored::file_system().clone();
            let program_settings = ProgramSettings::empty(&vendored);
            Self::from_state(
                salsa::Storage::new(Some(Box::new({
                    move |event| {
                        tracing::trace!("event: {event:?}");
                        let mut events = events.lock().unwrap();
                        events.push(event);
                    }
                }))),
                TestDbState {
                    system: TestSystem::default(),
                    vendored,
                    files: Files::default(),
                    program_settings,
                },
            )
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

    impl Db for TestDb {
        fn should_check_file(&self, file: File) -> bool {
            !file.path(self).is_vendored_path()
        }
    }

    impl ModuleResolverDb for TestDb {}

    impl TestProgramDb for TestDb {
        fn program_settings(&self) -> &ProgramSettings {
            &self.data().program_settings
        }
    }

    pub(crate) struct TestDbBuilder<'a> {
        /// Target Python version
        python_version: PythonVersion,
        /// Target Python platform
        python_platform: PythonPlatform,
        /// Path and content pairs for files that should be present
        files: Vec<(&'a str, &'a str)>,
    }

    impl<'a> TestDbBuilder<'a> {
        pub(crate) fn new() -> Self {
            Self {
                python_version: PythonVersion::default(),
                python_platform: PythonPlatform::default(),
                files: vec![],
            }
        }

        pub(crate) fn with_file(
            mut self,
            path: &'a (impl AsRef<SystemPath> + ?Sized),
            content: &'a str,
        ) -> Self {
            self.files.push((path.as_ref().as_str(), content));
            self
        }

        pub(crate) fn build(self) -> anyhow::Result<TestDb> {
            let mut db = TestDb::new();

            let src_root = SystemPathBuf::from("/src");
            db.memory_file_system().create_directory_all(&src_root)?;

            db.write_files(self.files)
                .context("Failed to write test files")?;

            let program_settings = ProgramSettings {
                python_environment: Ok(None),
                python_version: PythonVersionWithSource {
                    version: self.python_version,
                    source: PythonVersionSource::default(),
                },
                python_platform: self.python_platform,
                search_paths: SearchPathSettings::new(vec![src_root])
                    .to_search_paths(db.system(), db.vendored(), &FallibleStrategy)
                    .context("Invalid search path settings")?,
            };
            program_settings.search_paths.try_register_static_roots(&db);
            db.data_mut().program_settings = program_settings;

            Ok(db)
        }
    }
}
