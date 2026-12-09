//! Logic for reporting boolean tests with fixed truthiness, or suspicious tests of values typed as
//! `Callable`, `Iterable`, or unions containing `None`.
//!
//! This module classifies tests and selects which expressions to report. [`exemptions`] handles
//! assertions, defensive branches, and environment checks; [`diagnostic`] builds messages and fixes.
//!
//! ## How we check compound conditions
//!
//! Python tests the truthiness of the whole expression after `if`, `while`, or `assert`. It also
//! tests the truthiness of subexpressions used within `and`, `or`, and `not` expressions.
//!
//! For example, `ready or flag` below is a compound condition: a condition built using a boolean
//! operator. The operands of the `or` expression are `ready` and `flag`. The redundant-condition
//! checker reports that the function object `ready` is always truthy, since the author probably
//! intended to call it:
//!
//! ```python
//! def ready() -> bool:
//!     return True
//!
//! def check(flag: bool):
//!     if ready or flag:  # `redundant-condition` on `ready`.
//!         print("ready")
//! ```
//!
//! The whole condition is also always truthy, but reporting the fixed truthiness of the outer
//! condition as well the fixed truthiness of its subexpressions would flag the same mistake
//! twice. To choose which expression to report, we therefore need to see the context of the
//! complete condition when checking subexpressions. To do this, we wait until the
//! [`TypeInferenceBuilder`] has inferred types for the whole condition before checking any
//! subexpression boolean tests within it. See [`TypeInferenceBuilder::check_condition_redundancy`]
//! for how a check of a smaller expression is postponed until that point.
//!
//! A boolean test can also occur inside an expression that is being passed to a function or
//! stored in a variable. For example, `not ready` below tests the truthiness of `ready` while
//! producing the argument to `consume`. The redundant-condition checker reports that test too,
//! even though there is no `if`, `while`, or `assert` statement.
//!
//! ```python
//! def ready() -> bool:
//!     return True
//!
//! def consume(flag: bool):
//!     print(flag)
//!
//! consume(not ready)  # `redundant-condition` on `ready`.
//! ```
//!
//! Note that while `redundant-condition` on a subexpression can suppress a
//! `redundant-condition-strict` warning on an outer expression, `truthiness-test-of-iterable`
//! can only suppress `truthiness-test-of-iterable` warnings on an outer expression. The same is
//! true for `truthiness-test-of-callable`.

use ruff_python_ast::{self as ast, ExprKind, StmtKind, Suite};
mod diagnostic;
mod exemptions;

use bitflags::bitflags;
use ruff_python_ast::{
    BoolOp, Expr, ExprUnaryOp, Number, Stmt, UnaryOp,
    helpers::any_over_expr,
    visitor::{Visitor, walk_expr},
};
use ruff_text_size::Ranged;
use ty_python_core::{Truthiness, expression::ExpressionContext, predicate::StatementCall};

use crate::{
    Db, ProgramEnvironment,
    lint::LintMetadata,
    reachability::is_non_terminal_call,
    types::{
        CallableTypes, KnownClass, KnownInstanceType, MemberLookupPolicy, Type, UnionType,
        constraints::ConstraintSetBuilder,
        diagnostic::{
            REDUNDANT_CONDITION, REDUNDANT_CONDITION_STRICT, TRUTHINESS_TEST_OF_CALLABLE,
            TRUTHINESS_TEST_OF_ITERABLE, TRUTHINESS_TEST_OF_NONE_UNION,
        },
        infer::TypeInferenceBuilder,
        typevar::TypeVarSet,
    },
};

use self::exemptions::RedundantConditionContext;

/// Classification of a boolean test.
///
/// This is used to determine which diagnostic rule would apply to the condition.
#[derive(Debug, PartialEq, Eq)]
enum ConditionKind<'db> {
    /// A condition whose value type is assignable to `int`, including `bool`.
    ///
    /// These tests commonly enforce runtime invariants, so they are only flagged by the
    /// opt-in `redundant-condition-strict` rule and are exempted entirely in `assert` tests.
    ///
    /// ```python
    /// def check(value: str):
    ///     if isinstance(value, str):  # Always true; flagged only by `redundant-condition-strict`.
    ///         print(value)
    ///     assert isinstance(value, str)  # Deliberate defensive check; exempted from both rules
    ///                                    # due to being in an `assert` test.
    /// ```
    Boolean,

    /// A condition whose outcome is fixed by short-circuit evaluation, despite the fact that its
    /// inferred value type does not have fixed truthiness. These conditions are only flagged by
    /// the opt-in `redundant-condition-strict` rule.
    ///
    /// ```python
    /// def check(value: object):
    ///     if value and False:  # Always false; strict rule.
    ///         print("unreachable")
    /// ```
    ShortCircuit,

    /// An always-truthy or always-falsy value test containing a walrus expression.
    ///
    /// In general, it is hard to know for sure whether an expression could have a side effect.
    /// Walrus expressions are an exception to this, however: they *always* have a side effect,
    /// and the user is probably only using a walrus expression specifically to get that side effect.
    /// Therefore, we only report a test under the opt-in `redundant-condition-strict` rule if any
    /// subexpression (even if that subexpression is in a nested scope, such as the body of a lambda
    /// expression or generator expression) is a walrus expression.
    ///
    /// ```python
    /// if value := (1, 2):  # Always truthy; only reported by `redundant-condition-strict`
    ///     print(value)
    /// ```
    ContainsWalrus,

    /// A value with fixed truthiness that does not require the strict rule.
    ///
    /// Unlike the above three categories, these tests are reported by the enabled-by-default
    /// `redundant-condition` rule.
    ///
    /// ```python
    /// def ready() -> bool:
    ///     return True
    ///
    /// if ready:  # The function object is always truthy; reported by `redundant-condition`.
    ///     print("ready")
    /// ```
    Value,

    /// A value that does not have a known truthiness,
    /// but is nonetheless suspicious in a boolean context because it is a subtype
    /// of `Iterable[object]` and a supertype of `GeneratorType[Never]`.
    Iterable,

    /// A value with ambiguous truthiness whose type is `Callable`, or a union in which
    /// every member is either a `Callable` type or another callable type known to be
    /// always truthy, such as a function or bound method.
    Callable(CallableTypes<'db>),

    /// A union whose `None` and non-`None` members can both be falsy.
    NoneUnion(UnionType<'db>),
}

impl ConditionKind<'_> {
    /// Return the rule responsible for reporting this category of redundant condition.
    const fn rule(&self) -> &'static LintMetadata {
        match self {
            Self::Value => &REDUNDANT_CONDITION,
            Self::NoneUnion(_) => &TRUTHINESS_TEST_OF_NONE_UNION,
            Self::Iterable => &TRUTHINESS_TEST_OF_ITERABLE,
            Self::Callable(_) => &TRUTHINESS_TEST_OF_CALLABLE,
            Self::Boolean | Self::ShortCircuit | Self::ContainsWalrus => {
                &REDUNDANT_CONDITION_STRICT
            }
        }
    }

    const fn is_boolean(&self) -> bool {
        matches!(self, Self::Boolean)
    }
}

/// An already-inferred boolean test.
///
/// The `evaluation` field records whether the expression is tested directly as a condition or
/// first evaluated as a value, as described by [`ExpressionContext`].
///
/// The truthiness of an `and`, `or`, or `not` expression is determined by its operands' truthiness,
/// so the checker visits those operands with the same evaluation context. For example, both
/// `enabled` and `value is not None` below are checked with [`ExpressionContext::Condition`],
/// like the complete `if` test:
///
/// ```python
/// def check(value: int, enabled: bool):
///     if enabled and value is not None:
///         print(value)
/// ```
///
/// The two branches of a conditional expression also inherit its evaluation context: whichever
/// branch is selected supplies the value whose truthiness is tested.
///
/// A truthiness test inside a call argument is checked separately from the truthiness of the
/// call's return value. For example:
///
/// ```python
/// def wrap(flag: bool) -> tuple[bool]:
///     return (flag,)
///
/// def check(value: int):
///     if wrap(not (value is None)):
///         print(value)
/// ```
///
/// Here, `not` tests `value is None` to produce the argument to `wrap`, so that operand is checked
/// with [`ExpressionContext::Value`]. The `if` tests the tuple returned by `wrap`, using
/// [`ExpressionContext::Condition`]. We call these "independent tests": reporting the
/// always-false comparison does not replace the diagnostic on the always-truthy tuple.
#[derive(Clone, Copy)]
struct BooleanTest<'ast, 'db> {
    expression: Expr<'ast>,
    value_type: Type<'db>,
    truthiness: Truthiness,
    evaluation: ExpressionContext,
}

impl BooleanTest<'_, '_> {
    /// Determine whether a redundant-condition diagnostic can also explain why some code is
    /// unreachable.
    ///
    /// The expression we warn about can be just one subexpression of an `if` condition, loop
    /// condition, `assert` test, or `match` guard. Before adding a secondary annotation to a
    /// diagnostic that warns that the always-truthy or always-falsy condition makes some other
    /// code unreachable, we check whether the truthiness of the particular (sub)expression
    /// the diagnostic is being emitted on is enough to determine the outcome of the entire
    /// enclosing condition.
    ///
    /// For example, we warn that `nonempty` is always truthy here:
    ///
    /// ```python
    /// nonempty = (1, 2)
    /// assert not nonempty
    /// print("unreachable")
    /// ```
    ///
    /// `nonempty` is only a subexpression of the overall `assert` test (`not nonempty`), but
    /// the overall test must also be false as a result of the subexpression being always truthy.
    /// This method therefore returns `AlwaysFalse`, allowing the diagnostic on `nonempty` to also
    /// point out that the `print` call below the assertion is unreachable.
    ///
    /// Similarly, in this example, knowing that `nonempty` is truthy tells us that the
    /// `if` body is always entered, whatever the value of `flag`:
    ///
    /// ```py
    /// nonempty = (1, 2)
    ///
    /// def _(flag: bool):
    ///     if nonempty or flag:
    ///         print("reachable")
    ///     else:
    ///         print("unreachable")
    /// ```
    ///
    /// In this situation, if the diagnostic is emitted on the `nonempty` subexpression, this method
    /// returns `AlwaysTrue` to indicate that the truthiness of this subexpression is sufficient to
    /// make the overall condition always-truthy, thus allowing us to note in the diagnostic that the
    /// `else` branch is unreachable.
    ///
    /// In this last example, however, whether we enter the body also depends on `flag`:
    ///
    /// ```py
    /// nonempty = (1, 2)
    ///
    /// def _(flag: bool):
    ///     if nonempty and flag:
    ///         print("reachable")
    ///     else:
    ///         print("unreachable")
    /// ```
    ///
    /// If a diagnostic is emitted on the `nonempty` subexpression, this method will return `Ambiguous`
    /// because the truthiness of `nonempty` does not settle the question of whether the overall
    /// condition will be always-truthy or always-falsy. This is true even if type inference has
    /// separately established that `flag` is always truthy: explaining why the `else` branch is
    /// unreachable would then require facts about both operands, so we should not attach that
    /// explanation to a diagnostic that only points to `nonempty`.
    ///
    /// To make this distinction, `truthiness_from_condition` evaluates `and`, `or`, and `not` using the
    /// known truthiness of `condition.expression`, but treats every other operand as potentially truthy
    /// or falsy.
    fn truthiness_implied_by(self, condition: &RedundantCondition<'_, '_>) -> Truthiness {
        fn truthiness_from_condition(
            expression: Expr<'_>,
            condition: &RedundantCondition<'_, '_>,
        ) -> Truthiness {
            if expression.range() == condition.expression.range() {
                return condition.truthiness;
            }

            match expression.classify() {
                ExprKind::BoolOp(expr_bool_op) => {
                    let op = expr_bool_op.op();
                    let values = expr_bool_op.values();
                    values
                        .iter()
                        .fold(Truthiness::from(op.is_and()), |result, value| match op {
                            BoolOp::Or => {
                                result.or_else(|| truthiness_from_condition(value, condition))
                            }
                            BoolOp::And => {
                                result.and_then(|| truthiness_from_condition(value, condition))
                            }
                        })
                }
                ExprKind::UnaryOp(expr_unary_op) if expr_unary_op.op() == UnaryOp::Not => {
                    let operand = expr_unary_op.operand();
                    truthiness_from_condition(operand, condition).negate()
                }
                _ => Truthiness::Ambiguous,
            }
        }

        let truthiness = self.truthiness;
        if truthiness.is_ambiguous() || truthiness.is_uninhabited() {
            return Truthiness::Ambiguous;
        }

        if truthiness_from_condition(self.expression, condition) == truthiness {
            truthiness
        } else {
            Truthiness::Ambiguous
        }
    }
}

/// A classified boolean test and the rule category needed to report it.
///
/// A test is classified before its context is considered, so this struct represents a diagnostic
/// candidate rather than a guarantee that a diagnostic will be emitted.
///
/// The value type is retained for diagnostic messages. The `truthiness` field records what can be
/// inferred about the test's outcome, which can depend on short-circuit evaluation as well as the
/// value type (see the doc-comment for [`ExpressionContext`] for more details). It remains
/// ambiguous for suspicious `Callable` and `Iterable` tests.
#[derive(Debug)]
struct RedundantCondition<'ast, 'db> {
    expression: Expr<'ast>,
    value_type: Type<'db>,
    truthiness: Truthiness,
    kind: ConditionKind<'db>,
}

/// Determination of whether diagnostics for [`ConditionKind::Boolean`] and
/// [`ConditionKind::ShortCircuit`] should be reported on subexpressions of a compound
/// condition, or should instead be only reported on the outer expression.
///
/// Other condition kinds are unaffected by this preference, including
/// [`ConditionKind::ContainsWalrus`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum BooleanDiagnosticPreference {
    /// No enclosing condition has fixed truthiness, so this test can be reported individually.
    CurrentCondition,

    /// A condition containing this test has fixed truthiness. Diagnostics for
    /// [`ConditionKind::Boolean`] and [`ConditionKind::ShortCircuit`] should be suppressed
    /// for this subexpression.
    EnclosingCondition,
}

bitflags! {
    /// Biset representing the rules on an outer expression that can be suppressed by a diagnostic
    /// on an inner subexpression.
    #[derive(Clone, Copy, Debug)]
    struct ConditionCheckResult: u8 {
        /// A fixed-truthiness operand takes precedence over the entire enclosing test.
        const SUPPRESS_ALL = 1 << 0;

        /// A suspicious `Callable` operand suppresses only an enclosing callable diagnostic.
        const SUPPRESS_CALLABLE = 1 << 1;

        /// A suspicious `Iterable` operand suppresses only an enclosing iterable diagnostic.
        const SUPPRESS_ITERABLE = 1 << 2;

        /// A suspicious `None` union operand suppresses only an enclosing `None` union diagnostic.
        const SUPPRESS_NONE_UNION = 1 << 3;
    }
}

impl ConditionCheckResult {
    const fn suppresses(self, enclosing: Self) -> bool {
        self.contains(Self::SUPPRESS_ALL) || self.intersects(enclosing)
    }
}

impl<'db> TypeInferenceBuilder<'db, '_> {
    /// Whether we should check for redundant conditions in the current inference context.
    ///
    /// We skip the checks if:
    ///
    /// - It's a third-party file
    /// - It's a stub file
    /// - We're inside a string annotation. Its expressions are absent from the semantic index,
    ///   so we cannot group nested tests to avoid duplicate diagnostics.
    /// - None of the relevant rules are enabled in the user's configuration
    fn should_check_redundant_conditions(&self) -> bool {
        static RELEVANT_RULES: &[&LintMetadata] = &[
            &REDUNDANT_CONDITION,
            &REDUNDANT_CONDITION_STRICT,
            &TRUTHINESS_TEST_OF_CALLABLE,
            &TRUTHINESS_TEST_OF_ITERABLE,
            &TRUTHINESS_TEST_OF_NONE_UNION,
        ];

        !self.in_string_annotation()
            && self.context.should_check_file()
            && !self.file().is_stub(self.db())
            && RELEVANT_RULES
                .iter()
                .any(|rule| self.context.is_lint_enabled(rule))
    }

    /// Check a condition, for which types have already been inferred, to see if it is redundant.
    /// Report a diagnostic if so.
    ///
    /// If `test` is part of a larger expression that Python also tests for truthiness, we
    /// short-circuit without reporting anything. The call that checks the largest such
    /// expression in this scope will check the smaller tests within it. We call that largest
    /// expression the "outermost boolean test".
    ///
    /// For example, `not ready or flag` below is the outermost boolean test: it is the whole
    /// expression tested by `if`. The test of `ready` performed by `not` is a nested test because
    /// it occurs inside that expression. The whole expression is a compound condition because
    /// it combines tests using `not` and `or`:
    ///
    /// ```python
    /// def ready() -> bool:
    ///     return True
    ///
    /// def check(flag: bool):
    ///     if not ready or flag:
    ///         print("ready")
    /// ```
    ///
    /// Checking the complete condition lets us report that `ready` is an always-truthy function
    /// object, without also reporting a duplicate diagnostic regarding the fact that `not ready` is
    /// always false.
    ///
    /// Tests in a different scope, such as a lambda body, are checked when that scope is inferred.
    pub(super) fn check_condition_redundancy(&self, test: Expr<'_>, test_type: Type<'db>) {
        if !self.should_check_redundant_conditions() {
            return;
        }

        if !self.index.is_boolean_test_root(test) {
            return;
        }

        let truthiness = self.expression_truthiness(test, ExpressionContext::Condition);

        for condition in self.redundant_conditions(
            BooleanTest {
                expression: test,
                value_type: test_type,
                truthiness,
                evaluation: ExpressionContext::Condition,
            },
            RedundantConditionContext::Standalone,
        ) {
            self.report_redundant_condition(&condition);
        }
    }

    /// Check whether a `not` expression used as a value contains a redundant boolean test.
    /// Report a diagnostic if so.
    ///
    /// For example, `result = not func` will be reported if `func` is an always-truthy function object.
    ///
    /// If the `not` expression is nested inside another boolean test, we leave the diagnostic to
    /// the call that checks the complete condition. For example, the `if` condition below reports
    /// the test of `ready`, so this method does not report it separately while inferring `not ready`:
    ///
    /// ```python
    /// def ready() -> bool:
    ///     return True
    ///
    /// if not ready:  # One `redundant-condition` diagnostic on `ready`.
    ///     print("unreachable")
    /// ```
    pub(super) fn check_negation_redundancy(&self, unary: ExprUnaryOp<'_>) {
        if !self.should_check_redundant_conditions() {
            return;
        }

        // Avoid duplicate diagnostics if we're visiting a nested boolean test.
        if !self.index.is_boolean_test_root(unary.operand()) {
            return;
        }

        for condition in self.redundant_conditions(
            self.boolean_test(unary.operand(), ExpressionContext::Value),
            RedundantConditionContext::Standalone,
        ) {
            self.report_redundant_condition(&condition);
        }
    }

    /// Sweep over an entire suite of statements to examine if any direct `if`, `elif`, `assert`,
    /// or `while` conditions or `match` guards in that suite are redundant.
    ///
    /// We suppress conditions in [`ConditionKind::Boolean`] and [`ConditionKind::ShortCircuit`] when
    /// the code they make unreachable is a "defensive exit". See the doc-comment for
    /// [`RedundantConditionContext::DefensiveExit`] for more details.
    ///
    /// All types in the suite must already be inferred before this method is called. This is so we
    /// can recognize terminal statements from their types, including calls returning `Never` and
    /// `return NotImplemented` statements. Reachability annotations can also require types from
    /// patterns and guards in later `match` cases.
    ///
    /// ## Assertions
    ///
    /// Assertions commonly check runtime invariants, so tests classified as
    /// [`ConditionKind::Boolean`] or [`ConditionKind::ShortCircuit`] are exempt. This applies to
    /// both complete assertion tests and their subexpressions:
    ///
    /// ```python
    /// from typing import Literal
    ///
    /// def check(value: str, count: Literal[1]):
    ///     assert isinstance(value, str)  # Always true, but exempt from both rules: a boolean assertion.
    ///     assert count  # Always truthy, but exempt from both rules: an integer assertion.
    /// ```
    ///
    /// Other assertions can still indicate a mistake. For example, asserting a function object
    /// rather than calling it does not check the function's return value:
    ///
    /// ```python
    /// def ready() -> bool:
    ///     return True
    ///
    /// assert ready  # `redundant-condition`: the function object is always truthy.
    /// ```
    ///
    /// Always-falsy values are also eligible for the ordinary rule: `assert value` is reported
    /// when `value: None`, although a literal `assert None` is exempt. Tests classified as
    /// [`ConditionKind::ContainsWalrus`], such as `assert (value := "foo")`, remain eligible for
    /// `redundant-condition-strict`.
    pub(super) fn check_suite_for_redundant_conditions(&self, suite: Suite<'_>) {
        // Only resolve lint settings and enclosing decorators for suites with conditions.
        let enabled = std::cell::LazyCell::new(|| self.should_check_redundant_conditions());
        for (i, statement) in suite.iter().enumerate() {
            match statement.classify() {
                StmtKind::If(if_stmt) => {
                    if !*enabled {
                        return;
                    }
                    let test = if_stmt.test();
                    let body = if_stmt.body();
                    let elif_else_clauses = if_stmt.elif_else_clauses();

                    let branches = std::iter::once((test, body)).chain(
                        elif_else_clauses
                            .iter()
                            .map_while(|clause| Some((clause.test()?, clause.body()))),
                    );

                    for (branch_index, (test, body)) in branches.enumerate() {
                        let following_clauses = elif_else_clauses.slice(branch_index..);

                        let context = RedundantConditionContext::for_if_statement(
                            self,
                            body,
                            following_clauses,
                            suite.slice(i + 1..),
                        );

                        let boolean_test = self.boolean_test(test, ExpressionContext::Condition);
                        for condition in self.redundant_conditions(boolean_test, context) {
                            if let Some(mut diagnostic) =
                                self.report_redundant_condition(&condition)
                            {
                                // An operand's truthiness can differ from the full condition's,
                                // so use the latter to determine which branch is unreachable.
                                self.add_secondary_annotations_for_redundant_if_or_elif(
                                    &condition,
                                    &mut diagnostic,
                                    boolean_test.truthiness_implied_by(&condition),
                                    if_stmt,
                                    branch_index,
                                    suite.slice(i + 1..),
                                );
                            }
                        }
                    }
                }
                StmtKind::Assert(assert_statement) => {
                    if !*enabled {
                        return;
                    }
                    let boolean_test =
                        self.boolean_test(assert_statement.test(), ExpressionContext::Condition);
                    for condition in self
                        .redundant_conditions(boolean_test, RedundantConditionContext::Assertion)
                    {
                        if let Some(mut diagnostic) = self.report_redundant_condition(&condition) {
                            self.add_secondary_annotations_for_redundant_assert(
                                &mut diagnostic,
                                boolean_test.truthiness_implied_by(&condition),
                                suite.slice(i + 1..),
                            );
                        }
                    }
                }
                StmtKind::While(while_statement) => {
                    if !*enabled {
                        return;
                    }
                    let boolean_test =
                        self.boolean_test(while_statement.test(), ExpressionContext::Condition);
                    for condition in self
                        .redundant_conditions(boolean_test, RedundantConditionContext::Standalone)
                    {
                        if let Some(mut diagnostic) = self.report_redundant_condition(&condition) {
                            self.add_secondary_annotations_for_redundant_while(
                                &mut diagnostic,
                                boolean_test.truthiness_implied_by(&condition),
                                while_statement,
                                suite.slice(i + 1..),
                            );
                        }
                    }
                }
                StmtKind::Match(match_statement) => {
                    if !*enabled {
                        return;
                    }
                    for (case_index, case) in match_statement.cases().iter().enumerate() {
                        let Some(guard) = case.guard() else {
                            continue;
                        };

                        let boolean_test = self.boolean_test(guard, ExpressionContext::Condition);
                        for condition in self.redundant_conditions(
                            boolean_test,
                            RedundantConditionContext::Standalone,
                        ) {
                            if let Some(mut diagnostic) =
                                self.report_redundant_condition(&condition)
                            {
                                self.add_secondary_annotations_for_redundant_match(
                                    &mut diagnostic,
                                    boolean_test.truthiness_implied_by(&condition),
                                    case,
                                    match_statement.cases().slice(case_index + 1..),
                                );
                            }
                        }
                    }
                }
                _ => continue,
            }
        }
    }

    /// Classify a condition using its inferred type and truthiness.
    ///
    /// We return `Some` if the condition is always truthy, always falsy, or otherwise suspicious
    /// in a boolean context due to it being a `Callable` or `Iterable` type, or a union containing
    /// both `None` and other potentially falsy values. Exemptions are made for literal boolean,
    /// integer, and `None` expressions: although these can always be determined to be either always
    /// truthy or always falsy, a condition written as `True`, `False`, `1`, `0`, or `None` is almost
    /// certainly deliberate. A variable with an inferred literal type is still classified, however,
    /// because its truthiness may be less obvious to the author:
    ///
    /// ```python
    /// from typing import Literal, Callable, Iterable
    ///
    /// def check(
    ///     flag: bool,
    ///     known: Literal[True],
    ///     callback: Callable[[], bool],
    ///     items: Iterable[int],
    ///     limit: int | None,
    /// ):
    ///     if flag:      # No classification: ambiguous truthiness without a suspicious type.
    ///         pass
    ///
    ///     if True:      # No classification: a literal boolean expression.
    ///         pass
    ///
    ///     if 1:         # No classification: a literal integer expression.
    ///         pass
    ///
    ///     if known:     # `ConditionKind::Boolean`: the value type is boolean.
    ///         pass
    ///
    ///     if callback:  # `ConditionKind::Callable`: ambiguous truthiness.
    ///         pass
    ///
    ///     if items:     # `ConditionKind::Iterable`: ambiguous truthiness.
    ///         pass
    ///
    ///     if limit:     # `ConditionKind::NoneUnion`: `None` and `0` are both falsy.
    ///         pass
    /// ```
    fn classify_redundant_condition<'expr>(
        &self,
        test: BooleanTest<'expr, 'db>,
    ) -> Option<RedundantCondition<'expr, 'db>> {
        let BooleanTest {
            expression,
            value_type,
            truthiness,
            ..
        } = test;
        if truthiness.is_uninhabited() {
            return None;
        }

        if matches!(
            expression.fields(),
            ast::ExprFields::BooleanLiteral(_)
                | ast::ExprFields::NoneLiteral(_)
                | ast::ExprFields::NumberLiteral(ast::ExprNumberLiteralFields {
                    value: Number::Int(_),
                    ..
                })
        ) {
            // Literal flags such as `if False` and `while 1` are almost certainly deliberate.
            // `assert None` also comes up a weird amount in certain ecosystem projects, too!
            return None;
        }

        let db = self.db();
        let env = self.program_environment();

        let kind = if truthiness.is_ambiguous() {
            let expanded_type = ExpandedType::new(db, env, value_type);

            if let Some(union) =
                self.truthiness_test_of_none_union_candidate(expression, expanded_type)
            {
                ConditionKind::NoneUnion(union)
            } else if let Some(callables) =
                self.truthiness_test_of_callable_candidate(expanded_type)
            {
                ConditionKind::Callable(callables)
            } else if self.is_truthiness_test_of_iterable_candidate(value_type) {
                ConditionKind::Iterable
            } else {
                return None;
            }
        } else if value_type.is_assignable_to(db, env, KnownClass::Int.to_instance(db, env)) {
            ConditionKind::Boolean
        } else if value_type.bool(db, env).is_ambiguous() {
            ConditionKind::ShortCircuit
        } else if any_over_expr(expression, ruff_python_ast::Expr::is_named_expr) {
            // Include deferred bodies: a surrounding call may execute a lambda or generator.
            ConditionKind::ContainsWalrus
        } else {
            ConditionKind::Value
        };

        Some(RedundantCondition {
            expression,
            value_type,
            truthiness,
            kind,
        })
    }

    /// Return the union corresponding to `expanded_type` if this test is eligible
    /// for `truthiness-test-of-none-union`.
    fn truthiness_test_of_none_union_candidate(
        &self,
        expression: Expr<'_>,
        expanded_type: ExpandedType<'db>,
    ) -> Option<UnionType<'db>> {
        // Only check types that are unions with `None`:
        let union = expanded_type.as_union()?;
        if !self.context.is_lint_enabled(&TRUTHINESS_TEST_OF_NONE_UNION) {
            return None;
        }

        let db = self.db();
        let env = self.program_environment();

        let elements = union.elements(db);
        if !elements.iter().any(|element| element.is_none(db)) {
            return None;
        }

        // Check if one of the non-`None` elements of the union may be falsy.
        // Dynamic types can materialize to always-truthy types. Excluding them respects
        // the gradual guarantee: replacing an always-truthy union element with `Any`
        // or `Unknown` should not introduce a diagnostic.
        if !elements.iter().any(|element| {
            if element.is_none(db)
                || element.is_dynamic()
                || !element
                    .try_bool(db, env)
                    .is_ok_and(Truthiness::may_be_false)
            {
                return false;
            }

            // Non-final classes without a `__bool__` or `__len__` method have ambiguous
            // truthiness in the `try_bool` check above, since their truthiness *could* be
            // affected by a subclass defining one of these methods.
            // However, for this particular diagnostic, we want to assume that classes
            // without these methods are always truthy. If we don't do that, we would flag
            // all Boolean checks on types like `MyClass | None`, based on the assumption
            // that there *might* be a subclass affecting truthiness. This would lead to
            // too many false positives, so we make a conservative choice here.
            ["__bool__", "__len__"].iter().any(|name| {
                !element
                    .member_lookup_with_policy(
                        db,
                        env,
                        name,
                        MemberLookupPolicy::NO_INSTANCE_FALLBACK,
                    )
                    .place
                    .is_undefined()
            })
        }) {
            return None;
        }

        // A compound expression can combine `None` and other falsy values from unrelated
        // operands, as in `enabled and match` with `match: Match[str] | None`. Require a
        // value-producing operand to qualify independently, including through assignments.
        // The shared condition traversal prefers operand diagnostics where possible.
        let is_candidate = |operand: Expr<'_>| {
            self.truthiness_test_of_none_union_candidate(
                operand,
                ExpandedType::new(db, env, self.expression_type(operand)),
            )
            .is_some()
        };

        let has_suspicious_operand = match expression.classify() {
            ExprKind::BoolOp(expr_bool_op) => {
                let values = expr_bool_op.values();

                values.iter().any(is_candidate)
            }
            ExprKind::If(expr_if) => {
                let body = expr_if.body();
                let orelse = expr_if.orelse();

                is_candidate(body) || is_candidate(orelse)
            }
            ExprKind::Named(expr_named) => {
                let value = expr_named.value();
                is_candidate(value)
            }
            _ => true,
        };
        has_suspicious_operand.then_some(union)
    }

    fn truthiness_test_of_callable_candidate(
        &self,
        expanded_type: ExpandedType<'db>,
    ) -> Option<CallableTypes<'db>> {
        let db = self.db();
        let env = self.program_environment();

        match *expanded_type {
            Type::Callable(callable) => Some(CallableTypes::one(callable)),
            Type::Union(union) => {
                let mut emit_diagnostic = true;
                let union_elements = union.elements(db);
                let mut callable_elements = Vec::with_capacity(union_elements.len());
                for element in union_elements {
                    if let Type::Callable(callable) = element {
                        callable_elements.push(*callable);
                    } else if element.bool(db, env).is_always_true()
                        && let Some(callables) = element.try_upcast_to_callable(db, env)
                    {
                        callable_elements.extend(&callables);
                    } else {
                        emit_diagnostic = false;
                        break;
                    }
                }
                if emit_diagnostic {
                    Some(CallableTypes::from_elements(callable_elements))
                } else {
                    None
                }
            }
            _ => None,
        }
    }

    fn is_truthiness_test_of_iterable_candidate(&self, value_type: Type<'db>) -> bool {
        /// The bottom specialization for `GeneratorType`
        static BOTTOM_SPEC: &[Type] = &[Type::Never, Type::object(), Type::Never];

        /// The top specialization for `Iterable`
        static TOP_SPEC: &[Type] = &[Type::object()];

        /// Fast path for conditions with ambiguous truthiness,
        /// so that we do not have to materialize `GeneratorType` specializations
        /// for common cases such as `bool`, `TypeIs` and `TypeGuard` conditions, etc.
        fn cannot_satisfy_iterable_check<'db>(db: &'db dyn Db, ty: Type<'db>) -> bool {
            match ty {
                Type::NominalInstance(_)
                | Type::TypeGuard(_)
                | Type::TypeIs(_)
                | Type::Dynamic(_)
                | Type::LiteralValue(_) => true,
                Type::Intersection(intersection) => intersection
                    .positive(db)
                    .iter()
                    .any(|&item| cannot_satisfy_iterable_check(db, item)),
                Type::Union(union) => union
                    .elements(db)
                    .iter()
                    .all(|&item| cannot_satisfy_iterable_check(db, item)),
                _ => false,
            }
        }

        let db = self.db();
        let env = self.program_environment();

        if cannot_satisfy_iterable_check(db, value_type) {
            return false;
        }

        let builder = ConstraintSetBuilder::new();
        let build = builder.unlimited();

        let generator = KnownClass::GeneratorType.to_specialized_instance(db, env, BOTTOM_SPEC);

        let check = |source: Type<'db>, target: Type<'db>| {
            source.when_subtype_of(db, env, target, build, TypeVarSet::None)
        };

        check(generator, value_type)
            .and(db, build, || {
                let iterable = KnownClass::Iterable.to_specialized_instance(db, env, TOP_SPEC);
                check(value_type, iterable)
            })
            .is_always_satisfied(db, env, TypeVarSet::None)
    }

    /// Read an already-inferred expression's type and truthiness using the requested
    /// [`ExpressionContext`]. Return a [`BooleanTest`] instance.
    ///
    /// Use short-circuit evaluation when the expression is tested directly as a condition.
    /// Otherwise, determine truthiness from its inferred value type.
    ///
    /// See the [`ExpressionContext`] doc-comment for more details.
    fn boolean_test<'expr>(
        &self,
        expression: Expr<'expr>,
        evaluation: ExpressionContext,
    ) -> BooleanTest<'expr, 'db> {
        let value_type = self.expression_type(expression);
        let truthiness = self.expression_truthiness(expression, evaluation);
        BooleanTest {
            expression,
            value_type,
            truthiness,
            evaluation,
        }
    }

    /// Check `test` and its operands for redundancy, returning the conditions to report.
    ///
    /// The operands of `and`, `or`, and `not`, and the branches of conditional expressions,
    /// are examined before deciding whether to report the expression containing them.
    /// This ensures that the same mistake is not reported twice.
    ///
    /// Callers construct diagnostics for the selected conditions using the [`diagnostic`] module,
    /// and can add secondary annotations using the surrounding statement context.
    ///
    /// Independent tests within subexpressions are included in the same result.
    ///
    /// When an operand and the complete condition both have fixed truthiness, we select one
    /// diagnostic for the mistake. Suspicious `Callable` and `Iterable` operands can instead be
    /// reported alongside a complete condition with fixed truthiness. If the complete condition
    /// has ambiguous truthiness, subexpressions with fixed truthiness can be reported individually:
    ///
    /// ```python
    /// def check(value: int, flag: bool):
    ///     if flag and value is not None:                    # Report `value is not None`.
    ///         print(value)
    ///     if isinstance(value, int) and value is not None:  # Report the complete condition.
    ///         print(value)
    /// ```
    #[must_use]
    fn redundant_conditions<'ast>(
        &self,
        test: BooleanTest<'ast, 'db>,
        condition_context: RedundantConditionContext,
    ) -> Vec<RedundantCondition<'ast, 'db>> {
        let mut conditions = Vec::new();
        self.check_boolean_test(
            test,
            condition_context,
            BooleanDiagnosticPreference::CurrentCondition,
            &mut conditions,
        );
        conditions
    }

    /// Check `test` and the boolean tests contributing to its outcome.
    ///
    /// Diagnostic selection follows these rules:
    ///
    /// - Within a condition with fixed truthiness, boolean and short-circuit operands are not
    ///   reported. The enclosing condition represents their redundancy, even if its diagnostic
    ///   is exempt or ignored.
    /// - Other operands with fixed truthiness, such as uncalled functions, take precedence over
    ///   their enclosing conditions because they identify the likely mistake more directly.
    /// - Suspicious `Callable` and `Iterable` operands suppress only their own rule on enclosing
    ///   expressions, leaving the other suspicious rule and fixed-truthiness rules eligible.
    ///
    /// The first rule is decided before visiting operands, since the whole condition's truthiness
    /// is already known. The others are decided after visiting them, using [`ConditionCheckResult`].
    ///
    /// A fixed-truthiness operand can suppress a diagnostic on the enclosing expression. For
    /// example, the code below receives a diagnostic on `ready` because the function object is
    /// always truthy. It does not also receive a diagnostic saying that `not ready` is always false:
    ///
    /// ```python
    /// def ready() -> bool:
    ///     return True
    ///
    /// if not ready:  # `redundant-condition` on `ready`.
    ///     print("unreachable")
    /// ```
    ///
    /// Checking `ready` returns [`ConditionCheckResult::SUPPRESS_ALL`], so the call checking
    /// `not ready` does not report a diagnostic on the larger expression. A suspicious `Callable`
    /// or `Iterable` test instead suppresses only the same rule on enclosing expressions.
    ///
    /// Conditions selected for reporting are appended to `conditions` in traversal order.
    fn check_boolean_test<'ast>(
        &self,
        test: BooleanTest<'ast, 'db>,
        condition_context: RedundantConditionContext,
        preference: BooleanDiagnosticPreference,
        conditions: &mut Vec<RedundantCondition<'ast, 'db>>,
    ) -> ConditionCheckResult {
        let operand_preference =
            if test.truthiness.is_ambiguous() || test.truthiness.is_uninhabited() {
                preference
            } else {
                BooleanDiagnosticPreference::EnclosingCondition
            };

        let mut operand_result = ConditionCheckResult::empty();

        let mut check_operand = |expression: Expr<'ast>, context, conditions: &mut Vec<_>| {
            let result = self.check_boolean_test(
                self.boolean_test(expression, test.evaluation),
                context,
                operand_preference,
                conditions,
            );
            operand_result |= result;
        };

        match test.expression.classify() {
            ExprKind::BoolOp(expr_bool_op) => {
                let values = expr_bool_op.values();

                // Include the final operand: `if flag and func` tests `func` when `flag` is true.
                for value in values {
                    check_operand(value, condition_context, conditions);
                }
            }

            ExprKind::UnaryOp(expr_unary_op) if expr_unary_op.op() == UnaryOp::Not => {
                let operand = expr_unary_op.operand();

                check_operand(operand, condition_context.negated(), conditions);
            }

            ExprKind::If(expr_if) => {
                let test = expr_if.test();
                let body = expr_if.body();
                let orelse = expr_if.orelse();

                // This test chooses a branch independently of the enclosing truthiness check.
                // The selected branch supplies the value tested by the enclosing condition.
                self.check_boolean_test(
                    self.boolean_test(test, ExpressionContext::Condition),
                    condition_context.nested_test(),
                    BooleanDiagnosticPreference::CurrentCondition,
                    conditions,
                );

                for branch in [body, orelse] {
                    check_operand(branch, condition_context, conditions);
                }
            }

            _ => self.check_nested_conditions(
                test.expression,
                condition_context.nested_test(),
                conditions,
            ),
        }

        if operand_result.contains(ConditionCheckResult::SUPPRESS_ALL) {
            return operand_result;
        }

        if matches!(
            test.value_type,
            Type::KnownInstance(KnownInstanceType::ConstraintSet(_))
        ) {
            // Boolean tests against `ty_extensions._internal.ConstraintSet` are (hopefully)
            // only going to occur in the context of our test suite, and it's very annoying
            // if we report them as redundant.
            return ConditionCheckResult::SUPPRESS_ALL;
        }

        let Some(condition) = self.classify_redundant_condition(test) else {
            return operand_result;
        };

        if preference == BooleanDiagnosticPreference::EnclosingCondition
            && matches!(
                &condition.kind,
                ConditionKind::Boolean | ConditionKind::ShortCircuit
            )
        {
            return operand_result;
        }

        // An unreachable operand can retain a literal type, as in `False and "yes"`.
        // Its diagnostic would be discarded, so it must not suppress the enclosing condition.
        // Only scan reachability here if an enclosing condition could be reported. Otherwise,
        // diagnostic emission checks reachability after checking whether the rule is enabled.
        if preference == BooleanDiagnosticPreference::EnclosingCondition
            && !self
                .context
                .is_range_reachable(condition.expression.range())
        {
            return operand_result;
        }

        let result = match &condition.kind {
            ConditionKind::Callable(_) => ConditionCheckResult::SUPPRESS_CALLABLE,
            ConditionKind::Iterable => ConditionCheckResult::SUPPRESS_ITERABLE,
            ConditionKind::NoneUnion(_) => ConditionCheckResult::SUPPRESS_NONE_UNION,
            ConditionKind::Boolean
            | ConditionKind::ContainsWalrus
            | ConditionKind::ShortCircuit
            | ConditionKind::Value => ConditionCheckResult::SUPPRESS_ALL,
        };

        if operand_result.suppresses(result) {
            return operand_result;
        }

        let rule = condition.kind.rule();
        if self.context.is_lint_enabled(rule) && !condition_context.exempts(self, &condition) {
            conditions.push(condition);
        }

        operand_result | result
    }

    /// Find and check boolean tests within subexpressions of `test`. This includes tests inside
    /// call arguments and collection elements.
    ///
    /// A `not` expression or conditional expression can test truthiness while producing a value
    /// that is passed to a function. That test is checked separately from any test of the call's
    /// return value.
    ///
    /// For example, the following code has two mistakes: `not ready` tests an always-truthy
    /// function object, and the `if` tests a call that always returns a nonempty tuple.
    /// Two diagnostics are therefore reported on the code: one for `ready`, and one for
    /// `consume(not ready)`:
    ///
    /// ```python
    /// def ready() -> bool:
    ///     return True
    ///
    /// def consume(flag: bool) -> tuple[int]:
    ///     return (1,)
    ///
    /// if consume(not ready):
    ///     print("ready")
    /// ```
    ///
    /// We use the [`SubexpressionChecker`] visitor to find subexpression tests in the current
    /// scope. Reporting them does not suppress a diagnostic on `test` itself, since that
    /// would hide the second mistake in the above example.
    fn check_nested_conditions<'ast>(
        &self,
        test: Expr<'ast>,
        condition_context: RedundantConditionContext,
        conditions: &mut Vec<RedundantCondition<'ast, 'db>>,
    ) {
        let mut visitor = SubexpressionChecker {
            builder: self,
            condition_context,
            conditions,
        };
        visitor.visit_expr(test);
    }
}

/// An AST visitor for boolean tests that exist as subexpressions of an outer expression being
/// checked by [`TypeInferenceBuilder::check_boolean_test`].
///
/// The visitor passes each `not` operand and each conditional expression's `if` test to the
/// redundant-condition checker. These tests can occur in call arguments or collection elements, as
/// illustrated by [`TypeInferenceBuilder::check_nested_conditions`]. They are checked separately
/// from the truthiness of the containing call or collection.
///
/// The visitor stays within the current inference scope. Lambda bodies and comprehension scopes
/// are checked in a separate pass of the [`TypeInferenceBuilder`].
struct SubexpressionChecker<'a, 'ast, 'db> {
    builder: &'a TypeInferenceBuilder<'db, 'a>,
    condition_context: RedundantConditionContext,
    conditions: &'a mut Vec<RedundantCondition<'ast, 'db>>,
}

impl<'ast> Visitor<'ast> for SubexpressionChecker<'_, 'ast, '_> {
    fn visit_expr(&mut self, expression: Expr<'ast>) {
        let builder = self.builder;

        // Lambda bodies and comprehension scopes have their own inference and test owners.
        if builder.index.try_expression_scope_id(&expression)
            != Some(builder.scope().file_scope_id(builder.db()))
        {
            return;
        }

        if builder.try_expression_type(expression).is_none() {
            return;
        }

        match expression.classify() {
            ExprKind::UnaryOp(expr_unary_op) if expr_unary_op.op() == UnaryOp::Not => {
                let operand = expr_unary_op.operand();

                builder.check_boolean_test(
                    builder.boolean_test(operand, ExpressionContext::Value),
                    self.condition_context,
                    BooleanDiagnosticPreference::CurrentCondition,
                    self.conditions,
                );
            }

            ExprKind::If(expr_if) => {
                let test = expr_if.test();
                let body = expr_if.body();
                let orelse = expr_if.orelse();

                builder.check_boolean_test(
                    builder.boolean_test(test, ExpressionContext::Condition),
                    self.condition_context,
                    BooleanDiagnosticPreference::CurrentCondition,
                    self.conditions,
                );
                self.visit_expr(body);
                self.visit_expr(orelse);
            }

            kind => walk_expr(self, kind),
        }
    }
}

/// Which exits are accepted when checking the final statement of a suite.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum SuiteExitKind {
    /// Accept any return, break, or continue statement, as well as defensive exits.
    Any,
    /// Only accept exits that can indicate a defensive runtime check.
    Defensive,
}

/// Return `true` if `suite` ends in an exit recognized by the redundant-condition heuristic.
///
/// Both kinds of exit accept the following final statements:
/// - a `raise` statement
/// - a potentially failing assertion
/// - a call returning `Never`, including an awaited call
/// - or a nested `if` statement with an explicit `else` where every branch of the
///   `if`/`elif`/`else` ends in a recognized exit of the requested kind.
///
/// [`SuiteExitKind::Any`] also accepts every `return`, `break`, and `continue` statement, while
/// [`SuiteExitKind::Defensive`] only accepts `return NotImplemented`.
///
/// Potentially failing assertions count as exits even when they might succeed. This heuristic
/// prioritises avoiding false positives on intentional runtime checks.
fn suite_ends_with_exit(
    builder: &TypeInferenceBuilder<'_, '_>,
    suite: Suite<'_>,
    kind: SuiteExitKind,
) -> bool {
    let db = builder.db();
    let env = builder.program_environment();

    suite
        .iter()
        .rev()
        .find(|stmt| !is_trivial_statement(*stmt))
        .is_some_and(|stmt| match stmt.classify() {
            StmtKind::Raise(_) => true,
            StmtKind::Break(_) | StmtKind::Continue(_) => kind == SuiteExitKind::Any,
            StmtKind::Assert(stmt_assert) => {
                let test = stmt_assert.test();
                !builder
                    .expression_truthiness(test, ExpressionContext::Condition)
                    .is_always_true()
            }
            StmtKind::Expr(stmt_expr)
                if let Some(StatementCall { call, is_await }) =
                    StatementCall::from_expression(stmt_expr.value()) =>
            {
                let value = stmt_expr.value();

                let callable_type = builder.expression_type(call.func());
                // In a statically unreachable branch, even an ordinary callable can have type
                // `Never`. Preserve the exemption in that case to avoid false positives on
                // defensive checks made unreachable by type annotations.
                callable_type.is_never()
                    || is_non_terminal_call(db, env, callable_type, is_await, || {
                        builder.expression_type(value)
                    })
                    .is_always_false()
            }
            StmtKind::Return(stmt_return) => {
                let value = stmt_return.value();
                match kind {
                    SuiteExitKind::Any => true,
                    SuiteExitKind::Defensive => value.is_some_and(|expr| {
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
                }
            }
            StmtKind::If(stmt_if) => {
                let body = stmt_if.body();
                let elif_else_clauses = stmt_if.elif_else_clauses();

                elif_else_clauses
                    .last()
                    .is_some_and(|last_clause| last_clause.test().is_none())
                    && suite_ends_with_exit(builder, body, kind)
                    && elif_else_clauses
                        .iter()
                        .all(|clause| suite_ends_with_exit(builder, clause.body(), kind))
            }
            _ => false,
        })
}

/// Return `true` if `stmt` is a "trivial statement"
/// that has no effect nor side effect at runtime.
///
/// Statements considered trivial are `pass`, `...`, and string-literal statements.
fn is_trivial_statement(stmt: Stmt<'_>) -> bool {
    match stmt.classify() {
        StmtKind::Pass(_) => true,
        StmtKind::Expr(stmt_expr) => {
            let value = stmt_expr.value();
            matches!(
                value.classify(),
                ExprKind::StringLiteral(_) | ExprKind::EllipsisLiteral(_)
            )
        }
        _ => false,
    }
}

/// A type with outermost aliases resolved and aliases exposing top-level union elements expanded.
///
/// Aliases nested inside non-union types remain unexpanded.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct ExpandedType<'db>(Type<'db>);

impl<'db> ExpandedType<'db> {
    fn new(db: &'db dyn Db, env: &ProgramEnvironment<'db>, ty: Type<'db>) -> Self {
        Self(ty.expand_top_level_aliases(db, env))
    }
}

impl<'db> std::ops::Deref for ExpandedType<'db> {
    type Target = Type<'db>;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}
