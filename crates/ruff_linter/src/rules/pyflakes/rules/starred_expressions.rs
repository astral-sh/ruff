use ruff_python_ast::Expr;
use ruff_text_size::TextRange;

use ruff_macros::{ViolationMetadata, derive_message_formats};

use crate::codes::Category;
use crate::{Violation, checkers::ast::Checker};

/// ## What it does
/// Checks for the use of too many expressions in starred assignment statements.
///
/// ## Why is this bad?
/// In assignment statements, starred expressions can be used to unpack iterables.
///
/// CPython permits at most 255 targets before a starred expression and
/// 16,777,215 targets after it.
///
/// ## References
/// - [PEP 3132 – Extended Iterable Unpacking](https://peps.python.org/pep-3132/)
#[derive(ViolationMetadata)]
#[violation_metadata(stable_since = "v0.0.32", category = Category::Correctness)]
pub(crate) struct ExpressionsInStarAssignment;

impl Violation for ExpressionsInStarAssignment {
    #[derive_message_formats]
    fn message(&self) -> String {
        "Too many expressions in star-unpacking assignment".to_string()
    }
}

/// ## What it does
/// Checks for the use of multiple starred expressions in assignment statements.
///
/// ## Why is this bad?
/// In assignment statements, starred expressions can be used to unpack iterables.
/// Including more than one starred expression on the left-hand-side of an
/// assignment will cause a `SyntaxError`, as it is unclear which expression
/// should receive the remaining values.
///
/// ## Example
/// ```python
/// *foo, *bar, baz = (1, 2, 3)
/// ```
///
/// ## References
/// - [PEP 3132 – Extended Iterable Unpacking](https://peps.python.org/pep-3132/)
#[derive(ViolationMetadata)]
#[violation_metadata(stable_since = "v0.0.32", category = Category::Correctness)]
pub(crate) struct MultipleStarredExpressions;

impl Violation for MultipleStarredExpressions {
    #[derive_message_formats]
    fn message(&self) -> String {
        "Two starred expressions in assignment".to_string()
    }
}

/// F621
pub(crate) fn starred_expressions(checker: &Checker, elts: &[Expr], location: TextRange) {
    if let Some(starred_index) = elts
        .iter()
        .position(|expr| matches!(expr, Expr::Starred(_)))
        && (starred_index >= 1 << 8 || elts.len() - starred_index > 1 << 24)
    {
        checker.report_diagnostic(ExpressionsInStarAssignment, location);
    }
}
