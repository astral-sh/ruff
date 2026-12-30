use ruff_python_ast::{Expr, ExprCall, ExprContext, ExprUnaryOp, Number, UnaryOp};
use ruff_text_size::Ranged;

use crate::checkers::ast::Checker;
use crate::fix::edits::pad;
use crate::importer::ImportRequest;
use crate::preview::is_fix_os_path_splitext_enabled;
use crate::rules::flake8_use_pathlib::violations::OsPathSplitext;
use crate::{Edit, Fix};

pub(super) fn os_path_splitext(checker: &Checker, call: &ExprCall) {
    let Some(mut diagnostic) =
        checker.report_diagnostic_if_enabled(OsPathSplitext, call.func.range())
    else {
        return;
    };

    if !is_fix_os_path_splitext_enabled(checker.settings()) || !call.arguments.keywords.is_empty() {
        return;
    }
    let [Expr::StringLiteral(filename)] = call.arguments.args.as_ref() else {
        return;
    };
    let Some(Expr::Subscript(subscript)) = checker.semantic().current_expression_parent() else {
        return;
    };
    let range = subscript.range();
    if subscript.value.range() != call.range()
        || subscript.ctx != ExprContext::Load
        || checker.comment_ranges().intersects(range)
    {
        return;
    }

    // Both APIs split portable basenames with nonempty dot-separated components at the last dot.
    let name = filename.value.to_str();
    if !name.contains('.')
        || !name.split('.').all(|part| {
            !part.is_empty()
                && part
                    .bytes()
                    .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_'))
        })
    {
        return;
    }

    let (index, negative) = match subscript.slice.as_ref() {
        Expr::UnaryOp(ExprUnaryOp {
            op: UnaryOp::USub,
            operand,
            ..
        }) => (operand.as_ref(), true),
        index => (index, false),
    };
    let Some(Number::Int(index)) = index.as_number_literal_expr().map(|literal| &literal.value)
    else {
        return;
    };
    let attribute = match (index.as_u8(), negative) {
        (Some(0), _) | (Some(2), true) => "stem",
        (Some(1), _) => "suffix",
        _ => return,
    };

    let Ok((import_edit, binding)) = checker.importer().get_or_import_symbol(
        &ImportRequest::import("pathlib", "Path"),
        call.start(),
        checker.semantic(),
    ) else {
        return;
    };
    let locator = checker.locator();
    let filename = locator.slice(filename.range());
    let replacement = pad(format!("{binding}({filename}).{attribute}"), range, locator);
    diagnostic.help(format!("Use `Path.{attribute}`"));
    diagnostic.set_fix(Fix::safe_edits(
        Edit::range_replacement(replacement, range),
        [import_edit],
    ));
}
