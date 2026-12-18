use crate::checkers::ast::Checker;
use crate::codes::Category;
use crate::rules::flake8_pytest_style::helpers::is_likely_pytest_test;
use crate::{Edit, Fix, Violation};
use ruff_macros::{ViolationMetadata, derive_message_formats};
use ruff_python_ast::StmtFunctionDef;
use ruff_text_size::Ranged;

/// ## What it does
/// Checks for parameters of test functions with default values.
///
/// ## Why is this bad?
/// Such a parameter will always have the default value during the test
/// regardless of whether a fixture with the same name is defined.
///
/// ## Example
///
/// ```python
/// def test_foo(a=1): ...
/// ```
///
/// Use instead:
///
/// ```python
/// def test_foo(a): ...
/// ```
///
/// ## Fix safety
/// This rule's fix is marked as unsafe, as modifying a function signature can
/// change the behavior of the code.
///
/// ## References
/// - [Original Pytest issue](https://github.com/pytest-dev/pytest/issues/12693)
#[derive(ViolationMetadata)]
#[violation_metadata(stable_since = "0.12.0", category = Category::Pedantic)]
pub(crate) struct PytestParameterWithDefaultValue {
    parameter_name: String,
}

impl Violation for PytestParameterWithDefaultValue {
    #[derive_message_formats]
    fn message(&self) -> String {
        format!(
            "Test function parameter `{}` has a default value",
            self.parameter_name
        )
    }

    fn fix_title(&self) -> Option<String> {
        Some("Remove default value".to_string())
    }
}

/// PT028
pub(crate) fn pytest_parameter_with_default_value(
    checker: &Checker,
    function_def: &StmtFunctionDef,
) {
    if !is_likely_pytest_test(function_def, checker) {
        return;
    }

    for parameter in function_def.parameters.as_ref() {
        let Some(default) = parameter.default() else {
            continue;
        };
        let parameter_name = parameter.name().to_string();
        let kind = PytestParameterWithDefaultValue { parameter_name };
        let edit = Edit::deletion(
            parameter.range_without_default(checker.tokens()).end(),
            parameter.end(),
        );
        let fix = Fix::display_only_edit(edit);
        checker
            .report_diagnostic(kind, default.range())
            .set_fix(fix);
    }
}
