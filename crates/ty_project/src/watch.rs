use ruff_db::QueryDb;
use std::{borrow::Cow, fs};

pub use project_watcher::{ProjectWatcher, WatchPaths, watch_paths};
use ruff_db::Db;
use ruff_db::system::{System, SystemPath, SystemPathBuf, SystemVirtualPathBuf};
pub use watcher::{EventHandler, Watcher, directory_watcher};

mod project_watcher;
mod watcher;

/// Classification of a file system change event.
///
/// ## Renaming a path
/// Renaming a path creates a [`ChangeEvent::Deleted`] event for the old path and/or a [`ChangeEvent::Created`] for the new location.
/// Whether both events are created or just one of them depends from where to where the path was moved:
///
/// * Inside the watched directory: Both events are created.
/// * From a watched directory to a non-watched directory: Only a [`ChangeEvent::Deleted`] event is created.
/// * From a non-watched directory to a watched directory: Only a [`ChangeEvent::Created`] event is created.
///
/// ## Renaming a directory
/// It's up to the file watcher implementation to aggregate the rename event for a directory to a single rename
/// event instead of emitting an event for each file or subdirectory in that path.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ChangeEvent {
    /// A new or existing file was opened in an editor.
    ///
    /// Refresh its metadata and add it to an existing project index if it is included.
    /// The editor may open a file before its filesystem creation notification arrives.
    Opened(SystemPathBuf),

    /// A new path was created
    Created {
        path: SystemPathBuf,
        kind: CreatedKind,
    },

    /// The content or metadata of a path was changed.
    Changed {
        path: SystemPathBuf,
        kind: ChangedKind,
    },

    /// A path was deleted.
    Deleted {
        path: SystemPathBuf,
        kind: DeletedKind,
    },

    /// A new virtual path was created.
    CreatedVirtual(SystemVirtualPathBuf),

    /// The content of a virtual path was changed.
    ChangedVirtual(SystemVirtualPathBuf),

    /// A virtual path was deleted.
    DeletedVirtual(SystemVirtualPathBuf),

    /// The file watcher failed to observe some changes and now is out of sync with the file system.
    ///
    /// This can happen if many files are changed at once. The consumer should rescan all files to catch up
    /// with the file system.
    Rescan,
}

impl ChangeEvent {
    /// Creates a new [`Changed`] event for the file content at the given path.
    ///
    /// [`Changed`]: ChangeEvent::Changed
    pub fn file_content_changed(path: SystemPathBuf) -> ChangeEvent {
        ChangeEvent::Changed {
            path,
            kind: ChangedKind::FileContent,
        }
    }

    /// Refines ambiguous deletions using the project's cached file state.
    ///
    /// Created and modified paths can be classified from the filesystem, but deleted paths
    /// no longer exist. If the cache records an existing file, classify its deletion as `File`.
    /// Otherwise, keep `Any`: the path could have been an uncached file or a directory.
    /// Resolve every event in a batch before updating any cached file state.
    pub(crate) fn resolve(&self, db: &QueryDb) -> Cow<'_, Self> {
        if let Self::Deleted {
            path,
            kind: DeletedKind::Any,
        } = self
            && db
                .files()
                .try_system(db, path)
                .is_some_and(|file| file.exists(db))
        {
            Cow::Owned(Self::Deleted {
                path: path.clone(),
                kind: DeletedKind::File,
            })
        } else {
            Cow::Borrowed(self)
        }
    }

    pub fn file_name(&self) -> Option<&str> {
        self.system_path().and_then(|path| path.file_name())
    }

    pub(crate) fn system_path(&self) -> Option<&SystemPath> {
        match self {
            ChangeEvent::Opened(path)
            | ChangeEvent::Created { path, .. }
            | ChangeEvent::Changed { path, .. }
            | ChangeEvent::Deleted { path, .. } => Some(path),
            _ => None,
        }
    }

    pub const fn is_rescan(&self) -> bool {
        matches!(self, ChangeEvent::Rescan)
    }

    pub(crate) const fn is_created(&self) -> bool {
        matches!(self, ChangeEvent::Created { .. })
    }

    pub const fn is_changed(&self) -> bool {
        matches!(self, ChangeEvent::Changed { .. })
    }

    pub const fn is_deleted(&self) -> bool {
        matches!(self, ChangeEvent::Deleted { .. })
    }
}

/// Classification of an event that creates a new path.
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub enum CreatedKind {
    /// A file was created.
    File,

    /// A directory was created.
    Directory,

    /// A file, directory, or any other kind of path was created.
    Any,
}

/// Classification of an event related to a content or metadata change.
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub enum ChangedKind {
    /// The content of a file was changed.
    FileContent,

    /// The metadata of a file was changed.
    FileMetadata,

    /// Either the content or metadata of a path was changed.
    Any,
}

#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub enum DeletedKind {
    File,
    Directory,
    Any,
}

/// Best-effort classification of a path at the time a file-watcher event is handled.
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub enum ExistingPathKind {
    File,
    Directory,
    Any,
}

impl ExistingPathKind {
    pub fn from_system(system: &dyn System, path: &SystemPath) -> Self {
        match system.path_metadata(path) {
            Ok(metadata) if metadata.file_type().is_file() => Self::File,
            Ok(metadata) if metadata.file_type().is_directory() => Self::Directory,
            Ok(_) | Err(_) => Self::Any,
        }
    }

    fn from_io_metadata(metadata: &std::io::Result<fs::Metadata>) -> Self {
        match metadata {
            Ok(metadata) if metadata.is_file() => Self::File,
            Ok(metadata) if metadata.is_dir() => Self::Directory,
            Ok(_) | Err(_) => Self::Any,
        }
    }

    pub const fn is_file(self) -> bool {
        matches!(self, Self::File)
    }
}

impl From<ExistingPathKind> for CreatedKind {
    fn from(value: ExistingPathKind) -> Self {
        match value {
            ExistingPathKind::File => Self::File,
            ExistingPathKind::Directory => Self::Directory,
            ExistingPathKind::Any => Self::Any,
        }
    }
}
