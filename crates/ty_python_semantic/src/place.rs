pub(crate) mod definitions;

use crate::{Program, ProgramEnvironment};
use itertools::Either;
use ruff_index::IndexSlice;
use ruff_python_ast::PythonVersion;
use rustc_hash::FxHashMap;
use ty_module_resolver::{
    KnownModule, Module, ModuleName, file_to_module, resolve_module_confident,
};

use crate::dunder_all::dunder_all_names;
use crate::reachability::{
    NarrowingProjector, PredicateEvaluator, ProjectionSharing, ReachabilityEvaluationCache,
    evaluate_reachability, evaluate_reachability_with_cache,
};
use crate::types::{
    DeclaredType, KnownClass, MemberLookupPolicy, Type, TypeAndQualifiers, TypeQualifiers,
    UnionType, binding_type, inferred_declaration, is_discarded_dict_key_assignment,
    may_exist_at_runtime,
};
use crate::{Db, FxIndexSet, FxOrderSet};
use ty_python_core::definition::{Definition, DefinitionKind, DefinitionState};
use ty_python_core::narrowing_constraints::ScopedNarrowingConstraint;
use ty_python_core::place::ScopedPlaceId;
use ty_python_core::predicate::{Predicate, ScopedPredicateId};
use ty_python_core::reachability_constraints::{
    ReachabilityConstraints, ScopedReachabilityConstraintId,
};
use ty_python_core::scope::ScopeId;
use ty_python_core::static_dunder_all::{ModuleGetAttr, static_dunder_all};
use ty_python_core::symbol::{ScopedSymbolId, Symbol};
use ty_python_core::{
    BindingKind, BindingWithConstraints, BindingWithConstraintsIterator, BoundnessAnalysis,
    DeclarationSources, DeclarationWithConstraint, DeclarationsIterator, FileScopeId,
    ImportedFinalCandidatesIterator, PlaceTable, ProgramFile, SemanticIndex, Truthiness,
    global_scope, place_table, semantic_index, use_def_map,
};

pub(crate) use implicit_globals::{
    GlobalDeclarations, module_type_implicit_global_declaration, module_type_implicit_global_symbol,
};

#[derive(Debug, Clone, Copy, Hash, PartialEq, Eq, get_size2::GetSize)]
pub(crate) enum Definedness {
    AlwaysDefined,
    PossiblyUndefined,
}

impl Definedness {
    pub(crate) const fn max(self, other: Self) -> Self {
        match (self, other) {
            (Definedness::AlwaysDefined, _) | (_, Definedness::AlwaysDefined) => {
                Definedness::AlwaysDefined
            }
            (Definedness::PossiblyUndefined, Definedness::PossiblyUndefined) => {
                Definedness::PossiblyUndefined
            }
        }
    }
}

#[derive(Debug, Clone, Copy, Hash, PartialEq, Eq, get_size2::GetSize)]
pub(crate) enum TypeOrigin {
    Declared,
    Inferred,
}

impl TypeOrigin {
    pub(crate) const fn is_declared(self) -> bool {
        matches!(self, TypeOrigin::Declared)
    }

    pub(crate) const fn merge(self, other: Self) -> Self {
        match (self, other) {
            (TypeOrigin::Declared, TypeOrigin::Declared) => TypeOrigin::Declared,
            _ => TypeOrigin::Inferred,
        }
    }
}

/// How a place's raw type should be adjusted when accessed publicly.
///
/// For undeclared public symbols (e.g., class attributes without type annotations),
/// we store the raw inferred type and lazily apply the public-type policy when
/// converting the place into a public lookup result.
#[derive(Debug, Clone, Copy, Hash, PartialEq, Eq, Default, get_size2::GetSize)]
pub(crate) enum PublicTypePolicy {
    /// Public lookup should expose the raw stored type.
    #[default]
    Raw,
    /// Public lookup should expose the promoted stored type.
    Promote,
}

/// The source definition provenance for a place.
#[derive(
    Debug, Clone, Copy, Default, Hash, PartialEq, Eq, get_size2::GetSize, salsa::SalsaValue,
)]
pub(crate) enum Provenance<'db> {
    /// No source definition is known.
    #[default]
    Unknown,
    /// Exactly one source definition is known.
    SingleDefinition(Definition<'db>),
    /// Multiple distinct source definitions contribute to the place. Instead of storing all of
    /// them, or selecting one arbitrarily, we currently discard provenance information in this
    /// case.
    MultipleDefinitions,
}

impl<'db> Provenance<'db> {
    pub(crate) fn from_definition(definition: Option<Definition<'db>>) -> Self {
        definition.map_or(Self::Unknown, Self::SingleDefinition)
    }

    /// Merge the provenance from two places.
    pub(crate) fn or(self, other: Self) -> Self {
        match (self, other) {
            (Self::Unknown, provenance) | (provenance, Self::Unknown) => provenance,
            (Self::MultipleDefinitions, _) | (_, Self::MultipleDefinitions) => {
                Self::MultipleDefinitions
            }
            (Self::SingleDefinition(left), Self::SingleDefinition(right)) if left == right => self,
            (Self::SingleDefinition(_), Self::SingleDefinition(_)) => Self::MultipleDefinitions,
        }
    }

    pub(crate) fn definition(self) -> Option<Definition<'db>> {
        match self {
            Self::SingleDefinition(definition) => Some(definition),
            Self::Unknown | Self::MultipleDefinitions => None,
        }
    }
}

/// A defined place with its raw type, origin, definedness, public-type policy, and provenance.
#[derive(Debug, Clone, Copy, Hash, PartialEq, Eq, get_size2::GetSize, salsa::SalsaValue)]
pub(crate) struct DefinedPlace<'db, T = Type<'db>> {
    pub(crate) ty: T,
    pub(crate) origin: TypeOrigin,
    pub(crate) definedness: Definedness,
    pub(crate) public_type_policy: PublicTypePolicy,
    pub(crate) provenance: Provenance<'db>,
}

impl<'db, T> DefinedPlace<'db, T> {
    fn new(ty: T) -> Self {
        Self {
            ty,
            origin: TypeOrigin::Inferred,
            definedness: Definedness::AlwaysDefined,
            public_type_policy: PublicTypePolicy::Raw,
            provenance: Provenance::Unknown,
        }
    }

    fn with_origin(mut self, origin: TypeOrigin) -> Self {
        self.origin = origin;
        self
    }

    fn with_type<U>(self, ty: U) -> DefinedPlace<'db, U> {
        DefinedPlace {
            ty,
            origin: self.origin,
            definedness: self.definedness,
            public_type_policy: self.public_type_policy,
            provenance: self.provenance,
        }
    }

    pub(crate) fn with_definedness(mut self, definedness: Definedness) -> Self {
        self.definedness = definedness;
        self
    }

    fn with_public_type_policy(mut self, public_type_policy: PublicTypePolicy) -> Self {
        self.public_type_policy = public_type_policy;
        self
    }

    fn with_definition(mut self, definition: Definition<'db>) -> Self {
        self.provenance = Provenance::SingleDefinition(definition);
        self
    }

    fn with_provenance(mut self, provenance: Provenance<'db>) -> Self {
        self.provenance = provenance;
        self
    }

    pub(crate) const fn is_definitely_defined(&self) -> bool {
        matches!(self.definedness, Definedness::AlwaysDefined)
    }
}

impl<'db> DefinedPlace<'db> {
    pub(crate) fn public_type(self, db: &'db dyn Db, env: &ProgramEnvironment<'db>) -> Type<'db> {
        match self.public_type_policy {
            PublicTypePolicy::Raw => self.ty,
            PublicTypePolicy::Promote => self.ty.promote_for_attribute(db, env),
        }
    }
}

/// The result of a place lookup, which can either be a (possibly undefined) type
/// or a completely undefined place.
///
/// If a place has both a binding and a declaration, the result of the binding is used.
///
/// Consider this example:
/// ```py
/// bound = 1
/// declared: int
///
/// if flag:
///     possibly_unbound = 2
///     possibly_undeclared: int
///
/// if flag:
///     bound_or_declared = 1
/// else:
///     bound_or_declared: int
/// ```
///
/// If we look up places in this scope, we would get the following results:
/// ```rs
/// bound:               Place::Defined(DefinedPlace { ty: Literal[1], origin: TypeOrigin::Inferred, definedness: Definedness::AlwaysDefined, .. }),
/// declared:            Place::Defined(DefinedPlace { ty: int, origin: TypeOrigin::Declared, definedness: Definedness::AlwaysDefined, .. }),
/// possibly_unbound:    Place::Defined(DefinedPlace { ty: Literal[2], origin: TypeOrigin::Inferred, definedness: Definedness::PossiblyUndefined, .. }),
/// possibly_undeclared: Place::Defined(DefinedPlace { ty: int, origin: TypeOrigin::Declared, definedness: Definedness::PossiblyUndefined, .. }),
/// bound_or_declared:   Place::Defined(DefinedPlace { ty: Literal[1], origin: TypeOrigin::Inferred, definedness: Definedness::PossiblyUndefined, .. }),
/// non_existent:        Place::Undefined,
/// ```
#[derive(
    Debug, Clone, Copy, Default, Hash, PartialEq, Eq, get_size2::GetSize, salsa::SalsaValue,
)]
pub(crate) enum Place<'db> {
    Defined(DefinedPlace<'db>),
    #[default]
    Undefined,
}

impl<'db> Place<'db> {
    /// Constructor that creates a [`Place`] with type origin [`TypeOrigin::Inferred`] and definedness [`Definedness::AlwaysDefined`].
    pub(crate) fn bound(ty: impl Into<Type<'db>>) -> Self {
        Place::Defined(DefinedPlace::new(ty.into()))
    }

    /// Constructor that creates a [`Place`] with type origin [`TypeOrigin::Declared`] and definedness [`Definedness::AlwaysDefined`].
    pub(crate) fn declared(ty: impl Into<Type<'db>>) -> Self {
        Place::Defined(DefinedPlace::new(ty.into()).with_origin(TypeOrigin::Declared))
    }

    /// Returns this place with the given definition attached. A no-op for [`Place::Undefined`].
    #[must_use]
    pub(crate) fn with_definition(self, definition: Definition<'db>) -> Self {
        match self {
            Place::Defined(defined) => Place::Defined(defined.with_definition(definition)),
            Place::Undefined => Place::Undefined,
        }
    }

    /// Returns this place with the given provenance attached. A no-op for [`Place::Undefined`].
    #[must_use]
    pub(crate) fn with_provenance(self, provenance: Provenance<'db>) -> Self {
        match self {
            Place::Defined(defined) => Place::Defined(defined.with_provenance(provenance)),
            Place::Undefined => Place::Undefined,
        }
    }

    pub(crate) fn is_equal_ignoring_provenance(self, other: Self) -> bool {
        match (self, other) {
            (Place::Defined(left), Place::Defined(right)) => {
                left.ty == right.ty
                    && left.origin == right.origin
                    && left.definedness == right.definedness
                    && left.public_type_policy == right.public_type_policy
            }
            (Place::Undefined, Place::Undefined) => true,
            _ => false,
        }
    }

    pub(crate) fn is_undefined(&self) -> bool {
        matches!(self, Place::Undefined)
    }

    /// Returns the type of the place, ignoring possible undefinedness.
    ///
    /// If the place is *definitely* undefined, this function will return `None`. Otherwise,
    /// if there is at least one control-flow path where the place is defined, return the type.
    pub(crate) fn ignore_possibly_undefined(&self) -> Option<Type<'db>> {
        match self {
            Place::Defined(defined) => Some(defined.ty),
            Place::Undefined => None,
        }
    }

    /// Returns the raw stored type of the place.
    ///
    /// Any public-type adjustment is applied lazily when converting to `LookupResult`.
    pub(crate) fn raw_type(&self) -> Option<Type<'db>> {
        match self {
            Place::Defined(defined) => Some(defined.ty),
            Place::Undefined => None,
        }
    }

    #[cfg(test)]
    #[track_caller]
    pub(crate) fn expect_type(self) -> Type<'db> {
        self.ignore_possibly_undefined()
            .expect("Expected a (possibly undefined) type, not an undefined place")
    }

    #[must_use]
    fn map_type(self, f: impl FnOnce(Type<'db>) -> Type<'db>) -> Place<'db> {
        match self {
            Place::Defined(defined) => Place::Defined(DefinedPlace {
                ty: f(defined.ty),
                ..defined
            }),
            Place::Undefined => Place::Undefined,
        }
    }

    /// Set the public-type policy for this place.
    #[must_use]
    fn with_public_type_policy(self, new_public_type_policy: PublicTypePolicy) -> Place<'db> {
        match self {
            Place::Defined(defined) => {
                Place::Defined(defined.with_public_type_policy(new_public_type_policy))
            }
            Place::Undefined => Place::Undefined,
        }
    }

    #[must_use]
    pub(crate) fn with_qualifiers(self, qualifiers: TypeQualifiers) -> PlaceAndQualifiers<'db> {
        PlaceAndQualifiers {
            place: self,
            qualifiers,
        }
    }

    /// Try to call `__get__(None, owner)` on the type of this place (not on the meta type).
    /// If it succeeds, return the `__get__` return type. Otherwise, returns the original place.
    /// This is used to resolve (potential) descriptor attributes.
    pub(crate) fn try_call_dunder_get(
        self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        owner: Type<'db>,
    ) -> Place<'db> {
        match self {
            Place::Defined(
                place @ DefinedPlace {
                    ty: Type::Union(union),
                    ..
                },
            ) => union.map_with_boundness(db, env, |elem| {
                Place::Defined(DefinedPlace { ty: *elem, ..place })
                    .try_call_dunder_get(db, env, owner)
            }),

            Place::Defined(
                place @ DefinedPlace {
                    ty: Type::Intersection(intersection),
                    ..
                },
            ) => intersection.map_with_boundness(db, env, |elem| {
                Place::Defined(DefinedPlace { ty: *elem, ..place })
                    .try_call_dunder_get(db, env, owner)
            }),

            Place::Defined(defined) => {
                let result = defined
                    .ty
                    .try_call_dunder_get(db, env, None, owner)
                    .unwrap_or_else(|error| Some(error.fallback()));
                if let Some(result) = result {
                    Place::Defined(DefinedPlace {
                        ty: result.return_type,
                        provenance: Provenance::Unknown,
                        ..defined
                    })
                } else {
                    self
                }
            }

            Place::Undefined => Place::Undefined,
        }
    }

    pub(crate) const fn is_definitely_bound(&self) -> bool {
        matches!(
            self,
            Place::Defined(DefinedPlace {
                definedness: Definedness::AlwaysDefined,
                ..
            })
        )
    }
}

impl<'db> From<LookupResult<'db>> for PlaceAndQualifiers<'db> {
    fn from(value: LookupResult<'db>) -> Self {
        match value {
            Ok(type_and_qualifiers) => Place::Defined(
                DefinedPlace::new(type_and_qualifiers.inner_type())
                    .with_origin(type_and_qualifiers.origin())
                    .with_provenance(type_and_qualifiers.provenance()),
            )
            .with_qualifiers(type_and_qualifiers.qualifiers()),
            Err(LookupError::Undefined(qualifiers)) => Place::Undefined.with_qualifiers(qualifiers),
            Err(LookupError::PossiblyUndefined(type_and_qualifiers)) => Place::Defined(
                DefinedPlace::new(type_and_qualifiers.inner_type())
                    .with_origin(type_and_qualifiers.origin())
                    .with_definedness(Definedness::PossiblyUndefined)
                    .with_provenance(type_and_qualifiers.provenance()),
            )
            .with_qualifiers(type_and_qualifiers.qualifiers()),
        }
    }
}

/// Possible ways in which a place lookup can (possibly or definitely) fail.
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub(crate) enum LookupError<'db> {
    Undefined(TypeQualifiers),
    PossiblyUndefined(TypeAndQualifiers<'db>),
}

impl<'db> LookupError<'db> {
    /// Fallback (wholly or partially) to `fallback` to create a new [`LookupResult`].
    pub(crate) fn or_fall_back_to(
        self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        fallback: PlaceAndQualifiers<'db>,
    ) -> LookupResult<'db> {
        let fallback = fallback.into_lookup_result(db, env);
        match (&self, &fallback) {
            (LookupError::Undefined(_), _) => fallback,
            (LookupError::PossiblyUndefined { .. }, Err(LookupError::Undefined(_))) => Err(self),
            (LookupError::PossiblyUndefined(ty), Ok(ty2)) => Ok(TypeAndQualifiers::new(
                UnionType::from_two_elements(db, env, ty.inner_type(), ty2.inner_type()),
                ty.origin().merge(ty2.origin()),
                ty.qualifiers().union(ty2.qualifiers()),
            )
            .with_provenance(ty.provenance().or(ty2.provenance()))),
            (LookupError::PossiblyUndefined(ty), Err(LookupError::PossiblyUndefined(ty2))) => {
                Err(LookupError::PossiblyUndefined(
                    TypeAndQualifiers::new(
                        UnionType::from_two_elements(db, env, ty.inner_type(), ty2.inner_type()),
                        ty.origin().merge(ty2.origin()),
                        ty.qualifiers().union(ty2.qualifiers()),
                    )
                    .with_provenance(ty.provenance().or(ty2.provenance())),
                ))
            }
        }
    }
}

/// A [`Result`] type in which the `Ok` variant represents a definitely bound place
/// and the `Err` variant represents a place that is either definitely or possibly unbound.
///
/// Note that this type is exactly isomorphic to [`Place`].
/// In the future, we could possibly consider removing `Place` and using this type everywhere instead.
pub(crate) type LookupResult<'db> = Result<TypeAndQualifiers<'db>, LookupError<'db>>;

/// Infer the public type of a symbol (its type as seen from outside its scope) in the given
/// `scope`.
#[allow(unused)]
pub(crate) fn symbol<'db>(
    db: &'db dyn Db,
    scope: ScopeId<'db>,
    name: &str,
    considered_definitions: ConsideredDefinitions,
) -> PlaceAndQualifiers<'db> {
    symbol_impl(
        db,
        scope,
        None,
        name,
        RequiresExplicitReExport::No,
        considered_definitions,
    )
}

/// Infers the public type of an explicit module-global symbol as seen from within the same file.
///
/// Note that all global scopes also include various "implicit globals" such as `__name__`,
/// `__doc__` and `__file__`. This function **does not** consider those symbols; it will return
/// `Place::Undefined` for them. Use the (currently test-only) `global_symbol` query to also include
/// those additional symbols.
///
/// Use [`imported_symbol`] to perform the lookup as seen from outside the file (e.g. via imports).
pub(crate) fn explicit_global_symbol<'db>(
    db: &'db dyn Db,
    index: &SemanticIndex<'db>,
    name: &str,
) -> PlaceAndQualifiers<'db> {
    let global = FileScopeId::global();
    symbol_impl(
        db,
        index.scope_id(global),
        Some(index.place_table(global)),
        name,
        RequiresExplicitReExport::No,
        ConsideredDefinitions::AllReachable,
    )
}

/// Infers the public type of an explicit module-global symbol as seen from within the same file.
///
/// Unlike [`explicit_global_symbol`], this function also considers various "implicit globals"
/// such as `__name__`, `__doc__` and `__file__`. These are looked up as attributes on `types.ModuleType`
/// rather than being looked up as symbols explicitly defined/declared in the global scope.
///
/// Use [`imported_symbol`] to perform the lookup as seen from outside the file (e.g. via imports).
#[allow(unused)]
pub(crate) fn global_symbol<'db>(
    db: &'db dyn Db,
    file: ProgramFile<'db>,
    name: &str,
) -> PlaceAndQualifiers<'db> {
    let env = ProgramEnvironment::from_file(file);
    explicit_global_symbol(db, semantic_index(db, file), name).or_fall_back_to(db, &env, || {
        module_type_implicit_global_symbol(db, file, name)
    })
}

/// Whether member lookup could call a module-level `__getattr__`.
///
/// Only an explicit global can supply this hook (see [`imported_symbol`]).
/// Checking the symbol table avoids inferring the hook or any of the module's exports.
pub(crate) fn module_may_define_getattr<'db>(
    db: &'db dyn Db,
    env: &ProgramEnvironment<'db>,
    module: Module<'db>,
) -> bool {
    let Some(file) = module.file(db) else {
        return false;
    };
    let file = ProgramFile::new(db, file, env.program(db));
    // We already looked for __all__ to expand the wildcard import. If that scan
    // ruled out the hook, we can skip building the imported module's semantic index.
    if static_dunder_all(db, file).is_some_and(|exports| exports.getattr == ModuleGetAttr::Absent) {
        return false;
    }
    place_table(db, global_scope(db, file))
        .symbol_id("__getattr__")
        .is_some()
}

/// Infers the public type of an imported symbol.
///
/// If `requires_explicit_reexport` is [`None`], it will be inferred from the file's source type.
/// For stub files, explicit re-export will be required, while for non-stub files, it will not.
///
/// `None` should be passed for the `file` parameter if looking up a symbol on a namespace package.
pub(crate) fn imported_symbol<'db>(
    db: &'db dyn Db,
    env: &ProgramEnvironment<'db>,
    file: Option<ProgramFile<'db>>,
    name: &str,
    requires_explicit_reexport: Option<RequiresExplicitReExport>,
) -> PlaceAndQualifiers<'db> {
    if let Some(file) = file {
        debug_assert_eq!(file.program(db), env.program(db));
    }

    // If it's not found in the global scope, check if it's present as an instance on
    // `types.ModuleType` or `builtins.object`.
    //
    // We do a more limited version of this in `module_type_implicit_global_symbol`,
    // but there are two crucial differences here:
    // - If a member is looked up as an attribute, `__init__` is also available on the module, but
    //   it isn't available as a global from inside the module
    // - If a member is looked up as an attribute, members on `builtins.object` are also available
    //   (because `types.ModuleType` inherits from `object`); these attributes are also not
    //   available as globals from inside the module.
    //
    // The same way as in `module_type_implicit_global_symbol`, however, we need to be careful to
    // ignore `__getattr__`. Typeshed has a fake `__getattr__` on `types.ModuleType` to help out with
    // dynamic imports; we shouldn't use it for `ModuleLiteral` types where we know exactly which
    // module we're dealing with.
    file.map_or_default(|file| {
        let requires_explicit_reexport = requires_explicit_reexport.unwrap_or_else(|| {
            if file.file(db).is_stub(db) {
                RequiresExplicitReExport::Yes
            } else {
                RequiresExplicitReExport::No
            }
        });

        symbol_impl(
            db,
            global_scope(db, file),
            None,
            name,
            requires_explicit_reexport,
            ConsideredDefinitions::Imported,
        )
    })
    .or_fall_back_to(db, env, || {
        match name {
            "__file__" => {
                // We special-case `__file__` here because we know that for a successfully imported
                // non-namespace-package Python module, that hasn't been explicitly overridden it
                // is always a string, even though typeshed says `str | None`. For a namespace package,
                // meanwhile, it will always be `None`.
                //
                // Note that C-extension modules (stdlib examples include `sys`, `itertools`, etc.)
                //  may not have a `__file__` attribute at runtime at all, but that doesn't really
                // affect the *type* of the attribute, just the *boundness*. There's no way for us
                // to know right now whether a stub represents a C extension or not, so for now we
                // do not attempt to detect this; we just infer `str` still. This matches the
                // behaviour of other major type checkers.
                if file.is_some() {
                    Place::bound(KnownClass::Str.to_instance(db, env)).into()
                } else {
                    Place::bound(Type::none(db, env)).into()
                }
            }
            "__getattr__" => Place::Undefined.into(),
            "__builtins__" => Place::bound(Type::any()).into(),
            _ => KnownClass::ModuleType
                .to_instance(db, env)
                .member_lookup_with_policy(db, env, name, MemberLookupPolicy::NO_GETATTR_LOOKUP),
        }
    })
}

/// Lookup the type of `symbol` in the builtins namespace.
///
/// Returns `Place::Undefined` if the `builtins` module isn't available for some reason.
///
/// Note that this function is only intended for use in the context of the builtins *namespace*
/// and should not be used when a symbol is being explicitly imported from the `builtins` module
/// (e.g. `from builtins import int`).
pub(crate) fn builtins_symbol<'db>(
    db: &'db dyn Db,
    env: &ProgramEnvironment<'db>,
    symbol: &str,
) -> PlaceAndQualifiers<'db> {
    builtins_symbol_impl(db, env, symbol, BuiltinVisibility::All)
        .map_or_default(|(_, symbol)| symbol)
}

/// Looks up `symbol` for implicit builtin fallback.
///
/// Private type-checking-only definitions are implementation details, but private runtime
/// definitions from either the standard or project-level builtins remain available.
///
/// ```python
/// # builtins.pyi
/// _T = TypeVar("_T")  # Not available as an implicit builtin.
///
/// # __builtins__.pyi
/// _custom: int  # Available as an implicit builtin.
/// ```
pub(crate) fn implicit_builtins_symbol<'db>(
    db: &'db dyn Db,
    env: &ProgramEnvironment<'db>,
    symbol: &str,
) -> PlaceAndQualifiers<'db> {
    builtins_symbol_impl(db, env, symbol, BuiltinVisibility::RuntimeOnly)
        .map_or_default(|(_, symbol)| symbol)
}

/// Returns the module scope that supplies `symbol` through implicit builtin fallback.
///
/// Uses the same visibility rules as [`implicit_builtins_symbol`] so IDE definition lookup cannot
/// resolve a private typing-only helper that type inference considers undefined.
pub(crate) fn implicit_builtins_symbol_scope<'db>(
    db: &'db dyn Db,
    env: &ProgramEnvironment<'db>,
    symbol: &str,
) -> Option<ScopeId<'db>> {
    builtins_symbol_impl(db, env, symbol, BuiltinVisibility::RuntimeOnly).map(|(scope, _)| scope)
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum BuiltinVisibility {
    All,
    RuntimeOnly,
}

/// Resolves project-level builtins before standard builtins and optionally hides typing-only names.
///
/// Returns the supplying module's scope together with the symbol so inference and IDE lookups can
/// share the same resolution and visibility policy.
fn builtins_symbol_impl<'db>(
    db: &'db dyn Db,
    env: &ProgramEnvironment<'db>,
    symbol: &str,
    visibility: BuiltinVisibility,
) -> Option<(ScopeId<'db>, PlaceAndQualifiers<'db>)> {
    let program = env.program(db);
    let resolver = |scope: ScopeId<'db>| {
        let found_symbol = symbol_impl(
            db,
            scope,
            None,
            symbol,
            RequiresExplicitReExport::Yes,
            ConsideredDefinitions::EndOfScope,
        )
        .or_fall_back_to(db, env, || {
            // We're looking up in the builtins namespace and not the module, so we should
            // do the normal lookup in `types.ModuleType` and not the special one as in
            // `imported_symbol`.
            module_type_implicit_global_symbol(db, scope.program_file(db), symbol)
        });
        found_symbol.ignore_possibly_undefined()?;

        if matches!(visibility, BuiltinVisibility::RuntimeOnly)
            && let Place::Defined(defined) = found_symbol.place
            && let Some(definition) = defined.provenance.definition()
            && !may_exist_at_runtime(db, definition)
        {
            return None;
        }

        Some((scope, found_symbol))
    };
    // If this symbol is not present in project-level builtins, search in the default ones.
    project_builtins_scope(db, program)
        .and_then(resolver)
        .or_else(|| standard_builtins_scope(db, program).and_then(resolver))
}

/// Resolves the optional `__builtins__` scope shared by builtin name lookups in this program.
#[salsa::tracked(returns(copy), heap_size=ruff_memory_usage::heap_size)]
fn project_builtins_scope<'db>(db: &'db dyn Db, program: Program<'db>) -> Option<ScopeId<'db>> {
    let module = resolve_module_confident(
        db,
        program.resolver_environment(db),
        &ModuleName::new_static("__builtins__").unwrap(),
    )?;
    Some(global_scope(
        db,
        ProgramFile::new(db, module.file(db)?, program),
    ))
}

/// Lookup the type of `symbol` in a given known module.
///
/// Returns `Place::Undefined` if the given known module cannot be resolved for some reason.
pub(crate) fn known_module_symbol<'db>(
    db: &'db dyn Db,
    env: &ProgramEnvironment<'db>,
    known_module: KnownModule,
    symbol: &str,
) -> PlaceAndQualifiers<'db> {
    resolve_module_confident(db, env.resolver_environment(db), &known_module.name())
        .and_then(|module| {
            let file = ProgramFile::new(db, module.file(db)?, env.program(db));
            Some(imported_symbol(db, env, Some(file), symbol, None))
        })
        .unwrap_or_default()
}

/// Lookup the type of `symbol` in the `typing` module namespace.
///
/// Returns `Place::Undefined` if the `typing` module isn't available for some reason.
#[inline]
#[cfg(test)]
pub(crate) fn typing_symbol<'db>(
    db: &'db dyn Db,
    env: &ProgramEnvironment<'db>,
    symbol: &str,
) -> PlaceAndQualifiers<'db> {
    known_module_symbol(db, env, KnownModule::Typing, symbol)
}

/// Lookup the type of `symbol` in the `typing_extensions` module namespace.
///
/// Returns `Place::Undefined` if the `typing_extensions` module isn't available for some reason.
#[inline]
pub(crate) fn typing_extensions_symbol<'db>(
    db: &'db dyn Db,
    env: &ProgramEnvironment<'db>,
    symbol: &str,
) -> PlaceAndQualifiers<'db> {
    known_module_symbol(db, env, KnownModule::TypingExtensions, symbol)
}

/// Get the `builtins` module scope.
///
/// Can return `None` if a custom typeshed is used that is missing `builtins.pyi`.
pub(crate) fn builtins_module_scope<'db>(
    db: &'db dyn Db,
    env: &ProgramEnvironment<'db>,
) -> Option<ScopeId<'db>> {
    standard_builtins_scope(db, env.program(db))
}

/// Resolves `builtins` separately so a name found in `__builtins__` does not
/// depend on the standard module's scope.
#[salsa::tracked(returns(copy), heap_size=ruff_memory_usage::heap_size)]
fn standard_builtins_scope<'db>(db: &'db dyn Db, program: Program<'db>) -> Option<ScopeId<'db>> {
    core_module_scope(
        db,
        &ProgramEnvironment::from_program(program),
        KnownModule::Builtins,
    )
}

/// Get the scope of a core stdlib module.
///
/// Can return `None` if a custom typeshed is used that is missing the core module in question.
fn core_module_scope<'db>(
    db: &'db dyn Db,
    env: &ProgramEnvironment<'db>,
    core_module: KnownModule,
) -> Option<ScopeId<'db>> {
    let program = env.program(db);
    let module = resolve_module_confident(db, env.resolver_environment(db), &core_module.name())?;
    Some(global_scope(
        db,
        ProgramFile::new(db, module.file(db)?, program),
    ))
}

/// Infer the combined type from an iterator of bindings, and return it
/// together with boundness information in a [`Place`].
///
/// The type will be a union if there are multiple bindings with different types.
pub(super) fn place_from_bindings<'db>(
    db: &'db dyn Db,
    env: &ProgramEnvironment<'db>,
    bindings_with_constraints: BindingWithConstraintsIterator<'_, 'db>,
) -> PlaceWithDefinition<'db> {
    place_from_bindings_impl(
        db,
        env,
        bindings_with_constraints,
        RequiresExplicitReExport::No,
        None,
    )
}

pub(super) fn place_from_bindings_with_reachability_cache<'db>(
    db: &'db dyn Db,
    env: &ProgramEnvironment<'db>,
    bindings_with_constraints: BindingWithConstraintsIterator<'_, 'db>,
    reachability_cache: &ReachabilityEvaluationCache<'db>,
) -> PlaceWithDefinition<'db> {
    place_from_bindings_impl(
        db,
        env,
        bindings_with_constraints,
        RequiresExplicitReExport::No,
        Some(reachability_cache),
    )
}

/// Check whether a member prefix has a binding without inferring its value when possible.
pub(crate) fn has_bound_prefix<'db>(
    db: &'db dyn Db,
    env: &ProgramEnvironment<'db>,
    bindings: BindingWithConstraintsIterator<'_, 'db>,
    cache: Option<&ReachabilityEvaluationCache<'db>>,
) -> bool {
    if let Some(row) = bindings.as_single() {
        match row.binding {
            DefinitionState::Undefined => return false,
            DefinitionState::Defined(_) if row.kind == BindingKind::Default => {
                // With no unbound or deleted alternative, even an unreachable binding gives
                // a defined place of type Never. Either way the outer prefix is shadowed.
                return true;
            }
            DefinitionState::Defined(_) | DefinitionState::Deleted => {}
        }
    }
    !place_from_bindings_impl(db, env, bindings, RequiresExplicitReExport::No, cache)
        .place
        .is_undefined()
}

/// Build a declared type from a [`DeclarationsIterator`].
///
/// If there is only one declaration, or all declarations declare the same type, returns
/// `Ok(..)`. If there are conflicting declarations, returns an `Err(..)` variant with
/// a union of the declared types as well as a list of all conflicting types.
///
/// This function also returns declaredness information (see [`Place`]) and a set of
/// [`TypeQualifiers`] that have been specified on the declaration(s).
pub(crate) fn place_from_declarations<'db>(
    db: &'db dyn Db,
    env: &ProgramEnvironment<'db>,
    declarations: DeclarationsIterator<'_, 'db>,
) -> PlaceFromDeclarationsResult<'db> {
    place_from_declarations_impl(db, env, declarations, RequiresExplicitReExport::No, None)
}

/// Resolve the declarations and imported qualifiers that constrain a binding.
/// An import replaces previous imports. For other bindings, an imported `Final`
/// can supply an expected type if there is no annotation.
pub(crate) fn place_from_binding_declarations<'db>(
    db: &'db dyn Db,
    env: &ProgramEnvironment<'db>,
    sources: DeclarationSources<'_, 'db>,
    is_import: bool,
    reachability_cache: &ReachabilityEvaluationCache<'db>,
) -> PlaceFromDeclarationsResult<'db> {
    let declared = place_from_declarations_impl(
        db,
        env,
        sources.declarations(),
        RequiresExplicitReExport::No,
        Some(reachability_cache),
    );
    if is_import {
        return declared;
    }
    declared.with_imported_final_impl(
        db,
        env,
        sources.imported_final_candidates(),
        RequiresExplicitReExport::No,
        Some(reachability_cache),
        true,
    )
}

type DeclaredTypeAndConflictingTypes<'db> = (
    DeclaredType<'db>,
    Option<Box<indexmap::set::Slice<Type<'db>>>>,
);

/// The result of looking up a declared type from declarations; see [`place_from_declarations`].
#[derive(Debug, Default)]
pub(crate) struct PlaceFromDeclarationsResult<'db> {
    /// A reachable declaration can supply qualifiers without specifying a type.
    place: Option<DefinedPlace<'db, Option<Type<'db>>>>,
    declared_qualifiers: TypeQualifiers,
    imported_qualifiers: TypeQualifiers,
    conflicting_types: Option<Box<indexmap::set::Slice<Type<'db>>>>,
    /// At least one reachable declaration supplies qualifiers without a type, even if other
    /// declarations of the same place specify a type.
    pub(crate) has_qualifier_only_declaration: bool,
    /// Contains the first reachable declaration for this place, if any.
    /// This field is used for backreferences in diagnostics.
    pub(crate) first_declaration: Option<Definition<'db>>,
}

impl<'db> PlaceFromDeclarationsResult<'db> {
    pub(crate) fn qualifiers(&self) -> TypeQualifiers {
        self.declared_qualifiers | self.imported_qualifiers
    }

    pub(crate) fn has_final_declaration(&self) -> bool {
        self.declared_qualifiers.contains(TypeQualifiers::FINAL)
    }

    pub(crate) fn is_qualifier_only(&self) -> bool {
        self.place.is_some_and(|place| place.ty.is_none())
    }

    /// Add any reachable imported `Final` qualifier without establishing a declared type.
    #[must_use]
    pub(crate) fn with_imported_final(
        self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        candidates: ImportedFinalCandidatesIterator<'_, 'db>,
    ) -> Self {
        self.with_imported_final_impl(
            db,
            env,
            candidates,
            RequiresExplicitReExport::No,
            None,
            false,
        )
    }

    /// For a `global` or `nonlocal` assignment, keep qualifiers from both scopes.
    /// The owner supplies the type and any conflicting declarations. Fall back to
    /// the forwarding scope's type only when the owner has no declaration.
    #[must_use]
    pub(crate) fn with_forwarding_scope(self, local: &Self) -> Self {
        let source = if self.place.is_some() { &self } else { local };
        Self {
            place: source.place,
            first_declaration: source.first_declaration,
            has_qualifier_only_declaration: source.has_qualifier_only_declaration,
            declared_qualifiers: self.declared_qualifiers | local.declared_qualifiers,
            imported_qualifiers: self.imported_qualifiers | local.imported_qualifiers,
            conflicting_types: self.conflicting_types,
        }
    }

    /// This can be called cross-module, so resolve imports through semantic queries without
    /// reading AST nodes from the file containing the candidate definitions.
    fn with_imported_final_impl(
        mut self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        candidates: ImportedFinalCandidatesIterator<'_, 'db>,
        requires_explicit_reexport: RequiresExplicitReExport,
        reachability_cache: Option<&ReachabilityEvaluationCache<'db>>,
        fallback_to_imported_type: bool,
    ) -> Self {
        let predicates = candidates.predicates();
        let reachability_constraints = candidates.reachability_constraints();
        let fallback_to_imported_type = fallback_to_imported_type && self.place.is_none();

        let mut first_imported_type = None;
        let mut imported_type_builder: Option<PublicTypeBuilder<'db>> = None;
        let mut imported_provenance = Provenance::Unknown;
        let mut imported_reachability = Truthiness::AlwaysFalse;

        for candidate in candidates {
            let definition = candidate.definition;

            // A genuine stub annotation can export its symbol even when an import omits the
            // redundant alias normally required for re-export. The import itself remains private.
            // TODO: Preserve `Final` when a later public assignment re-exports a private import,
            // without leaking qualifiers from a private branch.
            if self.first_declaration.is_none()
                && is_non_exported(db, definition, requires_explicit_reexport)
            {
                continue;
            }

            let static_reachability = evaluate_reachability_with_cache(
                db,
                reachability_cache,
                reachability_constraints,
                predicates,
                candidate.reachability_constraint,
            );
            if static_reachability.is_always_false() {
                continue;
            }

            let Some(declared_type) = inferred_declaration(db, definition).declared() else {
                continue;
            };
            if !declared_type.qualifiers().contains(TypeQualifiers::FINAL) {
                continue;
            }

            self.imported_qualifiers.insert(TypeQualifiers::FINAL);

            // Public lookup must still regard this symbol as undeclared. Only assignment
            // inference without an annotation needs the imported source type as a constraint.
            if !fallback_to_imported_type {
                return self;
            }

            let Some(imported_type) = declared_type.inner_type() else {
                continue;
            };
            imported_reachability = imported_reachability.or(static_reachability);
            let source_provenance = match declared_type.provenance() {
                Provenance::Unknown => Provenance::SingleDefinition(definition),
                provenance => provenance,
            };
            imported_provenance = imported_provenance.or(source_provenance);

            if let Some(builder) = &mut imported_type_builder {
                builder.add(imported_type, static_reachability);
            } else if let Some((first, first_reachability)) = first_imported_type {
                let mut builder = PublicTypeBuilder::new(db, env);
                builder.add(first, first_reachability);
                builder.add(imported_type, static_reachability);
                imported_type_builder = Some(builder);
            } else {
                first_imported_type = Some((imported_type, static_reachability));
            }
        }

        if let Some((first, _)) = first_imported_type {
            let imported_type = imported_type_builder
                .map(PublicTypeBuilder::build)
                .unwrap_or(first);
            let definedness = if imported_reachability.is_always_true() {
                Definedness::AlwaysDefined
            } else {
                Definedness::PossiblyUndefined
            };
            self.place = Some(
                DefinedPlace::new(Some(imported_type))
                    .with_definedness(definedness)
                    .with_provenance(imported_provenance),
            );
        }

        self
    }

    pub(crate) fn ignore_conflicting_declarations(&self) -> PlaceAndQualifiers<'db> {
        self.place
            .map_or(Place::Undefined, |place| {
                Place::Defined(place.with_type(place.ty.unwrap_or_else(Type::unknown)))
            })
            .with_qualifiers(self.qualifiers())
    }

    pub(crate) fn into_place_and_conflicting_declarations(
        self,
    ) -> (
        PlaceAndQualifiers<'db>,
        Option<Box<indexmap::set::Slice<Type<'db>>>>,
    ) {
        (
            self.ignore_conflicting_declarations(),
            self.conflicting_types,
        )
    }
}

/// A type with declaredness information, and a set of type qualifiers.
///
/// This is used to represent the result of looking up the declared type. Consider this
/// example:
/// ```py
/// class C:
///     if flag:
///         variable: ClassVar[int]
/// ```
/// If we look up the declared type of `variable` in the scope of class `C`, we will get
/// the type `int`, a "declaredness" of [`Definedness::PossiblyUndefined`], and the information
/// that this comes with a [`CLASS_VAR`] type qualifier.
///
/// [`CLASS_VAR`]: crate::types::TypeQualifiers::CLASS_VAR
#[derive(
    Debug, Clone, Default, Copy, Hash, PartialEq, Eq, get_size2::GetSize, salsa::SalsaValue,
)]
pub(crate) struct PlaceAndQualifiers<'db> {
    pub(crate) place: Place<'db>,
    pub(crate) qualifiers: TypeQualifiers,
}

impl<'db> PlaceAndQualifiers<'db> {
    pub(crate) fn unbound() -> Self {
        Self::default()
    }

    pub(crate) fn is_undefined(&self) -> bool {
        self.place.is_undefined()
    }

    pub(crate) fn ignore_possibly_undefined(&self) -> Option<Type<'db>> {
        self.place.ignore_possibly_undefined()
    }

    /// Returns `true` if the place has a `ClassVar` type qualifier.
    pub(crate) fn is_class_var(&self) -> bool {
        self.qualifiers.contains(TypeQualifiers::CLASS_VAR)
    }

    /// Returns `true` if the place has a `InitVar` type qualifier.
    pub(crate) fn is_init_var(&self) -> bool {
        self.qualifiers.contains(TypeQualifiers::INIT_VAR)
    }

    /// Returns `true` if the place has a `Required` type qualifier.
    pub(crate) fn is_required(&self) -> bool {
        self.qualifiers.contains(TypeQualifiers::REQUIRED)
    }

    /// Returns `true` if the place has a `NotRequired` type qualifier.
    pub(crate) fn is_not_required(&self) -> bool {
        self.qualifiers.contains(TypeQualifiers::NOT_REQUIRED)
    }

    /// Returns `true` if the place has a `ReadOnly` qualifier or is a nested class.
    pub(crate) fn is_read_only(&self) -> bool {
        self.qualifiers
            .intersects(TypeQualifiers::READ_ONLY | TypeQualifiers::NESTED_CLASS)
    }

    #[must_use]
    pub(crate) fn map_type(
        self,
        f: impl FnOnce(Type<'db>) -> Type<'db>,
    ) -> PlaceAndQualifiers<'db> {
        PlaceAndQualifiers {
            place: self.place.map_type(f),
            qualifiers: self.qualifiers,
        }
    }

    /// Transform place and qualifiers into a [`LookupResult`],
    /// a [`Result`] type in which the `Ok` variant represents a definitely defined place
    /// and the `Err` variant represents a place that is either definitely or possibly undefined.
    ///
    /// For places whose public type differs from their raw stored type, this applies the
    /// public-type policy lazily during lookup.
    pub(crate) fn into_lookup_result(
        self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
    ) -> LookupResult<'db> {
        match self {
            PlaceAndQualifiers {
                place: Place::Defined(place),
                qualifiers,
            } => {
                let ty = place.public_type(db, env);
                let type_and_qualifiers = TypeAndQualifiers::new(ty, place.origin, qualifiers)
                    .with_provenance(place.provenance);
                match place.definedness {
                    Definedness::AlwaysDefined => Ok(type_and_qualifiers),
                    Definedness::PossiblyUndefined => {
                        Err(LookupError::PossiblyUndefined(type_and_qualifiers))
                    }
                }
            }
            PlaceAndQualifiers {
                place: Place::Undefined,
                qualifiers,
            } => Err(LookupError::Undefined(qualifiers)),
        }
    }

    /// Safely unwrap the place and the qualifiers into a [`TypeAndQualifiers`].
    ///
    /// If the place is definitely unbound or possibly unbound, it will be transformed into a
    /// [`LookupError`] and `diagnostic_fn` will be applied to the error value before returning
    /// the result of `diagnostic_fn` (which will be a [`TypeAndQualifiers`]). This allows the caller
    /// to ensure that a diagnostic is emitted if the place is possibly or definitely unbound.
    pub(crate) fn unwrap_with_diagnostic(
        self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        diagnostic_fn: impl FnOnce(LookupError<'db>) -> TypeAndQualifiers<'db>,
    ) -> TypeAndQualifiers<'db> {
        self.into_lookup_result(db, env)
            .unwrap_or_else(diagnostic_fn)
    }

    /// Fallback (partially or fully) to another place if `self` is partially or fully unbound.
    ///
    /// 1. If `self` is definitely bound, return `self` without evaluating `fallback_fn()`.
    /// 2. Else, evaluate `fallback_fn()`:
    ///    1. If `self` is definitely unbound, return the result of `fallback_fn()`.
    ///    2. Else, if `fallback` is definitely unbound, return `self`.
    ///    3. Else, if `self` is possibly unbound and `fallback` is definitely bound,
    ///       return `Place(<union of self-type and fallback-type>, Definedness::AlwaysDefined)`
    ///    4. Else, if `self` is possibly unbound and `fallback` is possibly unbound,
    ///       return `Place(<union of self-type and fallback-type>, Definedness::PossiblyUndefined)`
    #[must_use]
    pub(crate) fn or_fall_back_to(
        self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        fallback_fn: impl FnOnce() -> PlaceAndQualifiers<'db>,
    ) -> Self {
        self.into_lookup_result(db, env)
            .or_else(|lookup_error| lookup_error.or_fall_back_to(db, env, fallback_fn()))
            .into()
    }

    pub(crate) fn cycle_normalized(
        self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        previous_place: Self,
        cycle: &salsa::Cycle,
    ) -> Self {
        let qualifiers = if cycle.iteration() <= 1 {
            self.qualifiers
        } else {
            previous_place.qualifiers.union(self.qualifiers)
        };
        let place = match (previous_place.place, self.place) {
            // In fixed-point iteration of type inference, the member result must be monotonically
            // widened and not "oscillate". The type component is widened by unioning the previous
            // iteration into the current result; after the first couple iterations, the same
            // applies to boundness and qualifiers.
            (Place::Defined(prev), Place::Defined(current)) => Place::Defined(DefinedPlace {
                ty: current.ty.cycle_normalized(db, env, prev.ty, cycle),
                definedness: if cycle.iteration() <= 1
                    || matches!(
                        (prev.definedness, current.definedness),
                        (Definedness::AlwaysDefined, Definedness::AlwaysDefined)
                    ) {
                    current.definedness
                } else {
                    Definedness::PossiblyUndefined
                },
                provenance: prev.provenance.or(current.provenance),
                ..current
            }),
            // If a `Place` in the current cycle is `Defined` but `Undefined` in the previous cycle,
            // that means that its definedness depends on the truthiness of the previous cycle value.
            // In this case, the definedness of the current cycle `Place` is set to `PossiblyUndefined`.
            // Actually, this branch is unreachable. We evaluate the truthiness of non-definitely-bound places as Ambiguous (see #19579),
            // so convergence is guaranteed without resorting to this handling.
            // However, the handling described above may reduce the exactness of reachability analysis,
            // so it may be better to remove it. In that case, this branch is necessary.
            (Place::Undefined, Place::Defined(current)) => Place::Defined(DefinedPlace {
                ty: current.ty.recursive_type_normalized(db, env, cycle),
                definedness: if cycle.iteration() <= 1 {
                    current.definedness
                } else {
                    Definedness::PossiblyUndefined
                },
                ..current
            }),
            // If a `Place` that was `Defined(Divergent)` in the previous cycle is actually found to be unreachable in the current cycle,
            // it is set to `Undefined` (because the cycle initial value does not include meaningful reachability information).
            (Place::Defined(prev), Place::Undefined) => {
                if cycle.head_ids().any(|id| prev.ty == Type::divergent(id)) {
                    Place::Undefined
                } else {
                    Place::Defined(DefinedPlace {
                        ty: prev.ty.recursive_type_normalized(db, env, cycle),
                        definedness: Definedness::PossiblyUndefined,
                        ..prev
                    })
                }
            }
            (Place::Undefined, Place::Undefined) => Place::Undefined,
        };
        PlaceAndQualifiers { place, qualifiers }
    }
}

impl<'db> From<Place<'db>> for PlaceAndQualifiers<'db> {
    fn from(place: Place<'db>) -> Self {
        place.with_qualifiers(TypeQualifiers::empty())
    }
}

#[salsa::tracked(
    returns(copy),
    cycle_initial=|_, id, _, _, _, _, _| Place::bound(Type::divergent(id)).into(),
    cycle_fn=|db, cycle, previous: &PlaceAndQualifiers<'db>, place: PlaceAndQualifiers<'db>, scope: ScopeId<'db>, _, _, _| {
        let env = ProgramEnvironment::from_scope(scope);
        place.cycle_normalized(db, &env, *previous, cycle)
    },
    heap_size=ruff_memory_usage::heap_size
)]
pub(crate) fn place_by_id<'db>(
    db: &'db dyn Db,
    scope: ScopeId<'db>,
    place_id: ScopedPlaceId,
    requires_explicit_reexport: RequiresExplicitReExport,
    considered_definitions: ConsideredDefinitions,
) -> PlaceAndQualifiers<'db> {
    let use_def = use_def_map(db, scope);
    let env = ProgramEnvironment::from_scope(scope);

    // If the place is declared, the public type is based on declarations; otherwise, it's based
    // on inference from bindings.

    let cache = match considered_definitions {
        ConsideredDefinitions::Imported => {
            ReachabilityEvaluationCache::for_import(db, scope, use_def)
        }
        ConsideredDefinitions::EndOfScope | ConsideredDefinitions::AllReachable => None,
    };
    let cache = cache.as_ref();
    let (declarations, imported_final) = match considered_definitions {
        ConsideredDefinitions::EndOfScope | ConsideredDefinitions::Imported => (
            use_def.end_of_scope_declarations(place_id),
            use_def.end_of_scope_imported_final_candidates(place_id),
        ),
        ConsideredDefinitions::AllReachable => (
            use_def.reachable_declarations(place_id),
            use_def.reachable_imported_final_candidates(place_id),
        ),
    };

    let declared =
        place_from_declarations_impl(db, &env, declarations, requires_explicit_reexport, cache)
            .with_imported_final_impl(
                db,
                &env,
                imported_final,
                requires_explicit_reexport,
                cache,
                false,
            );

    let all_considered_bindings = || match considered_definitions {
        ConsideredDefinitions::EndOfScope | ConsideredDefinitions::Imported => {
            use_def.end_of_scope_bindings(place_id)
        }
        ConsideredDefinitions::AllReachable => use_def.reachable_bindings(place_id),
    };

    let qualifiers = declared.qualifiers();
    match declared.place {
        Some(
            declaration @ DefinedPlace {
                ty: Some(ty),
                definedness: Definedness::AlwaysDefined,
                ..
            },
        ) => Place::Defined(declaration.with_type(ty)).with_qualifiers(qualifiers),
        // Place is possibly declared
        Some(DefinedPlace {
            ty: Some(declared_ty),
            origin,
            definedness: Definedness::PossiblyUndefined,
            provenance: declared_provenance,
            ..
        }) => {
            let bindings = all_considered_bindings();
            let boundness_analysis = bindings.boundness_analysis();
            let inferred =
                place_from_bindings_impl(db, &env, bindings, requires_explicit_reexport, cache);

            let place = match inferred.place {
                // Place is possibly undeclared and definitely unbound
                Place::Undefined => {
                    // TODO: We probably don't want to report `AlwaysDefined` here. This requires a bit of
                    // design work though as we might want a different behavior for stubs and for
                    // normal modules.
                    Place::Defined(DefinedPlace {
                        ty: declared_ty,
                        origin,
                        definedness: Definedness::AlwaysDefined,
                        public_type_policy: PublicTypePolicy::Raw,
                        provenance: declared_provenance,
                    })
                }
                // Place is possibly undeclared and (possibly) bound
                Place::Defined(DefinedPlace {
                    ty: inferred_ty,
                    origin,
                    definedness: boundness,
                    provenance: inferred_provenance,
                    ..
                }) => Place::Defined(DefinedPlace {
                    ty: UnionType::from_two_elements(db, &env, inferred_ty, declared_ty),
                    origin,
                    definedness: if boundness_analysis == BoundnessAnalysis::AssumeBound {
                        Definedness::AlwaysDefined
                    } else {
                        boundness
                    },
                    public_type_policy: PublicTypePolicy::Raw,
                    provenance: inferred_provenance.or(declared_provenance),
                }),
            };

            PlaceAndQualifiers { place, qualifiers }
        }
        // Without a declared type, infer the public type from bindings.
        declaration => {
            let bindings = all_considered_bindings();
            let boundness_analysis = bindings.boundness_analysis();
            let mut inferred =
                place_from_bindings_impl(db, &env, bindings, requires_explicit_reexport, cache)
                    .place;

            if let Some(declaration) = declaration {
                if qualifiers.contains(TypeQualifiers::FINAL) {
                    // A bare `Final` keeps its inferred literal type.
                    return inferred.with_qualifiers(qualifiers);
                }
                // A bare `ClassVar` can declare a member before any value is available.
                let Place::Defined(binding) = &mut inferred else {
                    return Place::Defined(declaration.with_type(Type::unknown()))
                        .with_qualifiers(qualifiers);
                };
                binding.provenance = binding.provenance.or(declaration.provenance);
            }

            if boundness_analysis == BoundnessAnalysis::AssumeBound {
                if let Place::Defined(defined) = inferred {
                    if defined.definedness == Definedness::PossiblyUndefined {
                        inferred =
                            Place::Defined(defined.with_definedness(Definedness::AlwaysDefined));
                    }
                }
            }

            // Module-level globals can be mutated externally, and strict application of the
            // gradual guarantee would suggest that if not annotated, all such external mutations
            // should be valid. However, external modifications (or modifications through `global`
            // statements) that would require a different public type are relatively rare. From a
            // practical perspective, we get a better user experience by trusting the inferred type
            // by default, and only requiring annotation for the rare case.
            if inferred.is_undefined() || scope.file_scope_id(db).is_global() {
                return inferred.with_qualifiers(qualifiers);
            }

            // Private scopes cannot be modified externally. We also trust undeclared places
            // in stubs and expose their raw type.
            if scope.scope(db).visibility().is_private() || scope.file(db).is_stub(db) {
                return inferred.with_qualifiers(qualifiers);
            }

            // `__slots__` is a symbol with special behavior in Python's runtime. It can be
            // modified externally, but those changes do not take effect. We therefore issue
            // a diagnostic if we see it being modified externally. In type inference, we
            // can assign a "narrow" type to it even if it is not *declared*. This means we do
            // not have to adjust its public type.
            //
            // `TYPE_CHECKING` is a special variable that should only be assigned `False`
            // at runtime, but is always considered `True` in type checking.
            // See mdtest/known_constants.md#user-defined-type_checking for details.
            let is_considered_non_modifiable = place_id.as_symbol().is_some_and(|symbol_id| {
                matches!(
                    place_table(db, scope).symbol(symbol_id).name().as_str(),
                    "__slots__" | "TYPE_CHECKING"
                )
            });

            if !is_considered_non_modifiable {
                // Public inferred types should expose a promoted view rather than their raw
                // inferred literal form. The adjustment is applied lazily when converting to
                // `LookupResult` via `into_lookup_result`.
                inferred = inferred.with_public_type_policy(PublicTypePolicy::Promote);
            }

            inferred.with_qualifiers(qualifiers)
        }
    }

    // TODO (ticket: https://github.com/astral-sh/ruff/issues/14297) Our handling of boundness
    // currently only depends on bindings, and ignores declarations. This is inconsistent, since
    // we only look at bindings if the place may be undeclared. Consider the following example:
    // ```py
    // x: int
    //
    // if flag:
    //     y: int
    // else
    //     y = 3
    // ```
    // If we import from this module, we will currently report `x` as a definitely-bound place
    // (even though it has no bindings at all!) but report `y` as possibly-unbound (even though
    // every path has either a binding or a declaration for it.)
}

enum DeclarationsBoundnessEvaluator<'map, 'db> {
    AssumeBound,
    BasedOnUnboundVisibility {
        reachability_cache: Option<&'map ReachabilityEvaluationCache<'db>>,
        unbound_visibility: Option<DeclarationWithConstraint<'db>>,
        reachability_constraints: &'map ReachabilityConstraints,
        predicates: &'map IndexSlice<ScopedPredicateId, Predicate<'db>>,
        requires_explicit_reexport: RequiresExplicitReExport,
    },
}

impl<'db> DeclarationsBoundnessEvaluator<'_, 'db> {
    fn evaluate(self, db: &'db dyn Db, all_declarations_definitely_reachable: bool) -> Definedness {
        match self {
            DeclarationsBoundnessEvaluator::AssumeBound => {
                if all_declarations_definitely_reachable {
                    Definedness::AlwaysDefined
                } else {
                    // For declarations, it is important to consider the possibility that they might only
                    // be bound in one control flow path, while the other path contains a binding. In order
                    // to even consider the bindings as well in `place_by_id`, we return `PossiblyUndefined`
                    // here.
                    Definedness::PossiblyUndefined
                }
            }
            DeclarationsBoundnessEvaluator::BasedOnUnboundVisibility {
                reachability_cache,
                reachability_constraints,
                unbound_visibility,
                predicates,
                requires_explicit_reexport,
            } => {
                let undeclared_reachability = match unbound_visibility {
                    Some(DeclarationWithConstraint {
                        declaration,
                        reachability_constraint,
                        ..
                    }) if declaration.is_undefined_or(|def| {
                        is_non_exported(db, def, requires_explicit_reexport)
                    }) =>
                    {
                        evaluate_reachability_with_cache(
                            db,
                            reachability_cache,
                            reachability_constraints,
                            predicates,
                            reachability_constraint,
                        )
                    }
                    _ => Truthiness::AlwaysFalse,
                };
                match undeclared_reachability {
                    Truthiness::AlwaysTrue => {
                        unreachable!(
                            "If we have at least one declaration, the implicit `unbound` binding should not be definitely visible"
                        )
                    }
                    Truthiness::AlwaysFalse | Truthiness::Uninhabited => Definedness::AlwaysDefined,
                    Truthiness::Ambiguous => Definedness::PossiblyUndefined,
                }
            }
        }
    }
}

/// Implementation of [`symbol`].
fn symbol_impl<'db>(
    db: &'db dyn Db,
    scope: ScopeId<'db>,
    table: Option<&PlaceTable>,
    name: &str,
    requires_explicit_reexport: RequiresExplicitReExport,
    considered_definitions: ConsideredDefinitions,
) -> PlaceAndQualifiers<'db> {
    let _span = tracing::trace_span!("symbol", ?name).entered();

    let is_known_module = |known_module| {
        file_to_module(db, scope.program_file(db).resolver_file(db))
            .is_some_and(|module| module.is_known(db, known_module))
    };

    // Check the symbol name first to avoid a module-resolution query for every symbol lookup.
    if matches!(name, "version_info" | "platform") && is_known_module(KnownModule::Sys) {
        match name {
            "version_info" => {
                return Place::bound(Type::sys_version_info()).into();
            }
            "platform" => match scope.program(db).python_platform(db) {
                crate::PythonPlatform::Identifier(platform) => {
                    return Place::bound(Type::string_literal(db, platform.as_str())).into();
                }
                crate::PythonPlatform::All => {
                    // Fall through to the looked up type
                }
            },
            _ => {}
        }
    }

    if name == "name" && is_known_module(KnownModule::Os) {
        match scope.program(db).python_platform(db) {
            crate::PythonPlatform::Identifier(platform) => {
                // In CPython, `os.name` is `"nt"` on Windows and `"posix"` otherwise.
                let os_name = if platform == "win32" { "nt" } else { "posix" };
                return Place::bound(Type::string_literal(db, os_name)).into();
            }
            crate::PythonPlatform::All => {
                // Fall through to the looked up type
            }
        }
    }

    table
        .unwrap_or_else(|| place_table(db, scope))
        .symbol_id(name)
        .map_or_default(|symbol| {
            place_by_id(
                db,
                scope,
                symbol.into(),
                requires_explicit_reexport,
                considered_definitions,
            )
        })
}

/// Pre-computed reachability analysis for loop-back bindings in a loop header.
#[salsa::tracked(
    returns(clone),
    cycle_initial=|db, _, _, definition: Definition<'db>| {
        loop_header_reachability_impl(db, definition, Some(&mut FxHashMap::default()))
    },
    cycle_fn=loop_header_reachability_cycle_recover,
    heap_size = ruff_memory_usage::heap_size,
)]
pub(crate) fn loop_header_reachability<'db>(
    db: &'db dyn Db,
    definition: Definition<'db>,
) -> LoopHeaderReachability<'db> {
    loop_header_reachability_impl(db, definition, None)
}

fn loop_header_reachability_cycle_recover<'db>(
    _db: &'db dyn Db,
    cycle: &salsa::Cycle,
    previous: &LoopHeaderReachability<'db>,
    result: LoopHeaderReachability<'db>,
    _definition: Definition<'db>,
) -> LoopHeaderReachability<'db> {
    result.cycle_normalized(previous, cycle)
}

fn loop_header_reachability_impl<'db>(
    db: &'db dyn Db,
    definition: Definition<'db>,
    mut cycle_initial_cache: Option<&mut FxHashMap<Definition<'db>, Truthiness>>,
) -> LoopHeaderReachability<'db> {
    // This cutoff was chosen by benchmarking real isort to keep loop analysis
    // overhead minimal while preserving diagnostics.
    const MAX_EXACT_LOOP_HEADER_REACHABILITY_NODES: usize = 2048;

    let DefinitionKind::LoopHeader(loop_header_definition) = definition.kind(db) else {
        unreachable!("`loop_header_reachability` called with non-loop-header definition");
    };

    let scope = definition.scope(db);
    let use_def = use_def_map(db, scope);
    let loop_header = use_def.loop_header(loop_header_definition.loop_header_id());
    let place = loop_header_definition.place();

    let mut deleted_reachability = Truthiness::AlwaysFalse;
    let mut deleted_narrowing_constraints = FxIndexSet::default();
    let mut reachable_bindings = FxIndexSet::default();
    let live_bindings: Vec<_> = loop_header.bindings_for_place(place).collect();
    let use_exact_reachability = use_def.reachability_constraints().used_interiors().len()
        <= MAX_EXACT_LOOP_HEADER_REACHABILITY_NODES;
    for live_binding in live_bindings {
        let reachability = if cycle_initial_cache.is_some() {
            Truthiness::Ambiguous
        } else if use_exact_reachability {
            evaluate_reachability(db, use_def, live_binding.reachability_constraint())
        } else if live_binding.reachability_constraint()
            == ScopedReachabilityConstraintId::ALWAYS_FALSE
        {
            Truthiness::AlwaysFalse
        } else {
            Truthiness::Ambiguous
        };
        // Skip unreachable bindings.
        if reachability.is_always_false() {
            continue;
        }

        match use_def.definition(live_binding.binding()) {
            // Assignment validity can depend on this header, so avoid inferring it while
            // initializing a cycle.
            DefinitionState::Defined(def)
                if cycle_initial_cache.is_some() || !is_discarded_dict_key_assignment(db, def) =>
            {
                debug_assert_ne!(
                    def, definition,
                    "loop headers only include bindings from within the loop"
                );
                if def.kind(db).is_loop_header() {
                    // An inner loop can reach a `break` with a header binding that carries a
                    // deletion from an earlier iteration. That deletion also affects boundness
                    // in the enclosing loop.
                    let nested_deleted_reachability =
                        if let Some(cache) = cycle_initial_cache.as_deref_mut() {
                            // Cycle initialization cannot evaluate predicates that could re-enter
                            // the cycle. Memoize this structural walk because a descendant header
                            // can be reached through several containing headers.
                            cache.get(&def).copied().unwrap_or_else(|| {
                                let deleted_reachability =
                                    loop_header_reachability_impl(db, def, Some(cache))
                                        .deleted_reachability;
                                cache.insert(def, deleted_reachability);
                                deleted_reachability
                            })
                        } else {
                            loop_header_reachability(db, def).deleted_reachability
                        };
                    // This binding is reachable, but a conditional loop-back path can make a
                    // definitely reachable nested deletion only possibly reachable here.
                    deleted_reachability =
                        deleted_reachability.or(match nested_deleted_reachability {
                            Truthiness::AlwaysTrue => reachability,
                            other => other,
                        });
                }
                reachable_bindings.insert(ReachableLoopBinding {
                    definition: def,
                    narrowing_constraint: live_binding.narrowing_constraint(),
                });
            }
            // `del` in the loop body is always visible to code after the loop via the
            // normal control flow merge. Updating `deleted_reachability` here is
            // necessary for prior uses in the loop to see it.
            // Discarded dictionary-key bindings also require a fallback to the receiver's
            // value type instead of contributing their assigned value.
            DefinitionState::Defined(_) | DefinitionState::Deleted => {
                deleted_reachability = deleted_reachability.or(reachability);
                deleted_narrowing_constraints.insert(live_binding.narrowing_constraint());
            }
            DefinitionState::Undefined => {
                unreachable!("loop headers only include bindings from within the loop")
            }
        }
    }

    LoopHeaderReachability {
        deleted_reachability,
        deleted_narrowing_constraints: deleted_narrowing_constraints.into_iter().collect(),
        reachable_bindings,
    }
}

/// Result of [`loop_header_reachability`]: pre-computed reachability info for loop-back bindings.
#[derive(Debug, Clone, PartialEq, Eq, get_size2::GetSize, salsa::SalsaValue)]
pub(crate) struct LoopHeaderReachability<'db> {
    /// Reachability of deletions, including those carried by nested loop headers.
    pub(crate) deleted_reachability: Truthiness,
    /// Constraints established after a deletion, member invalidation, or discarded key assignment.
    /// These still narrow the fallback type of the member on the next iteration.
    pub(crate) deleted_narrowing_constraints: Box<[ScopedNarrowingConstraint]>,
    /// Reachable loop-back bindings whose values contribute to inferred types.
    pub(crate) reachable_bindings: FxIndexSet<ReachableLoopBinding<'db>>,
}

impl<'db> LoopHeaderReachability<'db> {
    fn cycle_normalized(
        self,
        previous: &LoopHeaderReachability<'db>,
        cycle: &salsa::Cycle,
    ) -> LoopHeaderReachability<'db> {
        // Avoid losing precision for cycles that are soon to converge.
        // See [`Type::cycle_normalized`] for more details.
        if cycle.iteration() <= crate::TAINTED_CYCLES {
            return self;
        }

        let mut reachable_bindings: FxIndexSet<_> = previous
            .reachable_bindings
            .iter()
            .copied()
            .chain(self.reachable_bindings)
            .collect();
        reachable_bindings.shrink_to_fit();
        let deleted_narrowing_constraints: FxIndexSet<_> = previous
            .deleted_narrowing_constraints
            .iter()
            .copied()
            .chain(self.deleted_narrowing_constraints)
            .collect();

        LoopHeaderReachability {
            deleted_reachability: self.deleted_reachability,
            deleted_narrowing_constraints: deleted_narrowing_constraints.into_iter().collect(),
            reachable_bindings,
        }
    }
}

/// A single reachable loop-back binding with its narrowing constraint.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, get_size2::GetSize, salsa::SalsaValue)]
pub(crate) struct ReachableLoopBinding<'db> {
    pub(crate) definition: Definition<'db>,
    pub(crate) narrowing_constraint: ScopedNarrowingConstraint,
}

/// Implementation of [`place_from_bindings`].
///
/// ## Implementation Note
/// This function gets called cross-module. It, therefore, shouldn't
/// access any AST nodes from the file containing the declarations.
fn place_from_bindings_impl<'db>(
    db: &'db dyn Db,
    env: &ProgramEnvironment<'db>,
    bindings_with_constraints: BindingWithConstraintsIterator<'_, 'db>,
    requires_explicit_reexport: RequiresExplicitReExport,
    reachability_cache: Option<&ReachabilityEvaluationCache<'db>>,
) -> PlaceWithDefinition<'db> {
    if bindings_with_constraints.is_unbound() {
        return PlaceWithDefinition {
            place: Place::Undefined,
            first_definition: None,
        };
    }
    if !requires_explicit_reexport.is_yes()
        && let Some(binding) = bindings_with_constraints.single_unconstrained_binding()
    {
        return PlaceWithDefinition {
            place: Place::bound(binding_type(db, binding)).with_definition(binding),
            first_definition: Some(binding),
        };
    }

    let predicates = bindings_with_constraints.predicates();
    let reachability_constraints = bindings_with_constraints.reachability_constraints();
    let boundness_analysis = bindings_with_constraints.boundness_analysis();
    let sharing = if bindings_with_constraints.as_single().is_some() {
        ProjectionSharing::Isolated
    } else {
        ProjectionSharing::Shared
    };
    let mut bindings_with_constraints = bindings_with_constraints.peekable();

    let is_non_exported = |binding: Definition<'db>| {
        requires_explicit_reexport.is_yes() && !is_reexported(db, binding)
    };

    let unbound_reachability_constraint = match bindings_with_constraints.peek() {
        Some(BindingWithConstraints {
            binding,
            reachability_constraint,
            ..
        }) if binding.is_undefined_or(is_non_exported) => Some(*reachability_constraint),
        _ => None,
    };
    let mut deleted_reachability = Truthiness::AlwaysFalse;

    // Evaluate this lazily because we don't always need it (for example, if there are only
    // deletions, we don't need it), and it can cause us to evaluate reachability constraint
    // expressions, which is extra work and can lead to cycles.
    let unbound_visibility = || {
        unbound_reachability_constraint.map(|reachability_constraint| {
            evaluate_reachability_with_cache(
                db,
                reachability_cache,
                reachability_constraints,
                predicates,
                reachability_constraint,
            )
        })
    };

    let mut saw_unreachable_binding = false;
    let mut first_definition = None;
    let mut provenance = Provenance::Unknown;
    // special handling for synthetic loop header definitions and nested bindings definitions
    let mut only_non_shadowing_bindings = true;
    let mut narrowing_projector = None;

    let mut types = bindings_with_constraints.filter_map(
        |BindingWithConstraints {
             binding,
             kind,
             narrowing_constraint,
             reachability_constraint,
             ..
         }| {
            let binding = match binding {
                DefinitionState::Defined(binding)
                    if kind == BindingKind::DictKeyAssignment
                        && is_discarded_dict_key_assignment(db, binding) =>
                {
                    // This synthesized `d[key] = value` binding was derived from an assignment such
                    // as `d = {key: value}`. If the RHS is not known to be stored unchanged, discard
                    // the binding so that lookup of `d[key]` can fall back to `d`.
                    return None;
                }
                DefinitionState::Defined(binding) => binding,
                DefinitionState::Undefined => {
                    return None;
                }
                DefinitionState::Deleted => {
                    deleted_reachability = deleted_reachability.or_else(|| {
                        evaluate_reachability_with_cache(
                            db,
                            reachability_cache,
                            reachability_constraints,
                            predicates,
                            reachability_constraint,
                        )
                    });
                    return None;
                }
            };

            if is_non_exported(binding) {
                return None;
            }

            let static_reachability = evaluate_reachability_with_cache(
                db,
                reachability_cache,
                reachability_constraints,
                predicates,
                reachability_constraint,
            );

            if static_reachability.is_always_false() {
                // If the static reachability evaluates to false, the binding is either not reachable
                // from the start of the scope, or there is no control flow path from that binding to
                // the use of the place that we are investigating. There are three interesting cases
                // to consider:
                //
                // ```py
                // def f1():
                //     if 1 == 2:
                //         x = 1
                //     use(x)
                //
                // def f2():
                //     y = 1
                //     return
                //     use(y)
                //
                // def f3(flag: bool):
                //     if flag:
                //         z = 1
                //     else:
                //         z = 2
                //         if z == 2:
                //             return
                //     use(z)
                // ```
                //
                // In the first case, there is a single explicit binding for `x`, but it is not
                // reachable from the start of the scope. However, the use of `x` is reachable
                // (`unbound_visibility()` returns `Some(Truthiness::AlwaysTrue)`). This means that
                // `x` is unbound and we should return `Place::Undefined`.
                //
                // In the second case, the binding of `y` is reachable, but there is no control flow
                // path from the beginning of the scope, through that binding, to the use of `y` that
                // we are investigating. There is also no control flow path from the start of the
                // scope, through the implicit `y = <unbound>` binding, to the use of `y`. The
                // assignment to `y` shadows that binding, so `unbound_visibility()` returns `None`.
                // Since there are no other bindings, no control flow path can reach this use of
                // `y`, implying that we are in unreachable section of code. We infer `Never` for
                // `y`. Returning `Place::Undefined` would cause us to infer `Unknown` even though
                // the `unresolved-reference` diagnostic is suppressed here.
                //
                // In the third case, we have two bindings for `z`. The first one is visible (there
                // is a path of control flow from the start of the scope, through that binding, to
                // the use of `z`). So we consider the case that we now encounter the second binding
                // `z = 2`, which is not visible due to the early return. The `z = <unbound>` binding
                // is not live (shadowed by the other bindings), so `unbound_visibility()` returns
                // `None`. Here, we are *not* in an unreachable section of code. We ignore `z = 2`
                // and infer the type of `z` from `z = 1`.
                //
                // We defer the `Never` fallback until we've checked all the bindings. If only a
                // deletion can reach the use, the place is undefined.
                saw_unreachable_binding = true;
                return None;
            }

            // We need to "look through" loop header definitions to do boundness analysis. The
            // actual type is computed by `infer_loop_header_definition` via `binding_type` below,
            // like all other bindings, so that it can participate in fixpoint iteration.
            if kind == BindingKind::LoopHeader {
                let loop_header = loop_header_reachability(db, binding);
                deleted_reachability = deleted_reachability.or(loop_header.deleted_reachability);
                // If all the bindings in the loop are in statically false branches, it might be
                // that none of them loop-back. In that case short-circuit, so that we don't
                // produce an `Unknown` fallback type, and so that `Place::Undefined` is still a
                // possibility below.
                if loop_header.reachable_bindings.is_empty() {
                    return None;
                }
            } else if kind == BindingKind::NestedBindings {
                // Nested bindings definitions similar to loop header definitions, synthetic
                // bindings with special shadowing behavior. They can also coexist with `UNBOUND`.
            } else {
                only_non_shadowing_bindings = false;
            }

            first_definition.get_or_insert(binding);
            provenance = provenance.or(Provenance::SingleDefinition(binding));
            let binding_ty = binding_type(db, binding);
            let narrowed = match narrowing_constraint.constraint() {
                ScopedNarrowingConstraint::ALWAYS_TRUE => binding_ty,
                ScopedNarrowingConstraint::ALWAYS_FALSE => Type::Never,
                constraint => narrowing_projector
                    .get_or_insert_with(|| {
                        NarrowingProjector::new(
                            db,
                            env,
                            narrowing_constraint.narrowing_constraints(),
                            PredicateEvaluator::for_graph(
                                predicates,
                                reachability_constraints,
                                reachability_cache,
                            ),
                            narrowing_constraint.predicate_narrowing_targets(),
                            binding.place(db),
                            binding_ty,
                        )
                    })
                    .narrow(constraint, binding_ty, sharing),
            };
            Some((narrowed, static_reachability))
        },
    );

    let place = if let Some((first, first_reachability)) = types.next() {
        let ty = if let Some((second, second_reachability)) = types.next() {
            let mut builder = PublicTypeBuilder::new(db, env);
            builder.add(first, first_reachability);
            builder.add(second, second_reachability);

            for (ty, reachability) in types {
                builder.add(ty, reachability);
            }

            builder.build()
        } else {
            first
        };

        let boundness = match boundness_analysis {
            BoundnessAnalysis::AssumeBound => Definedness::AlwaysDefined,
            BoundnessAnalysis::BasedOnUnboundVisibility => match unbound_visibility() {
                Some(Truthiness::AlwaysTrue) if only_non_shadowing_bindings => {
                    // Loop header and nested binding definitions don't shadow prior bindings, so
                    // UNBOUND can still be definitely-visible alongside them. See "Use with loop
                    // header and also `UNBOUND` definitely visible" in `while_loop.md`.
                    Definedness::PossiblyUndefined
                }
                Some(Truthiness::AlwaysTrue) => {
                    unreachable!(
                        "If we have at least one binding, the implicit `unbound` binding should not be definitely visible"
                    )
                }
                Some(Truthiness::AlwaysFalse | Truthiness::Uninhabited) | None => {
                    Definedness::AlwaysDefined
                }
                Some(Truthiness::Ambiguous) => Definedness::PossiblyUndefined,
            },
        };

        match deleted_reachability {
            Truthiness::AlwaysFalse | Truthiness::Uninhabited => Place::Defined(
                DefinedPlace::new(ty)
                    .with_definedness(boundness)
                    .with_provenance(provenance),
            ),
            Truthiness::AlwaysTrue => Place::Undefined,
            Truthiness::Ambiguous => Place::Defined(
                DefinedPlace::new(ty)
                    .with_definedness(Definedness::PossiblyUndefined)
                    .with_provenance(provenance),
            ),
        }
    } else if saw_unreachable_binding
        && !deleted_reachability.may_be_true()
        && unbound_visibility().is_none_or(Truthiness::is_always_false)
    {
        Place::bound(Type::Never)
    } else {
        Place::Undefined
    };

    PlaceWithDefinition {
        place,
        first_definition,
    }
}

pub(super) struct PlaceWithDefinition<'db> {
    pub(super) place: Place<'db>,
    pub(super) first_definition: Option<Definition<'db>>,
}

/// Accumulates types from multiple bindings or declarations, and eventually builds a
/// union type from them.
///
/// `@overload`ed function literal types are discarded if they are definitely followed
/// by their implementation. This is to ensure that we do not merge all of them into the
/// union type. The last one will include the other overloads already.
struct PublicTypeBuilder<'db> {
    db: &'db dyn Db,
    queue: Option<Type<'db>>,
    env: ProgramEnvironment<'db>,
    elements: smallvec::SmallVec<[Type<'db>; 2]>,
}

impl<'db> PublicTypeBuilder<'db> {
    fn new(db: &'db dyn Db, env: &ProgramEnvironment<'db>) -> Self {
        PublicTypeBuilder {
            db,
            queue: None,
            env: env.clone(),
            elements: smallvec::SmallVec::new(),
        }
    }

    fn drain_queue(&mut self) {
        if let Some(queued_element) = self.queue.take() {
            self.elements.push(queued_element);
        }
    }

    fn add(&mut self, element: Type<'db>, reachability: Truthiness) -> bool {
        let db = self.db;
        match element {
            Type::FunctionLiteral(function) => {
                let last_definition = function.literal(db).last_definition;
                if last_definition.is_overload(db) {
                    // Distinct overloaded function values can be assigned to the same public
                    // symbol in separate branches. Preserve the queued value unless the next
                    // overload belongs to the same place.
                    if !self.queue.is_some_and(|queued| {
                        let Type::FunctionLiteral(queued_function) = queued else {
                            return false;
                        };
                        function.has_same_place_as(db, queued_function)
                    }) {
                        self.drain_queue();
                    }

                    self.queue = Some(element);
                    false
                } else {
                    // An unconditional implementation shadows preceding overload definitions. A
                    // conditional definition, however, can be only one public possibility among
                    // several, so keep any unrelated queued overloaded function in the union.
                    if reachability.is_always_true()
                        || self.queue.is_some_and(|queued| {
                            let Type::FunctionLiteral(queued_function) = queued else {
                                return false;
                            };
                            let queued_definition = queued_function.last_definition(db);
                            function.contains_definition(db, queued_definition)
                        })
                    {
                        self.queue = None;
                    } else {
                        self.drain_queue();
                    }
                    self.elements.push(element);
                    true
                }
            }
            _ => {
                self.drain_queue();
                self.elements.push(element);
                true
            }
        }
    }

    fn build(mut self) -> Type<'db> {
        self.drain_queue();
        UnionType::normalize_place_types(self.db, &self.env, &self.elements)
    }
}

/// Accumulates multiple (potentially conflicting) declared types and type qualifiers,
/// and eventually builds a union from them.
#[derive(Default)]
struct DeclaredTypeBuilder<'db> {
    inner: Option<PublicTypeBuilder<'db>>,
    qualifiers: TypeQualifiers,
    first_type: Option<Type<'db>>,
    conflicting_types: FxOrderSet<Type<'db>>,
}

impl<'db> DeclaredTypeBuilder<'db> {
    fn add(
        &mut self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        element: DeclaredType<'db>,
        reachability: Truthiness,
    ) {
        self.qualifiers |= element.qualifiers();
        let Some(element_ty) = element.inner_type() else {
            return;
        };
        let inner = self
            .inner
            .get_or_insert_with(|| PublicTypeBuilder::new(db, env));
        debug_assert!(std::ptr::eq(db, inner.db));
        if inner.add(element_ty, reachability) {
            if let Some(first_ty) = self.first_type {
                if !first_ty.is_equivalent_to(db, env, element_ty) {
                    self.conflicting_types.insert(element_ty);
                }
            } else {
                self.first_type = Some(element_ty);
            }
        }
    }

    fn build(mut self) -> DeclaredTypeAndConflictingTypes<'db> {
        let ty = self.inner.map(PublicTypeBuilder::build);
        let ty = DeclaredType::new(ty, TypeOrigin::Declared, self.qualifiers);
        if self.conflicting_types.is_empty() {
            (ty, None)
        } else {
            self.conflicting_types.insert_before(
                0,
                self.first_type
                    .expect("there must be a first type if there are conflicting types"),
            );
            (ty, Some(self.conflicting_types.into_boxed_slice()))
        }
    }
}

/// Implementation of [`place_from_declarations`].
///
/// ## Implementation Note
/// This function gets called cross-module. It, therefore, shouldn't
/// access any AST nodes from the file containing the declarations.
fn place_from_declarations_impl<'db>(
    db: &'db dyn Db,
    env: &ProgramEnvironment<'db>,
    declarations_iterator: DeclarationsIterator<'_, 'db>,
    requires_explicit_reexport: RequiresExplicitReExport,
    reachability_cache: Option<&ReachabilityEvaluationCache<'db>>,
) -> PlaceFromDeclarationsResult<'db> {
    let predicates = declarations_iterator.predicates();
    let reachability_constraints = declarations_iterator.reachability_constraints();
    let boundness_analysis = declarations_iterator.boundness_analysis();

    let declarations;

    let boundness_evaluator = match boundness_analysis {
        BoundnessAnalysis::AssumeBound => {
            declarations = Either::Left(declarations_iterator);
            DeclarationsBoundnessEvaluator::AssumeBound
        }
        BoundnessAnalysis::BasedOnUnboundVisibility => {
            let mut declarations_iterator = declarations_iterator.peekable();
            let unbound_visibility = declarations_iterator.peek().cloned();
            declarations = Either::Right(declarations_iterator);
            DeclarationsBoundnessEvaluator::BasedOnUnboundVisibility {
                reachability_cache,
                unbound_visibility,
                predicates,
                reachability_constraints,
                requires_explicit_reexport,
            }
        }
    };

    let mut first_declaration = None;
    let mut provenance = Provenance::Unknown;
    let mut all_declarations_definitely_reachable = true;
    let mut has_qualifier_only_declaration = false;

    let mut types = declarations.filter_map(|declaration_with_constraint| {
        let DeclarationWithConstraint {
            declaration,
            reachability_constraint,
            ..
        } = declaration_with_constraint;

        let DefinitionState::Defined(declaration) = declaration else {
            return None;
        };

        if is_non_exported(db, declaration, requires_explicit_reexport) {
            return None;
        }

        let static_reachability = evaluate_reachability_with_cache(
            db,
            reachability_cache,
            reachability_constraints,
            predicates,
            reachability_constraint,
        );

        if static_reachability.is_always_false() {
            None
        } else {
            let declared_type = inferred_declaration(db, declaration).declared()?;
            has_qualifier_only_declaration |= declared_type.inner_type().is_none();
            first_declaration.get_or_insert(declaration);
            provenance = provenance.or(Provenance::SingleDefinition(declaration));
            all_declarations_definitely_reachable =
                all_declarations_definitely_reachable && static_reachability.is_always_true();

            Some((declared_type, static_reachability))
        }
    });

    if let Some((first, first_reachability)) = types.next() {
        let (declared, conflicting) = if let Some((second, second_reachability)) = types.next() {
            let mut builder = DeclaredTypeBuilder::default();
            builder.add(db, env, first, first_reachability);
            builder.add(db, env, second, second_reachability);
            for (element, reachability) in types {
                builder.add(db, env, element, reachability);
            }
            builder.build()
        } else {
            (first, None)
        };

        // When only some paths declare a type, public lookup also considers the inferred
        // type of the bindings, just as it would for paths with no annotation at all.
        let boundness = if has_qualifier_only_declaration && declared.inner_type().is_some() {
            Definedness::PossiblyUndefined
        } else {
            boundness_evaluator.evaluate(db, all_declarations_definitely_reachable)
        };

        PlaceFromDeclarationsResult {
            place: Some(
                DefinedPlace::new(declared.inner_type())
                    .with_origin(TypeOrigin::Declared)
                    .with_definedness(boundness)
                    .with_provenance(provenance),
            ),
            declared_qualifiers: declared.qualifiers(),
            imported_qualifiers: TypeQualifiers::empty(),
            conflicting_types: conflicting,
            has_qualifier_only_declaration,
            first_declaration,
        }
    } else {
        PlaceFromDeclarationsResult::default()
    }
}

fn is_non_exported<'db>(
    db: &'db dyn Db,
    declaration: Definition<'db>,
    requires_explicit_reexport: RequiresExplicitReExport,
) -> bool {
    requires_explicit_reexport.is_yes() && !is_reexported(db, declaration)
}

impl<'db> Place<'db> {
    /// Checks whether this module member could be an implicit re-export without resolving
    /// individual bindings or evaluating `__all__`.
    pub(crate) fn implicit_reexport_candidate(
        self,
        db: &'db dyn Db,
    ) -> Option<ImplicitReexportCandidate<'db>> {
        let Place::Defined(place) = self else {
            return None;
        };
        // A declaration on every path supplies the public type independently of the imports.
        if place.origin.is_declared() {
            return None;
        }
        match place.provenance {
            // Submodules and names supplied by `__getattr__` have no source binding.
            Provenance::Unknown => None,
            Provenance::SingleDefinition(definition) => (!definition.is_reexported(db))
                .then_some(ImplicitReexportCandidate::Import(definition)),
            Provenance::MultipleDefinitions => Some(ImplicitReexportCandidate::MultipleDefinitions),
        }
    }
}

/// A module member whose bindings may include an implicit re-export.
pub(crate) enum ImplicitReexportCandidate<'db> {
    Import(Definition<'db>),
    MultipleDefinitions,
}

impl<'db> ImplicitReexportCandidate<'db> {
    /// Returns an import that implicitly re-exports `name` from the runtime module `file`.
    ///
    /// Both branches below contribute to the type of `User`. The second import
    /// alone is enough to trigger the diagnostic.
    ///
    /// ```python
    /// if use_v2:
    ///     from v2 import User as User
    /// else:
    ///     from v1 import User
    /// ```
    pub(crate) fn resolve(
        self,
        db: &'db dyn Db,
        file: ProgramFile<'db>,
        name: &str,
    ) -> Option<Definition<'db>> {
        let scope = global_scope(db, file);
        let table = place_table(db, scope);
        let import = match self {
            Self::Import(import) => import,
            Self::MultipleDefinitions => {
                implicit_import_from_bindings(db, scope, table.symbol_id(name)?)?
            }
        };

        if !table
            .symbol_by_name("__all__")
            .is_some_and(Symbol::is_bound)
        {
            return Some(import);
        }

        // If we can't determine the contents of `__all__`, the module may explicitly export `name`.
        let exports = dunder_all_names(db, file)?;
        (!exports.contains(name)).then_some(import)
    }
}

/// Returns the first import without a redundant alias among the symbol's bindings.
///
/// Resolving multiple bindings reads each definition's AST-backed `kind` field.
/// Keep that dependency here so the importer can reuse an unchanged result.
#[salsa::tracked(returns(copy), cycle_initial = |_, _, _, _, _| None, heap_size = ruff_memory_usage::heap_size)]
fn implicit_import_from_bindings<'db>(
    db: &'db dyn Db,
    scope: ScopeId<'db>,
    symbol: ScopedSymbolId,
) -> Option<Definition<'db>> {
    let bindings = use_def_map(db, scope).end_of_scope_symbol_bindings(symbol);
    definitions::DefinitionResolution::from_bindings(db, bindings)
        .definitions()
        .iter()
        .copied()
        .find(|definition| !definition.is_reexported(db))
}

// Returns `true` if the `definition` is re-exported.
//
// This will first check if the definition is using the "redundant alias" pattern like `import foo
// as foo` or `from foo import bar as bar`. If it's not, it will check whether the symbol is being
// exported via `__all__`.
fn is_reexported(db: &dyn Db, definition: Definition<'_>) -> bool {
    // This information is computed by the semantic index builder.
    if definition.is_reexported(db) {
        return true;
    }
    // At this point, the definition should either be an `import` or `from ... import` statement.
    // This is because the default value of `is_reexported` is `true` for any other kind of
    // definition.
    let Some(all_names) = dunder_all_names(db, definition.program_file(db)) else {
        return false;
    };
    let table = place_table(db, definition.scope(db));
    let symbol_id = definition.place(db).expect_symbol();
    let symbol_name = table.symbol(symbol_id).name();
    all_names.contains(symbol_name)
}

pub(crate) mod implicit_globals {
    use ruff_db::parsed::parsed_module;
    use ruff_python_ast as ast;
    use ruff_python_ast::name::Name;
    use ty_module_resolver::KnownModule;

    use crate::db::Db;
    use crate::module_docstring;
    use crate::place::{Definedness, PlaceAndQualifiers};
    use crate::reachability::evaluate_reachability;
    use crate::types::{KnownClass, MemberLookupPolicy, Parameter, Parameters, Signature, Type};
    use crate::{Program, ProgramEnvironment};
    use ruff_python_ast::PythonVersion;
    use ty_python_core::definition::{DefinitionKind, DefinitionState};
    use ty_python_core::scope::{NodeWithScopeRef, ScopeId};
    use ty_python_core::symbol::Symbol;
    use ty_python_core::{ProgramFile, place_table, semantic_index, use_def_map};

    use super::{DefinedPlace, Place, core_module_scope, is_reexported, place_from_declarations};

    /// Returns the body scope when all reachable, exported definitions of `name`
    /// in a vendored module are the same direct class definition.
    ///
    /// This can be used as a fast-path to avoid query cycles.
    fn try_vendored_class_scope<'db>(
        db: &'db dyn Db,
        module_scope: ScopeId<'db>,
        name: &str,
    ) -> Option<ScopeId<'db>> {
        let program_file = module_scope.program_file(db);
        let file = program_file.file(db);
        if !file.path(db).is_vendored_path() {
            return None;
        }
        let symbol_id = place_table(db, module_scope).symbol_id(name)?;
        let use_def = use_def_map(db, module_scope);
        let module = parsed_module(db, program_file.python_file(db)).load(db);
        let index = semantic_index(db, program_file);
        let mut body_scope = None;

        for binding in use_def.end_of_scope_symbol_bindings(symbol_id) {
            let DefinitionState::Defined(definition) = binding.binding else {
                continue;
            };
            if file.is_stub(db) && !is_reexported(db, definition) {
                continue;
            }
            if evaluate_reachability(db, use_def, binding.reachability_constraint).is_always_false()
            {
                continue;
            }

            let DefinitionKind::Class(class) = definition.kind(db) else {
                return None;
            };
            let class_scope = index
                .node_scope(NodeWithScopeRef::Class(class.node(&module)))
                .to_scope_id(db, program_file);
            if body_scope.is_some_and(|body_scope| body_scope != class_scope) {
                return None;
            }
            body_scope = Some(class_scope);
        }

        body_scope
    }

    /// Return the body scope of the canonical `types.ModuleType` class.
    fn module_type_body_scope<'db>(
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
    ) -> Option<ScopeId<'db>> {
        module_type_body_scope_inner(db, env.program(db))
    }

    #[salsa::tracked(returns(copy), heap_size=ruff_memory_usage::heap_size)]
    fn module_type_body_scope_inner<'db>(
        db: &'db dyn Db,
        program: Program<'db>,
    ) -> Option<ScopeId<'db>> {
        let env = ProgramEnvironment::from_program(program);
        let module_scope = core_module_scope(db, &env, KnownModule::Types)?;
        try_vendored_class_scope(db, module_scope, "ModuleType").or_else(|| {
            KnownClass::ModuleType
                .try_to_class_literal(db, &env)
                .map(|class| class.body_scope(db))
        })
    }

    /// Checks for potential declarations of module globals without inferring their types.
    pub(crate) struct GlobalDeclarations<'db> {
        implicit: &'db [Name],
    }

    impl<'db> GlobalDeclarations<'db> {
        pub(crate) fn new(db: &'db dyn Db, env: &ProgramEnvironment<'db>) -> Self {
            Self {
                implicit: module_type_symbols(db, env),
            }
        }

        /// Includes explicit declarations even if they don't reach a particular binding.
        pub(crate) fn may_declare(&self, symbol: &Symbol) -> bool {
            symbol.is_declared() || self.implicitly_declares(symbol.name())
        }

        fn implicitly_declares(&self, name: &str) -> bool {
            self.implicit.iter().any(|member| member == name)
        }
    }

    pub(crate) fn module_type_implicit_global_declaration<'db>(
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        name: &str,
    ) -> PlaceAndQualifiers<'db> {
        if !GlobalDeclarations::new(db, env).implicitly_declares(name) {
            return Place::Undefined.into();
        }
        let Some(module_type_scope) = module_type_body_scope(db, env) else {
            return Place::Undefined.into();
        };
        let place_table = place_table(db, module_type_scope);
        let Some(symbol_id) = place_table.symbol_id(name) else {
            return Place::Undefined.into();
        };
        place_from_declarations(
            db,
            env,
            use_def_map(db, module_type_scope).end_of_scope_symbol_declarations(symbol_id),
        )
        .ignore_conflicting_declarations()
    }

    /// Looks up the type of an "implicit global symbol". Returns [`Place::Undefined`] if
    /// `name` is not present as an implicit symbol in module-global namespaces.
    ///
    /// Implicit global symbols are symbols such as `__doc__`, `__name__`, and `__file__`
    /// that are implicitly defined in every module's global scope. Because their type is
    /// always the same, we simply look these up as instance attributes on `types.ModuleType`.
    ///
    /// Note that this function should only be used as a fallback if a symbol is being looked
    /// up in the global scope **from within the same file**. If the symbol is being looked up
    /// from outside the file (e.g. via imports), use [`super::imported_symbol`] (or fallback logic
    /// like the logic used in that function) instead. The reason is that this function returns
    /// [`Place::Undefined`] for `__init__` and `__dict__` (which cannot be found in globals if
    /// the lookup is being done from the same file) -- but these symbols *are* available in the
    /// global scope if they're being imported **from a different file**.
    pub(crate) fn module_type_implicit_global_symbol<'db>(
        db: &'db dyn Db,
        file: ProgramFile<'db>,
        name: &str,
    ) -> PlaceAndQualifiers<'db> {
        let env = ProgramEnvironment::from_file(file);
        match name {
            // We special-case `__file__` here because we know that for an internal implicit global
            // lookup in a Python module, it is always a string, even though typeshed says `str |
            // None`.
            "__file__" => Place::bound(KnownClass::Str.to_instance(db, &env)).into(),

            // We special-case `__doc__` because a module with a literal docstring has `__doc__`
            // set to that string at runtime. We only narrow when a docstring is present: `__doc__`
            // may be set dynamically, so we fall back to the typeshed's `str | None`.
            "__doc__" if module_docstring(db, file.python_file(db)).is_some() => {
                // Docstrings are stripped in `-OO` optimized mode, but here we assume that the
                // existence of an actual docstring AND the usage of `__doc__` is reason enough to
                // believe that it will exist at runtime.
                Place::bound(KnownClass::Str.to_instance(db, &env)).into()
            }

            "__builtins__" => Place::bound(Type::any()).into(),

            "__debug__" => Place::bound(KnownClass::Bool.to_instance(db, &env)).into(),

            // Created lazily by the warnings machinery; may be absent.
            // Model as possibly-unbound to avoid false negatives.
            "__warningregistry__" => Place::Defined(
                DefinedPlace::new(KnownClass::Dict.to_specialized_instance(
                    db,
                    &env,
                    &[Type::any(), KnownClass::Int.to_instance(db, &env)],
                ))
                .with_definedness(Definedness::PossiblyUndefined),
            )
            .into(),

            // Marked as possibly-unbound as it is only present in the module namespace
            // if at least one global symbol is annotated in the module.
            "__annotate__" if env.python_version(db) >= PythonVersion::PY314 => {
                let signature = Signature::new(
                    Parameters::standard([Parameter::positional_only(Some(Name::new_static(
                        "format",
                    )))
                    .with_annotated_type(KnownClass::Int.to_instance(db, &env))]),
                    KnownClass::Dict.to_specialized_instance(
                        db,
                        &env,
                        &[KnownClass::Str.to_instance(db, &env), Type::any()],
                    ),
                );
                Place::Defined(
                    DefinedPlace::new(Type::function_like_callable(db, signature))
                        .with_definedness(Definedness::PossiblyUndefined),
                )
                .into()
            }

            // In general we wouldn't check to see whether a symbol exists on a class before doing the
            // `.member()` call on the instance type -- we'd just do the `.member`() call on the instance
            // type, since it has the same end result. The reason to only call `.member()` on `ModuleType`
            // when absolutely necessary is that this function is used in a very hot path (name resolution
            // in `infer.rs`). We use less idiomatic (and much more verbose) code here as a micro-optimisation.
            _ => {
                if !GlobalDeclarations::new(db, &env).implicitly_declares(name) {
                    return Place::Undefined.into();
                }
                KnownClass::ModuleType
                    .to_instance(db, &env)
                    .member_lookup_with_policy(
                        db,
                        &env,
                        name,
                        MemberLookupPolicy::NO_GETATTR_LOOKUP,
                    )
            }
        }
    }

    /// An internal micro-optimisation for `module_type_implicit_global_symbol`.
    ///
    /// This function returns a list of the symbols that typeshed declares in the
    /// body scope of the stub for the class `types.ModuleType`.
    ///
    /// The returned list excludes the attributes `__dict__` and `__init__`. These are very
    /// special members that can be accessed as attributes on the module when imported,
    /// but cannot be accessed as globals *inside* the module.
    ///
    /// The list also excludes `__getattr__`. `__getattr__` is even more special: it doesn't
    /// exist at runtime, but typeshed includes it to reduce false positives associated with
    /// functions that dynamically import modules and return `Instance(types.ModuleType)`.
    /// We should ignore it for any known module-literal type.
    ///
    /// Conceptually this function could be a `Set` rather than a list,
    /// but the number of symbols declared in this scope is likely to be very small,
    /// so the cost of hashing the names is likely to be more expensive than it's worth.
    fn module_type_symbols_from_scope(
        db: &dyn Db,
        module_type_scope: ScopeId<'_>,
    ) -> smallvec::SmallVec<[ast::name::Name; 8]> {
        let module_type_symbol_table = place_table(db, module_type_scope);

        module_type_symbol_table
            .symbols()
            .filter(|symbol| symbol.is_declared())
            .map(Symbol::name)
            .filter(|symbol_name| {
                !matches!(
                    symbol_name.as_str(),
                    "__dict__" | "__getattr__" | "__init__"
                )
            })
            .cloned()
            .collect()
    }

    fn module_type_symbols<'db>(
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
    ) -> &'db [ast::name::Name] {
        module_type_symbols_inner(db, env.program(db))
    }

    #[salsa::tracked(
        returns(deref),
        cycle_initial=|_, _, _, _| smallvec::SmallVec::default(),
        heap_size=ruff_memory_usage::heap_size
    )]
    fn module_type_symbols_inner<'db>(
        db: &'db dyn Db,
        program: Program<'db>,
    ) -> smallvec::SmallVec<[ast::name::Name; 8]> {
        let env = ProgramEnvironment::from_program(program);
        let Some(module_type_scope) = module_type_body_scope(db, &env) else {
            // The most likely way we get here is if a user specified a `--custom-typeshed-dir`
            // without a resolvable `ModuleType` class in the `stdlib/types.pyi` stub.
            return smallvec::SmallVec::default();
        };
        module_type_symbols_from_scope(db, module_type_scope)
    }

    /// Returns an iterator over all implicit module global symbols and their types.
    ///
    /// This is used for completions in the global scope of a module. It returns
    /// the correct types for special-cased symbols like `__file__` (which is `str`
    /// for the current module, not `str | None`).
    pub(crate) fn all_implicit_module_globals<'db>(
        db: &'db dyn Db,
        file: ProgramFile<'db>,
    ) -> impl Iterator<Item = (Name, Type<'db>)> + 'db {
        // Special-cased implicit globals that are not in `module_type_symbols`
        let special_cased = ["__builtins__", "__debug__", "__warningregistry__"]
            .into_iter()
            .map(Name::new_static);

        // All symbols from ModuleType (already includes `__file__`, `__name__`, etc.)
        let env = ProgramEnvironment::from_file(file);
        let module_type_syms = module_type_symbols(db, &env).iter().cloned();

        // Combine and map to (name, type) pairs
        special_cased
            .chain(module_type_syms)
            .filter_map(move |name| {
                let place = module_type_implicit_global_symbol(db, file, name.as_str());
                // Only include bound symbols
                place.place.ignore_possibly_undefined().map(|ty| (name, ty))
            })
    }

    #[cfg(test)]
    mod tests {
        use super::*;
        use crate::db::tests::setup_db;

        #[test]
        fn module_type_symbols_includes_declared_types_but_not_referenced_types() {
            let db = setup_db();
            let db = &db;
            let env = db.program_environment();
            let symbol_names = module_type_symbols(db, &env);

            let dunder_name_symbol_name = ast::name::Name::new_static("__name__");
            assert!(symbol_names.contains(&dunder_name_symbol_name));

            let property_symbol_name = ast::name::Name::new_static("property");
            assert!(!symbol_names.contains(&property_symbol_name));
        }
    }
}

/// Looks up the type of an "implicit class body symbol". Returns [`Place::Undefined`] if
/// `name` is not present as an implicit symbol in class bodies.
///
/// Implicit class body symbols are symbols such as `__qualname__`, `__module__`, `__doc__`,
/// and `__firstlineno__` that Python implicitly makes available inside a class body during
/// class creation.
///
/// See <https://docs.python.org/3/reference/datamodel.html#creating-the-class-object>
pub(crate) fn class_body_implicit_symbol<'db>(
    db: &'db dyn Db,
    env: &ProgramEnvironment<'db>,
    name: &str,
) -> PlaceAndQualifiers<'db> {
    match name {
        "__qualname__" => Place::bound(KnownClass::Str.to_instance(db, env)).into(),
        "__module__" => Place::bound(KnownClass::Str.to_instance(db, env)).into(),
        // __doc__ is `str` if there's a docstring, `None` if there isn't
        "__doc__" => Place::bound(UnionType::from_two_elements(
            db,
            env,
            KnownClass::Str.to_instance(db, env),
            Type::none(db, env),
        ))
        .into(),
        // __firstlineno__ was added in Python 3.13
        "__firstlineno__" if env.python_version(db) >= PythonVersion::PY313 => {
            Place::bound(KnownClass::Int.to_instance(db, env)).into()
        }
        _ => Place::Undefined.into(),
    }
}

#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
pub(crate) enum RequiresExplicitReExport {
    Yes,
    No,
}

impl RequiresExplicitReExport {
    const fn is_yes(self) -> bool {
        matches!(self, RequiresExplicitReExport::Yes)
    }
}

/// Specifies which definitions should be considered when looking up a place.
///
/// In the example below, the `EndOfScope` variant would consider the `x = 2` and `x = 3` definitions,
/// while the `AllReachable` variant would also consider the `x = 1` definition.
/// ```py
/// def _():
///     x = 1
///
///     x = 2
///
///     if flag():
///         x = 3
/// ```
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
pub(crate) enum ConsideredDefinitions {
    /// Consider only the definitions that are "live" at the end of the scope, i.e. those
    /// that have not been shadowed or deleted.
    EndOfScope,
    /// Consider the definitions live at module exit, assuming initialization succeeded.
    Imported,
    /// Consider all definitions that are reachable from the start of the scope.
    AllReachable,
}

#[cfg(test)]
mod tests {
    use std::assert_matches;

    use super::*;
    use crate::db::tests::{TestDb, setup_db};

    #[test]
    fn test_symbol_or_fall_back_to() {
        use Definedness::{AlwaysDefined, PossiblyUndefined};
        use TypeOrigin::Inferred;

        let db = setup_db();
        let db = &db;
        let env = db.program_environment();
        let ty1 = Type::int_literal(1);
        let ty2 = Type::int_literal(2);

        let unbound = || PlaceAndQualifiers::default();

        let possibly_unbound_ty1 = || {
            Place::Defined(DefinedPlace {
                ty: ty1,
                origin: Inferred,
                definedness: PossiblyUndefined,
                public_type_policy: PublicTypePolicy::Raw,
                provenance: Provenance::Unknown,
            })
            .with_qualifiers(TypeQualifiers::empty())
        };
        let possibly_unbound_ty2 = || {
            Place::Defined(DefinedPlace {
                ty: ty2,
                origin: Inferred,
                definedness: PossiblyUndefined,
                public_type_policy: PublicTypePolicy::Raw,
                provenance: Provenance::Unknown,
            })
            .with_qualifiers(TypeQualifiers::empty())
        };

        let bound_ty1 = || {
            Place::Defined(DefinedPlace {
                ty: ty1,
                origin: Inferred,
                definedness: AlwaysDefined,
                public_type_policy: PublicTypePolicy::Raw,
                provenance: Provenance::Unknown,
            })
            .with_qualifiers(TypeQualifiers::empty())
        };
        let bound_ty2 = || {
            Place::Defined(DefinedPlace {
                ty: ty2,
                origin: Inferred,
                definedness: AlwaysDefined,
                public_type_policy: PublicTypePolicy::Raw,
                provenance: Provenance::Unknown,
            })
            .with_qualifiers(TypeQualifiers::empty())
        };

        // Start from an unbound symbol
        assert_eq!(unbound().or_fall_back_to(db, &env, unbound), unbound());
        assert_eq!(
            unbound().or_fall_back_to(db, &env, possibly_unbound_ty1),
            possibly_unbound_ty1()
        );
        assert_eq!(unbound().or_fall_back_to(db, &env, bound_ty1), bound_ty1());

        // Start from a possibly unbound symbol
        assert_eq!(
            possibly_unbound_ty1().or_fall_back_to(db, &env, unbound),
            possibly_unbound_ty1()
        );
        assert_eq!(
            possibly_unbound_ty1().or_fall_back_to(db, &env, possibly_unbound_ty2),
            Place::Defined(DefinedPlace {
                ty: UnionType::from_elements(db, &env, [ty1, ty2]),
                origin: Inferred,
                definedness: PossiblyUndefined,
                public_type_policy: PublicTypePolicy::Raw,
                provenance: Provenance::Unknown,
            })
            .into()
        );
        assert_eq!(
            possibly_unbound_ty1().or_fall_back_to(db, &env, bound_ty2),
            Place::Defined(DefinedPlace {
                ty: UnionType::from_elements(db, &env, [ty1, ty2]),
                origin: Inferred,
                definedness: AlwaysDefined,
                public_type_policy: PublicTypePolicy::Raw,
                provenance: Provenance::Unknown,
            })
            .into()
        );

        // Start from a definitely bound symbol
        assert_eq!(bound_ty1().or_fall_back_to(db, &env, unbound), bound_ty1());
        assert_eq!(
            bound_ty1().or_fall_back_to(db, &env, possibly_unbound_ty2),
            bound_ty1()
        );
        assert_eq!(
            bound_ty1().or_fall_back_to(db, &env, bound_ty2),
            bound_ty1()
        );
    }

    #[track_caller]
    fn assert_bound_string_symbol<'db>(db: &'db TestDb, symbol: Place<'db>) {
        assert_matches!(
            symbol,
            Place::Defined(DefinedPlace {
                ty: Type::NominalInstance(_),
                definedness: Definedness::AlwaysDefined,
                ..
            })
        );
        assert_eq!(
            symbol.expect_type(),
            KnownClass::Str.to_instance(db, &db.program_environment())
        );
    }

    #[test]
    fn implicit_builtin_globals() {
        let db = setup_db();
        assert_bound_string_symbol(
            &db,
            builtins_symbol(&db, &db.program_environment(), "__name__").place,
        );
    }

    #[test]
    fn implicit_typing_globals() {
        let db = setup_db();
        assert_bound_string_symbol(
            &db,
            typing_symbol(&db, &db.program_environment(), "__name__").place,
        );
    }

    #[test]
    fn implicit_typing_extensions_globals() {
        let db = setup_db();
        assert_bound_string_symbol(
            &db,
            typing_extensions_symbol(&db, &db.program_environment(), "__name__").place,
        );
    }

    #[test]
    fn implicit_sys_globals() {
        let db = setup_db();
        assert_bound_string_symbol(
            &db,
            known_module_symbol(&db, &db.program_environment(), KnownModule::Sys, "__name__").place,
        );
    }
}
