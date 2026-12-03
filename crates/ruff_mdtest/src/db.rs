use ruff_db::Db as SourceDb;
use ruff_db::files::Files;
use ruff_db::system::{DbWithWritableSystem, InMemorySystem, System, SystemPath, WritableSystem};
use ruff_db::vendored::VendoredFileSystem;

#[salsa::db]
#[derive(Clone, ref_cast::RefCast)]
pub(crate) struct Db {
    db: ruff_db::QueryDb,
}
#[derive(Clone, Default)]
struct DbState {
    files: Files,
    system: InMemorySystem,
    vendored: VendoredFileSystem,
}
ruff_db::query_database!(Db, DbState);
impl Default for Db {
    fn default() -> Self {
        Self::from_state(Default::default(), Default::default())
    }
}

impl Db {
    pub(crate) fn setup() -> Self {
        Self::default()
    }

    pub(crate) fn use_in_memory_system(&mut self) {
        self.data().system.fs().remove_all();
        Files::sync_all(self);
    }

    pub(crate) fn create_directory_all(&self, path: &SystemPath) -> ruff_db::system::Result<()> {
        self.data().system.create_directory_all(path)
    }
}

impl SourceDb for Db {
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

impl DbWithWritableSystem for Db {
    fn writable_system(&self) -> ruff_db::system::Result<&dyn WritableSystem> {
        Ok(&self.data().system)
    }
}
