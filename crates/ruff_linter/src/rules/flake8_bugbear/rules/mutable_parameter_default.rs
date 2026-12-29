use std::fmt::Write;

use ruff_macros::{ViolationMetadata, derive_message_formats};
use ruff_python_ast::helpers::{any_over_expr, is_docstring_stmt};
use ruff_python_ast::name::QualifiedName;
use ruff_python_ast::token::parenthesized_range;
use ruff_python_ast::{self as ast, Expr, Parameter};
use ruff_python_semantic::SemanticModel;
use ruff_python_semantic::analyze::function_type::is_stub;
use ruff_python_semantic::analyze::typing::{is_immutable_annotation, is_mutable_expr};
use ruff_python_trivia::{indentation_at_offset, textwrap};
use ruff_source_file::LineRanges;
use ruff_text_size::{Ranged, TextRange};

use crate::checkers::ast::Checker;
use crate::codes::Category;
use crate::preview::{
    is_b006_check_guaranteed_mutable_expr_enabled,
    is_b006_unsafe_fix_preserve_assignment_expr_enabled,
};
use crate::{Edit, Fix, FixAvailability, Locator, Violation};

/// ## What it does
/// Checks for uses of mutable objects as function parameter defaults.
///
/// ## Why is this bad?
/// Function defaults are evaluated once, when the function is defined.
///
/// The same mutable object is then shared across all calls to the function.
/// If the object is modified, those modifications will persist across calls,
/// which can lead to unexpected behavior.
///
/// Instead, prefer to use immutable data structures, or take `None` as a
/// default, and initialize a new mutable object inside the function body
/// for each call.
///
/// Parameters with immutable type annotations will be ignored by this rule.
/// Types outside of the standard library can be marked as immutable with the
/// [`lint.flake8-bugbear.extend-immutable-calls`] configuration option.
///
/// ## Known problems
/// Mutable parameter defaults can be used intentionally to cache computation
/// results. Replacing the default with `None` or an immutable data structure
/// does not work for such usages. Instead, prefer the `@functools.lru_cache`
/// decorator from the standard library.
///
/// ## Example
/// ```python
/// def add_to_list(item, some_list=[]):
///     some_list.append(item)
///     return some_list
///
///
/// l1 = add_to_list(0)  # [0]
/// l2 = add_to_list(1)  # [0, 1]
/// ```
///
/// Use instead:
/// ```python
/// def add_to_list(item, some_list=None):
///     if some_list is None:
///         some_list = []
///     some_list.append(item)
///     return some_list
///
///
/// l1 = add_to_list(0)  # [0]
/// l2 = add_to_list(1)  # [1]
/// ```
///
/// ## Options
/// - `lint.flake8-bugbear.extend-immutable-calls`
///
/// ## Fix safety
///
/// This fix is marked as unsafe because it replaces the mutable default with `None`
/// and initializes it in the function body, which may not be what the user intended,
/// as described above.
///
/// ## References
/// - [Python documentation: Default Argument Values](https://docs.python.org/3/tutorial/controlflow.html#default-argument-values)
#[derive(ViolationMetadata)]
#[violation_metadata(stable_since = "v0.0.92", category = Category::Suspicious)]
pub(crate) struct MutableParameterDefault;

impl Violation for MutableParameterDefault {
    const FIX_AVAILABILITY: FixAvailability = FixAvailability::Sometimes;

    #[derive_message_formats]
    fn message(&self) -> String {
        "Do not use mutable data structures for parameter defaults".to_string()
    }

    fn fix_title(&self) -> Option<String> {
        Some("Replace with `None`; initialize within function".to_string())
    }
}

/// B006
pub(crate) fn mutable_parameter_default(checker: &Checker, function_def: &ast::StmtFunctionDef) {
    // Skip stub files
    if checker.source_type.is_stub() {
        return;
    }

    for parameter in function_def.parameters.iter() {
        let Some(default) = parameter.default() else {
            continue;
        };

        let extend_immutable_calls: Vec<QualifiedName> = checker
            .settings()
            .flake8_bugbear
            .extend_immutable_calls
            .iter()
            .map(|target| QualifiedName::from_dotted_name(target))
            .collect();
        let is_mut_expr = if is_b006_check_guaranteed_mutable_expr_enabled(checker.settings()) {
            is_guaranteed_mutable_expr(default, checker.semantic())
        } else {
            is_mutable_expr(default, checker.semantic())
        };
        if is_mut_expr
            && !parameter.annotation().is_some_and(|expr| {
                is_immutable_annotation(expr, checker.semantic(), extend_immutable_calls.as_slice())
            })
        {
            let mut diagnostic =
                checker.report_diagnostic(MutableParameterDefault, default.range());

            // If the function body is on the same line as the function def, do not fix
            if let Some(fix) = move_initialization(function_def, parameter, default, checker) {
                diagnostic.set_fix(fix);
            }
        }
    }
}

/// Returns `true` if the expression is guaranteed to create a mutable object.
fn is_guaranteed_mutable_expr(expr: &Expr, semantic: &SemanticModel) -> bool {
    match expr {
        Expr::Generator(_) => true,
        Expr::Tuple(ast::ExprTuple { elts, .. }) => {
            elts.iter().any(|e| is_guaranteed_mutable_expr(e, semantic))
        }
        Expr::Named(ast::ExprNamed { value, .. }) => is_guaranteed_mutable_expr(value, semantic),
        _ => is_mutable_expr(expr, semantic),
    }
}

/// Generate a [`Fix`] to move a mutable argument default initialization
/// into the function body.
fn move_initialization(
    function_def: &ast::StmtFunctionDef,
    parameter: &Parameter,
    default: &Expr,
    checker: &Checker,
) -> Option<Fix> {
    let indexer = checker.indexer();
    let locator = checker.locator();
    let stylist = checker.stylist();

    let mut body = function_def.body.iter().peekable();

    // Avoid attempting to fix single-line functions.
    let statement = body.peek()?;
    if indexer.preceded_by_multi_statement_line(statement, locator.contents()) {
        return None;
    }

    let parenthesized = parenthesized_range(default.into(), parameter.into(), checker.tokens());
    let range = parenthesized.unwrap_or(default.range());
    // Set the default argument value to `None`.
    let default_edit = Edit::range_replacement("None".to_string(), range);

    // If the function is a stub, this is the only necessary edit.
    if is_stub(function_def, checker.semantic()) {
        return Some(Fix::unsafe_edit(default_edit));
    }

    // Determine the indentation depth of the function body.
    let indentation = indentation_at_offset(statement.start(), locator.contents())?;
    let line_ending = stylist.line_ending().as_str();

    // Add an `if`, to set the argument to its original value if still `None`.
    let mut content = String::new();
    let _ = write!(&mut content, "if {} is None:", parameter.name());
    content.push_str(line_ending);
    content.push_str(stylist.indentation());
    let _ = write!(&mut content, "{} = ", parameter.name());

    let mut content = if is_b006_unsafe_fix_preserve_assignment_expr_enabled(checker.settings()) {
        let default_source = locator.slice(range);
        let needs_parentheses = parenthesized.is_none()
            && matches!(
                default,
                Expr::Call(call)
                    if locator
                        .contains_line_break(TextRange::new(call.start(), call.arguments.start()))
            );
        let preserve_multiline_string = contains_multiline_string(default, locator);

        if preserve_multiline_string {
            // Preserve the indentation within multiline string literals to avoid changing their
            // values.
            content = textwrap::indent(&content, indentation).into_owned();
        }

        if needs_parentheses {
            content.push('(');
            content.push_str(default_source);
            content.push(')');
        } else {
            content.push_str(default_source);
        }
        content.push_str(line_ending);

        if preserve_multiline_string {
            content
        } else {
            textwrap::indent(&content, indentation).into_owned()
        }
    } else {
        content.push_str(&checker.generator().expr(default));
        content.push_str(line_ending);
        textwrap::indent(&content, indentation).into_owned()
    };

    // Find the position to insert the initialization after docstring and imports
    let mut pos = locator.line_start(statement.start());
    while let Some(statement) = body.next() {
        // If the statement is a docstring or an import, insert _after_ it.
        if is_docstring_stmt(statement)
            || statement.is_import_stmt()
            || statement.is_import_from_stmt()
        {
            if let Some(next) = body.peek() {
                // If there's a second statement, insert _before_ it, but ensure this isn't a
                // multi-statement line.
                if indexer.in_multi_statement_line(statement, locator.contents()) {
                    continue;
                }
                pos = locator.line_start(next.start());
            } else if locator.full_line_end(statement.end()) == locator.text_len() {
                // If the statement is at the end of the file, without a trailing newline, insert
                // _after_ it with an extra newline.
                content = format!("{line_ending}{content}");
                pos = locator.full_line_end(statement.end());
                break;
            } else {
                // If this is the only statement, insert _after_ it.
                pos = locator.full_line_end(statement.end());
                break;
            }
        } else {
            break;
        }
    }

    let initialization_edit = Edit::insertion(content, pos);
    Some(Fix::unsafe_edits(default_edit, [initialization_edit]))
}

/// Returns `true` if any string literal part in the expression spans multiple lines.
fn contains_multiline_string(expr: &Expr, locator: &Locator) -> bool {
    any_over_expr(expr, |expr| {
        ast::StringLike::try_from(expr).is_ok_and(|string_like| {
            string_like
                .parts()
                .any(|part| locator.contains_line_break(part.range()))
        })
    })
}
