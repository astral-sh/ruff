//! Manages the Python environments used to check projects and standalone scripts.
//!
//! ty needs to know which Python version and packages are available when checking a file. For
//! project files, uv provides metadata about the workspace's environment. Standalone scripts can
//! declare their own requirements in inline metadata, so uv may need to create and synchronize
//! separate environments for them.
//!
//! The project environment is resolved during initial discovery. The file index identifies
//! standalone scripts by reading their inline metadata, but does not synchronize their environments.
//!
//! The CLI requests synchronization for indexed scripts and applies the results before checking.
//! Checks use the environment available when they run; they never invoke uv. Waiting before the
//! check is necessary because the script's dependencies and Python version must be known to
//! produce accurate diagnostics.
//!
//! The language server synchronizes scripts on open and save. With workspace diagnostics enabled,
//! it also synchronizes closed scripts at startup and after relevant file or configuration changes.
//!
//! These operations run in the background because synchronizing scripts can create environments
//! and install packages. Waiting for them would increase the latency of other editor requests;
//! for example, semantic tokens should remain available while synchronization is running.
//! This avoids a rust-analyzer-like experience where editor operations wait for `cargo check` to
//! complete before becoming available.
//!
//! When `diagnosticMode` is `off` or `openFilesOnly`, ty doesn't report diagnostics for closed
//! scripts. We accept incomplete navigation in those scripts to avoid scanning the project and
//! installing dependencies for files the user may never open. Until ty synchronizes a script's
//! environment on open, unresolved imports can cause LSP requests to miss symbols from its
//! dependencies or references to those symbols in the script.
//!
//! While a script's first uv sync is pending, the language server reports empty diagnostics for
//! that script to avoid incorrect missing-dependency errors. Workspace diagnostics continue
//! checking other files. After applying the synchronization result, the server resumes suspended
//! requests and refreshes diagnostics.
//!
//! Refreshing a synchronized environment does not defer diagnostics. Projects and scripts continue
//! using their most recently applied environments until the refresh results are applied.
//!
//! uv reads files from disk, not from the editor. If a user adds a script metadata block to an
//! open file, ty does not request synchronization until the file is saved. It keeps checking the
//! file using ty's settings, so existing diagnostics stay visible. Once the file is saved and uv
//! finishes synchronization, ty checks it again using the environment returned by uv.
//!
//! If a project reload selects uv for an open script, the language server
//! waits for the next save or reopen to request synchronization. This avoids rereading open
//! scripts on a configuration change to check whether their inline metadata has been saved.
//! Disabling the setting takes effect immediately because ty checks it when looking up the
//! script's environment.
//!
//! CLI watch mode also schedules requests in the background after filesystem changes, but delays
//! the next check until those requests have completed. Repeated changes to a project or script
//! are combined so only the latest requested update runs after the current one.
//!
//! The main loop applies project metadata by rediscovering the existing project, including when uv
//! fails. Each script's virtual environment is represented by a stable [`ScriptEnvironment`] Salsa
//! input. Updating these inputs invalidates semantic queries that depend on the Python version or
//! module search paths, ensuring that checks are rerun after synchronization.
//!
//! Applying an update cancels active queries and waits for their database snapshots to be dropped.
//! A query waiting for an existing environment input to be updated would therefore prevent that
//! update. Semantic queries therefore use the available environment without waiting for
//! synchronization. The host applies results through [`UvEnvironments::poll_sync`].
//!
//! # Scheduling and capacity
//!
//! [`UvEnvironments::request_sync`] owns request construction, coalescing, and submission in one
//! call. The request and result queues have no fixed capacity, so submission does not wait for uv.
//! Each project or script has at most one job queued, running, or awaiting result processing. A
//! newer request replaces the latest follow-up rather than adding another job. Queue lengths are
//! therefore bounded by the number of projects and scripts, not the number of changes. The worker
//! count limits concurrent uv processes, but the queues do not apply backpressure to the host.
//!
//! A newer request cancels the previous job if a worker has not started it yet. Running uv processes
//! are allowed to finish. Both cancelled and executed jobs report completion; only then can
//! `poll_sync` submit the latest follow-up, keeping the same progress reporter. This avoids both
//! overlapping synchronizations for one environment and accumulating cancelled queue entries.

use std::hash::Hasher;
use std::sync::Arc;

use crossbeam::channel::Receiver;
use parking_lot::Mutex;
use ruff_cache::{CacheKey, CacheKeyHasher};
use ruff_db::FxDashMap;
use ruff_db::cancellation::CancellationTokenSource;
use ruff_db::diagnostic::{Diagnostic, Severity};
use ruff_db::files::File;
use ruff_db::system::{System, SystemPath, SystemPathBuf};
use salsa::Setter;

use crate::script::{script_tag, use_uv_for_script};
use crate::uv::{
    MetadataTarget, ScriptSyncRequest, ScriptSyncTask, Uv, UvMetadata, UvMetadataError,
    UvMetadataResult, UvMetadataService, UvSyncTask,
};
use crate::{Db, ProjectReloadResult, ProjectSyncProgressFactory, UvSyncProgress};

type ProgressFactory<'factory> =
    dyn Fn(&dyn Db, File) -> Option<Box<dyn UvSyncProgress>> + 'factory;

/// Returns the Salsa input representing `file`'s script environment.
///
/// The CLI and language server normally synchronize the script's virtual environment before it
/// is needed. This function never invokes uv; it returns the [`ScriptEnvironment`] input so
/// semantic queries can depend on it.
///
/// If no [`ScriptEnvironment`] exists, creates one without uv metadata. Its identity
/// remains the same when synchronization later provides that metadata, just as a [`File`]
/// continues to identify the same path when a previously nonexistent file is created. Updating
/// the existing input ensures Salsa invalidates queries that read it before initialization.
///
/// Returns `None` if script integration is disabled or the script is not an actual file on disk.
pub(crate) fn script_environment(db: &dyn Db, file: File) -> Option<ScriptEnvironment> {
    db.uv_environments().environment(db, file)
}

/// Coordinates project and PEP 723 script environments using `uv metadata`.
#[derive(Clone, Default)]
pub struct UvEnvironments {
    inner: Arc<UvEnvironmentsInner>,
}

impl UvEnvironments {
    /// Requests fresh workspace metadata for project rediscovery.
    pub fn request_project_sync(
        &self,
        db: &dyn Db,
        path: &SystemPath,
        make_progress: &ProjectSyncProgressFactory<'_>,
    ) {
        let (progress, cancellation) = {
            let mut project = self.inner.project.lock();
            if let Some(sync) = project.as_mut() {
                sync.next_request = Some(path.to_path_buf());
                sync.cancellation.cancel();
                return;
            }

            let progress = make_progress(db, db.project());
            let cancellation = CancellationTokenSource::new();
            let token = cancellation.token();
            *project = Some(ProjectSync {
                next_request: None,
                cancellation,
            });
            (progress, token)
        };

        tracing::debug!("Requested workspace metadata for `{path}`");
        self.inner.sync_service.schedule_one(
            db.system(),
            UvSyncTask::Workspace(path.to_path_buf()),
            cancellation,
            progress,
        );
    }

    /// Cancels queued workspace metadata and discards any result already in flight.
    pub(crate) fn cancel_project_sync(&self) {
        if let Some(sync) = self.inner.project.lock().as_mut() {
            sync.next_request = None;
            sync.cancellation.cancel();
        }
    }

    /// Returns a receiver for background synchronization wakeups.
    ///
    /// A wakeup indicates that synchronization results may be ready to process with
    /// [`poll_sync`](Self::poll_sync). Wakeups are coalesced, so one signal can represent
    /// multiple completed synchronizations.
    ///
    /// The CLI and language-server main loops wait on this receiver alongside their other events.
    /// When signaled, they call [`poll_sync`](Self::poll_sync) to apply project and script results
    /// and refresh the affected diagnostics.
    pub fn sync_wakeups(&self) -> Receiver<()> {
        self.inner.sync_wakeups.clone()
    }

    /// Returns whether diagnostics for `file` should wait for its first uv synchronization.
    ///
    /// A `false` result does not guarantee that initialization has finished. It may not have been
    /// requested yet, and another database handle can request it after this call. Callers must submit
    /// any required initial synchronization before scheduling operations that rely on this check.
    ///
    /// A synchronized environment stays available during a refresh. A pending environment stays
    /// pending until [`poll_sync`](Self::poll_sync) applies its result, even if uv has finished.
    ///
    /// Salsa does not track changes to the pending state.
    pub(crate) fn is_initialization_pending(&self, db: &dyn Db, file: File) -> bool {
        self.existing_entry(file).is_some_and(|entry| {
            if script_tag(db, file).is_none() || !use_uv_for_script(db, file) {
                return false;
            }
            matches!(
                *entry.lock(),
                ScriptEnvironmentState::Synchronizing {
                    environment,
                    availability: ScriptEnvironmentAvailability::Pending,
                    ..
                } if environment.synchronized_cache_key(db).is_none()
            )
        })
    }

    /// Requests a background uv sync for `file` if its environment needs updating.
    ///
    /// This is a no-op for files that aren't scripts. This method cancels
    /// any in-flight requests for files that used to be scripts or files
    /// that changed their uv sync settings .
    ///
    /// On the first sync, `availability` controls when ty can report type errors. `Available`
    /// allows checking with the current Python version and import paths while uv runs. `Pending`
    /// defers those diagnostics until ty applies the uv result. During later syncs, ty keeps
    /// checking against the previous environment.
    ///
    /// Submission does not wait for uv or queue space.
    pub fn request_sync(
        &self,
        db: &mut dyn Db,
        file: File,
        availability: ScriptEnvironmentAvailability,
        make_progress: &ProgressFactory<'_>,
    ) {
        let Some(task) = script_sync_task(db, file) else {
            // This file doesn't need syncing (anymore)?...
            if let Some(entry) = self.existing_entry(file)
                && let ScriptEnvironmentState::Synchronizing { sync, .. } = &mut *entry.lock()
            {
                // ... but there's a pending in-flight sync. This can happen
                // when a user removes the script block after requesting a sync
                // or disables the uv sync with `project-manager.script = "none"`.
                //
                // Set `latest_request` to `None`, so that `poll_sync` knows that it should
                // discard the result of the in-flight uv sync call without scheduling a new sync.
                // This is necessary because cancellation only skips queued requests,
                // but not requests that are already in flight.
                sync.latest_request = None;
                sync.cancellation.cancel();
            }
            return;
        };
        let entry: Arc<ScriptEnvironmentEntry> = self.entry(file);
        let mut state = entry.lock();

        let environment = match &mut *state {
            ScriptEnvironmentState::Vacant => ScriptEnvironment::new(db, None, None, None),
            ScriptEnvironmentState::Current { environment } => {
                if environment.synchronized_cache_key(db) == Some(task.request.cache_key()) {
                    tracing::trace!(
                        "Script environment for `{}` is already synchronized",
                        task.request.path()
                    );
                    return;
                }
                *environment
            }
            ScriptEnvironmentState::Synchronizing {
                availability: current_availability,
                sync,
                ..
            } => {
                // A script first synchronized on save can be reopened before uv finishes.
                if matches!(availability, ScriptEnvironmentAvailability::Pending) {
                    *current_availability = availability;
                }
                if !sync.update_next_request(task.request.clone()) {
                    tracing::trace!(
                        "Script environment synchronization for `{}` is already requested",
                        task.request.path()
                    );
                } else {
                    tracing::debug!(
                        "Updated pending script environment synchronization for `{}`",
                        task.request.path()
                    );
                }

                return;
            }
        };

        let progress = make_progress(db, file);
        let cancellation = CancellationTokenSource::new();
        let token = cancellation.token();
        *state = ScriptEnvironmentState::Synchronizing {
            environment,
            availability,
            sync: InFlightSync {
                active_cache_key: task.request.cache_key(),
                latest_request: Some(task.request.clone()),
                cancellation,
            },
        };

        tracing::debug!(
            "Requested script environment synchronization for `{}`",
            task.request.path()
        );

        drop(state);

        self.inner.sync_service.schedule_one(
            db.system(),
            UvSyncTask::Script(task),
            token,
            progress,
        );
    }

    /// Applies completed background requests to their projects or script environments.
    ///
    /// Background workers cannot apply their results because updating an existing Salsa input
    /// requires mutable access to the database. The CLI and language-server main loops call this
    /// method after receiving a [`sync_wakeups`](Self::sync_wakeups) notification.
    ///
    /// If a newer synchronization was requested while the current one was pending, discards the
    /// outdated result and schedules the newer request instead, transferring the existing progress
    /// reporter. Cancelled jobs also schedule their replacement without changing the environment.
    ///
    /// Reports project completions and changed scripts so callers can refresh diagnostics.
    pub fn poll_sync(&self, db: &mut dyn Db) -> UvSyncChanges {
        // Updating a Salsa input waits for outstanding snapshots to be dropped. Cancel
        // them before taking an entry lock, which their queries may need to finish.
        db.trigger_cancellation();
        let mut changes = UvSyncChanges::default();

        while let Ok(result) = self.inner.sync_results.try_recv() {
            let UvMetadataResult {
                task,
                output,
                progress,
            } = result;
            match task {
                UvSyncTask::Workspace(path) => {
                    let mut project_sync = self.inner.project.lock();
                    // Cancellation without a replacement means project integration was disabled.
                    if project_sync.as_ref().is_some_and(|sync| {
                        sync.next_request.is_none() && sync.cancellation.token().is_cancelled()
                    }) {
                        *project_sync = None;
                        drop(project_sync);
                        if let Some(progress) = progress {
                            progress.completed();
                        }
                        continue;
                    }
                    let next = project_sync
                        .as_mut()
                        .and_then(|sync| sync.next_request.take());
                    let output = match (next, output) {
                        (None, Some(output)) => output,
                        (next, _) => {
                            tracing::debug!("Discarded superseded workspace metadata for `{path}`");
                            let cancellation = CancellationTokenSource::new();
                            let token = cancellation.token();
                            *project_sync = Some(ProjectSync {
                                next_request: None,
                                cancellation,
                            });
                            drop(project_sync);

                            self.inner.sync_service.schedule_one(
                                db.system(),
                                UvSyncTask::Workspace(next.unwrap_or(path)),
                                token,
                                progress,
                            );
                            continue;
                        }
                    };
                    drop(project_sync);
                    let project = db.project();
                    let mut workspace = UvWorkspace::from_metadata_result(
                        Uv::parse_metadata_output(db.system(), output),
                    );
                    if workspace.error.is_some() {
                        // Keep the last working uv metadata so a failed refresh does not change
                        // the environment used for checking. Report the new error instead.
                        workspace
                            .metadata
                            .clone_from(&project.metadata(db).uv_workspace().metadata);
                    }
                    changes.project = Some(match project.rediscover(db, &path, workspace) {
                        Ok(result) => result,
                        Err(error) => {
                            let error = anyhow::Error::new(error);
                            tracing::error!(
                                "Failed to load project, keeping old project configuration: {error:#}"
                            );
                            ProjectReloadResult::Unchanged
                        }
                    });
                    *self.inner.project.lock() = None;
                }
                UvSyncTask::Script(task) => {
                    let file = task.file;
                    let request = task.request;
                    let Some(entry) = self.existing_entry(file) else {
                        panic!(
                            "received a synchronization result for unknown script `{}`",
                            request.path(),
                        );
                    };

                    let mut state = entry.lock();
                    let ScriptEnvironmentState::Synchronizing {
                        environment, sync, ..
                    } = &mut *state
                    else {
                        panic!(
                            "synchronization result for `{}` does not match any task currently in flight",
                            request.path(),
                        );
                    };
                    assert_eq!(
                        sync.active_cache_key,
                        request.cache_key(),
                        "synchronization result for `{}` does not match the task currently in flight",
                        request.path()
                    );

                    match (sync.latest_request.as_ref(), output) {
                        // A saved edit or a configuration reload disabled uv sync for this script.
                        (None, _) => {
                            environment.set_synchronized_cache_key(db).to(None);
                        }
                        // The completed `uv sync` result is for the current script metadata
                        (Some(latest), Some(output))
                            if latest.cache_key() == request.cache_key() =>
                        {
                            apply_sync_result(db, *environment, &request, output);
                        }
                        // The script's metadata has changed...
                        (Some(next), _) => {
                            // uv updates the same environment on disk for every version of this script. If the
                            // metadata changes A -> B -> A, the B synchronization may already have modified the
                            // environment. Run A again even though its cache key matches the last completed
                            // synchronization.
                            //
                            // A cancelled request can become current again after another edit. Retry it
                            // when there is no newer request; cancellation does not update the environment.
                            let next = next.clone();
                            sync.active_cache_key = next.cache_key();
                            sync.cancellation = CancellationTokenSource::new();
                            let token = sync.cancellation.token();

                            tracing::debug!(
                                "Discarded superseded script environment synchronization result for `{}`",
                                next.path()
                            );

                            drop(state);

                            self.inner.sync_service.schedule_one(
                                db.system(),
                                UvSyncTask::Script(ScriptSyncTask {
                                    file,
                                    request: next,
                                }),
                                token,
                                progress,
                            );
                            continue;
                        }
                    }
                    *state = ScriptEnvironmentState::Current {
                        environment: *environment,
                    };
                    changes.scripts.push(file);
                }
            }

            if let Some(progress) = progress {
                progress.completed();
            }
        }

        changes
    }

    /// Returns whether any project or script synchronization is pending.
    ///
    /// A request stays pending until [`poll_sync`](Self::poll_sync) applies its result, even if uv
    /// has already finished.
    ///
    /// The result reflects the current state. A new synchronization can be requested after this
    /// method returns.
    pub fn has_pending_synchronizations(&self) -> bool {
        self.inner.project.lock().is_some()
            || self
                .inner
                .scripts
                .iter()
                .any(|entry| matches!(*entry.lock(), ScriptEnvironmentState::Synchronizing { .. }))
    }

    fn environment(&self, db: &dyn Db, file: File) -> Option<ScriptEnvironment> {
        if file.path(db).as_system_path().is_none() || !use_uv_for_script(db, file) {
            return None;
        }

        let entry = self.entry(file);
        let mut state = entry.lock();

        match *state {
            ScriptEnvironmentState::Vacant => {
                let environment = ScriptEnvironment::new(db, None, None, None);
                *state = ScriptEnvironmentState::Current { environment };
                Some(environment)
            }
            ScriptEnvironmentState::Current { environment }
            | ScriptEnvironmentState::Synchronizing { environment, .. } => Some(environment),
        }
    }

    fn existing_entry(&self, file: File) -> Option<Arc<ScriptEnvironmentEntry>> {
        let entry = self.inner.scripts.get(&file)?;
        Some(Arc::clone(entry.value()))
    }

    fn entry(&self, file: File) -> Arc<ScriptEnvironmentEntry> {
        // Return an owned entry so the map's shard lock is released before the caller locks the
        // script's state. Otherwise, unrelated scripts in the same shard would also be blocked.
        Arc::clone(self.inner.scripts.entry(file).or_default().value())
    }
}

impl std::panic::RefUnwindSafe for UvEnvironments {}

/// Changes applied by polling completed uv metadata requests.
#[derive(Debug, Default)]
pub struct UvSyncChanges {
    pub scripts: Vec<File>,
    /// `Some` also reports completion when rediscovery leaves the project unchanged or fails.
    pub project: Option<ProjectReloadResult>,
}

impl UvSyncChanges {
    pub fn is_empty(&self) -> bool {
        self.scripts.is_empty() && self.project.is_none()
    }
}

/// Applied workspace metadata and the error from its latest request.
/// Both fields are absent when no workspace metadata has been requested.
#[derive(Debug, Default, Clone, PartialEq, Eq, get_size2::GetSize)]
pub struct UvWorkspace {
    pub(crate) metadata: Option<UvMetadata>,
    pub(crate) error: Option<Diagnostic>,
}

impl UvWorkspace {
    /// Obtains uv workspace metadata for `path`.
    ///
    /// Failures are retained as diagnostics for the project to report.
    pub fn discover(path: &SystemPath, system: &dyn System) -> Self {
        let metadata = Uv::new(system)
            .map_err(UvMetadataError::Lookup)
            .and_then(|uv| uv.metadata(system, &MetadataTarget::Workspace(path)));

        Self::from_metadata_result(metadata)
    }

    fn from_metadata_result(metadata: Result<UvMetadata, UvMetadataError>) -> Self {
        match metadata {
            Ok(metadata) => Self {
                metadata: Some(metadata),
                error: None,
            },
            Err(error) => {
                let diagnostic = error
                    .to_diagnostic(Severity::Warning, "Failed to load project metadata from uv");
                Self {
                    metadata: None,
                    error: Some(diagnostic),
                }
            }
        }
    }
}

/// Whether diagnostics can use the default environment during a script's first synchronization.
///
/// When opening a script, the initial environment lacks its declared dependencies and can produce
/// incorrect results. Operations affected by those dependencies, such as semantic diagnostics,
/// should be deferred. Operations such as semantic tokens can continue.
///
/// During a resync, the previous environment remains a reasonable approximation. If an unsaved edit
/// turns an ordinary file into a script, its default environment is also used: it already reflects
/// the script's settings, and synchronization is deferred until the file is saved.
#[derive(Clone, Copy)]
pub enum ScriptEnvironmentAvailability {
    /// Defer semantic diagnostics until the first uv result is applied.
    Pending,

    /// Continue reporting semantic diagnostics using the default environment.
    Available,
}

/// Identifies when a script's environment needs to be synchronized.
///
/// Matching keys allow an existing environment or synchronization request to be reused without
/// invoking uv again. The key changes when the script's PEP 723 metadata or configured Python
/// override changes; edits elsewhere in the script leave it unchanged.
pub(crate) type ScriptEnvironmentCacheKey = u64;

/// The stable Salsa identity for a script's environment.
///
/// Like [`File`], this input can exist before the resource it represents is initialized. If
/// semantic analysis reaches a script before synchronization, [`script_environment`] creates
/// this input without invoking uv.
///
/// The CLI or language server later synchronizes the script and updates the same input. Keeping
/// its identity stable ensures that Salsa invalidates queries which observed the earlier
/// environment when its Python version, module search paths, or initialization error changes.
#[salsa::input(heap_size=ruff_memory_usage::heap_size)]
#[derive(Debug)]
pub(crate) struct ScriptEnvironment {
    /// The cache key of the most recently completed synchronization.
    ///
    /// `None` means the environment has not been synchronized yet. Both successful and failed
    /// synchronizations store their cache key, preventing repeated uv invocations until the script
    /// metadata or Python override changes.
    #[returns(copy)]
    synchronized_cache_key: Option<ScriptEnvironmentCacheKey>,

    /// The environment metadata returned by the most recent successful synchronization.
    ///
    /// `None` means the environment has not been synchronized or synchronization failed.
    /// [`initialization_error`](Self::initialization_error) distinguishes those cases.
    #[returns(as_ref)]
    pub(crate) uv_metadata: Option<UvMetadata>,

    /// The error from the most recent synchronization.
    ///
    /// `None` if synchronization has not completed or completed successfully.
    #[returns(as_ref)]
    pub(crate) initialization_error: Option<ScriptInitializationError>,
}

#[derive(Debug, PartialEq, Eq, get_size2::GetSize)]
pub(crate) struct ScriptInitializationError {
    pub(crate) diagnostic: Diagnostic,
    /// The setting's source can move without another uv synchronization.
    pub(crate) explain_uv_setting: bool,
}

struct UvEnvironmentsInner {
    project: Mutex<Option<ProjectSync>>,
    scripts: FxDashMap<File, Arc<ScriptEnvironmentEntry>>,
    sync_service: UvMetadataService,
    sync_results: Receiver<UvMetadataResult>,
    sync_wakeups: Receiver<()>,
}

impl Default for UvEnvironmentsInner {
    fn default() -> Self {
        let (results_sender, sync_results) = crossbeam::channel::unbounded();
        let (wake_sender, sync_wakeups) = crossbeam::channel::bounded(1);
        Self {
            project: Mutex::default(),
            scripts: FxDashMap::default(),
            sync_service: UvMetadataService::new(results_sender, wake_sender),
            sync_results,
            sync_wakeups,
        }
    }
}

struct ProjectSync {
    next_request: Option<SystemPathBuf>,
    cancellation: CancellationTokenSource,
}

type ScriptEnvironmentEntry = Mutex<ScriptEnvironmentState>;

/// The synchronization state of one script environment.
///
/// Ensures that at most one synchronization runs for a script at a time.
#[derive(Default)]
enum ScriptEnvironmentState {
    /// No [`ScriptEnvironment`] exists and no synchronization is running.
    #[default]
    Vacant,

    /// The last synchronized environment, or the default environment before synchronization.
    ///
    /// A completed synchronization stores its metadata and any initialization error in the
    /// [`ScriptEnvironment`] input. If semantic analysis reaches a script before synchronization
    /// has been requested, [`script_environment`] creates an input without uv metadata instead.
    ///
    /// For example, when an unsaved edit adds script metadata to a file, synchronization is
    /// deferred until the file is saved. Checking continues with the default environment so
    /// existing diagnostics do not disappear in the meantime.
    ///
    /// The environment does not necessarily match the latest script metadata. The CLI or language
    /// server is responsible for requesting synchronization when an updated environment is needed.
    Current { environment: ScriptEnvironment },

    /// A background synchronization is initializing or updating the script's virtual environment.
    ///
    /// If no input exists yet, one is created before synchronization starts so semantic queries
    /// have a stable Salsa identity to depend on.
    ///
    /// The background worker cannot update the [`ScriptEnvironment`] because modifying a Salsa
    /// input requires mutable access to the database. Instead, the CLI or language-server main loop
    /// updates it when synchronization finishes.
    Synchronizing {
        /// The [`ScriptEnvironment`] input that will receive the synchronization result.
        environment: ScriptEnvironment,

        availability: ScriptEnvironmentAvailability,

        /// The active synchronization and the next request, if any.
        sync: InFlightSync,
    },
}

/// An active synchronization and the latest request to run after it.
///
/// At most one additional request is retained. If the script changes repeatedly while uv is
/// running, newer requests replace the pending request instead of accumulating in a queue.
struct InFlightSync {
    active_cache_key: ScriptEnvironmentCacheKey,
    /// The latest requested metadata, or `None` if synchronization was disabled.
    latest_request: Option<ScriptSyncRequest>,
    /// Signals the worker to skip this request if it has not started.
    cancellation: CancellationTokenSource,
}

impl InFlightSync {
    /// Updates the synchronization to run after the active request.
    ///
    /// A changed request cancels the queued job. An already running uv process can finish.
    fn update_next_request(&mut self, request: ScriptSyncRequest) -> bool {
        if self
            .latest_request
            .as_ref()
            .is_some_and(|latest| latest.cache_key() == request.cache_key())
        {
            return false;
        }

        self.latest_request = Some(request);
        self.cancellation.cancel();
        true
    }
}

/// Applies a completed synchronization to the existing [`ScriptEnvironment`] input.
///
/// Stores the returned metadata or initialization error and records the synchronized cache key.
/// Updating the input invalidates semantic queries that depend on the script's virtual
/// environment.
fn apply_sync_result(
    db: &mut dyn Db,
    environment: ScriptEnvironment,
    request: &ScriptSyncRequest,
    output: Result<std::process::Output, UvMetadataError>,
) {
    let (uv_metadata, initialization_error) = match Uv::parse_metadata_output(db.system(), output) {
        Ok(metadata) => (Some(metadata), None),
        Err(error) => (
            None,
            Some(ScriptInitializationError {
                diagnostic: error.to_diagnostic(
                    Severity::Error,
                    "Setting up the Python environment with uv failed",
                ),
                explain_uv_setting: matches!(
                    error,
                    UvMetadataError::Lookup(_)
                        | UvMetadataError::Invocation { .. }
                        | UvMetadataError::UnsupportedVersion { .. }
                ),
            }),
        ),
    };

    if environment.uv_metadata(db) != uv_metadata.as_ref() {
        environment.set_uv_metadata(db).to(uv_metadata);
    }

    if environment.initialization_error(db) != initialization_error.as_ref() {
        environment
            .set_initialization_error(db)
            .to(initialization_error);
    }

    let cache_key = Some(request.cache_key());
    if environment.synchronized_cache_key(db) != cache_key {
        environment.set_synchronized_cache_key(db).to(cache_key);
    }

    tracing::debug!(
        "Applied script environment synchronization result for `{}`",
        request.path()
    );
}

fn script_sync_task(db: &dyn Db, file: File) -> Option<ScriptSyncTask> {
    let path = file.path(db).as_system_path()?;
    let tag = script_tag(db, file)?;

    // Bail if syncing is disabled at the project or script level.
    if !use_uv_for_script(db, file) {
        return None;
    }

    let python = script_python(db);

    // Hash the metadata text directly to avoid parsing it solely to compute the cache key.
    // Formatting-only metadata changes may therefore trigger an unnecessary synchronization.
    let mut hasher = CacheKeyHasher::new();
    tag.metadata().cache_key(&mut hasher);
    python.cache_key(&mut hasher);

    Some(ScriptSyncTask::new(
        file,
        path.to_path_buf(),
        python,
        hasher.finish(),
    ))
}

fn script_python(db: &dyn Db) -> Option<SystemPathBuf> {
    let metadata = db.project().metadata(db);

    metadata
        .override_options()
        .and_then(|options| options.environment.as_ref())
        .and_then(|environment| environment.python.as_ref())
        .map(|python| python.absolute(metadata.root(), db.system()))
}

#[cfg(test)]
mod tests {
    use std::io;

    use anyhow::Context;
    use pep440_rs::Version;
    use ruff_db::Db as _;
    use ruff_db::files::{File, system_path_to_file};
    use ruff_db::system::{DbWithTestSystem, DbWithWritableSystem, SystemPath};
    use salsa::Setter;
    use salsa::plumbing::AsId;
    use serde_json::{Value, json};
    use ty_module_resolver::{ImportingFile, ModuleName, resolve_module};
    use ty_python_semantic::Db as _;
    use ty_static::EnvVars;

    use super::{
        UvMetadata, UvMetadataError, UvWorkspace, apply_sync_result, script_environment,
        script_sync_task,
    };
    use crate::db::testing::TestDb;
    use crate::metadata::Options;
    use crate::metadata::options::EnvironmentOptions;
    use crate::metadata::value::RelativePathBuf;
    use crate::{Db as _, ProjectMetadata};

    #[test]
    fn outdated_uv_reports_project_metadata_failure() -> anyhow::Result<()> {
        let error = UvMetadataError::UnsupportedVersion {
            executable: "uv".to_owned(),
            version: Version::new([0, 13, 1]),
        };
        let diagnostic = UvWorkspace::from_metadata_result(Err(error))
            .error
            .context("expected a project metadata warning")?;
        insta::assert_snapshot!(diagnostic.headline_message(), @"Failed to load project metadata from uv: Found uv 0.13.1, but uv 0.13.2 or newer is required");
        Ok(())
    }

    #[test]
    fn disabling_script_uv_discards_pending_synchronization() -> anyhow::Result<()> {
        let root = SystemPath::new("/project");
        let path = root.join("script.py");
        let mut db = TestDb::new(ProjectMetadata::new("test", root.to_path_buf()));
        let enabled = r"
            # /// script
            # [tool.ty]
            # project-manager.script = 'uv'
            # ///
            ";
        db.write_dedented(path.as_str(), enabled)?;
        let file = system_path_to_file(&db, &path)?;
        let environments = db.uv_environments().clone();
        let availability = super::ScriptEnvironmentAvailability::Pending;

        // The in-memory system returns a uv error. Leave it unpolled until the script opts out.
        environments.request_sync(&mut db, file, availability, &|_, _| None);
        assert!(environments.has_pending_synchronizations());
        let environment = script_environment(&db, file).context("expected a script environment")?;

        db.write_dedented(path.as_str(), &enabled.replace("'uv'", "'none'"))?;
        environments.request_sync(&mut db, file, availability, &|_, _| None);
        environments.poll_sync(&mut db);

        assert!(!environments.has_pending_synchronizations());
        assert!(environment.initialization_error(&db).is_none());
        Ok(())
    }

    #[test]
    fn uv_script_does_not_use_the_project_environment() -> anyhow::Result<()> {
        let root = SystemPath::new(if cfg!(windows) {
            "C:/project"
        } else {
            "/project"
        });
        let venv = root.join("project-venv");
        let site_packages = venv.join(if cfg!(windows) {
            "Lib/site-packages"
        } else {
            "lib/python3.13/site-packages"
        });
        let path = root.join("report.py");
        let mut metadata = ProjectMetadata::new("test", root.to_path_buf());
        metadata.set_fallback_options(Options {
            environment: Some(EnvironmentOptions {
                python: Some(RelativePathBuf::python_extension(&venv)),
                ..EnvironmentOptions::default()
            }),
            ..Options::default()
        });
        let mut db = TestDb::new(metadata);
        db.test_system()
            .set_env_var(EnvVars::VIRTUAL_ENV, venv.as_str());
        db.write_dedented(
            venv.join("pyvenv.cfg").as_str(),
            r"
            home = /missing
            version = 3.13.0
            include-system-site-packages = false
            ",
        )?;
        db.write_file(site_packages.join("project_dependency.py"), "")?;
        db.write_dedented(
            path.as_str(),
            r"
            # /// script
            # [tool.ty]
            # project-manager.script = 'none'
            # ///

            import project_dependency
            ",
        )?;
        let script = system_path_to_file(&db, &path)?;
        let dependency =
            ModuleName::new_static("project_dependency").context("expected a valid module name")?;
        let resolves_dependency = |db: &TestDb, script| {
            resolve_module(
                db,
                ImportingFile::ResolverFile(db.program_file(script).resolver_file(db)),
                &dependency,
            )
            .is_some()
        };

        assert!(resolves_dependency(&db, script));

        db.write_dedented(
            path.as_str(),
            r"
            # /// script
            # [tool.ty]
            # project-manager.script = 'uv'
            # ///

            import project_dependency
            ",
        )?;

        let environment =
            script_environment(&db, script).context("expected a script environment")?;
        let task = script_sync_task(&db, script).context("expected a script sync task")?;
        apply_sync_result(
            &mut db,
            environment,
            &task.request,
            Err(io::Error::other("uv failed").into()),
        );
        assert!(!resolves_dependency(&db, script));
        Ok(())
    }

    #[test]
    fn semantic_lookup_creates_a_stable_default_environment() -> anyhow::Result<()> {
        let root = SystemPath::new("/project").to_path_buf();
        let path = root.join("script.py");
        let metadata = ProjectMetadata::new("test", root);
        let mut db = TestDb::new(metadata);
        db.write_dedented(
            path.as_str(),
            r#"
            # /// script
            # dependencies = []
            #
            # [tool.ty]
            # project-manager.script = 'uv'
            # ///
            "#,
        )?;
        let file = system_path_to_file(&db, &path)?;
        let environments = db.uv_environments().clone();

        // Semantic queries can reach a script before its environment has been synchronized. They
        // create one stable Salsa input with no uv metadata or initialization error.
        let environment = script_environment(&db, file).context("expected a script environment")?;
        assert_eq!(script_environment(&db, file), Some(environment));
        assert_eq!(environment.synchronized_cache_key(&db), None);
        assert_eq!(environment.uv_metadata(&db), None);
        assert_eq!(environment.initialization_error(&db), None);
        assert!(!environments.is_initialization_pending(&db, file));

        Ok(())
    }

    #[test]
    fn dependency_metadata_changes_recheck_unchanged_imports() -> anyhow::Result<()> {
        let root = dependency_project_root();
        let path = root.join("script.py");
        let mut db = dependency_test_db(root)?;
        let indirect = dependency_script("['parent']");
        db.write_dedented(path.as_str(), &indirect)?;
        let file = system_path_to_file(&db, &path)?;
        let indirect_metadata = dependency_metadata(root, &path, &["parent"]);
        apply_dependency_metadata(&mut db, file, &indirect_metadata)?;
        assert_missing_leaf(&db, file);

        // Before synchronization, dependency checks keep using the previous declarations.
        db.write_dedented(
            path.as_str(),
            &dependency_script("['parent', 'leaf-distribution']"),
        )?;
        assert_missing_leaf(&db, file);
        let declared_metadata = dependency_metadata(root, &path, &["parent", "leaf"]);
        apply_dependency_metadata(&mut db, file, &declared_metadata)?;
        assert!(db.check_file(file).is_empty());

        db.write_dedented(path.as_str(), &indirect)?;
        assert!(db.check_file(file).is_empty());
        let program = db.program_file(file).program(&db).as_id();

        // Only the synchronization result changes after the preceding check. Its dependency
        // declarations must invalidate the cached diagnostic even though `Program` is unchanged.
        apply_dependency_metadata(&mut db, file, &indirect_metadata)?;
        assert_eq!(db.program_file(file).program(&db).as_id(), program);
        assert_missing_leaf(&db, file);
        Ok(())
    }

    #[test]
    fn unused_dependency_follows_edits_before_synchronization() -> anyhow::Result<()> {
        let root = dependency_project_root();
        let path = root.join("script.py");
        let mut db = dependency_test_db(root)?;
        let source = r#"# /// script
# dependencies = ["Leaf_Distribution>=1"]
# [tool.ty]
# project-manager.script = "uv"
# [tool.ty.rules]
# unused-dependency = "warn"
# ///"#;
        db.write_file(&path, source)?;
        let file = system_path_to_file(&db, &path)?;
        apply_dependency_metadata(&mut db, file, &dependency_metadata(root, &path, &["leaf"]))?;
        let check_range = |db: &TestDb, source: &str| -> anyhow::Result<()> {
            let diagnostics = db.check_file(file);
            assert_eq!(diagnostics.len(), 1);
            assert!(diagnostics[0].id().is_lint_named("unused-dependency"));
            let range = diagnostics[0]
                .primary_span()
                .and_then(|span| span.range())
                .context("requirement range")?;
            assert_eq!(&source[range], r#""Leaf_Distribution>=1""#);
            Ok(())
        };
        check_range(&db, source)?;

        db.write_file(&path, format!("{source}\nmod = __import__('leaf')\n"))?;
        assert!(db.check_file(file).is_empty());

        let moved = format!("# café\r\n{source}");
        db.write_file(&path, &moved)?;
        check_range(&db, &moved)?;

        db.write_file(&path, source.replace("Leaf_Distribution>=1", "other"))?;
        assert!(db.check_file(file).is_empty());
        Ok(())
    }

    #[test]
    fn reports_import_of_removed_but_still_installed_dependency() -> anyhow::Result<()> {
        let root = dependency_project_root();
        let path = root.join("script.py");
        let mut db = dependency_test_db(root)?;
        db.write_dedented(
            path.as_str(),
            &dependency_script("['parent', 'leaf-distribution']"),
        )?;
        let file = system_path_to_file(&db, &path)?;
        let declared_metadata = dependency_metadata(root, &path, &["parent", "leaf"]);
        apply_dependency_metadata(&mut db, file, &declared_metadata)?;
        assert!(db.check_file(file).is_empty());

        db.write_dedented(path.as_str(), &dependency_script("[]"))?;
        assert!(db.check_file(file).is_empty());
        let program = db.program_file(file).program(&db).as_id();

        // Nothing depends on `leaf-distribution` anymore, but `import leaf` still resolves.
        // uv gives the installed package a new ID because it is now unmanaged.
        let mut unmanaged_metadata = dependency_metadata(root, &path, &[]);
        unmanaged_metadata["resolution"] = json!({
            "script+test": {"kind": "script", "dependencies": []}
        });
        unmanaged_metadata["environment"]["packages"] = json!({
            "unmanaged-id": {"name": "leaf-distribution", "editable": false}
        });
        unmanaged_metadata["modules"]["leaf"]["owners"] = json!([{"package_id": "unmanaged-id"}]);
        apply_dependency_metadata(&mut db, file, &unmanaged_metadata)?;
        assert_eq!(db.program_file(file).program(&db).as_id(), program);
        assert_missing_leaf(&db, file);
        Ok(())
    }

    #[track_caller]
    fn assert_missing_leaf(db: &TestDb, file: File) {
        let diagnostics = db.check_file(file);
        assert_eq!(diagnostics.len(), 1);
        assert!(
            diagnostics[0]
                .id()
                .is_lint_named("missing-direct-dependency")
        );
        assert!(
            diagnostics[0]
                .headline_message()
                .contains("direct dependency on `leaf-distribution`")
        );
    }

    fn dependency_project_root() -> &'static SystemPath {
        SystemPath::new(if cfg!(windows) {
            "C:/project"
        } else {
            "/project"
        })
    }

    fn dependency_test_db(root: &SystemPath) -> anyhow::Result<TestDb> {
        let environment = root.join(".venv");
        let site_packages = environment.join(if cfg!(windows) {
            "Lib/site-packages"
        } else {
            "lib/python3.13/site-packages"
        });
        let metadata = ProjectMetadata::new("test", root.to_path_buf());
        let mut db = TestDb::new(metadata);
        db.write_dedented(
            environment.join("pyvenv.cfg").as_str(),
            &format!(
                r#"
                home = {root}
                include-system-site-packages = false
                version = 3.13.5
                "#,
            ),
        )?;
        db.write_file(site_packages.join("leaf.py"), "")?;
        Ok(db)
    }

    fn dependency_script(dependencies: &str) -> String {
        format!(
            r#"
            # /// script
            # dependencies = {dependencies}
            #
            # [tool.ty]
            # project-manager.script = 'uv'
            #
            # [tool.ty.rules]
            # missing-direct-dependency = 'error'
            # ///

            import leaf
            "#
        )
    }

    fn dependency_metadata(root: &SystemPath, path: &SystemPath, dependencies: &[&str]) -> Value {
        json!({
            "schema": {"version": "preview"},
            "workspace_root": root.as_str(),
            "environment": {
                "root": root.join(".venv"),
                "python": {"version": "3.13.5"},
                "packages": {
                    "parent": {"name": "parent", "editable": false},
                    "leaf": {"name": "leaf-distribution", "editable": false}
                }
            },
            "script": {"path": path.as_str(), "id": "script+test"},
            "resolution": {
                "script+test": {
                    "kind": "script",
                    "dependencies": dependencies.iter().map(|id| json!({"id": id})).collect::<Vec<_>>()
                },
                "parent": {
                    "kind": "package", "name": "parent", "dependencies": [{"id": "leaf"}]
                },
                "leaf": {"kind": "package", "name": "leaf-distribution", "dependencies": []}
            },
            "modules": {
                "leaf": {"owners": [{"package_id": "leaf"}]}
            }
        })
    }

    fn apply_dependency_metadata(
        db: &mut TestDb,
        file: File,
        metadata: &Value,
    ) -> anyhow::Result<()> {
        let metadata = UvMetadata::from_metadata(&serde_json::to_vec(metadata)?, db.system())?;
        let environment = script_environment(db, file).context("expected a script environment")?;
        environment.set_uv_metadata(db).to(Some(metadata));
        Ok(())
    }

    #[cfg(feature = "test-uv")]
    mod uv {
        use std::process::Command;
        use std::thread;
        use std::time::{Duration, Instant};

        use anyhow::Context;
        use ruff_db::files::{File, system_path_to_file};
        use ruff_db::system::{
            DbWithTestSystem, DbWithWritableSystem, OsSystem, System as _, SystemPath,
            SystemPathBuf,
        };
        use ruff_ranged_value::ValueSource;
        use salsa::Database as _;
        use ty_python_semantic::Db as _;
        use ty_static::EnvVars;

        use super::super::{ScriptEnvironmentAvailability, UvSyncChanges, script_environment};
        use crate::db::testing::TestDb;
        use crate::metadata::Options;
        use crate::{Db as _, ProjectMetadata, uv_test_env_vars};

        #[test]
        fn newer_project_refresh_discards_old_metadata() -> anyhow::Result<()> {
            let mut case = UvTestCase::project(
                r#"
                [project]
                name = 'example'
                version = '0.1.0'
                requires-python = '>=3.8'
                "#,
            )?;
            let root = case.db.project().root(&case.db).to_path_buf();
            let environments = case.db.uv_environments().clone();
            environments.request_project_sync(&case.db, &root, &|_, _| None);

            // Leave the first result unapplied, then add a dependency-free workspace member.
            environments
                .sync_wakeups()
                .recv_timeout(Duration::from_secs(30))?;
            assert!(environments.has_pending_synchronizations());
            let member_root = root.join("member");
            case.db.write_dedented(
                member_root.join("pyproject.toml").as_str(),
                r#"
                [project]
                name = 'member'
                version = '0.1.0'
                requires-python = '>=3.8'
                "#,
            )?;
            case.db.write_dedented(
                case.path.as_str(),
                r#"
                [project]
                name = 'example'
                version = '0.1.0'
                requires-python = '>=3.8'

                [tool.uv.workspace]
                members = ['member']
                "#,
            )?;
            case.sync_workspace()?;
            environments.request_project_sync(&case.db, &root, &|_, _| None);

            let mut changes = environments.poll_sync(&mut case.db);
            if changes.project.is_none() {
                changes = case.wait_for_synchronizations()?;
            }
            assert!(changes.project.is_some());
            assert!(!environments.has_pending_synchronizations());

            let workspace = case.db.project().metadata(&case.db).uv_workspace();
            assert_eq!(workspace.error, None);
            assert_eq!(
                workspace
                    .metadata
                    .as_ref()
                    .context("missing uv metadata")?
                    .members()
                    .iter()
                    .find(|member| member.name.as_ref() == "member")
                    .map(|member| member.path.as_path()),
                Some(member_root.as_path())
            );
            Ok(())
        }

        #[test]
        fn disabled_project_manager_discards_completed_refresh() -> anyhow::Result<()> {
            let mut case = UvTestCase::project(
                r#"
                [project]
                name = 'example'
                version = '0.1.0'
                requires-python = '>=3.8'
                "#,
            )?;
            let root = case.db.project().root(&case.db).to_path_buf();
            let environments = case.db.uv_environments().clone();
            environments.request_project_sync(&case.db, &root, &|_, _| None);
            environments
                .sync_wakeups()
                .recv_timeout(Duration::from_secs(30))?;

            environments.cancel_project_sync();
            let changes = environments.poll_sync(&mut case.db);
            assert!(changes.project.is_none());
            assert!(!environments.has_pending_synchronizations());
            assert!(
                case.db
                    .project()
                    .metadata(&case.db)
                    .uv_workspace_metadata()
                    .is_none()
            );
            Ok(())
        }

        #[test]
        fn initial_background_synchronization_is_pending_until_completion() -> anyhow::Result<()> {
            let mut case = UvTestCase::script(
                r#"
                # /// script
                # requires-python = ">=3.12"
                # dependencies = ["attrs==25.4.0"]
                #
                # [tool.ty]
                # project-manager.script = 'uv'
                # ///

                from attrs import define
                "#,
            )?;
            let environments = case.db.uv_environments().clone();

            environments.request_sync(
                &mut case.db,
                case.file,
                ScriptEnvironmentAvailability::Pending,
                &|_, _| None,
            );
            assert!(environments.is_initialization_pending(&case.db, case.file));

            assert_eq!(case.wait_for_synchronizations()?.scripts, vec![case.file]);
            assert!(!environments.is_initialization_pending(&case.db, case.file));
            case.assert_can_import("attrs")?;

            Ok(())
        }

        #[test]
        fn reopening_during_initial_save_waits_for_synchronization() -> anyhow::Result<()> {
            let mut case = UvTestCase::script(
                r#"
                # /// script
                # requires-python = ">=3.12"
                # dependencies = ["attrs==25.4.0"]
                #
                # [tool.ty]
                # project-manager.script = 'uv'
                # ///

                from attrs import define
                "#,
            )?;
            let environments = case.db.uv_environments().clone();

            // Saving new script metadata keeps diagnostics visible. Reopening the saved
            // script before uv finishes defers diagnostics until its dependencies are ready.
            environments.request_sync(
                &mut case.db,
                case.file,
                ScriptEnvironmentAvailability::Available,
                &|_, _| None,
            );
            assert!(!environments.is_initialization_pending(&case.db, case.file));
            environments.request_sync(
                &mut case.db,
                case.file,
                ScriptEnvironmentAvailability::Pending,
                &|_, _| None,
            );
            assert!(environments.is_initialization_pending(&case.db, case.file));

            assert_eq!(case.wait_for_synchronizations()?.scripts, vec![case.file]);
            assert!(!environments.is_initialization_pending(&case.db, case.file));
            case.assert_can_import("attrs")?;

            Ok(())
        }

        #[test]
        fn default_environment_is_pending_during_initial_synchronization() -> anyhow::Result<()> {
            let mut case = UvTestCase::script(
                r#"
                # /// script
                # requires-python = ">=3.12"
                # dependencies = ["attrs==25.4.0"]
                #
                # [tool.ty]
                # project-manager.script = 'uv'
                # ///

                from attrs import define
                "#,
            )?;
            let environments = case.db.uv_environments().clone();

            // Semantic analysis can reach a script before the host requests synchronization.
            // The missing-import diagnostic must clear when the environment becomes available.
            let _ = case.db.program_file(case.file);
            let diagnostics = case.db.check_file(case.file);
            assert_eq!(diagnostics.len(), 1);
            assert_eq!(diagnostics[0].id().as_str(), "import-not-found");

            let environment = script_environment(&case.db, case.file)
                .context("expected a default script environment")?;

            environments.request_sync(
                &mut case.db,
                case.file,
                ScriptEnvironmentAvailability::Pending,
                &|_, _| None,
            );
            assert_eq!(script_environment(&case.db, case.file), Some(environment));
            assert!(environments.is_initialization_pending(&case.db, case.file));

            assert_eq!(case.wait_for_synchronizations()?.scripts, vec![case.file]);
            assert_eq!(script_environment(&case.db, case.file), Some(environment));
            case.assert_can_import("attrs")?;
            assert!(case.db.check_file(case.file).is_empty());

            Ok(())
        }

        #[test]
        fn returning_to_previous_metadata_resynchronizes_the_environment() -> anyhow::Result<()> {
            let initial = r#"
            # /// script
            # requires-python = ">=3.12"
            # dependencies = ["attrs==25.4.0"]
            #
            # [tool.ty]
            # project-manager.script = 'uv'
            # ///

            from attrs import define
            "#;
            let mut case = UvTestCase::script(initial)?;
            let environments = case.db.uv_environments().clone();
            environments.request_sync(
                &mut case.db,
                case.file,
                ScriptEnvironmentAvailability::Pending,
                &|_, _| None,
            );
            assert_eq!(case.wait_for_synchronizations()?.scripts, vec![case.file]);
            case.assert_can_import("attrs")?;

            case.db.write_dedented(
                case.path.as_str(),
                r#"
                # /// script
                # requires-python = ">=3.12"
                # dependencies = ["anyio"]
                #
                # [tool.ty]
                # project-manager.script = 'uv'
                # ///

                from attrs import define
                "#,
            )?;
            let wakeups = environments.sync_wakeups();
            environments.request_sync(
                &mut case.db,
                case.file,
                ScriptEnvironmentAvailability::Pending,
                &|_, _| None,
            );

            // Wait until uv has changed the virtual environment, but leave its result unapplied.
            wakeups
                .recv_timeout(Duration::from_secs(30))
                .context("intermediate script synchronization did not finish")?;

            // Restoring the original metadata must reinstall its dependencies, even though its
            // cache key matches the last synchronization whose result was applied.
            case.db.write_dedented(case.path.as_str(), initial)?;
            environments.request_sync(
                &mut case.db,
                case.file,
                ScriptEnvironmentAvailability::Pending,
                &|_, _| None,
            );
            assert!(!environments.is_initialization_pending(&case.db, case.file));

            let mut changed = environments.poll_sync(&mut case.db).scripts;
            changed.extend(case.wait_for_synchronizations()?.scripts);
            assert_eq!(changed, vec![case.file]);
            case.assert_can_import("attrs")?;

            Ok(())
        }

        #[test]
        fn background_result_cancels_snapshots_before_locking_entry() -> anyhow::Result<()> {
            let mut case = UvTestCase::script(
                r#"
                # /// script
                # requires-python = ">=3.12"
                # dependencies = []
                #
                # [tool.ty]
                # project-manager.script = 'uv'
                # ///
                "#,
            )?;
            let environments = case.db.uv_environments().clone();
            environments.request_sync(
                &mut case.db,
                case.file,
                ScriptEnvironmentAvailability::Pending,
                &|_, _| None,
            );
            environments
                .sync_wakeups()
                .recv_timeout(Duration::from_secs(30))
                .context("script synchronization did not finish")?;

            let entry = environments
                .existing_entry(case.file)
                .context("expected a script environment entry")?;
            let snapshot = case.db.clone();
            let reader = thread::spawn(move || {
                let deadline = Instant::now() + Duration::from_secs(5);
                while salsa::Cancelled::catch(|| snapshot.unwind_if_revision_cancelled()).is_ok() {
                    assert!(Instant::now() < deadline, "snapshot was not cancelled");
                    thread::sleep(Duration::from_millis(1));
                }

                // A cancelled query may need this lock before it can drop its snapshot. Use a
                // timeout so a regression fails instead of deadlocking the test itself.
                assert!(
                    entry.try_lock_for(Duration::from_secs(1)).is_some(),
                    "the entry lock was held while waiting for a cancelled snapshot"
                );
                drop(snapshot);
            });

            assert_eq!(
                environments.poll_sync(&mut case.db).scripts,
                vec![case.file]
            );
            reader
                .join()
                .map_err(|_| anyhow::anyhow!("reader panicked"))?;
            Ok(())
        }

        struct UvTestCase {
            _temp_dir: tempfile::TempDir,
            db: TestDb,
            file: File,
            path: SystemPathBuf,
        }

        impl UvTestCase {
            fn script(source: &str) -> anyhow::Result<Self> {
                Self::new("script.py", source, false)
            }

            fn project(source: &str) -> anyhow::Result<Self> {
                let case = Self::new("pyproject.toml", source, true)?;
                case.sync_workspace()?;
                Ok(case)
            }

            fn wait_for_synchronizations(&mut self) -> anyhow::Result<UvSyncChanges> {
                let environments = self.db.uv_environments().clone();
                let wakeups = environments.sync_wakeups();
                let mut changes = UvSyncChanges::default();

                while environments.has_pending_synchronizations() {
                    wakeups
                        .recv_timeout(Duration::from_secs(30))
                        .context("uv synchronization did not finish")?;
                    let completed = environments.poll_sync(&mut self.db);
                    changes.scripts.extend(completed.scripts);
                    changes.project = completed.project.or(changes.project);
                }

                Ok(changes)
            }

            fn sync_workspace(&self) -> anyhow::Result<()> {
                let output = Command::new(self.db.test_system().env_var(EnvVars::UV)?)
                    .env_clear()
                    .envs(uv_test_env_vars())
                    .current_dir(self.db.project().root(&self.db))
                    .args(["sync", "--offline"])
                    .output()?;
                anyhow::ensure!(
                    output.status.success(),
                    "uv sync failed: {}",
                    String::from_utf8_lossy(&output.stderr)
                );
                Ok(())
            }

            fn assert_can_import(&self, module: &str) -> anyhow::Result<()> {
                let environment = script_environment(&self.db, self.file)
                    .context("expected a script environment")?;
                let metadata = environment.uv_metadata(&self.db).with_context(|| {
                    format!(
                        "script synchronization did not produce uv metadata: {:?}",
                        environment.initialization_error(&self.db)
                    )
                })?;
                let root = metadata
                    .environment()
                    .context("uv metadata did not include a virtual environment")?;
                let python = if cfg!(windows) {
                    root.join("Scripts/python.exe")
                } else {
                    root.join("bin/python")
                };
                let output = Command::new(python.as_std_path())
                    .env_clear()
                    .envs(uv_test_env_vars())
                    .args(["-c", &format!("import {module}")])
                    .output()?;

                anyhow::ensure!(
                    output.status.success(),
                    "failed to import `{module}` from the synchronized environment: {}",
                    String::from_utf8_lossy(&output.stderr)
                );

                Ok(())
            }

            fn new(file_name: &str, source: &str, project_uses_uv: bool) -> anyhow::Result<Self> {
                let temp_dir = tempfile::tempdir()?;
                let root = SystemPath::from_std_path(temp_dir.path())
                    .context("temporary directory is not a valid UTF-8 path")?;
                // uv resolves symlinks, including macOS's symlinked temporary directory.
                let root = OsSystem::default().canonicalize_path(root)?;
                let mut metadata = ProjectMetadata::new("test", root.clone());
                if project_uses_uv {
                    metadata.set_override_options(Options::from_toml_str(
                        "project-manager.project = 'uv'",
                        ValueSource::Cli,
                    )?);
                }
                let mut db = TestDb::new(metadata);
                db.use_system(OsSystem::new(&root));
                db.test_system().clear_env_vars();
                db.test_system().set_env_vars(uv_test_env_vars());

                let uv = OsSystem::default().which("uv")?;
                db.test_system().set_env_var(EnvVars::UV, uv.as_str());

                let path = root.join(file_name);
                db.write_dedented(path.as_str(), source)?;
                let file = system_path_to_file(&db, &path)?;

                Ok(Self {
                    _temp_dir: temp_dir,
                    db,
                    file,
                    path,
                })
            }
        }
    }
}
