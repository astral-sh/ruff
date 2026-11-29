use crate::db::{CheckMode, Db, ProjectDatabase};
use crate::script::script_tag;
use crate::watch::{ChangeEvent, ChangedKind, CreatedKind, DeletedKind};
use crate::{GlobFilterCheckMode, ProjectMetadata, ProjectReloadResult, UvWorkspace};
use std::collections::BTreeSet;

use crate::walk::{ProjectFilesWalker, create_walker_builder};
use ruff_db::Db as _;
use ruff_db::files::{File, Files, system_path_to_file};
use ruff_db::source::{is_notebook, source_text};
use ruff_db::system::{SystemPath, SystemPathBuf};
use rustc_hash::{FxHashMap, FxHashSet};
use ty_module_resolver::system_module_search_paths;
use ty_python_core::program::FallibleStrategy;
use ty_python_semantic::{PythonEnvironment, VirtualEnvironmentCandidates};

/// Represents the result of applying changes to the project database.
pub struct ChangeResult {
    project_changed: bool,
    project_sync_path: Option<SystemPathBuf>,
    changed_files: ChangedFiles,
}

impl ChangeResult {
    /// Returns `true` if the project structure has changed.
    pub fn project_changed(&self) -> bool {
        self.project_changed
    }

    /// The directory whose uv project metadata needs refreshing, if any.
    ///
    /// This may be an ancestor of the previous project root if that directory was deleted.
    pub fn project_sync_path(&self) -> Option<&SystemPath> {
        self.project_sync_path.as_deref()
    }

    /// Returns the scripts whose environments may need synchronization after these file events.
    ///
    /// Returns no scripts if the project was unindexed when the changes were applied.
    /// Otherwise, only includes scripts in [`crate::Project::files`], reindexing if needed.
    ///
    /// The result may include scripts with unsaved changes to their PEP 723 metadata.
    /// Callers must defer environment synchronization until those changes are saved:
    /// uv reads the file from disk, not the editor buffer.
    pub fn scripts_to_synchronize(&self, db: &dyn Db) -> Vec<File> {
        if db.project().metadata(db).script_uv_override() == Some(false) {
            return Vec::new();
        }
        match &self.changed_files {
            ChangedFiles::Unindexed => Vec::new(),
            ChangedFiles::Known(changed_files) => {
                if changed_files.is_empty() {
                    return Vec::new();
                }

                let indexed = db.project().files(db);
                changed_files
                    .intersection(indexed.scripts())
                    .copied()
                    .collect()
            }
            ChangedFiles::Unknown => db.project().files(db).scripts().iter().copied().collect(),
        }
    }
}

enum ChangedFiles {
    /// The project was unindexed when the changes were applied.
    Unindexed,
    /// The set of files that were created, opened, or modified. This set may be empty.
    ///
    /// For example, editing `main.py` includes that file. Files excluded by path or ignore rules
    /// are not listed.
    ///
    /// The project's files are indexed and reflect these changes when
    /// [`ProjectDatabase::apply_changes`] returns.
    Known(FxHashSet<File>),
    /// The project was indexed, but the set of changed files is unknown.
    ///
    /// For example, a directory event may represent many new files, or editing `.gitignore`
    /// or `src.exclude` may change which files belong to the project.
    Unknown,
}

impl ChangedFiles {
    fn mark_unknown(&mut self) {
        if matches!(self, Self::Known(_)) {
            *self = Self::Unknown;
        }
    }
}

impl ProjectDatabase {
    /// Applies a watch batch and reports whether the previous check's diagnostics are still valid.
    ///
    /// Only use this after completing a whole-project check. Before adding an ordinary file to
    /// the index, the walker calls `script_tag`, which memoizes its source text. This lets us
    /// read the previous text even if the file has already been overwritten on disk.
    ///
    /// Synchronize the physical revision even for an identical rewrite. A later edit may restore
    /// the original timestamp. Other consumers can continue to use [`Self::apply_changes`].
    pub fn apply_watch_changes(&mut self, changes: &[ChangeEvent]) -> (ChangeResult, bool) {
        let previous = (|| {
            if self.project().check_mode(self) != CheckMode::AllFiles {
                return None;
            }
            let crate::files::Index::Indexed(index) = self.project().file_set(self).get() else {
                return None;
            };
            if !index.diagnostics().is_empty() || changes.is_empty() {
                return None;
            }

            let mut previous = FxHashMap::default();
            for change in changes {
                let ChangeEvent::Changed {
                    path,
                    kind: ChangedKind::FileContent,
                } = change
                else {
                    return None;
                };
                if !matches!(path.extension(), Some("py" | "pyi")) {
                    return None;
                }
                let file = self.files().try_system(self, path)?;
                if previous.contains_key(&file) {
                    continue;
                }
                if !index.contains(file)
                    || index.scripts().contains(&file)
                    || !file.exists(self)
                    || file.source_text_override(self).is_some()
                    || is_notebook(self, file)
                {
                    return None;
                }

                let source = source_text(self, file);
                if source.read_error().is_some() {
                    return None;
                }
                previous.insert(file, (file.revision(self), file.permissions(self), source));
            }
            Some(previous)
        })();

        let result = self.apply_changes(changes);

        // A path used for e.g. an explicit configuration file can have a Python extension.
        // Only accept ordinary changes that are still in the set of changed project files.
        let reusable = previous.is_some_and(|previous| {
            let ChangedFiles::Known(changed_files) = &result.changed_files else {
                return false;
            };
            !result.project_changed
                && result.project_sync_path.is_none()
                && changed_files.len() == previous.len()
                && previous
                    .into_iter()
                    .all(|(file, (revision, permissions, source))| {
                        changed_files.contains(&file)
                        && file.exists(self)
                        && file.permissions(self) == permissions
                        // A matching timestamp doesn't establish content equality. Don't
                        // mistake the old Salsa memo for a fresh read.
                        && file.revision(self) != revision
                        && source_text(self, file) == source
                    })
        });

        (result, reusable)
    }

    /// Applies file changes to the database.
    ///
    /// Any required uv synchronization is returned in [`ChangeResult`] for the caller to schedule.
    #[tracing::instrument(level = "debug", skip_all)]
    pub fn apply_changes(&mut self, changes: &[ChangeEvent]) -> ChangeResult {
        let project = self.project();
        let project_root = project.root(self).to_path_buf();
        let metadata = project.metadata(self);
        let configuration_paths = ConfigurationPaths::from_metadata(metadata);
        // The initial uv metadata request may have failed before a workspace could be discovered.
        let project_uses_uv = metadata.project_uses_uv();
        let resolved_environment = project
            .program_settings(self)
            .last_usable_python_environment()
            .map(|environment| environment.sys_prefix().to_path_buf());
        let system = self.system();
        let python_paths = if let Some(path) = metadata.configured_python_path(system) {
            [Some(path), None]
        } else {
            let absolute = |path| SystemPath::absolute(path, system.current_directory());
            match PythonEnvironment::virtual_environment_candidates(Some(&project_root), system) {
                VirtualEnvironmentCandidates::VirtualEnvVar(path) => [Some(absolute(path)), None],
                VirtualEnvironmentCandidates::NoVirtualEnvVar {
                    conda_prefix,
                    project_venv,
                } => [conda_prefix.map(absolute), project_venv],
            }
        };
        let program = self.project().program(self);
        let custom_stdlib_versions_path = program
            .custom_stdlib_search_path(self)
            .map(|path| path.join("VERSIONS"));

        let mut result = ChangeResult {
            project_changed: false,
            project_sync_path: None,
            changed_files: if project.file_set(self).is_lazy() {
                ChangedFiles::Unindexed
            } else {
                ChangedFiles::Known(FxHashSet::default())
            },
        };
        // Paths whose project files should be discovered incrementally.
        let mut added_paths = BTreeSet::default();

        // Deduplicate the `sync` calls. Many file watchers emit multiple events for the same path.
        let mut synced_files = FxHashSet::default();
        let mut sync_recursively = BTreeSet::default();
        // A non-file delete may be a deleted directory or an ambiguous LSP delete for a path
        // that no longer exists. Handle it recursively to keep Salsa's file state in sync.
        let mut removed_paths = BTreeSet::default();
        let mut reload_project = false;
        let mut reload_project_files = false;
        let mut refresh_program_settings = false;
        // TODO: This should be removed once the incremental checker is ported
        // over to the `ignore` crate, since the `ignore` crate will respect
        // the settings provided in `create_walker`. ---AG
        let respect_ignore_files = project.settings(self).src().respect_ignore_files;
        let ignore_walk_roots =
            respect_ignore_files.then(|| project.included_paths_or_root(self).to_vec());
        let mut ignore_files = ignore_walk_roots.as_deref().and_then(|walk_roots| {
            Some(create_walker_builder(self, walk_roots)?.incremental_matcher())
        });

        // Classify the whole batch before syncing files. An earlier event for a deleted file
        // can mark it as missing in the cache, preventing us from recognizing its deletion.
        let changes: Vec<_> = changes.iter().map(|change| change.resolve(self)).collect();
        for change in &changes {
            let change = change.as_ref();
            tracing::debug!("Handling file watcher change event: {:?}", change);

            let environment_changed =
                affects_python_environment(change, resolved_environment.as_deref(), &python_paths);
            refresh_program_settings |= environment_changed;

            // Recreating an environment can change uv's reported interpreter and installed
            // module ownership without changing the lockfile.
            if project_uses_uv
                && !reload_project
                && (environment_changed || affects_uv_metadata(self, change))
            {
                reload_project = true;
            }

            if let Some(path) = change.system_path() {
                // Configuration changes can alter ty's settings and project root.
                if configuration_paths.is_configuration(path, &project_root) {
                    File::sync_path(self, path);
                    reload_project = true;

                    continue;
                }

                if is_ignore_file(path) && project.settings(self).src().respect_ignore_files {
                    File::sync_path(self, path);
                    if let Some(directory) = path.parent() {
                        if project
                            .included_paths_or_root(self)
                            .iter()
                            .any(|included_path| included_path.starts_with(directory))
                        {
                            tracing::debug!(
                                ignore_file = %path,
                                directory = %directory,
                                "Reloading project files for changed ignore file at or above included path"
                            );
                            reload_project_files = true;
                        } else if project.is_directory_included(self, directory)
                            && ignore_files.as_mut().is_none_or(|ignore_files| {
                                !ignore_files.is_ignored(directory, true)
                            })
                        {
                            tracing::debug!(
                                ignore_file = %path,
                                directory = %directory,
                                "Queueing project-file reindex for changed ignore file"
                            );

                            removed_paths.insert(directory.to_path_buf());
                            result.changed_files.mark_unknown();

                            if self.system().path_exists(directory) {
                                added_paths.insert(directory.to_path_buf());
                            }
                        } else {
                            tracing::debug!(
                                ignore_file = %path,
                                directory = %directory,
                                "Ignoring changed ignore file because it doesn't affect indexed project paths"
                            );
                        }
                    }

                    continue;
                }

                if Some(path) == custom_stdlib_versions_path.as_deref() {
                    refresh_program_settings = true;
                }
            }

            match change {
                ChangeEvent::Changed { path, .. }
                | ChangeEvent::Opened(path)
                | ChangeEvent::Created { path, .. } => {
                    match change {
                        ChangeEvent::Changed { .. } => {
                            if synced_files.insert(path.to_path_buf()) {
                                File::sync_path_only(self, path);
                            }
                        }
                        ChangeEvent::Opened(_)
                        | ChangeEvent::Created {
                            kind: CreatedKind::File,
                            ..
                        } => {
                            if synced_files.insert(path.to_path_buf()) {
                                File::sync_path(self, path);
                            }
                        }
                        _ => {
                            sync_recursively.insert(path.clone());
                        }
                    }

                    if !project.file_set(self).is_lazy() {
                        // A `Changed` event only updates known files. Opening or creating a file can
                        // introduce a new one, but only after it passes the filters below.
                        let is_file = if change.is_changed() {
                            self.files()
                                .try_system(self, path)
                                .is_some_and(|file| file.exists(self))
                        } else {
                            self.system().is_file(path)
                        };

                        if is_file {
                            if !project
                                .is_file_included(self, path)
                                .should_index_file(self.system(), path)
                            {
                                continue;
                            }

                            if ignore_files
                                .as_mut()
                                .is_none_or(|ignore_files| !ignore_files.is_ignored(path, false))
                                && let Ok(file) = system_path_to_file(self, path)
                            {
                                let is_script = script_tag(self, file).is_some();
                                // Explicitly included files are checked even when scripts are otherwise excluded.
                                let exclude_script = is_script
                                    && project.settings(self).src().exclude_scripts
                                    && !project.is_file_explicitly_included(self, file);

                                if exclude_script {
                                    project.remove_file(self, file);
                                } else {
                                    project.add_file(self, file, is_script);
                                }

                                if let ChangedFiles::Known(changed_files) =
                                    &mut result.changed_files
                                {
                                    changed_files.insert(file);
                                }
                            }
                        } else if change.is_created()
                            && project.is_directory_included(self, path)
                            && ignore_files
                                .as_mut()
                                .is_none_or(|ignore_files| !ignore_files.is_ignored(path, true))
                        {
                            // Unlike a new file, a new directory needs walking to discover
                            // project files that exist below it.
                            added_paths.insert(path.clone());
                            result.changed_files.mark_unknown();
                        }
                    }
                }

                ChangeEvent::Deleted { kind, path } => {
                    if *kind == DeletedKind::File {
                        if synced_files.insert(path.to_path_buf()) {
                            File::sync_path(self, path);
                        }

                        if let Some(file) = self.files().try_system(self, path) {
                            project.remove_file(self, file);
                        }
                    } else {
                        sync_recursively.insert(path.clone());
                        removed_paths.insert(path.clone());

                        if custom_stdlib_versions_path
                            .as_ref()
                            .is_some_and(|versions_path| versions_path.starts_with(path))
                        {
                            refresh_program_settings = true;
                        }

                        if configuration_paths.may_contain_configuration(path, &project_root) {
                            tracing::debug!(
                                "Reload project because a configuration file \
                                may have been deleted."
                            );
                            reload_project = true;
                        }
                    }
                }

                ChangeEvent::CreatedVirtual(path) | ChangeEvent::ChangedVirtual(path) => {
                    File::sync_virtual_path(self, path);
                }

                ChangeEvent::DeletedVirtual(path) => {
                    if let Some(virtual_file) = self.files().try_virtual_file(path) {
                        virtual_file.close(self);
                    }
                }

                ChangeEvent::Rescan => {
                    reload_project = true;
                    reload_project_files = true;
                    Files::sync_all(self);
                    sync_recursively.clear();
                    removed_paths.clear();
                    break;
                }
            }
        }

        Files::sync_all_recursive(self, sync_recursively);

        if reload_project {
            // The active project root may have been deleted. Start rediscovery from the closest
            // existing ancestor so ty can fall back to an enclosing project.
            let path = project_root
                .ancestors()
                .find(|path| self.system().is_directory(path))
                .unwrap_or(&project_root);
            match project
                .metadata(self)
                .rediscover(self.system(), path, UvWorkspace::default())
            {
                Ok(metadata) if metadata.project_uses_uv() => {
                    result.project_sync_path = Some(path.to_path_buf());
                }
                Ok(metadata) => {
                    self.uv_environments().cancel_project_sync();
                    if let ProjectReloadResult::Changed { files_changed } =
                        project.apply_rediscovered_metadata(self, metadata)
                    {
                        result.project_changed = true;
                        result.changed_files.mark_unknown();
                        if files_changed {
                            // The project file set has been invalidated; continuing would
                            // run incremental discovery from paths collected before the reload.
                            return result;
                        }
                    }
                }
                Err(error) => {
                    let error = anyhow::Error::new(error);
                    tracing::error!(
                        "Failed to load project, keeping old project configuration: {error:#}"
                    );
                    if reload_project_files {
                        project.reload_files(self);
                        result.changed_files.mark_unknown();
                        return result;
                    }
                }
            }
        }

        if reload_project_files {
            project.reload_files(self);
            result.changed_files.mark_unknown();
            // A full project-file reload supersedes incremental project-file updates.
            added_paths.clear();
            removed_paths.clear();
        }

        if refresh_program_settings {
            let metadata = project.metadata(self);
            let merged_options = metadata.to_merged_options();
            match merged_options.to_program_settings(
                self.system(),
                self.vendored(),
                &FallibleStrategy,
            ) {
                Ok((program_settings, program_settings_diagnostics)) => {
                    let mut settings_diagnostics =
                        match merged_options.to_settings(self, &FallibleStrategy) {
                            Ok((_, diagnostics)) => diagnostics,
                            Err(error) => vec![error.into_diagnostic()],
                        };
                    project.update_program(self, program_settings);
                    settings_diagnostics.extend(
                        program_settings_diagnostics
                            .into_iter()
                            .map(|diagnostic| diagnostic.into_diagnostic(self)),
                    );
                    project.update_settings_diagnostics(self, settings_diagnostics);
                }
                Err(error) => {
                    tracing::error!("Failed to resolve program settings: {error}");
                    project.update_environment_error(self, &error);
                }
            }
        }

        project.remove_files_under(self, removed_paths);

        let diagnostics = if !project.file_set(self).is_lazy() {
            // Use directory walking to discover newly added files.
            let walker = ProjectFilesWalker::incremental(added_paths);
            let (files, diagnostics) = walker.collect_vec(self);

            for file in files {
                project.add_file(self, file.file, file.is_script);
            }

            diagnostics
        } else {
            Vec::new()
        };

        // Note: We simply replace all IO related diagnostics here. This isn't ideal, because
        // it removes IO errors that may still be relevant. However, tracking IO errors correctly
        // across revisions doesn't feel essential, considering that they're rare. However, we could
        // implement a `BTreeMap` or similar and only prune the diagnostics from paths that we've
        // re-scanned (or that were removed etc).
        project.replace_index_diagnostics(self, diagnostics);

        result
    }
}

struct ConfigurationPaths {
    normal_discovery: bool,
    extra: Box<[SystemPathBuf]>,
}

impl ConfigurationPaths {
    fn from_metadata(metadata: &ProjectMetadata) -> Self {
        Self {
            normal_discovery: metadata.config_file_override().is_none(),
            extra: metadata
                .extra_configuration_paths()
                .map(SystemPath::to_path_buf)
                .collect(),
        }
    }

    fn is_configuration(&self, path: &SystemPath, project_root: &SystemPath) -> bool {
        if self
            .extra
            .iter()
            .any(|config_path| config_path.as_path() == path)
        {
            return true;
        }

        self.normal_discovery
            && path
                .parent()
                .is_some_and(|parent| project_root.starts_with(parent))
            && matches!(path.file_name(), Some("ty.toml" | "pyproject.toml"))
    }

    fn may_contain_configuration(&self, directory: &SystemPath, project_root: &SystemPath) -> bool {
        if self
            .extra
            .iter()
            .any(|config_path| config_path.starts_with(directory))
        {
            return true;
        }

        // Deleting the project root or one of its ancestors can change rediscovery:
        // ty may need to fall back to an enclosing configuration.
        self.normal_discovery && project_root.starts_with(directory)
    }
}

fn is_ignore_file(path: &SystemPath) -> bool {
    matches!(path.file_name(), Some(".gitignore" | ".ignore"))
}

/// Returns whether a filesystem event should trigger Python environment discovery.
///
/// `pyvenv.cfg` records the environment's Python version and whether imports include system
/// site-packages. Recreating an environment can change both without changing ty's configuration.
///
/// Compare events with the configured or candidate paths and with the last resolved prefix.
/// When a Conda prefix is deleted, for example, discovery may already select the project's
/// `.venv` by the time the deletion is reported.
///
/// uv writes `pyvenv.cfg` before creating `site-packages`. If these events arrive in separate
/// batches, creating `site-packages` must retry resolution. A watcher may only report the creation
/// of the `site-packages` parent `lib` or `lib/pythonX.Y` directory, so we also handle those
/// directories (`lib64` on some Unix systems, `Lib` on Windows). We match `site-packages` by name;
/// an unrelated directory only causes an extra refresh of the same settings.
///
/// Similar to `site-packages`, renaming a directory to `.venv` can change the inferred virtual
/// environment without an event for `pyvenv.cfg`. That's why we need to rediscover the virtual
/// environment when any ancestor path of a valid virtual environment location is created or deleted.
fn affects_python_environment(
    change: &ChangeEvent,
    resolved_environment: Option<&SystemPath>,
    python_paths: &[Option<SystemPathBuf>],
) -> bool {
    let contains_python_path = |path: &SystemPath| {
        python_paths
            .iter()
            .flatten()
            .any(|python_path| python_path.starts_with(path))
    };
    let may_be_environment_root =
        |path: &SystemPath| resolved_environment == Some(path) || contains_python_path(path);

    match change {
        ChangeEvent::Created { path, .. }
        | ChangeEvent::Changed { path, .. }
        | ChangeEvent::Deleted { path, .. }
            if path.file_name() == Some("pyvenv.cfg") =>
        {
            path.parent().is_some_and(may_be_environment_root)
        }
        // The configured path can be an interpreter file as well as an environment directory.
        ChangeEvent::Created { path, .. } | ChangeEvent::Deleted { path, .. }
            if contains_python_path(path)
                || resolved_environment
                    .is_some_and(|environment| environment.starts_with(path)) =>
        {
            true
        }
        ChangeEvent::Created {
            path,
            kind: CreatedKind::Directory,
        }
        | ChangeEvent::Deleted {
            path,
            kind: DeletedKind::Directory | DeletedKind::Any,
        } => {
            if path.file_name() == Some("site-packages") {
                return true;
            }

            let is_library =
                |path: &SystemPath| matches!(path.file_name(), Some("lib" | "lib64" | "Lib"));
            let library = if is_library(path) {
                Some(path.as_path())
            } else {
                path.parent().filter(|parent| is_library(parent))
            };
            library
                .and_then(SystemPath::parent)
                .is_some_and(may_be_environment_root)
        }
        _ => false,
    }
}

fn affects_uv_metadata(db: &dyn Db, change: &ChangeEvent) -> bool {
    // `uv workspace metadata` checks and may update the lockfile before exporting it. It also
    // reads the selected environment:
    // - `pyproject.toml` defines workspace membership and dependencies, which affect
    //   `workspace_root`, `members`, and `resolution`. A new file can also make this a uv
    //   project for the first time. uv reads these files even when `--config-file` replaces
    //   ty's project configuration, or when they belong to nested workspace members.
    // - `uv.lock` supplies `members` and the dependency `resolution`. For example, `uv add` can
    //   change the lockfile before the environment is synchronized.
    // - `uv.toml` supplies resolver settings such as package indexes. If those settings make the
    //   lockfile stale, the metadata command can resolve again and return a different `resolution`.
    // - `.python-version` selects the interpreter uv uses to check or update the lockfile.
    //   When the workspace has no `requires-python`, uv infers a lower bound from that interpreter.
    //   This can change `resolution`: pinning 3.13 instead of 3.12 can remove dependencies
    //   guarded by `python_version < '3.13'`.
    // A matching name in an unrelated watched path may also trigger a refresh. The event path is
    // not passed to uv, so it cannot make ty use the other project's metadata. If this project's
    // metadata and settings are unchanged, the false positive only costs a no-op uv workspace metadata call.
    match change {
        ChangeEvent::Created { path, .. }
        | ChangeEvent::Changed { path, .. }
        | ChangeEvent::Deleted { path, .. }
            if matches!(
                path.file_name(),
                Some("pyproject.toml" | "uv.lock" | "uv.toml" | ".python-version")
            ) =>
        {
            true
        }

        // uv derives `module_owners` from installed distributions in `site-packages`, not just the
        // lockfile. `uv pip uninstall` or `uv sync --frozen` can remove or create a `.dist-info`
        // directory without updating `uv.lock`. Require `site-packages` to be the immediate
        // parent: installed packages can contain vendored `.dist-info` directories that uv does
        // not treat as installed distributions. Matching the parent by name also handles
        // events through aliases such as `lib64` without filesystem reads. An unrelated
        // environment only causes an extra refresh of this project's metadata.
        ChangeEvent::Created { path, .. } | ChangeEvent::Deleted { path, .. }
            if path
                .file_name()
                .is_some_and(|name| name.ends_with(".dist-info"))
                && path
                    .parent()
                    .is_some_and(|parent| parent.file_name() == Some("site-packages")) =>
        {
            true
        }

        // Moving a workspace member can produce only a directory event, with no separate
        // event for its `pyproject.toml`. Refresh metadata because adding or removing a member
        // can change `members` and `resolution`:
        // - Check directories in the uv workspace against ty's include/exclude settings. A member
        //   can affect resolution even when it is outside the paths passed to `ty check`.
        //   If metadata loading failed, use ty's project root so directory changes can trigger a retry.
        // - Check directories that contain a search path to detect changes to local dependencies.
        //   For example, deleting `/dependency` removes the sources at `/dependency/src`.
        //
        // Using the project's include/exclude settings avoids reading ignore files on each
        // event, at the cost of occasionally requesting unchanged metadata.
        ChangeEvent::Created {
            path,
            kind: CreatedKind::Directory | CreatedKind::Any,
        }
        | ChangeEvent::Deleted {
            path,
            kind: DeletedKind::Directory | DeletedKind::Any,
        } => {
            let project = db.project();
            let workspace_root = project
                .metadata(db)
                .uv_workspace_metadata()
                .map_or(project.root(db), |workspace| workspace.workspace_root());
            let is_included_workspace_directory = path.starts_with(workspace_root)
                && project
                    .settings(db)
                    .src()
                    .files
                    .is_directory_maybe_included(path, GlobFilterCheckMode::Adhoc)
                    .is_included();
            let environment = project.program(db).resolver_environment(db);
            let contains_search_path = system_module_search_paths(db, environment)
                .any(|search_path| search_path.starts_with(path));

            is_included_workspace_directory || contains_search_path
        }
        _ => false,
    }
}
