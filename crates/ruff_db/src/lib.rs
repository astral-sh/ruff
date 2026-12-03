#![warn(
    clippy::disallowed_methods,
    reason = "Prefer System trait methods over std methods"
)]

use crate::files::{File, Files};
use crate::system::System;
use crate::vendored::VendoredFileSystem;
use ruff_python_ast::PythonVersion;
use rustc_hash::FxHasher;
use std::hash::BuildHasherDefault;
use std::num::NonZeroUsize;
use std::sync::OnceLock;
use ty_static::EnvVars;

pub mod cancellation;
pub mod diagnostic;
pub mod display;
pub mod file_revision;
pub mod files;
pub mod panic;
pub mod parsed;
pub mod source;
pub mod system;
#[cfg(feature = "testing")]
pub mod testing;
pub mod vendored;

/// A file paired with the Python version used to parse its contents.
///
/// This is the key for [`parsed::parsed_module`]. Including the Python version allows the same
/// file to be parsed for different versions within a single Salsa revision without sharing an
/// incompatible AST or syntax diagnostics.
#[salsa::interned(debug, heap_size = ruff_memory_usage::heap_size)]
pub struct PythonFile<'db> {
    #[returns(copy)]
    pub file: File,
    #[returns(copy)]
    pub python_version: PythonVersion,
}

// The Salsa heap is tracked separately.
impl get_size2::GetSize for PythonFile<'_> {}

#[cfg(not(target_arch = "wasm32"))]
pub use std::time::{Instant, SystemTime, SystemTimeError};

#[cfg(target_arch = "wasm32")]
pub use web_time::{Instant, SystemTime, SystemTimeError};

pub type FxDashMap<K, V> = dashmap::DashMap<K, V, BuildHasherDefault<FxHasher>>;
static VERSION: OnceLock<String> = OnceLock::new();

/// Returns the version of the executing program if set.
pub fn program_version() -> Option<&'static str> {
    VERSION.get().map(|version| version.as_str())
}

/// Sets the version of the executing program.
///
/// ## Errors
/// If the version has already been initialized (can only be set once).
pub fn set_program_version(version: String) -> Result<(), String> {
    VERSION.set(version)
}

/// Disables eviction bookkeeping for all queries defined by this crate.
///
/// This is useful for short-lived database users that don't need to evict query results across
/// revisions.
pub fn disable_eviction(db: &mut Db) {
    parsed::disable_eviction(db);
}

/// Most basic database that gives access to files, the host system, source code, and parsed AST.
#[salsa::db]
#[derive(Clone)]
pub struct Db {
    storage: salsa::Storage,
    files: Files,
    vendored: VendoredFileSystem,
    system: Option<std::sync::Arc<dyn System + std::panic::RefUnwindSafe>>,
}

impl Db {
    pub fn new(
        storage: salsa::Storage,
        system: impl System + std::panic::RefUnwindSafe + 'static,
        vendored: VendoredFileSystem,
    ) -> Self {
        Self {
            storage,
            files: Files::default(),
            vendored,
            system: Some(std::sync::Arc::new(system)),
        }
    }

    pub fn files(&self) -> &Files {
        &self.files
    }

    pub fn vendored(&self) -> &VendoredFileSystem {
        &self.vendored
    }

    pub fn system(&self) -> &dyn System {
        self.system.as_deref().unwrap()
    }

    /// Cancels outstanding queries and waits for all other handles to be dropped.
    pub fn system_mut(&mut self) -> &mut dyn System {
        self.storage.trigger_cancellation();
        std::sync::Arc::get_mut(self.system.as_mut().unwrap())
            .expect("all other handles were dropped")
    }

    pub fn freeze_files(&mut self) {
        self.files.freeze();
    }

    pub fn forget_storage_on_exit(mut self) {
        std::mem::forget(std::mem::take(&mut self.storage));
    }
}

impl Drop for Db {
    fn drop(&mut self) {
        // Release the system before dropping storage wakes a writer in system_mut.
        self.system.take();
    }
}

static MAX_PARALLELISM: OnceLock<NonZeroUsize> = OnceLock::new();

/// Sets the maximum number of tasks to process in parallel.
///
/// Returns the supplied limit if [`max_parallelism`] has already been read or set.
pub fn set_max_parallelism(limit: NonZeroUsize) -> Result<(), NonZeroUsize> {
    MAX_PARALLELISM.set(limit)
}

/// Returns the maximum number of tasks to process in parallel.
///
/// Unless [`set_max_parallelism`] was called at startup, the first call uses a positive
/// `RAYON_NUM_THREADS` value or [`std::thread::available_parallelism`].
/// Falls back to `1` if `available_parallelism` is unavailable.
///
/// A limit of `2` restricts how many threads can index a directory or check the files
/// of a project in parallel. The process can still spawn threads for other tasks,
/// such as waiting for a Ctrl+C signal or watching files for changes.
#[expect(
    clippy::disallowed_methods,
    reason = "We don't have access to System here, but this is also only used by the CLI and the server which always run on a real system."
)]
pub fn max_parallelism() -> NonZeroUsize {
    *MAX_PARALLELISM.get_or_init(|| {
        std::env::var(EnvVars::RAYON_NUM_THREADS)
            .ok()
            .and_then(|value| value.parse().ok())
            .unwrap_or_else(|| std::thread::available_parallelism().unwrap_or(NonZeroUsize::MIN))
    })
}

// Use a reasonably large stack size to avoid running into stack overflows too easily. The
// size was chosen in such a way as to still be able to handle large expressions involving
// binary operators (x + x + … + x) both during the AST walk in semantic index building as
// well as during type checking. Using this stack size, we can handle handle expressions
// that are several times larger than the corresponding limits in existing type checkers.
pub const STACK_SIZE: usize = 16 * 1024 * 1024;

/// Trait for types that can provide Rust documentation.
///
/// Use `derive(RustDoc)` to automatically implement this trait for types that have a static string documentation.
pub trait RustDoc {
    fn rust_doc() -> &'static str;
}

#[cfg(test)]
mod tests {
    use std::sync::{Arc, Mutex};

    use crate::system::DbWithTestSystem;
    use crate::system::TestSystem;
    use crate::vendored::VendoredFileSystem;

    type Events = Arc<Mutex<Vec<salsa::Event>>>;

    /// Database that can be used for testing.
    ///
    /// Uses an in memory filesystem and it stubs out the vendored files by default.
    #[salsa::db]
    #[derive(Clone)]
    pub(crate) struct TestDb {
        base: crate::Db,
        events: Events,
    }
    impl Default for TestDb {
        fn default() -> Self {
            Self {
                events: Default::default(),
                base: crate::Db::new(
                    salsa::Storage::default(),
                    TestSystem::default(),
                    VendoredFileSystem::default(),
                ),
            }
        }
    }

    impl TestDb {
        pub(crate) fn new() -> Self {
            let events = Events::default();
            Self {
                base: crate::Db::new(
                    salsa::Storage::new(Some(Box::new({
                        let events = events.clone();
                        move |event| {
                            tracing::trace!("event: {:?}", event);
                            let mut events = events.lock().unwrap();
                            events.push(event);
                        }
                    }))),
                    TestSystem::default(),
                    VendoredFileSystem::default(),
                ),
                events,
            }
        }

        /// Empties the internal store of salsa events that have been emitted,
        /// and returns them as a `Vec` (equivalent to [`std::mem::take`]).
        pub(crate) fn take_salsa_events(&mut self) -> Vec<salsa::Event> {
            let mut events = self.events.lock().unwrap();

            std::mem::take(&mut *events)
        }

        /// Clears the emitted salsa events.
        pub(crate) fn clear_salsa_events(&mut self) {
            self.take_salsa_events();
        }

        pub(crate) fn with_vendored(&mut self, vendored_file_system: VendoredFileSystem) {
            self.vendored = vendored_file_system;
        }
    }

    impl DbWithTestSystem for TestDb {}
}
