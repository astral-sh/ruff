use crate::ProgramEnvironment;
use std::borrow::Cow;
use std::cell::RefCell;
use std::hash::BuildHasher;

use itertools::Itertools;
use rustc_hash::{FxBuildHasher, FxHashMap, FxHashSet};

use crate::place::{DefinedPlace, Place};
use crate::types::callable::CallableTypeKind;
use crate::types::constraints::projection::ProjectionError;
use crate::types::constraints::{
    ConstraintProvenance, ConstraintSetBuilder, Construction, ConstructionBudget,
    IteratorConstraintsExtension, OptionConstraintsExtension, OwnedConstraintSet,
};
use crate::types::cyclic::{HasIdentity, PairVisitor, TypeIdentity};
use crate::types::enums::is_single_member_enum;
use crate::types::function::FunctionDecorators;
use crate::types::relation_error::ErrorRelation;
use crate::types::set_theoretic::RecursivelyDefined;
use crate::types::signatures::SignatureRelationVisitor;
use crate::types::tuple::TupleType;
use crate::types::typed_dict::TypedDictType;
use crate::types::typevar::{BoundTypeVarInstance, TypeVarDomain, TypeVarNonce};
use crate::types::visitor::any_over_type_expanding_aliases;
use crate::types::{
    ApplyTypeMappingVisitor, CallableType, ClassBase, ClassLiteral, ClassType, CycleDetector,
    IntersectionType, KnownBoundMethodType, KnownClass, KnownInstanceType, LiteralValueTypeKind,
    MaterializationKind, MemberLookupPolicy, PropertyInstanceType, ProtocolInstanceType,
    SubclassOfInner, SubclassOfType, TypeVarBoundOrConstraints, UnionType, UpcastPolicy,
};
use crate::{
    Db, Program,
    types::{
        ErrorContext, ErrorContextTree, Type, TypePair, constraints::ConstraintSet,
        typevar::TypeVarSet,
    },
};

/// Propagate a failed budgeted query from a relation or an optional fast path.
macro_rules! try_constraint {
    ($query:expr) => {
        match $query {
            Ok(value) => value,
            Err(_) => return $crate::types::constraints::ConstraintSet::BudgetExceeded.into(),
        }
    };
}
pub(super) use try_constraint;

/// A non-exhaustive enumeration of relations that can exist between types.
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub(crate) enum TypeRelation {
    /// The "subtyping" relation.
    ///
    /// A [fully static] type `B` is a subtype of a fully static type `A` if and only if
    /// the set of possible runtime values represented by `B` is a subset of the set
    /// of possible runtime values represented by `A`.
    ///
    /// For a pair of types `C` and `D` that may or may not be fully static,
    /// `D` can be said to be a subtype of `C` if every possible fully static
    /// [materialization] of `D` is a subtype of every possible fully static
    /// materialization of `C`. Another way of saying this is that `D` will be a
    /// subtype of `C` if and only if the union of all possible sets of values
    /// represented by `D` (the "top materialization" of `D`) is a subtype of the
    /// intersection of all possible sets of values represented by `C` (the "bottom
    /// materialization" of `C`). More concisely: `D <: C` iff `Top[D] <: Bottom[C]`.
    ///
    /// For example, `list[Any]` can be said to be a subtype of `Sequence[object]`,
    /// because every possible fully static materialization of `list[Any]` (`list[int]`,
    /// `list[str]`, `list[bytes | bool]`, `list[SupportsIndex]`, etc.) would be
    /// considered a subtype of `Sequence[object]`.
    ///
    /// Note that this latter expansion of the subtyping relation to non-fully-static
    /// types is not described in the typing spec, but this expansion to gradual types is
    /// sound and consistent with the principles laid out in the spec. This definition
    /// does mean the subtyping relation is not reflexive for non-fully-static types
    /// (e.g. `Any` is not a subtype of `Any`).
    ///
    /// [fully static]: https://typing.python.org/en/latest/spec/glossary.html#term-fully-static-type
    /// [materialization]: https://typing.python.org/en/latest/spec/glossary.html#term-materialize
    Subtyping,

    /// The "assignability" relation.
    ///
    /// The assignability relation between two types `A` and `B` dictates whether a
    /// type checker should emit an error when a value of type `B` is assigned to a
    /// variable declared as having type `A`.
    ///
    /// For a pair of [fully static] types `A` and `B`, the assignability relation
    /// between `A` and `B` is the same as the subtyping relation.
    ///
    /// Between a pair of `C` and `D` where either `C` or `D` is not fully static, the
    /// assignability relation may be more permissive than the subtyping relation. `D`
    /// can be said to be assignable to `C` if *some* possible fully static [materialization]
    /// of `D` is a subtype of *some* possible fully static materialization of `C`.
    /// Another way of saying this is that `D` will be assignable to `C` if and only if the
    /// intersection of all possible sets of values represented by `D` (the "bottom
    /// materialization" of `D`) is a subtype of the union of all possible sets of values
    /// represented by `C` (the "top materialization" of `C`).
    /// More concisely: `D <: C` iff `Bottom[D] <: Top[C]`.
    ///
    /// For example, `Any` is not a subtype of `int`, because there are possible
    /// materializations of `Any` (e.g., `str`) that are not subtypes of `int`.
    /// `Any` is *assignable* to `int`, however, as there are *some* possible materializations
    /// of `Any` (such as `int` itself!) that *are* subtypes of `int`. `Any` cannot even
    /// be considered a subtype of itself, as two separate uses of `Any` in the same scope
    /// might materialize to different types between which there would exist no subtyping
    /// relation; nor is `Any` a subtype of `int | Any`, for the same reason. Nonetheless,
    /// `Any` is assignable to both `Any` and `int | Any`.
    ///
    /// While `Any` can materialize to anything, the presence of `Any` in a type does not
    /// necessarily make it assignable to everything. For example, `list[Any]` is not
    /// assignable to `int`, because there are no possible fully static types we could
    /// substitute for `Any` in this type that would make it a subtype of `int`. For the
    /// same reason, a union such as `str | Any` is not assignable to `int`.
    ///
    /// [fully static]: https://typing.python.org/en/latest/spec/glossary.html#term-fully-static-type
    /// [materialization]: https://typing.python.org/en/latest/spec/glossary.html#term-materialize
    Assignability,

    /// The "redundancy" relation.
    ///
    /// The redundancy relation is really an alternative, less strict, version of subtyping.
    /// Unlike the subtyping relation, the redundancy relation sometimes allows a non-fully-static
    /// type to be considered redundant with another type, and allows some types to be considered
    /// redundant with non-fully-static types.
    ///
    /// For a pair of [fully static] types `A` and `B`, the redundancy relation between `A`
    /// and `B` is the same as the subtyping relation.
    ///
    /// Between a pair of `C` and `D` where either `C` or `D` is not fully static, the
    /// redundancy relation sits in between the subtyping relation and the assignability relation.
    /// `D` can be said to be redundant in a union with `C` if the top materialization of the type
    /// `C | D` is equivalent to the top materialization of `C`, *and* the bottom materialization
    /// of `C | D` is equivalent to the bottom materialization of `C`.
    /// More concisely: `D <: C` iff `Top[C | D] == Top[C]` AND `Bottom[C | D] == Bottom[C]`.
    ///
    /// As stated above, in most respects the redundancy relation is the same as the subtyping
    /// relation. It is redundant to add `bool` to a union that includes `int`, because `bool` is a
    /// subtype of `int`, so inference of attribute access or binary expressions on the union
    /// `int | bool` would always produce a type that represents the same set of possible sets of
    /// runtime values as if ty had inferred the attribute access or binary expression on `int`
    /// alone.
    ///
    /// The redundancy relation is used prominently in two places as of 2026-02-25: for
    /// simplifying unions and intersections in our smart type builders, and for calculating
    /// equivalence between types. Union simplification is pragmatic, and passes `pure: false`;
    /// equivalence checking requires "pure redundancy", and thus passes `pure: true`. Practically,
    /// the behaviour difference here is that we want `Literal[False]` to always be considered
    /// equivalent to `Literal[False]`, but we don't *necessarily* want `Literal[False]` to always
    /// be considered redundant with `Literal[False]` if one `Literal[False]` is promotable and the
    /// other is not.
    ///
    /// In comparing the redundancy relation with subtyping, one practical way in which they differ is
    /// that the redundancy relation permits a number of simplifications that can be made when
    /// simplifying unions that would not be strictly permitted by the subtyping relation. For example,
    /// it is safe to avoid adding `Any` to a union that already includes `Any`, because `Any` already
    /// represents an unknown set of possible sets of runtime values that can materialize to any type in
    /// a gradual, permissive way. Inferring attribute access or binary expressions over
    /// `Any | Any` could never conceivably yield a type that represents a different set of
    /// possible sets of runtime values to inferring the same expression over `Any` alone;
    /// although `Any` is not a subtype of `Any`, top materialization of both `Any` and
    /// `Any | Any` is `object`, and the bottom materialization of both types is `Never`.
    ///
    /// The same principle also applies to intersections that include `Any` being added to
    /// unions that include `Any`: for any type `A`, although naively distributing
    /// type-inference operations over `(Any & A) | Any` could produce types that have
    /// different displays to `Any`, `(Any & A) | Any` nonetheless has the same top
    /// materialization as `Any` and the same bottom materialization as `Any`, and thus it is
    /// redundant to add `Any & A` to a union that already includes `Any`.
    ///
    /// Union simplification cannot use the assignability relation, meanwhile, as it is
    /// trivial to produce examples of cases where adding a type `B` to a union that includes
    /// `A` would impact downstream type inference, even where `B` is assignable to `A`. For
    /// example, `int` is assignable to `Any`, but attribute access over the union `int | Any`
    /// will yield very different results to attribute access over `Any` alone. The top
    /// materialization of `Any` and `int | Any` may be the same type (`object`), but the
    /// two differ in their bottom materializations (`Never` and `int`, respectively).
    ///
    /// Despite the above principles, there is one exceptional type that should never be union-simplified: the `Divergent` type.
    /// This is a kind of dynamic type, but it acts as a marker to track recursive type structures.
    /// If this type is accidentally eliminated by simplification, the fixed-point iteration will not converge.
    ///
    /// [fully static]: https://typing.python.org/en/latest/spec/glossary.html#term-fully-static-type
    /// [materializations]: https://typing.python.org/en/latest/spec/glossary.html#term-materialize
    Redundancy { pure: bool },
}

impl TypeRelation {
    pub(crate) const fn is_assignability(self) -> bool {
        matches!(self, TypeRelation::Assignability)
    }

    pub(crate) const fn is_subtyping(self) -> bool {
        matches!(self, TypeRelation::Subtyping)
    }

    const fn can_safely_assume_reflexivity(self, ty: Type<'_>) -> bool {
        match self {
            TypeRelation::Assignability | TypeRelation::Redundancy { .. } => true,
            TypeRelation::Subtyping => ty.subtyping_is_always_reflexive(),
        }
    }

    pub(super) const fn description(self) -> &'static str {
        match self {
            TypeRelation::Assignability => "assignable to",
            _ => "a subtype of",
        }
    }
}

/// Controls how comparisons involving type variables are evaluated.
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub(crate) enum TypeVarEvaluation {
    /// Check immediately whether the relation holds for all or any valid specializations,
    /// depending on whether the type variable is inferable.
    Eager,

    /// Collect constraints on the variables in scope.
    Lazy,

    /// Collect a bound method's parameter and return constraints. Before projection
    /// removes `T`, check `L ≤ T` against `T`'s declared bound or, for a concrete
    /// `L`, its declared choices.
    /// Receiver comparisons use `Lazy` because the receiver can approximate a whole
    /// family of specializations, only some of which the base method accepts.
    ///
    /// TODO: We anticipate that scoped existentials [1] will let us use `Lazy`
    /// here. For example, if a method declares `T: bool` and a parameter comparison
    /// requires `int ≤ T`, we need to check `∃ T ≤ bool. int ≤ T`, which is false.
    /// Today `reduce_inferable` can remove `int ≤ T` before the solver consults
    /// `T`'s declaration. Keeping `T` in an existential node would let the solver
    /// check its declared bound when deciding whether a specialization exists.
    ///
    /// For overrides, we also need to account for the base method's receiver
    /// restriction. The override only has to work for receivers on which the base
    /// method is callable.
    ///
    /// [1]: https://github.com/astral-sh/ruff/pull/29027
    LazyWithEagerBounds,

    /// Derive constraints from existing bounds, preserving exclusions on source typevars
    /// and the identities of captured binders already in scope.
    LazyForSolver,

    /// Check narrowed arguments together. Each argument gets its own fixed type variables
    /// for the unknown invariant parameters of a top materialization.
    LazyForArgument(TypeVarNonce),
}

impl TypeVarEvaluation {
    pub(super) const fn is_lazy(self) -> bool {
        matches!(
            self,
            Self::Lazy | Self::LazyWithEagerBounds | Self::LazyForSolver | Self::LazyForArgument(_)
        )
    }
}

/// Each narrowed argument can supply its own invariant type parameters. Check that one
/// specialization of the callable works for all the arguments together. The fresh variables
/// are local to this check and must never appear in the inferred return type.
pub(super) fn narrowed_arguments_are_incompatible<'db>(
    db: &'db dyn Db,
    env: &ProgramEnvironment<'db>,
    constraints: &ConstraintSetBuilder<'db>,
    inferable: TypeVarSet<'db>,
    arguments: impl Iterator<Item = (Type<'db>, Type<'db>, TypeVarNonce)>,
) -> bool {
    let budget = ConstructionBudget::default();
    let build = constraints.with_budget(&budget);
    let combined = arguments.when_all(db, build, |(formal, actual, nonce)| {
        actual.has_relation_to_with_typevar_evaluation(
            db,
            env,
            formal,
            build,
            inferable,
            TypeRelation::Assignability,
            TypeVarEvaluation::LazyForArgument(nonce),
            ConstraintProvenance::INFERRED,
        )
    });
    matches!(
        combined.try_solution_count_up_to(db, env, inferable, 1, &budget),
        Ok(Some(0))
    )
}

impl<'db> UnionType<'db> {
    /// For `U ≤ T | A`, only the part of `U` outside `Top[A]` needs to be included in `T`.
    /// Subtracting the top materialization excludes every materialization of a gradual `A`.
    /// An empty remainder supplies no inference evidence and preserves `T`'s default.
    pub(super) fn residual_typevar_lower_bound(
        self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        source: BoundTypeVarInstance<'db>,
        inferable: TypeVarSet<'db>,
    ) -> Option<(BoundTypeVarInstance<'db>, Type<'db>)> {
        let elements = self.elements(db);
        let variable = elements.iter().find_map(|element| element.as_typevar())?;
        if !variable.is_inferable(db, inferable) {
            return None;
        }
        let others = elements
            .iter()
            .copied()
            .filter(|element| *element != Type::TypeVar(variable));
        // For `U ≤ T | V`, a lower bound on either variable would itself depend on the other.
        if others
            .clone()
            .any(|other| any_over_type_expanding_aliases(db, env, other, Type::is_type_var))
        {
            return None;
        }
        let residual = IntersectionType::bounded_from_elements(
            db,
            env,
            std::iter::once(Type::TypeVar(source))
                .chain(others.map(|other| other.top_materialization(db, env).negate(db, env))),
        )?;
        Some((variable, residual))
    }
}

/// Return whether a generic target positive has a static nominal origin missing from every
/// source positive. Return `false` unless the source positives are nonempty and all have static
/// nominal origins whose classes have no explicit bases.
fn has_missing_generic_nominal_bound<'db>(
    db: &'db dyn Db,
    env: &ProgramEnvironment<'db>,
    source: IntersectionType<'db>,
    target: IntersectionType<'db>,
) -> bool {
    // With only nominal source positives, each nominal target positive needs a matching
    // source positive. Classes without explicit bases can supply only their own origin or
    // object. Since the target is generic, a missing origin proves failure without inspecting
    // arguments, exclusions, or MROs. Keep matching origins and inheritance on the full path.
    !source.positive(db).is_empty()
        && target.positive(db).iter().any(|&target| {
            // The proof also applies to non-generic targets other than object, but this extra
            // filtering costs more than it saves for them: their general relation already
            // avoids recursion guards and specialization checks.
            let Type::NominalInstance(instance) = target else {
                return false;
            };
            if !instance.is_definition_generic(db) {
                return false;
            }
            let Some(target) = instance.class_literal(db, env).as_static() else {
                return false;
            };
            source.positive(db).iter().all(|&source| {
                source
                    .as_nominal_instance()
                    .and_then(|source| source.class_literal(db, env).as_static())
                    .is_some_and(|source| source != target && !source.has_explicit_bases(db))
            })
        })
}

/// Return the class of a nominal instance with no generic specialization or tuple
/// specification of its own, provided the class is defined by a `class` statement.
fn non_generic_nominal_class<'db>(
    db: &'db dyn Db,
    env: &ProgramEnvironment<'db>,
    ty: Type<'db>,
) -> Option<ClassLiteral<'db>> {
    let Type::NominalInstance(instance) = ty else {
        return None;
    };
    if instance.own_tuple_spec(db).is_some() {
        return None;
    }
    let ClassType::NonGeneric(class @ ClassLiteral::Static(_)) = instance.class(db, env) else {
        return None;
    };
    Some(class)
}

/// Recognize a single nominal positive and nominal exclusions, without alias, type-variable, or
/// enum-literal operands. These classes can still inherit specialized or recursive generic bases.
fn nominal_intersection_bound<'db>(
    db: &'db dyn Db,
    env: &ProgramEnvironment<'db>,
    ty: Type<'db>,
) -> Option<ClassLiteral<'db>> {
    let positive = if let Type::Intersection(intersection) = ty {
        if intersection.positive(db).len() != 1
            || intersection
                .negative(db)
                .iter()
                .any(|&negative| non_generic_nominal_class(db, env, negative).is_none())
        {
            return None;
        }
        *intersection.positive(db).iter().next()?
    } else {
        ty
    };
    non_generic_nominal_class(db, env, positive)
}

/// Index union alternatives by their required nominal class before checking their exclusions.
#[salsa::tracked(returns(ref), heap_size=ruff_memory_usage::heap_size)]
fn nominal_union_index<'db>(
    db: &'db dyn Db,
    program: Program<'db>,
    union: UnionType<'db>,
) -> Option<FxHashMap<ClassLiteral<'db>, Box<[Type<'db>]>>> {
    let env = ProgramEnvironment::from_program(program);
    let mut index: FxHashMap<_, Vec<_>> = FxHashMap::default();
    for &element in union.elements(db) {
        index
            .entry(nominal_intersection_bound(db, &env, element)?)
            .or_default()
            .push(element);
    }
    let mut index: FxHashMap<_, _> = index
        .into_iter()
        .map(|(class, elements)| (class, elements.into_boxed_slice()))
        .collect();
    index.shrink_to_fit();
    Some(index)
}

/// Returns `true` if the assignability check should be computed directly without Salsa memoization.
const fn should_inline_assignability_check(source: Type<'_>, target: Type<'_>) -> bool {
    source.is_type_var() || matches!(target, Type::TypeVar(_) | Type::LiteralValue(_))
}

#[salsa::tracked]
impl<'db> Type<'db> {
    /// Return `true` if subtyping is always reflexive for this type; `T <: T` is always true for
    /// any `T` of this type.
    ///
    /// This is true for fully static types, but also for some types that may not be fully static.
    /// For example, a `ClassLiteral` may inherit `Any`, but its subtyping is still reflexive.
    ///
    /// This method may have false negatives, but it should not have false positives. It should be
    /// a cheap shallow check, not an exhaustive recursive check.
    const fn subtyping_is_always_reflexive(self) -> bool {
        match self {
            Type::RecursiveVar(_) => panic!("semantic operation on an unbound recursive variable"),
            Type::Never
            | Type::FunctionLiteral(..)
            | Type::WrapperDescriptor(_)
            | Type::KnownBoundMethod(
                KnownBoundMethodType::StrStartswith(_)
                | KnownBoundMethodType::ConstraintSetLowerBound
                | KnownBoundMethodType::ConstraintSetUpperBound
                | KnownBoundMethodType::ConstraintSetEquality
                | KnownBoundMethodType::ConstraintSetRange
                | KnownBoundMethodType::ConstraintSetAlways
                | KnownBoundMethodType::ConstraintSetNever
                | KnownBoundMethodType::ConstraintSetImpliesSubtypeOf(_)
                | KnownBoundMethodType::ConstraintSetSatisfies(_)
                | KnownBoundMethodType::ConstraintSetExists(_)
                | KnownBoundMethodType::ConstraintSetForAll(_)
                | KnownBoundMethodType::ConstraintSetSolutionsFor(_)
                | KnownBoundMethodType::ConstraintSetSolutions(_)
                | KnownBoundMethodType::ConstraintSetIsAlwaysSatisfied(_)
                | KnownBoundMethodType::ConstraintSetIsNeverSatisfied(_)
                | KnownBoundMethodType::ConstraintSetIsTriviallyAlwaysSatisfied(_)
                | KnownBoundMethodType::ConstraintSetIsTriviallyNeverSatisfied(_)
                | KnownBoundMethodType::ConstraintSetWithDetailedDisplay(_),
            )
            | Type::DataclassDecorator(_)
            | Type::DataclassTransformer(_)
            | Type::ModuleLiteral(..)
            | Type::LiteralValue(_)
            | Type::SpecialForm(_)
            | Type::KnownInstance(_)
            | Type::AlwaysFalsy
            | Type::AlwaysTruthy => true,

            // `T` is always a subtype of itself,
            // and `T` is always a subtype of `T | None`
            Type::TypeVar(_) => true,

            // might inherit `Any`, but subtyping is still reflexive
            Type::ClassLiteral(_) => true,

            Type::BoundMethod(_)
            | Type::Dynamic(_)
            | Type::Divergent(_)
            | Type::Recursive(_)
            | Type::NominalInstance(_)
            | Type::ProtocolInstance(_)
            | Type::GenericAlias(_)
            | Type::SubclassOf(_)
            | Type::Union(_)
            | Type::Intersection(_)
            | Type::EnumComplement(_)
            | Type::Callable(_)
            | Type::KnownBoundMethod(
                KnownBoundMethodType::MethodTypeDunderGet(_)
                | KnownBoundMethodType::DunderCall(_)
                | KnownBoundMethodType::FunctionTypeDunderGet(_)
                | KnownBoundMethodType::PropertyDunderGet(_)
                | KnownBoundMethodType::PropertyDunderSet(_)
                | KnownBoundMethodType::PropertyDunderDelete(_),
            )
            | Type::PropertyInstance(_)
            | Type::SlotDescriptor(_)
            | Type::BoundSuper(_)
            | Type::TypeIs(_)
            | Type::TypeGuard(_)
            | Type::TypeForm(_)
            | Type::TypedDict(_)
            | Type::TypeAlias(_)
            | Type::NewTypeInstance(_) => false,
        }
    }

    /// Return true if this type is a subtype of type `target`.
    ///
    /// See [`TypeRelation::Subtyping`] for more details.
    pub(crate) fn is_subtype_of(
        self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        target: Type<'db>,
    ) -> bool {
        let constraints = ConstraintSetBuilder::new();
        self.when_subtype_of(db, env, target, constraints.unlimited(), TypeVarSet::None)
            .is_always_satisfied(db, env, TypeVarSet::None)
    }

    pub(super) fn when_subtype_of<'c>(
        self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        target: Type<'db>,
        constraints: Construction<'_, 'c, 'db>,
        inferable: TypeVarSet<'db>,
    ) -> ConstraintSet<'db, 'c> {
        self.has_relation_to(
            db,
            env,
            target,
            constraints,
            inferable,
            TypeRelation::Subtyping,
        )
    }

    pub(super) fn when_constraint_set_subtype_of<'c>(
        self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        target: Type<'db>,
        constraints: Construction<'_, 'c, 'db>,
        inferable: TypeVarSet<'db>,
    ) -> ConstraintSet<'db, 'c> {
        self.has_relation_to_with_typevar_evaluation(
            db,
            env,
            target,
            constraints,
            inferable,
            TypeRelation::Subtyping,
            TypeVarEvaluation::Lazy,
            ConstraintProvenance::INFERRED,
        )
    }

    /// Return true if this type is assignable to type `target`.
    ///
    /// See `TypeRelation::Assignability` for more details.
    pub fn is_assignable_to(
        self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        target: Type<'db>,
    ) -> bool {
        match (self, target) {
            (Type::Callable(source), Type::Callable(target)) => {
                source.is_assignable_to(db, env, target)
            }
            _ => self.is_assignable_to_via_constraints(db, env, target),
        }
    }

    /// Checks whether the assignability constraints for this pair hold for every specialization.
    pub(super) fn is_assignable_to_via_constraints(
        self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        target: Type<'db>,
    ) -> bool {
        self.when_assignable_to_owned(db, env, target, TypeVarSet::None)
            .query(|_constraints, when| when.is_always_satisfied(db, env, TypeVarSet::None))
    }

    /// Whether an attribute accepts every value of `value_ty` through ordinary assignment.
    pub(super) fn is_attribute_writable_with(
        self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        name: &str,
        value_ty: Type<'db>,
    ) -> bool {
        let constraints = ConstraintSetBuilder::new();
        TypeRelationChecker::new(
            env,
            TypeRelation::Assignability,
            constraints.unlimited(),
            TypeVarSet::None,
            &HasRelationToVisitor::default(&constraints),
            &IsDisjointVisitor::default(&constraints),
            &SignatureRelationVisitor::default(),
            &ApplyTypeMappingVisitor::new(env),
        )
        .check_attribute_write(db, self, name, value_ty)
        .is_always_satisfied(db, env, TypeVarSet::None)
    }

    /// Re-run the assignability check with error context collection enabled.
    ///
    /// This should normally be called when `is_assignable_to` has returned `false` and we
    /// are now about to emit a diagnostic where additional context could be useful.
    ///
    /// This is a separate method so that we can skip this expensive check when diagnostics
    /// are suppressed.
    pub(crate) fn assignability_error_context(
        self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        target: Type<'db>,
    ) -> ErrorContextTree<'db> {
        self.relation_error_context(db, env, TypeRelation::Assignability, target)
    }

    /// Re-run the pure redundancy check with error context collection enabled.
    ///
    /// This should normally be called when `is_pure_redundant_with` has returned `false`
    /// and we are now about to emit a diagnostic where additional context could be
    /// useful.
    ///
    /// This is a separate method so that we can skip this expensive check when diagnostics
    /// are suppressed.
    pub(crate) fn pure_redundancy_error_context(
        self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        target: Type<'db>,
    ) -> ErrorContextTree<'db> {
        self.relation_error_context(db, env, TypeRelation::Redundancy { pure: true }, target)
    }

    /// Re-run the relation check with error context collection enabled.
    ///
    /// This is a separate method so that we can skip this expensive check when diagnostics
    /// are suppressed.
    fn relation_error_context(
        self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        relation: TypeRelation,
        target: Type<'db>,
    ) -> ErrorContextTree<'db> {
        // For example, if `Base.f` accepts `bytes`, overloads of `Child.f` for `int` and `str`
        // both fail the original check. The checker suppresses notes for individual alternatives,
        // so trying those overloads again would leave the error context empty.
        if let (Type::Callable(source), Type::Callable(target)) = (self, target)
            && !source
                .signatures(db)
                .may_explain_relation_to(db, target.signatures(db))
        {
            return ErrorContextTree::new(relation);
        }
        let builder = ConstraintSetBuilder::new();
        let checker = TypeRelationChecker {
            env,
            constraints: builder.unlimited(),
            inferable: TypeVarSet::None,
            relation,
            typevar_evaluation: TypeVarEvaluation::Eager,
            context_tree: Some(ErrorContextTree::new(relation)),
            provenance: ConstraintProvenance::INFERRED,
            perform_expensive_checks: true,
            relation_visitor: &HasRelationToVisitor::default(&builder),
            disjointness_visitor: &IsDisjointVisitor::default(&builder),
            signature_relation_visitor: &SignatureRelationVisitor::default(),
            materialization_visitor: &ApplyTypeMappingVisitor::new(env),
        };
        checker.check_type_pair(db, self, target);
        checker.into_error_context()
    }

    /// Return true if this type is assignable to type `target` using constraint-set typevar rules.
    pub(crate) fn is_constraint_set_assignable_to(
        self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        target: Type<'db>,
    ) -> bool {
        let constraints = ConstraintSetBuilder::new();
        self.when_constraint_set_assignable_to(
            db,
            env,
            target,
            constraints.unlimited(),
            TypeVarSet::All,
        )
        .is_always_satisfied_in_isolation(db, env)
    }

    /// Return true if this type is a subtype of `target` for every specialization of the type
    /// variables in either type.
    pub(super) fn is_constraint_set_subtype_of(
        self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        target: Type<'db>,
    ) -> bool {
        #[salsa::tracked(returns(copy), cycle_initial=|_, _, _, _| false, heap_size=ruff_memory_usage::heap_size)]
        fn is_constraint_set_subtype_of_impl<'db>(db: &'db dyn Db, types: TypePair<'db>) -> bool {
            let env = ProgramEnvironment::from_program(types.program(db));
            let constraints = ConstraintSetBuilder::new();
            types
                .first(db)
                .when_constraint_set_subtype_of(
                    db,
                    &env,
                    types.second(db),
                    constraints.unlimited(),
                    TypeVarSet::All,
                )
                .is_always_satisfied_in_isolation(db, &env)
        }

        is_constraint_set_subtype_of_impl(db, TypePair::new(db, env.program(db), self, target))
    }

    /// Whether a nominal argument or one of its alternatives represents a family of
    /// specializations after narrowing.
    pub(super) fn has_top_materialization(
        self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
    ) -> bool {
        let is_top = |ty: Type<'db>| {
            ty.as_nominal_instance()
                .filter(|instance| !instance.is_exact_tuple())
                .and_then(|instance| instance.class(db, env).into_generic_alias())
                .is_some_and(|alias| {
                    alias.specialization(db).materialization_kind(db)
                        == Some(MaterializationKind::Top)
                })
        };
        let narrowed = |ty: Type<'db>| match ty.resolve_type_alias(db) {
            Type::Intersection(intersection) => intersection.iter_positive(db).any(is_top),
            ty => is_top(ty),
        };
        match self.expand_top_level_aliases(db, env) {
            Type::Union(union) => union.elements(db).iter().copied().any(narrowed),
            ty => narrowed(ty),
        }
    }

    pub(super) fn when_assignable_to<'c>(
        self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        target: Type<'db>,
        constraints: Construction<'_, 'c, 'db>,
        inferable: TypeVarSet<'db>,
    ) -> ConstraintSet<'db, 'c> {
        self.has_relation_to(
            db,
            env,
            target,
            constraints,
            inferable,
            TypeRelation::Assignability,
        )
    }

    pub(super) fn when_assignable_to_owned(
        self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        target: Type<'db>,
        inferable: TypeVarSet<'db>,
    ) -> Cow<'db, OwnedConstraintSet<'db>> {
        fn when_assignable_to_impl<'db>(
            db: &'db dyn Db,
            program: Program<'db>,
            source: Type<'db>,
            target: Type<'db>,
            inferable: TypeVarSet<'db>,
        ) -> OwnedConstraintSet<'db> {
            let env = ProgramEnvironment::from_program(program);
            ConstraintSetBuilder::new().into_owned(|constraints| {
                source.when_assignable_to(db, &env, target, constraints, inferable)
            })
        }

        #[salsa::tracked(
            returns(ref),
            cycle_initial=|_, _, _, _| OwnedConstraintSet::always(),
            heap_size=ruff_memory_usage::heap_size,
        )]
        fn when_assignable_to_owned_impl<'db>(
            db: &'db dyn Db,
            types: TypePair<'db>,
        ) -> OwnedConstraintSet<'db> {
            when_assignable_to_impl(
                db,
                types.program(db),
                types.first(db),
                types.second(db),
                TypeVarSet::None,
            )
        }

        #[salsa::tracked(
            returns(ref),
            cycle_initial=|_, _, _, _, _, _, _| OwnedConstraintSet::always(),
            heap_size=ruff_memory_usage::heap_size,
        )]
        fn when_assignable_to_owned_with_inferable_impl<'db>(
            db: &'db dyn Db,
            program: Program<'db>,
            source: Type<'db>,
            target: Type<'db>,
            inferable: TypeVarSet<'db>,
        ) -> OwnedConstraintSet<'db> {
            when_assignable_to_impl(db, program, source, target, inferable)
        }

        self.assert_not_recursive_var();
        target.assert_not_recursive_var();
        if self.is_trivially_assignable_to(db, target) {
            return Cow::Owned(OwnedConstraintSet::always());
        }

        if should_inline_assignability_check(self, target) {
            return Cow::Owned(ConstraintSetBuilder::new().into_owned(|constraints| {
                self.when_assignable_to(db, env, target, constraints, inferable)
            }));
        }

        // The pair ID is the query key on its own. With additional arguments, Salsa interns
        // the whole argument tuple, so pass the fields directly to avoid a second lookup.
        let program = env.program(db);
        Cow::Borrowed(match inferable {
            TypeVarSet::None => {
                when_assignable_to_owned_impl(db, TypePair::new(db, program, self, target))
            }
            TypeVarSet::Some(_) | TypeVarSet::All => {
                when_assignable_to_owned_with_inferable_impl(db, program, self, target, inferable)
            }
        })
    }

    /// Returns `true` if assignability is known to be unconditionally satisfied before
    /// constructing the relation checker.
    pub(super) fn is_trivially_assignable_to(self, db: &'db dyn Db, target: Type<'db>) -> bool {
        if self.materialized_divergent_fallback().is_none() && self == target {
            return true;
        }

        match (self, target) {
            // A type variable in the inference scope can acquire a bound even when one of the
            // remaining shortcuts would make the relation unconditionally true.
            (Type::TypeVar(_), _) | (_, Type::TypeVar(_)) => false,
            (Type::Never | Type::Dynamic(_), _) | (_, Type::Dynamic(_)) => true,
            (_, Type::NominalInstance(instance)) if instance.is_object() => true,
            (Type::LiteralValue(literal), Type::NominalInstance(instance)) => literal
                .kind()
                .known_class()
                .is_some_and(|class| instance.has_known_class(db, class)),
            (_, Type::Union(union)) => {
                self.materialized_divergent_fallback().is_none() && union.contains_member(db, self)
            }
            (Type::Intersection(intersection), _) => {
                target.materialized_divergent_fallback().is_none()
                    && intersection.positive(db).contains(&target)
            }
            _ => false,
        }
    }

    /// Returns an _owned_ (i.e. salsa-cached) constraint set that describes when `self` is
    /// constraint-set assignable to `target`.
    ///
    /// Recursive relations are evaluated coinductively: a cycle is provisionally satisfied until
    /// another part of the relation produces a contradiction.
    pub(super) fn when_constraint_set_assignable_to_owned(
        self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        target: Type<'db>,
        inferable: TypeVarSet<'db>,
    ) -> Cow<'db, OwnedConstraintSet<'db>> {
        // Receiver specialization and call inference often compare the same recursive protocols.
        // Reuse the bounded relation whenever it completed, retrying without a limit otherwise.
        if inferable != TypeVarSet::None
            && let Some(when) =
                self.inference_relation(db, env, target, inferable, ConstraintProvenance::INFERRED)
        {
            return when;
        }
        self.when_constraint_set_assignable_to_owned_with_evaluation(
            db,
            env,
            target,
            inferable,
            TypeVarEvaluation::Lazy,
            ConstraintProvenance::INFERRED,
        )
    }

    pub(super) fn when_constraint_set_assignable_to_owned_with_evaluation(
        self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        target: Type<'db>,
        inferable: TypeVarSet<'db>,
        typevar_evaluation: TypeVarEvaluation,
        provenance: ConstraintProvenance,
    ) -> Cow<'db, OwnedConstraintSet<'db>> {
        fn when_constraint_set_assignable_to_impl<'db>(
            db: &'db dyn Db,
            env: &ProgramEnvironment<'db>,
            source: Type<'db>,
            target: Type<'db>,
            inferable: TypeVarSet<'db>,
            typevar_evaluation: TypeVarEvaluation,
            provenance: ConstraintProvenance,
        ) -> OwnedConstraintSet<'db> {
            ConstraintSetBuilder::new().into_owned(|constraints| {
                source.has_relation_to_with_typevar_evaluation(
                    db,
                    env,
                    target,
                    constraints,
                    inferable,
                    TypeRelation::Assignability,
                    typevar_evaluation,
                    provenance,
                )
            })
        }

        #[salsa::tracked(
            returns(ref),
            cycle_initial=|_, _, _, _| OwnedConstraintSet::always(),
            heap_size=ruff_memory_usage::heap_size,
        )]
        fn when_constraint_set_assignable_to_owned_impl<'db>(
            db: &'db dyn Db,
            types: TypePair<'db>,
        ) -> OwnedConstraintSet<'db> {
            when_constraint_set_assignable_to_impl(
                db,
                &ProgramEnvironment::from_program(types.program(db)),
                types.first(db),
                types.second(db),
                TypeVarSet::None,
                TypeVarEvaluation::Lazy,
                ConstraintProvenance::INFERRED,
            )
        }

        #[salsa::tracked(
            returns(ref),
            cycle_initial=|_, _, _, _, _, _, _| OwnedConstraintSet::always(),
            heap_size=ruff_memory_usage::heap_size,
        )]
        fn when_constraint_set_assignable_to_owned_with_evaluation_impl<'db>(
            db: &'db dyn Db,
            types: TypePair<'db>,
            inferable: TypeVarSet<'db>,
            typevar_evaluation: TypeVarEvaluation,
            provenance: ConstraintProvenance,
        ) -> OwnedConstraintSet<'db> {
            when_constraint_set_assignable_to_impl(
                db,
                &ProgramEnvironment::from_program(types.program(db)),
                types.first(db),
                types.second(db),
                inferable,
                typevar_evaluation,
                provenance,
            )
        }

        if self.is_trivially_assignable_to(db, target) {
            return Cow::Owned(OwnedConstraintSet::always());
        }

        if should_inline_assignability_check(self, target) {
            return Cow::Owned(when_constraint_set_assignable_to_impl(
                db,
                env,
                self,
                target,
                inferable,
                typevar_evaluation,
                provenance,
            ));
        }

        let types = TypePair::new(db, env.program(db), self, target);
        Cow::Borrowed(match (inferable, typevar_evaluation, provenance) {
            (TypeVarSet::None, TypeVarEvaluation::Lazy, ConstraintProvenance::INFERRED) => {
                when_constraint_set_assignable_to_owned_impl(db, types)
            }
            _ => when_constraint_set_assignable_to_owned_with_evaluation_impl(
                db,
                types,
                inferable,
                typevar_evaluation,
                provenance,
            ),
        })
    }

    /// Keep construction failures separate from exact assignability answers.
    pub(super) fn inference_relation(
        self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        target: Type<'db>,
        inferable: TypeVarSet<'db>,
        provenance: ConstraintProvenance,
    ) -> Option<Cow<'db, OwnedConstraintSet<'db>>> {
        fn build<'db>(
            db: &'db dyn Db,
            env: &ProgramEnvironment<'db>,
            source: Type<'db>,
            target: Type<'db>,
            inferable: TypeVarSet<'db>,
            provenance: ConstraintProvenance,
        ) -> Option<OwnedConstraintSet<'db>> {
            ConstraintSetBuilder::new().try_into_owned(|constraints| {
                source.has_relation_to_with_typevar_evaluation(
                    db,
                    env,
                    target,
                    constraints,
                    inferable,
                    TypeRelation::Assignability,
                    TypeVarEvaluation::Lazy,
                    provenance,
                )
            })
        }

        #[salsa::tracked(
            returns(ref),
            cycle_initial=|_, _, _, _, _, _, _, _| Some(OwnedConstraintSet::always()),
            heap_size=ruff_memory_usage::heap_size,
        )]
        fn inference_relation_impl<'db>(
            db: &'db dyn Db,
            program: Program<'db>,
            source: Type<'db>,
            target: Type<'db>,
            inferable: TypeVarSet<'db>,
            provenance: ConstraintProvenance,
        ) -> Option<OwnedConstraintSet<'db>> {
            build(
                db,
                &ProgramEnvironment::from_program(program),
                source,
                target,
                inferable,
                provenance,
            )
        }

        if self.is_trivially_assignable_to(db, target) {
            return Some(Cow::Owned(OwnedConstraintSet::always()));
        }
        if should_inline_assignability_check(self, target) {
            return build(db, env, self, target, inferable, provenance).map(Cow::Owned);
        }
        inference_relation_impl(db, env.program(db), self, target, inferable, provenance)
            .as_ref()
            .map(Cow::Borrowed)
    }

    pub(super) fn when_constraint_set_assignable_to<'c>(
        self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        target: Type<'db>,
        constraints: Construction<'_, 'c, 'db>,
        inferable: TypeVarSet<'db>,
    ) -> ConstraintSet<'db, 'c> {
        self.has_relation_to_with_typevar_evaluation(
            db,
            env,
            target,
            constraints,
            inferable,
            TypeRelation::Assignability,
            TypeVarEvaluation::Lazy,
            ConstraintProvenance::INFERRED,
        )
    }

    /// Return `true` if it would be redundant to add `self` to a union that already contains `other`.
    ///
    /// See [`TypeRelation::Redundancy`] for more details.
    pub(super) fn is_redundant_with(
        self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        other: Type<'db>,
    ) -> bool {
        if self == other {
            return true;
        }

        // Avoid creating a cached relation query for comparisons that class origins alone can
        // reject. The general relation below would also return false; this is only a shortcut.
        if let (Type::Intersection(source), Type::Intersection(target)) = (self, other)
            && has_missing_generic_nominal_bound(db, env, source, target)
        {
            return false;
        }

        let program = env.program(db);
        // Order only the storage key. A hash collision simply means that the two
        // directions get separate keys, since Salsa still compares the full types.
        if FxBuildHasher.hash_one(self) <= FxBuildHasher.hash_one(other) {
            RedundancyPair::new(db, program, self, other).first_redundant_with_second(db)
        } else {
            RedundancyPair::new(db, program, other, self).second_redundant_with_first(db)
        }
    }

    /// Return `true` if `self` is redundant with `other` under the pure redundancy relation.
    ///
    /// Unlike [`Self::is_redundant_with`], this does not apply shortcuts intended for simplifying
    /// unions.
    pub(crate) fn is_pure_redundant_with(
        self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        other: Type<'db>,
    ) -> bool {
        if self == other {
            return true;
        }

        let program = env.program(db);
        let env = ProgramEnvironment::from_program(program);
        self.has_relation_to(
            db,
            &env,
            other,
            ConstraintSetBuilder::new().unlimited(),
            TypeVarSet::None,
            TypeRelation::Redundancy { pure: true },
        )
        .is_always_satisfied(db, &env, TypeVarSet::None)
    }

    pub(super) fn has_relation_to<'c>(
        self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        target: Type<'db>,
        constraints: Construction<'_, 'c, 'db>,
        inferable: TypeVarSet<'db>,
        relation: TypeRelation,
    ) -> ConstraintSet<'db, 'c> {
        self.has_relation_to_with_typevar_evaluation(
            db,
            env,
            target,
            constraints,
            inferable,
            relation,
            TypeVarEvaluation::Eager,
            ConstraintProvenance::INFERRED,
        )
    }

    #[expect(clippy::too_many_arguments)]
    fn has_relation_to_with_typevar_evaluation<'c>(
        self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        target: Type<'db>,
        constraints: Construction<'_, 'c, 'db>,
        inferable: TypeVarSet<'db>,
        relation: TypeRelation,
        typevar_evaluation: TypeVarEvaluation,
        provenance: ConstraintProvenance,
    ) -> ConstraintSet<'db, 'c> {
        let relation_visitor = HasRelationToVisitor::default(constraints.builder);
        let disjointness_visitor = IsDisjointVisitor::default(constraints.builder);
        let signature_relation_visitor = SignatureRelationVisitor::default();
        let materialization_visitor = ApplyTypeMappingVisitor::new(env);
        let checker = TypeRelationChecker {
            env,
            constraints,
            inferable,
            relation,
            typevar_evaluation,
            context_tree: None,
            provenance,
            perform_expensive_checks: true,
            relation_visitor: &relation_visitor,
            disjointness_visitor: &disjointness_visitor,
            signature_relation_visitor: &signature_relation_visitor,
            materialization_visitor: &materialization_visitor,
        };
        checker.check_type_pair(db, self, target)
    }

    /// Return true if this type is [equivalent to] type `other`.
    ///
    /// Two equivalent types represent the same sets of values.
    ///
    /// > Two gradual types `A` and `B` are equivalent
    /// > (that is, the same gradual type, not merely consistent with one another)
    /// > if and only if all materializations of `A` are also materializations of `B`,
    /// > and all materializations of `B` are also materializations of `A`.
    /// >
    /// > &mdash; [Summary of type relations]
    ///
    /// [equivalent to]: https://typing.python.org/en/latest/spec/glossary.html#term-equivalent
    pub(crate) fn is_equivalent_to(
        self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        other: Type<'db>,
    ) -> bool {
        if let (Type::Never, ty) | (ty, Type::Never) = (self, other) {
            // `Never` is redundant with every type, so only the converse needs checking.
            return ty.might_be_equivalent_to_never(db)
                && ty.is_pure_redundant_with(db, env, Type::Never);
        }
        self.when_equivalent_to(db, env, other, ConstraintSetBuilder::new().unlimited())
            .is_always_satisfied(db, env, TypeVarSet::None)
    }

    /// Returns `false` for types we can cheaply distinguish from `Never`. A single such
    /// member rules out an entire union without resolving the other members.
    ///
    /// ```python
    /// type Result[T] = T | int  # Even Result[Never] contains int.
    /// ```
    ///
    /// A `true` result still needs a relation check. For example, an alias may expand to `Never`.
    fn might_be_equivalent_to_never(self, db: &'db dyn Db) -> bool {
        match self {
            Type::NominalInstance(_)
            | Type::LiteralValue(_)
            | Type::Dynamic(_)
            | Type::FunctionLiteral(_)
            | Type::BoundMethod(_)
            | Type::ClassLiteral(_) => false,
            Type::Divergent(_) => self.is_never(),
            Type::Union(union) => union
                .elements(db)
                .iter()
                .all(|element| element.might_be_equivalent_to_never(db)),
            _ => true,
        }
    }

    pub(crate) fn is_equivalent_to_with_materialization_visitor(
        self,
        db: &'db dyn Db,
        other: Type<'db>,
        materialization_visitor: &ApplyTypeMappingVisitor<'_, 'db>,
    ) -> bool {
        self.when_equivalent_to_with_materialization_visitor(
            db,
            other,
            ConstraintSetBuilder::new().unlimited(),
            materialization_visitor,
            TypeVarEvaluation::Eager,
            TypeVarSet::None,
        )
        .is_always_satisfied(db, materialization_visitor.env, TypeVarSet::None)
    }

    pub(crate) fn when_equivalent_to<'c>(
        self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        other: Type<'db>,
        constraints: Construction<'_, 'c, 'db>,
    ) -> ConstraintSet<'db, 'c> {
        let materialization_visitor = ApplyTypeMappingVisitor::new(env);
        self.when_equivalent_to_with_materialization_visitor(
            db,
            other,
            constraints,
            &materialization_visitor,
            TypeVarEvaluation::Eager,
            TypeVarSet::None,
        )
    }

    pub(super) fn when_constraint_set_equivalent_to_owned(
        self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        other: Type<'db>,
        inferable: TypeVarSet<'db>,
    ) -> Cow<'db, OwnedConstraintSet<'db>> {
        #[salsa::tracked(
            returns(ref),
            cycle_initial=|_, _, _, _, _| OwnedConstraintSet::always(),
            heap_size=ruff_memory_usage::heap_size,
        )]
        fn when_constraint_set_equivalent_to_impl<'db>(
            db: &'db dyn Db,
            types: TypePair<'db>,
            inferable: TypeVarSet<'db>,
        ) -> OwnedConstraintSet<'db> {
            let env = ProgramEnvironment::from_program(types.program(db));
            let constraints = ConstraintSetBuilder::new();
            let materialization_visitor = ApplyTypeMappingVisitor::new(&env);
            constraints.into_owned(|constraints| {
                types
                    .first(db)
                    .when_equivalent_to_with_materialization_visitor(
                        db,
                        types.second(db),
                        constraints,
                        &materialization_visitor,
                        TypeVarEvaluation::LazyForSolver,
                        inferable,
                    )
            })
        }

        if self == other {
            return Cow::Owned(OwnedConstraintSet::always());
        }

        Cow::Borrowed(when_constraint_set_equivalent_to_impl(
            db,
            TypePair::new(db, env.program(db), self, other),
            inferable,
        ))
    }

    pub(super) fn is_constraint_set_equivalent_to(
        self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        other: Type<'db>,
    ) -> bool {
        if self == other {
            return true;
        }

        self.when_constraint_set_equivalent_to_owned(db, env, other, TypeVarSet::All)
            .query(|_constraints, when| when.is_always_satisfied_in_isolation(db, env))
    }

    fn when_equivalent_to_with_materialization_visitor<'c>(
        self,
        db: &'db dyn Db,
        other: Type<'db>,
        constraints: Construction<'_, 'c, 'db>,
        materialization_visitor: &ApplyTypeMappingVisitor<'_, 'db>,
        typevar_evaluation: TypeVarEvaluation,
        inferable: TypeVarSet<'db>,
    ) -> ConstraintSet<'db, 'c> {
        let relation_visitor = HasRelationToVisitor::default(constraints.builder);
        let disjointness_visitor = IsDisjointVisitor::default(constraints.builder);
        let signature_relation_visitor = SignatureRelationVisitor::default();
        let checker = EquivalenceChecker {
            env: materialization_visitor.env,
            constraints,
            provenance: ConstraintProvenance::INFERRED,
            perform_expensive_checks: true,
            typevar_evaluation,
            inferable,
            relation_visitor: &relation_visitor,
            disjointness_visitor: &disjointness_visitor,
            signature_relation_visitor: &signature_relation_visitor,
            materialization_visitor,
        };
        checker.check_type_pair(db, self, other)
    }

    /// Return true if `self & other` should simplify to `Never`:
    /// if the intersection of the two types could never be inhabited by any
    /// possible runtime value.
    ///
    /// Our implementation of disjointness for non-fully-static types only
    /// returns true if the *top materialization* of `self` has no overlap with
    /// the *top materialization* of `other`.
    ///
    /// For example, `list[int]` is disjoint from `list[str]`: the two types have
    /// no overlap. But `list[Any]` is not disjoint from `list[str]`: there exists
    /// a fully static materialization of `list[Any]` (`list[str]`) that is a
    /// subtype of `list[str]`
    ///
    /// This function aims to have no false positives, but might return wrong
    /// `false` answers in some cases.
    pub(crate) fn is_disjoint_from(
        self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        other: Type<'db>,
    ) -> bool {
        let constraints = ConstraintSetBuilder::new();
        self.when_disjoint_from(db, env, other, constraints.unlimited(), TypeVarSet::None)
            .is_always_satisfied(db, env, TypeVarSet::None)
    }

    pub(crate) fn when_disjoint_from<'c>(
        self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        other: Type<'db>,
        constraints: Construction<'_, 'c, 'db>,
        inferable: TypeVarSet<'db>,
    ) -> ConstraintSet<'db, 'c> {
        let relation_visitor = HasRelationToVisitor::default(constraints.builder);
        let disjointness_visitor = IsDisjointVisitor::default(constraints.builder);
        let signature_relation_visitor = SignatureRelationVisitor::default();
        let materialization_visitor = ApplyTypeMappingVisitor::new(env);
        let checker = DisjointnessChecker {
            env,
            constraints,
            inferable,
            context_tree: None,
            provenance: ConstraintProvenance::INFERRED,
            perform_expensive_checks: true,
            disjointness_visitor: &disjointness_visitor,
            relation_visitor: &relation_visitor,
            signature_relation_visitor: &signature_relation_visitor,
            materialization_visitor: &materialization_visitor,
        };
        checker.check_type_pair(db, self, other)
    }

    /// Re-run a successful disjointness check with diagnostic context collection enabled.
    pub(crate) fn disjointness_error_context(
        self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        other: Type<'db>,
    ) -> ErrorContextTree<'db> {
        let constraints = ConstraintSetBuilder::new();
        let context = ErrorContextTree::new(ErrorRelation::Disjointness);
        let checker = DisjointnessChecker {
            env,
            constraints: constraints.unlimited(),
            inferable: TypeVarSet::None,
            context_tree: Some(context.clone()),
            provenance: ConstraintProvenance::INFERRED,
            perform_expensive_checks: true,
            relation_visitor: &HasRelationToVisitor::default(&constraints),
            disjointness_visitor: &IsDisjointVisitor::default(&constraints),
            signature_relation_visitor: &SignatureRelationVisitor::default(),
            materialization_visitor: &ApplyTypeMappingVisitor::new(env),
        };
        checker.check_type_pair(db, self, other);
        context
    }

    /// Checks whether `self` is disjoint from `other`, while being more accepting of false
    /// negatives. Use this when you want to _quickly_ check whether two types are _definitely_
    /// disjoint, typically for engaging a fast path in some algorithm.
    pub(crate) fn when_trivially_disjoint_from<'c>(
        self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        other: Type<'db>,
        constraints: Construction<'_, 'c, 'db>,
        inferable: TypeVarSet<'db>,
    ) -> ConstraintSet<'db, 'c> {
        let relation_visitor = HasRelationToVisitor::default(constraints.builder);
        let disjointness_visitor = IsDisjointVisitor::default(constraints.builder);
        let signature_relation_visitor = SignatureRelationVisitor::default();
        let materialization_visitor = ApplyTypeMappingVisitor::new(env);
        let checker = DisjointnessChecker {
            env,
            constraints,
            inferable,
            context_tree: None,
            provenance: ConstraintProvenance::INFERRED,
            perform_expensive_checks: false,
            disjointness_visitor: &disjointness_visitor,
            relation_visitor: &relation_visitor,
            signature_relation_visitor: &signature_relation_visitor,
            materialization_visitor: &materialization_visitor,
        };
        checker.check_type_pair(db, self, other)
    }
}

type TypePairVisitor<'db, 'c> = CycleDetector<
    'db,
    TypeRelation,
    (
        Type<'db>,
        Type<'db>,
        TypeRelation,
        TypeVarEvaluation,
        TypeVarSet<'db>,
    ),
    ConstraintSet<'db, 'c>,
    1,
>;

type TypedDictUnionCache<'db, 'c> = FxHashMap<
    (TypedDictType<'db>, TypeRelation, TypeVarEvaluation),
    (UnionType<'db>, TypeVarSet<'db>, ConstraintSet<'db, 'c>),
>;

/// Results shared within a relation check.
pub(crate) struct HasRelationToVisitor<'db, 'c> {
    pairs: TypePairVisitor<'db, 'c>,
    /// Recursive schemas often compare a source against the same union many times.
    /// Keep the last reusable union per source and mode to bound memory when targets vary.
    typed_dict_unions: RefCell<TypedDictUnionCache<'db, 'c>>,
}

impl<'db> HasIdentity<'db>
    for (
        Type<'db>,
        Type<'db>,
        TypeRelation,
        TypeVarEvaluation,
        TypeVarSet<'db>,
    )
{
    type Id = (TypeIdentity<'db>, TypeIdentity<'db>, TypeRelation, bool);

    fn is_same_active_visit(&self, other: &Self) -> bool {
        // Comparing a generic method adds its local binders to the inference scope.
        // Returning to the same type pair still closes the cycle. Completed results
        // retain the full scope in their cache key.
        self.0 == other.0 && self.1 == other.1 && self.2 == other.2 && self.3 == other.3
    }

    fn may_share_identity(&self, db: &'db dyn Db, other: &Self) -> bool {
        self.0.may_share_type_identity(db, other.0)
            && self.1.may_share_type_identity(db, other.1)
            && self.2 == other.2
            && self.3.is_lazy() == other.3.is_lazy()
    }

    fn to_identity(&self, db: &'db dyn Db) -> Self::Id {
        (
            self.0.to_type_identity(db),
            self.1.to_type_identity(db),
            self.2,
            self.3.is_lazy(),
        )
    }
}

impl<'db, 'c> HasRelationToVisitor<'db, 'c> {
    pub(crate) fn default(constraints: &'c ConstraintSetBuilder<'db>) -> Self {
        Self {
            pairs: TypePairVisitor::new(ConstraintSet::always(constraints)),
            typed_dict_unions: RefCell::default(),
        }
    }
}

/// A [`PairVisitor`] that is used in `is_disjoint_from` methods.
pub(crate) type IsDisjointVisitor<'db, 'c> = PairVisitor<'db, IsDisjoint, ConstraintSet<'db, 'c>>;

#[derive(Debug)]
pub(crate) struct IsDisjoint;

impl<'db, 'c> IsDisjointVisitor<'db, 'c> {
    pub(crate) fn default(constraints: &'c ConstraintSetBuilder<'db>) -> Self {
        IsDisjointVisitor::new(ConstraintSet::never(constraints))
    }
}

#[derive(Clone)]
pub(super) struct TypeRelationChecker<'a, 'c, 'db> {
    pub(super) env: &'a ProgramEnvironment<'db>,
    pub(super) constraints: Construction<'a, 'c, 'db>,
    pub(super) inferable: TypeVarSet<'db>,
    pub(super) relation: TypeRelation,
    pub(super) typevar_evaluation: TypeVarEvaluation,
    pub(super) provenance: ConstraintProvenance,
    context_tree: Option<ErrorContextTree<'db>>,
    perform_expensive_checks: bool,

    // N.B. these fields are private to reduce the risk of
    // "double-visiting" a given pair of types. You should
    // generally only ever call `self.relation_visitor.visit()`
    // or `self.disjointness_visitor.visit()` from
    // `check_type_pair`, never from `check_typeddict_pair` or
    // any other more "low-level" method.
    relation_visitor: &'a HasRelationToVisitor<'db, 'c>,
    disjointness_visitor: &'a IsDisjointVisitor<'db, 'c>,
    pub(super) signature_relation_visitor: &'a SignatureRelationVisitor<'db>,
    pub(super) materialization_visitor: &'a ApplyTypeMappingVisitor<'a, 'db>,
}

impl<'a, 'c, 'db> TypeRelationChecker<'a, 'c, 'db> {
    /// Create a relation checker that eagerly evaluates type variables.
    #[expect(clippy::too_many_arguments)]
    pub(super) fn new(
        env: &'a ProgramEnvironment<'db>,
        relation: TypeRelation,
        constraints: Construction<'a, 'c, 'db>,
        inferable: TypeVarSet<'db>,
        relation_visitor: &'a HasRelationToVisitor<'db, 'c>,
        disjointness_visitor: &'a IsDisjointVisitor<'db, 'c>,
        signature_relation_visitor: &'a SignatureRelationVisitor<'db>,
        materialization_visitor: &'a ApplyTypeMappingVisitor<'a, 'db>,
    ) -> Self {
        Self {
            env,
            constraints,
            inferable,
            relation,
            typevar_evaluation: TypeVarEvaluation::Eager,
            context_tree: None,
            provenance: ConstraintProvenance::INFERRED,
            perform_expensive_checks: true,
            relation_visitor,
            disjointness_visitor,
            signature_relation_visitor,
            materialization_visitor,
        }
    }

    pub(super) fn subtyping(
        env: &'a ProgramEnvironment<'db>,
        constraints: Construction<'a, 'c, 'db>,
        inferable: TypeVarSet<'db>,
        relation_visitor: &'a HasRelationToVisitor<'db, 'c>,
        disjointness_visitor: &'a IsDisjointVisitor<'db, 'c>,
        signature_relation_visitor: &'a SignatureRelationVisitor<'db>,
        materialization_visitor: &'a ApplyTypeMappingVisitor<'a, 'db>,
    ) -> Self {
        Self::new(
            env,
            TypeRelation::Subtyping,
            constraints,
            inferable,
            relation_visitor,
            disjointness_visitor,
            signature_relation_visitor,
            materialization_visitor,
        )
    }

    pub(super) fn constraint_set_assignability(
        env: &'a ProgramEnvironment<'db>,
        constraints: Construction<'a, 'c, 'db>,
        inferable: TypeVarSet<'db>,
        relation_visitor: &'a HasRelationToVisitor<'db, 'c>,
        disjointness_visitor: &'a IsDisjointVisitor<'db, 'c>,
        signature_relation_visitor: &'a SignatureRelationVisitor<'db>,
        materialization_visitor: &'a ApplyTypeMappingVisitor<'a, 'db>,
    ) -> Self {
        Self {
            typevar_evaluation: TypeVarEvaluation::Lazy,
            ..Self::new(
                env,
                TypeRelation::Assignability,
                constraints,
                inferable,
                relation_visitor,
                disjointness_visitor,
                signature_relation_visitor,
                materialization_visitor,
            )
        }
    }

    pub(super) fn constraint_set_assignability_with_context(
        env: &'a ProgramEnvironment<'db>,
        constraints: Construction<'a, 'c, 'db>,
        inferable: TypeVarSet<'db>,
        relation_visitor: &'a HasRelationToVisitor<'db, 'c>,
        disjointness_visitor: &'a IsDisjointVisitor<'db, 'c>,
        signature_relation_visitor: &'a SignatureRelationVisitor<'db>,
        materialization_visitor: &'a ApplyTypeMappingVisitor<'a, 'db>,
    ) -> Self {
        Self {
            context_tree: Some(ErrorContextTree::new(TypeRelation::Assignability)),
            ..Self::constraint_set_assignability(
                env,
                constraints,
                inferable,
                relation_visitor,
                disjointness_visitor,
                signature_relation_visitor,
                materialization_visitor,
            )
        }
    }

    pub(super) fn assignability_with_context(
        env: &'a ProgramEnvironment<'db>,
        constraints: Construction<'a, 'c, 'db>,
        relation_visitor: &'a HasRelationToVisitor<'db, 'c>,
        disjointness_visitor: &'a IsDisjointVisitor<'db, 'c>,
        signature_relation_visitor: &'a SignatureRelationVisitor<'db>,
        materialization_visitor: &'a ApplyTypeMappingVisitor<'a, 'db>,
    ) -> Self {
        Self {
            env,
            constraints,
            inferable: TypeVarSet::None,
            relation: TypeRelation::Assignability,
            typevar_evaluation: TypeVarEvaluation::Eager,
            context_tree: Some(ErrorContextTree::new(TypeRelation::Assignability)),
            provenance: ConstraintProvenance::INFERRED,
            perform_expensive_checks: true,
            relation_visitor,
            disjointness_visitor,
            signature_relation_visitor,
            materialization_visitor,
        }
    }

    pub(super) fn with_inferable_typevars(&self, inferable: TypeVarSet<'db>) -> Self {
        Self {
            inferable,
            ..self.clone()
        }
    }

    pub(super) fn collects(&self, db: &'db dyn Db, typevar: BoundTypeVarInstance<'db>) -> bool {
        self.typevar_evaluation.is_lazy() && typevar.is_inferable(db, self.inferable)
    }

    pub(super) fn try_is_never_satisfied(
        &self,
        db: &'db dyn Db,
        set: ConstraintSet<'db, 'c>,
    ) -> Result<bool, ProjectionError> {
        set.try_is_never_satisfied(db, self.env, self.inferable, self.constraints.budget)
    }

    pub(super) fn try_is_always_satisfied(
        &self,
        db: &'db dyn Db,
        set: ConstraintSet<'db, 'c>,
    ) -> Result<bool, ProjectionError> {
        set.try_is_always_satisfied(db, self.env, self.inferable, self.constraints.budget)
    }

    /// Checks class subtyping without discarding the active recursive relation state.
    pub(super) fn is_class_subtype(
        &self,
        db: &'db dyn Db,
        source: ClassType<'db>,
        target: ClassType<'db>,
    ) -> Result<bool, ProjectionError> {
        let env = self.env;
        let checker = Self {
            provenance: self.provenance,
            ..Self::subtyping(
                env,
                self.constraints,
                TypeVarSet::None,
                self.relation_visitor,
                self.disjointness_visitor,
                self.signature_relation_visitor,
                self.materialization_visitor,
            )
        };
        checker.try_is_always_satisfied(db, checker.check_class_pair(db, source, target))
    }

    fn collect_typevar_lower_bound(
        &self,
        db: &'db dyn Db,
        source: Type<'db>,
        bound_typevar: BoundTypeVarInstance<'db>,
    ) -> ConstraintSet<'db, 'c> {
        let env = self.env;
        let lower = if self.relation.is_subtyping() {
            source.top_materialization(db, env)
        } else {
            source
        };
        let inferred = ConstraintSet::constrain_typevar_lower_bound(
            db,
            env,
            self.constraints,
            self.provenance,
            self.inferable,
            bound_typevar,
            lower,
        );
        self.check_declared_typevar_bounds(db, source, bound_typevar, inferred)
    }

    pub(super) fn check_declared_typevar_bounds(
        &self,
        db: &'db dyn Db,
        source: Type<'db>,
        bound_typevar: BoundTypeVarInstance<'db>,
        inferred: ConstraintSet<'db, 'c>,
    ) -> ConstraintSet<'db, 'c> {
        let env = self.env;
        if self.typevar_evaluation == TypeVarEvaluation::LazyWithEagerBounds
            && let Some(domain) = bound_typevar.typevar(db).bound_or_constraints(db, env)
        {
            let mut eager = self.clone();
            eager.typevar_evaluation = TypeVarEvaluation::Eager;
            return inferred.and(db, self.constraints, || match domain {
                TypeVarBoundOrConstraints::UpperBound(bound) => {
                    eager.check_type_pair(db, source, bound)
                }
                // A receiver restriction can narrow a class type variable to a different
                // choice for each specialization. TODO: Preserve the declared choices
                // through projection so we can check them together with the receiver.
                TypeVarBoundOrConstraints::Constraints(_) if source.has_typevar(db, env) => {
                    self.always()
                }
                TypeVarBoundOrConstraints::Constraints(choices) => choices
                    .elements(db)
                    .iter()
                    .when_any(db, self.constraints, |&choice| {
                        eager.check_type_pair(db, source, choice)
                    }),
            });
        }
        inferred
    }

    pub(super) const fn is_eager_assignability(&self) -> bool {
        self.relation.is_assignability()
            && matches!(self.typevar_evaluation, TypeVarEvaluation::Eager)
    }

    fn should_expand_intersection(
        &self,
        db: &'db dyn Db,
        intersection: IntersectionType<'db>,
    ) -> bool {
        intersection
            .positive(db)
            .iter()
            .any(|element| match element {
                Type::TypeVar(tvar) => !tvar.is_inferable(db, self.inferable.explicit_typevars()),
                Type::NewTypeInstance(newtype) => newtype.concrete_base_type(db).is_union(),
                _ => false,
            })
    }

    fn check_target_callable(
        &self,
        db: &'db dyn Db,
        source: Type<'db>,
        target_callable: CallableType<'db>,
    ) -> ConstraintSet<'db, 'c> {
        let env = self.env;
        self.with_recursion_guard(db, source, Type::Callable(target_callable), || {
            // Bound methods can be assigned to inferred function-like callback types,
            // but are not nominal subtypes of functions.
            let target_callable = if self.relation.is_assignability()
                && matches!(source, Type::BoundMethod(_))
                && target_callable.is_function_like(db)
            {
                target_callable.into_regular(db)
            } else {
                target_callable
            };
            let Some(callables) = source.try_upcast_to_callable_with_policy(
                db,
                env,
                UpcastPolicy::from(self.relation),
            ) else {
                return self.never();
            };

            let result = self.check_callables_vs_callable(db, &callables, target_callable);

            if let Some(context) = self.report_context()
                && self.should_provide_callable_upcast_context(source)
                && result.is_never_satisfied(db, env, self.inferable)
            {
                context.push(ErrorContext::InferredCallableType {
                    source,
                    callable: callables.to_type(db, env),
                });
            }

            result
        })
    }

    // Instances of classes that inherit from an explicit `Any` base retain their nominal
    // identity and precise members, but have the same assignability as `Any`.
    fn is_assignable_via_any_base(&self, source: Type<'db>) -> bool {
        self.relation.is_assignability()
            && matches!(source, Type::NominalInstance(instance) if instance.inherits_from_explicit_any())
    }

    fn check_source_typevar_bounds(
        &self,
        db: &'db dyn Db,
        source: Type<'db>,
        bound_or_constraints: TypeVarBoundOrConstraints<'db>,
        target: Type<'db>,
    ) -> ConstraintSet<'db, 'c> {
        match bound_or_constraints {
            // Use the upper bound to find the implementation, but bind its methods to the
            // original receiver. Otherwise a method returning Self widens to the bound.
            TypeVarBoundOrConstraints::UpperBound(bound)
                if let Type::ProtocolInstance(protocol) = target
                    && let bound @ (Type::NominalInstance(_) | Type::ProtocolInstance(_)) =
                        bound.resolve_type_alias(db)
                    && bound != target =>
            {
                self.with_recursion_guard(db, source, target, || {
                    self.check_type_satisfies_protocol(db, bound, source, protocol)
                })
            }
            // TODO: Preserve the original receiver when checking each arm of a union
            // bound or each declared constraint, so `Self` stays tied to the caller.
            TypeVarBoundOrConstraints::UpperBound(bound) => self.check_type_pair(db, bound, target),
            TypeVarBoundOrConstraints::Constraints(constraints) => constraints
                .elements(db)
                .iter()
                .when_all(db, self.constraints, |&constraint| {
                    self.check_type_pair(db, constraint, target)
                }),
        }
    }

    fn check_source_union(
        &self,
        db: &'db dyn Db,
        union: UnionType<'db>,
        target: Type<'db>,
    ) -> ConstraintSet<'db, 'c> {
        if let Some(supertype) = union.common_literal_supertype(db, self.env) {
            // Use the broader supertype only as a positive proof. If it has the requested
            // relation to the target, then every literal in the union does too. Otherwise,
            // check each literal individually.
            let supertype_result =
                self.without_context_collection(|| self.check_type_pair(db, supertype, target));
            if supertype_result.short_circuits_or() {
                return supertype_result;
            }
        }

        union
            .elements(db)
            .iter()
            .when_all(db, self.constraints, |&element| {
                let constraint_set = self.check_type_pair(db, element, target);
                if let Some(context) = self.report_context()
                    && constraint_set.is_never_satisfied(db, self.env, self.inferable)
                {
                    context.push(ErrorContext::NotAllUnionElementsAssignable {
                        element,
                        union: Type::Union(union),
                        target,
                    });
                }
                constraint_set
            })
    }

    fn check_target_union(
        &self,
        db: &'db dyn Db,
        source: Type<'db>,
        union: UnionType<'db>,
    ) -> ConstraintSet<'db, 'c> {
        let target = Type::Union(union);
        if self.relation.is_assignability()
            && self.typevar_evaluation.is_lazy()
            && let Type::TypeVar(fixed) = source
            && !fixed.is_inferable(db, self.inferable)
            && let Some((variable, remaining)) =
                union.residual_typevar_lower_bound(db, self.env, fixed, self.inferable)
        {
            if remaining.is_never() {
                return self.always();
            }
            let variable = Type::TypeVar(variable);
            let constrain_remaining = || self.check_type_pair(db, remaining, variable);
            if remaining != source
                && let Some(domain @ TypeVarBoundOrConstraints::Constraints(_)) =
                    fixed.typevar(db).bound_or_constraints(db, self.env)
            {
                let specialized = union.map_leave_aliases(db, self.env, |&arm| {
                    if arm == variable { remaining } else { arm }
                });
                if !source.is_assignable_to(db, self.env, specialized) {
                    // For `U: (int, str)` matched against `T | int`, checking each choice
                    // infers `str` when we can't prove `U ≤ (U & str) | int`. Also retain
                    // `U & str ≤ T` so an invariant `list[U]` context can select `T = U`.
                    return self
                        .check_source_typevar_bounds(db, source, domain, target)
                        .or(db, self.constraints, constrain_remaining);
                }
            }
            return constrain_remaining();
        }
        if let Type::Intersection(intersection) = source
            && let Some(alternatives) = intersection.finite_alternative_union(db, self.env)
        {
            return self.check_type_pair(db, alternatives, target);
        }

        // Fast path for pattern narrowing, which can compare many intersections against the
        // same wide union. If the source intersection and every arm require a single nominal
        // class and have only nominal exclusions, the cached index lets us skip arms the
        // source cannot match. Keep the full traversal when collecting error context for each arm.
        if source.is_intersection()
            && !self.is_context_collection_enabled()
            && let Some(source_class) = nominal_intersection_bound(db, self.env, source)
            && let Some(index) = nominal_union_index(db, self.env.program(db), union)
            // A gradual base can make the source assignable to a class outside its known MRO.
            && !(self.relation.is_assignability()
                && source_class.iter_mro(db).any(|base| {
                    matches!(base, ClassBase::Any | ClassBase::Dynamic(_) | ClassBase::Divergent(_))
                }))
        {
            // A successful alternative needs the same nominal class or one of its bases.
            // Check class identity separately: an unspecialized generic class acquires default
            // arguments in its MRO. The full relation still checks each alternative's exclusions.
            let mut matching = std::iter::once(source_class)
                .chain(source_class.iter_mro(db).filter_map(|base| match base {
                    ClassBase::Class(ClassType::NonGeneric(class)) if class != source_class => {
                        Some(class)
                    }
                    _ => None,
                }))
                .filter_map(|class| index.get(&class));
            let Some(elements) = matching.next() else {
                return self.never();
            };
            // One group preserves the target union's comparison order. If several bounds match,
            // use the original traversal so recursive inherited specializations keep that order.
            if matching.next().is_none() {
                return elements.iter().when_any(db, self.constraints, |&element| {
                    self.check_type_pair(db, source, element)
                });
            }
        }

        let elements = union.elements(db);
        let check_expanded_source = || {
            // Normally non-unions cannot directly contain unions in our model due to the fact that
            // we enforce a DNF structure on our set-theoretic types. However, it *is* possible for
            // there to be a newtype of a union, for an intersection to contain a newtype of a
            // union, or for a non-inferable typevar (possibly inside an intersection) to widen to a
            // bound or set of constraints that exposes a union; this requires special handling.
            match source {
                Type::TypeVar(typevar)
                    if !typevar.is_inferable(db, self.inferable.explicit_typevars())
                        && let Some(bound_or_constraints) =
                            typevar.typevar(db).bound_or_constraints(db, self.env) =>
                {
                    // A nominal or protocol bound exposes no union to distribute. Comparing
                    // it again against the entire union widens the receiver in protocol arms.
                    if let TypeVarBoundOrConstraints::UpperBound(bound) = bound_or_constraints
                        && matches!(
                            bound.resolve_type_alias(db),
                            Type::NominalInstance(_) | Type::ProtocolInstance(_)
                        )
                    {
                        return self.never();
                    }
                    self.check_source_typevar_bounds(db, source, bound_or_constraints, target)
                }
                Type::Intersection(intersection)
                    if self.should_expand_intersection(db, intersection) =>
                {
                    // A plain type-variable arm already records the required lower bound if all
                    // other arms are disjoint. Expanding `int & U` to `int` when matching
                    // `T | None` can erase `U`.
                    let is_plain_typevar = |element: Type<'db>| {
                        element
                            .as_typevar()
                            .is_some_and(|variable| variable.domain(db) == TypeVarDomain::Type)
                    };
                    let expand = || {
                        self.check_type_pair(
                            db,
                            intersection.with_expanded_typevars_and_newtypes(db, self.env),
                            target,
                        )
                    };
                    if self.typevar_evaluation.is_lazy()
                        && elements.iter().copied().any(is_plain_typevar)
                    {
                        let mut overlaps_plain = false;
                        for &arm in elements {
                            // Even an inferable arm cannot overlap outside its declared
                            // domain. For example, `N: None` is disjoint from `U & ~None`.
                            let element = arm
                                .as_typevar()
                                .filter(|var| {
                                    var.is_inferable(db, self.inferable.explicit_typevars())
                                })
                                .and_then(|var| var.typevar(db).bound_or_constraints(db, self.env))
                                .map_or(arm, |domain| domain.as_type(db, self.env));
                            let disjoint = self
                                .as_disjointness_checker()
                                .check_type_pair(db, source, element);
                            if try_constraint!(disjoint.check_budget())
                                .is_trivially_always_satisfied()
                            {
                                continue;
                            }
                            if overlaps_plain || !is_plain_typevar(arm) {
                                return expand();
                            }
                            overlaps_plain = true;
                        }
                        // If all arms are disjoint, expansion can partition a large union among
                        // variables whose bounds it violates and lose those diagnostics.
                        return self.never();
                    }
                    expand()
                }
                Type::NewTypeInstance(newtype) => {
                    let concrete_base = newtype.concrete_base_type(db);
                    if concrete_base.is_union() {
                        self.check_type_pair(db, concrete_base, target)
                    } else {
                        self.never()
                    }
                }
                _ => self.never(),
            }
        };

        // Reuse the union result only if every arm we visit already has a completed
        // TypedDict comparison. Repeating the traversal would then combine the same
        // constraints in the same order. On the first miss, fall back to ordinary
        // checking for the rest of the union, since a recursive arm can be provisional.
        let context_tree = self.report_context();
        let mut cache_source = source.as_typed_dict().filter(|_| context_tree.is_none());

        let mut elements_context = vec![];
        let result = elements
            .iter()
            .when_any(db, self.constraints, |&element| {
                // Union membership already handled reflexivity. With context collection
                // disabled, the pair guard accepts every completed TypedDict result.
                if cache_source.is_some()
                    && element.is_typed_dict()
                    && let Some(result) = self.relation_visitor.pairs.completed(&(
                        source,
                        element,
                        self.relation,
                        self.typevar_evaluation,
                        self.inferable,
                    ))
                {
                    // Save the slot for a union that needs more than one pair lookup.
                    if result.is_trivially_always_satisfied() && element == elements[0] {
                        cache_source = None;
                    }
                    return result;
                }
                cache_source = None;

                let result = self.check_type_pair(db, source, element);
                if let Some(context_tree) = context_tree {
                    let context = context_tree.take();
                    if !context.is_empty() {
                        elements_context.push(context);
                    }
                }
                result
            })
            .or(db, self.constraints, check_expanded_source)
            .or(db, self.constraints, || {
                let has_exclusions = |element: Type<'db>| {
                    matches!(element, Type::Intersection(intersection) if !intersection.negative(db).is_empty())
                };
                if !self.is_eager_assignability()
                    || !elements.iter().copied().any(has_exclusions)
                {
                    return self.never();
                }

                // A gradual union can cover the source collectively even when no arm does:
                // `U` is assignable to `(U & ~Top[A]) | A`. Materializing the covering arm A
                // gives `(U & ~Top[A]) | Top[A]`, which simplifies to `U | Top[A]`: Top[A]
                // restores the part excluded from U. Leave intersections with exclusions intact.
                // Keep type-variable domains unchanged, since they describe the specializations
                // allowed in this relation.
                let materialization_visitor = ApplyTypeMappingVisitor {
                    materialize_typevar_bounds_and_defaults: false,
                    ..self.materialization_visitor.for_new_materialization_root()
                };
                let materialized = UnionType::from_elements(
                    db,
                    self.env,
                    elements.iter().copied().map(|element| {
                        if has_exclusions(element) {
                            element
                        } else {
                            element.materialize(db, MaterializationKind::Top, &materialization_visitor)
                        }
                    }),
                );
                if materialized == target {
                    return self.never();
                }
                self.without_context_collection(|| self.check_type_pair(db, source, materialized))
            });

        if let Some(source) = cache_source {
            self.relation_visitor.typed_dict_unions.borrow_mut().insert(
                (source, self.relation, self.typevar_evaluation),
                (union, self.inferable, result),
            );
        }

        if context_tree.is_some()
            && !elements_context.is_empty()
            && result.is_never_satisfied(db, self.env, self.inferable)
        {
            let elements_without_context = elements.len() - elements_context.len();
            if elements_without_context > 0 && elements_without_context < elements.len() {
                elements_context.push(ErrorContextTree::from_context(
                    ErrorContext::NotAssignableToNOtherUnionElements {
                        n: elements_without_context,
                    },
                    self.relation,
                ));
            }
            self.set_context(
                ErrorContext::NotAssignableToAnyUnionElement {
                    source,
                    union: target,
                },
                elements_context,
            );
        }

        result
    }

    fn check_target_intersection(
        &self,
        db: &'db dyn Db,
        source: Type<'db>,
        intersection: IntersectionType<'db>,
    ) -> ConstraintSet<'db, 'c> {
        intersection
            .positive(db)
            .iter()
            .when_all(db, self.constraints, |&positive| {
                let constraint_set = self.check_type_pair(db, source, positive);
                if let Some(context) = self.report_context()
                    && constraint_set.is_never_satisfied(db, self.env, self.inferable)
                {
                    context.push(ErrorContext::NotAssignableToIntersectionElement {
                        source,
                        element: positive,
                        intersection: Type::Intersection(intersection),
                    });
                }
                constraint_set
            })
            .and(db, self.constraints, || {
                // For subtyping, we would want to check whether the *top materialization* of
                // `source` is disjoint from the *top materialization* of `negative`. As an
                // optimization, however, we can avoid this explicit transformation here, since
                // our `Type::is_disjoint_from` implementation already only returns true for
                // `T.is_disjoint_from(U)` if the *top materialization* of `T` is disjoint from the
                // *top materialization* of `U`.
                //
                // Note that the implementation of redundancy here may be too strict from a
                // theoretical perspective: under redundancy, `T <: ~U` if `Bottom[T]` is disjoint
                // from `Top[U]` and `Bottom[U]` is disjoint from `Top[T]`. It's possible that this
                // could be improved. For now, however, we err on the side of strictness for our
                // redundancy implementation: a fully complete implementation of redundancy may
                // lead to non-transitivity (highly undesirable); and pragmatically, a full
                // implementation of redundancy may not generally lead to simpler types in many
                // situations.
                let source_ty = match self.relation {
                    TypeRelation::Subtyping | TypeRelation::Redundancy { .. } => source,
                    TypeRelation::Assignability => source.bottom_materialization(db, self.env),
                };
                intersection
                    .negative(db)
                    .iter()
                    .when_all(db, self.constraints, |&negative| {
                        let negative = match self.relation {
                            TypeRelation::Subtyping | TypeRelation::Redundancy { .. } => negative,
                            TypeRelation::Assignability => {
                                negative.bottom_materialization(db, self.env)
                            }
                        };
                        self.as_disjointness_checker()
                            .check_type_pair(db, source_ty, negative)
                    })
            })
    }

    /// Check `(U & ~A) ≤ B` for static `A` and `B`. When collecting constraints,
    /// use the equivalent bound `U ≤ B | A` to retain specializations such as `U = A`.
    fn check_typevar_with_exclusions(
        &self,
        db: &'db dyn Db,
        intersection: IntersectionType<'db>,
        target: Type<'db>,
    ) -> Option<ConstraintSet<'db, 'c>> {
        let positive = intersection.iter_positive(db).exactly_one().ok()?;
        let typevar = positive.as_typevar()?;
        let collects = self.collects(db, typevar);
        let preserve_exclusions =
            self.typevar_evaluation == TypeVarEvaluation::LazyForSolver && collects;
        // When specializing a generic callable, the target can provide more specific evidence
        // for its local type variable. Matching `(T) -> T & ~str` against `(U) -> int` can infer
        // `int` for both variables. Solver implications need the bound on the whole intersection.
        if typevar.domain(db) != TypeVarDomain::Type
            || (!preserve_exclusions
                && typevar.is_inferable(db, self.inferable.explicit_typevars()))
        {
            return None;
        }

        let env = self.env;
        let upper_elements = || std::iter::once(target).chain(intersection.iter_negative(db));
        // Match inferable variables and structural types in place when they can supply additional
        // evidence. A solver implication can use caller-fixed variables as opaque types in the
        // rewritten bound.
        if upper_elements().any(|ty| {
            any_over_type_expanding_aliases(db, env, ty, |nested| match nested {
                Type::TypeVar(variable) => {
                    !preserve_exclusions
                        || variable.domain(db) != TypeVarDomain::Type
                        || variable.is_inferable(db, self.inferable)
                }
                Type::ProtocolInstance(_) | Type::TypedDict(_) => true,
                _ => false,
            }) || ty.top_materialization(db, env) != ty.bottom_materialization(db, env)
        }) {
            return None;
        }

        let expanded = intersection.with_expanded_typevars_and_newtypes(db, env);
        // For a fixed U, compare what remains of its declared domain. Keeping a gradual
        // bound intact lets it materialize during assignability.
        if !collects {
            return Some(self.check_type_pair(db, expanded, target));
        }

        // The declared domain can establish the relation without constraining U.
        // Its top materialization covers every legal choice of U.
        let when_expanded = self.check_type_pair(db, expanded.top_materialization(db, env), target);
        Some(when_expanded.or(db, self.constraints, || {
            let upper = UnionType::from_elements(db, env, upper_elements());
            self.check_type_pair(db, positive, upper)
        }))
    }

    fn check_source_intersection(
        &self,
        db: &'db dyn Db,
        intersection: IntersectionType<'db>,
        target: Type<'db>,
    ) -> ConstraintSet<'db, 'c> {
        if matches!(target, Type::LiteralValue(_))
            && let Some(alternatives) = intersection.finite_alternative_union(db, self.env)
        {
            return self.check_type_pair(db, alternatives, target);
        }

        // An intersection type is a subtype of another type if at least one of its positive
        // elements is a subtype of that type. If there are no positive elements, we treat `object`
        // as the implicit positive element (e.g., `~str` is semantically `object & ~str`).
        let mut elements_context = vec![];
        let context_tree = self.context_tree.as_ref().filter(|tree| tree.is_enabled());

        let result = intersection
            .positive_elements_or_object(db)
            .when_any(db, self.constraints, |element| {
                let result = self.check_type_pair(db, element, target);
                if let Some(context_tree) = context_tree {
                    let context = context_tree.take();
                    if !context.is_empty() {
                        elements_context.push(context);
                    }
                }
                result
            })
            .or(db, self.constraints, || {
                if self.should_expand_intersection(db, intersection) {
                    self.check_type_pair(
                        db,
                        intersection.with_expanded_typevars_and_newtypes(db, self.env),
                        target,
                    )
                } else {
                    self.never()
                }
            });

        if context_tree.is_some()
            && !elements_context.is_empty()
            && result.is_never_satisfied(db, self.env, self.inferable)
        {
            self.set_context(
                ErrorContext::NoIntersectionElementAssignableToTarget {
                    intersection: Type::Intersection(intersection),
                    target,
                },
                elements_context,
            );
        }

        result
    }

    /// Return the collected error context, or an empty tree if collection was disabled.
    pub(super) fn into_error_context(self) -> ErrorContextTree<'db> {
        self.context_tree
            .unwrap_or_else(|| ErrorContextTree::new(self.relation))
    }

    pub(super) fn when(&self, condition: bool) -> ConstraintSet<'db, 'c> {
        ConstraintSet::from_bool(self.constraints.builder, condition)
    }

    pub(super) fn always(&self) -> ConstraintSet<'db, 'c> {
        ConstraintSet::always(self.constraints.builder)
    }

    pub(super) fn never(&self) -> ConstraintSet<'db, 'c> {
        ConstraintSet::never(self.constraints.builder)
    }

    /// Overwrite the error context tree with a new root context and child nodes.
    fn set_context(
        &self,
        root: ErrorContext<'db>,
        children: impl IntoIterator<Item = ErrorContextTree<'db>>,
    ) {
        if let Some(context_tree) = &self.context_tree {
            context_tree.set(root, children);
        }
    }

    /// Return true if error context collection is currently enabled.
    pub(super) fn is_context_collection_enabled(&self) -> bool {
        self.report_context().is_some()
    }

    /// If error context collection is enabled, returns the current error context tree. You will
    /// typically use [`push`][ErrorContextTree::push] to add additional information to the error
    /// context. Returns `None` if error context collection is disabled, allowing you to skip
    /// expensive checks.
    pub(super) fn report_context(&self) -> Option<&ErrorContextTree<'db>> {
        self.context_tree
            .as_ref()
            .filter(|context| context.is_enabled())
    }

    /// Temporarily suppress error context collection for the duration of `f`.
    ///
    /// Note: we may eventually not need this method once we properly retain error
    /// context everywhere.
    pub(super) fn without_context_collection<R>(&self, f: impl FnOnce() -> R) -> R {
        let Some(context_tree) = &self.context_tree else {
            return f();
        };
        let was_enabled = context_tree.is_enabled();
        context_tree.set_enabled(false);
        let result = f();
        context_tree.set_enabled(was_enabled);
        result
    }

    fn should_provide_callable_upcast_context(&self, source: Type<'db>) -> bool {
        if !self.is_context_collection_enabled() {
            return false;
        }

        // These displays already expose the signature being compared; wrapping them would
        // duplicate the lower-level callable mismatch context.
        !matches!(
            source,
            Type::Callable(_)
                | Type::FunctionLiteral(_)
                | Type::BoundMethod(_)
                | Type::KnownInstance(KnownInstanceType::FunctoolsPartial(_))
        )
    }

    fn with_recursion_guard(
        &self,
        db: &'db dyn Db,
        source: Type<'db>,
        target: Type<'db>,
        work: impl FnOnce() -> ConstraintSet<'db, 'c>,
    ) -> ConstraintSet<'db, 'c> {
        let collect_context = self.is_context_collection_enabled();
        self.relation_visitor
            .pairs
            .try_visit(
                db,
                (
                    source,
                    target,
                    self.relation,
                    self.typevar_evaluation,
                    // TODO: Track which variables' inferability affects this comparison so we
                    // can reuse the result across scopes that agree on those variables. For
                    // example, `Patch.summary` in pytest-autoprofile repeatedly compares the
                    // same protocols under different scopes from their generic overloads.
                    // Checking just the type arguments misses variables in inferred attributes.
                    self.inferable,
                ),
                // Cached constraints do not retain explanations. When collecting context,
                // recompute unsatisfiable comparisons while preserving the active recursion
                // guards. Satisfiable constraints remain reusable, including those that
                // constrain type variables.
                |result| {
                    !collect_context || !result.is_never_satisfied(db, self.env, self.inferable)
                },
                work,
            )
            .unwrap_or_else(|item| self.recursive_type_pair_fallback(db, item.0, item.1))
    }

    fn recursive_type_pair_fallback(
        &self,
        db: &'db dyn Db,
        source: Type<'db>,
        target: Type<'db>,
    ) -> ConstraintSet<'db, 'c> {
        if let Some(nominally_satisfied) = self.try_check_nominal_protocol_cycle(db, source, target)
        {
            return nominally_satisfied;
        }

        // TODO: Recursively-specialized structural types can encode context-free languages,
        // whose inclusion and equivalence are undecidable. No complete fallback exists, but
        // more decidable cases can be recognized here before conservatively rejecting the pair.
        //
        // Strictly speaking, it is incorrect to use either `never` or `always` as a conservative result.
        // The correct choice here is a logical value that is "neither true nor false", and expressing this requires the introduction of 3-valued logic.
        // Discussion: https://github.com/astral-sh/ty/issues/4050
        self.never()
    }

    /// Is `target` a metaclass instance (a nominal instance of a subclass of `builtins.type`)?
    ///
    /// This does not include all types that are subtypes of `builtins.type`! The semantic
    /// distinction that matters here is not whether `target` is a subtype of `type`, but whether
    /// it constrains the class or the metaclass of its inhabitants.
    ///
    /// The type `type[C]` and the type `ABCMeta` are both subtypes of `builtins.type`, but they
    /// constrain their inhabitants in different domains. `type[C]` constrains in the regular-class
    /// domain (it describes a regular class object and all its subclasses). A metaclass instance
    /// like `ABCMeta` constrains in the metaclass domain: its inhabitants can be class objects
    /// that are unrelated to each other in the regular-class domain (they do not inherit each
    /// other or any other common base), but they are all constrained to have a metaclass that
    /// inherits from `ABCMeta`.
    fn is_metaclass_instance(&self, db: &'db dyn Db, target: Type<'db>) -> bool {
        target.as_nominal_instance().is_some_and(|instance| {
            let env = self.env;
            KnownClass::Type
                .try_to_class_literal(db, env)
                .is_some_and(|type_class| {
                    instance.class(db, env).is_subclass_of(
                        db,
                        env,
                        ClassType::NonGeneric(ClassLiteral::Static(type_class)),
                    )
                })
        })
    }

    /// Check the relation between a `type[T]` and a target type `A` when `A` can either be
    /// projected into the ordinary instance/object domain via `.to_instance()`, or is a plain
    /// metaclass object type.
    ///
    /// In the former case, we unwrap the source from `type[T]` to `T`, push the target down
    /// through `A.to_instance()`, and compare those types. This is the right interpretation for
    /// targets like `type[S]`: they constrain class objects via the instances they create, not via
    /// their metaclasses.
    ///
    /// For a metaclass instance type (see `is_metaclass_instance` for definition),
    /// `A.to_instance()` is too lossy: it collapses to `object`, because we have no precise
    /// instance-space representation for "all class objects whose metaclass inhabits `A`". For
    /// these types which constrain in the metaclass space, we instead need to resolve `type[T]` to
    /// the metaclass of the upper bound of `T`, and compare in the metaclass-instance domain
    /// directly.
    ///
    /// When `.to_instance()` is an over-approximation, compare the original target in the
    /// class-object domain instead. This preserves constraints that the projection discards, as
    /// well as source constraints so that `T: (Y, Z)` can still be related to
    /// `type[Y] | type[Z]`.
    ///
    /// Class literals have an over-approximated instance projection unless the class is final,
    /// nominal, and non-generic. For `T: (Y, Z)` where `Z` extends `Y`, instance subtyping would
    /// incorrectly simplify `type[T] & <class 'Y'>` to `type[T]`: both `Y` and `Z` instances are
    /// subtypes of `Y`, but only the class object `Y` satisfies `klass is Y`.
    ///
    /// Return `None` for targets without a `.to_instance()` projection, allowing other type-pair
    /// branches to decide their relation.
    fn check_typevar_subclass_relation_to_target(
        &self,
        db: &'db dyn Db,
        source_subclass: SubclassOfType<'db>,
        target: Type<'db>,
    ) -> Option<ConstraintSet<'db, 'c>> {
        let source_i = source_subclass.into_type_var()?;
        let env = self.env;
        if self.is_metaclass_instance(db, target) {
            return Some(self.check_type_pair(
                db,
                source_subclass.to_metaclass_instance(db, env),
                target,
            ));
        }

        let projection = target.to_instance(db, env)?;
        if projection.is_exact() {
            return Some(self.check_type_pair(
                db,
                Type::TypeVar(source_i),
                projection.into_inner(),
            ));
        }

        let source = source_subclass
            .subclass_of()
            .with_transposed_type_var(db, env)
            .into_type_var()?;
        Some(self.check_type_pair(db, Type::TypeVar(source), target))
    }

    /// Try the domain-specific relations that can hold for every specialization of a fixed
    /// variable before falling back to the ordinary union and intersection rules.
    ///
    /// Keeping these checks separate reduces the stack needed by each recursive
    /// `check_type_pair` call when comparing recursive aliases in unoptimized builds.
    fn check_fixed_typevar_pair(
        &self,
        db: &'db dyn Db,
        source: Type<'db>,
        target: Type<'db>,
    ) -> Option<ConstraintSet<'db, 'c>> {
        let env = self.env;
        let fixed = |ty: Type<'db>| {
            ty.as_typevar()
                .filter(|var| !var.is_inferable(db, self.inferable.explicit_typevars()))
        };
        let unpack = |var| Type::tuple(TupleType::unpacked_typevartuple(db, env, var));
        // In a specialized generic alias, a gradual ParamSpec value (`...`) is assignable
        // to and from any fixed ParamSpec. Its bottom materialization is below every
        // ParamSpec, and its top is above every ParamSpec.
        let gradual = |callable| {
            self.relation.is_assignability() && Self::is_gradual_paramspec_value(db, callable)
        };
        if let Some(var) = fixed(source) {
            // A TypeVarTuple specialization is represented by one tuple value. Keep inferable
            // TypeVarTuples bare for constraint solving, but compare fixed symbolic values using
            // the same tuple relation as concrete specializations.
            if var.is_typevartuple(db) && target.exact_tuple_instance_spec(db).is_some() {
                return Some(self.check_type_pair(db, unpack(var), target));
            }
            if var.domain(db) == TypeVarDomain::ParameterSignature
                && let Type::Callable(other) = target
                && (gradual(other) || other.is_top_paramspec_value(db))
            {
                return Some(self.always());
            }
        }

        let var = fixed(target)?;
        // A fixed tuple cannot satisfy every specialization of a fixed TypeVarTuple.
        // Expanding the target would repeat the tuple comparison and cause the recursion
        // guard to accept it. Only expand for a variadic source.
        if var.is_typevartuple(db)
            && source
                .exact_tuple_instance_spec(db)
                .is_some_and(|spec| spec.is_variadic())
        {
            return Some(self.check_type_pair(db, source, unpack(var)));
        }
        if var.domain(db) == TypeVarDomain::ParameterSignature
            && let Type::Callable(other) = source
            && other.kind(db) == CallableTypeKind::ParamSpecValue
        {
            if gradual(other) || other.is_bottom_paramspec_value(db) {
                return Some(self.always());
            }
            if self.relation.is_assignability() {
                // The caller could specialize a fixed ParamSpec to the bottom signature,
                // `(*args: object, **kwargs: object)`, which accepts every call. Even with
                // gradual variadics, a required or narrowly typed keyword can rule out calls.
                return Some(self.check_type_pair(
                    db,
                    source,
                    TypeVarDomain::ParameterSignature.bottom(db),
                ));
            }
        }

        // Declared constraints can overlap. A source type might satisfy all of them.
        let choices = var.typevar(db).constraints(db, env)?;
        let when = choices.iter().when_all(db, self.constraints, |&choice| {
            self.check_type_pair(db, source, choice)
        });
        (!try_constraint!(self.try_is_never_satisfied(db, when))).then_some(when)
    }

    /// Return a constraint set indicating the conditions under which `self.relation` holds between `source` and `target`.
    pub(super) fn check_type_pair(
        &self,
        db: &'db dyn Db,
        source: Type<'db>,
        target: Type<'db>,
    ) -> ConstraintSet<'db, 'c> {
        // Reflexivity and lazy constraints can bypass the RecursiveVar match arm below.
        source.assert_not_recursive_var();
        target.assert_not_recursive_var();
        if let Some(source) = source.materialized_divergent_fallback() {
            return self.check_type_pair(db, source, target);
        }

        if let Some(target) = target.materialized_divergent_fallback() {
            return self.check_type_pair(db, source, target);
        }

        // Subtyping implies assignability, so if subtyping is reflexive and the two types are
        // equal, it is both a subtype and assignable. Assignability is always reflexive.
        //
        // Note that we could do a full equivalence check here, but that would be both expensive
        // and unnecessary. This early return is only an optimisation.
        if source == target && self.relation.can_safely_assume_reflexivity(source) {
            return self.always();
        }

        let env = self.env;

        // With lazy evaluation, collect a bound on an inferable variable. A caller-fixed
        // variable on the other side becomes part of that bound.
        if self.typevar_evaluation.is_lazy() {
            // A typevar satisfies a relation when...it satisfies the relation. Yes that's a
            // tautology! We're moving the caller's subtyping/assignability requirement into a
            // constraint set. If the typevar has an upper bound or constraints, then the relation
            // only has to hold when the typevar has a valid specialization (i.e., one that
            // satisfies the upper bound/constraints).
            if let Type::TypeVar(bound_typevar) = source
                && bound_typevar.is_inferable(db, self.inferable)
            {
                let upper = if self.relation.is_subtyping() {
                    target.bottom_materialization(db, env)
                } else {
                    target
                };
                return ConstraintSet::constrain_typevar_upper_bound(
                    db,
                    env,
                    self.constraints,
                    self.provenance,
                    self.inferable,
                    bound_typevar,
                    upper,
                );
            }
            if let Type::TypeVar(bound_typevar) = target
                && bound_typevar.is_inferable(db, self.inferable)
            {
                return self.collect_typevar_lower_bound(db, source, bound_typevar);
            }
        }

        match (source, target) {
            (Type::RecursiveVar(_), _) | (_, Type::RecursiveVar(_)) => {
                unreachable!("semantic operation on an unbound recursive variable")
            }
            // Everything is a subtype of `object`.
            (_, Type::NominalInstance(target)) if target.is_object() => self.always(),
            (_, Type::ProtocolInstance(target)) if target.is_equivalent_to_object(db) => {
                self.always()
            }

            // `Never` is the bottom type, the empty set.
            // It is a subtype of all other types.
            (Type::Never, _) => self.always(),

            (Type::TypeVar(source_typevar), Type::TypeVar(target_typevar))
                if source_typevar.is_same_typevar_as(db, target_typevar) =>
            {
                self.always()
            }

            // In some specific situations, `Any`/`Unknown`/`@Todo` can be simplified out of unions and intersections,
            // but this is not true for divergent types (and moving this case any lower down appears to cause
            // "too many cycle iterations" panics).
            (Type::Divergent(_), _) | (_, Type::Divergent(_)) => {
                self.when(self.relation.is_assignability())
            }

            (Type::Recursive(source_recursive), _) => {
                // Both comparing arguments and unfolding can revisit this pair.
                self.with_recursion_guard(db, source, target, || {
                    let by_arguments = if let Type::Recursive(target_recursive) = target {
                        self.when_recursive_types_relate_by_arguments(
                            db,
                            source_recursive,
                            target_recursive,
                        )
                    } else {
                        self.never()
                    };
                    by_arguments.or(db, self.constraints, || {
                        source_recursive
                            .unfold(db, self.env)
                            .map(|source_unfolded| {
                                self.check_type_pair(db, source_unfolded, target)
                            })
                            .unwrap_or(self.when(self.relation.is_assignability()))
                    })
                })
            }

            (_, Type::Recursive(target_recursive)) => {
                self.with_recursion_guard(db, source, target, || {
                    target_recursive
                        .unfold(db, self.env)
                        .map(|target_unfolded| self.check_type_pair(db, source, target_unfolded))
                        .unwrap_or(self.when(self.relation.is_assignability()))
                })
            }

            (source, _) if self.is_assignable_via_any_base(source) => self.always(),

            (Type::TypeAlias(source_alias), _) => {
                self.with_recursion_guard(db, source, target, || {
                    self.check_type_pair(db, source_alias.value_type(db), target)
                })
            }

            (_, Type::TypeAlias(target_alias)) => {
                self.with_recursion_guard(db, source, target, || {
                    self.check_type_pair(db, source, target_alias.value_type(db))
                })
            }

            // Mapped negations retain alias references to avoid repeatedly unfolding recursive
            // types. Expand direct aliases for comparison so `~A` and `~list[Any]` compare
            // identically when `type A = list[Any]`.
            (Type::Intersection(intersection), _) if intersection.has_aliases(db) => self
                .with_recursion_guard(db, source, target, || {
                    self.check_type_pair(db, intersection.expand_aliases(db, env), target)
                }),

            (_, Type::Intersection(intersection)) if intersection.has_aliases(db) => self
                .with_recursion_guard(db, source, target, || {
                    self.check_type_pair(db, source, intersection.expand_aliases(db, env))
                }),

            // A cached union already passed the alias check below, which scans every arm.
            (Type::TypedDict(source), Type::Union(union))
                if !self.is_context_collection_enabled()
                    && let Some(&(previous, inferable, result)) = self
                        .relation_visitor
                        .typed_dict_unions
                        .borrow()
                        .get(&(source, self.relation, self.typevar_evaluation))
                    && previous == union
                    && inferable == self.inferable =>
            {
                result
            }

            // Annotation unions retain type aliases so recursive aliases can be represented.
            // Normalize direct alias elements together before checking the union so reductions
            // that depend on multiple elements, such as all members of an enum, are visible.
            (_, Type::Union(union)) if union.has_aliases(db) => {
                self.with_recursion_guard(db, source, target, || {
                    self.check_type_pair(db, source, union.expand_aliases(db, env))
                })
            }

            _ => self.check_normalized_type_pair(db, source, target),
        }
    }

    // Keep the large dispatch below off the stack while unfolding recursive aliases.
    fn check_normalized_type_pair(
        &self,
        db: &'db dyn Db,
        source: Type<'db>,
        target: Type<'db>,
    ) -> ConstraintSet<'db, 'c> {
        let env = self.env;
        let inferable = self.inferable.explicit_typevars();
        match (source, target) {
            (
                Type::Never
                | Type::RecursiveVar(_)
                | Type::Divergent(_)
                | Type::Recursive(_)
                | Type::TypeAlias(_),
                _,
            )
            | (
                _,
                Type::RecursiveVar(_)
                | Type::Divergent(_)
                | Type::Recursive(_)
                | Type::TypeAlias(_),
            ) => {
                unreachable!("handled before checking normalized types")
            }
            (Type::TypeForm(source_typeform), Type::TypeForm(target_typeform)) => self
                .with_recursion_guard(db, source, target, || {
                    self.check_type_pair(
                        db,
                        source_typeform.type_argument(db),
                        target_typeform.type_argument(db),
                    )
                }),

            (Type::SubclassOf(source_subclass), Type::TypeForm(target_typeform)) => self
                .check_type_pair(
                    db,
                    source_subclass.to_instance(db, env),
                    target_typeform.type_argument(db),
                ),

            (Type::NominalInstance(source_instance), Type::TypeForm(target_typeform))
                if source_instance.has_known_class(db, KnownClass::Type) =>
            {
                self.check_type_pair(db, Type::object(), target_typeform.type_argument(db))
            }

            (Type::ClassLiteral(source_class), Type::TypeForm(target_typeform)) => self
                .check_type_pair(
                    db,
                    Type::instance(db, env, source_class.default_specialization(db)),
                    target_typeform.type_argument(db),
                ),

            (Type::GenericAlias(source_alias), Type::TypeForm(target_typeform)) => self
                .check_type_pair(
                    db,
                    Type::instance(db, env, ClassType::Generic(source_alias)),
                    target_typeform.type_argument(db),
                ),

            (
                Type::KnownInstance(KnownInstanceType::UnionType(source)),
                Type::KnownInstance(KnownInstanceType::UnionType(target)),
            ) => self.when(source.same_value(db, env, target)),

            (Type::KnownInstance(source_instance), Type::TypeForm(target_typeform))
                if let Some(source_argument) = source_instance.type_form_argument(db, env) =>
            {
                self.check_type_pair(db, source_argument, target_typeform.type_argument(db))
            }

            (Type::SpecialForm(source_form), Type::TypeForm(target_typeform)) => source_form
                .type_form_argument(db, env)
                .when_some_and(db, self.constraints, |source_argument| {
                    self.check_type_pair(db, source_argument, target_typeform.type_argument(db))
                }),

            (Type::GenericAlias(_), Type::NominalInstance(target_instance))
                if target_instance.has_known_class(db, KnownClass::GenericAlias) =>
            {
                self.always()
            }

            (Type::EnumComplement(complement), Type::LiteralValue(_) | Type::Union(_)) => {
                self.check_type_pair(db, complement.remaining_literal_union(db, env), target)
            }

            (Type::EnumComplement(complement), _) => {
                self.check_type_pair(db, complement.to_intersection(db, env), target)
            }

            (_, Type::EnumComplement(complement)) => {
                self.check_type_pair(db, source, complement.to_intersection(db, env))
            }

            // Field definitions in dataclasses and dataclass-transformers can involve calls to
            // `dataclasses.field` or custom field-specifier functions. The annotated return type
            // of these functions is often explicitly wrong to "help" type checkers. We therefore
            // overwrite their return type unconditionally and pretend that all field-specifier
            // calls return a `KnownInstanceType::Field`.
            //
            // Here, we model assignability of this special type to the declared field type. In
            // order to catch mistakes in the field definition, we only consider this known instance
            // type to be assignable if the default value and converter output type is compatible
            // with the declared field type.
            //
            // We consider three cases:
            //     1. If a converter is provided, we validate the output/return type of the converter
            //        function against the declared field type. The presence of a default value is
            //        irrelevant in this case, as the converter is expected to handle conversion from
            //        the default value's type to the declared field type. Incompatibilities between
            //        the two must be caught by the field-specifier function's signature.
            //     2. If no converter is provided, we validate the default value's type against the
            //        declared field type.
            //     3. If neither a converter nor a default value is provided, we allow the field to be
            //        considered assignable to any type.
            (Type::KnownInstance(KnownInstanceType::Field(field)), _)
                if self.relation.is_assignability() =>
            {
                field
                    .default_type(db)
                    .when_none_or(db, self.constraints, |default_type| {
                        self.check_type_pair(db, default_type, target)
                    })
                    .and(db, self.constraints, || {
                        field
                            .converter(db)
                            .map(|(_, output_ty)| output_ty)
                            .when_none_or(db, self.constraints, |converter_output_type| {
                                self.check_type_pair(db, converter_output_type, target)
                            })
                    })
            }

            (
                Type::KnownInstance(KnownInstanceType::Annotated(source)),
                Type::KnownInstance(KnownInstanceType::Annotated(target)),
            ) if source.inner(db).is_recursive_divergent()
                || target.inner(db).is_recursive_divergent() =>
            {
                // Recursive inference preserves an Annotated object while replacing its wrapped
                // type with Divergent. That approximation must accept another unfolding of the
                // object, without making distinct concrete Annotated values interchangeable.
                self.check_relation_in_invariant_position(
                    db,
                    source.inner(db),
                    None,
                    target.inner(db),
                    None,
                )
            }

            // The read-only `__func__` and `__wrapped__` attributes expose the complete wrapped
            // object, so its attributes matter here as well as its call signature.
            (
                Type::KnownInstance(KnownInstanceType::MethodWrapper(source_wrapper)),
                Type::KnownInstance(KnownInstanceType::MethodWrapper(target_wrapper)),
            ) if source_wrapper.kind(db) == target_wrapper.kind(db) => {
                self.with_recursion_guard(db, source, target, || {
                    self.check_type_pair(db, source_wrapper.wrapped(db), target_wrapper.wrapped(db))
                })
            }

            (
                Type::KnownInstance(KnownInstanceType::FunctoolsPartial(source_partial)),
                Type::KnownInstance(KnownInstanceType::FunctoolsPartial(target_partial)),
            )
            | (
                Type::KnownInstance(KnownInstanceType::FunctoolsPartialCall(source_partial)),
                Type::KnownInstance(KnownInstanceType::FunctoolsPartialCall(target_partial)),
            ) => self.with_recursion_guard(db, source, target, || {
                // The reduced signature of `partial(boolean)` is `() -> bool`, which is a
                // subtype of the `() -> int` signature of `partial(integer)`. The wrapped
                // functions still differ, and `.func` exposes which one was chosen:
                //
                // ```py
                // from functools import partial
                //
                // def integer() -> int:
                //     return 1
                //
                // def boolean() -> bool:
                //     return True
                //
                // int_partial = partial(integer)
                // bool_partial = partial(boolean)
                //
                // def choose(flag: bool) -> bool:
                //     selected = bool_partial if flag else int_partial
                //     return reveal_type(selected.func is boolean)  # revealed: bool
                // ```
                //
                // The comparison is true when `flag` is true. Dropping `bool_partial` from the
                // union based only on its reduced signature would make ty reveal `Literal[False]`
                // instead of `bool`. Check the wrapped callable as well as the reduced signature.
                self.check_type_pair(
                    db,
                    source_partial.wrapped(db).inner(db),
                    target_partial.wrapped(db).inner(db),
                )
                .and(db, self.constraints, || {
                    self.check_callable_pair(
                        db,
                        source_partial.partial(db),
                        target_partial.partial(db),
                    )
                })
            }),

            (
                Type::KnownInstance(KnownInstanceType::Sentinel(source_sentinel)),
                Type::KnownInstance(KnownInstanceType::Sentinel(target_sentinel)),
            ) => self.when(source_sentinel.is_same_sentinel(db, target_sentinel)),

            // A nominal descriptor annotation specifies the wrapped callable through `__func__`.
            // Comparing that contract directly preserves overloads and avoids replacing the
            // wrapped callable's parameter and return types with the default specialization.
            (
                Type::KnownInstance(KnownInstanceType::MethodWrapper(wrapper)),
                Type::NominalInstance(target_instance),
            ) if target_instance
                .class(db, env)
                .is_known(db, wrapper.class(db)) =>
            {
                self.with_recursion_guard(db, source, target, || {
                    let Some(target_function) = target
                        .member_lookup_with_policy(
                            db,
                            env,
                            "__func__",
                            MemberLookupPolicy::NO_INSTANCE_FALLBACK,
                        )
                        .place
                        .ignore_possibly_undefined()
                    else {
                        return self.never();
                    };
                    self.check_type_pair(db, wrapper.wrapped(db), target_function)
                })
            }

            // When checking `FunctoolsPartial <: functools.partial[T]`, we need to specialize
            // the nominal instance with the partial's return type so the check is precise.
            (
                Type::KnownInstance(KnownInstanceType::FunctoolsPartial(partial)),
                Type::NominalInstance(target_instance),
            ) if target_instance
                .class(db, env)
                .is_known(db, KnownClass::FunctoolsPartial) =>
            {
                let specialized = partial.partial(db).into_functools_partial_instance(db, env);
                self.check_type_pair(db, specialized, target)
            }

            // Dynamic is only a subtype of `object` and only a supertype of `Never`; both were
            // handled above. It's always assignable, though.
            //
            // Redundancy sits in between subtyping and assignability. `Any <: T` only holds true
            // if `T` is also a dynamic type or a union that contains a dynamic type. Similarly,
            // `T <: Any` only holds true if `T` is a dynamic type or an intersection that
            // contains a dynamic type.
            (Type::Dynamic(_dynamic), _) => self.when(match self.relation {
                TypeRelation::Subtyping => false,
                TypeRelation::Assignability => true,
                TypeRelation::Redundancy { .. } => match target {
                    Type::Dynamic(_) => true,
                    Type::Union(union) => union.elements(db).iter().any(Type::is_dynamic),
                    _ => false,
                },
            }),
            (_, Type::Dynamic(_)) => self.when(match self.relation {
                TypeRelation::Subtyping => false,
                TypeRelation::Assignability => true,
                TypeRelation::Redundancy { .. } => match source {
                    Type::Dynamic(_) => true,
                    Type::Intersection(intersection) => {
                        // If a `Divergent` type is involved, it must not be eliminated.
                        intersection
                            .positive(db)
                            .iter()
                            .any(Type::is_non_divergent_dynamic)
                    }
                    _ => false,
                },
            }),

            // In general, a TypeVar `T` is not redundant with a type `S` unless one of the two conditions is satisfied:
            // 1. `T` is a bound TypeVar and `T`'s upper bound is a subtype of `S`.
            //    TypeVars without an explicit upper bound are treated as having an implicit upper bound of `object`.
            // 2. `T` is a constrained TypeVar and all of `T`'s constraints are subtypes of `S`.
            //
            // However, there is one exception to this general rule: for any given typevar `T`,
            // `T` will always be a subtype of any union containing `T`.
            (_, Type::Union(union))
                if self.relation.can_safely_assume_reflexivity(source)
                    && union.contains_member(db, source) =>
            {
                self.always()
            }

            // A similar rule applies in reverse to intersection types.
            (Type::Intersection(intersection), _)
                if self.relation.can_safely_assume_reflexivity(target)
                    && intersection.positive(db).contains(&target) =>
            {
                self.always()
            }
            (Type::Intersection(intersection), _)
                if self.relation.is_assignability()
                    && intersection.positive(db).iter().any(Type::is_dynamic) =>
            {
                // If the intersection contains `Any`/`Unknown`/`@Todo`, it is assignable to any type.
                // `Any` could materialize to `Never`, `Never & T & ~S` simplifies to `Never` for any
                // `T` and any `S`, and `Never` is a subtype of all types.
                self.always()
            }
            // A specialization can span several union arms, so check its upper bound
            // before splitting a union target.
            (Type::Intersection(intersection), _)
                if let Some(constraints) =
                    self.check_typevar_with_exclusions(db, intersection, target) =>
            {
                constraints
            }
            (Type::Intersection(intersection), _)
                if self.relation.can_safely_assume_reflexivity(target)
                    && intersection.negative(db).contains(&target) =>
            {
                self.never()
            }

            // When `A` has an exact instance projection, `type[T]` is a subtype of `A` if `T`
            // is a subtype of that projection. If `A` is a metaclass instance (instance of a specific
            // subclass of `type`), we instead compare in the metaclass-instance domain, since
            // collapsing `A` through `to_instance()` would erase it to `object` (we have no
            // precise representation for "all instances of any classes with a given metaclass").
            (Type::SubclassOf(subclass_of), _)
                if let Some(constraint_set) =
                    self.check_typevar_subclass_relation_to_target(db, subclass_of, target) =>
            {
                constraint_set
            }

            // And vice versa. (No special metaclass handling is needed in this direction, since
            // "collapse to 'object'" in this case is a sound over-approximation.)
            (_, Type::SubclassOf(subclass_of))
                if let Some(type_var) = subclass_of.into_type_var()
                    && let Some(instance) = source.to_instance_approximation(db, env) =>
            {
                self.check_type_pair(db, instance, Type::TypeVar(type_var))
            }

            (Type::TypeVar(_), _) | (_, Type::TypeVar(_))
                if let Some(when) = self.check_fixed_typevar_pair(db, source, target) =>
            {
                when
            }

            (Type::TypeVar(bound_typevar), _) if bound_typevar.is_inferable(db, inferable) => {
                // The implicit lower bound of a typevar is `Never`, which means
                // that it is always assignable to any other type.

                // TODO: record the unification constraints

                self.always()
            }

            // Fast path for various types that we know `object` is never a subtype of.
            (
                Type::NominalInstance(source),
                Type::NominalInstance(_) | Type::SubclassOf(_) | Type::Callable(_),
            ) if source.is_object() => self.never(),

            // `object` and `NewType`s based on it can hold instances of any class, so they
            // aren't subtypes of non-universal protocols. For assignability, still inspect
            // the actual members because `object()` is commonly used as a `Hashable` sentinel.
            (Type::NominalInstance(source), Type::ProtocolInstance(_))
                if source.is_object() && !self.relation.is_assignability() =>
            {
                self.never()
            }
            (Type::NewTypeInstance(newtype), Type::ProtocolInstance(_))
                if !self.relation.is_assignability()
                    && newtype.concrete_base_type(db).is_object() =>
            {
                self.never()
            }

            // Fast path: `object` is not a subtype of any non-inferable type variable, since the
            // type variable could be specialized to a type smaller than `object`.
            (Type::NominalInstance(source), Type::TypeVar(typevar))
                if source.is_object() && !typevar.is_inferable(db, inferable) =>
            {
                self.never()
            }

            (Type::NewTypeInstance(source_newtype), Type::NewTypeInstance(target_newtype)) => {
                self.check_newtype_pair(db, source_newtype, target_newtype)
            }

            (Type::Union(union), _) => self.check_source_union(db, union, target),
            (_, Type::Union(union)) => self.check_target_union(db, source, union),

            // If both sides are intersections we need to handle the right side first
            // (A & B & C) is a subtype of (A & B) because the left is a subtype of both A and B,
            // but none of A, B, or C is a subtype of (A & B).
            (_, Type::Intersection(intersection)) => {
                self.check_target_intersection(db, source, intersection)
            }

            // Check an inferable target's bound before splitting a source intersection.
            // For `T: A & B`, neither `A` nor `B` alone need satisfy the bound, but `A & B` does.
            (_, Type::TypeVar(typevar))
                if self.is_eager_assignability() && typevar.is_inferable(db, inferable) =>
            {
                // TODO: record the unification constraints
                typevar.typevar(db).upper_bound(db, env).when_none_or(
                    db,
                    self.constraints,
                    |bound| self.check_type_pair(db, source, bound),
                )
            }

            (Type::Intersection(intersection), _) => {
                self.check_source_intersection(db, intersection, target)
            }

            // A fully static typevar is a subtype of its upper bound, and to something similar to
            // the union of its constraints. An unbound, unconstrained, fully static typevar has an
            // implicit upper bound of `object` (which is handled above).
            (Type::TypeVar(bound_typevar), _)
                if !bound_typevar.is_inferable(db, inferable)
                    && let Some(bound_or_constraints) =
                        bound_typevar.typevar(db).bound_or_constraints(db, env) =>
            {
                // Upcast the type variable directly rather than promoting it to its upper bound,
                // such that `Self` in the callable signature refers back to the original type variable.
                if let Type::Callable(target_callable) = target
                    && let Some(callables) = source.try_upcast_to_callable_with_policy(
                        db,
                        env,
                        UpcastPolicy::from(self.relation),
                    )
                {
                    self.with_recursion_guard(db, source, target, || {
                        self.check_callables_vs_callable(db, &callables, target_callable)
                    })
                } else {
                    self.check_source_typevar_bounds(db, source, bound_or_constraints, target)
                }
            }

            // `Never` is the bottom type, the empty set.
            (_, Type::Never) => self.never(),

            // Other than the special cases checked above, no other types are a subtype of a
            // typevar, since there's no guarantee what type the typevar will be specialized to.
            // (If the typevar is bounded, it might be specialized to a smaller type than the
            // bound. This is true even if the bound is a final class, since the typevar can still
            // be specialized to `Never`.)
            (_, Type::TypeVar(bound_typevar)) if !bound_typevar.is_inferable(db, inferable) => {
                self.never()
            }

            // TODO: Infer specializations here
            (_, Type::TypeVar(typevar)) if typevar.is_inferable(db, inferable) => self.never(),
            (Type::TypeVar(bound_typevar), _) => {
                // All inferable cases should have been handled above
                assert!(!bound_typevar.is_inferable(db, inferable));
                self.never()
            }

            // Check a `NewType` against a protocol using the `NewType` itself as the receiver of its
            // members, so that a base-type method returning `Self` returns the `NewType` rather
            // than the concrete base type.
            (Type::NewTypeInstance(_), Type::ProtocolInstance(target_proto)) => self
                .with_recursion_guard(db, source, target, || {
                    self.check_type_satisfies_protocol(db, source, source, target_proto)
                }),

            // Likewise, upcast the `NewType` itself to bind `Self` in `__call__`, unless its
            // base already permits assignment regardless of the signature.
            (Type::NewTypeInstance(newtype), Type::Callable(target_callable))
                if !self.is_assignable_via_any_base(newtype.concrete_base_type(db)) =>
            {
                self.check_target_callable(db, source, target_callable)
            }

            // All other `NewType` assignments fall back to the concrete base type.
            // This case must come after the TypeVar cases above, so that when checking
            // `NewType <: TypeVar`, we use the TypeVar handling rather than falling back
            // to the NewType's concrete base type.
            (Type::NewTypeInstance(source_newtype), _) => {
                self.check_type_pair(db, source_newtype.concrete_base_type(db), target)
            }

            // Note that the definition of `Type::AlwaysFalsy` depends on the return value of `__bool__`.
            // If `__bool__` always returns True or False, it can be treated as a subtype of `AlwaysTruthy` or `AlwaysFalsy`, respectively.
            (_, Type::AlwaysFalsy) => self.when(!source.bool(db, env).may_be_true()),
            (_, Type::AlwaysTruthy) => self.when(!source.bool(db, env).may_be_false()),
            // Currently, the only supertype of `AlwaysFalsy` and `AlwaysTruthy` is the universal set (object instance).
            (Type::AlwaysFalsy | Type::AlwaysTruthy, _) => {
                self.with_recursion_guard(db, source, target, || {
                    self.check_type_pair(db, Type::object(), target)
                })
            }

            // These clauses handle type variants that include function literals. A function
            // literal is the subtype of itself, and not of any other function literal. However,
            // our representation of a function literal includes any specialization that should be
            // applied to the signature. Different specializations of the same function literal are
            // only subtypes of each other if they result in the same signature.
            (Type::FunctionLiteral(source_function), Type::FunctionLiteral(target_function)) => {
                self.check_function_pair(db, source_function, target_function)
            }
            (
                Type::KnownInstance(
                    KnownInstanceType::FunctoolsPartial(source_partial)
                    | KnownInstanceType::FunctoolsPartialCall(source_partial),
                ),
                Type::FunctionLiteral(target_function),
            ) if matches!(self.relation, TypeRelation::Assignability) => {
                self.with_recursion_guard(db, source, target, || {
                    self.check_callable_signature_pair(
                        db,
                        source_partial.partial(db).signatures(db),
                        target_function.into_callable_type(db).signatures(db),
                    )
                })
            }
            (Type::BoundMethod(source_method), Type::BoundMethod(target_method)) => {
                self.check_bound_method_pair(db, source_method, target_method)
            }
            (Type::KnownBoundMethod(source_method), Type::KnownBoundMethod(target_method)) => {
                self.check_known_bound_method_pair(db, source_method, target_method)
            }

            // All `StringLiteral` types are a subtype of `LiteralString`.
            (Type::LiteralValue(source), Type::LiteralValue(target))
                if source.is_string() && target.is_literal_string() =>
            {
                self.always()
            }

            // For union simplification, we want to preserve the unpromotable form of a literal value,
            // and so redundancy is not symmetric.
            (Type::LiteralValue(source), Type::LiteralValue(target))
                if matches!(self.relation, TypeRelation::Redundancy { pure: false }) =>
            {
                self.when(source.kind() == target.kind() && source.is_promotable())
            }

            (Type::LiteralValue(source), Type::LiteralValue(target)) => {
                self.when(source.kind() == target.kind())
            }

            // No literal type is a subtype of any other literal type, unless they are the same
            // type (which is handled above). This case is not necessary from a correctness
            // perspective (the fallback cases below will handle it correctly), but it is important
            // for performance of simplifying large unions of literal types.
            (
                Type::LiteralValue(_)
                | Type::ClassLiteral(_)
                | Type::FunctionLiteral(_)
                | Type::ModuleLiteral(_),
                Type::LiteralValue(_)
                | Type::ClassLiteral(_)
                | Type::FunctionLiteral(_)
                | Type::ModuleLiteral(_),
            ) => self.never(),

            // A function literal already has the signatures that its callable upcast interns.
            (Type::FunctionLiteral(function), Type::Callable(target_callable)) => self
                .with_recursion_guard(db, source, target, || {
                    if let Some(class) = target_callable.runtime_class(db)
                        && class != function.runtime_class(db)
                    {
                        return self.never();
                    }
                    self.check_callable_signature_pair(
                        db,
                        function.signature(db),
                        target_callable.signatures(db),
                    )
                }),

            (Type::Callable(source_callable), Type::Callable(target_callable)) => self
                .with_recursion_guard(db, source, target, || {
                    self.check_callable_pair(db, source_callable, target_callable)
                }),

            (
                Type::Callable(source_callable),
                Type::KnownInstance(KnownInstanceType::FunctoolsPartialCall(target_partial)),
            ) if self.relation.is_assignability() => {
                self.with_recursion_guard(db, source, target, || {
                    self.check_callable_pair(db, source_callable, target_partial.partial(db))
                })
            }

            (_, Type::Callable(target_callable)) => {
                self.check_target_callable(db, source, target_callable)
            }

            // `type[Any]` is assignable to arbitrary protocols as it has arbitrary attributes
            // (this is handled by a lower-down branch), but it is only a subtype of a given
            // protocol if `type` is a subtype of that protocol. Similarly, `type[T]` will
            // always be assignable to any protocol if `type[<upper bound of T>]` is assignable
            // to that protocol (handled lower down), but it is only a subtype of that protocol
            // if `type` is a subtype of that protocol.
            (Type::SubclassOf(source_subclass_ty), Type::ProtocolInstance(_))
                if (source_subclass_ty.is_dynamic() || source_subclass_ty.is_type_var())
                    && !self.relation.is_assignability() =>
            {
                self.check_type_pair(db, KnownClass::Type.to_instance(db, env), target)
            }

            (_, Type::ProtocolInstance(target_proto)) => {
                self.with_recursion_guard(db, source, target, || {
                    self.check_type_satisfies_protocol(db, source, source, target_proto)
                })
            }

            // A protocol instance can never be a subtype of a nominal type, with the *sole* exception of `object`.
            (Type::ProtocolInstance(_), _) => self.never(),

            (Type::TypedDict(source_td), Type::TypedDict(target_td)) => {
                self.with_recursion_guard(db, source, target, || {
                    self.check_typeddict_pair(db, source_td, target_td)
                })
            }

            (Type::TypedDict(typed_dict), _) => {
                self.with_recursion_guard(db, source, target, || {
                    let dict_value_type =
                        try_constraint!(typed_dict.dict_value_type_if(db, |field_ty, extra_ty| {
                            let result = if self.relation.is_assignability() {
                                // Mutual assignability lets gradual field types satisfy the mutable
                                // dict contract. Check the schema without inferring type variables or
                                // contributing error context, but keep the active recursion guards.
                                let checker = Self {
                                    inferable: TypeVarSet::None,
                                    typevar_evaluation: TypeVarEvaluation::Eager,
                                    context_tree: None,
                                    ..self.clone()
                                };
                                checker.check_type_pair(db, field_ty, extra_ty).and(
                                    db,
                                    self.constraints,
                                    || checker.check_type_pair(db, extra_ty, field_ty),
                                )
                            } else {
                                self.as_equivalence_checker()
                                    .check_type_pair(db, field_ty, extra_ty)
                            };
                            result.try_is_always_satisfied(
                                db,
                                env,
                                TypeVarSet::None,
                                self.constraints.budget,
                            )
                        }));
                    let fallback = if let Some(value_ty) = dict_value_type {
                        KnownClass::Dict.to_specialized_instance(
                            db,
                            env,
                            &[KnownClass::Str.to_instance(db, env), value_ty],
                        )
                    } else {
                        KnownClass::Mapping.to_specialized_instance(
                            db,
                            env,
                            &[
                                KnownClass::Str.to_instance(db, env),
                                typed_dict.value_type(db, env),
                            ],
                        )
                    };
                    let result = self.check_type_pair(db, fallback, target);

                    if let Some(context) = self.report_context()
                        && result.is_never_satisfied(db, env, self.inferable)
                        && let Type::NominalInstance(instance) = target
                    {
                        match instance.class(db, env).known(db) {
                            Some(KnownClass::Dict) => {
                                context
                                    .push(ErrorContext::TypedDictNotAssignableToDict(typed_dict));
                            }
                            Some(KnownClass::Mapping)
                                if typed_dict.openness(db).is_implicitly_open() =>
                            {
                                let field_types =
                                    typed_dict.items(db).values().map(|field| field.declared_ty);
                                let mapping_fallback_spec = &[
                                    KnownClass::Str.to_instance(db, env),
                                    UnionType::from_elements(db, env, field_types),
                                ];

                                let closed_typeddict_fallback = KnownClass::Mapping
                                    .to_specialized_instance(db, env, mapping_fallback_spec);

                                if self
                                    .check_type_pair(db, closed_typeddict_fallback, target)
                                    .is_always_satisfied(db, env, self.inferable)
                                {
                                    let context_element =
                                        ErrorContext::OpenTypedDictNotAssignableToMapping {
                                            source: typed_dict,
                                            target,
                                        };
                                    context.push(context_element);
                                }
                            }
                            _ => {}
                        }
                    }

                    result
                })
            }

            // A non-`TypedDict` cannot subtype a `TypedDict`
            (_, Type::TypedDict(_)) => self.never(),

            // A string literal `Literal["abc"]` is assignable to `str` *and* to
            // `Sequence[Literal["a", "b", "c"]]` because strings are sequences of their characters.
            (Type::LiteralValue(literal), Type::NominalInstance(instance))
                if let Some(value) = literal.as_string() =>
            {
                self.check_sequence_literal(db, instance.class(db, env), KnownClass::Str, || {
                    let chars: FxHashSet<char> = value.value(db).chars().collect();

                    match chars.len() {
                        0 => Type::Never,
                        1 => Type::single_char_string_literal(db, *chars.iter().next().unwrap()),
                        _ => {
                            // Optimisation: since we know this union will only include string-literal types,
                            // avoid eagerly creating string-literal types when unnecessary, and avoid going
                            // via the union-builder.
                            let union_elements: Box<[Type<'db>]> = chars
                                .iter()
                                .map(|c| Type::single_char_string_literal(db, *c))
                                .collect();
                            Type::Union(UnionType::new(db, union_elements, RecursivelyDefined::No))
                        }
                    }
                })
            }

            (Type::LiteralValue(literal), _) if literal.is_string() => self.never(),

            // A bytes literal `Literal[b"abc"]` is assignable to `bytes` *and* to
            // `Sequence[Literal[97, 98, 99]]` because bytes are sequences of integers.
            (Type::LiteralValue(literal), Type::NominalInstance(instance))
                if let Some(value) = literal.as_bytes() =>
            {
                self.check_sequence_literal(db, instance.class(db, env), KnownClass::Bytes, || {
                    let ints: FxHashSet<i64> = value
                        .value(db)
                        .iter()
                        .map(|byte| i64::from(*byte))
                        .collect();

                    match ints.len() {
                        0 => Type::Never,
                        1 => Type::int_literal(*ints.iter().next().unwrap()),
                        _ => {
                            let union_elements: Box<[Type<'db>]> =
                                ints.iter().map(|int| Type::int_literal(*int)).collect();
                            Type::Union(UnionType::new(db, union_elements, RecursivelyDefined::No))
                        }
                    }
                })
            }

            (Type::LiteralValue(literal), _) if literal.is_bytes() => self.never(),

            // An instance is a subtype of an enum literal, if it is an instance of the enum class
            // and the enum has only one member.
            (Type::NominalInstance(_), Type::LiteralValue(literal))
                if let Some(target_enum_literal) = literal.as_enum() =>
            {
                if target_enum_literal.enum_class_instance(db, env) != source {
                    self.never()
                } else {
                    self.when(is_single_member_enum(
                        db,
                        target_enum_literal.enum_class(db),
                    ))
                }
            }

            // Except for the special `BytesLiteral`, `LiteralString`, and string literal cases above,
            // most `Literal` types delegate to their instance fallbacks
            // unless `source` is exactly equivalent to `target` (handled above)
            (Type::ModuleLiteral(_) | Type::LiteralValue(_) | Type::FunctionLiteral(_), _) => {
                source.literal_fallback_instance(db, env).when_some_and(
                    db,
                    self.constraints,
                    |source_instance| self.check_type_pair(db, source_instance, target),
                )
            }

            // The same reasoning applies for these special callable types:
            (Type::BoundMethod(_), _) => {
                self.check_type_pair(db, KnownClass::MethodType.to_instance(db, env), target)
            }
            (Type::KnownBoundMethod(method), _) => {
                self.check_type_pair(db, method.class().to_instance(db, env), target)
            }
            (Type::WrapperDescriptor(_), _) => self.check_type_pair(
                db,
                KnownClass::WrapperDescriptorType.to_instance(db, env),
                target,
            ),

            (Type::DataclassDecorator(_) | Type::DataclassTransformer(_), _) => {
                // TODO: Implement subtyping using an equivalent `Callable` type.
                self.never()
            }

            // `TypeIs` is invariant.
            (Type::TypeIs(source), Type::TypeIs(target)) => self
                .check_relation_in_invariant_position(
                    db,
                    source.type_argument(db),
                    source.materialization_kind(db),
                    target.type_argument(db),
                    target.materialization_kind(db),
                ),

            // `TypeGuard` is covariant.
            (Type::TypeGuard(source), Type::TypeGuard(target)) => {
                self.check_type_pair(db, source.return_type(db), target.return_type(db))
            }

            // `TypeIs[T]` and `TypeGuard[T]` are subtypes of `bool`.
            (Type::TypeIs(_) | Type::TypeGuard(_), _) => {
                self.check_type_pair(db, KnownClass::Bool.to_instance(db, env), target)
            }

            (Type::Callable(callable), _) if let Some(class) = callable.runtime_class(db) => {
                self.check_type_pair(db, class.to_instance(db, env), target)
            }

            (Type::Callable(_), _) => self.never(),

            (Type::BoundSuper(source), Type::BoundSuper(target)) => self
                .as_equivalence_checker()
                .check_bound_super_pair(db, source, target),

            (Type::BoundSuper(_), _) => {
                self.check_type_pair(db, KnownClass::Super.to_instance(db, env), target)
            }

            (Type::SubclassOf(subclass_of), _) | (_, Type::SubclassOf(subclass_of))
                if subclass_of.is_type_var() =>
            {
                self.never()
            }

            // `Literal[<class 'C'>]` is a subtype of `type[B]` if `C` is a subclass of `B`,
            // since `type[B]` describes all possible runtime subclasses of the class object `B`.
            (Type::ClassLiteral(source_cls), Type::SubclassOf(target_subclass_ty)) => {
                match target_subclass_ty.subclass_of() {
                    SubclassOfInner::Protocol(target_protocol) => self
                        .check_meta_type_satisfies_protocol(
                            db,
                            Type::ClassLiteral(source_cls),
                            target_protocol,
                        ),
                    target => target
                        .into_class(db, env)
                        .map(|target_cls| {
                            self.check_class_pair(
                                db,
                                source_cls.default_specialization(db),
                                target_cls,
                            )
                        })
                        .unwrap_or_else(|| self.when(self.relation.is_assignability())),
                }
            }

            // Similarly, `<class 'C'>` is assignable to `<class 'C[...]'>` (a generic-alias type)
            // if the default specialization of `C` is assignable to `C[...]`. This scenario occurs
            // with final generic types, where `type[C[...]]` is simplified to the generic-alias
            // type `<class 'C[...]'>`, due to the fact that `C[...]` has no subclasses.
            (Type::ClassLiteral(source_cls), Type::GenericAlias(target_alias)) => self
                .check_class_pair(
                    db,
                    source_cls.default_specialization(db),
                    ClassType::Generic(target_alias),
                ),

            // For generic aliases, we delegate to the underlying class type.
            (Type::GenericAlias(source_alias), Type::GenericAlias(target_alias)) => self
                .check_class_pair(
                    db,
                    ClassType::Generic(source_alias),
                    ClassType::Generic(target_alias),
                ),

            (Type::GenericAlias(source_alias), Type::SubclassOf(target_subclass_ty)) => {
                match target_subclass_ty.subclass_of() {
                    SubclassOfInner::Protocol(target_protocol) => self
                        .check_meta_type_satisfies_protocol(
                            db,
                            Type::GenericAlias(source_alias),
                            target_protocol,
                        ),
                    target => target
                        .into_class(db, env)
                        .map(|target_cls| {
                            self.check_class_pair(db, ClassType::Generic(source_alias), target_cls)
                        })
                        .unwrap_or_else(|| self.when(self.relation.is_assignability())),
                }
            }

            // This branch asks: given two types `type[T]` and `type[S]`, is `type[T]` a subtype of `type[S]`?
            (Type::SubclassOf(source), Type::SubclassOf(target)) => {
                self.check_subclassof_pair(db, source, target)
            }

            // `Literal[str]` is a subtype of `type` because the `str` class object is an instance of its metaclass `type`.
            // `Literal[abc.ABC]` is a subtype of `abc.ABCMeta` because the `abc.ABC` class object
            // is an instance of its metaclass `abc.ABCMeta`.
            (Type::ClassLiteral(source_class), _) => {
                self.check_type_pair(db, source_class.metaclass_instance_type(db, env), target)
            }
            (Type::GenericAlias(source_alias), _) => self.check_type_pair(
                db,
                ClassType::Generic(source_alias).metaclass_instance_type(db, env),
                target,
            ),

            // `type[Any]` is a subtype of `type[object]`, and is assignable to any `type[...]`
            (Type::SubclassOf(subclass_of_ty), _) if subclass_of_ty.is_dynamic() => self
                .check_type_pair(db, KnownClass::Type.to_instance(db, env), target)
                .or(db, self.constraints, || {
                    self.when(self.relation.is_assignability())
                        .and(db, self.constraints, || {
                            self.check_type_pair(db, target, KnownClass::Type.to_instance(db, env))
                        })
                }),

            // Any `type[...]` type is assignable to `type[Any]`
            (_, Type::SubclassOf(subclass_of_ty))
                if subclass_of_ty.is_dynamic() && self.relation.is_assignability() =>
            {
                self.check_type_pair(db, source, KnownClass::Type.to_instance(db, env))
            }

            // `type[str]` (== `SubclassOf("str")` in ty) describes all possible runtime subclasses
            // of the class object `str`. It is a subtype of `type` (== `Instance("type")`) because `str`
            // is an instance of `type`, and so all possible subclasses of `str` will also be instances of `type`.
            //
            // Similarly `type[enum.Enum]`  is a subtype of `enum.EnumMeta` because `enum.Enum`
            // is an instance of `enum.EnumMeta`. `type[Any]` and `type[Unknown]` do not participate in subtyping,
            // however, as they are not fully static types.
            (Type::SubclassOf(subclass_of_ty), _) => {
                self.check_type_pair(db, subclass_of_ty.to_metaclass_instance(db, env), target)
            }

            (Type::TypeForm(_), _) => self.check_type_pair(db, Type::object(), target),

            // For example: `Type::SpecialForm(SpecialFormType::Type)` is a subtype of `Type::NominalInstance(_SpecialForm)`,
            // because `Type::SpecialForm(SpecialFormType::Type)` is a set with exactly one runtime value in it
            // (the symbol `typing.Type`), and that symbol is known to be an instance of `typing._SpecialForm` at runtime.
            (Type::SpecialForm(source_form), _) => {
                self.check_type_pair(db, source_form.instance_fallback(db, env), target)
            }

            (Type::KnownInstance(source), _) => {
                self.check_type_pair(db, source.instance_fallback(db, env), target)
            }

            // `bool` is a subtype of `int`, because `bool` subclasses `int`,
            // which means that all instances of `bool` are also instances of `int`
            (Type::NominalInstance(source_i), Type::NominalInstance(target_i)) => {
                // As an optimization, skip the recursion guard when the target is
                // non-generic and has no tuple specification. These comparisons only
                // inspect MRO class identities; there are no type arguments or tuple
                // elements whose comparison could recurse.
                if target_i.own_tuple_spec(db).is_none()
                    && matches!(target_i.class(db, env), ClassType::NonGeneric(_))
                {
                    self.check_nominal_instance_pair(db, source_i, target_i)
                } else {
                    self.with_recursion_guard(db, source, target, || {
                        self.check_nominal_instance_pair(db, source_i, target_i)
                    })
                }
            }

            (Type::PropertyInstance(source_p), Type::PropertyInstance(target_p)) => self
                .with_recursion_guard(db, source, target, || {
                    self.check_property_instance_pair(db, source_p, target_p)
                }),

            (Type::PropertyInstance(property), _) => {
                self.check_type_pair(db, property.instance_fallback(db, env), target)
            }
            (_, Type::PropertyInstance(property)) => {
                self.check_type_pair(db, source, property.instance_fallback(db, env))
            }
            (Type::SlotDescriptor(_), _) => self.check_type_pair(
                db,
                KnownClass::MemberDescriptorType.to_instance(db, env),
                target,
            ),
            (_, Type::SlotDescriptor(_)) => self.check_type_pair(
                db,
                source,
                KnownClass::MemberDescriptorType.to_instance(db, env),
            ),
            // Other than the special cases enumerated above, nominal-instance types are never
            // subtypes of any other variants
            (Type::NominalInstance(_), _) => self.never(),
        }
    }

    fn check_sequence_literal(
        &self,
        db: &'db dyn Db,
        target_class: ClassType<'db>,
        literal_class: KnownClass,
        element_type: impl FnOnce() -> Type<'db>,
    ) -> ConstraintSet<'db, 'c> {
        let env = self.env;
        if target_class.is_known(db, literal_class) {
            return self.always();
        }

        if let Some(sequence_class) = KnownClass::Sequence.try_to_class_literal(db, env)
            && !sequence_class
                .iter_mro(db, None)
                .filter_map(ClassBase::into_class)
                .map(|class| class.class_literal(db))
                .contains(&target_class.class_literal(db))
        {
            return self.never();
        }

        KnownClass::Sequence
            .to_specialized_class_type(db, env, &[element_type()])
            .when_some_and(db, self.constraints, |sequence| {
                self.check_class_pair(db, sequence, target_class)
            })
    }

    pub(super) fn check_property_instance_pair(
        &self,
        db: &'db dyn Db,
        source: PropertyInstanceType<'db>,
        target: PropertyInstanceType<'db>,
    ) -> ConstraintSet<'db, 'c> {
        let env = self.env;
        let check_optional_methods = |source, target| match (source, target) {
            (None, None) => self.always(),
            (Some(source), Some(target)) => self.check_type_pair(db, source, target),
            (None | Some(_), None | Some(_)) => self.never(),
        };

        self.check_type_pair(
            db,
            source.instance_fallback(db, env),
            target.instance_fallback(db, env),
        )
        .and(db, self.constraints, || {
            check_optional_methods(source.getter(db), target.getter(db)).and(
                db,
                self.constraints,
                || {
                    check_optional_methods(source.setter(db), target.setter(db)).and(
                        db,
                        self.constraints,
                        || check_optional_methods(source.deleter(db), target.deleter(db)),
                    )
                },
            )
        })
    }

    pub(super) fn as_equivalence_checker(&self) -> EquivalenceChecker<'_, 'c, 'db> {
        EquivalenceChecker {
            env: self.env,
            constraints: self.constraints,
            provenance: self.provenance,
            perform_expensive_checks: self.perform_expensive_checks,
            typevar_evaluation: TypeVarEvaluation::Eager,
            inferable: TypeVarSet::None,
            relation_visitor: self.relation_visitor,
            disjointness_visitor: self.disjointness_visitor,
            signature_relation_visitor: self.signature_relation_visitor,
            materialization_visitor: self.materialization_visitor,
        }
    }

    pub(super) fn as_disjointness_checker(&self) -> DisjointnessChecker<'_, 'c, 'db> {
        DisjointnessChecker {
            env: self.env,
            constraints: self.constraints,
            inferable: self.inferable.explicit_typevars(),
            context_tree: None,
            provenance: self.provenance,
            perform_expensive_checks: self.perform_expensive_checks,
            relation_visitor: self.relation_visitor,
            disjointness_visitor: self.disjointness_visitor,
            signature_relation_visitor: self.signature_relation_visitor,
            materialization_visitor: self.materialization_visitor,
        }
    }

    /// Return `true` if `callable` is the gradual `...` value for a `ParamSpec`.
    ///
    /// For example, in `Command[Any, ..., Any]`, the middle type argument is represented as a
    /// callable-shaped `ParamSpec` value with gradual parameters. That value is assignability-
    /// consistent with a concrete `ParamSpec` specialization such as the middle type argument in
    /// `Command[int, [str], object]`.
    ///
    /// This intentionally does not match arbitrary gradual callables like `Callable[..., object]`
    /// or prefixed gradual forms like `Callable[Concatenate[int, ...], object]`; it only matches
    /// the internal value used to represent a bare `...` `ParamSpec` specialization.
    fn is_gradual_paramspec_value(db: &'db dyn Db, callable: CallableType<'db>) -> bool {
        callable.kind(db) == CallableTypeKind::ParamSpecValue
            && callable
                .signatures(db)
                .iter()
                .all(|signature| signature.parameters().is_fully_gradual())
    }
}

pub(super) struct EquivalenceChecker<'a, 'c, 'db> {
    inferable: TypeVarSet<'db>,
    env: &'a ProgramEnvironment<'db>,
    pub(super) constraints: Construction<'a, 'c, 'db>,
    provenance: ConstraintProvenance,
    perform_expensive_checks: bool,
    typevar_evaluation: TypeVarEvaluation,

    // N.B. these fields are private to reduce the risk of
    // "double-visiting" a given pair of types. You should
    // generally only ever call `self.relation_visitor.visit()`
    // or `self.disjointness_visitor.visit()` from
    // `check_type_pair`, never from `check_typeddict_pair` or
    // any other more "low-level" method.
    relation_visitor: &'a HasRelationToVisitor<'db, 'c>,
    disjointness_visitor: &'a IsDisjointVisitor<'db, 'c>,
    signature_relation_visitor: &'a SignatureRelationVisitor<'db>,
    materialization_visitor: &'a ApplyTypeMappingVisitor<'a, 'db>,
}

impl<'c, 'db> EquivalenceChecker<'_, 'c, 'db> {
    fn as_relation_checker<'a>(
        &'a self,
        materialization_visitor: &'a ApplyTypeMappingVisitor<'a, 'db>,
    ) -> TypeRelationChecker<'a, 'c, 'db> {
        TypeRelationChecker {
            env: self.env,
            relation: TypeRelation::Redundancy { pure: true },
            typevar_evaluation: self.typevar_evaluation,
            constraints: self.constraints,
            context_tree: None,
            provenance: self.provenance,
            perform_expensive_checks: self.perform_expensive_checks,
            inferable: self.inferable,
            relation_visitor: self.relation_visitor,
            disjointness_visitor: self.disjointness_visitor,
            signature_relation_visitor: self.signature_relation_visitor,
            materialization_visitor,
        }
    }

    pub(super) fn when(&self, condition: bool) -> ConstraintSet<'db, 'c> {
        ConstraintSet::from_bool(self.constraints.builder, condition)
    }

    pub(super) fn always(&self) -> ConstraintSet<'db, 'c> {
        ConstraintSet::always(self.constraints.builder)
    }

    pub(super) fn never(&self) -> ConstraintSet<'db, 'c> {
        ConstraintSet::never(self.constraints.builder)
    }

    pub(super) fn check_type_pair(
        &self,
        db: &'db dyn Db,
        left: Type<'db>,
        right: Type<'db>,
    ) -> ConstraintSet<'db, 'c> {
        // Recursive materialization fallbacks depend on the comparison root, so each directional
        // pass needs fresh materialization caches. Nested equivalence checks still share the
        // materialization-equivalence recursion guard to avoid re-entering the same comparison.
        let left_to_right_materialization_visitor =
            self.materialization_visitor.for_new_materialization_root();
        self.as_relation_checker(&left_to_right_materialization_visitor)
            .check_type_pair(db, left, right)
            .and(db, self.constraints, || {
                let right_to_left_materialization_visitor =
                    self.materialization_visitor.for_new_materialization_root();
                self.as_relation_checker(&right_to_left_materialization_visitor)
                    .check_type_pair(db, right, left)
            })
    }
}

pub(super) struct DisjointnessChecker<'a, 'c, 'db> {
    pub(super) env: &'a ProgramEnvironment<'db>,
    pub(super) constraints: Construction<'a, 'c, 'db>,
    pub(super) inferable: TypeVarSet<'db>,
    context_tree: Option<ErrorContextTree<'db>>,
    provenance: ConstraintProvenance,
    perform_expensive_checks: bool,

    // N.B. these fields are private to reduce the risk of
    // "double-visiting" a given pair of types. You should
    // generally only ever call `self.relation_visitor.visit()`
    // or `self.disjointness_visitor.visit()` from
    // `check_type_pair`, never from `check_typeddict_pair` or
    // any other more "low-level" method.
    disjointness_visitor: &'a IsDisjointVisitor<'db, 'c>,
    relation_visitor: &'a HasRelationToVisitor<'db, 'c>,
    signature_relation_visitor: &'a SignatureRelationVisitor<'db>,
    materialization_visitor: &'a ApplyTypeMappingVisitor<'a, 'db>,
}

impl<'a, 'c, 'db> DisjointnessChecker<'a, 'c, 'db> {
    pub(super) fn new(
        env: &'a ProgramEnvironment<'db>,
        constraints: Construction<'a, 'c, 'db>,
        inferable: TypeVarSet<'db>,
        relation_visitor: &'a HasRelationToVisitor<'db, 'c>,
        disjointness_visitor: &'a IsDisjointVisitor<'db, 'c>,
        signature_relation_visitor: &'a SignatureRelationVisitor<'db>,
        materialization_visitor: &'a ApplyTypeMappingVisitor<'a, 'db>,
    ) -> Self {
        Self {
            env,
            constraints,
            inferable,
            context_tree: None,
            provenance: ConstraintProvenance::INFERRED,
            perform_expensive_checks: true,
            disjointness_visitor,
            relation_visitor,
            signature_relation_visitor,
            materialization_visitor,
        }
    }

    pub(super) fn as_relation_checker(
        &self,
        relation: TypeRelation,
    ) -> TypeRelationChecker<'_, 'c, 'db> {
        TypeRelationChecker {
            env: self.env,
            relation,
            typevar_evaluation: TypeVarEvaluation::Eager,
            constraints: self.constraints,
            inferable: self.inferable,
            context_tree: None,
            provenance: self.provenance,
            perform_expensive_checks: self.perform_expensive_checks,
            relation_visitor: self.relation_visitor,
            disjointness_visitor: self.disjointness_visitor,
            signature_relation_visitor: self.signature_relation_visitor,
            materialization_visitor: self.materialization_visitor,
        }
    }

    pub(super) fn report_context(&self) -> Option<&ErrorContextTree<'db>> {
        self.context_tree
            .as_ref()
            .filter(|context| context.is_enabled())
    }

    /// Retain a failed subtyping or assignability check that proves disjointness.
    pub(super) fn check_relation_with_context(
        &self,
        db: &'db dyn Db,
        mut checker: TypeRelationChecker<'_, 'c, 'db>,
        check: impl FnOnce(&TypeRelationChecker<'_, 'c, 'db>) -> ConstraintSet<'db, 'c>,
    ) -> ConstraintSet<'db, 'c> {
        checker.context_tree = self
            .report_context()
            .map(|_| ErrorContextTree::new(checker.relation));
        let result = check(&checker);
        if let Some(context) = self.report_context() {
            context.take();
            if result.is_never_satisfied(db, self.env, checker.inferable) {
                context.replace(&checker.into_error_context());
            }
        }
        result
    }

    fn as_equivalence_checker(&self) -> EquivalenceChecker<'_, 'c, 'db> {
        EquivalenceChecker {
            env: self.env,
            constraints: self.constraints,
            provenance: self.provenance,
            perform_expensive_checks: self.perform_expensive_checks,
            typevar_evaluation: TypeVarEvaluation::Eager,
            inferable: TypeVarSet::None,
            relation_visitor: self.relation_visitor,
            disjointness_visitor: self.disjointness_visitor,
            signature_relation_visitor: self.signature_relation_visitor,
            materialization_visitor: self.materialization_visitor,
        }
    }

    fn with_recursion_guard(
        &self,
        db: &'db dyn Db,
        source: Type<'db>,
        target: Type<'db>,
        work: impl FnOnce() -> ConstraintSet<'db, 'c>,
    ) -> ConstraintSet<'db, 'c> {
        self.disjointness_visitor.visit(db, (source, target), work)
    }

    fn any_protocol_members_absent_or_disjoint(
        &self,
        db: &'db dyn Db,
        protocol: ProtocolInstanceType<'db>,
        other: Type<'db>,
    ) -> ConstraintSet<'db, 'c> {
        let env = self.env;
        protocol
            .interface(db)
            .members(db)
            .when_any(db, self.constraints, |member| {
                if let Some(context) = self.report_context() {
                    context.take();
                }
                let attribute = other
                    .member(db, env, member.name())
                    .place
                    .ignore_possibly_undefined();
                let Some(attribute_type) = attribute else {
                    if let Some(context) = self.report_context() {
                        context.push(ErrorContext::ProtocolMemberNotDefined {
                            member_name: member.name().into(),
                            ty: other,
                        });
                        if let Type::NominalInstance(nominal) = other
                            && nominal.class(db, env).is_final(db)
                        {
                            context.push(ErrorContext::FinalTypeMissingProtocolMembers {
                                final_type: other,
                                protocol: Type::ProtocolInstance(protocol),
                            });
                        }
                    }
                    return self.always();
                };
                let result = self
                    .protocol_member_has_disjoint_type_from_ty(db, &member, other, attribute_type)
                    .or(db, self.constraints, || {
                        self.protocol_member_write_is_definitely_missing_from_ty(db, &member, other)
                    })
                    .or(db, self.constraints, || {
                        let incompatible =
                            member.has_incompatible_class_variable_declaration(db, env, other);
                        if incompatible && let Some(context) = self.report_context() {
                            context.push(ErrorContext::ProtocolMemberClassVarMismatch {
                                member_name: member.name().into(),
                                ty: other,
                            });
                        }
                        self.when(incompatible)
                    });
                if let Some(context) = self.report_context()
                    && result.is_always_satisfied(db, env, self.inferable)
                {
                    context.push(ErrorContext::ProtocolMemberIncompatible {
                        member_name: member.name().into(),
                    });
                }
                result
            })
    }

    pub(super) fn when(&self, condition: bool) -> ConstraintSet<'db, 'c> {
        ConstraintSet::from_bool(self.constraints.builder, condition)
    }

    pub(super) fn always(&self) -> ConstraintSet<'db, 'c> {
        ConstraintSet::always(self.constraints.builder)
    }

    pub(super) fn never(&self) -> ConstraintSet<'db, 'c> {
        ConstraintSet::never(self.constraints.builder)
    }

    /// Fall back to structural disjointness for intersections without an exact finite expansion.
    ///
    /// An intersection is disjoint from another type if any positive component is disjoint from
    /// that type, or if the other type is covered by one of the intersection's negative elements.
    fn check_intersection_pair_via_elements(
        &self,
        db: &'db dyn Db,
        left: Type<'db>,
        right: Type<'db>,
        intersection: IntersectionType<'db>,
        other: Type<'db>,
    ) -> ConstraintSet<'db, 'c> {
        self.with_recursion_guard(db, left, right, || {
            let negative_elements = intersection.negative(db);
            let subtyping_checker = self.as_relation_checker(TypeRelation::Subtyping);

            (
                // As an optimization, test an exact exclusion before unrelated positive components.
                // Gradual types need the full reflexive subtyping check: `Any` is not a subtype of itself.
                self.when(negative_elements.contains(&other))
                    .and(db, self.constraints, || {
                        subtyping_checker.check_type_pair(db, other, other)
                    })
            )
            .or(db, self.constraints, || {
                intersection
                    .positive(db)
                    .iter()
                    .when_any(db, self.constraints, |&pos_ty| {
                        self.check_type_pair(db, pos_ty, other)
                    })
            })
            .or(db, self.constraints, || {
                // A & B & Not[C] is disjoint from C
                negative_elements
                    .iter()
                    .when_any(db, self.constraints, |&neg_ty| {
                        subtyping_checker.check_type_pair(db, other, neg_ty)
                    })
            })
        })
    }

    pub(super) fn check_type_pair(
        &self,
        db: &'db dyn Db,
        left: Type<'db>,
        right: Type<'db>,
    ) -> ConstraintSet<'db, 'c> {
        if let Some(context) = self.report_context() {
            context.take();
        }
        let result = self.check_type_pair_impl(db, left, right);
        if let Some(context) = self.report_context()
            && !result.is_always_satisfied(db, self.env, self.inferable)
        {
            // A failed alternative is not evidence for a later successful disjointness check.
            context.take();
        }
        result
    }

    fn check_type_pair_impl(
        &self,
        db: &'db dyn Db,
        left: Type<'db>,
        right: Type<'db>,
    ) -> ConstraintSet<'db, 'c> {
        /// This lets us clearly mark below which match arms require a non-trivial amount of work
        /// to calculate, without sacrificing match guard exhaustiveness checks. If we are not
        /// performing expensive checks, then we will conservatively report that the two types are
        /// not disjoint.
        fn nontrivial_check<'db, 'c>(
            checker: &DisjointnessChecker<'_, 'c, 'db>,
            check: impl FnOnce() -> ConstraintSet<'db, 'c>,
        ) -> ConstraintSet<'db, 'c> {
            if checker.perform_expensive_checks {
                check()
            } else {
                checker.never()
            }
        }

        if let Some(left) = left.materialized_divergent_fallback() {
            return self.check_type_pair(db, left, right);
        }

        if let Some(right) = right.materialized_divergent_fallback() {
            return self.check_type_pair(db, left, right);
        }

        let env = self.env;

        match (left, right) {
            (Type::RecursiveVar(_), _) | (_, Type::RecursiveVar(_)) => {
                unreachable!("semantic operation on an unbound recursive variable")
            }
            (Type::Never, _) | (_, Type::Never) => self.always(),

            (Type::Dynamic(_), _) | (_, Type::Dynamic(_)) => self.never(),
            (Type::Divergent(_), _) | (_, Type::Divergent(_)) => self.never(),

            (Type::Recursive(left_recursive), _) => left_recursive
                .unfold(db, env)
                .map(|left_unfolded| {
                    self.with_recursion_guard(db, left, right, || {
                        self.check_type_pair(db, left_unfolded, right)
                    })
                })
                .unwrap_or(self.never()),

            (_, Type::Recursive(right_recursive)) => right_recursive
                .unfold(db, env)
                .map(|right_unfolded| {
                    self.with_recursion_guard(db, left, right, || {
                        self.check_type_pair(db, left, right_unfolded)
                    })
                })
                .unwrap_or(self.never()),

            (Type::TypeAlias(alias), _) => nontrivial_check(self, || {
                let left_alias_ty = alias.value_type(db);
                self.with_recursion_guard(db, left, right, || {
                    self.check_type_pair(db, left_alias_ty, right)
                })
            }),

            (_, Type::TypeAlias(alias)) => nontrivial_check(self, || {
                let right_alias_ty = alias.value_type(db);
                self.with_recursion_guard(db, left, right, || {
                    self.check_type_pair(db, left, right_alias_ty)
                })
            }),

            (Type::EnumComplement(complement), other) => nontrivial_check(self, || {
                self.check_type_pair(db, complement.remaining_literal_union(db, env), other)
            }),

            (other, Type::EnumComplement(complement)) => nontrivial_check(self, || {
                self.check_type_pair(db, other, complement.remaining_literal_union(db, env))
            }),

            // `type[T]` and `TypeForm[S]` overlap whenever their represented instance types do.
            (Type::SubclassOf(subclass_of), Type::TypeForm(typeform))
            | (Type::TypeForm(typeform), Type::SubclassOf(subclass_of)) => {
                nontrivial_check(self, || {
                    self.check_type_pair(
                        db,
                        subclass_of.to_instance(db, env),
                        typeform.type_argument(db),
                    )
                })
            }

            // `type[T]` is disjoint from a class object `A` if every instance of `T` is disjoint from an instance of `A`.
            (Type::SubclassOf(subclass_of), other) | (other, Type::SubclassOf(subclass_of))
                if let Some(type_var) = subclass_of.into_type_var()
                    && let Some(instance) = other.to_instance_approximation(db, env) =>
            {
                nontrivial_check(self, || {
                    self.check_type_pair(db, Type::TypeVar(type_var), instance)
                })
            }

            // A typevar is never disjoint from itself, since all occurrences of the typevar must
            // be specialized to the same type. (This is an important difference between typevars
            // and `Any`!) Different typevars might be disjoint, depending on their bounds and
            // constraints, which are handled below.
            (Type::TypeVar(left_tvar), Type::TypeVar(right_tvar))
                if !left_tvar.is_inferable(db, self.inferable)
                    && left_tvar.is_same_typevar_as(db, right_tvar) =>
            {
                self.never()
            }

            (Type::TypeVar(tvar), Type::Intersection(intersection))
            | (Type::Intersection(intersection), Type::TypeVar(tvar))
                if !tvar.is_inferable(db, self.inferable)
                    && intersection.negative(db).contains(&Type::TypeVar(tvar)) =>
            {
                self.always()
            }

            // An unbounded typevar is never disjoint from any other type, since it might be
            // specialized to any type. A bounded typevar is not disjoint from its bound, and is
            // only disjoint from other types if its bound is. A constrained typevar is disjoint
            // from a type if all of its constraints are.
            (Type::TypeVar(tvar), other) | (other, Type::TypeVar(tvar))
                if !tvar.is_inferable(db, self.inferable) =>
            {
                nontrivial_check(self, || {
                    match tvar.typevar(db).bound_or_constraints(db, env) {
                        None => self.never(),
                        Some(TypeVarBoundOrConstraints::UpperBound(bound)) => {
                            self.check_type_pair(db, bound, other)
                        }
                        Some(TypeVarBoundOrConstraints::Constraints(typevar_constraints)) => {
                            typevar_constraints.elements(db).iter().when_all(
                                db,
                                self.constraints,
                                |constraint| self.check_type_pair(db, *constraint, other),
                            )
                        }
                    }
                })
            }

            // TODO: Infer specializations here
            (Type::TypeVar(_), _) | (_, Type::TypeVar(_)) => self.never(),

            (Type::Union(union), other) | (other, Type::Union(union)) => {
                nontrivial_check(self, || {
                    // Fast-path: If the type is inhabited and an exact member of the union,
                    // the types cannot be disjoint.
                    if self.report_context().is_none()
                        && union.contains_member(db, other)
                        && try_constraint!(self.check_type_pair(db, other, other).check_budget())
                            .is_trivially_never_satisfied()
                    {
                        return self.never();
                    }

                    let mut children = Vec::new();
                    let result = union
                        .elements(db)
                        .iter()
                        .when_all(db, self.constraints, |e| {
                            let result = self.check_type_pair(db, *e, other);
                            if let Some(context) = self.report_context() {
                                if context.is_empty() {
                                    context.push(ErrorContext::DisjointTypes {
                                        left: *e,
                                        right: other,
                                    });
                                }
                                children.push(context.take());
                            }
                            result
                        });
                    if let Some(context) = self.report_context()
                        && result.is_always_satisfied(db, env, self.inferable)
                    {
                        context.set(
                            ErrorContext::DisjointUnion {
                                union: Type::Union(union),
                                other,
                            },
                            children,
                        );
                    }
                    result
                })
            }

            // If we have two intersections, we test the positive elements of each one against the other intersection
            // Negative elements need a positive element on the other side in order to be disjoint.
            // This is similar to what would happen if we tried to build a new intersection that combines the two
            (Type::Intersection(left_intersection), Type::Intersection(right_intersection)) => {
                nontrivial_check(self, || {
                    if let Some(alternatives) = left_intersection.finite_alternative_union(db, env)
                    {
                        self.check_type_pair(db, alternatives, right)
                    } else if let Some(alternatives) =
                        right_intersection.finite_alternative_union(db, env)
                    {
                        self.check_type_pair(db, left, alternatives)
                    } else {
                        self.with_recursion_guard(db, left, right, || {
                            left_intersection
                                .positive(db)
                                .iter()
                                .when_any(db, self.constraints, |&pos_ty| {
                                    self.check_type_pair(db, pos_ty, right)
                                })
                                .or(db, self.constraints, || {
                                    right_intersection.positive(db).iter().when_any(
                                        db,
                                        self.constraints,
                                        |&pos_ty| self.check_type_pair(db, pos_ty, left),
                                    )
                                })
                        })
                    }
                })
            }

            (Type::Intersection(intersection), other) => nontrivial_check(self, || {
                if let Some(alternatives) = intersection.finite_alternative_union(db, env) {
                    self.check_type_pair(db, alternatives, other)
                } else {
                    self.check_intersection_pair_via_elements(db, left, right, intersection, other)
                }
            }),

            (other, Type::Intersection(intersection)) => nontrivial_check(self, || {
                if let Some(alternatives) = intersection.finite_alternative_union(db, env) {
                    self.check_type_pair(db, other, alternatives)
                } else {
                    self.check_intersection_pair_via_elements(db, left, right, intersection, other)
                }
            }),

            // A NewType's concrete base can be a metaclass: `N = NewType("N", Meta)`, where `Meta`
            // subclasses `type`. Unwrapping it here lets the earlier `to_instance_approximation`
            // arm reduce `type[T]` versus `Meta` to `T` versus `object`.
            // If we transposed first (the next arm), a protocol bound on T could instead make us
            // compare the protocol's own metaclass with Meta, incorrectly concluding that the
            // types are disjoint. Other NewType comparisons need their specialized checks before
            // unwrapping; in particular, protocol member lookup must preserve the NewType receiver
            // for `Self`.
            (class @ Type::SubclassOf(_), Type::NewTypeInstance(newtype))
            | (Type::NewTypeInstance(newtype), class @ Type::SubclassOf(_)) => {
                nontrivial_check(self, || {
                    self.check_type_pair(db, class, newtype.concrete_base_type(db))
                })
            }

            // `type[T]` is disjoint from another type if its transposed upper bound or constraints are.
            // Transposition preserves T's identity but replaces its bounds. The match arms that
            // perform the following operations must remain above this branch:
            // - Unfold aliases and recursive types, which can expose other cases in this list.
            // - Project class objects and TypeForms to their instance types, including metaclasses
            //   exposed by unwrapping a NewType.
            // - Handle bare typevars: T and its transpose share an identity but have different bounds.
            // - Decompose unions and intersections: their members can refer to T or exclude type[T],
            //   as in `type[T]` versus `Not[type[T]] | int`.
            // The cases after this do not rely on the original typevar identity at the outer
            // level.
            // Keep transposition before protocol checks: a final bound can expose an exact class
            // type whose missing members prove disjointness.
            (Type::SubclassOf(subclass_of), other) | (other, Type::SubclassOf(subclass_of))
                if let Some(type_var) = subclass_of
                    .subclass_of()
                    .with_transposed_type_var(db, env)
                    .into_type_var() =>
            {
                nontrivial_check(self, || {
                    self.check_type_pair(db, Type::TypeVar(type_var), other)
                })
            }

            (Type::LiteralValue(left), Type::LiteralValue(right)) => {
                self.when(left.is_disjoint_from(db, right))
            }

            (Type::PropertyInstance(left), Type::PropertyInstance(right)) => {
                nontrivial_check(self, || self.check_property_instance_pair(db, left, right))
            }

            (
                Type::KnownBoundMethod(KnownBoundMethodType::PropertyDunderGet(left)),
                Type::KnownBoundMethod(KnownBoundMethodType::PropertyDunderGet(right)),
            )
            | (
                Type::KnownBoundMethod(KnownBoundMethodType::PropertyDunderSet(left)),
                Type::KnownBoundMethod(KnownBoundMethodType::PropertyDunderSet(right)),
            )
            | (
                Type::KnownBoundMethod(KnownBoundMethodType::PropertyDunderDelete(left)),
                Type::KnownBoundMethod(KnownBoundMethodType::PropertyDunderDelete(right)),
            ) => nontrivial_check(self, || self.check_property_instance_pair(db, left, right)),

            (
                Type::KnownBoundMethod(KnownBoundMethodType::FunctionTypeDunderGet(left)),
                Type::KnownBoundMethod(KnownBoundMethodType::FunctionTypeDunderGet(right)),
            )
            | (
                Type::KnownBoundMethod(KnownBoundMethodType::DunderCall(left)),
                Type::KnownBoundMethod(KnownBoundMethodType::DunderCall(right)),
            ) => nontrivial_check(self, || {
                self.check_type_pair(db, left.inner(db), right.inner(db))
            }),

            (
                Type::KnownBoundMethod(KnownBoundMethodType::MethodTypeDunderGet(left)),
                Type::KnownBoundMethod(KnownBoundMethodType::MethodTypeDunderGet(right)),
            ) => nontrivial_check(self, || {
                self.check_type_pair(db, Type::BoundMethod(left), Type::BoundMethod(right))
            }),

            (
                Type::KnownInstance(KnownInstanceType::Sentinel(left_sentinel)),
                Type::KnownInstance(KnownInstanceType::Sentinel(right_sentinel)),
            ) => self.when(!left_sentinel.is_same_sentinel(db, right_sentinel)),

            // Distinct wrapper types can describe the same descriptor when their wrapped types
            // overlap; they do not necessarily represent distinct objects.
            (
                Type::KnownInstance(KnownInstanceType::MethodWrapper(left_wrapper)),
                Type::KnownInstance(KnownInstanceType::MethodWrapper(right_wrapper)),
            ) if left_wrapper.kind(db) == right_wrapper.kind(db) => nontrivial_check(self, || {
                self.with_recursion_guard(db, left, right, || {
                    self.check_type_pair(db, left_wrapper.wrapped(db), right_wrapper.wrapped(db))
                })
            }),

            (
                Type::KnownInstance(KnownInstanceType::FunctoolsPartial(left_partial)),
                Type::KnownInstance(KnownInstanceType::FunctoolsPartial(right_partial)),
            )
            | (
                Type::KnownInstance(KnownInstanceType::FunctoolsPartialCall(left_partial)),
                Type::KnownInstance(KnownInstanceType::FunctoolsPartialCall(right_partial)),
            ) => nontrivial_check(self, || {
                self.with_recursion_guard(db, left, right, || {
                    self.check_type_pair(
                        db,
                        left_partial.wrapped(db).inner(db),
                        right_partial.wrapped(db).inner(db),
                    )
                })
            }),

            (
                Type::KnownInstance(KnownInstanceType::UnionType(left)),
                Type::KnownInstance(KnownInstanceType::UnionType(right)),
            ) => nontrivial_check(self, || self.when(left.is_disjoint_from(db, env, right))),

            (
                Type::KnownInstance(KnownInstanceType::Annotated(left)),
                Type::KnownInstance(KnownInstanceType::Annotated(right)),
            ) if left.inner(db).is_recursive_divergent()
                || right.inner(db).is_recursive_divergent() =>
            {
                // A recursive approximation can represent the same Annotated object as a
                // concrete unfolding, even though their wrapped types differ.
                self.never()
            }

            // These types are disjoint whenever their represented objects differ.
            (
                // `LiteralString` can represent different strings and is handled above.
                left @ (Type::FunctionLiteral(..)
                | Type::KnownBoundMethod(..)
                | Type::WrapperDescriptor(..)
                | Type::ModuleLiteral(..)
                | Type::ClassLiteral(..)
                | Type::SpecialForm(..)
                | Type::KnownInstance(..)),
                right @ (Type::FunctionLiteral(..)
                | Type::KnownBoundMethod(..)
                | Type::WrapperDescriptor(..)
                | Type::ModuleLiteral(..)
                | Type::ClassLiteral(..)
                | Type::SpecialForm(..)
                | Type::KnownInstance(..)),
            ) => self.when(left != right),

            (
                Type::SubclassOf(_),
                Type::LiteralValue(..)
                | Type::FunctionLiteral(..)
                | Type::BoundMethod(..)
                | Type::KnownBoundMethod(..)
                | Type::WrapperDescriptor(..)
                | Type::ModuleLiteral(..),
            )
            | (
                Type::LiteralValue(..)
                | Type::FunctionLiteral(..)
                | Type::BoundMethod(..)
                | Type::KnownBoundMethod(..)
                | Type::WrapperDescriptor(..)
                | Type::ModuleLiteral(..),
                Type::SubclassOf(_),
            ) => self.always(),

            (Type::AlwaysTruthy, ty) | (ty, Type::AlwaysTruthy) => {
                // `Truthiness::Ambiguous` may include `AlwaysTrue` as a subset, so it's not guaranteed to be disjoint.
                // They are disjoint if `ty` cannot produce a truthy value.
                nontrivial_check(self, || self.when(!ty.bool(db, env).may_be_true()))
            }
            (Type::AlwaysFalsy, ty) | (ty, Type::AlwaysFalsy) => {
                // Similarly, they are disjoint if `ty` cannot produce a falsy value.
                nontrivial_check(self, || self.when(!ty.bool(db, env).may_be_false()))
            }

            (Type::ProtocolInstance(left_proto), Type::ProtocolInstance(right_proto)) => {
                nontrivial_check(self, || {
                    self.with_recursion_guard(db, left, right, || {
                        self.check_protocol_instance_pair(db, left_proto, right_proto)
                    })
                })
            }

            (Type::ProtocolInstance(protocol), Type::SpecialForm(special_form))
            | (Type::SpecialForm(special_form), Type::ProtocolInstance(protocol)) => {
                nontrivial_check(self, || {
                    self.with_recursion_guard(db, left, right, || {
                        self.any_protocol_members_absent_or_disjoint(
                            db,
                            protocol,
                            special_form.instance_fallback(db, env),
                        )
                    })
                })
            }

            (Type::ProtocolInstance(protocol), Type::KnownInstance(known_instance))
            | (Type::KnownInstance(known_instance), Type::ProtocolInstance(protocol)) => {
                nontrivial_check(self, || {
                    self.with_recursion_guard(db, left, right, || {
                        self.any_protocol_members_absent_or_disjoint(
                            db,
                            protocol,
                            known_instance.instance_fallback(db, env),
                        )
                    })
                })
            }

            // The absence of a protocol member on one of these types guarantees
            // that the type will be disjoint from the protocol,
            // but the type will not be disjoint from the protocol if it has a member
            // that is of the correct type but is possibly unbound.
            // If accessing a member on this type returns a possibly unbound `Place`,
            // the type will not be a subtype of the protocol but it will also not be
            // disjoint from the protocol, since there are possible subtypes of the type
            // that could satisfy the protocol.
            //
            // ```py
            // class Foo:
            //     if coinflip():
            //         X = 42
            //
            // class HasX(Protocol):
            //     @property
            //     def x(self) -> int: ...
            //
            // # `TypeOf[Foo]` (a class-literal type) is not a subtype of `HasX`,
            // # but `TypeOf[Foo]` & HasX` should not simplify to `Never`,
            // # or this branch would be incorrectly understood to be unreachable,
            // # since we would understand the type of `Foo` in this branch to be
            // # `TypeOf[Foo] & HasX` due to `hasattr()` narrowing.
            //
            // if hasattr(Foo, "X"):
            //     print(Foo.X)
            // ```
            (
                ty @ (Type::LiteralValue(..)
                | Type::ClassLiteral(..)
                | Type::FunctionLiteral(..)
                | Type::ModuleLiteral(..)
                | Type::GenericAlias(..)),
                Type::ProtocolInstance(protocol),
            )
            | (
                Type::ProtocolInstance(protocol),
                ty @ (Type::LiteralValue(..)
                | Type::ClassLiteral(..)
                | Type::FunctionLiteral(..)
                | Type::ModuleLiteral(..)
                | Type::GenericAlias(..)),
            ) => nontrivial_check(self, || {
                self.with_recursion_guard(db, left, right, || {
                    self.any_protocol_members_absent_or_disjoint(db, protocol, ty)
                })
            }),

            // This is the same as the branch above --
            // once guard patterns are stabilised, it could be unified with that branch
            // (<https://github.com/rust-lang/rust/issues/129967>)
            (Type::ProtocolInstance(protocol), Type::NominalInstance(nominal))
            | (Type::NominalInstance(nominal), Type::ProtocolInstance(protocol))
                if self.perform_expensive_checks && nominal.class(db, env).is_final(db) =>
            {
                nontrivial_check(self, || {
                    self.with_recursion_guard(db, left, right, || {
                        self.any_protocol_members_absent_or_disjoint(
                            db,
                            protocol,
                            Type::NominalInstance(nominal),
                        )
                    })
                })
            }

            (Type::ProtocolInstance(protocol), other)
            | (other, Type::ProtocolInstance(protocol)) => nontrivial_check(self, || {
                self.with_recursion_guard(db, left, right, || {
                    protocol
                        .interface(db)
                        .members(db)
                        .when_any(db, self.constraints, |member| {
                            if let Some(context) = self.report_context() {
                                context.take();
                            }
                            let result = match other.member(db, env, member.name()).place {
                                Place::Defined(DefinedPlace {
                                    ty: attribute_type, ..
                                }) => self.protocol_member_has_disjoint_type_from_ty(
                                    db,
                                    &member,
                                    other,
                                    attribute_type,
                                ),
                                Place::Undefined => self.never(),
                            };
                            if let Some(context) = self.report_context()
                                && result.is_always_satisfied(db, env, self.inferable)
                            {
                                context.push(ErrorContext::ProtocolMemberIncompatible {
                                    member_name: member.name().into(),
                                });
                            }
                            result
                        })
                })
            }),

            (Type::GenericAlias(left_alias), Type::GenericAlias(right_alias)) => self
                .when(left_alias.origin(db) != right_alias.origin(db))
                .or(db, self.constraints, || {
                    nontrivial_check(self, || {
                        self.check_specialization_pair(
                            db,
                            left_alias.specialization(db),
                            right_alias.specialization(db),
                        )
                    })
                }),

            (Type::ClassLiteral(class), Type::GenericAlias(alias_b))
            | (Type::GenericAlias(alias_b), Type::ClassLiteral(class)) => {
                nontrivial_check(self, || {
                    class
                        .default_specialization(db)
                        .into_generic_alias()
                        .when_none_or(db, self.constraints, |alias| {
                            self.check_type_pair(
                                db,
                                Type::GenericAlias(alias_b),
                                Type::GenericAlias(alias),
                            )
                        })
                })
            }

            (Type::SubclassOf(subclass_of_ty), Type::ClassLiteral(class_b))
            | (Type::ClassLiteral(class_b), Type::SubclassOf(subclass_of_ty)) => {
                match subclass_of_ty.subclass_of() {
                    SubclassOfInner::Dynamic(_) => self.never(),
                    SubclassOfInner::Protocol(_) => self.never(),
                    SubclassOfInner::Class(class_a) => nontrivial_check(self, || {
                        let class_b = ClassType::NonGeneric(class_b);
                        let possible =
                            try_constraint!(class_a.could_exist_in_mro_of(db, class_b, self));
                        self.when(!possible)
                    }),
                    SubclassOfInner::TypeVar(_) => unreachable!(),
                }
            }

            (Type::SubclassOf(subclass_of_ty), Type::GenericAlias(alias_b))
            | (Type::GenericAlias(alias_b), Type::SubclassOf(subclass_of_ty)) => {
                match subclass_of_ty.subclass_of() {
                    SubclassOfInner::Dynamic(_) => self.never(),
                    SubclassOfInner::Protocol(_) => self.never(),
                    SubclassOfInner::Class(class_a) => nontrivial_check(self, || {
                        let class_b = ClassType::Generic(alias_b);
                        let possible =
                            try_constraint!(class_a.could_exist_in_mro_of(db, class_b, self));
                        self.when(!possible)
                    }),
                    SubclassOfInner::TypeVar(_) => unreachable!(),
                }
            }

            (Type::SubclassOf(left), Type::SubclassOf(right)) => {
                nontrivial_check(self, || self.check_subclassof_pair(db, left, right))
            }

            // for `type[Any]`/`type[Unknown]`/`type[Todo]`, we know the type cannot be any larger than `type`,
            // so although the type is dynamic we can still determine disjointedness in some situations
            (Type::SubclassOf(subclass_of_ty), other)
            | (other, Type::SubclassOf(subclass_of_ty)) => {
                nontrivial_check(self, || match subclass_of_ty.subclass_of() {
                    SubclassOfInner::Dynamic(_) | SubclassOfInner::Protocol(_) => {
                        self.check_type_pair(db, KnownClass::Type.to_instance(db, env), other)
                    }
                    SubclassOfInner::Class(_) => self.check_type_pair(
                        db,
                        subclass_of_ty.to_metaclass_instance(db, env),
                        other,
                    ),
                    SubclassOfInner::TypeVar(_) => unreachable!(),
                })
            }

            (Type::SpecialForm(special_form), Type::NominalInstance(instance))
            | (Type::NominalInstance(instance), Type::SpecialForm(special_form)) => {
                nontrivial_check(self, || {
                    self.when(!special_form.is_instance_of(db, env, instance.class(db, env)))
                })
            }

            (Type::KnownInstance(known_instance), Type::NominalInstance(instance))
            | (Type::NominalInstance(instance), Type::KnownInstance(known_instance)) => {
                nontrivial_check(self, || {
                    self.when(!known_instance.is_instance_of(db, env, instance.class(db, env)))
                })
            }

            (Type::LiteralValue(literal), Type::NominalInstance(instance))
            | (Type::NominalInstance(instance), Type::LiteralValue(literal)) => {
                nontrivial_check(self, || {
                    let positive_relation_holds = match literal.kind() {
                        LiteralValueTypeKind::Int(_) => KnownClass::Int.when_subclass_of(
                            db,
                            env,
                            instance.class(db, env),
                            self.constraints.builder,
                        ),
                        LiteralValueTypeKind::Bool(_) => KnownClass::Bool.when_subclass_of(
                            db,
                            env,
                            instance.class(db, env),
                            self.constraints.builder,
                        ),
                        LiteralValueTypeKind::LiteralString | LiteralValueTypeKind::String(_) => {
                            KnownClass::Str.when_subclass_of(
                                db,
                                env,
                                instance.class(db, env),
                                self.constraints.builder,
                            )
                        }
                        LiteralValueTypeKind::Bytes(_) => KnownClass::Bytes.when_subclass_of(
                            db,
                            env,
                            instance.class(db, env),
                            self.constraints.builder,
                        ),
                        LiteralValueTypeKind::Enum(enum_literal) => self
                            .as_relation_checker(TypeRelation::Subtyping)
                            .check_type_pair(
                                db,
                                enum_literal.enum_class_instance(db, env),
                                Type::NominalInstance(instance),
                            ),
                    };
                    positive_relation_holds.negate(db, self.constraints)
                })
            }

            // Guard wrappers describe boolean results. Different narrowed types or guard kinds
            // do not prove that those results are disjoint.
            (Type::TypeIs(_) | Type::TypeGuard(_), Type::TypeIs(_) | Type::TypeGuard(_)) => {
                self.never()
            }

            (Type::TypeIs(_) | Type::TypeGuard(_), Type::LiteralValue(literal))
            | (Type::LiteralValue(literal), Type::TypeIs(_) | Type::TypeGuard(_)) => {
                self.when(!literal.is_bool())
            }

            (Type::TypeIs(_) | Type::TypeGuard(_), Type::NominalInstance(instance))
            | (Type::NominalInstance(instance), Type::TypeIs(_) | Type::TypeGuard(_)) => {
                // A boolean literal must be an instance of exactly `bool`
                // (it cannot be an instance of a `bool` subclass)
                nontrivial_check(self, || {
                    KnownClass::Bool
                        .when_subclass_of(
                            db,
                            env,
                            instance.class(db, env),
                            self.constraints.builder,
                        )
                        .negate(db, self.constraints)
                })
            }

            (
                Type::NewTypeInstance(newtype),
                other @ (Type::LiteralValue(_) | Type::TypeIs(_) | Type::TypeGuard(_)),
            )
            | (
                other @ (Type::LiteralValue(_) | Type::TypeIs(_) | Type::TypeGuard(_)),
                Type::NewTypeInstance(newtype),
            ) => nontrivial_check(self, || {
                self.check_type_pair(db, newtype.concrete_base_type(db), other)
            }),

            (Type::TypeIs(_) | Type::TypeGuard(_), _)
            | (_, Type::TypeIs(_) | Type::TypeGuard(_)) => self.always(),

            (Type::LiteralValue(_), _) | (_, Type::LiteralValue(_)) => self.always(),

            // A class-literal type `X` is always disjoint from an instance type `Y`,
            // unless the type expressing "all instances of `Z`" is a subtype of `Y`,
            // where `Z` is `X`'s metaclass.
            (Type::ClassLiteral(class), Type::NominalInstance(instance))
            | (Type::NominalInstance(instance), Type::ClassLiteral(class)) => {
                nontrivial_check(self, || {
                    class
                        .metaclass_instance_type(db, env)
                        .has_relation_to_with_typevar_evaluation(
                            db,
                            env,
                            Type::NominalInstance(instance),
                            self.constraints,
                            self.inferable,
                            TypeRelation::Subtyping,
                            TypeVarEvaluation::Eager,
                            self.provenance,
                        )
                        .negate(db, self.constraints)
                })
            }

            (Type::GenericAlias(alias), Type::NominalInstance(instance))
            | (Type::NominalInstance(instance), Type::GenericAlias(alias)) => {
                nontrivial_check(self, || {
                    self.as_relation_checker(TypeRelation::Subtyping)
                        .check_type_pair(
                            db,
                            ClassType::Generic(alias).metaclass_instance_type(db, env),
                            Type::NominalInstance(instance),
                        )
                        .negate(db, self.constraints)
                })
            }

            (Type::FunctionLiteral(function), Type::NominalInstance(instance))
            | (Type::NominalInstance(instance), Type::FunctionLiteral(function)) => {
                // Function literals and their descriptor wrappers have an exact runtime class.
                nontrivial_check(self, || {
                    function
                        .runtime_class(db)
                        .when_subclass_of(
                            db,
                            env,
                            instance.class(db, env),
                            self.constraints.builder,
                        )
                        .negate(db, self.constraints)
                })
            }

            (Type::Callable(callable), other) | (other, Type::Callable(callable))
                if let Some(class) = callable.runtime_class(db) =>
            {
                let other = match other {
                    Type::Callable(other_callable) => {
                        let Some(other_class) = other_callable.runtime_class(db) else {
                            return self.never();
                        };
                        other_class.to_instance(db, env)
                    }
                    _ => other,
                };
                nontrivial_check(self, || {
                    self.check_type_pair(db, class.to_instance(db, env), other)
                })
            }

            // A `BoundMethod` type includes instances of the same method bound to a
            // subtype/subclass of the self type.
            (Type::BoundMethod(a), Type::BoundMethod(b)) => {
                let (Some(a_function), Some(b_function)) = (a.function(db), b.function(db)) else {
                    return nontrivial_check(self, || {
                        self.check_type_pair(db, a.func(db), b.func(db)).or(
                            db,
                            self.constraints,
                            || self.check_type_pair(db, a.self_instance(db), b.self_instance(db)),
                        )
                    });
                };
                if a_function.name(db) != b_function.name(db) {
                    // We typically ask about `BoundMethod` disjointness when we're looking at a
                    // method call on an intersection type like `A & B`. In that case, the same
                    // method name would show up on both sides of this check. However for
                    // completeness, if we're ever comparing `BoundMethod` types with different
                    // method names, then they're clearly disjoint.
                    return self.always();
                }

                nontrivial_check(self, || {
                    if a_function != b_function
                        && a_function.has_known_decorator(db, FunctionDecorators::FINAL)
                        && b_function.has_known_decorator(db, FunctionDecorators::FINAL)
                    {
                        // If *both* methods are `@final` (and they're not literally the same
                        // definition), they must be disjoint.
                        //
                        // Note that we can't establish disjointness when only one side is `@final`,
                        // because we have to worry about cases like this:
                        //
                        // ```
                        // class A:
                        //      def f(self): ...
                        // class B:
                        //      @final
                        //      def f(self): ...
                        // # Valid in this order, though `C(A, B)` would be invalid.
                        // class C(B, A): ...
                        // ```
                        self.always()
                    } else {
                        // The names match, so `BoundMethod` disjointness depends on whether the bound
                        // self types are disjoint. Note that this can produce confusing results in the
                        // face of Liskov violations. For example:
                        // ```
                        // class A:
                        //     def f(self) -> int: ...
                        // class B:
                        //     def f(self) -> str: ...
                        // def _(x: Intersection[A, B]):
                        //     x.f()
                        // ```
                        // `class C(A, B)` could inhabit that intersection, but `int` and `str` are
                        // disjoint, so the type of `x.f()` there is going to be inferred as `Never`.
                        // That's probably not correct in practice, but the right way to address it is
                        // to emit a diagnostic on the definition of `C.f`.
                        self.check_type_pair(db, a.self_instance(db), b.self_instance(db))
                    }
                })
            }

            (Type::BoundMethod(_), other) | (other, Type::BoundMethod(_)) => {
                nontrivial_check(self, || {
                    self.check_type_pair(db, KnownClass::MethodType.to_instance(db, env), other)
                })
            }

            (Type::KnownBoundMethod(method), other) | (other, Type::KnownBoundMethod(method)) => {
                nontrivial_check(self, || {
                    self.check_type_pair(db, method.class().to_instance(db, env), other)
                })
            }

            (Type::WrapperDescriptor(_), other) | (other, Type::WrapperDescriptor(_)) => {
                nontrivial_check(self, || {
                    self.check_type_pair(
                        db,
                        KnownClass::WrapperDescriptorType.to_instance(db, env),
                        other,
                    )
                })
            }

            (Type::Callable(_) | Type::FunctionLiteral(_), Type::Callable(_))
            | (Type::Callable(_), Type::FunctionLiteral(_)) => {
                // No two callable types are ever disjoint because
                // `(*args: object, **kwargs: object) -> Never` is a subtype of all fully static
                // callable types.
                self.never()
            }

            (Type::Callable(_), Type::SpecialForm(special_form))
            | (Type::SpecialForm(special_form), Type::Callable(_)) => {
                // A callable type is disjoint from special form types, except for special forms
                // that are callable (like TypedDict and collection constructors).
                // Most special forms are type constructors/annotations (like `typing.Literal`,
                // `typing.Union`, etc.) that are subscripted, not called.
                self.when(!special_form.is_callable())
            }

            (
                Type::Callable(_) | Type::DataclassDecorator(_) | Type::DataclassTransformer(_),
                Type::NominalInstance(nominal),
            )
            | (
                Type::NominalInstance(nominal),
                Type::Callable(_) | Type::DataclassDecorator(_) | Type::DataclassTransformer(_),
            ) if self.perform_expensive_checks && nominal.class(db, env).is_final(db) => {
                nontrivial_check(self, || {
                    Type::NominalInstance(nominal)
                        .member_lookup_with_policy(
                            db,
                            env,
                            "__call__",
                            MemberLookupPolicy::NO_INSTANCE_FALLBACK,
                        )
                        .place
                        .ignore_possibly_undefined()
                        .when_none_or(db, self.constraints, |dunder_call| {
                            self.as_relation_checker(TypeRelation::Assignability)
                                .check_type_pair(
                                    db,
                                    dunder_call,
                                    Type::Callable(CallableType::unknown(db)),
                                )
                                .negate(db, self.constraints)
                        })
                })
            }

            (
                Type::Callable(_) | Type::DataclassDecorator(_) | Type::DataclassTransformer(_),
                _,
            )
            | (
                _,
                Type::Callable(_) | Type::DataclassDecorator(_) | Type::DataclassTransformer(_),
            ) => {
                // TODO: Implement disjointness for general callable type with other types
                self.never()
            }

            (Type::ModuleLiteral(..), Type::NominalInstance(instance))
            | (Type::NominalInstance(instance), Type::ModuleLiteral(..)) => {
                // Modules *can* actually be instances of `ModuleType` subclasses
                nontrivial_check(self, || {
                    self.check_type_pair(
                        db,
                        Type::NominalInstance(instance),
                        KnownClass::ModuleType.to_instance(db, env),
                    )
                })
            }

            (Type::NominalInstance(left_i), Type::NominalInstance(right_i)) => {
                nontrivial_check(self, || {
                    self.with_recursion_guard(db, left, right, || {
                        self.check_nominal_instance_pair(db, left_i, right_i)
                    })
                })
            }

            (Type::NewTypeInstance(left), Type::NewTypeInstance(right)) => {
                nontrivial_check(self, || self.check_newtype_pair(db, left, right))
            }
            (Type::NewTypeInstance(newtype), other) | (other, Type::NewTypeInstance(newtype)) => {
                nontrivial_check(self, || {
                    self.check_type_pair(db, newtype.concrete_base_type(db), other)
                })
            }

            (Type::PropertyInstance(property), other)
            | (other, Type::PropertyInstance(property)) => nontrivial_check(self, || {
                self.check_type_pair(db, property.instance_fallback(db, env), other)
            }),

            (Type::SlotDescriptor(_), other) | (other, Type::SlotDescriptor(_)) => {
                nontrivial_check(self, || {
                    self.check_type_pair(
                        db,
                        KnownClass::MemberDescriptorType.to_instance(db, env),
                        other,
                    )
                })
            }

            (Type::BoundSuper(left), Type::BoundSuper(right)) => nontrivial_check(self, || {
                self.as_equivalence_checker()
                    .check_bound_super_pair(db, left, right)
                    .negate(db, self.constraints)
            }),

            (Type::BoundSuper(_), other) | (other, Type::BoundSuper(_)) => {
                nontrivial_check(self, || {
                    self.check_type_pair(db, KnownClass::Super.to_instance(db, env), other)
                })
            }

            (Type::TypeForm(_), _) | (_, Type::TypeForm(_)) => self.never(),

            (Type::GenericAlias(_), _) | (_, Type::GenericAlias(_)) => self.always(),

            (Type::TypedDict(left_td), Type::TypedDict(right_td)) => nontrivial_check(self, || {
                self.with_recursion_guard(db, left, right, || {
                    self.check_typeddict_pair(db, left_td, right_td)
                })
            }),

            // For any type `T`, if `dict[str, Any]` is not assignable to `T`, then all `TypedDict`
            // types will always be disjoint from `T`. This doesn't cover all cases -- in fact
            // `dict` *itself* is almost always disjoint from `TypedDict` -- but it's a good
            // approximation, and some false negatives are acceptable.
            (Type::TypedDict(_), other) | (other, Type::TypedDict(_)) => {
                nontrivial_check(self, || {
                    let dict_str_any = KnownClass::Dict.to_specialized_instance(
                        db,
                        env,
                        &[KnownClass::Str.to_instance(db, env), Type::any()],
                    );

                    self.as_relation_checker(TypeRelation::Assignability)
                        .check_type_pair(db, dict_str_any, other)
                        .negate(db, self.constraints)
                })
            }
        }
    }

    fn check_property_instance_pair(
        &self,
        db: &'db dyn Db,
        left: PropertyInstanceType<'db>,
        right: PropertyInstanceType<'db>,
    ) -> ConstraintSet<'db, 'c> {
        let check_optional_methods = |left, right| match (left, right) {
            (None, None) => self.never(),
            (Some(left), Some(right)) => self.check_type_pair(db, left, right),
            (None | Some(_), None | Some(_)) => self.always(),
        };

        check_optional_methods(left.getter(db), right.getter(db)).or(db, self.constraints, || {
            check_optional_methods(left.setter(db), right.setter(db)).or(
                db,
                self.constraints,
                || check_optional_methods(left.deleter(db), right.deleter(db)),
            )
        })
    }
}

/// Union simplification usually asks about both directions of a pair. Share the
/// operands, but keep the answers lazy and independent, including during cycles.
#[salsa::interned(debug, heap_size=ruff_memory_usage::heap_size)]
struct RedundancyPair<'db> {
    #[returns(copy)]
    program: Program<'db>,
    #[returns(copy)]
    first: Type<'db>,
    #[returns(copy)]
    second: Type<'db>,
}

#[salsa::tracked]
impl<'db> RedundancyPair<'db> {
    #[salsa::tracked(
        returns(copy),
        cycle_initial=redundancy_cycle_initial,
        cycle_fn=redundancy_cycle_recover,
        heap_size=ruff_memory_usage::heap_size,
    )]
    fn first_redundant_with_second(self, db: &'db dyn Db) -> bool {
        self.check(db, self.first(db), self.second(db))
    }

    #[salsa::tracked(
        returns(copy),
        cycle_initial=redundancy_cycle_initial,
        cycle_fn=redundancy_cycle_recover,
        heap_size=ruff_memory_usage::heap_size,
    )]
    fn second_redundant_with_first(self, db: &'db dyn Db) -> bool {
        self.check(db, self.second(db), self.first(db))
    }

    fn check(self, db: &'db dyn Db, source: Type<'db>, target: Type<'db>) -> bool {
        let env = ProgramEnvironment::from_program(self.program(db));
        source
            .has_relation_to(
                db,
                &env,
                target,
                ConstraintSetBuilder::new().unlimited(),
                TypeVarSet::None,
                TypeRelation::Redundancy { pure: false },
            )
            .is_always_satisfied(db, &env, TypeVarSet::None)
    }
}

fn redundancy_cycle_initial(
    _db: &dyn Db,
    _id: salsa::Id,
    _previous: Option<&bool>,
    _pair: RedundancyPair<'_>,
) -> bool {
    true
}

// Comparing inferred signatures can depend on the union being simplified. Preserve
// failed redundancy checks during a cycle so changes to that union cannot make the
// comparison alternate between true and false. Keeping an extra alternative is safe.
#[expect(
    clippy::trivially_copy_pass_by_ref,
    reason = "Salsa passes the previous value by reference"
)]
fn redundancy_cycle_recover(
    _db: &dyn Db,
    _cycle: &salsa::Cycle,
    previous: &bool,
    current: bool,
    _pair: RedundancyPair<'_>,
) -> bool {
    *previous && current
}
