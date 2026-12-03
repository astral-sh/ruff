//! Rules from [flake8-annotations](https://pypi.org/project/flake8-annotations/).
pub(crate) mod helpers;
pub(crate) mod rules;
pub mod settings;

#[cfg(test)]
mod tests {
    use std::path::Path;

    use anyhow::Result;
    use ruff_python_ast::PythonVersion;

    use crate::assert_diagnostics;
    use crate::registry::Rule;
    use crate::settings::LinterSettings;
    use crate::test::test_path;

    #[test]
    fn defaults() -> Result<()> {
        // The mdtest snapshot path filter rewrites the escape in this annotation, so keep
        // the exact source spelling and fix in a file-backed snapshot.
        let diagnostics = test_path(
            Path::new("flake8_annotations/annotation_presence.py"),
            &LinterSettings::for_rules(vec![
                Rule::UnannotatedParameter,
                Rule::UnannotatedArgs,
                Rule::UnannotatedKwargs,
                Rule::MissingReturnAnnotationForPublicFunction,
                Rule::MissingReturnAnnotationForPrivateFunction,
                Rule::MissingReturnAnnotationForSpecialMethod,
                Rule::MissingReturnAnnotationForStaticMethod,
                Rule::MissingReturnAnnotationForClassMethod,
                Rule::AnyType,
            ]),
        )?;
        assert_diagnostics!(diagnostics);
        Ok(())
    }

    #[test]
    fn auto_return_type() -> Result<()> {
        let diagnostics = test_path(
            Path::new("flake8_annotations/auto_return_type.py"),
            &LinterSettings {
                ..LinterSettings::for_rules(vec![
                    Rule::MissingReturnAnnotationForPublicFunction,
                    Rule::MissingReturnAnnotationForPrivateFunction,
                    Rule::MissingReturnAnnotationForSpecialMethod,
                    Rule::MissingReturnAnnotationForStaticMethod,
                    Rule::MissingReturnAnnotationForClassMethod,
                ])
            },
        )?;
        assert_diagnostics!(diagnostics);
        Ok(())
    }

    #[test]
    fn auto_return_type_py38() -> Result<()> {
        let diagnostics = test_path(
            Path::new("flake8_annotations/auto_return_type.py"),
            &LinterSettings {
                unresolved_target_version: PythonVersion::PY38.into(),
                ..LinterSettings::for_rules(vec![
                    Rule::MissingReturnAnnotationForPublicFunction,
                    Rule::MissingReturnAnnotationForPrivateFunction,
                    Rule::MissingReturnAnnotationForSpecialMethod,
                    Rule::MissingReturnAnnotationForStaticMethod,
                    Rule::MissingReturnAnnotationForClassMethod,
                ])
            },
        )?;
        assert_diagnostics!(diagnostics);
        Ok(())
    }
}
