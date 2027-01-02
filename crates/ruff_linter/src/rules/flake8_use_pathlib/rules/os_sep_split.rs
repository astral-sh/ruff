use ruff_macros::{ViolationMetadata, derive_message_formats};
use ruff_python_ast::token::parenthesized_range;
use ruff_python_ast::{self as ast, Expr};
use ruff_python_semantic::Modules;
use ruff_text_size::Ranged;

use crate::checkers::ast::Checker;
use crate::codes::Category;
use crate::fix::edits::pad;
use crate::importer::ImportRequest;
use crate::{Edit, Fix, FixAvailability, Violation};

/// ## What it does
/// Checks for uses of `.split(os.sep)`
///
/// ## Why is this bad?
/// The `pathlib` module in the standard library should be used for path
/// manipulation. It provides a high-level API with the functionality
/// needed for common operations on `Path` objects.
///
/// ## Example
/// If not all parts of the path are needed, then the `name` and `parent`
/// attributes of the `Path` object should be used. Otherwise, the `parts`
/// attribute can be used as shown in the last example.
/// ```python
/// import os
///
/// "path/to/file_name.txt".split(os.sep)[-1]
///
/// "path/to/file_name.txt".split(os.sep)[-2]
///
/// # Iterating over the path parts
/// if any(part in blocklist for part in "my/file/path".split(os.sep)):
///     ...
/// ```
///
/// Use instead:
/// ```python
/// from pathlib import Path
///
/// Path("path/to/file_name.txt").name
///
/// Path("path/to/file_name.txt").parent.name
///
/// # Iterating over the path parts
/// if any(part in blocklist for part in Path("my/file/path").parts):
///     ...
/// ```
///
/// ## Fix safety
/// The `Path.name` suggestion requires manual review. With a trailing `os.sep`,
/// splitting returns an empty last component, but `Path.name` may return a non-empty name.
///
/// ## Known issues
/// While using `pathlib` can improve the readability and type safety of your code,
/// it can be less performant than working directly with strings,
/// especially on older versions of Python.
///
/// ## References
/// - [PEP 428 – The pathlib module – object-oriented filesystem paths](https://peps.python.org/pep-0428/)
/// - [Why you should be using pathlib](https://treyhunner.com/2018/12/why-you-should-be-using-pathlib/)
/// - [No really, pathlib is great](https://treyhunner.com/2019/01/no-really-pathlib-is-great/)
#[derive(ViolationMetadata)]
#[violation_metadata(stable_since = "v0.0.281", category = Category::Pedantic)]
pub(crate) struct OsSepSplit {
    use_path_name: bool,
}

impl Violation for OsSepSplit {
    const FIX_AVAILABILITY: FixAvailability = FixAvailability::Sometimes;

    #[derive_message_formats]
    fn message(&self) -> String {
        if self.use_path_name {
            "Replace `.split(os.sep)[-1]` with `Path.name`".to_string()
        } else {
            "Replace `.split(os.sep)` with `Path.parts`".to_string()
        }
    }

    fn fix_title(&self) -> Option<String> {
        self.use_path_name
            .then(|| "Replace with `Path(...).name`".to_string())
    }
}

/// PTH206
pub(crate) fn os_sep_split(checker: &Checker, call: &ast::ExprCall) {
    let semantic = checker.semantic();
    if !semantic.seen_module(Modules::OS) {
        return;
    }

    let Expr::Attribute(attribute) = call.func.as_ref() else {
        return;
    };

    if attribute.attr.as_str() != "split" {
        return;
    }

    // Match `.split(os.sep)` or `.split(sep=os.sep)`, but avoid cases in which a `maxsplit` is
    // specified.
    if call.arguments.len() != 1 {
        return;
    }

    let Some(sep) = call.arguments.find_argument_value("sep", 0) else {
        return;
    };

    if !semantic.matches_qualified_name(sep, &["os", "sep"]) {
        return;
    }

    let last_component = semantic.current_expression_parent().and_then(|expr| {
        // Parsed string annotation ranges may not align with their tokens.
        if semantic.in_string_type_definition() {
            return None;
        }

        let subscript = expr.as_subscript_expr()?;
        let unary = subscript.slice.as_unary_op_expr()?;
        let literal = unary.operand.as_number_literal_expr()?;
        (subscript.ctx.is_load()
            && unary.op == ast::UnaryOp::USub
            && matches!(literal.value, ast::Number::Int(ast::Int::ONE)))
        .then_some(subscript)
    });

    let mut diagnostic = checker.report_diagnostic(
        OsSepSplit {
            use_path_name: last_component.is_some(),
        },
        attribute.attr.range(),
    );

    let Some(subscript) = last_component else {
        return;
    };
    let range = subscript.range();
    if checker.comment_ranges().intersects(range) {
        return;
    }

    diagnostic.try_set_fix(|| {
        let (import_edit, binding) = checker.importer().get_or_import_symbol(
            &ImportRequest::import("pathlib", "Path"),
            range.start(),
            semantic,
        )?;

        let receiver = attribute.value.as_ref();
        let receiver_range =
            parenthesized_range(receiver.into(), attribute.into(), checker.tokens())
                .unwrap_or(receiver.range());
        let locator = checker.locator();
        let receiver = locator.slice(receiver_range);
        let replacement = pad(format!("{binding}({receiver}).name"), range, locator);

        Ok(Fix::display_only_edits(
            Edit::range_replacement(replacement, range),
            [import_edit],
        ))
    });
}
