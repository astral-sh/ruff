use ruff_macros::{ViolationMetadata, derive_message_formats};
use ruff_python_ast::ExprCallFields;
use ruff_python_ast::ExprKind;
use ruff_python_ast::helpers::Truthiness;
use ruff_python_semantic::analyze::logging::is_logger_candidate;
use ruff_python_stdlib::logging::LoggingLevel;
use ruff_text_size::Ranged;

use crate::checkers::ast::Checker;
use crate::codes::Category;
use crate::fix::edits::{Parentheses, remove_argument};
use crate::rules::flake8_logging::helpers::outside_handlers;
use crate::{Fix, FixAvailability, Violation};

/// ## What it does
/// Checks for logging calls with `exc_info=` outside exception handlers.
///
/// ## Why is this bad?
/// Using `exc_info=True` outside of an exception handler
/// attaches `None` as the exception information, leading to confusing messages:
///
/// ```pycon
/// >>> logging.warning("Uh oh", exc_info=True)
/// WARNING:root:Uh oh
/// NoneType: None
/// ```
///
/// ## Example
///
/// ```python
/// import logging
///
///
/// logging.warning("Foobar", exc_info=True)
/// ```
///
/// Use instead:
///
/// ```python
/// import logging
///
///
/// logging.warning("Foobar")
/// ```
///
/// ## Known limitations
/// This rule checks whether a call is _defined_ inside an exception handler, not
/// whether it _executes_ inside one. A function defined in an `except` block but
/// called outside of it will not be flagged, despite the fact that the call may
/// not have access to an active exception at runtime:
///
/// ```python
/// import logging
///
///
/// try:
///     raise ValueError()
/// except Exception:
///
///     def handler():
///         logging.error("Foobar", exc_info=True)  # LOG014 not raised (false negative)
///
///
/// handler()
/// ```
///
/// ## Fix safety
/// The fix is always marked as unsafe, as it changes runtime behavior.
///
/// ## Options
///
/// - `lint.logger-objects`
#[derive(ViolationMetadata)]
#[violation_metadata(stable_since = "0.12.0", category = Category::Suspicious)]
pub(crate) struct LoggingExcInfoOutsideExceptHandler;

impl Violation for LoggingExcInfoOutsideExceptHandler {
    const FIX_AVAILABILITY: FixAvailability = FixAvailability::Sometimes;

    #[derive_message_formats]
    fn message(&self) -> String {
        "`exc_info=` outside exception handlers".to_string()
    }

    fn fix_title(&self) -> Option<String> {
        Some("Remove `exc_info=`".to_string())
    }
}

/// LOG014
pub(crate) fn logging_exc_info_outside_except_handler(
    checker: &Checker,
    call: &ExprCallFields<'_>,
) {
    let Some(exc_info) = call.arguments.find_keyword("exc_info") else {
        return;
    };

    if !exc_info.value().is_literal_expr() {
        return;
    }

    let semantic = checker.semantic();

    if !outside_handlers(call.range().start(), semantic) {
        return;
    }

    let func = call.func;
    match func.classify() {
        ExprKind::Attribute(attribute) => {
            if LoggingLevel::from_attribute(&attribute.attr()).is_none() {
                return;
            }
            if !is_logger_candidate(func, semantic, &checker.settings().logger_objects) {
                return;
            }
        }

        ExprKind::Name(_) => {
            let Some(qualified_name) = semantic.resolve_qualified_name(func) else {
                return;
            };

            let ["logging", attr] = qualified_name.segments() else {
                return;
            };

            if *attr != "log" && LoggingLevel::from_attribute(attr).is_none() {
                return;
            }
        }

        _ => return,
    }

    let truthiness = Truthiness::from_expr(exc_info.value(), |id| semantic.has_builtin_binding(id));

    if truthiness.into_bool() != Some(true) {
        return;
    }

    let arguments = call.arguments;

    let mut diagnostic =
        checker.report_diagnostic(LoggingExcInfoOutsideExceptHandler, exc_info.range());

    diagnostic.try_set_fix(|| {
        let edit = remove_argument(
            &exc_info,
            arguments,
            Parentheses::Preserve,
            checker.source(),
            checker.tokens(),
        )?;
        Ok(Fix::unsafe_edit(edit))
    });
}
