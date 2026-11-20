use ruff_diagnostics::Applicability;
use ruff_macros::{ViolationMetadata, derive_message_formats};
use ruff_python_ast::visitor::{Visitor, walk_expr, walk_stmt};
use ruff_python_ast::{self as ast, Expr, ExprCall, ExprKind, Stmt, StmtKind};
use ruff_python_semantic::{Scope, ScopeKind, SemanticModel};
use ruff_text_size::{Ranged, TextSize};

use crate::checkers::ast::Checker;
use crate::codes::Category;
use crate::{Edit, Fix, FixAvailability, Violation};

/// ## What it does
/// Checks for `super` calls that pass redundant arguments.
///
/// ## Why is this bad?
/// In Python 3, `super` can be invoked without any arguments when: (1) the
/// first argument is `__class__`, and (2) the second argument is equivalent to
/// the first parameter of the enclosing method.
///
/// When possible, omit the arguments to `super` to make the code more concise
/// and maintainable.
///
/// ## Example
/// ```python
/// class A:
///     def foo(self):
///         pass
///
///
/// class B(A):
///     def bar(self):
///         super(B, self).foo()
/// ```
///
/// Use instead:
/// ```python
/// class A:
///     def foo(self):
///         pass
///
///
/// class B(A):
///     def bar(self):
///         super().foo()
/// ```
///
/// ## Fix safety
///
/// This rule's fix is marked as unsafe because removing the arguments from a call
/// may delete comments that are attached to the arguments.
///
/// ## References
/// - [Python documentation: `super`](https://docs.python.org/3/library/functions.html#super)
/// - [super/MRO, Python's most misunderstood feature.](https://www.youtube.com/watch?v=X1PQ7zzltz4)
#[derive(ViolationMetadata)]
#[violation_metadata(stable_since = "v0.0.155", category = Category::Complexity)]
pub(crate) struct RedundantSuperArguments;

impl Violation for RedundantSuperArguments {
    const FIX_AVAILABILITY: FixAvailability = FixAvailability::Sometimes;

    #[derive_message_formats]
    fn message(&self) -> String {
        "Use `super()` instead of `super(__class__, self)`".to_string()
    }

    fn fix_title(&self) -> Option<String> {
        Some("Remove `super()` arguments".to_string())
    }
}

/// UP008
pub(crate) fn redundant_super_arguments(checker: &Checker, call_fields: &ast::ExprCallFields<'_>) {
    let call = call_fields.node;
    // Only bother going through the super check at all if we're in a `super` call.
    // (We check this in `super_args` too, so this is just an optimization.)
    if !is_super_call_with_arguments(call, checker) {
        return;
    }
    // Check: are we in a callable scope (function or lambda)?
    let callable_scope = match &checker.semantic().current_scope().kind {
        ScopeKind::Function(_) | ScopeKind::Lambda(_) => Some(checker.semantic().current_scope()),
        ScopeKind::DunderClassCell => checker
            .semantic()
            .first_non_type_parent_scope(checker.semantic().current_scope())
            .filter(|scope| matches!(scope.kind, ScopeKind::Function(_) | ScopeKind::Lambda(_))),
        _ => None,
    };
    let Some(callable_scope) = callable_scope else {
        return;
    };

    let mut parents = checker.semantic().current_statements();
    // For a `super` invocation to be unnecessary, the first argument needs to match
    // the enclosing class, and the second argument needs to match the first
    // argument to the enclosing function.
    let Some([first_arg, second_arg]) = call_fields.arguments.args().as_array() else {
        return;
    };

    // Find the enclosing callable and extract the name of its first parameter.
    let (parent_arg_name, has_local_dunder_class_var_ref) = match &callable_scope.kind {
        ScopeKind::Function(_) => {
            let Some(func_stmt @ stmt) = parents.find(|stmt| stmt.is_function_def_stmt()) else {
                return;
            };
            let StmtKind::FunctionDef(function_def) = stmt.classify() else {
                return;
            };
            let parent_parameters = function_def.parameters();

            let Some(parent_arg) = first_positional_or_keyword(parent_parameters) else {
                return;
            };

            (
                parent_arg.name().as_str(),
                has_local_dunder_class_var_ref(callable_scope, |finder| {
                    finder.visit_stmt(func_stmt);
                }),
            )
        }
        ScopeKind::Lambda(expr_lambda)
            if let ast::ExprLambdaFields {
                parameters: Some(parent_parameters),
                body,
                ..
            } = expr_lambda.fields() =>
        {
            let Some(parent_arg) = first_positional_or_keyword(parent_parameters) else {
                return;
            };

            (
                parent_arg.name().as_str(),
                has_local_dunder_class_var_ref(callable_scope, |finder| {
                    finder.visit_expr(body);
                }),
            )
        }
        _ => return,
    };

    if is_builtins_super(checker.semantic(), call) && !has_local_dunder_class_var_ref {
        return;
    }

    let mut enclosing_classes = checker.semantic().current_scopes().filter_map(|scope| {
        let ScopeKind::Class(class_def) = &scope.kind else {
            return None;
        };
        Some(class_def)
    });

    // Find the enclosing class definition (if any).
    let Some(ast::StmtClassDefFields {
        name: parent_name,
        decorator_list,
        ..
    }) = enclosing_classes.next().map(|node| node.fields())
    else {
        return;
    };

    let ExprKind::Name(name_node) = second_arg.classify() else {
        return;
    };
    let second_arg_id = name_node.id();

    if second_arg_id != parent_arg_name {
        return;
    }

    // Verify the first argument matches the enclosing class chain.
    // For `super(__class__, self)` or `super(ClassName, self)`, just check the immediate class.
    // For `super(Outer.Inner, self)`, verify each segment matches the enclosing class nesting.
    match first_arg.classify() {
        ExprKind::Name(expr_name) => {
            let id = expr_name.id();

            if callable_scope.has(id) {
                return;
            }

            if id != "__class__" && id == parent_name.as_str() {
                if enclosing_classes.next().is_some() {
                    return;
                }
            } else if id != "__class__" {
                return;
            }
        }
        ExprKind::Attribute(_) => {
            let chain = collect_attribute_chain(first_arg);
            // The innermost name must match the immediately enclosing class.
            if chain.last() != Some(&parent_name.as_str()) {
                return;
            }
            // Each preceding name must match the next enclosing class.
            for name in chain.iter().rev().skip(1) {
                let Some(ast::StmtClassDefFields {
                    name: enclosing_name,
                    ..
                }) = enclosing_classes.next().map(|node| node.fields())
                else {
                    return;
                };
                if *name != enclosing_name.as_str() {
                    return;
                }
            }
            if enclosing_classes.next().is_some() {
                return;
            }
        }
        _ => return,
    }

    drop(parents);

    // If the class is an `@dataclass` with `slots=True`, calling `super()` without arguments raises
    // a `TypeError`.
    //
    // See: https://docs.python.org/3/library/dataclasses.html#dataclasses.dataclass
    if decorator_list.iter().any(|decorator| {
        let ExprKind::Call(call_node) = decorator.expression().classify() else {
            return false;
        };
        let func = call_node.func();
        let arguments = call_node.arguments();

        if checker
            .semantic()
            .matches_qualified_name(func, &["dataclasses", "dataclass"])
        {
            arguments.find_keyword("slots").is_some_and(|keyword| {
                keyword
                    .value()
                    .as_boolean_literal_expr()
                    .is_some_and(ast::ExprBooleanLiteral::value)
            })
        } else {
            false
        }
    }) {
        return;
    }

    let mut diagnostic =
        checker.report_diagnostic(RedundantSuperArguments, call_fields.arguments.range());

    // The call already has two positional arguments.
    if call_fields.arguments.len() == 2 {
        let applicability = if checker
            .comment_ranges()
            .intersects(call_fields.arguments.range())
        {
            Applicability::Unsafe
        } else {
            Applicability::Safe
        };

        diagnostic.set_fix(Fix::applicable_edit(
            Edit::deletion(
                call_fields.arguments.start() + TextSize::new(1),
                call_fields.arguments.end() - TextSize::new(1),
            ),
            applicability,
        ));
    }
}

/// Returns the first parameter that accepts both positional and keyword arguments.
fn first_positional_or_keyword(parameters: ast::Parameters<'_>) -> Option<ast::Parameter<'_>> {
    // AST rules only run on valid syntax, so positional-only parameters form a prefix.
    // Avoid scanning that prefix for every `super` call in the same method.
    let (first, rest) = parameters.items().split_first()?;
    let parameter = if first.is_positional_only() {
        rest.get(rest.partition_point(ast::Parameter::is_positional_only))?
    } else {
        first
    };
    parameter.is_positional_or_keyword().then_some(parameter)
}

/// Collects the chain of names from an attribute expression.
///
/// For example, `A.B.C` returns `["A", "B", "C"]`.
fn collect_attribute_chain(expr: Expr<'_>) -> Vec<&str> {
    let mut chain = Vec::new();
    let mut current = expr;
    loop {
        match current.classify() {
            ExprKind::Attribute(expr_attribute) => {
                let value = expr_attribute.value();
                let attr = expr_attribute.attr();

                chain.push(attr.id().as_str());
                current = value;
            }
            ExprKind::Name(expr_name) => {
                let id = expr_name.id();

                chain.push(id.as_str());
                break;
            }
            _ => return Vec::new(),
        }
    }
    chain.reverse();
    chain
}

/// Returns `true` if a call is an argumented `super` invocation.
fn is_super_call_with_arguments(call: ExprCall<'_>, checker: &Checker) -> bool {
    checker.semantic().match_builtin_expr(call.func(), "super") && !call.arguments().is_empty()
}

/// Returns `true` if the callable body contains load references to `__class__` or `super` without
/// a local binding.
///
/// This indicates that the callable relies on the implicit `__class__` cell variable created by
/// Python when `super()` is called without arguments, making it unsafe to remove `super()`
/// parameters.
fn has_local_dunder_class_var_ref(
    callable_scope: &Scope,
    visit: impl FnOnce(&mut ClassCellReferenceFinder),
) -> bool {
    if callable_scope.has("__class__") {
        return false;
    }

    let mut finder = ClassCellReferenceFinder::new();
    visit(&mut finder);

    finder.found()
}

/// Returns `true` if the call is to the built-in `builtins.super` function.
fn is_builtins_super(semantic: &SemanticModel, call: ExprCall<'_>) -> bool {
    semantic.matches_qualified_name(call.func(), &["builtins", "super"])
}

/// A [`Visitor`] that searches for implicit reference to `__class__` cell,
/// excluding nested class definitions.
#[derive(Debug)]
struct ClassCellReferenceFinder {
    has_class_cell: bool,
}

impl ClassCellReferenceFinder {
    fn new() -> Self {
        ClassCellReferenceFinder {
            has_class_cell: false,
        }
    }
    fn found(&self) -> bool {
        self.has_class_cell
    }
}

impl<'a> Visitor<'a> for ClassCellReferenceFinder {
    fn visit_stmt(&mut self, stmt: Stmt<'a>) {
        let kind = stmt.classify();
        match kind {
            StmtKind::ClassDef(_) => {}
            _ => {
                if !self.has_class_cell {
                    walk_stmt(self, kind);
                }
            }
        }
    }

    fn visit_expr(&mut self, expr: Expr<'a>) {
        if expr.as_name_expr().is_some_and(|name| {
            matches!(name.id().as_str(), "super" | "__class__") && name.ctx().is_load()
        }) {
            self.has_class_cell = true;
            return;
        }
        walk_expr(self, expr.classify());
    }
}
