use ruff_macros::{ViolationMetadata, derive_message_formats};
use ruff_python_ast::Arguments;
use ruff_python_ast::Expr;
use ruff_text_size::Ranged;

use crate::checkers::ast::Checker;
use crate::codes::Category;
use crate::preview::is_reversed_sorted_split_enabled;
use crate::rules::flake8_comprehensions::fixes;
use crate::{AlwaysFixableViolation, Applicability, Fix};

/// ## What it does
/// Checks for unnecessary `list()` calls around `sorted()`. In stable mode,
/// this rule also checks for `reversed()` calls around `sorted()`.
///
/// ## Why is this bad?
/// It is unnecessary to use `list()` around `sorted()`, as the latter already
/// returns a list.
///
/// It is also unnecessary to use `reversed()` around `sorted()`, as the latter
/// has a `reverse` argument that can be used in lieu of an additional
/// `reversed()` call.
///
/// In both cases, it's clearer to avoid the redundant call. Removing `list()`
/// also avoids copying the entire list.
///
/// ## Example
/// ```python
/// list(sorted(iterable))
/// ```
///
/// Use instead:
/// ```python
/// sorted(iterable)
/// ```
///
/// ## Fix safety
/// This rule's fix is marked as unsafe for `reversed()` cases, as `reversed()`
/// and `reverse=True` will yield different results in the event of custom sort
/// keys or equality functions. Specifically, `reversed()` will reverse the order
/// of the collection, while `sorted()` with `reverse=True` will perform a stable
/// reverse sort, which will preserve the order of elements that compare as
/// equal.
///
/// The fix is marked as safe for `list()` cases, as removing `list()` around
/// `sorted()` does not change the behavior.
///
/// ## See also
/// In [preview], this rule only checks for `list()` calls. See
/// [`unnecessary-reversed-call-around-sorted`] for `reversed()` calls.
///
/// [preview]: https://docs.astral.sh/ruff/preview/
/// [`unnecessary-reversed-call-around-sorted`]: https://docs.astral.sh/ruff/rules/unnecessary-reversed-call-around-sorted/
#[derive(ViolationMetadata)]
#[violation_metadata(stable_since = "v0.0.73", category = Category::Performance)]
pub(crate) struct UnnecessaryListCallAroundSorted {
    func: UnnecessaryFunction,
}

impl AlwaysFixableViolation for UnnecessaryListCallAroundSorted {
    #[derive_message_formats]
    fn message(&self) -> String {
        let UnnecessaryListCallAroundSorted { func } = self;
        format!("Unnecessary `{func}()` call around `sorted()`")
    }

    fn fix_title(&self) -> String {
        let UnnecessaryListCallAroundSorted { func } = self;
        format!("Remove unnecessary `{func}()` call")
    }
}

/// ## What it does
/// Checks for `reversed()` calls around `sorted()` calls.
///
/// ## Why is this bad?
/// `sorted()` can sort in descending order directly via its `reverse` argument.
///
/// ## Example
/// ```python
/// reversed(sorted(iterable))
/// ```
///
/// Use instead:
/// ```python
/// sorted(iterable, reverse=True)
/// ```
///
/// ## Fix safety
/// This fix is marked as unsafe because `reversed()` returns an iterator, while
/// `sorted()` returns a list. In addition, `reverse=True` preserves the relative
/// order of elements with equal sort keys, while `reversed()` reverses it.
///
/// ## See also
/// In stable mode, [`unnecessary-list-call-around-sorted`] (`C413`) covers this case.
///
/// [`unnecessary-list-call-around-sorted`]: https://docs.astral.sh/ruff/rules/unnecessary-list-call-around-sorted/
#[derive(ViolationMetadata)]
#[violation_metadata(preview_since = "NEXT_RUFF_VERSION", category = Category::Complexity)]
pub(crate) struct UnnecessaryReversedCallAroundSorted;

impl AlwaysFixableViolation for UnnecessaryReversedCallAroundSorted {
    #[derive_message_formats]
    fn message(&self) -> String {
        "Unnecessary `reversed()` call around `sorted()`".to_string()
    }

    fn fix_title(&self) -> String {
        "Remove unnecessary `reversed()` call".to_string()
    }
}

/// `C413`, `unnecessary-reversed-call-around-sorted`
pub(crate) fn unnecessary_call_around_sorted(
    checker: &Checker,
    &expr: &Expr<'_>,
    outer_func: Expr<'_>,
    arguments: Arguments<'_>,
) {
    let args = arguments.args();
    let Some(inner_call) = args.first().and_then(ruff_python_ast::Expr::as_call_expr) else {
        return;
    };
    let semantic = checker.semantic();
    let Some(outer_func_name) = semantic.resolve_builtin_symbol(outer_func) else {
        return;
    };
    let Some(unnecessary_function) = UnnecessaryFunction::try_from_str(outer_func_name) else {
        return;
    };
    if !semantic.match_builtin_expr(inner_call.func(), "sorted") {
        return;
    }
    let diagnostic = match unnecessary_function {
        UnnecessaryFunction::Reversed if is_reversed_sorted_split_enabled(checker.settings()) => {
            checker.report_diagnostic_if_enabled(UnnecessaryReversedCallAroundSorted, expr.range())
        }
        func => checker
            .report_diagnostic_if_enabled(UnnecessaryListCallAroundSorted { func }, expr.range()),
    };
    let Some(mut diagnostic) = diagnostic else {
        return;
    };
    diagnostic.try_set_fix(|| {
        let edit =
            fixes::fix_unnecessary_call_around_sorted(expr, checker.locator(), checker.stylist())?;
        let applicability = match unnecessary_function {
            UnnecessaryFunction::List => Applicability::Safe,
            UnnecessaryFunction::Reversed => Applicability::Unsafe,
        };
        Ok(Fix::applicable_edit(edit, applicability))
    });
}

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
enum UnnecessaryFunction {
    List,
    Reversed,
}

impl UnnecessaryFunction {
    fn try_from_str(name: &str) -> Option<Self> {
        match name {
            "list" => Some(Self::List),
            "reversed" => Some(Self::Reversed),
            _ => None,
        }
    }

    const fn as_str(self) -> &'static str {
        match self {
            Self::List => "list",
            Self::Reversed => "reversed",
        }
    }
}

impl std::fmt::Display for UnnecessaryFunction {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}
