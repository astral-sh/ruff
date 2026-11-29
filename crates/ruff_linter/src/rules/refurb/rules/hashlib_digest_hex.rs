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

    let Expr::Attribute(ExprAttribute {
        attr: hex_attr,
        value: hex_value,
        ..
    }) = call.func.as_ref()
    else {
        return;
    };

    if hex_attr.as_str() != "hex" {
        return;
    }

    let Expr::Call(ExprCall {
        func: digest_func,
        arguments: digest_arguments,
        ..
    }) = hex_value.as_ref()
    else {
        return;
    };

    let Expr::Attribute(ExprAttribute {
        attr: digest_attr,
        value: digest_value,
        ..
    }) = digest_func.as_ref()
    else {
        return;
    };

    if digest_attr.as_str() != "digest" {
        return;
    }

    let Expr::Call(ExprCall { func, .. }) = digest_value.as_ref() else {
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
        if digest_arguments.is_empty() {
            let applicability = if checker.comment_ranges().intersects(call.range()) {
                Applicability::Unsafe
            } else {
                Applicability::Safe
            };

            let digest_edit = Edit::range_replacement("hexdigest".to_string(), digest_attr.range());
            let hex_value_end = parenthesized_range(
                hex_value.as_ref().into(),
                call.func.as_ref().into(),
                checker.tokens(),
            )
            .map_or(hex_value.end(), TextRange::end);

            let fix = if parenthesized_range(
                call.func.as_ref().into(),
                call.into(),
                checker.tokens(),
            )
            .is_some()
            {
                Fix::applicable_edits(
                    digest_edit,
                    [
                        Edit::range_deletion(TextRange::new(hex_value_end, hex_attr.end())),
                        Edit::range_deletion(call.arguments.range()),
                    ],
                    applicability,
                )
            } else {
                Fix::applicable_edits(
                    digest_edit,
                    [Edit::range_deletion(TextRange::new(
                        hex_value_end,
                        call.arguments.end(),
                    ))],
                    applicability,
                )
            };

            diagnostic.set_fix(fix);
        }
    }
}
