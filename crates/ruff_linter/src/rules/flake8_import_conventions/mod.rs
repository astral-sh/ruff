//! Rules from [flake8-import-conventions](https://github.com/joaopalmeiro/flake8-import-conventions).
pub(crate) mod rules;
pub mod settings;

#[cfg(test)]
mod tests {
    use std::path::Path;

    use anyhow::Result;
    use rustc_hash::{FxHashMap, FxHashSet};

    use crate::registry::Rule;
    use crate::rules::flake8_import_conventions::settings::default_aliases;
    use crate::settings::{LinterSettings, types::PreviewMode};
    use crate::test::test_path;
    use crate::{assert_diagnostics, assert_diagnostics_diff};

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

    #[test]
    fn custom_banned_from() -> Result<()> {
        let diagnostics = test_path(
            Path::new("flake8_import_conventions/custom_banned_from.py"),
            &LinterSettings {
                flake8_import_conventions: super::settings::Settings {
                    aliases: default_aliases(PreviewMode::Disabled),
                    banned_aliases: FxHashMap::default(),
                    banned_from: FxHashSet::from_iter([
                        "logging.config".to_string(),
                        "typing".to_string(),
                        "pandas".to_string(),
                    ]),
                },
                ..LinterSettings::for_rule(Rule::BannedImportFrom)
            },
        )?;
        assert_diagnostics!(diagnostics);
        Ok(())
    }

}
