use anyhow::{Result, anyhow, bail};
use libcst_native::{Arg, Expression};

use ruff_macros::{ViolationMetadata, derive_message_formats};
use ruff_python_ast::str::{leading_quote, trailing_quote};
use ruff_python_ast::{self as ast, Expr};
use ruff_python_codegen::Stylist;
use ruff_python_literal::format::{FieldName, FieldType, FormatPart, FormatString};
use ruff_text_size::Ranged;

use crate::Locator;
use crate::checkers::ast::Checker;
use crate::codes::Category;
use crate::cst::matchers::{
    match_attribute, match_call_mut, match_expression, transform_expression_text,
};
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

/// Remove the explicit positional indices from a format string.
///
/// The parts of an implicitly concatenated string are parsed as one format string, since an
/// escaped brace or a field can span parts (e.g., `"{" "0}".format(1)`).
fn remove_specifiers<'a>(
    value: &mut Expression<'a>,
    indices: &[usize],
    arena: &'a typed_arena::Arena<String>,
) -> Result<()> {
    let mut strings = Vec::new();
    match value {
        Expression::SimpleString(expr) => strings.push(&mut expr.value),
        Expression::ConcatenatedString(expr) => {
            collect_strings(&mut expr.left, &mut strings)?;
            collect_strings(&mut expr.right, &mut strings)?;
        }
        _ => bail!("Expected a string literal"),
    }

    // Join the contents of the parts, keeping each part's quotes and where its contents start.
    let mut text = String::new();
    let mut parts = Vec::with_capacity(strings.len());
    for string in &strings {
        let string: &'a str = string;
        let prefix = leading_quote(string).ok_or_else(|| anyhow!("Missing leading quote"))?;
        let suffix = trailing_quote(string).ok_or_else(|| anyhow!("Missing trailing quote"))?;
        parts.push((text.len(), prefix, suffix, prefix.contains(['r', 'R'])));
        text.push_str(&string[prefix.len()..string.len() - suffix.len()]);
    }

    // Only `\N{...}` escapes are parsed differently in raw strings.
    let is_raw = parts.iter().all(|(.., is_raw)| *is_raw);
    if parts.iter().any(|(.., is_raw)| *is_raw) && !is_raw && text.contains("\\N{") {
        bail!("Mixed raw and non-raw parts with `\\N{{...}}` escapes");
    }

    // Find the byte range of each positional index.
    let mut found = Vec::new();
    let mut removals = Vec::new();
    for (part, range) in FormatString::parse_with_ranges(&text, is_raw)? {
        let FormatPart::Field { field_name, .. } = part else {
            continue;
        };
        if let FieldType::Index(index) = FieldName::parse(&field_name)?.field_type {
            found.push(index);
            // The field name starts right after the opening brace.
            let start = range.start + 1;
            let digits = field_name.bytes().take_while(u8::is_ascii_digit).count();
            removals.push(start..start + digits);
        }
    }

    // The source can differ from the string's value, e.g., with an escape like `\x7b`.
    if found != indices {
        bail!("Format string source does not match its value");
    }

    for (idx, string) in strings.into_iter().enumerate() {
        let (start, prefix, suffix, _) = parts[idx];
        let end = parts.get(idx + 1).map_or(text.len(), |(start, ..)| *start);

        let mut contents = String::new();
        let mut cursor = start;
        let mut changed = false;
        for removal in &removals {
            let (from, to) = (removal.start.max(start), removal.end.min(end));
            if from < to {
                contents.push_str(&text[cursor..from]);
                cursor = to;
                changed = true;
            }
        }
        if changed {
            contents.push_str(&text[cursor..end]);
            *string = arena.alloc(format!("{prefix}{contents}{suffix}"));
        }
    }

    Ok(())
}

/// Collect the parts of a string, in source order.
fn collect_strings<'a, 'b>(
    string: &'b mut libcst_native::String<'a>,
    strings: &mut Vec<&'b mut &'a str>,
) -> Result<()> {
    match string {
        libcst_native::String::Simple(string) => strings.push(&mut string.value),
        libcst_native::String::Concatenated(string) => {
            collect_strings(&mut string.left, strings)?;
            collect_strings(&mut string.right, strings)?;
        }
        libcst_native::String::Formatted(_) | libcst_native::String::Templated(_) => {
            bail!("Unexpected f-string or t-string");
        }
    }
    Ok(())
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
    indices: &[usize],
    locator: &Locator,
    stylist: &Stylist,
) -> Result<String> {
    let source_code = locator.slice(call);

    let output = transform_expression_text(source_code, |source_code| {
        let mut expression = match_expression(&source_code)?;

        // Fix the call arguments.
        let call = match_call_mut(&mut expression)?;
        if let Arguments::Reorder(order) = arguments {
            call.args = generate_arguments(&call.args, order)?;
        }

        // Fix the string itself.
        let item = match_attribute(&mut call.func)?;
        let arena = typed_arena::Arena::new();
        remove_specifiers(&mut item.value, indices, &arena)?;

        Ok(expression.codegen_stylist(stylist))
    })?;

    // Ex) `'{' '0}'.format(1)`
    if output == source_code {
        return Err(anyhow!("Unable to identify format literals"));
    }

    Ok(output)
}
