use ruff_python_ast::{Expr, NodeList};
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
/// In CPython, no more than 255 assignments are allowed before a starred
/// expression, and no more than 8,388,606 expressions are allowed after a starred
/// expression.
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
pub(crate) fn starred_expressions(
    checker: &Checker,
    elts: NodeList<'_, ruff_python_ast::kind::Expr>,
    location: TextRange,
) {
    const BEFORE_LIMIT: usize = 1 << 8;

    // Exceeding either limit requires at least 256 targets plus the starred target.
    if elts.len() <= BEFORE_LIMIT {
        return;
    }

    let Some(before) = elts.iter().position(Expr::is_starred_expr) else {
        return;
    };
    let after = elts.len() - before - 1;

    // CPython packs both counts into the signed argument of UNPACK_EX, with
    // the low eight bits reserved for the targets before the star.
    // https://github.com/python/cpython/blob/v3.15.0/Python/codegen.c#L3495-L3502
    if before >= BEFORE_LIMIT || after >= (i32::MAX >> 8) as usize {
        checker.report_diagnostic(ExpressionsInStarAssignment, location);
    }
}
