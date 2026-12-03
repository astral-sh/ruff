//! Airflow-specific rules.
pub(crate) mod helpers;
pub(crate) mod rules;

#[cfg(test)]
mod tests {
    use std::path::Path;

    use anyhow::Result;
    use test_case::test_case;

    use crate::registry::Rule;
    use crate::test::test_path;
    use crate::{assert_diagnostics, settings};

    #[test_case(Rule::AirflowVariableGetOutsideTask, Path::new("AIR003.py"))]
    #[test_case(Rule::AirflowVariableGetOutsideTask, Path::new("AIR003_no_dag.py"))]
    #[test_case(
        Rule::AirflowVariableGetOutsideTask,
        Path::new("AIR003_dag_decorator.py")
    )]
    #[test_case(Rule::AirflowTaskBranchAsShortCircuit, Path::new("AIR004.py"))]
    #[test_case(Rule::AirflowTaskBranchAsShortCircuit, Path::new("AIR004_sdk.py"))]
    #[test_case(Rule::AirflowXcomPullInTemplateString, Path::new("AIR201.py"))]
    #[test_case(Rule::AirflowTaskImplicitMultipleOutputs, Path::new("AIR202.py"))]
    #[test_case(Rule::Airflow31Moved, Path::new("AIR321_names.py"))]
    #[test_case(Rule::Airflow3IncompatibleFunctionSignature, Path::new("AIR303.py"))]
    #[test_case(Rule::Airflow3DagDynamicValue, Path::new("AIR304.py"))]
    #[test_case(Rule::Airflow3SuggestedUpdate, Path::new("AIR311_args.py"))]
    #[test_case(Rule::Airflow3SuggestedUpdate, Path::new("AIR311_names.py"))]
    #[test_case(Rule::Airflow3SuggestedUpdate, Path::new("AIR311_try.py"))]
    #[test_case(Rule::Airflow3SuggestedToMoveToProvider, Path::new("AIR312.py"))]
    #[test_case(Rule::Airflow3SuggestedToMoveToProvider, Path::new("AIR312_try.py"))]
    fn rules(rule_code: Rule, path: &Path) -> Result<()> {
        let snapshot = format!("{}_{}", rule_code.name(), path.to_string_lossy());
        let diagnostics = test_path(
            Path::new("airflow").join(path).as_path(),
            &settings::LinterSettings::for_rule(rule_code),
        )?;
        assert_diagnostics!(snapshot, diagnostics);
        Ok(())
    }
}
