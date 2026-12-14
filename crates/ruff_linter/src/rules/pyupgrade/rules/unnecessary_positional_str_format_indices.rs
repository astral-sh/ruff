use anyhow::{Result, anyhow};
use libcst_native::Arg;

use ruff_macros::{ViolationMetadata, derive_message_formats};
use ruff_python_ast::str::Quote;
use ruff_python_ast::{self as ast, Expr, StringFlags};
use ruff_python_codegen::Stylist;
use ruff_python_parser::unescaped_string_chars;
use ruff_text_size::{Ranged, TextRange, TextSize};

use crate::Locator;
use crate::checkers::ast::Checker;
use crate::codes::Category;
use crate::cst::matchers::{match_call_mut, match_expression, transform_expression_text};
use crate::fix::codemods::CodegenStylist;
use crate::rules::pyflakes::format::FormatSummary;
use crate::{Edit, Fix, FixAvailability, Violation};

/// ## What it does
/// Checks for unnecessary positional indices in format strings.
///
/// ## Why is this bad?
/// In Python 3.1 and later, format strings can use implicit positional
/// references. For example, `"{0}, {1}".format("Hello", "World")` can be
/// rewritten as `"{}, {}".format("Hello", "World")`.
///
/// If the positional indices appear exactly in-order, they can be omitted
/// in favor of automatic indices to improve readability.
///
/// ## Example
/// ```python
/// "{0}, {1}".format("Hello", "World")  # "Hello, World"
/// ```
///
/// Use instead:
/// ```python
/// "{}, {}".format("Hello", "World")  # "Hello, World"
/// ```
///
/// This fix is marked as unsafe because:
/// - Comments attached to arguments are not moved, which can cause comments to mismatch the actual arguments.
/// - If arguments have side effects (e.g., print), reordering may change program behavior.
///
/// ## References
/// - [Python documentation: Format String Syntax](https://docs.python.org/3/library/string.html#format-string-syntax)
/// - [Python documentation: `str.format`](https://docs.python.org/3/library/stdtypes.html#str.format)
#[derive(ViolationMetadata)]
#[violation_metadata(stable_since = "v0.0.218", category = Category::Complexity)]
pub(crate) struct UnnecessaryPositionalStrFormatIndices;

impl Violation for UnnecessaryPositionalStrFormatIndices {
    const FIX_AVAILABILITY: FixAvailability = FixAvailability::Sometimes;

    #[derive_message_formats]
    fn message(&self) -> String {
        "Use implicit references for positional format fields".to_string()
    }

    fn fix_title(&self) -> Option<String> {
        Some("Remove explicit positional indices".to_string())
    }
}

/// UP030
pub(crate) fn unnecessary_positional_str_format_indices(
    checker: &Checker,
    call: &ast::ExprCall,
    summary: &FormatSummary,
) {
    // The format we expect is, e.g.: `"{0} {1}".format(...)`
    if summary.has_nested_parts {
        return;
    }
    if !summary.keywords.is_empty() {
        return;
    }
    if !summary.autos.is_empty() {
        return;
    }
    if summary.indices.is_empty() {
        return;
    }
    if (0..summary.indices.len()).any(|index| !summary.indices.contains(&index)) {
        return;
    }

    // If the positional indices aren't sequential (e.g., `"{1} {0}".format(1, 2)`), then we
    // need to reorder the function arguments; so we need to ensure that the function
    // arguments aren't splatted (e.g., `"{1} {0}".format(*foo)`), that there are a sufficient
    // number of them, etc.
    let arguments = if is_sequential(&summary.indices) {
        Arguments::Preserve
    } else {
        // Ex) `"{1} {0}".format(foo=1, bar=2)`
        if !call.arguments.keywords.is_empty() {
            return;
        }

        // Ex) `"{1} {0}".format(foo)`
        if call.arguments.args.len() < summary.indices.len() {
            return;
        }

        // Ex) `"{1} {0}".format(*foo)`
        if call
            .arguments
            .args
            .iter()
            .take(summary.indices.len())
            .any(Expr::is_starred_expr)
        {
            return;
        }

        Arguments::Reorder(&summary.indices)
    };

    let mut diagnostic =
        checker.report_diagnostic(UnnecessaryPositionalStrFormatIndices, call.range());
    diagnostic.try_set_fix(|| {
        generate_fix(
            call,
            arguments,
            summary.indices.len(),
            checker.locator(),
            checker.stylist(),
        )
    });
}

/// Returns true if the indices are sequential.
fn is_sequential(indices: &[usize]) -> bool {
    indices.iter().enumerate().all(|(idx, value)| idx == *value)
}

#[derive(Copy, Clone)]
enum KeptLiteral {
    NonHazardous,
    EmptySingleQuoted { quote: Quote, end: TextSize },
}

fn push_deletion(deletions: &mut Vec<TextRange>, range: TextRange) {
    if let Some(last) = deletions.last_mut()
        && last.end() == range.start()
    {
        *last = TextRange::new(last.start(), range.end());
    } else {
        deletions.push(range);
    }
}

/// Collect edits that remove explicit positional indices from a format string literal.
fn remove_specifiers(
    string_literal: &ast::ExprStringLiteral,
    expected_fields: usize,
    source: &str,
) -> Result<Vec<Edit>> {
    let parts: Vec<&ast::StringLiteral> = string_literal.value.iter().collect();
    if parts
        .iter()
        .any(|part| part.flags.is_invalid() || part.flags.is_unclosed())
    {
        return Err(anyhow!("Cannot fix invalid or unclosed string literal"));
    }

    let mut deletions: Vec<Vec<TextRange>> = vec![Vec::new(); parts.len()];
    let mut field_count = 0usize;

    let mut chars = parts
        .iter()
        .enumerate()
        .flat_map(|(part_index, part)| {
            unescaped_string_chars(source, part)
                .map(move |item| item.map(|(ch, range)| (part_index, ch, range)))
        })
        .peekable();

    while let Some(item) = chars.next() {
        let (_, ch, _) = item.map_err(|err| anyhow!("Invalid string literal: {err:?}"))?;
        match ch {
            '{' => {
                // Escaped opening brace `{{`.
                if matches!(chars.peek(), Some(Ok((_, '{', _)))) {
                    chars.next();
                    continue;
                }

                // Collect the leading positional index digits of the replacement field.
                let mut has_digits = false;
                while let Some(Ok((part_index, next_ch, range))) = chars.peek() {
                    if !next_ch.is_ascii_digit() {
                        break;
                    }
                    let (part_index, range) = (*part_index, *range);
                    chars.next();
                    has_digits = true;
                    push_deletion(&mut deletions[part_index], range);
                }

                if !has_digits {
                    return Err(anyhow!("Expected positional index in format field"));
                }

                let Some(next_item) = chars.next() else {
                    return Err(anyhow!("Unterminated format field"));
                };
                let (_, next_ch, _) =
                    next_item.map_err(|err| anyhow!("Invalid string literal: {err:?}"))?;
                if !matches!(next_ch, '.' | '[' | '!' | ':' | '}') {
                    return Err(anyhow!("Unexpected character after positional index"));
                }

                // Advance to the closing `}` of this field, skipping nested `{...}` (e.g.,
                // inside subscript keys like `{0[{0}{1}]}`).
                if next_ch != '}' {
                    let mut depth = 1usize;
                    while depth > 0 {
                        let Some(inner) = chars.next() else {
                            return Err(anyhow!("Unterminated format field"));
                        };
                        let (_, inner_ch, _) =
                            inner.map_err(|err| anyhow!("Invalid string literal: {err:?}"))?;
                        match inner_ch {
                            '{' => depth += 1,
                            '}' => depth -= 1,
                            _ => {}
                        }
                    }
                }

                field_count += 1;
            }
            '}' => {
                // Escaped closing brace `}}`.
                if matches!(chars.peek(), Some(Ok((_, '}', _)))) {
                    chars.next();
                } else {
                    return Err(anyhow!("Unmatched closing brace in format string"));
                }
            }
            _ => {}
        }
    }

    if field_count != expected_fields {
        return Err(anyhow!("Format field count mismatch"));
    }

    let mut edits = Vec::new();
    let mut prev_kept: Option<KeptLiteral> = None;

    for (part, part_deletions) in parts.iter().zip(deletions) {
        let content_range = part.content_range();
        let deleted_len: TextSize = part_deletions.iter().copied().map(TextRange::len).sum();

        if part_deletions.is_empty() {
            prev_kept = Some(
                if !part.flags.is_triple_quoted() && content_range.is_empty() {
                    KeptLiteral::EmptySingleQuoted {
                        quote: part.flags.quote_style(),
                        end: part.end(),
                    }
                } else {
                    KeptLiteral::NonHazardous
                },
            );
            continue;
        }

        if deleted_len < content_range.len() || part.flags.is_triple_quoted() {
            edits.extend(part_deletions.into_iter().map(Edit::range_deletion));
            prev_kept = Some(KeptLiteral::NonHazardous);
            continue;
        }

        // All bytes inside this single-quoted literal are being deleted, turning it into `""`
        // (or `''` / `r""` / etc.). If the immediately following character is the same quote,
        // leaving an empty literal here would form a triple-quote opener (`"""` / `'''`).
        let quote = part.flags.quote_style();
        let followed_by_same_quote = source[part.end().to_usize()..].starts_with(quote.as_char());
        if !followed_by_same_quote {
            edits.push(Edit::range_deletion(content_range));
            prev_kept = Some(KeptLiteral::EmptySingleQuoted {
                quote,
                end: part.end(),
            });
        } else if matches!(
            prev_kept,
            Some(KeptLiteral::EmptySingleQuoted {
                quote: prev_quote,
                end: prev_end,
            }) if prev_quote == quote && prev_end == part.start()
        ) {
            edits.push(Edit::range_replacement(" ".to_string(), part.range()));
            prev_kept = Some(KeptLiteral::NonHazardous);
        } else {
            edits.push(Edit::range_deletion(part.range()));
        }
    }

    Ok(edits)
}

/// Return the corrected argument vector.
fn generate_arguments<'a>(arguments: &[Arg<'a>], order: &[usize]) -> Result<Vec<Arg<'a>>> {
    let mut new_arguments: Vec<Arg> = Vec::with_capacity(arguments.len());
    for (idx, given) in order.iter().enumerate() {
        // We need to keep the formatting in the same order but move the values.
        let values = arguments
            .get(*given)
            .ok_or_else(|| anyhow!("Failed to extract argument at: {given}"))?;
        let formatting = arguments
            .get(idx)
            .ok_or_else(|| anyhow!("Failed to extract argument at: {idx}"))?;
        let argument = Arg {
            value: values.value.clone(),
            comma: formatting.comma.clone(),
            equal: None,
            keyword: None,
            star: values.star,
            whitespace_after_star: formatting.whitespace_after_star.clone(),
            whitespace_after_arg: formatting.whitespace_after_arg.clone(),
        };
        new_arguments.push(argument);
    }
    Ok(new_arguments)
}

#[derive(Debug, Copy, Clone)]
enum Arguments<'a> {
    /// Preserve the arguments to the `.format(...)` call.
    Preserve,
    /// Reorder the arguments to the `.format(...)` call, based on the given
    /// indices.
    Reorder(&'a [usize]),
}

/// Returns the edit that reorders the arguments of the `.format(...)` call.
fn reorder_arguments(
    call: &ast::ExprCall,
    order: &[usize],
    locator: &Locator,
    stylist: &Stylist,
) -> Result<Edit> {
    let args_source = format!("_{}", locator.slice(&call.arguments));
    let reordered = transform_expression_text(&args_source, |source_code| {
        let mut expression = match_expression(&source_code)?;
        let call = match_call_mut(&mut expression)?;
        call.args = generate_arguments(&call.args, order)?;
        Ok(expression.codegen_stylist(stylist))
    })?;
    let reordered = reordered
        .strip_prefix('_')
        .ok_or_else(|| anyhow!("Failed to strip placeholder callee"))?;
    Ok(Edit::range_replacement(
        reordered.to_string(),
        call.arguments.range(),
    ))
}

/// Returns the fix for the `.format(...)` call.
fn generate_fix(
    call: &ast::ExprCall,
    arguments: Arguments,
    expected_fields: usize,
    locator: &Locator,
    stylist: &Stylist,
) -> Result<Fix> {
    let Expr::Attribute(ast::ExprAttribute { value, .. }) = call.func.as_ref() else {
        return Err(anyhow!("Expected attribute access on format call"));
    };
    let Expr::StringLiteral(string_literal) = value.as_ref() else {
        return Err(anyhow!("Expected string literal on format call"));
    };

    let mut edits = remove_specifiers(string_literal, expected_fields, locator.contents())?;

    if let Arguments::Reorder(order) = arguments {
        edits.push(reorder_arguments(call, order, locator, stylist)?);
    }

    let mut edits = edits.into_iter();
    let first = edits
        .next()
        .ok_or_else(|| anyhow!("Unable to identify format literals"))?;
    Ok(Fix::unsafe_edits(first, edits))
}
