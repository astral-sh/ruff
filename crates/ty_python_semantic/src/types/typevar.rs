use crate::ProgramEnvironment;
use std::cell::{Cell, RefCell};

use itertools::{Either, Itertools};
use ruff_db::parsed::parsed_module;
use ruff_python_ast::name::Name;
use rustc_hash::{FxHashMap, FxHashSet};
use smallvec::SmallVec;

use crate::{
    Db, FxIndexSet, FxOrderMap, TypeQualifiers,
    place::{
        DefinedPlace, Definedness, Place, PlaceAndQualifiers, Provenance, PublicTypePolicy,
        TypeOrigin,
    },
    types::{
        ApplySpecialization, ApplyTypeMappingVisitor, ClassLiteral, CycleDetector, DynamicType,
        GenericAlias, GenericContext, InstanceProjection, IntersectionType, KnownClass,
        KnownInstanceType, MaterializationKind, Parameter, Parameters, ProtocolInstanceType,
        RecursiveType, Signature, Specialization, Type, TypeAliasType, TypeContext, TypeMapping,
        TypeVarVariance, TypedDictType, UnionBuilder, UnionType, any_over_type,
        any_over_type_including_alias_arguments, binding_type,
        cyclic::{ActiveRecursionDetector, TypeIdentity},
        definition_expression_type,
        function::FunctionType,
        generics::{enclosing_binding_contexts, walk_specialization_types},
        protocol_class::{ProtocolClass, walk_protocol_instance_interface},
        tuple::Tuple,
        type_alias::walk_type_alias_arguments,
        typed_dict::walk_typed_dict_fields,
        variance::VarianceInferable,
        visitor::{
            self, NonAtomicType, RecursiveTypeGuard, TypeCollector, TypeKind, TypeVisitor,
            walk_non_atomic_type, walk_type_with_recursion_guard,
        },
        walk_signature,
    },
};
use ty_python_core::{
    Program,
    definition::{Definition, DefinitionKind},
    scope::ScopeId,
    semantic_index,
};

impl<'db> Type<'db> {
    pub(crate) const fn is_type_var(self) -> bool {
        matches!(self, Type::TypeVar(_))
    }

    pub(crate) const fn as_typevar(self) -> Option<BoundTypeVarInstance<'db>> {
        match self {
            Type::TypeVar(bound_typevar) => Some(bound_typevar),
            _ => None,
        }
    }

    /// A bound type variable tuple, or the runtime object for an unbound legacy declaration.
    pub(super) fn is_typevartuple_or_instance(self, db: &'db dyn Db) -> bool {
        match self {
            Self::TypeVar(typevar) => typevar.is_typevartuple(db),
            Self::KnownInstance(KnownInstanceType::TypeVar(typevar)) => {
                typevar.kind(db) == TypeVarKind::LegacyTypeVarTuple
            }
            _ => false,
        }
    }

    pub(crate) fn has_typevar(self, db: &'db dyn Db, env: &ProgramEnvironment<'db>) -> bool {
        any_over_type(db, env, self, false, |ty| matches!(ty, Type::TypeVar(_)))
    }

    pub(crate) fn references_typevar(
        self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        typevar_id: TypeVarIdentity<'db>,
    ) -> bool {
        any_over_type(db, env, self, false, |ty| match ty {
            Type::TypeVar(bound_typevar) => typevar_id == bound_typevar.typevar(db).identity(db),
            Type::KnownInstance(KnownInstanceType::TypeVar(typevar)) => {
                typevar_id == typevar.identity(db)
            }
            _ => false,
        })
    }

    /// Returns whether this type might reference `typevar_id`, including type-alias arguments.
    ///
    /// Other non-lazy type-variable visitors stop at type aliases because inspecting an alias's
    /// value can trigger lazy inference or expand a recursive definition. Receiver specialization
    /// still needs to notice `T` in `Alias[T]`, so this visitor inspects the already-available
    /// specialization arguments without evaluating the alias body.
    ///
    /// This deliberately over-approximates: `type Alias[T] = int` does not actually depend on
    /// `T`, and specialization can also erase an argument. That can cause an unnecessary
    /// receiver-specialization attempt, but actual receiver constraints are still solved before
    /// changing the signature. Applying the same traversal to visitors that use type-variable
    /// occurrences to drive inference or diagnostics can instead change behavior.
    ///
    /// TODO: Explore whether other type-variable visitors can safely inspect alias arguments,
    /// accounting for unused parameters and arguments erased by specialization.
    pub(crate) fn references_typevar_through_aliases(
        self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        typevar_id: TypeVarIdentity<'db>,
    ) -> bool {
        any_over_type_including_alias_arguments(db, env, self, |ty| match ty {
            Type::TypeVar(typevar) => typevar_id == typevar.typevar(db).identity(db),
            Type::KnownInstance(KnownInstanceType::TypeVar(typevar)) => {
                typevar_id == typevar.identity(db)
            }
            _ => false,
        })
    }

    pub(crate) fn has_non_self_typevar(
        self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
    ) -> bool {
        find_free_typevar(db, env, self, |ty| {
            matches!(ty, Type::TypeVar(tv) if !tv.typevar(db).is_self(db)).then_some(())
        })
        .is_some()
    }

    pub(crate) fn has_typevar_or_typevar_instance(
        self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
    ) -> bool {
        any_over_type(db, env, self, false, |ty| {
            matches!(
                ty,
                Type::KnownInstance(KnownInstanceType::TypeVar(_)) | Type::TypeVar(_)
            )
        })
    }

    pub(crate) fn has_unspecialized_type_var(
        self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
    ) -> bool {
        // Contextual inference must not adopt an alias whose arguments still
        // contain placeholders from an enclosing generic call.
        any_over_type_including_alias_arguments(db, env, self, |ty| {
            matches!(ty, Type::Dynamic(DynamicType::UnspecializedTypeVar))
        })
    }

    pub(crate) fn has_provisional_marker(
        self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
    ) -> bool {
        any_over_type(db, env, self, false, Self::is_provisional_marker)
    }

    pub(super) const fn is_provisional_marker(self) -> bool {
        matches!(
            self,
            Self::Dynamic(DynamicType::UnspecializedTypeVar | DynamicType::UnknownLambdaParameter)
        )
    }
}

/// Returns the first non-`None` result of `query` over free type-variable occurrences in the type's
/// value, including alias values and structural members. Type-variable bounds and defaults are
/// metadata, not occurrences, and parameters bound by a nested callable's signature are not free
/// in the enclosing type.
///
/// For an outer type variable `U`, `Erased[U]` has no free occurrence, while `Retained[U]` does:
///
/// ```python
/// type Erased[T] = int
/// type Retained[T] = list[T]
/// ```
///
/// Recursive definitions can generate arbitrarily many specializations. Stop expanding them
/// after a bounded number of revisits and keep looking for a free occurrence in other branches.
pub(super) fn find_free_typevar<'db, T: Copy>(
    db: &'db dyn Db,
    env: &ProgramEnvironment<'db>,
    ty: Type<'db>,
    query: impl Fn(Type<'db>) -> Option<T>,
) -> Option<T> {
    let visitor = FreeTypeVarVisitor {
        env,
        query: &query,
        found: Cell::new(None),
        bound_contexts: RefCell::default(),
        protocols: RefCell::default(),
        visited: RefCell::default(),
        active_types: ActiveRecursionDetector::default(),
        recursion: RecursiveTypeGuard::default(),
        dependencies: RefCell::default(),
    };
    visitor.visit_type(db, ty);
    visitor.found.get()
}

// An alias can have a different value when reached through another protocol's members.
type ActiveType<'db> = (Type<'db>, Option<ProtocolClass<'db>>);

/// Dependencies of a cached search. Check recursive paths and alias specializations before
/// reuse, then reconsider occurrences hidden by outer binders.
#[derive(Clone, Copy, Eq, Hash, PartialEq)]
enum SearchDependency<'db> {
    // An exact back-edge relies on the ancestor inspecting its remaining children.
    Type(ActiveType<'db>),
    // An alias expanded under this specialization of its declaring class.
    Owner(ScopeId<'db>, Option<Specialization<'db>>),
    // A different specialization could not be expanded under the current recursion limit.
    Definition(Definition<'db>, usize),
    // A shallower path may have room to continue the search.
    Depth,
    // This occurrence is free in the subtree but bound by an enclosing signature.
    Binder(Type<'db>),
}

struct FreeTypeVarSearch<'db> {
    depth: usize,
    // Preserve traversal order when replaying occurrences under different binders.
    dependencies: FxIndexSet<SearchDependency<'db>>,
}

struct FreeTypeVarVisitor<'a, 'db, T> {
    env: &'a ProgramEnvironment<'db>,
    query: &'a dyn Fn(Type<'db>) -> Option<T>,
    found: Cell<Option<T>>,
    bound_contexts: RefCell<Vec<GenericContext<'db>>>,
    protocols: RefCell<Vec<ProtocolClass<'db>>>,
    visited: RefCell<FxHashMap<Type<'db>, FreeTypeVarSearch<'db>>>,
    active_types: ActiveRecursionDetector<ActiveType<'db>>,
    recursion: RecursiveTypeGuard<'db>,
    dependencies: RefCell<FxIndexSet<SearchDependency<'db>>>,
}

impl<'db, T> FreeTypeVarVisitor<'_, 'db, T> {
    fn visit_definition(
        &self,
        db: &'db dyn Db,
        definition: Option<Definition<'db>>,
        ty: Type<'db>,
        visit: impl FnOnce(),
    ) {
        let Some(definition) = definition else {
            return visit();
        };
        self.recursion.visit(
            db,
            self.env,
            definition,
            ty,
            |remaining| {
                self.dependencies
                    .borrow_mut()
                    .insert(SearchDependency::Definition(definition, remaining));
            },
            visit,
        );
        // Once we leave the outermost occurrence, this cutoff is internal to the search.
        // Another visit to the whole definition would encounter the same limit.
        if self.recursion.remaining(definition).is_none() {
            self.dependencies.borrow_mut().retain(|dependency| {
                !matches!(dependency, SearchDependency::Definition(blocked, _) if *blocked == definition)
            });
        }
    }

    fn alias_owner(&self, db: &'db dyn Db, scope: ScopeId<'db>) -> Option<Specialization<'db>> {
        self.protocols
            .borrow()
            .iter()
            .rev()
            .find_map(|protocol| Self::member_specialization(db, *protocol, scope))
    }

    fn member_specialization(
        db: &'db dyn Db,
        protocol: ProtocolClass<'db>,
        scope: ScopeId<'db>,
    ) -> Option<Specialization<'db>> {
        protocol.iter_mro(db).find_map(|base| {
            let alias = base.into_class()?.into_generic_alias()?;
            (alias.origin(db).body_scope(db) == scope).then(|| alias.specialization(db))
        })
    }

    fn with_protocol(
        &self,
        db: &'db dyn Db,
        class: Option<ProtocolClass<'db>>,
        visit: impl FnOnce(),
    ) {
        let Some(class) = class else {
            return visit();
        };

        let parent = self.dependencies.take();
        self.protocols.borrow_mut().push(class);
        visit();
        self.protocols.borrow_mut().pop();

        // This protocol fixes its own and its bases' specializations. Only aliases
        // owned by other classes can depend on the enclosing search.
        let dependencies = self.dependencies.replace(parent);
        self.dependencies
            .borrow_mut()
            .extend(
                dependencies
                    .into_iter()
                    .filter(|dependency| match dependency {
                        SearchDependency::Owner(scope, _) => {
                            Self::member_specialization(db, class, *scope).is_none()
                        }
                        _ => true,
                    }),
            );
    }

    fn binds(db: &'db dyn Db, context: GenericContext<'db>, ty: Type<'db>) -> bool {
        match ty {
            Type::TypeVar(typevar) => context.contains(db, typevar.identity(db)),
            Type::KnownInstance(KnownInstanceType::TypeVar(typevar)) => {
                context.binds_typevar(db, typevar).is_some()
            }
            _ => false,
        }
    }

    fn visit_occurrence(&self, db: &'db dyn Db, ty: Type<'db>) {
        if self
            .bound_contexts
            .borrow()
            .iter()
            .rev()
            .any(|context| Self::binds(db, *context, ty))
        {
            self.dependencies
                .borrow_mut()
                .insert(SearchDependency::Binder(ty));
        } else {
            self.found.set((self.query)(ty));
        }
    }

    /// Visit a type or signature with its local type parameters bound.
    fn with_bound_context(
        &self,
        db: &'db dyn Db,
        context: Option<GenericContext<'db>>,
        visit: impl FnOnce(),
    ) {
        let Some(context) = context else {
            return visit();
        };
        let parent = self.dependencies.take();
        self.bound_contexts.borrow_mut().push(context);
        visit();
        self.bound_contexts.borrow_mut().pop();

        // Occurrences bound here can never become free by changing the enclosing context.
        let dependencies = self.dependencies.replace(parent);
        self.dependencies.borrow_mut().extend(dependencies.into_iter().filter(|dependency| {
            !matches!(dependency, SearchDependency::Binder(ty) if Self::binds(db, context, *ty))
        }));
    }
}

impl<'db, T: Copy> TypeVisitor<'db> for FreeTypeVarVisitor<'_, 'db, T> {
    fn program_environment(&self) -> &ProgramEnvironment<'db> {
        self.env
    }

    fn should_visit_lazy_type_attributes(&self) -> bool {
        false
    }

    fn visit_type(&self, db: &'db dyn Db, ty: Type<'db>) {
        if self.found.get().is_some() {
            return;
        }
        if matches!(
            ty,
            Type::TypeVar(_) | Type::KnownInstance(KnownInstanceType::TypeVar(_))
        ) {
            return self.visit_occurrence(db, ty);
        }
        if let TypeKind::NonAtomic(ty_kind) = TypeKind::from(ty) {
            // A shared type can occur under exponentially many different combinations of
            // enclosing signatures. Only the variables hidden by those signatures need to be
            // reconsidered. An unbound occurrence has already been tested by the same query.
            let depth = self.recursion.depth();
            if let Some(search) = self.visited.borrow().get(&ty)
                && search
                    .dependencies
                    .iter()
                    .all(|dependency| match dependency {
                        SearchDependency::Type(ty) => self.active_types.contains(ty),
                        SearchDependency::Definition(definition, remaining) => self
                            .recursion
                            .remaining(*definition)
                            .is_some_and(|current| current <= *remaining),
                        SearchDependency::Depth => depth >= search.depth,
                        SearchDependency::Owner(scope, owner) => {
                            self.alias_owner(db, *scope) == *owner
                        }
                        SearchDependency::Binder(_) => true,
                    })
            {
                for &dependency in &search.dependencies {
                    if let SearchDependency::Binder(variable) = dependency {
                        self.visit_occurrence(db, variable);
                        if self.found.get().is_some() {
                            return;
                        }
                    } else {
                        self.dependencies.borrow_mut().insert(dependency);
                    }
                }
                return;
            }

            let active = (ty, self.protocols.borrow().last().copied());
            self.active_types.visit(
                &active,
                || {
                    self.dependencies
                        .borrow_mut()
                        .insert(SearchDependency::Type(active));
                },
                || {
                    let parent = self.dependencies.take();
                    if !self
                        .recursion
                        .within_depth_limit(|| walk_non_atomic_type(db, ty_kind, self))
                    {
                        self.dependencies
                            .borrow_mut()
                            .insert(SearchDependency::Depth);
                    }
                    let mut dependencies = self.dependencies.replace(parent);
                    dependencies.shift_remove(&SearchDependency::Type(active));
                    self.dependencies.borrow_mut().extend(&dependencies);
                    self.visited.borrow_mut().insert(
                        ty,
                        FreeTypeVarSearch {
                            depth,
                            dependencies,
                        },
                    );
                },
            );
        }
    }

    fn visit_signature(&self, db: &'db dyn Db, signature: &Signature<'db>) {
        self.with_bound_context(db, signature.generic_context, || {
            // An unbound method accepts its receiver as an argument. For `Box[T].get`, the
            // signature binds `Self`, but the receiver must still satisfy its bound `Box[T]`.
            // A standalone `Self` annotation has no such argument requirement.
            if let Some(receiver) = signature.receiver_self_typevar(db)
                && signature
                    .generic_context
                    .is_some_and(|context| context.contains(db, receiver.identity(db)))
                && let Some(bound) = receiver.typevar(db).upper_bound(db, self.env)
            {
                self.visit_type(db, bound);
            }
            walk_signature(db, signature, self);
        });
    }

    fn visit_type_in_generic_context(
        &self,
        db: &'db dyn Db,
        ty: Type<'db>,
        context: Option<GenericContext<'db>>,
    ) {
        self.with_bound_context(db, context, || self.visit_type(db, ty));
    }

    fn visit_type_var_type(&self, _db: &'db dyn Db, _typevar: TypeVarInstance<'db>) {}

    fn visit_function_type(&self, db: &'db dyn Db, function: FunctionType<'db>) {
        self.visit_definition(
            db,
            Some(function.definition(db)),
            Type::FunctionLiteral(function),
            || {
                for signature in &function.signature(db).overloads {
                    self.visit_signature(db, signature);
                }
            },
        );
    }

    fn visit_type_alias_object(&self, db: &'db dyn Db, alias: TypeAliasType<'db>) {
        // A runtime alias object exposes its stored arguments, even when its value
        // discards them. Captures in its lazy annotation are not part of the object type.
        walk_type_alias_arguments(db, alias, self);
    }

    fn visit_type_alias_type(&self, db: &'db dyn Db, alias: TypeAliasType<'db>) {
        self.visit_definition(
            db,
            Some(alias.definition(db)),
            Type::TypeAlias(alias),
            || {
                // Member specialization substitutes an alias's arguments. Its lazy body
                // can also capture the declaring class's parameters directly.
                let mut value = alias.value_type(db);
                if let Some(scope) = alias.declaring_class_scope(db) {
                    let owner = self.alias_owner(db, scope);
                    self.dependencies
                        .borrow_mut()
                        .insert(SearchDependency::Owner(scope, owner));
                    value = value.apply_optional_owner_specialization_to_member(db, owner);
                }
                self.visit_type(db, value);
            },
        );
    }

    fn visit_recursive_type(&self, db: &'db dyn Db, recursive: RecursiveType<'db>) {
        self.visit_definition(
            db,
            Some(recursive.definition(db)),
            Type::Recursive(recursive),
            || {
                self.visit_type(db, recursive.unfold(db, self.env).into_type());
            },
        );
    }

    fn visit_protocol_instance_type(&self, db: &'db dyn Db, protocol: ProtocolInstanceType<'db>) {
        let origin = protocol.class_origin(db);
        if let Some(arguments) = origin.and_then(|class| class.specialization(db)) {
            walk_specialization_types(db, arguments, self);
        }
        let definition = origin.and_then(|class| class.definition(db));
        self.visit_definition(db, definition, Type::ProtocolInstance(protocol), || {
            self.with_protocol(db, origin, || {
                walk_protocol_instance_interface(
                    db,
                    protocol.interface(db),
                    Type::ProtocolInstance(protocol),
                    self,
                );
            });
        });
    }

    fn visit_typed_dict_type(&self, db: &'db dyn Db, typed_dict: TypedDictType<'db>) {
        if let Some(class) = typed_dict.defining_class() {
            self.visit_type(db, class.into());
        }
        self.visit_definition(
            db,
            typed_dict.definition(db),
            Type::TypedDict(typed_dict),
            || {
                walk_typed_dict_fields(db, typed_dict, self);
            },
        );
    }
}

/// A specific instance of a type variable that has not been bound to a generic context yet.
///
/// This is usually not the type that you want; if you are working with a typevar, in a generic
/// context, which might be specialized to a concrete type, you want [`BoundTypeVarInstance`]. This
/// type holds information that does not depend on which generic context the typevar is used in.
///
/// For a legacy typevar:
///
/// ```py
/// T = TypeVar("T")                       # [1]
/// def generic_function(t: T) -> T: ...   # [2]
/// ```
///
/// we will create a `TypeVarInstance` for the typevar `T` when it is instantiated. The type of `T`
/// at `[1]` will be a `KnownInstanceType::TypeVar` wrapping this `TypeVarInstance`. The typevar is
/// not yet bound to any generic context at this point.
///
/// The typevar is used in `generic_function`, which binds it to a new generic context. We will
/// create a [`BoundTypeVarInstance`] for this new binding of the typevar. The type of `T` at `[2]`
/// will be a `Type::TypeVar` wrapping this `BoundTypeVarInstance`.
///
/// For a PEP 695 typevar:
///
/// ```py
/// def generic_function[T](t: T) -> T: ...
/// #                          ╰─────╰─────────── [2]
/// #                    ╰─────────────────────── [1]
/// ```
///
/// the typevar is defined and immediately bound to a single generic context. Just like in the
/// legacy case, we will create a `TypeVarInstance` and [`BoundTypeVarInstance`], and the type of
/// `T` at `[1]` and `[2]` will be that `TypeVarInstance` and `BoundTypeVarInstance`, respectively.
#[salsa::interned(debug, heap_size=ruff_memory_usage::heap_size)]
pub struct TypeVarInstance<'db> {
    /// The identity of this typevar
    #[returns(copy)]
    pub(crate) identity: TypeVarIdentity<'db>,

    /// The upper bound or constraint on the type of this TypeVar, if any. Don't use this field
    /// directly; use the `bound_or_constraints` (or `upper_bound` and `constraints`) methods
    /// instead (to evaluate any lazy bound or constraints).
    #[returns(copy)]
    _bound_or_constraints: Option<TypeVarBoundOrConstraintsEvaluation<'db>>,

    /// The explicitly specified variance of the TypeVar
    #[returns(copy)]
    pub(super) explicit_variance: Option<TypeVarVariance>,

    /// The default type for this TypeVar, if any. Don't use this field directly, use the
    /// `default_type` method instead (to evaluate any lazy default).
    #[returns(copy)]
    _default: Option<TypeVarDefaultEvaluation<'db>>,
}

// The Salsa heap is tracked separately.
impl get_size2::GetSize for TypeVarInstance<'_> {}

pub(super) fn walk_type_var_type<'db, V: visitor::TypeVisitor<'db> + ?Sized>(
    db: &'db dyn Db,
    typevar: TypeVarInstance<'db>,
    visitor: &V,
) {
    if let Some(bound_or_constraints) = if visitor.should_visit_lazy_type_attributes() {
        typevar.bound_or_constraints(db, visitor.program_environment())
    } else {
        match typevar._bound_or_constraints(db) {
            Some(TypeVarBoundOrConstraintsEvaluation::Eager(bound_or_constraints)) => {
                Some(bound_or_constraints)
            }
            Some(
                TypeVarBoundOrConstraintsEvaluation::LazyUpperBound
                | TypeVarBoundOrConstraintsEvaluation::LazyConstraints,
            ) => {
                visitor.notify_skipped_lazy_type_attributes();
                None
            }
            _ => None,
        }
    } {
        walk_type_var_bounds(db, bound_or_constraints, visitor);
    }
    if let Some(default_type) = if visitor.should_visit_lazy_type_attributes() {
        typevar.default_type(db, visitor.program_environment())
    } else {
        match typevar._default(db) {
            Some(TypeVarDefaultEvaluation::Eager(default_type)) => Some(default_type),
            Some(TypeVarDefaultEvaluation::Lazy) => {
                visitor.notify_skipped_lazy_type_attributes();
                None
            }
            _ => None,
        }
    } {
        visitor.visit_type(db, default_type);
    }
}

/// Evaluate and visit a type variable's bounds, constraints, and default.
///
/// The caller must guard against recursive types.
pub(super) fn walk_type_var_attributes<'db, V: visitor::TypeVisitor<'db> + ?Sized>(
    db: &'db dyn Db,
    typevar: TypeVarInstance<'db>,
    visitor: &V,
) {
    let env = visitor.program_environment();
    if let Some(bounds) = typevar.bound_or_constraints(db, env) {
        walk_type_var_bounds(db, bounds, visitor);
    }
    if let Some(default) = typevar.default_type(db, env) {
        visitor.visit_type(db, default);
    }
}

#[salsa::tracked]
impl<'db> TypeVarInstance<'db> {
    pub(crate) fn with_binding_context(
        self,
        db: &'db dyn Db,
        binding_context: Definition<'db>,
    ) -> BoundTypeVarInstance<'db> {
        BoundTypeVarInstance::new(
            db,
            self,
            BindingContext::Definition(binding_context),
            None,
            TypeVarNonce::NONE,
        )
    }

    fn with_name_suffix(self, db: &'db dyn Db, suffix: &str) -> Self {
        Self::new(
            db,
            self.identity(db).with_name_suffix(db, suffix),
            self._bound_or_constraints(db),
            self.explicit_variance(db),
            self._default(db),
        )
    }

    pub(super) fn with_identity(self, db: &'db dyn Db, identity: TypeVarIdentity<'db>) -> Self {
        Self::new(
            db,
            identity,
            self._bound_or_constraints(db),
            self.explicit_variance(db),
            self._default(db),
        )
    }

    pub(crate) fn name(self, db: &'db dyn Db) -> &'db Name {
        self.identity(db).name(db)
    }

    pub(crate) fn definition(self, db: &'db dyn Db) -> Option<Definition<'db>> {
        self.identity(db).definition(db)
    }

    pub fn kind(self, db: &'db dyn Db) -> TypeVarKind<'db> {
        self.identity(db).kind(db)
    }

    pub(crate) fn is_self(self, db: &'db dyn Db) -> bool {
        matches!(self.kind(db), TypeVarKind::TypingSelf { .. })
    }

    pub(crate) fn is_paramspec(self, db: &'db dyn Db) -> bool {
        self.kind(db).is_paramspec()
    }

    pub(crate) fn is_typevartuple(self, db: &'db dyn Db) -> bool {
        self.kind(db).is_typevartuple()
    }

    pub(crate) fn upper_bound(
        self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
    ) -> Option<Type<'db>> {
        if let Some(TypeVarBoundOrConstraints::UpperBound(ty)) = self.bound_or_constraints(db, env)
        {
            Some(ty)
        } else {
            None
        }
    }

    /// A simple type variable has no bound, constraints, or default.
    pub(super) fn is_simple(self, db: &'db dyn Db) -> bool {
        match self.kind(db) {
            TypeVarKind::LegacyTypeVar | TypeVarKind::Pep695TypeVar => {
                self._bound_or_constraints(db).is_none() && self._default(db).is_none()
            }
            _ => false,
        }
    }

    /// Returns whether this type variable has constraints without evaluating a lazy bound.
    pub(super) fn is_constrained(self, db: &'db dyn Db) -> bool {
        matches!(
            self._bound_or_constraints(db),
            Some(
                TypeVarBoundOrConstraintsEvaluation::Eager(TypeVarBoundOrConstraints::Constraints(
                    _
                )) | TypeVarBoundOrConstraintsEvaluation::LazyConstraints
            )
        )
    }

    pub(crate) fn constraints(
        self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
    ) -> Option<&'db [Type<'db>]> {
        if let Some(TypeVarBoundOrConstraints::Constraints(tuple)) =
            self.bound_or_constraints(db, env)
        {
            Some(tuple.elements(db))
        } else {
            None
        }
    }

    pub(crate) fn bound_or_constraints(
        self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
    ) -> Option<TypeVarBoundOrConstraints<'db>> {
        self._bound_or_constraints(db).and_then(|w| match w {
            TypeVarBoundOrConstraintsEvaluation::Eager(bound_or_constraints) => {
                Some(bound_or_constraints)
            }
            TypeVarBoundOrConstraintsEvaluation::LazyUpperBound => self
                .lazy_bound(db, env)
                .map(TypeVarBoundOrConstraints::UpperBound),
            TypeVarBoundOrConstraintsEvaluation::LazyConstraints => self
                .lazy_constraints(db, env)
                .map(TypeVarBoundOrConstraints::Constraints),
        })
    }

    pub(crate) fn default_type(
        self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
    ) -> Option<Type<'db>> {
        let visitor = TypeVarDefaultVisitor::new(None);
        self.default_type_impl(db, env, &visitor)
    }

    fn default_type_impl(
        self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        visitor: &TypeVarDefaultVisitor<'db>,
    ) -> Option<Type<'db>> {
        visitor.visit(db, self, || {
            self._default(db).and_then(|default| match default {
                TypeVarDefaultEvaluation::Eager(ty) => Some(ty),
                TypeVarDefaultEvaluation::Lazy => self.lazy_default_impl(db, env, visitor),
            })
        })
    }

    fn materialize_impl(
        self,
        db: &'db dyn Db,
        materialization_kind: MaterializationKind,
        visitor: &ApplyTypeMappingVisitor<'_, 'db>,
    ) -> Self {
        Self::new(
            db,
            self.identity(db),
            self._bound_or_constraints(db)
                .and_then(|bound_or_constraints| match bound_or_constraints {
                    TypeVarBoundOrConstraintsEvaluation::Eager(bound_or_constraints) => Some(
                        bound_or_constraints
                            .materialize_impl(db, materialization_kind, visitor)
                            .into(),
                    ),
                    TypeVarBoundOrConstraintsEvaluation::LazyUpperBound => {
                        self.lazy_bound(db, visitor.env).map(|bound| {
                            TypeVarBoundOrConstraints::UpperBound(bound)
                                .materialize_impl(db, materialization_kind, visitor)
                                .into()
                        })
                    }
                    TypeVarBoundOrConstraintsEvaluation::LazyConstraints => {
                        self.lazy_constraints(db, visitor.env).map(|constraints| {
                            TypeVarBoundOrConstraints::Constraints(constraints)
                                .materialize_impl(db, materialization_kind, visitor)
                                .into()
                        })
                    }
                }),
            self.explicit_variance(db),
            self._default(db).and_then(|default| match default {
                TypeVarDefaultEvaluation::Eager(ty) => {
                    Some(ty.materialize(db, materialization_kind, visitor).into())
                }
                TypeVarDefaultEvaluation::Lazy => self
                    .lazy_default(db, visitor.env)
                    .map(|ty| ty.materialize(db, materialization_kind, visitor).into()),
            }),
        )
    }

    fn to_instance(
        self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
    ) -> Option<InstanceProjection<Self>> {
        let bound_or_constraints = match self.bound_or_constraints(db, env)? {
            TypeVarBoundOrConstraints::UpperBound(upper_bound) => upper_bound
                .to_instance(db, env)?
                .map(TypeVarBoundOrConstraints::UpperBound),
            TypeVarBoundOrConstraints::Constraints(constraints) => constraints
                .to_instance(db, env)?
                .map(TypeVarBoundOrConstraints::Constraints),
        };
        let identity = TypeVarIdentity::new(
            db,
            Name::concat(&[self.name(db).as_str(), "'instance"]),
            None, // definition
            self.kind(db),
        );
        Some(bound_or_constraints.map(|bound_or_constraints| {
            Self::new(
                db,
                identity,
                Some(bound_or_constraints.into()),
                self.explicit_variance(db),
                None, // _default
            )
        }))
    }

    fn type_is_self_referential(
        self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        ty: Type<'db>,
        visitor: &TypeVarDefaultVisitor<'db>,
    ) -> bool {
        type SeenTypes<'db> = SmallVec<[TypeIdentity<'db>; 1]>;

        #[derive(Copy, Clone)]
        struct State<'db, 'a> {
            db: &'db dyn Db,
            env: &'a ProgramEnvironment<'db>,
            visitor: &'a TypeVarDefaultVisitor<'db>,
            seen_typevars: &'a RefCell<FxHashSet<TypeVarInstance<'db>>>,
            seen_types: &'a RefCell<SeenTypes<'db>>,
        }

        fn typevar_default_is_self_referential<'db>(
            state: State<'db, '_>,
            typevar: TypeVarInstance<'db>,
            self_identity: TypeVarIdentity<'db>,
        ) -> bool {
            let db = state.db;

            if typevar.identity(db) == self_identity {
                return true;
            }

            if !state.seen_typevars.borrow_mut().insert(typevar) {
                return false;
            }

            typevar
                .default_type_impl(db, state.env, state.visitor)
                .is_some_and(|default_ty| {
                    type_is_self_referential_impl(state, default_ty, self_identity)
                })
        }

        fn type_alias_is_self_referential<'db>(
            state: State<'db, '_>,
            type_alias: TypeAliasType<'db>,
            self_identity: TypeVarIdentity<'db>,
        ) -> bool {
            let db = state.db;
            let specialization = type_alias.specialization(db);
            // A nested specialization can contain self even when its alias body was already visited.
            if let Some(specialization) = specialization {
                if specialization
                    .types(db)
                    .iter()
                    .any(|ty| type_is_self_referential_impl(state, *ty, self_identity))
                {
                    return true;
                }
            } else if let Some(generic_context) = type_alias.generic_context(db)
                && generic_context.variables(db).any(|typevar| {
                    typevar_default_is_self_referential(state, typevar.typevar(db), self_identity)
                })
            {
                return true;
            }

            {
                let mut seen_types = state.seen_types.borrow_mut();
                // The shared recursive identity also stops specializations that keep growing.
                let identity = Type::TypeAlias(type_alias).to_type_identity(db);
                if seen_types.contains(&identity) {
                    return false;
                }
                seen_types.push(identity);
            }

            let value_type = if specialization.is_some() {
                type_alias.value_type(db)
            } else {
                type_alias.raw_value_type(db)
            };
            type_is_self_referential_impl(state, value_type, self_identity)
        }

        fn type_is_self_referential_impl<'db>(
            state: State<'db, '_>,
            ty: Type<'db>,
            self_identity: TypeVarIdentity<'db>,
        ) -> bool {
            let db = state.db;
            any_over_type(db, state.env, ty, false, |inner_ty| match inner_ty {
                Type::TypeVar(bound_typevar) => typevar_default_is_self_referential(
                    state,
                    bound_typevar.typevar(db),
                    self_identity,
                ),
                Type::KnownInstance(KnownInstanceType::TypeVar(typevar)) => {
                    typevar_default_is_self_referential(state, typevar, self_identity)
                }
                Type::TypeAlias(alias) => {
                    type_alias_is_self_referential(state, alias, self_identity)
                }
                Type::Recursive(recursive) => {
                    if recursive.arguments(db).is_some_and(|arguments| {
                        arguments
                            .types(db)
                            .iter()
                            .any(|ty| type_is_self_referential_impl(state, *ty, self_identity))
                    }) {
                        return true;
                    }
                    {
                        let mut seen_types = state.seen_types.borrow_mut();
                        let identity = Type::Recursive(recursive).to_type_identity(db);
                        if seen_types.contains(&identity) {
                            return false;
                        }
                        seen_types.push(identity);
                    }
                    type_is_self_referential_impl(
                        state,
                        recursive.unfold(db, state.env).into_type(),
                        self_identity,
                    )
                }
                Type::KnownInstance(KnownInstanceType::TypeAliasType(alias)) => {
                    type_alias_is_self_referential(state, alias, self_identity)
                }
                _ => false,
            })
        }

        let seen_typevars = RefCell::new(FxHashSet::default());
        let seen_types = RefCell::new(SeenTypes::new());

        let state = State {
            db,
            env,
            visitor,
            seen_typevars: &seen_typevars,
            seen_types: &seen_types,
        };

        type_is_self_referential_impl(state, ty, self.identity(db))
    }

    /// Returns the "unchecked" upper bound of a type variable instance.
    /// `lazy_bound` checks if the upper bound type is generic (generic upper bound is not allowed).
    #[salsa::tracked(
        returns(copy),
        cycle_fn=lazy_bound_cycle_recover,
        cycle_initial=|_, _, _, _| None,
        heap_size=ruff_memory_usage::heap_size
    )]
    fn lazy_bound_unchecked(self, db: &'db dyn Db) -> Option<Type<'db>> {
        let definition = self.definition(db)?;
        let program_file = definition.program_file(db);
        let python_file = program_file.python_file(db);
        let module = parsed_module(db, python_file).load(db);
        let ty = match definition.kind(db) {
            // PEP 695 typevar
            DefinitionKind::TypeVar(typevar) => {
                let typevar_node = typevar.node(&module);
                definition_expression_type(db, definition, typevar_node.bound.as_ref()?)
            }
            // legacy typevar
            DefinitionKind::Assignment(assignment) => {
                let call_expr = assignment.value(&module).as_call_expr()?;
                let expr = &call_expr.arguments.find_keyword("bound")?.value;
                definition_expression_type(db, definition, expr)
            }
            _ => return None,
        };

        Some(ty)
    }

    fn lazy_bound(self, db: &'db dyn Db, env: &ProgramEnvironment<'db>) -> Option<Type<'db>> {
        let bound = self.lazy_bound_unchecked(db)?;

        if bound.has_typevar_or_typevar_instance(db, env) {
            return None;
        }

        Some(bound)
    }

    /// Returns the "unchecked" constraints of a type variable instance.
    /// `lazy_constraints` checks if any of the constraint types are generic (generic constraints are not allowed).
    #[salsa::tracked(
        returns(copy),
        cycle_fn=lazy_constraints_cycle_recover,
        cycle_initial=|_, _, _, _| None,
        heap_size=ruff_memory_usage::heap_size
    )]
    fn lazy_constraints_unchecked(self, db: &'db dyn Db) -> Option<TypeVarConstraints<'db>> {
        let definition = self.definition(db)?;
        let program_file = definition.program_file(db);
        let python_file = program_file.python_file(db);
        let env = ProgramEnvironment::from_file(program_file);
        let module = parsed_module(db, python_file).load(db);
        let constraints = match definition.kind(db) {
            // PEP 695 typevar
            DefinitionKind::TypeVar(typevar) => {
                let typevar_node = typevar.node(&module);
                let bound =
                    definition_expression_type(db, definition, typevar_node.bound.as_ref()?);
                if let Some(tuple) = bound.tuple_instance_spec(db, &env)
                    && let Tuple::Fixed(tuple) = tuple.into_owned()
                {
                    TypeVarConstraints::new(db, tuple.owned_elements())
                } else {
                    TypeVarConstraints::new(db, [Type::unknown()].as_slice())
                }
            }
            // legacy typevar
            DefinitionKind::Assignment(assignment) => {
                let call_expr = assignment.value(&module).as_call_expr()?;
                TypeVarConstraints::new(
                    db,
                    call_expr
                        .arguments
                        .args
                        .iter()
                        .skip(1)
                        .map(|arg| definition_expression_type(db, definition, arg))
                        .collect::<Box<_>>(),
                )
            }
            _ => return None,
        };

        Some(constraints)
    }

    fn lazy_constraints(
        self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
    ) -> Option<TypeVarConstraints<'db>> {
        let constraints = self.lazy_constraints_unchecked(db)?;

        if constraints
            .elements(db)
            .iter()
            .any(|ty| ty.has_typevar_or_typevar_instance(db, env))
        {
            return None;
        }

        Some(constraints)
    }

    /// Returns the "unchecked" default type of a type variable instance.
    /// `lazy_default` checks if the default type is not self-referential.
    #[salsa::tracked(returns(copy), cycle_initial=|_, id, _, _| Some(Type::divergent(id)), cycle_fn=lazy_default_cycle_recover, heap_size=ruff_memory_usage::heap_size)]
    fn lazy_default_unchecked(self, db: &'db dyn Db) -> Option<Type<'db>> {
        fn convert_type_to_paramspec_value<'db>(db: &'db dyn Db, ty: Type<'db>) -> Type<'db> {
            let parameters = match ty {
                Type::NominalInstance(nominal_instance)
                    if nominal_instance.has_known_class(db, KnownClass::EllipsisType) =>
                {
                    Parameters::gradual_form()
                }
                Type::NominalInstance(nominal_instance) => nominal_instance
                    .own_tuple_spec(db)
                    .map_or_else(Parameters::unknown, |tuple_spec| {
                        match tuple_spec.as_ref() {
                            Tuple::Fixed(tuple) => {
                                Parameters::standard(tuple.iter_all_elements().map(|ty| {
                                    Parameter::positional_only(None).with_annotated_type(ty)
                                }))
                            }
                            // A `ParamSpec` default cannot contain a variable-length tuple, so this
                            // branch only recovers from an invalid type expression.
                            Tuple::Variable(_) => Parameters::unknown(),
                        }
                    }),
                Type::Dynamic(dynamic) => match dynamic {
                    DynamicType::Todo(_) => Parameters::todo(),
                    DynamicType::Any
                    | DynamicType::Unknown
                    | DynamicType::UnknownGeneric(_)
                    | DynamicType::UnspecializedTypeVar
                    | DynamicType::UnknownLambdaParameter
                    | DynamicType::InvalidConcatenateUnknown
                    | DynamicType::AmbiguousOverload
                    | DynamicType::Widened(_) => Parameters::unknown(),
                },
                Type::Divergent(_) => Parameters::unknown(),
                Type::TypeVar(typevar) if typevar.is_paramspec(db) => {
                    return ty;
                }
                Type::KnownInstance(KnownInstanceType::TypeVar(typevar))
                    if typevar.is_paramspec(db) =>
                {
                    return ty;
                }
                _ => Parameters::unknown(),
            };
            Type::paramspec_value_callable(db, parameters)
        }

        let definition = self.definition(db)?;
        let program_file = definition.program_file(db);
        let python_file = program_file.python_file(db);
        let module = parsed_module(db, python_file).load(db);
        let ty = match definition.kind(db) {
            // PEP 695 typevar
            DefinitionKind::TypeVar(typevar) => {
                let typevar_node = typevar.node(&module);
                definition_expression_type(db, definition, typevar_node.default.as_ref()?)
            }
            // legacy typevar / ParamSpec
            DefinitionKind::Assignment(assignment) => {
                let call_expr = assignment.value(&module).as_call_expr()?;
                let func_ty = definition_expression_type(db, definition, &call_expr.func);
                let known_class = func_ty.as_class_literal().and_then(|cls| cls.known(db));
                let expr = &call_expr.arguments.find_keyword("default")?.value;
                let default_type = definition_expression_type(db, definition, expr);
                if matches!(
                    known_class,
                    Some(KnownClass::ParamSpec | KnownClass::ExtensionsParamSpec)
                ) {
                    convert_type_to_paramspec_value(db, default_type)
                } else {
                    default_type
                }
            }
            // PEP 695 ParamSpec
            DefinitionKind::ParamSpec(paramspec) => {
                let paramspec_node = paramspec.node(&module);
                let default_ty =
                    definition_expression_type(db, definition, paramspec_node.default.as_ref()?);
                convert_type_to_paramspec_value(db, default_ty)
            }
            // PEP 695 TypeVarTuple
            DefinitionKind::TypeVarTuple(typevartuple) => {
                let typevartuple_node = typevartuple.node(&module);
                definition_expression_type(db, definition, typevartuple_node.default.as_ref()?)
            }
            _ => return None,
        };

        Some(ty)
    }

    fn lazy_default(self, db: &'db dyn Db, env: &ProgramEnvironment<'db>) -> Option<Type<'db>> {
        let visitor = TypeVarDefaultVisitor::new(None);
        self.lazy_default_impl(db, env, &visitor)
    }

    fn lazy_default_impl(
        self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        visitor: &TypeVarDefaultVisitor<'db>,
    ) -> Option<Type<'db>> {
        let default = self.lazy_default_unchecked(db)?;

        // Unlike bounds/constraints, default types are allowed to be generic
        // (https://typing.python.org/en/latest/spec/generics.html#defaults-for-type-parameters).
        // Here we simply check for non-self-referential.
        // TODO: We should also check for non-forward references.
        if self.type_is_self_referential(db, env, default, visitor) {
            return None;
        }

        Some(default)
    }

    pub fn bind_pep695(self, db: &'db dyn Db) -> Option<BoundTypeVarInstance<'db>> {
        if !matches!(
            self.identity(db).kind(db),
            TypeVarKind::Pep695TypeVar | TypeVarKind::Pep695ParamSpec
        ) {
            return None;
        }
        let typevar_definition = self.definition(db)?;
        let index = semantic_index(db, typevar_definition.program_file(db));
        let (_, child) = index
            .child_scopes(typevar_definition.file_scope(db))
            .next()?;
        GenericContext::of_node(db, child.node(), index)?.binds_typevar(db, self)
    }
}

/// A numeric offset that distinguishes occurrences within a typevar binding.
///
/// Inferability is determined by membership in a [`TypeVarSet`].
#[derive(Clone, Copy, Debug, Default, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub(crate) struct TypeVarNonce(u32);

// This type does not have any heap storage.
impl get_size2::GetSize for TypeVarNonce {}

impl TypeVarNonce {
    pub(crate) const NONE: Self = Self(0);
    const FIRST: Self = Self(1);

    pub(crate) const fn value(self) -> u32 {
        self.0
    }

    fn increment(self) -> Self {
        Self(
            self.0
                .checked_add(1)
                .expect("exhausted bound typevar freshness nonces"),
        )
    }

    fn add(self, delta: u32) -> Self {
        Self(
            self.0
                .checked_add(delta)
                .expect("exhausted bound typevar freshness nonces"),
        )
    }
}

/// How to distinguish a signature's binders from other occurrences of the same declaration.
#[derive(Clone, Copy, Debug, Eq, PartialEq, get_size2::GetSize)]
pub enum TypeVarFreshening<'db> {
    Offset(u32),
    Capture(BoundTypeVarIdentity<'db>),
}

/// A capture pairs the original binding context with the receiving ParamSpec's identity.
/// Repeated derivations share the same binding, even across materializations of its bounds.
///
/// TODO: Revisit why a captured parameter list carries the callback's
/// entire generic context. For example, when we match `[T]() -> list[T]`
/// against `Callable[P, list[Callable[P, int]]]`, `P` captures an empty
/// parameter list. Substituting it into `Callable[P, int]` should give
/// `() -> int`. Today we get `[T]() -> int`, even though that callable
/// never uses `T`. Comparing it again can freshen `T` indefinitely, so
/// we use the receiving ParamSpec to recognize the same binding each time.
///
/// With scoped existentials [1], we should be able to express the match
/// as "there exists a `T` such that `P = []` and `T = Callable[P, int]`".
/// Then `T` stays bound around the comparison, and substituting `P` only
/// supplies the parameters. We still need to preserve the binder when
/// forwarding the whole `[T]() -> list[T]` signature, since its return
/// type uses `T`.
///
/// [1]: https://github.com/astral-sh/ruff/pull/29027
#[salsa::interned(debug, heap_size=ruff_memory_usage::heap_size)]
struct CapturedBinding<'db> {
    #[returns(copy)]
    context: BindingContext<'db>,
    #[returns(copy)]
    paramspec: BoundTypeVarIdentity<'db>,
}

impl get_size2::GetSize for CapturedBinding<'_> {}

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, get_size2::GetSize, salsa::SalsaValue)]
enum BindingOrigin<'db> {
    Original(BindingContext<'db>),
    Captured(CapturedBinding<'db>),
}

/// Generates fresh identities when a call repeats a generic context or calls it recursively.
#[derive(Debug)]
pub(crate) struct TypeVarNonceGenerator<'db> {
    next: Cell<TypeVarNonce>,
    seen: RefCell<FxHashSet<GenericContext<'db>>>,
    call_site_scope: Option<ScopeId<'db>>,
}

impl Default for TypeVarNonceGenerator<'_> {
    fn default() -> Self {
        Self::new(None)
    }
}

impl<'db> TypeVarNonceGenerator<'db> {
    pub(crate) fn new(call_site_scope: Option<ScopeId<'db>>) -> Self {
        Self {
            next: Cell::new(TypeVarNonce::FIRST),
            seen: RefCell::default(),
            call_site_scope,
        }
    }

    pub(crate) fn should_freshen(
        &self,
        db: &'db dyn Db,
        generic_context: GenericContext<'db>,
    ) -> bool {
        // Only an unmerged context from an enclosing definition represents a recursive call.
        let matches_enclosing = self.call_site_scope.is_some_and(|scope| {
            let mut contexts = generic_context
                .variables(db)
                .map(|typevar| typevar.binding_context(db));
            let Some(first @ BindingContext::Definition(definition)) = contexts.next() else {
                return false;
            };
            let file = scope.program_file(db);
            definition.program_file(db) == file
                && contexts.all(|other| other == first)
                && enclosing_binding_contexts(db, semantic_index(db, file), scope.file_scope_id(db))
                    .any(|enclosing| enclosing == first)
        });
        matches_enclosing || !self.seen.borrow_mut().insert(generic_context)
    }

    pub(crate) fn next(&self) -> TypeVarNonce {
        let nonce = self.next.get();
        self.next.set(nonce.increment());
        nonce
    }
}

/// Returns a freshening delta if a binder would collide with an occurrence in `types`.
pub(super) fn freshening_delta<'db>(
    db: &'db dyn Db,
    types: impl IntoIterator<Item = Type<'db>>,
    generic_context: GenericContext<'db>,
) -> Option<u32> {
    struct Freshness<'a, 'db> {
        env: &'a ProgramEnvironment<'db>,
        binders: GenericContext<'db>,
        seen: TypeCollector<'db>,
        collides: Cell<bool>,
        max: Cell<TypeVarNonce>,
    }

    impl<'db> TypeVisitor<'db> for Freshness<'_, 'db> {
        fn program_environment(&self) -> &ProgramEnvironment<'db> {
            self.env
        }
        fn should_visit_lazy_type_attributes(&self) -> bool {
            false
        }

        fn visit_type_alias_type(&self, db: &'db dyn Db, alias: TypeAliasType<'db>) {
            // Separate the arguments from the definition so recursion through a growing
            // specialization cannot keep introducing new types to visit.
            walk_type_alias_arguments(db, alias, self);
            self.visit_type(db, alias.raw_value_type(db));
        }

        fn visit_recursive_type(&self, db: &'db dyn Db, recursive: RecursiveType<'db>) {
            if let Some(arguments) = recursive.arguments(db) {
                walk_specialization_types(db, arguments, self);
            }
        }

        fn visit_type(&self, db: &'db dyn Db, ty: Type<'db>) {
            if let Type::TypeVar(var) = ty {
                let id = var.identity(db);
                if self.binders.contains(db, id) {
                    self.collides.set(true);
                } else if !self.binders.variables(db).any(|binder| {
                    binder.identity(db).binder_without_offset() == id.binder_without_offset()
                }) {
                    return;
                }
                self.max.set(self.max.get().max(id.freshness));
            } else {
                walk_type_with_recursion_guard(db, ty, self, &self.seen);
            }
        }
    }

    let env = ProgramEnvironment::from_program(generic_context.program(db));
    let visitor = Freshness {
        env: &env,
        binders: generic_context,
        seen: TypeCollector::default(),
        collides: Cell::new(false),
        max: Cell::new(TypeVarNonce::NONE),
    };
    for ty in types {
        visitor.visit_type(db, ty);
    }
    visitor
        .collides
        .get()
        .then(|| visitor.max.get().increment().value())
}

/// A type variable that has been bound to a generic context, and which can be specialized to a
/// concrete type.
#[salsa::interned(
    debug,
    constructor = new_internal,
    heap_size = ruff_memory_usage::heap_size
)]
pub struct BoundTypeVarInstance<'db> {
    #[returns(copy)]
    pub typevar: TypeVarInstance<'db>,
    // This duplicates the source-level identity accessible through `typevar`, but keeps
    // `identity()` to a single interned-field read. Storing only the occurrence-specific fields
    // and reconstructing the full identity regresses hot-path project benchmarks.
    #[returns(copy)]
    identity_inner: BoundTypeVarIdentity<'db>,
}

// The Salsa heap is tracked separately.
impl get_size2::GetSize for BoundTypeVarInstance<'_> {}

impl<'db> BoundTypeVarInstance<'db> {
    pub(crate) fn new(
        db: &'db dyn Db,
        typevar: TypeVarInstance<'db>,
        binding_context: BindingContext<'db>,
        paramspec_attr: Option<ParamSpecAttrKind>,
        freshness: TypeVarNonce,
    ) -> Self {
        let identity = BoundTypeVarIdentity {
            identity: typevar.identity(db),
            origin: BindingOrigin::Original(binding_context),
            paramspec_attr,
            freshness,
        };
        Self::new_internal(db, typevar, identity)
    }

    pub(super) fn binding_context(self, db: &'db dyn Db) -> BindingContext<'db> {
        self.identity(db).binding_context(db)
    }

    pub(super) fn paramspec_attr(self, db: &'db dyn Db) -> Option<ParamSpecAttrKind> {
        self.identity(db).paramspec_attr
    }

    pub(super) fn is_fresh(self, db: &'db dyn Db) -> bool {
        let identity = self.identity(db);
        identity.freshness != TypeVarNonce::NONE
            || matches!(identity.origin, BindingOrigin::Captured(_))
    }

    pub(super) fn with_typevar(self, db: &'db dyn Db, typevar: TypeVarInstance<'db>) -> Self {
        let identity = BoundTypeVarIdentity {
            identity: typevar.identity(db),
            ..self.identity(db)
        };
        Self::new_internal(db, typevar, identity)
    }

    pub(crate) fn with_name_suffix(self, db: &'db dyn Db, suffix: &str) -> Self {
        self.with_typevar(db, self.typevar(db).with_name_suffix(db, suffix))
    }

    /// Get the identity of this bound typevar occurrence.
    ///
    /// The identity is preserved when materializing bounds and constraints.
    pub(crate) fn identity(self, db: &'db dyn Db) -> BoundTypeVarIdentity<'db> {
        self.identity_inner(db)
    }

    pub(crate) fn name(self, db: &'db dyn Db) -> &'db Name {
        self.typevar(db).name(db)
    }

    pub(crate) fn kind(self, db: &'db dyn Db) -> TypeVarKind<'db> {
        self.identity(db).kind(db)
    }

    /// The type argument to use when this parameter has an unknown value.
    pub(super) fn unknown_value(self, db: &'db dyn Db, env: &ProgramEnvironment<'db>) -> Type<'db> {
        match self.kind(db) {
            TypeVarKind::LegacyTypeVarTuple | TypeVarKind::Pep695TypeVarTuple => {
                Type::homogeneous_tuple(db, env, Type::unknown())
            }
            TypeVarKind::LegacyParamSpec | TypeVarKind::Pep695ParamSpec => {
                Type::paramspec_value_callable(db, Parameters::unknown())
            }
            _ => Type::unknown(),
        }
    }

    pub(crate) fn domain(self, db: &'db dyn Db) -> TypeVarDomain {
        let identity = self.identity(db);
        let kind = identity.kind(db);
        if kind.is_paramspec() && identity.paramspec_attr.is_none() {
            TypeVarDomain::ParameterSignature
        } else if kind.is_typevartuple() {
            TypeVarDomain::TypeTuple
        } else {
            TypeVarDomain::Type
        }
    }

    pub(crate) fn is_paramspec(self, db: &'db dyn Db) -> bool {
        self.kind(db).is_paramspec()
    }

    pub(crate) fn is_typevartuple(self, db: &'db dyn Db) -> bool {
        self.kind(db).is_typevartuple()
    }

    /// Returns the bounds or constraints of this typevar. If the typevar is unbounded, returns
    /// `object` as its upper bound.
    pub(crate) fn require_bound_or_constraints(
        self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
    ) -> TypeVarBoundOrConstraints<'db> {
        self.typevar(db)
            .bound_or_constraints(db, env)
            .unwrap_or_else(|| TypeVarBoundOrConstraints::UpperBound(self.domain(db).top(db)))
    }

    /// Whether every valid specialization of this variable is also valid for `other`.
    pub(super) fn can_specialize_typevar(
        self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        other: Self,
    ) -> bool {
        if self == other {
            return true;
        }
        if self.domain(db) != other.domain(db) {
            return false;
        }
        match other.typevar(db).bound_or_constraints(db, env) {
            None => true,
            Some(TypeVarBoundOrConstraints::UpperBound(bound)) => {
                // For example, `list[int]` is permitted by a `list[Any]` bound.
                Type::TypeVar(self).is_subtype_of(db, env, bound.top_materialization(db, env))
            }
            Some(TypeVarBoundOrConstraints::Constraints(allowed)) => {
                let Some(TypeVarBoundOrConstraints::Constraints(actual)) =
                    self.typevar(db).bound_or_constraints(db, env)
                else {
                    return false;
                };
                actual.is_subset_of(db, env, allowed)
            }
        }
    }

    /// Returns a new bound typevar instance with the given `ParamSpec` attribute set.
    ///
    /// This method will also set an appropriate upper bound on the typevar, based on the
    /// attribute kind. For `P.args`, the upper bound will be `tuple[object, ...]`, and for
    /// `P.kwargs`, the upper bound will be `Top[dict[str, Any]]`.
    ///
    /// It's the caller's responsibility to ensure that this method is only called on a `ParamSpec`
    /// type variable.
    pub(crate) fn with_paramspec_attr(self, db: &'db dyn Db, kind: ParamSpecAttrKind) -> Self {
        debug_assert!(
            self.is_paramspec(db),
            "Expected a ParamSpec, got {:?}",
            self.kind(db)
        );

        let env = ProgramEnvironment::from_program(self.binding_context(db).program(db));
        let upper_bound = TypeVarBoundOrConstraints::UpperBound(match kind {
            ParamSpecAttrKind::Args => Type::homogeneous_tuple(db, &env, Type::object()),
            ParamSpecAttrKind::Kwargs => KnownClass::Dict
                .to_specialized_instance(
                    db,
                    &env,
                    &[KnownClass::Str.to_instance(db, &env), Type::any()],
                )
                .top_materialization(db, &env),
        });

        let typevar = self.typevar(db);
        let typevar = TypeVarInstance::new(
            db,
            typevar.identity(db),
            Some(TypeVarBoundOrConstraintsEvaluation::Eager(upper_bound)),
            typevar.explicit_variance(db),
            None, // `P.args` and `P.kwargs` cannot have defaults even though `P` can
        );

        let mut identity = self.identity(db);
        identity.paramspec_attr = Some(kind);
        Self::new_internal(db, typevar, identity)
    }

    /// Returns a new bound typevar instance without any `ParamSpec` attribute set.
    ///
    /// This method will also remove any upper bound that was set by `with_paramspec_attr`. This
    /// means that the returned typevar will have no upper bound or constraints.
    ///
    /// It's the caller's responsibility to ensure that this method is only called on a `ParamSpec`
    /// type variable.
    pub(crate) fn without_paramspec_attr(self, db: &'db dyn Db) -> Self {
        debug_assert!(
            self.is_paramspec(db),
            "Expected a ParamSpec, got {:?}",
            self.kind(db)
        );

        let typevar = self.typevar(db);
        Self::new_internal(
            db,
            TypeVarInstance::new(
                db,
                typevar.identity(db),
                None, // Remove the upper bound set by `with_paramspec_attr`
                typevar.explicit_variance(db),
                None, // `P.args` and `P.kwargs` cannot have defaults even though `P` can
            ),
            self.identity(db).binder(),
        )
    }

    /// Returns whether two bound typevars represent the same occurrence, regardless of e.g.
    /// differences in their bounds or constraints due to materialization.
    pub(crate) fn is_same_typevar_as(self, db: &'db dyn Db, other: Self) -> bool {
        self == other || self.identity(db) == other.identity(db)
    }

    /// Create a new PEP 695 type variable that can be used in signatures
    /// of synthetic generic functions.
    pub(crate) fn synthetic(
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        name: Name,
        variance: TypeVarVariance,
    ) -> Self {
        let identity = TypeVarIdentity::new(
            db,
            name,
            None, // definition
            TypeVarKind::Pep695TypeVar,
        );
        let typevar = TypeVarInstance::new(
            db,
            identity,
            None, // _bound_or_constraints
            Some(variance),
            None, // _default
        );
        Self::new(
            db,
            typevar,
            BindingContext::Synthetic(env.program(db)),
            None,
            TypeVarNonce::NONE,
        )
    }

    /// Create a synthetic `Self` type variable with the given origin and upper bound.
    ///
    /// The origin is separate from the upper bound so that specializing or materializing the
    /// bound does not change the source identity.
    pub(crate) fn synthetic_self(
        db: &'db dyn Db,
        origin: SelfTypeVarOrigin<'db>,
        upper_bound: Type<'db>,
        binding_context: BindingContext<'db>,
    ) -> Self {
        let identity = TypeVarIdentity::new(
            db,
            Name::new_static("Self"),
            None, // definition
            TypeVarKind::TypingSelf { origin },
        );
        let typevar = TypeVarInstance::new(
            db,
            identity,
            Some(TypeVarBoundOrConstraints::UpperBound(upper_bound).into()),
            Some(TypeVarVariance::Invariant),
            None, // _default
        );
        Self::new(db, typevar, binding_context, None, TypeVarNonce::NONE)
    }

    /// Applies a specialization to this occurrence's declared upper bound or constraints, if any.
    fn apply_specialization_to_bound_or_constraints(
        self,
        db: &'db dyn Db,
        specialization: Specialization<'db>,
        env: &ProgramEnvironment<'db>,
    ) -> Self {
        let mapping =
            TypeMapping::ApplySpecialization(ApplySpecialization::specialization(specialization));
        let visitor = ApplyTypeMappingVisitor::new(env);
        self.apply_type_mapping_to_bound_or_constraints(db, &mapping, &visitor)
    }

    fn apply_type_mapping_to_bound_or_constraints(
        self,
        db: &'db dyn Db,
        type_mapping: &TypeMapping<'_, 'db>,
        visitor: &ApplyTypeMappingVisitor<'_, 'db>,
    ) -> Self {
        self.map_bound_or_constraints(db, |original| {
            original.map(|original| original.apply_type_mapping_impl(db, type_mapping, visitor))
        })
    }

    /// Returns an identical type variable with its `TypeVarBoundOrConstraints` mapped by the
    /// provided closure.
    pub(crate) fn map_bound_or_constraints(
        self,
        db: &'db dyn Db,
        f: impl FnOnce(Option<TypeVarBoundOrConstraints<'db>>) -> Option<TypeVarBoundOrConstraints<'db>>,
    ) -> Self {
        let env = ProgramEnvironment::from_program(self.binding_context(db).program(db));
        let typevar = self.typevar(db);
        let original_bound_or_constraints = typevar.bound_or_constraints(db, &env);
        let bound_or_constraints = f(original_bound_or_constraints);
        if bound_or_constraints == original_bound_or_constraints {
            return self;
        }
        let typevar = TypeVarInstance::new(
            db,
            typevar.identity(db),
            bound_or_constraints.map(TypeVarBoundOrConstraintsEvaluation::Eager),
            typevar.explicit_variance(db),
            typevar._default(db),
        );

        self.with_typevar(db, typevar)
    }

    pub(crate) fn variance_with_polarity(
        self,
        db: &'db dyn Db,
        polarity: TypeVarVariance,
    ) -> TypeVarVariance {
        let _span = tracing::trace_span!("variance_with_polarity").entered();

        match self.typevar(db).explicit_variance(db) {
            Some(explicit_variance) => explicit_variance.compose(polarity),
            None => match self.binding_context(db) {
                BindingContext::Definition(definition) => polarity.compose_thunk(|| {
                    let env = ProgramEnvironment::from_definition(definition);
                    match binding_type(db, definition)
                        .variance_of(db, &env, self.identity(db))
                        .evaluate(db)
                    {
                        // When both directions are valid, the typing spec selects covariance.
                        TypeVarVariance::Bivariant => TypeVarVariance::Covariant,
                        variance => variance,
                    }
                }),
                BindingContext::Synthetic(_) => TypeVarVariance::Invariant,
            },
        }
    }

    pub fn variance(self, db: &'db dyn Db) -> TypeVarVariance {
        self.variance_with_polarity(db, TypeVarVariance::Covariant)
    }

    pub(super) fn apply_type_mapping_impl<'a>(
        self,
        db: &'db dyn Db,
        type_mapping: &TypeMapping<'a, 'db>,
        visitor: &ApplyTypeMappingVisitor<'_, 'db>,
    ) -> Type<'db> {
        let mapped_specialization_type =
            |specialization: &ApplySpecialization<'a, 'db>| -> Option<Type<'db>> {
                let typevar = if self.is_paramspec(db) {
                    self.without_paramspec_attr(db)
                } else {
                    self
                };
                specialization.get(db, typevar).map(|ty| {
                    if let Some(attr) = self.paramspec_attr(db)
                        && let Type::TypeVar(typevar) = ty
                        && typevar.is_paramspec(db)
                    {
                        return Type::TypeVar(typevar.with_paramspec_attr(db, attr));
                    }
                    ty
                })
            };

        let possibly_apply_to_self = |specialization: &ApplySpecialization<'a, 'db>| {
            if self.typevar(db).is_self(db)
                && specialization.specialize_self_domain()
                && let Some(specialization) = specialization.as_specialization(db)
            {
                // Bound specialization always starts a separate traversal using only the
                // enclosing environment, so its result is independent of the mapping mode.
                if let Some(cached) = visitor.specialized_self.get()
                    && cached.original == self
                    && cached.specialization == specialization
                {
                    return Type::TypeVar(cached.result);
                }
                let result = self.apply_specialization_to_bound_or_constraints(
                    db,
                    specialization,
                    visitor.env,
                );
                visitor.specialized_self.set(Some(super::SpecializedSelf {
                    original: self,
                    specialization,
                    result,
                }));
                Type::TypeVar(result)
            } else {
                Type::TypeVar(self)
            }
        };

        match type_mapping {
            TypeMapping::ApplySpecialization(specialization) => {
                mapped_specialization_type(specialization)
                    .unwrap_or_else(|| possibly_apply_to_self(specialization))
            }
            TypeMapping::ApplySpecializationWithMaterialization {
                specialization,
                materialization_kind,
            } => mapped_specialization_type(specialization)
                .map(|mapped| {
                    // Only materialize if the specialization actually substituted this
                    // typevar with a different type. A typevar that maps back to itself
                    // hasn't been substituted and should not be materialized.
                    if mapped == Type::TypeVar(self) {
                        mapped
                    } else {
                        let env = visitor.env;
                        // Materialization uses a different mapping mode. Reuse of the outer
                        // visitor can incorrectly hit a cache entry from specialization.
                        let materialization_visitor = visitor.for_new_materialization_root();
                        let materialized =
                            mapped.materialize(db, *materialization_kind, &materialization_visitor);

                        if *materialization_kind == MaterializationKind::Top
                            && !materialization_visitor.is_equivalent_to_materialization(
                                db,
                                mapped,
                                materialized,
                            )
                            && let Some(upper_bound) = self.top_materialized_upper_bound(db)
                        {
                            IntersectionType::from_two_elements(db, env, materialized, upper_bound)
                        } else {
                            materialized
                        }
                    }
                })
                .unwrap_or_else(|| possibly_apply_to_self(specialization)),
            TypeMapping::BindSelf(binding) => {
                if binding.should_bind(db, self) {
                    binding.self_type()
                } else {
                    Type::TypeVar(self)
                }
            }
            TypeMapping::ReplaceSelf {
                new_origin,
                new_upper_bound,
            } => {
                if self.typevar(db).is_self(db) {
                    Type::TypeVar(BoundTypeVarInstance::synthetic_self(
                        db,
                        *new_origin,
                        *new_upper_bound,
                        self.binding_context(db),
                    ))
                } else {
                    Type::TypeVar(self)
                }
            }
            TypeMapping::FreshenBoundTypeVars {
                generic_context,
                freshening,
            } => visitor.visit(db, Type::TypeVar(self), type_mapping, || {
                let mut identity = self.identity(db);
                if generic_context.contains(db, identity) {
                    identity.freshen(db, *freshening);
                }
                // Bounds and defaults can mention this context's typevars even when the
                // typevar itself belongs to another context.
                Type::TypeVar(self.freshen_with_mapping(db, identity, type_mapping, visitor))
            }),
            TypeMapping::Promote(..)
            | TypeMapping::ReplaceParameterDefaults
            | TypeMapping::BindLegacyTypevars(_)
            | TypeMapping::EagerExpansion
            | TypeMapping::GeneralizeLocalTypes(_)
            | TypeMapping::RescopeReturnCallables(_)
            | TypeMapping::ApplyRecursiveSubstitution(_)
            | TypeMapping::WidenRecursiveInference(_) => Type::TypeVar(self),
            TypeMapping::Materialize(materialization_kind) => {
                if visitor.materialize_typevar_bounds_and_defaults {
                    Type::TypeVar(self.materialize_impl(db, *materialization_kind, visitor))
                } else {
                    Type::TypeVar(self)
                }
            }
        }
    }

    /// Returns the static upper bound used when materializing a gradual type argument.
    ///
    /// Constraints are unioned only when materializing an exposed member, where their union is a
    /// valid conservative upper bound. A bound may recursively refer to its own generic class,
    /// either directly or through other bounds. Such a bound has no finite static top
    /// materialization, so recover from its cycle without applying an upper bound.
    pub(super) fn top_materialized_upper_bound(self, db: &'db dyn Db) -> Option<Type<'db>> {
        #[salsa::tracked(
            returns(copy),
            cycle_result=|_, _, _| None,
            heap_size=ruff_memory_usage::heap_size
        )]
        fn top_materialized_upper_bound_inner<'db>(
            db: &'db dyn Db,
            bound_typevar: BoundTypeVarInstance<'db>,
        ) -> Option<Type<'db>> {
            let env =
                ProgramEnvironment::from_program(bound_typevar.binding_context(db).program(db));

            bound_typevar
                .typevar(db)
                .bound_or_constraints(db, &env)
                .map(|bound_or_constraints| {
                    bound_or_constraints
                        .as_type(db, &env)
                        .top_materialization(db, &env)
                })
        }

        top_materialized_upper_bound_inner(db, self)
    }
}

pub(super) fn walk_bound_type_var_type<'db, V: visitor::TypeVisitor<'db> + ?Sized>(
    db: &'db dyn Db,
    bound_typevar: BoundTypeVarInstance<'db>,
    visitor: &V,
) {
    visitor.visit_type_var_type(db, bound_typevar.typevar(db));
}

impl<'db> BoundTypeVarInstance<'db> {
    /// Returns the default value of this typevar, recursively applying its binding context to any
    /// other typevars that appear in the default.
    ///
    /// For instance, in
    ///
    /// ```py
    /// T = TypeVar("T")
    /// U = TypeVar("U", default=T)
    ///
    /// # revealed: typing.TypeVar[U = typing.TypeVar[T]]
    /// reveal_type(U)
    ///
    /// # revealed: typing.Generic[T, U = T@C]
    /// class C(reveal_type(Generic[T, U])): ...
    /// ```
    ///
    /// In the first case, the use of `U` is unbound, and so we have a [`TypeVarInstance`], and its
    /// default value (`T`) is also unbound.
    ///
    /// By using `U` in the generic class, it becomes bound, and so we have a
    /// `BoundTypeVarInstance`. As part of binding `U` we must also bind its default value
    /// (resulting in `T@C`).
    pub(crate) fn default_type(self, db: &'db dyn Db) -> Option<Type<'db>> {
        bound_typevar_default_type(db, self)
    }

    fn materialize_impl(
        self,
        db: &'db dyn Db,
        materialization_kind: MaterializationKind,
        visitor: &ApplyTypeMappingVisitor<'_, 'db>,
    ) -> Self {
        self.with_typevar(
            db,
            self.typevar(db)
                .materialize_impl(db, materialization_kind, visitor),
        )
    }

    fn freshen_with_mapping(
        self,
        db: &'db dyn Db,
        identity: BoundTypeVarIdentity<'db>,
        type_mapping: &TypeMapping<'_, 'db>,
        visitor: &ApplyTypeMappingVisitor<'_, 'db>,
    ) -> Self {
        let typevar = self.typevar(db);
        let bound_or_constraints = typevar.bound_or_constraints(db, visitor.env);
        let default = self.default_type(db);

        let mapped_bound_or_constraints = bound_or_constraints.map(|bound_or_constraints| {
            bound_or_constraints.apply_type_mapping_impl(db, type_mapping, visitor)
        });
        let mapped_default = default.map(|ty| {
            ty.apply_type_mapping_impl(db, type_mapping, TypeContext::default(), visitor)
        });
        // Replacing unchanged lazy bounds or defaults with eager values changes the interned
        // typevar even when freshening only needs a new occurrence identity.
        let typevar =
            if mapped_bound_or_constraints == bound_or_constraints && mapped_default == default {
                typevar
            } else {
                TypeVarInstance::new(
                    db,
                    typevar.identity(db),
                    mapped_bound_or_constraints.map(Into::into),
                    typevar.explicit_variance(db),
                    mapped_default.map(Into::into),
                )
            };

        Self::new_internal(db, typevar, identity)
    }

    pub(super) fn to_instance(
        self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
    ) -> Option<InstanceProjection<Self>> {
        Some(
            self.typevar(db)
                .to_instance(db, env)?
                .map(|typevar| self.with_typevar(db, typevar)),
        )
    }
}

/// The kind of element that can be assigned to a typevar.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, get_size2::GetSize)]
pub(crate) enum TypeVarDomain {
    /// "Plain" typevars and `ParamSpec` components (e.g. `P.args` and `P.kwargs`) are mapped to
    /// types
    Type,
    /// `ParamSpec`s are mapped to parameter signatures
    ParameterSignature,
    /// `TypeVarTuple`s are mapped to type tuples
    TypeTuple,
}

impl TypeVarDomain {
    pub(crate) fn bottom(self, db: &dyn Db) -> Type<'_> {
        match self {
            TypeVarDomain::Type => Type::Never,
            TypeVarDomain::ParameterSignature => {
                Type::paramspec_value_callable(db, Parameters::bottom())
            }
            // TODO: Choose the correct top type once we support TypeVarTuple in constraint sets
            TypeVarDomain::TypeTuple => Type::Never,
        }
    }

    pub(crate) fn top(self, db: &dyn Db) -> Type<'_> {
        match self {
            TypeVarDomain::Type => Type::object(),
            TypeVarDomain::ParameterSignature => {
                Type::paramspec_value_callable(db, Parameters::top())
            }
            // TODO: Choose the correct top type once we support TypeVarTuple in constraint sets
            TypeVarDomain::TypeTuple => Type::object(),
        }
    }
}

/// The origin of an implicit `Self` type variable.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, get_size2::GetSize, salsa::SalsaValue)]
pub enum SelfTypeVarOrigin<'db> {
    /// The class that owns this `Self` type variable.
    Class(ClassLiteral<'db>),
    /// A receiver whose type is not yet known, such as when preparing a protocol interface.
    ReceiverPlaceholder,
    /// A synthesized `TypedDict` schema with no defining class.
    SynthesizedTypedDict,
}

/// Whether this typevar was created via the legacy `TypeVar` constructor, using PEP 695 syntax,
/// or an implicit typevar like `Self` was used.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, get_size2::GetSize, salsa::SalsaValue)]
pub enum TypeVarKind<'db> {
    /// `T = TypeVar("T")`
    LegacyTypeVar,
    /// `def foo[T](x: T) -> T: ...`
    Pep695TypeVar,
    /// `typing.Self` or a synthetic `Self` type variable.
    TypingSelf { origin: SelfTypeVarOrigin<'db> },
    /// `P = ParamSpec("P")`
    LegacyParamSpec,
    /// `def foo[**P]() -> None: ...`
    Pep695ParamSpec,
    /// `Ts = TypeVarTuple("Ts")`
    LegacyTypeVarTuple,
    /// `def foo[*Ts]() -> None: ...`
    Pep695TypeVarTuple,
    /// `Alias: typing.TypeAlias = T`
    Pep613Alias,
}

impl TypeVarKind<'_> {
    pub(super) const fn is_pep695(self) -> bool {
        match self {
            Self::Pep695TypeVar | Self::Pep695ParamSpec | Self::Pep695TypeVarTuple => true,
            Self::LegacyTypeVar
            | Self::TypingSelf { .. }
            | Self::LegacyParamSpec
            | Self::LegacyTypeVarTuple
            | Self::Pep613Alias => false,
        }
    }

    pub(super) const fn is_paramspec(self) -> bool {
        matches!(self, Self::LegacyParamSpec | Self::Pep695ParamSpec)
    }

    pub(super) const fn is_typevartuple(self) -> bool {
        matches!(self, Self::LegacyTypeVarTuple | Self::Pep695TypeVarTuple)
    }
}

/// The identity of a type variable.
///
/// This represents the core identity of a typevar, independent of its bounds or constraints. Two
/// typevars have the same identity if they represent the same logical typevar, even if their
/// bounds have been materialized differently.
#[salsa::interned(debug, heap_size=ruff_memory_usage::heap_size)]
pub struct TypeVarIdentity<'db> {
    /// The name of this TypeVar (e.g. `T`)
    #[returns(ref)]
    pub(crate) name: Name,

    /// The type var's definition (None if synthesized)
    #[returns(copy)]
    pub(crate) definition: Option<Definition<'db>>,

    /// The kind of typevar (PEP 695, Legacy, or TypingSelf)
    #[returns(copy)]
    pub(crate) kind: TypeVarKind<'db>,
}

impl get_size2::GetSize for TypeVarIdentity<'_> {}

impl<'db> TypeVarIdentity<'db> {
    fn with_name_suffix(self, db: &'db dyn Db, suffix: &str) -> Self {
        let name = Name::concat(&[self.name(db).as_str(), "'", suffix]);
        Self::new(db, name, self.definition(db), self.kind(db))
    }
}

#[expect(clippy::ref_option)]
fn lazy_bound_cycle_recover<'db>(
    db: &'db dyn Db,
    cycle: &salsa::Cycle,
    previous: &Option<Type<'db>>,
    current: Option<Type<'db>>,
    typevar: TypeVarInstance<'db>,
) -> Option<Type<'db>> {
    // Normalize the bounds/constraints to ensure cycle convergence.
    let current = current?;
    let program_file = typevar
        .definition(db)
        .expect("a lazy TypeVar bound must have a source definition")
        .program_file(db);
    let env = ProgramEnvironment::from_file(program_file);
    Some(match previous {
        Some(prev) => current.cycle_normalized(db, &env, *prev, cycle),
        None => current.recursive_type_normalized(db, &env, cycle),
    })
}

#[allow(clippy::trivially_copy_pass_by_ref)]
#[expect(clippy::ref_option)]
fn lazy_constraints_cycle_recover<'db>(
    db: &'db dyn Db,
    cycle: &salsa::Cycle,
    previous: &Option<TypeVarConstraints<'db>>,
    current: Option<TypeVarConstraints<'db>>,
    typevar: TypeVarInstance<'db>,
) -> Option<TypeVarConstraints<'db>> {
    // Normalize the bounds/constraints to ensure cycle convergence.
    let current = current?;
    let program_file = typevar
        .definition(db)
        .expect("lazy TypeVar constraints must have a source definition")
        .program_file(db);
    let env = ProgramEnvironment::from_file(program_file);
    Some(match previous {
        Some(prev) => current.cycle_normalized(db, &env, *prev, cycle),
        None => current.recursive_type_normalized(db, &env, cycle),
    })
}

#[expect(clippy::ref_option)]
fn lazy_default_cycle_recover<'db>(
    db: &'db dyn Db,
    cycle: &salsa::Cycle,
    previous_default: &Option<Type<'db>>,
    current: Option<Type<'db>>,
    typevar: TypeVarInstance<'db>,
) -> Option<Type<'db>> {
    // Normalize the default to ensure cycle convergence.
    let current = current?;
    let program_file = typevar
        .definition(db)
        .expect("a lazy TypeVar default must have a source definition")
        .program_file(db);
    let env = ProgramEnvironment::from_file(program_file);
    Some(match previous_default {
        Some(prev) => current.cycle_normalized(db, &env, *prev, cycle),
        None => current.recursive_type_normalized(db, &env, cycle),
    })
}

/// Where a type variable is bound and usable.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, get_size2::GetSize, salsa::SalsaValue)]
pub enum BindingContext<'db> {
    /// The definition of the generic class, function, or type alias that binds this typevar.
    Definition(Definition<'db>),
    /// The typevar is synthesized internally, and is not associated with a particular definition
    /// in the source, but is still bound and eligible for specialization inference. Its program
    /// identifies the environment that cannot otherwise be recovered from a source definition.
    Synthetic(Program<'db>),
}

impl<'db> From<Definition<'db>> for BindingContext<'db> {
    fn from(definition: Definition<'db>) -> Self {
        BindingContext::Definition(definition)
    }
}

impl<'db> BindingContext<'db> {
    pub(crate) fn definition(self) -> Option<Definition<'db>> {
        match self {
            BindingContext::Definition(definition) => Some(definition),
            BindingContext::Synthetic(_) => None,
        }
    }

    fn program(self, db: &'db dyn Db) -> Program<'db> {
        match self {
            Self::Definition(definition) => definition.program(db),
            Self::Synthetic(program) => program,
        }
    }

    pub(super) fn name(self, db: &'db dyn Db) -> Option<String> {
        self.definition().and_then(|definition| definition.name(db))
    }
}

#[derive(Copy, Clone, Debug, Hash, PartialEq, Eq, get_size2::GetSize)]
pub(crate) enum ParamSpecAttrKind {
    Args,
    Kwargs,
}

impl ParamSpecAttrKind {
    /// Returns the component represented by a `ParamSpec` attribute name.
    pub(crate) fn from_name(name: &str) -> Option<Self> {
        match name {
            "args" => Some(Self::Args),
            "kwargs" => Some(Self::Kwargs),
            _ => None,
        }
    }
}

impl std::fmt::Display for ParamSpecAttrKind {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ParamSpecAttrKind::Args => f.write_str("args"),
            ParamSpecAttrKind::Kwargs => f.write_str("kwargs"),
        }
    }
}

/// The identity of a bound type variable occurrence.
///
/// The binding context distinguishes occurrences such as `T@ClassC` and `T@FunctionF`.
/// Within a context, the nonce distinguishes fresh occurrences of a callable's binders.
/// A captured binder also records the receiving `ParamSpec`, so deriving the same capture
/// again reproduces the same identity. Materializing its bounds or constraints preserves
/// that identity.
#[derive(Debug, Clone, Copy, Eq, Hash, PartialEq, get_size2::GetSize, salsa::SalsaValue)]
pub struct BoundTypeVarIdentity<'db> {
    pub(crate) identity: TypeVarIdentity<'db>,
    origin: BindingOrigin<'db>,
    /// If [`Some`], this indicates that this type variable is the `args` or `kwargs` component
    /// of a `ParamSpec` i.e., `P.args` or `P.kwargs`.
    pub(super) paramspec_attr: Option<ParamSpecAttrKind>,
    freshness: TypeVarNonce,
}

impl<'db> BoundTypeVarIdentity<'db> {
    pub(super) fn binding_context(self, db: &'db dyn Db) -> BindingContext<'db> {
        match self.origin {
            BindingOrigin::Original(context) => context,
            BindingOrigin::Captured(capture) => capture.context(db),
        }
    }

    pub(super) fn shares_binding(self, other: Self) -> bool {
        self.origin == other.origin && self.freshness == other.freshness
    }

    fn freshen(&mut self, db: &'db dyn Db, freshening: TypeVarFreshening<'db>) {
        match freshening {
            TypeVarFreshening::Offset(delta) => self.freshness = self.freshness.add(delta),
            TypeVarFreshening::Capture(paramspec) => {
                self.origin = BindingOrigin::Captured(CapturedBinding::new(
                    db,
                    self.binding_context(db),
                    paramspec.binder(),
                ));
            }
        }
    }

    fn binder_without_offset(mut self) -> Self {
        self.freshness = TypeVarNonce::NONE;
        self.binder()
    }

    fn kind(self, db: &'db dyn Db) -> TypeVarKind<'db> {
        self.identity.kind(db)
    }

    /// The identity of the binder, shared by a `ParamSpec` and its `args` and `kwargs`.
    /// Fresh occurrences of the same declaration keep distinct binder identities.
    pub(super) fn binder(mut self) -> Self {
        self.paramspec_attr = None;
        self
    }
}

impl<'db> Type<'db> {
    /// Returns the free type variables in this type and whether any lazy attributes were skipped.
    pub(super) fn free_typevars(
        self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
    ) -> (TypeVarSet<'db>, bool) {
        #[salsa::tracked(returns(copy), cycle_initial=|_, _, _, _, _| (TypeVarSet::None, false), heap_size=ruff_memory_usage::heap_size)]
        fn non_atomic_free_typevars<'db>(
            db: &'db dyn Db,
            program: Program<'db>,
            ty: NonAtomicType<'db>,
        ) -> (TypeVarSet<'db>, bool) {
            struct CollectFreeTypeVars<'a, 'db> {
                env: &'a ProgramEnvironment<'db>,
                variables: RefCell<FxIndexSet<BoundTypeVarInstance<'db>>>,
                skipped_lazy: Cell<bool>,
            }

            impl<'db> TypeVisitor<'db> for CollectFreeTypeVars<'_, 'db> {
                fn program_environment(&self) -> &ProgramEnvironment<'db> {
                    self.env
                }

                fn should_visit_lazy_type_attributes(&self) -> bool {
                    false
                }

                fn notify_skipped_lazy_type_attributes(&self) {
                    self.skipped_lazy.set(true);
                }

                fn visit_type_var_type(&self, _db: &'db dyn Db, _typevar: TypeVarInstance<'db>) {
                    // Immediately return, since we don't need to recurse into the typevar's bounds,
                    // constraints, or default. Those might contain other typevars, but those other
                    // typevars are not free variables of this occurrence, and don't need to be added
                    // to the final result.
                }

                fn visit_signature(&self, db: &'db dyn Db, signature: &Signature<'db>) {
                    // Each overload binds its own type variables. A captured type variable is still
                    // free in the callable.
                    let Some(context) = signature.generic_context else {
                        return walk_signature(db, signature, self);
                    };
                    let enclosing = self.variables.take();
                    walk_signature(db, signature, self);
                    let candidates = self.variables.replace(enclosing);
                    self.variables.borrow_mut().extend(
                        candidates
                            .into_iter()
                            .filter(|variable| !context.contains(db, variable.identity(db))),
                    );
                }

                fn visit_generic_alias_type(&self, db: &'db dyn Db, alias: GenericAlias<'db>) {
                    for ty in alias.specialization(db).types(db) {
                        self.visit_type(db, *ty);
                    }
                }

                fn visit_type_alias_type(&self, db: &'db dyn Db, alias: TypeAliasType<'db>) {
                    self.notify_skipped_lazy_type_attributes();
                    let Some(specialization) = alias.specialization(db) else {
                        return;
                    };
                    let parameters = specialization.generic_context(db).variables(db);
                    let origin = alias.unspecialized(db);
                    for (parameter, &argument) in parameters.zip(specialization.types(db)) {
                        // With `type Constant[T] = int`, the value of T has no effect on the alias.
                        let variance = origin.variance_of(db, self.env, parameter.identity(db));
                        if variance.evaluate(db) != TypeVarVariance::Bivariant {
                            self.visit_type(db, argument);
                        }
                    }
                }

                fn visit_type(&self, db: &'db dyn Db, ty: Type<'db>) {
                    let (typevars, skipped_lazy) = ty.free_typevars(db, self.env);
                    self.variables.borrow_mut().extend(typevars.iter(db));
                    if skipped_lazy {
                        self.notify_skipped_lazy_type_attributes();
                    }
                }
            }

            let collector = CollectFreeTypeVars {
                env: &ProgramEnvironment::from_program(program),
                variables: RefCell::default(),
                skipped_lazy: Cell::new(false),
            };
            walk_non_atomic_type(db, ty, &collector);
            (
                TypeVarSet::from_typevars(db, collector.variables.into_inner()),
                collector.skipped_lazy.get(),
            )
        }

        match TypeKind::from(self) {
            TypeKind::Atomic => (TypeVarSet::None, false),
            TypeKind::NonAtomic(NonAtomicType::TypeVar(variable)) => {
                // Walking `Callable[P, R]` visits P.args and P.kwargs separately. Both
                // projections also depend on P itself.
                let unprojected = variable
                    .paramspec_attr(db)
                    .map(|_| variable.without_paramspec_attr(db));
                (
                    TypeVarSet::from_typevars(db, std::iter::once(variable).chain(unprojected)),
                    false,
                )
            }
            TypeKind::NonAtomic(ty) => non_atomic_free_typevars(db, env.program(db), ty),
        }
    }
}

/// A set of bound typevar occurrences.
///
/// Membership is keyed by [`BoundTypeVarIdentity`], including any freshness nonce, while the first
/// bound instance encountered for each identity is retained. This lets a fresh generic-callable
/// occurrence be inferable without making the surrounding source-level typevar inferable.
#[derive(Clone, Copy, Debug, Hash, Eq, PartialEq, get_size2::GetSize, salsa::SalsaValue)]
pub(crate) enum TypeVarSet<'db> {
    None,
    Some(TypeVarSetInner<'db>),
    /// Every bound typevar occurrence can acquire bounds in this relation.
    All,
}

impl<'db> TypeVarSet<'db> {
    /// Collects the binders of all the signatures in order. Interning each successive
    /// prefix would retain a quadratic number of entries for generic overloads.
    pub(super) fn from_contexts(db: &'db dyn Db, contexts: &[GenericContext<'db>]) -> Self {
        match contexts {
            [] => Self::None,
            [context] => context.inferable_typevars(db),
            _ => Self::from_typevars(
                db,
                contexts.iter().flat_map(|context| context.variables(db)),
            ),
        }
    }

    pub(crate) fn from_typevars(
        db: &'db dyn Db,
        typevars: impl IntoIterator<Item = BoundTypeVarInstance<'db>>,
    ) -> Self {
        let mut typevars = typevars.into_iter().peekable();
        if typevars.peek().is_none() {
            return TypeVarSet::None;
        }

        let mut set = FxOrderMap::default();
        for typevar in typevars {
            set.entry(typevar.identity(db)).or_insert(typevar);
        }
        set.shrink_to_fit();
        Self::Some(TypeVarSetInner::new_internal(db, set))
    }
}

#[salsa::interned(debug, constructor=new_internal, heap_size=ruff_memory_usage::heap_size)]
pub(crate) struct TypeVarSetInner<'db> {
    #[returns(ref)]
    typevars: FxOrderMap<BoundTypeVarIdentity<'db>, BoundTypeVarInstance<'db>>,
}

// The Salsa heap is tracked separately.
impl get_size2::GetSize for TypeVarSetInner<'_> {}

impl<'db> BoundTypeVarIdentity<'db> {
    pub(crate) fn is_inferable(self, db: &'db dyn Db, inferable: TypeVarSet<'db>) -> bool {
        match inferable {
            TypeVarSet::None => false,
            TypeVarSet::All => true,
            TypeVarSet::Some(inner) => inner.typevars(db).contains_key(&self),
        }
    }
}

impl<'db> BoundTypeVarInstance<'db> {
    pub(crate) fn is_inferable(self, db: &'db dyn Db, inferable: TypeVarSet<'db>) -> bool {
        inferable == TypeVarSet::All || self.identity(db).is_inferable(db, inferable)
    }
}

impl<'db> TypeVarSet<'db> {
    pub(crate) fn merge(self, db: &'db dyn Db, other: Self) -> Self {
        #[salsa::tracked(returns(copy), heap_size=ruff_memory_usage::heap_size)]
        fn merge_inner<'db>(
            db: &'db dyn Db,
            self_inner: TypeVarSetInner<'db>,
            other_inner: TypeVarSetInner<'db>,
        ) -> TypeVarSet<'db> {
            TypeVarSet::from_typevars(
                db,
                self_inner
                    .typevars(db)
                    .values()
                    .chain(other_inner.typevars(db).values())
                    .copied(),
            )
        }

        match (self, other) {
            (TypeVarSet::All, _) | (_, TypeVarSet::All) => TypeVarSet::All,
            (TypeVarSet::None, other) | (other, TypeVarSet::None) => other,
            (TypeVarSet::Some(self_inner), TypeVarSet::Some(other_inner)) => {
                merge_inner(db, self_inner, other_inner)
            }
        }
    }

    /// Returns the variables explicitly selected for inference. An unrestricted relation
    /// can collect bounds on any variable without explicitly selecting any.
    pub(super) fn explicit_typevars(self) -> Self {
        match self {
            Self::All => Self::None,
            typevars => typevars,
        }
    }

    /// Iterates a finite set of type variables. Callers must resolve `All` against a finite
    /// set of variables before enumerating it.
    pub(crate) fn iter(
        self,
        db: &'db dyn Db,
    ) -> impl Iterator<Item = BoundTypeVarInstance<'db>> + 'db {
        match self {
            TypeVarSet::All => panic!("cannot enumerate an unrestricted set of type variables"),
            TypeVarSet::None => Either::Left(std::iter::empty()),
            TypeVarSet::Some(inner) => Either::Right(inner.typevars(db).values().copied()),
        }
    }

    // Keep this around for debugging purposes
    #[cfg_attr(not(test), expect(dead_code))]
    fn display(self, db: &'db dyn Db) -> String {
        if self == Self::All {
            return "All".to_string();
        }
        format!(
            "[{}]",
            self.iter(db)
                .map(|typevar| typevar.identity(db).display(db))
                .format(", ")
        )
    }
}

#[salsa::tracked(
    returns(copy),
    cycle_initial=|_, id, _, _| Some(Type::divergent(id)),
    cycle_fn=bound_typevar_default_type_cycle_recover,
    heap_size=ruff_memory_usage::heap_size
)]
fn bound_typevar_default_type<'db>(
    db: &'db dyn Db,
    bound_typevar: BoundTypeVarInstance<'db>,
) -> Option<Type<'db>> {
    let typevar = bound_typevar.typevar(db);
    typevar._default(db)?;
    let definition = typevar
        .definition(db)
        .expect("a bound TypeVar with a default must have a source definition");
    let env = ProgramEnvironment::from_definition(definition);
    let default = typevar.default_type(db, &env)?;
    let binding_context = bound_typevar.binding_context(db);

    Some(default.apply_type_mapping(
        db,
        &env,
        &TypeMapping::BindLegacyTypevars(binding_context),
        TypeContext::default(),
    ))
}

#[expect(clippy::ref_option)]
fn bound_typevar_default_type_cycle_recover<'db>(
    db: &'db dyn Db,
    cycle: &salsa::Cycle,
    previous_default: &Option<Type<'db>>,
    default: Option<Type<'db>>,
    bound_typevar: BoundTypeVarInstance<'db>,
) -> Option<Type<'db>> {
    let default = default?;
    let program_file = bound_typevar
        .typevar(db)
        .definition(db)
        .expect("a bound TypeVar with a default must have a source definition")
        .program_file(db);
    let env = ProgramEnvironment::from_file(program_file);
    Some(match previous_default {
        Some(previous) => default.cycle_normalized(db, &env, *previous, cycle),
        None => default.recursive_type_normalized(db, &env, cycle),
    })
}

/// Whether a typevar default is eagerly specified or lazily evaluated.
#[derive(Clone, Copy, Debug, Hash, PartialEq, Eq, get_size2::GetSize, salsa::SalsaValue)]
pub enum TypeVarDefaultEvaluation<'db> {
    /// The default type is lazily evaluated.
    Lazy,
    /// The default type is eagerly specified.
    Eager(Type<'db>),
}

impl<'db> From<Type<'db>> for TypeVarDefaultEvaluation<'db> {
    fn from(value: Type<'db>) -> Self {
        TypeVarDefaultEvaluation::Eager(value)
    }
}

/// Whether a typevar bound/constraints is eagerly specified or lazily evaluated.
#[derive(Clone, Copy, Debug, Hash, PartialEq, Eq, get_size2::GetSize, salsa::SalsaValue)]
pub enum TypeVarBoundOrConstraintsEvaluation<'db> {
    /// There is a lazily-evaluated upper bound.
    LazyUpperBound,
    /// There is a lazily-evaluated set of constraints.
    LazyConstraints,
    /// The upper bound/constraints are eagerly specified.
    Eager(TypeVarBoundOrConstraints<'db>),
}

impl<'db> From<TypeVarBoundOrConstraints<'db>> for TypeVarBoundOrConstraintsEvaluation<'db> {
    fn from(value: TypeVarBoundOrConstraints<'db>) -> Self {
        TypeVarBoundOrConstraintsEvaluation::Eager(value)
    }
}

/// Type variable constraints (e.g. `T: (int, str)`).
/// This is structurally identical to [`UnionType`], except that it does not perform simplification and preserves the element types.
#[salsa::interned(debug, heap_size=ruff_memory_usage::heap_size)]
pub struct TypeVarConstraints<'db> {
    #[returns(ref)]
    pub(super) elements: Box<[Type<'db>]>,
}

impl get_size2::GetSize for TypeVarConstraints<'_> {}

fn walk_type_var_constraints<'db, V: visitor::TypeVisitor<'db> + ?Sized>(
    db: &'db dyn Db,
    constraints: TypeVarConstraints<'db>,
    visitor: &V,
) {
    for ty in constraints.elements(db) {
        visitor.visit_type(db, *ty);
    }
}

impl<'db> TypeVarConstraints<'db> {
    pub(super) fn as_type(self, db: &'db dyn Db, env: &ProgramEnvironment<'db>) -> Type<'db> {
        UnionType::from_elements(db, env, self.elements(db))
    }

    /// Whether every constraint in `self` has an equivalent constraint in `other`.
    ///
    /// For example, `(int, str)` is a subset of `(int, str, bytes)`, but `(bool, str)` is not
    /// a subset of `(int, str)`: `bool` is a subtype of `int`, but is not equivalent to it.
    pub(super) fn is_subset_of(
        self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        other: Self,
    ) -> bool {
        self.elements(db).iter().all(|constraint| {
            other.elements(db).iter().any(|other_constraint| {
                // Union types preserve element order, so `int | str` and `str | int` can
                // compare unequal with `==` even though they are equivalent constraints.
                constraint.is_equivalent_to(db, env, *other_constraint)
            })
        })
    }

    fn to_instance(
        self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
    ) -> Option<InstanceProjection<TypeVarConstraints<'db>>> {
        let mut instance_elements = Vec::new();
        let mut is_exact = true;
        for ty in self.elements(db) {
            let projection = ty.to_instance(db, env)?;
            is_exact &= projection.is_exact();
            instance_elements.push(projection.into_inner());
        }
        Some(InstanceProjection::new(
            TypeVarConstraints::new(db, instance_elements.into_boxed_slice()),
            is_exact,
        ))
    }

    pub(super) fn map(
        self,
        db: &'db dyn Db,
        transform_fn: impl FnMut(&Type<'db>) -> Type<'db>,
    ) -> Self {
        let mapped = self
            .elements(db)
            .iter()
            .map(transform_fn)
            .collect::<Box<_>>();
        TypeVarConstraints::new(db, mapped)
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
                    ..
                }) => {
                    origin = origin.merge(member_origin);
                    if member_boundness == Definedness::PossiblyUndefined {
                        possibly_unbound = true;
                    }

                    all_unbound = false;
                    builder = builder.add(ty_member);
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
                    definedness: if possibly_unbound {
                        Definedness::PossiblyUndefined
                    } else {
                        Definedness::AlwaysDefined
                    },
                    public_type_policy: PublicTypePolicy::Raw,
                    provenance: Provenance::Unknown,
                })
            },
            qualifiers,
        }
    }

    fn materialize_impl(
        self,
        db: &'db dyn Db,
        materialization_kind: MaterializationKind,
        visitor: &ApplyTypeMappingVisitor<'_, 'db>,
    ) -> Self {
        let materialized = self
            .elements(db)
            .iter()
            .map(|ty| ty.materialize(db, materialization_kind, visitor))
            .collect::<Box<_>>();
        TypeVarConstraints::new(db, materialized)
    }

    fn apply_type_mapping_impl(
        self,
        db: &'db dyn Db,
        type_mapping: &TypeMapping<'_, 'db>,
        visitor: &ApplyTypeMappingVisitor<'_, 'db>,
    ) -> Self {
        let mapped = self
            .elements(db)
            .iter()
            .map(|ty| ty.apply_type_mapping_impl(db, type_mapping, TypeContext::default(), visitor))
            .collect::<Box<_>>();
        TypeVarConstraints::new(db, mapped)
    }

    /// Normalize for cycle recovery by combining with the previous value and
    /// removing divergent types introduced by the cycle.
    ///
    /// See [`Type::cycle_normalized`] for more details on how this works.
    fn cycle_normalized(
        self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        previous: Self,
        cycle: &salsa::Cycle,
    ) -> Self {
        let current_elements = self.elements(db);
        let prev_elements = previous.elements(db);
        TypeVarConstraints::new(
            db,
            current_elements
                .iter()
                .zip(prev_elements.iter())
                .map(|(ty, prev_ty)| ty.cycle_normalized(db, env, *prev_ty, cycle))
                .collect::<Box<_>>(),
        )
    }

    /// Normalize recursive types for cycle recovery when there's no previous value.
    ///
    /// See [`Type::recursive_type_normalized`] for more details.
    fn recursive_type_normalized(
        self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        cycle: &salsa::Cycle,
    ) -> Self {
        self.map(db, |ty| ty.recursive_type_normalized(db, env, cycle))
    }
}

#[derive(Clone, Copy, Debug, Hash, PartialEq, Eq, get_size2::GetSize, salsa::SalsaValue)]
pub enum TypeVarBoundOrConstraints<'db> {
    UpperBound(Type<'db>),
    Constraints(TypeVarConstraints<'db>),
}

pub(super) fn walk_type_var_bounds<'db, V: visitor::TypeVisitor<'db> + ?Sized>(
    db: &'db dyn Db,
    bounds: TypeVarBoundOrConstraints<'db>,
    visitor: &V,
) {
    match bounds {
        TypeVarBoundOrConstraints::UpperBound(bound) => {
            visitor.visit_type(db, bound);
        }
        TypeVarBoundOrConstraints::Constraints(constraints) => {
            walk_type_var_constraints(db, constraints, visitor);
        }
    }
}

impl<'db> TypeVarBoundOrConstraints<'db> {
    fn materialize_impl(
        self,
        db: &'db dyn Db,
        materialization_kind: MaterializationKind,
        visitor: &ApplyTypeMappingVisitor<'_, 'db>,
    ) -> Self {
        match self {
            TypeVarBoundOrConstraints::UpperBound(bound) => TypeVarBoundOrConstraints::UpperBound(
                bound.materialize(db, materialization_kind, visitor),
            ),
            TypeVarBoundOrConstraints::Constraints(constraints) => {
                TypeVarBoundOrConstraints::Constraints(constraints.materialize_impl(
                    db,
                    materialization_kind,
                    visitor,
                ))
            }
        }
    }

    fn apply_type_mapping_impl(
        self,
        db: &'db dyn Db,
        type_mapping: &TypeMapping<'_, 'db>,
        visitor: &ApplyTypeMappingVisitor<'_, 'db>,
    ) -> Self {
        match self {
            TypeVarBoundOrConstraints::UpperBound(bound) => TypeVarBoundOrConstraints::UpperBound(
                bound.apply_type_mapping_impl(db, type_mapping, TypeContext::default(), visitor),
            ),
            TypeVarBoundOrConstraints::Constraints(constraints) => {
                TypeVarBoundOrConstraints::Constraints(constraints.apply_type_mapping_impl(
                    db,
                    type_mapping,
                    visitor,
                ))
            }
        }
    }

    /// Represent the bound/constraints of this typevar as a single type, by unioning constraints.
    ///
    /// Careful with this method! It has both semantic and performance gotchas. Unioning
    /// constraints provides a conservative upper bound, but it loses precision. And for many use
    /// cases, it's more efficient to just map over the constraint types directly, rather than
    /// building a union out of them and mapping over that.
    pub(crate) fn as_type(self, db: &'db dyn Db, env: &ProgramEnvironment<'db>) -> Type<'db> {
        match self {
            TypeVarBoundOrConstraints::UpperBound(bound) => bound,
            TypeVarBoundOrConstraints::Constraints(constraints) => constraints.as_type(db, env),
        }
    }
}

/// A [`CycleDetector`] that is used in `TypeVarInstance::default_type`.
pub(crate) type TypeVarDefaultVisitor<'db> =
    CycleDetector<'db, VisitTypeVarDefault, TypeVarInstance<'db>, Option<Type<'db>>, 6>;
pub(crate) struct VisitTypeVarDefault;

impl<'db> super::cyclic::HasIdentity<'db> for TypeVarInstance<'db> {
    type Id = Self;

    fn to_identity(&self, _db: &'db dyn Db) -> Self::Id {
        *self
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    use ruff_db::files::system_path_to_file;
    use ruff_db::system::DbWithWritableSystem as _;
    use ruff_db::testing::assert_function_query_was_not_run_by_name;
    use ty_python_core::ProgramFile;

    use crate::db::tests::setup_db;
    use crate::place::global_symbol;
    use crate::types::CallableType;

    #[test]
    fn free_typevar_search_reuses_a_shallower_search() -> anyhow::Result<()> {
        let mut db = setup_db();
        db.write_dedented(
            "/src/a.py",
            r#"
                type Growing[T] = list[Growing[list[T]]]
                type Leaf[T] = tuple[Growing[int], T]
                type Left[T, U] = tuple[Left[T, list[U]], Leaf[T]]
                type Right[T, U] = tuple[Right[T, list[U]], Leaf[T]]
                type Shared[T] = tuple[Leaf[T], Left[T, int], Right[T, int]]
            "#,
        )?;
        let env = db.program_environment();
        let file = system_path_to_file(&db, "/src/a.py")?;
        let module = ProgramFile::new(&db, file, env.program(&db));
        let Type::KnownInstance(KnownInstanceType::TypeAliasType(alias)) =
            global_symbol(&db, module, "Shared").place.expect_type()
        else {
            anyhow::bail!("expected a type alias");
        };

        // Search Leaf on the shortest path first. Neither recursive branch can go further
        // into Growing, so both can reuse that search even though it reached the depth limit.
        let visits = Cell::new(0);
        find_free_typevar(&db, &env, alias.raw_value_type(&db), |_| {
            visits.set(visits.get() + 1);
            None::<()>
        });
        assert_eq!(visits.get(), 1);
        Ok(())
    }

    #[test]
    fn free_typevar_search_retries_on_a_shallower_path() {
        let db = setup_db();
        let env = db.program_environment();
        let t = BoundTypeVarInstance::synthetic(
            &db,
            &env,
            Name::new_static("T"),
            TypeVarVariance::Invariant,
        );

        // The first path reaches the shared tuple but runs out of depth before finding T.
        // Reusing that incomplete result on the shorter path would hide T.
        let nest = |ty| (0..40).fold(ty, |inner, _| Type::heterogeneous_tuple(&db, &env, [inner]));
        let shared = nest(Type::TypeVar(t));
        let ty = Type::heterogeneous_tuple(&db, &env, [nest(shared), shared]);
        assert!(ty.has_non_self_typevar(&db, &env));
    }

    #[test]
    fn free_typevar_search_distinguishes_callable_binders() {
        let db = setup_db();
        let env = db.program_environment();
        let t = BoundTypeVarInstance::synthetic(
            &db,
            &env,
            Name::new_static("T"),
            TypeVarVariance::Invariant,
        );
        let u = BoundTypeVarInstance::synthetic(
            &db,
            &env,
            Name::new_static("U"),
            TypeVarVariance::Invariant,
        );
        let v = BoundTypeVarInstance::synthetic(
            &db,
            &env,
            Name::new_static("V"),
            TypeVarVariance::Invariant,
        );
        let shared = Type::heterogeneous_tuple(&db, &env, [Type::TypeVar(t)]);
        let callable = |bound_typevar| {
            Type::Callable(CallableType::single(
                &db,
                Signature::new_generic(
                    Some(GenericContext::from_typevar_instances(
                        &db,
                        &env,
                        [bound_typevar],
                    )),
                    Parameters::empty(),
                    shared,
                ),
            ))
        };

        // The shared return type is valid under the first signature's binder, but T is free
        // under the second signature's binder.
        let ty = Type::heterogeneous_tuple(&db, &env, [callable(t), callable(u)]);
        assert!(ty.has_non_self_typevar(&db, &env));

        // Neither U nor V binds T. Revisiting the shared return type for every combination
        // of unrelated enclosing signatures would take exponential time in a nested example.
        let ty = Type::heterogeneous_tuple(&db, &env, [callable(u), callable(v)]);
        let visits = Cell::new(0);
        find_free_typevar(&db, &env, ty, |_| {
            visits.set(visits.get() + 1);
            None::<()>
        });
        assert_eq!(visits.get(), 1);
    }

    fn bound_typevar<'db>(
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        name: &'static str,
        kind: TypeVarKind<'db>,
        bound_or_constraints: Option<TypeVarBoundOrConstraintsEvaluation<'db>>,
        freshness: TypeVarNonce,
    ) -> BoundTypeVarInstance<'db> {
        let identity = TypeVarIdentity::new(db, Name::new_static(name), None, kind);
        let typevar = TypeVarInstance::new(
            db,
            identity,
            bound_or_constraints,
            Some(TypeVarVariance::Invariant),
            None,
        );
        BoundTypeVarInstance::new(
            db,
            typevar,
            BindingContext::Synthetic(env.program(db)),
            None,
            freshness,
        )
    }

    #[test]
    fn typevar_set_empty_set_is_none() {
        let db = setup_db();
        let db = &db;
        let env = db.program_environment();
        let typevar = BoundTypeVarInstance::synthetic(
            db,
            &env,
            Name::new_static("T"),
            TypeVarVariance::Invariant,
        );
        let inferable = TypeVarSet::from_typevars(db, []);

        assert_eq!(inferable, TypeVarSet::None);
        assert_eq!(inferable.iter(db).count(), 0);
        assert!(!typevar.is_inferable(db, inferable));
        assert!(!typevar.identity(db).is_inferable(db, inferable));
    }

    #[test]
    fn typevar_set_keeps_first_instance_for_each_identity() {
        let mut db = setup_db();
        db.clear_salsa_events();
        let env = db.program_environment();

        // The synthetic lazy bound has no definition, so it is equivalent to the implicit
        // `object` upper bound represented eagerly below.
        let lazy = bound_typevar(
            &db,
            &env,
            "T",
            TypeVarKind::Pep695TypeVar,
            Some(TypeVarBoundOrConstraintsEvaluation::LazyUpperBound),
            TypeVarNonce::NONE,
        );
        let eager = bound_typevar(
            &db,
            &env,
            "T",
            TypeVarKind::Pep695TypeVar,
            Some(TypeVarBoundOrConstraints::UpperBound(Type::object()).into()),
            TypeVarNonce::NONE,
        );
        let u = BoundTypeVarInstance::synthetic(
            &db,
            &env,
            Name::new_static("U"),
            TypeVarVariance::Invariant,
        );
        let v = BoundTypeVarInstance::synthetic(
            &db,
            &env,
            Name::new_static("V"),
            TypeVarVariance::Invariant,
        );

        assert_ne!(lazy, eager);
        assert_eq!(lazy.identity(&db), eager.identity(&db));

        let left = TypeVarSet::from_typevars(&db, [lazy, u, eager]);
        let right = TypeVarSet::from_typevars(&db, [eager, v, lazy]);
        let merged = left.merge(&db, right);

        assert_eq!(left.iter(&db).collect::<Vec<_>>(), [lazy, u]);
        assert_eq!(right.iter(&db).collect::<Vec<_>>(), [eager, v]);
        assert_eq!(merged.iter(&db).collect::<Vec<_>>(), [lazy, u, v]);
        assert_eq!(merged, TypeVarSet::from_typevars(&db, [lazy, u, v]));
        assert!(lazy.is_inferable(&db, merged));
        assert!(eager.is_inferable(&db, merged));
        assert_eq!(merged.display(&db), "[T, U, V]");

        let events = db.take_salsa_events();
        assert_function_query_was_not_run_by_name(&db, "lazy_bound_unchecked", None, &events);
    }

    #[test]
    fn typevar_set_distinguishes_fresh_and_paramspec_identities() {
        let db = setup_db();
        let db = &db;
        let env = db.program_environment();
        let typevar = bound_typevar(
            db,
            &env,
            "T",
            TypeVarKind::Pep695TypeVar,
            None,
            TypeVarNonce::NONE,
        );
        let fresh = bound_typevar(
            db,
            &env,
            "T",
            TypeVarKind::Pep695TypeVar,
            None,
            TypeVarNonce::NONE.increment(),
        );
        let paramspec = bound_typevar(
            db,
            &env,
            "P",
            TypeVarKind::Pep695ParamSpec,
            None,
            TypeVarNonce::NONE,
        );
        let args = paramspec.with_paramspec_attr(db, ParamSpecAttrKind::Args);
        let kwargs = paramspec.with_paramspec_attr(db, ParamSpecAttrKind::Kwargs);

        let inferable = TypeVarSet::from_typevars(db, [typevar, fresh, args, kwargs]);
        assert_eq!(
            inferable.iter(db).collect::<Vec<_>>(),
            [typevar, fresh, args, kwargs]
        );
        assert!(typevar.is_inferable(db, inferable));
        assert!(fresh.is_inferable(db, inferable));
        assert!(args.is_inferable(db, inferable));
        assert!(kwargs.is_inferable(db, inferable));
        assert!(!paramspec.is_inferable(db, inferable));

        let paramspec_only = TypeVarSet::from_typevars(db, [paramspec]);
        assert!(args.identity(db).binder().is_inferable(db, paramspec_only));
        assert!(
            kwargs
                .identity(db)
                .binder()
                .is_inferable(db, paramspec_only)
        );
    }
}
