use crate::Db;
use crate::ProgramEnvironment;
use std::cell::{Cell, RefCell};
use std::hash::Hash;

use rustc_hash::{FxBuildHasher, FxHashMap, FxHashSet};
use smallvec::SmallVec;
use ty_python_core::definition::Definition;

use crate::types::{
    BoundMethodType, BoundSuperType, BoundTypeVarIdentity, BoundTypeVarInstance, CallableType,
    ClassBase, EnumComplementType, GenericAlias, IntersectionType, KnownBoundMethodType,
    KnownInstanceType, NominalInstanceType, PropertyInstanceType, ProtocolInstanceType,
    RecursiveType, SlotDescriptorType, StaticClassLiteral, SubclassOfType, Type, TypeAliasType,
    TypeFormType, TypeGuardType, TypeIsType, TypedDictType, UnionType,
    bound_super::walk_bound_super_type,
    callable::walk_callable_type,
    class::walk_generic_alias,
    cyclic::{ActiveRecursionDetector, TypeIdentity},
    function::{FunctionType, walk_function_type},
    generics::{GenericContext, walk_specialization_types},
    instance::{walk_nominal_instance_type, walk_protocol_instance_type},
    known_instance::walk_known_instance_type,
    method::{walk_bound_method_type, walk_method_wrapper_type},
    newtype::{NewType, walk_newtype_base, walk_newtype_instance_type},
    protocol_class::{walk_protocol_instance_interface, walk_protocol_instance_member},
    set_theoretic::{walk_intersection_type, walk_union},
    signatures::Parameter,
    subclass_of::walk_subclass_of_type,
    type_alias::{walk_type_alias_arguments, walk_type_alias_type},
    type_form::walk_typeform_type,
    typed_dict::{walk_typed_dict_fields, walk_typed_dict_type},
    typevar::{
        TypeVarInstance, walk_bound_type_var_type, walk_type_var_attributes, walk_type_var_type,
    },
    walk_property_instance_type, walk_typeguard_type, walk_typeis_type,
};

/// A visitor trait that recurses into nested types.
///
/// The trait does not guard against infinite recursion out of the box,
/// but it makes it easy for implementors of the trait to do so.
/// See [`any_over_type`] for an example of how to do this.
pub(crate) trait TypeVisitor<'db> {
    fn program_environment(&self) -> &ProgramEnvironment<'db>;

    /// Should the visitor trigger inference of and visit lazily-inferred type attributes?
    fn should_visit_lazy_type_attributes(&self) -> bool;

    /// Notify the visitor that lazily-inferred type attributes were not visited.
    fn notify_skipped_lazy_type_attributes(&self) {}

    fn visit_type(&self, db: &'db dyn Db, ty: Type<'db>);

    /// Most type operations inspect a parameter's annotation and can skip its default value.
    fn visit_parameter(&self, db: &'db dyn Db, parameter: &Parameter<'db>) {
        self.visit_type(db, parameter.annotated_type());
    }

    /// Visit a type with the generic context that binds its local type parameters.
    ///
    /// Property accessors retain this context when their exposed types are extracted, without
    /// requiring visitors to inspect unrelated parameters in the accessor signature.
    fn visit_type_in_generic_context(
        &self,
        db: &'db dyn Db,
        ty: Type<'db>,
        _context: Option<GenericContext<'db>>,
    ) {
        self.visit_type(db, ty);
    }

    fn visit_union_type(&self, db: &'db dyn Db, union: UnionType<'db>) {
        walk_union(db, union, self);
    }

    fn visit_intersection_type(&self, db: &'db dyn Db, intersection: IntersectionType<'db>) {
        walk_intersection_type(db, intersection, self);
    }

    fn visit_enum_complement_type(&self, db: &'db dyn Db, complement: EnumComplementType<'db>) {
        for rest in complement.rest(db) {
            self.visit_type(db, *rest);
        }
    }

    fn visit_callable_type(&self, db: &'db dyn Db, callable: CallableType<'db>) {
        walk_callable_type(db, callable, self);
    }

    /// Visit a signature, allowing overrides to bind its local type parameters during traversal.
    fn visit_signature(&self, db: &'db dyn Db, signature: &super::Signature<'db>) {
        super::walk_signature(db, signature, self);
    }

    fn visit_property_instance_type(&self, db: &'db dyn Db, property: PropertyInstanceType<'db>) {
        walk_property_instance_type(db, property, self);
    }

    fn visit_slot_descriptor_type(&self, db: &'db dyn Db, descriptor: SlotDescriptorType<'db>) {
        self.visit_type(db, descriptor.value_type(db));
    }

    fn visit_typeis_type(&self, db: &'db dyn Db, type_is: TypeIsType<'db>) {
        walk_typeis_type(db, type_is, self);
    }

    fn visit_typeguard_type(&self, db: &'db dyn Db, type_is: TypeGuardType<'db>) {
        walk_typeguard_type(db, type_is, self);
    }

    fn visit_typeform_type(&self, db: &'db dyn Db, typeform: TypeFormType<'db>) {
        walk_typeform_type(db, typeform, self);
    }

    fn visit_subclass_of_type(&self, db: &'db dyn Db, subclass_of: SubclassOfType<'db>) {
        walk_subclass_of_type(db, subclass_of, self);
    }

    fn visit_generic_alias_type(&self, db: &'db dyn Db, alias: GenericAlias<'db>) {
        walk_generic_alias(db, alias, self);
    }

    fn visit_function_type(&self, db: &'db dyn Db, function: FunctionType<'db>) {
        walk_function_type(db, function, self);
    }

    fn visit_bound_method_type(&self, db: &'db dyn Db, method: BoundMethodType<'db>) {
        walk_bound_method_type(db, method, self);
    }

    fn visit_bound_super_type(&self, db: &'db dyn Db, bound_super: BoundSuperType<'db>) {
        walk_bound_super_type(db, bound_super, self);
    }

    fn visit_nominal_instance_type(&self, db: &'db dyn Db, nominal: NominalInstanceType<'db>) {
        walk_nominal_instance_type(db, nominal, self);
    }

    fn visit_bound_type_var_type(&self, db: &'db dyn Db, bound_typevar: BoundTypeVarInstance<'db>) {
        walk_bound_type_var_type(db, bound_typevar, self);
    }

    fn visit_type_var_type(&self, db: &'db dyn Db, typevar: TypeVarInstance<'db>) {
        walk_type_var_type(db, typevar, self);
    }

    fn visit_protocol_instance_type(&self, db: &'db dyn Db, protocol: ProtocolInstanceType<'db>) {
        walk_protocol_instance_type(db, protocol, self);
    }

    fn visit_method_wrapper_type(
        &self,
        db: &'db dyn Db,
        method_wrapper: KnownBoundMethodType<'db>,
    ) {
        walk_method_wrapper_type(db, method_wrapper, self);
    }

    fn visit_known_instance_type(&self, db: &'db dyn Db, known_instance: KnownInstanceType<'db>) {
        walk_known_instance_type(db, known_instance, self);
    }

    /// Visit an alias used as a value, such as `Box[T]` in `values = [Box[T]]`.
    /// Its specialization arguments are available without evaluating its lazy `__value__`.
    fn visit_type_alias_object(&self, db: &'db dyn Db, alias: TypeAliasType<'db>) {
        if self.should_visit_lazy_type_attributes() {
            self.visit_type_alias_type(db, alias);
        } else {
            self.notify_skipped_lazy_type_attributes();
        }
    }

    fn visit_type_alias_type(&self, db: &'db dyn Db, type_alias: TypeAliasType<'db>) {
        walk_type_alias_type(db, type_alias, self);
    }

    fn visit_typed_dict_type(&self, db: &'db dyn Db, typed_dict: TypedDictType<'db>) {
        walk_typed_dict_type(db, typed_dict, self);
    }

    fn visit_newtype_instance_type(&self, db: &'db dyn Db, newtype: NewType<'db>) {
        walk_newtype_instance_type(db, newtype, self);
    }

    fn visit_recursive_type(&self, db: &'db dyn Db, recursive: RecursiveType<'db>) {
        if self.should_visit_lazy_type_attributes() {
            self.visit_type(
                db,
                recursive.unfold(db, self.program_environment()).into_type(),
            );
        } else {
            self.notify_skipped_lazy_type_attributes();
        }
    }
}

/// Enumeration of types that may contain other types, such as unions, intersections, and generics.
#[derive(Debug, Clone, Copy, Hash, PartialEq, Eq, salsa::SalsaValue)]
pub(super) enum NonAtomicType<'db> {
    Union(UnionType<'db>),
    Intersection(IntersectionType<'db>),
    EnumComplement(EnumComplementType<'db>),
    FunctionLiteral(FunctionType<'db>),
    BoundMethod(BoundMethodType<'db>),
    BoundSuper(BoundSuperType<'db>),
    MethodWrapper(KnownBoundMethodType<'db>),
    Callable(CallableType<'db>),
    GenericAlias(GenericAlias<'db>),
    KnownInstance(KnownInstanceType<'db>),
    SubclassOf(SubclassOfType<'db>),
    NominalInstance(NominalInstanceType<'db>),
    PropertyInstance(PropertyInstanceType<'db>),
    SlotDescriptor(SlotDescriptorType<'db>),
    TypeIs(TypeIsType<'db>),
    TypeGuard(TypeGuardType<'db>),
    TypeForm(TypeFormType<'db>),
    TypeVar(BoundTypeVarInstance<'db>),
    ProtocolInstance(ProtocolInstanceType<'db>),
    TypedDict(TypedDictType<'db>),
    TypeAlias(TypeAliasType<'db>),
    Recursive(super::RecursiveType<'db>),
    NewTypeInstance(NewType<'db>),
}

pub(super) enum TypeKind<'db> {
    Atomic,
    NonAtomic(NonAtomicType<'db>),
}

impl<'db> From<Type<'db>> for TypeKind<'db> {
    fn from(ty: Type<'db>) -> Self {
        match ty {
            Type::RecursiveVar(_) => {
                unreachable!("semantic operation on an unbound recursive variable")
            }
            Type::AlwaysFalsy
            | Type::AlwaysTruthy
            | Type::Never
            | Type::LiteralValue(_)
            | Type::DataclassDecorator(_)
            | Type::DataclassTransformer(_)
            | Type::WrapperDescriptor(_)
            | Type::ModuleLiteral(_)
            | Type::ClassLiteral(_)
            | Type::SpecialForm(_)
            | Type::Divergent(_)
            | Type::Dynamic(_) => TypeKind::Atomic,

            // Non-atomic types
            Type::FunctionLiteral(function) => {
                TypeKind::NonAtomic(NonAtomicType::FunctionLiteral(function))
            }
            Type::Intersection(intersection) => {
                TypeKind::NonAtomic(NonAtomicType::Intersection(intersection))
            }
            Type::EnumComplement(complement) => {
                TypeKind::NonAtomic(NonAtomicType::EnumComplement(complement))
            }
            Type::Union(union) => TypeKind::NonAtomic(NonAtomicType::Union(union)),
            Type::BoundMethod(method) => TypeKind::NonAtomic(NonAtomicType::BoundMethod(method)),
            Type::BoundSuper(bound_super) => {
                TypeKind::NonAtomic(NonAtomicType::BoundSuper(bound_super))
            }
            Type::KnownBoundMethod(method_wrapper) => {
                TypeKind::NonAtomic(NonAtomicType::MethodWrapper(method_wrapper))
            }
            Type::Callable(callable) => TypeKind::NonAtomic(NonAtomicType::Callable(callable)),
            Type::GenericAlias(alias) => TypeKind::NonAtomic(NonAtomicType::GenericAlias(alias)),
            Type::KnownInstance(known_instance) => {
                TypeKind::NonAtomic(NonAtomicType::KnownInstance(known_instance))
            }
            Type::SubclassOf(subclass_of) => {
                TypeKind::NonAtomic(NonAtomicType::SubclassOf(subclass_of))
            }
            Type::NominalInstance(nominal) => {
                TypeKind::NonAtomic(NonAtomicType::NominalInstance(nominal))
            }
            Type::ProtocolInstance(protocol) => {
                TypeKind::NonAtomic(NonAtomicType::ProtocolInstance(protocol))
            }
            Type::PropertyInstance(property) => {
                TypeKind::NonAtomic(NonAtomicType::PropertyInstance(property))
            }
            Type::SlotDescriptor(descriptor) => {
                TypeKind::NonAtomic(NonAtomicType::SlotDescriptor(descriptor))
            }
            Type::TypeVar(bound_typevar) => {
                TypeKind::NonAtomic(NonAtomicType::TypeVar(bound_typevar))
            }
            Type::TypeIs(type_is) => TypeKind::NonAtomic(NonAtomicType::TypeIs(type_is)),
            Type::TypeGuard(type_guard) => {
                TypeKind::NonAtomic(NonAtomicType::TypeGuard(type_guard))
            }
            Type::TypeForm(typeform) => TypeKind::NonAtomic(NonAtomicType::TypeForm(typeform)),
            Type::TypedDict(typed_dict) => {
                TypeKind::NonAtomic(NonAtomicType::TypedDict(typed_dict))
            }
            Type::TypeAlias(alias) => TypeKind::NonAtomic(NonAtomicType::TypeAlias(alias)),
            Type::Recursive(recursive) => TypeKind::NonAtomic(NonAtomicType::Recursive(recursive)),
            Type::NewTypeInstance(newtype) => {
                TypeKind::NonAtomic(NonAtomicType::NewTypeInstance(newtype))
            }
        }
    }
}

pub(super) fn walk_non_atomic_type<'db, V: TypeVisitor<'db> + ?Sized>(
    db: &'db dyn Db,
    non_atomic_type: NonAtomicType<'db>,
    visitor: &V,
) {
    match non_atomic_type {
        NonAtomicType::FunctionLiteral(function) => {
            visitor.visit_function_type(db, function);
        }
        NonAtomicType::Intersection(intersection) => {
            visitor.visit_intersection_type(db, intersection);
        }
        NonAtomicType::EnumComplement(complement) => {
            visitor.visit_enum_complement_type(db, complement);
        }
        NonAtomicType::Union(union) => visitor.visit_union_type(db, union),
        NonAtomicType::BoundMethod(method) => {
            visitor.visit_bound_method_type(db, method);
        }
        NonAtomicType::BoundSuper(bound_super) => {
            visitor.visit_bound_super_type(db, bound_super);
        }
        NonAtomicType::MethodWrapper(method_wrapper) => {
            visitor.visit_method_wrapper_type(db, method_wrapper);
        }
        NonAtomicType::Callable(callable) => {
            visitor.visit_callable_type(db, callable);
        }
        NonAtomicType::GenericAlias(alias) => {
            visitor.visit_generic_alias_type(db, alias);
        }
        NonAtomicType::KnownInstance(known_instance) => {
            visitor.visit_known_instance_type(db, known_instance);
        }
        NonAtomicType::SubclassOf(subclass_of) => {
            visitor.visit_subclass_of_type(db, subclass_of);
        }
        NonAtomicType::NominalInstance(nominal) => {
            visitor.visit_nominal_instance_type(db, nominal);
        }
        NonAtomicType::PropertyInstance(property) => {
            visitor.visit_property_instance_type(db, property);
        }
        NonAtomicType::SlotDescriptor(descriptor) => {
            visitor.visit_slot_descriptor_type(db, descriptor);
        }
        NonAtomicType::TypeIs(type_is) => visitor.visit_typeis_type(db, type_is),
        NonAtomicType::TypeGuard(type_guard) => {
            visitor.visit_typeguard_type(db, type_guard);
        }
        NonAtomicType::TypeForm(typeform) => {
            visitor.visit_typeform_type(db, typeform);
        }
        NonAtomicType::TypeVar(bound_typevar) => {
            visitor.visit_bound_type_var_type(db, bound_typevar);
        }
        NonAtomicType::ProtocolInstance(protocol) => {
            visitor.visit_protocol_instance_type(db, protocol);
        }
        NonAtomicType::TypedDict(typed_dict) => {
            visitor.visit_typed_dict_type(db, typed_dict);
        }
        NonAtomicType::TypeAlias(alias) => {
            visitor.visit_type_alias_type(db, alias);
        }
        NonAtomicType::Recursive(recursive) => {
            visitor.visit_recursive_type(db, recursive);
        }
        NonAtomicType::NewTypeInstance(newtype) => {
            visitor.visit_newtype_instance_type(db, newtype);
        }
    }
}

pub(crate) fn walk_type_with_recursion_guard<'db>(
    db: &'db dyn Db,
    ty: Type<'db>,
    visitor: &impl TypeVisitor<'db>,
    recursion_guard: &TypeCollector<'db>,
) {
    // An ordinary nominal instance visits only its class. Class literals have no children,
    // and generic aliases have their own recursion guard. Exact tuples visit their elements
    // directly, so they still need the guard on the instance.
    if let Type::NominalInstance(instance) = ty
        && !instance.is_exact_tuple()
    {
        visitor.visit_nominal_instance_type(db, instance);
        return;
    }

    match TypeKind::from(ty) {
        TypeKind::Atomic => {}
        TypeKind::NonAtomic(non_atomic_type) => {
            if recursion_guard.type_was_already_seen(ty) {
                // If we have already seen this type, we can skip it.
                return;
            }
            walk_non_atomic_type(db, non_atomic_type, visitor);
        }
    }
}

/// Bound the work spent inspecting nested types and expanding recursive specializations.
///
/// An exact repeat adds no information, so callers skip those first. Another specialization of
/// the same definition can expose new types, as when `P[str]` refers to `P[int]`.
///
/// These limits can also stop a finite search. For example, in `Items[tuple[Items[int], ...]]`
/// every inner application revisits the active outer alias. Callers must account for incomplete
/// traversal when they reach a limit.
#[derive(Default)]
pub(super) struct RecursiveTypeGuard<'db> {
    depth: Cell<usize>,
    active: RefCell<FxHashMap<Definition<'db>, usize>>,
}

impl<'db> RecursiveTypeGuard<'db> {
    pub(super) fn remaining(&self, definition: Definition<'db>) -> Option<usize> {
        self.active.borrow().get(&definition).copied()
    }

    pub(super) fn depth(&self) -> usize {
        self.depth.get()
    }

    /// Even one step between recursive references can contain arbitrarily many containers.
    pub(super) fn within_depth_limit(&self, visit: impl FnOnce()) -> bool {
        const MAX_DEPTH: usize = 64;

        let depth = self.depth.get();
        if depth == MAX_DEPTH {
            return false;
        }
        self.depth.set(depth + 1);
        visit();
        self.depth.set(depth);
        true
    }

    /// A single recursive step can multiply the size of an argument. Bound the stored types
    /// first. If an argument contains aliases, also bound the work of expanding them, as in
    /// `P[N[N[T]]]` where `type N[T] = T | list[T] | dict[str, T]`.
    fn arguments_exceed_limit(
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        ty: Type<'db>,
    ) -> bool {
        const MAX_ARGUMENT_SIZE: usize = 64;

        let count = Cell::new(0);
        let over_limit = |_| {
            count.set(count.get() + 1);
            count.get() > MAX_ARGUMENT_SIZE
        };
        let has_alias = Cell::new(false);
        if any_over_type_including_alias_arguments(db, env, ty, |nested| {
            if nested != ty && matches!(nested, Type::TypeAlias(_) | Type::Recursive(_)) {
                has_alias.set(true);
            }
            over_limit(nested)
        }) {
            return true;
        }
        if !has_alias.get() {
            return false;
        }

        // For an alias that we are about to expand, inspect only its arguments. Expanding the
        // alias itself here would encounter the very cycle that this guard is meant to bound.
        count.set(0);
        // An exact cycle can still be fully static. Skip the back-edge and keep counting
        // other branches, including any aliases that follow the cycle in the same argument.
        let too_large =
            |argument| search_alias_values(db, env, argument, AliasCycle::Skip, over_limit);
        let specialization = match ty {
            Type::TypeAlias(alias) => alias.specialization(db),
            Type::Recursive(recursive) => recursive.arguments(db),
            _ => return too_large(ty),
        };
        specialization.is_some_and(|s| s.types(db).iter().copied().any(too_large))
    }

    pub(super) fn visit(
        &self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        definition: Definition<'db>,
        ty: Type<'db>,
        on_limit: impl FnOnce(usize),
        visit: impl FnOnce(),
    ) {
        // Share a limit across branches of the same expansion to bound permutations. Independent
        // uses of the definition start fresh.
        const MAX_REVISITS: usize = 64;

        if let Some(remaining) = self.remaining(definition) {
            if remaining == 0 {
                return on_limit(remaining);
            }

            if Self::arguments_exceed_limit(db, env, ty) {
                return on_limit(remaining);
            }
            self.active.borrow_mut().insert(definition, remaining - 1);
            visit();
        } else {
            self.active.borrow_mut().insert(definition, MAX_REVISITS);
            visit();
            self.active.borrow_mut().remove(&definition);
        }
    }
}

#[derive(Default, Debug)]
pub(crate) struct TypeCollector<'db>(RefCell<CollectedTypes<'db>>);

impl<'db> TypeCollector<'db> {
    fn type_was_already_seen(&self, ty: Type<'db>) -> bool {
        !self.0.borrow_mut().insert(ty)
    }
}

// Most guarded walks are shallow; avoid allocating a hash table until linear search is costly.
type CollectedTypes<'db> = SmallSet<Type<'db>, 8>;

/// A set optimized for values that usually contain only a few distinct elements.
#[derive(Debug)]
enum SmallSet<T, const INLINE_CAPACITY: usize> {
    Inline(SmallVec<[T; INLINE_CAPACITY]>),
    Spilled(FxHashSet<T>),
}

impl<T, const INLINE_CAPACITY: usize> Default for SmallSet<T, INLINE_CAPACITY> {
    fn default() -> Self {
        Self::Inline(SmallVec::new())
    }
}

impl<T, const INLINE_CAPACITY: usize> SmallSet<T, INLINE_CAPACITY> {
    #[inline]
    fn insert(&mut self, value: T) -> bool
    where
        T: Hash + Eq,
    {
        match self {
            Self::Inline(inline) => {
                if inline.contains(&value) {
                    return false;
                }

                if inline.len() < INLINE_CAPACITY {
                    inline.push(value);
                    return true;
                }

                *self = Self::Spilled(Self::spill(inline, value));
                true
            }
            Self::Spilled(set) => set.insert(value),
        }
    }

    #[cold]
    fn spill(inline: &mut SmallVec<[T; INLINE_CAPACITY]>, value: T) -> FxHashSet<T>
    where
        T: Hash + Eq,
    {
        let mut set = FxHashSet::with_capacity_and_hasher(inline.len() + 1, FxBuildHasher);
        set.extend(inline.drain(..));
        let inserted = set.insert(value);
        debug_assert!(inserted);
        set
    }

    #[cfg(test)]
    const fn is_spilled(&self) -> bool {
        matches!(self, Self::Spilled(_))
    }
}

/// Whether a type contains a dynamic type matching the requested filter.
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub(super) enum DynamicContent {
    /// The type was fully inspected and contains no matching dynamic type.
    Absent,
    /// The type contains a matching dynamic type.
    Present,
    /// The search could not prove absence, or found inconsistent bounds for a cast.
    Indeterminate,
}

impl DynamicContent {
    pub(super) const fn is_absent(self) -> bool {
        matches!(self, Self::Absent)
    }
}

type CastTypeVars<'db> = RefCell<FxHashMap<BoundTypeVarIdentity<'db>, BoundTypeVarInstance<'db>>>;

#[derive(Clone, Copy)]
pub(super) enum DynamicContentMode<'a, 'db> {
    All,
    /// Inspect the exposed protocol interface, recording whether an alias can hide class arguments.
    Pattern(&'a Cell<bool>),
    /// Include inherited arguments when a class-local alias may capture them.
    PatternWithClassArguments,
    /// Ignore explicit `Any`, but require each type variable to retain its bounds across the cast.
    RedundantCast(Option<&'a CastTypeVars<'db>>),
    /// Inspect type requirements affected by materialization.
    Materialization,
}

/// Determine whether `ty` contains any dynamic type.
pub(super) fn dynamic_content<'db>(
    db: &'db dyn Db,
    env: &ProgramEnvironment<'db>,
    ty: Type<'db>,
) -> DynamicContent {
    dynamic_content_impl(db, env, ty, DynamicContentMode::All)
}

/// A protocol parameter used only by a constructor does not affect pattern matching. Inspect the
/// specialized members first. A class-local alias in a member can still refer to the declaring
/// class's parameters in its lazy body. In that case, also check the arguments of inherited bases.
pub(super) fn is_static_pattern_element<'db>(
    db: &'db dyn Db,
    env: &ProgramEnvironment<'db>,
    ty: Type<'db>,
) -> bool {
    let class_alias = Cell::new(false);
    dynamic_content_impl(db, env, ty, DynamicContentMode::Pattern(&class_alias)).is_absent()
        && (!class_alias.get()
            || dynamic_content_impl(db, env, ty, DynamicContentMode::PatternWithClassArguments)
                .is_absent())
}

/// A cast can be removed if the types are equivalent and the cast preserves type information.
///
/// Type-variable bounds and constraints are included. A bound of `Unknown` prevents a redundant-cast
/// diagnostic even when the source and target types are considered equivalent.
///
/// Follow recursive specializations until an exact type repeats. If the search reaches the
/// limit in [`RecursiveTypeGuard`], the result is indeterminate.
///
/// ```python
/// class Exact[T](Protocol):
///     next: Exact[T]
///
/// class Growing[T](Protocol):
///     next: Growing[list[T]]
/// ```
///
/// Walking `Exact[int]` can skip its exact back-edge. Walking `Growing[int]` is indeterminate
/// because each recursive edge creates a new specialization.
pub(super) fn is_redundant_cast<'db>(
    db: &'db dyn Db,
    env: &ProgramEnvironment<'db>,
    source: Type<'db>,
    target: Type<'db>,
) -> bool {
    if !source.is_equivalent_to(db, env, target) {
        return false;
    }
    if source == target {
        return dynamic_content_impl(db, env, source, DynamicContentMode::RedundantCast(None))
            .is_absent();
    }

    let typevars = CastTypeVars::default();
    let mode = DynamicContentMode::RedundantCast(Some(&typevars));
    dynamic_content_impl(db, env, source, mode).is_absent()
        && dynamic_content_impl(db, env, target, mode).is_absent()
}

pub(super) fn dynamic_content_impl<'db>(
    db: &'db dyn Db,
    env: &ProgramEnvironment<'db>,
    ty: Type<'db>,
    mode: DynamicContentMode<'_, 'db>,
) -> DynamicContent {
    struct DynamicContentVisitor<'a, 'db> {
        env: &'a ProgramEnvironment<'db>,
        recursion_guard: TypeCollector<'db>,
        recursive: RecursiveTypeGuard<'db>,
        content: Cell<DynamicContent>,
        mode: DynamicContentMode<'a, 'db>,
    }

    impl<'db> DynamicContentVisitor<'_, 'db> {
        fn visit_definition(
            &self,
            db: &'db dyn Db,
            definition: Option<Definition<'db>>,
            ty: Type<'db>,
            visit: impl FnOnce(),
        ) {
            if !self.content.get().is_absent() {
                return;
            }
            if let Some(definition) = definition {
                // Specializing a large protocol binds a whole new interface. Keep the general
                // staticness check conservative on a changed specialization. Materialization
                // can fall back to its proof with type parameters. Casts and patterns benefit
                // from following finite changes such as swapped or reset arguments.
                if matches!(
                    self.mode,
                    DynamicContentMode::All | DynamicContentMode::Materialization
                ) && matches!(ty, Type::ProtocolInstance(_))
                    && self.recursive.remaining(definition).is_some()
                {
                    self.record(DynamicContent::Indeterminate);
                    return;
                }

                self.recursive.visit(
                    db,
                    self.env,
                    definition,
                    ty,
                    |_| self.record(DynamicContent::Indeterminate),
                    visit,
                );
            } else {
                visit();
            }
        }

        fn record(&self, content: DynamicContent) {
            debug_assert!(self.content.get().is_absent());
            debug_assert!(!content.is_absent());
            self.content.set(content);
        }
    }

    impl<'db> TypeVisitor<'db> for DynamicContentVisitor<'_, 'db> {
        fn program_environment(&self) -> &ProgramEnvironment<'db> {
            self.env
        }

        fn should_visit_lazy_type_attributes(&self) -> bool {
            false
        }

        fn visit_type(&self, db: &'db dyn Db, ty: Type<'db>) {
            if !self.content.get().is_absent() {
                return;
            }

            if matches!(self.mode, DynamicContentMode::Materialization) && ty.is_divergent() {
                self.record(DynamicContent::Indeterminate);
                return;
            }

            if ty.is_dynamic()
                && (!matches!(self.mode, DynamicContentMode::RedundantCast(_))
                    || !matches!(ty, Type::Dynamic(crate::types::DynamicType::Any)))
            {
                self.record(DynamicContent::Present);
                return;
            }

            if !self.recursive.within_depth_limit(|| {
                walk_type_with_recursion_guard(db, ty, self, &self.recursion_guard);
            }) {
                self.record(DynamicContent::Indeterminate);
            }
        }

        fn visit_function_type(&self, db: &'db dyn Db, function: FunctionType<'db>) {
            if !self.content.get().is_absent() {
                return;
            }

            if matches!(self.mode, DynamicContentMode::Materialization) {
                // The ordinary walker only visits updated signatures. Inferring an original
                // signature here could re-enter recursive `TypeOf` evaluation, so do not claim
                // that materialization leaves this function's requirements unchanged.
                self.record(DynamicContent::Indeterminate);
            } else {
                walk_function_type(db, function, self);
            }
        }

        fn visit_known_instance_type(&self, db: &'db dyn Db, known: KnownInstanceType<'db>) {
            if matches!(self.mode, DynamicContentMode::Materialization)
                && let KnownInstanceType::FunctoolsPartial(partial)
                | KnownInstanceType::FunctoolsPartialCall(partial) = known
            {
                // Materialization maps both the reduced signature and the wrapped callable.
                self.visit_type(db, partial.wrapped(db).inner(db));
            }
            if self.content.get().is_absent() {
                walk_known_instance_type(db, known, self);
            }
        }

        fn visit_bound_type_var_type(&self, db: &'db dyn Db, bound: BoundTypeVarInstance<'db>) {
            // Equivalence compares type variables by identity, which survives materialization.
            // A cast from a narrowed `T` back to the original `T` can restore writes forbidden
            // by the materialized bound, including when the variable occurs inside another type.
            if let DynamicContentMode::RedundantCast(Some(typevars)) = self.mode
                && self.content.get().is_absent()
                && let Some(previous) = typevars.borrow_mut().insert(bound.identity(db), bound)
                && previous != bound
                && previous.typevar(db).bound_or_constraints(db, self.env)
                    != bound.typevar(db).bound_or_constraints(db, self.env)
            {
                self.record(DynamicContent::Indeterminate);
                return;
            }

            // Different signatures can bind the same type variable. Visit its shared bounds and
            // default once, even when a generic context visits the binding directly.
            self.visit_type(
                db,
                Type::KnownInstance(KnownInstanceType::TypeVar(bound.typevar(db))),
            );
        }

        fn visit_type_var_type(&self, db: &'db dyn Db, typevar: TypeVarInstance<'db>) {
            self.visit_definition(
                db,
                typevar.definition(db),
                Type::KnownInstance(KnownInstanceType::TypeVar(typevar)),
                || walk_type_var_attributes(db, typevar, self),
            );
        }

        fn visit_generic_alias_type(&self, db: &'db dyn Db, alias: GenericAlias<'db>) {
            // Use `walk_specialization_types` rather than `walk_specialization` to avoid walking
            // the bounds/constraints/defaults of the generic context.
            // Only the types the class was actually specialized with are relevant to whether
            // the `GenericAlias` contains a dynamic type.
            walk_specialization_types(db, alias.specialization(db), self);
        }

        fn visit_typeis_type(&self, db: &'db dyn Db, type_is: TypeIsType<'db>) {
            if type_is.materialization_kind(db).is_none() {
                walk_typeis_type(db, type_is, self);
            }
        }

        fn visit_type_alias_object(&self, db: &'db dyn Db, alias: TypeAliasType<'db>) {
            if matches!(
                self.mode,
                DynamicContentMode::Pattern(_) | DynamicContentMode::PatternWithClassArguments
            ) {
                walk_type_alias_arguments(db, alias, self);
            } else {
                self.visit_type_alias_type(db, alias);
            }
        }

        fn visit_type_alias_type(&self, db: &'db dyn Db, alias: TypeAliasType<'db>) {
            if let DynamicContentMode::Pattern(class_alias) = self.mode
                && alias.declaring_class_scope(db).is_some()
            {
                class_alias.set(true);
            }
            self.visit_definition(
                db,
                Some(alias.definition(db)),
                Type::TypeAlias(alias),
                || self.visit_type(db, alias.value_type(db)),
            );
        }

        fn visit_recursive_type(&self, db: &'db dyn Db, recursive: RecursiveType<'db>) {
            self.visit_definition(
                db,
                Some(recursive.definition(db)),
                Type::Recursive(recursive),
                || self.visit_type(db, recursive.unfold(db, self.env).into_type()),
            );
        }

        fn visit_newtype_instance_type(&self, db: &'db dyn Db, newtype: NewType<'db>) {
            self.visit_definition(
                db,
                Some(newtype.definition(db)),
                Type::NewTypeInstance(newtype),
                || walk_newtype_base(db, newtype, self),
            );
        }

        fn visit_protocol_instance_type(
            &self,
            db: &'db dyn Db,
            protocol: ProtocolInstanceType<'db>,
        ) {
            let class = protocol.class_origin(db);
            if let Some(class) = class {
                match self.mode {
                    DynamicContentMode::Pattern(_) => {}
                    DynamicContentMode::PatternWithClassArguments => {
                        for base in class.iter_mro(db).filter_map(ClassBase::into_class) {
                            if let Some(specialization) = base.specialization(db) {
                                walk_specialization_types(db, specialization, self);
                            }
                        }
                    }
                    DynamicContentMode::All
                    | DynamicContentMode::Materialization
                    | DynamicContentMode::RedundantCast(_) => {
                        if let Some(specialization) = class.specialization(db) {
                            walk_specialization_types(db, specialization, self);
                        }
                    }
                }
            }
            self.visit_definition(
                db,
                class.and_then(|class| class.definition(db)),
                Type::ProtocolInstance(protocol),
                || {
                    for member in protocol.interface(db).members(db) {
                        walk_protocol_instance_member(
                            db,
                            &member,
                            Type::ProtocolInstance(protocol),
                            self,
                        );
                        if !self.content.get().is_absent() {
                            break;
                        }
                    }
                },
            );
        }

        fn visit_typed_dict_type(&self, db: &'db dyn Db, typed_dict: TypedDictType<'db>) {
            if let Some(specialization) = typed_dict
                .defining_class()
                .and_then(|class| class.specialization(db))
            {
                walk_specialization_types(db, specialization, self);
            }
            self.visit_definition(
                db,
                typed_dict.definition(db),
                Type::TypedDict(typed_dict),
                || walk_typed_dict_fields(db, typed_dict, self),
            );
        }
    }

    let visitor = DynamicContentVisitor {
        env,
        recursion_guard: TypeCollector::default(),
        recursive: RecursiveTypeGuard::default(),
        content: Cell::new(DynamicContent::Absent),
        mode,
    };
    visitor.visit_type(db, ty);
    visitor.content.get()
}

/// Whether a type may depend on any matching type variables, including in lazy attributes.
///
/// Recursive definitions can keep changing their specialization without introducing any of the
/// variables we are looking for. After visiting a definition's body, inspect the arguments of a
/// recursive reference instead of expanding the body again. This can overestimate dependencies
/// carried in unused recursive arguments, but a recursion cutoff alone is not a dependency.
pub(super) fn may_contain_typevar_matching<'db>(
    db: &'db dyn Db,
    env: &ProgramEnvironment<'db>,
    ty: Type<'db>,
    matches: impl Fn(BoundTypeVarInstance<'db>) -> bool,
) -> bool {
    struct TypeVarOccurrenceVisitor<'a, 'db> {
        env: &'a ProgramEnvironment<'db>,
        matches: &'a dyn Fn(BoundTypeVarInstance<'db>) -> bool,
        visited_types: TypeCollector<'db>,
        active_types: ActiveRecursionDetector<TypeIdentity<'db>>,
        active_protocols: ActiveRecursionDetector<Definition<'db>>,
        found: Cell<bool>,
    }

    impl<'db> TypeVarOccurrenceVisitor<'_, 'db> {
        fn visit_guarded(
            &self,
            db: &'db dyn Db,
            ty: Type<'db>,
            visit_arguments: impl FnOnce(),
            visit: impl FnOnce(),
        ) {
            let identity = ty.to_type_identity(db);
            self.active_types.visit(
                &identity,
                || {
                    // An exact cycle adds no new dependencies. A coarsened identity can hide
                    // a different specialization, whose arguments still need inspecting.
                    if !matches!(identity, TypeIdentity::Other(_)) {
                        visit_arguments();
                    }
                },
                visit,
            );
        }
    }

    impl<'db> TypeVisitor<'db> for TypeVarOccurrenceVisitor<'_, 'db> {
        fn should_visit_lazy_type_attributes(&self) -> bool {
            false
        }

        fn program_environment(&self) -> &ProgramEnvironment<'db> {
            self.env
        }

        fn visit_type(&self, db: &'db dyn Db, ty: Type<'db>) {
            if self.found.get() {
                return;
            }

            if ty.as_typevar().is_some_and(self.matches) {
                self.found.set(true);
                return;
            }

            walk_type_with_recursion_guard(db, ty, self, &self.visited_types);
        }

        fn visit_type_alias_object(&self, db: &'db dyn Db, alias: TypeAliasType<'db>) {
            walk_type_alias_arguments(db, alias, self);
        }

        fn visit_type_alias_type(&self, db: &'db dyn Db, alias: TypeAliasType<'db>) {
            self.visit_guarded(
                db,
                Type::TypeAlias(alias),
                || walk_type_alias_arguments(db, alias, self),
                || self.visit_type(db, alias.value_type(db)),
            );
        }

        fn visit_recursive_type(&self, db: &'db dyn Db, recursive: RecursiveType<'db>) {
            self.visit_guarded(
                db,
                Type::Recursive(recursive),
                || {
                    if let Some(arguments) = recursive.arguments(db) {
                        walk_specialization_types(db, arguments, self);
                    }
                },
                || self.visit_type(db, recursive.unfold(db, self.env).into_type()),
            );
        }

        fn visit_protocol_instance_type(
            &self,
            db: &'db dyn Db,
            protocol: ProtocolInstanceType<'db>,
        ) {
            let ty = Type::ProtocolInstance(protocol);
            let visit_members = || {
                walk_protocol_instance_interface(db, protocol.interface(db), ty, self);
            };

            let Some(definition) = protocol
                .class_origin(db)
                .and_then(|class| class.definition(db))
            else {
                self.visit_guarded(db, ty, || {}, visit_members);
                return;
            };

            self.active_protocols.visit(
                &definition,
                || {
                    // The body has already exposed any captured variables. Only argument
                    // substitution can introduce further dependencies on this recursive edge.
                    if let Some(specialization) = protocol
                        .class_origin(db)
                        .and_then(|class| class.specialization(db))
                    {
                        walk_specialization_types(db, specialization, self);
                    }
                },
                visit_members,
            );
        }

        fn visit_typed_dict_type(&self, db: &'db dyn Db, typed_dict: TypedDictType<'db>) {
            if let Some(class) = typed_dict.defining_class() {
                self.visit_type(db, class.into());
            }
            self.visit_guarded(
                db,
                Type::TypedDict(typed_dict),
                || {},
                || {
                    walk_typed_dict_fields(db, typed_dict, self);
                },
            );
        }

        fn visit_newtype_instance_type(&self, db: &'db dyn Db, newtype: NewType<'db>) {
            self.visit_guarded(
                db,
                Type::NewTypeInstance(newtype),
                || {},
                || {
                    walk_newtype_base(db, newtype, self);
                },
            );
        }

        fn visit_type_var_type(&self, db: &'db dyn Db, typevar: TypeVarInstance<'db>) {
            self.visit_guarded(
                db,
                Type::KnownInstance(KnownInstanceType::TypeVar(typevar)),
                || {},
                || walk_type_var_attributes(db, typevar, self),
            );
        }
    }

    let visitor = TypeVarOccurrenceVisitor {
        env,
        matches: &matches,
        visited_types: TypeCollector::default(),
        active_types: ActiveRecursionDetector::default(),
        active_protocols: ActiveRecursionDetector::default(),
        found: Cell::new(false),
    };
    visitor.visit_type(db, ty);
    visitor.found.get()
}

/// Whether inspecting `ty` can encounter recursive types with changing specializations.
///
/// Exact recursive types are safe to inspect once. For protocol methods, conservatively treat
/// a new specialization of an active protocol definition as potentially growing: their signatures
/// are not included in the specialization-flow analysis used by [`TypeIdentity`].
pub(super) fn contains_growing_type<'db>(
    db: &'db dyn Db,
    env: &ProgramEnvironment<'db>,
    ty: Type<'db>,
) -> bool {
    struct GrowingTypeVisitor<'a, 'db> {
        env: &'a ProgramEnvironment<'db>,
        recursion_guard: TypeCollector<'db>,
        active_class_protocols: ActiveRecursionDetector<StaticClassLiteral<'db>>,
        found: Cell<bool>,
    }

    impl<'db> TypeVisitor<'db> for GrowingTypeVisitor<'_, 'db> {
        fn program_environment(&self) -> &ProgramEnvironment<'db> {
            self.env
        }

        fn should_visit_lazy_type_attributes(&self) -> bool {
            true
        }

        fn visit_type(&self, db: &'db dyn Db, ty: Type<'db>) {
            if self.found.get() {
                return;
            }

            let is_generic = match ty {
                Type::TypeAlias(alias) => alias.generic_context(db).is_some(),
                Type::Recursive(recursive) => recursive.parameters(db).is_some(),
                Type::ProtocolInstance(protocol) => protocol
                    .class_origin(db)
                    .and_then(|class| class.class_literal(db).generic_context(db))
                    .is_some(),
                Type::TypedDict(typed_dict) => typed_dict
                    .defining_class()
                    .and_then(|class| class.class_literal(db).generic_context(db))
                    .is_some(),
                _ => false,
            };
            if is_generic
                && matches!(
                    ty.to_type_identity(db),
                    TypeIdentity::GrowingTypeAlias(_)
                        | TypeIdentity::GrowingRecursive(_)
                        | TypeIdentity::GrowingProtocol(_)
                        | TypeIdentity::GrowingTypedDict(_)
                )
            {
                self.found.set(true);
                return;
            }

            walk_type_with_recursion_guard(db, ty, self, &self.recursion_guard);
        }

        fn visit_protocol_instance_type(
            &self,
            db: &'db dyn Db,
            protocol: ProtocolInstanceType<'db>,
        ) {
            let protocol_ty = Type::ProtocolInstance(protocol);
            let Some((origin, specialization)) = protocol
                .class_origin(db)
                .and_then(|class| class.static_class_literal_and_specialization(db))
            else {
                walk_protocol_instance_interface(db, protocol.interface(db), protocol_ty, self);
                return;
            };

            if let Some(specialization) = specialization {
                // Inspect arguments before activating the definition so finite nesting such as
                // `P[P[int]]` does not look like an expanding recursive declaration.
                walk_specialization_types(db, specialization, self);
                if self.found.get() {
                    return;
                }
            }

            self.active_class_protocols.visit(
                &origin,
                || self.found.set(true),
                || {
                    // Bind implicit receivers so they do not introduce recursive edges of their
                    // own. Explicitly recursive method signatures still need to be inspected.
                    walk_protocol_instance_interface(db, protocol.interface(db), protocol_ty, self);
                },
            );
        }
    }

    let visitor = GrowingTypeVisitor {
        env,
        recursion_guard: TypeCollector::default(),
        active_class_protocols: ActiveRecursionDetector::default(),
        found: Cell::new(false),
    };
    visitor.visit_type(db, ty);
    visitor.found.get()
}

#[derive(Clone, Copy)]
enum TypeSearchMode {
    SkipLazyAttributes,
    IncludeLazyAttributes,
    /// Visit alias arguments without evaluating alias bodies or other lazy attributes.
    IncludeAliasArguments,
}

impl TypeSearchMode {
    const fn should_visit_lazy_type_attributes(self) -> bool {
        matches!(self, Self::IncludeLazyAttributes)
    }

    const fn should_visit_alias_arguments(self) -> bool {
        matches!(self, Self::IncludeAliasArguments)
    }
}

/// Shared implementation for type searches.
fn any_over_type_impl<'db, F, T>(
    db: &'db dyn Db,
    env: &ProgramEnvironment<'db>,
    ty: Type<'db>,
    mode: TypeSearchMode,
    query: F,
) -> T
where
    T: Copy + Default + PartialEq,
    F: Fn(Type<'db>) -> T,
{
    struct AnyOverTypeVisitor<'db, 'a, U> {
        env: &'a ProgramEnvironment<'db>,
        query: &'a dyn Fn(Type<'db>) -> U,
        recursion_guard: TypeCollector<'db>,
        found_matching_type: Cell<U>,
        mode: TypeSearchMode,
    }

    impl<'db, U> TypeVisitor<'db> for AnyOverTypeVisitor<'db, '_, U>
    where
        U: Copy + Default + PartialEq,
    {
        fn program_environment(&self) -> &ProgramEnvironment<'db> {
            self.env
        }

        fn should_visit_lazy_type_attributes(&self) -> bool {
            self.mode.should_visit_lazy_type_attributes()
        }

        fn visit_type(&self, db: &'db dyn Db, ty: Type<'db>) {
            let default_value = U::default();
            let pre_existing = self.found_matching_type.get();
            if pre_existing != default_value {
                return;
            }
            let new_value = (self.query)(ty);
            self.found_matching_type.set(new_value);
            if new_value != default_value {
                return;
            }
            if self.mode.should_visit_alias_arguments() {
                let arguments = match ty {
                    Type::TypeAlias(alias) => Some(alias.specialization(db)),
                    Type::Recursive(recursive) => Some(recursive.arguments(db)),
                    _ => None,
                };
                if let Some(arguments) = arguments {
                    if !self.recursion_guard.type_was_already_seen(ty)
                        && let Some(arguments) = arguments
                    {
                        walk_specialization_types(db, arguments, self);
                    }
                    return;
                }
            }
            walk_type_with_recursion_guard(db, ty, self, &self.recursion_guard);
        }
    }

    let visitor = AnyOverTypeVisitor {
        env,
        query: &query,
        recursion_guard: TypeCollector::default(),
        found_matching_type: Cell::default(),
        mode,
    };
    visitor.visit_type(db, ty);
    visitor.found_matching_type.get()
}

/// Return `true` if `ty`, or any of the types contained in `ty`, match the closure passed in.
///
/// The function guards against infinite recursion
/// by keeping track of the non-atomic types it has already seen.
///
/// The `should_visit_lazy_type_attributes` parameter controls whether deferred type attributes
/// (value of a type alias, attributes of a class-based protocol, bounds/constraints of a typevar)
/// are visited or not.
pub(super) fn any_over_type<'db>(
    db: &'db dyn Db,
    env: &ProgramEnvironment<'db>,
    ty: Type<'db>,
    should_visit_lazy_type_attributes: bool,
    query: impl Fn(Type<'db>) -> bool,
) -> bool {
    let mode = if should_visit_lazy_type_attributes {
        TypeSearchMode::IncludeLazyAttributes
    } else {
        TypeSearchMode::SkipLazyAttributes
    };
    any_over_type_impl(db, env, ty, mode, query)
}

/// Searches through the arguments of [`Type::TypeAlias`] without evaluating alias bodies or other
/// lazy attributes.
/// This also visits arguments that the alias's value does not use.
/// Shared arguments use the same recursion guard, so their descendants are not visited repeatedly.
pub(super) fn any_over_type_including_alias_arguments<'db>(
    db: &'db dyn Db,
    env: &ProgramEnvironment<'db>,
    ty: Type<'db>,
    query: impl Fn(Type<'db>) -> bool,
) -> bool {
    any_over_type_impl(db, env, ty, TypeSearchMode::IncludeAliasArguments, query)
}

/// Searches through type aliases without forcing other lazily inferred type attributes.
///
/// Revisiting a recursive alias counts as a match because its specialization can grow on each
/// visit. Distinct specializations of a nonrecursive alias remain separate, so nested uses such as
/// `Identity[Identity[int]]` are still considered finite.
pub(super) fn any_over_type_expanding_aliases<'db>(
    db: &'db dyn Db,
    env: &ProgramEnvironment<'db>,
    ty: Type<'db>,
    query: impl Fn(Type<'db>) -> bool,
) -> bool {
    search_alias_values(db, env, ty, AliasCycle::Match, query)
}

#[derive(Clone, Copy)]
enum AliasCycle {
    Match,
    Skip,
}

fn search_alias_values<'db>(
    db: &'db dyn Db,
    env: &ProgramEnvironment<'db>,
    ty: Type<'db>,
    cycle: AliasCycle,
    query: impl Fn(Type<'db>) -> bool,
) -> bool {
    // A shared guard for ordinary stored types would miss the cycle in `type A = list[A]`
    // when starting at `list[A]`. Only share the active aliases across expansions.
    fn search<'db>(
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        ty: Type<'db>,
        cycle: AliasCycle,
        query: &impl Fn(Type<'db>) -> bool,
        active_aliases: &ActiveRecursionDetector<TypeIdentity<'db>>,
    ) -> bool {
        any_over_type(db, env, ty, false, |nested| {
            if query(nested) {
                return true;
            }
            let on_cycle = || matches!(cycle, AliasCycle::Match);
            let expand = |value| search(db, env, value, cycle, query, active_aliases);
            match nested {
                Type::TypeAlias(alias) => {
                    active_aliases.visit(&nested.to_type_identity(db), on_cycle, || {
                        expand(alias.value_type(db))
                    })
                }
                Type::Recursive(recursive) => {
                    active_aliases.visit(&nested.to_type_identity(db), on_cycle, || {
                        expand(recursive.unfold(db, env).into_type())
                    })
                }
                _ => false,
            }
        })
    }

    search(
        db,
        env,
        ty,
        cycle,
        &query,
        &ActiveRecursionDetector::default(),
    )
}

/// Recurse into a type and calls the passed-in closure on every nested type
/// encountered, returning the first non-`None` value returned by the closure.
///
/// For example, if `ty` is `list[tuple[int, T]]` where `T` is a type variable
/// and the closure passed in is `|t| matches!(t, Type::TypeVar(_))`, then this
/// function will return `Some(T)`.
///
/// The function guards against infinite recursion
/// by keeping track of the non-atomic types it has already seen.
///
/// The `should_visit_lazy_type_attributes` parameter controls whether deferred type attributes
/// (value of a type alias, attributes of a class-based protocol, bounds/constraints of a typevar)
/// are visited or not.
pub(super) fn find_over_type<'db, T>(
    db: &'db dyn Db,
    env: &ProgramEnvironment<'db>,
    ty: Type<'db>,
    should_visit_lazy_type_attributes: bool,
    query: impl Fn(Type<'db>) -> Option<T>,
) -> Option<T>
where
    T: Copy + PartialEq,
{
    let mode = if should_visit_lazy_type_attributes {
        TypeSearchMode::IncludeLazyAttributes
    } else {
        TypeSearchMode::SkipLazyAttributes
    };
    any_over_type_impl(db, env, ty, mode, query)
}

#[cfg(test)]
mod tests {
    use ruff_db::files::system_path_to_file;
    use ruff_db::system::DbWithWritableSystem as _;
    use ty_python_core::ProgramFile;

    use crate::db::tests::setup_db;
    use crate::place::global_symbol;
    use crate::types::{DynamicType, Parameter, Parameters, SpecialFormType, Type};

    use super::{CollectedTypes, DynamicContentMode, dynamic_content, dynamic_content_impl};

    #[test]
    fn fully_static_paramspec_value_has_no_dynamic_content() {
        let db = setup_db();
        let env = db.program_environment();
        let paramspec_value = Type::paramspec_value_callable(
            &db,
            Parameters::standard([
                Parameter::positional_only(None).with_annotated_type(Type::object())
            ]),
        );
        assert!(dynamic_content(&db, &env, paramspec_value).is_absent());
    }

    #[test]
    fn materialization_noop_checks_hidden_function_types() -> anyhow::Result<()> {
        let mut db = setup_db();
        db.write_dedented(
            "/src/a.py",
            r#"
            from __future__ import annotations
            from functools import partial
            from typing import Any, Protocol
            from ty_extensions._internal import TypeOf

            def gradual_callback(value: Any) -> None: ...

            class Callbacks(Protocol):
                @property
                def callback(self) -> TypeOf[gradual_callback]: ...

            class VariadicSetter(Protocol):
                @property
                def value(self) -> int: ...
                @value.setter
                def value(self, *values: Any) -> None: ...

            class Recursive[T](Protocol):
                @property
                def value(self) -> T: ...
                @property
                def child(self) -> Recursive[T]: ...

            callbacks: Recursive[Callbacks]
            variadic_setter: VariadicSetter
            partial_callback = partial(gradual_callback, 0)
            partial_call = partial_callback.__call__
            "#,
        )?;
        let env = db.program_environment();
        let file = system_path_to_file(&db, "/src/a.py")?;
        let module = ProgramFile::new(&db, file, env.program(&db));
        for name in [
            "callbacks",
            "variadic_setter",
            "partial_callback",
            "partial_call",
        ] {
            let ty = global_symbol(&db, module, name).place.expect_type();
            assert!(
                !dynamic_content_impl(&db, &env, ty, DynamicContentMode::Materialization)
                    .is_absent(),
                "{name}"
            );
        }
        Ok(())
    }

    #[test]
    fn materialization_noop_rejects_divergent_markers() {
        let db = setup_db();
        let env = db.program_environment();
        let divergent = Type::divergent(salsa::plumbing::Id::from_bits(1));

        for ty in [
            divergent,
            divergent.top_materialization(&db, &env),
            divergent.bottom_materialization(&db, &env),
        ] {
            assert!(
                !dynamic_content_impl(&db, &env, ty, DynamicContentMode::Materialization)
                    .is_absent()
            );
        }
    }

    #[test]
    fn collected_types_spills_without_losing_deduplication() {
        let mut collected = CollectedTypes::default();
        let types = [
            Type::Never,
            Type::AlwaysTruthy,
            Type::AlwaysFalsy,
            Type::Dynamic(DynamicType::Any),
            Type::Dynamic(DynamicType::Unknown),
            Type::Dynamic(DynamicType::UnspecializedTypeVar),
            Type::Dynamic(DynamicType::InvalidConcatenateUnknown),
            Type::Dynamic(DynamicType::AmbiguousOverload),
            Type::SpecialForm(SpecialFormType::Any),
        ];

        for ty in types {
            assert!(collected.insert(ty));
        }

        assert!(collected.is_spilled());
        assert!(!collected.insert(Type::Never));
        assert!(!collected.insert(Type::SpecialForm(SpecialFormType::Any)));
        assert!(collected.insert(Type::SpecialForm(SpecialFormType::Unknown)));
    }
}
