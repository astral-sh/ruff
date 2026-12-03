use std::collections::BTreeMap;
use std::ops::Deref;
use std::path::{Path, PathBuf};
use std::sync::{Arc, RwLock};

use anyhow::Context;
use ignore::{WalkBuilder, WalkState};

use ruff_linter::settings::types::GlobPath;
use ruff_linter::{settings::types::FilePattern, settings::types::PreviewMode};
use ruff_python_ast::PythonVersion;
use ruff_workspace::Settings;
use ruff_workspace::pyproject::find_fallback_target_version;
use ruff_workspace::resolver::{
    ConfigurationCache, ConfigurationOrigin, Project, match_exclusion, resolve_scoped_settings,
};
use ruff_workspace::script::{Script, ScriptConfiguration, ScriptSettingsError, script};
use ruff_workspace::{
    configuration::{Configuration, FormatConfiguration, LintConfiguration, RuleSelection},
    pyproject::{find_user_settings_toml, settings_toml},
    resolver::ConfigurationTransformer,
};
use rustc_hash::FxHashSet;

use crate::session::Client;
use crate::session::options::ConfigurationPreference;
use crate::session::settings::{EditorSettings, ResolvedConfiguration};

#[derive(Debug)]
pub(crate) struct RuffSettings {
    project: Project,
    /// Reuse the overrides that successfully resolved this project for its scripts.
    transformer: Arc<EditorConfigurationTransformer>,
}

impl RuffSettings {
    fn new(project: Project, transformer: Arc<EditorConfigurationTransformer>) -> Self {
        Self {
            project,
            transformer,
        }
    }

    pub(super) fn script(
        &self,
        path: &Path,
        source: &str,
    ) -> Result<Option<Script>, ScriptSettingsError> {
        let configuration = match self.transformer.preference {
            ConfigurationPreference::EditorOnly => ScriptConfiguration::RequiresPythonOnly,
            _ => ScriptConfiguration::Enabled,
        };
        script(
            &self.project,
            self.transformer.as_ref(),
            configuration,
            Some(path),
            self.linter.extension.get_source_type(path),
            source,
        )
    }

    pub(crate) fn path(&self) -> Option<&Path> {
        self.project.config_path()
    }
}

impl Deref for RuffSettings {
    type Target = Settings;

    fn deref(&self) -> &Settings {
        &self.project.settings
    }
}

pub(super) struct RuffSettingsIndex {
    scoped: ScopedSettings,
    fallback: Arc<RuffSettings>,
    is_default_workspace: bool,
}

#[derive(Default)]
struct ScopedSettings {
    /// Index from folder to the resolved Ruff settings, including any last-known-good settings.
    by_directory: BTreeMap<PathBuf, Arc<RuffSettings>>,
    /// Configuration paths that failed in the most recent scan of this workspace.
    invalid_configs: FxHashSet<PathBuf>,
}

impl ScopedSettings {
    fn insert(&mut self, directory: PathBuf, entry: DirectorySettings) {
        if let Some(settings) = entry.settings {
            self.by_directory.insert(directory, settings);
        }
        if let Some(path) = entry.invalid_config {
            self.invalid_configs.insert(path);
        }
    }
}

struct DirectorySettings {
    settings: Option<Arc<RuffSettings>>,
    invalid_config: Option<PathBuf>,
}

struct WorkspaceSettingsResolver<'a> {
    transformer: &'a Arc<EditorConfigurationTransformer>,
    previous: Option<&'a ScopedSettings>,
    cache: ConfigurationCache,
}

impl std::fmt::Display for RuffSettings {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::fmt::Display::fmt(&self.project.settings, f)
    }
}

impl RuffSettings {
    /// Constructs [`RuffSettings`] by attempting to resolve settings from a user-provided
    /// configuration file, such as `pyproject.toml` or `ruff.toml`, within the
    /// user's workspace.
    ///
    /// In the absence of a valid configuration file, it gracefully falls back to
    /// editor-only settings.
    ///
    /// If there is an error in the editor-only settings, it finally falls back to the default
    /// settings.
    pub(super) fn fallback(editor_settings: &EditorSettings, root: &Path) -> RuffSettings {
        let transformer = Arc::new(EditorConfigurationTransformer::new(editor_settings, root));
        Self::fallback_with_transformer(&transformer, root)
    }

    fn fallback_with_transformer(
        transformer: &Arc<EditorConfigurationTransformer>,
        root: &Path,
    ) -> RuffSettings {
        if transformer.preference == ConfigurationPreference::EditorOnly {
            return Self::editor_only(Arc::clone(transformer), root);
        }
        find_user_settings_toml()
            .and_then(|user_settings| {
                tracing::debug!(
                    "Loading settings from user configuration file: `{}`",
                    user_settings.display()
                );
                ruff_workspace::resolver::resolve_root_settings(
                    &user_settings,
                    transformer.as_ref(),
                    ConfigurationOrigin::UserSettings { fallback_directory: root },
                )
                .ok()
                .map(|project| Self::new(project, Arc::clone(transformer)))
            })
            .unwrap_or_else(|| {
                let fallback = find_fallback_target_version(root);
                if let Some(fallback) = fallback {
                    tracing::debug!(
                        "Derived `target-version` from found `requires-python` for fallback configuration: {fallback:?}"
                    );
                }

                Self::with_editor_settings(Arc::clone(transformer), root, fallback.map(Into::into))
            })
    }

    /// Constructs [`RuffSettings`] by merging the editor-defined settings with the
    /// default configuration.
    fn editor_only(transformer: Arc<EditorConfigurationTransformer>, root: &Path) -> RuffSettings {
        Self::with_editor_settings(transformer, root, None)
    }

    /// Resolve editor settings, preserving the inferred target version if we need to
    /// retry without the editor configuration.
    fn with_editor_settings(
        transformer: Arc<EditorConfigurationTransformer>,
        root: &Path,
        target_version: Option<PythonVersion>,
    ) -> RuffSettings {
        let configuration = || Configuration {
            target_version,
            ..Configuration::default()
        };
        match Project::resolve(configuration(), root, transformer.as_ref()) {
            Ok(project) => Self::new(project, transformer),
            Err(error) => {
                tracing::error!("Failed to resolve editor settings: {error}");
                let fallback = EditorConfigurationTransformer {
                    configuration: Configuration::default(),
                    ..*transformer
                };
                let project =
                    Project::resolve(configuration(), root, &fallback).unwrap_or_else(|error| {
                        tracing::error!("Failed to resolve default settings: {error}");
                        Project::fallback(root)
                    });
                Self::new(project, Arc::new(fallback))
            }
        }
    }
}

impl RuffSettingsIndex {
    /// Create the settings index for the given workspace root.
    ///
    /// This will create the index in the following order:
    /// 1. Resolve any settings from above the workspace root
    /// 2. Resolve any settings from the workspace root itself
    /// 3. Resolve any settings from within the workspace directory tree
    ///
    /// If this is the default workspace i.e., the client did not specify any workspace and so the
    /// server will be running in a single file mode, then only (1) and (2) will be resolved,
    /// skipping (3).
    pub(super) fn new(
        client: &Client,
        root: &Path,
        editor_settings: &EditorSettings,
        is_default_workspace: bool,
    ) -> Self {
        Self::build(client, root, editor_settings, is_default_workspace, None)
    }

    pub(super) fn reload(
        &mut self,
        client: &Client,
        root: &Path,
        editor_settings: &EditorSettings,
    ) {
        *self = Self::build(
            client,
            root,
            editor_settings,
            self.is_default_workspace,
            Some(&self.scoped),
        );
    }

    fn build(
        client: &Client,
        root: &Path,
        editor_settings: &EditorSettings,
        is_default_workspace: bool,
        previous: Option<&ScopedSettings>,
    ) -> Self {
        let transformer = Arc::new(EditorConfigurationTransformer::new(editor_settings, root));
        if transformer.preference == ConfigurationPreference::EditorOnly {
            tracing::debug!(
                "Using editor-only settings for workspace: {} (skipped indexing)",
                root.display()
            );
            return Self {
                scoped: ScopedSettings::default(),
                fallback: Arc::new(RuffSettings::editor_only(transformer, root)),
                is_default_workspace,
            };
        }

        tracing::debug!("Indexing settings for workspace: {}", root.display());

        let resolver = WorkspaceSettingsResolver {
            transformer: &transformer,
            previous,
            cache: ConfigurationCache::default(),
        };
        let mut scoped = ScopedSettings::default();
        let mut respect_gitignore = None;

        // Resolve the nearest usable ancestor. In single-file mode, include the current
        // directory here and skip the workspace walk (see #13770).
        for directory in root.ancestors().skip(usize::from(!is_default_workspace)) {
            if let Some(entry) = resolver.resolve(directory) {
                respect_gitignore = entry
                    .settings
                    .as_ref()
                    .map(|settings| settings.file_resolver.respect_gitignore);
                scoped.insert(directory.to_path_buf(), entry);
                if respect_gitignore.is_some() {
                    break;
                }
            }
        }

        let fallback = Arc::new(RuffSettings::fallback_with_transformer(&transformer, root));
        if !is_default_workspace {
            scoped = resolver.walk(
                root,
                scoped,
                &fallback,
                respect_gitignore.unwrap_or(fallback.file_resolver.respect_gitignore),
            );
        }

        // Log each failure, but show at most one popup per workspace scan and only when a
        // configuration path fails that was not already invalid on the preceding scan.
        if previous.map_or(!scoped.invalid_configs.is_empty(), |previous| {
            !scoped.invalid_configs.is_subset(&previous.invalid_configs)
        }) {
            client.show_error_message(format_args!(
                "Error while resolving settings from workspace {}. Please refer to the logs for more details.",
                root.display()
            ));
        }

        Self {
            scoped,
            fallback,
            is_default_workspace,
        }
    }

    pub(super) fn get(&self, document_path: &Path) -> Arc<RuffSettings> {
        self.scoped
            .by_directory
            .range(..document_path.to_path_buf())
            .rfind(|(path, _)| document_path.starts_with(path))
            .map(|(_, settings)| settings)
            .unwrap_or(&self.fallback)
            .clone()
    }

    pub(super) fn fallback(&self) -> Arc<RuffSettings> {
        self.fallback.clone()
    }

    /// Returns an iterator over the paths to the configuration files in the index.
    pub(crate) fn config_file_paths(&self) -> impl Iterator<Item = &Path> {
        self.scoped
            .by_directory
            .values()
            .filter_map(|settings| settings.path())
    }
}

impl WorkspaceSettingsResolver<'_> {
    fn resolve(&self, directory: &Path) -> Option<DirectorySettings> {
        let path = match settings_toml(directory) {
            Ok(Some(path)) => path,
            Ok(None) => return None,
            // Discovery can fail when checking whether a pyproject.toml enables Ruff.
            Err(error) => {
                return Some(self.invalid(directory, directory.join("pyproject.toml"), &error));
            }
        };
        let project = resolve_scoped_settings(
            &path,
            self.transformer.as_ref(),
            ConfigurationOrigin::Ancestor,
            Some(&self.cache),
        );
        Some(match project {
            Ok(project) => {
                tracing::debug!("Loaded settings from: `{}`", path.display());
                DirectorySettings {
                    settings: Some(Arc::new(RuffSettings::new(
                        project,
                        Arc::clone(self.transformer),
                    ))),
                    invalid_config: None,
                }
            }
            Err(error) => {
                let error =
                    error.context(format!("Failed to resolve settings for {}", path.display()));
                self.invalid(directory, path, &error)
            }
        })
    }

    fn invalid(&self, directory: &Path, path: PathBuf, error: &anyhow::Error) -> DirectorySettings {
        tracing::error!("{error:#}");
        // The active configuration may have changed (e.g. a new .ruff.toml taking priority).
        // Keep the directory's previous settings only if their source has not been deleted.
        let settings = self
            .previous
            .and_then(|previous| previous.by_directory.get(directory))
            .filter(|settings| {
                settings
                    .path()
                    .is_some_and(|previous_path| previous_path == path || previous_path.is_file())
            })
            .cloned();
        DirectorySettings {
            settings,
            invalid_config: Some(path),
        }
    }

    fn walk(
        &self,
        root: &Path,
        scoped: ScopedSettings,
        fallback: &Arc<RuffSettings>,
        respect_gitignore: bool,
    ) -> ScopedSettings {
        let mut builder = WalkBuilder::new(root);
        if let Ok(cwd) = std::env::current_dir() {
            builder.current_dir(cwd);
        }

        builder.standard_filters(respect_gitignore);
        builder.hidden(false);
        builder.threads(
            std::thread::available_parallelism()
                .map_or(1, std::num::NonZeroUsize::get)
                .min(12),
        );
        let walker = builder.build_parallel();

        let scoped = RwLock::new(scoped);

        walker.run(|| {
            Box::new(|result| {
                let Ok(entry) = result else {
                    return WalkState::Continue;
                };

                // Skip non-directories.
                if !entry
                    .file_type()
                    .is_some_and(|file_type| file_type.is_dir())
                {
                    return WalkState::Continue;
                }

                let depth = entry.depth();
                let directory = entry.into_path();

                // An explicitly opened workspace root must be indexed even if an ancestor
                // configuration excludes it. Excluded descendants can still be skipped.
                if depth > 0
                    && let Some(file_name) = directory.file_name()
                {
                    let settings = scoped
                        .read()
                        .unwrap()
                        .by_directory
                        .range(..directory.clone())
                        .rfind(|(path, _)| directory.starts_with(path))
                        .map(|(_, settings)| settings.clone())
                        .unwrap_or_else(|| fallback.clone());

                    if match_exclusion(&directory, file_name, &settings.file_resolver.exclude) {
                        tracing::debug!("Ignored path via `exclude`: {}", directory.display());
                        return WalkState::Skip;
                    } else if match_exclusion(
                        &directory,
                        file_name,
                        &settings.file_resolver.extend_exclude,
                    ) {
                        tracing::debug!(
                            "Ignored path via `extend-exclude`: {}",
                            directory.display()
                        );
                        return WalkState::Skip;
                    }
                }

                if let Some(entry) = self.resolve(&directory) {
                    scoped.write().unwrap().insert(directory, entry);
                }

                WalkState::Continue
            })
        });

        scoped.into_inner().unwrap()
    }
}

/// Editor configuration prepared once for a workspace settings index and merged with each
/// filesystem configuration encountered while indexing it.
#[derive(Debug)]
struct EditorConfigurationTransformer {
    configuration: Configuration,
    preference: ConfigurationPreference,
    server_preview: Option<bool>,
}

impl EditorConfigurationTransformer {
    fn new(settings: &EditorSettings, project_root: &Path) -> Self {
        let EditorSettings {
            server_preview,
            configuration,
            format_preview,
            lint_preview,
            format_backend: _,
            select,
            extend_select,
            ignore,
            exclude,
            line_length,
            configuration_preference,
        } = settings.clone();

        let editor_configuration = Configuration {
            lint: LintConfiguration {
                preview: lint_preview.map(PreviewMode::from),
                rule_selections: vec![RuleSelection {
                    select,
                    extend_select: extend_select.unwrap_or_default(),
                    ignore: ignore.unwrap_or_default(),
                    ..RuleSelection::default()
                }],
                ..LintConfiguration::default()
            },
            format: FormatConfiguration {
                preview: format_preview.map(PreviewMode::from),
                ..FormatConfiguration::default()
            },
            exclude: exclude.map(|exclude| {
                exclude
                    .into_iter()
                    .map(|pattern| {
                        let absolute = GlobPath::normalize(&pattern, project_root);
                        FilePattern::User(pattern, absolute)
                    })
                    .collect()
            }),
            line_length,
            ..Configuration::default()
        };

        // Merge in the editor-specified configuration.
        let editor_configuration = if let Some(configuration) = configuration {
            match configuration {
                ResolvedConfiguration::FilePath(path) => {
                    tracing::debug!(
                        "Combining settings from editor-specified configuration file at: {}",
                        path.display()
                    );
                    match open_configuration_file(&path) {
                        Ok(config_from_file) => editor_configuration.combine(config_from_file),
                        err => {
                            tracing::error!(
                                "{:?}",
                                err.context("Unable to load editor-specified configuration file")
                                    .unwrap_err()
                            );
                            editor_configuration
                        }
                    }
                }
                ResolvedConfiguration::Inline(options) => {
                    tracing::debug!(
                        "Combining settings from editor-specified inline configuration"
                    );
                    match Configuration::from_options(*options, None, project_root) {
                        Ok(configuration) => editor_configuration.combine(configuration),
                        Err(err) => {
                            tracing::error!(
                                "Unable to load editor-specified inline configuration: {err:?}",
                            );
                            editor_configuration
                        }
                    }
                }
            }
        } else {
            editor_configuration
        };

        Self {
            configuration: editor_configuration,
            preference: configuration_preference,
            server_preview,
        }
    }
}

impl ConfigurationTransformer for EditorConfigurationTransformer {
    fn transform(&self, filesystem_configuration: Configuration) -> Configuration {
        let editor_configuration = self.configuration.clone();
        let mut configuration = match self.preference {
            // In editor-only mode the current document can still supply a Python requirement.
            ConfigurationPreference::EditorFirst | ConfigurationPreference::EditorOnly => {
                editor_configuration.combine(filesystem_configuration)
            }
            ConfigurationPreference::FilesystemFirst => {
                filesystem_configuration.combine(editor_configuration)
            }
        };
        if let Some(preview) = self.server_preview.map(PreviewMode::from) {
            configuration.preview = Some(preview);
            configuration.lint.preview = Some(preview);
            configuration.format.preview = Some(preview);
        }
        configuration
    }
}

fn open_configuration_file(config_path: &Path) -> crate::Result<Configuration> {
    ruff_workspace::resolver::resolve_configuration(config_path, ConfigurationOrigin::UserSpecified)
}

#[cfg(test)]
mod tests {
    use std::fs;

    use ruff_linter::UnresolvedRuleSelector;
    use ruff_linter::line_width::LineLength;
    use ruff_linter::registry::Rule;
    use ruff_python_trivia::textwrap::dedent;
    use ruff_ranged_value::{ValueSource, ValueSourceGuard};
    use ruff_workspace::options::Options;

    use super::*;

    #[test]
    fn config_reload_in_single_file_mode_still_skips_nested_configs() -> anyhow::Result<()> {
        let temp = tempfile::tempdir()?;
        let root = temp.path();
        let child = root.join("child");
        fs::create_dir(&child)?;
        fs::write(root.join("ruff.toml"), "line-length = 100\n")?;
        fs::write(child.join("ruff.toml"), "line-length = 120\n")?;

        let (loop_sender, _loop_receiver) = crossbeam::channel::unbounded();
        let (client_sender, client_receiver) = crossbeam::channel::unbounded();
        let client = Client::new(loop_sender, client_sender);
        let editor_settings = EditorSettings::default();
        let mut index = RuffSettingsIndex::new(&client, root, &editor_settings, true);
        let document = child.join("test.py");
        assert_eq!(index.get(&document).formatter.line_width.value(), 100);
        assert!(client_receiver.is_empty());

        fs::write(root.join("ruff.toml"), "line-length = [")?;
        index.reload(&client, root, &editor_settings);
        assert_eq!(index.get(&document).formatter.line_width.value(), 100);
        assert_eq!(client_receiver.len(), 1);

        Ok(())
    }

    #[test]
    fn server_preview_overrides_filesystem_first() {
        let editor_settings = EditorSettings {
            server_preview: Some(true),
            lint_preview: Some(false),
            format_preview: Some(false),
            configuration_preference: ConfigurationPreference::FilesystemFirst,
            ..EditorSettings::default()
        };
        let configuration =
            EditorConfigurationTransformer::new(&editor_settings, Path::new("/src/project"))
                .transform(Configuration {
                    preview: Some(PreviewMode::Disabled),
                    lint: LintConfiguration {
                        preview: Some(PreviewMode::Disabled),
                        ..LintConfiguration::default()
                    },
                    format: FormatConfiguration {
                        preview: Some(PreviewMode::Disabled),
                        ..FormatConfiguration::default()
                    },
                    ..Configuration::default()
                });

        assert_eq!(configuration.preview, Some(PreviewMode::Enabled));
        assert_eq!(configuration.lint.preview, Some(PreviewMode::Enabled));
        assert_eq!(configuration.format.preview, Some(PreviewMode::Enabled));
    }

    #[test]
    fn server_no_preview_overrides_filesystem_first() {
        let editor_settings = EditorSettings {
            server_preview: Some(false),
            configuration_preference: ConfigurationPreference::FilesystemFirst,
            ..EditorSettings::default()
        };
        let configuration =
            EditorConfigurationTransformer::new(&editor_settings, Path::new("/src/project"))
                .transform(Configuration {
                    preview: Some(PreviewMode::Enabled),
                    lint: LintConfiguration {
                        preview: Some(PreviewMode::Enabled),
                        ..LintConfiguration::default()
                    },
                    format: FormatConfiguration {
                        preview: Some(PreviewMode::Enabled),
                        ..FormatConfiguration::default()
                    },
                    ..Configuration::default()
                });

        assert_eq!(configuration.preview, Some(PreviewMode::Disabled));
        assert_eq!(configuration.lint.preview, Some(PreviewMode::Disabled));
        assert_eq!(configuration.format.preview, Some(PreviewMode::Disabled));
    }

    #[test]
    fn script_requirement_respects_editor_preference() -> anyhow::Result<()> {
        let root = Path::new("/src/project");
        let mut editor = EditorSettings {
            server_preview: Some(true),
            configuration: Some(ResolvedConfiguration::Inline(Box::new(Options {
                target_version: Some(ruff_linter::settings::types::PythonVersion::Py313),
                ..Default::default()
            }))),
            ..Default::default()
        };
        let resolve = |editor: &EditorSettings| -> anyhow::Result<_> {
            let transformer = Arc::new(EditorConfigurationTransformer::new(editor, root));
            let settings =
                RuffSettings::with_editor_settings(transformer, root, Some(PythonVersion::PY39));
            let source = dedent(
                r"
                # /// script
                # requires-python = '>=3.10'
                # ///
                ",
            );
            let script = settings
                .script(&root.join("script.py"), &source)
                .map_err(ScriptSettingsError::into_anyhow)?
                .context("Expected script settings")?;
            Ok(script
                .settings(&settings)
                .linter
                .unresolved_target_version
                .0)
        };

        assert_eq!(resolve(&editor)?, Some(PythonVersion::PY313));
        editor.configuration_preference = ConfigurationPreference::FilesystemFirst;
        assert_eq!(resolve(&editor)?, Some(PythonVersion::PY310));
        Ok(())
    }

    /// This test ensures that the inline configuration is correctly applied to the configuration.
    #[test]
    fn inline_settings() {
        let editor_settings = EditorSettings {
            configuration: Some(ResolvedConfiguration::Inline(Box::new(Options {
                line_length: Some(LineLength::try_from(120).unwrap()),
                ..Default::default()
            }))),
            ..Default::default()
        };

        let config =
            EditorConfigurationTransformer::new(&editor_settings, Path::new("/src/project"))
                .transform(Configuration::default());

        assert_eq!(config.line_length.unwrap().value(), 120);
    }

    /// This test ensures that between the inline configuration and specific settings, the specific
    /// settings is prioritized.
    #[test]
    fn inline_and_specific_settings_resolution_order() {
        let editor_settings = EditorSettings {
            configuration: Some(ResolvedConfiguration::Inline(Box::new(Options {
                line_length: Some(LineLength::try_from(120).unwrap()),
                ..Default::default()
            }))),
            line_length: Some(LineLength::try_from(100).unwrap()),
            ..Default::default()
        };

        let config =
            EditorConfigurationTransformer::new(&editor_settings, Path::new("/src/project"))
                .transform(Configuration::default());

        assert_eq!(config.line_length.unwrap().value(), 100);
    }

    #[test]
    fn invalid_inline_editor_settings_fall_back_to_configuration() {
        let root = Path::new("/src/project");
        let editor_settings = EditorSettings {
            configuration: Some(ResolvedConfiguration::Inline(Box::new(Options {
                exclude: Some(vec!["foo[".to_string()]),
                ..Default::default()
            }))),
            ..Default::default()
        };

        let settings = RuffSettings::with_editor_settings(
            Arc::new(EditorConfigurationTransformer::new(&editor_settings, root)),
            root,
            Some(PythonVersion::PY313),
        );

        assert_eq!(settings.path(), None);
        assert_eq!(settings.linter.project_root, root);
        assert_eq!(
            settings.linter.unresolved_target_version.0,
            Some(PythonVersion::PY313)
        );
    }

    #[test]
    fn invalid_editor_only_settings_fall_back_to_defaults() {
        let root = Path::new("/src/project");
        let editor_settings = EditorSettings {
            server_preview: Some(true),
            exclude: Some(vec!["foo[".to_string()]),
            configuration_preference: ConfigurationPreference::EditorOnly,
            ..Default::default()
        };

        let settings = RuffSettings::editor_only(
            Arc::new(EditorConfigurationTransformer::new(&editor_settings, root)),
            root,
        );

        assert_eq!(settings.path(), None);
        assert_eq!(settings.linter.project_root, root);
        assert_eq!(settings.preview, PreviewMode::Enabled);
        assert_eq!(settings.linter.preview, PreviewMode::Enabled);
        assert_eq!(
            settings.formatter.preview,
            ruff_python_formatter::PreviewMode::Enabled
        );
    }

    #[test]
    fn editor_only_fallback_honors_script_requires_python() -> anyhow::Result<()> {
        let root = Path::new("/src/project");
        let editor_settings = EditorSettings {
            server_preview: Some(true),
            exclude: Some(vec!["foo[".to_string()]),
            configuration_preference: ConfigurationPreference::EditorOnly,
            ..Default::default()
        };
        let settings = RuffSettings::fallback(&editor_settings, root);
        let source = dedent(
            r#"
            # /// script
            # requires-python = ">=3.10"
            # tool.ruff.target-version = "py312"
            # ///
            "#,
        );
        let script = settings
            .script(&root.join("script.py"), &source)
            .map_err(ScriptSettingsError::into_anyhow)?
            .context("Expected script settings")?;
        assert_eq!(
            script
                .settings(&settings)
                .linter
                .unresolved_target_version
                .0,
            Some(PythonVersion::PY310)
        );
        Ok(())
    }

    #[test]
    fn conflicting_editor_settings_fall_back_to_defaults() -> anyhow::Result<()> {
        let root = Path::new("/src/project");
        let _guard = ValueSourceGuard::new(ValueSource::Cli, false);
        let configuration = toml::from_str(
            r#"
            [lint.isort]
            required-imports = ["import numpy"]
            "#,
        )?;
        let editor_settings = EditorSettings {
            configuration: Some(ResolvedConfiguration::Inline(Box::new(configuration))),
            select: Some(vec![UnresolvedRuleSelector::new(
                "ICN001",
                ValueSource::Editor,
            )]),
            ..Default::default()
        };

        let settings = RuffSettings::editor_only(
            Arc::new(EditorConfigurationTransformer::new(&editor_settings, root)),
            root,
        );

        assert_eq!(settings.path(), None);
        assert!(
            !settings
                .linter
                .rules
                .enabled(Rule::UnconventionalImportAlias)
        );
        Ok(())
    }
}
