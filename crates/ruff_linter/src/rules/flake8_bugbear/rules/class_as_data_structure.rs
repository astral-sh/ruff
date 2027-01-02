use ruff_macros::{ViolationMetadata, derive_message_formats};
use ruff_python_ast::{self as ast, StmtKind};
use ruff_python_semantic::analyze::visibility::{self, Visibility::Public};
use ruff_text_size::Ranged;

use crate::Violation;
use crate::checkers::ast::Checker;
use crate::codes::Category;
use ruff_python_ast::PythonVersion;

/// ## What it does
/// Checks for classes that only have a public `__init__` method,
/// without base classes and decorators.
///
/// ## Why is this bad?
/// Classes with just an `__init__` are possibly better off
/// being a dataclass or a namedtuple, which have less boilerplate.
///
/// ## Example
/// ```python
/// class Point:
///     def __init__(self, x: float, y: float):
///         self.x = x
///         self.y = y
/// ```
///
/// Use instead:
/// ```python
/// from dataclasses import dataclass
///
///
/// @dataclass
/// class Point:
///     x: float
///     y: float
/// ```
#[derive(ViolationMetadata)]
#[violation_metadata(preview_since = "0.9.0", category = Category::Pedantic)]
pub(crate) struct ClassAsDataStructure;

impl Violation for ClassAsDataStructure {
    #[derive_message_formats]
    fn message(&self) -> String {
        "Class could be dataclass or namedtuple".to_string()
    }
}

/// B903
pub(crate) fn class_as_data_structure(checker: &Checker, class_def: ast::StmtClassDef<'_>) {
    // skip stub files
    if checker.source_type.is_stub() {
        return;
    }

    // allow decorated classes
    if !class_def.decorator_list().is_empty() {
        return;
    }

    // allow classes with base classes
    if class_def.arguments().is_some() {
        return;
    }

    let mut public_methods = 0;
    let mut has_dunder_init = false;

    for stmt in class_def.body() {
        if public_methods > 1 && has_dunder_init {
            // we're good to break here
            break;
        }
        match stmt.classify() {
            StmtKind::FunctionDef(func_def) => {
                if !has_dunder_init
                    && func_def.name() == "__init__"
                    && has_dataclass_parameters(func_def.parameters(), checker.target_version())
                    && (
                        // `__init__` should not have complicated logic in it
                        // only assignments
                        func_def
                            .body()
                            .iter()
                            .all(is_simple_assignment_to_attribute)
                    )
                {
                    has_dunder_init = true;
                }
                if matches!(visibility::method_visibility(func_def), Public) {
                    public_methods += 1;
                }
            }
            // Ignore class variables
            StmtKind::Assign(_) | StmtKind::AnnAssign(_) => {}
            // Ignore expressions (e.g. string literals)
            StmtKind::Expr(_) => {}
            _ => {
                // Bail for anything else - e.g. nested classes
                // or conditional methods.
                return;
            }
        }
    }

    if has_dunder_init && public_methods == 1 {
        checker.report_diagnostic(ClassAsDataStructure, class_def.range());
    }
}

fn has_dataclass_parameters(parameters: ast::Parameters<'_>, target: PythonVersion) -> bool {
    parameters.iter().enumerate().all(|(index, parameter)| {
        // Dataclasses support keyword-only fields starting in Python 3.10.
        if target < PythonVersion::PY310 && parameter.is_keyword_only() {
            return false;
        }
        // Every parameter after self must be an annotated field.
        index == 0 || (!parameter.is_variadic() && parameter.has_annotation())
    })
}

// Checks whether a statement is a, possibly augmented,
// assignment of a name to an attribute.
fn is_simple_assignment_to_attribute(stmt: ast::Stmt<'_>) -> bool {
    match stmt.classify() {
        StmtKind::Assign(stmt_assign) => {
            let targets = stmt_assign.targets();
            let value = stmt_assign.value();

            let Some([target]) = targets.as_array() else {
                return false;
            };
            target.is_attribute_expr() && value.is_name_expr()
        }
        StmtKind::AnnAssign(stmt_ann_assign) => {
            let target = stmt_ann_assign.target();
            let value = stmt_ann_assign.value();

            target.is_attribute_expr() && value.is_some_and(ast::Expr::is_name_expr)
        }
        _ => false,
    }
}
