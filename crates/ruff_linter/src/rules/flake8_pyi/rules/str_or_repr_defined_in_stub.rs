use ruff_python_ast as ast;
use ruff_python_ast::Stmt;

use ruff_macros::{ViolationMetadata, derive_message_formats};
use ruff_python_ast::helpers::map_subscript;
use ruff_python_ast::identifier::Identifier;
use ruff_python_semantic::analyze::visibility::is_abstract;

use crate::checkers::ast::Checker;
use crate::codes::Category;
use crate::fix::edits::delete_stmt;
use crate::{AlwaysFixableViolation, Fix};

/// ## What it does
/// Checks for redundant definitions of `__str__` or `__repr__` in stubs.
///
/// ## Why is this bad?
/// Defining `__str__` or `__repr__` in a stub is almost always redundant,
/// as the signatures are almost always identical to those of the default
/// equivalent, `object.__str__` and `object.__repr__`, respectively.
///
/// ## Example
///
/// ```pyi
/// class Foo:
///     def __repr__(self) -> str: ...
/// ```
#[derive(ViolationMetadata)]
#[violation_metadata(stable_since = "v0.0.271", category = Category::Style)]
pub(crate) struct StrOrReprDefinedInStub {
    name: String,
}

impl AlwaysFixableViolation for StrOrReprDefinedInStub {
    #[derive_message_formats]
    fn message(&self) -> String {
        let StrOrReprDefinedInStub { name } = self;
        format!("Defining `{name}` in a stub is almost always redundant")
    }

    fn fix_title(&self) -> String {
        let StrOrReprDefinedInStub { name } = self;
        format!("Remove definition of `{name}`")
    }
}

/// PYI029
pub(crate) fn str_or_repr_defined_in_stub(checker: &Checker, stmt: &Stmt) {
    let Stmt::FunctionDef(ast::StmtFunctionDef {
        name,
        decorator_list,
        returns,
        parameters,
        ..
    }) = stmt
    else {
        return;
    };

    let Some(returns) = returns else {
        return;
    };

    if !matches!(name.as_str(), "__str__" | "__repr__") {
        return;
    }

    let semantic = checker.semantic();
    let Some(class) = semantic.current_scope().kind.as_class() else {
        return;
    };

    // It is a violation only if the method signature matches that of `object.__str__`
    // or `object.__repr__` exactly and the method is not decorated as abstract.
    let mut params = parameters.iter_non_variadic();
    if let Some(first) = params.next()
        && (first.is_keyword_only() || params.next().is_some())
    {
        return;
    }

    if is_abstract(decorator_list, semantic) {
        return;
    }

    if !semantic.match_builtin_expr(returns, "str") {
        return;
    }

    // Resolve bases where the class is defined, outside its own namespace.
    let Some(parent_scope) = semantic.first_non_type_parent_scope_id(semantic.scope_id) else {
        return;
    };
    for base in class.bases() {
        if let Some(base_id) = semantic.lookup_attribute_in_scope(map_subscript(base), parent_scope)
            && let Some(scope_id) = semantic.binding(base_id).kind.as_class_definition()
            && let Some(member_id) = semantic.scopes[*scope_id].get(name.as_str())
            && let Some(Stmt::FunctionDef(method)) = semantic.binding(member_id).statement(semantic)
            && is_abstract(&method.decorator_list, semantic)
        {
            // Removing the implementation would leave the class abstract.
            return;
        }
    }

    let mut diagnostic = checker.report_diagnostic(
        StrOrReprDefinedInStub {
            name: name.to_string(),
        },
        stmt.identifier(),
    );
    let stmt = checker.semantic().current_statement();
    let parent = checker.semantic().current_statement_parent();
    let edit = delete_stmt(stmt, parent, checker.locator(), checker.indexer());
    diagnostic.set_fix(Fix::safe_edit(edit).isolate(Checker::isolation(
        checker.semantic().current_statement_parent_id(),
    )));
}
