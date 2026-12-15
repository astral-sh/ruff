use ruff_macros::{ViolationMetadata, derive_message_formats};
use ruff_python_ast as ast;
use ruff_python_ast::token::TokenKind;
use ruff_python_ast::token::parenthesized_range;
use ruff_text_size::{Ranged, TextRange, TextSize};

use crate::checkers::ast::Checker;
use crate::codes::Category;
use crate::rules::flake8_comprehensions::fixes::{pad_end, pad_start};
use crate::{AlwaysFixableViolation, Edit, Fix};

use crate::rules::flake8_comprehensions::helpers;

/// ## What it does
/// Checks for unnecessary list comprehensions.
///
/// ## Why is this bad?
/// Passing a list comprehension to `set()` builds a temporary list and then
/// iterates over it to build the set. A set comprehension builds
/// the set directly, avoiding the extra allocation and iteration.
///
/// ## Example
/// ```python
/// set([f(x) for x in foo])
/// ```
///
/// Use instead:
/// ```python
/// {f(x) for x in foo}
/// ```
///
/// ## Fix safety
/// This rule's fix is marked as unsafe, as it may occasionally drop comments
/// when rewriting the call. In most cases, though, comments will be preserved.
#[derive(ViolationMetadata)]
#[violation_metadata(stable_since = "v0.0.58", category = Category::Performance)]
pub(crate) struct UnnecessaryListComprehensionSet;

impl AlwaysFixableViolation for UnnecessaryListComprehensionSet {
    #[derive_message_formats]
    fn message(&self) -> String {
        "Unnecessary list comprehension (rewrite as a set comprehension)".to_string()
    }

    fn fix_title(&self) -> String {
        "Rewrite as a set comprehension".to_string()
    }
}

/// C403 (`set([...])`)
pub(crate) fn unnecessary_list_comprehension_set(checker: &Checker, call: &ast::ExprCall) {
    let Some(argument) = helpers::exactly_one_argument_with_matching_function(
        "set",
        &call.func,
        &call.arguments.args,
        &call.arguments.keywords,
    ) else {
        return;
    };
    if !checker.semantic().has_builtin_binding("set") {
        return;
    }
    if !argument.is_list_comp_expr() {
        return;
    }
    let mut diagnostic = checker.report_diagnostic(UnnecessaryListComprehensionSet, call.range());
    let one = TextSize::from(1);

    // Replace `set(` with `{`.
    let call_start = Edit::replacement(
        pad_start("{", call.range(), checker.locator(), checker.semantic()),
        call.start(),
        call.arguments.start() + one,
    );

    // Replace `)` with `}`.
    // Place `}` at argument's end or at trailing comma if present
    let after_arg_tokens = checker
        .tokens()
        .in_range(TextRange::new(argument.end(), call.end()));
    let right_brace_loc = after_arg_tokens
        .iter()
        .find(|token| token.kind() == TokenKind::Comma)
        .map_or(call.arguments.end() - one, |comma| comma.end() - one);

    let call_end = Edit::replacement(
        pad_end("}", call.range(), checker.locator(), checker.semantic()),
        right_brace_loc,
        call.end(),
    );

    // If the list comprehension is parenthesized, remove the parentheses in addition to
    // removing the brackets.
    let replacement_range =
        parenthesized_range(argument.into(), (&call.arguments).into(), checker.tokens())
            .unwrap_or_else(|| argument.range());

    let span = argument.range().add_start(one).sub_end(one);
    let replacement =
        Edit::range_replacement(checker.source()[span].to_string(), replacement_range);
    let fix = Fix::unsafe_edits(call_start, [call_end, replacement]);
    diagnostic.set_fix(fix);
}
