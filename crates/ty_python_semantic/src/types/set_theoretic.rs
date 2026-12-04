use crate::ProgramEnvironment;
use itertools::{Either, Itertools};
use rustc_hash::FxHashSet;
use smallvec::SmallVec;

use std::convert::Infallible;
use std::sync::Arc;

use crate::place::{
    DefinedPlace, Definedness, Place, PlaceAndQualifiers, Provenance, PublicTypePolicy, TypeOrigin,
};
use crate::types::class::KnownClass;
use crate::types::enums::EnumComplement;
use crate::types::{
    ApplyTypeMappingVisitor, InstanceProjection, LiteralValueType, PromotionKind, PromotionMode,
    RecursiveTypeNormalizer, Type, TypeContext, TypeMapping, TypePair, TypeQualifiers,
};
use crate::types::{TypeVarBoundOrConstraints, visitor};
use crate::{Db, FxOrderSet, Program};

pub(crate) mod builder;
mod generic_gradual_intersections;

pub(crate) use builder::{IntersectionBuilder, UnionBuilder};

#[salsa::interned(debug, heap_size=ruff_memory_usage::heap_size)]
pub struct UnionType<'db> {
    /// The union type includes values in any of these types.
    #[returns(deref)]
    pub elements: Box<[Type<'db>]>,
    /// Whether the value pointed to by this type is recursively defined.
    /// If `Yes`, union literal widening is performed early.
    #[returns(copy)]
    pub(crate) recursively_defined: RecursivelyDefined,
}

// For wide unions, memoizing whole inputs and indexing members in the builder
// can avoid a quadratic number of pairwise comparisons.
const WIDE_UNION: usize = 8;

/// The cache key for union normalization. Order matters for both display and widening.
#[salsa::interned(heap_size=ruff_memory_usage::heap_size)]
struct OrderedUnionInput<'db> {
    #[returns(copy)]
    program: Program<'db>,
    #[returns(deref)]
    elements: Box<[Type<'db>]>,
    #[returns(copy)]
    unpack_aliases: bool,
    #[returns(copy)]
    recursively_defined: RecursivelyDefined,
}

impl<'db> OrderedUnionInput<'db> {
    fn normalize(self, db: &'db dyn Db) -> Type<'db> {
        // A provisional redundancy check can drop a union member on one iteration and retain it
        // on the next. Build the union in the caller when normalization participates in a cycle.
        self.try_normalize(db).unwrap_or_else(|| self.build(db))
    }

    #[expect(
        clippy::unnecessary_wraps,
        reason = "Salsa supplies None while the normalization query is resolving a cycle"
    )]
    fn try_normalize(self, db: &'db dyn Db) -> Option<Type<'db>> {
        #[salsa::tracked(returns(copy), cycle_result=|_, _, _| None, heap_size=ruff_memory_usage::heap_size)]
        fn normalized<'db>(db: &'db dyn Db, input: OrderedUnionInput<'db>) -> Option<Type<'db>> {
            Some(input.build(db))
        }

        normalized(db, self)
    }

    fn build(self, db: &'db dyn Db) -> Type<'db> {
        let env = ProgramEnvironment::from_program(self.program(db));
        let mut builder = UnionBuilder::new(db, &env).unpack_aliases(self.unpack_aliases(db));
        let mut elements = self.elements(db);
        if elements.len() > WIDE_UNION && !self.recursively_defined(db).is_yes() {
            // A chain of dictionary merges often adds just one new member at each step.
            // Clear the lowest set bit to reuse a shorter input while bounding recursion
            // on a cache miss (e.g. 39 -> 38 -> 36 -> 32).
            let (prefix, suffix) = elements.split_at(elements.len() & (elements.len() - 1));

            // Iterating a large tuple can repeat the same few types thousands of times.
            // Avoid interning overlapping copies of those inputs. Each prefix owns its
            // entire slice, even when all the prefixes simplify to the same type.
            let distinct_nominals = {
                let mut seen = FxHashSet::default();
                prefix
                    .iter()
                    .all(|ty| ty.is_nominal_instance() && seen.insert(ty))
            };
            if distinct_nominals && builder.try_add_nominal_prefix(prefix) {
                elements = suffix;
            }
        }
        for &ty in elements {
            builder.add_in_place(ty);
        }
        builder
            .or_recursively_defined(self.recursively_defined(db))
            .build()
    }

    fn from_slice(db: &'db dyn Db, program: Program<'db>, elements: &[Type<'db>]) -> Self {
        Self::new(db, program, elements, true, RecursivelyDefined::No)
    }

    /// Narrowing a literal union often produces the same members with `Never` in
    /// different positions. Give those inputs the same key.
    fn from_wide_elements(
        db: &'db dyn Db,
        program: Program<'db>,
        mut elements: Vec<Type<'db>>,
    ) -> Self {
        if elements
            .iter()
            .all(|ty| *ty == Type::Never || ty.is_builtin_literal_or_bool(db))
        {
            elements.retain(|ty| *ty != Type::Never);
            if elements.len() >= WIDE_UNION {
                // Use the same key as reading the union from a single binding. When the
                // members are already in normalized order, the key and the result share
                // their storage. Only the builder can decide whether to merge or widen them.
                let element = match elements.iter().copied().all_equal_value() {
                    Ok(single) => single,
                    Err(_) => Type::Union(UnionType::new(
                        db,
                        elements.into_boxed_slice(),
                        RecursivelyDefined::No,
                    )),
                };
                return Self::from_slice(db, program, &[element]);
            }
        }

        Self::new(
            db,
            program,
            elements.into_boxed_slice(),
            true,
            RecursivelyDefined::No,
        )
    }
}

pub(crate) fn walk_union<'db, V: visitor::TypeVisitor<'db> + ?Sized>(
    db: &'db dyn Db,
    union: UnionType<'db>,
    visitor: &V,
) {
    for element in union.elements(db) {
        visitor.visit_type(db, *element);
    }
}

// The Salsa heap is tracked separately.
impl get_size2::GetSize for UnionType<'_> {}

#[salsa::tracked]
impl<'db> UnionType<'db> {
    /// Create a union from a list of elements
    /// (which may be eagerly simplified into a different variant of [`Type`] altogether).
    ///
    /// For performance reasons, consider using [`UnionType::from_two_elements`] if
    /// the union is constructed from exactly two elements.
    pub fn from_elements<I, T>(
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        elements: I,
    ) -> Type<'db>
    where
        I: IntoIterator<Item = T>,
        T: Into<Type<'db>>,
    {
        let mut iter_elements = elements.into_iter();
        if iter_elements.size_hint().0 >= WIDE_UNION {
            let elements = iter_elements.map(Into::into).collect();
            return OrderedUnionInput::from_wide_elements(db, env.program(db), elements)
                .normalize(db);
        }

        if let Some(first) = iter_elements.next() {
            if let Some(second) = iter_elements.next() {
                let mut builder = UnionBuilder::new(db, env);
                builder.add_in_place(first.into());
                builder.add_in_place(second.into());
                for element in iter_elements {
                    builder.add_in_place(element.into());
                }
                builder.build()
            } else {
                first.into()
            }
        } else {
            Type::Never
        }
    }

    /// Normalize the types of a place across bindings, declarations, or narrowing alternatives.
    pub(crate) fn normalize_place_types(
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        types: &[Type<'db>],
    ) -> Type<'db> {
        // Most reads see one binding. The builder still needs to expand aliases,
        // normalize literals and unions, and turn `Top[Divergent]` into plain `object`.
        if let [ty] = types
            && !matches!(
                ty,
                Type::Union(_) | Type::TypeAlias(_) | Type::LiteralValue(_) | Type::Divergent(_)
            )
        {
            ty.assert_not_recursive_var();
            return *ty;
        }

        // Successive reads often merge the same few bindings. Even two inputs can
        // require quadratic work if one is a wide union. Bound the key size so a
        // series of conditional assignments doesn't retain a growing list at each use.
        if types.len() <= WIDE_UNION
            && types.iter().any(
                |ty| matches!(ty, Type::Union(union) if union.elements(db).len() >= WIDE_UNION),
            )
        {
            return OrderedUnionInput::from_slice(db, env.program(db), types).normalize(db);
        }

        let mut builder = UnionBuilder::new(db, env);
        for &ty in types {
            builder.add_in_place(ty);
        }
        builder.build()
    }

    /// Create a union type `A | B` from two elements `A` and `B`.
    pub fn from_two_elements(
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        a: Type<'db>,
        b: Type<'db>,
    ) -> Type<'db> {
        #[salsa::tracked(
            returns(copy),
            cycle_initial=|_, id, _, _| Type::divergent(id),
            cycle_fn=|db, cycle, previous: &Type<'db>, result: Type<'db>, types: TypePair<'db>| {
                result.cycle_normalized(db, &ProgramEnvironment::from_program(types.program(db)), *previous, cycle)
            },
            heap_size=ruff_memory_usage::heap_size
        )]
        fn union_from_two_elements<'db>(db: &'db dyn Db, types: TypePair<'db>) -> Type<'db> {
            let env = ProgramEnvironment::from_program(types.program(db));
            UnionBuilder::new(db, &env)
                .add(types.first(db))
                .add(types.second(db))
                .build()
        }

        union_from_two_elements(db, TypePair::new(db, env.program(db), a, b))
    }

    /// Normalize a pair without unpacking aliases. Repeated annotations often share the
    /// same operand types even when their enclosing function signatures differ.
    pub(crate) fn from_two_elements_leave_aliases(
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        left: Type<'db>,
        right: Type<'db>,
    ) -> Type<'db> {
        OrderedUnionInput::new(
            db,
            env.program(db),
            [left, right].as_slice(),
            false,
            RecursivelyDefined::No,
        )
        .normalize(db)
    }

    /// Create a union from a list of elements without unpacking type aliases.
    pub(crate) fn from_elements_leave_aliases<I, T>(
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        elements: I,
    ) -> Type<'db>
    where
        I: IntoIterator<Item = T>,
        T: Into<Type<'db>>,
    {
        Self::normalize_leave_aliases(
            db,
            env,
            elements.into_iter().map(Into::into),
            RecursivelyDefined::No,
        )
    }

    fn normalize_leave_aliases(
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        elements: impl Iterator<Item = Type<'db>>,
        recursively_defined: RecursivelyDefined,
    ) -> Type<'db> {
        let mut elements = elements.peekable();
        let (min, max) = elements.size_hint();
        // Iterating a homogeneous tuple can supply one element that is itself a wide union.
        // Normalizing it still compares the members of that union against each other.
        if min >= WIDE_UNION
            || (max == Some(1)
                && matches!(elements.peek(), Some(Type::Union(union)) if union.elements(db).len() >= WIDE_UNION))
        {
            let elements = elements.collect::<Box<[_]>>();
            return OrderedUnionInput::new(
                db,
                env.program(db),
                elements,
                false,
                recursively_defined,
            )
            .normalize(db);
        }
        let mut builder = UnionBuilder::new(db, env).unpack_aliases(false);
        for element in elements {
            builder.add_in_place(element);
        }
        builder.or_recursively_defined(recursively_defined).build()
    }

    /// Repeated matches can reuse an intersection before it distributes over a wide
    /// literal union. Only cache it if the constraint removes a value. Otherwise a
    /// tuple pattern can retain an intersection for every subject and alternative.
    pub(super) fn should_cache_literal_intersection(
        self,
        db: &'db dyn Db,
        constraint: Type<'db>,
    ) -> bool {
        let Type::Intersection(exclusions) = constraint else {
            return false;
        };
        let elements = self.elements(db);
        if elements.len() < WIDE_UNION
            || !elements.iter().all(|ty| ty.is_builtin_literal_or_bool(db))
        {
            return false;
        }

        // Compare values independently of promotion and recursion flags. The equality
        // constraint for `0` also excludes `False`, which can narrow a `bool` member.
        let contains_value = |literal: LiteralValueType<'db>| {
            elements.iter().any(|ty| {
                ty.as_literal_value_kind() == Some(literal.kind())
                    || (literal.is_bool() && ty.is_bool(db))
            })
        };
        exclusions
            .iter_negative(db)
            .filter_map(Type::as_literal_value)
            .any(contains_value)
    }

    /// Returns `true` if the union contains exactly the provided type as a member.
    ///
    /// Note that this method constructs and Salsa-memoizes an index for large unions to avoid
    /// repeated linear scans.
    pub(super) fn contains_member(self, db: &'db dyn Db, ty: Type<'db>) -> bool {
        #[salsa::tracked(returns(ref), heap_size=ruff_memory_usage::heap_size)]
        fn element_set<'db>(db: &'db dyn Db, union: UnionType<'db>) -> FxHashSet<Type<'db>> {
            union.elements(db).iter().copied().collect()
        }

        let elements = self.elements(db);
        if elements.len() >= WIDE_UNION {
            element_set(db, self).contains(&ty)
        } else {
            elements.contains(&ty)
        }
    }

    /// Returns `true` if any direct element of this union is a type alias.
    pub(crate) fn has_aliases(self, db: &'db dyn Db) -> bool {
        self.elements(db).iter().copied().any(Type::is_alias_like)
    }

    /// Recursively expands aliases that expose top-level union elements.
    ///
    /// Aliases nested inside non-union elements remain part of those elements.
    pub(crate) fn expand_aliases(
        self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
    ) -> Type<'db> {
        // Relation checks expand the same target union for many different source types.
        self.cached_expand_aliases(db, env.program(db))
    }

    #[salsa::tracked(
        returns(copy),
        cycle_initial=|_, id, _, _, _| Type::divergent(id),
        cycle_fn=|db, cycle, previous: &Type<'db>, result: Type<'db>, _, program| {
            result.cycle_normalized(db, &ProgramEnvironment::from_program(program), *previous, cycle)
        },
        heap_size=ruff_memory_usage::heap_size
    )]
    fn cached_expand_aliases(self, db: &'db dyn Db, program: Program<'db>) -> Type<'db> {
        let env = &ProgramEnvironment::from_program(program);
        // Expose both alias forms without expanding aliases inside containers during reduction.
        let mut builder = UnionBuilder::new(db, env).unpack_aliases(false);
        self.for_each_expanded_element(db, |ty| builder.add_in_place(ty));
        builder.build()
    }

    /// Visit the alternatives exposed by top-level aliases in the order they appear in the union.
    /// Callers that only need a property of each alternative can skip comparing
    /// the alternatives for redundancy and interning a new union.
    pub(super) fn for_each_expanded_element(
        self,
        db: &'db dyn Db,
        mut visit: impl FnMut(Type<'db>),
    ) {
        let mut pending = vec![Type::Union(self)];
        let mut seen = FxHashSet::default();
        while let Some(element) = pending.pop() {
            if !seen.insert(element) {
                continue;
            }
            match element.resolve_type_alias(db) {
                Type::Union(union) => pending.extend(union.elements(db).iter().rev().copied()),
                resolved => visit(resolved),
            }
        }
    }

    pub(crate) fn from_elements_cycle_recovery<I, T>(
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        elements: I,
    ) -> Type<'db>
    where
        I: IntoIterator<Item = T>,
        T: Into<Type<'db>>,
    {
        let mut builder = UnionBuilder::new(db, env).cycle_recovery(true);
        for element in elements {
            builder.add_in_place(element.into());
        }
        builder.build()
    }

    /// Widen tuple unions that acquire new lengths between successive cycle results.
    ///
    /// Normalizing an existing union during cycle recovery does not imply that its tuple lengths
    /// are growing. Compare the results of successive iterations so stable, finite unions keep
    /// their shapes, including unions nested in a collection's type arguments.
    pub(crate) fn widen_growing_tuples(
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        previous: Type<'db>,
        current: Type<'db>,
    ) -> Option<Type<'db>> {
        if previous == current {
            return None;
        }
        let previous_types = match &previous {
            Type::Union(union) => union.elements(db),
            ty => std::slice::from_ref(ty),
        };
        let current_types = match &current {
            Type::Union(union) => union.elements(db),
            ty => std::slice::from_ref(ty),
        };
        let previous_lengths: Vec<_> = previous_types
            .iter()
            .filter_map(|ty| ty.exact_tuple_instance_spec(db).map(|tuple| tuple.len()))
            .collect();
        if previous_lengths.is_empty()
            || !current_types.iter().any(|ty| {
                ty.exact_tuple_instance_spec(db)
                    .is_some_and(|tuple| !previous_lengths.contains(&tuple.len()))
            })
        {
            return None;
        }

        // Recovery cannot perform relation queries, including when combining tuple elements.
        // Mark those elements recursive so growing literal unions also widen promptly.
        let mut elements = UnionBuilder::new(db, env)
            .cycle_recovery(true)
            .or_recursively_defined(RecursivelyDefined::Yes);
        let mut result = UnionBuilder::new(db, env)
            .cycle_recovery(true)
            .or_recursively_defined(current.as_union().map_or(RecursivelyDefined::No, |union| {
                union.recursively_defined(db)
            }));
        // During the first cycle iterations, the caller can discard previous alternatives.
        // Retain their tuple elements for widening without restoring unrelated alternatives.
        for ty in current_types {
            if ty.exact_tuple_instance_spec(db).is_none() {
                result.add_in_place(*ty);
            }
        }
        for ty in previous_types.iter().chain(current_types) {
            if let Some(tuple) = ty.exact_tuple_instance_spec(db) {
                for element in tuple.iter_element_types(db) {
                    elements.add_in_place(element);
                }
            }
        }
        let element_type = match elements.build() {
            // `tuple[Never, ...]` normalizes to the empty tuple, which does not contain
            // fixed-length types like `tuple[Never]`. Preserve a static upper bound.
            Type::Never => Type::object(),
            element_type => element_type,
        };
        Some(
            result
                .add(Type::homogeneous_tuple(db, env, element_type))
                .build(),
        )
    }

    /// A fallible version of [`UnionType::from_elements`].
    ///
    /// If all items in `elements` are `Some()`, the result of unioning all elements is returned.
    /// As soon as a `None` element in the iterable is encountered,
    /// the function short-circuits and returns `None`.
    pub(crate) fn try_from_elements<I, T>(
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        elements: I,
    ) -> Option<Type<'db>>
    where
        I: IntoIterator<Item = Option<T>>,
        T: Into<Type<'db>>,
    {
        let mut builder = UnionBuilder::new(db, env);
        for element in elements {
            builder.add_in_place(element?.into());
        }
        Some(builder.build())
    }

    /// Map the union's elements, preserving open bodies during structural substitutions.
    pub(super) fn apply_type_mapping_impl<'a>(
        self,
        db: &'db dyn Db,
        type_mapping: &TypeMapping<'a, 'db>,
        tcx: TypeContext<'db>,
        visitor: &ApplyTypeMappingVisitor<'_, 'db>,
    ) -> Type<'db> {
        let map = |ty: &Type<'db>| ty.apply_type_mapping_impl(db, type_mapping, tcx, visitor);
        if !type_mapping.can_preserve_set_structure() {
            return self.map_leave_aliases(db, visitor.env, map);
        }
        let (mapped, expanded) = visitor.track_alias_expansion(|| {
            self.map_changed_elements(db, map)
                .map(|mapped| mapped.collect::<Box<[_]>>())
        });
        let Some(mapped) = mapped else {
            return Type::Union(self);
        };
        let recursive = self.recursively_defined(db);
        if expanded {
            Self::normalize_leave_aliases(db, visitor.env, mapped.into_iter(), recursive)
        } else {
            Type::Union(Self::new(db, mapped, recursive))
        }
    }

    /// Apply a transformation function to all elements of the union,
    /// and create a new union from the resulting set of types.
    pub(crate) fn map(
        self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        mut transform_fn: impl FnMut(&Type<'db>) -> Type<'db>,
    ) -> Type<'db> {
        let Ok(mapped) = self.try_map_impl(db, env, |element| {
            Ok::<_, Infallible>(transform_fn(element))
        });
        mapped
    }

    /// A version of [`UnionType::map`] that does not unpack type aliases.
    pub(super) fn map_leave_aliases(
        self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        transform_fn: impl FnMut(&Type<'db>) -> Type<'db>,
    ) -> Type<'db> {
        let Some(mapped) = self.map_changed_elements(db, transform_fn) else {
            return Type::Union(self);
        };
        Self::normalize_leave_aliases(db, env, mapped, self.recursively_defined(db))
    }

    /// Return the mapped elements only if at least one element changed.
    fn map_changed_elements(
        self,
        db: &'db dyn Db,
        map: impl FnMut(&Type<'db>) -> Type<'db>,
    ) -> Option<impl Iterator<Item = Type<'db>>> {
        let elements = self.elements(db);
        let mut mapped = elements.iter().map(map);
        let (i, changed) = mapped
            .by_ref()
            .enumerate()
            .find(|(i, ty)| *ty != elements[*i])?;
        Some(elements[..i].iter().copied().chain([changed]).chain(mapped))
    }

    /// A fallible version of [`UnionType::map`].
    ///
    /// For each element in `self`, `transform_fn` is called on that element.
    /// If `transform_fn` returns `Some()` for all elements in `self`,
    /// the result of unioning all transformed elements is returned.
    /// As soon as `transform_fn` returns `None` for an element, however,
    /// the function short-circuits and returns `None`.
    pub(crate) fn try_map(
        self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        mut transform_fn: impl FnMut(&Type<'db>) -> Option<Type<'db>>,
    ) -> Option<Type<'db>> {
        self.try_map_impl(db, env, |element| transform_fn(element).ok_or(()))
            .ok()
    }

    fn try_map_impl<E>(
        self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        mut transform_fn: impl FnMut(&Type<'db>) -> Result<Type<'db>, E>,
    ) -> Result<Type<'db>, E> {
        let elements = self.elements(db);
        let mut iter = elements.iter().enumerate();
        while let Some((i, ty)) = iter.next() {
            let new_ty = transform_fn(ty)?;
            // The builder unpacks `TypeAlias` nodes but preserves structural recursive types.
            if &new_ty != ty || matches!(new_ty, Type::TypeAlias(_)) {
                let mut builder = UnionBuilder::new(db, env);
                for prev in &elements[..i] {
                    builder.add_in_place(*prev);
                }
                builder.add_in_place(new_ty);
                for (_, element) in iter {
                    builder.add_in_place(transform_fn(element)?);
                }
                return Ok(builder
                    .or_recursively_defined(self.recursively_defined(db))
                    .build());
            }
        }

        Ok(Type::Union(self))
    }

    pub(crate) fn to_instance(
        self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
    ) -> Option<InstanceProjection<Type<'db>>> {
        let mut is_exact = true;
        let instance = self.try_map(db, env, |element| {
            let projection = element.to_instance(db, env)?;
            is_exact &= projection.is_exact();
            Some(projection.into_inner())
        })?;
        Some(InstanceProjection::new(instance, is_exact))
    }

    /// Returns a shared fully static supertype for a union of literal-value types.
    ///
    /// The returned type is broader than the literal types themselves. For example, the
    /// supertype for `Literal["a"] | Literal["b"]` is `LiteralString`.
    pub(crate) fn common_literal_supertype(
        self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
    ) -> Option<Type<'db>> {
        // Do not use `Type::literal_fallback_instance` here: it also falls back from function
        // literals to `FunctionType`. Since `FunctionType.__call__` is gradual, it can be
        // assignable to a callable that the function literal's precise signature is not.
        // Literal values have fully static supertypes, so a successful relation check for the
        // supertype proves the relation for every literal in the union.
        let supertype = |element: &Type<'db>| match element {
            Type::LiteralValue(literal) if literal.is_string() => Some(Type::literal_string()),
            Type::LiteralValue(literal) => Some(literal.fallback_instance(db, env)),
            _ => None,
        };

        let mut elements = self.elements(db).iter();
        let shared_supertype = supertype(elements.next()?)?;
        elements.try_fold(shared_supertype, |shared_supertype, element| {
            let next = supertype(element)?;
            (next == shared_supertype).then_some(shared_supertype)
        })
    }

    pub(crate) fn filter(self, db: &'db dyn Db, f: impl FnMut(&Type<'db>) -> bool) -> Type<'db> {
        let current = self.elements(db);
        let new: Box<[Type<'db>]> = current.iter().copied().filter(f).collect();
        match &*new {
            [] => Type::Never,
            [single] => *single,
            _ if new.len() == current.len() => Type::Union(self),
            _ => Type::Union(UnionType::new(db, new, self.recursively_defined(db))),
        }
    }

    /// Filter individual alternatives inside aliases before simplifying the union. For example,
    /// combining all the literals of an enum first would lose each member's distinct `name`.
    pub(super) fn filter_expanding_aliases(
        self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        mut keep: impl FnMut(&Type<'db>) -> bool,
    ) -> Type<'db> {
        if !self.has_aliases(db) {
            return self.filter(db, keep);
        }

        let mut retained = Vec::new();
        let mut removed = false;
        self.for_each_expanded_element(db, |element| {
            if keep(&element) {
                retained.push(element);
            } else {
                removed = true;
            }
        });

        // `keep` accepted every alternative, including the direct members that weren't
        // aliases. Return the original union so callers can tell that nothing narrowed.
        if !removed {
            return Type::Union(self);
        }

        OrderedUnionInput::new(
            db,
            env.program(db),
            retained.into_boxed_slice(),
            false,
            self.recursively_defined(db),
        )
        .normalize(db)
    }

    pub(crate) fn map_with_boundness(
        self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        mut transform_fn: impl FnMut(&Type<'db>) -> Place<'db>,
    ) -> Place<'db> {
        self.map_with_boundness_and_qualifiers(db, env, |ty| transform_fn(ty).into())
            .place
    }

    pub(crate) fn map_with_boundness_and_qualifiers(
        self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        mut transform_fn: impl FnMut(&Type<'db>) -> PlaceAndQualifiers<'db>,
    ) -> PlaceAndQualifiers<'db> {
        let mut builder = UnionBuilder::new(db, env);
        let mut qualifiers = TypeQualifiers::empty();

        let mut all_unbound = true;
        let mut possibly_unbound = false;
        let mut origin = TypeOrigin::Declared;
        let mut provenance = Provenance::Unknown;
        for ty in self.elements(db) {
            let PlaceAndQualifiers {
                place: ty_member,
                qualifiers: new_qualifiers,
            } = transform_fn(ty);
            qualifiers |= new_qualifiers;
            match ty_member {
                Place::Undefined => {
                    possibly_unbound = true;
                }
                Place::Defined(DefinedPlace {
                    ty: ty_member,
                    origin: member_origin,
                    definedness: member_boundness,
                    provenance: member_provenance,
                    ..
                }) => {
                    origin = origin.merge(member_origin);
                    if member_boundness == Definedness::PossiblyUndefined {
                        possibly_unbound = true;
                    }
                    provenance = provenance.or(member_provenance);

                    all_unbound = false;
                    builder.add_in_place(ty_member);
                }
            }
        }
        PlaceAndQualifiers {
            place: if all_unbound {
                Place::Undefined
            } else {
                Place::Defined(DefinedPlace {
                    ty: builder
                        .or_recursively_defined(self.recursively_defined(db))
                        .build(),
                    origin,
                    definedness: if possibly_unbound {
                        Definedness::PossiblyUndefined
                    } else {
                        Definedness::AlwaysDefined
                    },
                    public_type_policy: PublicTypePolicy::Raw,
                    provenance,
                })
            },
            qualifiers,
        }
    }

    pub(super) fn normalize_recursive(
        self,
        db: &'db dyn Db,
        normalizer: &mut RecursiveTypeNormalizer<'_, 'db>,
        nested: bool,
    ) -> Option<Type<'db>> {
        let env = normalizer.env;
        let mut builder = UnionBuilder::new(db, env)
            .unpack_aliases(false)
            .cycle_recovery(true)
            .or_recursively_defined(self.recursively_defined(db));
        let elements = self.elements(db);
        // During cycle recovery the builder only deduplicates nominal instances.
        // A structural substitution can leave duplicates, so check for those too.
        let mut unchanged = elements.len() >= WIDE_UNION && {
            let mut seen = FxHashSet::default();
            elements
                .iter()
                .all(|ty| ty.is_nominal_instance() && seen.insert(*ty))
        };
        let mut empty = true;
        for (index, ty) in elements.iter().enumerate() {
            let normalized = if nested {
                // list[T | Divergent] => list[Divergent]
                let ty = ty.normalize_recursive(db, normalizer, nested)?;
                if normalizer.matches_marker(ty) {
                    return Some(ty);
                }
                ty
            } else {
                // `Divergent` in a union type does not mean true divergence, so we skip it if not nested.
                // e.g. T | Divergent == T | (T | (T | (T | ...))) == T
                if normalizer.matches_marker(*ty) {
                    builder = builder.or_recursively_defined(RecursivelyDefined::Yes);
                    continue;
                }
                ty.normalize_recursive(db, normalizer, nested)
                    .unwrap_or_else(|| normalizer.marker())
            };
            if unchanged {
                if normalized == *ty {
                    continue;
                }
                for previous in &elements[..index] {
                    builder.add_in_place(*previous);
                }
                unchanged = false;
            }
            builder.add_in_place(normalized);
            empty = false;
        }
        if unchanged {
            return Some(Type::Union(self));
        }
        if empty {
            builder.add_in_place(normalizer.marker());
        }
        Some(builder.build())
    }

    /// Identify some specific unions of known classes, currently the ones that `float` and
    /// `complex` expand into in type position.
    pub(crate) fn known(self, db: &'db dyn Db) -> Option<KnownUnion> {
        let mut has_int = false;
        let mut has_float = false;
        let mut has_complex = false;
        for element in self.elements(db) {
            match element.as_nominal_instance()?.known_class(db)? {
                KnownClass::Int => has_int = true,
                KnownClass::Float => has_float = true,
                KnownClass::Complex => has_complex = true,
                _ => return None,
            }
        }
        match (has_int, has_float, has_complex) {
            (true, true, false) => Some(KnownUnion::Float),
            (true, true, true) => Some(KnownUnion::Complex),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, get_size2::GetSize, salsa::SalsaValue)]
pub(crate) enum KnownUnion {
    Float,   // `int | float`
    Complex, // `int | float | complex`
}

impl KnownUnion {
    /// Returns the class whose annotation denotes this numeric-tower union.
    pub(crate) const fn annotation_class(self) -> KnownClass {
        match self {
            Self::Float => KnownClass::Float,
            Self::Complex => KnownClass::Complex,
        }
    }

    /// Returns whether this union contains exact instances of `class`.
    pub(crate) const fn contains(self, class: KnownClass) -> bool {
        match self {
            Self::Float => matches!(class, KnownClass::Int | KnownClass::Float),
            Self::Complex => matches!(
                class,
                KnownClass::Int | KnownClass::Float | KnownClass::Complex
            ),
        }
    }

    /// Returns the normalized union for this program's numeric classes.
    #[expect(
        clippy::unnecessary_wraps,
        reason = "Salsa supplies None when the union participates in a cycle"
    )]
    pub(crate) fn to_type<'db>(self, db: &'db dyn Db, env: &ProgramEnvironment<'db>) -> Type<'db> {
        // Promotion can request the same union for every element of a collection. As with other
        // unions, normalize in the caller if a built-in class is still being resolved in a cycle.
        #[salsa::tracked(returns(copy), cycle_result=|_, _, _, _| None, heap_size=ruff_memory_usage::heap_size)]
        fn numeric_union<'db>(
            db: &'db dyn Db,
            program: Program<'db>,
            union: KnownUnion,
        ) -> Option<Type<'db>> {
            Some(union.build(db, &ProgramEnvironment::from_program(program)))
        }

        numeric_union(db, env.program(db), self).unwrap_or_else(|| self.build(db, env))
    }

    fn build<'db>(self, db: &'db dyn Db, env: &ProgramEnvironment<'db>) -> Type<'db> {
        match self {
            KnownUnion::Float => UnionType::from_two_elements(
                db,
                env,
                KnownClass::Int.to_instance(db, env),
                KnownClass::Float.to_instance(db, env),
            ),
            KnownUnion::Complex => UnionType::from_elements(
                db,
                env,
                [
                    KnownClass::Int.to_instance(db, env),
                    KnownClass::Float.to_instance(db, env),
                    KnownClass::Complex.to_instance(db, env),
                ],
            ),
        }
    }
}

#[salsa::interned(debug, heap_size=ruff_memory_usage::heap_size)]
pub struct IntersectionType<'db> {
    /// The intersection type includes only values in all of these types.
    #[returns(ref)]
    pub(crate) positive: FxOrderSet<Type<'db>>,

    /// The intersection type does not include any value in any of these types.
    ///
    /// Negation types aren't expressible in annotations, and are most likely to arise from type
    /// narrowing along with intersections (e.g. `if not isinstance(...)`), so we represent them
    /// directly in intersections rather than as a separate type.
    #[returns(ref)]
    pub(crate) negative: NegativeIntersectionElements<'db>,
}

/// The negative elements of an intersection, with the same ordering and equality as
/// `FxOrderSet<Type<'db>>`. We avoid allocating for the common case of a single exclusion.
///
/// Removal can leave a `Multiple` set with zero or one element. Since the allocation
/// has already happened, we don't convert it back to `Empty` or `Single`.
#[derive(Debug, Clone, get_size2::GetSize, Default, salsa::SalsaValue)]
pub enum NegativeIntersectionElements<'db> {
    #[default]
    Empty,
    Single(Type<'db>),
    /// Keep a flat set until another intersection extends it. Cloning the `Arc` lets
    /// that intersection reuse the entire prefix when it starts a new chunk.
    Multiple(Arc<FxOrderSet<Type<'db>>>),
    /// Successive comparisons like `x == "a" or x == "b" or ...` add one exclusion at
    /// a time. Each prefix is interned, so share unchanged chunks across intersections.
    /// The first chunk can have any size. The rest have decreasing power-of-two sizes.
    Shared(Vec<Arc<FxOrderSet<Type<'db>>>>),
}

impl<'db> NegativeIntersectionElements<'db> {
    const MIN_SHARED_LEN: usize = 16;

    pub(crate) fn iter(&self) -> NegativeIntersectionElementsIterator<'_, 'db> {
        match self {
            Self::Empty => NegativeIntersectionElementsIterator::EmptyOrOne(None),
            Self::Single(ty) => NegativeIntersectionElementsIterator::EmptyOrOne(Some(ty)),
            Self::Multiple(set) => NegativeIntersectionElementsIterator::Multiple {
                current: set.iter(),
                remaining: std::slice::Iter::default(),
            },
            Self::Shared(chunks) => NegativeIntersectionElementsIterator::Multiple {
                current: ordermap::set::Iter::default(),
                remaining: chunks.iter(),
            },
        }
    }

    fn len(&self) -> usize {
        match self {
            Self::Empty => 0,
            Self::Single(_) => 1,
            Self::Multiple(set) => set.len(),
            Self::Shared(chunks) => chunks.iter().map(|chunk| chunk.len()).sum(),
        }
    }

    pub(crate) fn contains(&self, ty: &Type<'db>) -> bool {
        match self {
            Self::Empty => false,
            Self::Single(existing) => existing == ty,
            Self::Multiple(set) => set.contains(ty),
            Self::Shared(chunks) => chunks.iter().any(|chunk| chunk.contains(ty)),
        }
    }

    /// Compare exclusions without regard to their order.
    fn set_eq(&self, other: &Self) -> bool {
        self.len() == other.len() && self.iter().all(|ty| other.contains(ty))
    }

    /// If all exclusions are built-in literals, test membership by value.
    ///
    /// A single guard can apply the same exclusions to many bindings. Reuse the
    /// existing set by looking up each value with the combinations of promotion
    /// and recursion flags present in the set. Usually there is only one.
    fn builtin_literal_membership(&self) -> Option<impl Fn(LiteralValueType<'db>) -> bool> {
        let mut combinations = SmallVec::<[_; 4]>::new();
        for ty in self {
            let literal = ty.as_literal_value()?;
            if !literal.is_concrete_builtin() {
                return None;
            }
            let flags = literal.flags();
            if !combinations.contains(&flags) {
                combinations.push(flags);
            }
        }
        Some(move |literal: LiteralValueType<'db>| {
            combinations
                .iter()
                .any(|&flags| self.contains(&Type::LiteralValue(literal.with_flags(flags))))
        })
    }

    pub(crate) fn is_empty(&self) -> bool {
        match self {
            Self::Empty => true,
            Self::Multiple(set) => set.is_empty(),
            Self::Single(_) | Self::Shared(_) => false,
        }
    }

    /// Insert the type and return whether it was newly added.
    pub(crate) fn insert(&mut self, ty: Type<'db>) -> bool {
        match self {
            Self::Empty => {
                *self = Self::Single(ty);
                true
            }
            Self::Single(existing) => {
                if ty != *existing {
                    *self = Self::Multiple(Arc::new(FxOrderSet::from_iter([*existing, ty])));
                    true
                } else {
                    false
                }
            }
            Self::Multiple(set) => {
                if let Some(set) = Arc::get_mut(set) {
                    return set.insert(ty);
                }
                if set.contains(&ty) {
                    return false;
                }

                // Only split a large set when extending a prefix another intersection
                // still uses. Small sets are cheap enough to copy in full.
                if set.len() < Self::MIN_SHARED_LEN {
                    return Arc::make_mut(set).insert(ty);
                }
                *self = Self::Shared(vec![Arc::clone(set), Arc::new(FxOrderSet::from_iter([ty]))]);
                true
            }
            Self::Shared(_) if self.contains(&ty) => false,
            Self::Shared(chunks) => {
                // Merge equally sized neighbors as in binary addition. For example, appending
                // to [16, 4, 2, 1] gives [16, 8] and shares the first chunk. Across n successive
                // prefixes we retain O(n log n) elements, since each is copied at most once
                // per level. Membership checks probe at most O(log n) sets.
                let mut size = 1;
                let mut keep = chunks.len();
                while keep > 0 && chunks[keep - 1].len() == size {
                    size *= 2;
                    keep -= 1;
                }
                let mut merged = FxOrderSet::default();
                merged.reserve_exact(size);
                for chunk in chunks.drain(keep..) {
                    merged.extend(chunk.iter().copied());
                }
                merged.insert(ty);
                chunks.push(Arc::new(merged));
                true
            }
        }
    }

    fn shrink_to_fit(&mut self) {
        match self {
            Self::Empty | Self::Single(_) => {}
            Self::Multiple(set) => {
                if let Some(set) = Arc::get_mut(set) {
                    set.shrink_to_fit();
                }
            }
            Self::Shared(chunks) => chunks.shrink_to_fit(),
        }
    }

    /// Remove `ty` if present, replacing it with the last element.
    fn swap_remove(&mut self, ty: &Type<'db>) -> bool {
        let index = match self {
            Self::Multiple(set) => set.get_index_of(ty),
            _ => self.iter().position(|element| element == ty),
        };
        index.is_some_and(|index| self.swap_remove_index(index).is_some())
    }

    /// Remove the element at `index` from the collection.
    ///
    /// Replace the removed element with the last one, as in [`Self::swap_remove`].
    fn swap_remove_index(&mut self, index: usize) -> Option<Type<'db>> {
        match self {
            Self::Single(ty) if index == 0 => {
                let ty = *ty;
                *self = Self::Empty;
                Some(ty)
            }
            Self::Empty | Self::Single(_) => None,
            Self::Multiple(set) => Arc::make_mut(set).swap_remove_index(index),
            Self::Shared(_) => {
                // Flatten once so subsequent removals during simplification are cheap.
                let mut set: FxOrderSet<_> = self.iter().copied().collect();
                let removed = set.swap_remove_index(index);
                *self = Self::Multiple(Arc::new(set));
                removed
            }
        }
    }

    /// Remove the elements at the given indices, supplied in increasing order.
    #[inline]
    fn swap_remove_indices(&mut self, indices: &[usize]) {
        if indices.is_empty() {
            return;
        }
        if indices.len() == self.len() {
            // A new positive literal often makes every previous exclusion redundant.
            // Avoid copying shared chunks just to discard all of their elements.
            *self = Self::Empty;
        } else {
            for &index in indices.iter().rev() {
                self.swap_remove_index(index);
            }
        }
    }
}

impl<'a, 'db> IntoIterator for &'a NegativeIntersectionElements<'db> {
    type Item = &'a Type<'db>;
    type IntoIter = NegativeIntersectionElementsIterator<'a, 'db>;

    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}

impl PartialEq for NegativeIntersectionElements<'_> {
    fn eq(&self, other: &Self) -> bool {
        // Most intersections have at most one exclusion. Compare those directly.
        // Different representations can still contain the same ordered elements.
        match (self, other) {
            (Self::Empty, Self::Empty) => true,
            (Self::Single(a), Self::Single(b)) => a == b,
            (Self::Multiple(a), Self::Multiple(b)) => a == b,
            _ => self.len() == other.len() && self.iter().eq(other),
        }
    }
}

impl Eq for NegativeIntersectionElements<'_> {}

impl std::hash::Hash for NegativeIntersectionElements<'_> {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        // Hash the length followed by the elements, regardless of representation.
        match self {
            Self::Empty => 0_usize.hash(state),
            Self::Single(ty) => {
                1_usize.hash(state);
                ty.hash(state);
            }
            Self::Multiple(_) | Self::Shared(_) => {
                self.len().hash(state);
                for value in self {
                    value.hash(state);
                }
            }
        }
    }
}

#[derive(Debug)]
pub enum NegativeIntersectionElementsIterator<'a, 'db> {
    EmptyOrOne(Option<&'a Type<'db>>),
    Multiple {
        current: ordermap::set::Iter<'a, Type<'db>>,
        remaining: std::slice::Iter<'a, Arc<FxOrderSet<Type<'db>>>>,
    },
}

impl<'a, 'db> Iterator for NegativeIntersectionElementsIterator<'a, 'db> {
    type Item = &'a Type<'db>;

    #[inline]
    fn next(&mut self) -> Option<Self::Item> {
        match self {
            Self::EmptyOrOne(opt) => opt.take(),
            Self::Multiple { current, remaining } => loop {
                if let Some(ty) = current.next() {
                    return Some(ty);
                }
                *current = remaining.next()?.iter();
            },
        }
    }
}

impl std::iter::FusedIterator for NegativeIntersectionElementsIterator<'_, '_> {}

// The Salsa heap is tracked separately.
impl get_size2::GetSize for IntersectionType<'_> {}

pub(crate) fn walk_intersection_type<'db, V: visitor::TypeVisitor<'db> + ?Sized>(
    db: &'db dyn Db,
    intersection: IntersectionType<'db>,
    visitor: &V,
) {
    for element in intersection.positive(db) {
        visitor.visit_type(db, *element);
    }
    for element in intersection.negative(db) {
        visitor.visit_type(db, *element);
    }
}

#[salsa::tracked]
impl<'db> IntersectionType<'db> {
    /// Return the same positives and all but the last chunk of exclusions.
    ///
    /// Returns `None` if there is no nonempty chunk prefix or if interning the
    /// prefix would leave as many or more chunks as the original intersection.
    fn shared_prefix(self, db: &'db dyn Db) -> Option<Self> {
        let NegativeIntersectionElements::Shared(chunks) = self.negative(db) else {
            return None;
        };
        let (_, prefix) = chunks.split_last()?;
        let negative = match prefix {
            [] => return None,
            [first] => NegativeIntersectionElements::Multiple(Arc::clone(first)),
            _ => NegativeIntersectionElements::Shared(prefix.to_vec()),
        };
        let prefix = Self::new(db, self.positive(db).clone(), negative);

        // Interning can return the same elements with different chunk boundaries.
        // Require fewer chunks at each step to keep recursion logarithmic.
        if let NegativeIntersectionElements::Shared(other) = prefix.negative(db)
            && other.len() >= chunks.len()
        {
            return None;
        }
        Some(prefix)
    }

    /// Returns whether a direct positive or negative element is a type alias.
    pub(crate) fn has_aliases(self, db: &'db dyn Db) -> bool {
        self.positive(db)
            .iter()
            .chain(self.negative(db))
            .copied()
            .any(Type::is_alias_like)
    }

    /// Normalize direct aliases without expanding aliases nested inside containers.
    pub(crate) fn expand_aliases(
        self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
    ) -> Type<'db> {
        let mut builder = IntersectionBuilder::new(db, env);
        for positive in self.positive(db) {
            builder.add_positive_in_place(positive.resolve_type_alias(db));
        }
        for negative in self.negative(db) {
            builder.add_negative_in_place(negative.resolve_type_alias(db));
        }
        builder.build()
    }

    /// Return the literal if this intersection consists of a dynamic type and a literal,
    /// as in `Any & Literal["a"]`.
    fn gradual_literal(self, db: &'db dyn Db) -> Option<LiteralValueType<'db>> {
        match self.iter_positive(db).collect_tuple()? {
            (Type::Dynamic(_), Type::LiteralValue(literal))
            | (Type::LiteralValue(literal), Type::Dynamic(_))
                if self.negative(db).is_empty() =>
            {
                Some(literal)
            }
            _ => None,
        }
    }

    /// Return the compact enum-complement view of this intersection, if it has one.
    pub(crate) fn enum_complement(
        self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
    ) -> Option<EnumComplement<'db>> {
        EnumComplement::from_intersection_parts(db, env, self.positive(db), self.negative(db))
    }

    /// Return the exact finite alternatives represented by this intersection, if available.
    pub fn finite_alternatives(
        self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
    ) -> Option<Vec<Type<'db>>> {
        self.enum_complement(db, env)
            .map(|complement| complement.remaining_literal_types(db, env))
    }

    /// Return the exact finite alternative union represented by this intersection, if available.
    pub(crate) fn finite_alternative_union(
        self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
    ) -> Option<Type<'db>> {
        Some(
            self.enum_complement(db, env)?
                .remaining_literal_union(db, env),
        )
    }

    /// Return the finite alternatives only if they remain concise enough for display.
    pub(crate) fn finite_alternatives_for_display(
        self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        max_literals: usize,
    ) -> Option<Vec<Type<'db>>> {
        self.enum_complement(db, env)?
            .remaining_literal_types_for_display(db, env, max_literals)
    }

    /// Create an intersection type `E1 & E2 & ... & En` from a list of (positive) elements.
    ///
    /// For performance reasons, consider using [`IntersectionType::from_two_elements`] if
    /// the intersection is constructed from exactly two elements.
    pub(crate) fn from_elements<I, T>(
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        elements: I,
    ) -> Type<'db>
    where
        I: IntoIterator<Item = T>,
        T: Into<Type<'db>>,
    {
        let mut elements_iter = elements.into_iter();

        if let Some(first) = elements_iter.next() {
            if let Some(second) = elements_iter.next() {
                let mut builder = IntersectionBuilder::new(db, env)
                    .positive_elements([first.into(), second.into()]);
                for element in elements_iter {
                    builder.add_positive_in_place(element.into());
                }
                builder.build()
            } else {
                first.into()
            }
        } else {
            Type::object()
        }
    }

    /// Create an intersection type `E1 & E2 & ... & En` from a list of (positive) elements, while
    /// ensuring that we only expand an intersection of unions within a limited budget.
    ///
    /// Our `Type` representation is in DNF, which means that the size of an intersection of unions
    /// grows as the product of all of the union sizes. [`from_elements`][Self::from_elements] will
    /// blindly calculate that full expansion. This method detects when we exceed a fixed budget of
    /// work, and if so, returns `None`. (Redundant terms do not count toward the budget.)
    ///
    /// Like [`from_elements`][Self::from_elements], a successful result is exact.
    pub(crate) fn bounded_from_elements<I, T>(
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        elements: I,
    ) -> Option<Type<'db>>
    where
        I: IntoIterator<Item = T>,
        I::IntoIter: Clone,
        Type<'db>: From<T>,
    {
        IntersectionBuilder::bounded_from_elements(db, env, elements)
    }

    /// Create an intersection type `A & B` from two elements `A` and `B`.
    pub(crate) fn from_two_elements(
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        a: Type<'db>,
        b: Type<'db>,
    ) -> Type<'db> {
        #[salsa::tracked(
            returns(copy),
            cycle_initial=|_, id, _, _| Type::divergent(id),
            cycle_fn=|db, cycle, previous: &Type<'db>, result: Type<'db>, types: TypePair<'db>| {
                result.cycle_normalized(db, &ProgramEnvironment::from_program(types.program(db)), *previous, cycle)
            },
            heap_size=ruff_memory_usage::heap_size
        )]
        fn intersection_from_two_elements<'db>(db: &'db dyn Db, types: TypePair<'db>) -> Type<'db> {
            let env = ProgramEnvironment::from_program(types.program(db));
            IntersectionBuilder::intersect(db, &env, types.first(db), types.second(db))
        }

        intersection_from_two_elements(db, TypePair::new(db, env.program(db), a, b))
    }

    /// Create `positive & ~negative` directly so the positive operand can prune branches
    /// while distributing the complement.
    pub(crate) fn from_positive_and_negative(
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        positive: Type<'db>,
        negative: Type<'db>,
    ) -> Type<'db> {
        #[salsa::tracked(
            returns(copy),
            cycle_initial=|_, id, _, _| Type::divergent(id),
            cycle_fn=|db, cycle, previous: &Type<'db>, result: Type<'db>, types: TypePair<'db>| {
                result.cycle_normalized(db, &ProgramEnvironment::from_program(types.program(db)), *previous, cycle)
            },
            heap_size=ruff_memory_usage::heap_size
        )]
        fn difference<'db>(db: &'db dyn Db, types: TypePair<'db>) -> Type<'db> {
            let env = ProgramEnvironment::from_program(types.program(db));
            IntersectionBuilder::new(db, &env)
                .add_positive(types.first(db))
                .add_negative(types.second(db))
                .build()
        }

        difference(db, TypePair::new(db, env.program(db), positive, negative))
    }

    pub(super) fn normalize_recursive(
        self,
        db: &'db dyn Db,
        normalizer: &mut RecursiveTypeNormalizer<'_, 'db>,
        nested: bool,
    ) -> Option<Self> {
        // Most intersections survive normalization unchanged. Keep the common case
        // of a positive and an exclusion inline and only rebuild the sets if needed.
        let positive = self.positive(db);
        let mut elements = SmallVec::<[_; 2]>::new();
        let mut changed = false;
        for &ty in positive.iter().chain(self.negative(db)) {
            let normalized = match ty.normalize_recursive(db, normalizer, nested) {
                Some(ty) => ty,
                None if nested => return None,
                None => normalizer.marker(),
            };
            changed |= normalized != ty;
            elements.push(normalized);
        }
        if !changed {
            return Some(self);
        }

        let (positives, negatives) = elements.split_at(positive.len());
        let mut positive = positives.iter().copied().collect::<FxOrderSet<_>>();
        if positive.len() < positives.len() {
            // Several elements normalized to the same type.
            positive.shrink_to_fit();
        }
        let mut negative = NegativeIntersectionElements::default();
        for &ty in negatives {
            negative.insert(ty);
        }
        negative.shrink_to_fit();
        Some(IntersectionType::new(db, positive, negative))
    }

    /// Returns an iterator over the positive elements of the intersection. If
    /// there are no positive elements, returns a single `object` type.
    pub(crate) fn positive_elements_or_object(
        self,
        db: &'db dyn Db,
    ) -> impl Iterator<Item = Type<'db>> {
        let positive = self.positive(db);
        if positive.is_empty() {
            Either::Left(std::iter::once(Type::object()))
        } else {
            Either::Right(positive.iter().copied())
        }
    }

    /// Map both signs of the intersection, preserving open bodies during structural substitutions.
    pub(super) fn apply_type_mapping_impl<'a>(
        self,
        db: &'db dyn Db,
        type_mapping: &TypeMapping<'a, 'db>,
        tcx: TypeContext<'db>,
        visitor: &ApplyTypeMappingVisitor<'_, 'db>,
    ) -> Type<'db> {
        if type_mapping.can_preserve_set_structure() {
            let ((positive, negative), expanded) = visitor.track_alias_expansion(|| {
                let positive = self
                    .positive(db)
                    .iter()
                    .map(|ty| ty.apply_type_mapping_impl(db, type_mapping, tcx, visitor))
                    .collect::<FxOrderSet<_>>();
                let mut negative = NegativeIntersectionElements::default();
                for ty in self.negative(db) {
                    negative.insert(ty.apply_type_mapping_impl(
                        db,
                        &type_mapping.flip(),
                        tcx,
                        visitor,
                    ));
                }
                (positive, negative)
            });
            if expanded {
                let mut builder = IntersectionBuilder::new(db, visitor.env)
                    .preserve_positive_aliases(true)
                    .positive_elements(positive);
                for ty in &negative {
                    builder.add_negative_in_place(*ty);
                }
                return builder.build();
            }
            Type::Intersection(IntersectionType::new(db, positive, negative))
        } else {
            let mut builder =
                IntersectionBuilder::new(db, visitor.env).preserve_positive_aliases(true);
            for positive in self.positive(db) {
                builder.add_positive_in_place(positive.apply_type_mapping_impl(
                    db,
                    type_mapping,
                    tcx,
                    visitor,
                ));
            }
            // Regular promotion should remove negative contributions from intersections,
            // so we don't preserve them here when regular promotion is enabled.
            if !matches!(
                type_mapping,
                TypeMapping::Promote(PromotionMode::On, PromotionKind::Regular)
            ) {
                for negative in self.negative(db) {
                    builder.add_negative_in_place(negative.apply_type_mapping_impl(
                        db,
                        &type_mapping.flip(),
                        tcx,
                        visitor,
                    ));
                }
            }
            builder.build()
        }
    }

    /// Map a type transformation over all positive elements of the intersection. Leave the
    /// negative elements unchanged.
    pub(crate) fn map_positive(
        self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        mut transform_fn: impl FnMut(&Type<'db>) -> Type<'db>,
    ) -> Type<'db> {
        let mut builder = IntersectionBuilder::new(db, env);
        for ty in self.positive(db) {
            builder.add_positive_in_place(transform_fn(ty));
        }
        for ty in self.negative(db) {
            builder.add_negative_in_place(*ty);
        }
        builder.build()
    }

    /// Filter-map the positive members and intersect the results. Return `None` if no members
    /// map successfully or the intersection exceeds the expansion budget.
    pub(crate) fn bounded_filter_map_positive(
        self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        transform_fn: impl FnMut(Type<'db>) -> Option<Type<'db>>,
    ) -> Option<Type<'db>> {
        let mapped: SmallVec<[_; 1]> = self.iter_positive(db).filter_map(transform_fn).collect();
        if mapped.is_empty() {
            return None;
        }
        Self::bounded_from_elements(db, env, mapped.iter().copied())
    }

    /// Compute the `__class__` type for class-backed protocols and `TypedDict` instances,
    /// whose runtime classes differ from their internal meta-types.
    ///
    /// Negative instance constraints are not transferred: an object not satisfying `P` does not
    /// imply that other instances of its class cannot satisfy `P`.
    pub(crate) fn try_dunder_class(
        self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
    ) -> Option<Type<'db>> {
        if !self.iter_positive(db).any(|positive| {
            matches!(
                positive,
                Type::ProtocolInstance(protocol) if protocol.class_origin(db).is_some()
            ) || positive.is_typed_dict()
        }) {
            return None;
        }

        let mut builder = IntersectionBuilder::new(db, env);
        for positive in self.iter_positive(db) {
            builder.add_positive_in_place(positive.dunder_class(db, env));
        }
        Some(builder.build())
    }

    pub(crate) fn map_with_boundness(
        self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        mut transform_fn: impl FnMut(&Type<'db>) -> Place<'db>,
    ) -> Place<'db> {
        self.map_with_boundness_and_qualifiers(db, env, |ty| transform_fn(ty).into())
            .place
    }

    pub(crate) fn map_with_boundness_and_qualifiers(
        self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        mut transform_fn: impl FnMut(&Type<'db>) -> PlaceAndQualifiers<'db>,
    ) -> PlaceAndQualifiers<'db> {
        let mut builder = IntersectionBuilder::new(db, env);
        let mut qualifiers = TypeQualifiers::empty();

        let mut all_unbound = true;
        let mut any_definitely_bound = false;
        let mut origin = TypeOrigin::Declared;
        let mut provenance = Provenance::Unknown;
        for ty in self.positive_elements_or_object(db) {
            let PlaceAndQualifiers {
                place: member,
                qualifiers: new_qualifiers,
            } = transform_fn(&ty);
            qualifiers |= new_qualifiers;
            match member {
                Place::Undefined => {}
                Place::Defined(DefinedPlace {
                    ty: ty_member,
                    origin: member_origin,
                    definedness: member_boundness,
                    provenance: member_provenance,
                    ..
                }) => {
                    origin = origin.merge(member_origin);
                    all_unbound = false;
                    if member_boundness == Definedness::AlwaysDefined {
                        any_definitely_bound = true;
                    }
                    provenance = provenance.or(member_provenance);

                    builder.add_positive_in_place(ty_member);
                }
            }
        }

        PlaceAndQualifiers {
            place: if all_unbound {
                Place::Undefined
            } else {
                Place::Defined(DefinedPlace {
                    ty: builder.build(),
                    origin,
                    definedness: if any_definitely_bound {
                        Definedness::AlwaysDefined
                    } else {
                        Definedness::PossiblyUndefined
                    },
                    public_type_policy: PublicTypePolicy::Raw,
                    provenance,
                })
            },
            qualifiers,
        }
    }

    /// Return a version of this intersection type where any type variables in the positive elements
    /// have been replaced by their bounds or constraints, and where any newtypes in the positive elements
    /// have been replaced by their concrete base types.
    pub(crate) fn with_expanded_typevars_and_newtypes(
        self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
    ) -> Type<'db> {
        expand_intersection_typevars_and_newtypes(db, env, self.positive(db), self.negative(db))
    }

    pub fn iter_positive(self, db: &'db dyn Db) -> impl Iterator<Item = Type<'db>> {
        self.positive(db).iter().copied()
    }

    pub(crate) fn iter_negative(self, db: &'db dyn Db) -> impl Iterator<Item = Type<'db>> {
        self.negative(db).iter().copied()
    }

    /// Project an intersection containing class-object types into the corresponding instance types.
    ///
    /// A projected positive element supplies a sound instance-space over-approximation for the
    /// whole intersection. Other positive elements can constrain class objects in a domain with no
    /// instance-space projection, so omitting them is also a sound over-approximation. Negative
    /// elements cannot be projected: a class object excluded by an exact-class negative can still
    /// have subclasses whose instances inhabit the excluded class's instance type. Without a
    /// projected positive element, we cannot tell whether the intersection contains class objects
    /// at all. The result is exact only when every positive element projects exactly and there are
    /// no negative elements.
    ///
    /// For example, Python narrowing can produce `type[Base] & ~TypeOf[Base]`:
    ///
    /// ```py
    /// class Base: ...
    /// class Child(Base): ...
    ///
    /// def make(cls: type[Base]) -> Base:
    ///     if cls is not Base:
    ///         return cls()  # `cls` can be `Child`, so this can return a `Child` instance.
    ///     return Base()
    /// ```
    ///
    /// Projecting only the positive `type[Base]` is an over-approximation, since we have no
    /// representation of an exact instance type excluding subclasses, and projecting the negative
    /// `~TypeOf[Base]` to `~Base` would incorrectly exclude `Child` instances too.
    pub(crate) fn to_instance(
        self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
    ) -> Option<InstanceProjection<Type<'db>>> {
        let mut builder = IntersectionBuilder::new(db, env);
        let mut has_projected_positive = false;
        let mut is_exact = self.negative(db).is_empty();
        for positive in self.iter_positive(db) {
            if let Some(projection) = positive.to_instance(db, env) {
                has_projected_positive = true;
                is_exact &= projection.is_exact();
                builder.add_positive_in_place(projection.into_inner());
            } else {
                is_exact = false;
            }
        }
        if !has_projected_positive {
            return None;
        }

        Some(InstanceProjection::new(builder.build(), is_exact))
    }

    pub(crate) fn has_one_element(self, db: &'db dyn Db) -> bool {
        (self.positive(db).len() + self.negative(db).len()) == 1
    }

    pub(crate) fn is_simple_negation(self, db: &'db dyn Db) -> bool {
        self.positive(db).is_empty() && self.negative(db).len() == 1
    }
}

fn expand_intersection_typevars_and_newtypes<'db>(
    db: &'db dyn Db,
    env: &ProgramEnvironment<'db>,
    positive: &FxOrderSet<Type<'db>>,
    negative: &NegativeIntersectionElements<'db>,
) -> Type<'db> {
    let mut builder = IntersectionBuilder::new(db, env);
    for &element in positive {
        match element.resolve_type_alias(db) {
            Type::TypeVar(tvar) => match tvar.require_bound_or_constraints(db, env) {
                TypeVarBoundOrConstraints::UpperBound(bound) => {
                    builder.add_positive_in_place(bound);
                }
                TypeVarBoundOrConstraints::Constraints(constraints) => {
                    builder.add_positive_in_place(constraints.as_type(db, env));
                }
            },
            Type::NewTypeInstance(newtype) => {
                builder.add_positive_in_place(newtype.concrete_base_type(db));
            }
            _ => builder.add_positive_in_place(element),
        }
    }

    builder.add_exclusions_after_expansion(negative);

    builder.build()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, get_size2::GetSize)]
pub enum RecursivelyDefined {
    Yes,
    No,
}

impl RecursivelyDefined {
    pub(crate) const fn is_yes(self) -> bool {
        matches!(self, RecursivelyDefined::Yes)
    }

    const fn or(self, other: RecursivelyDefined) -> RecursivelyDefined {
        match (self, other) {
            (RecursivelyDefined::Yes, _) | (_, RecursivelyDefined::Yes) => RecursivelyDefined::Yes,
            _ => RecursivelyDefined::No,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{OrderedUnionInput, RecursivelyDefined, UnionBuilder, UnionType, WIDE_UNION};
    use crate::db::tests::setup_db;
    use crate::types::{KnownClass, LiteralValueType, Type};

    #[test]
    fn narrowing_and_reading_share_a_union_key() {
        let db = setup_db();
        let env = db.program_environment();
        let program = env.program(&db);
        let mut inputs = vec![KnownClass::Bool.to_instance(&db, &env)];
        inputs.extend((1..WIDE_UNION).map(|i| Type::string_literal(&db, i.to_string().as_str())));
        inputs.push(Type::Never);

        let key = OrderedUnionInput::from_wide_elements(&db, program, inputs.clone());
        inputs.rotate_right(1);
        assert!(key == OrderedUnionInput::from_wide_elements(&db, program, inputs));

        let result = key.normalize(&db);
        assert!(key == OrderedUnionInput::from_slice(&db, program, &[result]));
    }

    #[test]
    fn compact_repeated_bool_inputs() {
        let db = setup_db();
        let env = db.program_environment();
        let bool_ty = KnownClass::Bool.to_instance(&db, &env);
        let key =
            OrderedUnionInput::from_wide_elements(&db, env.program(&db), vec![bool_ty; WIDE_UNION]);
        assert_eq!(key.elements(&db), &[bool_ty]);
    }

    #[test]
    fn wide_literal_inputs_still_normalize() {
        let db = setup_db();
        let env = db.program_environment();
        let recursive =
            LiteralValueType::promotable(2_i64).with_recursively_defined(RecursivelyDefined::Yes);
        let inputs = [
            Type::int_literal(1),
            Type::string_literal(&db, "a"),
            Type::Never,
            Type::from(recursive),
            Type::bool_literal(false),
            Type::from(LiteralValueType::unpromotable(1_i64)),
            Type::string_literal(&db, "b"),
            Type::bool_literal(true),
            Type::int_literal(3),
        ];
        // The cache must preserve grouping, boolean folding, and the promotion and
        // recursion flags of the ordinary union builder.
        let expected = inputs
            .into_iter()
            .fold(UnionBuilder::new(&db, &env), UnionBuilder::add)
            .build();
        assert_eq!(UnionType::from_elements(&db, &env, inputs), expected);
    }
}
