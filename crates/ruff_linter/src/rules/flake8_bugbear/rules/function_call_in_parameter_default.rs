use ruff_macros::{ViolationMetadata, derive_message_formats};
use ruff_python_ast::name::{QualifiedName, UnqualifiedName};
use ruff_python_ast::visitor::Visitor;
use ruff_python_ast::{Expr, ExprKind, Parameters, visitor};
use ruff_python_semantic::analyze::typing::{
    is_immutable_annotation, is_immutable_func, is_immutable_newtype_call, is_mutable_func,
};
use ruff_text_size::Ranged;

use crate::Violation;
use crate::checkers::ast::Checker;
use crate::codes::Category;
use crate::rules::ruff::rules::is_frozen_dataclass_instantiation;

/// ## What it does
/// Checks for function calls in parameter defaults.
///
/// ## Why is this bad?
/// Any function call that's used as a parameter default will only be performed
/// once, at definition time. The returned value will then be reused by all
/// calls to the function, which can lead to unexpected behaviour.
///
/// Parameters with immutable type annotations will be ignored by this rule.
/// Those whose default values are `NewType` calls where the original type
/// is immutable are also ignored, as are instantiations of frozen dataclasses.
///
/// Calls and types outside of the standard library can be marked as an exception
/// to this rule with the [`lint.flake8-bugbear.extend-immutable-calls`] configuration option.
///
/// ## Example
///
/// ```python
/// def create_list() -> list[int]:
///     return [1, 2, 3]
///
///
/// def mutable_default(arg: list[int] = create_list()) -> list[int]:
///     arg.append(4)
///     return arg
/// ```
///
/// Use instead:
///
/// ```python
/// def better(arg: list[int] | None = None) -> list[int]:
///     if arg is None:
///         arg = create_list()
///
///     arg.append(4)
///     return arg
/// ```
///
/// If the use of a singleton is intentional, assign the result call to a
/// module-level variable, and use that variable as the parameter default:
///
/// ```python
/// ERROR = ValueError("Hosts weren't successfully added")
///
///
/// def add_host(error: Exception = ERROR) -> None: ...
/// ```
///
/// ## Options
/// - `lint.flake8-bugbear.extend-immutable-calls`
#[derive(ViolationMetadata)]
#[violation_metadata(stable_since = "v0.0.102", category = Category::Suspicious)]
pub(crate) struct FunctionCallInParameterDefault {
    name: Option<String>,
}

impl Violation for FunctionCallInParameterDefault {
    #[derive_message_formats]
    fn message(&self) -> String {
        if let Some(name) = &self.name {
            format!(
                "Do not perform function call `{name}` in parameter defaults; \
                instead, perform the call within the function, \
                or read the default from a module-level singleton variable"
            )
        } else {
            "Do not perform function call in parameter defaults; \
                instead, perform the call within the function, \
                or read the default from a module-level singleton variable"
                .to_string()
        }
    }
}

struct ParameterDefaultVisitor<'a, 'b> {
    checker: &'a Checker<'b>,
    extend_immutable_calls: &'a [QualifiedName<'b>],
}

impl<'a, 'b> ParameterDefaultVisitor<'a, 'b> {
    fn new(checker: &'a Checker<'b>, extend_immutable_calls: &'a [QualifiedName<'b>]) -> Self {
        Self {
            checker,
            extend_immutable_calls,
        }
    }
}

impl Visitor<'_> for ParameterDefaultVisitor<'_, '_> {
    fn visit_expr(&mut self, expr: Expr<'_>) {
        let kind = expr.classify();
        match kind {
            ExprKind::Call(expr_call) => {
                let func = expr_call.func();
                let semantic = self.checker.semantic();
                if !is_mutable_func(func, semantic)
                    && !is_immutable_func(func, semantic, self.extend_immutable_calls)
                    && !func.as_name_expr().is_some_and(|name| {
                        is_immutable_newtype_call(name, semantic, self.extend_immutable_calls)
                    })
                    // Default values are evaluated in the scope enclosing the function, so resolve
                    // the class from there rather than from the function's own scope.
                    && !semantic
                        .first_non_type_parent_scope_id(semantic.scope_id)
                        .is_some_and(|scope_id| {
                            is_frozen_dataclass_instantiation(func, semantic, scope_id)
                        })
                {
                    self.checker.report_diagnostic(
                        FunctionCallInParameterDefault {
                            name: UnqualifiedName::from_expr(func).map(|name| name.to_string()),
                        },
                        expr.range(),
                    );
                }
                visitor::walk_expr(self, kind);
            }
            ExprKind::Lambda(_) => {
                // Don't recurse.
            }
            _ => visitor::walk_expr(self, kind),
        }
    }
}

/// B008
pub(crate) fn function_call_in_parameter_default(checker: &Checker, parameters: Parameters<'_>) {
    // Map immutable calls to (module, member) format.
    let extend_immutable_calls: Vec<QualifiedName> = checker
        .settings()
        .flake8_bugbear
        .extend_immutable_calls
        .iter()
        .map(|target| QualifiedName::from_dotted_name(target))
        .collect();

    let mut visitor = ParameterDefaultVisitor::new(checker, &extend_immutable_calls);
    for parameter in parameters.iter_non_variadic_params() {
        if let Some(default) = parameter.default() {
            if !parameter.annotation().is_some_and(|expr| {
                is_immutable_annotation(expr, checker.semantic(), &extend_immutable_calls)
            }) {
                visitor.visit_expr(default);
            }
        }
    }
}
