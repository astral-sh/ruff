use std::any::Any;
use std::panic::RefUnwindSafe;

/// All query layers share this concrete database. The views dispatch non-query
/// operations to the project or test database that supplied the state.
#[salsa::db]
#[derive(Clone)]
pub struct QueryDb {
    storage: salsa::Storage,
    state: Option<Box<dyn State>>,
    views: &'static Views,
}

/// Each database supplies the operations used by the query layers it supports.
pub struct Views {
    pub files: fn(&QueryDb) -> &crate::files::Files,
    pub system: fn(&QueryDb) -> &dyn crate::system::System,
    pub vendored: fn(&QueryDb) -> &crate::vendored::VendoredFileSystem,
    pub core: Option<Cast>,
    pub semantic: Option<Cast>,
    pub project: Option<Cast>,
    pub test_program: Option<Cast>,
}

type Cast = &'static (dyn Any + Sync + RefUnwindSafe);

impl crate::Db for QueryDb {
    fn files(&self) -> &crate::files::Files {
        (self.views.files)(self)
    }
    fn system(&self) -> &dyn crate::system::System {
        (self.views.system)(self)
    }
    fn vendored(&self) -> &crate::vendored::VendoredFileSystem {
        (self.views.vendored)(self)
    }
}

trait State: Any + Send + RefUnwindSafe {
    fn clone_box(&self) -> Box<dyn State>;
}

impl<T: Any + Clone + Send + RefUnwindSafe> State for T {
    fn clone_box(&self) -> Box<dyn State> {
        Box::new(self.clone())
    }
}

impl Clone for Box<dyn State> {
    fn clone(&self) -> Self {
        (**self).clone_box()
    }
}

impl Drop for QueryDb {
    fn drop(&mut self) {
        // Release shared state before Salsa wakes a writer waiting for exclusive access.
        drop(self.state.take());
    }
}

impl QueryDb {
    pub fn new(
        storage: salsa::Storage,
        state: impl Any + Clone + Send + RefUnwindSafe,
        views: &'static Views,
    ) -> Self {
        Self {
            storage,
            state: Some(Box::new(state)),
            views,
        }
    }

    pub fn state<T: Any>(&self) -> &T {
        (self.state.as_deref().unwrap() as &dyn Any)
            .downcast_ref()
            .unwrap()
    }

    pub fn state_mut<T: Any>(&mut self) -> &mut T {
        (self.state.as_deref_mut().unwrap() as &mut dyn Any)
            .downcast_mut()
            .unwrap()
    }

    pub fn view<T: ?Sized + 'static>(&self, select: impl FnOnce(&Views) -> Option<Cast>) -> &T {
        let cast = (select(self.views).unwrap() as &dyn Any)
            .downcast_ref::<fn(&QueryDb) -> &T>()
            .unwrap();
        cast(self)
    }

    pub fn forget_storage_on_exit(mut self) {
        drop(self.state.take());
        std::mem::forget(self);
    }
}

#[macro_export]
macro_rules! query_database {
    ($db:ident, $state:ident $(, $name:ident = $view:path)* $(,)?) => {
        impl $db {
            fn from_state(storage: salsa::Storage, state: $state) -> Self {
                const VIEWS: $crate::Views = {
                    #[allow(unused_mut)]
                    let mut views = $crate::Views {
                        files: |db| $crate::Db::files(<$db as ref_cast::RefCast>::ref_cast(db)),
                        system: |db| $crate::Db::system(<$db as ref_cast::RefCast>::ref_cast(db)),
                        vendored: |db| $crate::Db::vendored(<$db as ref_cast::RefCast>::ref_cast(db)),
                        core: None,
                        semantic: None,
                        project: None,
                        test_program: None,
                    };
                    $(views.$name = Some(&((|db| <$db as ref_cast::RefCast>::ref_cast(db) as &dyn $view)
                        as fn(&$crate::QueryDb) -> &dyn $view));)*
                    views
                };
                Self { db: $crate::QueryDb::new(storage, state, &VIEWS) }
            }
            #[allow(dead_code)]
            fn data_mut(&mut self) -> &mut $state { self.db.state_mut() }
            fn data(&self) -> &$state { self.db.state() }
        }

        impl std::ops::Deref for $db {
            type Target = $crate::QueryDb;
            fn deref(&self) -> &Self::Target { &self.db }
        }
        impl std::ops::DerefMut for $db {
            fn deref_mut(&mut self) -> &mut Self::Target { &mut self.db }
        }
    };
}
