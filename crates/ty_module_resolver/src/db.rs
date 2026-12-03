pub use ruff_db::Db;

#[cfg(test)]
pub(crate) mod tests {
    use std::sync::{Arc, Mutex};

    use ruff_db::system::{DbWithTestSystem, TestSystem};

    use ruff_python_ast::PythonVersion;

    use crate::{ResolverEnvironment, resolve::SearchPaths};

    type Events = Arc<Mutex<Vec<salsa::Event>>>;

    #[salsa::db]
    #[derive(Clone)]
    pub(crate) struct TestDb {
        base: ruff_db::Db,
        search_paths: Arc<SearchPaths>,
        python_version: PythonVersion,
        events: Events,
    }

    impl TestDb {
        pub(crate) fn new() -> Self {
            let events = Events::default();
            Self {
                base: ruff_db::Db::new(
                    salsa::Storage::new(Some(Box::new({
                        let events = events.clone();
                        move |event| {
                            tracing::trace!("event: {event:?}");
                            let mut events = events.lock().unwrap();
                            events.push(event);
                        }
                    }))),
                    TestSystem::default(),
                    ty_vendored::file_system().clone(),
                ),
                search_paths: Arc::new(SearchPaths::empty(ty_vendored::file_system())),
                python_version: PythonVersion::default(),
                events,
            }
        }

        pub(crate) fn with_search_paths(mut self, search_paths: SearchPaths) -> Self {
            self.set_search_paths(search_paths);
            self
        }

        pub(crate) fn with_python_version(mut self, python_version: PythonVersion) -> Self {
            self.python_version = python_version;
            self
        }

        pub(crate) fn set_search_paths(&mut self, search_paths: SearchPaths) {
            search_paths.try_register_static_roots(self);
            self.search_paths = Arc::new(search_paths);
        }

        pub(crate) fn search_paths(&self) -> &SearchPaths {
            &self.search_paths
        }

        pub(crate) fn resolver_environment(&self) -> ResolverEnvironment<'_> {
            ResolverEnvironment::new(self, self.python_version, self.search_paths.as_ref())
        }

        /// Takes the salsa events.
        pub(crate) fn take_salsa_events(&mut self) -> Vec<salsa::Event> {
            let mut events = self.events.lock().unwrap();
            std::mem::take(&mut *events)
        }

        /// Clears the salsa events.
        pub(crate) fn clear_salsa_events(&mut self) {
            self.take_salsa_events();
        }
    }

    impl DbWithTestSystem for TestDb {}
}
