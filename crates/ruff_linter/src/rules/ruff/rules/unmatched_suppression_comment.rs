use ruff_macros::{ViolationMetadata, derive_message_formats};

use crate::Violation;
use crate::codes::Category;

/// ## What it does
/// Checks for unmatched range suppression comments
///
/// ## Why is this bad?
/// Unmatched range suppression comments can inadvertently suppress violations
/// over larger sections of code than intended, particularly at module scope.
///
/// ## Example
/// ```python
/// def foo():
///     # ruff: disable[F841]  # unmatched
///     unused = 1
///
///     return 2
/// ```
///
/// Use instead:
/// ```python
/// def foo():
///     # ruff: disable[F841]
///     unused = 1
///     # ruff: enable[F841]
///
///     return 2
/// ```
///
/// ## References
/// - [Ruff error suppression](https://docs.astral.sh/ruff/linter/#error-suppression)
#[derive(ViolationMetadata)]
#[violation_metadata(stable_since = "0.15.0", category = Category::Suspicious)]
pub(crate) struct UnmatchedSuppressionComment;

impl Violation for UnmatchedSuppressionComment {
    #[derive_message_formats]
    fn message(&self) -> String {
        "Suppression comment without matching `#ruff:enable` comment".to_string()
    }
}
