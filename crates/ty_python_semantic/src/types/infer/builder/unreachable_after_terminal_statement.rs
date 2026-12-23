//! Report statements that explicit control-flow exits make unreachable.
//!
//! A single `raise` can make the next statement unreachable.
//!
//! ```python
//! def f():
//!     raise TypeError
//!     print("unreachable")  # unreachable-after-terminal-statement
//! ```
//!
//! A compound statement has the same effect when every branch exits. Here we can
//! tell that the `print` is unreachable without knowing anything about `flag`.
//!
//! ```python
//! def f(flag):
//!     if flag:
//!         return
//!     else:
//!         raise ValueError
//!     print("unreachable")  # unreachable-after-terminal-statement
//! ```

use ruff_db::source::source_text;
use ruff_python_ast::Stmt;
use ruff_python_ast::token::TokenKind;
use ruff_python_parser::semantic_errors::SemanticSyntaxErrorKind;
use ruff_source_file::LineRanges;
use ruff_text_size::{Ranged, TextRange};
use smallvec::{SmallVec, smallvec};
use ty_python_core::UseDefMap;
use ty_python_core::reachability_constraints::ScopedReachabilityConstraintId;

use super::TypeInferenceBuilder;
use super::suite_exit::{SuiteExitKind, suite_ends_with_exit};
use crate::types::diagnostic::UNREACHABLE_AFTER_TERMINAL_STATEMENT;

/// Limit the number of exits we highlight so diagnostics stay short even for many branches.
const MAX_EXIT_ANNOTATIONS: usize = 3;

impl TypeInferenceBuilder<'_, '_> {
    /// Warn once when an unconditional exit leaves the rest of a suite unreachable.
    pub(super) fn check_unreachable_after_terminal_statement(&self, suite: &[Stmt]) {
        if suite.len() < 2 {
            return;
        }

        if !self
            .context
            .is_lint_enabled(&UNREACHABLE_AFTER_TERMINAL_STATEMENT)
        {
            return;
        }

        let scope = self.scope().file_scope_id(self.db());
        let use_def = self.index.use_def_map(self.db(), scope);
        let (reachable, mut unreachable) = split_at_unreachable(use_def, suite);

        // If the entire suite is unreachable, the cause lies outside it. For
        // example, the author may have deliberately disabled this debugging code.
        //
        // ```py
        // def double(x: int) -> int:
        //     if False:
        //         print(x)
        //         breakpoint()
        //     return 2 * x
        // ```
        //
        // Leave it to rules such as `redundant-condition` and `redundant-condition-strict`
        // to decide whether to report the condition that makes the suite unreachable.
        let (Some(exit), [first, ..]) = (reachable.last(), unreachable) else {
            return;
        };

        // The unreachable `yield` makes `empty` a generator function, so
        // `empty()` returns an empty generator instead of `None`.
        //
        // ```py
        // def empty():
        //     return
        //     yield
        // ```
        if unreachable.len() == 1
            && let Stmt::Expr(expr) = first
            && expr.value.is_yield_expr()
            && self.index.yield_expressions(scope).len() == 1
        {
            return;
        }

        let Some(reasons) = unreachable_reasons(use_def, exit) else {
            return;
        };

        // A misplaced jump has no destination. Skip the warning only if we rely
        // on that jump to prove the next statement is unreachable. The parser
        // reports these errors on the same range that `UnreachableReason::Exit`
        // records for the jump.
        //
        // ```py
        // # [invalid-syntax] "`return` statement outside of a function"
        // return
        // print("after return")
        // ```
        if self.index.semantic_syntax_errors().iter().any(|error| {
            matches!(
                error.kind,
                SemanticSyntaxErrorKind::ReturnOutsideFunction
                    | SemanticSyntaxErrorKind::BreakOutsideLoop
                    | SemanticSyntaxErrorKind::ContinueOutsideLoop
            ) && reasons.contains(&UnreachableReason::Exit(error.range))
        }) {
            return;
        }

        let source = source_text(self.db(), self.file());

        // In notebooks, an exit in one cell doesn't prevent the user from running the next cell.
        // Only statements in the same cell can be part of a defensive check.
        if let Some(notebook) = source.as_notebook() {
            let cells = notebook.cell_offsets();
            let end = unreachable.partition_point(|stmt| {
                !cells.has_cell_boundary(TextRange::new(exit.end(), stmt.start()))
            });

            if end == 0 {
                return;
            }

            unreachable = &unreachable[..end];
        }

        // We use inferred types only to recognize deliberately unreachable code.
        // The exits above already establish that the rest of the suite is unreachable.
        if suite_ends_with_exit(self, unreachable, SuiteExitKind::Defensive) {
            return;
        }

        let Some(builder) = self
            .context
            .report_unreachable_after_terminal_statement(exit, first.range())
        else {
            return;
        };

        let mut diagnostic = builder.into_diagnostic("Code is unreachable");
        let message = "This statement is unreachable";
        diagnostic.set_primary_annotation_message(message);
        diagnostic.set_concise_message(message);

        let exit_count = reasons
            .iter()
            .filter(|reason| matches!(reason, UnreachableReason::Exit(_)))
            .count();

        let mut shown = 0;

        for reason in reasons {
            match reason {
                UnreachableReason::Exit(range) => {
                    if shown == MAX_EXIT_ANNOTATIONS {
                        break;
                    }
                    let message = match (exit_count, shown) {
                        (1, _) => "Execution cannot continue past this statement",
                        (_, 0) => "All branches have terminal statements",
                        _ => "Another branch exits here",
                    };
                    let first_line = TextRange::new(
                        range.start(),
                        range.end().min(source.line_end(range.start())),
                    );
                    diagnostic.annotate(self.context.secondary(first_line).message(message));
                    shown += 1;
                }

                UnreachableReason::Finally(header) => {
                    if let Some(keyword) = self
                        .module()
                        .tokens(self.db())
                        .in_range(header)
                        .iter()
                        .rfind(|token| token.kind() == TokenKind::Finally)
                    {
                        diagnostic.annotate(
                            self.context
                                .secondary(keyword.range())
                                .message("This `finally` block always runs"),
                        );
                    }
                }

                UnreachableReason::UnreachableHandlers => {
                    diagnostic.info(
                        "No exception can escape the `try` block, so no `except` clause can run",
                    );
                }
            }
        }
    }
}

/// Split a suite at the first statement known to be unreachable before type inference.
fn split_at_unreachable<'a>(
    use_def: &UseDefMap<'_>,
    suite: &'a [Stmt],
) -> (&'a [Stmt], &'a [Stmt]) {
    let reachable = |stmt: &Stmt| {
        !use_def
            .reachability_constraints_for(stmt.range())
            .any(|constraint| constraint == ScopedReachabilityConstraintId::ALWAYS_FALSE)
    };
    // Once a statement is unreachable, so is the rest of this suite. Usually the
    // last statement is reachable, so we can avoid searching the entire suite.
    if suite.last().is_none_or(reachable) {
        return (suite, &[]);
    }
    suite.split_at(suite.partition_point(reachable))
}

/// A control-flow fact that explains why the next statement is unreachable.
#[derive(Debug, PartialEq, Eq)]
enum UnreachableReason {
    Exit(TextRange),
    /// The range from the start of the `try` statement up to the first statement
    /// of its `finally` suite. The last `finally` keyword in this range belongs
    /// to this `try`, even if it contains nested `try` statements.
    Finally(TextRange),
    UnreachableHandlers,
}

/// Identify the exits that prevent execution from continuing past `stmt` and
/// explain how `try` statements within it affect control flow.
///
/// The index also records `ALWAYS_FALSE` when it can determine a condition's
/// truthiness. Return `None` unless we can identify explicit exits without
/// relying on the value of a condition.
fn unreachable_reasons(
    use_def: &UseDefMap<'_>,
    stmt: &Stmt,
) -> Option<SmallVec<[UnreachableReason; MAX_EXIT_ANNOTATIONS]>> {
    let exits = |body: &[Stmt]| {
        let (reachable, _) = split_at_unreachable(use_def, body);
        unreachable_reasons(use_def, reachable.last()?)
    };

    match stmt {
        Stmt::Return(_) | Stmt::Raise(_) | Stmt::Break(_) | Stmt::Continue(_) => {
            Some(smallvec![UnreachableReason::Exit(stmt.range())])
        }
        Stmt::If(stmt) if stmt.elif_else_clauses.last()?.test.is_none() => {
            let mut result = exits(&stmt.body)?;
            for clause in &stmt.elif_else_clauses {
                result.extend(exits(&clause.body)?);
            }
            Some(result)
        }
        Stmt::Match(stmt) => {
            let last = stmt.cases.last()?;
            if last.guard.is_some() || !last.pattern.is_irrefutable() {
                return None;
            }
            let mut result = SmallVec::new();
            for case in &stmt.cases {
                result.extend(exits(&case.body)?);
            }
            Some(result)
        }
        Stmt::With(stmt) => exits(&stmt.body),
        Stmt::Try(stmt) => {
            // If `finally` always exits, it overrides any pending exit from the other suites.
            if let Some(first) = stmt.finalbody.first()
                && let Some(mut final_exits) = exits(&stmt.finalbody)
            {
                let header = TextRange::new(stmt.start(), first.start());
                final_exits.insert(0, UnreachableReason::Finally(header));
                return Some(final_exits);
            }

            // If we can't prove the `try` body exits, we need the `else` suite to exit.
            // Decide this before adding handler exits, but collect the `else` exits
            // last so the first annotation introduces the others in source order.
            let mut result = exits(&stmt.body).unwrap_or_default();
            let needs_else = result.is_empty();
            for handler in &stmt.handlers {
                let (reachable, _) = split_at_unreachable(use_def, &handler.body);
                let Some(last) = reachable.last() else {
                    // The index gives all handlers the same initial reachability,
                    // so if this handler can't run, none of them can.
                    result.push(UnreachableReason::UnreachableHandlers);
                    break;
                };
                result.extend(unreachable_reasons(use_def, last)?);
            }
            if needs_else {
                result.extend(exits(&stmt.orelse)?);
            }
            Some(result)
        }
        _ => None,
    }
}
