use ruff_db::files::File;
use rustc_hash::FxHashSet;
use salsa::Setter;
use ty_module_resolver::Db as ModuleResolverDb;

#[cfg(any(test, feature = "testing"))]
use crate::program::{Program, ProgramSettings};

/// Database giving access to semantic information about a Python program.
#[salsa::db]
#[derive(Clone)]
pub struct Db {
    source: ModuleResolverDb,
    should_check_file: fn(&Db, File) -> bool,
    open_files: OpenFiles,
}

#[salsa::input(heap_size=ruff_memory_usage::heap_size)]
struct OpenFiles {
    #[returns(ref)]
    files: FxHashSet<File>,
}

impl Db {
    pub fn new(source: ModuleResolverDb, should_check_file: fn(&Db, File) -> bool) -> Self {
        let open_files = OpenFiles::new(&source, FxHashSet::default());
        Self {
            source,
            should_check_file,
            open_files,
        }
    }

    pub fn open_files(&self) -> &FxHashSet<File> {
        self.open_files.files(self)
    }

    pub fn replace_open_files(&mut self, files: FxHashSet<File>) -> FxHashSet<File> {
        self.open_files.set_files(self).to(files)
    }

    pub fn freeze_open_files(&mut self) {
        self.open_files
            .set_files(self)
            .with_durability(salsa::Durability::NEVER_CHANGE)
            .to(FxHashSet::default());
    }

    pub fn is_open_file(&self, file: File) -> bool {
        // Backdate files whose open state didn't change.
        #[salsa::tracked(returns(copy), heap_size=ruff_memory_usage::heap_size)]
        fn is_open_file(db: &Db, file: File) -> bool {
            db.open_files().contains(&file)
        }
        is_open_file(self, file)
    }

    /// Whether indexing and type inference should collect diagnostics for this file.
    pub fn should_check_file(&self, file: File) -> bool {
        (self.should_check_file)(self, file)
    }

    pub fn forget_storage_on_exit(self) {
        self.source.forget_storage_on_exit();
    }
}

#[cfg(any(test, feature = "testing"))]
#[salsa::input(singleton, heap_size=ruff_memory_usage::heap_size)]
struct TestProgram {
    #[returns(ref)]
    pub settings: ProgramSettings,
}

#[cfg(any(test, feature = "testing"))]
impl Db {
    pub fn for_tests(source: ModuleResolverDb, settings: ProgramSettings) -> Self {
        TestProgram::new(&source, settings);
        Self::new(source, |db, file| !file.path(db).is_vendored_path())
    }

    pub fn set_program_settings(&mut self, settings: ProgramSettings) {
        TestProgram::get(self).set_settings(self).to(settings);
    }

    pub fn program_settings(&self) -> &ProgramSettings {
        TestProgram::get(self).settings(self)
    }

    pub fn program(&self) -> Program<'_> {
        #[salsa::tracked(returns(copy), heap_size=ruff_memory_usage::heap_size)]
        fn program_inner(db: &Db) -> Program<'_> {
            Program::from_settings(db, db.program_settings())
        }
        program_inner(self)
    }
}
#[cfg(test)]
pub(crate) mod tests {
    use std::sync::{Arc, Mutex};

    use anyhow::Context;

    use ruff_db::system::{
        DbWithTestSystem, DbWithWritableSystem as _, SystemPath, SystemPathBuf, TestSystem,
    };

    use ruff_python_ast::PythonVersion;
    use ty_module_resolver::{FallibleStrategy, SearchPathSettings};
    use ty_site_packages::{PythonVersionSource, PythonVersionWithSource};

    use crate::platform::PythonPlatform;
    use crate::program::ProgramSettings;

    type Events = Arc<Mutex<Vec<salsa::Event>>>;

    #[salsa::db]
    #[derive(Clone)]
    pub(crate) struct TestDb {
        base: crate::Db,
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
            }
        }
    }

    impl DbWithTestSystem for TestDb {}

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
            db.set_program_settings(program_settings);

            Ok(db)
        }
    }
}
