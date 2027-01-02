use ast::FStringFlags;
use itertools::Itertools;

use ruff_macros::{ViolationMetadata, derive_message_formats};
use ruff_python_ast::{
    self as ast, Arguments, Expr, StringFlags,
    str::{Quote, TripleQuotes},
    str_prefix::StringLiteralPrefix,
};
use ruff_text_size::{Ranged, TextRange};

use crate::checkers::ast::Checker;
use crate::codes::Category;
use crate::fix::edits::pad;
use crate::fix::snippet::SourceCodeSnippet;
use crate::{AlwaysFixableViolation, Edit, Fix};

use crate::rules::flynt::helpers;

/// ## What it does
/// Checks for `str.join` calls that can be replaced with f-strings.
///
/// ## Why is this bad?
/// f-strings are more readable and generally preferred over `str.join` calls.
///
/// ## Example
/// ```python
/// " ".join((foo, bar))
/// ```
///
/// Use instead:
/// ```python
/// f"{foo} {bar}"
/// ```
///
/// ## Fix safety
/// The fix is always marked unsafe because the evaluation of the f-string
/// expressions will default to calling the `__format__` method of each
/// object, whereas `str.join` expects each object to be an instance of
/// `str` and uses the corresponding string. Therefore it is possible for
/// the values of the resulting strings to differ, or for one expression
/// to raise an exception while the other does not.
///
/// ## References
/// - [Python documentation: f-strings](https://docs.python.org/3/reference/lexical_analysis.html#f-strings)
#[derive(ViolationMetadata)]
#[violation_metadata(stable_since = "v0.0.266", category = Category::Complexity)]
pub(crate) struct UnnecessaryStrJoin {
    expression: SourceCodeSnippet,
}

impl AlwaysFixableViolation for UnnecessaryStrJoin {
    #[derive_message_formats]
    fn message(&self) -> String {
        let UnnecessaryStrJoin { expression } = self;
        if let Some(expression) = expression.full_display() {
            format!("Consider `{expression}` instead of string join")
        } else {
            "Consider f-string instead of string join".to_string()
        }
    }

    fn fix_title(&self) -> String {
        let UnnecessaryStrJoin { expression } = self;
        if let Some(expression) = expression.full_display() {
            format!("Replace with `{expression}`")
        } else {
            "Replace with f-string".to_string()
        }
    }
}

fn is_static_length(elts: &[Expr]) -> bool {
    elts.iter().all(|e| !e.is_starred_expr())
}

fn has_odd_trailing_backslashes(s: &str) -> bool {
    s.bytes().rev().take_while(|&b| b == b'\\').count() % 2 == 1
}

/// Returns `true` if `content` can be emitted verbatim inside a raw string literal with `flags`
/// without introducing a syntax error or changing the evaluated string value.
fn is_valid_raw_string_content(content: &str, flags: ast::StringLiteralFlags) -> bool {
    debug_assert!(flags.prefix().is_raw());

    if has_odd_trailing_backslashes(content) {
        return false;
    }

    let quote_char = flags.quote_style().as_char();
    if flags.is_triple_quoted() {
        // In a triple-quoted raw string:
        // - Any unescaped occurrence of `quote_str` (preceded by an even number of backslashes)
        //   closes the literal prematurely.
        // - An occurrence of `quote_str` preceded by an odd number of backslashes escapes the
        //   first quote, leaving two unescaped quotes (safe unless followed by another quote,
        //   which is itself caught as an unescaped `quote_str` at the next byte).
        // - Trailing quote characters (`"` or `""`) immediately before the closing `"""` merge
        //   with the closing delimiter (`r"""a""""` is a syntax error).
        if content.ends_with(quote_char) {
            return false;
        }
        let quote_str = flags.quote_str();
        for (idx, _) in content.match_indices(quote_str) {
            if !has_odd_trailing_backslashes(&content[..idx]) {
                return false;
            }
        }
        true
    } else {
        // In a single-quoted raw string:
        // - An unescaped `quote_char` closes the literal prematurely.
        // - A `quote_char` preceded by an odd number of backslashes is valid Python syntax
        //   (`r"\""`), which includes the backslash in the string value; both `\` and `"` came
        //   from `content`, so `r"\""` evaluates to `\"` — identical to `content`!
        for (idx, _) in content.match_indices(quote_char) {
            if !has_odd_trailing_backslashes(&content[..idx]) {
                return false;
            }
        }
        true
    }
}

/// Build an f-string consisting of `joinees` joined by `joiner` with `flags`.
fn build_fstring(joiner: &str, joinees: &[Expr], flags: FStringFlags) -> Option<Expr> {
    // If all elements are string constants, join them into a single string.
    if joinees.iter().all(Expr::is_string_literal_expr) {
        let mut flags: Option<ast::StringLiteralFlags> = None;
        let content = joinees
            .iter()
            .filter_map(|expr| {
                if let Expr::StringLiteral(ast::ExprStringLiteral { value, .. }) = expr {
                    if flags.is_none() {
                        // Take the flags from the first Expr
                        flags = Some(value.first_literal_flags());
                    }
                    Some(value.to_str())
                } else {
                    None
                }
            })
            .join(joiner);

        let mut flags = flags?;

        if flags.prefix().is_raw() {
            // Raw string literals cannot contain null bytes, and literal carriage returns are
            // normalized to line feeds by the Python parser. Fall back to a non-raw string so
            // `CodeGenerator` escapes them instead.
            if content.contains(['\r', '\0']) {
                flags = flags
                    .with_prefix(StringLiteralPrefix::Empty)
                    .with_triple_quotes(TripleQuotes::No);
            } else {
                let needs_multiline_triple_quotes = content.contains('\n');
                if needs_multiline_triple_quotes {
                    flags = flags.with_triple_quotes(TripleQuotes::Yes);
                }

                // A raw string cannot contain an unescaped closing delimiter, and any backslash
                // immediately preceding the delimiter (or at the end of the content, producing
                // an odd run of trailing backslashes) escapes the quote character instead of
                // closing the literal. Try the opposite quote style first; otherwise bail when
                // forced into multiline triple quotes, or fall back to an escaped non-raw string.
                if !is_valid_raw_string_content(&content, flags) {
                    let opposite = flags.with_quote_style(flags.quote_style().opposite());
                    if is_valid_raw_string_content(&content, opposite) {
                        flags = opposite;
                    } else if needs_multiline_triple_quotes {
                        return None;
                    } else {
                        flags = flags
                            .with_prefix(StringLiteralPrefix::Empty)
                            .with_triple_quotes(TripleQuotes::No);
                    }
                }
            }
        }

        let node = ast::StringLiteral {
            value: content.into_boxed_str(),
            flags,
            range: TextRange::default(),
            node_index: ruff_python_ast::AtomicNodeIndex::NONE,
        };
        return Some(node.into());
    }

    let mut f_string_elements = Vec::with_capacity(joinees.len() * 2);
    let mut has_single_quote = joiner.contains('\'');
    let mut has_double_quote = joiner.contains('"');
    let mut first = true;

    for expr in joinees {
        if expr.is_f_string_expr() {
            // Oops, already an f-string. We don't know how to handle those
            // gracefully right now.
            return None;
        }
        if !std::mem::take(&mut first) {
            f_string_elements.push(helpers::to_interpolated_string_literal_element(joiner));
        }
        let element = helpers::to_interpolated_string_element(expr)?;
        if let ast::InterpolatedStringElement::Literal(ast::InterpolatedStringLiteralElement {
            value,
            ..
        }) = &element
        {
            has_single_quote |= value.contains('\'');
            has_double_quote |= value.contains('"');
        }
        f_string_elements.push(element);
    }

    let quote = flags.quote_style();
    let adjusted_quote = match quote {
        Quote::Single if has_single_quote && !has_double_quote => quote.opposite(),
        Quote::Double if has_double_quote && !has_single_quote => quote.opposite(),
        _ if has_double_quote && has_single_quote => return None,
        _ => quote,
    };

    let node = ast::FString {
        elements: f_string_elements.into(),
        range: TextRange::default(),
        node_index: ruff_python_ast::AtomicNodeIndex::NONE,
        flags: flags.with_quote_style(adjusted_quote),
    };
    Some(node.into())
}

/// FLY002
pub(crate) fn unnecessary_str_join(checker: &Checker, expr: &Expr, joiner: &str) {
    let Expr::Call(ast::ExprCall {
        arguments: Arguments { args, keywords, .. },
        ..
    }) = expr
    else {
        return;
    };

    // If there are kwargs or more than one argument, this is some non-standard
    // string join call.
    if !keywords.is_empty() {
        return;
    }
    let [arg] = &**args else {
        return;
    };

    // Get the elements to join; skip (e.g.) generators, sets, etc.
    let joinees = match &arg {
        Expr::List(ast::ExprList { elts, .. }) if is_static_length(elts) => elts,
        Expr::Tuple(ast::ExprTuple { elts, .. }) if is_static_length(elts) => elts,
        _ => return,
    };

    // Try to build the fstring (internally checks whether e.g. the elements are
    // convertible to f-string elements).
    let Some(new_expr) = build_fstring(joiner, joinees, checker.default_fstring_flags()) else {
        return;
    };

    let contents = checker.generator().expr(&new_expr);

    let mut diagnostic = checker.report_diagnostic(
        UnnecessaryStrJoin {
            expression: SourceCodeSnippet::new(contents.clone()),
        },
        expr.range(),
    );
    diagnostic.set_fix(Fix::unsafe_edit(Edit::range_replacement(
        pad(contents, expr.range(), checker.locator()),
        expr.range(),
    )));
}
