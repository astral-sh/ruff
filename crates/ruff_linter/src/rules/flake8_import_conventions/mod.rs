//! Rules from [flake8-import-conventions](https://github.com/joaopalmeiro/flake8-import-conventions).
pub(crate) mod rules;
pub mod settings;

#[cfg(test)]
mod tests {
    use crate::registry::Rule;
    use crate::settings::LinterSettings;

    #[test]
    fn defaults_exclude_preview_aliases() {
        let settings = LinterSettings::for_rule(Rule::UnconventionalImportAlias);
        let aliases = &settings.flake8_import_conventions.aliases;

        assert_eq!(aliases.get("numpy").map(String::as_str), Some("np"));
        assert!(!aliases.contains_key("plotly.graph_objects"));
        assert!(!aliases.contains_key("statsmodels.api"));
    }
}
