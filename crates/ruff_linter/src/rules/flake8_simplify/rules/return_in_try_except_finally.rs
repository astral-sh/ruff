use ruff_python_ast::{self as ast, NodeList, Stmt, Suite};

use ruff_macros::{ViolationMetadata, derive_message_formats};
use ruff_text_size::Ranged;

use crate::Violation;
use crate::checkers::ast::Checker;
use crate::codes::Category;

/// ## What it does
/// Checks for `return` statements in `try`-`except` and `finally` blocks.
///
/// ## Why is this bad?
/// The `return` statement in a `finally` block will always be executed, even if
/// an exception is raised in the `try` or `except` block. This can lead to
/// unexpected behavior.
///
/// ## Example
/// ```python
/// import logging
///
///
/// def read_count(stream):
///     try:
///         return int(stream.readline())
///     except ValueError:
///         logging.warning("Invalid count")
///     finally:
///         stream.close()
///         return -1  # Overrides the parsed count.
/// ```
///
/// Use instead:
/// ```python
/// import logging
///
///
/// def read_count(stream):
///     try:
///         return int(stream.readline())
///     except ValueError:
///         logging.warning("Invalid count")
///     finally:
///         stream.close()
///     return -1
/// ```
///
/// ## References
/// - [Python documentation: Defining Clean-up Actions](https://docs.python.org/3/tutorial/errors.html#defining-clean-up-actions)
#[derive(ViolationMetadata)]
#[violation_metadata(stable_since = "v0.0.211", category = Category::Correctness)]
pub(crate) struct ReturnInTryExceptFinally;

impl Violation for ReturnInTryExceptFinally {
    #[derive_message_formats]
    fn message(&self) -> String {
        "Don't use `return` in `try`-`except` and `finally`".to_string()
    }
}

fn find_return(stmts: Suite<'_>) -> Option<Stmt<'_>> {
    stmts.iter().find(|stmt| stmt.is_return_stmt())
}

/// SIM107
pub(crate) fn return_in_try_except_finally(
    checker: &Checker,
    body: Suite<'_>,
    handlers: NodeList<'_, ruff_python_ast::kind::ExceptHandler>,
    finalbody: Suite<'_>,
) {
    let try_has_return = find_return(body).is_some();
    let except_has_return = handlers.iter().any(|handler| {
        let ast::ExceptHandlerKind::ExceptHandler(handler_node) = handler.classify();
        let body = handler_node.body();
        find_return(body).is_some()
    });

    if try_has_return || except_has_return {
        if let Some(finally_return) = find_return(finalbody) {
            checker.report_diagnostic(ReturnInTryExceptFinally, finally_return.range());
        }
    }
}
