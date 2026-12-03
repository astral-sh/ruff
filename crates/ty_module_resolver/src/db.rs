use ruff_db::Db as SourceDb;

pub trait Db: SourceDb {}

impl Db for ruff_db::QueryDb {}

#[cfg(test)]
pub(crate) mod tests {
    use std::sync::{Arc, Mutex};

    use ruff_db::Db as SourceDb;
    use ruff_db::files::Files;
    use ruff_db::system::{DbWithTestSystem, TestSystem};
    use ruff_db::vendored::VendoredFileSystem;
    use ruff_python_ast::PythonVersion;

    use super::Db;
    use crate::{ResolverEnvironment, resolve::SearchPaths};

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
        search_paths: Arc<SearchPaths>,
        python_version: PythonVersion,
        events: Events,
    }
    ruff_db::query_database!(TestDb, TestDbState);

    impl TestDb {
        pub(crate) fn new() -> Self {
            let events = Events::default();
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
                    vendored: ty_vendored::file_system().clone(),
                    files: Files::default(),
                    search_paths: Arc::new(SearchPaths::empty(ty_vendored::file_system())),
                    python_version: PythonVersion::default(),
                    events,
                },
            )
        }

        pub(crate) fn with_search_paths(mut self, search_paths: SearchPaths) -> Self {
            self.set_search_paths(search_paths);
            self
        }

        pub(crate) fn with_python_version(mut self, python_version: PythonVersion) -> Self {
            self.data_mut().python_version = python_version;
            self
        }

        pub(crate) fn set_search_paths(&mut self, search_paths: SearchPaths) {
            search_paths.try_register_static_roots(self);
            self.data_mut().search_paths = Arc::new(search_paths);
        }

        pub(crate) fn search_paths(&self) -> &SearchPaths {
            &self.data().search_paths
        }

        pub(crate) fn resolver_environment(&self) -> ResolverEnvironment<'_> {
            ResolverEnvironment::new(
                self,
                self.data().python_version,
                self.data().search_paths.as_ref(),
            )
        }

        /// Takes the salsa events.
        pub(crate) fn take_salsa_events(&mut self) -> Vec<salsa::Event> {
            let mut events = self.data().events.lock().unwrap();
            std::mem::take(&mut *events)
        }

        /// Clears the salsa events.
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

        fn system(&self) -> &dyn ruff_db::system::System {
            &self.data().system
        }

        fn files(&self) -> &Files {
            &self.data().files
        }
    }

    impl Db for TestDb {}
}
