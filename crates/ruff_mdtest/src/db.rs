use ruff_db::files::Files;
use ruff_db::system::{DbWithWritableSystem, InMemorySystem, SystemPath};
use ruff_db::vendored::VendoredFileSystem;

#[salsa::db]
#[derive(Clone)]
pub(crate) struct Db {
    base: ruff_db::Db,
}
impl Default for Db {
    fn default() -> Self {
        Self {
            base: ruff_db::Db::new(
                salsa::Storage::default(),
                InMemorySystem::default(),
                VendoredFileSystem::default(),
            ),
        }
    }
}

impl Db {
    pub(crate) fn setup() -> Self {
        Self::default()
    }

    pub(crate) fn use_in_memory_system(&mut self) {
        self.system()
            .as_any()
            .downcast_ref::<InMemorySystem>()
            .unwrap()
            .fs()
            .remove_all();
        Files::sync_all(self);
    }

    pub(crate) fn create_directory_all(&self, path: &SystemPath) -> ruff_db::system::Result<()> {
        self.writable_system()?.create_directory_all(path)
    }
}
