use ruff_macros::{ViolationMetadata, derive_message_formats};
use ruff_python_ast::ExprCallFields;
use ruff_python_ast::ExprKind;
use ruff_text_size::Ranged;

use crate::checkers::ast::Checker;
use crate::codes::Category;
use crate::rules::flake8_comprehensions::fixes;
use crate::rules::flake8_comprehensions::helpers::exactly_one_argument_with_matching_function;
use crate::{AlwaysFixableViolation, Fix};

/// ## What it does
/// Checks for unnecessary list comprehensions.
///
/// ## Why is this bad?
/// Passing a list comprehension to `dict()` builds a temporary list and then
/// iterates over it to build the dictionary. A dictionary comprehension builds
/// the dictionary directly, avoiding the extra allocation and iteration.
///
/// ## Example
/// ```python
/// dict([(x, f(x)) for x in foo])
/// ```
///
/// Use instead:
/// ```python
/// {x: f(x) for x in foo}
/// ```
///
/// ## Fix safety
/// This rule's fix is marked as unsafe, as it may occasionally drop comments
/// when rewriting the call. In most cases, though, comments will be preserved.
#[derive(ViolationMetadata)]
#[violation_metadata(stable_since = "v0.0.58", category = Category::Performance)]
pub(crate) struct UnnecessaryListComprehensionDict;

impl AlwaysFixableViolation for UnnecessaryListComprehensionDict {
    #[derive_message_formats]
    fn message(&self) -> String {
        "Unnecessary list comprehension (rewrite as a dict comprehension)".to_string()
    }

    fn fix_title(&self) -> String {
        "Rewrite as a dict comprehension".to_string()
    }
}

/// C404 (`dict([...])`)
pub(crate) fn unnecessary_list_comprehension_dict(checker: &Checker, call: &ExprCallFields<'_>) {
    let Some(argument) = exactly_one_argument_with_matching_function("dict", call) else {
        return;
    };
    let ExprKind::ListComp(list_comp) = argument.classify() else {
        return;
    };
    let elt = list_comp.elt();
    let ExprKind::Tuple(tuple) = elt.classify() else {
        return;
    };
    if tuple.elts().len() != 2 {
        return;
    }
    if !checker.semantic().has_builtin_binding("dict") {
        return;
    }
    let mut diagnostic = checker.report_diagnostic(UnnecessaryListComprehensionDict, call.range());
    diagnostic.try_set_fix(|| {
        fixes::fix_unnecessary_list_comprehension_dict(call.node.into(), checker)
            .map(Fix::unsafe_edit)
    });
}
