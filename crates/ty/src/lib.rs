mod args;
mod logging;
mod printer;
mod python_version;
mod rule;
mod server;
mod version;

use std::fmt::Display;
use std::io::{self, BufWriter, Write};
use std::process::{ExitCode, Termination};
use std::sync::Mutex;
use std::time::Duration;

use anyhow::Result;
use anyhow::{Context, anyhow};
use clap::{CommandFactory, Parser};
use colored::Colorize;
use crossbeam::channel as crossbeam_channel;
use rayon::ThreadPoolBuilder;
use ruff_command_line::TerminalColor;
use ruff_db::cancellation::{CancellationToken, CancellationTokenSource};
use ruff_db::diagnostic::{Diagnostic, DiagnosticId, DisplayDiagnosticConfig, Severity};
use ruff_db::files::File;
use ruff_db::system::{OsSystem, System, SystemPath, SystemPathBuf};
use ruff_db::{STACK_SIZE, max_parallelism};
use ruff_diagnostics::Applicability;
use ruff_python_ast::script::ScriptTag;
use ruff_ranged_value::RangedValue;
use salsa::Database;
use ty_combine::Combine;
use ty_project::metadata::Options;
use ty_project::metadata::options::ProjectManager;
use ty_project::metadata::settings::TerminalSettings;
use ty_project::watch::ProjectWatcher;
use ty_project::{
    ChangeResult, CollectReporter, Db, ProgressReporter, Project, ScriptEnvironmentAvailability,
    UseUv, UvSyncProgress, UvWorkspace, watch,
};
use ty_project::{ProjectDatabase, ProjectMetadata, ProjectReloadResult};
use ty_python_semantic::{
    FixAllResult, FixProgress, fix_all_diagnostics, suppress_all_diagnostics,
};
use ty_static::EnvVars;

use crate::args::{CheckCommand, Command, ExplainCommand, HelpFormat};
use crate::logging::{IndicatifWriter, VerbosityLevel, setup_tracing};
use crate::printer::Printer;
pub use args::Cli;

pub fn run() -> anyhow::Result<ExitStatus> {
    setup_rayon();
    ruff_db::set_program_version(crate::version::version().to_string()).unwrap();

    let args = wild::args_os();
    let args =
        ruff_command_line::expand_args(args).context("Failed to read CLI arguments from file")?;
    let args = Cli::parse_from(args);

    match args.command {
        Command::Check(check_args) => run_check(check_args),
        Command::Server(server_args) => server::run(&server_args),
        Command::Version { output_format } => version(output_format).map(|()| ExitStatus::Success),
        Command::GenerateShellCompletion { shell } => {
            // The generator panics on write errors. Handle stdout errors in the CLI instead.
            let mut completions = Vec::new();
            shell.generate(&mut Cli::command(), &mut completions);
            io::stdout().lock().write_all(&completions)?;
            Ok(ExitStatus::Success)
        }
        Command::Explain { command } => match command {
            ExplainCommand::Rule {
                rule,
                output_format,
            } => {
                if let Some(name) = rule {
                    rule::rule(&name, output_format)?;
                } else {
                    rule::rules(output_format)?;
                }
                Ok(ExitStatus::Success)
            }
        },
    }
}

fn version(output_format: HelpFormat) -> Result<()> {
    let mut stdout = Printer::default().stream_for_requested_summary().lock();
    let version_info = crate::version::version();

    match output_format {
        HelpFormat::Text => {
            writeln!(stdout, "ty {version_info}")?;
        }
        HelpFormat::Json => {
            serde_json::to_writer_pretty(&mut stdout, &version_info)?;
        }
    }
    Ok(())
}

fn run_check(args: CheckCommand) -> anyhow::Result<ExitStatus> {
    // Enabled ANSI colors on Windows 10.
    #[cfg(windows)]
    assert!(colored::control::set_virtual_terminal(true).is_ok());

    let color = TerminalColor::resolve(args.color);
    colored::control::set_override(color.should_colorize(&io::stdout()));

    if let Some(color_override) = color.as_override() {
        // indicatif bars styled while hidden use the stdout setting (`set_colors_enabled`)
        // even when later drawn on stderr. Bars styled after attachment to stderr use its setting.
        console::set_colors_enabled(color_override);
        console::set_colors_enabled_stderr(color_override);
    }

    let verbosity = args.verbosity.level();
    let printer = Printer::new(verbosity, args.no_progress);
    let progress = indicatif::MultiProgress::with_draw_target(printer.progress_target());
    let tracing_progress = progress.clone();
    let _guard = setup_tracing(verbosity, color, move || {
        IndicatifWriter::stderr(tracing_progress.clone())
    })?;

    tracing::debug!("Version: {}", version::version());

    // The base path to which all CLI arguments are relative to.
    let cwd = current_directory()?;

    let project_path = args
        .project
        .as_ref()
        .map(|project| {
            if project.as_std_path().is_dir() {
                Ok(SystemPath::absolute(project, &cwd))
            } else {
                Err(anyhow!(
                    "Provided project path `{project}` is not a directory"
                ))
            }
        })
        .transpose()?
        .unwrap_or_else(|| cwd.clone());

    let check_paths: Vec<_> = args
        .paths
        .iter()
        .map(|path| SystemPath::absolute(path, &cwd))
        .collect();

    let mode = if args.fix {
        MainLoopMode::Fix(FixMode::ApplyFixes)
    } else if args.add_ignore {
        MainLoopMode::Fix(FixMode::AddIgnore)
    } else if args.update_baseline {
        MainLoopMode::UpdateBaseline
    } else {
        MainLoopMode::Check
    };

    let system = OsSystem::new(&cwd);
    let watch = args.watch;
    let exit_zero = args.exit_zero;
    let memory_report = std::env::var(EnvVars::TY_MEMORY_REPORT).ok();
    let config_file = args
        .config_file
        .as_ref()
        .map(|path| SystemPath::absolute(path, &cwd));
    let force_exclude = args.force_exclude();

    let use_uv = UseUv::from_system(&system);
    let mut project_metadata = match &config_file {
        Some(config_file) => {
            ProjectMetadata::from_config_file(config_file.clone(), &project_path, &system)?
        }
        None => ProjectMetadata::discover(&project_path, &system)?,
    };

    project_metadata.apply_configuration_files(&system)?;

    let env_options = Options::from_uv_mode(use_uv.map(RangedValue::cli));
    project_metadata.set_override_options(env_options.combine(args.into_options()));
    if let [path] = check_paths.as_slice()
        && system.is_file(path)
        && system
            .read_to_string(path)
            .is_ok_and(|source| ScriptTag::parse(&source).is_some())
    {
        // A single PEP 723 script uses its own uv environment, even with an explicit ty
        // configuration file. The other explicit paths still discover workspace metadata.
        project_metadata.override_project_manager(RangedValue::cli(ProjectManager::None));
    }

    if project_metadata.project_uses_uv() {
        let workspace = UvWorkspace::discover(&project_path, &system);
        project_metadata.apply_uv_workspace(&system, workspace)?;
    }

    let mut db = ProjectDatabase::fallible(project_metadata, system)?;
    let project = db.project();

    if matches!(mode, MainLoopMode::UpdateBaseline) && project.settings(&db).baseline().is_none() {
        return Err(anyhow!(
            "`--update-baseline` requires a baseline path from `--baseline` or configuration"
        ));
    }

    project.set_verbose(&mut db, verbosity >= VerbosityLevel::Verbose);
    project.set_force_exclude(&mut db, force_exclude);

    if !check_paths.is_empty() {
        project.set_included_paths(&mut db, check_paths);
    }

    // Eviction can be disabled for a short-lived database even if its inputs
    // can still change.
    if !watch {
        ruff_db::disable_eviction(&mut db);
    }

    // The CLI never opens files, so this is safe even where the freeze below isn't
    db.freeze_open_files();

    // A one-shot check never mutates these heavily read inputs, so freezing them avoids recording
    // unnecessary Salsa dependencies. Baseline updates write the output only after checking and
    // never feed it back to the database. Watch mode updates inputs incrementally, fix modes apply
    // source-text overrides, and memory reports measure the database without this optimization, so
    // they must keep the inputs mutable.
    let freeze_inputs = match mode {
        MainLoopMode::Check | MainLoopMode::UpdateBaseline => !watch && memory_report.is_none(),
        MainLoopMode::Fix(_) => false,
    };
    if freeze_inputs {
        db.freeze();
    }

    let (main_loop, main_loop_cancellation_token) = MainLoop::new(mode, printer, progress);

    // Listen to Ctrl+C and abort the watch mode.
    let main_loop_cancellation_token = Mutex::new(Some(main_loop_cancellation_token));
    ctrlc::set_handler(move || {
        let mut lock = main_loop_cancellation_token.lock().unwrap();

        if let Some(token) = lock.take() {
            token.stop();
        }
    })?;

    let result = main_loop.run_and_report(&mut db, watch, memory_report.as_deref());
    // Skip dropping cached queries even if the reader closed stdout early.
    db.forget_storage_on_exit();
    let exit_status = result?;

    if matches!(exit_status, ExitStatus::Interrupted) {
        return Ok(ExitStatus::Interrupted);
    }

    if exit_zero {
        Ok(ExitStatus::Success)
    } else {
        Ok(exit_status)
    }
}

#[derive(Copy, Clone)]
pub enum ExitStatus {
    /// The command completed successfully.
    Success = 0,

    /// Checking was successful but there were errors, or executable discovery found no match.
    Failure = 1,

    /// The command failed due to an invocation error (e.g. the current directory no longer exists, incorrect CLI arguments, ...)
    Error = 2,

    /// Internal ty error (panic, or any other error that isn't due to the user using the
    /// program incorrectly or transient environment errors).
    InternalError = 101,

    /// Checking was interrupted by Ctrl+C.
    Interrupted = 130,
}

impl ExitStatus {
    const fn is_internal_error(self) -> bool {
        matches!(self, ExitStatus::InternalError)
    }
}

impl Termination for ExitStatus {
    fn report(self) -> ExitCode {
        ExitCode::from(self as u8)
    }
}

struct MainLoop {
    mode: MainLoopMode,

    /// Sender that can be used to send messages to the main loop.
    sender: crossbeam_channel::Sender<MainLoopMessage>,

    /// Receiver for the messages sent **to** the main loop.
    receiver: crossbeam_channel::Receiver<MainLoopMessage>,

    /// The file system watcher, if running in watch mode.
    watcher: Option<ProjectWatcher>,

    /// Progress for the current synchronization batch, cleared before checking starts.
    sync_progress: Option<SyncProgress>,

    /// Shared with tracing so warnings can be printed above active progress bars.
    progress: indicatif::MultiProgress,

    /// Interface for displaying information to the user.
    printer: Printer,

    /// Cancellation token that gets set by Ctrl+C.
    /// Used for long-running operations on the main thread. Operations on background threads
    /// use Salsa's cancellation mechanism.
    cancellation_token: CancellationToken,
}

impl MainLoop {
    fn new(
        mode: MainLoopMode,
        printer: Printer,
        progress: indicatif::MultiProgress,
    ) -> (Self, MainLoopCancellationToken) {
        let (sender, receiver) = crossbeam_channel::bounded(10);

        let cancellation_token_source = CancellationTokenSource::new();
        let cancellation_token = cancellation_token_source.token();

        (
            Self {
                mode,
                sender: sender.clone(),
                receiver,
                watcher: None,
                sync_progress: None,
                progress,
                printer,
                cancellation_token,
            },
            MainLoopCancellationToken {
                sender,
                source: cancellation_token_source,
            },
        )
    }

    fn start_watching(&mut self, db: &mut ProjectDatabase) -> Result<()> {
        tracing::debug!("Starting watch mode");
        let sender = self.sender.clone();
        let watcher = watch::directory_watcher(move |event| {
            // A final batch of file changes can arrive after Ctrl+C has closed the receiver.
            if sender.send(MainLoopMessage::ApplyChanges(event)).is_err() {
                tracing::debug!("Ignoring file changes after the main loop exited");
            }
        })?;

        self.watcher = Some(ProjectWatcher::new(watcher, db));
        Ok(())
    }

    fn run_and_report(
        self,
        db: &mut ProjectDatabase,
        watch: bool,
        memory_report: Option<&str>,
    ) -> Result<ExitStatus> {
        let printer = self.printer;
        let exit_status = self.run(db, watch)?;
        tracing::debug!("Exiting main loop");

        let mut stdout = printer.stream_for_requested_summary().lock();
        match memory_report {
            Some("short") => write!(stdout, "{}", db.salsa_memory_dump().display_short())?,
            Some("full") => write!(stdout, "{}", db.salsa_memory_dump().display_full())?,
            Some("json") => writeln!(stdout, "{}", db.salsa_memory_dump().to_json())?,
            Some(other) => {
                tracing::warn!(
                    "Unknown value for `TY_MEMORY_REPORT`: `{other}`. \
                    Valid values are `short`, `full`, and `json`."
                );
            }
            None => {}
        }

        Ok(exit_status)
    }

    fn run(mut self, db: &mut ProjectDatabase, watch: bool) -> Result<ExitStatus> {
        tracing::debug!("Starting main loop");

        let mut revision = 0u64;

        // In fix mode, both the initial check and the check after fixing send
        // `CheckCompleted`. The handler uses `recheck` to tell them apart.
        //
        // - With `None`, run the fix loop on the diagnostics. If it attempts
        //   any edits, save the fix errors in `recheck` and queue another check.
        // - With `Some`, skip the fix loop and print the updated diagnostics
        //   along with the saved errors.
        //
        // A file or environment change resets `recheck` to `None` so the next
        // check can find fixes for the new revision.
        let mut recheck: Option<Recheck> = None;

        // A change can cancel the recheck, but the fixes already written to disk
        // still count. Reset this count only after printing the summary.
        let mut fixed = 0;

        let uv_sync_wakeups = db.uv_environments().sync_wakeups();
        let (check_sender, check_receiver) = crossbeam_channel::bounded(1);

        self.spawn_indexing_task(db);

        // Apply all queued changes before starting a pending check because every applied change
        // cancels the running check.
        while let Ok(message) = crossbeam_channel::select_biased! {
            recv(uv_sync_wakeups) -> wakeup => {
                wakeup.map(|()| MainLoopMessage::PollUvEnvironments)
            }
            recv(self.receiver) -> message => message,
            recv(check_receiver) -> request => request.map(|()| MainLoopMessage::CheckWorkspace),
        } {
            match message {
                MainLoopMessage::ProjectIndexed => {
                    if watch {
                        self.start_watching(db)?;
                    }
                    let scripts = db.project().scripts_to_synchronize(db);
                    self.synchronize_scripts(db, &scripts);
                    request_check(&check_sender);
                }
                MainLoopMessage::CheckWorkspace => {
                    // Synchronization may have started after this request was queued.
                    if db.uv_environments().has_pending_synchronizations() {
                        tracing::debug!("Deferring check until uv synchronization completes");
                        continue;
                    }

                    self.sync_progress = None;
                    let db = db.clone();
                    let sender = self.sender.clone();
                    let (progress, errors) = if let Some(recheck) = &mut recheck {
                        let progress = recheck
                            .progress
                            .take()
                            .unwrap_or_else(|| CheckProgress::new(self.progress.clone()));
                        progress.bar.set_message("Rechecking");

                        // Keep the errors in case a uv wakeup restarts this check without changes.
                        (progress, recheck.errors.clone())
                    } else {
                        (CheckProgress::new(self.progress.clone()), Vec::new())
                    };

                    // Spawn a new task that checks the project. This needs to be done in a separate thread
                    // to prevent blocking the main loop here.
                    rayon::spawn(move || {
                        match check_project(db, progress, errors) {
                            Ok(result) => {
                                // Send the result back to the main loop for printing.
                                let _ = sender
                                    .send(MainLoopMessage::CheckCompleted { result, revision });
                            }
                            Err(cancelled) => {
                                tracing::debug!("Check has been cancelled: {cancelled:?}");
                            }
                        }
                    });

                    tracing::debug!("Waiting for next main loop message.");
                    continue;
                }
                MainLoopMessage::CheckCompleted {
                    result,
                    revision: check_revision,
                } => {
                    if self.cancellation_token.is_cancelled() {
                        // The Ctrl+C handler also sends Exit.
                        continue;
                    }

                    if check_revision != revision {
                        tracing::debug!(
                            "Discarding check result for outdated revision: \
                            current: {revision}, result revision: {check_revision}"
                        );
                        continue;
                    }

                    if db.project().files(db).is_empty() {
                        tracing::warn!("No python files found under the given path(s)");
                    }

                    let mut result = result;
                    if !matches!(self.mode, MainLoopMode::UpdateBaseline) {
                        retain_visible_diagnostics(&mut result);
                    }

                    let diagnostics = match self.mode {
                        MainLoopMode::Check => {
                            // TODO: We should have an official flag to silence workspace diagnostics.
                            if std::env::var("TY_MEMORY_REPORT").as_deref() == Ok("json") {
                                return Ok(ExitStatus::Success);
                            }

                            self.write_diagnostics(db, &result, 0)?;

                            result
                        }
                        MainLoopMode::Fix(mode) => {
                            // If `recheck` is `Some`, the fix loop has already run. Skip straight
                            // to reporting so a failed fix doesn't trigger an endless retry loop.
                            if let Some(recheck) = recheck.take() {
                                tracing::debug!(
                                    target: "ty::fix",
                                    "Applying fixes and rechecking took {:.3}s",
                                    recheck.start.elapsed().as_secs_f64(),
                                );
                            } else {
                                let progress =
                                    CheckProgress::for_fixes(self.progress.clone(), mode);
                                let fix_progress = (!self.progress.is_hidden())
                                    .then_some(&progress as &dyn FixProgress);

                                let start = ruff_db::Instant::now();
                                let outcome = match mode {
                                    FixMode::AddIgnore => suppress_all_diagnostics(
                                        db,
                                        result,
                                        &self.cancellation_token,
                                        fix_progress,
                                    ),
                                    FixMode::ApplyFixes => fix_all_diagnostics(
                                        db,
                                        result,
                                        Applicability::Safe,
                                        &self.cancellation_token,
                                        fix_progress,
                                    ),
                                };

                                let Ok(outcome) = outcome else {
                                    // Fixing was cancelled. Let the main loop handle `Exit`.
                                    continue;
                                };

                                match outcome {
                                    FixAllResult::Unchanged(diagnostics) => result = diagnostics,
                                    FixAllResult::Fixed { count, errors } => {
                                        // Even diagnostics in unchanged files can point into edited files.
                                        // Recheck once all edits have been committed or reverted.
                                        tracing::debug!(
                                            target: "ty::fix",
                                            "Applying fixes took {:.3}s. Rechecking project",
                                            start.elapsed().as_secs_f64(),
                                        );

                                        fixed += count;
                                        recheck = Some(Recheck {
                                            errors,
                                            start,
                                            progress: Some(progress),
                                        });

                                        revision += 1;
                                        request_check(&check_sender);
                                        continue;
                                    }
                                }
                            }

                            self.write_diagnostics(db, &result, fixed)?;
                            fixed = 0;

                            result
                        }
                        MainLoopMode::UpdateBaseline => {
                            let settings = db.project().settings(db);
                            let Some(baseline_path) = settings.baseline() else {
                                return Err(anyhow!(
                                    "`--update-baseline` requires a baseline path from `--baseline` or configuration"
                                ));
                            };
                            let result = ty_project::baseline::write(db, baseline_path, result)?;
                            if !result.diagnostics.is_empty() {
                                self.write_diagnostics(db, &result.diagnostics, 0)?;
                            }

                            if settings.terminal().output_format.is_human_readable() {
                                let count = result.count;
                                writeln!(
                                    self.printer.stream_for_requested_summary(),
                                    "Updated baseline `{baseline_path}` with {count} diagnostic{}.",
                                    if count == 1 { "" } else { "s" }
                                )?;
                            }

                            result.diagnostics
                        }
                    };

                    if self.cancellation_token.is_cancelled() {
                        continue;
                    }

                    let terminal_settings = db.project().settings(db).terminal();
                    let exit_status = exit_status_from_diagnostics(&diagnostics, terminal_settings);

                    if exit_status.is_internal_error() {
                        tracing::warn!(
                            "A fatal error occurred while checking some files. \
                            Not all project files were analyzed. \
                            See the diagnostics list above for details."
                        );
                    }

                    if self.watcher.is_some() {
                        continue;
                    }

                    return Ok(exit_status);
                }

                MainLoopMessage::PollUvEnvironments => {
                    let environments = db.uv_environments().clone();
                    let changes = environments.poll_sync(db);

                    if !changes.is_empty() {
                        revision += 1;
                        recheck = None;
                    }

                    if matches!(changes.project, Some(ProjectReloadResult::Changed { .. })) {
                        let scripts = db.project().scripts_to_synchronize(db);
                        self.synchronize_scripts(db, &scripts);
                    }
                    if !changes.is_empty()
                        && let Some(watcher) = self.watcher.as_mut()
                    {
                        watcher.update(db);
                    }
                    request_check(&check_sender);
                }

                MainLoopMessage::ApplyChanges(changes) => {
                    revision += 1;
                    recheck = None;

                    // Automatically cancels any pending queries and waits for them to complete.
                    let result = db.apply_changes(&changes);
                    self.synchronize_environments(db, &result)?;

                    if let Some(watcher) = self.watcher.as_mut() {
                        watcher.update(db);
                    }

                    request_check(&check_sender);
                }
                MainLoopMessage::Exit => {
                    // Cancel any pending queries and wait for them to complete.
                    db.trigger_cancellation();
                    return Ok(ExitStatus::Interrupted);
                }
            }

            tracing::debug!("Waiting for next main loop message.");
        }

        Ok(ExitStatus::Success)
    }

    /// Every CLI check needs the file index. Build it in the background so the main loop
    /// can handle Ctrl-C while walking the check paths.
    fn spawn_indexing_task(&self, db: &ProjectDatabase) {
        let db = db.clone();
        let sender = self.sender.clone();
        let progress = self.progress.clone();
        rayon::spawn(move || {
            let indexed = {
                // Indicatif skips terminal cleanup while unwinding.
                let progress = CheckProgress::new(progress);
                progress.start_indexing();
                salsa::Cancelled::catch(|| db.project().files(&db))
            };

            if indexed.is_err() {
                // On Ctrl-C, the main loop is already handling `Exit` and waiting
                // for this worker to release its database handle.
                return;
            }

            let _ = sender.send(MainLoopMessage::ProjectIndexed);
        });
    }

    fn synchronize_environments(
        &mut self,
        db: &mut ProjectDatabase,
        changes: &ChangeResult,
    ) -> Result<()> {
        // Keep active progress visible after clearing the previous check's output.
        self.progress.suspend(Printer::clear_screen)?;

        let project_path = changes.project_sync_path();
        let scripts = changes.scripts_to_synchronize(db);
        if project_path.is_none() && scripts.is_empty() {
            return Ok(());
        }

        let progress = self
            .sync_progress
            .get_or_insert_with(|| SyncProgress::new(self.progress.clone()));

        if let Some(project_path) = project_path {
            db.uv_environments()
                .request_project_sync(db, project_path, &|db, project| {
                    progress.for_project(db, project)
                });
        }
        self.synchronize_scripts(db, &scripts);
        Ok(())
    }

    fn synchronize_scripts(&mut self, db: &mut ProjectDatabase, scripts: &[File]) {
        let environments = db.uv_environments().clone();

        if scripts.is_empty() {
            return;
        }

        let progress = self
            .sync_progress
            .get_or_insert_with(|| SyncProgress::new(self.progress.clone()));

        for &file in scripts {
            environments.request_sync(
                db,
                file,
                ScriptEnvironmentAvailability::Pending,
                &|db, file| progress.for_script(db, file),
            );
        }
    }

    fn write_diagnostics(
        &self,
        db: &ProjectDatabase,
        diagnostics: &[Diagnostic],
        fixed: usize,
    ) -> anyhow::Result<()> {
        let terminal_settings = db.project().settings(db).terminal();
        let is_human_readable = terminal_settings.output_format.is_human_readable();

        if !diagnostics.is_empty() || !is_human_readable {
            let stdout = self.printer.stream_for_details().lock();

            // Only render diagnostics if they're going to be displayed, since doing
            // so is expensive.
            if stdout.is_enabled() {
                let mut stdout = BufWriter::new(stdout);
                let display_config = DisplayDiagnosticConfig::new("ty")
                    .color(colored::control::SHOULD_COLORIZE.should_colorize())
                    .with_cancellation_token(Some(self.cancellation_token.clone()))
                    .context(0);

                write!(
                    stdout,
                    "{}",
                    terminal_settings
                        .output_format
                        .display(db, &display_config, diagnostics)
                )?;
                stdout.flush()?;
            }
        }

        if !is_human_readable || self.cancellation_token.is_cancelled() {
            return Ok(());
        }

        let diagnostics_count = diagnostics.len();
        let show_fixes = matches!(self.mode, MainLoopMode::Fix(FixMode::ApplyFixes));

        if diagnostics.is_empty() && (!show_fixes || fixed == 0) {
            writeln!(
                self.printer.stream_for_success_summary(),
                "{}",
                "All checks passed!".green().bold()
            )?;
        } else if show_fixes {
            let total = fixed + diagnostics_count;
            writeln!(
                self.printer.stream_for_failure_summary(),
                "Found {total} diagnostic{} \
                 ({fixed} fixed, {diagnostics_count} remaining).",
                if total == 1 { "" } else { "s" }
            )?;
        } else {
            writeln!(
                self.printer.stream_for_failure_summary(),
                "Found {} diagnostic{}",
                diagnostics_count,
                if diagnostics_count > 1 { "s" } else { "" }
            )?;
        }

        if matches!(self.mode, MainLoopMode::Fix(FixMode::AddIgnore)) {
            writeln!(
                self.printer.stream_for_failure_summary(),
                "Added {fixed} ignore comment{}",
                if fixed > 1 { "s" } else { "" }
            )?;
        }

        Ok(())
    }
}

/// Take ownership of `db` and `progress` so both are dropped before the worker
/// sends `CheckCompleted`. Otherwise, the worker could block on a full channel
/// while the main loop waits for the worker to drop `db` before applying file changes.
#[expect(clippy::needless_pass_by_value)]
fn check_project(
    db: ProjectDatabase,
    progress: CheckProgress,
    errors: Vec<Diagnostic>,
) -> Result<Vec<Diagnostic>, salsa::Cancelled> {
    // Clear the progress bar after unwinding, even if the check was cancelled.
    let bar = &progress.bar;
    salsa::Cancelled::catch(|| {
        let mut reporter = CheckReporter {
            bar,
            collector: CollectReporter::default(),
        };

        reporter.report_diagnostics(&db, errors);
        db.check_with_reporter(&mut reporter);

        reporter.collector.into_sorted(&db)
    })
}

#[derive(Copy, Clone, Debug)]
enum MainLoopMode {
    Check,
    Fix(FixMode),
    UpdateBaseline,
}

struct Recheck {
    errors: Vec<Diagnostic>,
    start: ruff_db::Instant,
    /// Move the existing progress bar and its delay into the background check.
    progress: Option<CheckProgress>,
}

#[derive(Copy, Clone, Debug)]
enum FixMode {
    AddIgnore,
    ApplyFixes,
}

fn retain_visible_diagnostics(diagnostics: &mut Vec<Diagnostic>) {
    diagnostics.retain(|diagnostic| {
        !(diagnostic.severity() == Severity::Hint && diagnostic.id().is_lint())
    });
}

fn exit_status_from_diagnostics(
    diagnostics: &[Diagnostic],
    terminal_settings: &TerminalSettings,
) -> ExitStatus {
    if diagnostics.is_empty() {
        return ExitStatus::Success;
    }

    let mut max_severity = Severity::Info;
    let mut io_error = false;

    for diagnostic in diagnostics {
        max_severity = max_severity.max(diagnostic.severity());
        io_error = io_error || matches!(diagnostic.id(), DiagnosticId::Io);
    }

    if !max_severity.is_fatal() && io_error {
        return ExitStatus::Error;
    }

    match max_severity {
        Severity::Hint | Severity::Info => ExitStatus::Success,
        Severity::Warning => {
            if terminal_settings.error_on_warning {
                ExitStatus::Failure
            } else {
                ExitStatus::Success
            }
        }
        Severity::Error => ExitStatus::Failure,
        Severity::Fatal => ExitStatus::InternalError,
    }
}

struct CheckProgress {
    /// Show a spinner during indexing and a file count once the number of files to check is known.
    bar: indicatif::ProgressBar,
    multi_progress: indicatif::MultiProgress,
    delay: Option<(crossbeam_channel::Sender<()>, std::thread::JoinHandle<()>)>,
}

impl CheckProgress {
    fn new(multi_progress: indicatif::MultiProgress) -> Self {
        Self {
            bar: multi_progress.add(indicatif::ProgressBar::new_spinner().with_message("Checking")),
            multi_progress,
            delay: None,
        }
    }

    fn for_fixes(multi_progress: indicatif::MultiProgress, mode: FixMode) -> Self {
        let bar = indicatif::ProgressBar::hidden()
            .with_style(indicatif::ProgressStyle::default_spinner())
            .with_message(match mode {
                FixMode::AddIgnore => "Adding ignores",
                FixMode::ApplyFixes => "Fixing",
            });

        // Keep updating the hidden bar so that it shows the current phase and count
        // if fixing and rechecking together take longer than a second.
        let delay = (!multi_progress.is_hidden()).then(|| {
            let (stop, receiver) = crossbeam_channel::bounded(0);
            let bars = multi_progress.clone();
            let bar = bar.clone();

            let timer = std::thread::spawn(move || {
                if matches!(
                    receiver.recv_timeout(Duration::from_secs(1)),
                    Err(crossbeam_channel::RecvTimeoutError::Timeout)
                ) {
                    bars.add(bar).enable_steady_tick(Duration::from_millis(100));
                }
            });

            (stop, timer)
        });

        Self {
            bar,
            multi_progress,
            delay,
        }
    }

    fn start_indexing(&self) {
        if self.bar.is_hidden() {
            return;
        }

        self.bar.set_message("Indexing files");
        self.bar.enable_steady_tick(Duration::from_millis(100));
    }
}

fn show_file_count(bar: &indicatif::ProgressBar, files: usize) {
    bar.set_position(0);
    bar.set_length(files as u64);
    bar.set_style(
        indicatif::ProgressStyle::with_template(
            "{msg:8.dim} {wide_bar:.green/black.dim} {pos}/{len} files",
        )
        .unwrap()
        .progress_chars("--"),
    );
    bar.force_draw();
}

impl FixProgress for CheckProgress {
    fn start_fixing(&self, files: usize) {
        show_file_count(&self.bar, files);
    }

    fn file_finished(&self) {
        self.bar.inc(1);
    }

    fn start_writing(&self) {
        self.bar
            .set_style(indicatif::ProgressStyle::default_spinner());
        self.bar.set_message("Writing changes");
    }
}

impl Drop for CheckProgress {
    fn drop(&mut self) {
        if let Some((stop, timer)) = self.delay.take() {
            // Wake the timer and make sure it can't attach the bar after we clear it.
            drop(stop);
            let _ = timer.join();
        }

        self.bar.finish_and_clear();
        self.multi_progress.remove(&self.bar);
    }
}

/// A progress reporter for `ty check`.
struct CheckReporter<'a> {
    bar: &'a indicatif::ProgressBar,
    collector: CollectReporter,
}

impl ProgressReporter for CheckReporter<'_> {
    fn set_files(&mut self, files: usize) {
        self.collector.set_files(files);
        show_file_count(self.bar, files);
    }

    fn report_checked_file(&self, db: &ProjectDatabase, file: File, diagnostics: &[Diagnostic]) {
        self.collector.report_checked_file(db, file, diagnostics);
        self.bar.inc(1);
    }

    fn report_diagnostics(&mut self, db: &ProjectDatabase, diagnostics: Vec<Diagnostic>) {
        self.collector.report_diagnostics(db, diagnostics);
    }
}

/// Shows the script count and individual uv status lines for one synchronization batch.
struct SyncProgress {
    bars: indicatif::MultiProgress,

    /// Hidden until the first script synchronization is requested.
    script_bar: indicatif::ProgressBar,
}

impl SyncProgress {
    fn new(bars: indicatif::MultiProgress) -> Self {
        let script_bar = indicatif::ProgressBar::hidden();
        script_bar.set_length(0);
        script_bar.set_message("Syncing");
        script_bar.set_style(
            indicatif::ProgressStyle::with_template(
                "{msg:8.dim} {wide_bar:.green/black.dim} {pos}/{len} scripts",
            )
            .unwrap()
            .progress_chars("--"),
        );
        let script_bar = bars.add(script_bar);
        Self { bars, script_bar }
    }

    fn for_project(&self, db: &dyn Db, project: Project) -> Option<Box<dyn UvSyncProgress>> {
        Some(self.start("Refreshing", format_args!("{} metadata", project.name(db)))?)
    }

    fn for_script(&self, db: &dyn Db, file: File) -> Option<Box<dyn UvSyncProgress>> {
        let path = file.path(db).as_system_path()?;
        let path = path.strip_prefix(db.project().root(db)).unwrap_or(path);
        let mut progress = self.start("Syncing", path)?;
        self.script_bar.inc_length(1);
        self.script_bar.force_draw();
        progress.completion_bar = Some(self.script_bar.clone());
        Some(progress)
    }

    fn start(&self, action: &str, target: impl Display) -> Option<Box<UvSyncProgressBar>> {
        if self.bars.is_hidden() {
            return None;
        }

        let bar = indicatif::ProgressBar::hidden();
        bar.set_style(indicatif::ProgressStyle::with_template("{wide_msg}").unwrap());
        bar.set_message(format!("   {} {target}", action.bold().cyan()));
        Some(Box::new(UvSyncProgressBar {
            bars: self.bars.clone(),
            bar,
            completion_bar: None,
        }))
    }
}

impl Drop for SyncProgress {
    fn drop(&mut self) {
        self.script_bar.finish_and_clear();
        self.bars.remove(&self.script_bar);
    }
}

struct UvSyncProgressBar {
    bars: indicatif::MultiProgress,
    bar: indicatif::ProgressBar,
    /// The shared script synchronization bar, advanced when this request completes.
    ///
    /// This reporter handles both script synchronization (`Some`) and project metadata
    /// refreshes (`None`), which do not contribute to the script count.
    completion_bar: Option<indicatif::ProgressBar>,
}

impl UvSyncProgress for UvSyncProgressBar {
    fn started(&mut self) {
        self.bar.reset();
        self.bars.insert(0, self.bar.clone());
        // There are no periodic ticks to redraw this status line if drawing is rate-limited.
        self.bar.force_draw();
    }

    fn finished(&mut self) {
        self.bar.finish_and_clear();
        self.bars.remove(&self.bar);
    }

    fn completed(self: Box<Self>) {
        if let Some(bar) = &self.completion_bar {
            bar.inc(1);
            bar.force_draw();
        }
    }
}

impl Drop for UvSyncProgressBar {
    fn drop(&mut self) {
        self.finished();
    }
}

#[derive(Debug)]
struct MainLoopCancellationToken {
    sender: crossbeam_channel::Sender<MainLoopMessage>,
    source: CancellationTokenSource,
}

impl MainLoopCancellationToken {
    fn stop(self) {
        self.source.cancel();
        self.sender.send(MainLoopMessage::Exit).unwrap();
    }
}

/// Message sent from the orchestrator to the main loop.
#[derive(Debug)]
enum MainLoopMessage {
    ProjectIndexed,
    CheckWorkspace,
    CheckCompleted {
        /// The diagnostics that were found during the check.
        result: Vec<Diagnostic>,
        revision: u64,
    },
    PollUvEnvironments,
    ApplyChanges(Vec<watch::ChangeEvent>),
    Exit,
}

fn request_check(sender: &crossbeam_channel::Sender<()>) {
    // A full channel means that a check has already been requested. Keeping one pending request
    // coalesces bursts of file changes while the main loop drains higher-priority work.
    let _ = sender.try_send(());
}

fn current_directory() -> Result<SystemPathBuf> {
    let cwd = std::env::current_dir().context("Failed to get the current working directory")?;
    SystemPathBuf::from_path_buf(cwd).map_err(|path| {
        anyhow!(
            "The current working directory `{}` contains non-Unicode characters. \
             ty only supports Unicode paths.",
            path.display()
        )
    })
}

/// Initializes the global Rayon thread pool. A positive `TY_MAX_PARALLELISM` takes
/// precedence over `RAYON_NUM_THREADS` for both file discovery and type checking.
fn setup_rayon() {
    if let Ok(value) = std::env::var(EnvVars::TY_MAX_PARALLELISM)
        && let Ok(limit) = value.parse()
    {
        ruff_db::set_max_parallelism(limit).expect("parallelism already initialized");
    }

    ThreadPoolBuilder::default()
        .num_threads(max_parallelism().get())
        .stack_size(STACK_SIZE)
        .build_global()
        .unwrap();
}
