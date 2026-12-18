//! TOML-deserializable ty configuration, similar to `ty.toml`, to be able to
//! control some configuration options from Markdown files. For now, this supports the
//! following limited structure:
//!
//! ```toml
//! log = true # or log = "ty=WARN"
//!
//! [rules]
//! possibly-unresolved-reference = "warn"
//!
//! [environment]
//! python-version = "3.10"
//!
//! [project]
//! dependencies = ["pydantic==2.12.2"]
//! ```

use std::collections::BTreeMap;

use char_str::CharStr;
use ruff_db::files::File;
use ruff_db::system::{SystemPath, SystemPathBuf};
use ruff_python_ast::PythonVersion;
use ruff_python_ast::script::ScriptTag;
use ruff_ranged_value::{RangedValue, ValueSource, ValueSourceGuard};
use serde::{Deserialize, Serialize};
use ty_module_resolver::ModuleName;
use ty_python_core::platform::PythonPlatform;
use ty_python_semantic::ReturnTypeInference;
use ty_python_semantic::dependency::{
    DependencyDeclaration, DependencyDistribution, DependencyMetadata, DependencyProject,
    DependencyProjectKind,
};
use ty_python_semantic::lint::Level;

#[derive(Deserialize, Debug, Default, Clone)]
#[serde(rename_all = "kebab-case", deny_unknown_fields)]
pub(crate) struct MarkdownTestConfig {
    pub(crate) environment: Option<Environment>,

    pub(crate) log: Option<Log>,

    pub(crate) rules: Option<Rules>,

    pub(crate) analysis: Option<Analysis>,

    /// The [`ruff_db::system::System`] to use for tests.
    ///
    /// Defaults to the case-sensitive [`ruff_db::system::InMemorySystem`].
    pub(crate) system: Option<SystemKind>,

    /// Project configuration for installing external dependencies.
    pub(crate) project: Option<Project>,

    /// Dependency declarations and module ownership without installing packages.
    pub(crate) dependency_metadata: Option<DependencyMetadataFixture>,

    /// Simulate the use passing `-v` on the command line,
    /// which can be used to show more information in test diagnostics.
    pub(crate) verbose: Option<bool>,
}

impl MarkdownTestConfig {
    pub(crate) fn python_version(&self) -> Option<PythonVersion> {
        self.environment.as_ref()?.python_version
    }

    pub(crate) fn python_platform(&self) -> Option<PythonPlatform> {
        self.environment.as_ref()?.python_platform.clone()
    }

    pub(crate) fn typeshed(&self) -> Option<&SystemPath> {
        self.environment.as_ref()?.typeshed.as_deref()
    }

    pub(crate) fn extra_paths(&self) -> Option<&[SystemPathBuf]> {
        self.environment.as_ref()?.extra_paths.as_deref()
    }

    pub(crate) fn python(&self) -> Option<&SystemPath> {
        self.environment.as_ref()?.python.as_deref()
    }

    pub(crate) fn dependencies(&self) -> Option<&[String]> {
        self.project.as_ref()?.dependencies.as_deref()
    }

    pub(crate) fn verbose(&self) -> bool {
        self.verbose.unwrap_or_default()
    }
}

#[derive(Deserialize, Debug)]
#[serde(rename_all = "kebab-case", deny_unknown_fields)]
pub(crate) struct ScriptOptions {
    pub(crate) rules: Option<Rules>,
    pub(crate) analysis: Option<Analysis>,
    pub(crate) dependency_metadata: Option<DependencyMetadataFixture>,
}

#[derive(Default, Deserialize)]
pub(crate) struct ScriptMetadata {
    #[serde(default)]
    dependencies: Vec<RangedValue<String>>,
    tool: Option<ScriptTool>,
}

impl ScriptMetadata {
    pub(crate) fn from_tag(
        file: File,
        tag: &ScriptTag,
    ) -> (Option<ScriptOptions>, Box<[DependencyDeclaration]>) {
        let metadata: Self = {
            let _guard = ValueSourceGuard::with_source_map(
                ValueSource::ScriptMetadata(file),
                tag.source_map().clone(),
            );
            toml::from_str(tag.metadata()).unwrap_or_default()
        };

        let mut options = metadata.tool.and_then(|tool| tool.ty);
        if let Some(options) = &mut options
            && let Some(fixture) = &mut options.dependency_metadata
        {
            for project in &mut fixture.metadata.projects {
                project.kind = DependencyProjectKind::Script;
            }
        }

        let dependencies = metadata
            .dependencies
            .into_iter()
            .filter_map(|req| DependencyDeclaration::from_requirement(&req, req.range()?))
            .collect();
        (options, dependencies)
    }
}

#[derive(Deserialize)]
struct ScriptTool {
    ty: Option<ScriptOptions>,
}

pub(crate) type Rules = BTreeMap<String, Level>;

#[derive(Deserialize, Debug, Default, Clone)]
#[serde(rename_all = "kebab-case", deny_unknown_fields)]
pub(crate) struct Environment {
    /// Target Python version to assume when resolving types.
    ///
    /// The Python version affects allowed syntax, type definitions of the standard library, and
    /// type definitions of first- and third-party modules that are conditional on the Python version.
    ///
    /// By default, the Python version is inferred as the lower bound of the project's
    /// `requires-python` field from the `pyproject.toml`, if available. Otherwise, the latest
    /// stable version supported by ty is used (see `ty check --help` output).
    ///
    /// ty will not infer the Python version from the Python environment at this time.
    python_version: Option<PythonVersion>,

    /// Target platform to assume when resolving types.
    python_platform: Option<PythonPlatform>,

    /// Path to a custom typeshed directory.
    typeshed: Option<SystemPathBuf>,

    /// Additional search paths to consider when resolving modules.
    extra_paths: Option<Vec<SystemPathBuf>>,

    /// Path to the Python environment.
    ///
    /// ty uses the Python environment to resolve type information and third-party dependencies.
    ///
    /// If a path to a Python interpreter is provided, e.g., `.venv/bin/python3`, ty will attempt to
    /// find an environment two directories up from the interpreter's path, e.g., `.venv`. At this
    /// time, ty does not invoke the interpreter to determine the location of the environment. This
    /// means that ty will not resolve dynamic executables such as a shim.
    ///
    /// ty will search in the resolved environment's `site-packages` directories for type
    /// information and third-party imports.
    #[serde(skip_serializing_if = "Option::is_none")]
    python: Option<SystemPathBuf>,
}

#[derive(Deserialize, Default, Debug, Clone)]
#[serde(rename_all = "kebab-case", deny_unknown_fields)]
pub(crate) struct Analysis {
    pub(crate) return_type_inference: Option<ReturnTypeInference>,

    /// Whether narrowing with generic classes uses the top materialization.
    pub(crate) strict_generic_narrowing: Option<bool>,

    /// Whether equality-based checks should preserve possible subclass behavior.
    #[serde(alias = "strict-literal-narrowing")]
    pub(crate) strict_equality_semantics: Option<bool>,

    /// Whether ty should support `type: ignore` comments.
    pub(crate) respect_type_ignore_comments: Option<bool>,

    pub(crate) allowed_unresolved_imports: Option<Vec<String>>,

    pub(crate) replace_imports_with_any: Option<Vec<String>>,
}

#[derive(Deserialize, Debug, Clone)]
#[serde(untagged)]
pub(crate) enum Log {
    /// Enable logging with tracing when `true`.
    Bool(bool),
    /// Enable logging and only show filters that match the given [env-filter](https://docs.rs/tracing-subscriber/latest/tracing_subscriber/filter/struct.EnvFilter.html)
    Filter(String),
}

/// The system to use for tests.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Deserialize, Serialize, Default)]
#[serde(rename_all = "kebab-case")]
pub(crate) enum SystemKind {
    /// Use an in-memory system with a case-sensitive file system.
    ///
    /// This is recommended for all tests because it's fast.
    #[default]
    InMemory,

    /// Use the os system.
    ///
    /// This system should only be used when testing system or OS specific behavior.
    Os,
}

/// Project configuration for tests that need external dependencies.
#[derive(Deserialize, Debug, Default, Clone)]
#[serde(rename_all = "kebab-case", deny_unknown_fields)]
pub(crate) struct Project {
    /// List of Python package dependencies in `pyproject.toml` format.
    ///
    /// These will be installed using `uv sync` into a temporary virtual environment.
    /// The site-packages directory will then be copied into the test's filesystem.
    ///
    /// Example: `dependencies = ["pydantic==2.12.2"]`
    dependencies: Option<Vec<String>>,
}

#[derive(Deserialize, Debug, Clone)]
#[serde(try_from = "DependencyMetadataOptions")]
pub(crate) struct DependencyMetadataFixture {
    pub(crate) metadata: DependencyMetadata,
}

impl TryFrom<DependencyMetadataOptions> for DependencyMetadataFixture {
    type Error = String;

    fn try_from(options: DependencyMetadataOptions) -> Result<Self, Self::Error> {
        let module_owners = options
            .module_owners
            .into_iter()
            .map(|(module, owners)| {
                let module_name = ModuleName::new(&module)
                    .ok_or_else(|| format!("Invalid dependency module name `{module}`"))?;
                Ok((module_name, owners.into_boxed_slice()))
            })
            .collect::<Result<_, Self::Error>>()?;

        Ok(Self {
            metadata: DependencyMetadata {
                projects: options
                    .projects
                    .into_iter()
                    .map(|project| DependencyProject {
                        path: project.path,
                        kind: DependencyProjectKind::Project,
                        distribution: project.distribution,
                        dependencies: project.dependencies.into_iter().collect(),
                        group_dependencies: project.group_dependencies.into_iter().collect(),
                    })
                    .collect(),
                distributions: options
                    .distributions
                    .into_iter()
                    .map(|(id, distribution)| {
                        (
                            id,
                            DependencyDistribution {
                                name: distribution.name,
                                editable_path: distribution.editable_path,
                            },
                        )
                    })
                    .collect(),
                module_owners,
            },
        })
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "kebab-case", deny_unknown_fields)]
struct DependencyMetadataOptions {
    #[serde(default)]
    projects: Vec<DependencyProjectOptions>,
    #[serde(default)]
    distributions: BTreeMap<CharStr, DependencyDistributionOptions>,
    #[serde(default)]
    module_owners: BTreeMap<CharStr, Vec<CharStr>>,
}

#[derive(Deserialize)]
#[serde(rename_all = "kebab-case", deny_unknown_fields)]
struct DependencyProjectOptions {
    path: SystemPathBuf,
    distribution: Option<CharStr>,
    #[serde(default)]
    dependencies: Vec<CharStr>,
    #[serde(default)]
    group_dependencies: Vec<CharStr>,
}

#[derive(Deserialize)]
#[serde(rename_all = "kebab-case", deny_unknown_fields)]
struct DependencyDistributionOptions {
    name: CharStr,
    editable_path: Option<SystemPathBuf>,
}
