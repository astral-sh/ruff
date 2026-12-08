use ruff_diagnostics::Applicability;
use ruff_macros::{ViolationMetadata, derive_message_formats};
use ruff_python_ast::token::parenthesized_range;
use ruff_python_ast::{Expr, ExprAttribute, ExprCall};
use ruff_python_semantic::Modules;
use ruff_text_size::{Ranged, TextRange};

use crate::checkers::ast::Checker;
use crate::codes::Category;
use crate::{Edit, Fix, FixAvailability, Violation};

/// ## What it does
/// Checks for the use of `.digest().hex()` on a hashlib hash, like `sha512`.
///
/// ## Why is this bad?
/// When generating a hex digest from a hash, it's preferable to use the
/// `.hexdigest()` method, rather than calling `.digest()` and then `.hex()`,
/// as the former is more concise and readable.
///
/// ## Example
/// ```python
/// from hashlib import sha512
///
/// hashed = sha512(b"some data").digest().hex()
/// ```
///
/// Use instead:
/// ```python
/// from hashlib import sha512
///
/// hashed = sha512(b"some data").hexdigest()
/// ```
///
/// ## Fix safety
/// This rule's fix is marked as safe, unless the expression contains comments.
///
/// ## References
/// - [Python documentation: `hashlib`](https://docs.python.org/3/library/hashlib.html)
#[derive(ViolationMetadata)]
#[violation_metadata(stable_since = "0.5.0", category = Category::Complexity)]
pub(crate) struct HashlibDigestHex;

impl Violation for HashlibDigestHex {
    const FIX_AVAILABILITY: FixAvailability = FixAvailability::Sometimes;

    #[derive_message_formats]
    fn message(&self) -> String {
        "Use of hashlib's `.digest().hex()`".to_string()
    }

    fn fix_title(&self) -> Option<String> {
        Some("Replace with `.hexdigest()`".to_string())
    }
}

/// FURB181
pub(crate) fn hashlib_digest_hex(checker: &Checker, call: &ExprCall) {
    if !checker.semantic().seen_module(Modules::HASHLIB) {
        return;
    }

    if !call.arguments.is_empty() {
        return;
    }

    let Expr::Attribute(ExprAttribute { attr, value, .. }) = call.func.as_ref() else {
        return;
    };

    if attr.as_str() != "hex" {
        return;
    }

    let Expr::Call(ExprCall {
        func, arguments, ..
    }) = value.as_ref()
    else {
        return;
    };

    let Expr::Attribute(ExprAttribute {
        attr: digest_attr,
        value,
        ..
    }) = func.as_ref()
    else {
        return;
    };

    if digest_attr.as_str() != "digest" {
        return;
    }

    let Expr::Call(ExprCall { func, .. }) = value.as_ref() else {
        return;
    };

    if checker
        .semantic()
        .resolve_qualified_name(func)
        .is_some_and(|qualified_name| {
            matches!(
                qualified_name.segments(),
                [
                    "hashlib",
                    "md5"
                        | "sha1"
                        | "sha224"
                        | "sha256"
                        | "sha384"
                        | "sha512"
                        | "blake2b"
                        | "blake2s"
                        | "sha3_224"
                        | "sha3_256"
                        | "sha3_384"
                        | "sha3_512"
                        | "shake_128"
                        | "shake_256"
                ]
            )
        })
    {
        let mut diagnostic = checker.report_diagnostic(HashlibDigestHex, call.range());
        if arguments.is_empty() {
            // Rename `digest` to `hexdigest`, then delete `.hex` and the `()` of its call
            // separately, leaving any parentheses around the `.digest()` call or the `.hex`
            // attribute in place.
            let Expr::Attribute(hex_attr) = call.func.as_ref() else {
                return;
            };
            let digest_call_end = parenthesized_range(
                hex_attr.value.as_ref().into(),
                hex_attr.into(),
                checker.tokens(),
            )
            .unwrap_or(hex_attr.value.range())
            .end();
            let hex_range = TextRange::new(digest_call_end, hex_attr.end());
            let arguments_range = call.arguments.range();

            let applicability = if checker.comment_ranges().intersects(hex_range)
                || checker.comment_ranges().intersects(arguments_range)
            {
                Applicability::Unsafe
            } else {
                Applicability::Safe
            };

            let deletions = if hex_range.end() == arguments_range.start() {
                vec![Edit::range_deletion(hex_range.cover(arguments_range))]
            } else {
                vec![
                    Edit::range_deletion(hex_range),
                    Edit::range_deletion(arguments_range),
                ]
            };

            diagnostic.set_fix(Fix::applicable_edits(
                Edit::range_replacement("hexdigest".to_string(), digest_attr.range()),
                deletions,
                applicability,
            ));
        }
    }
}
