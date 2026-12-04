use ruff_db::files::Files;
use ruff_db::system::{OsSystem, System, SystemPath};
use ruff_db::vendored::VendoredFileSystem;

/// One database per check command, shared by its parallel workers and watch passes.
#[salsa::db]
#[derive(Clone)]
pub(crate) struct CheckDatabase {
    storage: salsa::Storage<Self>,
    files: Files,
    system: OsSystem,
    vendored: VendoredFileSystem,
}

impl CheckDatabase {
    /// Each watch pass reads the current contents of every file that misses
    /// Ruff's disk cache, including edits that preserve the modification time.
    pub(crate) fn refresh(&mut self) {
        Files::refresh_all(self);
    }

    pub(crate) fn new() -> Self {
        // Path discovery and the fallback for non-UTF-8 paths use std::path.
        // Files registered with this system always have absolute UTF-8 paths.
        let cwd = ruff_linter::fs::normalize_path(".");
        Self {
            storage: salsa::Storage::default(),
            files: Files::default(),
            system: OsSystem::new(SystemPath::new(cwd.to_string_lossy().as_ref())),
            vendored: VendoredFileSystem::default(),
        }
    }
}

#[salsa::db]
impl ruff_db::Db for CheckDatabase {
    fn vendored(&self) -> &VendoredFileSystem {
        &self.vendored
    }

    fn system(&self) -> &dyn System {
        &self.system
    }

    fn files(&self) -> &Files {
        &self.files
    }
}

#[salsa::db]
impl salsa::Database for CheckDatabase {}
