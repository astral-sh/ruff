use ruff_macros::{ViolationMetadata, derive_message_formats};
use ruff_python_ast::ExprLambda;
use ruff_text_size::Ranged;

use crate::Violation;
use crate::checkers::ast::Checker;
use crate::codes::Category;
use crate::rules::flake8_builtins::helpers::shadows_builtin;

/// ## What it does
/// Checks for lambda parameters that use the same names as Python builtins.
///
/// ## Why is this bad?
/// Reusing a builtin name for the name of a lambda parameter increases the
/// difficulty of reading and maintaining the code and can cause
/// non-obvious errors. Readers may mistake the variable for the
/// builtin, and vice versa.
///
/// Builtins can be marked as exceptions to this rule via the
/// [`lint.flake8-builtins.ignorelist`] configuration option.
///
/// ## Options
/// - `lint.flake8-builtins.ignorelist`
#[derive(ViolationMetadata)]
#[violation_metadata(stable_since = "0.9.0", category = Category::Pedantic)]
pub(crate) struct BuiltinLambdaParameterShadowing {
    name: String,
}

impl Violation for BuiltinLambdaParameterShadowing {
    #[derive_message_formats]
    fn message(&self) -> String {
        let BuiltinLambdaParameterShadowing { name } = self;
        format!("Lambda parameter `{name}` is shadowing a Python builtin")
    }
}

/// A006
pub(crate) fn builtin_lambda_parameter_shadowing(checker: &Checker, lambda: ExprLambda<'_>) {
    let Some(parameters) = lambda.parameters() else {
        return;
    };
    for param in parameters.iter_non_variadic_params() {
        let name = param.name();
        if shadows_builtin(
            name.as_str(),
            checker.source_type,
            &checker.settings().flake8_builtins.ignorelist,
            checker.target_version(),
        ) {
            checker.report_diagnostic(
                BuiltinLambdaParameterShadowing {
                    name: name.to_string(),
                },
                name.range(),
            );
        }
    }
}
