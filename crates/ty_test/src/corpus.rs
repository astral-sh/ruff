use std::sync::Arc;

use anyhow::Context;
use camino::Utf8Path;

use ruff_db::diagnostic::Diagnostic;
use ruff_db::files::{File, Files, system_path_to_file};
use ruff_db::system::{DbWithTestSystem, System, SystemPath, TestSystem};
use ruff_db::vendored::VendoredFileSystem;
use ty_python_core::program::ProgramSettings;
use ty_python_core::{Db as _, ProgramFile, TestProgramDb};
use ty_python_semantic::dependency::DependencyMetadata;
use ty_python_semantic::lint::{LintRegistry, RuleSelection};
use ty_python_semantic::pull_types::pull_types;
use ty_python_semantic::{
    AnalysisSettings, Db as _, PythonVersionWithSource, check_file_unwrap, default_lint_registry,
};

#[expect(clippy::print_stdout)]
fn check_corpus_source(
    db: &mut CorpusDb,
    description: &str,
    filename: &str,
    code: &str,
) -> anyhow::Result<()> {
    let root = SystemPath::new("/src");
    let mut check_with_file_name = |path: &SystemPath| -> anyhow::Result<()> {
        db.memory_file_system().write_file_all(path, code)?;
        File::sync_path(db, path);

        // this test is only asserting that we can pull every expression type without a panic
        // (and some non-expressions that clearly define a single type)
        let file = system_path_to_file(db, path)?;

        if let Err(err) = std::panic::catch_unwind(|| {
            pull_types(db, db.program_file(file));
        }) {
            println!("Check failed for {description} as {path}.");
            std::panic::resume_unwind(err);
        }

        db.memory_file_system().remove_file(path)?;
        file.sync(db);
        Ok(())
    };

    if SystemPath::new(filename).extension() == Some("pyi") {
        let pyi_dest = root.join(filename);
        check_with_file_name(&pyi_dest)?;
    } else {
        let py_dest = root.join(filename);
        check_with_file_name(&py_dest)?;

        let pyi_dest = root.join(format!("{filename}i"));
        check_with_file_name(&pyi_dest)?;
    }

    Ok(())
}

#[salsa::db]
#[derive(Clone)]
struct CorpusDb {
    storage: salsa::Storage<Self>,
    files: Files,
    rule_selection: RuleSelection,
    system: TestSystem,
    vendored: VendoredFileSystem,
    analysis_settings: Arc<AnalysisSettings>,
    program_settings: ProgramSettings,
}

impl CorpusDb {
    fn new() -> Self {
        let vendored = ty_vendored::file_system().clone();
        let program_settings = ProgramSettings::empty(&vendored);
        Self {
            storage: salsa::Storage::new(None),
            system: TestSystem::default(),
            vendored,
            rule_selection: RuleSelection::from_registry(default_lint_registry()),
            files: Files::default(),
            analysis_settings: Arc::new(AnalysisSettings::default()),
            program_settings,
        }
    }
}

impl DbWithTestSystem for CorpusDb {
    fn test_system(&self) -> &TestSystem {
        &self.system
    }

    fn test_system_mut(&mut self) -> &mut TestSystem {
        &mut self.system
    }
}

#[salsa::db]
impl ruff_db::Db for CorpusDb {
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
impl ty_module_resolver::Db for CorpusDb {}

#[salsa::db]
impl ty_python_core::Db for CorpusDb {
    fn should_check_file(&self, file: File) -> bool {
        !file.path(self).is_vendored_path()
    }
}

#[salsa::db]
impl TestProgramDb for CorpusDb {
    fn program_settings(&self) -> &ProgramSettings {
        &self.program_settings
    }
}

#[salsa::db]
impl ty_python_semantic::Db for CorpusDb {
    fn check_file(&self, file: File) -> Vec<Diagnostic> {
        if self.should_check_file(file) {
            check_file_unwrap(self, self.program_file(file))
        } else {
            Vec::new()
        }
    }

    fn program_file(&self, file: File) -> ProgramFile<'_> {
        self.program().program_file(self, file)
    }

    fn python_version_with_source(&self, _file: File) -> &PythonVersionWithSource {
        &self.program_settings.python_version
    }

    fn rule_selection(&self, _file: File) -> &RuleSelection {
        &self.rule_selection
    }

    fn lint_registry(&self) -> &LintRegistry {
        default_lint_registry()
    }

    fn verbose(&self) -> bool {
        false
    }

    fn is_open_file(&self, _file: File) -> bool {
        false
    }

    fn analysis_settings(&self, _file: File) -> &AnalysisSettings {
        &self.analysis_settings
    }

    fn dependency_metadata(&self, _file: File) -> Option<&DependencyMetadata> {
        None
    }

    fn dyn_clone(&self) -> Box<dyn ty_python_semantic::Db> {
        Box::new(self.clone())
    }
}

#[salsa::db]
impl salsa::Database for CorpusDb {}

/// Pull expression types from each Python file embedded in a Ruff mdtest.
pub fn run_mdtest(fixture_path: &Utf8Path, content: &str) -> anyhow::Result<()> {
    let title = fixture_path
        .file_name()
        .context("Missing mdtest file name")?;
    let suite = mdtest::parser::parse::<toml::Table>(title, content, |_| Ok(()))
        .with_context(|| format!("Failed to parse mdtest: {fixture_path}"))?;
    let mut corpus = Corpus::new()?;
    for test in suite.tests() {
        for embedded in test.files() {
            if !matches!(embedded.lang, "py" | "python" | "pyi") {
                continue;
            }
            let embedded_path = embedded.full_path(SystemPath::new("/src"));
            let filename = embedded_path
                .file_name()
                .context("Missing embedded file name")?;
            let description = format!(
                "{fixture_path} ({}: {embedded_path})",
                test.uncontracted_name()
            );
            corpus.check_source(&description, filename, &embedded.code)?;
        }
    }
    Ok(())
}

/// A corpus of source files whose types are pulled without a preceding file check.
pub struct Corpus {
    db: CorpusDb,
}

impl Corpus {
    pub fn new() -> anyhow::Result<Self> {
        let db = CorpusDb::new();
        db.memory_file_system().create_directory_all("/src")?;
        Ok(Self { db })
    }

    /// Check Python sources again as stubs; check stub sources once.
    pub fn check_source(
        &mut self,
        description: &str,
        filename: &str,
        code: &str,
    ) -> anyhow::Result<()> {
        check_corpus_source(&mut self.db, description, filename, code)
    }
}
