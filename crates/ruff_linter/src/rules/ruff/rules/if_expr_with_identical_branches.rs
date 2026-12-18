use ruff_macros::{ViolationMetadata, derive_message_formats};
use ruff_python_ast::ExprIf;
use ruff_python_ast::comparable::ComparableExpr;
use ruff_text_size::Ranged;

use crate::Violation;
use crate::checkers::ast::Checker;
use crate::codes::Category;

/// ## What it does
/// Checks for useless `if`-`else` conditions with identical arms.
///
/// ## Why is this bad?
/// Useless `if`-`else` conditions add unnecessary complexity to the code without
/// providing any logical benefit. Assigning the value directly is clearer.
///
/// ## Example
/// ```python
/// foo = x if y else x
/// ```
///
/// Use instead:
/// ```python
/// foo = x
/// ```
#[derive(ViolationMetadata)]
#[violation_metadata(stable_since = "0.9.0", category = Category::Correctness)]
pub(crate) struct IfExprWithIdenticalBranches;

impl Violation for IfExprWithIdenticalBranches {
    #[derive_message_formats]
    fn message(&self) -> String {
        "Useless `if`-`else` condition".to_string()
    }
}

/// RUF034
pub(crate) fn if_expr_with_identical_branches(checker: &Checker, if_expr: ExprIf<'_>) {
    let body = if_expr.body();
    let orelse = if_expr.orelse();
    let range = if_expr.range();

    // Skip if the `body` and `orelse` are not the same.
    if ComparableExpr::from(body) != ComparableExpr::from(orelse) {
        return;
    }

    checker.report_diagnostic(IfExprWithIdenticalBranches, range);
}
