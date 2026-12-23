//! Implementations of heuristics for deciding whether a suite is likely to be
//! deliberately unreachable.

use ruff_python_ast as ast;
use ty_python_core::{expression::ExpressionContext, predicate::StatementCall};

use super::TypeInferenceBuilder;
use crate::{reachability::is_non_terminal_call, types::KnownClass};

/// Which exits are accepted when checking the final statement of a suite.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum SuiteExitKind {
    /// Accept any return, break, or continue statement, as well as defensive exits.
    Any,
    /// Only accept exits that can indicate a defensive runtime check.
    Defensive,
}

/// Check whether the last nontrivial statement in `suite` is an exit of the requested `kind`.
///
/// Call this after inferring the suite so that we can recognize exits by their types.
///
/// Both kinds of exit accept the following final statements:
/// - a `raise` statement
/// - a potentially failing assertion
/// - a call returning `Never`, including an awaited call
/// - a call whose callee itself has type `Never`
/// - or a nested `if` statement with an explicit `else` where every branch of the
///   `if`/`elif`/`else` ends in a recognized exit of the requested kind.
///
/// [`SuiteExitKind::Any`] also accepts every `return`, `break`, and `continue` statement.
/// [`SuiteExitKind::Defensive`] accepts a `return` only if the returned value's inferred type
/// is assignable to `NotImplementedType`.
///
/// Potentially failing assertions count as exits even when they might succeed. This heuristic
/// prioritises avoiding false positives on intentional runtime checks.
pub(super) fn suite_ends_with_exit(
    builder: &TypeInferenceBuilder<'_, '_>,
    suite: &[ast::Stmt],
    kind: SuiteExitKind,
) -> bool {
    let db = builder.db();
    let env = builder.program_environment();

    suite
        .iter()
        .rev()
        .find(|stmt| !is_trivial_statement(stmt))
        .is_some_and(|stmt| match stmt {
            ast::Stmt::Raise(_) => true,
            ast::Stmt::Break(_) | ast::Stmt::Continue(_) => kind == SuiteExitKind::Any,
            ast::Stmt::Assert(ast::StmtAssert { test, .. }) => !builder
                .expression_truthiness(test, ExpressionContext::Condition)
                .is_always_true(),
            ast::Stmt::Expr(ast::StmtExpr { value, .. })
                if let Some(StatementCall { call, is_await }) =
                    StatementCall::from_expression(value) =>
            {
                let callable_type = builder.expression_type(&call.func);
                // In a statically unreachable branch, even an ordinary callable can have type
                // `Never`. Preserve the exemption in that case to avoid false positives on
                // defensive checks made unreachable by type annotations.
                callable_type.is_never()
                    || is_non_terminal_call(db, env, callable_type, is_await, || {
                        builder.expression_type(value)
                    })
                    .is_always_false()
            }
            ast::Stmt::Return(ast::StmtReturn { value, .. }) => match kind {
                SuiteExitKind::Any => true,
                SuiteExitKind::Defensive => value.as_ref().is_some_and(|expr| {
                    // Known limitation: `Any`, `Unknown`, and `Never` are also assignable to
                    // `NotImplementedType`, so an ordinary return *can* suppress a diagnostic here.
                    // We prioritise minimising false positives over minimising false negatives
                    // when recognizing potentially deliberate defensive checks.
                    builder.expression_type(expr).is_assignable_to(
                        db,
                        env,
                        KnownClass::NotImplementedType.to_instance(db, env),
                    )
                }),
            },
            ast::Stmt::If(ast::StmtIf {
                body,
                elif_else_clauses,
                ..
            }) => {
                elif_else_clauses
                    .last()
                    .is_some_and(|last_clause| last_clause.test.is_none())
                    && suite_ends_with_exit(builder, body, kind)
                    && elif_else_clauses
                        .iter()
                        .all(|clause| suite_ends_with_exit(builder, &clause.body, kind))
            }
            _ => false,
        })
}

/// Return `true` if `stmt` is a "trivial statement"
/// that has no effect nor side effect at runtime.
///
/// Statements considered trivial are `pass`, `...`, and string-literal statements.
pub(super) fn is_trivial_statement(stmt: &ast::Stmt) -> bool {
    match stmt {
        ast::Stmt::Pass(_) => true,
        ast::Stmt::Expr(ast::StmtExpr { value, .. }) => matches!(
            &**value,
            ast::Expr::StringLiteral(_) | ast::Expr::EllipsisLiteral(_)
        ),
        _ => false,
    }
}
