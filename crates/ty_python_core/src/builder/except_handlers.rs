use std::debug_assert_matches;

use crate::reachability_constraints::ScopedReachabilityConstraintId;
use crate::use_def::{ExceptionCheckpointKey, ExceptionCheckpoints, UseDefMapBuilder};

use super::SemanticIndexBuilder;

/// Where control goes after a `finally` suite completes normally.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Jump {
    Raise,
    Return,
    Break,
    Continue,
}

/// Maintains a separate [`ExceptionContextStack`] for each scope.
#[derive(Debug, Default)]
pub(super) struct ExceptionContextStackManager {
    stacks: Vec<ExceptionContextStack>,
    /// Number of `try` and `with` contexts still collecting exception checkpoints.
    active_handler_count: usize,
}

impl ExceptionContextStackManager {
    /// Push a new [`ExceptionContextStack`] onto the stack of stacks.
    ///
    /// Each [`ExceptionContextStack`] is only valid for a single scope.
    pub(super) fn enter_nested_scope(&mut self) {
        self.stacks.push(ExceptionContextStack::default());
    }

    /// Pop an [`ExceptionContextStack`] off the stack of stacks.
    ///
    /// Each [`ExceptionContextStack`] is only valid for a single scope.
    pub(super) fn exit_scope(&mut self) {
        let popped_context = self.stacks.pop();
        debug_assert!(
            popped_context.is_some(),
            "exit_scope() should never be called on an empty stack \
(this indicates an unbalanced `enter_nested_scope()`/`exit_scope()` pair of calls)"
        );
    }

    /// Starts collecting exceptions for the handlers of a `try` suite.
    pub(super) fn push_handlers(&mut self, catch_all: bool) {
        self.push_context(ExceptionContextKind::Except { catch_all });
    }

    /// Removes the handlers before visiting any of the `except` suites.
    pub(super) fn end_try_suite(&mut self) -> ExceptionCheckpoints {
        let context = self.pop_context();
        debug_assert_matches!(context.kind, ExceptionContextKind::Except { .. });
        context.checkpoints
    }

    /// Registers a context manager after it enters but before its target is assigned.
    pub(super) fn push_context_manager_context(&mut self) {
        self.push_context(ExceptionContextKind::With);
    }

    /// Removes the innermost context manager and returns the exceptions it could suppress.
    ///
    /// Removing the context before its exit method runs prevents it from suppressing exceptions
    /// raised by its own exit method.
    pub(super) fn finish_context_manager_context(&mut self) -> ExceptionCheckpoints {
        let context = self.pop_context();
        debug_assert_matches!(context.kind, ExceptionContextKind::With);
        context.checkpoints
    }

    /// Collects exits from the entire `try` statement, including its `except` and `else` suites.
    pub(super) fn push_finally(&mut self) {
        self.push_context(ExceptionContextKind::Finally);
    }

    /// Takes the non-fallthrough paths that must run cleanup before resuming their jumps.
    pub(super) fn pop_finally(&mut self) -> Vec<(Jump, ExceptionCheckpoints)> {
        let mut context = self.pop_context();
        debug_assert_matches!(context.kind, ExceptionContextKind::Finally);
        if context.last_checkpoint_key.is_some() {
            context.jumps.push((Jump::Raise, context.checkpoints));
        }
        context.jumps
    }

    /// Returns the number of active exception contexts in this scope.
    pub(super) fn depth(&self) -> usize {
        self.stacks.last().map_or(0, |stack| stack.0.len())
    }

    /// Returns whether a return from this scope has to run cleanup first.
    pub(super) fn has_finally(&self) -> bool {
        self.stacks.last().is_some_and(|stack| {
            stack
                .0
                .iter()
                .any(|context| matches!(context.kind, ExceptionContextKind::Finally))
        })
    }

    /// Records a jump at the innermost `finally` between here and its destination, if any.
    pub(super) fn defer_jump(
        &mut self,
        jump: Jump,
        destination_depth: usize,
        use_def: &UseDefMapBuilder<'_>,
    ) -> bool {
        let Some(context) = self.current_exception_context_stack().0[destination_depth..]
            .iter_mut()
            .rev()
            .find(|context| matches!(context.kind, ExceptionContextKind::Finally))
        else {
            return false;
        };
        if let Some((_, entries)) = context.jumps.iter_mut().find(|(kind, _)| *kind == jump) {
            entries.push(use_def);
        } else {
            let mut entries = ExceptionCheckpoints::default();
            entries.push(use_def);
            context.jumps.push((jump, entries));
        }
        true
    }

    fn push_context(&mut self, kind: ExceptionContextKind) {
        self.active_handler_count += 1;
        self.current_exception_context_stack()
            .0
            .push(ExceptionContext {
                kind,
                last_checkpoint_key: None,
                checkpoints: ExceptionCheckpoints::default(),
                jumps: Vec::new(),
            });
    }

    fn pop_context(&mut self) -> ExceptionContext {
        self.active_handler_count -= 1;
        self.current_exception_context_stack()
            .0
            .pop()
            .expect("Cannot pop an exception context off an empty stack")
    }

    /// Records a checkpoint for every active `try` or `with` context that could handle an
    /// exception raised at the current point in control flow.
    ///
    /// Crosses eager scopes, but stops at lazy scopes, unreachable flow, bare handlers, and pending cleanup.
    pub(super) fn record_exception_checkpoint(&mut self, builder: &mut SemanticIndexBuilder) {
        debug_assert_eq!(self.stacks.len(), builder.scope_stack.len());

        for (scope_stack_index, exception_context_stack) in self.stacks.iter_mut().enumerate().rev()
        {
            let scope_id = builder.scope_stack[scope_stack_index].file_scope_id;
            let use_def_map = &builder.use_def_maps[scope_id];

            // Each scope has an independent flow state, so an enclosing scope can still be
            // reachable while we analyze an unreachable nested scope.
            if use_def_map.reachability == ScopedReachabilityConstraintId::ALWAYS_FALSE {
                break;
            }

            if !exception_context_stack.record_exception_checkpoint(use_def_map) {
                break;
            }

            if !builder.exception_checkpoint_crosses_scope_boundary(scope_id) {
                break;
            }
        }
    }

    /// Returns whether an active `try` or `with` context can receive an exception from this scope.
    pub(super) fn has_active_exception_handler(&self, builder: &SemanticIndexBuilder) -> bool {
        if self.active_handler_count == 0 {
            return false;
        }

        debug_assert_eq!(self.stacks.len(), builder.scope_stack.len());

        for (scope_stack_index, exception_context_stack) in self.stacks.iter().enumerate().rev() {
            if !exception_context_stack.0.is_empty() {
                return true;
            }

            let scope_id = builder.scope_stack[scope_stack_index].file_scope_id;
            if !builder.exception_checkpoint_crosses_scope_boundary(scope_id) {
                return false;
            }
        }

        false
    }

    /// Returns whether an enclosing context manager has already seen an exception checkpoint.
    pub(super) fn has_context_manager_exception_checkpoint(&self) -> bool {
        self.stacks.last().is_some_and(|stack| {
            stack.0.iter().any(|context| {
                matches!(context.kind, ExceptionContextKind::With)
                    && context.last_checkpoint_key.is_some()
            })
        })
    }

    /// Retrieve the [`ExceptionContextStack`] that is relevant for the current scope.
    fn current_exception_context_stack(&mut self) -> &mut ExceptionContextStack {
        self.stacks
            .last_mut()
            .expect("There should always be at least one `ExceptionContextStack` on the stack")
    }
}

/// The contexts of nested `try` and `with` statements for a single scope.
#[derive(Debug, Default)]
struct ExceptionContextStack(Vec<ExceptionContext>);

impl ExceptionContextStack {
    /// Returns whether the exception should also propagate to the enclosing scope.
    fn record_exception_checkpoint(&mut self, use_def_map: &UseDefMapBuilder<'_>) -> bool {
        let key = use_def_map.exception_checkpoint_key();
        for context in self.0.iter_mut().rev() {
            if context.last_checkpoint_key != Some(key) {
                context.checkpoints.push(use_def_map);
                context.last_checkpoint_key = Some(key);
            }

            // A bare handler consumes the exception. A finally suite suspends it:
            // outer contexts see only the state *after* cleanup, if it completes.
            if matches!(
                context.kind,
                ExceptionContextKind::Except { catch_all: true } | ExceptionContextKind::Finally
            ) {
                return false;
            }
        }
        true
    }
}

#[derive(Debug)]
enum ExceptionContextKind {
    Except { catch_all: bool },
    With,
    Finally,
}

/// Entry states for a group of handlers, a context manager, or a cleanup suite.
#[derive(Debug)]
struct ExceptionContext {
    kind: ExceptionContextKind,
    last_checkpoint_key: Option<ExceptionCheckpointKey>,
    checkpoints: ExceptionCheckpoints,
    /// Only `finally` intercepts non-exceptional jumps.
    jumps: Vec<(Jump, ExceptionCheckpoints)>,
}
