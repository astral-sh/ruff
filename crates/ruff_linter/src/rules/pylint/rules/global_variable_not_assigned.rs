use ruff_macros::{ViolationMetadata, derive_message_formats};
use ruff_python_semantic::{ResolvedReference, Scope, ScopeId, SemanticModel};
use ruff_text_size::Ranged;

use crate::Violation;
use crate::checkers::ast::Checker;
use crate::codes::Category;

/// ## What it does
/// Checks for `global` variables that are not assigned a value in the current
/// scope.
///
/// ## Why is this bad?
/// The `global` keyword allows an inner scope to modify a variable declared
/// in the outer scope. If the variable is not modified within the inner scope,
/// there is no need to use `global`.
///
/// ## Example
/// ```python
/// DEBUG = True
///
///
/// def foo():
///     global DEBUG
///     if DEBUG:
///         print("foo() called")
///     ...
/// ```
///
/// Use instead:
/// ```python
/// DEBUG = True
///
///
/// def foo():
///     if DEBUG:
///         print("foo() called")
///     ...
/// ```
///
/// ## References
/// - [Python documentation: The `global` statement](https://docs.python.org/3/reference/simple_stmts.html#the-global-statement)
#[derive(ViolationMetadata)]
#[violation_metadata(stable_since = "v0.0.174", category = Category::Style)]
pub(crate) struct GlobalVariableNotAssigned {
    name: String,
}

impl Violation for GlobalVariableNotAssigned {
    #[derive_message_formats]
    fn message(&self) -> String {
        let GlobalVariableNotAssigned { name } = self;
        format!("Using global for `{name}` but no assignment is done")
    }
}

/// PLW0602
pub(crate) fn global_variable_not_assigned(checker: &Checker, scope_id: ScopeId, scope: &Scope) {
    let semantic = checker.semantic();
    for (name, binding_id) in scope.bindings() {
        let binding = semantic.binding(binding_id);
        // If the binding is a `global`, then it's a top-level `global` that was never
        // assigned in the current scope. If it were assigned, the `global` would be
        // shadowed by the assignment.
        if binding.kind.is_global() {
            // If the binding was conditionally deleted, it will include a reference within
            // a `Del` context, but won't be shadowed by a `BindingKind::Deletion`, as in:
            // ```python
            // if condition:
            //     del var
            // ```
            if binding
                .references
                .iter()
                .map(|id| semantic.reference(*id))
                .all(ResolvedReference::is_load)
            {
                // Avoid flagging cases where `global` is used to skip another binding in an
                // enclosing scope.
                if binding.is_used() && is_shadowed_by_enclosing_scope(semantic, scope_id, name) {
                    continue;
                }

                checker.report_diagnostic(
                    GlobalVariableNotAssigned {
                        name: (*name).to_string(),
                    },
                    binding.range(),
                );
            }
        }
    }
}

/// Returns `true` if, without the `global` declaration, a read of `name` in the given scope would
/// resolve to a binding in an enclosing scope rather than in the global scope.
fn is_shadowed_by_enclosing_scope(semantic: &SemanticModel, scope_id: ScopeId, name: &str) -> bool {
    for scope in semantic.scopes.ancestors(scope_id).skip(1) {
        if scope.kind.is_module() {
            break;
        }
        if scope.kind.is_class() {
            continue;
        }
        let Some(binding_id) = scope.get(name) else {
            continue;
        };

        // An earlier `global` declaration still applies after reassignment or deletion.
        return !scope
            .shadowed_bindings(binding_id)
            .any(|id| semantic.binding(id).kind.is_global());
    }
    false
}
