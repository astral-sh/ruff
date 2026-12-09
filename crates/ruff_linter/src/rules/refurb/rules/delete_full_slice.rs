use ruff_macros::{ViolationMetadata, derive_message_formats};
use ruff_python_ast::{self as ast, Expr, ExprName, StmtDelete};
use ruff_python_semantic::SemanticModel;
use ruff_python_semantic::analyze::typing::is_list;
use ruff_text_size::Ranged;

use crate::checkers::ast::Checker;
use crate::codes::Category;
use crate::{Edit, Fix, FixAvailability, Violation};

use crate::rules::refurb::helpers::generate_method_call;

/// ## What it does
/// Checks for `del` statements that delete the entire slice of a list.
///
/// ## Why is this bad?
/// It is faster and more succinct to remove all items via the `clear()`
/// method.
///
/// ## Known problems
/// This rule is prone to false negatives due to type inference limitations,
/// as it will only detect lists that are instantiated as literals or annotated
/// with a type annotation.
///
/// ## Example
/// ```python
/// nums = [1, 2, 3]
///
/// del nums[:]
/// ```
///
/// Use instead:
/// ```python
/// nums = [1, 2, 3]
///
/// nums.clear()
/// ```
///
/// ## Fix safety
/// This rule's fix is always marked as unsafe because replacing a full-slice
/// deletion with `clear()` can change runtime behavior for `list` subclasses
/// that override `__delitem__` or `clear`, or for objects annotated as `list`
/// that do not implement `clear`. Additionally, any comments inside the `del`
/// statement will be removed.
///
/// ## References
/// - [Python documentation: Mutable Sequence Types](https://docs.python.org/3/library/stdtypes.html#typesseq-mutable)
/// - [Python documentation: `list.clear()`](https://docs.python.org/3/library/stdtypes.html#sequence.clear)
#[derive(ViolationMetadata)]
#[violation_metadata(preview_since = "v0.0.287", category = Category::Complexity)]
pub(crate) struct DeleteFullSlice;

impl Violation for DeleteFullSlice {
    const FIX_AVAILABILITY: FixAvailability = FixAvailability::Sometimes;

    #[derive_message_formats]
    fn message(&self) -> String {
        "Prefer `clear` over deleting a full slice".to_string()
    }

    fn fix_title(&self) -> Option<String> {
        Some("Replace with `clear()`".to_string())
    }
}

/// FURB131
pub(crate) fn delete_full_slice(checker: &Checker, delete: StmtDelete<'_>) {
    for target in delete.targets() {
        let Some(name) = match_full_slice(target, checker.semantic()) else {
            continue;
        };

        let mut diagnostic = checker.report_diagnostic(DeleteFullSlice, delete.range());

        // Fix is only supported for single-target deletions.
        if delete.targets().len() == 1 {
            let replacement =
                generate_method_call(name.id().as_str(), "clear", checker.generator());
            diagnostic.set_fix(Fix::unsafe_edit(Edit::replacement(
                replacement,
                delete.start(),
                delete.end(),
            )));
        }
    }
}

/// Match `del expr[:]` where `expr` is a list.
fn match_full_slice<'a>(expr: Expr<'a>, semantic: &SemanticModel) -> Option<ExprName<'a>> {
    // Check that it is `del expr[...]`.
    let subscript = expr.as_subscript_expr()?;

    // Check that it is` `del expr[:]`.
    if !matches!(
        subscript.slice().fields(),
        ast::ExprFields::Slice(ast::ExprSliceFields {
            lower: None,
            upper: None,
            step: None,
            node: _,
        })
    ) {
        return None;
    }

    // It should only apply to variables that are known to be lists.
    let name = subscript.value().as_name_expr()?;
    let binding = semantic.binding(semantic.only_binding(name)?);
    if !is_list(binding, semantic) {
        return None;
    }

    // Name is needed for the fix suggestion.
    Some(name)
}
