use anyhow::{Result, anyhow, ensure};
use libcst_native::Arg;

use ruff_macros::{ViolationMetadata, derive_message_formats};
use ruff_python_ast::{self as ast, Expr};
use ruff_python_codegen::Stylist;
use ruff_python_literal::format::{FormatPart, FormatString};
use ruff_python_parser::parse_expression;
use ruff_text_size::{Ranged, TextRange};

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
        generate_call(
            call,
            arguments,
            &summary.indices,
            checker.locator(),
            checker.stylist(),
        )
        .map(|suggestion| Fix::unsafe_edit(Edit::range_replacement(suggestion, call.range())))
    });
}

/// Returns true if the indices are sequential.
fn is_sequential(indices: &[usize]) -> bool {
    indices.iter().enumerate().all(|(idx, value)| idx == *value)
}

/// Remove positional indices without re-serializing the other format text.
fn remove_indices(text: &str, is_raw: bool, indices: &mut Vec<usize>) -> Result<String> {
    let mut output = String::with_capacity(text.len());
    for part in FormatString::iter_parts(text, is_raw) {
        let (part, source) = part?;
        if let FormatPart::Field { field_name, .. } = part {
            let index = field_name.split(['.', '[']).next().unwrap_or_default();
            ensure!(
                index.bytes().all(|byte| byte.is_ascii_digit()),
                "Expected an explicit positional index"
            );
            indices.push(index.parse()?);
            output.push('{');
            output.push_str(&source[1 + index.len()..]);
        } else {
            output.push_str(source);
        }
    }
    Ok(output)
}

/// Rewrite a single Python string token, keeping its prefix, quotes and escapes.
fn rewrite_literal(
    literal: &ast::StringLiteral,
    locator: &Locator,
    indices: &mut Vec<usize>,
) -> Result<String> {
    let range = literal.content_range();
    let source = locator.slice(range);
    // Parse each token independently: a field or an escaped brace pair split across
    // tokens cannot be rewritten by editing the tokens in isolation.
    let rewritten = remove_indices(literal.as_str(), true, indices)?;
    let mut output = String::with_capacity(literal.range().len().to_usize());
    output.push_str(locator.slice(TextRange::new(literal.start(), range.start())));
    if source == literal.as_str() {
        output.push_str(&rewritten);
    } else {
        output.push_str(&remove_indices(
            source,
            literal.flags.prefix().is_raw(),
            &mut Vec::new(),
        )?);
    }
    output.push_str(locator.slice(TextRange::new(range.end(), literal.end())));

    if source != literal.as_str() {
        // Python escapes can themselves produce braces or digits. Only keep the
        // source edit if it makes the intended change to the decoded string.
        let parsed = parse_expression(&output)?;
        ensure!(
            matches!(&*parsed.syntax().body, Expr::StringLiteral(value) if value.value == *rewritten),
            "Could not remove positional indices from the string source"
        );
    }
    Ok(output)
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

/// Returns the corrected function call.
fn generate_call(
    call: &ast::ExprCall,
    arguments: Arguments,
    expected_indices: &[usize],
    locator: &Locator,
    stylist: &Stylist,
) -> Result<String> {
    let Expr::Attribute(attribute) = call.func.as_ref() else {
        return Err(anyhow!("Expected a .format call"));
    };
    let Expr::StringLiteral(string) = attribute.value.as_ref() else {
        return Err(anyhow!("Expected a string literal"));
    };

    let mut indices = Vec::with_capacity(expected_indices.len());
    let mut output = String::with_capacity(call.range().len().to_usize());
    let mut start = call.start();
    for literal in &string.value {
        output.push_str(locator.slice(TextRange::new(start, literal.start())));
        output.push_str(&rewrite_literal(literal, locator, &mut indices)?);
        start = literal.end();
    }
    output.push_str(locator.slice(TextRange::new(start, call.end())));
    ensure!(indices == expected_indices, "Unexpected positional indices");

    if let Arguments::Reorder(order) = arguments {
        transform_expression_text(&output, |source_code| {
            let mut expression = match_expression(&source_code)?;
            let call = match_call_mut(&mut expression)?;
            call.args = generate_arguments(&call.args, order)?;
            Ok(expression.codegen_stylist(stylist))
        })
    } else {
        Ok(output)
    }
}
