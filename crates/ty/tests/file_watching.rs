use std::collections::HashSet;
use std::io::Write;
use std::time::{Duration, Instant};

use anyhow::{Context, anyhow};
use insta::assert_snapshot;
#[cfg(feature = "test-uv")]
use insta::internals::SettingsBindDropGuard;
use ruff_db::Db as _;
use ruff_db::diagnostic::{Diagnostic, DisplayDiagnosticConfig};
use ruff_db::files::{File, FileError, system_path_to_file};
use ruff_db::source::source_text;
use ruff_db::system::{
    OsSystem, System, SystemPath, SystemPathBuf, TestSystem, UserConfigDirectoryOverrideGuard,
    file_time_now,
};
use ruff_python_ast::PythonVersion;
use ruff_python_trivia::textwrap::dedent;
use ruff_ranged_value::{RangedValue, ValueSource};
use ty_combine::Combine;
use ty_module_resolver::{Module, ModuleName};
use ty_project::metadata::options::{EnvironmentOptions, Options, OutputFormat, SrcOptions};
use ty_project::metadata::pyproject::{PyProject, Tool};
use ty_project::metadata::python_version::SupportedPythonVersion;
use ty_project::metadata::value::{RelativeGlobPattern, RelativePathBuf};
#[cfg(unix)]
use ty_project::watch::watch_paths;
use ty_project::watch::{ChangeEvent, ProjectWatcher, directory_watcher};
use ty_project::{ChangeResult, Db, ProjectDatabase, ProjectMetadata, UseUv, UvWorkspace};
use ty_python_core::platform::PythonPlatform;
use ty_static::EnvVars;

struct TestCase {
    db: ProjectDatabase,
    watcher: Option<ProjectWatcher>,
    changes_receiver: crossbeam::channel::Receiver<Vec<ChangeEvent>>,
    _user_config_directory_override: UserConfigDirectoryOverrideGuard,
    #[cfg(feature = "test-uv")]
    snapshot_settings: Option<SettingsBindDropGuard>,
    /// The temporary directory that contains the test files.
    /// We need to hold on to it in the test case or the temp files get deleted.
    _temp_dir: tempfile::TempDir,
    root_dir: SystemPathBuf,
}

fn resolve_module_confident<'db>(
    db: &'db ProjectDatabase,
    module_name: &ModuleName,
) -> Option<Module<'db>> {
    ty_module_resolver::resolve_module_confident(
        db,
        db.project().program(db).resolver_environment(db),
        module_name,
    )
}

impl TestCase {
    fn project_path(&self, relative: impl AsRef<SystemPath>) -> SystemPathBuf {
        SystemPath::absolute(relative, self.db.project().root(&self.db))
    }

    fn root_path(&self) -> &SystemPath {
        &self.root_dir
    }

    fn write_virtual_environment(
        &self,
        path: impl AsRef<SystemPath>,
        python_version: PythonVersion,
    ) -> anyhow::Result<()> {
        write_virtual_environment(self.root_path(), path, python_version)
    }

    fn db(&self) -> &ProjectDatabase {
        &self.db
    }

    /// Starts file-watching and waits until the watcher is ready to deliver events.
    /// Panics if the test is already watching.
    fn start_watching(&mut self) -> anyhow::Result<()> {
        assert!(self.watcher.is_none(), "File watcher is already running");

        let (sender, receiver) = crossbeam::channel::unbounded();
        let watcher = directory_watcher(move |events| sender.send(events).unwrap())
            .with_context(|| "Failed to create directory watcher")?;
        let watcher = ProjectWatcher::new(watcher, &mut self.db);
        assert!(!watcher.has_errored_paths());
        self.watcher = Some(watcher);
        self.changes_receiver = receiver;

        // Write a sentinel file to confirm the watcher is live and delivering events.
        // This
        // 1. ensures the watcher is working well, and not e.g. backed up with events unrelated to the current test
        // 2. flushes events that are unrelated to the current test
        let sentinel_path = self.db.system().current_directory().join(".watcher_ready");
        std::fs::write(sentinel_path.as_std_path(), "ready")?;

        self.try_take_watch_changes(event_for_file(".watcher_ready"), Duration::from_secs(30))
            .expect(
                "Watcher failed to deliver sentinel event within 30s \
                 — file watching may not be operational",
            );

        // Clean up the sentinel file and drain its deletion event.
        let _ = std::fs::remove_file(sentinel_path.as_std_path());
        let _ = self
            .try_take_watch_changes(event_for_file(".watcher_ready"), Duration::from_millis(500));

        Ok(())
    }

    /// Stops file-watching and returns the collected change events.
    ///
    /// The caller must pass a `MatchEvent` filter that is applied to
    /// the change events returned. To get all change events, use `|_:
    /// &ChangeEvent| true`. If possible, callers should pass a filter for a
    /// specific file name, e.g., `event_for_file("foo.py")`. When done this
    /// way, the watcher will specifically try to wait for a change event
    /// matching the filter. This can help avoid flakes.
    #[track_caller]
    fn stop_watch<M>(&mut self, matcher: M) -> Vec<ChangeEvent>
    where
        M: MatchEvent,
    {
        // track_caller is unstable for lambdas -> That's why this is a fn
        #[track_caller]
        fn panic_with_formatted_events(events: Vec<ChangeEvent>) -> Vec<ChangeEvent> {
            panic!(
                "Didn't observe the expected event. The following events occurred:\n{}",
                events
                    .into_iter()
                    .map(|event| format!("  - {event:?}"))
                    .collect::<Vec<_>>()
                    .join("\n")
            )
        }

        self.try_stop_watch(matcher, Duration::from_secs(10))
            .unwrap_or_else(panic_with_formatted_events)
    }

    fn try_stop_watch<M>(
        &mut self,
        mut matcher: M,
        timeout: Duration,
    ) -> Result<Vec<ChangeEvent>, Vec<ChangeEvent>>
    where
        M: MatchEvent,
    {
        tracing::debug!("Try stopping watch with timeout {:?}", timeout);

        let watcher = self
            .watcher
            .take()
            .expect("Cannot call `stop_watch` without a running watcher");

        let start = Instant::now();
        let mut all_events = Vec::new();

        loop {
            let events = self
                .changes_receiver
                .recv_timeout(Duration::from_millis(100))
                .unwrap_or_default();

            if events
                .iter()
                .any(|event| matcher.match_event(event) || event.is_rescan())
            {
                all_events.extend(events);
                break;
            }

            all_events.extend(events);

            if start.elapsed() > timeout {
                return Err(all_events);
            }
        }

        watcher.flush();
        tracing::debug!("Flushed file watcher");
        watcher.stop();
        tracing::debug!("Stopping file watcher");

        // Consume remaining events
        for event in &self.changes_receiver {
            all_events.extend(event);
        }

        Ok(all_events)
    }

    fn take_watch_changes<M: MatchEvent>(&self, matcher: M) -> Vec<ChangeEvent> {
        self.try_take_watch_changes(matcher, Duration::from_secs(10))
            .expect("Expected watch changes but observed none")
    }

    fn try_take_watch_changes<M: MatchEvent>(
        &self,
        mut matcher: M,
        timeout: Duration,
    ) -> Result<Vec<ChangeEvent>, Vec<ChangeEvent>> {
        let watcher = self
            .watcher
            .as_ref()
            .expect("Cannot call `try_take_watch_changes` without a running watcher");

        let start = Instant::now();
        let mut all_events = Vec::new();

        loop {
            let events = self
                .changes_receiver
                .recv_timeout(Duration::from_millis(100))
                .unwrap_or_default();

            if events
                .iter()
                .any(|event| matcher.match_event(event) || event.is_rescan())
            {
                all_events.extend(events);
                break;
            }

            all_events.extend(events);

            if start.elapsed() > timeout {
                return Err(all_events);
            }
        }

        while let Ok(event) = self
            .changes_receiver
            .recv_timeout(Duration::from_millis(10))
        {
            all_events.extend(event);
            watcher.flush();
        }

        Ok(all_events)
    }

    fn apply_changes(&mut self, changes: &[ChangeEvent]) -> ChangeResult {
        let result = self.db.apply_changes(changes);

        if !changes.is_empty()
            && let Some(watcher) = &mut self.watcher
        {
            watcher.update(&mut self.db);
            assert!(!watcher.has_errored_paths());
        }

        result
    }

    fn update_options(&mut self, options: Options) -> anyhow::Result<()> {
        std::fs::write(
            self.project_path("pyproject.toml").as_std_path(),
            toml::to_string(&PyProject {
                project: None,
                tool: Some(Tool { ty: Some(options) }),
            })
            .context("Failed to serialize options")?,
        )
        .context("Failed to write configuration")?;

        let changes = self.take_watch_changes(event_for_file("pyproject.toml"));
        self.apply_changes(&changes);

        Ok(())
    }

    #[track_caller]
    fn assert_indexed_project_files(&self, expected: impl IntoIterator<Item = File>) {
        let mut expected: HashSet<_> = expected.into_iter().collect();

        let actual = self.db().project().files(self.db());
        for file in &actual {
            assert!(
                expected.remove(&file),
                "Indexed project files contains '{}' which was not expected.",
                file.path(self.db())
            );
        }

        if !expected.is_empty() {
            let paths: Vec<_> = expected
                .iter()
                .map(|file| file.path(self.db()).as_str())
                .collect();
            panic!(
                "Indexed project files are missing the following files: {:?}",
                paths.join(", ")
            );
        }
    }

    fn system_file(&self, path: impl AsRef<SystemPath>) -> Result<File, FileError> {
        system_path_to_file(self.db(), path.as_ref())
    }

    fn module<'c>(&'c self, name: &str) -> Module<'c> {
        resolve_module_confident(self.db(), &ModuleName::new(name).unwrap())
            .expect("module to be present")
    }

    fn sorted_submodule_names(&self, parent_module_name: &str) -> Vec<String> {
        let mut names = self
            .module(parent_module_name)
            .all_submodules(self.db())
            .iter()
            .map(|submodule| submodule.name(self.db()).to_string())
            .collect::<Vec<String>>();
        names.sort();
        names
    }

    fn render_diagnostics(&self, diagnostics: &[Diagnostic]) -> String {
        OutputFormat::Concise
            .display(self.db(), &DisplayDiagnosticConfig::new("ty"), diagnostics)
            .to_string()
    }
}

trait MatchEvent {
    fn match_event(&mut self, event: &ChangeEvent) -> bool;
}

fn event_for_file(name: &str) -> impl MatchEvent + '_ {
    |event: &ChangeEvent| event.file_name() == Some(name)
}

impl<F> MatchEvent for F
where
    F: FnMut(&ChangeEvent) -> bool,
{
    fn match_event(&mut self, event: &ChangeEvent) -> bool {
        (*self)(event)
    }
}

trait Setup {
    fn setup(self, context: &mut SetupContext) -> anyhow::Result<()>;
}

struct SetupContext<'a> {
    system: &'a TestSystem,
    root_path: &'a SystemPath,
    options: Option<Options>,
    config_file_override: Option<SystemPathBuf>,
    override_options: Option<Options>,
    fallback_options: Option<Options>,
    included_paths: Option<Vec<SystemPathBuf>>,
    allow_invalid_settings: bool,
    watch: bool,
}

impl<'a> SetupContext<'a> {
    fn system(&self) -> &'a TestSystem {
        self.system
    }

    fn os_system(&self) -> &'a OsSystem {
        self.system()
            .system()
            .as_any()
            .downcast_ref::<OsSystem>()
            .expect("Expected an OS system for file-watching tests")
    }

    fn join_project_path(&self, relative: impl AsRef<SystemPath>) -> SystemPathBuf {
        self.project_path().join(relative)
    }

    fn project_path(&self) -> &SystemPath {
        self.system.current_directory()
    }

    fn root_path(&self) -> &'a SystemPath {
        self.root_path
    }

    fn join_root_path(&self, relative: impl AsRef<SystemPath>) -> SystemPathBuf {
        self.root_path().join(relative)
    }

    fn write_project_file(
        &self,
        relative_path: impl AsRef<SystemPath>,
        content: &str,
    ) -> anyhow::Result<()> {
        let relative_path = relative_path.as_ref();
        let absolute_path = self.join_project_path(relative_path);
        write_file(absolute_path, &dedent(content))
    }

    fn write_file(
        &self,
        relative_path: impl AsRef<SystemPath>,
        content: &str,
    ) -> anyhow::Result<()> {
        let relative_path = relative_path.as_ref();
        let absolute_path = self.join_root_path(relative_path);
        write_file(absolute_path, content)
    }

    fn write_virtual_environment(
        &self,
        path: impl AsRef<SystemPath>,
        python_version: PythonVersion,
    ) -> anyhow::Result<()> {
        write_virtual_environment(self.root_path(), path, python_version)
    }

    fn set_options(&mut self, options: Options) {
        self.options = Some(options);
    }

    fn allow_invalid_settings(&mut self) {
        self.allow_invalid_settings = true;
    }

    fn set_config_file_override(&mut self, path: impl AsRef<SystemPath>) {
        self.config_file_override = Some(self.join_project_path(path));
    }

    fn set_override_options(&mut self, options: Options) {
        self.override_options = Some(options);
    }

    fn set_fallback_options(&mut self, options: Options) {
        self.fallback_options = Some(options);
    }

    fn set_included_paths(&mut self, paths: Vec<SystemPathBuf>) {
        self.included_paths = Some(paths);
    }

    /// Controls whether setup starts watching. Defaults to true.
    /// When false, call [`TestCase::start_watching`] after preparing the filesystem.
    #[cfg(feature = "test-uv")]
    fn set_watch(&mut self, watch: bool) {
        self.watch = watch;
    }
}

impl<const N: usize, P> Setup for [(P, &'static str); N]
where
    P: AsRef<SystemPath>,
{
    fn setup(self, context: &mut SetupContext) -> anyhow::Result<()> {
        for (relative_path, content) in self {
            context.write_project_file(relative_path, content)?;
        }

        Ok(())
    }
}

impl<F> Setup for F
where
    F: FnOnce(&mut SetupContext) -> anyhow::Result<()>,
{
    fn setup(self, context: &mut SetupContext) -> anyhow::Result<()> {
        self(context)
    }
}

fn setup<F>(setup_files: F) -> anyhow::Result<TestCase>
where
    F: Setup,
{
    setup_with_system(setup_files, |_| {})
}

fn setup_with_system<F, C>(setup_files: F, configure_system: C) -> anyhow::Result<TestCase>
where
    F: Setup,
    C: FnOnce(&TestSystem),
{
    let temp_dir = tempfile::tempdir()?;

    let root_path = SystemPath::from_std_path(temp_dir.path()).ok_or_else(|| {
        anyhow!(
            "Temporary directory `{}` is not a valid UTF-8 path.",
            temp_dir.path().display()
        )
    })?;

    let root_path = SystemPathBuf::from_utf8_path_buf(
        root_path
            .as_utf8_path()
            .canonicalize_utf8()
            .with_context(|| "Failed to canonicalize root path.")?,
    )
    .simplified()
    .to_path_buf();

    let project_path = root_path.join("project");

    std::fs::create_dir_all(project_path.as_std_path())
        .with_context(|| format!("Failed to create project directory `{project_path}`"))?;

    // Keep file-watching tests independent from the shell and user config that run the test binary.
    let os_system = OsSystem::new(&project_path);
    let user_config_directory_override = os_system.with_user_config_directory(None);
    let system = TestSystem::new(os_system);
    system.clear_env_vars();
    configure_system(&system);

    let mut setup_context = SetupContext {
        system: &system,
        root_path: &root_path,
        options: None,
        config_file_override: None,
        override_options: None,
        fallback_options: None,
        included_paths: None,
        allow_invalid_settings: false,
        watch: true,
    };

    setup_files
        .setup(&mut setup_context)
        .context("Failed to setup test files")?;

    let SetupContext {
        options,
        config_file_override,
        mut override_options,
        fallback_options,
        included_paths,
        allow_invalid_settings,
        watch,
        ..
    } = setup_context;

    if let Some(options) = options {
        std::fs::write(
            project_path.join("pyproject.toml").as_std_path(),
            toml::to_string(&PyProject {
                project: None,
                tool: Some(Tool { ty: Some(options) }),
            })
            .context("Failed to serialize options")?,
        )
        .context("Failed to write configuration")?;
    }

    let mut project = if let Some(config_file_override) = config_file_override {
        ProjectMetadata::from_config_file(config_file_override, &project_path, &system)?
    } else {
        ProjectMetadata::discover(&project_path, &system)?
    };
    if let Some(fallback_options) = fallback_options {
        project.set_fallback_options(fallback_options);
    }
    project.apply_configuration_files(&system)?;
    if let Some(mode) = UseUv::from_system(&system) {
        override_options = Some(
            Options::from_uv_mode(Some(RangedValue::cli(mode)))
                .combine(override_options.unwrap_or_default()),
        );
    }
    if let Some(override_options) = override_options {
        project.set_override_options(override_options);
    }
    if project.project_uses_uv() {
        let workspace = UvWorkspace::discover(&project_path, &system);
        project.apply_uv_workspace(&system, workspace)?;
    }

    // We need a chance to create the directories here.
    let merged_options = project.to_merged_options();
    if let Some(environment) = merged_options.options().environment.as_ref() {
        for path in environment
            .extra_paths
            .as_deref()
            .unwrap_or_default()
            .iter()
            .chain(environment.typeshed.as_ref())
        {
            std::fs::create_dir_all(path.absolute(&project_path, &system).as_std_path())
                .with_context(|| format!("Failed to create search path `{path}`"))?;
        }
    }

    let mut db = if allow_invalid_settings {
        ProjectDatabase::use_defaults(project, system)
    } else {
        ProjectDatabase::fallible(project, system)?
    };

    if let Some(included_paths) = included_paths {
        db.project().set_included_paths(&mut db, included_paths);
    }

    let mut test_case = TestCase {
        db,
        changes_receiver: crossbeam::channel::never(),
        watcher: None,
        _user_config_directory_override: user_config_directory_override,
        #[cfg(feature = "test-uv")]
        snapshot_settings: None,
        _temp_dir: temp_dir,
        root_dir: root_path,
    };

    if watch {
        test_case.start_watching()?;
    }

    Ok(test_case)
}

/// Creates or updates a mock virtual environment, resolving relative paths against the test root.
fn write_virtual_environment(
    root: &SystemPath,
    path: impl AsRef<SystemPath>,
    python_version: PythonVersion,
) -> anyhow::Result<()> {
    let environment = root.join(path);
    let python_home = root.join("base/bin");
    write_file(python_home.join("python"), "")?;
    write_file(
        environment.join(if cfg!(windows) {
            "Scripts/python.exe"
        } else {
            "bin/python"
        }),
        "",
    )?;
    let site_packages = if cfg!(windows) {
        environment.join("Lib/site-packages")
    } else {
        environment.join(format!("lib/python{python_version}/site-packages"))
    };
    std::fs::create_dir_all(site_packages)?;
    let pyvenv_cfg = environment.join("pyvenv.cfg");
    let pyvenv_cfg_contents = format!(
        r"
        home = {python_home}
        version = {python_version}
        "
    );
    if pyvenv_cfg.as_std_path().try_exists()? {
        update_file(pyvenv_cfg, &pyvenv_cfg_contents)
    } else {
        write_file(pyvenv_cfg, &dedent(&pyvenv_cfg_contents))
    }
}

fn write_file(path: impl AsRef<SystemPath>, content: &str) -> anyhow::Result<()> {
    let path = path.as_ref();
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)
            .with_context(|| format!("Failed to create parent directory for file `{path}`"))?;
    }

    let mut file = std::fs::File::create(path.as_std_path())
        .with_context(|| format!("Failed to open file `{path}`"))?;
    file.write_all(content.as_bytes())
        .with_context(|| format!("Failed to write to file `{path}`"))?;
    file.sync_data()?;

    Ok(())
}

/// Dedents and updates a file's content, ensuring that its last modified time changes.
fn update_file(path: impl AsRef<SystemPath>, content: &str) -> anyhow::Result<()> {
    let path = path.as_ref().as_std_path();

    let metadata = path.metadata()?;
    let last_modified_time = filetime::FileTime::from_last_modification_time(&metadata);

    let mut file = std::fs::OpenOptions::new()
        .create(false)
        .write(true)
        .truncate(true)
        .open(path)?;
    file.write_all(dedent(content).as_bytes())?;

    loop {
        file.sync_all()?;

        let modified_time = filetime::FileTime::from_last_modification_time(&path.metadata()?);

        if modified_time != last_modified_time {
            break Ok(());
        }

        std::thread::sleep(Duration::from_nanos(10));

        filetime::set_file_handle_times(&file, None, Some(file_time_now()))?;
    }
}

#[test]
fn new_file() -> anyhow::Result<()> {
    let mut case = setup([("bar.py", "")])?;
    let bar_path = case.project_path("bar.py");
    let bar_file = case.system_file(&bar_path).unwrap();
    let foo_path = case.project_path("foo.py");

    assert_eq!(case.system_file(&foo_path), Err(FileError::NotFound));
    case.assert_indexed_project_files([bar_file]);

    std::fs::write(foo_path.as_std_path(), "print('Hello')")?;

    let changes = case.stop_watch(event_for_file("foo.py"));

    case.apply_changes(&changes);

    let foo = case.system_file(&foo_path).expect("foo.py to exist.");

    case.assert_indexed_project_files([bar_file, foo]);

    Ok(())
}

#[test]
fn new_directory_with_python_files() -> anyhow::Result<()> {
    let mut case = setup([("bar.py", "")])?;
    let bar_path = case.project_path("bar.py");
    let bar_file = case.system_file(&bar_path).unwrap();
    let package_path = case.project_path("package");
    let init_path = package_path.join("__init__.py");
    let module_path = package_path.join("module.py");

    case.assert_indexed_project_files([bar_file]);
    assert!(
        resolve_module_confident(
            case.db(),
            &ModuleName::new_static("package.module").unwrap()
        )
        .is_none()
    );

    std::fs::create_dir(package_path.as_std_path())?;
    std::fs::write(init_path.as_std_path(), "")?;
    std::fs::write(module_path.as_std_path(), "")?;

    let changes = case.stop_watch(|event: &ChangeEvent| {
        matches!(
            event.file_name(),
            Some("package" | "__init__.py" | "module.py")
        )
    });

    case.apply_changes(&changes);

    let init = case.system_file(&init_path).expect("__init__.py to exist");
    let module = case.system_file(&module_path).expect("module.py to exist");

    case.assert_indexed_project_files([bar_file, init, module]);
    assert!(
        resolve_module_confident(
            case.db(),
            &ModuleName::new_static("package.module").unwrap()
        )
        .is_some()
    );

    Ok(())
}

#[test]
fn new_non_python_file_is_not_indexed() -> anyhow::Result<()> {
    let mut case = setup([("bar.py", "")])?;
    let bar_path = case.project_path("bar.py");
    let bar_file = case.system_file(&bar_path).unwrap();
    let readme_path = case.project_path("README.md");

    case.assert_indexed_project_files([bar_file]);

    std::fs::write(readme_path.as_std_path(), "not Python\n")?;

    let changes = case.stop_watch(event_for_file("README.md"));

    case.apply_changes(&changes);

    assert!(case.system_file(&readme_path).is_ok());
    case.assert_indexed_project_files([bar_file]);

    Ok(())
}

#[test]
fn new_ignored_file() -> anyhow::Result<()> {
    let mut case = setup([("bar.py", ""), (".ignore", "foo.py")])?;
    let bar_path = case.project_path("bar.py");
    let bar_file = case.system_file(&bar_path).unwrap();
    let foo_path = case.project_path("foo.py");

    assert_eq!(case.system_file(&foo_path), Err(FileError::NotFound));
    case.assert_indexed_project_files([bar_file]);

    std::fs::write(foo_path.as_std_path(), "print('Hello')")?;

    let changes = case.stop_watch(event_for_file("foo.py"));

    case.apply_changes(&changes);

    assert!(case.system_file(&foo_path).is_ok());
    case.assert_indexed_project_files([bar_file]);

    Ok(())
}

#[test]
fn new_file_in_ignored_directory() -> anyhow::Result<()> {
    let mut case = setup(|context: &mut SetupContext| {
        context.write_project_file("bar.py", "")?;
        context.write_project_file(".git/HEAD", "ref: refs/heads/main\n")?;
        context.write_project_file(".gitignore", "build/\n")?;
        std::fs::create_dir(context.join_project_path("build").as_std_path())?;
        Ok(())
    })?;
    let bar_path = case.project_path("bar.py");
    let bar_file = case.system_file(&bar_path).unwrap();
    let bad_path = case.project_path("build/bad.py");

    case.assert_indexed_project_files([bar_file]);

    std::fs::write(bad_path.as_std_path(), "x: int = 'bad'\n")?;

    let changes = case.stop_watch(event_for_file("bad.py"));

    case.apply_changes(&changes);

    assert!(case.system_file(&bad_path).is_ok());
    case.assert_indexed_project_files([bar_file]);

    Ok(())
}

#[test]
fn new_file_in_parent_ignored_directory() -> anyhow::Result<()> {
    let mut case = setup(|context: &mut SetupContext| {
        context.write_file(".ignore", "project/build/\n")?;
        context.write_project_file("bar.py", "")?;
        std::fs::create_dir(context.join_project_path("build").as_std_path())?;
        Ok(())
    })?;
    let bar_path = case.project_path("bar.py");
    let bar_file = case.system_file(&bar_path).unwrap();
    let bad_path = case.project_path("build/bad.py");

    case.assert_indexed_project_files([bar_file]);

    std::fs::write(bad_path.as_std_path(), "x: int = 'bad'\n")?;

    let changes = case.stop_watch(event_for_file("bad.py"));

    case.apply_changes(&changes);

    assert!(case.system_file(&bad_path).is_ok());
    case.assert_indexed_project_files([bar_file]);

    Ok(())
}

#[test]
fn new_ignore_file_in_ignored_directory() -> anyhow::Result<()> {
    let mut case = setup([
        ("bar.py", ""),
        (".ignore", "build/\n"),
        ("build/bad.py", "x: int = 'bad'\n"),
    ])?;
    let bar_path = case.project_path("bar.py");
    let bar_file = case.system_file(&bar_path).unwrap();
    let nested_ignore_path = case.project_path("build/.gitignore");

    case.assert_indexed_project_files([bar_file]);

    std::fs::write(nested_ignore_path.as_std_path(), "# harmless\n")?;

    let changes = case.stop_watch(event_for_file(".gitignore"));

    case.apply_changes(&changes);

    assert!(case.system_file(&nested_ignore_path).is_ok());
    case.assert_indexed_project_files([bar_file]);

    Ok(())
}

#[test]
fn ignore_file_change_reloads_files_not_project_metadata() -> anyhow::Result<()> {
    let mut case = setup([("bar.py", ""), ("foo.py", ""), (".ignore", "foo.py")])?;
    let bar = case.system_file(case.project_path("bar.py"))?;
    let foo = case.system_file(case.project_path("foo.py"))?;

    case.assert_indexed_project_files([bar]);

    update_file(case.project_path(".ignore"), "")?;

    let changes = case.stop_watch(event_for_file(".ignore"));
    let result = case.apply_changes(&changes);

    assert!(!result.project_changed());
    case.assert_indexed_project_files([bar, foo]);

    Ok(())
}

#[test]
fn src_file_filter_change_reloads_project_files() -> anyhow::Result<()> {
    let mut case = setup(|context: &mut SetupContext| {
        context.write_project_file("bar.py", "")?;
        context.write_project_file("foo.py", "")?;
        context.set_options(Options {
            src: Some(SrcOptions {
                exclude: Some(RangedValue::cli(vec![RelativeGlobPattern::cli("foo.py")])),
                ..SrcOptions::default()
            }),
            ..Options::default()
        });

        Ok(())
    })?;

    let bar = case.system_file(case.project_path("bar.py"))?;
    let foo = case.system_file(case.project_path("foo.py"))?;

    case.assert_indexed_project_files([bar]);

    case.update_options(Options::default())?;

    case.assert_indexed_project_files([bar, foo]);

    Ok(())
}

#[test]
fn new_non_project_file() -> anyhow::Result<()> {
    let mut case = setup(|context: &mut SetupContext| {
        context.write_project_file("bar.py", "")?;
        context.set_options(Options {
            environment: Some(EnvironmentOptions {
                extra_paths: Some(vec![RelativePathBuf::cli(
                    context.join_root_path("site_packages"),
                )]),
                ..EnvironmentOptions::default()
            }),
            ..Options::default()
        });

        Ok(())
    })?;

    let bar_path = case.project_path("bar.py");
    let bar_file = case.system_file(&bar_path).unwrap();

    case.assert_indexed_project_files([bar_file]);

    // Add a file to site packages
    let black_path = case.root_path().join("site_packages/black.py");
    std::fs::write(black_path.as_std_path(), "print('Hello')")?;

    let changes = case.stop_watch(event_for_file("black.py"));

    case.apply_changes(&changes);

    assert!(case.system_file(&black_path).is_ok());

    // The file should not have been added to the project files
    case.assert_indexed_project_files([bar_file]);

    Ok(())
}

#[test]
fn new_files_with_explicit_included_paths() -> anyhow::Result<()> {
    let mut case = setup(|context: &mut SetupContext| {
        context.write_project_file("src/main.py", "")?;
        context.write_project_file("src/sub/__init__.py", "")?;
        context.write_project_file("src/test.py", "")?;
        context.set_included_paths(vec![
            context.join_project_path("src/main.py"),
            context.join_project_path("src/sub"),
        ]);
        Ok(())
    })?;

    let main_path = case.project_path("src/main.py");
    let main_file = case.system_file(&main_path).unwrap();

    let sub_init_path = case.project_path("src/sub/__init__.py");
    let sub_init = case.system_file(&sub_init_path).unwrap();

    case.assert_indexed_project_files([main_file, sub_init]);

    // Write a new file to `sub` which is an included path
    let sub_a_path = case.project_path("src/sub/a.py");
    std::fs::write(sub_a_path.as_std_path(), "print('Hello')")?;

    // and write a second file in the root directory -- this should not be included
    let test2_path = case.project_path("src/test2.py");
    std::fs::write(test2_path.as_std_path(), "print('Hello')")?;

    let changes = case.stop_watch(event_for_file("test2.py"));

    case.apply_changes(&changes);

    let sub_a_file = case.system_file(&sub_a_path).expect("sub/a.py to exist");

    case.assert_indexed_project_files([main_file, sub_init, sub_a_file]);

    Ok(())
}

#[test]
fn new_file_in_included_out_of_project_directory() -> anyhow::Result<()> {
    let mut case = setup(|context: &mut SetupContext| {
        context.write_project_file("src/main.py", "")?;
        context.write_project_file("script.py", "")?;
        context.write_file("outside_project/a.py", "")?;

        context.set_included_paths(vec![
            context.join_root_path("outside_project"),
            context.join_project_path("src"),
        ]);
        Ok(())
    })?;

    let main_path = case.project_path("src/main.py");
    let main_file = case.system_file(&main_path).unwrap();

    let outside_a_path = case.root_path().join("outside_project/a.py");
    let outside_a = case.system_file(&outside_a_path).unwrap();

    case.assert_indexed_project_files([outside_a, main_file]);

    // Write a new file to `src` which should be watched
    let src_a = case.project_path("src/a.py");
    std::fs::write(src_a.as_std_path(), "print('Hello')")?;

    // and write a second file to `outside_project` which should be watched too
    let outside_b_path = case.root_path().join("outside_project/b.py");
    std::fs::write(outside_b_path.as_std_path(), "print('Hello')")?;

    // and a third file in the project's root that should not be included
    let script2_path = case.project_path("script2.py");
    std::fs::write(script2_path.as_std_path(), "print('Hello')")?;

    let changes = case.stop_watch(event_for_file("script2.py"));

    case.apply_changes(&changes);

    let src_a_file = case.system_file(&src_a).unwrap();
    let outside_b_file = case.system_file(&outside_b_path).unwrap();

    // The file should not have been added to the project files
    case.assert_indexed_project_files([main_file, outside_a, outside_b_file, src_a_file]);

    Ok(())
}

#[test]
fn changed_file() -> anyhow::Result<()> {
    let foo_source = "print('Hello, world!')";
    let mut case = setup([("foo.py", foo_source)])?;
    let foo_path = case.project_path("foo.py");

    let foo = case.system_file(&foo_path)?;
    assert_eq!(source_text(case.db(), foo).as_str(), foo_source);
    case.assert_indexed_project_files([foo]);

    update_file(&foo_path, "print('Version 2')")?;

    let changes = case.stop_watch(event_for_file("foo.py"));

    assert!(!changes.is_empty());

    case.apply_changes(&changes);

    assert_eq!(source_text(case.db(), foo).as_str(), "print('Version 2')");
    case.assert_indexed_project_files([foo]);

    Ok(())
}

#[test]
fn scripts_to_synchronize_after_file_and_directory_changes() -> anyhow::Result<()> {
    let script = dedent(
        r"
        # /// script
        # dependencies = []
        # ///
        ",
    );
    let mut case = setup(|context: &mut SetupContext| {
        context.write_project_file("existing.py", &script)?;
        context.write_project_file("edited.py", "")?;
        context.write_file("new/script.py", &script)
    })?;
    let edited = case.project_path("edited.py");
    assert_eq!(
        case.db().project().script_files(case.db()).iter().count(),
        1
    );

    update_file(&edited, &script)?;

    let changes = case.take_watch_changes(event_for_file("edited.py"));
    let changes = case.apply_changes(&changes);
    assert_eq!(
        changes.scripts_to_synchronize(case.db()),
        vec![case.system_file(&edited)?]
    );

    std::fs::rename(
        case.root_path().join("new").as_std_path(),
        case.project_path("new").as_std_path(),
    )?;
    let mut changes = case.take_watch_changes(event_for_file("new"));
    update_file(&edited, "")?;
    changes.extend(case.stop_watch(event_for_file("edited.py")));

    // Directory discovery also includes unchanged scripts, but `edited.py` no longer
    // contains a PEP 723 script metadata block.
    let changes = case.apply_changes(&changes);
    assert_eq!(
        changes
            .scripts_to_synchronize(case.db())
            .into_iter()
            .collect::<HashSet<_>>(),
        HashSet::from([
            case.system_file(case.project_path("existing.py"))?,
            case.system_file(case.project_path("new/script.py"))?,
        ])
    );

    Ok(())
}

#[test]
fn script_exclusion_tracks_file_creation_and_metadata_edits() -> anyhow::Result<()> {
    let mut case = setup([(
        "ty.toml",
        r"
        [src]
        exclude-scripts = true
        ",
    )])?;
    let path = case.project_path("script.py");
    let script = r"
        # /// script
        # dependencies = []
        # ///
        missing
        ";
    assert_eq!(case.db().check().as_slice(), &[]);

    std::fs::write(path.as_std_path(), dedent(script).as_ref())?;
    let changes = case.take_watch_changes(event_for_file("script.py"));
    let changes = case.apply_changes(&changes);
    assert!(changes.scripts_to_synchronize(case.db()).is_empty());
    let file = case.system_file(&path)?;
    assert_eq!(case.db().check().as_slice(), &[]);
    assert_eq!(case.db().check_file(file).as_slice(), &[]);

    update_file(&path, "missing\n")?;
    let changes = case.take_watch_changes(event_for_file("script.py"));
    case.apply_changes(&changes);
    assert_snapshot!(
        case.render_diagnostics(&case.db().check()),
        @"script.py:1:1: error[unresolved-reference] Name `missing` used when not defined"
    );
    assert_snapshot!(
        case.render_diagnostics(&case.db().check_file(file)),
        @"script.py:1:1: error[unresolved-reference] Name `missing` used when not defined"
    );

    update_file(&path, script)?;
    let changes = case.take_watch_changes(event_for_file("script.py"));
    case.apply_changes(&changes);
    assert_eq!(case.db().check().as_slice(), &[]);
    assert_eq!(case.db().check_file(file).as_slice(), &[]);

    Ok(())
}

#[test]
fn explicitly_included_file_remains_checked_when_becoming_a_script() -> anyhow::Result<()> {
    let mut case = setup([
        (
            "ty.toml",
            r"
            [src]
            exclude-scripts = true
            ",
        ),
        ("script.py", "missing\n"),
    ])?;
    let path = case.project_path("script.py");
    let file = case.system_file(&path)?;
    case.db
        .project()
        .set_included_paths(&mut case.db, vec![path.clone()]);
    assert_snapshot!(
        case.render_diagnostics(&case.db().check()),
        @"script.py:1:1: error[unresolved-reference] Name `missing` used when not defined"
    );
    assert_snapshot!(
        case.render_diagnostics(&case.db().check_file(file)),
        @"script.py:1:1: error[unresolved-reference] Name `missing` used when not defined"
    );

    update_file(
        &path,
        r"
        # /// script
        # dependencies = []
        # ///
        missing
        ",
    )?;
    let changes = case.take_watch_changes(event_for_file("script.py"));
    case.apply_changes(&changes);
    assert_snapshot!(
        case.render_diagnostics(&case.db().check()),
        @"script.py:5:1: error[unresolved-reference] Name `missing` used when not defined"
    );
    assert_snapshot!(
        case.render_diagnostics(&case.db().check_file(file)),
        @"script.py:5:1: error[unresolved-reference] Name `missing` used when not defined"
    );

    Ok(())
}

#[test]
fn deleted_file() -> anyhow::Result<()> {
    let foo_source = "print('Hello, world!')";
    let mut case = setup([("foo.py", foo_source)])?;
    let foo_path = case.project_path("foo.py");

    let foo = case.system_file(&foo_path)?;

    assert!(foo.exists(case.db()));
    assert!(resolve_module_confident(case.db(), &ModuleName::new_static("foo").unwrap()).is_some());
    case.assert_indexed_project_files([foo]);

    std::fs::remove_file(foo_path.as_std_path())?;

    let changes = case.stop_watch(event_for_file("foo.py"));

    case.apply_changes(&changes);

    assert!(!foo.exists(case.db()));
    assert!(resolve_module_confident(case.db(), &ModuleName::new_static("foo").unwrap()).is_none());
    case.assert_indexed_project_files([]);

    Ok(())
}

/// Tests the case where a file is moved from inside a watched directory to a directory that is not watched.
///
/// This matches the behavior of deleting a file in VS code.
#[test]
fn move_file_to_trash() -> anyhow::Result<()> {
    let foo_source = "print('Hello, world!')";
    let mut case = setup([("foo.py", foo_source)])?;
    let foo_path = case.project_path("foo.py");

    let trash_path = case.root_path().join(".trash");
    std::fs::create_dir_all(trash_path.as_std_path())?;

    let foo = case.system_file(&foo_path)?;

    assert!(foo.exists(case.db()));
    case.assert_indexed_project_files([foo]);

    std::fs::rename(
        foo_path.as_std_path(),
        trash_path.join("foo.py").as_std_path(),
    )?;

    let changes = case.stop_watch(event_for_file("foo.py"));

    case.apply_changes(&changes);

    assert!(!foo.exists(case.db()));
    case.assert_indexed_project_files([]);

    Ok(())
}

/// Move a file from a non-project (non-watched) location into the project.
#[test]
fn move_file_to_project() -> anyhow::Result<()> {
    let mut case = setup([("bar.py", "")])?;
    let bar_path = case.project_path("bar.py");
    let bar = case.system_file(&bar_path).unwrap();

    let foo_path = case.root_path().join("foo.py");
    std::fs::write(foo_path.as_std_path(), "")?;

    let foo_in_project = case.project_path("foo.py");

    assert!(case.system_file(&foo_path).is_ok());
    case.assert_indexed_project_files([bar]);

    std::fs::rename(foo_path.as_std_path(), foo_in_project.as_std_path())?;

    let changes = case.stop_watch(event_for_file("foo.py"));

    case.apply_changes(&changes);

    let foo_in_project = case.system_file(&foo_in_project)?;

    assert!(foo_in_project.exists(case.db()));
    case.assert_indexed_project_files([bar, foo_in_project]);

    Ok(())
}

/// Rename a project file.
#[test]
fn rename_file() -> anyhow::Result<()> {
    let mut case = setup([("foo.py", "")])?;
    let foo_path = case.project_path("foo.py");
    let bar_path = case.project_path("bar.py");

    let foo = case.system_file(&foo_path)?;

    case.assert_indexed_project_files([foo]);

    std::fs::rename(foo_path.as_std_path(), bar_path.as_std_path())?;

    let changes = case.stop_watch(event_for_file("bar.py"));

    case.apply_changes(&changes);

    assert!(!foo.exists(case.db()));

    let bar = case.system_file(&bar_path)?;

    assert!(bar.exists(case.db()));
    case.assert_indexed_project_files([bar]);

    Ok(())
}

#[test]
fn directory_moved_to_project() -> anyhow::Result<()> {
    let mut case = setup([("bar.py", "import sub.a")])?;
    let bar = case.system_file(case.project_path("bar.py")).unwrap();

    let sub_original_path = case.root_path().join("sub");
    let init_original_path = sub_original_path.join("__init__.py");
    let a_original_path = sub_original_path.join("a.py");

    std::fs::create_dir(sub_original_path.as_std_path())
        .with_context(|| "Failed to create sub directory")?;
    std::fs::write(init_original_path.as_std_path(), "")
        .with_context(|| "Failed to create __init__.py")?;
    std::fs::write(a_original_path.as_std_path(), "").with_context(|| "Failed to create a.py")?;

    let sub_a_module =
        resolve_module_confident(case.db(), &ModuleName::new_static("sub.a").unwrap());

    assert_eq!(sub_a_module, None);
    case.assert_indexed_project_files([bar]);

    let sub_new_path = case.project_path("sub");
    std::fs::rename(sub_original_path.as_std_path(), sub_new_path.as_std_path())
        .with_context(|| "Failed to move sub directory")?;

    let changes = case.stop_watch(event_for_file("sub"));

    case.apply_changes(&changes);

    let init_file = case
        .system_file(sub_new_path.join("__init__.py"))
        .expect("__init__.py to exist");
    let a_file = case
        .system_file(sub_new_path.join("a.py"))
        .expect("a.py to exist");

    // `import sub.a` should now resolve
    assert!(
        resolve_module_confident(case.db(), &ModuleName::new_static("sub.a").unwrap()).is_some()
    );

    case.assert_indexed_project_files([bar, init_file, a_file]);

    Ok(())
}

#[test]
fn directory_moved_to_trash() -> anyhow::Result<()> {
    let mut case = setup([
        ("bar.py", "import sub.a"),
        ("sub/__init__.py", ""),
        ("sub/a.py", ""),
    ])?;
    let bar = case.system_file(case.project_path("bar.py")).unwrap();

    assert!(
        resolve_module_confident(case.db(), &ModuleName::new_static("sub.a").unwrap()).is_some()
    );

    let sub_path = case.project_path("sub");
    let init_file = case
        .system_file(sub_path.join("__init__.py"))
        .expect("__init__.py to exist");
    let a_file = case
        .system_file(sub_path.join("a.py"))
        .expect("a.py to exist");

    case.assert_indexed_project_files([bar, init_file, a_file]);

    std::fs::create_dir(case.root_path().join(".trash").as_std_path())?;
    let trashed_sub = case.root_path().join(".trash/sub");
    std::fs::rename(sub_path.as_std_path(), trashed_sub.as_std_path())
        .with_context(|| "Failed to move the sub directory to the trash")?;

    let changes = case.stop_watch(event_for_file("sub"));

    case.apply_changes(&changes);

    // `import sub.a` should no longer resolve
    assert!(
        resolve_module_confident(case.db(), &ModuleName::new_static("sub.a").unwrap()).is_none()
    );

    assert!(!init_file.exists(case.db()));
    assert!(!a_file.exists(case.db()));

    case.assert_indexed_project_files([bar]);

    Ok(())
}

#[test]
fn directory_renamed() -> anyhow::Result<()> {
    let mut case = setup([
        ("bar.py", "import sub.a"),
        ("sub/__init__.py", ""),
        ("sub/a.py", ""),
    ])?;

    let bar = case.system_file(case.project_path("bar.py")).unwrap();

    assert!(
        resolve_module_confident(case.db(), &ModuleName::new_static("sub.a").unwrap()).is_some()
    );
    assert!(
        resolve_module_confident(case.db(), &ModuleName::new_static("foo.baz").unwrap()).is_none()
    );

    let sub_path = case.project_path("sub");
    let sub_init = case
        .system_file(sub_path.join("__init__.py"))
        .expect("__init__.py to exist");
    let sub_a = case
        .system_file(sub_path.join("a.py"))
        .expect("a.py to exist");

    case.assert_indexed_project_files([bar, sub_init, sub_a]);

    let foo_baz = case.project_path("foo/baz");

    std::fs::create_dir(case.project_path("foo").as_std_path())?;
    std::fs::rename(sub_path.as_std_path(), foo_baz.as_std_path())
        .with_context(|| "Failed to move the sub directory")?;

    // Linux and windows only emit an event for the newly created root directory, but not for every new component.
    let changes = case.stop_watch(event_for_file("sub"));

    case.apply_changes(&changes);

    // `import sub.a` should no longer resolve
    assert!(
        resolve_module_confident(case.db(), &ModuleName::new_static("sub.a").unwrap()).is_none()
    );
    // `import foo.baz` should now resolve
    assert!(
        resolve_module_confident(case.db(), &ModuleName::new_static("foo.baz").unwrap()).is_some()
    );

    // The old paths are no longer tracked
    assert!(!sub_init.exists(case.db()));
    assert!(!sub_a.exists(case.db()));

    let foo_baz_init = case
        .system_file(foo_baz.join("__init__.py"))
        .expect("__init__.py to exist");
    let foo_baz_a = case
        .system_file(foo_baz.join("a.py"))
        .expect("a.py to exist");

    // The new paths are synced

    assert!(foo_baz_init.exists(case.db()));
    assert!(foo_baz_a.exists(case.db()));

    case.assert_indexed_project_files([bar, foo_baz_init, foo_baz_a]);

    Ok(())
}

#[test]
fn directory_deleted() -> anyhow::Result<()> {
    let mut case = setup([
        ("bar.py", "import sub.a"),
        ("sub/__init__.py", ""),
        ("sub/a.py", ""),
    ])?;

    let bar = case.system_file(case.project_path("bar.py")).unwrap();

    assert!(
        resolve_module_confident(case.db(), &ModuleName::new_static("sub.a").unwrap()).is_some()
    );

    let sub_path = case.project_path("sub");

    let init_file = case
        .system_file(sub_path.join("__init__.py"))
        .expect("__init__.py to exist");
    let a_file = case
        .system_file(sub_path.join("a.py"))
        .expect("a.py to exist");
    case.assert_indexed_project_files([bar, init_file, a_file]);

    std::fs::remove_dir_all(sub_path.as_std_path())
        .with_context(|| "Failed to remove the sub directory")?;

    let changes = case.stop_watch(event_for_file("sub"));

    let result = case.apply_changes(&changes);
    assert!(!result.project_changed());

    // `import sub.a` should no longer resolve
    assert!(
        resolve_module_confident(case.db(), &ModuleName::new_static("sub.a").unwrap()).is_none()
    );

    assert!(!init_file.exists(case.db()));
    assert!(!a_file.exists(case.db()));
    case.assert_indexed_project_files([bar]);

    Ok(())
}

#[test]
fn search_path() -> anyhow::Result<()> {
    let mut case = setup(|context: &mut SetupContext| {
        context.write_project_file("bar.py", "import sub.a")?;

        context.set_options(Options {
            environment: Some(EnvironmentOptions {
                extra_paths: Some(vec![RelativePathBuf::cli(
                    context.join_root_path("site_packages"),
                )]),
                ..EnvironmentOptions::default()
            }),
            ..Options::default()
        });
        Ok(())
    })?;

    let site_packages = case.root_path().join("site_packages");

    assert_eq!(
        resolve_module_confident(case.db(), &ModuleName::new_static("a").unwrap()),
        None
    );

    std::fs::write(site_packages.join("a.py").as_std_path(), "class A: ...")?;

    let changes = case.stop_watch(event_for_file("a.py"));

    case.apply_changes(&changes);

    assert!(resolve_module_confident(case.db(), &ModuleName::new_static("a").unwrap()).is_some());
    case.assert_indexed_project_files([case.system_file(case.project_path("bar.py")).unwrap()]);

    Ok(())
}

#[test]
fn add_search_path() -> anyhow::Result<()> {
    let mut case = setup([("bar.py", "import sub.a")])?;

    let site_packages = case.project_path("site_packages");
    std::fs::create_dir_all(site_packages.as_std_path())?;

    assert!(resolve_module_confident(case.db(), &ModuleName::new_static("a").unwrap()).is_none());

    // Register site-packages as a search path.
    case.update_options(Options {
        environment: Some(EnvironmentOptions {
            extra_paths: Some(vec![RelativePathBuf::cli("site_packages")]),
            ..EnvironmentOptions::default()
        }),
        ..Options::default()
    })
    .expect("Search path settings to be valid");

    std::fs::write(site_packages.join("a.py").as_std_path(), "class A: ...")?;

    let changes = case.take_watch_changes(event_for_file("a.py"));

    case.apply_changes(&changes);

    assert!(resolve_module_confident(case.db(), &ModuleName::new_static("a").unwrap()).is_some());

    // Removing the nested watch must leave the project watch covering this file.
    let file = case.system_file(site_packages.join("a.py"))?;
    assert_eq!(source_text(case.db(), file).as_str(), "class A: ...");
    case.update_options(Options::default())?;
    update_file(site_packages.join("a.py"), "class B: ...")?;
    let changes = case.stop_watch(event_for_file("a.py"));
    case.apply_changes(&changes);
    assert_eq!(source_text(case.db(), file).as_str(), "class B: ...");

    Ok(())
}

#[test]
fn remove_search_path() -> anyhow::Result<()> {
    let mut case = setup(|context: &mut SetupContext| {
        context.write_project_file("bar.py", "import sub.a")?;
        context.set_options(Options {
            environment: Some(EnvironmentOptions {
                extra_paths: Some(vec![RelativePathBuf::cli(
                    context.join_root_path("site_packages"),
                )]),
                ..EnvironmentOptions::default()
            }),
            ..Options::default()
        });

        Ok(())
    })?;

    // Remove site packages from the search path settings.
    let site_packages = case.root_path().join("site_packages");

    case.update_options(Options {
        environment: None,
        ..Options::default()
    })
    .expect("Search path settings to be valid");

    std::fs::write(site_packages.join("a.py").as_std_path(), "class A: ...")?;

    let changes = case.try_stop_watch(|_: &ChangeEvent| true, Duration::from_millis(100));

    assert_eq!(changes, Err(vec![]));

    Ok(())
}

#[test]
fn script_dependency_changes() -> anyhow::Result<()> {
    let mut case = setup(|context: &mut SetupContext| {
        context.write_file("dependencies/dependency.py", "value = 1")?;
        context.write_project_file(
            "script.py",
            r#"
            # /// script
            # requires-python = ">=3.12"
            # [tool.ty.environment]
            # extra-paths = ["../dependencies"]
            # ///
            from dependency import value
            result: int = value
            "#,
        )
    })?;
    let dependency = case.root_path().join("dependencies/dependency.py");
    assert_eq!(case.db().check().as_slice(), &[]);

    update_file(&dependency, "value = 'wrong'")?;
    let changes = case.stop_watch(event_for_file("dependency.py"));
    case.apply_changes(&changes);

    assert_snapshot!(
        case.render_diagnostics(&case.db().check()),
        @r#"script.py:8:15: error[invalid-assignment] Object of type `Literal["wrong"]` is not assignable to `int`"#
    );
    Ok(())
}

#[test]
fn shared_script_search_paths_remain_watched_until_unused() -> anyhow::Result<()> {
    let mut case = setup(|context: &mut SetupContext| {
        context.write_file("dependencies/dependency.py", "value = 1")?;
        let script = r#"
        # /// script
        # requires-python = ">=3.12"
        # [tool.ty.environment]
        # extra-paths = ["../dependencies"]
        # ///
        "#;
        context.write_project_file("first.py", script)?;
        context.write_project_file("second.py", script)
    })?;
    let dependency = case.root_path().join("dependencies/dependency.py");

    update_file(case.project_path("first.py"), "")?;
    let changes = case.take_watch_changes(event_for_file("first.py"));
    case.apply_changes(&changes);

    update_file(&dependency, "value = 2")?;
    let changes = case.take_watch_changes(event_for_file("dependency.py"));
    assert!(
        changes
            .iter()
            .any(|event| matches!(event, ChangeEvent::Changed { path, .. } if path == &dependency)),
        "expected an edit while the search path is shared: {changes:?}"
    );

    update_file(case.project_path("second.py"), "")?;
    let changes = case.take_watch_changes(event_for_file("second.py"));
    case.apply_changes(&changes);

    update_file(&dependency, "value = 3")?;

    // Neither script uses this path now, so edits to it should no longer produce watch events.
    let changes = case.try_stop_watch(event_for_file("dependency.py"), Duration::from_millis(100));

    changes.expect_err("unexpected dependency.py event or rescan after removing the last user");
    Ok(())
}

#[test]
fn restoring_script_metadata_rewatches_search_path() -> anyhow::Result<()> {
    let script = r#"
    # /// script
    # requires-python = ">=3.12"
    # [tool.ty.environment]
    # extra-paths = ["../dependencies"]
    # ///
    "#;
    let mut case = setup(|context: &mut SetupContext| {
        context.write_file("dependencies/dependency.py", "value = 1")?;
        context.write_project_file("script.py", script)
    })?;
    let dependency = case.root_path().join("dependencies/dependency.py");

    // Removing the script block removes its extra search path from the project.
    update_file(case.project_path("script.py"), "")?;
    let changes = case.take_watch_changes(event_for_file("script.py"));
    case.apply_changes(&changes);

    // Restoring the script re-registers its search path.
    update_file(case.project_path("script.py"), script)?;
    let changes = case.take_watch_changes(event_for_file("script.py"));
    case.apply_changes(&changes);

    update_file(&dependency, "value = 2")?;
    let changes = case.stop_watch(event_for_file("dependency.py"));
    assert!(
        changes
            .iter()
            .any(|event| matches!(event, ChangeEvent::Changed { path, .. } if path == &dependency)),
        "expected an edit after restoring the script's search path: {changes:?}"
    );
    Ok(())
}

#[test]
fn nested_search_path_picks_up_missed_dependency_edit() -> anyhow::Result<()> {
    let mut case = setup(|context: &mut SetupContext| {
        context.write_file("dependencies/pkg/dependency.py", "value = 1")?;
        context.write_project_file(
            "main.py",
            r"
            from pkg.dependency import value
            result: int = value
            ",
        )?;
        context.write_project_file(
            "pyproject.toml",
            r#"
            [tool.ty.environment]
            extra-paths = ["../dependencies"]
            "#,
        )
    })?;
    let dependency = case.root_path().join("dependencies/pkg/dependency.py");

    // The first check caches the dependency through the parent search path.
    assert_eq!(case.db().check().as_slice(), &[]);

    // Stop watching the parent before editing the dependency, so ty misses that file event.
    update_file(case.project_path("pyproject.toml"), "[tool.ty]\n")?;
    let changes = case.take_watch_changes(event_for_file("pyproject.toml"));
    case.apply_changes(&changes);

    update_file(&dependency, "value = 'wrong'")?;

    // The new search path is nested inside the former watch. Registering it must refresh
    // known files beneath it, even though that exact directory was never watched before.
    update_file(
        case.project_path("pyproject.toml"),
        r#"
        [tool.ty.environment]
        extra-paths = ["../dependencies/pkg"]
        "#,
    )?;
    let changes = case.take_watch_changes(event_for_file("pyproject.toml"));
    case.apply_changes(&changes);

    // Import relative to the new search path and check that ty sees the missed edit.
    update_file(
        case.project_path("main.py"),
        r"
        from dependency import value
        result: int = value
        ",
    )?;
    let changes = case.take_watch_changes(event_for_file("main.py"));
    case.apply_changes(&changes);

    assert_snapshot!(
        case.render_diagnostics(&case.db().check()),
        @r#"main.py:3:15: error[invalid-assignment] Object of type `Literal["wrong"]` is not assignable to `int`"#
    );
    Ok(())
}

#[test]
fn pth_edit_while_unwatched_watches_new_search_path() -> anyhow::Result<()> {
    let site_packages = if cfg!(windows) {
        "venv/Lib/site-packages"
    } else {
        "venv/lib/python3.12/site-packages"
    };
    let project_config = r#"
    [tool.ty.environment]
    python = "../venv"
    "#;
    let mut case = setup(|context: &mut SetupContext| {
        let python_home = context.join_root_path("base/bin");
        context.write_file("base/bin/python", "")?;
        context.write_file(
            "venv/pyvenv.cfg",
            &format!(
                r"home = {python_home}
version = 3.12
"
            ),
        )?;
        context.write_file(
            format!("{site_packages}/dependency.pth"),
            context.join_root_path("old").as_str(),
        )?;
        context.write_file("old/dependency.py", "value = 1")?;
        context.write_file("new/dependency.py", "value = 1")?;
        context.write_project_file(
            "main.py",
            r"
            from dependency import value
            result: int = value
            ",
        )?;
        context.write_project_file("pyproject.toml", project_config)
    })?;

    // The initial import resolves through `old`, as named by `dependency.pth`.
    assert_eq!(case.db().check().as_slice(), &[]);

    // Stop watching the virtual environment before changing its `.pth` file.
    update_file(case.project_path("pyproject.toml"), "[tool.ty]\n")?;
    let changes = case.take_watch_changes(event_for_file("pyproject.toml"));
    case.apply_changes(&changes);

    // This edit has no watcher event, so the cached `.pth` contents still name `old`.
    let new = case.root_path().join("new");
    update_file(
        case.root_path().join(site_packages).join("dependency.pth"),
        new.as_str(),
    )?;

    // Restoring the environment initially sees the cached `old` path. Rewatching
    // `site-packages` must refresh `.pth` and register `new` in the same update.
    update_file(case.project_path("pyproject.toml"), project_config)?;
    let changes = case.take_watch_changes(event_for_file("pyproject.toml"));
    case.apply_changes(&changes);

    // Receiving this edit proves that `new` is now watched.
    let dependency = new.join("dependency.py");
    update_file(&dependency, "value = 2")?;
    let changes = case.stop_watch(event_for_file("dependency.py"));
    assert!(
        changes
            .iter()
            .any(|event| matches!(event, ChangeEvent::Changed { path, .. } if path == &dependency)),
        "expected an edit at the new search path: {changes:?}"
    );
    Ok(())
}

#[test]
fn change_python_version_and_platform() -> anyhow::Result<()> {
    let mut case = setup(|context: &mut SetupContext| {
        // `os.getegid()` is Unix only
        context.write_project_file(
            "bar.py",
            r"
            import sys
            import os
            from typing_extensions import reveal_type

            reveal_type(sys.version_info[:2])
            os.getegid()
            ",
        )?;
        context.set_options(Options {
            environment: Some(EnvironmentOptions {
                python_version: Some(RangedValue::cli(SupportedPythonVersion::Py311)),
                python_platform: Some(RangedValue::cli(PythonPlatform::Identifier(
                    "win32".to_string(),
                ))),
                ..EnvironmentOptions::default()
            }),
            ..Options::default()
        });

        Ok(())
    })?;

    assert_snapshot!(
        case.render_diagnostics(&case.db().check()),
        @"
    bar.py:6:13: info[revealed-type] Revealed type: `tuple[Literal[3], Literal[11]]`
    bar.py:7:1: error[missing-attribute] Module `os` has no member `getegid`
    ");

    // Change the python version
    case.update_options(Options {
        environment: Some(EnvironmentOptions {
            python_version: Some(RangedValue::cli(SupportedPythonVersion::Py312)),
            python_platform: Some(RangedValue::cli(PythonPlatform::Identifier(
                "linux".to_string(),
            ))),
            ..EnvironmentOptions::default()
        }),
        ..Options::default()
    })
    .expect("Search path settings to be valid");

    assert_snapshot!(
        case.render_diagnostics(&case.db().check()),
        @"bar.py:6:13: info[revealed-type] Revealed type: `tuple[Literal[3], Literal[12]]`"
    );

    Ok(())
}

#[test]
fn recreating_default_environment_updates_inferred_python_version() -> anyhow::Result<()> {
    let mut case = setup(|context: &mut SetupContext| {
        context
            .write_virtual_environment(context.join_project_path(".venv"), PythonVersion::PY311)?;
        context.write_project_file(
            "main.py",
            r"
            import sys
            from typing_extensions import reveal_type

            reveal_type(sys.version_info[:2])
            ",
        )
    })?;
    assert_snapshot!(
        case.render_diagnostics(&case.db().check()),
        @"main.py:5:13: info[revealed-type] Revealed type: `tuple[Literal[3], Literal[11]]`"
    );

    let environment = case.project_path(".venv");

    // Without `.venv`, ty uses its default Python version.
    std::fs::remove_dir_all(&environment)?;
    let changes = case.take_watch_changes(event_for_file(".venv"));
    case.apply_changes(&changes);
    assert_snapshot!(
        case.render_diagnostics(&case.db().check()),
        @"main.py:5:13: info[revealed-type] Revealed type: `tuple[Literal[3], Literal[15]]`"
    );

    case.write_virtual_environment(&environment, PythonVersion::PY311)?;
    let changes = case.stop_watch(event_for_file(".venv"));
    case.apply_changes(&changes);
    assert_snapshot!(
        case.render_diagnostics(&case.db().check()),
        @"main.py:5:13: info[revealed-type] Revealed type: `tuple[Literal[3], Literal[11]]`"
    );
    Ok(())
}

#[test]
fn repairing_default_environment_updates_inferred_python_version() -> anyhow::Result<()> {
    let mut case = setup(|context: &mut SetupContext| {
        context
            .write_virtual_environment(context.join_project_path(".venv"), PythonVersion::PY311)?;
        // Without `home`, the environment cannot be selected at startup.
        context.write_project_file(
            ".venv/pyvenv.cfg",
            r"
            version = 3.11
            ",
        )?;
        context.write_project_file(
            "main.py",
            r"
            import sys
            from typing_extensions import reveal_type

            reveal_type(sys.version_info[:2])
            ",
        )
    })?;
    assert_snapshot!(
        case.render_diagnostics(&case.db().check()),
        @"main.py:5:13: info[revealed-type] Revealed type: `tuple[Literal[3], Literal[15]]`"
    );

    // Write a valid `pyvenv.cfg`.
    case.write_virtual_environment(case.project_path(".venv"), PythonVersion::PY311)?;
    let changes = case.stop_watch(event_for_file("pyvenv.cfg"));
    case.apply_changes(&changes);

    assert_snapshot!(
        case.render_diagnostics(&case.db().check()),
        @"main.py:5:13: info[revealed-type] Revealed type: `tuple[Literal[3], Literal[11]]`"
    );
    Ok(())
}

#[test]
fn creating_site_packages_after_metadata_updates_inferred_python_version() -> anyhow::Result<()> {
    let library = if cfg!(windows) { "Lib" } else { "lib" };
    let mut case = setup(|context: &mut SetupContext| {
        context.write_file("base/bin/python", "")?;
        std::fs::create_dir(context.join_project_path(".venv"))?;
        context.write_project_file(
            "main.py",
            r"
            import sys
            from typing_extensions import reveal_type

            reveal_type(sys.version_info[:2])
            ",
        )
    })?;

    // uv writes pyvenv.cfg before creating site-packages. Process these in separate batches.
    let python_home = case.root_path().join("base/bin");
    write_file(
        case.project_path(".venv/pyvenv.cfg"),
        &dedent(&format!(
            r"
            home = {python_home}
            version = 3.11
            "
        )),
    )?;
    let changes = case.take_watch_changes(event_for_file("pyvenv.cfg"));
    case.apply_changes(&changes);
    assert_snapshot!(
        case.render_diagnostics(&case.db().check()),
        @"main.py:5:13: info[revealed-type] Revealed type: `tuple[Literal[3], Literal[15]]`"
    );

    let library = case.project_path(".venv").join(library);
    let site_packages = library.join(if cfg!(windows) {
        "site-packages"
    } else {
        "python3.11/site-packages"
    });
    std::fs::create_dir_all(site_packages)?;
    // Watchers may report the library directory, its descendants, or both.
    let changes = case.stop_watch(|change: &ChangeEvent| {
        matches!(change, ChangeEvent::Created { path, .. } if path.starts_with(&library))
    });
    case.apply_changes(&changes);

    assert_snapshot!(
        case.render_diagnostics(&case.db().check()),
        @"main.py:5:13: info[revealed-type] Revealed type: `tuple[Literal[3], Literal[11]]`"
    );
    Ok(())
}

#[test]
fn moving_configured_interpreter_parent_into_project_updates_inferred_python_version()
-> anyhow::Result<()> {
    let python = if cfg!(windows) {
        "envs/env/Scripts/python.exe"
    } else {
        "envs/env/bin/python"
    };
    let mut case = setup(|context: &mut SetupContext| {
        context.allow_invalid_settings();
        context.write_virtual_environment("unwatched/env", PythonVersion::PY311)?;
        context.write_project_file(
            "pyproject.toml",
            &format!(
                r#"
                [tool.ty.environment]
                python = "./{python}"
                "#
            ),
        )?;
        context.write_project_file(
            "main.py",
            r"
            import sys
            from typing_extensions import reveal_type

            reveal_type(sys.version_info[:2])
            ",
        )
    })?;
    assert_snapshot!(
        case.render_diagnostics(&case.db().check()),
        @"main.py:5:13: info[revealed-type] Revealed type: `tuple[Literal[3], Literal[15]]`"
    );

    // Moving the parent can produce a single directory event for the whole environment.
    std::fs::rename(
        case.root_path().join("unwatched"),
        case.project_path("envs"),
    )?;
    let changes = case.stop_watch(event_for_file("envs"));
    case.apply_changes(&changes);

    assert_snapshot!(
        case.render_diagnostics(&case.db().check()),
        @"main.py:5:13: info[revealed-type] Revealed type: `tuple[Literal[3], Literal[11]]`"
    );
    Ok(())
}

#[test]
fn repairing_activated_environment_updates_inferred_python_version() -> anyhow::Result<()> {
    let mut case = setup_with_system(
        |context: &mut SetupContext| {
            context.allow_invalid_settings();
            context.write_virtual_environment(
                context.join_project_path("active-env"),
                PythonVersion::PY311,
            )?;
            context.write_project_file(
                "active-env/pyvenv.cfg",
                r"
                version = 3.11
                ",
            )?;
            context.write_project_file(
                "main.py",
                r"
                import sys
                from typing_extensions import reveal_type

                reveal_type(sys.version_info[:2])
                ",
            )
        },
        |system| {
            system.set_env_var(
                EnvVars::VIRTUAL_ENV,
                system.current_directory().join("active-env").as_str(),
            );
        },
    )?;
    assert_snapshot!(
        case.render_diagnostics(&case.db().check()),
        @"main.py:5:13: info[revealed-type] Revealed type: `tuple[Literal[3], Literal[15]]`"
    );

    case.write_virtual_environment(case.project_path("active-env"), PythonVersion::PY311)?;
    let changes = case.stop_watch(event_for_file("pyvenv.cfg"));
    case.apply_changes(&changes);

    assert_snapshot!(
        case.render_diagnostics(&case.db().check()),
        @"main.py:5:13: info[revealed-type] Revealed type: `tuple[Literal[3], Literal[11]]`"
    );
    Ok(())
}

#[test]
fn external_interpreter_changes_update_inferred_python_version() -> anyhow::Result<()> {
    let python = if cfg!(windows) {
        "environment/Scripts/python.exe"
    } else {
        "environment/bin/python"
    };
    let mut case = setup(|context: &mut SetupContext| {
        context.write_virtual_environment("environment", PythonVersion::PY311)?;
        context.write_project_file(
            "main.py",
            r"
            import sys
            from typing_extensions import reveal_type

            reveal_type(sys.version_info[:2])
            ",
        )?;
        context.write_project_file(
            "pyproject.toml",
            &format!(
                r#"
                [tool.ty.environment]
                python = "../{python}"
                "#
            ),
        )
    })?;
    assert_snapshot!(
        case.render_diagnostics(&case.db().check()),
        @"main.py:5:13: info[revealed-type] Revealed type: `tuple[Literal[3], Literal[11]]`"
    );

    case.write_virtual_environment("environment", PythonVersion::PY312)?;
    let events = case.stop_watch(event_for_file("pyvenv.cfg"));
    case.apply_changes(&events);
    assert_snapshot!(
        case.render_diagnostics(&case.db().check()),
        @"main.py:5:13: info[revealed-type] Revealed type: `tuple[Literal[3], Literal[12]]`"
    );
    Ok(())
}

#[cfg_attr(windows, ignore = "site-packages layout inference is Unix-only")]
#[test]
fn reloading_options_updates_inferred_python_version_diagnostics_when_metadata_is_unchanged()
-> anyhow::Result<()> {
    let latest_supported_minor = PythonVersion::iter().last().unwrap().minor;
    let unsupported_minor = latest_supported_minor + 1;
    let unsupported_site_packages = SystemPathBuf::from(format!(
        ".venv/lib/python3.{unsupported_minor}/site-packages/foo.py"
    ));
    let unsupported_python_directory =
        SystemPathBuf::from(format!(".venv/lib/python3.{unsupported_minor}"));
    let supported_python_directory =
        SystemPathBuf::from(format!(".venv/lib/python3.{latest_supported_minor}"));

    let mut case = setup(|context: &mut SetupContext| {
        let python_home = context.join_root_path("base/bin");

        context.write_project_file("main.py", "x = 1\n")?;
        context.write_file("base/bin/python", "")?;
        context.write_project_file(".venv/bin/python", "")?;
        context.write_project_file(".venv/pyvenv.cfg", &format!("home = {python_home}\n"))?;
        context.write_project_file(&unsupported_site_packages, "")?;
        context.set_options(Options::default());

        Ok(())
    })?;

    assert_snapshot!(
        case.render_diagnostics(&case.db().check()),
        @".venv/pyvenv.cfg: warning[unsupported-python-version] Ignoring unsupported inferred Python version `3.16`; ty will use Python 3.15 instead."
    );

    std::fs::rename(
        case.project_path(&unsupported_python_directory)
            .as_std_path(),
        case.project_path(&supported_python_directory).as_std_path(),
    )?;

    // TODO: Invalidate program settings when a `site-packages` directory is renamed. This
    // manually reloads the options instead of exercising the file-watching path for that rename.
    case.update_options(Options::default())?;

    assert_eq!(case.db().check().as_slice(), &[]);

    Ok(())
}

#[test]
fn changed_versions_file() -> anyhow::Result<()> {
    let mut case = setup(|context: &mut SetupContext| {
        std::fs::write(
            context.join_project_path("bar.py").as_std_path(),
            "import sub.a",
        )?;
        std::fs::create_dir_all(context.join_root_path("typeshed/stdlib").as_std_path())?;
        std::fs::write(
            context
                .join_root_path("typeshed/stdlib/VERSIONS")
                .as_std_path(),
            "",
        )?;
        std::fs::write(
            context
                .join_root_path("typeshed/stdlib/os.pyi")
                .as_std_path(),
            "# not important",
        )?;

        context.set_options(Options {
            environment: Some(EnvironmentOptions {
                typeshed: Some(RelativePathBuf::cli(context.join_root_path("typeshed"))),
                ..EnvironmentOptions::default()
            }),
            ..Options::default()
        });

        Ok(())
    })?;

    // Unset the custom typeshed directory.
    assert_eq!(
        resolve_module_confident(case.db(), &ModuleName::new_static("os").unwrap()),
        None
    );

    std::fs::write(
        case.root_path()
            .join("typeshed/stdlib/VERSIONS")
            .as_std_path(),
        "os: 3.0-",
    )?;

    let changes = case.stop_watch(event_for_file("VERSIONS"));

    case.apply_changes(&changes);

    assert!(resolve_module_confident(case.db(), &ModuleName::new_static("os").unwrap()).is_some());

    Ok(())
}

/// Watch a project that contains two files where one file is a hardlink to another.
///
/// Setup:
/// ```text
/// - project
///   |- foo.py
///   |- bar.py (hard link to foo.py)
/// ```
///
/// # Linux
/// `inotify` only emits a single change event for the file that was changed.
/// Other files that point to the same inode (hardlinks) won't get updated.
///
/// For reference: VS Code and PyCharm have the same behavior where the results for one of the
/// files are stale.
///
/// # Windows
/// I haven't found any documentation that states the notification behavior on Windows but what
/// we're seeing is that Windows only emits a single event, similar to Linux.
#[test]
fn hard_links_in_project() -> anyhow::Result<()> {
    let mut case = setup(|context: &mut SetupContext| {
        let foo_path = context.join_project_path("foo.py");
        std::fs::write(foo_path.as_std_path(), "print('Version 1')")?;

        // Create a hardlink to `foo`
        let bar_path = context.join_project_path("bar.py");
        std::fs::hard_link(foo_path.as_std_path(), bar_path.as_std_path())
            .context("Failed to create hard link from foo.py -> bar.py")?;

        Ok(())
    })?;

    let foo_path = case.project_path("foo.py");
    let foo = case.system_file(&foo_path).unwrap();
    let bar_path = case.project_path("bar.py");
    let bar = case.system_file(&bar_path).unwrap();

    assert_eq!(source_text(case.db(), foo).as_str(), "print('Version 1')");
    assert_eq!(source_text(case.db(), bar).as_str(), "print('Version 1')");
    case.assert_indexed_project_files([bar, foo]);

    // Write to the hard link target.
    update_file(foo_path, "print('Version 2')").context("Failed to update foo.py")?;

    let changes = case.stop_watch(event_for_file("foo.py"));

    case.apply_changes(&changes);

    assert_eq!(source_text(case.db(), foo).as_str(), "print('Version 2')");

    // macOS is the only platform that emits events for every hardlink.
    if cfg!(target_os = "macos") {
        assert_eq!(source_text(case.db(), bar).as_str(), "print('Version 2')");
    }

    Ok(())
}

/// Watch a project that contains one file that is a hardlink to a file outside the project.
///
/// Setup:
/// ```text
/// - foo.py
/// - project
///   |- bar.py (hard link to /foo.py)
/// ```
///
/// # Linux
/// inotify doesn't support observing changes to hard linked files.
///
/// > Note: when monitoring a directory, events are not generated for
/// > the files inside the directory when the events are performed via
/// > a pathname (i.e., a link) that lies outside the monitored
/// > directory. [source](https://man7.org/linux/man-pages/man7/inotify.7.html)
///
/// # Windows
/// > Retrieves information that describes the changes within the specified directory.
///
/// [source](https://learn.microsoft.com/en-us/windows/win32/api/winbase/nf-winbase-readdirectorychangesw)
///
/// My interpretation of this is that Windows doesn't support observing changes made to
/// hard linked files outside the project.
#[test]
#[cfg_attr(
    target_os = "linux",
    ignore = "inotify doesn't support observing changes to hard linked files."
)]
#[cfg_attr(
    target_os = "windows",
    ignore = "windows doesn't support observing changes to hard linked files."
)]
fn hard_links_to_target_outside_project() -> anyhow::Result<()> {
    let mut case = setup(|context: &mut SetupContext| {
        let foo_path = context.join_root_path("foo.py");
        std::fs::write(foo_path.as_std_path(), "print('Version 1')")?;

        // Create a hardlink to `foo`
        let bar_path = context.join_project_path("bar.py");
        std::fs::hard_link(foo_path.as_std_path(), bar_path.as_std_path())
            .context("Failed to create hard link from foo.py -> bar.py")?;

        Ok(())
    })?;

    let foo_path = case.root_path().join("foo.py");
    let foo = case.system_file(&foo_path).unwrap();
    let bar_path = case.project_path("bar.py");
    let bar = case.system_file(&bar_path).unwrap();

    assert_eq!(source_text(case.db(), foo).as_str(), "print('Version 1')");
    assert_eq!(source_text(case.db(), bar).as_str(), "print('Version 1')");

    // Write to the hard link target.
    update_file(foo_path, "print('Version 2')").context("Failed to update foo.py")?;

    let changes = case.stop_watch(ChangeEvent::is_changed);

    case.apply_changes(&changes);

    assert_eq!(source_text(case.db(), bar).as_str(), "print('Version 2')");

    Ok(())
}

#[cfg(unix)]
mod unix {
    //! Tests that make use of unix specific file-system features.
    use super::*;

    /// Changes the metadata of the only file in the project.
    #[test]
    fn changed_metadata() -> anyhow::Result<()> {
        use std::os::unix::fs::PermissionsExt;

        let mut case = setup([("foo.py", "")])?;
        let foo_path = case.project_path("foo.py");

        let foo = case.system_file(&foo_path)?;
        assert_eq!(
            foo.permissions(case.db()),
            Some(
                std::fs::metadata(foo_path.as_std_path())
                    .unwrap()
                    .permissions()
                    .mode()
            )
        );

        std::fs::set_permissions(
            foo_path.as_std_path(),
            std::fs::Permissions::from_mode(0o777),
        )
        .with_context(|| "Failed to set file permissions.")?;

        let changes = case.stop_watch(event_for_file("foo.py"));

        case.apply_changes(&changes);

        assert_eq!(
            foo.permissions(case.db()),
            Some(
                std::fs::metadata(foo_path.as_std_path())
                    .unwrap()
                    .permissions()
                    .mode()
            )
        );

        Ok(())
    }

    /// A project path is a symlink to a file outside the project.
    ///
    /// Setup:
    /// ```text
    /// - bar
    ///   |- baz.py
    ///
    /// - project
    ///   |- bar -> /bar
    /// ```
    ///
    /// # macOS
    /// This test case isn't supported on macOS.
    /// macOS uses `FSEvents` and `FSEvents` doesn't emit an event if a file in a symlinked directory is changed.
    ///
    /// > Generally speaking, when working with file system event notifications, you will probably want to use lstat,
    /// > because changes to the underlying file will not result in a change notification for the directory containing
    /// > the symbolic link to that file. However, if you are working with a controlled file structure in
    /// > which symbolic links always point within your watched tree, you might have reason to use stat.
    ///
    /// [source](https://developer.apple.com/library/archive/documentation/Darwin/Conceptual/FSEvents_ProgGuide/UsingtheFSEventsFramework/UsingtheFSEventsFramework.html#//apple_ref/doc/uid/TP40005289-CH4-SW4)
    ///
    /// Pyright also does not support this case.
    #[test]
    #[cfg_attr(
        target_os = "macos",
        ignore = "FSEvents doesn't emit change events for symlinked directories outside of the watched paths."
    )]
    fn symlink_target_outside_watched_paths() -> anyhow::Result<()> {
        let mut case = setup(|context: &mut SetupContext| {
            // Set up the symlink target.
            let link_target = context.join_root_path("bar");
            std::fs::create_dir_all(link_target.as_std_path())
                .context("Failed to create link target directory")?;
            let baz_original = link_target.join("baz.py");
            std::fs::write(baz_original.as_std_path(), "def baz(): ...")
                .context("Failed to write link target file")?;

            // Create a symlink inside the project
            let bar = context.join_project_path("bar");
            std::os::unix::fs::symlink(link_target.as_std_path(), bar.as_std_path())
                .context("Failed to create symlink to bar package")?;

            Ok(())
        })?;

        let baz = resolve_module_confident(case.db(), &ModuleName::new_static("bar.baz").unwrap())
            .expect("Expected bar.baz to exist in site-packages.");
        let baz_project = case.project_path("bar/baz.py");
        let baz_file = baz.file(case.db()).unwrap();

        assert_eq!(source_text(case.db(), baz_file).as_str(), "def baz(): ...");
        assert_eq!(
            baz_file.path(case.db()).as_system_path(),
            Some(&*baz_project)
        );

        let baz_original = case.root_path().join("bar/baz.py");

        // Write to the symlink target.
        update_file(baz_original, "def baz(): print('Version 2')")
            .context("Failed to update bar/baz.py")?;

        let changes = case.take_watch_changes(event_for_file("baz.py"));

        case.apply_changes(&changes);

        assert_eq!(
            source_text(case.db(), baz_file).as_str(),
            "def baz(): print('Version 2')"
        );

        // Write to the symlink source.
        update_file(baz_project, "def baz(): print('Version 3')")
            .context("Failed to update bar/baz.py")?;

        let changes = case.stop_watch(event_for_file("baz.py"));

        case.apply_changes(&changes);

        assert_eq!(
            source_text(case.db(), baz_file).as_str(),
            "def baz(): print('Version 3')"
        );

        Ok(())
    }

    /// Project contains a symlink to another directory inside the project.
    /// Changes to files in the symlinked directory should be reflected
    /// to all files.
    ///
    /// Setup:
    /// ```text
    /// - project
    ///   | - bar -> /project/patched/bar
    ///   |
    ///   | - patched
    ///   |   |-- bar
    ///   |   |  |- baz.py
    ///   |
    ///   |-- foo.py
    /// ```
    #[test]
    fn symlink_inside_project() -> anyhow::Result<()> {
        let mut case = setup(|context: &mut SetupContext| {
            // Set up the symlink target.
            let link_target = context.join_project_path("patched/bar");
            std::fs::create_dir_all(link_target.as_std_path())
                .context("Failed to create link target directory")?;
            let baz_original = link_target.join("baz.py");
            std::fs::write(baz_original.as_std_path(), "def baz(): ...")
                .context("Failed to write link target file")?;

            // Create a symlink inside site-packages
            let bar_in_project = context.join_project_path("bar");
            std::os::unix::fs::symlink(link_target.as_std_path(), bar_in_project.as_std_path())
                .context("Failed to create symlink to bar package")?;

            Ok(())
        })?;

        let baz = resolve_module_confident(case.db(), &ModuleName::new_static("bar.baz").unwrap())
            .expect("Expected bar.baz to exist in site-packages.");
        let baz_file = baz.file(case.db()).unwrap();
        let bar_baz = case.project_path("bar/baz.py");

        let patched_bar_baz = case.project_path("patched/bar/baz.py");
        let patched_bar_baz_file = case.system_file(&patched_bar_baz).unwrap();

        assert_eq!(
            source_text(case.db(), patched_bar_baz_file).as_str(),
            "def baz(): ..."
        );

        assert_eq!(source_text(case.db(), baz_file).as_str(), "def baz(): ...");
        assert_eq!(baz_file.path(case.db()).as_system_path(), Some(&*bar_baz));

        case.assert_indexed_project_files([patched_bar_baz_file]);

        // Write to the symlink target.
        update_file(&patched_bar_baz, "def baz(): print('Version 2')")
            .context("Failed to update bar/baz.py")?;

        let changes = case.stop_watch(event_for_file("baz.py"));

        case.apply_changes(&changes);

        // The file watcher is guaranteed to emit one event for the changed file, but it isn't specified
        // if the event is emitted for the "original" or linked path because both paths are watched.
        // The best we can assert here is that one of the files should have been updated.
        //
        // In a perfect world, the file watcher would emit two events, one for the original file and
        // one for the symlink. I tried parcel/watcher, node's `fs.watch` and `chokidar` and
        // only `chokidar seems to support it (used by Pyright).
        //
        // I further tested how good editor support is for symlinked files and it is not good ;)
        // * VS Code doesn't update the file content if a file gets changed through a symlink
        // * PyCharm doesn't update diagnostics if a symlinked module is changed (same as ty).
        //
        // That's why I think it's fine to not support this case for now.

        let patched_baz_text = source_text(case.db(), patched_bar_baz_file);
        let did_update_patched_baz = patched_baz_text.as_str() == "def baz(): print('Version 2')";

        let bar_baz_text = source_text(case.db(), baz_file);
        let did_update_bar_baz = bar_baz_text.as_str() == "def baz(): print('Version 2')";

        assert!(
            did_update_patched_baz || did_update_bar_baz,
            "Expected one of the files to be updated but neither file was updated.\nOriginal: {patched_baz_text}\nSymlinked: {bar_baz_text}",
            patched_baz_text = patched_baz_text.as_str(),
            bar_baz_text = bar_baz_text.as_str()
        );

        if cfg!(target_os = "linux") {
            // Known bug: the index depends on which path notify reports. Discovery skips symlinked
            // directories, so initially only `project/patched/bar/baz.py` is indexed. Resolving
            // `bar.baz` creates a separate `File` for `project/bar/baz.py`, outside the index.
            //
            // Both paths share one inotify watch descriptor and belong to the same recursive
            // project watch. notify reports one path per watch, so the order in which it walks
            // the directory entries can still determine which path we receive.
            //
            // An event for the original path updates its `File` and leaves the index unchanged.
            // An event for the symlinked path updates that `File` and adds it to the index, leaving
            // both paths indexed but the original `File`'s revision stale. Accept either path (or
            // both) until indexing agrees with discovery regardless of the reported path.
            let files = case.db().project().files(case.db());
            assert!(
                files.contains(patched_bar_baz_file) || files.contains(baz_file),
                "Expected the project to contain the original or symlinked file"
            );
        } else {
            case.assert_indexed_project_files([patched_bar_baz_file]);
        }
        Ok(())
    }

    #[test]
    fn symlinked_site_packages_outside_environment() -> anyhow::Result<()> {
        let mut case = setup(|context: &mut SetupContext| {
            context.write_virtual_environment("environment", PythonVersion::PY312)?;
            let environment_site_packages =
                context.join_root_path("environment/lib/python3.12/site-packages");
            let shared_site_packages = context.join_root_path("shared-site-packages");
            std::fs::rename(&environment_site_packages, &shared_site_packages)?;
            std::os::unix::fs::symlink(&shared_site_packages, &environment_site_packages)?;
            context.write_file("shared-site-packages/dependency.py", "value: int = 1")?;
            context.write_project_file(
                "ty.toml",
                r#"
                [environment]
                python = "../environment"
                "#,
            )?;
            context.write_project_file(
                "main.py",
                r"
                from dependency import value

                result: int = value
                ",
            )
        })?;
        assert_eq!(case.db().check(), []);

        let environment = case.root_path().join("environment");
        let site_packages = case.root_path().join("shared-site-packages");
        // The target is outside the environment and needs its own watch.
        assert_eq!(
            watch_paths(case.db(), case.db().project()).paths(),
            [case.project_path(""), environment, site_packages.clone()]
        );

        update_file(site_packages.join("dependency.py"), "value: str = ''")?;
        let changes = case.stop_watch(event_for_file("dependency.py"));
        case.apply_changes(&changes);
        assert_snapshot!(
            case.render_diagnostics(&case.db().check()),
            @"main.py:4:15: error[invalid-assignment] Object of type `str` is not assignable to `int`"
        );
        Ok(())
    }

    /// A module search path is a symlink.
    ///
    /// Setup:
    /// ```text
    /// - site-packages
    ///   | - bar/baz.py
    ///
    /// - project
    ///   |-- .venv/lib/python3.12/site-packages -> /site-packages
    ///   |
    ///   |-- foo.py
    /// ```
    #[test]
    fn symlinked_module_search_path() -> anyhow::Result<()> {
        let mut case = setup(|context: &mut SetupContext| {
            // Set up the symlink target.
            let site_packages = context.join_root_path("site-packages");
            let bar = site_packages.join("bar");
            std::fs::create_dir_all(bar.as_std_path()).context("Failed to create bar directory")?;
            let baz_original = bar.join("baz.py");
            std::fs::write(baz_original.as_std_path(), "def baz(): ...")
                .context("Failed to write baz.py")?;

            // Symlink the site packages in the venv to the global site packages
            let venv_site_packages =
                context.join_project_path(".venv/lib/python3.12/site-packages");
            std::fs::create_dir_all(venv_site_packages.parent().unwrap())
                .context("Failed to create .venv directory")?;
            std::os::unix::fs::symlink(
                site_packages.as_std_path(),
                venv_site_packages.as_std_path(),
            )
            .context("Failed to create symlink to site-packages")?;

            context.set_options(Options {
                environment: Some(EnvironmentOptions {
                    extra_paths: Some(vec![RelativePathBuf::cli(
                        ".venv/lib/python3.12/site-packages",
                    )]),
                    python_version: Some(RangedValue::cli(SupportedPythonVersion::Py312)),
                    ..EnvironmentOptions::default()
                }),
                ..Options::default()
            });

            Ok(())
        })?;

        let baz = resolve_module_confident(case.db(), &ModuleName::new_static("bar.baz").unwrap())
            .expect("Expected bar.baz to exist in site-packages.");
        let baz_site_packages_path =
            case.project_path(".venv/lib/python3.12/site-packages/bar/baz.py");
        let baz_site_packages = case.system_file(&baz_site_packages_path).unwrap();
        let baz_original = case.root_path().join("site-packages/bar/baz.py");
        let baz_original_file = case.system_file(&baz_original).unwrap();

        assert_eq!(
            source_text(case.db(), baz_original_file).as_str(),
            "def baz(): ..."
        );

        assert_eq!(
            source_text(case.db(), baz_site_packages).as_str(),
            "def baz(): ..."
        );
        assert_eq!(
            baz.file(case.db())
                .unwrap()
                .path(case.db())
                .as_system_path(),
            Some(&*baz_original)
        );

        case.assert_indexed_project_files([]);

        // Write to the symlink target.
        update_file(&baz_original, "def baz(): print('Version 2')")
            .context("Failed to update bar/baz.py")?;

        let changes = case.take_watch_changes(event_for_file("baz.py"));

        case.apply_changes(&changes);

        assert_eq!(
            source_text(case.db(), baz_original_file).as_str(),
            "def baz(): print('Version 2')"
        );

        if cfg!(target_os = "macos") {
            // FSEvents doesn't follow the symlink outside the project. Only the explicit
            // watch on the target reports the edit, leaving the symlinked file stale.
            assert_eq!(
                source_text(case.db(), baz_site_packages).as_str(),
                "def baz(): ..."
            );
        } else {
            // The project watch follows the symlink, so both paths receive the edit.
            assert_eq!(
                source_text(case.db(), baz_site_packages).as_str(),
                "def baz(): print('Version 2')"
            );
        }
        case.assert_indexed_project_files([]);

        if cfg!(target_os = "linux") {
            // Dropping the explicit search path must leave the project's recursive
            // watch on the symlink intact.
            case.update_options(Options::default())?;
            assert_eq!(
                watch_paths(case.db(), case.db().project()).paths(),
                [case.project_path("")]
            );
            update_file(&baz_original, "def baz(): print('Version 3')")?;
            let changes = case.stop_watch(event_for_file("baz.py"));
            case.apply_changes(&changes);
            assert_eq!(
                source_text(case.db(), baz_site_packages).as_str(),
                "def baz(): print('Version 3')"
            );
            case.assert_indexed_project_files([]);
        }

        Ok(())
    }
}

#[test]
fn active_project_config_change_reloads_project() -> anyhow::Result<()> {
    let mut case = setup([("foo.py", "")])?;

    std::fs::write(
        case.project_path("pyproject.toml").as_std_path(),
        r#"
        [tool.ty.rules]
        division-by-zero = "warn"
        "#,
    )?;

    let changes = case.stop_watch(event_for_file("pyproject.toml"));
    let result = case.apply_changes(&changes);

    assert!(result.project_changed());

    Ok(())
}

#[test]
fn nested_project_config_change_is_cheap_if_active_project_unchanged() -> anyhow::Result<()> {
    let mut case = setup(|context: &mut SetupContext| {
        context.write_project_file("foo.py", "")?;
        std::fs::create_dir(context.join_project_path("pkg").as_std_path())?;
        Ok(())
    })?;
    let project_root = case.db().project().root(case.db()).to_path_buf();
    let nested_pyproject = case.project_path("pkg/pyproject.toml");

    std::fs::write(nested_pyproject.as_std_path(), "[tool.ty]\n")?;

    let changes = case.stop_watch(event_for_file("pyproject.toml"));
    let result = case.apply_changes(&changes);

    assert!(!result.project_changed());
    assert_eq!(case.db().project().root(case.db()), &*project_root);

    Ok(())
}

#[test]
fn nested_projects_delete_root() -> anyhow::Result<()> {
    let mut case = setup(|context: &mut SetupContext| {
        std::fs::write(
            context.join_project_path("pyproject.toml").as_std_path(),
            r#"
            [project]
            name = "inner"

            [tool.ty]
            "#,
        )?;

        std::fs::write(
            context.join_root_path("pyproject.toml").as_std_path(),
            r#"
            [project]
            name = "outer"

            [tool.ty]
            "#,
        )?;

        Ok(())
    })?;

    assert_eq!(case.db().project().root(case.db()), &*case.project_path(""));

    std::fs::remove_file(case.project_path("pyproject.toml").as_std_path())?;

    let changes = case.stop_watch(ChangeEvent::is_deleted);

    case.apply_changes(&changes);

    // It should now pick up the outer project.
    assert_eq!(case.db().project().root(case.db()), case.root_path());

    Ok(())
}

#[test]
fn changes_to_user_configuration() -> anyhow::Result<()> {
    let mut _config_dir_override: Option<UserConfigDirectoryOverrideGuard> = None;

    let mut case = setup(|context: &mut SetupContext| {
        std::fs::write(
            context.join_project_path("pyproject.toml").as_std_path(),
            r#"
            [project]
            name = "test"
            "#,
        )?;

        std::fs::write(
            context.join_project_path("foo.py").as_std_path(),
            "a = 10 / 0",
        )?;

        let config_directory = context.join_root_path("home/.config");
        std::fs::create_dir_all(config_directory.join("ty").as_std_path())?;
        std::fs::write(
            config_directory.join("ty/ty.toml").as_std_path(),
            r#"
            [rules]
            division-by-zero = "ignore"
            "#,
        )?;

        _config_dir_override = Some(
            context
                .os_system()
                .with_user_config_directory(Some(config_directory)),
        );

        Ok(())
    })?;

    let foo = case
        .system_file(case.project_path("foo.py"))
        .expect("foo.py to exist");
    assert_eq!(case.db().check_file(foo).as_slice(), &[]);

    // Enable division-by-zero in the user configuration with warning severity
    update_file(
        case.root_path().join("home/.config/ty/ty.toml"),
        r#"
        [rules]
        division-by-zero = "warn"
        "#,
    )?;

    let changes = case.take_watch_changes(event_for_file("ty.toml"));

    case.apply_changes(&changes);

    assert_snapshot!(
        case.render_diagnostics(&case.db().check_file(foo)),
        @"foo.py:1:5: warning[division-by-zero] Cannot divide object of type `Literal[10]` by zero"
    );

    // Removing the option from the user configuration must not retain the old warning level.
    update_file(case.root_path().join("home/.config/ty/ty.toml"), "")?;

    let changes = case.stop_watch(event_for_file("ty.toml"));
    case.apply_changes(&changes);

    assert_eq!(case.db().check_file(foo).as_slice(), &[]);

    Ok(())
}

#[test]
fn project_reload_preserves_override_options() -> anyhow::Result<()> {
    let mut case = setup(|context: &mut SetupContext| {
        context.write_project_file("foo.py", "prin('hello')")?;
        context.set_options(Options::default());
        context.set_override_options(Options::from_toml_str(
            r#"
            [rules]
            unresolved-reference = "ignore"
            "#,
            ValueSource::Cli,
        )?);
        Ok(())
    })?;

    let foo = case
        .system_file(case.project_path("foo.py"))
        .expect("foo.py to exist");
    assert_eq!(case.db().check_file(foo).as_slice(), &[]);

    case.update_options(Options::from_toml_str(
        r#"
        [terminal]
        error-on-warning = false
        "#,
        ValueSource::Cli,
    )?)?;

    assert_eq!(case.db().check_file(foo).as_slice(), &[]);

    Ok(())
}

#[test]
fn project_manager_override_prevents_uv_sync_after_reload() -> anyhow::Result<()> {
    let mut case = setup(|context: &mut SetupContext| {
        context.write_project_file("ty.toml", "project-manager.project = 'none'")?;
        context.set_override_options(Options::from_toml_str(
            "project-manager.project = 'none'",
            ValueSource::Cli,
        )?);
        Ok(())
    })?;

    update_file(
        case.project_path("ty.toml"),
        "project-manager.project = 'uv'",
    )?;
    let changes = case.stop_watch(event_for_file("ty.toml"));
    let changes = case.apply_changes(&changes);
    assert!(!case.db().project().metadata(case.db()).project_uses_uv());
    assert!(changes.project_sync_path().is_none());
    Ok(())
}

#[test]
fn project_reload_preserves_fallback_options() -> anyhow::Result<()> {
    let mut case = setup(|context: &mut SetupContext| {
        context.write_project_file("foo.py", "a = 10 / 0")?;
        context.set_options(Options::default());
        context.set_fallback_options(Options::from_toml_str(
            r#"
            [rules]
            division-by-zero = "warn"
            "#,
            ValueSource::Editor,
        )?);
        Ok(())
    })?;

    let foo = case
        .system_file(case.project_path("foo.py"))
        .expect("foo.py to exist");
    assert_snapshot!(
        case.render_diagnostics(&case.db().check_file(foo)),
        @"foo.py:1:5: warning[division-by-zero] Cannot divide object of type `Literal[10]` by zero"
    );

    case.update_options(Options::from_toml_str(
        r#"
        [terminal]
        error-on-warning = false
        "#,
        ValueSource::Cli,
    )?)?;

    assert_snapshot!(
        case.render_diagnostics(&case.db().check_file(foo)),
        @"foo.py:1:5: warning[division-by-zero] Cannot divide object of type `Literal[10]` by zero"
    );

    Ok(())
}

#[test]
fn changes_to_config_file_override() -> anyhow::Result<()> {
    let mut case = setup(|context: &mut SetupContext| {
        std::fs::write(
            context.join_project_path("pyproject.toml").as_std_path(),
            r#"
            [project]
            name = "test"
            "#,
        )?;

        std::fs::write(
            context.join_project_path("foo.py").as_std_path(),
            "a = 10 / 0",
        )?;

        std::fs::write(
            context.join_project_path("ty-override.toml").as_std_path(),
            r#"
            [rules]
            division-by-zero = "ignore"
            "#,
        )?;
        context.set_config_file_override("ty-override.toml");

        Ok(())
    })?;

    let foo = case
        .system_file(case.project_path("foo.py"))
        .expect("foo.py to exist");
    assert_eq!(case.db().check_file(foo).as_slice(), &[]);

    // Enable division-by-zero in the explicitly specified configuration with warning severity
    update_file(
        case.project_path("ty-override.toml"),
        r#"
        [rules]
        division-by-zero = "warn"
        "#,
    )?;

    let changes = case.stop_watch(event_for_file("ty-override.toml"));

    case.apply_changes(&changes);

    assert_snapshot!(
        case.render_diagnostics(&case.db().check_file(foo)),
        @"foo.py:1:5: warning[division-by-zero] Cannot divide object of type `Literal[10]` by zero"
    );

    Ok(())
}

/// Tests that renaming a file from `lib.py` to `Lib.py` is correctly reflected.
///
/// This test currently fails on case-insensitive systems because `Files` is case-sensitive
/// but the `System::metadata` call isn't. This means that
/// ty considers both `Lib.py` and `lib.py` to exist when only `lib.py` does
///
/// The incoming change events then are no-ops because they don't change either file's
/// status nor does it update their last modified time (renaming a file doesn't bump it's
/// last modified timestamp).
///
/// Fixing this requires to either make `Files` case-insensitive and store the
/// real-case path (if it differs) on `File` or make `Files` use a
/// case-sensitive `System::metadata` call. This does open the question if all
/// `System` calls should be case sensitive. This would be the most consistent
/// but might be hard to pull off.
///
/// What the right solution is also depends on if ty itself should be case
/// sensitive or not. E.g. should `include="src"` be case sensitive on all systems
/// or only on case-sensitive systems?
///
/// Lastly, whatever solution we pick must also work well with VS Code which,
/// unfortunately ,doesn't propagate casing-only renames.
/// <https://github.com/rust-lang/rust-analyzer/issues/9581>
#[ignore]
#[test]
fn rename_files_casing_only() -> anyhow::Result<()> {
    let mut case = setup([("lib.py", "class Foo: ...")])?;

    assert!(
        resolve_module_confident(case.db(), &ModuleName::new_static("lib").unwrap()).is_some(),
        "Expected `lib` module to exist."
    );
    assert_eq!(
        resolve_module_confident(case.db(), &ModuleName::new_static("Lib").unwrap()),
        None,
        "Expected `Lib` module not to exist"
    );

    // On case-insensitive file systems, renaming a file to a different casing is a no-op.
    // Rename to a different name first.
    std::fs::rename(
        case.project_path("lib.py").as_std_path(),
        case.project_path("temp.py").as_std_path(),
    )
    .context("Failed to rename `lib.py` to `temp.py`")?;

    std::fs::rename(
        case.project_path("temp.py").as_std_path(),
        case.project_path("Lib.py").as_std_path(),
    )
    .context("Failed to rename `temp.py` to `Lib.py`")?;

    let changes = case.stop_watch(event_for_file("Lib.py"));
    case.apply_changes(&changes);

    // Resolving `lib` should now fail but `Lib` should now succeed
    assert_eq!(
        resolve_module_confident(case.db(), &ModuleName::new_static("lib").unwrap()),
        None,
        "Expected `lib` module to no longer exist."
    );

    assert!(
        resolve_module_confident(case.db(), &ModuleName::new_static("Lib").unwrap()).is_some(),
        "Expected `Lib` module to exist"
    );

    Ok(())
}

/// This tests that retrieving submodules from a module has its cache
/// appropriately invalidated after a file is created.
#[test]
fn submodule_cache_invalidation_created() -> anyhow::Result<()> {
    let mut case = setup([("lib.py", ""), ("bar/__init__.py", ""), ("bar/foo.py", "")])?;

    assert_snapshot!(
        case.sorted_submodule_names("bar").join("\n"),
        @"bar.foo",
    );

    std::fs::write(case.project_path("bar/wazoo.py").as_std_path(), "")?;
    let changes = case.stop_watch(event_for_file("wazoo.py"));
    case.apply_changes(&changes);

    assert_snapshot!(
        case.sorted_submodule_names("bar").join("\n"),
        @"
    bar.foo
    bar.wazoo
    ",
    );

    Ok(())
}

/// This tests that retrieving submodules from a module has its cache
/// appropriately invalidated after a file is deleted.
#[test]
fn submodule_cache_invalidation_deleted() -> anyhow::Result<()> {
    let mut case = setup([
        ("lib.py", ""),
        ("bar/__init__.py", ""),
        ("bar/foo.py", ""),
        ("bar/wazoo.py", ""),
    ])?;

    assert_snapshot!(
        case.sorted_submodule_names("bar").join("\n"),
        @"
    bar.foo
    bar.wazoo
    ",
    );

    std::fs::remove_file(case.project_path("bar/wazoo.py").as_std_path())?;
    let changes = case.stop_watch(event_for_file("wazoo.py"));
    case.apply_changes(&changes);

    assert_snapshot!(
        case.sorted_submodule_names("bar").join("\n"),
        @"bar.foo",
    );

    Ok(())
}

/// This tests that retrieving submodules from a module has its cache
/// appropriately invalidated after a file is created and then deleted.
#[test]
fn submodule_cache_invalidation_created_then_deleted() -> anyhow::Result<()> {
    let mut case = setup([("lib.py", ""), ("bar/__init__.py", ""), ("bar/foo.py", "")])?;

    assert_snapshot!(
        case.sorted_submodule_names("bar").join("\n"),
        @"bar.foo",
    );

    std::fs::write(case.project_path("bar/wazoo.py").as_std_path(), "")?;
    let changes = case.take_watch_changes(event_for_file("wazoo.py"));
    case.apply_changes(&changes);

    std::fs::remove_file(case.project_path("bar/wazoo.py").as_std_path())?;
    let changes = case.stop_watch(event_for_file("wazoo.py"));
    case.apply_changes(&changes);

    assert_snapshot!(
        case.sorted_submodule_names("bar").join("\n"),
        @"bar.foo",
    );

    Ok(())
}

/// This tests that retrieving submodules from a module has its cache
/// appropriately invalidated after a file is created *after* a project
/// configuration change.
#[test]
fn submodule_cache_invalidation_after_pyproject_created() -> anyhow::Result<()> {
    let mut case = setup([("lib.py", ""), ("bar/__init__.py", ""), ("bar/foo.py", "")])?;

    assert_snapshot!(
        case.sorted_submodule_names("bar").join("\n"),
        @"bar.foo",
    );

    case.update_options(Options::default())?;

    std::fs::write(case.project_path("bar/wazoo.py").as_std_path(), "")?;
    let changes = case.take_watch_changes(event_for_file("wazoo.py"));
    case.apply_changes(&changes);

    assert_snapshot!(
        case.sorted_submodule_names("bar").join("\n"),
        @"
    bar.foo
    bar.wazoo
    ",
    );

    Ok(())
}

#[cfg(feature = "test-uv")]
mod uv_metadata {
    use std::time::Duration;

    use anyhow::Context;
    use insta::assert_snapshot;
    use ruff_db::Db as _;
    use ruff_db::files::File;
    use ruff_db::system::{Command, System, SystemPath};
    use ty_module_resolver::system_module_search_paths;
    use ty_project::{Db, ScriptEnvironmentAvailability, UseUv, UvSyncChanges, uv_test_env_vars};
    use ty_python_semantic::Db as _;
    use ty_static::EnvVars;

    use super::{
        ChangeEvent, Setup, SetupContext, TestCase, event_for_file, setup_with_system, update_file,
        write_file,
    };

    const MANIFEST: &str = r#"
    [project]
    name = "example"
    version = "0.1.0"
    requires-python = ">=3.8"
    "#;

    #[test]
    fn project_manager_reloads_on_configuration_changes() -> anyhow::Result<()> {
        let mut case = setup_with_system(
            [
                ("pyproject.toml", MANIFEST),
                ("ty.toml", "project-manager.project = 'none'"),
                ("main.py", "value = 1"),
            ],
            |system| system.set_env_var(EnvVars::UV, "missing-ty-project-uv"),
        )?;
        assert_eq!(case.db().check().as_slice(), &[]);

        update_file_and_wait_for_uv_sync(&mut case, "ty.toml", "project-manager.project = 'uv'")?;
        let diagnostics = case.db().check();
        assert_eq!(diagnostics.len(), 1);
        assert_eq!(diagnostics[0].id().as_str(), "project-manager");

        update_file_and_wait_for_uv_sync(&mut case, "ty.toml", "project-manager.project = 'none'")?;
        assert_eq!(case.db().check().as_slice(), &[]);
        Ok(())
    }

    #[test]
    fn project_refresh_applies_settings_despite_uv_errors() -> anyhow::Result<()> {
        let mut case = setup_uv(
            UseUv::On,
            &[
                ("pyproject.toml", MANIFEST),
                ("main.py", "value: int = 'wrong'\n"),
            ],
        )?;
        let project = case.db().project();
        let program_settings = project.program_settings(case.db()).clone();
        assert_snapshot!(
            case.render_diagnostics(&case.db().check()),
            @r#"main.py:1:14: error[invalid-assignment] Object of type `Literal["wrong"]` is not assignable to `int`"#
        );

        // uv rejects this setting, but ty must still apply its rule configuration.
        update_file_and_wait_for_uv_sync(
            &mut case,
            "pyproject.toml",
            r#"
            [project]
            name = "example"
            version = "0.1.0"
            requires-python = ">=3.8"

            [tool.uv]
            package = "invalid"

            [tool.ty.rules]
            invalid-assignment = "ignore"
            "#,
        )?;
        let diagnostics = case.db().check();
        assert_snapshot!(
            case.render_diagnostics(&diagnostics),
            @"pyproject.toml: warning[project-manager] Failed to load project metadata from uv: Failed to parse: pyproject.toml"
        );
        assert_eq!(project.program_settings(case.db()), &program_settings);

        // If ordinary discovery also fails, keep the last applied settings and warning.
        update_file_and_wait_for_uv_sync(&mut case, "pyproject.toml", "[project\n")?;
        assert_eq!(case.db().check(), diagnostics);

        update_file_and_wait_for_uv_sync(
            &mut case,
            "pyproject.toml",
            r#"
            [project]
            name = "example"
            version = "0.1.0"
            requires-python = ">=3.8"

            [tool.ty.rules]
            invalid-assignment = "ignore"
            "#,
        )?;
        assert_eq!(case.db().check().as_slice(), &[]);
        Ok(())
    }

    /// A creation event for `pyproject.toml` must retry uv discovery and clear its initial
    /// error, even when `--config-file` bypasses ty's normal configuration discovery.
    #[test]
    fn creating_pyproject_toml_with_config_override_clears_uv_error() -> anyhow::Result<()> {
        let mut case = setup_uv_with_system(UseUv::On, |context: &mut SetupContext| {
            context.write_project_file("main.py", "value = 1\n")?;
            // With --config-file, ty ignores pyproject.toml for configuration, but uv still needs it.
            context.write_project_file("ty-override.toml", "")?;
            context.set_config_file_override("ty-override.toml");
            // Create the environment first so adding the manifest is enough for metadata to load.
            run_uv_with_system(
                context.system(),
                context.project_path(),
                &["venv", "--offline"],
            )
        })?;
        let diagnostics = case.db().check();
        assert_snapshot!(
            case.render_diagnostics(&diagnostics),
            @"warning[project-manager] Failed to load project metadata from uv: No `pyproject.toml` found in current directory or any parent directory"
        );

        std::fs::write(case.project_path("pyproject.toml").as_std_path(), MANIFEST)?;
        let events = case.take_watch_changes(event_for_file("pyproject.toml"));
        apply_changes_and_synchronize_project(&mut case, &events)?;
        assert_eq!(case.db().check().as_slice(), &[]);
        Ok(())
    }

    /// A change event for the member's `pyproject.toml` after removing `[tool.ty]` makes ty
    /// use the enclosing workspace as its root, bringing `workspace.py` into the checked files.
    ///
    /// ```text
    /// <temp_dir>/                 # uv workspace root
    /// |-- pyproject.toml          # members = ["project"]
    /// |-- workspace.py            # contains an invalid assignment
    /// `-- project/                # initial ty project root
    ///     `-- pyproject.toml      # contains [tool.ty]
    /// ```
    #[test]
    fn removing_tool_ty_section_checks_workspace_files() -> anyhow::Result<()> {
        let mut case = setup_uv(
            UseUv::On,
            &[
                (
                    "../pyproject.toml",
                    r#"
                    [tool.uv.workspace]
                    members = ["project"]
                    "#,
                ),
                (
                    "pyproject.toml",
                    r#"
                    [project]
                    name = "example"
                    version = "0.1.0"
                    requires-python = ">=3.8"

                    [tool.ty]
                    "#,
                ),
                ("../workspace.py", "value: int = 'wrong'\n"),
            ],
        )?;
        assert_eq!(
            case.db().project().root(case.db()),
            case.root_path().join("project").as_path()
        );
        assert_eq!(case.db().check().as_slice(), &[]);

        // Removing the member's ty configuration lets ty use the enclosing workspace as its root.
        update_file_and_wait_for_uv_sync(&mut case, "pyproject.toml", MANIFEST)?;
        assert_eq!(case.db().project().root(case.db()), case.root_path());
        assert_snapshot!(
            case.render_diagnostics(&case.db().check()),
            @r#"<temp_dir>/workspace.py:1:14: error[invalid-assignment] Object of type `Literal["wrong"]` is not assignable to `int`"#
        );
        Ok(())
    }

    /// Turn `project/member` into a workspace member before starting the watcher, then run
    /// `uv lock`. The resulting change events for `uv.lock`, outside ty's root, must make ty
    /// recognize that the new member imports `example` without declaring a dependency on it.
    ///
    /// ```text
    /// <temp_dir>/                 # uv workspace root
    /// |-- pyproject.toml          # initially lists only "project"
    /// |-- uv.lock                 # updated by uv lock
    /// `-- project/                # ty project root, fixed by ty.toml
    ///     |-- ty.toml
    ///     |-- pyproject.toml      # package "example"
    ///     |-- src/example/__init__.py
    ///     `-- member/
    ///         |-- main.py         # imports example
    ///         `-- pyproject.toml  # added during the test
    /// ```
    #[test]
    fn updating_workspace_lockfile_outside_project_checks_new_member_dependencies()
    -> anyhow::Result<()> {
        let mut case = setup_uv_with(
            UseUv::On,
            &[
                (
                    "../pyproject.toml",
                    r#"
                    [tool.uv.workspace]
                    members = ["project"]
                    "#,
                ),
                (
                    "pyproject.toml",
                    r#"
                    [project]
                    name = "example"
                    version = "0.1.0"
                    requires-python = ">=3.8"

                    [build-system]
                    requires = ["uv_build"]
                    build-backend = "uv_build"
                    "#,
                ),
                ("src/example/__init__.py", ""),
                ("member/main.py", "import example\n"),
                (
                    "ty.toml",
                    r#"
                    [rules]
                    missing-direct-dependency = "warn"
                    "#,
                ),
            ],
            |context| {
                context.set_watch(false);
                Ok(())
            },
        )?;
        // The member's ty.toml keeps the workspace lockfile outside ty's project root.
        assert_eq!(
            case.db().project().root(case.db()),
            case.root_path().join("project").as_path()
        );

        assert_eq!(case.db().check().as_slice(), &[]);

        // Turn the existing directory into a member with its own dependency declarations.
        // Its import now needs a dependency on `example`, which was previously its own package.
        std::fs::write(
            case.project_path("member/pyproject.toml"),
            r#"
            [project]
            name = "member"
            version = "0.1.0"
            "#,
        )?;
        update_file(
            case.root_path().join("pyproject.toml"),
            r#"
            [tool.uv.workspace]
            members = ["project", "project/member"]
            "#,
        )?;
        assert_eq!(case.db().check().as_slice(), &[]);

        // Observe uv's lockfile update without recording the preparatory manifest changes.
        case.start_watching()?;
        run_uv(&case, &["lock", "--offline"])?;
        let changed = case.take_watch_changes(event_for_file("uv.lock"));
        apply_changes_and_synchronize_project(&mut case, &changed)?;
        assert_snapshot!(
            case.render_diagnostics(&case.db().check()),
            @"member/main.py:1:8: warning[missing-direct-dependency] Import of `example` requires a direct dependency on `example`"
        );
        Ok(())
    }

    /// A change event for the nested member's `pyproject.toml` must refresh uv metadata,
    /// even though that manifest does not configure ty. Removing its dependency makes the
    /// unchanged import warn.
    ///
    /// ```text
    /// project/                    # ty project and uv workspace root
    /// |-- ty.toml                 # enables missing-direct-dependency
    /// |-- pyproject.toml          # package "example", members = ["member"]
    /// |-- src/example/__init__.py
    /// `-- member/
    ///     |-- pyproject.toml      # declares the dependency removed by the test
    ///     `-- main.py             # imports example
    /// ```
    #[test]
    fn removing_dependency_from_nested_pyproject_toml_reports_missing_dependency()
    -> anyhow::Result<()> {
        let mut case = setup_uv(
            UseUv::On,
            &[
                (
                    "pyproject.toml",
                    r#"
                    [project]
                    name = "example"
                    version = "0.1.0"
                    requires-python = ">=3.8"

                    [build-system]
                    requires = ["uv_build"]
                    build-backend = "uv_build"

                    [tool.uv.workspace]
                    members = ["member"]
                    "#,
                ),
                ("src/example/__init__.py", ""),
                (
                    "member/pyproject.toml",
                    r#"
                    [project]
                    name = "member"
                    version = "0.1.0"
                    dependencies = ["example"]

                    [tool.uv.sources]
                    example = { workspace = true }
                    "#,
                ),
                ("member/main.py", "import example\n"),
                (
                    "ty.toml",
                    r#"
                    [rules]
                    missing-direct-dependency = "warn"
                    "#,
                ),
            ],
        )?;
        assert_eq!(case.db().check().as_slice(), &[]);

        // This nested manifest is not ty configuration. Refresh uv metadata to notice that
        // the member no longer declares the package imported by its unchanged Python file.
        update_file_and_wait_for_uv_sync(
            &mut case,
            "member/pyproject.toml",
            r#"
            [project]
            name = "member"
            version = "0.1.0"
            "#,
        )?;
        assert_snapshot!(
            case.render_diagnostics(&case.db().check()),
            @"member/main.py:1:8: warning[missing-direct-dependency] Import of `example` requires a direct dependency on `example`"
        );
        Ok(())
    }

    /// Moving a Python file out of the project clears its diagnostic without refreshing uv
    /// metadata, even when the file is edited immediately before the move.
    #[test]
    fn editing_then_moving_a_file_out_does_not_request_uv_metadata() -> anyhow::Result<()> {
        let mut case = setup_uv(
            UseUv::On,
            &[
                ("pyproject.toml", MANIFEST),
                ("module.py", "x: int = 'invalid'"),
            ],
        )?;
        assert_snapshot!(
            case.render_diagnostics(&case.db().check()),
            @r#"module.py:1:10: error[invalid-assignment] Object of type `Literal["invalid"]` is not assignable to `int`"#
        );

        // Keep the assignment invalid so the diagnostic only clears when the file is removed.
        update_file(case.project_path("module.py"), "x: int = 'still invalid'\n")?;
        std::fs::rename(
            case.project_path("module.py"),
            case.root_path().join("module.py"),
        )?;
        // Wait for the move; the preceding edit alone is not enough to clear the diagnostic.
        let changes = case.stop_watch(|event: &ChangeEvent| {
            event.is_deleted() && event.file_name() == Some("module.py")
        });
        assert!(
            case.apply_changes(&changes).project_sync_path().is_none(),
            "{changes:?}"
        );
        assert_eq!(case.db().check().as_slice(), &[]);
        Ok(())
    }

    /// Creating a package directory inside a dependency's source directory does not refresh
    /// uv metadata when that directory is outside `src.include`.
    ///
    /// ```text
    /// <temp_dir>/
    /// |-- project/                # ty project and uv workspace root
    /// |   |-- pyproject.toml
    /// |   |-- ty.toml             # includes src; adds ../dependency/src as a search path
    /// |   `-- src/main.py
    /// `-- dependency/src/         # module search path
    ///     `-- package/            # created during the test
    /// ```
    #[test]
    fn creating_directory_in_excluded_search_path_does_not_request_uv_metadata()
    -> anyhow::Result<()> {
        let mut case = setup_uv(
            UseUv::On,
            &[
                ("pyproject.toml", MANIFEST),
                (
                    "ty.toml",
                    r#"
                    [environment]
                    extra-paths = ["../dependency/src"]

                    [src]
                    include = ["src"]
                    "#,
                ),
                ("src/main.py", ""),
                ("../dependency/src/.keep", ""),
            ],
        )?;

        // Changes within a search path outside `src.include` do not affect dependency projects.
        std::fs::create_dir(case.root_path().join("dependency/src/package"))?;
        let created = case.take_watch_changes(event_for_file("package"));
        assert!(case.apply_changes(&created).project_sync_path().is_none());
        Ok(())
    }

    /// The library member is outside ty's `src.include`, but its source directory is a
    /// search path. Removing it produces deletion events for directories and their contents;
    /// processing that batch must refresh uv metadata and report the broken dependency.
    ///
    /// ```text
    /// <temp_dir>/                 # uv workspace root
    /// |-- pyproject.toml          # members = ["project", "packages/*"]
    /// |-- project/                # ty project root
    /// |   |-- pyproject.toml      # depends on the workspace member "library"
    /// |   |-- ty.toml             # includes src; adds ../packages/library/src as a search path
    /// |   `-- src/main.py
    /// `-- packages/library/       # deleted during the test
    ///     |-- pyproject.toml
    ///     `-- src/library/__init__.py
    /// ```
    #[test]
    fn deleting_excluded_workspace_dependency_reports_uv_error() -> anyhow::Result<()> {
        let mut case = setup_uv(
            UseUv::On,
            &[
                (
                    "../pyproject.toml",
                    r#"
                    [tool.uv.workspace]
                    members = ["project", "packages/*"]
                    "#,
                ),
                (
                    "pyproject.toml",
                    r#"
                    [project]
                    name = "example"
                    version = "0.1.0"
                    requires-python = ">=3.8"
                    dependencies = ["library"]

                    [tool.uv.sources]
                    library = { workspace = true }
                    "#,
                ),
                (
                    "ty.toml",
                    r#"
                    [environment]
                    extra-paths = ["../packages/library/src"]

                    [src]
                    include = ["src"]
                    "#,
                ),
                ("src/main.py", ""),
                (
                    "../packages/library/pyproject.toml",
                    r#"
                    [project]
                    name = "library"
                    version = "0.1.0"

                    # Use uv's bundled backend so setup works offline with an empty cache.
                    [build-system]
                    requires = ["uv_build"]
                    build-backend = "uv_build"
                    "#,
                ),
                ("../packages/library/src/library/__init__.py", ""),
            ],
        )?;
        let library = case.root_path().join("packages/library");
        assert_eq!(case.db().check().as_slice(), &[]);

        // Although `src.include` excludes the member, its source directory is a search path,
        // so removing it must refresh uv metadata. Use deletion because on Windows the watch
        // on `library/src` holds a directory handle that prevents renaming `library`.
        std::fs::remove_dir_all(&library).context("Failed to delete the workspace dependency")?;
        let changes = case.take_watch_changes(|event: &ChangeEvent| {
            matches!(event, ChangeEvent::Deleted { path, .. } if path.starts_with(&library))
        });
        apply_changes_and_synchronize_project(&mut case, &changes)?;
        assert_snapshot!(
            case.render_diagnostics(&case.db().check()),
            @"<temp_dir>/pyproject.toml: warning[project-manager] Failed to load project metadata from uv: Failed to build `example @ file://<temp_dir>/project`"
        );
        Ok(())
    }

    /// Moving a missing member into the workspace clears the uv error, even when the member
    /// is outside the paths selected by `ty check src`.
    ///
    /// ```text
    /// <temp_dir>/
    /// |-- incoming/               # moved to project/package
    /// |   `-- pyproject.toml      # valid member manifest
    /// `-- project/                # ty project and uv workspace root
    ///     |-- pyproject.toml      # requires the member at package/, initially missing
    ///     |-- .venv/
    ///     `-- src/main.py         # src is the only path selected for checking
    /// ```
    #[test]
    fn moving_missing_member_into_workspace_outside_checked_paths_clears_uv_error()
    -> anyhow::Result<()> {
        let mut case = setup_uv_with_system(UseUv::On, |context: &mut SetupContext| {
            // Create the environment before declaring the member that is still missing.
            run_uv_with_system(
                context.system(),
                context.project_path(),
                &["venv", "--offline"],
            )?;
            context.write_project_file(
                "pyproject.toml",
                r#"
                [project]
                name = "example"
                version = "0.1.0"
                requires-python = ">=3.8"
                dependencies = ["member"]

                [tool.uv.sources]
                member = { workspace = true }

                [tool.uv.workspace]
                members = ["package"]
                "#,
            )?;
            context.write_project_file("src/main.py", "")?;
            context.write_project_file(
                "../incoming/pyproject.toml",
                r#"
                [project]
                name = "member"
                version = "0.1.0"

                [tool.uv]
                package = false
                "#,
            )?;
            // Restrict checked files, as with `ty check src`, without excluding workspace members.
            context.set_included_paths(vec![context.join_project_path("src")]);
            Ok(())
        })?;
        assert_snapshot!(
            case.render_diagnostics(&case.db().check()),
            @"pyproject.toml: warning[project-manager] Failed to load project metadata from uv: Failed to build `example @ file://<temp_dir>/project`"
        );

        // Move the complete member into place without editing either manifest.
        std::fs::rename(
            case.root_path().join("incoming"),
            case.project_path("package"),
        )?;
        let created = case.take_watch_changes(event_for_file("package"));
        apply_changes_and_synchronize_project(&mut case, &created)?;
        assert_eq!(case.db().check().as_slice(), &[]);
        Ok(())
    }

    /// Moving an explicitly listed member out of the workspace reports that uv cannot load
    /// the missing member.
    ///
    /// ```text
    /// <temp_dir>/
    /// `-- project/                # ty project and uv workspace root
    ///     |-- pyproject.toml      # requires the member at packages/member/
    ///     |-- .venv/
    ///     `-- packages/member/    # moved to <temp_dir>/member
    ///         `-- pyproject.toml  # valid member manifest
    /// ```
    #[test]
    fn moving_required_member_out_reports_uv_error() -> anyhow::Result<()> {
        let mut case = setup_uv(
            UseUv::On,
            &[
                (
                    "pyproject.toml",
                    r#"
                    [project]
                    name = "example"
                    version = "0.1.0"
                    requires-python = ">=3.8"
                    dependencies = ["member"]

                    [tool.uv.sources]
                    member = { workspace = true }

                    [tool.uv.workspace]
                    members = ["packages/member"]
                    "#,
                ),
                (
                    "packages/member/pyproject.toml",
                    r#"
                    [project]
                    name = "member"
                    version = "0.1.0"

                    [tool.uv]
                    package = false
                    "#,
                ),
            ],
        )?;
        assert_eq!(case.db().check().as_slice(), &[]);

        // The workspace still requires this member after its directory is moved away.
        std::fs::rename(
            case.project_path("packages/member"),
            case.root_path().join("member"),
        )?;
        let deleted = case.take_watch_changes(event_for_file("member"));
        apply_changes_and_synchronize_project(&mut case, &deleted)?;
        assert_snapshot!(
            case.render_diagnostics(&case.db().check()),
            @"pyproject.toml: warning[project-manager] Failed to load project metadata from uv: Failed to build `example @ file://<temp_dir>/project`"
        );
        Ok(())
    }

    /// Creating `.python-version` refreshes workspace membership to include a newly added member.
    #[test]
    fn creating_python_version_file_refreshes_workspace_members() -> anyhow::Result<()> {
        let mut case = setup_uv_with(
            UseUv::On,
            &[("pyproject.toml", MANIFEST), ("main.py", "")],
            |context| {
                context.set_watch(false);
                Ok(())
            },
        )?;
        let file = case.system_file(case.project_path("main.py"))?;
        let project_root = case.project_path("");
        let member = case.project_path("member");
        assert_eq!(
            case.db()
                .dependency_metadata(file)
                .context("missing uv metadata")?
                .projects
                .len(),
            1
        );

        // Leave a valid member out of the cached metadata before starting the watcher.
        // Changing `.python-version` need not change an existing venv; the new member makes
        // the refresh observable instead.
        write_file(
            member.join("pyproject.toml"),
            r#"
            [project]
            name = "member"
            version = "0.1.0"
            "#,
        )?;
        update_file(
            case.project_path("pyproject.toml"),
            r#"
            [project]
            name = "example"
            version = "0.1.0"
            requires-python = ">=3.8"

            [tool.uv.workspace]
            members = ["member"]
            "#,
        )?;
        case.start_watching()?;

        // Accept the existing Python 3 interpreter so the test needs no additional installation.
        std::fs::write(case.project_path(".python-version"), "3\n")?;
        let events = case.take_watch_changes(event_for_file(".python-version"));
        apply_changes_and_synchronize_project(&mut case, &events)?;
        assert_eq!(
            case.db()
                .dependency_metadata(file)
                .context("missing uv metadata")?
                .projects
                .iter()
                .map(|project| project.path.as_path())
                .collect::<Vec<_>>(),
            [project_root.as_path(), member.as_path()]
        );
        Ok(())
    }

    /// Creating `uv.toml` refreshes workspace membership to include a newly added member.
    #[test]
    fn creating_uv_toml_refreshes_workspace_members() -> anyhow::Result<()> {
        let mut case = setup_uv_with(
            UseUv::On,
            &[("pyproject.toml", MANIFEST), ("main.py", "")],
            |context| {
                context.set_watch(false);
                Ok(())
            },
        )?;
        let file = case.system_file(case.project_path("main.py"))?;
        let project_root = case.project_path("");
        let member = case.project_path("member");
        assert_eq!(
            case.db()
                .dependency_metadata(file)
                .context("missing uv metadata")?
                .projects
                .len(),
            1
        );

        // Leave metadata stale so observing the new member proves that the uv.toml event
        // caused a refresh. Prepare the manifests before starting the watcher.
        write_file(
            member.join("pyproject.toml"),
            r#"
            [project]
            name = "member"
            version = "0.1.0"
            "#,
        )?;
        update_file(
            case.project_path("pyproject.toml"),
            r#"
            [project]
            name = "example"
            version = "0.1.0"
            requires-python = ">=3.8"

            [tool.uv.workspace]
            members = ["member"]
            "#,
        )?;
        case.start_watching()?;

        std::fs::write(case.project_path("uv.toml"), "offline = true\n")?;
        let events = case.take_watch_changes(event_for_file("uv.toml"));
        apply_changes_and_synchronize_project(&mut case, &events)?;
        assert_eq!(
            case.db()
                .dependency_metadata(file)
                .context("missing uv metadata")?
                .projects
                .iter()
                .map(|project| project.path.as_path())
                .collect::<Vec<_>>(),
            [project_root.as_path(), member.as_path()]
        );
        Ok(())
    }

    /// `uv lock` creates `uv.lock`, but its creation event must not request metadata when
    /// ty's uv integration is disabled.
    #[test]
    fn creating_lockfile_does_not_request_uv_metadata_when_uv_is_disabled() -> anyhow::Result<()> {
        let mut case = setup_uv(UseUv::Off, &[("pyproject.toml", MANIFEST)])?;
        run_uv(&case, &["lock", "--offline"])?;

        let events = case.take_watch_changes(event_for_file("uv.lock"));
        assert!(case.apply_changes(&events).project_sync_path().is_none());
        Ok(())
    }

    /// Deleting the selected environment reports a missing-environment warning. Recreating
    /// it with `uv venv` clears that warning.
    #[test]
    fn recreating_selected_environment_clears_uv_error() -> anyhow::Result<()> {
        let mut case = setup_uv(UseUv::On, &[("pyproject.toml", MANIFEST)])?;
        assert_eq!(case.db().check().as_slice(), &[]);
        // Check the warning while the environment is missing, before recreating it.
        std::fs::remove_dir_all(case.project_path(".venv").as_std_path())?;

        let deleted = case.take_watch_changes(event_for_file(".venv"));
        apply_changes_and_synchronize_project(&mut case, &deleted)?;
        let diagnostics = case.db().check();
        assert_snapshot!(
            case.render_diagnostics(&diagnostics),
            @"pyproject.toml: warning[project-manager] Failed to load uv dependency metadata: uv did not provide a Python environment"
        );

        run_uv(&case, &["venv", "--offline"])?;
        let created = case.take_watch_changes(event_for_file(".venv"));
        apply_changes_and_synchronize_project(&mut case, &created)?;
        assert_eq!(case.db().check().as_slice(), &[]);
        Ok(())
    }

    /// Installing the dependency clears the import error without changing the manifest or lockfile.
    #[test]
    fn uv_pip_install_clears_import_not_found() -> anyhow::Result<()> {
        let mut case = setup_uv(
            UseUv::On,
            &[
                (
                    "pyproject.toml",
                    r#"
                    [project]
                    name = "example"
                    version = "0.1.0"
                    requires-python = ">=3.8"

                    [project.optional-dependencies]
                    extra = ["dependency"]

                    [tool.uv.sources]
                    dependency = { path = "../dependency" }
                    "#,
                ),
                ("main.py", "import dependency\n"),
                (
                    "../dependency/pyproject.toml",
                    r#"
                    [project]
                    name = "dependency"
                    version = "0.1.0"

                    [build-system]
                    requires = ["uv_build"]
                    build-backend = "uv_build"
                    "#,
                ),
                ("../dependency/src/dependency/__init__.py", ""),
            ],
        )?;
        // The optional dependency is resolved but not installed by setup's `uv sync`.
        assert_snapshot!(case.render_diagnostics(&case.db().check()), @"
        main.py:1:8: error[import-not-found] Cannot resolve imported module `dependency`
        ");

        // Installing a local package changes the environment without editing the project's
        // manifest or lockfile. uv's bundled build backend keeps the test offline.
        run_uv(&case, &["pip", "install", "--offline", "../dependency"])?;
        let created = case.take_watch_changes(event_for_file("dependency-0.1.0.dist-info"));
        apply_changes_and_synchronize_project(&mut case, &created)?;
        assert_eq!(case.db().check().as_slice(), &[]);
        Ok(())
    }

    /// Uninstalling the dependency makes the import fail without changing the manifest or lockfile.
    #[test]
    fn uv_pip_uninstall_reports_import_not_found() -> anyhow::Result<()> {
        let mut case = setup_uv(
            UseUv::On,
            &[
                (
                    "pyproject.toml",
                    r#"
                    [project]
                    name = "example"
                    version = "0.1.0"
                    requires-python = ">=3.8"
                    dependencies = ["dependency"]

                    [tool.uv.sources]
                    dependency = { path = "../dependency" }
                    "#,
                ),
                ("main.py", "import dependency\n"),
                (
                    "../dependency/pyproject.toml",
                    r#"
                    [project]
                    name = "dependency"
                    version = "0.1.0"

                    [build-system]
                    requires = ["uv_build"]
                    build-backend = "uv_build"
                    "#,
                ),
                ("../dependency/src/dependency/__init__.py", ""),
            ],
        )?;
        assert_eq!(case.db().check().as_slice(), &[]);

        // Setup installs the dependency before watching starts. Uninstalling it removes its
        // `.dist-info` directory without changing the project's manifest or lockfile.
        run_uv(&case, &["pip", "uninstall", "--offline", "dependency"])?;
        let deleted = case.take_watch_changes(event_for_file("dependency-0.1.0.dist-info"));
        apply_changes_and_synchronize_project(&mut case, &deleted)?;
        assert_snapshot!(case.render_diagnostics(&case.db().check()), @"
        main.py:1:8: error[import-not-found] Cannot resolve imported module `dependency`
        ");
        Ok(())
    }

    #[test]
    fn unchanged_script_environment_is_reused_after_source_edits() -> anyhow::Result<()> {
        let mut case = setup_uv(
            UseUv::Scripts,
            &[(
                "script.py",
                r#"
                # /// script
                # requires-python = ">=3.12"
                # dependencies = []
                # ///
                value = 1
                "#,
            )],
        )?;

        assert_eq!(case.db().check().as_slice(), &[]);

        assert!(!update_and_synchronize_script(
            &mut case,
            r#"

            # /// script
            # requires-python = ">=3.12"
            # dependencies = []
            # ///
            value = 2
            "#,
        )?);

        assert_eq!(case.db().check().as_slice(), &[]);

        Ok(())
    }

    #[test]
    fn metadata_changes_resynchronize_the_script_environment() -> anyhow::Result<()> {
        let mut case = setup_uv(
            UseUv::Scripts,
            &[(
                "script.py",
                r#"
                # /// script
                # requires-python = ">=3.12"
                # dependencies = []
                # ///
                from attrs import define
                "#,
            )],
        )?;

        assert_snapshot!(
            case.render_diagnostics(&case.db().check()),
            @"script.py:6:6: error[import-not-found] Cannot resolve imported module `attrs`"
        );

        update_and_synchronize_script(
            &mut case,
            r#"
            # /// script
            # requires-python = ">=3.12"
            # dependencies = ["attrs==25.4.0"]
            # ///
            from attrs import define
            "#,
        )?;

        // Apply the package creation reported by the watcher after uv finishes writing it.
        let changes = case.stop_watch(|event: &ChangeEvent| {
            matches!(event, ChangeEvent::Created { path, .. }
                if path.file_name() == Some("attrs")
                    && path.parent().is_some_and(|parent| parent.file_name() == Some("site-packages")))
        });
        case.apply_changes(&changes);

        assert_eq!(case.db().check().as_slice(), &[]);

        Ok(())
    }

    #[test]
    fn ordinary_files_becoming_scripts_initialize_their_environments() -> anyhow::Result<()> {
        let mut case = setup_uv(
            UseUv::Scripts,
            &[("script.py", "from attrs import define\n")],
        )?;

        assert_snapshot!(
            case.render_diagnostics(&case.db().check()),
            @"script.py:1:6: error[import-not-found] Cannot resolve imported module `attrs`"
        );

        update_and_synchronize_script(
            &mut case,
            r#"
            # /// script
            # requires-python = ">=3.12"
            # dependencies = ["attrs==25.4.0"]
            # ///
            from attrs import define
            "#,
        )?;
        assert_eq!(case.db().check().as_slice(), &[]);

        Ok(())
    }

    #[test]
    fn corrected_script_dependencies_replace_initialization_errors() -> anyhow::Result<()> {
        let mut case = setup_uv(
            UseUv::Scripts,
            &[(
                "script.py",
                r#"
                # /// script
                # requires-python = ">=3.12"
                # dependencies = ["not a valid requirement ???"]
                # ///
                value = 1
                "#,
            )],
        )?;

        assert_snapshot!(
            case.render_diagnostics(&case.db().check()),
            @"script.py:2:1: error[project-manager] Setting up the Python environment with uv failed: TOML parse error at line 2, column 17"
        );

        update_and_synchronize_script(
            &mut case,
            r#"
            # /// script
            # requires-python = ">=3.12"
            # dependencies = ["attrs==25.4.0"]
            # ///
            from attrs import define
            "#,
        )?;

        assert_eq!(case.db().check().as_slice(), &[]);

        Ok(())
    }

    #[test]
    fn script_pth_adds_watched_search_path() -> anyhow::Result<()> {
        let mut case = setup_uv(
            UseUv::Scripts,
            &[
                (
                    "script.py",
                    r#"
                    # /// script
                    # dependencies = []
                    # requires-python = ">=3.12"
                    # ///
                    from dependency import value
                    result: int = value
                    "#,
                ),
                ("../dependencies/dependency.py", "value = 1"),
            ],
        )?;
        let db = case.db();
        let script = case.system_file(case.project_path("script.py"))?;
        let environment = db.program_file(script).program(db).resolver_environment(db);
        let site_packages = system_module_search_paths(db, environment)
            .find(|path| path.file_name() == Some("site-packages"))
            .context("script environment has no site-packages")?
            .to_path_buf();
        let pth = site_packages.join("dependency.pth");
        assert_snapshot!(
            case.render_diagnostics(&case.db().check()),
            @"script.py:6:6: error[import-not-found] Cannot resolve imported module `dependency`"
        );

        let dependencies = case.root_path().join("dependencies");
        std::fs::write(pth.as_std_path(), dependencies.as_str())?;
        let changes = case.take_watch_changes(event_for_file("dependency.pth"));
        case.apply_changes(&changes);

        assert_eq!(case.db().check().as_slice(), &[]);

        let dependency = dependencies.join("dependency.py");
        update_file(&dependency, "value = 'wrong'")?;
        let changes = case.stop_watch(event_for_file("dependency.py"));
        case.apply_changes(&changes);
        assert_snapshot!(
            case.render_diagnostics(&case.db().check()),
            @r#"script.py:7:15: error[invalid-assignment] Object of type `Literal["wrong"]` is not assignable to `int`"#
        );
        Ok(())
    }

    /// Runs uv in the test's project directory with its configured executable and environment.
    fn run_uv(case: &TestCase, args: &[&str]) -> anyhow::Result<()> {
        run_uv_with_system(case.db().system(), &case.project_path(""), args)
    }

    /// Runs uv in `directory` with the system's configured executable and environment.
    /// Returns an error if uv fails.
    fn run_uv_with_system(
        system: &dyn System,
        directory: &SystemPath,
        args: &[&str],
    ) -> anyhow::Result<()> {
        let mut command = Command::new(system.env_var(EnvVars::UV)?);
        command.current_dir(directory).args(args.iter().copied());
        let output = system.run_command(command)?;
        anyhow::ensure!(
            output.status.success(),
            "uv {args:?} failed: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        Ok(())
    }

    /// Writes the fixture files and creates a watched project with the selected uv mode.
    /// Installs project dependencies for `UseUv::On` and synchronizes discovered scripts.
    fn setup_uv(use_uv: UseUv, files: &[(&str, &str)]) -> anyhow::Result<TestCase> {
        setup_uv_with(use_uv, files, |_| Ok(()))
    }

    /// Like [`setup_uv`], but calls `prepare` after writing the files and before running uv.
    fn setup_uv_with(
        use_uv: UseUv,
        files: &[(&str, &str)],
        prepare: impl FnOnce(&mut SetupContext) -> anyhow::Result<()>,
    ) -> anyhow::Result<TestCase> {
        let mut case = setup_uv_with_system(use_uv, |context: &mut SetupContext| {
            for (path, content) in files {
                context.write_project_file(path, content)?;
            }
            prepare(context)?;
            if use_uv == UseUv::On {
                run_uv_with_system(
                    context.system(),
                    context.project_path(),
                    &["sync", "--offline"],
                )?;
            }
            Ok(())
        })?;
        let scripts: Vec<_> = case.db().project().script_files(case.db()).iter().collect();
        synchronize_scripts(&mut case, &scripts)?;
        Ok(case)
    }

    /// Creates a project with the selected uv mode and test command environment.
    /// Lets the test control Python environment creation and synchronization.
    /// Installs snapshot filters for temporary paths and platform-specific uv output.
    fn setup_uv_with_system(use_uv: UseUv, setup_files: impl Setup) -> anyhow::Result<TestCase> {
        let mut case = setup_with_system(setup_files, |system| {
            // TestSystem disables executable lookup so tests don't discover the host's Python.
            // These tests require uv, so resolve it using the wrapped OS system.
            let uv = system
                .system()
                .which("uv")
                .expect("uv must be installed for uv file-watching tests");
            system.set_env_vars(uv_test_env_vars());
            system.set_env_var(
                EnvVars::TY_UV,
                match use_uv {
                    UseUv::Off => "0",
                    UseUv::Scripts => "scripts",
                    UseUv::On => "1",
                },
            );
            system.set_env_var(EnvVars::UV, uv.as_str());
        })?;

        let mut settings = insta::Settings::clone_current();
        // File URLs use forward slashes and include a slash before Windows drive letters.
        settings.add_filter(
            &format!(
                "file:///?{}",
                regex::escape(&case.root_path().as_str().replace('\\', "/"))
            ),
            "file://<temp_dir>",
        );
        settings.add_filter(&regex::escape(case.root_path().as_str()), "<temp_dir>");
        settings.add_filter(r#"\\(\w\w|\s|\.|")"#, "/$1");
        settings.add_filter(r"exit code: (\d+)", "exit status: $1");
        case.snapshot_settings = Some(settings.bind_to_scope());
        Ok(case)
    }

    /// Updates an existing file, waits for its watcher event, and completes any resulting
    /// uv project synchronization.
    /// Relative paths are resolved against the current project root.
    fn update_file_and_wait_for_uv_sync(
        case: &mut TestCase,
        path: impl AsRef<SystemPath>,
        source: &str,
    ) -> anyhow::Result<()> {
        let path = case.project_path(path);
        update_file(&path, source)?;
        let file_name = path.file_name().context("Expected a file name")?;
        let changes = case.take_watch_changes(event_for_file(file_name));
        apply_changes_and_synchronize_project(case, &changes)
    }

    /// Applies watcher events, requests any resulting uv project refresh, and waits for
    /// pending uv synchronizations to finish.
    fn apply_changes_and_synchronize_project(
        case: &mut TestCase,
        changes: &[ChangeEvent],
    ) -> anyhow::Result<()> {
        let changes = case.apply_changes(changes);

        if let Some(project_path) = changes.project_sync_path() {
            case.db()
                .uv_environments()
                .request_project_sync(case.db(), project_path, &|_, _| None);
        }

        wait_for_synchronizations(case)?;
        Ok(())
    }

    fn update_and_synchronize_script(case: &mut TestCase, source: &str) -> anyhow::Result<bool> {
        update_file(case.project_path("script.py"), source)?;
        let changes = case.take_watch_changes(event_for_file("script.py"));
        let changes = case.apply_changes(&changes);
        let scripts = changes.scripts_to_synchronize(case.db());
        let changes = synchronize_scripts(case, &scripts)?;
        Ok(!changes.scripts.is_empty())
    }

    fn synchronize_scripts(case: &mut TestCase, scripts: &[File]) -> anyhow::Result<UvSyncChanges> {
        let environments = case.db().uv_environments().clone();
        for &file in scripts {
            environments.request_sync(
                &mut case.db,
                file,
                ScriptEnvironmentAvailability::Pending,
                &|_, _| None,
            );
        }

        wait_for_synchronizations(case)
    }

    fn wait_for_synchronizations(case: &mut TestCase) -> anyhow::Result<UvSyncChanges> {
        let environments = case.db().uv_environments().clone();
        let wakeups = environments.sync_wakeups();
        let mut changes = UvSyncChanges::default();
        while environments.has_pending_synchronizations() {
            wakeups
                .recv_timeout(Duration::from_secs(30))
                .context("uv synchronization did not finish")?;
            let completed = environments.poll_sync(&mut case.db);
            changes.scripts.extend(completed.scripts);
            changes.project = completed.project.or(changes.project);
        }

        if !changes.is_empty()
            && let Some(watcher) = &mut case.watcher
        {
            watcher.update(&mut case.db);
            assert!(!watcher.has_errored_paths());
        }

        Ok(changes)
    }
}
