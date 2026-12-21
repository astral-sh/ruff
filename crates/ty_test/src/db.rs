use crate::config::{Analysis, Rules, ScriptMetadata};
use camino::{Utf8Component, Utf8PathBuf};
use ruff_db::Db as SourceDb;
use ruff_db::diagnostic::{Diagnostic, LintName, Severity};
use ruff_db::files::{File, Files};
use ruff_db::source::source_text;
use ruff_db::system::{
    DbWithWritableSystem, InMemorySystem, OsSystem, System, SystemPath, SystemPathBuf, WhichResult,
    WritableSystem,
};
use ruff_db::vendored::VendoredFileSystem;
use ruff_notebook::{Notebook, NotebookError};
use salsa::Setter as _;
use std::borrow::Cow;
use std::sync::{Arc, LazyLock};
use tempfile::TempDir;
use ty_module_resolver::ModuleGlobSetBuilder;
use ty_python_core::program::ProgramSettings;
use ty_python_core::{Db as _, ProgramFile, TestProgramDb};
use ty_python_semantic::dependency::DependencyMetadata;
use ty_python_semantic::lint::{LintRegistry, LintRegistryBuilder, LintStatus, RuleSelection};
use ty_python_semantic::{
    AnalysisSettings, Db as SemanticDb, PythonVersionWithSource, declare_lint,
};

#[salsa::db]
#[derive(Clone)]
pub(crate) struct Db {
    storage: salsa::Storage<Self>,
    files: Arc<Files>,
    system: MdtestSystem,
    vendored: VendoredFileSystem,
    settings: Option<Settings>,
}

impl Db {
    pub(crate) fn setup() -> Self {
        let vendored = ty_vendored::file_system().clone();
        let program_settings = ProgramSettings::empty(&vendored);
        let mut db = Self {
            system: MdtestSystem::in_memory(),
            storage: salsa::Storage::new(Some(Box::new({
                move |event| {
                    tracing::trace!("event: {:?}", event);
                }
            }))),
            vendored,
            files: Arc::default(),
            settings: None,
        };

        db.settings = Some(Settings::new(&db, program_settings));
        db
    }

    fn settings(&self) -> Settings {
        self.settings.unwrap()
    }

    pub(crate) fn update_program(&mut self, settings: ProgramSettings) {
        let db_settings = self.settings();
        if db_settings.program(self) != &settings {
            settings.search_paths.try_register_static_roots(self);
            db_settings.set_program(self).to(settings);
        }
    }

    pub(crate) fn set_verbosity(&mut self, verbose: bool) {
        self.settings().set_verbose(self).to(verbose);
    }

    pub(crate) fn update_analysis_options(&mut self, options: Option<&Analysis>) {
        let analysis = mdtest_analysis_settings(options);

        let settings = self.settings();
        if settings.analysis(self) != &analysis {
            settings.set_analysis(self).to(analysis);
        }
    }

    pub(crate) fn update_dependency_metadata(&mut self, metadata: Option<&DependencyMetadata>) {
        let settings = self.settings();
        if settings.dependency_metadata(self).as_ref() != metadata {
            settings.set_dependency_metadata(self).to(metadata.cloned());
        }
    }

    pub(crate) fn update_mdtest_rule_selection(
        &mut self,
        rules: Option<&Rules>,
        required_rule: Option<&str>,
    ) {
        let rule_selection = mdtest_rule_selection(rules, required_rule);

        let settings = self.settings();
        if settings.rule_selection(self) != &rule_selection {
            settings
                .set_rule_selection(self)
                .to(MdtestRuleSelection(rule_selection));
        }
    }

    pub(crate) fn use_os_system_with_temp_dir(&mut self, cwd: SystemPathBuf, temp_dir: TempDir) {
        self.system.with_os(cwd, temp_dir);
        Files::sync_all(self);
    }

    pub(crate) fn use_in_memory_system(&mut self) {
        self.system.with_in_memory();
        Files::sync_all(self);
    }

    pub(crate) fn create_directory_all(&self, path: &SystemPath) -> ruff_db::system::Result<()> {
        self.system.create_directory_all(path)
    }
}

#[salsa::db]
impl SourceDb for Db {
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
impl ty_module_resolver::Db for Db {}

#[salsa::db]
impl ty_python_core::Db for Db {
    fn should_check_file(&self, file: File) -> bool {
        !file.path(self).is_vendored_path()
    }
}

#[salsa::db]
impl SemanticDb for Db {
    fn check_file(&self, file: File) -> Vec<Diagnostic> {
        if !self.should_check_file(file) {
            return Vec::new();
        }

        ty_lint_rules::SOURCE_RULES
            .check_file(self, self.program_file(file))
            .map(<[Diagnostic]>::into_vec)
            .unwrap_or_else(|error| vec![error])
    }

    fn program_file(&self, file: File) -> ProgramFile<'_> {
        self.program().program_file(self, file)
    }

    fn project_root(&self, _file: File) -> &SystemPath {
        SystemPath::new("/src")
    }

    fn python_version_with_source(&self, _file: File) -> &PythonVersionWithSource {
        &self.settings().program(self).python_version
    }

    fn rule_selection(&self, file: File) -> &RuleSelection {
        file_settings(self, file).rules(self)
    }

    fn lint_registry(&self) -> &LintRegistry {
        mdtest_lint_registry()
    }

    fn verbose(&self) -> bool {
        self.settings().verbose(self)
    }

    fn is_open_file(&self, _file: File) -> bool {
        false
    }

    fn analysis_settings(&self, file: File) -> &AnalysisSettings {
        file_settings(self, file).analysis(self)
    }

    fn dependency_metadata(&self, file: File) -> Option<&DependencyMetadata> {
        match file_settings(self, file) {
            FileSettings::Global => self.settings().dependency_metadata(self).as_ref(),
            FileSettings::InheritProjectConfig => None,
            FileSettings::File {
                dependency_metadata,
                ..
            } => dependency_metadata.as_ref(),
        }
    }

    fn dyn_clone(&self) -> Box<dyn SemanticDb> {
        Box::new(self.clone())
    }
}

#[salsa::db]
impl TestProgramDb for Db {
    fn program_settings(&self) -> &ProgramSettings {
        self.settings().program(self)
    }
}

#[salsa::db]
impl salsa::Database for Db {}

impl DbWithWritableSystem for Db {
    fn writable_system(&self) -> ruff_db::system::Result<&dyn WritableSystem> {
        Ok(&self.system)
    }
}

#[salsa::tracked(returns(ref))]
fn file_settings(db: &dyn SemanticDb, file: File) -> FileSettings {
    let source = source_text(db, file);
    if source.is_notebook() {
        return FileSettings::Global;
    }
    let Some(metadata) = ScriptMetadata::from_source(&source) else {
        return FileSettings::Global;
    };
    let Some(options) = metadata.into_options() else {
        return FileSettings::InheritProjectConfig;
    };

    FileSettings::File {
        rules: MdtestRuleSelection(mdtest_rule_selection(options.rules.as_ref(), None)),
        analysis: mdtest_analysis_settings(options.analysis.as_ref()),
        dependency_metadata: options.dependency_metadata.map(|fixture| fixture.metadata),
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum FileSettings {
    Global,
    /// A script without `[tool.ty]` inherits settings but has its own dependency metadata.
    InheritProjectConfig,
    File {
        rules: MdtestRuleSelection,
        analysis: AnalysisSettings,
        dependency_metadata: Option<DependencyMetadata>,
    },
}

impl FileSettings {
    fn rules<'db>(&'db self, db: &'db Db) -> &'db RuleSelection {
        match self {
            Self::Global | Self::InheritProjectConfig => db.settings().rule_selection(db),
            Self::File { rules, .. } => rules,
        }
    }

    fn analysis<'db>(&'db self, db: &'db Db) -> &'db AnalysisSettings {
        match self {
            Self::Global | Self::InheritProjectConfig => db.settings().analysis(db),
            Self::File { analysis, .. } => analysis,
        }
    }
}

#[salsa::input(debug)]
struct Settings {
    #[returns(ref)]
    program: ProgramSettings,
    #[default]
    #[returns(ref)]
    analysis: AnalysisSettings,
    #[default]
    #[returns(ref)]
    dependency_metadata: Option<DependencyMetadata>,
    #[default]
    #[returns(deref)]
    rule_selection: MdtestRuleSelection,
    #[default]
    #[returns(copy)]
    verbose: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct MdtestRuleSelection(RuleSelection);

impl Default for MdtestRuleSelection {
    fn default() -> Self {
        Self(mdtest_rule_selection(None, None))
    }
}

impl std::ops::Deref for MdtestRuleSelection {
    type Target = RuleSelection;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

fn mdtest_analysis_settings(options: Option<&Analysis>) -> AnalysisSettings {
    let Some(options) = options else {
        return AnalysisSettings::default();
    };

    let AnalysisSettings {
        return_type_inference: return_type_inference_default,
        strict_generic_narrowing: strict_generic_narrowing_default,
        strict_equality_semantics: strict_equality_semantics_default,
        respect_type_ignore_comments: respect_type_ignore_comments_default,
        allowed_unresolved_imports: allowed_unresolved_imports_default,
        replace_imports_with_any: replace_imports_with_any_default,
    } = AnalysisSettings::default();

    let allowed_unresolved_imports =
        if let Some(allowed_unresolved_imports) = options.allowed_unresolved_imports.as_deref() {
            let mut builder = ModuleGlobSetBuilder::new();
            for pattern in allowed_unresolved_imports {
                builder
                    .add(pattern)
                    .expect("Invalid `allowed-unresolved-imports` pattern `{pattern}`");
            }
            builder.build().unwrap()
        } else {
            allowed_unresolved_imports_default
        };

    let replace_imports_with_any =
        if let Some(replace_imports_with_any) = options.replace_imports_with_any.as_deref() {
            let mut builder = ModuleGlobSetBuilder::new();
            for pattern in replace_imports_with_any {
                builder
                    .add(pattern)
                    .expect("Invalid `replace-imports-with-any` pattern `{pattern}`");
            }
            builder.build().unwrap()
        } else {
            replace_imports_with_any_default
        };

    AnalysisSettings {
        return_type_inference: options
            .return_type_inference
            .unwrap_or(return_type_inference_default),
        strict_generic_narrowing: options
            .strict_generic_narrowing
            .unwrap_or(strict_generic_narrowing_default),
        strict_equality_semantics: options
            .strict_equality_semantics
            .unwrap_or(strict_equality_semantics_default),
        respect_type_ignore_comments: options
            .respect_type_ignore_comments
            .unwrap_or(respect_type_ignore_comments_default),
        allowed_unresolved_imports,
        replace_imports_with_any,
    }
}

declare_lint! {
    /// A placeholder for renamed rules in mdtests.
    static NEW_RULE_NAME = {
        summary: "example of a renamed rule",
        status: LintStatus::stable("0.0.0"),
    }
}

/// Includes a no-op rule for testing renamed rules in suppression comments.
fn mdtest_lint_registry() -> &'static LintRegistry {
    static REGISTRY: LazyLock<LintRegistry> = LazyLock::new(|| {
        let mut registry = LintRegistryBuilder::default();
        ty_lint_rules::register_lints(&mut registry);
        registry.register_lint(&NEW_RULE_NAME);
        registry.register_alias(LintName::of("old-rule-name"), &NEW_RULE_NAME);
        registry.build()
    });
    &REGISTRY
}

fn mdtest_rule_selection(rules: Option<&Rules>, required_rule: Option<&str>) -> RuleSelection {
    // In general (as shown by the initialization of `selection` below), we enable even rules that
    // are ignored by default in mdtests so that their behaviour is covered alongside the default
    // rules. There are a few small exceptions to this, however:
    static DISABLED_IN_MDTESTS: &[&str] = &[
        // `missing-override-decorator` is an exception: because it is extremely pedantic we have
        // chosen to keep it opt-in to minimize churn in unrelated tests.
        "missing-override-decorator",
        // `experimental-syntax` is also an exception: we make use of `&` and `~` for intersection and
        // negation types in our tests for better readability.
        "experimental-syntax",
        // The `unsound-*` rules and `redundant-condition-strict` are also exceptions because they
        // are very strict, would result in lots of additional diagnostics in mdtests, and are not
        // the default behaviour we'll show to our users.
        "unsound-assignment",
        "unsound-return",
        "unsound-yield",
        "redundant-condition-strict",
        // This opt-in rule would report diagnostics on many unrelated match tests.
        "non-exhaustive-match",
    ];

    let registry = mdtest_lint_registry();
    let mut selection = RuleSelection::all(registry, Severity::Info);

    for rule in DISABLED_IN_MDTESTS {
        let lint = registry
            .get(rule)
            .unwrap_or_else(|error| panic!("Unknown lint rule `{rule}`: {error}"));
        selection.disable(lint);
    }

    if let Some(rules) = rules {
        let set_lint_level =
            |selection: &mut RuleSelection, lint, level| match Severity::try_from(level) {
                Ok(severity) => {
                    selection.enable(lint, severity, ty_python_semantic::lint::LintSource::File);
                }
                Err(()) => selection.disable(lint),
            };

        // If "all" key is present, use it's value as the default for all rules.
        if let Some(level) = rules.get("all") {
            for lint in registry.lints() {
                set_lint_level(&mut selection, *lint, *level);
            }
        }

        // Apply overrides for specific (non-"all") rules.
        for (rule_name, level) in rules {
            if rule_name == "all" {
                continue;
            }

            let lint = registry
                .get(rule_name)
                .unwrap_or_else(|error| panic!("Unknown lint rule `{rule_name}`: {error}"));
            set_lint_level(&mut selection, lint, *level);
        }
    }

    if let Some(required_rule) = required_rule {
        let lint = registry
            .get(required_rule)
            .unwrap_or_else(|error| panic!("Unknown lint rule `{required_rule}`: {error}"));
        selection.enable(
            lint,
            Severity::Info,
            ty_python_semantic::lint::LintSource::File,
        );
    }

    selection
}

#[derive(Debug, Clone)]
pub(crate) struct MdtestSystem(Arc<MdtestSystemInner>);

#[derive(Debug)]
enum MdtestSystemInner {
    InMemory(InMemorySystem),
    Os {
        os_system: OsSystem,
        _temp_dir: TempDir,
    },
}

impl MdtestSystem {
    fn in_memory() -> Self {
        Self(Arc::new(MdtestSystemInner::InMemory(
            InMemorySystem::default(),
        )))
    }

    fn as_system(&self) -> &dyn WritableSystem {
        match &*self.0 {
            MdtestSystemInner::InMemory(system) => system,
            MdtestSystemInner::Os { os_system, .. } => os_system,
        }
    }

    fn with_os(&mut self, cwd: SystemPathBuf, temp_dir: TempDir) {
        self.0 = Arc::new(MdtestSystemInner::Os {
            os_system: OsSystem::new(cwd),
            _temp_dir: temp_dir,
        });
    }

    fn with_in_memory(&mut self) {
        if let MdtestSystemInner::InMemory(in_memory) = &*self.0 {
            in_memory.fs().remove_all();
        } else {
            self.0 = Arc::new(MdtestSystemInner::InMemory(InMemorySystem::default()));
        }
    }

    fn normalize_path<'a>(&self, path: &'a SystemPath) -> Cow<'a, SystemPath> {
        match &*self.0 {
            MdtestSystemInner::InMemory(_) => Cow::Borrowed(path),
            MdtestSystemInner::Os { os_system, .. } => {
                // Make all paths relative to the current directory
                // to avoid writing or reading from outside the temp directory.
                let without_root: Utf8PathBuf = path
                    .components()
                    .skip_while(|component| {
                        matches!(
                            component,
                            Utf8Component::RootDir | Utf8Component::Prefix(..)
                        )
                    })
                    .collect();
                Cow::Owned(os_system.current_directory().join(&without_root))
            }
        }
    }
}

impl System for MdtestSystem {
    fn path_metadata(
        &self,
        path: &SystemPath,
    ) -> ruff_db::system::Result<ruff_db::system::Metadata> {
        self.as_system().path_metadata(&self.normalize_path(path))
    }

    fn canonicalize_path(&self, path: &SystemPath) -> ruff_db::system::Result<SystemPathBuf> {
        let canonicalized = self
            .as_system()
            .canonicalize_path(&self.normalize_path(path))?;

        if let MdtestSystemInner::Os { os_system, .. } = &*self.0 {
            // Make the path relative to the current directory
            Ok(canonicalized
                .strip_prefix(os_system.current_directory())
                .unwrap()
                .to_owned())
        } else {
            Ok(canonicalized)
        }
    }

    fn is_same_file(
        &self,
        first: &SystemPath,
        second: &SystemPath,
    ) -> ruff_db::system::Result<bool> {
        self.as_system()
            .is_same_file(&self.normalize_path(first), &self.normalize_path(second))
    }

    fn read_to_string(&self, path: &SystemPath) -> ruff_db::system::Result<String> {
        self.as_system().read_to_string(&self.normalize_path(path))
    }

    fn read_to_notebook(&self, path: &SystemPath) -> Result<Notebook, NotebookError> {
        self.as_system()
            .read_to_notebook(&self.normalize_path(path))
    }

    fn read_virtual_path_to_string(
        &self,
        path: &ruff_db::system::SystemVirtualPath,
    ) -> ruff_db::system::Result<String> {
        self.as_system().read_virtual_path_to_string(path)
    }

    fn read_virtual_path_to_notebook(
        &self,
        path: &ruff_db::system::SystemVirtualPath,
    ) -> Result<Notebook, NotebookError> {
        self.as_system().read_virtual_path_to_notebook(path)
    }

    fn which(&self, name: &str) -> WhichResult {
        self.as_system().which(name)
    }

    fn current_directory(&self) -> &SystemPath {
        self.as_system().current_directory()
    }

    fn user_config_directory(&self) -> Option<SystemPathBuf> {
        self.as_system().user_config_directory()
    }

    fn cache_dir(&self) -> Option<SystemPathBuf> {
        self.as_system().cache_dir()
    }

    fn read_directory<'a>(
        &'a self,
        path: &SystemPath,
    ) -> ruff_db::system::Result<
        Box<dyn Iterator<Item = ruff_db::system::Result<ruff_db::system::DirectoryEntry>> + 'a>,
    > {
        self.as_system().read_directory(&self.normalize_path(path))
    }

    fn walk_directory(
        &self,
        path: &SystemPath,
    ) -> ruff_db::system::walk_directory::WalkDirectoryBuilder {
        self.as_system().walk_directory(&self.normalize_path(path))
    }

    fn as_writable(&self) -> Option<&dyn WritableSystem> {
        Some(self)
    }

    fn as_any(&self) -> &dyn std::any::Any {
        self
    }

    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }

    fn dyn_clone(&self) -> Box<dyn System> {
        Box::new(self.clone())
    }
}

impl WritableSystem for MdtestSystem {
    fn create_new_file(&self, path: &SystemPath) -> ruff_db::system::Result<()> {
        self.as_system().create_new_file(&self.normalize_path(path))
    }

    fn write_file_bytes(&self, path: &SystemPath, content: &[u8]) -> ruff_db::system::Result<()> {
        self.as_system()
            .write_file_bytes(&self.normalize_path(path), content)
    }

    fn remove_file(&self, path: &SystemPath) -> ruff_db::system::Result<()> {
        self.as_system().remove_file(&self.normalize_path(path))
    }

    fn create_directory_all(&self, path: &SystemPath) -> ruff_db::system::Result<()> {
        self.as_system()
            .create_directory_all(&self.normalize_path(path))
    }

    fn dyn_clone(&self) -> Box<dyn WritableSystem> {
        Box::new(self.clone())
    }
}

#[cfg(test)]
mod tests {
    use ruff_db::diagnostic::Diagnostic;
    use ruff_db::files::system_path_to_file;
    use ruff_db::system::DbWithWritableSystem as _;
    use ruff_python_ast::{AnyNodeRef, ExprCall};
    use ruff_text_size::Ranged as _;
    use ty_linter::{Lint, Rule, RuleRegistry, SemanticContext};
    use ty_python_semantic::lint::Level;
    use ty_python_semantic::types::Type;
    use ty_python_semantic::{Db as _, HasType as _, SemanticModel};

    use super::{Db, NEW_RULE_NAME, Rules};

    struct ReturnsNone<'db> {
        none: Type<'db>,
    }

    impl<'db> Lint<'db> for ReturnsNone<'db> {
        type Node = ExprCall;

        fn prepare(model: &'db SemanticModel<'db>) -> Option<Self> {
            Some(Self {
                none: Type::none(model.db(), &model.program_environment()),
            })
        }

        fn check(&self, ctx: &SemanticContext<'_>, call: &ExprCall) {
            assert!(matches!(
                ctx.ancestors.last(),
                Some(AnyNodeRef::StmtExpr(_))
            ));
            if call.inferred_type(ctx.model) == Some(self.none) {
                ctx.report(call.range(), "call returning None");
            }
        }
    }

    #[test]
    fn source_and_type_checks_share_suppressions() -> anyhow::Result<()> {
        static RULES: RuleRegistry = RuleRegistry::new(&[Rule {
            lint: &NEW_RULE_NAME,
            register: |registration| {
                registration.tokens(|ctx| {
                    ctx.report(ctx.tokens()[0].range(), "token");
                });
                registration.stmt_function_def().syntax(|ctx, function| {
                    ctx.report(function.name.range(), "function");
                });
                registration.expr_call().prepare::<ReturnsNone<'_>>();
            },
        }]);

        let mut db = Db::setup();
        db.write_file(
            "/src/test.py",
            "\
def f() -> None: pass
len([])
f()
f()  # ty: ignore[new-rule-name]
missing  # ty: ignore[unresolved-reference]
",
        )?;
        let file = system_path_to_file(&db, "/src/test.py")?;
        let diagnostics = RULES.check_file(&db, db.program_file(file)).unwrap();
        let messages: Vec<_> = diagnostics
            .iter()
            .map(Diagnostic::headline_message)
            .collect();
        assert_eq!(messages, ["token", "function", "call returning None"]);
        Ok(())
    }

    #[test]
    fn disabled_source_lints_do_not_register() -> anyhow::Result<()> {
        static RULES: RuleRegistry = RuleRegistry::new(&[Rule {
            lint: &NEW_RULE_NAME,
            register: |_| panic!("disabled lint registered a callback"),
        }]);

        let mut db = Db::setup();
        let selection = Rules::from([("new-rule-name".to_string(), Level::Ignore)]);
        db.update_mdtest_rule_selection(Some(&selection), None);
        db.write_file("/src/test.py", "f()\n")?;
        let file = system_path_to_file(&db, "/src/test.py")?;
        let diagnostics = RULES.check_file(&db, db.program_file(file)).unwrap();
        assert_eq!(diagnostics.len(), 1);
        assert_eq!(diagnostics[0].id().as_str(), "unresolved-reference");
        Ok(())
    }
}
