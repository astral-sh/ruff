use ruff_macros::{ViolationMetadata, derive_message_formats};
use ruff_python_ast::Parameter;
use ruff_python_semantic::analyze::visibility::{is_overload, is_override};
use ruff_text_size::Ranged;

use crate::Violation;
use crate::checkers::ast::Checker;
use crate::codes::Category;

use crate::rules::flake8_builtins::helpers::shadows_builtin;

/// ## What it does
/// Checks for function parameters that use the same names as builtins.
///
/// ## Why is this bad?
/// Reusing a builtin name for the name of a parameter increases the
/// difficulty of reading and maintaining the code, and can cause
/// non-obvious errors, as readers may mistake the parameter for the
/// builtin and vice versa.
///
/// Function definitions decorated with [`@override`][override] or
/// [`@overload`][overload] are exempt from this rule by default.
/// Builtins can be marked as exceptions to this rule via the
/// [`lint.flake8-builtins.ignorelist`] configuration option.
///
/// ## Example
/// ```python
/// def remove_duplicates(list, list2):
///     result = set()
///     for value in list:
///         result.add(value)
///     for value in list2:
///         result.add(value)
///     return list(result)  # TypeError: 'list' object is not callable
/// ```
///
/// Use instead:
/// ```python
/// def remove_duplicates(list1, list2):
///     result = set()
///     for value in list1:
///         result.add(value)
///     for value in list2:
///         result.add(value)
///     return list(result)
/// ```
///
/// ## Options
/// - `lint.flake8-builtins.ignorelist`
///
/// ## References
/// - [_Is it bad practice to use a built-in function name as an attribute or method identifier?_](https://stackoverflow.com/questions/9109333/is-it-bad-practice-to-use-a-built-in-function-name-as-an-attribute-or-method-ide)
/// - [_Why is it a bad idea to name a variable `id` in Python?_](https://stackoverflow.com/questions/77552/id-is-a-bad-variable-name-in-python)
///
/// [override]: https://docs.python.org/3/library/typing.html#typing.override
/// [overload]: https://docs.python.org/3/library/typing.html#typing.overload
#[derive(ViolationMetadata)]
#[violation_metadata(stable_since = "v0.0.48", category = Category::Pedantic)]
pub(crate) struct BuiltinParameterShadowing {
    name: String,
}

impl Violation for BuiltinParameterShadowing {
    #[derive_message_formats]
    fn message(&self) -> String {
        let BuiltinParameterShadowing { name } = self;
        format!("Function parameter `{name}` is shadowing a Python builtin")
    }
}

/// A002
pub(crate) fn builtin_parameter_shadowing(checker: &Checker, parameter: Parameter<'_>) {
    if shadows_builtin(
        parameter.name().as_str(),
        checker.source_type,
        &checker.settings().flake8_builtins.ignorelist,
        checker.target_version(),
    ) {
        // Ignore parameters in lambda expressions.
        // (That is the domain of A006.)
        if checker
            .semantic()
            .current_expression()
            .is_some_and(ruff_python_ast::Expr::is_lambda_expr)
        {
            return;
        }
        // Ignore `@override` and `@overload` decorated functions.
        if checker
            .semantic()
            .current_statement()
            .as_function_def_stmt()
            .is_some_and(|function_def| {
                is_override(function_def.decorator_list(), checker.semantic())
                    || is_overload(function_def.decorator_list(), checker.semantic())
            })
        {
            return;
        }

        checker.report_diagnostic(
            BuiltinParameterShadowing {
                name: parameter.name().to_string(),
            },
            parameter.name().range(),
        );
    }
}
