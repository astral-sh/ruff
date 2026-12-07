//! Equality and inequality reasoning for type narrowing and reachability.
//!
//! This module evaluates comparisons with statically known Python semantics, producing branch
//! constraints and definite truthiness while remaining conservative around custom comparison
//! methods.

use std::collections::hash_map::Entry;
use std::ops::ControlFlow;

use rustc_hash::FxHashMap;
use smallvec::SmallVec;
use ty_python_core::definition::Definition;

use crate::{AnalysisSettings, Db, Program, ProgramEnvironment, place::PlaceAndQualifiers};

use super::{
    CallArguments, EnumLiteralType, IntersectionBuilder, IntersectionType, KnownBoundMethodType,
    KnownClass, LiteralValueType, LiteralValueTypeKind, MemberLookupPolicy, SubclassOfInner,
    Truthiness, Type, TypeContext, TypeVarBoundOrConstraints, UnionBuilder, UnionType,
    bool::BoolError,
    cyclic::ActiveRecursionDetector,
    enums::{enum_member_literals, enum_metadata},
    infer::RichCompareOperator,
    literal::{LiteralComparisonKind, WideLiteralComparison},
};

mod enums;

use self::enums::evaluate_enum_comparison;
pub(super) use self::enums::{
    complement_member_truthiness, enum_has_distinct_member_equality, enum_value_comparison_pairs,
};

/// The result of evaluating a runtime comparison between two types.
///
/// Definite truthiness is represented separately from a constraint for the operand currently being
/// narrowed. A comparison can therefore be ambiguous at runtime while still constraining that
/// operand in either branch.
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
enum ComparisonResult<'db> {
    /// The comparison always evaluates to true.
    ///
    /// For equality comparisons, this does not necessarily indicate anything about whether the
    /// two types are the same type, or even whether they have any subtyping or assignability
    /// relationship. For example, an object of type `Literal[1]` will always compare equal to an
    /// object of type `Literal[Foo.X]` in the following example, despite the fact that
    /// `Literal[1]` is disjoint from `Literal[Foo.X]`:
    ///
    /// ```python
    /// from enum import IntEnum
    ///
    /// class Foo(IntEnum):
    ///     X = 1
    /// ```
    AlwaysTrue,

    /// The comparison always evaluates to false.
    ///
    /// Similar to [`Self::AlwaysTrue`], this only describes the runtime comparison result; it does not
    /// necessarily indicate whether the two types are disjoint.
    AlwaysFalse,

    /// The comparison allows the operand being constrained to be narrowed to the wrapped type.
    ///
    /// For example, if an object of type `LiteralString` compares equal to an object of type
    /// `Literal["foo"]`, the equality branch narrows the `LiteralString` operand to `Literal["foo"]`.
    CanNarrow(Type<'db>),

    /// The comparison may evaluate to true or false, depending on runtime values.
    Ambiguous,
}

/// The branch of a comparison for which a narrowing constraint is being computed.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
enum ComparisonBranch {
    Positive,
    Negative,
}

/// The role of a literal operand in the comparison being evaluated.
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
enum LiteralOperand {
    Target,
    Other,
}

impl From<bool> for ComparisonBranch {
    fn from(is_positive: bool) -> Self {
        if is_positive {
            Self::Positive
        } else {
            Self::Negative
        }
    }
}

impl<'db> ComparisonResult<'db> {
    fn from_bool(value: bool) -> Self {
        if value {
            ComparisonResult::AlwaysTrue
        } else {
            ComparisonResult::AlwaysFalse
        }
    }

    /// Convert this result into a constraint for a branch with the given truthiness.
    fn constraint(self, branch: ComparisonBranch) -> Option<Type<'db>> {
        match self {
            ComparisonResult::AlwaysTrue => {
                (branch == ComparisonBranch::Negative).then_some(Type::Never)
            }
            ComparisonResult::AlwaysFalse => {
                (branch == ComparisonBranch::Positive).then_some(Type::Never)
            }
            ComparisonResult::CanNarrow(narrowed) => Some(narrowed),
            ComparisonResult::Ambiguous => None,
        }
    }

    /// Preserve definite truthiness while discarding a conditional narrowing result.
    ///
    /// This is necessary when a comparison is evaluated through a runtime-equivalent type whose
    /// static identity must be preserved. For example, a `NewType` instance has the comparison
    /// behavior of its concrete base type, but a constraint derived for that base type cannot be
    /// applied to the distinct `NewType`.
    fn discard_narrowing(self) -> Self {
        match self {
            ComparisonResult::CanNarrow(_) => ComparisonResult::Ambiguous,
            result => result,
        }
    }
}

/// Return a constraint for `left` in a branch where `left == right` has the given truthiness.
///
/// Returns `None` when the comparison behavior of either operand is not precise enough to safely
/// constrain `left`.
pub(super) fn evaluate_type_equality<'db>(
    db: &'db dyn Db,
    env: &ProgramEnvironment<'db>,
    left: Type<'db>,
    right: Type<'db>,
    is_positive: bool,
    soundness_policy: ComparisonSoundnessPolicy,
) -> Option<Type<'db>> {
    evaluate_type_comparison(
        db,
        env,
        left,
        right,
        is_positive,
        ComparisonOperator::Equality,
        soundness_policy,
    )
}

/// Apply the constraint for a failed equality comparison to the current subject.
/// Callers that need to reuse the constraint with a different subject should use
/// [`evaluate_type_equality`] directly.
pub(super) fn narrow_after_failed_equality<'db>(
    db: &'db dyn Db,
    env: &ProgramEnvironment<'db>,
    subject: Type<'db>,
    value: Type<'db>,
    policy: ComparisonSoundnessPolicy,
) -> Option<Type<'db>> {
    let constraint = evaluate_type_equality(db, env, subject, value, false, policy)?;
    let narrowed = if let Type::LiteralValue(literal) = value.resolve_type_alias(db)
        && literal.is_concrete_builtin()
        && let resolved @ Type::Union(union) = subject.resolve_type_alias(db)
        && union.should_cache_literal_intersection(db, constraint)
    {
        IntersectionType::from_two_elements(db, env, resolved, constraint)
    } else {
        IntersectionBuilder::new(db, env)
            .add_positive(subject)
            .add_positive(constraint)
            .build()
    };
    Some(narrowed)
}

/// Return a constraint excluding every value known to compare equal to `ty`.
pub(super) fn equality_exclusion_constraint<'db>(
    db: &'db dyn Db,
    env: &ProgramEnvironment<'db>,
    ty: Type<'db>,
    soundness_policy: ComparisonSoundnessPolicy,
) -> Option<Type<'db>> {
    let ty = ty.resolve_type_alias(db);
    builtin_literal_constraint(db, env, ty, ty, ComparisonOperator::Equality, false).or_else(|| {
        let mut evaluator = ComparisonEvaluator::new(db, env, soundness_policy);
        all_values_compare_equal(&mut evaluator, ty, ComparisonOperator::Equality)
            .then(|| ty.negate(db, env))
    })
}

/// Return a constraint for `left` in a branch where `left != right` has the given truthiness.
///
/// Returns `None` when the comparison behavior of either operand is not precise enough to safely
/// constrain `left`.
///
/// For example, comparing a literal union against one of its members constrains both branches:
///
/// ```python
/// from typing import Literal
///
/// def f(x: Literal[1, 2]):
///     if x != 1:
///         reveal_type(x)  # Literal[2]
///     else:
///         reveal_type(x)  # Literal[1]
///
/// def g(x: Literal[1]):
///     if x != 1:
///         reveal_type(x)  # Never
/// ```
pub(super) fn evaluate_type_inequality<'db>(
    db: &'db dyn Db,
    env: &ProgramEnvironment<'db>,
    left: Type<'db>,
    right: Type<'db>,
    is_positive: bool,
    soundness_policy: ComparisonSoundnessPolicy,
) -> Option<Type<'db>> {
    evaluate_type_comparison(
        db,
        env,
        left,
        right,
        is_positive,
        ComparisonOperator::Inequality,
        soundness_policy,
    )
}

/// Return a constraint for `left` in the selected branch of an equality or inequality comparison.
fn evaluate_type_comparison<'db>(
    db: &'db dyn Db,
    env: &ProgramEnvironment<'db>,
    left: Type<'db>,
    right: Type<'db>,
    is_positive: bool,
    operator: ComparisonOperator,
    soundness_policy: ComparisonSoundnessPolicy,
) -> Option<Type<'db>> {
    let right = right.resolve_type_alias(db);
    let branch = ComparisonBranch::from(is_positive);
    let condition_expects_equality = operator.condition_expects_equality(branch);

    // Preserve the shared specialization of a constrained TypeVar. Expanding it before comparing
    // with `left` would lose the correlation with other occurrences in the function.
    if condition_expects_equality
        && let Type::TypeVar(typevar) = right
        && let Some(TypeVarBoundOrConstraints::Constraints(constraints)) =
            typevar.typevar(db).bound_or_constraints(db, env)
        && constraints.elements(db).iter().all(|constraint| {
            evaluate_type_comparison(
                db,
                env,
                left,
                *constraint,
                is_positive,
                operator,
                soundness_policy,
            )
            .is_some_and(|narrowed| {
                equality_truthiness(db, env, narrowed, *constraint, soundness_policy)
                    == Truthiness::AlwaysTrue
                    // Equal values need not have the same type: `False == 0` does not make
                    // `Literal[False]` a valid specialization of a `Literal[0]` constraint.
                    && IntersectionBuilder::new(db, env)
                        .add_positive(left)
                        .add_positive(narrowed)
                        .build()
                        .is_subtype_of(db, env, *constraint)
            })
        })
    {
        return Some(right);
    }

    enum_literal_constraint(db, env, left, right, operator, condition_expects_equality)
        .or_else(|| {
            builtin_literal_constraint(db, env, left, right, operator, condition_expects_equality)
        })
        .or_else(|| enums::enum_value_constraint(db, env, left, right, operator, branch))
        .or_else(|| {
            ComparisonEvaluator::new(db, env, soundness_policy)
                .evaluate(left, right, branch, operator)
                .constraint(branch)
        })
}

/// Return the truthiness of `left == right` when it is known for every represented runtime value.
///
/// A result that only permits narrowing remains ambiguous because it can still evaluate either way.
pub(crate) fn equality_truthiness<'db>(
    db: &'db dyn Db,
    env: &ProgramEnvironment<'db>,
    left: Type<'db>,
    right: Type<'db>,
    soundness_policy: ComparisonSoundnessPolicy,
) -> Truthiness {
    comparison_truthiness(
        db,
        env,
        left,
        right,
        ComparisonOperator::Equality,
        soundness_policy,
    )
}

/// Return the truthiness of `left != right` when it is known for every represented runtime value.
///
/// A result that only permits narrowing remains ambiguous because it can still evaluate either way.
pub(super) fn inequality_truthiness<'db>(
    db: &'db dyn Db,
    env: &ProgramEnvironment<'db>,
    left: Type<'db>,
    right: Type<'db>,
    soundness_policy: ComparisonSoundnessPolicy,
) -> Truthiness {
    comparison_truthiness(
        db,
        env,
        left,
        right,
        ComparisonOperator::Inequality,
        soundness_policy,
    )
}

/// Evaluates container elements using identity or equality.
///
/// Reuses comparison results across elements, including repeated pairs in nested containers.
pub(super) struct ContainerElementEqualityEvaluator<'db> {
    evaluator: ComparisonEvaluator<'db>,
}

impl<'db> ContainerElementEqualityEvaluator<'db> {
    pub(super) fn new(
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        soundness_policy: ComparisonSoundnessPolicy,
    ) -> Self {
        Self {
            evaluator: ComparisonEvaluator::for_truthiness(db, env, soundness_policy),
        }
    }

    pub(super) fn element_truthiness(
        &mut self,
        left: Type<'db>,
        right: Type<'db>,
    ) -> Result<Truthiness, BoolError<'db>> {
        let db = self.evaluator.db;
        if let Some(comparison) = WideLiteralComparison::new(db, &self.evaluator.env, left, right) {
            // Builtin literal equality is reflexive and returns a boolean, so neither identity
            // nor a rich-comparison method call can add an outcome here.
            return Ok(comparison.truthiness(db, LiteralComparisonKind::Equality));
        }
        let truthiness = evaluate_container_element_equality(&mut self.evaluator, left, right);
        if !truthiness.is_ambiguous() {
            return Ok(truthiness);
        }

        // Both the normal and reflected methods on these builtins return `bool`.
        // Calling them cannot refine an ambiguous result, and binding a reflected
        // method to every literal in a wide union can itself be quadratic.
        if has_builtin_scalar_equality(db, left) && has_builtin_scalar_equality(db, right) {
            return Ok(Truthiness::Ambiguous);
        }

        let Some(result) = RichCompareOperator::Eq.try_call(
            db,
            &self.evaluator.env,
            left,
            right,
            MemberLookupPolicy::default(),
        ) else {
            return Ok(Truthiness::Ambiguous);
        };

        // Identity can turn a false equality result true, but cannot turn a true result false.
        Ok(match result.try_bool(db, &self.evaluator.env)? {
            Truthiness::AlwaysTrue => Truthiness::AlwaysTrue,
            // If equality cannot return, shared identity is the only completing path.
            Truthiness::Uninhabited => Truthiness::AlwaysTrue,
            Truthiness::AlwaysFalse | Truthiness::Ambiguous => Truthiness::Ambiguous,
        })
    }
}

fn is_builtin_scalar<'db>(db: &'db dyn Db, ty: Type<'db>) -> bool {
    match ty {
        Type::LiteralValue(literal) => literal.kind().known_class().is_some(),
        Type::NominalInstance(instance) => matches!(
            instance.known_class(db),
            Some(
                KnownClass::Int
                    | KnownClass::Bool
                    | KnownClass::Str
                    | KnownClass::Bytes
                    | KnownClass::NoneType
            )
        ),
        _ => false,
    }
}

fn has_builtin_scalar_equality<'db>(db: &'db dyn Db, ty: Type<'db>) -> bool {
    // Membership can compare the same union against every element in a container.
    #[salsa::tracked(returns(copy))]
    fn all_builtin_scalars<'db>(db: &'db dyn Db, union: UnionType<'db>) -> bool {
        union
            .elements(db)
            .iter()
            .all(|&ty| is_builtin_scalar(db, ty))
    }

    match ty.resolve_type_alias(db) {
        Type::Union(union) => all_builtin_scalars(db, union),
        ty => is_builtin_scalar(db, ty),
    }
}

fn comparison_truthiness<'db>(
    db: &'db dyn Db,
    env: &ProgramEnvironment<'db>,
    left: Type<'db>,
    right: Type<'db>,
    operator: ComparisonOperator,
    soundness_policy: ComparisonSoundnessPolicy,
) -> Truthiness {
    match ComparisonEvaluator::for_truthiness(db, env, soundness_policy).evaluate(
        left,
        right,
        ComparisonBranch::Positive,
        operator,
    ) {
        ComparisonResult::AlwaysTrue => Truthiness::AlwaysTrue,
        ComparisonResult::AlwaysFalse => Truthiness::AlwaysFalse,
        ComparisonResult::CanNarrow(_) | ComparisonResult::Ambiguous => Truthiness::Ambiguous,
    }
}

/// Selects how recursive comparison results are combined.
///
/// The goal is only an optimization; both modes use the same comparison semantics and agree on
/// which results are definite. [`Constraint`](Self::Constraint) preserves branch-specific narrowing
/// for the left operand. [`Truthiness`](Self::Truthiness) can discard those constraints because its
/// caller only needs to know whether every expanded alternative agrees, and can stop as soon as the
/// comparison cannot be definite.
///
/// For example, truthiness evaluation proves that this comparison is always false by checking the
/// finite alternatives on both sides, without constructing a narrowing constraint:
///
/// ```python
/// from enum import Enum
/// from typing import Literal
///
/// class Choice(Enum):
///     A = 1
///     B = 2
///     C = 3
///     D = 4
///
/// def compare(left: Literal[Choice.A, Choice.B], right: Literal[Choice.C, Choice.D]):
///     reveal_type(left == right)  # Literal[False]
/// ```
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
enum ComparisonGoal {
    Constraint,
    Truthiness,
}

#[derive(Debug, Copy, Clone)]
pub(crate) struct ComparisonSoundnessPolicy {
    allow_unsafe_equality: bool,
}

impl ComparisonSoundnessPolicy {
    pub(super) const CONSERVATIVE: Self = Self {
        allow_unsafe_equality: false,
    };

    pub(crate) fn from_analysis_settings(settings: &AnalysisSettings) -> Self {
        Self {
            allow_unsafe_equality: !settings.strict_equality_semantics,
        }
    }
}

/// Identifies a comparison evaluation.
///
/// Operand order and branch are significant because the left operand is the narrowing target.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
struct ComparisonKey<'db> {
    left: Type<'db>,
    right: Type<'db>,
    branch: ComparisonBranch,
    operator: ComparisonOperator,
}

#[derive(Clone, Copy)]
struct PendingComparison<'db> {
    key: ComparisonKey<'db>,
    generation: usize,
}

/// Memoizes completed comparisons and tracks active comparisons for cycle detection.
#[derive(Default)]
struct ComparisonCache<'db> {
    /// An entry with no result is still being evaluated.
    entries: FxHashMap<ComparisonKey<'db>, Option<ComparisonResult<'db>>>,
    /// Number of `Some` entries. The cache limit applies only to completed results.
    completed: usize,
    /// Changes when an active evaluation encounters a cycle or the cache is cleared.
    generation: usize,
}

impl<'db> ComparisonCache<'db> {
    /// Large unions can visit a Cartesian product of distinct pairs with little reuse.
    const MAX_CACHED_COMPARISONS: usize = 1024;

    /// Return a cached result or register the comparison as active.
    ///
    /// If the comparison is already active, return `Ambiguous`. This fallback can depend on
    /// which comparisons are active, so it makes every active comparison ineligible for caching.
    fn begin(
        &mut self,
        key: ComparisonKey<'db>,
    ) -> ControlFlow<ComparisonResult<'db>, PendingComparison<'db>> {
        match self.entries.entry(key) {
            Entry::Occupied(entry) => match *entry.get() {
                Some(result) => ControlFlow::Break(result),
                None => {
                    self.generation += 1;
                    ControlFlow::Break(ComparisonResult::Ambiguous)
                }
            },
            Entry::Vacant(entry) => {
                entry.insert(None);
                ControlFlow::Continue(PendingComparison {
                    key,
                    generation: self.generation,
                })
            }
        }
    }

    /// Finish a comparison, caching its result if the generation is unchanged.
    ///
    /// When adding a result would exceed the cache limit, discard the completed entries and
    /// keep the active ones for cycle detection. Comparisons in progress may have used the
    /// discarded entries, so advance the generation to keep their results out of the cache.
    fn finish(&mut self, pending: PendingComparison<'db>, result: ComparisonResult<'db>) {
        let PendingComparison { key, generation } = pending;
        if self.generation == generation {
            if self.completed < Self::MAX_CACHED_COMPARISONS {
                self.entries.insert(key, Some(result));
                self.completed += 1;
                return;
            }

            self.entries.retain(|_, result| result.is_none());
            self.completed = 0;
            self.generation += 1;
        }
        self.entries.remove(&key);
    }
}

struct ComparisonEvaluator<'db> {
    db: &'db dyn Db,
    env: ProgramEnvironment<'db>,
    cache: ComparisonCache<'db>,
    goal: ComparisonGoal,
    soundness_policy: ComparisonSoundnessPolicy,
}

impl<'db> ComparisonEvaluator<'db> {
    fn new(
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        soundness_policy: ComparisonSoundnessPolicy,
    ) -> Self {
        Self {
            db,
            env: env.clone(),
            cache: ComparisonCache::default(),
            goal: ComparisonGoal::Constraint,
            soundness_policy,
        }
    }

    fn for_truthiness(
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        soundness_policy: ComparisonSoundnessPolicy,
    ) -> Self {
        Self {
            db,
            env: env.clone(),
            cache: ComparisonCache::default(),
            goal: ComparisonGoal::Truthiness,
            soundness_policy,
        }
    }

    fn comparison_semantics(
        &self,
        ty: Type<'db>,
        operator: ComparisonOperator,
    ) -> Option<KnownComparisonSemantics> {
        let db = self.db;
        KnownComparisonSemantics::of_type_with_policy(
            db,
            &self.env,
            ty,
            operator,
            self.soundness_policy,
        )
    }

    /// Evaluate a comparison recursively, treating `left` as the operand being constrained.
    ///
    /// For example, proving that every constraint of `EQUAL_VALUES` compares equal recursively
    /// evaluates the constrained type variable against itself:
    ///
    /// ```python
    /// from typing import Any, Literal, TypeVar
    ///
    /// EQUAL_VALUES = TypeVar("EQUAL_VALUES", Literal[0], Literal[False])
    ///
    /// def f(x: Any, y: EQUAL_VALUES):
    ///     if x != y:
    ///         reveal_type(x)  # Any & ~EQUAL_VALUES
    /// ```
    ///
    /// In [`ComparisonGoal::Constraint`] mode, `branch` selects the branch whose constraint is
    /// accumulated when either operand expands into multiple alternatives. In
    /// [`ComparisonGoal::Truthiness`] mode, expansion instead requires every alternative to agree
    /// on the comparison result. Re-entering an active comparison conservatively returns an
    /// ambiguous result instead of recursing indefinitely.
    fn evaluate(
        &mut self,
        left: Type<'db>,
        right: Type<'db>,
        branch: ComparisonBranch,
        operator: ComparisonOperator,
    ) -> ComparisonResult<'db> {
        let db = self.db;
        let left = left.resolve_type_alias(db);
        let right = right.resolve_type_alias(db);
        let key = ComparisonKey {
            left,
            right,
            branch,
            operator,
        };

        let pending = match self.cache.begin(key) {
            ControlFlow::Break(result) => return result,
            ControlFlow::Continue(pending) => pending,
        };
        let result = evaluate_comparison_once(self, left, right, branch, operator);
        self.cache.finish(pending, result);
        result
    }
}

/// Evaluate one comparison after resolving aliases and checking for recursion.
///
/// Handle enums and dynamic values such as `Any` before checking individual enum members.
/// Otherwise, checking each member separately can incorrectly narrow `Any`.
///
/// Recursive comparisons must use [`ComparisonEvaluator::evaluate`] so cycles are detected.
fn evaluate_comparison_once<'db>(
    evaluator: &mut ComparisonEvaluator<'db>,
    left: Type<'db>,
    right: Type<'db>,
    branch: ComparisonBranch,
    operator: ComparisonOperator,
) -> ComparisonResult<'db> {
    if let Some(comparison) = WideLiteralComparison::new(evaluator.db, &evaluator.env, left, right)
    {
        if evaluator.goal == ComparisonGoal::Constraint
            && operator.condition_expects_equality(branch)
        {
            return match comparison.positive_constraint(
                evaluator.db,
                &evaluator.env,
                LiteralComparisonKind::Equality,
            ) {
                Some(Type::Never) => operator.result_from_equality(false),
                Some(constraint) => ComparisonResult::CanNarrow(constraint),
                None => ComparisonResult::Ambiguous,
            };
        }
        return if comparison
            .truthiness(evaluator.db, LiteralComparisonKind::Equality)
            .is_always_false()
        {
            operator.result_from_equality(false)
        } else {
            ComparisonResult::Ambiguous
        };
    }
    evaluate_enum_comparison(evaluator, left, right, branch, operator)
        .or_else(|| evaluate_dynamic_comparison(evaluator, left, right, branch, operator))
        .or_else(|| evaluate_finite_comparison(evaluator, left, right, branch, operator))
        .unwrap_or_else(|| evaluate_structural_comparison(evaluator, left, right, branch, operator))
}

/// Handle dynamic values such as `Any` before checking individual enum members.
///
/// A one-member enum can exclude that member from `Any`. An enum with several members must not
/// exclude all of its members one at a time.
fn evaluate_dynamic_comparison<'db>(
    evaluator: &mut ComparisonEvaluator<'db>,
    left: Type<'db>,
    right: Type<'db>,
    branch: ComparisonBranch,
    operator: ComparisonOperator,
) -> Option<ComparisonResult<'db>> {
    let db = evaluator.db;
    let env = evaluator.env.clone();
    match (left, right) {
        (Type::Dynamic(_), other)
            if !operator.condition_expects_equality(branch)
                && all_values_compare_equal(evaluator, other, operator) =>
        {
            let excluded = if other.is_enum(db, &env)
                && let Some(alternatives) = finite_alternatives(db, &env, other, operator)
                && let [alternative] = alternatives.as_slice()
            {
                *alternative
            } else {
                other
            };
            Some(ComparisonResult::CanNarrow(
                IntersectionBuilder::new(db, &env)
                    .add_positive(left)
                    .add_negative(excluded)
                    .build(),
            ))
        }
        (Type::Dynamic(_), _) | (_, Type::Dynamic(_)) => Some(ComparisonResult::Ambiguous),
        _ => None,
    }
}

/// Compare finite sets of values after handling enums and dynamic values.
///
/// Start with the side being narrowed so its restrictions are not applied to the other side.
fn evaluate_finite_comparison<'db>(
    evaluator: &mut ComparisonEvaluator<'db>,
    left: Type<'db>,
    right: Type<'db>,
    branch: ComparisonBranch,
    operator: ComparisonOperator,
) -> Option<ComparisonResult<'db>> {
    let db = evaluator.db;
    let env = evaluator.env.clone();
    finite_alternatives(db, &env, left, operator)
        .map(|alternatives| evaluate_union_left(evaluator, &alternatives, right, branch, operator))
        .or_else(|| {
            finite_alternatives(db, &env, right, operator).map(|alternatives| {
                evaluate_union_right(evaluator, left, &alternatives, branch, operator)
            })
        })
}

/// Compare values not handled by the enum, dynamic, or finite-value stages.
fn evaluate_structural_comparison<'db>(
    evaluator: &mut ComparisonEvaluator<'db>,
    left: Type<'db>,
    right: Type<'db>,
    branch: ComparisonBranch,
    operator: ComparisonOperator,
) -> ComparisonResult<'db> {
    let db = evaluator.db;
    let env = evaluator.env.clone();
    let env = &env;

    match (left, right) {
        (
            Type::Never
            | Type::Divergent(_)
            | Type::AlwaysFalsy
            | Type::AlwaysTruthy
            | Type::ProtocolInstance(_)
            | Type::DataclassTransformer(_)
            | Type::TypeGuard(_)
            | Type::TypeIs(_),
            _,
        )
        | (
            _,
            Type::Never
            | Type::Divergent(_)
            | Type::AlwaysFalsy
            | Type::AlwaysTruthy
            | Type::ProtocolInstance(_)
            | Type::DataclassTransformer(_)
            | Type::TypeGuard(_)
            | Type::TypeIs(_),
        ) => ComparisonResult::Ambiguous,

        (Type::Dynamic(_), other) => {
            if !operator.condition_expects_equality(branch)
                && all_values_compare_equal(evaluator, other, operator)
            {
                ComparisonResult::CanNarrow(
                    IntersectionBuilder::new(db, env)
                        .add_positive(left)
                        .add_negative(other)
                        .build(),
                )
            } else {
                ComparisonResult::Ambiguous
            }
        }
        (_, Type::Dynamic(_)) => ComparisonResult::Ambiguous,

        // A constrained TypeVar selects one constraint for the entire specialization, so each
        // alternative can be checked independently without losing that correlation.
        (Type::TypeVar(left_var), Type::TypeVar(right_var))
            if left_var.is_same_typevar_as(db, right_var)
                && let Some(TypeVarBoundOrConstraints::Constraints(constraints)) =
                    left_var.typevar(db).bound_or_constraints(db, env)
                && constraints.elements(db).iter().all(|constraint| {
                    all_values_compare_equal(evaluator, *constraint, operator)
                }) =>
        {
            operator.result_from_equality(true)
        }
        (Type::TypeVar(var), other) => match var.typevar(db).bound_or_constraints(db, env) {
            None => ComparisonResult::Ambiguous,
            Some(TypeVarBoundOrConstraints::UpperBound(_)) => {
                if !operator.condition_expects_equality(branch)
                    && all_values_compare_equal(evaluator, other, operator)
                {
                    ComparisonResult::CanNarrow(other.negate(db, env))
                } else {
                    ComparisonResult::Ambiguous
                }
            }
            Some(TypeVarBoundOrConstraints::Constraints(constraints)) => {
                evaluator.evaluate(constraints.as_type(db, env), other, branch, operator)
            }
        },
        (other, Type::TypeVar(var)) => match var.typevar(db).bound_or_constraints(db, env) {
            Some(TypeVarBoundOrConstraints::Constraints(constraints)) => {
                evaluator.evaluate(other, constraints.as_type(db, env), branch, operator)
            }
            None | Some(TypeVarBoundOrConstraints::UpperBound(_)) => ComparisonResult::Ambiguous,
        },

        (Type::NewTypeInstance(newtype), other) => evaluator
            .evaluate(newtype.concrete_base_type(db), other, branch, operator)
            .discard_narrowing(),
        (other, Type::NewTypeInstance(newtype)) => evaluator
            .evaluate(other, newtype.concrete_base_type(db), branch, operator)
            .discard_narrowing(),

        (Type::Union(union), other) => {
            evaluate_union_left(evaluator, union.elements(db), other, branch, operator)
        }
        (other, Type::Union(union)) => {
            evaluate_union_right(evaluator, other, union.elements(db), branch, operator)
        }
        // An excluded string literal rules out its runtime value only when the intersection
        // already proves that the string has literal origin.
        (Type::Intersection(intersection), Type::LiteralValue(literal))
        | (Type::LiteralValue(literal), Type::Intersection(intersection))
            if literal.is_string()
                && intersection
                    .positive(db)
                    .iter()
                    .any(|element| element.is_subtype_of(db, env, Type::literal_string()))
                && Type::Intersection(intersection).is_disjoint_from(
                    db,
                    env,
                    Type::LiteralValue(literal),
                ) =>
        {
            operator.result_from_equality(false)
        }
        (Type::Intersection(intersection), other) => evaluate_intersection_left(
            evaluator,
            Type::Intersection(intersection),
            intersection.positive(db),
            other,
            branch,
            operator,
        ),

        (Type::LiteralValue(left_literal), Type::LiteralValue(right_literal)) => {
            match known_literal_equality(
                db,
                env,
                left_literal.kind(),
                right_literal.kind(),
                operator,
            ) {
                Some(equal) => operator.result_from_equality(equal),
                None => narrow_literal_comparison(
                    db,
                    env,
                    left_literal,
                    right_literal,
                    operator.condition_expects_equality(branch),
                ),
            }
        }

        (Type::LiteralValue(literal), other) => compare_literal_to_other(
            evaluator,
            Type::LiteralValue(literal),
            literal.kind(),
            other,
            branch,
            operator,
            LiteralOperand::Target,
        ),
        (other, Type::LiteralValue(literal)) => compare_literal_to_other(
            evaluator,
            Type::LiteralValue(literal),
            literal.kind(),
            other,
            branch,
            operator,
            LiteralOperand::Other,
        ),

        (Type::TypedDict(_), Type::TypedDict(_)) => ComparisonResult::Ambiguous,
        (Type::TypedDict(_), other) | (other, Type::TypedDict(_)) => {
            match evaluator.comparison_semantics(other, operator) {
                Some(KnownComparisonSemantics::Dict) | None => ComparisonResult::Ambiguous,
                Some(_) => operator.result_from_equality(false),
            }
        }

        (Type::ModuleLiteral(left_module), Type::ModuleLiteral(right_module)) => {
            operator.result_from_equality(left_module.module(db) == right_module.module(db))
        }
        (Type::WrapperDescriptor(left_descriptor), Type::WrapperDescriptor(right_descriptor))
            if left_descriptor == right_descriptor =>
        {
            operator.result_from_equality(true)
        }
        (
            Type::KnownBoundMethod(KnownBoundMethodType::FunctionTypeDunderGet(left_function)),
            Type::KnownBoundMethod(KnownBoundMethodType::FunctionTypeDunderGet(right_function)),
        )
        | (
            Type::KnownBoundMethod(KnownBoundMethodType::DunderCall(left_function)),
            Type::KnownBoundMethod(KnownBoundMethodType::DunderCall(right_function)),
        ) if left_function.inner(db).is_function_literal() && left_function == right_function => {
            operator.result_from_equality(true)
        }
        (left, right)
            if has_known_identity_comparison_semantics(db, env, left, operator)
                && has_known_identity_comparison_semantics(db, env, right, operator) =>
        {
            operator.result_from_equality(left == right)
        }
        // A bare generic class can be the runtime class of any of its specializations.
        // Comparing a specialized constructor with its origin must preserve its type arguments.
        (Type::SubclassOf(subclass), Type::ClassLiteral(class))
        | (Type::ClassLiteral(class), Type::SubclassOf(subclass))
            if class.generic_context(db).is_some()
                && let SubclassOfInner::Class(base) = subclass.subclass_of()
                && base.is_generic() =>
        {
            ComparisonResult::Ambiguous
        }
        (Type::ClassLiteral(_), Type::SubclassOf(_) | Type::NominalInstance(_))
        | (Type::SubclassOf(_) | Type::NominalInstance(_), Type::ClassLiteral(_))
            if [left, right].into_iter().all(|ty| {
                evaluator.comparison_semantics(ty, operator)
                    == Some(KnownComparisonSemantics::Object)
            }) =>
        {
            if left.is_disjoint_from(db, env, right) {
                operator.result_from_equality(false)
            } else if matches!(right, Type::ClassLiteral(_)) {
                ComparisonResult::CanNarrow(right.negate_if(
                    db,
                    env,
                    !operator.condition_expects_equality(branch),
                ))
            } else {
                ComparisonResult::Ambiguous
            }
        }

        (Type::NominalInstance(left_instance), Type::NominalInstance(right_instance)) => {
            compare_nominal_instances(evaluator, left_instance, right_instance, operator)
        }

        (left, right)
            if left.is_singleton(db, env)
                && left.is_equivalent_to(db, env, right)
                && KnownComparisonSemantics::of_type(db, env, left, operator)
                    == Some(KnownComparisonSemantics::Object) =>
        {
            operator.result_from_equality(true)
        }

        _ => ComparisonResult::Ambiguous,
    }
}

/// Return whether every value represented by `ty` is known to compare equal to every other value.
///
/// Comparison evaluation is reused so this stays aligned with all modeled equality semantics.
/// Cyclic self-comparisons recover as ambiguous, so only a definite acyclic proof returns true.
fn all_values_compare_equal<'db>(
    evaluator: &mut ComparisonEvaluator<'db>,
    ty: Type<'db>,
    operator: ComparisonOperator,
) -> bool {
    evaluator.evaluate(ty, ty, ComparisonBranch::Positive, operator)
        == operator.result_from_equality(true)
}

/// Return a constraint for comparison with an `int`, `bool`, `str`, or `bytes` literal.
///
/// For example:
///
/// ```py
/// x = "B"
/// if random():
///     x = "C"
/// if x != "C":
///     while random():
///         reveal_type(x)  # Literal["B", "D"]
///         x = "D"
/// ```
///
/// At first, `x != "C"` narrows `x` from `"B" | "C"` to `"B"`. The loop later adds `"D"`. If we
/// record the result as just `"B"`, the type of `x` can never grow to include `"D"`. Recording it as
/// "anything except `"C"`" (`~Literal["C"]`) rules out `"C"` but still allows the loop to add `"D"`.
///
/// The constraint also follows Python's equality between booleans and integers: `x != 0` excludes
/// both `Literal[0]` and `Literal[False]`, while `x != 1` excludes `Literal[1]` and `Literal[True]`.
fn builtin_literal_constraint<'db>(
    db: &'db dyn Db,
    env: &ProgramEnvironment<'db>,
    left: Type<'db>,
    right: Type<'db>,
    operator: ComparisonOperator,
    condition_expects_equality: bool,
) -> Option<Type<'db>> {
    let Type::LiteralValue(right) = right.resolve_type_alias(db) else {
        return None;
    };

    let equal_to_right =
        builtin_literals_equal_to(db, env, Type::LiteralValue(right), right.kind())?;

    if !condition_expects_equality {
        let equal_to_right = add_equal_enum_literals(
            db,
            env,
            left,
            right.kind(),
            operator,
            UnionBuilder::new(db, env).add(equal_to_right),
        );
        return Some(equal_to_right.build().negate(db, env));
    }

    match left.resolve_type_alias(db) {
        Type::Union(union) => union
            .elements(db)
            .iter()
            .all(|ty| ty.resolve_type_alias(db).is_builtin_literal_or_bool(db)),
        left => left.is_builtin_literal_or_bool(db),
    }
    .then_some(equal_to_right)
}

/// Return the builtin literal values that compare equal to `literal_type`.
fn builtin_literals_equal_to<'db>(
    db: &'db dyn Db,
    env: &ProgramEnvironment<'db>,
    literal_type: Type<'db>,
    literal: LiteralValueTypeKind<'db>,
) -> Option<Type<'db>> {
    let builder = match literal {
        LiteralValueTypeKind::Int(value) => {
            let mut builder = UnionBuilder::new(db, env).add(literal_type);
            if matches!(value.as_i64(), 0 | 1) {
                builder = builder.add(Type::bool_literal(value.as_i64() == 1));
            }
            builder
        }
        LiteralValueTypeKind::Bool(value) => UnionBuilder::new(db, env)
            .add(literal_type)
            .add(Type::int_literal(i64::from(value))),
        LiteralValueTypeKind::String(_) | LiteralValueTypeKind::Bytes(_) => {
            UnionBuilder::new(db, env).add(literal_type)
        }
        LiteralValueTypeKind::LiteralString | LiteralValueTypeKind::Enum(_) => return None,
    };
    Some(builder.build())
}

/// Add finite enum members in `ty` that are known to compare equal to `right`.
fn add_equal_enum_literals<'db>(
    db: &'db dyn Db,
    env: &ProgramEnvironment<'db>,
    ty: Type<'db>,
    right: LiteralValueTypeKind<'db>,
    operator: ComparisonOperator,
    mut builder: UnionBuilder<'db>,
) -> UnionBuilder<'db> {
    match ty.resolve_type_alias(db) {
        Type::Union(union) => {
            for element in union.elements(db) {
                builder = add_equal_enum_literals(db, env, *element, right, operator, builder);
            }
        }
        Type::LiteralValue(literal) => {
            if matches!(literal.kind(), LiteralValueTypeKind::Enum(_))
                && known_literal_equality(db, env, literal.kind(), right, operator) == Some(true)
            {
                builder = builder.add(Type::LiteralValue(literal));
            }
        }
        ty if let Some(alternatives) = finite_alternatives(db, env, ty, operator) => {
            for alternative in alternatives {
                builder = add_equal_enum_literals(db, env, alternative, right, operator, builder);
            }
        }
        _ => {}
    }
    builder
}

/// Return a constraint when every possible value of `left` is a member of the same enum as `right`.
///
/// For example:
///
/// ```python
/// from enum import Enum
///
/// class Answer(Enum):
///     NO = 0
///     YES = 1
///
/// def f(answer: Answer):
///     if answer != Answer.NO:
///         reveal_type(answer)  # Literal[Answer.YES]
///     else:
///         reveal_type(answer)  # Literal[Answer.NO]
/// ```
///
/// This shortcut is disabled if the enum defines or inherits custom `__eq__` or `__ne__` methods,
/// because those methods can change whether two members compare equal.
fn enum_literal_constraint<'db>(
    db: &'db dyn Db,
    env: &ProgramEnvironment<'db>,
    left: Type<'db>,
    right: Type<'db>,
    operator: ComparisonOperator,
    condition_expects_equality: bool,
) -> Option<Type<'db>> {
    let Type::LiteralValue(right_literal) = right.resolve_type_alias(db) else {
        return None;
    };
    let LiteralValueTypeKind::Enum(right) = right_literal.kind() else {
        return None;
    };
    if !is_same_enum_domain(db, env, left, right)
        || KnownComparisonSemantics::of_instance(
            db,
            env,
            right.enum_class_instance(db, env),
            operator,
        )
        .is_none()
    {
        return None;
    }

    let enum_class_literal = right.enum_class_literal(db);
    let name = enum_class_literal.resolve_member(db, right.name(db))?;
    let equal_to_right = Type::from(LiteralValueType::new(
        EnumLiteralType::new(db, enum_class_literal, name),
        right_literal.is_promotable(),
    ));
    Some(equal_to_right.negate_if(db, env, !condition_expects_equality))
}

/// Return whether every possible value of `ty` belongs to the same enum as `right`.
pub(super) fn is_same_enum_domain<'db>(
    db: &'db dyn Db,
    env: &ProgramEnvironment<'db>,
    ty: Type<'db>,
    right: EnumLiteralType<'db>,
) -> bool {
    // A proof made while another alias is active can still be disproved by a later union arm, so
    // completed visits must not be cached.
    #[derive(Default)]
    struct EnumDomainVisitor<'db> {
        active_specializations: ActiveRecursionDetector<Type<'db>>,
        active_definitions: ActiveRecursionDetector<Definition<'db>>,
    }

    fn visit<'db>(
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        ty: Type<'db>,
        right: EnumLiteralType<'db>,
        visitor: &EnumDomainVisitor<'db>,
    ) -> bool {
        match ty {
            // The same specialization preserves the domain; different arguments can introduce
            // values outside it even when the alias definition is the same.
            Type::TypeAlias(alias) => visitor.active_specializations.visit(
                &ty,
                || true,
                || {
                    visitor.active_definitions.visit(
                        &alias.definition(db),
                        || false,
                        || visit(db, env, alias.value_type(db), right, visitor),
                    )
                },
            ),
            Type::LiteralValue(literal) => matches!(
                literal.kind(),
                LiteralValueTypeKind::Enum(left)
                    if left.enum_class(db) == right.enum_class(db)
            ),
            Type::Union(union) => union
                .elements(db)
                .iter()
                .all(|&element| visit(db, env, element, right, visitor)),
            Type::NewTypeInstance(newtype) => {
                visit(db, env, newtype.concrete_base_type(db), right, visitor)
            }
            Type::NominalInstance(instance) => {
                instance.class_literal(db, env) == right.enum_class(db)
            }
            Type::EnumComplement(complement) => complement.enum_class(db) == right.enum_class(db),
            Type::Intersection(intersection) => intersection
                .positive(db)
                .iter()
                .any(|&element| visit(db, env, element, right, visitor)),
            _ => false,
        }
    }

    visit(db, env, ty, right, &EnumDomainVisitor::default())
}

/// Evaluate each alternative of the union being constrained and combine their branch results.
fn evaluate_union_left<'db>(
    evaluator: &mut ComparisonEvaluator<'db>,
    elements: &[Type<'db>],
    other: Type<'db>,
    branch: ComparisonBranch,
    operator: ComparisonOperator,
) -> ComparisonResult<'db> {
    let db = evaluator.db;
    if evaluator.goal == ComparisonGoal::Truthiness {
        return combine_definite_truthiness(
            elements
                .iter()
                .map(|element| evaluator.evaluate(*element, other, branch, operator)),
        );
    }

    let env = evaluator.env.clone();
    evaluate_target_union(db, &env, elements, branch, |element| {
        evaluator.evaluate(element, other, branch, operator)
    })
}

/// Combine comparison results for the alternatives of the union being constrained.
///
/// Alternatives that cannot satisfy the selected branch are removed. Dynamic alternatives retain
/// negative constraints for removed arms so that the result still describes the branch predicate.
fn evaluate_target_union<'db>(
    db: &'db dyn Db,
    env: &ProgramEnvironment<'db>,
    elements: &[Type<'db>],
    branch: ComparisonBranch,
    mut evaluate: impl FnMut(Type<'db>) -> ComparisonResult<'db>,
) -> ComparisonResult<'db> {
    if elements.is_empty() {
        return ComparisonResult::Ambiguous;
    }

    let mut all_true = true;
    let mut all_false = true;
    let mut narrowed = Vec::with_capacity(elements.len());
    let mut removed = UnionBuilder::new(db, env);
    let mut removed_any = false;

    for element in elements {
        match evaluate(*element) {
            ComparisonResult::AlwaysTrue => {
                all_false = false;
                if branch == ComparisonBranch::Positive {
                    narrowed.push(Some(*element));
                } else {
                    narrowed.push(None);
                    removed = removed.add(*element);
                    removed_any = true;
                }
            }
            ComparisonResult::AlwaysFalse => {
                all_true = false;
                if branch == ComparisonBranch::Positive {
                    narrowed.push(None);
                    removed = removed.add(*element);
                    removed_any = true;
                } else {
                    narrowed.push(Some(*element));
                }
            }
            ComparisonResult::CanNarrow(narrowed_element) => {
                all_true = false;
                all_false = false;
                narrowed.push(Some(narrowed_element));
            }
            ComparisonResult::Ambiguous => {
                all_true = false;
                all_false = false;
                narrowed.push(Some(*element));
            }
        }
    }

    if all_true {
        return ComparisonResult::AlwaysTrue;
    }
    if all_false {
        return ComparisonResult::AlwaysFalse;
    }

    let removed = removed_any.then(|| removed.build());
    let mut builder = UnionBuilder::new(db, env);
    for narrowed in narrowed {
        let Some(mut narrowed) = narrowed else {
            continue;
        };
        // A surviving alternative that is disjoint from every rejected alternative already
        // satisfies their exclusions. Constructing those redundant exclusions can exponentially
        // expand intersections such as `Any & Literal["a"]` when the rejected alternatives are
        // similarly shaped intersections with other string literals.
        if let Some(removed) = removed
            && !narrowed.is_disjoint_from(db, env, removed)
        {
            narrowed = IntersectionBuilder::new(db, env)
                .add_positive(narrowed)
                .bounded_add_negative(removed)
                .map_or(narrowed, IntersectionBuilder::build);
        }
        builder = builder.add(narrowed);
    }
    ComparisonResult::CanNarrow(builder.build())
}

/// Evaluate the target against each alternative of a union on the non-target side.
fn evaluate_union_right<'db>(
    evaluator: &mut ComparisonEvaluator<'db>,
    left: Type<'db>,
    elements: &[Type<'db>],
    branch: ComparisonBranch,
    operator: ComparisonOperator,
) -> ComparisonResult<'db> {
    let db = evaluator.db;
    if evaluator.goal == ComparisonGoal::Truthiness {
        return combine_definite_truthiness(
            elements
                .iter()
                .map(|element| evaluator.evaluate(left, *element, branch, operator)),
        );
    }

    let env = evaluator.env.clone();
    evaluate_against_results(
        db,
        &env,
        left,
        branch,
        elements
            .iter()
            .map(|element| evaluator.evaluate(left, *element, branch, operator)),
    )
}

/// Combine results when the caller only needs definite truthiness.
///
/// Any ambiguous or narrowing result, or any disagreement between definite results, makes the
/// aggregate ambiguous. In each case, later alternatives cannot make it definite again.
fn combine_definite_truthiness<'db>(
    results: impl IntoIterator<Item = ComparisonResult<'db>>,
) -> ComparisonResult<'db> {
    let mut definite = None;

    for result in results {
        let current = match result {
            ComparisonResult::AlwaysTrue => true,
            ComparisonResult::AlwaysFalse => false,
            ComparisonResult::CanNarrow(_) | ComparisonResult::Ambiguous => {
                return ComparisonResult::Ambiguous;
            }
        };

        match definite {
            Some(previous) if previous != current => return ComparisonResult::Ambiguous,
            Some(_) => {}
            None => definite = Some(current),
        }
    }

    definite.map_or(ComparisonResult::Ambiguous, ComparisonResult::from_bool)
}

/// Combine comparison results produced by alternatives of the non-target operand.
///
/// The target remains possible when any alternative can satisfy the selected branch; definite
/// truthiness is reported only when every alternative agrees.
fn evaluate_against_results<'db>(
    db: &'db dyn Db,
    env: &ProgramEnvironment<'db>,
    target: Type<'db>,
    branch: ComparisonBranch,
    results: impl IntoIterator<Item = ComparisonResult<'db>>,
) -> ComparisonResult<'db> {
    let mut all_true = true;
    let mut all_false = true;
    let mut builder = UnionBuilder::new(db, env);
    let mut any = false;
    let mut excluded_member = None;

    for result in results {
        any = true;
        match result {
            ComparisonResult::AlwaysTrue => {
                all_false = false;
                if branch == ComparisonBranch::Positive {
                    builder = builder.add(target);
                }
            }
            ComparisonResult::AlwaysFalse => {
                all_true = false;
                if branch == ComparisonBranch::Negative {
                    builder = builder.add(target);
                }
            }
            ComparisonResult::CanNarrow(narrowed) => {
                // Suppose `text` is a `str` and `code` is a member of a `StrEnum` called
                // `Code`, either `Code.A` or `Code.B`. Then `text != code` constrains
                // `text` to `~Literal[Code.A] | ~Literal[Code.B]`.
                //
                // If we know `A` and `B` are distinct, the union of their negations
                // simplifies to `object`, just as it does for two distinct non-enum
                // literals. If we know they are aliases, both names resolve to the
                // same member, so we only have a single exclusion.
                //
                // The expensive case is when we can't tell whether the names are
                // aliases, for example because their values are computed at runtime.
                // Neither simplification applies, so building the union can require
                // comparing every pair of exclusions in a large enum. To avoid this,
                // we conservatively stop narrowing `text` as soon as we see two
                // different enum literals.
                if let Type::Intersection(exclusion) = narrowed
                    && exclusion.is_simple_negation(db)
                    && let Some(excluded) = exclusion.iter_negative(db).next()
                    && let Some(member) = excluded.as_enum_literal()
                    && let Some(previous) = excluded_member.replace(member)
                    && previous != member
                {
                    return ComparisonResult::Ambiguous;
                }
                all_true = false;
                all_false = false;
                builder = builder.add(narrowed);
            }
            ComparisonResult::Ambiguous => {
                all_true = false;
                all_false = false;
                builder = builder.add(target);
            }
        }
    }

    if !any {
        ComparisonResult::Ambiguous
    } else if all_true {
        ComparisonResult::AlwaysTrue
    } else if all_false {
        ComparisonResult::AlwaysFalse
    } else {
        ComparisonResult::CanNarrow(builder.build())
    }
}

/// Combine compatible comparison results from the positive elements of an intersection target.
fn evaluate_intersection_left<'db>(
    evaluator: &mut ComparisonEvaluator<'db>,
    original: Type<'db>,
    positive: &crate::FxOrderSet<Type<'db>>,
    other: Type<'db>,
    branch: ComparisonBranch,
    operator: ComparisonOperator,
) -> ComparisonResult<'db> {
    let db = evaluator.db;
    if evaluator.goal == ComparisonGoal::Truthiness {
        return combine_definite_truthiness(
            positive
                .iter()
                .map(|element| evaluator.evaluate(*element, other, branch, operator)),
        );
    }

    let mut any_true = false;
    let mut any_false = false;
    let mut any_ambiguous = false;
    let mut narrowed_types = SmallVec::<[_; 1]>::new();

    for element in positive {
        match evaluator.evaluate(*element, other, branch, operator) {
            ComparisonResult::AlwaysTrue => any_true = true,
            ComparisonResult::AlwaysFalse => any_false = true,
            ComparisonResult::CanNarrow(narrowed) => {
                // Literal-string origin is a static proof, not a runtime object property. An
                // untrusted string can therefore equal a literal even when their static types
                // are disjoint. Keep its original proof instead of making that branch unreachable.
                if operator.condition_expects_equality(branch)
                    && original.is_disjoint_from(db, &evaluator.env, narrowed)
                    && original
                        .identity_comparison_truthiness(db, &evaluator.env, narrowed)
                        .may_be_true()
                {
                    return ComparisonResult::Ambiguous;
                }

                narrowed_types.push(narrowed);
            }
            ComparisonResult::Ambiguous => any_ambiguous = true,
        }
    }

    if any_ambiguous || (!narrowed_types.is_empty() && (any_true || any_false)) {
        return ComparisonResult::Ambiguous;
    }

    match (any_true, any_false) {
        (true, false) => ComparisonResult::AlwaysTrue,
        (false, true) => ComparisonResult::AlwaysFalse,
        (true, true) => ComparisonResult::Ambiguous,
        (false, false) => ComparisonResult::CanNarrow(
            IntersectionBuilder::new(db, &evaluator.env)
                .add_positive(original)
                .positive_elements(narrowed_types)
                .build(),
        ),
    }
}

/// Expand a type into its finite runtime alternatives when its comparison semantics are known.
///
/// Enum classes with custom comparison methods are deliberately not expanded because their members
/// may compare equal to values outside the enum domain.
fn finite_alternatives<'db>(
    db: &'db dyn Db,
    env: &ProgramEnvironment<'db>,
    ty: Type<'db>,
    operator: ComparisonOperator,
) -> Option<Vec<Type<'db>>> {
    match ty {
        Type::EnumComplement(complement) => {
            KnownComparisonSemantics::of_type(db, env, ty, operator)
                .is_some()
                .then(|| complement.remaining_literal_types(db, env))
        }
        Type::Intersection(intersection) => {
            let (comparison_type, complement) = if let Some(complement) =
                intersection.enum_complement(db, env)
            {
                (ty, complement)
            } else {
                if !intersection.positive(db).iter().any(|positive| {
                    matches!(positive.resolve_type_alias(db), Type::NewTypeInstance(_))
                }) {
                    return None;
                }

                let expanded = intersection.with_expanded_typevars_and_newtypes(db, env);
                let complement = match expanded {
                    Type::LiteralValue(literal) if literal.is_enum() => {
                        return KnownComparisonSemantics::of_type(db, env, expanded, operator)
                            .is_some()
                            .then(|| vec![expanded]);
                    }
                    Type::EnumComplement(complement) => complement,
                    Type::Intersection(intersection) => intersection.enum_complement(db, env)?,
                    _ => return None,
                };
                (expanded, complement)
            };
            KnownComparisonSemantics::of_type(db, env, comparison_type, operator)
                .is_some()
                .then(|| complement.remaining_literal_types(db, env))
        }
        Type::NewTypeInstance(newtype) => {
            let base = newtype.concrete_base_type(db);
            if base.is_enum(db, env) {
                finite_alternatives(db, env, base, operator)
            } else {
                None
            }
        }
        Type::NominalInstance(instance) if instance.has_known_class(db, KnownClass::Bool) => {
            Some(vec![Type::bool_literal(true), Type::bool_literal(false)])
        }
        Type::NominalInstance(instance)
            if KnownComparisonSemantics::of_type(db, env, ty, operator).is_some() =>
        {
            enum_member_literals(db, instance.class_literal(db, env), None).map(Iterator::collect)
        }
        _ => None,
    }
}

/// Return a constraint for literal pairs whose equality cannot be decided statically.
///
/// A concrete string or string-valued enum member can constrain a `LiteralString` operand.
/// In the reverse direction, the unknown string value places no constraint on the concrete operand.
fn narrow_literal_comparison<'db>(
    db: &'db dyn Db,
    env: &ProgramEnvironment<'db>,
    left: LiteralValueType<'db>,
    right: LiteralValueType<'db>,
    equality_is_positive: bool,
) -> ComparisonResult<'db> {
    match (left.kind(), right.kind()) {
        (LiteralValueTypeKind::LiteralString, LiteralValueTypeKind::String(_)) => {
            ComparisonResult::CanNarrow(Type::from(right).negate_if(db, env, !equality_is_positive))
        }
        (LiteralValueTypeKind::LiteralString, LiteralValueTypeKind::Enum(enum_literal)) => {
            narrow_literal_string_against_enum(db, env, enum_literal, equality_is_positive)
        }
        _ => ComparisonResult::Ambiguous,
    }
}

/// Narrow `LiteralString` against a string-valued enum member with inherited `str` semantics.
fn narrow_literal_string_against_enum<'db>(
    db: &'db dyn Db,
    env: &ProgramEnvironment<'db>,
    enum_literal: EnumLiteralType<'db>,
    equality_is_positive: bool,
) -> ComparisonResult<'db> {
    if KnownComparisonSemantics::of_type(
        db,
        env,
        Type::enum_literal(enum_literal),
        ComparisonOperator::Equality,
    ) != Some(KnownComparisonSemantics::Str)
    {
        return ComparisonResult::Ambiguous;
    }
    let Some(value @ Type::LiteralValue(_)) = enum_literal_value(db, env, enum_literal) else {
        return ComparisonResult::Ambiguous;
    };
    let Some(LiteralValueTypeKind::String(_)) = value.as_literal_value_kind() else {
        return ComparisonResult::Ambiguous;
    };
    let narrowed = UnionBuilder::new(db, env)
        .add(value)
        .add(Type::enum_literal(enum_literal))
        .build()
        .negate_if(db, env, !equality_is_positive);
    ComparisonResult::CanNarrow(narrowed)
}

/// Return the builtin comparison semantics assumed by unsafe equality narrowing.
fn unsafe_narrowable_builtin_semantics(db: &dyn Db, ty: Type) -> Option<KnownComparisonSemantics> {
    let Type::NominalInstance(instance) = ty.resolve_type_alias(db) else {
        return None;
    };

    if instance.has_known_class(db, KnownClass::Int) {
        Some(KnownComparisonSemantics::Int)
    } else if instance.has_known_class(db, KnownClass::Str) {
        Some(KnownComparisonSemantics::Str)
    } else if instance.has_known_class(db, KnownClass::Bytes) {
        Some(KnownComparisonSemantics::Bytes)
    } else {
        None
    }
}

/// Compare a literal with a non-literal type using their known runtime comparison semantics.
///
/// A literal on the non-target side can constrain the target only when the types overlap; matching
/// comparison implementations alone do not establish that the literal inhabits the target type.
fn compare_literal_to_other<'db>(
    evaluator: &ComparisonEvaluator<'db>,
    literal_type: Type<'db>,
    literal: LiteralValueTypeKind<'db>,
    other: Type<'db>,
    branch: ComparisonBranch,
    operator: ComparisonOperator,
    literal_operand: LiteralOperand,
) -> ComparisonResult<'db> {
    let db = evaluator.db;
    let env = evaluator.env.clone();
    let env = &env;

    if matches!(literal, LiteralValueTypeKind::LiteralString) {
        return match evaluator.comparison_semantics(other, operator) {
            Some(KnownComparisonSemantics::Str) => ComparisonResult::Ambiguous,
            Some(_) => compare_different_semantics(db, env, literal_type, other, operator),
            None => ComparisonResult::Ambiguous,
        };
    }

    let Some(literal_semantics) = KnownComparisonSemantics::of_literal(db, env, literal, operator)
    else {
        return ComparisonResult::Ambiguous;
    };
    let condition_expects_equality = operator.condition_expects_equality(branch);

    let literal_constraint = || {
        if !condition_expects_equality {
            ComparisonResult::CanNarrow(literal_type.negate(db, env))
        } else if matches!(literal, LiteralValueTypeKind::Enum(_))
            && literal_semantics != KnownComparisonSemantics::Object
        {
            // A plain string can compare equal to a `StrEnum` member.
            ComparisonResult::Ambiguous
        } else {
            ComparisonResult::CanNarrow(literal_type)
        }
    };

    // Treat broad builtin types as if only the builtin literal itself can compare equal. This is
    // intentionally unsafe: subclasses, including `bool` for `int`, can compare equal without
    // inhabiting the literal type. Explicitly typed subclasses do not take this path.
    if evaluator.soundness_policy.allow_unsafe_equality
        && condition_expects_equality
        && literal_operand == LiteralOperand::Other
        && let Some(other_semantics) = unsafe_narrowable_builtin_semantics(db, other)
    {
        return if literal_semantics == other_semantics {
            literal_constraint()
        } else {
            operator.result_from_equality(false)
        };
    }

    match evaluator.comparison_semantics(other, operator) {
        Some(other_semantics) if literal_semantics != other_semantics => {
            compare_different_semantics(db, env, literal_type, other, operator)
        }
        // Object equality compares identity. `NewType` operands are evaluated using their concrete
        // base before reaching this arm, so erased identities cannot make these types appear
        // disjoint here.
        Some(KnownComparisonSemantics::Object)
            if literal_semantics == KnownComparisonSemantics::Object
                && other.is_disjoint_from(db, env, literal_type) =>
        {
            ComparisonResult::from_bool(operator == ComparisonOperator::Inequality)
        }
        // Inherited builtin comparison semantics do not imply type overlap. For example, a final
        // `int` subclass can compare equal to `1` despite being disjoint from `Literal[1]`.
        Some(_)
            if literal_operand == LiteralOperand::Other
                && !other.is_disjoint_from(db, env, literal_type) =>
        {
            literal_constraint()
        }
        None if literal_operand == LiteralOperand::Other && !condition_expects_equality => {
            literal_constraint()
        }
        _ => ComparisonResult::Ambiguous,
    }
}

/// Compare types that inherit different builtin comparison implementations.
///
/// A base-class annotation can contain instances of a known subclass with a different
/// implementation. For example, `Sequence[object]` can contain tuples, so its inherited
/// `object.__eq__` cannot rule out equality with `tuple[()]`. Only consider known inheritance
/// here: hypothetical multiple-inheritance subclasses should not prevent the default equality
/// semantics from narrowing unrelated classes.
fn compare_different_semantics<'db>(
    db: &'db dyn Db,
    env: &ProgramEnvironment<'db>,
    left: Type<'db>,
    right: Type<'db>,
    operator: ComparisonOperator,
) -> ComparisonResult<'db> {
    // NoneType is final and inherits only from object. This common case does not need
    // ancestry checks, which would otherwise be repeated for each member of an optional enum.
    if left.is_none(db) || right.is_none(db) {
        return operator.result_from_equality(false);
    }

    match (left, right) {
        (Type::Intersection(intersection), other) | (other, Type::Intersection(intersection)) => {
            // An intersection can only compare equal if all of its positive elements can.
            intersection
                .positive(db)
                .iter()
                .map(|&element| compare_different_semantics(db, env, element, other, operator))
                .find(|result| *result != ComparisonResult::Ambiguous)
                .unwrap_or(ComparisonResult::Ambiguous)
        }
        (left, right)
            if let (Some(left_class), Some(right_class)) =
                (left.nominal_class(db, env), right.nominal_class(db, env))
                && (left_class.is_subtype_of_class_literal(db, right_class.class_literal(db))
                    || right_class
                        .is_subtype_of_class_literal(db, left_class.class_literal(db))) =>
        {
            ComparisonResult::Ambiguous
        }
        _ => operator.result_from_equality(false),
    }
}

/// Compare nominal instances when their inherited comparison implementations are known.
///
/// The result is definite only when the implementations cannot compare equal, or when both types
/// denote the same singleton, or when their fixed tuple elements have a definite comparison.
fn compare_nominal_instances<'db>(
    evaluator: &mut ComparisonEvaluator<'db>,
    left_instance: super::NominalInstanceType<'db>,
    right_instance: super::NominalInstanceType<'db>,
    operator: ComparisonOperator,
) -> ComparisonResult<'db> {
    let db = evaluator.db;
    let env = &evaluator.env;
    let left = Type::NominalInstance(left_instance);
    let right = Type::NominalInstance(right_instance);
    let Some(left_semantics) = evaluator.comparison_semantics(left, operator) else {
        return ComparisonResult::Ambiguous;
    };
    let Some(right_semantics) = evaluator.comparison_semantics(right, operator) else {
        return ComparisonResult::Ambiguous;
    };

    if left_semantics != right_semantics {
        return compare_different_semantics(db, env, left, right, operator);
    }

    if left_semantics == KnownComparisonSemantics::Object && left.is_disjoint_from(db, env, right) {
        return ComparisonResult::from_bool(operator == ComparisonOperator::Inequality);
    }

    if left == right && left.is_singleton(db, env) {
        ComparisonResult::from_bool(operator == ComparisonOperator::Equality)
    } else if left_semantics == KnownComparisonSemantics::Tuple
        && let Some(left_tuple) = left_instance.tuple_spec(db, env)
        && let Some(right_tuple) = right_instance.tuple_spec(db, env)
        && let Some(left_tuple) = left_tuple.as_fixed_length()
        && let Some(right_tuple) = right_tuple.as_fixed_length()
    {
        let left_elements = left_tuple.all_elements();
        let right_elements = right_tuple.all_elements();
        if left_elements.len() != right_elements.len() {
            return operator.result_from_equality(false);
        }

        let mut all_equal = true;
        for (&left, &right) in left_elements.iter().zip(right_elements) {
            match evaluate_container_element_equality(evaluator, left, right) {
                Truthiness::AlwaysTrue => {}
                Truthiness::AlwaysFalse => return operator.result_from_equality(false),
                Truthiness::Ambiguous | Truthiness::Uninhabited => all_equal = false,
            }
        }

        if all_equal {
            operator.result_from_equality(true)
        } else {
            ComparisonResult::Ambiguous
        }
    } else {
        ComparisonResult::Ambiguous
    }
}

fn evaluate_container_element_equality<'db>(
    evaluator: &mut ComparisonEvaluator<'db>,
    left: Type<'db>,
    right: Type<'db>,
) -> Truthiness {
    let db = evaluator.db;
    if left == right && left.is_singleton(db, &evaluator.env) {
        return Truthiness::AlwaysTrue;
    }

    match evaluator.evaluate(
        left,
        right,
        ComparisonBranch::Positive,
        ComparisonOperator::Equality,
    ) {
        ComparisonResult::AlwaysTrue => Truthiness::AlwaysTrue,
        // Known comparison semantics are reflexive, so a false result rules out shared runtime
        // identity. Static disjointness alone is insufficient because `NewType` and similar
        // wrappers can erase their distinction at runtime.
        ComparisonResult::AlwaysFalse
            if [left, right]
                .into_iter()
                .all(|ty| has_reflexive_equality_semantics(evaluator, ty)) =>
        {
            Truthiness::AlwaysFalse
        }
        _ => Truthiness::Ambiguous,
    }
}

#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
enum ComparisonOperator {
    Equality,
    Inequality,
}

impl ComparisonOperator {
    fn from_rich(op: RichCompareOperator) -> Option<Self> {
        match op {
            RichCompareOperator::Eq => Some(Self::Equality),
            RichCompareOperator::Ne => Some(Self::Inequality),
            _ => None,
        }
    }

    const fn dunder(self) -> &'static str {
        match self {
            ComparisonOperator::Equality => "__eq__",
            ComparisonOperator::Inequality => "__ne__",
        }
    }

    /// Return whether the selected branch requires the operands to compare equal.
    const fn condition_expects_equality(self, branch: ComparisonBranch) -> bool {
        matches!(
            (self, branch),
            (ComparisonOperator::Equality, ComparisonBranch::Positive)
                | (ComparisonOperator::Inequality, ComparisonBranch::Negative)
        )
    }

    fn result_from_equality<'db>(self, equal: bool) -> ComparisonResult<'db> {
        ComparisonResult::from_bool(match self {
            ComparisonOperator::Equality => equal,
            ComparisonOperator::Inequality => !equal,
        })
    }
}

/// A known builtin implementation that determines the runtime behavior of a comparison.
///
/// Runtime values with different known semantics cannot compare equal. The implementation inferred
/// for a static type may differ from that of a known subclass; see
/// [`compare_different_semantics`]. Types with custom or otherwise unknown comparison methods are not
/// assigned a value of this enum.
#[derive(Debug, Copy, Clone, PartialEq, Eq, get_size2::GetSize)]
enum KnownComparisonSemantics {
    Object,
    Int,
    Str,
    Bytes,
    Tuple,
    List,
    Dict,
}

impl KnownComparisonSemantics {
    /// Determine the builtin comparison implementation inherited by `ty`.
    ///
    /// Returns `None` when dunder lookup finds custom or conflicting comparison behavior.
    fn of_type<'db>(
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        ty: Type<'db>,
        operator: ComparisonOperator,
    ) -> Option<Self> {
        Self::of_type_with_policy(
            db,
            env,
            ty,
            operator,
            ComparisonSoundnessPolicy::CONSERVATIVE,
        )
    }

    /// Determine comparison semantics, optionally assuming that subclasses do not override the
    /// inherited comparison method.
    fn of_type_with_policy<'db>(
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        ty: Type<'db>,
        operator: ComparisonOperator,
        soundness_policy: ComparisonSoundnessPolicy,
    ) -> Option<Self> {
        match ty {
            Type::LiteralValue(literal) => Self::of_literal(db, env, literal.kind(), operator),
            Type::ClassLiteral(class)
                if let metaclass @ Type::ClassLiteral(_) = class.metaclass(db) =>
            {
                class_comparison_semantics(db, env.program(db), metaclass, operator)
            }
            // A subclass of C may use a subclass of C's metaclass. In strict mode we can
            // rely on its comparison method only if the metaclass itself is final.
            Type::SubclassOf(subclass)
                if let SubclassOfInner::Class(class) = subclass.subclass_of()
                    && let Type::ClassLiteral(metaclass) =
                        class.inferred_metaclass(db).for_inheritance(db, env)
                    && (soundness_policy.allow_unsafe_equality || metaclass.is_final(db)) =>
            {
                class_comparison_semantics(
                    db,
                    env.program(db),
                    Type::ClassLiteral(metaclass),
                    operator,
                )
            }
            Type::TypedDict(_) => Some(Self::Dict),
            Type::EnumComplement(complement) => Self::of_instance(
                db,
                env,
                complement.enum_class(db).to_non_generic_instance(db, env),
                operator,
            ),
            Type::Intersection(intersection)
                if let Some(complement) = intersection.enum_complement(db, env) =>
            {
                let instance = complement.enum_class(db).to_non_generic_instance(db, env);
                Self::of_instance(db, env, instance, operator)
            }
            Type::Intersection(intersection) => {
                let mut semantics = intersection.positive(db).iter().map(|element| {
                    Self::of_type_with_policy(db, env, *element, operator, soundness_policy)
                });
                let first = semantics.next().flatten()?;
                semantics
                    .all(|semantics| semantics == Some(first))
                    .then_some(first)
            }
            Type::NominalInstance(instance)
                if instance.class(db, env).is_final(db)
                    || soundness_policy.allow_unsafe_equality
                        && (
                            // `object` can contain values whose classes define their own comparison
                            // method, so treating it as exact would incorrectly eliminate those values.
                            !instance.has_known_class(db, KnownClass::Object)
                        ) =>
            {
                Self::of_instance(db, env, ty, operator)
            }
            Type::SpecialForm(special_form) => KnownComparisonSemantics::of_type_with_policy(
                db,
                env,
                special_form.instance_fallback(db, env),
                operator,
                soundness_policy,
            ),
            Type::KnownInstance(instance) => KnownComparisonSemantics::of_instance(
                db,
                env,
                instance.instance_fallback(db, env),
                operator,
            ),
            _ => None,
        }
    }

    /// Return the builtin comparison implementation used by a literal value.
    fn of_literal<'db>(
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        literal: LiteralValueTypeKind<'db>,
        operator: ComparisonOperator,
    ) -> Option<Self> {
        match literal {
            LiteralValueTypeKind::Int(_) | LiteralValueTypeKind::Bool(_) => Some(Self::Int),
            LiteralValueTypeKind::String(_) | LiteralValueTypeKind::LiteralString => {
                Some(Self::Str)
            }
            LiteralValueTypeKind::Bytes(_) => Some(Self::Bytes),
            LiteralValueTypeKind::Enum(enum_literal) => {
                Self::of_instance(db, env, enum_literal.enum_class_instance(db, env), operator)
            }
        }
    }

    /// Return the builtin comparison implementation inherited by an instance.
    ///
    /// Returns `None` when lookup finds custom comparison behavior.
    fn of_instance<'db>(
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        instance: Type<'db>,
        operator: ComparisonOperator,
    ) -> Option<Self> {
        instance.nominal_class(db, env)?;
        class_comparison_semantics(
            db,
            env.program(db),
            instance.to_meta_type(db, env),
            operator,
        )
    }
}

/// Classify the implementation once per class so every enum member can reuse it.
#[salsa::tracked(returns(copy), cycle_initial=|_, _, _, _, _, _| None, heap_size=ruff_memory_usage::heap_size)]
fn class_comparison_semantics<'db>(
    db: &'db dyn Db,
    program: Program<'db>,
    class: Type<'db>,
    operator: ComparisonOperator,
) -> Option<KnownComparisonSemantics> {
    let env = &ProgramEnvironment::from_program(program);
    let dunder = lookup_dunder(db, env, class, operator.dunder())?;

    if dunder.place.is_undefined() {
        return match operator {
            ComparisonOperator::Equality => Some(KnownComparisonSemantics::Object),
            // Typeshed omits `__ne__` for builtins like `list`, `tuple`, and `dict` whose
            // inequality negates equality. Custom equality remains unknown.
            ComparisonOperator::Inequality => {
                class_comparison_semantics(db, program, class, ComparisonOperator::Equality)
            }
        };
    }

    for (known_class, semantics) in [
        (KnownClass::Int, KnownComparisonSemantics::Int),
        (KnownClass::Str, KnownComparisonSemantics::Str),
        (KnownClass::Bytes, KnownComparisonSemantics::Bytes),
        (KnownClass::Tuple, KnownComparisonSemantics::Tuple),
        (KnownClass::List, KnownComparisonSemantics::List),
        (KnownClass::Dict, KnownComparisonSemantics::Dict),
    ] {
        if same_member_implementation(
            db,
            dunder,
            lookup_dunder(
                db,
                env,
                known_class.to_class_literal(db, env),
                operator.dunder(),
            )?,
        ) {
            return Some(semantics);
        }
    }
    None
}

/// Return whether equality on `ty` is reflexive and therefore rules out shared identity when false.
fn has_reflexive_equality_semantics<'db>(
    evaluator: &ComparisonEvaluator<'db>,
    ty: Type<'db>,
) -> bool {
    // `comparison_semantics` identifies a single builtin comparison implementation. The evaluator
    // normally distributes unions before that lookup, but this check receives the original operands.
    // A union such as `Literal[1, "a"]` has reflexive equality in every alternative without sharing
    // one comparison implementation, so check each alternative here.
    if let Type::Union(union) = ty.resolve_type_alias(evaluator.db) {
        return union
            .elements(evaluator.db)
            .iter()
            .all(|element| has_reflexive_equality_semantics(evaluator, *element));
    }
    evaluator
        .comparison_semantics(ty, ComparisonOperator::Equality)
        .is_some()
}

/// Return whether `ty` is a singleton whose comparison uses object identity semantics.
fn has_known_identity_comparison_semantics<'db>(
    db: &'db dyn Db,
    env: &ProgramEnvironment<'db>,
    ty: Type<'db>,
    operator: ComparisonOperator,
) -> bool {
    match ty {
        Type::FunctionLiteral(_) | Type::ModuleLiteral(_) => true,
        _ => {
            ty.is_singleton(db, env)
                && KnownComparisonSemantics::of_type(db, env, ty, operator)
                    == Some(KnownComparisonSemantics::Object)
        }
    }
}

/// Return whether two looked-up members originate from the same implementation.
fn same_member_implementation(
    db: &dyn Db,
    left: PlaceAndQualifiers<'_>,
    right: PlaceAndQualifiers<'_>,
) -> bool {
    if left.qualifiers != right.qualifiers {
        return false;
    }

    match (
        left.ignore_possibly_undefined()
            .and_then(Type::as_function_literal),
        right
            .ignore_possibly_undefined()
            .and_then(Type::as_function_literal),
    ) {
        (Some(left), Some(right)) => left.literal(db) == right.literal(db),
        _ => left == right,
    }
}

/// Look up a comparison method in the class's MRO, excluding `object`'s identity fallback.
fn lookup_dunder<'db>(
    db: &'db dyn Db,
    env: &ProgramEnvironment<'db>,
    ty: Type<'db>,
    name: &'static str,
) -> Option<PlaceAndQualifiers<'db>> {
    ty.find_name_in_mro_with_policy(db, env, name, MemberLookupPolicy::MRO_NO_OBJECT_FALLBACK)
}

/// Return the comparison result for two literals when their runtime values determine it.
///
/// This accounts for integer/boolean equality, enum aliases or enum values, and reflexive custom
/// enum comparison methods with a definite return type. `None` means comparison behavior is
/// insufficiently known to produce a definitive result.
fn known_literal_equality<'db>(
    db: &'db dyn Db,
    env: &ProgramEnvironment<'db>,
    left: LiteralValueTypeKind<'db>,
    right: LiteralValueTypeKind<'db>,
    operator: ComparisonOperator,
) -> Option<bool> {
    if let (LiteralValueTypeKind::Enum(left_enum), LiteralValueTypeKind::Enum(right_enum)) =
        (left, right)
        && same_enum_member(db, left_enum, right_enum)
        && KnownComparisonSemantics::of_instance(
            db,
            env,
            left_enum.enum_class_instance(db, env),
            operator,
        )
        .is_none()
        && let Ok(bindings) = Type::enum_literal(left_enum).try_call_dunder_with_policy(
            db,
            env,
            operator.dunder(),
            &mut CallArguments::positional([Type::unknown()]),
            TypeContext::default(),
            MemberLookupPolicy::MRO_NO_OBJECT_FALLBACK
                | MemberLookupPolicy::MRO_NO_INT_OR_STR_LOOKUP,
        )
        && let Some(result) = bindings
            .return_type(db, env)
            .as_literal_value()
            .and_then(LiteralValueType::as_bool)
    {
        return Some(result == (operator == ComparisonOperator::Equality));
    }

    match (left, right) {
        (LiteralValueTypeKind::Int(left), LiteralValueTypeKind::Int(right)) => {
            Some(left.as_i64() == right.as_i64())
        }
        (LiteralValueTypeKind::Bool(left), LiteralValueTypeKind::Bool(right)) => {
            Some(left == right)
        }
        (LiteralValueTypeKind::Int(left), LiteralValueTypeKind::Bool(right))
        | (LiteralValueTypeKind::Bool(right), LiteralValueTypeKind::Int(left)) => {
            Some(left.as_i64() == i64::from(right))
        }
        (LiteralValueTypeKind::String(left), LiteralValueTypeKind::String(right)) => {
            Some(left.value(db) == right.value(db))
        }
        (LiteralValueTypeKind::Bytes(left), LiteralValueTypeKind::Bytes(right)) => {
            Some(left.value(db) == right.value(db))
        }
        (LiteralValueTypeKind::Enum(left), LiteralValueTypeKind::Enum(right)) => {
            let left_semantics = KnownComparisonSemantics::of_instance(
                db,
                env,
                left.enum_class_instance(db, env),
                operator,
            )?;
            let right_semantics = KnownComparisonSemantics::of_instance(
                db,
                env,
                right.enum_class_instance(db, env),
                operator,
            )?;
            if left_semantics != right_semantics {
                return Some(false);
            }
            if same_enum_member(db, left, right) {
                return Some(true);
            }
            let enum_class = left.enum_class_literal(db);
            if enum_class == right.enum_class_literal(db) && !enum_class.aliases_are_known(db) {
                return None;
            }
            if left_semantics == KnownComparisonSemantics::Object {
                return Some(false);
            }
            known_literal_equality(
                db,
                env,
                enum_literal_value(db, env, left)?.as_literal_value_kind()?,
                enum_literal_value(db, env, right)?.as_literal_value_kind()?,
                ComparisonOperator::Equality,
            )
        }
        (LiteralValueTypeKind::Enum(enum_literal), other)
        | (other, LiteralValueTypeKind::Enum(enum_literal)) => {
            let enum_semantics = KnownComparisonSemantics::of_instance(
                db,
                env,
                enum_literal.enum_class_instance(db, env),
                operator,
            )?;
            if enum_semantics != KnownComparisonSemantics::of_literal(db, env, other, operator)? {
                return Some(false);
            }
            known_literal_equality(
                db,
                env,
                enum_literal_value(db, env, enum_literal)?.as_literal_value_kind()?,
                other,
                ComparisonOperator::Equality,
            )
        }
        (
            LiteralValueTypeKind::LiteralString,
            LiteralValueTypeKind::LiteralString | LiteralValueTypeKind::String(_),
        )
        | (LiteralValueTypeKind::String(_), LiteralValueTypeKind::LiteralString) => None,
        (left, right) => {
            let left_semantics = KnownComparisonSemantics::of_literal(db, env, left, operator)?;
            let right_semantics = KnownComparisonSemantics::of_literal(db, env, right, operator)?;
            (left_semantics != right_semantics).then_some(false)
        }
    }
}

/// Return the statically known runtime value of an enum member.
///
/// Custom enum construction can replace the declared value, so members of such enums return `None`.
fn enum_literal_value<'db>(
    db: &'db dyn Db,
    env: &ProgramEnvironment<'db>,
    literal: EnumLiteralType<'db>,
) -> Option<Type<'db>> {
    let enum_class_literal = literal.enum_class_literal(db);
    let metadata = enum_metadata(db, enum_class_literal.class_literal(db))?;
    let name = enum_class_literal.resolve_member(db, literal.name(db))?;
    metadata.concrete_value_type(db, env, name)
}

/// Return whether two enum literals resolve to the same member, including aliases.
fn same_enum_member<'db>(
    db: &'db dyn Db,
    left: EnumLiteralType<'db>,
    right: EnumLiteralType<'db>,
) -> bool {
    let enum_class_literal = left.enum_class_literal(db);
    if enum_class_literal != right.enum_class_literal(db) {
        return false;
    }
    enum_class_literal.resolve_member(db, left.name(db))
        == enum_class_literal.resolve_member(db, right.name(db))
}
