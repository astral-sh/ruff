//! Rules from [flake8-unused-arguments](https://pypi.org/project/flake8-unused-arguments/).
pub(crate) mod rules;
pub mod settings;

#[cfg(test)]
mod tests {
    use std::path::Path;

    use anyhow::Result;

    use crate::registry::Rule;
    use crate::test::test_path;
    use crate::{assert_diagnostics, settings};

    #[test]
    fn ignore_variadic_names() -> Result<()> {
        let diagnostics = test_path(
            Path::new("flake8_unused_arguments/ignore_variadic_names.py"),
            &settings::LinterSettings {
                flake8_unused_arguments: super::settings::Settings {
                    ignore_variadic_names: true,
                },
                ..settings::LinterSettings::for_rules(vec![
                    Rule::UnusedFunctionParameter,
                    Rule::UnusedMethodParameter,
                    Rule::UnusedClassMethodParameter,
                    Rule::UnusedStaticMethodParameter,
                    Rule::UnusedLambdaParameter,
                ])
            },
        )?;
        assert_diagnostics!(diagnostics);
        Ok(())
    }

    #[test]
    fn enforce_variadic_names() -> Result<()> {
        let diagnostics = test_path(
            Path::new("flake8_unused_arguments/ignore_variadic_names.py"),
            &settings::LinterSettings {
                flake8_unused_arguments: super::settings::Settings {
                    ignore_variadic_names: false,
                },
                ..settings::LinterSettings::for_rules(vec![
                    Rule::UnusedFunctionParameter,
                    Rule::UnusedMethodParameter,
                    Rule::UnusedClassMethodParameter,
                    Rule::UnusedStaticMethodParameter,
                    Rule::UnusedLambdaParameter,
                ])
            },
        )?;
        assert_diagnostics!(diagnostics);
        Ok(())
    }
}
