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
    /// apply fixes. Once frozen, the index for unchecked files can omit function-local
    /// information. Consumers that need arbitrary expression or scope queries in a
    /// dependency must leave the database mutable.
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
    fn function_body_outlining(&self) -> bool {
        self.project
            .is_some_and(|project| project.outline_dependency_functions(self))
    }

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
    use ruff_db::Db as _;
    use ruff_db::files::{FileRootKind, system_path_to_file};
    use ruff_db::parsed::parsed_module;
    use ruff_db::system::{DbWithWritableSystem as _, SystemPathBuf, TestSystem};
    use ruff_db::testing::assert_function_query_was_not_run_by_name;
    use ruff_python_trivia::textwrap::dedent;
    use salsa::plumbing::current_revision;
    use ty_module_resolver::list_modules;
    use ty_python_core::semantic_index;
    use ty_python_semantic::Db as _;

    use crate::db::testing::TestDb;
    use crate::watch::ChangeEvent;
    use crate::{Db, ProjectDatabase, ProjectMetadata};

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
    fn frozen_check_outlines_only_independent_dependency_bodies() -> anyhow::Result<()> {
        let system = TestSystem::default();
        let root = SystemPathBuf::from("/project");
        let client = root.join("client.py");
        let dependency = root.join("dependency.py");
        system.memory_file_system().write_files_all([
            (
                root.join("ty.toml"),
                "[analysis]\nreturn-type-inference = 'always'\n",
            ),
            (
                client.clone(),
                dedent(
                    r#"
                    from typing import assert_type, AsyncIterator, Literal
                    from ty_extensions._internal import Unknown
                    from dependency import annotated, inferred, outer, gen, state, User
                    from dependency import annotated_async, unannotated_async, type_only
                    from dependency import plain_gen, async_gen, nested_gen

                    assert_type(annotated(), str)
                    assert_type(inferred(), Literal[42])
                    assert_type(type_only(), Unknown)

                    async def check_async() -> None:
                        assert_type(await annotated_async(), int)
                        assert_type(await unannotated_async(), Unknown)

                    assert_type(outer(), int)
                    assert_type(next(gen()), int)
                    assert_type(plain_gen(), Unknown)
                    assert_type(async_gen(), AsyncIterator[int])
                    assert_type(next(nested_gen()), list[int])
                    assert_type(state, Literal[0, "written"])
                    assert_type(User().name, str)
                    assert_type(User().display(), str)
                    assert_type(User().number, int)
                    annotated("wrong")
                    "#,
                )
                .as_ref(),
            ),
            (
                dependency.clone(),
                dedent(
                    r#"
                    from typing import AsyncIterator, Iterator, TYPE_CHECKING
                    from other import back

                    state = 0
                    def annotated(arg: int = state) -> str:
                        result = str(back(arg))
                        return result

                    def inferred():
                        """Mentioning yield in a docstring doesn't make this a generator."""
                        answer = 42
                        return answer

                    async def annotated_async() -> int:
                        answer = 42
                        return answer

                    async def unannotated_async():
                        answer = await annotated_async()
                        return answer

                    if TYPE_CHECKING:
                        def type_only():
                            answer = 42
                            return answer

                    def change() -> None:
                        global state
                        state = "written"

                    def outer() -> int:
                        val = 0
                        def inner() -> None:
                            nonlocal val
                            val = 1
                        inner()
                        return val

                    def gen() -> Iterator[int]:
                        items = [1]
                        yield from items

                    def plain_gen():
                        item = 1
                        yield item

                    async def async_gen() -> AsyncIterator[int]:
                        item = 1
                        yield item

                    def nested_gen() -> Iterator[list[int]]:
                        items = [1]
                        yield [item for item in items]

                    def importer() -> None:
                        if state:
                            import collections.abc

                    def unimplemented() -> None:
                        raise NotImplementedError

                    class User:
                        def __init__(self) -> None:
                            self.name: str = "example"

                        def label(self) -> str:
                            return "User"

                        def display(this) -> str:
                            text = this.name.upper()
                            return text.strip() if this.name else ""

                        def configure(self) -> None:
                            self.number: int = 42
                    "#,
                )
                .as_ref(),
            ),
            (
                root.join("other.py"),
                "from dependency import annotated\ndef back(x: int) -> int:\n    return len(annotated(x))\n",
            ),
        ])?;
        let metadata = ProjectMetadata::discover(&root, &system)?;
        let mut db = ProjectDatabase::fallible(metadata, system)?;
        db.project().set_included_paths(&mut db, vec![client]);
        db.freeze();
        let diagnostics = db.check();
        assert_eq!(diagnostics.len(), 1, "{diagnostics:#?}");
        assert_eq!(diagnostics[0].id().as_str(), "invalid-argument-type");

        let file = system_path_to_file(&db, dependency)?;
        let program_file = db.program_file(file);
        let index = semantic_index(&db, program_file);
        let module = parsed_module(&db, program_file.python_file(&db)).load(&db);
        let scope = |name: &str| {
            index
                .scope_ids()
                .find(|s| s.name(&db, &module) == name)
                .expect("function in the dependency")
                .file_scope_id(&db)
        };
        let outlined = index.outline_place_table(scope("annotated"));
        assert!(outlined.symbol_by_name("arg").is_some());
        assert!(outlined.symbol_by_name("result").is_none());
        for name in [
            "annotated_async",
            "unannotated_async",
            "type_only",
            "inferred",
        ] {
            assert!(
                index
                    .outline_place_table(scope(name))
                    .symbol_by_name("answer")
                    .is_none(),
                "{name}"
            );
        }
        assert!(
            index
                .outline_place_table(scope("outer"))
                .symbol_by_name("inner")
                .is_some()
        );
        for (name, local) in [
            ("gen", "items"),
            ("plain_gen", "item"),
            ("async_gen", "item"),
        ] {
            let id = scope(name);
            assert!(id.is_generator_function(index), "{name}");
            assert!(
                index
                    .outline_place_table(id)
                    .symbol_by_name(local)
                    .is_none(),
                "{name}"
            );
        }
        let nested_gen = scope("nested_gen");
        assert!(nested_gen.is_generator_function(index));
        assert!(
            index
                .outline_place_table(nested_gen)
                .symbol_by_name("items")
                .is_some()
        );
        assert!(
            index
                .outline_place_table(scope("unimplemented"))
                .symbol_by_name("NotImplementedError")
                .is_some()
        );
        // The two methods have the same parameter layout, but only display reads a
        // receiver attribute. Keep that member once and omit the method's local places.
        assert_eq!(
            index.outline_place_table(scope("label")).members().count(),
            0
        );
        let display = index.outline_place_table(scope("display"));
        assert!(display.symbol_by_name("text").is_none());
        assert_eq!(
            display
                .members()
                .map(|member| member.as_instance_attribute())
                .collect::<Vec<_>>(),
            [Some("name")]
        );
        assert!(
            index
                .imported_modules()
                .iter()
                .any(|name| name.as_str() == "collections.abc")
        );
        Ok(())
    }

    fn deferred_body_count(db: &mut ProjectDatabase) -> usize {
        db.salsa_memory_dump()
            .memos
            .into_iter()
            .find(|(name, _)| *name == "deferred_function_body")
            .map_or(0, |(_, memo)| memo.count())
    }

    fn check_frozen_dependency(dependency: &str, client: &str) -> anyhow::Result<ProjectDatabase> {
        let system = TestSystem::default();
        let root = SystemPathBuf::from("/project");
        let client_path = root.join("client.py");
        system.memory_file_system().write_files_all([
            (
                root.join("ty.toml"),
                "[analysis]\nreturn-type-inference = 'always'\n",
            ),
            (root.join("dependency.py"), dedent(dependency).as_ref()),
            (client_path.clone(), dedent(client).as_ref()),
        ])?;
        let metadata = ProjectMetadata::discover(&root, &system)?;
        let mut db = ProjectDatabase::fallible(metadata, system)?;
        db.project().set_included_paths(&mut db, vec![client_path]);
        db.freeze();
        let diagnostics = db.check();
        assert!(diagnostics.is_empty(), "{diagnostics:#?}");
        Ok(db)
    }

    #[test]
    fn frozen_check_outlines_constructor_methods_but_infers_free_functions() -> anyhow::Result<()> {
        let db = check_frozen_dependency(
            r"
            class Widget:
                def __new__(cls, value: int):
                    instance = super().__new__(cls)
                    return instance

                def __init__(self, value: int):
                    normalized = abs(value)
                    print(normalized)

            def __init__():
                answer = 42
                return answer
            ",
            r"
            from typing import Literal, assert_type
            from dependency import Widget, __init__

            assert_type(Widget(1), Widget)
            assert_type(__init__(), Literal[42])
            ",
        )?;
        let file = db.program_file(system_path_to_file(&db, "/project/dependency.py")?);
        let index = semantic_index(&db, file);
        let module = parsed_module(&db, file.python_file(&db)).load(&db);
        let places = |name: &str, method: bool| {
            let scope = index
                .scope_ids()
                .find(|s| s.name(&db, &module) == name && s.is_method_scope(&db) == method)
                .expect("function in the dependency");
            index.outline_place_table(scope.file_scope_id(&db))
        };
        assert!(places("__new__", true).symbol_by_name("instance").is_none());
        assert!(
            places("__init__", true)
                .symbol_by_name("normalized")
                .is_none()
        );
        assert!(places("__init__", false).symbol_by_name("answer").is_none());
        Ok(())
    }

    #[test]
    fn frozen_check_infers_outlined_functions_on_demand() -> anyhow::Result<()> {
        let mut db = check_frozen_dependency(
            r#"
            from typing import Never, TypeVar, final

            T = TypeVar("T")

            def identity(value: T):
                local = value
                return local

            def require(value: int | None):
                if value is None:
                    abort()
                local = value
                return local

            def relay(value: str):
                local = identity(value)
                return local

            def loop(flag: bool):
                current = DEFAULT
                while True:
                    if flag:
                        return current
                    current = "later"

            @final
            class Box:
                value: int | None

                def read(self, *, fallback: str):
                    # The full index sees fallback.strip before the outline's first receiver read.
                    fallback = fallback.strip()
                    local = self.value
                    if local is None:
                        return fallback
                    return require(local)

            def unused():
                untouched = 0
                return untouched

            DEFAULT = 42

            def abort() -> Never:
                raise RuntimeError
            "#,
            r#"
            from typing import Literal, assert_type
            from dependency import Box, identity, require, relay, loop

            assert_type(identity(1), Literal[1])
            assert_type(require(1), int)
            assert_type(relay("value"), str)
            assert_type(loop(True), Literal[42, "later"])
            assert_type(Box().read(fallback="missing"), int | str)
            assert_type(Box().value, int | None)
            "#,
        )?;
        let dependency = system_path_to_file(&db, "/project/dependency.py")?;
        let unused = {
            let file = db.program_file(dependency);
            let index = semantic_index(&db, file);
            let module = parsed_module(&db, file.python_file(&db)).load(&db);
            let scope = |name: &str| {
                index
                    .scope_ids()
                    .find(|s| s.name(&db, &module) == name)
                    .expect("function in the dependency")
                    .file_scope_id(&db)
            };
            for (name, local) in [
                ("identity", "local"),
                ("require", "local"),
                ("relay", "local"),
                ("loop", "current"),
                ("read", "local"),
                ("unused", "untouched"),
            ] {
                let table = index.outline_place_table(scope(name));
                assert!(table.symbol_by_name(local).is_none(), "{name}");
            }
            // The body must refer to the same parameter definition as the signature.
            let identity = scope("identity");
            let function = index.scope(identity).node().expect_function().node(&module);
            let parameter = index.expect_single_definition(&function.parameters.args[0]);
            assert!(
                index
                    .use_def_map(identity)
                    .definitions_with_usage()
                    .any(|(_, definition, _)| definition == parameter)
            );
            scope("unused")
        };
        let after_check = deferred_body_count(&mut db);
        assert!(after_check > 0);
        // Only this explicit lookup should force the otherwise unused function's body.
        let index = semantic_index(&db, db.program_file(dependency));
        let table = index.place_table(unused);
        assert!(table.symbol_by_name("untouched").unwrap().is_bound());
        assert_eq!(deferred_body_count(&mut db), after_check + 1);
        Ok(())
    }

    #[test]
    fn frozen_check_preserves_enclosing_class_narrowing() -> anyhow::Result<()> {
        check_frozen_dependency(
            r"
            from typing import final

            def get() -> int | None:
                return None

            x = get()

            @final
            class C:
                if x is None:
                    x = 1
                else:
                    def method(self):
                        return x
            ",
            r"
            from typing import assert_type
            from dependency import C

            assert_type(C().method(), int)
            ",
        )?;
        Ok(())
    }

    #[test]
    fn frozen_check_routes_body_nodes_across_index_pages() -> anyhow::Result<()> {
        // Put at least one full 64-node AST page between the narrowing alias and its use.
        let dependency = r#"
            from typing import TypeVar

            T = TypeVar("T")

            def take(*, value: T, label: str) -> T:
                return value

            def build(value: int | None, pair: tuple[str, bytes]):
                present = value is not None
                label, data = pair
                words = []
                words.append(label)
                kwargs = {"value": data, "label": label}
                copied = take(**kwargs)
                hints: "dict[str, int]" = {}
                (PADDING)
                if present:
                    narrowed = value
                else:
                    narrowed = 0
                return words, copied, hints, narrowed

            def unused():
                return "unused"

            END = "end"
        "#
        .replace("PADDING", &"0,".repeat(64));
        check_frozen_dependency(
            &dependency,
            r#"
            from typing import Literal, assert_type
            from dependency import build, END

            assert_type(build(1, ("x", b"y")), tuple[list[str], bytes, dict[str, int], int])
            assert_type(END, Literal["end"])
            "#,
        )?;
        Ok(())
    }

    #[test]
    fn frozen_check_defers_bodies_under_both_return_inference_settings() -> anyhow::Result<()> {
        let system = TestSystem::default();
        let root = SystemPathBuf::from("/project");
        let client = root.join("client.py");
        let dependency = "def f():\n    answer = 42\n    return answer\n";
        system.memory_file_system().write_files_all([
            (
                root.join("ty.toml"),
                dedent(
                    r"
                    [[overrides]]
                    include = ['inferred.py']
                    [overrides.analysis]
                    return-type-inference = 'always'
                    ",
                )
                .as_ref(),
            ),
            (root.join("ordinary.py"), dependency),
            (root.join("inferred.py"), dependency),
            (
                client.clone(),
                dedent(
                    r"
                    from typing import Literal, assert_type
                    from ty_extensions._internal import Unknown
                    import inferred
                    import ordinary

                    assert_type(ordinary.f(), Unknown)
                    assert_type(inferred.f(), Literal[42])
                    ",
                )
                .as_ref(),
            ),
        ])?;
        let metadata = ProjectMetadata::discover(&root, &system)?;
        let mut db = ProjectDatabase::fallible(metadata, system)?;
        db.project().set_included_paths(&mut db, vec![client]);
        db.freeze();
        let diagnostics = db.check();
        assert!(diagnostics.is_empty(), "{diagnostics:#?}");

        // Only the call whose return type is inferred needs its body.
        assert_eq!(deferred_body_count(&mut db), 1);
        for name in ["ordinary.py", "inferred.py"] {
            let file = db.program_file(system_path_to_file(&db, root.join(name))?);
            let index = semantic_index(&db, file);
            let module = parsed_module(&db, file.python_file(&db)).load(&db);
            let scope = index
                .scope_ids()
                .find(|s| s.name(&db, &module) == "f")
                .expect("function in the dependency");
            let table = index.outline_place_table(scope.file_scope_id(&db));
            assert!(table.symbol_by_name("answer").is_none(), "{name}");
        }
        Ok(())
    }

    /// Compare fresh databases so the frozen check cannot reuse a complete dependency index.
    fn check_receiver_read_diagnostics(
        dependency: &str,
        client: &str,
    ) -> anyhow::Result<Vec<&'static str>> {
        let check = |frozen: bool| -> anyhow::Result<Vec<&'static str>> {
            let system = TestSystem::default();
            let root = SystemPathBuf::from("/project");
            let client_path = root.join("client.py");
            system.memory_file_system().write_files_all([
                (
                    root.join("ty.toml"),
                    "[environment]\npython-version = '3.12'\n",
                ),
                (root.join("dependency.py"), dedent(dependency).as_ref()),
                (client_path.clone(), dedent(client).as_ref()),
            ])?;
            let metadata = ProjectMetadata::discover(&root, &system)?;
            let mut db = ProjectDatabase::fallible(metadata, system)?;
            db.project().set_included_paths(&mut db, vec![client_path]);
            if frozen {
                db.freeze();
            }
            Ok(db.check().iter().map(|d| d.id().as_str()).collect())
        };

        let full = check(false)?;
        assert_eq!(check(true)?, full);
        Ok(full)
    }

    #[test]
    fn frozen_check_preserves_receiver_reads_for_variance() -> anyhow::Result<()> {
        let diagnostics = check_receiver_read_diagnostics(
            r#"
            from typing import Generic, TypeVar

            T = TypeVar("T", infer_variance=True)

            class Descriptor(Generic[T]):
                value: T
                def __get__(self, obj: object, owner: type) -> None: ...

            class Box(Generic[T]):
                field: Descriptor[T]
                def peek(self) -> None:
                    print(self.field)
            "#,
            r"
            from dependency import Box

            def widen(box: Box[int]) -> Box[object]:
                return box
            ",
        )?;
        // Widening would allow a caller to store a non-int in the descriptor's mutable value.
        assert_eq!(diagnostics, ["invalid-explicit-return"]);
        Ok(())
    }

    #[test]
    fn frozen_check_preserves_receiver_reads_for_inherited_conflicts() -> anyhow::Result<()> {
        let diagnostics = check_receiver_read_diagnostics(
            r"
            class Mixin:
                def look(self) -> None:
                    self.foo()

            class Left:
                def foo(self) -> int: ...

            class Right:
                def foo(self) -> str: ...
            ",
            r"
            from dependency import Mixin, Left, Right

            class Combined(Mixin, Left, Right): ...
            ",
        )?;
        // Either mode should follow the same rule for a mixin that only reads the method.
        assert!(
            diagnostics
                .iter()
                .all(|id| *id == "incompatible-method-override")
        );
        Ok(())
    }

    #[test]
    fn frozen_check_preserves_receiver_reads_for_member_enumeration() -> anyhow::Result<()> {
        let diagnostics = check_receiver_read_diagnostics(
            r"
            class Proxy:
                def __getattr__(self, name: str) -> str:
                    return name
                def peek(self) -> str:
                    return self.dynamic
            ",
            r#"
            from ty_extensions import static_assert
            from ty_extensions._internal import has_member
            from dependency import Proxy

            static_assert(has_member(Proxy(), "dynamic"))
            "#,
        )?;
        assert!(diagnostics.is_empty());
        Ok(())
    }

    #[test]
    fn unchecked_files_keep_body_information_for_editor_queries() -> anyhow::Result<()> {
        let system = TestSystem::default();
        let root = SystemPathBuf::from("/project");
        let client = root.join("client.py");
        let dependency = root.join("dependency.py");
        system.memory_file_system().write_files_all([
            (client.clone(), "from dependency import f\nf()\n"),
            (
                dependency.clone(),
                "def f() -> int:\n    local: int = 'bad'\n    return local\n",
            ),
        ])?;
        let metadata = ProjectMetadata::discover(&root, &system)?;
        let mut db = ProjectDatabase::fallible(metadata, system)?;
        db.project().set_included_paths(&mut db, vec![client]);
        assert!(db.check().is_empty());
        let file = system_path_to_file(&db, dependency)?;
        let index = semantic_index(&db, db.program_file(file));
        assert!(index.scope_ids().any(|scope| {
            index
                .place_table(scope.file_scope_id(&db))
                .symbol_by_name("local")
                .is_some()
        }));

        db.project().open_file(&mut db, file);
        let diagnostics = db.check_file(file);
        assert_eq!(diagnostics.len(), 1, "{diagnostics:#?}");
        assert_eq!(diagnostics[0].id().as_str(), "invalid-assignment");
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
