#![warn(
    clippy::disallowed_methods,
    reason = "Prefer System trait methods over std methods in ty crates"
)]
use crate::glob::{GlobFilterCheckMode, IncludeResult};
use crate::metadata::options::{OptionDiagnostic, ToProgramSettingsError};
use crate::parallel::ParallelIteratorExt;
use crate::script::Script;
use crate::walk::{ProjectFilesFilter, ProjectFilesWalker};
#[cfg(feature = "testing")]
pub use db::testing::TestDb;
pub use db::{ChangeResult, CheckMode, Db, ProjectDatabase, SalsaMemoryDump};
use files::{Index, Indexed, IndexedFiles};

use metadata::settings::Settings;
pub use metadata::{ProjectMetadata, ProjectMetadataError};
use rayon::iter::IntoParallelIterator;
use ruff_db::diagnostic::{
    Annotation, Diagnostic, DiagnosticId, Severity, Span, SubDiagnostic, SubDiagnosticSeverity,
};
use ruff_db::files::{File, FilePath, system_path_to_directory, system_path_to_file};
use ruff_db::parsed::parsed_module;
use ruff_db::system::{SystemPath, SystemPathBuf, deduplicate_nested_paths};
use rustc_hash::FxHashSet;
use salsa::{Database, Durability, Setter};
pub use script::script_tag;
use std::backtrace::BacktraceStatus;
use std::collections::{BTreeSet, hash_set};
use std::iter::FusedIterator;
use std::panic::{AssertUnwindSafe, UnwindSafe};
use std::sync::Arc;
use std::time::Duration;
use ty_module_resolver::KnownModule;
use ty_python_core::ProgramFile;
use ty_python_core::program::{FallibleStrategy, Program, ProgramSettings, PythonEnvironmentError};
pub use ty_python_semantic::Db as SemanticDb;
use ty_python_semantic::dependency::{DependencyMetadata, DependencyProjectKind};
use ty_python_semantic::lint::RuleSelection;
use uv::DependencyMetadataError;
pub use uv::{
    ScriptEnvironmentAvailability, UseUv, UvEnvironments, UvSyncChanges, UvWorkspace,
    uv_test_env_vars,
};

pub mod baseline;
mod db;
mod files;
pub mod glob;
pub mod metadata;
pub mod parallel;
mod prefetch;
mod script;
mod uv;
mod walk;
pub mod watch;

/// The project as a Salsa ingredient.
///
/// ## How is a project different from a program?
/// There are two (related) motivations:
///
/// 1. Program is defined in `ty_python_core` and it can't reference the settings types for the linter and formatter
///    without introducing a cyclic dependency. The project is defined in a higher level crate
///    where it can reference these setting types.
/// 2. Running `ruff check` with different target versions results in different programs (settings) but
///    it remains the same project. That's why program is a narrowed view of the project only
///    holding on to the most fundamental settings required for checking.
#[salsa::input(heap_size=ruff_memory_usage::heap_size)]
#[derive(Debug)]
pub struct Project {
    /// The files that are open in the project.
    #[returns(ref)]
    #[default]
    open_fileset: FxHashSet<File>,

    /// The first-party files of this project.
    #[default]
    #[returns(ref)]
    file_set: IndexedFiles,

    /// The metadata describing the project, including the unresolved options.
    ///
    /// We box the metadata here because it's a fairly large type and
    /// reducing the size of `Project` helps reduce the size of the
    /// salsa allocated table for `Project`.
    #[returns(deref)]
    pub metadata: Box<ProjectMetadata>,

    /// The resolved project settings.
    ///
    /// We box the metadata here because it's a fairly large type and
    /// reducing the size of `Project` helps reduce the size of the
    /// salsa allocated table for `Project`.
    #[returns(deref)]
    pub settings: Box<Settings>,

    /// The settings used to construct the Python program for this project.
    #[returns(ref)]
    pub program_settings: ProgramSettings,

    /// How to discover project files, independently of open-file bookkeeping and import resolution.
    /// Unlike `open_fileset`, indexing discovers new files beneath its configured paths.
    #[default]
    #[returns(ref)]
    indexing_mode: ProjectIndexing,

    /// Diagnostics that were generated when resolving the project settings.
    #[returns(deref)]
    settings_diagnostics: Vec<OptionDiagnostic>,

    /// The check mode requested by the caller.
    ///
    /// Project-wide checks cover only open files while indexing is disabled. The project
    /// retains the requested mode so it can use it when indexing resumes.
    #[default]
    #[returns(copy)]
    check_mode: CheckMode,

    #[default]
    #[returns(copy)]
    verbose_flag: bool,

    /// Whether to enforce exclusion rules even to files explicitly passed to ty on the command line.
    #[default]
    #[returns(copy)]
    force_exclude_flag: bool,
}

/// Controls discovery of indexed project members.
///
/// Disabling indexing still allows imports and analysis of eligible open files.
#[derive(Default, Debug, Clone, PartialEq, Eq, get_size2::GetSize)]
pub enum ProjectIndexing {
    /// Discover files beneath the project root, applying the project's file filters.
    #[default]
    ProjectRoot,
    /// Discover files from explicit paths, applying the project's file filters.
    Paths(ExplicitCheckPaths),
    /// Keep indexed membership empty, including when files are opened or created.
    Disabled,
}

/// A progress reporter.
pub trait ProgressReporter: Send + Sync {
    /// Initialize the reporter with the number of files.
    fn set_files(&mut self, files: usize);

    /// Report the completion of checking a given file along with its diagnostics.
    fn report_checked_file(&self, db: &ProjectDatabase, file: File, diagnostics: &[Diagnostic]);

    /// Reports settings or IO related diagnostics. The diagnostics
    /// can belong to different files or no file at all.
    /// But it's never a file for which [`Self::report_checked_file`] gets called.
    fn report_diagnostics(&mut self, db: &ProjectDatabase, diagnostics: Vec<Diagnostic>);
}

/// An owned progress reporter for a project or standalone-script uv metadata request.
///
/// The worker calls [`Self::started`] and [`Self::finished`] around each uv invocation. The reporter
/// stays alive across rescheduled requests. The host calls [`Self::completed`] after handling the
/// final result, or drops the reporter if the request is abandoned.
/// Background synchronization may move the reporter between threads and outlive the operation that
/// scheduled it. Implementations must not retain a database because doing so could keep a cancelled
/// database snapshot alive until synchronization finishes.
pub trait UvSyncProgress: Send {
    /// Called immediately before running uv. Cancelled queued requests do not call this method.
    fn started(&mut self) {}

    /// Called when uv returns, including when it returns an error.
    fn finished(&mut self) {}

    /// Called after the final synchronization result is handled, including errors.
    /// Requests that are rescheduled keep their reporter without completing it.
    fn completed(self: Box<Self>) {}
}

/// Creates progress reporting when a project metadata refresh is scheduled.
pub type ProjectSyncProgressFactory<'a> =
    dyn Fn(&dyn Db, Project) -> Option<Box<dyn UvSyncProgress>> + 'a;

/// Reporter that collects all diagnostics into a `Vec`.
#[derive(Default)]
pub struct CollectReporter(std::sync::Mutex<Vec<Diagnostic>>);

impl CollectReporter {
    pub fn into_sorted(self, db: &dyn Db) -> Vec<Diagnostic> {
        let resolver: &dyn ruff_db::Db = db;
        ruff_db::diagnostic::sort_project_diagnostics(self.0.into_inner().unwrap(), &resolver)
    }
}

impl ProgressReporter for CollectReporter {
    fn set_files(&mut self, _files: usize) {}
    fn report_checked_file(&self, _db: &ProjectDatabase, _file: File, diagnostics: &[Diagnostic]) {
        if diagnostics.is_empty() {
            return;
        }

        self.0
            .lock()
            .unwrap()
            .extend(diagnostics.iter().map(Clone::clone));
    }

    fn report_diagnostics(&mut self, _db: &ProjectDatabase, diagnostics: Vec<Diagnostic>) {
        self.0.get_mut().unwrap().extend(diagnostics);
    }
}

#[salsa::tracked]
impl Project {
    /// Create a project from resolved metadata and settings.
    fn from_metadata(
        db: &dyn Db,
        metadata: ProjectMetadata,
        settings: Settings,
        program_settings: ProgramSettings,
        settings_diagnostics: Vec<OptionDiagnostic>,
    ) -> Self {
        program_settings.search_paths.try_register_static_roots(db);

        Project::builder(
            Box::new(metadata),
            Box::new(settings),
            program_settings,
            settings_diagnostics,
        )
        .durability(Durability::MEDIUM)
        .open_fileset_durability(Durability::LOW)
        .file_set_durability(Durability::LOW)
        .new(db)
    }

    /// Permanently freezes the most heavily read immutable project and program inputs.
    ///
    /// This is intentionally not exhaustive.
    fn freeze(self, db: &mut dyn Db) {
        let durability = Durability::NEVER_CHANGE;
        let program_settings = self.program_settings(db).clone();
        let metadata = Box::new(self.metadata(db).clone());
        let settings = Box::new(self.settings(db).clone());
        let indexing = self.indexing_mode(db).clone();
        let check_mode = self.check_mode(db);
        let verbose = self.verbose_flag(db);
        let force_exclude = self.force_exclude_flag(db);

        self.set_metadata(db)
            .with_durability(durability)
            .to(metadata);
        self.set_settings(db)
            .with_durability(durability)
            .to(settings);
        self.set_program_settings(db)
            .with_durability(durability)
            .to(program_settings);
        self.set_indexing_mode(db)
            .with_durability(durability)
            .to(indexing);
        self.set_check_mode(db)
            .with_durability(durability)
            .to(check_mode);
        self.set_verbose_flag(db)
            .with_durability(durability)
            .to(verbose);
        self.set_force_exclude_flag(db)
            .with_durability(durability)
            .to(force_exclude);

        IndexedFiles::freeze(db, self);
    }

    #[salsa::tracked(returns(copy), heap_size=ruff_memory_usage::heap_size)]
    pub fn program(self, db: &dyn Db) -> Program<'_> {
        Program::from_settings(db, self.program_settings(db))
    }

    /// Extract dependency information for the resolved Python environment. Unrelated settings and
    /// source ranges do not invalidate import inference when the extracted information is equal.
    #[salsa::tracked(returns(ref), heap_size=ruff_memory_usage::heap_size)]
    pub(crate) fn dependency_metadata(
        self,
        db: &dyn Db,
    ) -> Result<Option<Box<DependencyMetadata>>, DependencyMetadataError> {
        let metadata = self.metadata(db);
        let Some(workspace) = metadata.uv_workspace_metadata() else {
            tracing::debug!(
                "Skipping dependency checks for '{}': no uv workspace metadata is available",
                metadata.root(),
            );
            return Ok(None);
        };
        let environment = workspace
            .environment()
            .ok_or(DependencyMetadataError::MissingEnvironment)?;
        // Track the path before resolving it, so a synced change can invalidate the result.
        if let Ok(directory) = system_path_to_directory(db, environment) {
            let _ = directory.revision(db);
        }
        let canonical_environment =
            db.system()
                .canonicalize_path(environment)
                .map_err(|error| {
                    // If `.venv` points to `env`, deleting `env` makes this fail before we read
                    // the target's directory status below. Salsa then drops that dependency,
                    // so recreating `env` and syncing only its path won't invalidate the cached
                    // error. Retry on the next revision so dependency checks can recover.
                    db.report_untracked_read();
                    DependencyMetadataError::InvalidEnvironment {
                        path: environment.to_path_buf(),
                        message: error.to_string().into(),
                    }
                })?;
        // Changes may be reported for the canonical target instead of the symlink.
        let _ = system_path_to_directory(db, &canonical_environment);
        let program_settings = self.program_settings(db);
        let selected_environment = program_settings
            .python_environment
            .as_ref()
            .map_err(|error| DependencyMetadataError::EnvironmentResolution(error.message.clone()))?
            .as_ref()
            .ok_or(DependencyMetadataError::MissingSelectedEnvironment)?;

        // An explicit Python environment can override uv's selection. Its installed modules may
        // belong to different distributions, so uv's ownership map cannot describe those imports.
        if selected_environment.sys_prefix().as_std_path() != canonical_environment.as_std_path() {
            return Err(DependencyMetadataError::EnvironmentMismatch {
                selected: selected_environment.sys_prefix().to_path_buf(),
                selected_origin: selected_environment.origin().to_string().into(),
                uv: canonical_environment,
            });
        }

        workspace
            .dependency_metadata()
            .map(|metadata| Some(Box::new(metadata)))
    }

    pub fn update_program(self, db: &mut dyn Db, settings: ProgramSettings) {
        if self.program_settings(db) != &settings {
            settings.search_paths.try_register_static_roots(db);
            self.set_program_settings(db).to(settings);
        }
    }

    /// Update or clear the environment error while retaining the last working search paths.
    fn update_environment_error(self, db: &mut dyn Db, error: &ToProgramSettingsError) {
        let mut settings = self.program_settings(db).clone();
        let last_usable = match settings.python_environment {
            Ok(environment) => environment,
            Err(error) => error.last_usable,
        };
        settings.python_environment = match error {
            ToProgramSettingsError::PythonEnvironment(error) => Err(PythonEnvironmentError {
                message: error.to_string().into(),
                last_usable,
            }),
            _ => Ok(last_usable),
        };
        self.update_program(db, settings);
    }

    pub fn root(self, db: &dyn Db) -> &SystemPath {
        self.metadata(db).root()
    }

    pub fn name(self, db: &dyn Db) -> &str {
        self.metadata(db).name()
    }

    /// Returns the resolved linter rules for the project.
    ///
    /// This is a salsa query to prevent re-computing queries if other, unrelated
    /// settings change. For example, we don't want that changing the terminal settings
    /// invalidates any type checking queries.
    #[salsa::tracked(returns(deref), heap_size=ruff_memory_usage::heap_size)]
    pub fn rules(self, db: &dyn Db) -> Arc<RuleSelection> {
        self.settings(db).to_rules()
    }

    /// Returns whether `path` is included by the indexing policy and project file filters.
    ///
    /// Unlike [Self::files], this method does not respect `.gitignore` files. It only checks
    /// the project's include and exclude settings as well as the paths that were passed to `ty check <paths>`.
    /// This means, that this method is an over-approximation of `Self::files` and may return `true` for paths
    /// that won't be included when checking the project because they're ignored in a `.gitignore` file.
    pub fn is_file_included(self, db: &dyn Db, path: &SystemPath) -> IncludeResult {
        ProjectFilesFilter::from_project(db, self)
            .is_file_included(path, GlobFilterCheckMode::Adhoc)
    }

    fn is_directory_included(self, db: &dyn Db, path: &SystemPath) -> bool {
        matches!(
            ProjectFilesFilter::from_project(db, self)
                .is_directory_included(path, GlobFilterCheckMode::Adhoc),
            IncludeResult::Included { .. }
        )
    }

    /// Rediscovers this project from `path` and applies its metadata and settings.
    /// If discovery fails, the project is left unchanged.
    fn rediscover(
        self,
        db: &mut dyn Db,
        path: &SystemPath,
        workspace: uv::UvWorkspace,
    ) -> Result<ProjectReloadResult, ProjectMetadataError> {
        let metadata = self.metadata(db).rediscover(db.system(), path, workspace)?;
        Ok(self.apply_rediscovered_metadata(db, metadata))
    }

    fn apply_rediscovered_metadata(
        self,
        db: &mut dyn Db,
        metadata: ProjectMetadata,
    ) -> ProjectReloadResult {
        metadata.try_add_project_root(db);
        let merged_options = metadata.to_merged_options();

        let program_settings_diagnostics =
            match merged_options.to_program_settings(db.system(), db.vendored(), &FallibleStrategy)
            {
                Ok((program_settings, diagnostics)) => {
                    self.update_program(db, program_settings);
                    diagnostics
                }
                Err(error) => {
                    tracing::error!(
                        "Failed to convert metadata to program settings, \
                         continuing without applying them: {error}"
                    );
                    self.update_environment_error(db, &error);
                    Vec::new()
                }
            };

        let (settings, mut settings_diagnostics) =
            match merged_options.to_settings(db, &FallibleStrategy) {
                Ok((settings, diagnostics)) => (Some(settings), diagnostics),
                Err(error) => {
                    tracing::warn!(
                        "Keeping old project configuration because loading the new \
                         settings failed with: {error}"
                    );
                    (None, vec![error.into_diagnostic()])
                }
            };
        settings_diagnostics.extend(
            program_settings_diagnostics
                .into_iter()
                .map(|diagnostic| diagnostic.into_diagnostic(db)),
        );

        tracing::debug!("Reloading project after structural change");
        self.reload(db, metadata, settings, settings_diagnostics)
    }

    /// Reload the project after its metadata or settings have changed.
    pub fn reload(
        self,
        db: &mut dyn Db,
        metadata: ProjectMetadata,
        settings: Option<Settings>,
        settings_diagnostics: Vec<OptionDiagnostic>,
    ) -> ProjectReloadResult {
        tracing::debug!("Reloading project");
        let metadata_changed = &metadata != self.metadata(db);
        let root_changed = metadata.root() != self.root(db);
        let (settings_changed, files_changed) = if let Some(settings) = settings
            && self.settings(db) != &settings
        {
            let files_changed = root_changed || settings.src() != self.settings(db).src();
            self.set_settings(db).to(Box::new(settings));
            (true, files_changed)
        } else {
            (false, root_changed)
        };

        if self.settings_diagnostics(db) != settings_diagnostics {
            self.set_settings_diagnostics(db).to(settings_diagnostics);
        }

        if files_changed {
            // The project file set only depends on the project root, explicit check paths,
            // force-exclude, and `src` settings. Check paths and force-exclude are updated
            // through their own setters, so a config reload only needs to reindex when the
            // root or resolved `src` settings changed.
            self.reload_files(db);
        }

        if metadata_changed {
            self.set_metadata(db).to(Box::new(metadata));
        }

        if metadata_changed || settings_changed {
            ProjectReloadResult::Changed { files_changed }
        } else {
            ProjectReloadResult::Unchanged
        }
    }

    /// Replace stored settings diagnostics after recomputing program settings.
    ///
    /// This is used when a change affects [`ty_python_core::program::ProgramSettings`] without
    /// reloading the full project.
    fn update_settings_diagnostics(
        self,
        db: &mut dyn Db,
        settings_diagnostics: Vec<OptionDiagnostic>,
    ) {
        if self.settings_diagnostics(db) != settings_diagnostics {
            self.set_settings_diagnostics(db).to(settings_diagnostics);
        }
    }

    /// Returns the effective check mode, which may differ from the one explicitly requested.
    ///
    /// Specifically, when indexing is disabled, project-wide checks cover only open files.
    fn effective_check_mode(self, db: &dyn Db) -> CheckMode {
        match self.indexing_mode(db) {
            ProjectIndexing::Disabled => CheckMode::OpenFiles,
            ProjectIndexing::ProjectRoot | ProjectIndexing::Paths(_) => self.check_mode(db),
        }
    }

    /// Checks the project and its dependencies according to the project's check mode.
    fn check(self, db: &ProjectDatabase, reporter: &mut dyn ProgressReporter) {
        let project_span = tracing::debug_span!("Project::check");
        let _span = project_span.enter();

        tracing::debug!(
            "Checking {} in project '{name}'",
            self.effective_check_mode(db),
            name = self.name(db)
        );

        let mut diagnostics = self.check_settings(db);

        let files = ProjectFiles::new(db, self);
        reporter.set_files(files.len());

        diagnostics.extend_from_slice(files.diagnostics());

        reporter.report_diagnostics(db, diagnostics);

        let reporter: &dyn ProgressReporter = reporter;
        let check_start = ruff_db::Instant::now();
        let initial_full_check =
            matches!(files, ProjectFiles::Indexed(_)) && !db.has_completed_full_check();

        files.check_in_parallel(db, initial_full_check, |db, file| {
            db.unwind_if_revision_cancelled();

            if db.uv_environments().is_initialization_pending(db, file) {
                tracing::debug!(
                    "Deferring diagnostics for `{}` until its first uv sync completes",
                    file.path(db)
                );
                reporter.report_checked_file(db, file, &[]);
                return;
            }

            let check_file_span = tracing::debug_span!(parent: &project_span, "check_file", ?file);
            let _entered = check_file_span.entered();
            let program_file = db.program_file(file);

            match check_program_file(db, program_file) {
                Ok(diagnostics) => {
                    reporter.report_checked_file(db, file, diagnostics);

                    // Scripts with invalid settings are never parsed by `check_file_impl`.
                    if Script::for_file(db, file).is_none_or(|script| script.has_valid_settings(db))
                    {
                        clear_closed_file_ast(db, program_file);
                    }
                }
                Err(diagnostic) => {
                    reporter.report_checked_file(db, file, &[diagnostic]);
                }
            }
        });

        // A cancelled check unwinds before this point, so its retry can still start large files first.
        if initial_full_check {
            db.mark_full_check_completed();
        }

        tracing::debug!(
            "Checking all files took {:.3}s",
            check_start.elapsed().as_secs_f64(),
        );
    }

    /// Opens a file in the project.
    pub fn open_file(self, db: &mut dyn Db, file: File) {
        tracing::debug!("Opening file `{}`", file.path(db));

        let mut open_files = self.take_open_files(db);
        open_files.insert(file);
        self.set_open_files(db, open_files);
    }

    /// Closes a file in the project.
    pub fn close_file(self, db: &mut dyn Db, file: File) -> bool {
        tracing::debug!("Closing file `{}`", file.path(db));

        let mut open_files = self.take_open_files(db);
        let removed = open_files.remove(&file);
        self.set_open_files(db, open_files);

        removed
    }

    pub fn set_included_paths(self, db: &mut dyn Db, paths: Vec<SystemPathBuf>) {
        tracing::debug!("Setting included paths: {paths}", paths = paths.len());

        self.set_indexing(
            db,
            if paths.is_empty() {
                ProjectIndexing::ProjectRoot
            } else {
                ProjectIndexing::Paths(ExplicitCheckPaths::new(paths))
            },
        );
    }

    /// Changes project-file discovery and invalidates any previously indexed membership.
    fn set_indexing(self, db: &mut dyn Db, indexing: ProjectIndexing) {
        self.set_indexing_mode(db).to(indexing);
        self.reload_files(db);
    }

    pub fn set_verbose(self, db: &mut dyn Db, verbose: bool) {
        if self.verbose_flag(db) != verbose {
            self.set_verbose_flag(db).to(verbose);
        }
    }

    fn verbose(self, db: &dyn Db) -> bool {
        self.verbose_flag(db)
    }

    pub fn set_force_exclude(self, db: &mut dyn Db, force: bool) {
        if self.force_exclude_flag(db) != force {
            self.set_force_exclude_flag(db).to(force);
        }
    }

    fn force_exclude(self, db: &dyn Db) -> bool {
        self.force_exclude_flag(db)
    }

    /// Returns the paths that should be checked, sorted by path component.
    ///
    /// The default is to check the entire project in which case this method returns
    /// the project root. However, users can specify to only check specific sub-folders or
    /// even files of a project by using `ty check <paths>`. In that case, this method
    /// returns the provided absolute paths.
    ///
    /// Note: The CLI doesn't prohibit users from specifying paths outside the project root.
    /// This can be useful to check arbitrary files, but it isn't something we recommend.
    /// We should try to support this use case but it's okay if there are some limitations around it.
    fn included_paths_or_root(self, db: &dyn Db) -> &[SystemPathBuf] {
        match self.indexing_mode(db) {
            ProjectIndexing::ProjectRoot => std::slice::from_ref(&self.metadata(db).root),
            ProjectIndexing::Paths(paths) => &paths.0,
            ProjectIndexing::Disabled => &[],
        }
    }

    /// Returns the open files in the project.
    fn open_files(self, db: &dyn Db) -> &FxHashSet<File> {
        self.open_fileset(db)
    }

    /// Sets the open files in the project.
    #[tracing::instrument(level = "debug", skip(self, db))]
    pub fn set_open_files(self, db: &mut dyn Db, open_files: FxHashSet<File>) {
        tracing::debug!("Set open project files (count: {})", open_files.len());

        self.set_open_fileset(db).to(open_files);
    }

    /// Permanently marks the project as never having open files, so reads of the
    /// open-file state record no salsa dependency. Any later write panics.
    fn freeze_open_files(self, db: &mut dyn Db) {
        self.set_open_fileset(db)
            .with_durability(Durability::NEVER_CHANGE)
            .to(FxHashSet::default());
    }

    /// This takes the open files from the project and returns them.
    fn take_open_files(self, db: &mut dyn Db) -> FxHashSet<File> {
        tracing::debug!("Take open project files");

        // Salsa will cancel any pending queries and remove its own reference to `open_files`
        // so that the reference counter to `open_files` now drops to 1.
        self.set_open_fileset(db).to(FxHashSet::default())
    }

    #[tracing::instrument(level = "debug", skip(self, db))]
    pub fn remove_file(self, db: &mut dyn Db, file: File) {
        tracing::debug!(
            "Removing file `{}` from project `{}`",
            file.path(db),
            self.name(db)
        );

        let Some(mut index) = IndexedFiles::indexed_mut(db, self) else {
            return;
        };

        index.remove(file);
    }

    /// Removes all indexed project files under `paths`.
    ///
    /// This is a no-op if the project files are still lazily indexed.
    #[tracing::instrument(level = "debug", skip(self, db, paths))]
    fn remove_files_under<P, I>(self, db: &mut dyn Db, paths: I)
    where
        I: IntoIterator<Item = P>,
        P: AsRef<SystemPath>,
    {
        let paths = deduplicate_nested_paths(
            paths
                .into_iter()
                .map(|path| SystemPath::absolute(path, db.system().current_directory())),
        )
        .collect::<BTreeSet<_>>();

        if paths.is_empty() {
            return;
        }

        if self.file_set(db).is_lazy() {
            return;
        }

        let files_to_remove = {
            let files = self.files(db);
            files
                .iter()
                .filter(|file| {
                    file.path(db).as_system_path().is_some_and(|file_path| {
                        paths
                            .range(..=file_path.to_path_buf())
                            .next_back()
                            .is_some_and(|path| file_path.starts_with(path))
                    })
                })
                .collect::<Vec<_>>()
        };

        if files_to_remove.is_empty() {
            return;
        }

        let Some(mut index) = IndexedFiles::indexed_mut(db, self) else {
            return;
        };

        for file in files_to_remove {
            index.remove(file);
        }
    }

    fn add_file(self, db: &mut dyn Db, file: File, is_script: bool) {
        tracing::debug!(
            "Adding file `{}` to project `{}`",
            file.path(db),
            self.name(db)
        );

        let Some(mut index) = IndexedFiles::indexed_mut(db, self) else {
            return;
        };

        index.insert(file, is_script);
    }

    /// Replaces the diagnostics from indexing the project files with `diagnostics`.
    ///
    /// This is a no-op if the project files haven't been indexed yet.
    fn replace_index_diagnostics(self, db: &mut dyn Db, diagnostics: Vec<Diagnostic>) {
        // Check before acquiring a mutable index, which cancels pending queries.
        match self.file_set(db).get() {
            Index::Lazy(_) => return,
            Index::Indexed(index) if index.diagnostics() == diagnostics => return,
            Index::Indexed(_) => {}
        }

        let Some(mut index) = IndexedFiles::indexed_mut(db, self) else {
            return;
        };

        index.set_diagnostics(diagnostics);
    }

    /// Returns whether `path` itself is an explicit check path.
    ///
    /// Including a parent directory does not count as explicitly including the file.
    fn is_file_explicitly_included(self, db: &dyn Db, path: &SystemPath) -> bool {
        self.included_paths_or_root(db)
            .binary_search_by(|root| root.as_path().cmp(path))
            .is_ok()
    }

    /// Returns the files belonging to this project.
    pub fn files(self, db: &dyn Db) -> Indexed<'_> {
        let files = self.file_set(db);

        match files.get() {
            Index::Lazy(vacant) => {
                let _entered =
                    tracing::debug_span!("Project::index_files", project = %self.name(db))
                        .entered();
                let start = ruff_db::Instant::now();

                let walker = ProjectFilesWalker::full();
                let (files, diagnostics) = walker.collect_vec(db);

                tracing::info!(
                    "Indexed {} file(s) in {:.3}s",
                    files.len(),
                    start.elapsed().as_secs_f64()
                );
                vacant.set(files, diagnostics)
            }
            Index::Indexed(indexed) => indexed,
        }
    }

    /// Returns all scripts in the project, including explicitly opened scripts.
    ///
    /// Scripts are identified solely by the presence of a PEP 723 script metadata block.
    /// For open files, this includes unsaved changes.
    pub fn script_files(self, db: &dyn Db) -> ScriptFiles<'_> {
        ScriptFiles {
            db,
            indexed: self.files(db),
            open_files: self.open_files(db),
        }
    }

    /// Returns the scripts whose uv environments need preparing at startup or after a reload.
    pub fn scripts_to_synchronize(self, db: &dyn Db) -> Vec<File> {
        // Discovering scripts reads every project file. Keep the index lazy when
        // no environment synchronization will be requested.
        if self.metadata(db).script_uv_override() == Some(false) {
            return Vec::new();
        }
        self.script_files(db).iter().collect()
    }

    fn reload_files(self, db: &mut dyn Db) {
        tracing::debug!("Reloading files for project `{}`", self.name(db));

        if !self.file_set(db).is_lazy() {
            // Force a re-index of the files in the next revision.
            self.set_file_set(db).to(IndexedFiles::lazy());
        }
    }

    /// Check if the project's settings have any issues
    pub fn check_settings(&self, db: &dyn Db) -> Vec<Diagnostic> {
        let metadata = self.metadata(db);
        let uv_diagnostic = metadata.uv_diagnostic(db).or_else(|| {
            let workspace = metadata.uv_workspace_metadata()?;
            let error = self.dependency_metadata(db).as_ref().err()?;
            let mut diagnostic = error.to_diagnostic(DependencyProjectKind::Project);
            if let Ok(file) =
                system_path_to_file(db, workspace.workspace_root().join("pyproject.toml"))
            {
                let mut annotation = Annotation::primary(Span::from(file));
                annotation.hide_snippet(true);
                diagnostic.annotate(annotation);
            }
            Some(diagnostic)
        });

        self.settings_diagnostics(db)
            .iter()
            .map(OptionDiagnostic::to_diagnostic)
            .chain(uv_diagnostic)
            .chain(baseline::settings_diagnostic(db))
            .collect()
    }
}

/// The paths passed to `ty check`, sorted by path component.
#[derive(Debug, Clone, PartialEq, Eq, get_size2::GetSize)]
pub struct ExplicitCheckPaths(Box<[SystemPathBuf]>);

impl ExplicitCheckPaths {
    fn new(mut paths: Vec<SystemPathBuf>) -> Self {
        paths.sort_unstable();
        Self(paths.into_boxed_slice())
    }
}

/// An iterable view of a project's scripts.
pub struct ScriptFiles<'db> {
    db: &'db dyn Db,
    indexed: Indexed<'db>,
    open_files: &'db FxHashSet<File>,
}

impl ScriptFiles<'_> {
    /// Iterates over the scripts without duplicates.
    pub fn iter(&self) -> impl Iterator<Item = File> + '_ {
        let indexed = self.indexed.scripts();
        indexed.iter().copied().chain(
            self.open_files.iter().copied().filter(move |file| {
                !indexed.contains(file) && script_tag(self.db, *file).is_some()
            }),
        )
    }
}

fn check_file(db: &dyn Db, file: File) -> Vec<Diagnostic> {
    if !should_report_diagnostics(db, file) {
        return Vec::new();
    }

    check_program_file(db, db.program_file(file))
        .map(<[Diagnostic]>::to_vec)
        .unwrap_or_else(|diagnostic| vec![diagnostic])
}

/// Returns whether semantic checking and semantic diagnostics should run for `file`.
///
/// Scripts with invalid configuration still produce configuration diagnostics and retain a program
/// for editor operations, but their semantic diagnostics must not be reported.
/// Call this outside Salsa queries because uv initialization progress is untracked.
pub fn should_check_semantics(db: &dyn Db, file: File) -> bool {
    if !should_report_diagnostics(db, file) {
        return false;
    }

    let Some(script) = Script::for_file(db, file) else {
        return true;
    };

    script.has_valid_settings(db)
}

/// Whether this is a first-party file, independently of which files receive diagnostics.
#[salsa::tracked(returns(copy))]
pub(crate) fn is_project_file(db: &dyn Db, file: File) -> bool {
    if file.path(db).is_vendored_path() {
        return false;
    }

    let project = db.project();
    // Indexed files should not depend on changes to the open-file set.
    project.files(db).contains(file) || project.open_files(db).contains(&file)
}

/// In open-files mode, only report diagnostics while the file is open, even if
/// we already collected them while resolving an import.
///
/// Call this outside Salsa queries because uv initialization progress is untracked.
fn should_report_diagnostics(db: &dyn Db, file: File) -> bool {
    let project = db.project();
    if project.effective_check_mode(db) == CheckMode::OpenFiles
        && !project.open_files(db).contains(&file)
    {
        tracing::trace!(
            "Not reporting diagnostics for {} because it is not open",
            file.path(db)
        );
        return false;
    }

    should_check_file(db, file) && !db.uv_environments().is_initialization_pending(db, file)
}

fn should_check_file(db: &dyn Db, file: File) -> bool {
    match file.path(db) {
        FilePath::System(_) => should_check_system_file(db, file),
        FilePath::SystemVirtual(_) => true,
        FilePath::Vendored(path) => {
            tracing::trace!("Not checking {path} because it is a vendored path");
            false
        }
    }
}

/// Returns whether to collect diagnostics for a system file.
///
/// Both modes check open files. For closed files, [`CheckMode::OpenFiles`] uses the
/// language server's inclusion rules and [`CheckMode::AllFiles`] uses the project index.
///
/// This query provides a per-file backdating boundary around the project-wide file sets. Updating
/// either set can revalidate this query, but Salsa can backdate unchanged results before invalidation
/// reaches semantic-index and type-inference queries.
#[salsa::tracked(returns(copy))]
fn should_check_system_file(db: &dyn Db, file: File) -> bool {
    let project = db.project();
    let path = file
        .path(db)
        .as_system_path()
        .expect("Expected a system file");

    // NOTE: The tracing messages below were added because whether a file should be checked or not
    // can sometimes be at the root of confusing UX like "diagnostics all of a sudden stopped
    // working." Having a trace message indicating why a particular file isn't being checked can
    // be quite helpful for narrowing down the issue. The messages are at TRACE because they are
    // extremely noisy.

    match project.check_mode(db) {
        CheckMode::OpenFiles => {
            // Check the path first so we don't walk the project or depend on the open file set
            // for included files. Opening or closing one can then reuse its index and inferred types.
            let should_check = project.is_file_included(db, path).is_included()
                || project.open_files(db).contains(&file);
            if !should_check {
                tracing::trace!(
                    "Not checking {path} because check mode is `OpenFiles` \
                     and it is neither included nor open"
                );
            }
            should_check
        }
        CheckMode::AllFiles => {
            // We also check the open file set. In theory, we shouldn't need to do this since it is
            // accounted for by the virtual file check (for the case when a file wants to be checked
            // but isn't saved to disk yet). However, not all clients follow the LSP convention that
            // URIs for documents not on disk yet use the `untitled://...` scheme. That is, we assume
            // that a `file://...` scheme corresponds to a saved file on disk, and anything else is
            // "virtual." For example, neovim uses `file://...` even for an open buffer that does not
            // correspond to a file saved to disk yet.
            let should_check =
                project.files(db).contains(file) || project.open_files(db).contains(&file);
            if !should_check {
                tracing::trace!(
                    "Not checking {path} because check mode is `AllFiles` \
                     and it is not a virtual path, in the project files \
                     or in the open file set"
                );
            }
            should_check
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProjectReloadResult {
    /// Neither project metadata nor settings changed.
    Unchanged,
    /// Project metadata or settings changed.
    Changed {
        /// Whether the indexed project files changed.
        files_changed: bool,
    },
}

/// Releases a closed file's AST after the reporter has finished using it.
///
/// Clear ASTs as we go during a cold check or a rule change to limit peak memory.
/// On subsequent checks, Salsa can validate this query without fetching an evicted
/// `parsed_module` just to clear it. If a change in another file causes us to reload
/// this AST, leave it to normal cache eviction.
#[salsa::tracked(returns(copy), heap_size=ruff_memory_usage::heap_size)]
fn clear_closed_file_ast(db: &dyn Db, file: ProgramFile<'_>) {
    let source_file = file.file(db);
    if !db.is_open_file(source_file) {
        // Changing the rules can reload every AST in the project even when no source changed.
        let _ = db.rule_selection(source_file);
        parsed_module(db, file.python_file(db)).clear();
    }
}

fn check_program_file<'db>(
    db: &'db dyn Db,
    file: ProgramFile<'db>,
) -> Result<&'db [Diagnostic], Diagnostic> {
    let start = ruff_db::Instant::now();

    // Prefetching runs outside of the file-scoped Salsa query, allowing us to check
    // scopes in parallel while retaining cached inference for the outer file.
    let result = prefetch::prefetch_scopes(db, file)
        .and_then(|()| check_file_impl(db, file).map_err(Clone::clone));

    let elapsed = start.elapsed();
    if elapsed >= Duration::from_millis(100) {
        tracing::info!(
            "Checking file `{path}` took more than 100ms ({elapsed:?})",
            path = file.file(db).path(db)
        );
    }

    result
}

#[salsa::tracked(returns(as_deref), heap_size=ruff_memory_usage::heap_size)]
pub(crate) fn check_file_impl(
    db: &dyn Db,
    file: ProgramFile<'_>,
) -> Result<Box<[Diagnostic]>, Diagnostic> {
    let source_file = file.file(db);
    {
        let db = AssertUnwindSafe(db);
        match catch(&**db, source_file, || {
            let script = Script::for_file(*db, source_file);
            if let Some(script) = script
                && !script.has_valid_settings(*db)
            {
                return Ok(script.settings_diagnostics(*db).to_vec().into_boxed_slice());
            }

            let diagnostics = ty_python_semantic::check_file(*db, file)?;
            let Some(script) = script else {
                return Ok(diagnostics);
            };

            let settings_diagnostics = script.settings_diagnostics(*db);
            let dependency_diagnostic =
                script.dependency_metadata(*db).as_ref().err().map(|error| {
                    let mut diagnostic = error.to_diagnostic(DependencyProjectKind::Script);
                    let mut annotation = Annotation::primary(Span::from(source_file));
                    annotation.hide_snippet(true);
                    diagnostic.annotate(annotation);
                    diagnostic
                });
            if settings_diagnostics.is_empty() && dependency_diagnostic.is_none() {
                return Ok(diagnostics);
            }

            let mut diagnostics = diagnostics.into_vec();
            diagnostics.extend(settings_diagnostics.iter().cloned());
            diagnostics.extend(dependency_diagnostic);
            Ok(diagnostics.into_boxed_slice())
        }) {
            Ok(result) => result.map(|mut diagnostics| {
                baseline::demote_diagnostics(*db, source_file, &mut diagnostics);
                diagnostics
            }),
            Err(diagnostic) => Ok(Box::new([diagnostic])),
        }
    }
}

#[derive(Debug)]
enum ProjectFiles<'a> {
    OpenFiles(&'a FxHashSet<File>),
    Indexed(files::Indexed<'a>),
}

impl<'a> ProjectFiles<'a> {
    fn new(db: &'a dyn Db, project: Project) -> Self {
        match project.effective_check_mode(db) {
            CheckMode::OpenFiles => ProjectFiles::OpenFiles(project.open_files(db)),
            CheckMode::AllFiles => ProjectFiles::Indexed(project.files(db)),
        }
    }

    /// Checks the files in parallel, starting larger files first on the initial full check.
    fn check_in_parallel(
        &self,
        db: &ProjectDatabase,
        initial_full_check: bool,
        check: impl Fn(&ProjectDatabase, File) + Send + Sync,
    ) {
        #[derive(Clone, Copy)]
        enum Job {
            Index(KnownModule),
            Check(File),
        }

        if !initial_full_check || self.len() < 2 || rayon::current_num_threads() == 1 {
            let files: Vec<_> = self.into_iter().collect();
            files.into_par_iter().for_each_with_project_db(db, check);
            return;
        }

        // File discovery and type checking use separate thread pools. Indexing shared
        // stubs during file discovery could exceed TY_MAX_PARALLELISM, so queue them
        // first in the pool that checks project files.
        let files = self.largest_first(db);
        let jobs = prefetch::SHARED_STUBS
            .into_iter()
            .map(Job::Index)
            .chain(files.into_iter().map(Job::Check))
            .collect();

        parallel::schedule_in_order(jobs).for_each_with_project_db(db, |db, job| match job {
            Job::Index(module) => prefetch::prefetch_shared_stub(db, module),
            Job::Check(file) => check(db, file),
        });
    }

    fn largest_first(&self, db: &dyn Db) -> Vec<File> {
        let mut files: Vec<_> = self.into_iter().collect();

        // A large file started late can leave most workers idle. Discovery scans ordinary
        // sources for script tags, so their text is usually cached. Don't load notebooks just to sort.
        files.sort_by_cached_key(|&file| {
            db.unwind_if_revision_cancelled();
            let bytes = if ruff_db::source::is_notebook(db, file) {
                0
            } else {
                ruff_db::source::source_text(db, file).as_str().len()
            };
            std::cmp::Reverse(bytes)
        });

        files
    }

    fn diagnostics(&self) -> &[Diagnostic] {
        match self {
            ProjectFiles::OpenFiles(_) => &[],
            ProjectFiles::Indexed(files) => files.diagnostics(),
        }
    }

    fn len(&self) -> usize {
        match self {
            ProjectFiles::OpenFiles(open_files) => open_files.len(),
            ProjectFiles::Indexed(files) => files.len(),
        }
    }
}

impl<'a> IntoIterator for &'a ProjectFiles<'a> {
    type Item = File;
    type IntoIter = ProjectFilesIter<'a>;

    fn into_iter(self) -> Self::IntoIter {
        match self {
            ProjectFiles::OpenFiles(files) => ProjectFilesIter::OpenFiles(files.iter()),
            ProjectFiles::Indexed(files) => ProjectFilesIter::Indexed(files.into_iter()),
        }
    }
}

enum ProjectFilesIter<'db> {
    OpenFiles(hash_set::Iter<'db, File>),
    Indexed(files::IndexedIter<'db>),
}

impl Iterator for ProjectFilesIter<'_> {
    type Item = File;

    fn next(&mut self) -> Option<Self::Item> {
        match self {
            ProjectFilesIter::OpenFiles(files) => files.next().copied(),
            ProjectFilesIter::Indexed(files) => files.next(),
        }
    }
}

impl FusedIterator for ProjectFilesIter<'_> {}

fn catch<F, R>(db: &dyn Db, file: File, f: F) -> Result<R, Diagnostic>
where
    F: FnOnce() -> R + UnwindSafe,
{
    match ruff_db::panic::catch_unwind(f) {
        Ok(result) => Ok(result),
        Err(error) => {
            match error.payload.downcast_ref::<salsa::Cancelled>() {
                None => {
                    // Add a diagnostic (by not early returning) for
                    // any non Salsa panic (a bug in ty)
                }
                Some(salsa::Cancelled::PropagatedPanic) => {
                    // Add a diagnostic for propagated Salsa panics. That is, query `A`
                    // running on thread `a` depends on query `B` running on thread `b`
                    // and query `B` panics. However, avoid adding such a diagnostic
                    // if query `B` panicked because of a cancellation by calling
                    // `unwind_if_revision_cancelled`.
                    //
                    // The propagated Salsa panic isn't very actionable for users,
                    // but it can be useful to know that file A failed to type check
                    // because file B panicked (both files will have a panic-diagnostic).
                    db.unwind_if_revision_cancelled();
                }

                // For any pending write or local cancellation, resume the panic to abort the outer query.
                Some(_) => {
                    error.resume_unwind();
                }
            }

            let message = error.to_diagnostic_message(Some(file.path(db)));
            let mut diagnostic = Diagnostic::new(DiagnosticId::Panic, Severity::Fatal, message);
            diagnostic.add_bug_sub_diagnostics("%5Bpanic%5D");

            if let Some(backtrace) = error.backtrace {
                match backtrace.status() {
                    BacktraceStatus::Disabled => {
                        diagnostic.sub(SubDiagnostic::new(
                            SubDiagnosticSeverity::Info,
                            "run with `RUST_BACKTRACE=1` environment variable to show the full backtrace information",
                        ));
                    }
                    BacktraceStatus::Captured => {
                        diagnostic.sub(SubDiagnostic::new(
                            SubDiagnosticSeverity::Info,
                            format!("Backtrace:\n{backtrace}"),
                        ));
                    }
                    _ => {}
                }
            }

            if let Some(backtrace) = error.salsa_backtrace {
                salsa::attach(db, || {
                    diagnostic.sub(SubDiagnostic::new(
                        SubDiagnosticSeverity::Info,
                        backtrace.to_string(),
                    ));
                });
            }

            // Report an untracked read because Salsa didn't carry over
            // the dependencies of any query called by `f` because it panicked.
            db.report_untracked_read();

            Err(diagnostic)
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::db::Db as _;
    use crate::db::testing::TestDb;
    use crate::watch::{ChangeEvent, CreatedKind};
    use crate::{IncludeResult, ProjectDatabase, ProjectIndexing, ProjectMetadata};
    use crate::{check_file_impl, clear_closed_file_ast};
    use ruff_db::files::system_path_to_file;
    use ruff_db::parsed::parsed_module;
    use ruff_db::source::source_text;
    use ruff_db::system::{
        DbWithTestSystem, DbWithWritableSystem as _, SystemPath, SystemPathBuf, TestSystem,
    };
    use ruff_db::testing::{assert_function_query_was_not_run, assert_function_query_was_run};
    use salsa::Database as _;
    use ty_python_core::semantic_index;
    use ty_python_semantic::Db as _;
    use ty_python_semantic::types::check_types;

    #[test]
    fn clear_ast_after_configuration_change_with_unchanged_diagnostics() -> anyhow::Result<()> {
        let root = SystemPathBuf::from("/project");
        let mut db = TestDb::new(ProjectMetadata::new("test", root.clone()));
        let path = root.join("main.py");
        db.write_file(&path, "x = 1\n")?;
        let file = system_path_to_file(&db, &path)?;
        let project = db.project();
        let config = root.join("ty.toml");

        let check_and_clear = |db: &TestDb| {
            // Project::check builds the workspace file set before entering any per-file queries.
            assert!(db.project().files(db).contains(file));
            let program_file = db.program_file(file);
            assert!(
                check_file_impl(db, program_file)
                    .as_ref()
                    .unwrap()
                    .is_empty()
            );
            clear_closed_file_ast(db, program_file);
        };

        db.write_file(&config, "[rules]\ninvalid-assignment = 'error'\n")?;
        project.rediscover(&mut db, &root, crate::UvWorkspace::default())?;
        check_and_clear(&db);
        db.take_salsa_events();

        // The file still has no diagnostics, but rechecking it reloads its AST.
        db.write_file(&config, "[rules]\ninvalid-assignment = 'ignore'\n")?;
        project.rediscover(&mut db, &root, crate::UvWorkspace::default())?;
        check_and_clear(&db);
        let events = db.take_salsa_events();
        let program_file = db.program_file(file);
        assert_function_query_was_run(&db, check_file_impl, program_file, &events);
        assert_function_query_was_run(&db, clear_closed_file_ast, program_file, &events);

        check_and_clear(&db);
        let events = db.take_salsa_events();
        let program_file = db.program_file(file);
        assert_function_query_was_not_run(&db, clear_closed_file_ast, program_file, &events);
        Ok(())
    }

    #[test]
    fn leave_ast_to_eviction_after_dependency_change() -> anyhow::Result<()> {
        let root = SystemPathBuf::from("/project");
        let mut db = TestDb::new(ProjectMetadata::new("test", root.clone()));
        let dependency = root.join("dependency.py");
        let path = root.join("main.py");
        db.write_file(&dependency, "value: int = 1\n")?;
        db.write_file(&path, "from dependency import value\nx: int = value\n")?;
        let file = system_path_to_file(&db, &path)?;

        assert!(db.check_file(file).is_empty());
        clear_closed_file_ast(&db, db.program_file(file));
        db.take_salsa_events();

        // The importer needs new diagnostics, but its source and rules haven't changed.
        db.write_file(&dependency, "value: str = 's'\n")?;
        assert_eq!(db.check_file(file).len(), 1);
        clear_closed_file_ast(&db, db.program_file(file));
        let events = db.take_salsa_events();
        let program_file = db.program_file(file);
        assert_function_query_was_run(&db, check_file_impl, program_file, &events);
        assert_function_query_was_not_run(&db, clear_closed_file_ast, program_file, &events);
        Ok(())
    }

    #[test]
    fn clearing_a_closed_file_does_not_reparse_an_evicted_module() -> anyhow::Result<()> {
        let root = SystemPathBuf::from("/project");
        let mut db = TestDb::new(ProjectMetadata::new("test", root.clone()));
        let path = root.join("main.py");
        db.write_file(&path, "x = 1")?;
        let file = system_path_to_file(&db, &path)?;

        clear_closed_file_ast(&db, db.program_file(file));
        let events = db.take_salsa_events();
        let python_file = db.program_file(file).python_file(&db);
        assert_function_query_was_run(&db, parsed_module, python_file, &events);

        // Fill all 200 slots in the parsed module cache with other files.
        for i in 0..200 {
            let path = root.join(format!("other_{i}.py"));
            db.write_file(&path, "")?;
            let other = system_path_to_file(&db, &path)?;
            parsed_module(&db, db.program_file(other).python_file(&db));
        }
        db.trigger_eviction();
        db.take_salsa_events();

        clear_closed_file_ast(&db, db.program_file(file));
        let events = db.take_salsa_events();
        let python_file = db.program_file(file).python_file(&db);
        assert_function_query_was_not_run(&db, parsed_module, python_file, &events);

        // A real request for the AST should still have to parse it.
        parsed_module(&db, python_file);
        let events = db.take_salsa_events();
        let python_file = db.program_file(file).python_file(&db);
        assert_function_query_was_run(&db, parsed_module, python_file, &events);
        Ok(())
    }

    #[test]
    fn check_file_skips_type_checking_when_file_cant_be_read() -> ruff_db::system::Result<()> {
        let project = ProjectMetadata::new("test", SystemPathBuf::from("/"));
        let mut db = TestDb::new(project);
        let path = SystemPath::new("test.py");

        db.write_file(path, "x = 10")?;
        let file = system_path_to_file(&db, path).unwrap();

        // Now the file gets deleted before we had a chance to read its source text.
        db.memory_file_system().remove_file(path)?;
        file.sync(&mut db);

        assert_eq!(source_text(&db, file).as_str(), "");
        assert_eq!(
            check_file_impl(&db, db.program_file(file))
                .as_ref()
                .unwrap_err()
                .headline_message()
                .to_string(),
            "Failed to read file: No such file or directory".to_string()
        );

        let events = db.take_salsa_events();
        assert_function_query_was_not_run(&db, check_types, db.program_file(file), &events);

        // The user now creates a new file with an empty text. The source text
        // content returned by `source_text` remains unchanged, but the diagnostics should get updated.
        db.write_file(path, "").unwrap();

        assert_eq!(source_text(&db, file).as_str(), "");
        assert_eq!(
            check_file_impl(&db, db.program_file(file))
                .as_ref()
                .unwrap()
                .iter()
                .map(|diagnostic| diagnostic.headline_message().to_string())
                .collect::<Vec<_>>(),
            vec![] as Vec<String>
        );

        Ok(())
    }

    #[test]
    fn explicit_file_under_an_excluded_directory() -> ruff_db::system::Result<()> {
        let root = SystemPathBuf::from("/project");
        let path = root.join("dist/keep.py");
        let mut db = TestDb::new(ProjectMetadata::new("test", root.clone()));
        let project = db.project();
        db.write_file(&path, "")?;
        let file = system_path_to_file(&db, &path).unwrap();

        project.set_included_paths(&mut db, vec![path.clone(), root]);
        assert!(project.is_file_included(&db, &path).is_included());
        assert!(project.files(&db).contains(file));

        project.set_force_exclude(&mut db, true);
        project.reload_files(&mut db);
        assert!(!project.is_file_included(&db, &path).is_included());
        assert!(!project.files(&db).contains(file));
        Ok(())
    }

    #[test]
    fn opening_a_dependency_enables_diagnostic_indexing() -> anyhow::Result<()> {
        let metadata = ProjectMetadata::new("test", SystemPathBuf::from("/project"));
        let mut db = TestDb::new(metadata);
        let path = "/deps/library.py";
        db.write_file(path, "if (value := 1):\n    return\n")?;
        let file = system_path_to_file(&db, path)?;
        let module = parsed_module(&db, db.program_file(file).python_file(&db)).load(&db);
        let condition = &module.syntax().body[0].as_if_stmt().unwrap().test;

        let check_index = |db: &TestDb, checked: bool| {
            let index = semantic_index(db, db.program_file(file));
            assert!(
                index
                    .try_definition(db, condition.as_named_expr().unwrap())
                    .is_some()
            );
            assert_eq!(index.is_boolean_test_root(condition), checked);
            assert_eq!(index.semantic_syntax_errors().len(), usize::from(checked));
        };

        let project = db.project();
        check_index(&db, false);
        project.open_file(&mut db, file);
        check_index(&db, true);
        project.close_file(&mut db, file);
        check_index(&db, false);
        Ok(())
    }

    #[test]
    fn explicit_nested_included_file_is_a_literal_match() {
        let root = SystemPathBuf::from("/project");
        let explicit_file = root.join("build/keep.txt");
        let sibling = root.join("other.py");
        let project = ProjectMetadata::new("test", root.clone());
        let mut db = TestDb::new(project);
        let project = db.project();

        project.set_included_paths(&mut db, vec![root, explicit_file.clone()]);
        assert!(project.is_file_included(&db, &sibling).is_included());

        assert_eq!(
            project.is_file_included(&db, &explicit_file),
            IncludeResult::Included {
                literal_match: Some(true)
            }
        );
    }

    #[test]
    fn disabling_indexing_limits_checks_to_open_files_until_reenabled() -> anyhow::Result<()> {
        let system = TestSystem::default();
        let root = SystemPathBuf::from("/project");
        let open_path = root.join("open.py");
        let closed_path = root.join("closed.py");
        system
            .memory_file_system()
            .write_files_all([(&open_path, "missing"), (&closed_path, "missing")])?;
        let metadata = ProjectMetadata::discover(&root, &system)?;
        let mut db = ProjectDatabase::fallible(metadata, system)?;
        let project = db.project();
        let open_file = system_path_to_file(&db, &open_path)?;
        let closed_file = system_path_to_file(&db, &closed_path)?;
        project.open_file(&mut db, open_file);

        let diagnostic_files = |db: &ProjectDatabase| {
            let mut files: Vec<_> = db
                .check()
                .iter()
                .map(|diagnostic| {
                    diagnostic
                        .primary_span()
                        .expect("expected a source diagnostic")
                        .expect_ty_file()
                })
                .collect();
            files.sort_unstable();
            files
        };

        project.set_indexing(&mut db, ProjectIndexing::Disabled);
        assert_eq!(diagnostic_files(&db), [open_file]);

        let mut both_files = [open_file, closed_file];
        both_files.sort_unstable();
        project.set_indexing(&mut db, ProjectIndexing::ProjectRoot);
        assert_eq!(diagnostic_files(&db), both_files);

        Ok(())
    }

    #[test]
    fn configuration_reload_preserves_disabled_indexing() -> anyhow::Result<()> {
        let system = TestSystem::default();
        let root = SystemPathBuf::from("/project");
        system
            .memory_file_system()
            .write_file_all(root.join("main.py"), "value = 1")?;
        let metadata = ProjectMetadata::discover(&root, &system)?;
        let mut db = ProjectDatabase::fallible(metadata, system)?;
        let project = db.project();
        project.set_indexing(&mut db, ProjectIndexing::Disabled);

        let config = root.join("ty.toml");
        db.write_file(&config, "[src]\nexclude = ['ignored.py']")?;
        let change = db.apply_changes(&[ChangeEvent::Created {
            path: config,
            kind: CreatedKind::File,
        }]);

        assert!(change.project_changed());
        assert!(project.files(&db).is_empty());

        Ok(())
    }
}
