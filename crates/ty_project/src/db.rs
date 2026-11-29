use std::fmt::Formatter;
use std::panic::RefUnwindSafe;
use std::sync::Arc;
use std::{cmp, fmt};

pub use self::changes::ChangeResult;
use crate::CollectReporter;
use crate::metadata::settings::file_settings;
use crate::script::Script;
use crate::uv::UvEnvironments;
use crate::{ProgressReporter, Project, ProjectMetadata};
use get_size2::StandardTracker;
use ruff_db::Db as SourceDb;
use ruff_db::diagnostic::Diagnostic;
use ruff_db::files::{File, Files};
use ruff_db::system::{DbWithWritableSystem, System, SystemPath, WritableSystem};
use ruff_db::vendored::VendoredFileSystem;
use salsa::{Database, Event, Setter};
use ty_module_resolver::system_module_search_paths;
use ty_python_core::ProgramFile;
use ty_python_core::program::{
    FallibleStrategy, MisconfigurationStrategy, Program, UseDefaultStrategy,
};
use ty_python_semantic::dependency::DependencyMetadata;
use ty_python_semantic::lint::{LintRegistry, RuleSelection};
use ty_python_semantic::{AnalysisSettings, Db as SemanticDb, PythonVersionWithSource};

mod changes;

#[salsa::db]
pub trait Db: SemanticDb {
    fn project(&self) -> Project;

    fn uv_environments(&self) -> &UvEnvironments;

    fn dyn_clone(&self) -> Box<dyn Db>;
}

/// Returns the program to use for `file`.
///
/// Scripts use their own program, and project files use the project program. For third-party files,
/// this chooses the most likely program.
fn program_file(db: &dyn Db, file: File) -> ProgramFile<'_> {
    if let Some(script) = Script::for_file(db, file) {
        return script.program(db).program_file(db, file);
    }

    let project = db.project();
    let project_program = project.program(db);
    let Some(path) = file.path(db).as_system_path() else {
        return project_program.program_file(db, file);
    };

    // Even if this file is excluded, `program_for_dependency` prefers the project's
    // search paths over any script's. Skip the glob checks for files under a source root.
    if project_program
        .search_paths(db)
        .first_party_roots()
        .any(|root| path.starts_with(root))
        || project.is_file_included(db, path).is_included()
    {
        return project_program.program_file(db, file);
    }

    program_for_dependency(db, path)
        .unwrap_or(project_program)
        .program_file(db, file)
}

fn program_for_dependency<'db>(db: &'db dyn Db, path: &SystemPath) -> Option<Program<'db>> {
    let project = db.project();
    let project_program = project.program(db);
    if system_module_search_paths(db, project_program.resolver_environment(db))
        .any(|search_path| path.starts_with(search_path))
    {
        return Some(project_program);
    }

    project
        .script_files(db)
        .iter()
        .filter_map(|script| Script::for_file(db, script))
        .map(|script| script.program(db))
        .find(|program| {
            system_module_search_paths(db, program.resolver_environment(db))
                .any(|search_path| path.starts_with(search_path))
        })
}

/// Tracked so that a change to the open-file set only invalidates queries
/// for files whose open state actually changed.
#[salsa::tracked(heap_size=ruff_memory_usage::heap_size, returns(copy))]
fn is_open_file_impl(db: &dyn Db, file: File) -> bool {
    db.project().open_files(db).contains(&file)
}

#[salsa::db]
#[derive(Clone)]
pub struct ProjectDatabase {
    // This handle must remain stable for the lifetime of the database.
    //
    // Many tracked queries branch on the untracked `db.project()` read before
    // consulting tracked `Project` fields. Replacing the handle during reload
    // therefore changes query behavior outside salsa's dependency graph and can
    // trigger stale results.
    //
    // Structural reloads must update the existing `Project` in place via salsa
    // setters instead of swapping in a freshly constructed handle.
    project: Option<Project>,
    files: Files,
    uv_environments: UvEnvironments,

    // IMPORTANT: Never return clones of `system` outside `ProjectDatabase` (only return references)
    // or the "trick" to get a mutable `Arc` in `Self::system_mut` is no longer guaranteed to work.
    system: Arc<dyn System + Send + Sync + RefUnwindSafe>,

    // IMPORTANT: This field must be the last because we use `trigger_cancellation` (drops all other storage references)
    // to drop all other references to the database, which gives us exclusive access to other `Arc`s stored on this db.
    // However, for this to work it's important that the `storage` is dropped AFTER any `Arc` that
    // we try to mutably borrow using `Arc::get_mut` (like `system`).
    storage: salsa::Storage<ProjectDatabase>,
}

impl ProjectDatabase {
    /// Creates a new database, returning an error if the project metadata is misconfigured.
    pub fn fallible<S>(project_metadata: ProjectMetadata, system: S) -> anyhow::Result<Self>
    where
        S: System + 'static + Send + Sync + RefUnwindSafe,
    {
        Self::new(project_metadata, system, &FallibleStrategy)
    }

    /// Creates a new database, substituting default values for any misconfigured settings.
    pub fn use_defaults<S>(project_metadata: ProjectMetadata, system: S) -> Self
    where
        S: System + 'static + Send + Sync + RefUnwindSafe,
    {
        let Ok(db) = Self::new(project_metadata, system, &UseDefaultStrategy);
        db
    }

    /// Permanently freezes the most heavily read inputs that are immutable during a one-shot check.
    ///
    /// This is intentionally not exhaustive. It includes the program, the most heavily
    /// read immutable [`Project`] inputs, and every field on files created after this call. Existing
    /// files retain their durability. This must not be used by incremental consumers or checks that
    /// apply fixes.
    ///
    /// Initial script synchronization only updates `ScriptEnvironment` inputs, which remain mutable.
    pub fn freeze(&mut self) {
        self.project().freeze(self);
        self.files.freeze();
    }

    /// Permanently marks the project as never having open files.
    pub fn freeze_open_files(&mut self) {
        let project = self.project();
        project.freeze_open_files(self);
    }

    /// Skips dropping cached Salsa data when the CLI is about to exit. The remaining fields
    /// drop normally so the uv worker pool receives its shutdown signal.
    pub fn forget_storage_on_exit(self) {
        std::mem::forget(self.storage);
    }

    fn new<S, Strategy: MisconfigurationStrategy>(
        project_metadata: ProjectMetadata,
        system: S,
        strategy: &Strategy,
    ) -> Result<Self, Strategy::Error<anyhow::Error>>
    where
        S: System + 'static + Send + Sync + RefUnwindSafe,
    {
        let mut db = Self {
            project: None,
            storage: salsa::Storage::new(if tracing::enabled!(tracing::Level::TRACE) {
                Some(Box::new({
                    move |event: Event| {
                        if matches!(event.kind, salsa::EventKind::WillCheckCancellation) {
                            return;
                        }

                        tracing::trace!("Salsa event: {event:?}");
                    }
                }))
            } else {
                None
            }),
            files: Files::default(),
            uv_environments: UvEnvironments::default(),
            system: Arc::new(system),
        };

        // TODO: Use the `program_settings` to compute the key for the database's persistent
        //   cache and load the cache if it exists.
        //   we may want to have a dedicated method for this?
        // Important: For persistent caching it's essential that we can compute the
        // cache key before loading the DB. Because of that, access to the `db` (other than system and vendored) is
        // strictly forbidden before resolving the `program_settings`.

        let merged_options = project_metadata.to_merged_options();

        let (program_settings, program_settings_diagnostics) = strategy
            .to_anyhow(merged_options.to_program_settings(db.system(), db.vendored(), strategy))?;

        // This must be called before `from_metadata`, or the `SearchPath` root
        // will take precedence over the `Project` root, resulting in
        // all project files having HIGH durability.
        project_metadata.try_add_project_root(&db);

        let (settings, mut settings_diagnostics) = strategy
            .map_err(merged_options.to_settings(&db, strategy), |error| {
                anyhow::anyhow!("{}", error.pretty(&db))
            })?;
        settings_diagnostics.extend(
            program_settings_diagnostics
                .into_iter()
                .map(|diagnostic| diagnostic.into_diagnostic(&db)),
        );

        db.project = Some(Project::from_metadata(
            &db,
            project_metadata,
            settings,
            program_settings,
            settings_diagnostics,
        ));

        Ok(db)
    }

    /// Checks the files in the project and its dependencies as per the project's check mode.
    ///
    /// Uses current settings and environments without starting or waiting for uv. Returns no
    /// diagnostics for a script while its initial environment synchronization is pending.
    ///
    /// Use [`set_check_mode`] to update the check mode.
    ///
    /// [`set_check_mode`]: ProjectDatabase::set_check_mode
    pub fn check(&self) -> Vec<Diagnostic> {
        let mut collector = CollectReporter::default();
        self.project().check(self, &mut collector);
        collector.into_sorted(self)
    }

    /// Checks the files in the project and its dependencies, using the given reporter.
    ///
    /// Uses the same environment synchronization behavior as [`check`](Self::check).
    ///
    /// Use [`set_check_mode`] to update the check mode.
    ///
    /// [`set_check_mode`]: ProjectDatabase::set_check_mode
    pub fn check_with_reporter(&self, reporter: &mut dyn ProgressReporter) {
        self.project().check(self, reporter);
    }

    /// Checks `file` using its current settings and available environment.
    /// Reports no diagnostics for a script while its first uv sync is pending.
    ///
    /// Uses the same environment synchronization behavior as [`check`](Self::check).
    #[tracing::instrument(level = "debug", skip(self))]
    pub fn check_file(&self, file: File) -> Vec<Diagnostic> {
        crate::check_file(self, file)
    }

    /// Returns a program whose configured search paths contain `path`.
    ///
    /// Prefers the project environment, then existing script environments. This does not require
    /// the file to exist or to have been imported, and does not synchronize environments.
    pub fn program_for_dependency(&self, path: &SystemPath) -> Option<Program<'_>> {
        program_for_dependency(self, path)
    }

    /// Set the check mode for the project.
    pub fn set_check_mode(&mut self, mode: CheckMode) {
        if self.project().check_mode(self) != mode {
            tracing::debug!("Updating project to check {mode}");
            self.project().set_check_mode(self).to(mode);
        }
    }

    /// Returns a mutable reference to the system.
    ///
    /// WARNING: Triggers a new revision, canceling other database handles. This can lead to deadlock.
    pub fn system_mut(&mut self) -> &mut dyn System {
        self.trigger_cancellation();

        Arc::get_mut(&mut self.system).expect(
            "ref count should be 1 because `trigger_cancellation` drops all other DB references.",
        )
    }

    /// Returns a [`SalsaMemoryDump`] that can be used to dump Salsa memory usage information
    /// to the CLI after a typechecker run.
    ///
    /// Triggers cancellation and waits for all other database handles to be dropped.
    /// This can deadlock if the current thread owns another handle.
    pub fn salsa_memory_dump(&mut self) -> SalsaMemoryDump {
        let memory_usage = ruff_memory_usage::attach_tracker(StandardTracker::new(), || {
            <dyn salsa::Database>::memory_usage(self)
        });

        let mut ingredients = memory_usage
            .structs
            .into_iter()
            .filter(|ingredient| ingredient.count() > 0)
            .collect::<Vec<_>>();
        let mut memos = memory_usage
            .queries
            .into_iter()
            .filter(|(_, memos)| memos.count() > 0)
            .collect::<Vec<_>>();

        ingredients.sort_by_key(|ingredient| {
            let heap_size = ingredient.heap_size_of_fields().unwrap_or_else(|| {
                // Salsa currently does not expose a way to track the heap size of interned
                // query arguments.
                if !ingredient.debug_name().contains("interned_arguments") {
                    tracing::warn!(
                        "expected `heap_size` to be provided by Salsa struct `{}`",
                        ingredient.debug_name()
                    );
                }

                0
            });

            cmp::Reverse(ingredient.size_of_fields() + heap_size)
        });

        memos.sort_by_key(|(query, memo)| {
            let heap_size = memo.heap_size_of_fields().unwrap_or_else(|| {
                tracing::warn!("expected `heap_size` to be provided by Salsa query `{query}`");
                0
            });

            cmp::Reverse(memo.size_of_fields() + heap_size)
        });

        let mut total_fields = 0;
        let mut total_metadata = 0;
        for ingredient in &ingredients {
            total_fields += ingredient.size_of_fields();
            total_fields += ingredient.heap_size_of_fields().unwrap_or(0);
            total_metadata += ingredient.size_of_metadata();
        }

        let mut total_memo_fields = 0;
        let mut total_memo_metadata = 0;
        for (_, memo) in &memos {
            total_memo_fields += memo.size_of_fields();
            total_memo_fields += memo.heap_size_of_fields().unwrap_or(0);
            total_memo_metadata += memo.size_of_metadata();
        }

        SalsaMemoryDump {
            total_fields,
            total_metadata,
            total_memo_fields,
            total_memo_metadata,
            ingredients,
            memos,
        }
    }
}

impl std::fmt::Debug for ProjectDatabase {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        f.debug_struct("ProjectDatabase")
            .field("project", &self.project)
            .field("files", &self.files)
            .field("system", &self.system)
            .finish_non_exhaustive()
    }
}

#[derive(Default, Debug, Clone, Copy, PartialEq, Eq, get_size2::GetSize)]
#[cfg_attr(test, derive(serde::Serialize))]
pub enum CheckMode {
    /// Checks the open files in the project.
    OpenFiles,

    /// Checks all files in the project, ignoring the open file set.
    ///
    /// This includes virtual files, such as those opened in an editor.
    #[default]
    AllFiles,
}

impl fmt::Display for CheckMode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            CheckMode::OpenFiles => write!(f, "open files"),
            CheckMode::AllFiles => write!(f, "all files"),
        }
    }
}

/// Stores memory usage information.
pub struct SalsaMemoryDump {
    total_fields: usize,
    total_metadata: usize,
    total_memo_fields: usize,
    total_memo_metadata: usize,
    ingredients: Vec<salsa::IngredientInfo>,
    memos: Vec<(&'static str, salsa::IngredientInfo)>,
}

#[expect(clippy::cast_precision_loss)]
fn bytes_to_mb(total: usize) -> f64 {
    total as f64 / 1_000_000.
}

impl SalsaMemoryDump {
    /// Returns a short report that provides total memory usage information.
    pub fn display_short(self) -> impl fmt::Display {
        std::fmt::from_fn(move |f| {
            let SalsaMemoryDump {
                total_fields,
                total_metadata,
                total_memo_fields,
                total_memo_metadata,
                ref ingredients,
                ref memos,
            } = self;

            writeln!(f, "=======SALSA SUMMARY=======")?;

            writeln!(
                f,
                "TOTAL MEMORY USAGE: {:.2}MB",
                bytes_to_mb(
                    total_metadata + total_fields + total_memo_fields + total_memo_metadata
                )
            )?;

            writeln!(
                f,
                "    struct metadata = {:.2}MB",
                bytes_to_mb(total_metadata),
            )?;
            writeln!(f, "    struct fields = {:.2}MB", bytes_to_mb(total_fields))?;
            writeln!(
                f,
                "    memo metadata = {:.2}MB",
                bytes_to_mb(total_memo_metadata),
            )?;
            writeln!(
                f,
                "    memo fields = {:.2}MB",
                bytes_to_mb(total_memo_fields),
            )?;

            writeln!(f, "QUERY COUNT: {}", memos.len())?;
            writeln!(f, "STRUCT COUNT: {}", ingredients.len())?;

            Ok(())
        })
    }

    /// Returns a short report that provides fine-grained memory usage information per
    /// Salsa ingredient.
    pub fn display_full(self) -> impl fmt::Display {
        std::fmt::from_fn(move |f| {
            let SalsaMemoryDump {
                total_fields,
                total_metadata,
                total_memo_fields,
                total_memo_metadata,
                ref ingredients,
                ref memos,
            } = self;

            writeln!(f, "=======SALSA STRUCTS=======")?;

            for ingredient in ingredients {
                let size_of_fields =
                    ingredient.size_of_fields() + ingredient.heap_size_of_fields().unwrap_or(0);

                writeln!(
                    f,
                    "{:<50} metadata={:<8} fields={:<8} count={}",
                    format!("`{}`", ingredient.debug_name()),
                    format!("{:.2}MB", bytes_to_mb(ingredient.size_of_metadata())),
                    format!("{:.2}MB", bytes_to_mb(size_of_fields)),
                    ingredient.count()
                )?;
            }

            writeln!(f, "=======SALSA QUERIES=======")?;

            for (query_fn, memo) in memos {
                let size_of_fields =
                    memo.size_of_fields() + memo.heap_size_of_fields().unwrap_or(0);

                writeln!(f, "`{query_fn} -> {}`", memo.debug_name())?;

                writeln!(
                    f,
                    "    metadata={:<8} fields={:<8} count={}",
                    format!("{:.2}MB", bytes_to_mb(memo.size_of_metadata())),
                    format!("{:.2}MB", bytes_to_mb(size_of_fields)),
                    memo.count()
                )?;
            }

            writeln!(f, "=======SALSA SUMMARY=======")?;
            writeln!(
                f,
                "TOTAL MEMORY USAGE: {:.2}MB",
                bytes_to_mb(
                    total_metadata + total_fields + total_memo_fields + total_memo_metadata
                )
            )?;

            writeln!(
                f,
                "    struct metadata = {:.2}MB",
                bytes_to_mb(total_metadata),
            )?;
            writeln!(f, "    struct fields = {:.2}MB", bytes_to_mb(total_fields))?;
            writeln!(
                f,
                "    memo metadata = {:.2}MB",
                bytes_to_mb(total_memo_metadata),
            )?;
            writeln!(
                f,
                "    memo fields = {:.2}MB",
                bytes_to_mb(total_memo_fields),
            )?;

            Ok(())
        })
    }

    /// Serializes the memory dump to JSON.
    pub fn to_json(&self) -> String {
        #[derive(serde::Serialize)]
        struct MemoryReport {
            total_bytes: usize,
            struct_metadata_bytes: usize,
            struct_fields_bytes: usize,
            memo_metadata_bytes: usize,
            memo_fields_bytes: usize,
            structs: Vec<IngredientReport>,
            queries: Vec<QueryReport>,
        }

        #[derive(serde::Serialize)]
        struct IngredientReport {
            name: String,
            metadata_bytes: usize,
            fields_bytes: usize,
            count: usize,
        }

        #[derive(serde::Serialize)]
        struct QueryReport {
            name: String,
            return_type: String,
            metadata_bytes: usize,
            fields_bytes: usize,
            count: usize,
        }

        let structs = self
            .ingredients
            .iter()
            .map(|ingredient| IngredientReport {
                name: ingredient.debug_name().to_string(),
                metadata_bytes: ingredient.size_of_metadata(),
                fields_bytes: ingredient.size_of_fields()
                    + ingredient.heap_size_of_fields().unwrap_or(0),
                count: ingredient.count(),
            })
            .collect();

        let queries = self
            .memos
            .iter()
            .map(|(query_fn, memo)| QueryReport {
                name: (*query_fn).to_string(),
                return_type: memo.debug_name().to_string(),
                metadata_bytes: memo.size_of_metadata(),
                fields_bytes: memo.size_of_fields() + memo.heap_size_of_fields().unwrap_or(0),
                count: memo.count(),
            })
            .collect();

        let report = MemoryReport {
            total_bytes: self.total_fields
                + self.total_metadata
                + self.total_memo_fields
                + self.total_memo_metadata,
            struct_metadata_bytes: self.total_metadata,
            struct_fields_bytes: self.total_fields,
            memo_metadata_bytes: self.total_memo_metadata,
            memo_fields_bytes: self.total_memo_fields,
            structs,
            queries,
        };

        serde_json::to_string_pretty(&report).expect("Failed to serialize memory report")
    }
}

#[salsa::db]
impl ty_module_resolver::Db for ProjectDatabase {}

#[salsa::db]
impl SemanticDb for ProjectDatabase {
    fn check_file(&self, file: File) -> Vec<Diagnostic> {
        ProjectDatabase::check_file(self, file)
    }

    fn program_file(&self, file: File) -> ProgramFile<'_> {
        program_file(self, file)
    }

    fn python_version_with_source(&self, file: File) -> &PythonVersionWithSource {
        match Script::for_file(self, file) {
            None => &self.project().program_settings(self).python_version,
            Some(script) => script.python_version_with_source(self),
        }
    }

    fn rule_selection(&self, file: File) -> &RuleSelection {
        let settings = file_settings(self, file);
        settings.rules(self)
    }

    fn lint_registry(&self) -> &LintRegistry {
        ty_python_semantic::default_lint_registry()
    }

    fn analysis_settings(&self, file: File) -> &AnalysisSettings {
        let settings = file_settings(self, file);
        settings.analysis(self)
    }

    fn dependency_metadata(&self, file: File) -> Option<&DependencyMetadata> {
        if let Some(script) = Script::for_file(self, file) {
            return script.dependency_metadata(self).as_ref().ok()?.as_deref();
        }

        self.project()
            .dependency_metadata(self)
            .as_ref()
            .ok()?
            .as_deref()
    }

    fn verbose(&self) -> bool {
        self.project().verbose(self)
    }

    fn is_open_file(&self, file: File) -> bool {
        is_open_file_impl(self, file)
    }

    fn dyn_clone(&self) -> Box<dyn SemanticDb> {
        Box::new(self.clone())
    }
}

#[salsa::db]
impl ty_python_core::Db for ProjectDatabase {
    fn should_check_file(&self, file: File) -> bool {
        // Avoid creating a dependency on the `should_check_file` query for vendored files.
        if file.path(self).is_vendored_path() {
            return false;
        }

        self.project
            .is_some_and(|_| crate::should_check_file(self, file))
    }
}

#[salsa::db]
impl SourceDb for ProjectDatabase {
    fn vendored(&self) -> &VendoredFileSystem {
        ty_vendored::file_system()
    }

    fn system(&self) -> &dyn System {
        &*self.system
    }

    fn files(&self) -> &Files {
        &self.files
    }
}

#[salsa::db]
impl salsa::Database for ProjectDatabase {}

impl DbWithWritableSystem for ProjectDatabase {
    fn writable_system(&self) -> ruff_db::system::Result<&dyn WritableSystem> {
        self.system().as_writable().ok_or_else(|| {
            std::io::Error::new(
                std::io::ErrorKind::Unsupported,
                "The system does not support writing files",
            )
        })
    }
}

#[salsa::db]
impl Db for ProjectDatabase {
    fn project(&self) -> Project {
        self.project.unwrap()
    }

    fn uv_environments(&self) -> &UvEnvironments {
        &self.uv_environments
    }

    fn dyn_clone(&self) -> Box<dyn Db> {
        Box::new(self.clone())
    }
}

#[cfg(feature = "format")]
mod format {
    use crate::ProjectDatabase;
    use ruff_db::files::File;
    use ruff_python_formatter::{Db as FormatDb, PyFormatOptions};
    use ty_python_semantic::Db as _;

    #[salsa::db]
    impl FormatDb for ProjectDatabase {
        fn format_options(&self, file: File) -> PyFormatOptions {
            let source_ty = file.source_type(self);
            PyFormatOptions::from_source_type(source_ty)
                .with_target_version(self.program_file(file).python_version(self))
        }
    }
}

#[cfg(any(test, feature = "testing"))]
#[cfg_attr(not(feature = "testing"), expect(unreachable_pub))]
pub(crate) mod testing {
    use std::sync::{Arc, Mutex};

    use ruff_db::Db as SourceDb;
    use ruff_db::diagnostic::Diagnostic;
    use ruff_db::files::{File, FileRootKind, Files};
    use ruff_db::system::{DbWithTestSystem, System, TestSystem};
    use ruff_db::vendored::VendoredFileSystem;
    #[cfg(feature = "testing")]
    use ruff_python_ast::PythonVersion;
    use ty_module_resolver::SearchPathSettings;
    use ty_python_core::ProgramFile;
    use ty_python_core::program::{FallibleStrategy, ProgramSettings};
    #[cfg(feature = "testing")]
    use ty_python_semantic::ProgramEnvironment;
    use ty_python_semantic::dependency::DependencyMetadata;
    use ty_python_semantic::lint::{LintRegistry, RuleSelection};
    use ty_python_semantic::{AnalysisSettings, PythonVersionWithSource};

    use crate::db::Db;
    use crate::metadata::settings::file_settings;
    use crate::script::Script;
    use crate::uv::UvEnvironments;
    use crate::{Project, ProjectMetadata};

    type Events = Arc<Mutex<Vec<salsa::Event>>>;

    #[salsa::db]
    #[derive(Clone)]
    pub struct TestDb {
        storage: salsa::Storage<Self>,
        events: Events,
        files: Files,
        uv_environments: UvEnvironments,
        system: TestSystem,
        vendored: VendoredFileSystem,
        project: Option<Project>,
    }

    impl TestDb {
        pub fn new(project: ProjectMetadata) -> Self {
            let events = Events::default();
            let mut db = Self {
                storage: salsa::Storage::new(Some(Box::new({
                    let events = events.clone();
                    move |event| {
                        let mut events = events.lock().unwrap();
                        events.push(event);
                    }
                }))),
                system: TestSystem::default(),
                vendored: ty_vendored::file_system().clone(),
                files: Files::default(),
                uv_environments: UvEnvironments::default(),
                events,
                project: None,
            };

            let (settings, settings_diagnostics) = project
                .to_merged_options()
                .to_settings(&db, &FallibleStrategy)
                .unwrap();
            let root = project.root().to_path_buf();
            db.system
                .memory_file_system()
                .create_directory_all(&root)
                .expect("create project root");
            let search_paths = SearchPathSettings::new(vec![root.clone()])
                .to_search_paths(db.system(), db.vendored(), &FallibleStrategy)
                .expect("Valid search path settings");

            db.files().try_add_root(&db, &root, FileRootKind::Project);

            let mut program_settings = ProgramSettings::empty(db.vendored());
            program_settings.search_paths = search_paths;
            let project = Project::from_metadata(
                &db,
                project,
                settings,
                program_settings,
                settings_diagnostics,
            );
            db.project = Some(project);
            db
        }

        #[cfg(feature = "testing")]
        pub fn set_python_version(&mut self, python_version: PythonVersion) {
            let project = self.project();
            let mut settings = project.program_settings(self).clone();
            settings.python_version = PythonVersionWithSource {
                source: ty_python_semantic::PythonVersionSource::Default,
                version: python_version,
            };
            project.update_program(self, settings);
        }
    }

    impl TestDb {
        #[cfg(feature = "testing")]
        pub fn program_environment(&self) -> ProgramEnvironment<'_> {
            ProgramEnvironment::from_program(self.project().program(self))
        }

        /// Takes the salsa events.
        pub fn take_salsa_events(&mut self) -> Vec<salsa::Event> {
            let mut events = self.events.lock().unwrap();

            std::mem::take(&mut *events)
        }
    }

    impl DbWithTestSystem for TestDb {
        fn test_system(&self) -> &TestSystem {
            &self.system
        }

        fn test_system_mut(&mut self) -> &mut TestSystem {
            &mut self.system
        }
    }

    #[salsa::db]
    impl SourceDb for TestDb {
        fn vendored(&self) -> &VendoredFileSystem {
            &self.vendored
        }

        fn system(&self) -> &dyn System {
            &self.system
        }

        fn files(&self) -> &Files {
            &self.files
        }
    }

    #[salsa::db]
    impl ty_module_resolver::Db for TestDb {}

    #[salsa::db]
    impl ty_python_core::Db for TestDb {
        fn should_check_file(&self, file: ruff_db::files::File) -> bool {
            crate::should_check_file(self, file)
        }
    }

    #[salsa::db]
    impl ty_python_semantic::Db for TestDb {
        fn program_file(&self, file: File) -> ProgramFile<'_> {
            super::program_file(self, file)
        }

        fn python_version_with_source(&self, file: File) -> &PythonVersionWithSource {
            match Script::for_file(self, file) {
                None => &self.project().program_settings(self).python_version,
                Some(script) => script.python_version_with_source(self),
            }
        }

        #[inline]
        fn check_file(&self, file: File) -> Vec<Diagnostic> {
            crate::check_file(self, file)
        }

        fn rule_selection(&self, file: ruff_db::files::File) -> &RuleSelection {
            file_settings(self, file).rules(self)
        }

        fn lint_registry(&self) -> &LintRegistry {
            ty_python_semantic::default_lint_registry()
        }

        fn analysis_settings(&self, file: ruff_db::files::File) -> &AnalysisSettings {
            file_settings(self, file).analysis(self)
        }

        fn dependency_metadata(&self, file: File) -> Option<&DependencyMetadata> {
            if let Some(script) = Script::for_file(self, file) {
                return script.dependency_metadata(self).as_ref().ok()?.as_deref();
            }

            self.project()
                .dependency_metadata(self)
                .as_ref()
                .ok()?
                .as_deref()
        }

        fn verbose(&self) -> bool {
            false
        }

        fn is_open_file(&self, file: File) -> bool {
            super::is_open_file_impl(self, file)
        }

        fn dyn_clone(&self) -> Box<dyn ty_python_semantic::Db> {
            Box::new(self.clone())
        }
    }

    #[salsa::db]
    impl Db for TestDb {
        fn project(&self) -> Project {
            self.project.unwrap()
        }

        fn uv_environments(&self) -> &UvEnvironments {
            &self.uv_environments
        }

        fn dyn_clone(&self) -> Box<dyn Db> {
            Box::new(self.clone())
        }
    }

    #[salsa::db]
    impl salsa::Database for TestDb {}
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::io::Write as _;
    #[cfg(unix)]
    use std::os::unix::fs::PermissionsExt as _;
    use std::time::{Duration, SystemTime};

    use ruff_db::Db as _;
    use ruff_db::files::{FileRootKind, system_path_to_file};
    use ruff_db::source::source_text;
    use ruff_db::system::{DbWithWritableSystem as _, OsSystem, SystemPathBuf, TestSystem};
    use ruff_db::testing::assert_function_query_was_not_run_by_name;
    use ruff_python_trivia::textwrap::dedent;
    use salsa::Setter as _;
    use salsa::plumbing::current_revision;
    use ty_module_resolver::list_modules;
    use ty_python_semantic::Db as _;

    use crate::db::testing::TestDb;
    use crate::watch::{ChangeEvent, ChangedKind, CreatedKind, DeletedKind};
    use crate::{CheckMode, Db, ProjectDatabase, ProjectMetadata};

    #[test]
    fn checks_use_available_script_environment_without_running_uv() -> anyhow::Result<()> {
        let system = TestSystem::default();
        let root = SystemPathBuf::from("/project");
        system.memory_file_system().write_file_all(
            root.join("script.py"),
            dedent(
                r"
                # /// script
                # dependencies = []
                #
                # [tool.ty]
                # project-manager.script = 'uv'
                # ///

                import nonexistent_script_dependency
                ",
            )
            .as_ref(),
        )?;
        let metadata = ProjectMetadata::discover(&root, &system)?;
        let db = ProjectDatabase::fallible(metadata, system)?;
        let file = system_path_to_file(&db, root.join("script.py"))?;

        // This system cannot run commands. Analysis still reports the missing import using its
        // available configuration; preparing the environment is the host's responsibility.
        let diagnostics = db.check();
        assert_eq!(diagnostics.len(), 1);
        assert_eq!(diagnostics[0].id().as_str(), "import-not-found");
        let diagnostics = db.check_file(file);
        assert_eq!(diagnostics.len(), 1);
        assert_eq!(diagnostics[0].id().as_str(), "import-not-found");

        Ok(())
    }

    #[test]
    fn unrelated_file_change_does_not_advance_revision() -> anyhow::Result<()> {
        let system = TestSystem::default();
        let fs = system.memory_file_system().clone();
        fs.write_files_all([
            ("/project/main.py", ""),
            ("/project/unrelated.log", "before"),
        ])?;
        let metadata = ProjectMetadata::new("test", SystemPathBuf::from("/project"));
        let mut db = ProjectDatabase::fallible(metadata, system)?;
        db.project().files(&db);
        let revision = current_revision(&db);

        fs.write_file_all("/project/unrelated.log", "after")?;
        db.apply_changes(&[ChangeEvent::file_content_changed(SystemPathBuf::from(
            "/project/unrelated.log",
        ))]);

        assert_eq!(current_revision(&db), revision);

        Ok(())
    }

    #[test]
    #[expect(
        clippy::disallowed_methods,
        reason = "Exercise real mtimes and Unix permission changes"
    )]
    fn watch_rewrite_then_restore_original_timestamp() -> anyhow::Result<()> {
        let temp = tempfile::tempdir()?;
        let root = SystemPathBuf::from_path_buf(temp.path().to_owned()).unwrap();
        let path = root.join("version.py");
        let save = |text: &str, seconds: u64| -> anyhow::Result<()> {
            let mut file = fs::File::create(path.as_std_path())?;
            file.write_all(text.as_bytes())?;
            file.set_modified(SystemTime::UNIX_EPOCH + Duration::from_secs(seconds))?;
            Ok(())
        };
        let original = "from typing import Literal\nVERSION: Literal[1] = 1\n";
        let changed = "from typing import Literal\nVERSION: Literal[2] = 2\n";
        save(original, 100)?;
        fs::write(
            root.join("main.py").as_std_path(),
            "from typing import Literal\nfrom version import VERSION\nv: Literal[1] = VERSION\n",
        )?;
        let metadata = ProjectMetadata::new("test", root.clone());
        let mut db = ProjectDatabase::fallible(metadata, OsSystem::new(&root))?;
        let event = ChangeEvent::file_content_changed(path.clone());
        // The first check must run even if a notification arrived before indexing.
        assert!(!db.apply_watch_changes(std::slice::from_ref(&event)).1);
        assert!(db.check().is_empty());
        let file = system_path_to_file(&db, &path)?;
        let initial = file.revision(&db);

        save(original, 200)?;
        let (_, reusable) = db.apply_watch_changes(&[event.clone(), event.clone()]);
        assert!(reusable);
        assert_ne!(file.revision(&db), initial);
        assert!(db.check().is_empty());

        // This edit restores the original timestamp and changes only a literal in an import.
        save(changed, 100)?;
        assert!(!db.apply_watch_changes(std::slice::from_ref(&event)).1);
        assert_eq!(file.revision(&db), initial);
        let diagnostics = db.check();
        assert_eq!(diagnostics.len(), 1);
        assert_eq!(diagnostics[0].id().as_str(), "invalid-assignment");

        save(changed, 300)?;
        assert!(db.apply_watch_changes(std::slice::from_ref(&event)).1);
        assert_eq!(db.check(), diagnostics);

        // Without a new revision the old memo is not evidence that the contents match.
        assert!(!db.apply_watch_changes(std::slice::from_ref(&event)).1);

        #[cfg(unix)]
        {
            save(changed, 400)?;
            let mut permissions = fs::metadata(path.as_std_path())?.permissions();
            permissions.set_mode(permissions.mode() ^ 0o100);
            fs::set_permissions(path.as_std_path(), permissions)?;
            assert!(!db.apply_watch_changes(std::slice::from_ref(&event)).1);
        }

        Ok(())
    }

    #[test]
    fn watch_replay_requires_every_event_to_be_an_ordinary_rewrite() -> anyhow::Result<()> {
        let system = TestSystem::default();
        let fs = system.memory_file_system().clone();
        let root = SystemPathBuf::from("/project");
        let plain = root.join("main.py");
        let other = root.join("other.pyi");
        let notebook = root.join("demo.ipynb");
        let script = root.join("script.py");
        let notebook_json = r#"{"cells": [], "metadata": {}, "nbformat": 4, "nbformat_minor": 5}"#;
        let script_text = "# /// script\n# dependencies = []\n# ///\n";
        fs.write_files_all([
            (&plain, "x: int = 1"),
            (&other, "y: str"),
            (&notebook, notebook_json),
            (&script, script_text),
        ])?;
        let mut db = ProjectDatabase::fallible(ProjectMetadata::new("test", root), system)?;
        assert!(db.check().is_empty());
        let changed = |path: &SystemPathBuf| ChangeEvent::file_content_changed(path.clone());
        fs.touch(&plain)?;
        fs.touch(&other)?;
        assert!(
            db.apply_watch_changes(&[changed(&plain), changed(&other)])
                .1
        );

        fs.touch(&plain)?;
        fs.write_file(&other, "y: int")?;
        assert!(
            !db.apply_watch_changes(&[changed(&plain), changed(&other)])
                .1
        );
        assert!(db.check().is_empty());

        fs.touch(&notebook)?;
        assert!(!db.apply_watch_changes(&[changed(&notebook)]).1);
        fs.touch(&script)?;
        let (result, reusable) = db.apply_watch_changes(&[changed(&script)]);
        assert!(!reusable);
        assert_eq!(result.scripts_to_synchronize(&db).len(), 1);
        assert!(
            !db.apply_watch_changes(&[ChangeEvent::Changed {
                path: plain.clone(),
                kind: ChangedKind::FileMetadata,
            }])
            .1
        );

        db.set_check_mode(CheckMode::OpenFiles);
        fs.touch(&plain)?;
        assert!(!db.apply_watch_changes(&[changed(&plain)]).1);
        db.set_check_mode(CheckMode::AllFiles);
        db.check();

        let file = system_path_to_file(&db, &plain)?;
        let original = source_text(&db, file);
        file.set_source_text_override(&mut db).to(Some(original));
        fs.touch(&plain)?;
        assert!(!db.apply_watch_changes(&[changed(&plain)]).1);
        assert!(file.source_text_override(&db).is_none());

        fs.write_file(&plain, [0xff])?;
        assert!(!db.apply_watch_changes(&[changed(&plain)]).1);
        assert!(source_text(&db, file).read_error().is_some());
        fs.write_file(&plain, "x: int = 1")?;
        assert!(!db.apply_watch_changes(&[changed(&plain)]).1);

        fs.remove_file(&plain)?;
        let deleted = ChangeEvent::Deleted {
            path: plain.clone(),
            kind: DeletedKind::Any,
        };
        assert!(!db.apply_watch_changes(&[changed(&plain), deleted]).1);
        assert!(!db.project().files(&db).contains(file));
        fs.write_file(&plain, "x: int = 'wrong'")?;
        let created = ChangeEvent::Created {
            path: plain,
            kind: CreatedKind::File,
        };
        assert!(!db.apply_watch_changes(&[created]).1);
        assert_eq!(db.check().len(), 1);

        Ok(())
    }

    #[test]
    fn changed_script_metadata_updates_import_resolution() -> anyhow::Result<()> {
        let system = TestSystem::default();
        let fs = system.memory_file_system().clone();
        let root = SystemPathBuf::from("/project");
        let script = root.join("script.py");
        let ordinary = "import dependency";
        fs.write_files_all([
            (script.clone(), ordinary),
            (SystemPathBuf::from("/external/dependency.py"), ""),
        ])?;
        let metadata = ProjectMetadata::discover(&root, &system)?;
        let mut db = ProjectDatabase::fallible(metadata, system)?;
        assert_eq!(db.check().len(), 1);

        fs.write_file_all(
            &script,
            dedent(
                r"
                # /// script
                # [tool.ty.environment]
                # extra-paths = ['../external']
                # ///
                import dependency
                ",
            )
            .as_ref(),
        )?;
        db.apply_changes(&[ChangeEvent::file_content_changed(script.clone())]);
        assert!(db.check().is_empty());

        fs.write_file_all(&script, ordinary)?;
        db.apply_changes(&[ChangeEvent::file_content_changed(script)]);
        assert_eq!(db.check().len(), 1);

        Ok(())
    }

    // Without uv metadata or an enabled dependency rule, checking settings and imports
    // should not query dependency metadata.
    #[test]
    fn dependency_metadata_isnt_queried_unnecessarily() -> anyhow::Result<()> {
        let root = SystemPathBuf::from("/project");
        let mut db = TestDb::new(ProjectMetadata::new("app", root.clone()));
        db.write_file(
            root.join("main.py"),
            "import typing\nfrom typing import Any\n",
        )?;
        let file = system_path_to_file(&db, root.join("main.py"))?;

        assert!(db.project().check_settings(&db).is_empty());
        assert!(db.check_file(file).is_empty());
        let events = db.take_salsa_events();
        for query in ["missing_direct_dependency", "Project::dependency_metadata_"] {
            assert_function_query_was_not_run_by_name(&db, query, None, &events);
        }

        Ok(())
    }

    #[test]
    fn frozen_inputs_support_a_one_shot_check() -> anyhow::Result<()> {
        let system = TestSystem::default();
        let project = SystemPathBuf::from("/project");
        system
            .memory_file_system()
            .write_file_all(project.join("main.py"), "x: int = 'not an int'")?;

        let metadata = ProjectMetadata::discover(&project, &system)?;
        let mut db = ProjectDatabase::fallible(metadata, system)?;
        db.freeze();

        assert_eq!(db.check().len(), 1);

        Ok(())
    }

    #[test]
    fn search_root_registration() -> anyhow::Result<()> {
        let system = TestSystem::default();
        let project = SystemPathBuf::from("/project");
        let project_src = project.join("src");
        let external = SystemPathBuf::from("/external");
        let venv = project.join(".venv");

        system.memory_file_system().write_files_all([
            (
                project.join("ty.toml"),
                r#"
                [environment]
                root = ["src", "../external"]
                extra-paths = [".venv"]
                "#,
            ),
            (project_src.join("foo.py"), ""),
            (external.join("bar.py"), ""),
            (venv.join("baz.py"), ""),
        ])?;

        let metadata = ProjectMetadata::discover(&project, &system)?;
        let db = ProjectDatabase::fallible(metadata, system)?;

        let modules = list_modules(&db, db.project().program(&db).resolver_environment(&db));
        assert!(
            modules
                .iter()
                .any(|module| module.name(&db).as_str() == "bar")
        );

        let project_src_root = db
            .files()
            .root(&db, &project_src)
            .expect("project source file root");
        assert_eq!(project_src_root.path(&db), &*project);
        assert_eq!(
            project_src_root.kind_at_time_of_creation(&db),
            FileRootKind::Project
        );

        let external_root = db
            .files()
            .root(&db, &external)
            .expect("external first-party file root");
        assert_eq!(external_root.path(&db), &*external);
        assert_eq!(
            external_root.kind_at_time_of_creation(&db),
            FileRootKind::SearchPath
        );

        let venv_root = db.files().root(&db, &venv).expect("virtualenv file root");
        assert_eq!(venv_root.path(&db), &*venv);
        assert_eq!(
            venv_root.kind_at_time_of_creation(&db),
            FileRootKind::SearchPath
        );

        Ok(())
    }
}
