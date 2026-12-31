//! Rules from [pydocstyle](https://pypi.org/project/pydocstyle/).
pub(crate) mod helpers;
pub(crate) mod rules;
pub mod settings;

#[cfg(test)]
mod tests {
    use std::path::Path;

    use anyhow::Result;
    use test_case::test_case;

    use crate::registry::Rule;

    use super::settings::{Convention, Settings};
    use crate::test::test_path;
    use crate::{assert_diagnostics, settings};

    #[test_case(
        Rule::MissingBlankLineAfterLastDocstringSection,
        Path::new("sections.py")
    )]
    #[test_case(Rule::MissingBlankLineAfterDocstringSection, Path::new("sections.py"))]
    #[test_case(Rule::MissingBlankLineAfterLastDocstringSection, Path::new("D413.py"))]
    #[test_case(Rule::IncorrectBlankLineAfterDocstringSummary, Path::new("D.py"))]
    #[test_case(Rule::MissingBlankLineBeforeDocstringSection, Path::new("sections.py"))]
    #[test_case(
        Rule::IncorrectlyCapitalizedDocstringSectionName,
        Path::new("sections.py")
    )]
    #[test_case(Rule::MissingDocstringSectionUnderline, Path::new("sections.py"))]
    #[test_case(Rule::UndocumentedParameter, Path::new("canonical_google_examples.py"))]
    #[test_case(Rule::UndocumentedParameter, Path::new("canonical_numpy_examples.py"))]
    #[test_case(Rule::UndocumentedParameter, Path::new("sections.py"))]
    #[test_case(Rule::DocstringSummaryWithoutPeriod, Path::new("D.py"))]
    #[test_case(Rule::DocstringSummaryWithoutTerminalPunctuation, Path::new("D.py"))]
    #[test_case(Rule::DocstringStartsWithLowercaseLetter, Path::new("D.py"))]
    #[test_case(Rule::DocstringStartsWithLowercaseLetter, Path::new("D403.py"))]
    #[test_case(Rule::UnnecessaryMultilineDocstring, Path::new("D.py"))]
    #[test_case(Rule::DocstringTabIndentation, Path::new("D.py"))]
    #[test_case(Rule::UndocumentedMagicMethod, Path::new("D.py"))]
    #[test_case(Rule::MultilineDocstringSummaryOnSeparateLine, Path::new("D.py"))]
    #[test_case(Rule::MultilineDocstringSummaryOnFirstLine, Path::new("D.py"))]
    #[test_case(Rule::MissingNewlineAfterLastDocstringParagraph, Path::new("D.py"))]
    #[test_case(
        Rule::MissingNewlineAfterDocstringSectionName,
        Path::new("sections.py")
    )]
    #[test_case(Rule::BlankLineAfterFunctionDocstring, Path::new("D.py"))]
    #[test_case(Rule::BlankLineBeforeClassDocstring, Path::new("D.py"))]
    #[test_case(Rule::BlankLineBeforeFunctionDocstring, Path::new("D.py"))]
    #[test_case(
        Rule::ExtraBlankLineBeforeDocstringSectionContent,
        Path::new("sections.py")
    )]
    #[test_case(
        Rule::ExtraBlankLineBeforeDocstringSectionContent,
        Path::new("sphinx.py")
    )]
    #[test_case(Rule::OverIndentedDocstringLine, Path::new("D.py"))]
    #[test_case(Rule::OverIndentedDocstringLine, Path::new("D208.py"))]
    #[test_case(Rule::SignatureInDocstring, Path::new("D.py"))]
    #[test_case(Rule::WhitespaceAroundDocstringText, Path::new("D.py"))]
    #[test_case(Rule::DocstringStartsWithThis, Path::new("D.py"))]
    #[test_case(Rule::UnderIndentedDocstringLine, Path::new("D.py"))]
    #[test_case(Rule::EmptyDocstring, Path::new("D.py"))]
    #[test_case(Rule::EmptyDocstringSection, Path::new("sections.py"))]
    #[test_case(Rule::MissingBlankLineAfterDocstringSection, Path::new("D410.py"))]
    #[test_case(Rule::IncorrectBlankLineAfterClassDocstring, Path::new("D.py"))]
    #[test_case(Rule::IncorrectBlankLineBeforeClassDocstring, Path::new("D.py"))]
    #[test_case(Rule::UndocumentedPublicClass, Path::new("D.py"))]
    #[test_case(Rule::UndocumentedPublicFunction, Path::new("D.py"))]
    #[test_case(Rule::UndocumentedPublicInit, Path::new("D.py"))]
    #[test_case(Rule::UndocumentedPublicMethod, Path::new("D.py"))]
    #[test_case(Rule::UndocumentedPublicModule, Path::new("D.py"))]
    #[test_case(
        Rule::UndocumentedPublicModule,
        Path::new("_unrelated/pkg/D100_pub.py")
    )]
    #[test_case(
        Rule::UndocumentedPublicModule,
        Path::new("_unrelated/pkg/_priv/no_D100_priv.py")
    )]
    #[test_case(
        Rule::UndocumentedPublicModule,
        Path::new("_unrelated/_no_pkg_priv.py")
    )]
    #[test_case(Rule::UndocumentedPublicNestedClass, Path::new("D.py"))]
    #[test_case(Rule::UndocumentedPublicPackage, Path::new("D.py"))]
    #[test_case(Rule::UndocumentedPublicPackage, Path::new("D104/__init__.py"))]
    #[test_case(Rule::DocstringSectionNameWithoutColon, Path::new("D.py"))]
    #[test_case(Rule::OverIndentedDocstringSection, Path::new("sections.py"))]
    #[test_case(Rule::OverIndentedDocstringSection, Path::new("D214_module.py"))]
    #[test_case(Rule::OverIndentedDocstringSection, Path::new("sphinx_directive.py"))]
    #[test_case(
        Rule::IncorrectlyCapitalizedDocstringSectionName,
        Path::new("sphinx_directive.py")
    )]
    #[test_case(
        Rule::MissingBlankLineAfterLastDocstringSection,
        Path::new("sphinx_directive.py")
    )]
    #[test_case(
        Rule::BlankLineBeforeDocstringSectionUnderline,
        Path::new("sections.py")
    )]
    #[test_case(
        Rule::IncorrectDocstringSectionUnderlineLength,
        Path::new("sections.py")
    )]
    #[test_case(Rule::OverIndentedDocstringSectionUnderline, Path::new("sections.py"))]
    #[test_case(Rule::OverloadWithDocstring, Path::new("D.py"))]
    #[test_case(Rule::EscapeSequenceInDocstring, Path::new("D.py"))]
    #[test_case(Rule::UnconventionalDocstringQuotes, Path::new("D.py"))]
    fn rules(rule_code: Rule, path: &Path) -> Result<()> {
        let snapshot = format!("{}_{}", rule_code.name(), path.to_string_lossy());
        let diagnostics = test_path(
            Path::new("pydocstyle").join(path).as_path(),
            &settings::LinterSettings {
                pydocstyle: Settings {
                    ignore_decorators: ["functools.wraps".to_string()].into_iter().collect(),
                    property_decorators: ["gi.repository.GObject.Property".to_string()]
                        .into_iter()
                        .collect(),
                    ..Settings::default()
                },
                ..settings::LinterSettings::for_rule(rule_code)
            },
        )?;
        assert_diagnostics!(snapshot, diagnostics);
        Ok(())
    }

    #[test]
    fn d417_unspecified() -> Result<()> {
        let diagnostics = test_path(
            Path::new("pydocstyle/D417.py"),
            &settings::LinterSettings {
                // When inferring the convention, we'll see a few false negatives.
                // See: https://github.com/PyCQA/pydocstyle/issues/459.
                pydocstyle: Settings::default(),
                ..settings::LinterSettings::for_rule(Rule::UndocumentedParameter)
            },
        )?;
        assert_diagnostics!(diagnostics);
        Ok(())
    }

    #[test]
    fn d417_unspecified_ignore_var_parameters() -> Result<()> {
        let diagnostics = test_path(
            Path::new("pydocstyle/D417.py"),
            &settings::LinterSettings {
                pydocstyle: Settings::default(),
                ..settings::LinterSettings::for_rule(Rule::UndocumentedParameter)
            },
        )?;
        assert_diagnostics!(diagnostics);
        Ok(())
    }

    #[test]
    fn d417_google() -> Result<()> {
        let diagnostics = test_path(
            Path::new("pydocstyle/D417.py"),
            &settings::LinterSettings {
                // With explicit Google convention, we should flag every function.
                pydocstyle: Settings {
                    convention: Some(Convention::Google),
                    ..Settings::default()
                },
                ..settings::LinterSettings::for_rule(Rule::UndocumentedParameter)
            },
        )?;
        assert_diagnostics!(diagnostics);
        Ok(())
    }

    #[test]
    fn d417_google_ignore_var_parameters() -> Result<()> {
        let diagnostics = test_path(
            Path::new("pydocstyle/D417.py"),
            &settings::LinterSettings {
                pydocstyle: Settings {
                    convention: Some(Convention::Google),
                    ignore_var_parameters: true,
                    ..Settings::default()
                },
                ..settings::LinterSettings::for_rule(Rule::UndocumentedParameter)
            },
        )?;
        assert_diagnostics!(diagnostics);
        Ok(())
    }

    #[test]
    fn d417_numpy() -> Result<()> {
        let diagnostics = test_path(
            Path::new("pydocstyle/D417.py"),
            &settings::LinterSettings {
                // With explicit numpy convention, we should only flag the NumPy-style docstrings.
                pydocstyle: Settings {
                    convention: Some(Convention::Numpy),
                    ..Settings::default()
                },
                ..settings::LinterSettings::for_rule(Rule::UndocumentedParameter)
            },
        )?;
        assert_diagnostics!(diagnostics);
        Ok(())
    }

    #[test]
    fn all() -> Result<()> {
        let diagnostics = test_path(
            Path::new("pydocstyle/all.py"),
            &settings::LinterSettings::for_rules([
                Rule::UndocumentedPublicModule,
                Rule::UndocumentedPublicClass,
                Rule::UndocumentedPublicMethod,
                Rule::UndocumentedPublicFunction,
                Rule::UndocumentedPublicPackage,
                Rule::UndocumentedMagicMethod,
                Rule::UndocumentedPublicNestedClass,
                Rule::UndocumentedPublicInit,
            ]),
        )?;
        assert_diagnostics!(diagnostics);
        Ok(())
    }

    #[test]
    fn doctest_numpy() -> Result<()> {
        let diagnostics = test_path(
            Path::new("pydocstyle/doctest_numpy.py"),
            &settings::LinterSettings {
                pydocstyle: Settings {
                    convention: Some(Convention::Numpy),
                    ..Settings::default()
                },
                preview: settings::types::PreviewMode::Enabled,
                ..settings::LinterSettings::for_rules([
                    Rule::IncorrectlyCapitalizedDocstringSectionName,
                    Rule::MissingNewlineAfterDocstringSectionName,
                    Rule::MissingDocstringSectionUnderline,
                    Rule::BlankLineBeforeDocstringSectionUnderline,
                    Rule::IncorrectDocstringSectionUnderlineLength,
                    Rule::MissingBlankLineAfterDocstringSection,
                    Rule::MissingBlankLineBeforeDocstringSection,
                    Rule::ExtraBlankLineBeforeDocstringSectionContent,
                    Rule::EmptyDocstringSection,
                    Rule::IncorrectDocstringSectionOrder,
                ])
            },
        )?;
        assert_diagnostics!(diagnostics);
        Ok(())
    }

    #[test]
    fn doctest_google() -> Result<()> {
        let diagnostics = test_path(
            Path::new("pydocstyle/doctest_google.py"),
            &settings::LinterSettings {
                pydocstyle: Settings {
                    convention: Some(Convention::Google),
                    ..Settings::default()
                },
                preview: settings::types::PreviewMode::Enabled,
                ..settings::LinterSettings::for_rules([
                    Rule::OverIndentedDocstringSection,
                    Rule::IncorrectlyCapitalizedDocstringSectionName,
                    Rule::MissingBlankLineAfterDocstringSection,
                    Rule::MissingBlankLineBeforeDocstringSection,
                    Rule::ExtraBlankLineBeforeDocstringSectionContent,
                    Rule::EmptyDocstringSection,
                    Rule::DocstringSectionNameWithoutColon,
                    Rule::IncorrectDocstringSectionOrder,
                ])
            },
        )?;
        assert_diagnostics!(diagnostics);
        Ok(())
    }

    #[test]
    fn doctest_unspecified() -> Result<()> {
        let diagnostics = test_path(
            Path::new("pydocstyle/doctest_numpy.py"),
            &settings::LinterSettings {
                pydocstyle: Settings::default(),
                preview: settings::types::PreviewMode::Enabled,
                ..settings::LinterSettings::for_rules([
                    Rule::IncorrectlyCapitalizedDocstringSectionName,
                    Rule::MissingNewlineAfterDocstringSectionName,
                    Rule::MissingDocstringSectionUnderline,
                    Rule::BlankLineBeforeDocstringSectionUnderline,
                    Rule::IncorrectDocstringSectionUnderlineLength,
                    Rule::MissingBlankLineAfterDocstringSection,
                    Rule::MissingBlankLineBeforeDocstringSection,
                    Rule::ExtraBlankLineBeforeDocstringSectionContent,
                    Rule::EmptyDocstringSection,
                    Rule::IncorrectDocstringSectionOrder,
                ])
            },
        )?;
        assert_diagnostics!(diagnostics);
        Ok(())
    }
}
