use crate::files::IndexedFile;
use crate::glob::IncludeExcludeFilter;
use crate::script::script_tag;
use crate::{Db, GlobFilterCheckMode, IncludeResult, Project};
use ruff_db::diagnostic::{Diagnostic, DiagnosticId, Severity};
use ruff_db::files::system_path_to_file;
use ruff_db::system::walk_directory::{
    self, DirectoryEntry, ErrorKind, WalkDirectoryBuilder, WalkState,
};
use ruff_db::system::{SystemPath, SystemPathBuf, deduplicate_nested_paths};
use std::collections::BTreeSet;
use std::panic::AssertUnwindSafe;
use std::path::PathBuf;
use std::sync::OnceLock;
use thiserror::Error;

/// Filter that decides which files are included in the project.
///
/// In the future, this will hold a reference to the `include` and `exclude` pattern.
///
/// This struct mainly exists because `dyn Db` isn't `Send` or `Sync`, making it impossible
/// to access fields from within the walker.
#[derive(Debug)]
pub(crate) struct ProjectFilesFilter<'a> {
    /// The same as [`Project::included_paths_or_root`].
    included_paths: &'a [SystemPathBuf],

    /// The resolved `src.include` and `src.exclude` filter.
    src_filter: &'a IncludeExcludeFilter,

    force_exclude: bool,
}

impl<'a> ProjectFilesFilter<'a> {
    pub(crate) fn from_project(db: &'a dyn Db, project: Project) -> Self {
        Self {
            included_paths: project.included_paths_or_root(db),
            src_filter: &project.settings(db).src().files,
            force_exclude: project.force_exclude(db),
        }
    }

    /// Paths passed on the command line bypass the filters unless `--force-exclude` is set.
    fn bypasses_filters(&self, entry: &DirectoryEntry) -> bool {
        entry.depth() == 0 && !self.force_exclude
    }

    /// The walk starts at the check paths, so we don't need to search them here.
    fn is_walk_entry_included(&self, entry: &DirectoryEntry) -> IncludeResult {
        if self.bypasses_filters(entry) {
            return IncludeResult::Included {
                literal_match: Some(true),
            };
        }

        let mode = if entry.depth() == 0 {
            // The walk hasn't visited the root's ancestors.
            GlobFilterCheckMode::WithAncestors
        } else {
            GlobFilterCheckMode::TopDown
        };

        if entry.file_type().is_directory() {
            self.src_filter
                .is_directory_maybe_included(entry.path(), mode)
        } else {
            self.src_filter.is_file_included(entry.path(), mode)
        }
    }

    /// Returns `true` if a file is part of the project and included in the paths to check.
    ///
    /// A file is included in the checked files if it is a sub path of the project's root
    /// (when no CLI path arguments are specified) or if it is a sub path of any path provided on the CLI (`ty check <paths>`) AND:
    ///
    /// * It matches a positive `include` pattern and isn't excluded by a later negative `include` pattern.
    /// * It doesn't match a positive `exclude` pattern or is re-included by a later negative `exclude` pattern.
    ///
    /// ## Note
    ///
    /// This method may return `true` for files that don't end up being included when walking the
    /// project tree because it doesn't consider `.gitignore` and other ignore files when deciding
    /// if a file's included.
    pub(crate) fn is_file_included(&self, path: &SystemPath) -> IncludeResult {
        self.check_inclusion(path, || {
            self.src_filter
                .is_file_included(path, GlobFilterCheckMode::WithAncestors)
        })
    }

    pub(crate) fn is_directory_included(&self, path: &SystemPath) -> IncludeResult {
        self.check_inclusion(path, || {
            self.src_filter
                .is_directory_maybe_included(path, GlobFilterCheckMode::WithAncestors)
        })
    }

    fn check_inclusion(
        &self,
        path: &SystemPath,
        apply_filters: impl FnOnce() -> IncludeResult,
    ) -> IncludeResult {
        match self.match_included_paths(path) {
            None => IncludeResult::NotIncluded,
            // Exact matches are always included, unless forced to exclude
            Some(CheckPathMatch::Exact) if !self.force_exclude => IncludeResult::Included {
                literal_match: Some(true),
            },
            Some(_) => apply_filters(),
        }
    }

    fn match_included_paths(&self, path: &SystemPath) -> Option<CheckPathMatch> {
        self.included_paths
            .iter()
            .filter_map(|root| {
                let relative = path.strip_prefix(root).ok()?;
                Some(if relative.as_str().is_empty() {
                    CheckPathMatch::Exact
                } else {
                    CheckPathMatch::Descendant
                })
            })
            .max_by_key(|matched| *matched == CheckPathMatch::Exact)
    }
}

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
enum CheckPathMatch {
    /// The path matches a check path exactly.
    Exact,

    /// The path is under a check path.
    Descendant,
}

pub(crate) struct ProjectFilesWalker {
    /// If set, the walker only visits paths that lead to one of these paths.
    ///
    /// Otherwise, the visitor walks all paths recursively, except paths that are excluded or
    /// not included by the project.
    incremental_paths: Option<BTreeSet<SystemPathBuf>>,
}

impl ProjectFilesWalker {
    pub(crate) fn full() -> Self {
        Self {
            incremental_paths: None,
        }
    }

    /// Creates a walker for indexing newly added project files incrementally.
    pub(crate) fn incremental(paths: impl IntoIterator<Item = SystemPathBuf>) -> Self {
        Self {
            incremental_paths: Some(deduplicate_nested_paths(paths).collect()),
        }
    }

    /// Walks the project paths and collects the paths of all files that
    /// are included in the project.
    ///
    /// The file-walk callback uses a cloned database. Salsa queries called inside it do not
    /// record dependencies for the query that started the walk.
    ///
    /// [`Project::files`] instead depends on the project's `file_set` input, which
    /// [`crate::ProjectDatabase::apply_changes`] updates when file or script membership changes.
    /// Queries that read the collected files' contents record those dependencies themselves.
    pub(crate) fn collect_vec(self, db: &dyn Db) -> (Vec<IndexedFile>, Vec<Diagnostic>) {
        let project = db.project();
        let root_paths = project.included_paths_or_root(db);

        let walker = if let Some(incremental_paths) = &self.incremental_paths {
            if incremental_paths.is_empty() {
                return (Vec::new(), Vec::new());
            }

            create_walker_builder(
                db,
                root_paths.iter().filter(|root| {
                    should_visit_incremental_path(root.as_path(), incremental_paths)
                }),
            )
        } else {
            create_walker_builder(db, root_paths)
        };

        let Some(walker) = walker else {
            return (Vec::new(), Vec::new());
        };

        let filter = ProjectFilesFilter::from_project(db, project);
        let exclude_scripts = project.settings(db).src().exclude_scripts;
        let files = std::sync::Mutex::new(Vec::new());
        let diagnostics = std::sync::Mutex::new(Vec::new());
        let cancellation = OnceLock::new();

        walker.run(|| {
            let db = Db::dyn_clone(db);
            let filter = &filter;
            let incremental_paths = &self.incremental_paths;
            let files = &files;
            let diagnostics = &diagnostics;
            let cancellation = &cancellation;

            // The memory walker runs on the caller's thread, where a different database may
            // already be attached. The caller tracks the file-set input, not this visitor's reads.
            let visit = move |entry: Result<DirectoryEntry, walk_directory::Error>| {
                salsa::attach_allow_change(&*db, || {
                    db.unwind_if_revision_cancelled();

                    match entry {
                        Ok(entry) => {
                            if incremental_paths.as_ref().is_some_and(|incremental_paths| {
                                !should_visit_incremental_path(entry.path(), incremental_paths)
                            }) {
                                return WalkState::Skip;
                            }

                            let is_directory = entry.file_type().is_directory();
                            let kind = if is_directory { "directory" } else { "file" };
                            let path = entry.path();
                            let inclusion = filter.is_walk_entry_included(&entry);
                            match inclusion {
                                IncludeResult::Included { .. } => {}
                                IncludeResult::Excluded => {
                                    tracing::debug!(
                                        "Skipping {kind} `{path}` because it is excluded by \
                                         a default or `src.exclude` pattern"
                                    );
                                    return WalkState::Skip;
                                }
                                IncludeResult::NotIncluded => {
                                    tracing::debug!(
                                        "Skipping {kind} `{path}` because it doesn't match \
                                         any `src.include` pattern or path specified on the CLI"
                                    );
                                    return WalkState::Skip;
                                }
                            }

                            if is_directory {
                                return WalkState::Continue;
                            }

                            // Ignore any non python files to avoid creating too many entries in `Files`.
                            // Unless the file is explicitly passed on the CLI or a literal match in the `include`, we then always assume it's a file ty can analyze
                            if entry.depth() > 0 && !inclusion.should_index_file(db.system(), path)
                            {
                                return WalkState::Skip;
                            }

                            // If this returns `Err`, then the file was deleted between now and when the walk callback was called.
                            // We can ignore this.
                            if let Ok(file) = system_path_to_file(&*db, path) {
                                let is_script = script_tag(&*db, file).is_some();
                                if is_script && exclude_scripts && !filter.bypasses_filters(&entry)
                                {
                                    tracing::debug!(
                                        "Ignoring PEP 723 script `{path}` \
                                         because `exclude-scripts` is enabled."
                                    );
                                    return WalkState::Skip;
                                }

                                files.lock().unwrap().push(IndexedFile { file, is_script });
                            }
                        }
                        Err(error) => {
                            let error = match error.kind() {
                                ErrorKind::Loop { .. } => {
                                    unreachable!(
                                        "Loops shouldn't be possible without following symlinks."
                                    )
                                }
                                ErrorKind::Io { path, err } => {
                                    if let Some(path) = path {
                                        WalkError::IOPathError {
                                            path: path.clone(),
                                            error: err.to_string(),
                                        }
                                    } else {
                                        WalkError::IOError {
                                            error: err.to_string(),
                                        }
                                    }
                                }
                                ErrorKind::NonUtf8Path { path } => {
                                    WalkError::NonUtf8Path { path: path.clone() }
                                }
                            };

                            diagnostics.lock().unwrap().push(error.to_diagnostic());
                        }
                    }

                    WalkState::Continue
                })
            };
            // The OS walker joins its workers with unwrap(), losing the Salsa cancellation
            // payload if it unwinds across a worker thread. Propagate it on the caller instead.
            Box::new(move |entry| {
                match salsa::Cancelled::catch(AssertUnwindSafe(|| visit(entry))) {
                    Ok(state) => state,
                    Err(reason) => {
                        let _ = cancellation.set(reason);
                        WalkState::Quit
                    }
                }
            })
        });

        if let Some(reason) = cancellation.into_inner() {
            std::panic::resume_unwind(Box::new(reason));
        }
        (
            files.into_inner().unwrap(),
            diagnostics.into_inner().unwrap(),
        )
    }
}

pub(crate) fn create_walker_builder<I, T>(db: &dyn Db, paths: I) -> Option<WalkDirectoryBuilder>
where
    I: IntoIterator<Item = T>,
    T: AsRef<SystemPath>,
{
    let mut paths = paths.into_iter();

    let mut builder = db
        .system()
        .walk_directory(paths.next()?.as_ref())
        .standard_filters(db.project().settings(db).src().respect_ignore_files)
        .ignore_hidden(false);

    for path in paths {
        builder = builder.add(path);
    }

    Some(builder)
}

fn should_visit_incremental_path(
    path: &SystemPath,
    incremental_paths: &BTreeSet<SystemPathBuf>,
) -> bool {
    let incremental_path_is_ancestor = incremental_paths
        .range(..=path.to_path_buf())
        .next_back()
        .is_some_and(|incremental_path| path.starts_with(incremental_path));
    let incremental_path_is_descendant = incremental_paths
        .range(path.to_path_buf()..)
        .next()
        .is_some_and(|incremental_path| incremental_path.starts_with(path));

    incremental_path_is_ancestor || incremental_path_is_descendant
}

#[derive(Error, Debug, Clone, get_size2::GetSize)]
enum WalkError {
    #[error("`{path}`: {error}")]
    IOPathError { path: SystemPathBuf, error: String },

    #[error("Failed to walk project directory: {error}")]
    IOError { error: String },

    #[error("`{path}` is not a valid UTF-8 path")]
    NonUtf8Path { path: PathBuf },
}
impl WalkError {
    fn to_diagnostic(&self) -> Diagnostic {
        Diagnostic::new(DiagnosticId::Io, Severity::Error, self)
    }
}
