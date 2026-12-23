//! A test helper that checks an in-memory project and renders its diagnostics.

use std::fmt::Write;

use ruff_db::diagnostic::DisplayDiagnosticConfig;
use ruff_db::system::{InMemorySystem, MemoryFileSystem, ProgramVersion, System, SystemPathBuf};
use ruff_python_trivia::textwrap::dedent;
use ruff_ranged_value::ValueSource;
use ty_combine::Combine;

use crate::metadata::Options;
use crate::{ProjectDatabase, ProjectMetadata};

pub(crate) struct ProjectTest {
    db: ProjectDatabase,
}

impl ProjectTest {
    pub(crate) fn builder() -> ProjectTestBuilder {
        ProjectTestBuilder::default()
    }

    /// Checks the project and renders all diagnostics, including those for its settings.
    pub(crate) fn render_diagnostics(&self) -> String {
        let config = DisplayDiagnosticConfig::new("ty").color(false).context(0);

        let mut rendered = String::new();
        for diagnostic in self.db.check() {
            write!(rendered, "{}", diagnostic.display(&self.db, &config)).unwrap();
        }
        // Snapshots use `/` as path separator on all platforms.
        rendered.replace('\\', "/")
    }
}

#[derive(Default)]
pub(crate) struct ProjectTestBuilder {
    /// Files to write before discovering the project.
    sources: Vec<Source>,

    /// Configuration overrides equivalent to passing `--config`.
    configs: Vec<String>,

    /// The running version of ty, if known.
    ty_version: Option<ProgramVersion>,
}

impl ProjectTestBuilder {
    /// Adds a file. Relative paths are relative to the project root, `/project`. The user-level
    /// configuration is `/config/ty/ty.toml`.
    pub(crate) fn source(
        &mut self,
        path: impl Into<SystemPathBuf>,
        contents: &str,
    ) -> &mut ProjectTestBuilder {
        self.sources.push(Source {
            path: path.into(),
            contents: dedent(contents).into_owned(),
        });
        self
    }

    /// Adds a configuration override, like `--config`. Later overrides take precedence.
    pub(crate) fn config(&mut self, config: impl Into<String>) -> &mut ProjectTestBuilder {
        self.configs.push(config.into());
        self
    }

    /// Sets the running version of ty. It's unknown by default.
    pub(crate) fn ty_version(&mut self, version: &str) -> &mut ProjectTestBuilder {
        self.ty_version = Some(ProgramVersion::new(
            version.parse().expect("valid ty version"),
        ));
        self
    }

    #[track_caller]
    pub(crate) fn build(&self) -> ProjectTest {
        self.try_build().expect("valid project configuration")
    }

    fn try_build(&self) -> anyhow::Result<ProjectTest> {
        let fs = MemoryFileSystem::with_current_directory("/project");
        for Source { path, contents } in &self.sources {
            fs.write_file_all(path, contents)?;
        }

        let mut system = InMemorySystem::from_memory_fs(fs);
        if let Some(version) = &self.ty_version {
            system = system.with_program_version(version.clone());
        }
        system.set_user_configuration_directory(Some("/config".into()));

        let mut metadata = ProjectMetadata::discover(system.current_directory(), &system)?;
        metadata.apply_configuration_files(&system)?;

        let mut overrides = Options::default();
        for config in &self.configs {
            let options =
                Options::from_toml_str(config, ValueSource::Cli, system.program_version())?;
            overrides = options.combine(overrides);
        }
        metadata.set_override_options(overrides);

        let db = ProjectDatabase::fallible(metadata, system)?;

        Ok(ProjectTest { db })
    }
}

struct Source {
    path: SystemPathBuf,
    contents: String,
}
