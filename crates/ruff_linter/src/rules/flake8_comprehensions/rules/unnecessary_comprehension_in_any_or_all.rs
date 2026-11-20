use ruff_macros::{ViolationMetadata, derive_message_formats};
use ruff_python_ast::helpers::any_over_expr;
use ruff_python_ast::{ArgOrKeyword, Arguments, Comprehension, Expr, ExprKind};
use ruff_text_size::{Ranged, TextSize};

use crate::checkers::ast::Checker;
use crate::codes::Category;
use crate::rules::flake8_comprehensions::fixes;
use crate::{Edit, Fix, FixAvailability, Violation};

/// ## What it does
/// Checks for list or set comprehensions passed to `any()` or `all()`.
///
/// ## Why is this bad?
/// Both functions accept a generator expression, which avoids allocating a
/// temporary list or set.
///
/// `any` and `all` can also short-circuit iteration, saving a lot of time. The unnecessary
/// comprehension forces a full iteration of the input iterable, giving up the benefits of
/// short-circuiting. For example, compare the performance of `all` with a list comprehension
/// against that of a generator in a case where an early short-circuit is possible (almost 40x
/// faster):
///
/// ```console
/// In [1]: %timeit all([i for i in range(1000)])
/// 8.14 µs ± 25.4 ns per loop (mean ± std. dev. of 7 runs, 100,000 loops each)
///
/// In [2]: %timeit all(i for i in range(1000))
/// 212 ns ± 0.892 ns per loop (mean ± std. dev. of 7 runs, 1,000,000 loops each)
/// ```
///
/// This performance improvement is due to short-circuiting. If the entire iterable has to be
/// traversed, the comprehension version may even be a bit faster: list allocation overhead is not
/// necessarily greater than generator overhead.
///
/// Applying this rule simplifies the code and will usually save memory, but in the absence of
/// short-circuiting it may not improve performance. (It may even slightly regress performance,
/// though the difference will usually be small.)
///
/// ## Example
/// ```python
/// any([x.id for x in bar])
/// all([x.id for x in bar])
/// ```
///
/// Use instead:
/// ```python
/// any(x.id for x in bar)
/// all(x.id for x in bar)
/// ```
///
/// ## Fix safety
/// This rule's fix is marked as unsafe, as it can change the behavior of the code if the iteration
/// has side effects (due to laziness and short-circuiting). The fix may also drop comments when
/// rewriting some comprehensions.
///
/// ## See also
///
/// For `sum()`, `min()`, and `max()`, see [`unnecessary-comprehension-in-reduction`].
///
/// [`unnecessary-comprehension-in-reduction`]: https://docs.astral.sh/ruff/rules/unnecessary-comprehension-in-reduction/
#[derive(ViolationMetadata)]
#[violation_metadata(stable_since = "v0.0.262", category = Category::Performance)]
pub(crate) struct UnnecessaryComprehensionInAnyOrAll {
    comprehension_kind: ComprehensionKind,
}

impl Violation for UnnecessaryComprehensionInAnyOrAll {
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

/// C419
pub(crate) fn unnecessary_comprehension_in_any_or_all(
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
    if !matches!(
        checker.semantic().resolve_builtin_symbol(func),
        Some("any" | "all")
    ) {
        return;
    }

    checker
        .report_diagnostic(
            UnnecessaryComprehensionInAnyOrAll { comprehension_kind },
            arg.range(),
        )
        .try_set_fix(|| fix_comprehension(checker, expr, arg, arguments));
}

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub(super) enum ComprehensionKind {
    List,
    Set,
}

impl ComprehensionKind {
    /// Skips comprehensions that would produce asynchronous generators.
    pub(super) fn from_expr(expr: Expr<'_>) -> Option<Self> {
        let (elt, generators, kind) = match expr.classify() {
            ExprKind::ListComp(comp) => (comp.elt(), comp.generators(), Self::List),
            ExprKind::SetComp(comp) => (comp.elt(), comp.generators(), Self::Set),
            _ => return None,
        };
        if generators.iter().any(Comprehension::is_async) || any_over_expr(elt, Expr::is_await_expr)
        {
            return None;
        }
        Some(kind)
    }
}

pub(super) fn fix_comprehension(
    checker: &Checker,
    expr: Expr<'_>,
    arg: Expr<'_>,
    arguments: Arguments<'_>,
) -> anyhow::Result<Fix> {
    if arguments.len() == 1 {
        // If there's only one argument, remove the list or set brackets.
        fixes::fix_unnecessary_comprehension_in_call(expr, checker.locator(), checker.stylist())
    } else {
        // If there are multiple arguments, replace the list or set brackets with parentheses.
        // If a function call has multiple arguments, one of which is a generator, then the
        // generator must be parenthesized.

        // Replace `[` with `(`.
        let collection_start = Edit::replacement(
            "(".to_string(),
            arg.start(),
            arg.start() + TextSize::from(1),
        );

        // Replace `]` with `)`.
        let collection_end =
            Edit::replacement(")".to_string(), arg.end() - TextSize::from(1), arg.end());

        Ok(Fix::unsafe_edits(collection_start, [collection_end]))
    }
}
