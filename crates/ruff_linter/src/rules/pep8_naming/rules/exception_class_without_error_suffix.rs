use ruff_python_ast::{Arguments, ExprKind, Stmt};

use ruff_macros::{ViolationMetadata, derive_message_formats};
use ruff_python_ast::identifier::Identifier;

use crate::Violation;
use crate::checkers::ast::Checker;
use crate::codes::Category;
use crate::rules::pep8_naming::settings::IgnoreNames;

/// ## What it does
/// Checks for custom exception definitions that omit the `Error` suffix.
///
/// ## Why is this bad?
/// The `Error` suffix is recommended by [PEP 8]:
///
/// > Because exceptions should be classes, the class naming convention
/// > applies here. However, you should use the suffix `"Error"` on your
/// > exception names (if the exception actually is an error).
///
/// ## Example
///
/// ```python
/// class Validation(Exception): ...
/// ```
///
/// Use instead:
///
/// ```python
/// class ValidationError(Exception): ...
/// ```
///
/// ## Options
/// - `lint.pep8-naming.ignore-names`
/// - `lint.pep8-naming.extend-ignore-names`
///
/// [PEP 8]: https://peps.python.org/pep-0008/#exception-names
#[derive(ViolationMetadata)]
#[violation_metadata(stable_since = "v0.0.89", category = Category::Pedantic)]
pub(crate) struct ExceptionClassWithoutErrorSuffix {
    name: String,
}

impl Violation for ExceptionClassWithoutErrorSuffix {
    #[derive_message_formats]
    fn message(&self) -> String {
        let ExceptionClassWithoutErrorSuffix { name } = self;
        format!("Exception name `{name}` should be named with an Error suffix")
    }
}

/// N818
pub(crate) fn exception_class_without_error_suffix(
    checker: &Checker,
    class_def: Stmt<'_>,
    arguments: Option<Arguments<'_>>,
    name: &str,
    ignore_names: &IgnoreNames,
) {
    if name.ends_with("Error") {
        return;
    }

    if !arguments.is_some_and(|arguments| {
        arguments.args().iter().any(|base| {
            if let ExprKind::Name(name_node) = base.classify() {
                let id = name_node.id();
                id == "Exception" || id.ends_with("Error")
            } else {
                false
            }
        })
    }) {
        return;
    }

    // Ignore any explicitly-allowed names.
    if ignore_names.matches(name) {
        return;
    }

    checker.report_diagnostic(
        ExceptionClassWithoutErrorSuffix {
            name: name.to_string(),
        },
        class_def.identifier(),
    );
}
