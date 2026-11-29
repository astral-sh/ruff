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
use ruff_db::cancellation::{Canceled, CancellationToken, CancellationTokenSource};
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
    ChangeResult, CollectReporter, Db, Project, ScriptEnvironmentAvailability, UseUv,
    UvSyncProgress, UvWorkspace, watch,
};
use ty_project::{ProjectDatabase, ProjectMetadata, ProjectReloadResult};
use ty_python_semantic::{fix_all_diagnostics, suppress_all_diagnostics};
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
    // unnecessary Salsa dependencies. Watch mode updates inputs incrementally, fix modes apply
    // source-text overrides, and memory reports measure the database without this optimization, so
    // they must keep the inputs mutable.
    if !watch && matches!(mode, MainLoopMode::Check) && memory_report.is_none() {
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

    let exit_status = main_loop.run(&mut db, watch)?;
    tracing::debug!("Exiting main loop");

    let mut stdout = printer.stream_for_requested_summary().lock();
    match memory_report.as_deref() {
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

    db.forget_storage_on_exit();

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
    fn warn_if_internal_error(self) {
        if matches!(self, ExitStatus::InternalError) {
            tracing::warn!(
                "A fatal error occurred while checking some files. \
                Not all project files were analyzed. \
                See the diagnostics list above for details."
            );
        }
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

    fn run(mut self, db: &mut ProjectDatabase, watch: bool) -> Result<ExitStatus> {
        tracing::debug!("Starting main loop");

        let mut revision = 0u64;
        let uv_sync_wakeups = db.uv_environments().sync_wakeups();
        let (check_sender, check_receiver) = crossbeam_channel::bounded(1);

        // Fixes and baseline updates need the full diagnostics even when their output is quiet.
        // Keep watch and memory reports on the ordinary reporting path.
        let summary_only = matches!(self.mode, MainLoopMode::Check)
            && !watch
            && !self.printer.stream_for_details().is_enabled()
            && std::env::var_os(EnvVars::TY_MEMORY_REPORT).is_none();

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
                    let progress = self.progress.clone();

                    // Spawn a new task that checks the project. This needs to be done in a separate thread
                    // to prevent blocking the main loop here.
                    rayon::spawn(move || {
                        match salsa::Cancelled::catch(|| {
                            if summary_only {
                                let mut reporter = SummaryReporter::default();
                                db.check_with_reporter(&mut reporter);
                                CheckResult::Summary(reporter.finish())
                            } else {
                                let mut reporter = IndicatifReporter::new(progress);
                                db.check_with_reporter(&mut reporter);
                                CheckResult::Diagnostics(reporter.into_sorted_diagnostics(&db))
                            }
                        }) {
                            Ok(result) => {
                                // Send the result back to the main loop for printing.
                                sender
                                    .send(MainLoopMessage::CheckCompleted { result, revision })
                                    .unwrap();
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

                    let mut result = match result {
                        CheckResult::Diagnostics(diagnostics) => diagnostics,
                        CheckResult::Summary(summary) => {
                            // Only one-shot checks can finish with a summary. No other mode can
                            // consume the diagnostics after this point.
                            let terminal = db.project().settings(db).terminal();
                            if summary.count > 0 {
                                self.write_failure_summary(terminal, summary.count, None)?;
                            }
                            if self.cancellation_token.is_cancelled() {
                                return Ok(ExitStatus::Interrupted);
                            }
                            let status = summary.exit_status(terminal);
                            status.warn_if_internal_error();
                            return Ok(status);
                        }
                    };
                    if !matches!(self.mode, MainLoopMode::UpdateBaseline) {
                        retain_visible_diagnostics(&mut result);
                    }

                    let result = match self.mode {
                        MainLoopMode::Check => {
                            // TODO: We should have an official flag to silence workspace diagnostics.
                            if std::env::var("TY_MEMORY_REPORT").as_deref() == Ok("json") {
                                return Ok(ExitStatus::Success);
                            }

                            self.write_diagnostics(db, &result, None)?;

                            if self.cancellation_token.is_cancelled() {
                                Err(Canceled)
                            } else {
                                Ok(result)
                            }
                        }
                        MainLoopMode::Fix(mode) => {
                            let result = match mode {
                                FixMode::AddIgnore => {
                                    suppress_all_diagnostics(db, result, &self.cancellation_token)
                                }
                                FixMode::ApplyFixes => fix_all_diagnostics(
                                    db,
                                    result,
                                    Applicability::Safe,
                                    &self.cancellation_token,
                                ),
                            };

                            if let Ok(mut result) = result {
                                retain_visible_diagnostics(&mut result.diagnostics);
                                let fixed_diagnostics = match mode {
                                    FixMode::AddIgnore => None,
                                    FixMode::ApplyFixes => Some(result.count),
                                };
                                self.write_diagnostics(db, &result.diagnostics, fixed_diagnostics)?;

                                let terminal_settings = db.project().settings(db).terminal();
                                let is_human_readable =
                                    terminal_settings.output_format.is_human_readable();

                                if is_human_readable {
                                    match mode {
                                        FixMode::AddIgnore => {
                                            writeln!(
                                                self.printer.stream_for_failure_summary(),
                                                "Added {} ignore comment{}",
                                                result.count,
                                                if result.count > 1 { "s" } else { "" }
                                            )?;
                                        }
                                        FixMode::ApplyFixes => {}
                                    }
                                }

                                Ok(result.diagnostics)
                            } else {
                                Err(Canceled)
                            }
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
                                self.write_diagnostics(db, &result.diagnostics, None)?;
                            }

                            if settings.terminal().output_format.is_human_readable() {
                                let count = result.count;
                                writeln!(
                                    self.printer.stream_for_requested_summary(),
                                    "Updated baseline `{baseline_path}` with {count} diagnostic{}.",
                                    if count == 1 { "" } else { "s" }
                                )?;
                            }
                            Ok(result.diagnostics)
                        }
                    };

                    let exit_status = match result.as_deref() {
                        Ok([]) => ExitStatus::Success,
                        Ok(diagnostics) => {
                            let terminal_settings = db.project().settings(db).terminal();
                            DiagnosticSummary::from_diagnostics(diagnostics)
                                .exit_status(terminal_settings)
                        }
                        Err(Canceled) => ExitStatus::Interrupted,
                    };

                    exit_status.warn_if_internal_error();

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
            let reporter = IndicatifReporter::new(progress);
            reporter.start_indexing();
            let indexed = salsa::Cancelled::catch(|| db.project().files(&db));
            // Indicatif skips terminal cleanup while unwinding.
            drop(reporter);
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
        fixed_diagnostics: Option<usize>,
    ) -> anyhow::Result<()> {
        let terminal_settings = db.project().settings(db).terminal();
        let is_human_readable = terminal_settings.output_format.is_human_readable();

        match diagnostics {
            [] if is_human_readable && fixed_diagnostics.is_none_or(|fixed| fixed == 0) => {
                writeln!(
                    self.printer.stream_for_success_summary(),
                    "{}",
                    "All checks passed!".green().bold()
                )?;
            }
            diagnostics => {
                let diagnostics_count = diagnostics.len();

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

                self.write_failure_summary(
                    terminal_settings,
                    diagnostics_count,
                    fixed_diagnostics,
                )?;
            }
        }

        Ok(())
    }

    fn write_failure_summary(
        &self,
        terminal: &TerminalSettings,
        count: usize,
        fixed: Option<usize>,
    ) -> anyhow::Result<()> {
        if self.cancellation_token.is_cancelled() || !terminal.output_format.is_human_readable() {
            return Ok(());
        }

        if let Some(fixed) = fixed {
            let total = fixed + count;
            writeln!(
                self.printer.stream_for_failure_summary(),
                "Found {total} diagnostic{} ({fixed} fixed, {count} remaining).",
                if total == 1 { "" } else { "s" }
            )?;
        } else {
            writeln!(
                self.printer.stream_for_failure_summary(),
                "Found {count} diagnostic{}",
                if count > 1 { "s" } else { "" }
            )?;
        }
        Ok(())
    }
}

#[derive(Copy, Clone, Debug)]
enum MainLoopMode {
    Check,
    Fix(FixMode),
    UpdateBaseline,
}

#[derive(Copy, Clone, Debug)]
enum FixMode {
    AddIgnore,
    ApplyFixes,
}

fn is_visible(diagnostic: &Diagnostic) -> bool {
    !(diagnostic.severity() == Severity::Hint && diagnostic.id().is_lint())
}

fn retain_visible_diagnostics(diagnostics: &mut Vec<Diagnostic>) {
    diagnostics.retain(is_visible);
}

#[derive(Debug)]
enum CheckResult {
    Diagnostics(Vec<Diagnostic>),
    Summary(DiagnosticSummary),
}

/// Everything needed to print a quiet summary and choose the exit status.
#[derive(Debug, Default, Clone, Copy)]
struct DiagnosticSummary {
    count: usize,
    max_severity: Option<Severity>,
    io_error: bool,
}

impl DiagnosticSummary {
    fn from_diagnostics<'a>(diagnostics: impl IntoIterator<Item = &'a Diagnostic>) -> Self {
        let mut summary = Self::default();
        for diagnostic in diagnostics {
            summary.count += 1;
            summary.max_severity = summary.max_severity.max(Some(diagnostic.severity()));
            summary.io_error |= matches!(diagnostic.id(), DiagnosticId::Io);
        }
        summary
    }

    fn merge(&mut self, other: Self) {
        self.count += other.count;
        self.max_severity = self.max_severity.max(other.max_severity);
        self.io_error |= other.io_error;
    }

    fn exit_status(&self, terminal_settings: &TerminalSettings) -> ExitStatus {
        match self.max_severity {
            Some(Severity::Fatal) => ExitStatus::InternalError,
            _ if self.io_error => ExitStatus::Error,
            Some(Severity::Error) => ExitStatus::Failure,
            Some(Severity::Warning) if terminal_settings.error_on_warning => ExitStatus::Failure,
            Some(Severity::Hint | Severity::Info | Severity::Warning) | None => ExitStatus::Success,
        }
    }
}

/// A quiet check only needs a count, the maximum severity, and whether there was an I/O error.
/// After baseline matching, summarize each file without cloning its diagnostics for a project-wide sort.
#[derive(Default)]
struct SummaryReporter(Mutex<DiagnosticSummary>);

impl SummaryReporter {
    fn finish(self) -> DiagnosticSummary {
        self.0.into_inner().unwrap()
    }

    fn report(&self, diagnostics: &[Diagnostic]) {
        if diagnostics.is_empty() {
            return;
        }

        let summary = DiagnosticSummary::from_diagnostics(
            diagnostics
                .iter()
                .filter(|diagnostic| is_visible(diagnostic)),
        );
        self.0.lock().unwrap().merge(summary);
    }
}

impl ty_project::ProgressReporter for SummaryReporter {
    fn set_files(&mut self, _files: usize) {}

    fn report_checked_file(&self, _db: &ProjectDatabase, _file: File, diagnostics: &[Diagnostic]) {
        self.report(diagnostics);
    }

    fn report_diagnostics(&mut self, _db: &ProjectDatabase, diagnostics: Vec<Diagnostic>) {
        self.report(&diagnostics);
    }
}

/// A progress reporter for `ty check`.
struct IndicatifReporter {
    collector: CollectReporter,

    /// Show a spinner during indexing and a file count once the number of files to check is known.
    bar: indicatif::ProgressBar,
    multi_progress: indicatif::MultiProgress,
}

impl IndicatifReporter {
    fn new(multi_progress: indicatif::MultiProgress) -> Self {
        Self {
            bar: multi_progress.add(indicatif::ProgressBar::hidden()),
            multi_progress,
            collector: CollectReporter::default(),
        }
    }

    fn start_indexing(&self) {
        if self.bar.is_hidden() {
            return;
        }

        self.bar
            .set_style(indicatif::ProgressStyle::default_spinner());
        self.bar.set_message("Indexing files");
        self.bar.enable_steady_tick(Duration::from_millis(100));
    }

    fn into_sorted_diagnostics(mut self, db: &dyn Db) -> Vec<Diagnostic> {
        std::mem::take(&mut self.collector).into_sorted(db)
    }
}

impl ty_project::ProgressReporter for IndicatifReporter {
    fn set_files(&mut self, files: usize) {
        self.collector.set_files(files);

        self.bar.set_length(files as u64);
        self.bar.set_message("Checking");
        self.bar.set_style(
            indicatif::ProgressStyle::with_template(
                "{msg:8.dim} {wide_bar:.green/dim} {pos}/{len} files",
            )
            .unwrap()
            .progress_chars("--"),
        );
        self.bar.force_draw();
    }

    fn report_checked_file(&self, db: &ProjectDatabase, file: File, diagnostics: &[Diagnostic]) {
        self.collector.report_checked_file(db, file, diagnostics);
        self.bar.inc(1);
    }

    fn report_diagnostics(&mut self, db: &ProjectDatabase, diagnostics: Vec<Diagnostic>) {
        self.collector.report_diagnostics(db, diagnostics);
    }
}

impl Drop for IndicatifReporter {
    fn drop(&mut self) {
        self.bar.finish_and_clear();
        self.multi_progress.remove(&self.bar);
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
                "{msg:8.dim} {wide_bar:.green/dim} {pos}/{len} scripts",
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
        result: CheckResult,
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quiet_summary_preserves_fatal_errors_over_io_errors() {
        let reporter = SummaryReporter::default();
        reporter.report(&[Diagnostic::new(
            DiagnosticId::Panic,
            Severity::Fatal,
            "panic",
        )]);
        reporter.report(&[Diagnostic::new(
            DiagnosticId::Io,
            Severity::Error,
            "unreadable",
        )]);

        let summary = reporter.finish();
        assert_eq!(summary.count, 2);
        assert!(matches!(
            summary.exit_status(&TerminalSettings::default()),
            ExitStatus::InternalError
        ));
    }
}
