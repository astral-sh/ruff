use ruff_macros::{ViolationMetadata, derive_message_formats};
use ruff_python_ast::{ArgOrKeyword, Arguments, Expr};
use ruff_text_size::Ranged;

use super::unnecessary_comprehension_in_any_or_all::{ComprehensionKind, fix_comprehension};
use crate::checkers::ast::Checker;
use crate::codes::Category;
use crate::{FixAvailability, Violation};

/// ## What it does
///
/// Checks for list comprehensions passed to `sum()`, `min()`, or `max()` and
/// set comprehensions passed to `min()` or `max()`.
///
/// ## Why is this bad?
///
/// A generator expression avoids building a temporary list or set in memory.
/// This can be useful for large inputs. However, `sum()`, `min()`, and `max()`
/// always consume the entire iterable, so a generator expression can be slower
/// than a list comprehension.
///
/// This rule allows set comprehensions passed to `sum()` because removing
/// duplicate values can change the result.
///
/// ## Example
///
/// ```python
/// sum([item.price for item in items])
/// ```
///
/// Use instead:
/// ```python
/// sum(item.price for item in items)
/// ```
///
/// ## Fix safety
///
/// This fix is marked as unsafe because it can change the order of side effects.
/// For example, `sum()` starts adding values before the generator has finished
/// producing them. The fix may also drop comments.
///
/// ## See also
///
/// For `any()` and `all()`, see [`unnecessary-comprehension-in-any-or-all`] (`C419`).
///
/// [`unnecessary-comprehension-in-any-or-all`]: https://docs.astral.sh/ruff/rules/unnecessary-comprehension-in-any-or-all/
#[derive(ViolationMetadata)]
#[violation_metadata(preview_since = "NEXT_RUFF_VERSION", category = Category::Pedantic)]
pub(crate) struct UnnecessaryComprehensionInReduction {
    comprehension_kind: ComprehensionKind,
}

impl Violation for UnnecessaryComprehensionInReduction {
    const FIX_AVAILABILITY: FixAvailability = FixAvailability::Sometimes;

    #[derive_message_formats]
    fn message(&self) -> String {
        match self.comprehension_kind {
            ComprehensionKind::List => "Unnecessary list comprehension".to_string(),
            ComprehensionKind::Set => "Unnecessary set comprehension".to_string(),
        }
    }

    fn fix_title(&self) -> Option<String> {
        Some("Remove unnecessary comprehension".to_string())
    }
}

/// `unnecessary-comprehension-in-reduction`
pub(crate) fn unnecessary_comprehension_in_reduction(
    checker: &Checker,
    &expr: &Expr<'_>,
    func: Expr<'_>,
    arguments: Arguments<'_>,
) {
    let mut items = arguments.iter_source_order();
    let Some(ArgOrKeyword::Arg(arg)) = items.next() else {
        return;
    };
    if items.any(|item| matches!(item, ArgOrKeyword::Keyword(_))) {
        return;
    }
    let Some(comprehension_kind) = ComprehensionKind::from_expr(arg) else {
        return;
    };
    match checker.semantic().resolve_builtin_symbol(func) {
        // A set removes duplicates, which can change the sum.
        Some("sum") if comprehension_kind == ComprehensionKind::Set => return,
        Some("sum" | "min" | "max") => {}
        _ => return,
    }

    checker
        .report_diagnostic(
            UnnecessaryComprehensionInReduction { comprehension_kind },
            arg.range(),
        )
        .try_set_fix(|| fix_comprehension(checker, expr, arg, arguments));
}
