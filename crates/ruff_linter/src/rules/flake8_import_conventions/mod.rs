//! Rules from [flake8-import-conventions](https://github.com/joaopalmeiro/flake8-import-conventions).
pub(crate) mod rules;
pub mod settings;

#[cfg(test)]
mod tests {
    use std::path::Path;

    use anyhow::Result;

    use crate::registry::Rule;
    use crate::settings::{LinterSettings, types::PreviewMode};
    use crate::test::test_path;
    use crate::{assert_diagnostics, assert_diagnostics_diff};

    #[test]
    fn defaults_exclude_preview_aliases() {
        let settings = LinterSettings::for_rule(Rule::UnconventionalImportAlias);
        let aliases = &settings.flake8_import_conventions.aliases;

        assert_eq!(aliases.get("numpy").map(String::as_str), Some("np"));
        assert!(!aliases.contains_key("plotly.graph_objects"));
        assert!(!aliases.contains_key("statsmodels.api"));
    }

    #[test]
    fn defaults() -> Result<()> {
        let diagnostics = test_path(
            Path::new("flake8_import_conventions/defaults.py"),
            &LinterSettings::for_rule(Rule::UnconventionalImportAlias),
        )?;
        assert_diagnostics!(diagnostics);
        Ok(())
    }

    #[test]
    fn defaults_preview() -> Result<()> {
        assert_diagnostics_diff!(
            Path::new("flake8_import_conventions/defaults.py"),
            &LinterSettings {
                flake8_import_conventions: super::settings::Settings::new(PreviewMode::Disabled),
                ..LinterSettings::for_rules([
                    Rule::UnconventionalImportAlias,
                    Rule::BannedImportAlias
                ])
            },
            &LinterSettings {
                flake8_import_conventions: super::settings::Settings::new(PreviewMode::Enabled),
                ..LinterSettings::for_rules([
                    Rule::UnconventionalImportAlias,
                    Rule::BannedImportAlias
                ])
            },
        );
        Ok(())
    }
}
