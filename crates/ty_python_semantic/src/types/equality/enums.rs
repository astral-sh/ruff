//! Equality reasoning for enum value domains without expanding member unions.

use ruff_python_ast::name::Name;
use rustc_hash::FxHashSet;
use ty_python_core::Truthiness;

use crate::types::literal::IntLiteralType;
use crate::types::{
    EnumClassLiteral, EnumComplementType, EnumLiteralType, IntersectionBuilder, IntersectionType,
    LiteralValueType, LiteralValueTypeKind, Type, UnionBuilder,
};
use crate::{Db, FxOrderMap, FxOrderSet, ProgramEnvironment};

use super::{
    ComparisonBranch, ComparisonEvaluator, ComparisonGoal, ComparisonOperator, ComparisonResult,
    KnownComparisonSemantics, RichCompareOperator, combine_definite_truthiness, enum_literal_value,
    evaluate_against_results, evaluate_target_union,
};

/// Compare enum values without checking every pair of members.
///
/// If either side also contains other values, compare those values normally.
///
/// Return `None` when the enum comparison does not apply.
pub(super) fn evaluate_enum_comparison<'db>(
    evaluator: &mut ComparisonEvaluator<'db>,
    target: Type<'db>,
    other: Type<'db>,
    branch: ComparisonBranch,
    operator: ComparisonOperator,
) -> Option<ComparisonResult<'db>> {
    let db = evaluator.db;
    let env = evaluator.env.clone();
    evaluate_enum_domains(db, &env, target, other, branch, operator).or_else(|| {
        PartitionedEnumComparison::new(db, &env, target, other, branch, operator).map(
            |comparison| match comparison.evaluate(evaluator, branch, operator) {
                ComparisonResult::CanNarrow(narrowed)
                    if narrowed == target.resolve_type_alias(db) =>
                {
                    ComparisonResult::Ambiguous
                }
                result => result,
            },
        )
    })
}

/// Recognize a comparison such as `code == other.value`, where one operand is a
/// whole enum and the other lists its distinct scalar values in declaration order.
/// Each literal then matches exactly one member and differs from at least one.
fn complete_enum_values<'db>(
    db: &'db dyn Db,
    env: &ProgramEnvironment<'db>,
    left: Type<'db>,
    right: Type<'db>,
    operator: ComparisonOperator,
) -> Option<&'db [Type<'db>]> {
    let (instance, values) = match (left, right) {
        (Type::NominalInstance(instance), Type::Union(values))
        | (Type::Union(values), Type::NominalInstance(instance)) => (instance, values.elements(db)),
        _ => return None,
    };
    let [Type::LiteralValue(first), _, ..] = values else {
        return None;
    };
    if !first.is_concrete_builtin() {
        return None;
    }
    let class = instance.class_literal(db, env).into_enum_class(db)?;
    if values.len() != class.member_count(db)
        || Type::NominalInstance(instance)
            != class.class_literal(db).to_non_generic_instance(db, env)
    {
        return None;
    }
    let keys = same_enum_comparison_profile(db, class, operator);
    if !keys.members_are_exhaustive
        || keys.comparison_keys != Some(SameEnumComparisonKeys::Distinct)
    {
        return None;
    }
    let profile = enum_class_key_profile(db, class, operator);
    let semantics = profile.semantics?;
    for ((_, key), &value) in profile.members.iter().zip(values) {
        if (*key)? != enum_comparison_key(semantics, value)? {
            return None;
        }
    }
    Some(values)
}

/// Pairs whose truthiness is ambiguous because the enum contains a matching member
/// and a different member. Inference can proceed directly to rich comparison dispatch.
pub(in crate::types) fn enum_value_comparison_pairs<'db>(
    db: &'db dyn Db,
    env: &ProgramEnvironment<'db>,
    left: Type<'db>,
    right: Type<'db>,
    op: RichCompareOperator,
) -> Option<impl Iterator<Item = (Type<'db>, Type<'db>)>> {
    let operator = ComparisonOperator::from_rich(op)?;
    let left = left.resolve_type_alias(db);
    let right = right.resolve_type_alias(db);
    let values = complete_enum_values(db, env, left, right, operator)?;
    Some(values.iter().map(move |&value| {
        if left.is_union() {
            (value, right)
        } else {
            (left, value)
        }
    }))
}

pub(super) fn enum_value_constraint<'db>(
    db: &'db dyn Db,
    env: &ProgramEnvironment<'db>,
    target: Type<'db>,
    other: Type<'db>,
    operator: ComparisonOperator,
    branch: ComparisonBranch,
) -> Option<Type<'db>> {
    let target = target.resolve_type_alias(db);
    let values = complete_enum_values(db, env, target, other, operator)?;
    if operator.condition_expects_equality(branch) || !target.is_union() {
        // Every value survives. Record the current domain so a later control-flow
        // join can combine this constraint with those from other branches.
        return Some(target);
    }

    // Every literal excluded by the first member survives the second. Combining these
    // two results preserves the ordinary evaluator's union order, which matters, for
    // example, when the literal is used to index a tuple.
    let results = values[..2].iter().map(|&matching| {
        evaluate_target_union(db, env, values, branch, |literal| {
            operator.result_from_equality(literal == matching)
        })
    });
    evaluate_against_results(db, env, target, branch, results).constraint(branch)
}

/// Compare values that are all enum members.
///
/// Describe the result using enum members only. Do not copy other restrictions from one side to
/// the other.
fn evaluate_enum_domains<'db>(
    db: &'db dyn Db,
    env: &ProgramEnvironment<'db>,
    target: Type<'db>,
    other: Type<'db>,
    branch: ComparisonBranch,
    operator: ComparisonOperator,
) -> Option<ComparisonResult<'db>> {
    let target = EnumDomainSet::from_type(db, env, target)?;
    let other = EnumDomainSet::from_type(db, env, other)?;
    if let (Some(target), Some(other)) = (target.single(), other.single())
        && target.enum_class == other.enum_class
    {
        return SameEnumComparison::new(db, target.clone(), other.clone(), operator)
            .evaluate(db, env, branch, operator);
    }

    ProjectedEnumComparison::new(db, target, &other, operator)?.evaluate(db, env, branch, operator)
}

/// Compare unions that contain enums and other values.
///
/// Compare enum members together and compare other values normally. Values such as `None`,
/// `Any`, or a matching string can also affect which values match.
///
/// Compare the enum members only once.
///
/// ```python
/// from enum import StrEnum
///
/// class Left(StrEnum):
///     SHARED = "shared"
///     LEFT = "left"
///
/// class Right(StrEnum):
///     SHARED = "shared"
///     RIGHT = "right"
///
/// def compare(left: Left | None, right: Right | None):
///     if left == right:
///         reveal_type(left)   # Literal[Left.SHARED] | None
///         reveal_type(right)  # Literal[Right.SHARED] | None
/// ```
struct PartitionedEnumComparison<'db> {
    target: EnumDomainPartition<'db>,
    other: EnumDomainPartition<'db>,
    other_type: Type<'db>,
    enum_result: ComparisonResult<'db>,
}

impl<'db> PartitionedEnumComparison<'db> {
    /// Prepare a comparison when both sides contain enums and at least one side also contains
    /// another value.
    ///
    /// Return `None` if either enum has unsupported comparison behavior.
    fn new(
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        target: Type<'db>,
        other: Type<'db>,
        branch: ComparisonBranch,
        operator: ComparisonOperator,
    ) -> Option<Self> {
        if !matches!(target.resolve_type_alias(db), Type::Union(_))
            && !matches!(other.resolve_type_alias(db), Type::Union(_))
        {
            return None;
        }

        let target = EnumDomainPartition::from_type(db, env, target)?;
        let other_type = other;
        let other = EnumDomainPartition::from_type(db, env, other)?;

        if !target.has_other_values() && !other.has_other_values() {
            return None;
        }

        let enum_result =
            evaluate_enum_domains(db, env, target.enum_type, other.enum_type, branch, operator)?;

        Some(Self {
            target,
            other,
            other_type,
            enum_result,
        })
    }

    /// Reuse the saved enum result and compare all other values normally.
    fn evaluate_pair(
        &self,
        evaluator: &mut ComparisonEvaluator<'db>,
        target: Type<'db>,
        other: Type<'db>,
        branch: ComparisonBranch,
        operator: ComparisonOperator,
    ) -> ComparisonResult<'db> {
        if target == self.target.enum_type && other == self.other.enum_type {
            self.enum_result
        } else {
            evaluator.evaluate(target, other, branch, operator)
        }
    }

    /// Compare one possible value with the other side.
    ///
    /// Compare `Any` and `Unknown` with the whole union so neither is narrowed by separate values.
    ///
    /// Return whether the result is certain or which values can still match.
    fn evaluate_against_other(
        &self,
        evaluator: &mut ComparisonEvaluator<'db>,
        target: Type<'db>,
        branch: ComparisonBranch,
        operator: ComparisonOperator,
    ) -> ComparisonResult<'db> {
        let db = evaluator.db;
        if let [other] = self.other.alternatives.as_slice() {
            return self.evaluate_pair(evaluator, target, *other, branch, operator);
        }

        if evaluator.goal == ComparisonGoal::Truthiness {
            return combine_definite_truthiness(
                self.other
                    .alternatives
                    .iter()
                    .map(|other| self.evaluate_pair(evaluator, target, *other, branch, operator)),
            );
        }

        let env = evaluator.env.clone();
        if matches!(target.resolve_type_alias(db), Type::Dynamic(_)) {
            return evaluator.evaluate(target, self.other_type, branch, operator);
        }

        evaluate_against_results(
            db,
            &env,
            target,
            branch,
            self.other
                .alternatives
                .iter()
                .map(|other| self.evaluate_pair(evaluator, target, *other, branch, operator)),
        )
    }

    /// Compare all possible values.
    ///
    /// If no member of an enum can match, exclude it from the other possible values.
    ///
    /// Return whether the result is certain or which values can still match.
    fn evaluate(
        &self,
        evaluator: &mut ComparisonEvaluator<'db>,
        branch: ComparisonBranch,
        operator: ComparisonOperator,
    ) -> ComparisonResult<'db> {
        let db = evaluator.db;
        if let [target] = self.target.alternatives.as_slice() {
            return self.evaluate_against_other(evaluator, *target, branch, operator);
        }

        if evaluator.goal == ComparisonGoal::Truthiness {
            return combine_definite_truthiness(
                self.target.alternatives.iter().map(|target| {
                    self.evaluate_against_other(evaluator, *target, branch, operator)
                }),
            );
        }

        let env = evaluator.env.clone();
        let mut narrowed_enum = None;
        let result = evaluate_target_union(db, &env, &self.target.alternatives, branch, |target| {
            let result = self.evaluate_against_other(evaluator, target, branch, operator);
            if target == self.target.enum_type
                && let ComparisonResult::CanNarrow(narrowed) = result
                && narrowed != target
            {
                narrowed_enum = Some(narrowed);
            }
            result
        });

        if let ComparisonResult::CanNarrow(narrowed) = result
            && let Some(narrowed_enum) = narrowed_enum
            && let Some(domains) = EnumDomainSet::from_type(db, &env, self.target.enum_type)
        {
            let excluded = domains
                .domains
                .iter()
                .fold(UnionBuilder::new(db, &env), |builder, domain| {
                    let domain_type = domain.restriction_type(db, &env);
                    if domain_type.is_disjoint_from(db, &env, narrowed_enum) {
                        builder.add(domain_type)
                    } else {
                        builder
                    }
                })
                .build();
            if !excluded.is_never() {
                return ComparisonResult::CanNarrow(
                    IntersectionBuilder::new(db, &env)
                        .add_positive(narrowed)
                        .add_negative(excluded)
                        .build(),
                );
            }
        }

        result
    }
}

/// A guard against a member of the same enum has a boolean result if we can
/// model the comparison. Avoid inferring it on a union of all remaining members.
pub(in crate::types) fn complement_member_truthiness<'db>(
    db: &'db dyn Db,
    env: &ProgramEnvironment<'db>,
    left: Type<'db>,
    right: Type<'db>,
    op: RichCompareOperator,
) -> Option<Truthiness> {
    let operator = ComparisonOperator::from_rich(op)?;
    let ((Type::EnumComplement(complement), member) | (member, Type::EnumComplement(complement))) =
        (left, right)
    else {
        return None;
    };
    if member.as_enum_literal()?.enum_class_literal(db) != complement.enum_class_literal(db)
        || !complement.rest(db).is_empty()
    {
        return None;
    }
    let mut seen = FxHashSet::default();
    let left = EnumValueSet::from_type(db, env, left, &mut seen)?;
    let right = EnumValueSet::from_type(db, env, right, &mut seen)?;
    let comparison = SameEnumComparison::new(db, left, right, operator);
    // With distinct keys every member pair has a definite boolean result. Otherwise
    // an ambiguous pair can take its result type from the comparison method.
    if comparison.profile.comparison_keys != Some(SameEnumComparisonKeys::Distinct) {
        return None;
    }
    comparison.truthiness(db, operator)
}

/// Two non-empty value domains from the same enum and the semantics used to compare them.
///
/// This representation avoids constructing and pairwise comparing unions of every declared
/// member.
struct SameEnumComparison<'db> {
    left: EnumValueSet<'db>,
    right: EnumValueSet<'db>,
    profile: SameEnumComparisonProfile,
}

impl<'db> SameEnumComparison<'db> {
    fn new(
        db: &'db dyn Db,
        left: EnumValueSet<'db>,
        right: EnumValueSet<'db>,
        operator: ComparisonOperator,
    ) -> Self {
        debug_assert_eq!(left.enum_class, right.enum_class);
        let enum_class = left.enum_class;

        Self {
            left,
            right,
            profile: same_enum_comparison_profile(db, enum_class, operator),
        }
    }

    /// Return `None` only when comparison behavior is custom or otherwise unmodeled.
    fn truthiness(&self, db: &'db dyn Db, operator: ComparisonOperator) -> Option<Truthiness> {
        let comparison_keys = self.profile.comparison_keys?;
        let members_are_exhaustive = self.profile.members_are_exhaustive;
        let domains_are_closed = self.left.is_closed(members_are_exhaustive)
            && self.right.is_closed(members_are_exhaustive);
        let equality = if domains_are_closed
            && !self.left.overlaps(&self.right, db)
            && (comparison_keys == SameEnumComparisonKeys::Distinct
                || self.scalar_keys_are_disjoint(db, operator))
        {
            Truthiness::AlwaysFalse
        } else if self.left.is_singleton(db, members_are_exhaustive)
            && self.right.is_singleton(db, members_are_exhaustive)
            && self.left.overlaps(&self.right, db)
        {
            Truthiness::AlwaysTrue
        } else {
            Truthiness::Ambiguous
        };

        Some(equality.negate_if(operator == ComparisonOperator::Inequality))
    }

    /// Return whether both operands have known, disjoint scalar values, even if another
    /// member of the enum has an unknown or repeated value.
    fn scalar_keys_are_disjoint(&self, db: &'db dyn Db, operator: ComparisonOperator) -> bool {
        let class = self.left.enum_class;
        let profile = enum_class_key_profile(db, class, operator);
        let names = class.member_names(db);
        // The profile stores keys in canonical member order. Look up literals directly so a
        // comparison of two members doesn't scan the entire enum.
        let key = |name: &Name| {
            let index = names.get_index_of(name)?;
            profile.members[index].1
        };
        let (smaller, larger) = if self.left.member_count(db) <= self.right.member_count(db) {
            (&self.left, &self.right)
        } else {
            (&self.right, &self.left)
        };

        if let EnumValueSetMembers::One { name, .. } = &smaller.members {
            let Some(single) = key(name) else {
                return false;
            };
            return larger
                .all_members_satisfy(db, |name| key(name).is_some_and(|other| single != other));
        }

        let mut keys = FxHashSet::default();
        smaller.all_members_satisfy(db, |name| {
            let Some(key) = key(name) else {
                return false;
            };
            keys.insert(key);
            true
        }) && larger
            .all_members_satisfy(db, |name| key(name).is_some_and(|key| !keys.contains(&key)))
    }

    fn evaluate(
        &self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        branch: ComparisonBranch,
        operator: ComparisonOperator,
    ) -> Option<ComparisonResult<'db>> {
        match self.truthiness(db, operator)? {
            Truthiness::Uninhabited => Some(ComparisonResult::CanNarrow(Type::Never)),
            Truthiness::AlwaysTrue => Some(ComparisonResult::AlwaysTrue),
            Truthiness::AlwaysFalse => Some(ComparisonResult::AlwaysFalse),
            Truthiness::Ambiguous if !self.supports_domain_narrowing() => {
                Some(ComparisonResult::Ambiguous)
            }
            Truthiness::Ambiguous if operator.condition_expects_equality(branch) => Some(
                ComparisonResult::CanNarrow(self.right.restriction_type(db, env)),
            ),
            Truthiness::Ambiguous => Some(self.right.singleton_type(db).map_or(
                ComparisonResult::Ambiguous,
                |singleton| {
                    ComparisonResult::CanNarrow(
                        IntersectionBuilder::new(db, env)
                            .add_positive(self.left.restriction_type(db, env))
                            .add_negative(singleton)
                            .build(),
                    )
                },
            )),
        }
    }

    /// Return whether equality can soundly transfer the right-hand enum restriction to the left.
    ///
    /// The right domain must be closed, and the left must either be closed as well or use identity
    /// comparison, for which undeclared runtime members cannot equal a declared member.
    fn supports_domain_narrowing(&self) -> bool {
        matches!(
            self.profile.comparison_keys,
            Some(SameEnumComparisonKeys::Distinct)
        ) && self.right.is_closed(self.profile.members_are_exhaustive)
            && (self.left.is_closed(self.profile.members_are_exhaustive)
                || self.profile.members_compare_by_identity)
    }
}

/// The enum-member values represented by an operand, excluding non-enum intersection state.
///
/// This is an upper bound on the operand's enum values. Gradual and nominal rest components can
/// make the operand more specific, but they must never be transferred to the other operand by an
/// equality constraint.
#[derive(Clone)]
struct EnumValueSet<'db> {
    enum_class: EnumClassLiteral<'db>,
    members: EnumValueSetMembers<'db>,
}

/// Compact representation of the member names admitted by an [`EnumValueSet`].
#[derive(Clone)]
enum EnumValueSetMembers<'db> {
    /// The entire enum domain, including undeclared runtime values when the enum is open.
    All,
    /// One canonical member name after resolving aliases, and whether its literal is promotable.
    One { name: &'db Name, promotable: bool },
    /// An exact set of canonical member names and their literal promotability.
    Included(FxOrderMap<&'db Name, bool>),
    /// The enum domain except for the declared members excluded by an enum complement.
    AllExcept(EnumComplementType<'db>),
}

impl<'db> EnumValueSet<'db> {
    /// Extract only structural enum membership facts from `ty`.
    ///
    /// This deliberately does not use subtyping: extra nominal restrictions must not be
    /// transferred to the other comparison operand.
    fn from_type(
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        ty: Type<'db>,
        active_types: &mut FxHashSet<Type<'db>>,
    ) -> Option<Self> {
        fn from_type_inner<'db>(
            db: &'db dyn Db,
            env: &ProgramEnvironment<'db>,
            ty: Type<'db>,
            active_types: &mut FxHashSet<Type<'db>>,
        ) -> Option<EnumValueSet<'db>> {
            let value_set = match ty.resolve_type_alias(db) {
                Type::LiteralValue(literal) => {
                    let LiteralValueTypeKind::Enum(enum_literal) = literal.kind() else {
                        return None;
                    };
                    let enum_class = enum_literal.enum_class_literal(db);
                    let name = enum_class.resolve_member(db, enum_literal.name(db))?;
                    EnumValueSet {
                        enum_class,
                        members: EnumValueSetMembers::One {
                            name,
                            promotable: literal.is_promotable(),
                        },
                    }
                }
                Type::NominalInstance(instance) => EnumValueSet {
                    enum_class: instance.class_literal(db, env).into_enum_class(db)?,
                    members: EnumValueSetMembers::All,
                },
                Type::NewTypeInstance(newtype) => {
                    EnumValueSet::from_type(db, env, newtype.concrete_base_type(db), active_types)?
                }
                Type::EnumComplement(complement) => EnumValueSet {
                    enum_class: complement.enum_class_literal(db),
                    members: EnumValueSetMembers::AllExcept(complement),
                },
                Type::Union(union) => {
                    EnumValueSet::from_union(db, env, union.elements(db), active_types)?
                }
                Type::Intersection(intersection) => {
                    EnumValueSet::from_intersection(db, env, intersection, active_types)?
                }
                _ => return None,
            };
            (value_set.member_count(db) > 0).then_some(value_set)
        }

        // A cycle prevents extracting a finite enum domain, so fall back to general comparison.
        if !active_types.insert(ty) {
            return None;
        }
        let value_set = from_type_inner(db, env, ty, active_types);
        active_types.remove(&ty);
        value_set
    }

    /// Extract an exact included-member set from a union of enum domains.
    ///
    /// Whole-domain and complement arms are rejected because they are not exact included sets.
    fn from_union(
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        elements: &[Type<'db>],
        active_types: &mut FxHashSet<Type<'db>>,
    ) -> Option<Self> {
        let mut enum_class = None;
        let mut included = FxOrderMap::default();
        for element in elements {
            let value_set = Self::from_type(db, env, *element, active_types)?;
            if let Some(enum_class) = enum_class
                && enum_class != value_set.enum_class
            {
                return None;
            }
            enum_class = Some(value_set.enum_class);
            match value_set.members {
                EnumValueSetMembers::One { name, promotable } => {
                    Self::insert_member(&mut included, name, promotable);
                }
                EnumValueSetMembers::Included(members) => {
                    for (name, promotable) in members {
                        Self::insert_member(&mut included, name, promotable);
                    }
                }
                EnumValueSetMembers::All | EnumValueSetMembers::AllExcept(_) => return None,
            }
        }

        Self::from_included(enum_class?, included)
    }

    fn from_included(
        enum_class: EnumClassLiteral<'db>,
        included: FxOrderMap<&'db Name, bool>,
    ) -> Option<Self> {
        if included.is_empty() {
            return None;
        }
        let members = if included.len() == 1 {
            let (name, promotable) = included.into_iter().next()?;
            EnumValueSetMembers::One { name, promotable }
        } else {
            EnumValueSetMembers::Included(included)
        };
        Some(Self {
            enum_class,
            members,
        })
    }

    /// Insert a member, preserving unpromotable literal provenance if either occurrence has it.
    fn insert_member(
        included: &mut FxOrderMap<&'db Name, bool>,
        name: &'db Name,
        promotable: bool,
    ) {
        match included.entry(name) {
            ordermap::map::Entry::Vacant(entry) => {
                entry.insert(promotable);
            }
            ordermap::map::Entry::Occupied(mut entry) => {
                *entry.get_mut() &= promotable;
            }
        }
    }

    /// Extract the enum restriction while discarding unrelated positive intersection state.
    fn from_intersection(
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        intersection: IntersectionType<'db>,
        active_types: &mut FxHashSet<Type<'db>>,
    ) -> Option<Self> {
        if let Some(complement) = intersection.enum_complement(db, env) {
            return Self::from_type(db, env, Type::EnumComplement(complement), active_types);
        }

        if intersection
            .positive(db)
            .iter()
            .any(|positive| matches!(positive.resolve_type_alias(db), Type::NewTypeInstance(_)))
            && let expanded = intersection.with_expanded_typevars_and_newtypes(db, env)
            && let Some(value_set) = Self::from_type(db, env, expanded, active_types)
        {
            return Some(value_set);
        }

        // Other intersection components can only reduce the represented enum values. Ignoring
        // them therefore preserves a safe upper bound without transferring them during narrowing.
        let mut value_sets = intersection
            .positive(db)
            .iter()
            .filter_map(|positive| Self::from_type(db, env, *positive, active_types));
        let value_set = value_sets.next()?;
        value_sets
            .all(|other| other.enum_class == value_set.enum_class)
            .then_some(value_set)
    }

    fn member_count(&self, db: &'db dyn Db) -> usize {
        match &self.members {
            EnumValueSetMembers::All => self.enum_class.member_count(db),
            EnumValueSetMembers::One { .. } => 1,
            EnumValueSetMembers::Included(names) => names.len(),
            EnumValueSetMembers::AllExcept(complement) => {
                self.enum_class.member_count(db) - complement.excluded_names(db).len()
            }
        }
    }

    /// Return whether this set excludes every value not named by its representation.
    ///
    /// A whole-domain or complement representation is not closed for an enum that can create
    /// undeclared members at runtime.
    fn is_closed(&self, members_are_exhaustive: bool) -> bool {
        members_are_exhaustive
            || matches!(
                self.members,
                EnumValueSetMembers::One { .. } | EnumValueSetMembers::Included(_)
            )
    }

    fn is_singleton(&self, db: &'db dyn Db, members_are_exhaustive: bool) -> bool {
        self.member_count(db) == 1 && self.is_closed(members_are_exhaustive)
    }

    fn member_promotability(&self, db: &'db dyn Db, name: &Name) -> Option<bool> {
        match &self.members {
            EnumValueSetMembers::All => Some(true),
            EnumValueSetMembers::One {
                name: member,
                promotable,
            } => (*member == name).then_some(*promotable),
            EnumValueSetMembers::Included(members) => members.get(name).copied(),
            EnumValueSetMembers::AllExcept(complement) => {
                (!complement.excluded_names(db).contains(name)).then_some(true)
            }
        }
    }

    fn all_members_satisfy(
        &self,
        db: &'db dyn Db,
        mut predicate: impl FnMut(&Name) -> bool,
    ) -> bool {
        match &self.members {
            EnumValueSetMembers::One { name, .. } => predicate(name),
            EnumValueSetMembers::Included(names) => names.keys().copied().all(predicate),
            EnumValueSetMembers::All | EnumValueSetMembers::AllExcept(_) => self
                .enum_class
                .member_names(db)
                .iter()
                .filter(|name| self.member_promotability(db, name).is_some())
                .all(predicate),
        }
    }

    fn overlaps(&self, other: &Self, db: &'db dyn Db) -> bool {
        debug_assert_eq!(self.enum_class, other.enum_class);
        match (&self.members, &other.members) {
            (EnumValueSetMembers::All, _) | (_, EnumValueSetMembers::All) => true,
            (
                EnumValueSetMembers::One { name: left, .. },
                EnumValueSetMembers::One { name: right, .. },
            ) => left == right,
            (EnumValueSetMembers::One { name, .. }, EnumValueSetMembers::Included(names))
            | (EnumValueSetMembers::Included(names), EnumValueSetMembers::One { name, .. }) => {
                names.contains_key(name)
            }
            (EnumValueSetMembers::Included(left), EnumValueSetMembers::Included(right)) => {
                let (smaller, larger) = if left.len() < right.len() {
                    (left, right)
                } else {
                    (right, left)
                };
                smaller.keys().any(|name| larger.contains_key(name))
            }
            (EnumValueSetMembers::One { name, .. }, EnumValueSetMembers::AllExcept(complement))
            | (EnumValueSetMembers::AllExcept(complement), EnumValueSetMembers::One { name, .. }) => {
                !complement.excluded_names(db).contains(*name)
            }
            (EnumValueSetMembers::Included(names), EnumValueSetMembers::AllExcept(complement))
            | (EnumValueSetMembers::AllExcept(complement), EnumValueSetMembers::Included(names)) => {
                names
                    .keys()
                    .any(|name| !complement.excluded_names(db).contains(*name))
            }
            (EnumValueSetMembers::AllExcept(left), EnumValueSetMembers::AllExcept(right)) => {
                let left = left.excluded_names(db);
                let right = right.excluded_names(db);
                let excluded =
                    left.len() + right.iter().filter(|name| !left.contains(*name)).count();
                excluded < self.enum_class.member_count(db)
            }
        }
    }

    /// Reconstruct a constraint containing only this enum value restriction.
    fn restriction_type(&self, db: &'db dyn Db, env: &ProgramEnvironment<'db>) -> Type<'db> {
        match &self.members {
            EnumValueSetMembers::All => self
                .enum_class
                .class_literal(db)
                .to_non_generic_instance(db, env),
            EnumValueSetMembers::One { name, promotable } => {
                self.member_type(db, name, *promotable)
            }
            EnumValueSetMembers::Included(members) => members
                .iter()
                .fold(UnionBuilder::new(db, env), |builder, (name, promotable)| {
                    builder.add(self.member_type(db, name, *promotable))
                })
                .build(),
            EnumValueSetMembers::AllExcept(complement) => {
                if complement.rest(db).is_empty() {
                    Type::EnumComplement(*complement)
                } else {
                    Type::EnumComplement(EnumComplementType::new(
                        db,
                        self.enum_class,
                        complement.excluded_names(db),
                        FxOrderSet::default(),
                    ))
                }
            }
        }
    }

    /// Reconstruct the only declared member left in this set.
    ///
    /// The caller must separately establish that the domain is closed before treating this as the
    /// operand's only possible runtime value.
    fn singleton_type(&self, db: &'db dyn Db) -> Option<Type<'db>> {
        if self.member_count(db) != 1 {
            return None;
        }
        let (name, promotable) = match &self.members {
            EnumValueSetMembers::All => (self.enum_class.member_names(db).first()?, true),
            EnumValueSetMembers::One { name, promotable } => (*name, *promotable),
            EnumValueSetMembers::Included(members) => {
                let (name, promotable) = members.first()?;
                (*name, *promotable)
            }
            EnumValueSetMembers::AllExcept(complement) => (
                self.enum_class
                    .member_names(db)
                    .iter()
                    .find(|name| !complement.excluded_names(db).contains(*name))?,
                true,
            ),
        };
        Some(self.member_type(db, name, promotable))
    }

    fn member_type(&self, db: &'db dyn Db, name: &Name, promotable: bool) -> Type<'db> {
        LiteralValueType::new(EnumLiteralType::new(db, self.enum_class, name), promotable).into()
    }
}

/// The enum members and other values on one side of a comparison.
///
/// Place enum members at the first enum's position and keep other values in their original order.
struct EnumDomainPartition<'db> {
    enum_type: Type<'db>,
    alternatives: Vec<Type<'db>>,
}

impl<'db> EnumDomainPartition<'db> {
    /// Combine enum values while keeping other values in their original order.
    ///
    /// Return `None` when there is no enum or a type alias refers to itself.
    fn from_type(db: &'db dyn Db, env: &ProgramEnvironment<'db>, ty: Type<'db>) -> Option<Self> {
        fn collect<'db>(
            db: &'db dyn Db,
            env: &ProgramEnvironment<'db>,
            ty: Type<'db>,
            enum_types: &mut Vec<Type<'db>>,
            alternatives: &mut Vec<Type<'db>>,
            enum_position: &mut Option<usize>,
            active_types: &mut FxHashSet<Type<'db>>,
        ) -> Option<()> {
            if EnumValueSet::from_type(db, env, ty, active_types).is_some() {
                enum_position.get_or_insert(alternatives.len());
                enum_types.push(ty);
                return Some(());
            }

            let Type::Union(union) = ty.resolve_type_alias(db) else {
                alternatives.push(ty);
                return Some(());
            };

            if !active_types.insert(ty) {
                return None;
            }

            let result = union.elements(db).iter().try_for_each(|element| {
                collect(
                    db,
                    env,
                    *element,
                    enum_types,
                    alternatives,
                    enum_position,
                    active_types,
                )
            });
            active_types.remove(&ty);
            result
        }

        let mut enum_types = Vec::new();
        let mut alternatives = Vec::new();
        let mut enum_position = None;
        let mut active_types = FxHashSet::default();
        collect(
            db,
            env,
            ty,
            &mut enum_types,
            &mut alternatives,
            &mut enum_position,
            &mut active_types,
        )?;
        let enum_position = enum_position?;
        let enum_type = enum_types
            .into_iter()
            .fold(UnionBuilder::new(db, env), UnionBuilder::add)
            .build();
        alternatives.insert(enum_position, enum_type);

        Some(Self {
            enum_type,
            alternatives,
        })
    }

    fn has_other_values(&self) -> bool {
        self.alternatives.len() > 1
    }
}

/// One or more enum-class domains represented by an operand.
struct EnumDomainSet<'db> {
    domains: Vec<EnumValueSet<'db>>,
}

impl<'db> EnumDomainSet<'db> {
    fn from_type(db: &'db dyn Db, env: &ProgramEnvironment<'db>, ty: Type<'db>) -> Option<Self> {
        fn collect<'db>(
            db: &'db dyn Db,
            env: &ProgramEnvironment<'db>,
            ty: Type<'db>,
            domains: &mut Vec<EnumValueSet<'db>>,
            active_types: &mut FxHashSet<Type<'db>>,
        ) -> Option<()> {
            if let Some(domain) = EnumValueSet::from_type(db, env, ty, active_types) {
                domains.push(domain);
                return Some(());
            }

            if !active_types.insert(ty) {
                return None;
            }
            let result = collect_union(db, env, ty, domains, active_types);
            active_types.remove(&ty);
            result
        }

        fn collect_union<'db>(
            db: &'db dyn Db,
            env: &ProgramEnvironment<'db>,
            ty: Type<'db>,
            domains: &mut Vec<EnumValueSet<'db>>,
            active_types: &mut FxHashSet<Type<'db>>,
        ) -> Option<()> {
            let Type::Union(union) = ty.resolve_type_alias(db) else {
                return None;
            };
            for element in union.elements(db) {
                collect(db, env, *element, domains, active_types)?;
            }
            Some(())
        }

        let mut domains = Vec::new();
        let mut active_types = FxHashSet::default();
        collect(db, env, ty, &mut domains, &mut active_types)?;
        (!domains.is_empty()).then_some(Self { domains })
    }

    fn single(&self) -> Option<&EnumValueSet<'db>> {
        let [domain] = self.domains.as_slice() else {
            return None;
        };
        Some(domain)
    }

    fn key_projection(
        &self,
        db: &'db dyn Db,
        operator: ComparisonOperator,
    ) -> Option<EnumKeyProjection<'db>> {
        let mut projection = EnumKeyProjection::default();
        for domain in &self.domains {
            domain.add_keys_to_projection(db, operator, &mut projection)?;
        }
        Some(projection)
    }

    fn restriction_type(&self, db: &'db dyn Db, env: &ProgramEnvironment<'db>) -> Type<'db> {
        self.domains
            .iter()
            .fold(UnionBuilder::new(db, env), |builder, domain| {
                builder.add(domain.restriction_type(db, env))
            })
            .build()
    }

    fn restrict_for_equality(
        &self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        operator: ComparisonOperator,
        other: &EnumKeyProjection<'db>,
    ) -> Option<Type<'db>> {
        let mut builder = UnionBuilder::new(db, env);
        for domain in &self.domains {
            let mut projection = EnumKeyProjection::default();
            domain.add_keys_to_projection(db, operator, &mut projection)?;
            if projection.unknowns_may_overlap(other) {
                builder = builder.add(domain.restriction_type(db, env));
            } else if let Some(retained) = domain.retain_keys(db, operator, &other.keys).ok()? {
                builder = builder.add(retained.restriction_type(db, env));
            }
        }
        Some(builder.build())
    }

    /// Return the known subset of `self` that compares equal to `other`'s single key.
    fn known_equal_type(
        &self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        operator: ComparisonOperator,
        other: &EnumKeyProjection<'db>,
    ) -> Option<Type<'db>> {
        let mut builder = UnionBuilder::new(db, env);
        for domain in &self.domains {
            let mut projection = EnumKeyProjection::default();
            domain.add_keys_to_projection(db, operator, &mut projection)?;
            if projection.unknowns_may_overlap(other) {
                continue;
            }
            if let Some(retained) = domain.retain_keys(db, operator, &other.keys).ok()? {
                builder = builder.add(retained.restriction_type(db, env));
            }
        }
        Some(builder.build())
    }
}

/// A comparison of operands that span more than one enum class.
struct ProjectedEnumComparison<'db> {
    left: EnumDomainSet<'db>,
    left_projection: EnumKeyProjection<'db>,
    right_projection: EnumKeyProjection<'db>,
}

impl<'db> ProjectedEnumComparison<'db> {
    fn new(
        db: &'db dyn Db,
        left: EnumDomainSet<'db>,
        right: &EnumDomainSet<'db>,
        operator: ComparisonOperator,
    ) -> Option<Self> {
        let left_projection = left.key_projection(db, operator)?;
        let right_projection = right.key_projection(db, operator)?;
        Some(Self {
            left,
            left_projection,
            right_projection,
        })
    }

    fn truthiness(&self, operator: ComparisonOperator) -> Truthiness {
        let equality = if !self.left_projection.may_overlap(&self.right_projection) {
            Truthiness::AlwaysFalse
        } else if let (Some(left), Some(right)) = (
            self.left_projection.single_key(),
            self.right_projection.single_key(),
        ) && left == right
        {
            Truthiness::AlwaysTrue
        } else {
            Truthiness::Ambiguous
        };
        equality.negate_if(operator == ComparisonOperator::Inequality)
    }

    fn evaluate(
        &self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        branch: ComparisonBranch,
        operator: ComparisonOperator,
    ) -> Option<ComparisonResult<'db>> {
        match self.truthiness(operator) {
            Truthiness::Uninhabited => Some(ComparisonResult::CanNarrow(Type::Never)),
            Truthiness::AlwaysTrue => Some(ComparisonResult::AlwaysTrue),
            Truthiness::AlwaysFalse => Some(ComparisonResult::AlwaysFalse),
            Truthiness::Ambiguous if operator.condition_expects_equality(branch) => {
                Some(ComparisonResult::CanNarrow(
                    self.left
                        .restrict_for_equality(db, env, operator, &self.right_projection)?,
                ))
            }
            Truthiness::Ambiguous if self.right_projection.single_key().is_some() => {
                let equal_left =
                    self.left
                        .known_equal_type(db, env, operator, &self.right_projection)?;
                Some(ComparisonResult::CanNarrow(
                    IntersectionBuilder::new(db, env)
                        .add_positive(self.left.restriction_type(db, env))
                        .add_negative(equal_left)
                        .build(),
                ))
            }
            Truthiness::Ambiguous => Some(ComparisonResult::Ambiguous),
        }
    }
}

#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
enum EnumComparisonKey<'db> {
    Object(EnumClassLiteral<'db>, &'db Name),
    Scalar(LiteralValueTypeKind<'db>),
}

impl<'db> EnumComparisonKey<'db> {
    fn domain(self) -> Option<EnumComparisonKeyDomain<'db>> {
        match self {
            Self::Object(enum_class, _) => Some(EnumComparisonKeyDomain::Object(enum_class)),
            Self::Scalar(LiteralValueTypeKind::Int(_) | LiteralValueTypeKind::Bool(_)) => {
                Some(EnumComparisonKeyDomain::Int)
            }
            Self::Scalar(LiteralValueTypeKind::String(_)) => Some(EnumComparisonKeyDomain::Str),
            Self::Scalar(LiteralValueTypeKind::Bytes(_)) => Some(EnumComparisonKeyDomain::Bytes),
            Self::Scalar(_) => None,
        }
    }
}

#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
enum EnumComparisonKeyDomain<'db> {
    Object(EnumClassLiteral<'db>),
    Int,
    Str,
    Bytes,
    Tuple,
    List,
    Dict,
}

impl<'db> EnumComparisonKeyDomain<'db> {
    fn new(enum_class: EnumClassLiteral<'db>, semantics: KnownComparisonSemantics) -> Self {
        match semantics {
            KnownComparisonSemantics::Object => Self::Object(enum_class),
            KnownComparisonSemantics::Int => Self::Int,
            KnownComparisonSemantics::Str => Self::Str,
            KnownComparisonSemantics::Bytes => Self::Bytes,
            KnownComparisonSemantics::Tuple => Self::Tuple,
            KnownComparisonSemantics::List => Self::List,
            KnownComparisonSemantics::Dict => Self::Dict,
        }
    }

    const fn unknown_overlaps_known(self) -> bool {
        !matches!(self, Self::Object(_))
    }
}

#[derive(Default)]
struct EnumKeyProjection<'db> {
    keys: FxHashSet<EnumComparisonKey<'db>>,
    known_domains: FxHashSet<EnumComparisonKeyDomain<'db>>,
    unknown_domains: FxHashSet<EnumComparisonKeyDomain<'db>>,
}

impl<'db> EnumKeyProjection<'db> {
    fn may_overlap(&self, other: &Self) -> bool {
        !self.keys.is_disjoint(&other.keys) || self.unknowns_may_overlap(other)
    }

    fn unknowns_may_overlap(&self, other: &Self) -> bool {
        !self.unknown_domains.is_disjoint(&other.unknown_domains)
            || self.unknown_domains.iter().any(|domain| {
                domain.unknown_overlaps_known() && other.known_domains.contains(domain)
            })
            || other.unknown_domains.iter().any(|domain| {
                domain.unknown_overlaps_known() && self.known_domains.contains(domain)
            })
    }

    fn single_key(&self) -> Option<EnumComparisonKey<'db>> {
        if self.unknown_domains.is_empty() && self.keys.len() == 1 {
            self.keys.iter().copied().next()
        } else {
            None
        }
    }
}

impl<'db> EnumValueSet<'db> {
    fn add_keys_to_projection(
        &self,
        db: &'db dyn Db,
        operator: ComparisonOperator,
        projection: &mut EnumKeyProjection<'db>,
    ) -> Option<()> {
        let profile = enum_class_key_profile(db, self.enum_class, operator);
        let semantics = profile.semantics?;
        let key_domain = EnumComparisonKeyDomain::new(self.enum_class, semantics);

        for (name, scalar_key) in &profile.members {
            if self.member_promotability(db, name).is_none() {
                continue;
            }
            let key = if semantics == KnownComparisonSemantics::Object {
                Some(EnumComparisonKey::Object(self.enum_class, name))
            } else {
                scalar_key.map(EnumComparisonKey::Scalar)
            };
            if let Some(key) = key
                && let Some(domain) = key.domain()
            {
                projection.known_domains.insert(domain);
                projection.keys.insert(key);
            } else {
                projection.unknown_domains.insert(key_domain);
            }
        }

        if !self.is_closed(profile.members_are_exhaustive) {
            projection.unknown_domains.insert(key_domain);
        }
        Some(())
    }

    fn retain_keys(
        &self,
        db: &'db dyn Db,
        operator: ComparisonOperator,
        keys: &FxHashSet<EnumComparisonKey<'db>>,
    ) -> Result<Option<Self>, ()> {
        let profile = enum_class_key_profile(db, self.enum_class, operator);
        let semantics = profile.semantics.ok_or(())?;
        let mut included = FxOrderMap::default();
        for (name, scalar_key) in &profile.members {
            let Some(promotable) = self.member_promotability(db, name) else {
                continue;
            };
            let key = if semantics == KnownComparisonSemantics::Object {
                Some(EnumComparisonKey::Object(self.enum_class, name))
            } else {
                scalar_key.map(EnumComparisonKey::Scalar)
            };
            if key.is_some_and(|key| keys.contains(&key)) {
                Self::insert_member(&mut included, name, promotable);
            }
        }
        if included.len() == self.member_count(db) && self.is_closed(profile.members_are_exhaustive)
        {
            return Ok(Some(self.clone()));
        }

        Ok(Self::from_included(self.enum_class, included))
    }
}

#[derive(Debug, Clone, PartialEq, Eq, get_size2::GetSize, salsa::SalsaValue)]
struct EnumClassKeyProfile<'db> {
    members_are_exhaustive: bool,
    semantics: Option<KnownComparisonSemantics>,
    members: Box<[(Name, Option<LiteralValueTypeKind<'db>>)]>,
}

/// Cache each class's modeled comparison keys independently of any particular operand pair.
#[salsa::tracked(returns(ref), heap_size=ruff_memory_usage::heap_size)]
fn enum_class_key_profile<'db>(
    db: &'db dyn Db,
    enum_class: EnumClassLiteral<'db>,
    operator: ComparisonOperator,
) -> EnumClassKeyProfile<'db> {
    let env = ProgramEnvironment::from_file(enum_class.class_literal(db).program_file(db));
    let semantics = KnownComparisonSemantics::of_instance(
        db,
        &env,
        enum_class
            .class_literal(db)
            .to_non_generic_instance(db, &env),
        operator,
    );
    let members: Box<[(Name, Option<LiteralValueTypeKind<'db>>)]> = enum_class
        .member_names(db)
        .iter()
        .map(|name| {
            (
                name.clone(),
                semantics.and_then(|semantics| {
                    enum_literal_value(db, &env, EnumLiteralType::new(db, enum_class, name))
                        .and_then(|value| enum_comparison_key(semantics, value))
                }),
            )
        })
        .collect();
    EnumClassKeyProfile {
        members_are_exhaustive: enum_class.members_are_exhaustive(db),
        semantics,
        members,
    }
}

/// Whether distinct declared members are known to have distinct runtime comparison keys.
#[derive(Debug, Copy, Clone, PartialEq, Eq, get_size2::GetSize)]
enum SameEnumComparisonKeys {
    /// Different member names cannot compare equal.
    Distinct,
    /// Values are unknown or repeated, so different member names may compare equal.
    UnknownOrRepeated,
}

/// Same-class facts that are unnecessary when projecting keys across different classes.
#[derive(Debug, Copy, Clone, PartialEq, Eq, get_size2::GetSize)]
struct SameEnumComparisonProfile {
    members_are_exhaustive: bool,
    members_compare_by_identity: bool,
    comparison_keys: Option<SameEnumComparisonKeys>,
}

/// Whether equality between values of this enum is equivalent to canonical member identity.
pub(crate) fn enum_has_distinct_member_equality(
    db: &dyn Db,
    enum_class: EnumClassLiteral<'_>,
) -> bool {
    let profile = same_enum_comparison_profile(db, enum_class, ComparisonOperator::Equality);
    profile.members_are_exhaustive
        && profile.comparison_keys == Some(SameEnumComparisonKeys::Distinct)
}

#[salsa::tracked(returns(copy), heap_size=ruff_memory_usage::heap_size)]
fn same_enum_comparison_profile<'db>(
    db: &'db dyn Db,
    enum_class: EnumClassLiteral<'db>,
    operator: ComparisonOperator,
) -> SameEnumComparisonProfile {
    let profile = enum_class_key_profile(db, enum_class, operator);
    let (comparison_keys, members_compare_by_identity) = match profile.semantics {
        None => (None, false),
        Some(KnownComparisonSemantics::Object) if !enum_class.aliases_are_known(db) => {
            (Some(SameEnumComparisonKeys::UnknownOrRepeated), true)
        }
        Some(KnownComparisonSemantics::Object) => (Some(SameEnumComparisonKeys::Distinct), true),
        Some(
            KnownComparisonSemantics::Int
            | KnownComparisonSemantics::Str
            | KnownComparisonSemantics::Bytes,
        ) => {
            let mut keys = FxHashSet::default();
            let keys_are_distinct = profile
                .members
                .iter()
                .all(|(_, key)| key.is_some_and(|key| keys.insert(key)));
            (
                Some(if keys_are_distinct {
                    SameEnumComparisonKeys::Distinct
                } else {
                    SameEnumComparisonKeys::UnknownOrRepeated
                }),
                false,
            )
        }
        Some(_) => (Some(SameEnumComparisonKeys::UnknownOrRepeated), false),
    };
    SameEnumComparisonProfile {
        members_are_exhaustive: profile.members_are_exhaustive,
        members_compare_by_identity,
        comparison_keys,
    }
}

fn enum_comparison_key(
    semantics: KnownComparisonSemantics,
    value: Type<'_>,
) -> Option<LiteralValueTypeKind<'_>> {
    match (semantics, value.as_literal_value_kind()) {
        (KnownComparisonSemantics::Int, Some(LiteralValueTypeKind::Bool(value))) => Some(
            LiteralValueTypeKind::Int(IntLiteralType::from_i64(i64::from(value))),
        ),
        (KnownComparisonSemantics::Int, Some(kind @ LiteralValueTypeKind::Int(_)))
        | (KnownComparisonSemantics::Str, Some(kind @ LiteralValueTypeKind::String(_)))
        | (KnownComparisonSemantics::Bytes, Some(kind @ LiteralValueTypeKind::Bytes(_))) => {
            Some(kind)
        }
        _ => None,
    }
}
