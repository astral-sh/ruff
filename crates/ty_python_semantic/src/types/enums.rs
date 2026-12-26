use std::borrow::Cow;

use compact_str::ToCompactString;
use ruff_db::parsed::parsed_module;
use ruff_python_ast::{Expr, ExprTuple, PythonVersion, helpers::is_sunder, name::Name};
use ruff_text_size::Ranged;
use rustc_hash::{FxHashMap, FxHashSet};
use smallvec::SmallVec;

use crate::{
    Db, FxIndexMap, FxOrderSet, ProgramEnvironment,
    place::{
        DefinedPlace, Place, PlaceAndQualifiers, known_module_symbol, place_from_bindings,
        place_from_declarations,
    },
    reachability::{DeclarationsIteratorExtension, is_range_reachable, is_reachable},
    types::{
        ApplyTypeMappingVisitor, BytesLiteralType, ClassBase, ClassLiteral, DynamicType,
        EnumLiteralType, IntersectionElements, IntersectionType, KnownClass, LiteralValueTypeKind,
        MemberLookupPolicy, StaticClassLiteral, StringLiteralType, Type, TypeContext, TypeMapping,
        UnionType, binding_type, definition_expression_type,
        function::FunctionType,
        infer::infer_expression_types,
        set_theoretic::{
            RecursivelyDefined,
            builder::{IntersectionBuilder, UnionBuilder},
        },
        unpacker::unpacked_assignment_value,
    },
};
use ty_module_resolver::KnownModule;
use ty_python_core::{
    ExpressionNodeKey,
    ast_ids::HasScopedUseId,
    definition::{BindingsOwner, Definition, DefinitionKind},
    place_table,
    scope::ScopeId,
    semantic_index, use_def_map,
};

/// A resolved enum method, retaining both whether it is analyzable and who defines it.
///
/// Standard-library methods and user-defined methods are both callable functions, but callers need
/// to distinguish them: standard-library methods have modeled behavior, while user-defined or
/// opaque methods may replace the member value arbitrarily.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, salsa::SalsaValue)]
pub(super) enum ResolvedEnumMethod<'db> {
    #[default]
    Absent,
    StandardLibrary(FunctionType<'db>),
    UserDefined(FunctionType<'db>),
    Opaque,
}

/// A built-in enum data-type mixin whose runtime value normalization ty models.
///
/// ```python
/// from enum import Enum
///
/// class Number(int, Enum):
///     FALSE = False
///     ZERO = 0  # Alias of `FALSE` after `int(False)` produces `0`.
/// ```
///
/// User-defined data types are excluded because their construction, attribute access, equality, and
/// hashing semantics can differ from the built-in scalar later in their MRO.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum KnownEnumDataTypeMixin {
    Int,
    Str,
}

impl KnownEnumDataTypeMixin {
    /// Returns the scalar payload type after applying the built-in mixin's constructor.
    ///
    /// Literal conversions are preserved precisely, unions are normalized element-wise, and values
    /// whose conversion cannot be modeled precisely fall back to the mixin's instance type.
    fn normalize_value<'db>(
        self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        value: Type<'db>,
    ) -> Type<'db> {
        let value = value.resolve_type_alias(db);
        if let Type::Union(union) = value {
            return union.map(db, env, |element| self.normalize_value(db, env, *element));
        }

        match (self, value.as_literal_value_kind()) {
            (Self::Int, Some(LiteralValueTypeKind::Int(_)))
            | (Self::Str, Some(LiteralValueTypeKind::String(_))) => value,
            (Self::Int, Some(LiteralValueTypeKind::Bool(value))) => {
                Type::int_literal(i64::from(value))
            }
            (Self::Str, Some(LiteralValueTypeKind::Int(value))) => {
                Type::string_literal(db, value.to_compact_string())
            }
            (Self::Str, Some(LiteralValueTypeKind::Bool(value))) => {
                Type::string_literal(db, if value { "True" } else { "False" })
            }
            (Self::Str, None) => {
                match value
                    .as_nominal_instance()
                    .and_then(|instance| instance.known_class(db))
                {
                    Some(KnownClass::NoneType) => Type::string_literal(db, "None"),
                    Some(KnownClass::EllipsisType) => Type::string_literal(db, "Ellipsis"),
                    Some(KnownClass::NotImplementedType) => {
                        Type::string_literal(db, "NotImplemented")
                    }
                    Some(KnownClass::NoDefaultType) => Type::string_literal(db, "typing.NoDefault"),
                    _ => KnownClass::Str.to_instance(db, env),
                }
            }
            (Self::Int, _) => KnownClass::Int.to_instance(db, env),
            (Self::Str, _) => KnownClass::Str.to_instance(db, env),
        }
    }
}

impl<'db> ResolvedEnumMethod<'db> {
    pub(super) const fn function(self) -> Option<FunctionType<'db>> {
        match self {
            Self::StandardLibrary(function) | Self::UserDefined(function) => Some(function),
            Self::Absent | Self::Opaque => None,
        }
    }

    const fn is_present(self) -> bool {
        !matches!(self, Self::Absent)
    }

    const fn is_user_defined(self) -> bool {
        matches!(self, Self::UserDefined(_) | Self::Opaque)
    }
}

/// Describes the runtime steps that may transform a declared enum member value.
///
/// Different consumers require different levels of conservatism. Value inference trusts known
/// standard-library data types but treats user-defined data types and constructors as possible
/// transformations, while alias detection follows the value captured before `__init__`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, salsa::SalsaValue)]
pub(super) struct EnumValueConstruction<'db> {
    pub(super) init: ResolvedEnumMethod<'db>,
    pub(super) new: ResolvedEnumMethod<'db>,
    has_opaque_value_generator: bool,
    data_type: InheritedEnumDataType,
    pub(super) metaclass_may_transform_values: bool,
}

impl<'db> EnumValueConstruction<'db> {
    /// Returns whether a member value can be checked directly against an explicit `_value_`
    /// annotation.
    ///
    /// User-defined data types and constructor methods may replace `_value_`; a custom metaclass may
    /// rewrite the member value before construction.
    pub(crate) const fn can_validate_with_value_annotation(self) -> bool {
        matches!(self.init, ResolvedEnumMethod::Absent)
            && matches!(self.new, ResolvedEnumMethod::Absent)
            && !matches!(self.data_type, InheritedEnumDataType::Opaque)
            && !self.metaclass_may_transform_values
    }

    /// Returns whether the declared value cannot be used as the precise type of `.value`.
    ///
    /// Standard-library data types are trusted because their value normalization is either modeled
    /// directly or reflected in the inherited `_value_` annotation.
    const fn member_value_may_be_transformed(self, is_auto: bool) -> bool {
        self.init.is_user_defined()
            || self.new.is_user_defined()
            || matches!(self.data_type, InheritedEnumDataType::Opaque)
            || self.metaclass_may_transform_values
            || (is_auto && self.has_opaque_value_generator)
    }

    /// Returns whether the declared member values cannot be combined into a precise instance
    /// `.value` type.
    ///
    /// Each `auto()` member already carries the result of its value generator.
    const fn instance_value_may_be_transformed(self) -> bool {
        self.init.is_present()
            || self.new.is_present()
            || matches!(self.data_type, InheritedEnumDataType::Opaque)
            || self.metaclass_may_transform_values
    }

    /// Returns the payload after known built-in data-type construction, or `None` when the
    /// constructor may coerce it in a way that ty does not model.
    fn normalize_value(
        self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        value: Type<'db>,
    ) -> Option<Type<'db>> {
        match self.data_type {
            InheritedEnumDataType::None => Some(value),
            InheritedEnumDataType::DeclaredValue(data_type) => {
                value_has_exact_known_class(db, env, value, data_type).then_some(value)
            }
            InheritedEnumDataType::Known(mixin) => Some(mixin.normalize_value(db, env, value)),
            InheritedEnumDataType::Opaque => None,
        }
    }

    /// Returns the value to use when checking whether an enum member is an alias.
    ///
    /// Returns `None` when construction can rewrite `_value_` before alias registration, because
    /// the inferred value is not reliable alias evidence in those cases. `__init__` does not affect
    /// this result because alias registration uses the value captured before `__init__` runs.
    fn alias_detection_value(
        self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        value_ty: Type<'db>,
        is_auto: bool,
    ) -> Option<Type<'db>> {
        if self.new.is_user_defined()
            || matches!(self.data_type, InheritedEnumDataType::Opaque)
            || self.metaclass_may_transform_values
            || (is_auto && self.has_opaque_value_generator)
        {
            return None;
        }

        self.normalize_value(db, env, value_ty)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, salsa::SalsaValue)]
enum EnumValueAnnotation<'db> {
    /// An annotation declared on this enum or a user-defined parent enum.
    UserDefined(Type<'db>),
    /// An annotation inherited from a known standard-library enum class.
    StandardLibrary(Type<'db>),
}

impl<'db> EnumValueAnnotation<'db> {
    const fn ty(self) -> Type<'db> {
        match self {
            Self::UserDefined(ty) | Self::StandardLibrary(ty) => ty,
        }
    }
}

#[derive(Debug, PartialEq, Eq, salsa::SalsaValue)]
pub(crate) struct EnumMetadata<'db> {
    pub(crate) members: FxIndexMap<Name, Type<'db>>,
    aliases: FxHashMap<Name, Name>,
    /// Members whose canonical identity depends on control flow in the class body.
    uncertain_members: FxHashSet<Name>,

    /// Whether alias detection was precise for every member declaration.
    pub(super) aliases_are_known: bool,

    /// Members whose entire value was defined using `auto()`.
    pub(crate) auto_members: FxHashSet<Name>,

    /// The effective `_value_` annotation, including where it was defined.
    value_annotation: Option<EnumValueAnnotation<'db>>,

    /// How enum construction may transform declared member values.
    pub(super) value_construction: EnumValueConstruction<'db>,
}

impl get_size2::GetSize for EnumMetadata<'_> {}

/// Find the class attribute that takes precedence over the enum's generated name or value.
pub(super) fn enum_attribute_override<'db>(
    db: &'db dyn Db,
    env: &ProgramEnvironment<'db>,
    class: EnumClassLiteral<'db>,
    name: &str,
) -> Option<PlaceAndQualifiers<'db>> {
    let redirect = if class.resolve_member(db, &Name::new(name)).is_some() {
        // A member named `name` or `value` redirects instance reads to the first inherited
        // DynamicClassAttribute (including enum.property), skipping ordinary attributes.
        Some(
            known_module_symbol(db, env, KnownModule::Types, "DynamicClassAttribute")
                .place
                .raw_type()?
                .to_instance_approximation(db, env)?,
        )
    } else {
        None
    };
    let class = Type::ClassLiteral(class.class_literal(db)).to_class_type(db)?;
    for base in class.iter_mro(db).skip(usize::from(redirect.is_some())) {
        let ClassBase::Class(base) = base else {
            continue;
        };
        if base.known(db).is_some_and(KnownClass::is_builtin_enum_base) {
            break;
        }
        let member = base.own_class_member(db, env, None, name).inner;
        let Some(ty) = member.place.raw_type() else {
            continue;
        };
        if let ClassLiteral::Static(class) = base.class_literal(db) {
            if !class.has_own_class_binding(db, name) && !class.file(db).is_stub(db) {
                continue;
            }
            if enum_ignored_names(db, class.body_scope(db)).contains(name)
                && is_enum_class_by_inheritance(db, env, class)
            {
                continue;
            }
        }
        if matches!(name, "_name_" | "_value_") {
            return ty.is_data_descriptor(db, env).then_some(member);
        }
        if redirect.is_some_and(|descriptor| !ty.is_subtype_of(db, env, descriptor)) {
            continue;
        }
        return Some(member);
    }
    None
}

/// An enum class literal with its canonical member names and aliases.
///
/// Enum literals and complements carry the member names so that normalizing unions and
/// intersections doesn't require querying enum metadata again. We look up value types on demand
/// because they can refer back to this enum. For example, in the `_value_` annotation
/// `list[Literal[Node.LEAF]] | None`, the literal `Node.LEAF` carries `Node`'s `EnumClassLiteral`.
/// Storing the value type here would give each iteration of the cycle a new `EnumClassLiteral`
/// containing the previous one, preventing Salsa from reaching a fixed point.
#[salsa::interned(debug, heap_size=ruff_memory_usage::heap_size)]
pub struct EnumClassLiteral<'db> {
    #[returns(copy)]
    pub(crate) class_literal: ClassLiteral<'db>,
    #[returns(ref)]
    pub(crate) member_names: FxOrderSet<Name>,
    #[returns(ref)]
    pub(crate) aliases: Box<[(Name, Name)]>,
    /// Whether the canonical member and alias sets are known exactly.
    #[returns(copy)]
    pub(super) aliases_are_known: bool,
    /// Whether the canonical members exhaust the runtime values of this enum class.
    ///
    /// `Flag` classes and transforming metaclasses can create runtime members beyond those
    /// declared in the class body, so their declared members are not a closed value set.
    #[returns(copy)]
    pub(crate) members_are_exhaustive: bool,
}

// The Salsa heap is tracked separately.
impl get_size2::GetSize for EnumClassLiteral<'_> {}

impl<'db> ClassLiteral<'db> {
    pub(crate) fn into_enum_class(self, db: &'db dyn Db) -> Option<EnumClassLiteral<'db>> {
        enum_class_literal(db, self)
    }
}

#[salsa::tracked(returns(copy), cycle_initial=|_, _, _, _| None, heap_size=ruff_memory_usage::heap_size)]
fn enum_class_literal<'db>(
    db: &'db dyn Db,
    class: ClassLiteral<'db>,
) -> Option<EnumClassLiteral<'db>> {
    let env = ProgramEnvironment::from_file(class.program_file(db));
    let metadata = enum_metadata(db, class)?;
    let member_names: FxOrderSet<Name> = metadata.members.keys().cloned().collect();
    let mut aliases: Vec<_> = metadata
        .aliases
        .iter()
        .map(|(alias, member)| (alias.clone(), member.clone()))
        .collect();
    aliases.sort_unstable();
    let members_are_exhaustive = metadata.uncertain_members.is_empty()
        && !metadata.value_construction.metaclass_may_transform_values
        && !Type::ClassLiteral(class).is_subtype_of(
            db,
            &env,
            KnownClass::Flag.to_subclass_of(db, &env),
        );

    Some(EnumClassLiteral::new(
        db,
        class,
        member_names,
        aliases.into_boxed_slice(),
        metadata.aliases_are_known,
        members_are_exhaustive,
    ))
}

impl<'db> EnumClassLiteral<'db> {
    pub(crate) fn member_count(self, db: &'db dyn Db) -> usize {
        self.member_names(db).len()
    }

    pub(crate) fn resolve_member(self, db: &'db dyn Db, name: &Name) -> Option<&'db Name> {
        if let Some(member) = self.member_names(db).get(name) {
            return Some(member);
        }

        let aliases = self.aliases(db);
        let alias_index = aliases
            .binary_search_by(|(alias, _)| alias.cmp(name))
            .ok()?;
        Some(&aliases[alias_index].1)
    }

    pub(crate) fn member_type(
        self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        name: &Name,
    ) -> Option<Type<'db>> {
        let name = self.resolve_member(db, name)?;
        let class = self.class_literal(db);
        if !self.aliases_are_known(db) && enum_metadata(db, class)?.uncertain_members.contains(name)
        {
            Some(class.to_non_generic_instance(db, env))
        } else {
            Some(Type::enum_literal(EnumLiteralType::new(db, self, name)))
        }
    }

    /// Return the generated name or value, using the exact member when the receiver is narrowed.
    pub(super) fn instance_attribute_type(
        self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        name: &str,
        member: Option<&Name>,
    ) -> Option<Type<'db>> {
        let class = self.class_literal(db);
        if matches!(name, "name" | "value")
            && !Type::ClassLiteral(class).is_subtype_of(
                db,
                env,
                KnownClass::Enum.to_subclass_of(db, env),
            )
        {
            return None;
        }
        match (name, member) {
            ("name" | "_name_", Some(member)) => self.name_type(db, member),
            ("value" | "_value_", Some(member)) => self.value_type(db, member),
            ("name" | "_name_", None) => enum_metadata(db, class)?.instance_name_type(db, env),
            ("value" | "_value_", None) => enum_metadata(db, class)?.instance_value_type(db, env),
            _ => None,
        }
    }

    /// Returns the type of `.name`/`._name_` for a given enum member.
    ///
    /// This is the canonical member name when alias detection is precise. When alias detection is
    /// inconclusive, we intentionally favor useful literal inference and assume the declaration is
    /// canonical, even though custom enum construction could make it an alias of another member.
    fn name_type(self, db: &'db dyn Db, name: &Name) -> Option<Type<'db>> {
        self.resolve_member(db, name)
            .map(|name| Type::string_literal(db, name))
    }

    fn value_type(self, db: &'db dyn Db, name: &Name) -> Option<Type<'db>> {
        let name = self.resolve_member(db, name)?;
        let class = self.class_literal(db);
        let env = ProgramEnvironment::from_file(class.program_file(db));
        enum_metadata(db, class)?.value_type(db, &env, name)
    }
}

/// Look up an instance member on the finite enum literals represented by a complement.
///
/// The enum-owned `.name`/`.value` attributes can often be answered directly. Other members
/// expand through the remaining literal union so descriptor lookup sees ordinary enum literals.
pub(super) fn instance_member_for_enum_complement<'db>(
    db: &'db dyn Db,
    env: &ProgramEnvironment<'db>,
    complement: EnumComplement<'db>,
    name: &str,
) -> PlaceAndQualifiers<'db> {
    if let Some(member) = special_member_for_enum_complement(db, env, complement, name) {
        member
    } else {
        complement
            .remaining_literal_union(db, env)
            .instance_member(db, env, name)
    }
}

/// Perform full member lookup for an enum complement while preserving the caller's policy.
///
/// This mirrors `instance_member_for_enum_complement`, but routes the non-special case through
/// general member lookup so descriptor and class-variable policy is still applied.
pub(super) fn member_lookup_for_enum_complement<'db>(
    db: &'db dyn Db,
    env: &ProgramEnvironment<'db>,
    complement: EnumComplement<'db>,
    name: &str,
    policy: MemberLookupPolicy,
) -> PlaceAndQualifiers<'db> {
    if let Some(member) = special_member_for_enum_complement(db, env, complement, name) {
        member
    } else {
        complement
            .remaining_literal_union(db, env)
            .member_lookup_with_policy(db, env, name, policy)
    }
}

/// Return a precise enum-owned `.name`/`.value` attribute for a complement when possible.
///
/// If a complement carries dynamic rest components, expanding it to the remaining literals would
/// make `.name` and `.value` imprecise. These enum-owned attributes can instead be computed
/// directly from the remaining canonical members.
fn special_member_for_enum_complement<'db>(
    db: &'db dyn Db,
    env: &ProgramEnvironment<'db>,
    complement: EnumComplement<'db>,
    name: &str,
) -> Option<PlaceAndQualifiers<'db>> {
    if matches!(name, "name" | "_name_" | "value" | "_value_")
        && enum_attribute_override(db, env, complement.enum_class_literal(db), name).is_none()
        && complement.rest(db).iter().all(Type::is_dynamic)
        && let Some(member_ty) = complement.member_type(db, env, name)
    {
        Some(Place::bound(member_ty).into())
    } else {
        None
    }
}

/// Return whether a known standard-library constructor preserves the inferred value type.
///
/// An inherited `_value_` annotation identifies the constructor's runtime output class. Literal
/// values of that exact class retain their precision, while values of subclasses such as `bool`
/// are normalized to the annotated class by constructors such as `int.__new__`.
fn known_constructor_preserves_value_type<'db>(
    db: &'db dyn Db,
    env: &ProgramEnvironment<'db>,
    value: Type<'db>,
    annotation: Type<'db>,
) -> bool {
    let annotation = annotation.resolve_type_alias(db);
    match value.resolve_type_alias(db) {
        Type::Union(union) => union
            .elements(db)
            .iter()
            .all(|element| known_constructor_preserves_value_type(db, env, *element, annotation)),
        Type::LiteralValue(literal) => literal.fallback_instance(db, env) == annotation,
        value => value == annotation,
    }
}

/// Return whether constructing `data_type` from `value` preserves the value's inferred runtime
/// class. This deliberately requires an exact known class rather than accepting subclasses whose
/// constructor may return an instance of the built-in base.
fn value_has_exact_known_class<'db>(
    db: &'db dyn Db,
    env: &ProgramEnvironment<'db>,
    value: Type<'db>,
    data_type: KnownClass,
) -> bool {
    match value.resolve_type_alias(db) {
        Type::Union(union) => union
            .elements(db)
            .iter()
            .all(|element| value_has_exact_known_class(db, env, *element, data_type)),
        Type::LiteralValue(literal) => match literal.fallback_instance(db, env) {
            Type::NominalInstance(instance) => instance.has_known_class(db, data_type),
            _ => false,
        },
        Type::NominalInstance(instance) => instance.has_known_class(db, data_type),
        _ => false,
    }
}

impl<'db> EnumMetadata<'db> {
    fn empty() -> Self {
        EnumMetadata {
            members: FxIndexMap::default(),
            aliases: FxHashMap::default(),
            uncertain_members: FxHashSet::default(),
            aliases_are_known: false,
            auto_members: FxHashSet::default(),
            value_annotation: None,
            value_construction: EnumValueConstruction::default(),
        }
    }

    /// Return whether `name` is an enum member, including aliases.
    pub(super) fn contains_member(&self, name: &str) -> bool {
        self.members.contains_key(name) || self.aliases.contains_key(name)
    }

    /// Returns the type of `.value`/`._value_` for a given enum member.
    ///
    /// A user-defined `_value_` annotation takes priority. Otherwise, values transformed by
    /// user-defined data types, construction methods, or metaclasses become `Any`. Known built-in
    /// data types normalize the value directly. A literal is preserved when its runtime class
    /// matches an inherited `_value_` annotation; otherwise, the annotation describes the
    /// normalized value.
    fn value_type(
        &self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        member_name: &Name,
    ) -> Option<Type<'db>> {
        if !self.members.contains_key(member_name) {
            return None;
        }

        if let Some(EnumValueAnnotation::UserDefined(annotation)) = self.value_annotation {
            return Some(annotation);
        }
        let Some(value) = self.concrete_value_type(db, env, member_name) else {
            return Some(Type::Dynamic(DynamicType::Any));
        };

        if let Some(EnumValueAnnotation::StandardLibrary(annotation)) = self.value_annotation
            && !known_constructor_preserves_value_type(db, env, value, annotation)
        {
            Some(annotation)
        } else {
            Some(value)
        }
    }

    /// Returns the normalized member payload when construction is known not to transform it.
    ///
    /// Unlike [`Self::value_type`], this does not substitute a `_value_` annotation for the
    /// concrete payload.
    pub(super) fn concrete_value_type(
        &self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        member_name: &Name,
    ) -> Option<Type<'db>> {
        let declared_value = self.members.get(member_name).copied()?;
        if self.member_value_may_be_transformed(member_name) {
            return None;
        }
        self.value_construction
            .normalize_value(db, env, declared_value)
    }

    /// Return whether enum construction may replace the value declared for `member_name`.
    ///
    /// An opaque `_generate_next_value_` only affects members declared with `auto()`.
    fn member_value_may_be_transformed(&self, member_name: &Name) -> bool {
        self.value_construction
            .member_value_may_be_transformed(self.auto_members.contains(member_name))
    }

    /// Returns the type of `.value`/`._value_` for an enum instance that is not
    /// narrowed to a specific member (e.g. `x: MyEnum` where `MyEnum` has multiple members).
    ///
    /// If there is an explicit `_value_` annotation, returns that.
    /// If there is a user-defined data type, a custom `__init__` or `__new__`, or a custom enum
    /// metaclass that may transform member values, returns `Any`.
    /// Otherwise, returns the union of the individual member value types.
    fn instance_value_type(
        &self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
    ) -> Option<Type<'db>> {
        if self.members.is_empty() {
            return None;
        }
        if let Some(annotation) = self.value_annotation {
            Some(annotation.ty())
        } else if self.value_construction.instance_value_may_be_transformed() {
            Some(Type::Dynamic(DynamicType::Any))
        } else {
            let union = self
                .members
                .keys()
                .filter_map(|name| self.value_type(db, env, name))
                .fold(UnionBuilder::new(db, env), UnionBuilder::add)
                .build();
            Some(union)
        }
    }

    /// Returns the effective `_value_` annotation type without its provenance.
    pub(crate) fn value_annotation_type(&self) -> Option<Type<'db>> {
        self.value_annotation.map(EnumValueAnnotation::ty)
    }

    /// Returns the type of `.name`/`._name_` for an enum instance that is not
    /// narrowed to a specific member (e.g. `x: MyEnum` where `MyEnum` has multiple members).
    ///
    /// Returns the union of all member name string literals.
    fn instance_name_type(
        &self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
    ) -> Option<Type<'db>> {
        if self.members.is_empty() {
            return None;
        }
        let union = self
            .members
            .keys()
            .map(|name| Type::string_literal(db, name))
            .fold(UnionBuilder::new(db, env), UnionBuilder::add)
            .build();
        Some(union)
    }
}

/// A compact representation of an enum type with excluded members.
///
/// This corresponds to intersection types like `Color & ~Literal[Color.RED]`, but is kept as its
/// own type shape so callers do not have to rediscover that intersection pattern independently.
/// The complement remains compact until some operation explicitly needs the finite literal
/// alternatives.
///
/// ```python
/// from enum import Enum
///
/// class Color(Enum):
///     RED = 1
///     BLUE = 2
///
/// def f(color: Color):
///     if color is not Color.RED:
///         reveal_type(color)  # Color, excluding Color.RED
/// ```
#[salsa::interned(debug, heap_size=ruff_memory_usage::heap_size)]
pub struct EnumComplementType<'db> {
    #[returns(copy)]
    pub(crate) enum_class_literal: EnumClassLiteral<'db>,
    /// Canonical enum-member names excluded by this complement.
    #[returns(ref)]
    pub(crate) excluded_names: FxOrderSet<Name>,
    /// The rest of the intersection's positive components, such as `Any`, that must be kept when
    /// expanding the complement.
    #[returns(ref)]
    pub(crate) rest: FxOrderSet<Type<'db>>,
}

// The Salsa heap is tracked separately.
impl get_size2::GetSize for EnumComplementType<'_> {}

pub(crate) type EnumComplement<'db> = EnumComplementType<'db>;

#[salsa::tracked]
impl<'db> EnumComplementType<'db> {
    /// Recognize the compact enum-complement shape inside an intersection.
    pub(crate) fn from_intersection_parts(
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        positive: &IntersectionElements<'db>,
        negative: &IntersectionElements<'db>,
    ) -> Option<Self> {
        if negative.is_empty() {
            return None;
        }

        let mut enum_class = None;
        let mut rest = SmallVec::<[Type<'db>; 1]>::default();
        for positive in positive {
            let Type::NominalInstance(instance) = positive.resolve_type_alias(db) else {
                rest.push(*positive);
                continue;
            };

            let Some(enum_class_literal) = instance.class_literal(db, env).into_enum_class(db)
            else {
                rest.push(*positive);
                continue;
            };

            if enum_class.replace(enum_class_literal).is_some() {
                return None;
            }
        }

        let enum_class_literal = enum_class?;
        if !enum_class_literal.members_are_exhaustive(db) {
            return None;
        }
        let mut excluded_names = FxHashSet::default();
        for negative in negative {
            let enum_literal = negative.resolve_type_alias(db).as_enum_literal()?;
            if enum_literal.enum_class_literal(db) != enum_class_literal {
                return None;
            }

            let name = enum_literal.name(db);
            let canonical_name = enum_class_literal.resolve_member(db, name)?;
            excluded_names.insert(canonical_name.clone());
        }

        (!excluded_names.is_empty()).then(|| {
            let excluded_names: FxOrderSet<Name> = enum_class_literal
                .member_names(db)
                .iter()
                .filter(|name| excluded_names.contains(*name))
                .cloned()
                .collect();
            let rest: FxOrderSet<Type<'db>> = rest.into_iter().collect();
            Self::new(db, enum_class_literal, excluded_names, rest)
        })
    }

    pub(crate) fn enum_class(self, db: &'db dyn Db) -> ClassLiteral<'db> {
        self.enum_class_literal(db).class_literal(db)
    }

    fn remaining_member_names(self, db: &'db dyn Db) -> impl Iterator<Item = &'db Name> {
        self.enum_class_literal(db)
            .member_names(db)
            .iter()
            .filter(move |name| !self.excluded_names(db).contains(*name))
    }

    /// Count the canonical enum members still represented by this complement.
    fn remaining_member_count(self, db: &'db dyn Db) -> usize {
        self.enum_class_literal(db).member_count(db) - self.excluded_names(db).len()
    }

    /// Return `true` when this complement represents exactly one enum literal.
    ///
    /// Complements with rest components are not singletons, because those positive intersection
    /// components must still be preserved even when only one enum member remains.
    pub(crate) fn is_singleton(self, db: &'db dyn Db) -> bool {
        self.rest(db).is_empty() && self.remaining_member_count(db) == 1
    }

    /// Expand this complement to the enum literals that remain possible.
    pub fn remaining_literal_types(
        self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
    ) -> Vec<Type<'db>> {
        self.remaining_member_names(db)
            .map(|name| self.remaining_literal_type(db, env, name))
            .collect()
    }

    /// Expand this complement to the union of enum literals that remain possible.
    pub(crate) fn remaining_literal_union(
        self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
    ) -> Type<'db> {
        let alternatives = self.remaining_literal_types(db, env);
        match alternatives.as_slice() {
            [] => Type::Never,
            [single] => *single,
            // Keep this exact. Routing these literals through `UnionBuilder` can widen very large
            // enum complements back to the original enum class, losing the excluded members that
            // made the compact complement useful in the first place.
            _ => Type::Union(UnionType::new(
                db,
                alternatives.into_boxed_slice(),
                RecursivelyDefined::No,
            )),
        }
    }

    /// Build the type for one remaining canonical member, preserving any positive rest components.
    fn remaining_literal_type(
        self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        name: &Name,
    ) -> Type<'db> {
        let literal =
            Type::enum_literal(EnumLiteralType::new(db, self.enum_class_literal(db), name));
        if self.rest(db).is_empty() {
            return literal;
        }

        let mut builder = IntersectionBuilder::new(db, env).add_positive(literal);
        for rest in self.rest(db) {
            builder.add_positive_in_place(*rest);
        }
        builder.build()
    }

    /// Expand this complement for display only if the resulting `Literal[...]` remains concise.
    ///
    /// This keeps small enum complements readable as literal groups while preserving the compact
    /// intersection form for large generated enums.
    pub(crate) fn remaining_literal_types_for_display(
        self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        max_literals: usize,
    ) -> Option<Vec<Type<'db>>> {
        if !self.rest(db).is_empty() {
            return None;
        }

        let remaining_count = self.remaining_member_count(db);
        if remaining_count == 0 || remaining_count > max_literals {
            return None;
        }

        Some(self.remaining_literal_types(db, env))
    }

    /// Return the type of a member attribute for all enum literals remaining in this complement.
    ///
    /// This handles `.name`, `.value`, `._name_`, and `._value_` by unioning the corresponding
    /// attribute type from each remaining canonical enum member.
    fn member_type(
        self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        member_name: &str,
    ) -> Option<Type<'db>> {
        /// Returns the type of `.value`/`._value_` for each canonical member in
        /// [`EnumClassLiteral::member_names`] order.
        ///
        /// Salsa caches the slice per enum class so complements can each skip their excluded
        /// members and build a union of the remaining value types. A single enum literal uses
        /// [`EnumClassLiteral::value_type`] to avoid computing the other members' value types.
        #[salsa::tracked(returns(as_deref), cycle_initial=|_, _, _, _| None, heap_size=ruff_memory_usage::heap_size)]
        fn value_types<'db>(
            db: &'db dyn Db,
            enum_class: EnumClassLiteral<'db>,
        ) -> Option<Box<[Type<'db>]>> {
            let class = enum_class.class_literal(db);
            let metadata = enum_metadata(db, class)?;
            let env = ProgramEnvironment::from_file(class.program_file(db));
            enum_class
                .member_names(db)
                .iter()
                .map(|name| metadata.value_type(db, &env, name))
                .collect()
        }

        if self.remaining_member_count(db) == 0 {
            return None;
        }
        if matches!(member_name, "name" | "value")
            && !Type::ClassLiteral(self.enum_class(db)).is_subtype_of(
                db,
                env,
                KnownClass::Enum.to_subclass_of(db, env),
            )
        {
            return None;
        }

        match member_name {
            "name" | "_name_" => {
                let names = self
                    .remaining_member_names(db)
                    .map(|name| Type::string_literal(db, name));
                Some(UnionType::from_elements(db, env, names))
            }
            "value" | "_value_" => {
                let class = self.enum_class_literal(db);
                let all_values = value_types(db, class)?;
                let all_names = class.member_names(db);
                debug_assert_eq!(all_names.len(), all_values.len());
                let excluded = self.excluded_names(db);

                let values = all_names
                    .iter()
                    .zip(all_values)
                    .filter(|(name, _)| !excluded.contains(*name))
                    .map(|(_, value)| value);

                Some(UnionType::from_elements(db, env, values))
            }
            _ => None,
        }
    }

    /// Return `true` if users can spell an equivalent type for this complement.
    pub(crate) fn is_spellable(self, db: &'db dyn Db) -> bool {
        // A plain enum complement is an implementation detail for a type that users can still spell
        // as a union of the remaining enum literals. Complements with `rest` components, such as
        // `Color & Any & ~Literal[Color.RED]`, are not equivalent to that literal union because the
        // additional intersection components must remain.
        self.rest(db).is_empty()
    }

    /// Map the complement's remaining components without expanding open recursive bodies.
    pub(super) fn apply_type_mapping_impl<'a>(
        self,
        db: &'db dyn Db,
        type_mapping: &TypeMapping<'a, 'db>,
        tcx: TypeContext<'db>,
        visitor: &ApplyTypeMappingVisitor<'_, 'db>,
    ) -> Type<'db> {
        if type_mapping.is_structural() {
            Type::EnumComplement(EnumComplementType::new(
                db,
                self.enum_class_literal(db),
                self.excluded_names(db).clone(),
                self.rest(db)
                    .iter()
                    .map(|ty| ty.apply_type_mapping_impl(db, type_mapping, tcx, visitor))
                    .collect::<FxOrderSet<_>>(),
            ))
        } else {
            self.to_intersection(db, visitor.env)
                .apply_type_mapping_impl(db, type_mapping, tcx, visitor)
        }
    }

    /// Reconstruct the equivalent set-theoretic intersection.
    pub(crate) fn to_intersection(
        self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
    ) -> Type<'db> {
        let enum_class = self.enum_class(db);
        let positive = std::iter::once(enum_class.to_non_generic_instance(db, env))
            .chain(self.rest(db).iter().copied())
            .collect::<IntersectionElements>();

        let mut negative = IntersectionElements::default();
        for name in self.excluded_names(db) {
            negative.insert(Type::enum_literal(EnumLiteralType::new(
                db,
                self.enum_class_literal(db),
                name,
            )));
        }

        Type::Intersection(IntersectionType::new(db, positive, negative))
    }
}

/// Returns the set of names listed in an enum's `_ignore_` attribute.
#[salsa::tracked(returns(ref), heap_size=ruff_memory_usage::heap_size)]
pub(crate) fn enum_ignored_names<'db>(db: &'db dyn Db, scope_id: ScopeId<'db>) -> FxHashSet<Name> {
    let use_def_map = use_def_map(db, scope_id);
    let table = place_table(db, scope_id);

    let Some(ignore) = table.symbol_id("_ignore_") else {
        return FxHashSet::default();
    };

    let ignore_bindings = use_def_map.reachable_symbol_bindings(ignore);
    let env = ProgramEnvironment::from_scope(scope_id);
    let ignore_place = place_from_bindings(db, &env, ignore_bindings).place;

    match ignore_place {
        Place::Defined(DefinedPlace { ty, .. }) => {
            ty.as_string_literal().map_or_default(|ignored_names| {
                ignored_names
                    .value(db)
                    .split_ascii_whitespace()
                    .map(Name::new)
                    .collect()
            })
        }

        // TODO: support the list-variant of `_ignore_`.
        Place::Undefined => FxHashSet::default(),
    }
}

/// A canonical runtime value key used to detect enum member aliases.
///
/// At runtime, `EnumType` looks up member values by Python `==` equality, so `True` and `1` (as
/// well as `False` and `0`) share a single canonical member, and built-in singleton values such as
/// `None` alias earlier members with the same singleton value. Literal metadata does not affect
/// aliasing at runtime.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum EnumAliasKey<'db> {
    Int(i64),
    String(StringLiteralType<'db>),
    Bytes(BytesLiteralType<'db>),
    Singleton(KnownClass),
}

impl<'db> EnumAliasKey<'db> {
    fn from_type(db: &'db dyn Db, value_ty: Type<'db>) -> Option<Self> {
        let value_ty = value_ty.resolve_type_alias(db);
        match value_ty.as_literal_value_kind() {
            Some(LiteralValueTypeKind::Int(value)) => Some(Self::Int(value.as_i64())),
            Some(LiteralValueTypeKind::Bool(value)) => Some(Self::Int(i64::from(value))),
            Some(LiteralValueTypeKind::String(value)) => Some(Self::String(value)),
            Some(LiteralValueTypeKind::Bytes(value)) => Some(Self::Bytes(value)),
            Some(LiteralValueTypeKind::Enum(_) | LiteralValueTypeKind::LiteralString) => None,
            None => value_ty
                .as_nominal_instance()
                .and_then(|instance| instance.known_class(db))
                .filter(|class| class.is_singleton())
                .map(Self::Singleton),
        }
    }
}

/// If `value_ty` has a supported literal or singleton value, record it as canonical or as an alias
/// of an existing value. Returns `None` when the value is not precise enough for alias detection.
fn try_register_alias<'db>(
    db: &'db dyn Db,
    value_ty: Type<'db>,
    name: &Name,
    enum_values: &mut FxHashMap<EnumAliasKey<'db>, Name>,
    aliases: &mut FxHashMap<Name, Name>,
) -> Option<bool> {
    let key = EnumAliasKey::from_type(db, value_ty)?;
    if let Some(canonical) = enum_values.get(&key) {
        aliases.insert(name.clone(), canonical.clone());
        return Some(true);
    }
    enum_values.insert(key, name.clone());
    Some(false)
}

/// The integer input to the next standard `_generate_next_value_` call. For integer-valued
/// enums, ty tracks the last value for targets through Python 3.10 and the highest value for
/// targets from Python 3.11 onward.
#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub(super) enum EnumAutoHistory {
    #[default]
    Empty,
    Literal(i64),
    NonLiteralInt,
    Unknown,
}

impl EnumAutoHistory {
    /// Resolve `auto()` before calling the member constructors. A reference to an earlier
    /// member in the class namespace already holds its generated value.
    pub(super) fn resolve_member<'db>(
        &mut self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        value: Type<'db>,
        previous_member: impl Fn(usize) -> Option<Type<'db>>,
        mut next_value: impl FnMut(Self, Option<usize>) -> Type<'db>,
    ) -> Type<'db> {
        let mut generate = |history: &mut Self, index| {
            let value = next_value(*history, index);
            *history = history.with_value(db, env, value);
            value
        };
        self.map_alternatives(db, env, value, |history, value| {
            if enum_marker_class(db, env, value) == Some(KnownClass::Auto) {
                return generate(history, None);
            }

            // Preserve the identity of tuple subclasses, which Python 3.12+ reconstructs
            // by calling the subclass constructor.
            let tuple = value.exact_tuple_instance_spec(db);
            let Some(tuple) = tuple.as_deref().and_then(|tuple| tuple.as_fixed_length()) else {
                *history = history.with_value(db, env, value);
                return value;
            };

            // Since Python 3.11.1, EnumDict resolves direct tuple elements from left to right.
            // Only generated elements enter last_values. After (auto(), 100), the next auto() is 2.
            let resolve_auto = env.python_version(db) >= PythonVersion::PY311;
            let mut has_definite_auto = false;
            let mut elements = Cow::Borrowed(tuple.all_elements());
            for (index, element) in tuple.iter_all_elements().enumerate() {
                let resolved = if let Some(previous) = previous_member(index) {
                    previous
                } else if resolve_auto {
                    let mut always_auto = true;
                    let resolved = history.map_alternatives(db, env, element, |history, ty| {
                        if enum_marker_class(db, env, ty) == Some(KnownClass::Auto) {
                            generate(history, Some(index))
                        } else {
                            always_auto = false;
                            ty
                        }
                    });
                    has_definite_auto |= always_auto;
                    resolved
                } else {
                    continue;
                };
                if resolved != element {
                    elements.to_mut()[index] = resolved;
                }
            }
            // Without a definite auto(), the whole tuple may enter last_values.
            if !has_definite_auto {
                *history = Self::Unknown;
            }
            match elements {
                Cow::Borrowed(_) => value,
                Cow::Owned(elements) => Type::heterogeneous_tuple(db, env, elements),
            }
        })
    }

    /// Each alternative starts with the same preceding values. Join the possible histories
    /// before processing the next element or member.
    fn map_alternatives<'db>(
        &mut self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        value: Type<'db>,
        mut resolve: impl FnMut(&mut Self, Type<'db>) -> Type<'db>,
    ) -> Type<'db> {
        let expanded = value.expand_top_level_aliases(db, env);
        let resolved = if let Type::Union(union) = expanded {
            let mut joined: Option<Self> = None;
            let resolved = union.map(db, env, |&element| {
                let mut branch = *self;
                let value = resolve(&mut branch, element);
                joined = Some(joined.map_or(branch, |previous| previous.join(branch)));
                value
            });
            *self = joined.unwrap_or(Self::Unknown);
            resolved
        } else {
            resolve(self, expanded)
        };
        // Preserve the original alias when no marker was replaced.
        if resolved == expanded {
            value
        } else {
            resolved
        }
    }

    pub(super) fn with_value<'db>(
        self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        value: Type<'db>,
    ) -> Self {
        let current = if let Some(integer) = value.as_int_like_literal() {
            Self::Literal(integer)
        } else if value.is_subtype_of(db, env, KnownClass::Int.to_instance(db, env)) {
            Self::NonLiteralInt
        } else {
            Self::Unknown
        };

        if self == Self::Empty || env.python_version(db) < PythonVersion::PY311 {
            return current;
        }
        match (self, current) {
            (Self::Literal(previous), Self::Literal(current)) => {
                Self::Literal(previous.max(current))
            }
            _ => self.join(current),
        }
    }

    /// Either history is possible when a member is defined conditionally.
    fn join(self, other: Self) -> Self {
        if self == other {
            self
        } else if matches!(self, Self::Unknown) || matches!(other, Self::Unknown) {
            Self::Unknown
        } else {
            Self::NonLiteralInt
        }
    }

    pub(super) fn next_value<'db>(
        self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        base: KnownClass,
        name: &str,
        first_member: bool,
    ) -> Type<'db> {
        // Flag checks the number of preceding members, which stays zero for every
        // auto() in the first tuple even as last_values grows.
        if first_member && matches!(base, KnownClass::Flag | KnownClass::IntFlag) {
            return Type::int_literal(1);
        }
        if base == KnownClass::StrEnum {
            return Type::string_literal(db, &*name.to_lowercase());
        }
        let previous = match self {
            Self::Empty => return Type::int_literal(1),
            Self::Literal(value) => value,
            Self::NonLiteralInt => return KnownClass::Int.to_instance(db, env),
            Self::Unknown => return Type::unknown(),
        };
        let next = match base {
            KnownClass::Flag | KnownClass::IntFlag => 1_u64
                .checked_shl(previous.unsigned_abs().bit_width())
                .and_then(|value| i64::try_from(value).ok()),
            _ => previous.checked_add(1),
        };
        next.map(Type::int_literal)
            .unwrap_or_else(|| KnownClass::Int.to_instance(db, env))
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, salsa::SalsaValue, get_size2::GetSize)]
enum EnumValueGenerator<'db> {
    Builtin(KnownClass),
    Custom(FunctionType<'db>),
    Opaque,
}

/// `EnumType.__prepare__` copies the generator from the last direct enum base into
/// the class namespace, where the class body may override it.
#[salsa::tracked(returns(copy), cycle_initial=|_, _, _, _| EnumValueGenerator::Opaque, heap_size=ruff_memory_usage::heap_size)]
fn enum_value_generator<'db>(
    db: &'db dyn Db,
    class: StaticClassLiteral<'db>,
) -> EnumValueGenerator<'db> {
    if let Some(known) = class.known(db).filter(|known| known.is_builtin_enum_base()) {
        return EnumValueGenerator::Builtin(known);
    }
    if let Some(binding) = custom_enum_method(db, class.body_scope(db), "_generate_next_value_") {
        return match binding {
            EnumMethodBinding::Function(function) => EnumValueGenerator::Custom(function),
            EnumMethodBinding::Opaque => EnumValueGenerator::Opaque,
        };
    }
    let Some(base) = class
        .explicit_bases(db)
        .last()
        .and_then(|base| base.to_class_type(db))
    else {
        return EnumValueGenerator::Opaque;
    };
    match base.class_literal(db) {
        ClassLiteral::DynamicEnum(base) => match base.nonmember(db, "_generate_next_value_") {
            Some(Type::FunctionLiteral(function)) => EnumValueGenerator::Custom(function),
            None if base.spec(db).has_known_members(db) => {
                EnumValueGenerator::Builtin(base.base_class(db))
            }
            _ => EnumValueGenerator::Opaque,
        },
        ClassLiteral::Static(base) => enum_value_generator(db, base),
        _ => EnumValueGenerator::Opaque,
    }
}

/// Parts of an assignment that can reuse an earlier member's generated value.
#[derive(Debug, Default, PartialEq, Eq, salsa::SalsaValue, get_size2::GetSize)]
struct EnumAssignment<'db> {
    name: Option<Name>,
    /// Targets can share the assigned value or unpack individual `auto()` objects from it.
    shared: Option<ExpressionNodeKey>,
    tuples: EnumTupleSources<'db>,
}

#[derive(Debug, Default, PartialEq, Eq, salsa::SalsaValue, get_size2::GetSize)]
enum EnumTupleSources<'db> {
    #[default]
    None,
    Direct(EnumTupleElements),
    // Both branches can have type tuple[auto, auto] even when they refer to different members.
    Conditional(Box<[(Type<'db>, EnumTupleElements); 2]>),
}

#[derive(Debug, PartialEq, Eq, salsa::SalsaValue, get_size2::GetSize)]
struct EnumTupleElements {
    names: FxHashMap<usize, Name>,
    shared: Box<[ExpressionNodeKey]>,
}

#[salsa::tracked(returns(as_ref), cycle_initial=|_, _, _, _| None, heap_size=ruff_memory_usage::heap_size)]
fn enum_assignment<'db>(
    db: &'db dyn Db,
    definition: Definition<'db>,
) -> Option<EnumAssignment<'db>> {
    let module = parsed_module(db, definition.python_file(db)).load(db);
    let kind = definition.kind(db);
    let mut rhs = kind.value(&module)?;
    let mut result = EnumAssignment::default();
    let mut unpacked_value = None;
    if let DefinitionKind::Assignment(assignment) = kind {
        if let Some(unpack) = assignment.unpack() {
            unpacked_value = Some(unpack.value(db).expression());
            rhs = unpacked_assignment_value(
                unpack.target(db, &module),
                rhs,
                assignment.target(&module),
            )?;
        }
        if assignment.owner() == BindingsOwner::Statement {
            result.shared = Some(rhs.into());
        }
    }

    // Unpacked targets only own their binding. The shared RHS owns its subexpression types.
    let expression_type = |expr: &Expr| match unpacked_value {
        Some(value) => {
            infer_expression_types(db, value, TypeContext::default()).expression_type(expr)
        }
        None => definition_expression_type(db, definition, expr),
    };
    if let Expr::Call(call) = rhs
        && let Some(value) = call.arguments.find_argument_value("value", 0)
        && expression_type(&call.func)
            .as_class_literal()
            .is_some_and(|class| class.is_known(db, KnownClass::Member))
    {
        rhs = value;
    }

    let scope = definition.scope(db);
    let local_name = |expr: &Expr| {
        let name = expr.as_name_expr().filter(|name| name.ctx.is_load())?;
        let bindings = use_def_map(db, scope)
            .bindings_at_use(name.scoped_use_id(db, definition.program_file(db)));
        place_from_bindings(db, &ProgramEnvironment::from_scope(scope), bindings)
            .place
            .is_definitely_bound()
            .then(|| name.id.clone())
    };
    let tuple_elements = |tuple: &ExprTuple| {
        // After a starred expression, source indices need not match tuple indices.
        let elements = tuple
            .elts
            .iter()
            .take_while(|element| !element.is_starred_expr());
        let shared = if result.shared.is_some() {
            elements.clone().map(ExpressionNodeKey::from).collect()
        } else {
            Box::default()
        };
        let mut names: FxHashMap<_, _> = elements
            .enumerate()
            .filter_map(|(index, element)| Some((index, local_name(element)?)))
            .collect();
        names.shrink_to_fit();
        EnumTupleElements { names, shared }
    };
    if let Expr::Tuple(tuple) = rhs {
        result.tuples = EnumTupleSources::Direct(tuple_elements(tuple));
    } else if let Expr::If(choice) = rhs
        && let (Expr::Tuple(left), Expr::Tuple(right)) = (&*choice.body, &*choice.orelse)
    {
        let left = tuple_elements(left);
        let right = tuple_elements(right);
        if !left.names.is_empty() || !right.names.is_empty() {
            let index = semantic_index(db, definition.program_file(db));
            let reachable = |expr: &Expr| {
                is_range_reachable(db, index, definition.file_scope(db), expr.range())
            };
            result.tuples = if !reachable(&choice.body) {
                EnumTupleSources::Direct(right)
            } else if !reachable(&choice.orelse) {
                EnumTupleSources::Direct(left)
            } else {
                EnumTupleSources::Conditional(Box::new([
                    (expression_type(&choice.body), left),
                    (expression_type(&choice.orelse), right),
                ]))
            };
        }
    } else {
        result.name = local_name(rhs);
    }
    Some(result)
}

#[expect(clippy::ref_option)]
fn enum_metadata_cycle_recover<'db>(
    db: &'db dyn Db,
    cycle: &salsa::Cycle,
    previous: &Option<EnumMetadata<'db>>,
    result: Option<EnumMetadata<'db>>,
    class: ClassLiteral<'db>,
) -> Option<EnumMetadata<'db>> {
    let mut result = result?;
    let env = ProgramEnvironment::from_file(class.program_file(db));
    for (name, ty) in &mut result.members {
        let Some(&previous_ty) = previous.as_ref().and_then(|m| m.members.get(name)) else {
            // We don't know the member names in `cycle_initial`. Give each new member a
            // cycle marker here so recursive reads of `.value` can be normalized. Otherwise
            // the initial fallback to `Enum.value` can grow from `list[Any]` to `list[list[Any]]`
            // and so on.
            *ty = Type::divergent(cycle.id());
            continue;
        };

        // A chain of references to other members can take one iteration per member to
        // resolve. Unioning with previous iterations would retain their provisional types.
        *ty = ty
            .recursive_type_normalized(db, &env, cycle)
            .widen_growing_inference(db, &env, previous_ty);
    }
    Some(result)
}

/// List all members of an enum.
#[salsa::tracked(
    returns(as_ref),
    cycle_initial=|_, _, _, _| Some(EnumMetadata::empty()),
    cycle_fn=enum_metadata_cycle_recover,
    heap_size=ruff_memory_usage::heap_size
)]
pub(crate) fn enum_metadata<'db>(
    db: &'db dyn Db,
    class: ClassLiteral<'db>,
) -> Option<EnumMetadata<'db>> {
    let class = match class {
        ClassLiteral::Static(class) => class,
        ClassLiteral::Dynamic(..) => {
            // Classes created via `type` cannot be enums; the following fails at runtime:
            // ```python
            // import enum
            //
            // class BaseEnum(enum.Enum):
            //     pass
            //
            // MyEnum = type("MyEnum", (BaseEnum,), {"A": 1, "B": 2})
            // ```
            return None;
        }
        ClassLiteral::DynamicNamedTuple(..) | ClassLiteral::DynamicTypedDict(..) => return None,
        ClassLiteral::DynamicEnum(enum_lit) => {
            let spec = enum_lit.spec(db);
            if !spec.has_known_members(db) {
                return None;
            }
            let env = ProgramEnvironment::from_scope(enum_lit.scope(db));
            let value_construction = EnumValueConstruction {
                data_type: inherited_enum_data_type(db, &env, ClassLiteral::DynamicEnum(enum_lit)),
                ..EnumValueConstruction::default()
            };
            let mut members = FxIndexMap::default();
            let mut aliases = FxHashMap::default();
            let mut aliases_are_known = true;
            let has_custom_generator = enum_lit.nonmember(db, "_generate_next_value_").is_some();
            let mut enum_values: FxHashMap<EnumAliasKey<'db>, Name> = FxHashMap::default();
            for (name, ty) in spec.members(db) {
                match value_construction
                    .alias_detection_value(db, &env, *ty, false)
                    .and_then(|alias_value_ty| {
                        try_register_alias(db, alias_value_ty, name, &mut enum_values, &mut aliases)
                            // Identical raw literals remain aliases even when normalization widens.
                            .or_else(|| {
                                try_register_alias(db, *ty, name, &mut enum_values, &mut aliases)
                            })
                    }) {
                    Some(true) => continue,
                    None if has_custom_generator && spec.members(db).len() > 1 => {
                        aliases_are_known = false;
                    }
                    _ => {}
                }
                members.insert(name.clone(), *ty);
            }
            members.shrink_to_fit();

            return Some(EnumMetadata {
                members,
                aliases,
                uncertain_members: FxHashSet::default(),
                aliases_are_known,
                auto_members: FxHashSet::default(),
                value_annotation: None,
                value_construction,
            });
        }
    };
    // This is a fast path to avoid traversing the MRO of known classes
    if class
        .known(db)
        .is_some_and(|known_class| !known_class.is_enum_subclass_with_members())
    {
        return None;
    }

    let scope_id = class.body_scope(db);
    let use_def_map = use_def_map(db, scope_id);
    // As a fast path, avoid looking up base classes if the class body is empty
    use_def_map.all_end_of_scope_symbol_bindings().next()?;

    let env = ProgramEnvironment::from_file(class.program_file(db));

    if !is_enum_class_by_inheritance(db, &env, class) {
        return None;
    }

    let table = place_table(db, scope_id);

    let mut enum_values: FxHashMap<EnumAliasKey<'db>, Name> = FxHashMap::default();
    let mut uncertain_members = FxHashSet::default();
    let mut auto_history = EnumAutoHistory::Empty;
    // Later references can reuse any generated value, including a tuple. Only standalone
    // auto() members skip constructor validation.
    let mut auto_values = FxHashMap::<&Name, Type<'db>>::default();
    let mut shared_members = FxHashMap::default();
    let mut shared_markers = FxHashMap::default();
    let mut auto_members = FxHashSet::default();
    let mut aliases_are_known = true;
    let ignored_names = enum_ignored_names(db, scope_id);

    // Look up custom construction methods, falling back to parent enum classes. An opaque binding
    // still shadows methods from classes later in the MRO.
    let data_type = inherited_enum_data_type(db, &env, ClassLiteral::Static(class));
    let user_defined_init = custom_enum_method(db, scope_id, "__init__")
        .or_else(|| inherited_user_defined_enum_method(db, &env, class, &["__init__"]));
    let init = resolve_enum_method(user_defined_init, || {
        inherited_known_enum_method(db, &env, class, "__init__")
    });
    // CPython checks `__new_member__` and then `__new__` on each enum base before continuing
    // through the MRO or falling back to the data-type constructor.
    let user_defined_new = custom_enum_method(db, scope_id, "__new__")
        .or_else(|| {
            inherited_user_defined_enum_method(db, &env, class, &["__new_member__", "__new__"])
        })
        .or_else(|| inherited_user_defined_mixin_new(db, class));
    let new = resolve_enum_method(user_defined_new, || {
        inherited_known_enum_method(db, &env, class, "__new__")
    });
    let metaclass_may_transform_values = enum_metaclass_may_transform_values(db, class);
    let generator = enum_value_generator(db, class);
    // A non-integer mixin may coerce a standalone generated integer in a way we cannot
    // model. Keep the raw value for references in the class body and for constructor arguments.
    let may_coerce_integer = matches!(generator, EnumValueGenerator::Builtin(base) if base != KnownClass::StrEnum)
        && !matches!(
            data_type,
            InheritedEnumDataType::None | InheritedEnumDataType::Known(KnownEnumDataTypeMixin::Int)
        );
    let value_construction = EnumValueConstruction {
        init,
        new,
        has_opaque_value_generator: matches!(generator, EnumValueGenerator::Opaque),
        data_type,
        metaclass_may_transform_values,
    };

    let mut aliases = FxHashMap::default();

    // A name can be read before it becomes a member. Generate values in assignment order.
    let mut member_order: Vec<_> = use_def_map
        .all_end_of_scope_symbol_bindings()
        .filter_map(|(symbol, bindings)| {
            let name = table.symbol(symbol).name();
            // Private names, dunders and reserved names such as `_order_` are not members.
            if name.starts_with("__")
                || (name != "_" && is_sunder(name))
                || ignored_names.contains(name)
            {
                return None;
            }
            let mut orders = bindings.filter_map(|binding| {
                (binding.binding.definition().is_some()
                    && is_reachable(db, use_def_map, binding.reachability_constraint))
                .then_some(binding.binding_order)
            });
            let first = orders.next()?;
            Some((first, orders.last().unwrap_or(first), symbol))
        })
        .collect();
    member_order.sort_unstable_by_key(|(first, _, _)| *first);
    let mut latest_binding = member_order.first()?.0;

    let mut members = member_order
        .iter()
        .enumerate()
        .filter_map(|(index, &(first, last, symbol_id))| {
            let name = table.symbol(symbol_id).name();

            // Bindings in different branches can put this member on either side of another.
            let spans_next = member_order
                .get(index + 1)
                .is_some_and(|&(next, _, _)| next < last);
            let order_is_known = first >= latest_binding && !spans_next;
            latest_binding = latest_binding.max(last);

            let bindings = use_def_map.end_of_scope_symbol_bindings(symbol_id);
            let inferred = place_from_bindings(db, &env, bindings).place;
            let Place::Defined(DefinedPlace { ty, provenance, .. }) = inferred else {
                return None;
            };
            // A standalone annotation can have a separate value assignment.
            let has_separate_assignment = || {
                use_def_map
                    .end_of_scope_symbol_bindings(symbol_id)
                    .any(|binding| {
                        binding.binding.definition().is_some_and(|definition| {
                            definition.kind(db).is_unannotated_assignment()
                        }) && is_reachable(db, use_def_map, binding.reachability_constraint)
                    })
            };
            let known_class = enum_marker_class(db, &env, ty.resolve_type_alias(db));
            let declarations = use_def_map.end_of_scope_symbol_declarations(symbol_id);
            if known_class != Some(KnownClass::Member)
                && declarations.any_reachable(db, |declaration| {
                    declaration.is_defined_and(|declaration| {
                        let DefinitionKind::AnnotatedAssignment(assignment) = declaration.kind(db)
                        else {
                            return true;
                        };
                        assignment
                            .value(&parsed_module(db, declaration.python_file(db)).load(db))
                            .is_none()
                            && !has_separate_assignment()
                    })
                })
            {
                return None;
            }

            let value = match known_class {
                Some(KnownClass::Nonmember) => return None,
                Some(KnownClass::Member) => enum_wrapper_value(db, &env, ty),
                Some(KnownClass::Auto) => ty,
                _ if matches!(ty, Type::Callable(_)) || is_enum_descriptor(db, &env, ty) => {
                    return None;
                }
                _ => ty,
            };
            let expanded = value.resolve_type_alias(db);
            let is_auto = known_class == Some(KnownClass::Auto)
                || (known_class == Some(KnownClass::Member)
                    && enum_marker_class(db, &env, expanded) == Some(KnownClass::Auto));

            let assignment = if is_auto
                || expanded.is_union()
                || expanded.exact_tuple_instance_spec(db).is_some()
            {
                provenance
                    .definition()
                    .and_then(|definition| enum_assignment(db, definition))
            } else {
                None
            };
            let chained =
                assignment.and_then(|assignment| shared_members.insert(assignment.shared?, name));
            let auto_alias = chained
                .or_else(|| assignment?.name.as_ref())
                .and_then(|source| auto_values.get(source).map(|&value| (source, value)));

            let generate = |history: EnumAutoHistory| match generator {
                EnumValueGenerator::Builtin(base) => {
                    let first_member = !spans_next && auto_history == EnumAutoHistory::Empty;
                    let history = if spans_next {
                        EnumAutoHistory::Unknown
                    } else {
                        history
                    };
                    history.next_value(db, &env, base, name, first_member)
                }
                EnumValueGenerator::Custom(function) => function
                    .signature(db)
                    .overload_return_type_or_unknown(db, &env),
                EnumValueGenerator::Opaque => Type::any(),
            };

            // The generator sees the assigned value even if this member becomes an alias.
            let mut with_member = auto_history;
            let value_ty = if let Some((_, value)) = auto_alias {
                // A bare name contributes its resolved value. A chained assignment repeats
                // the same generated elements, leaving the highest value unchanged.
                if chained.is_none() {
                    with_member = with_member.with_value(db, &env, value);
                }
                value
            } else {
                let mut resolve =
                    |history: &mut EnumAutoHistory, value, elements: Option<&EnumTupleElements>| {
                        let previous =
                            |index| auto_values.get(elements?.names.get(&index)?).copied();
                        // A shared marker contributes its cached value to last_values each time
                        // it is assigned, even though the generator only runs on the first assignment.
                        let next_value = |history, index: Option<usize>| {
                            let shared = match index {
                                Some(index) => elements
                                    .and_then(|elements| elements.shared.get(index).copied()),
                                None => assignment.and_then(|assignment| assignment.shared),
                            };
                            if let Some(key) = shared {
                                *shared_markers
                                    .entry(key)
                                    .or_insert_with(|| generate(history))
                            } else {
                                generate(history)
                            }
                        };
                        history.resolve_member(db, &env, value, previous, next_value)
                    };
                match assignment.map(|assignment| &assignment.tuples) {
                    Some(EnumTupleSources::Direct(elements)) => {
                        resolve(&mut with_member, value, Some(elements))
                    }
                    Some(EnumTupleSources::Conditional(branches)) => {
                        let [(left, left_elements), (right, right_elements)] = branches.as_ref();
                        let mut right_history = auto_history;
                        let left = resolve(&mut with_member, *left, Some(left_elements));
                        let right = resolve(&mut right_history, *right, Some(right_elements));
                        with_member = with_member.join(right_history);
                        UnionType::from_two_elements(db, &env, left, right)
                    }
                    _ => resolve(&mut with_member, value, None),
                }
            };
            if is_auto {
                auto_members.insert(name.clone());
            }
            if is_auto || value_ty != value {
                auto_values.insert(name, value_ty);
            }
            auto_history = if inferred.is_definitely_bound() && order_is_known {
                with_member
            } else {
                auto_history.join(with_member)
            };

            let value_ty = if is_auto && may_coerce_integer {
                Type::any()
            } else {
                value_ty
            };
            let alias_value = value_construction.alias_detection_value(db, &env, value_ty, is_auto);
            if let Some((source, _)) = auto_alias
                && data_type == InheritedEnumDataType::None
                && alias_value.is_some()
            {
                // Both declarations supply the same object, even when a custom generator's
                // return type is too broad to identify the value as a literal.
                let canonical = aliases.get(source).unwrap_or(source).clone();
                aliases.insert(name.clone(), canonical);
                return None;
            }
            // After a conditional declaration, an equal value may or may not have appeared.
            // We can still resolve an alias to a member known to precede the conditional.
            if !inferred.is_definitely_bound()
                || first != last
                || !order_is_known
                || !uncertain_members.is_empty()
            {
                if let Some(canonical) = alias_value
                    .and_then(|alias_value_ty| EnumAliasKey::from_type(db, alias_value_ty))
                    .and_then(|key| enum_values.get(&key))
                {
                    aliases.insert(name.clone(), canonical.clone());
                    return None;
                }
                uncertain_members.insert(name.clone());
                aliases_are_known = false;
                return Some((name.clone(), value_ty));
            }
            match alias_value.and_then(|alias_value_ty| {
                try_register_alias(db, alias_value_ty, name, &mut enum_values, &mut aliases)
            }) {
                Some(true) => return None,
                Some(false) => {}
                None if value_construction.data_type != InheritedEnumDataType::None => {
                    aliases_are_known = false;
                }
                None => {}
            }

            Some((name.clone(), value_ty))
        })
        .collect::<FxIndexMap<_, _>>();

    if members.is_empty() {
        // Enum subclasses without members are not considered enums.
        return None;
    }

    let value_annotation = custom_value_annotation(db, &env, scope_id)
        .or_else(|| inherited_user_defined_value_annotation(db, &env, class))
        .map(EnumValueAnnotation::UserDefined)
        .or_else(|| {
            (!metaclass_may_transform_values)
                .then(|| inherited_value_annotation(db, &env, class))
                .flatten()
                .map(EnumValueAnnotation::StandardLibrary)
        });

    members.shrink_to_fit();

    Some(EnumMetadata {
        members,
        aliases,
        uncertain_members,
        aliases_are_known,
        auto_members,
        value_annotation,
        value_construction,
    })
}

/// Returns whether an enum's metaclass has a custom value-transforming method before the stdlib
/// `EnumType`/`EnumMeta` implementation.
///
/// `__prepare__` can return a namespace that rewrites assignments, and `__new__` can rewrite the
/// completed class dictionary. Either method can therefore change member values before the stdlib
/// enum constructor validates and forwards them to `__new__`/`__init__`.
fn enum_metaclass_may_transform_values<'db>(
    db: &'db dyn Db,
    class: StaticClassLiteral<'db>,
) -> bool {
    let Some(metaclass) = class.metaclass(db).to_class_type(db) else {
        return false;
    };

    metaclass
        .class_literal(db)
        .iter_mro(db)
        .filter_map(ClassBase::into_class)
        .filter_map(|base| base.static_class_literal(db))
        .take_while(|base| base.known(db) != Some(KnownClass::EnumType))
        .any(|base| {
            ["__prepare__", "__new__"]
                .into_iter()
                .any(|name| custom_enum_method(db, base.body_scope(db), name).is_some())
        })
}

/// Iterates over parent enum classes in the MRO, skipping known enum
/// infrastructure classes but including `IntEnum`, `Flag`, and `IntFlag`
/// which declare `_value_` annotations that normally should be inherited.
fn iter_parent_enum_classes<'db>(
    db: &'db dyn Db,
    env: &ProgramEnvironment<'db>,
    class: StaticClassLiteral<'db>,
) -> impl Iterator<Item = StaticClassLiteral<'db>> + 'db {
    let env = env.clone();

    class
        .iter_mro(db, None)
        .skip(1)
        .filter_map(ClassBase::into_class)
        .filter_map(move |class_type| {
            let base = class_type.static_class_literal(db)?;
            let is_traversable = base.known(db).is_none_or(|k| {
                matches!(
                    k,
                    KnownClass::IntEnum | KnownClass::Flag | KnownClass::IntFlag
                )
            });
            (is_traversable && is_enum_class_by_inheritance(db, &env, base)).then_some(base)
        })
}

/// Returns the `_value_` annotation type if one is declared in the given scope.
fn custom_value_annotation<'db>(
    db: &'db dyn Db,
    env: &ProgramEnvironment<'db>,
    scope: ScopeId<'db>,
) -> Option<Type<'db>> {
    let symbol_id = place_table(db, scope).symbol_id("_value_")?;
    let declarations = use_def_map(db, scope).end_of_scope_symbol_declarations(symbol_id);
    place_from_declarations(db, env, declarations)
        .ignore_conflicting_declarations()
        .ignore_possibly_undefined()
}

/// Looks up an inherited `_value_` annotation from parent enum classes in the MRO.
fn inherited_value_annotation<'db>(
    db: &'db dyn Db,
    env: &ProgramEnvironment<'db>,
    class: StaticClassLiteral<'db>,
) -> Option<Type<'db>> {
    iter_parent_enum_classes(db, env, class)
        .find_map(|base| custom_value_annotation(db, env, base.body_scope(db)))
}

/// Looks up an inherited `_value_` annotation from user-defined parent enum classes in the MRO.
fn inherited_user_defined_value_annotation<'db>(
    db: &'db dyn Db,
    env: &ProgramEnvironment<'db>,
    class: StaticClassLiteral<'db>,
) -> Option<Type<'db>> {
    iter_parent_enum_classes(db, env, class)
        .filter(|base| base.known(db).is_none())
        .find_map(|base| custom_value_annotation(db, env, base.body_scope(db)))
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum InheritedEnumDataType {
    #[default]
    None,
    DeclaredValue(KnownClass),
    Known(KnownEnumDataTypeMixin),
    Opaque,
}

/// Find the data type selected for this enum.
///
/// CPython searches each direct base independently. We only model a selected built-in data type
/// precisely when no user-defined non-enum base can affect member construction or attribute access.
fn inherited_enum_data_type<'db>(
    db: &'db dyn Db,
    env: &ProgramEnvironment<'db>,
    class: ClassLiteral<'db>,
) -> InheritedEnumDataType {
    let mut selected = InheritedEnumDataType::None;

    for explicit_base in class.explicit_bases(db) {
        let Some(explicit_base) = explicit_base.to_class_type(db) else {
            return InheritedEnumDataType::Opaque;
        };
        let mut candidate = None;

        for base in explicit_base.iter_mro(db) {
            let Some(base) = base.into_class() else {
                return InheritedEnumDataType::Opaque;
            };
            let base = base.class_literal(db);
            if matches!(base, ClassLiteral::DynamicEnum(_)) {
                continue;
            }
            let Some(base) = base.as_static() else {
                return InheritedEnumDataType::Opaque;
            };

            if base.known(db) == Some(KnownClass::Object)
                || is_enum_class_by_inheritance(db, env, base)
            {
                continue;
            }

            let data_type = match base.known(db) {
                Some(KnownClass::Int) => InheritedEnumDataType::Known(KnownEnumDataTypeMixin::Int),
                Some(KnownClass::Str) => InheritedEnumDataType::Known(KnownEnumDataTypeMixin::Str),
                Some(known) => InheritedEnumDataType::DeclaredValue(known),
                None => return InheritedEnumDataType::Opaque,
            };
            candidate = Some(data_type);
            break;
        }

        let Some(candidate) = candidate else {
            continue;
        };
        selected = match (selected, candidate) {
            (InheritedEnumDataType::None, candidate) => candidate,
            (selected, candidate) if selected == candidate => selected,
            _ => return InheritedEnumDataType::Opaque,
        };
    }

    selected
}

#[derive(Clone, Copy)]
enum EnumMethodBinding<'db> {
    Function(FunctionType<'db>),
    Opaque,
}

/// Returns the enum method defined in `scope`, including opaque bindings.
fn custom_enum_method<'db>(
    db: &'db dyn Db,
    scope: ScopeId<'db>,
    name: &str,
) -> Option<EnumMethodBinding<'db>> {
    let symbol_id = place_table(db, scope).symbol_id(name)?;
    let mut bindings = use_def_map(db, scope).end_of_scope_symbol_bindings(symbol_id);
    let binding = bindings.next()?;
    if bindings.next().is_some() {
        return Some(EnumMethodBinding::Opaque);
    }

    let definition = binding.binding.definition()?;
    if !definition.kind(db).is_function_def() {
        return Some(EnumMethodBinding::Opaque);
    }

    match binding_type(db, definition) {
        Type::FunctionLiteral(function) => Some(EnumMethodBinding::Function(function)),
        _ => Some(EnumMethodBinding::Opaque),
    }
}

/// Looks up a user-defined enum method in MRO order, checking the supplied names on each base.
fn inherited_user_defined_enum_method<'db>(
    db: &'db dyn Db,
    env: &ProgramEnvironment<'db>,
    class: StaticClassLiteral<'db>,
    names: &[&str],
) -> Option<EnumMethodBinding<'db>> {
    class
        .iter_mro(db, None)
        .skip(1)
        .filter_map(ClassBase::into_class)
        .find_map(|base| match base.class_literal(db) {
            ClassLiteral::Static(base)
                if base.known(db).is_none() && is_enum_class_by_inheritance(db, env, base) =>
            {
                names
                    .iter()
                    .find_map(|name| custom_enum_method(db, base.body_scope(db), name))
            }
            ClassLiteral::DynamicEnum(base) => names
                .iter()
                .find_map(|name| base.nonmember(db, name))
                .map(|ty| match ty {
                    Type::FunctionLiteral(function) => EnumMethodBinding::Function(function),
                    _ => EnumMethodBinding::Opaque,
                })
                // An unknown namespace can supply a hook and shadow a later base's method.
                .or_else(|| {
                    (!base.spec(db).has_known_members(db)).then_some(EnumMethodBinding::Opaque)
                }),
            _ => None,
        })
}

/// Looks up a user-defined `__new__` on a data-type mixin anywhere in the MRO, including through an
/// enum base.
///
/// When no enum class provides a member constructor, `EnumType` uses this method to construct the
/// scalar payload stored by the enum member.
fn inherited_user_defined_mixin_new<'db>(
    db: &'db dyn Db,
    class: StaticClassLiteral<'db>,
) -> Option<EnumMethodBinding<'db>> {
    class
        .iter_mro(db, None)
        .skip(1)
        .filter_map(ClassBase::into_class)
        .find_map(|class_type| {
            let (base, specialization) = class_type.static_class_literal_and_specialization(db)?;
            if base.known(db).is_some() {
                return None;
            }
            let binding = custom_enum_method(db, base.body_scope(db), "__new__")?;
            // The mixin may be inherited as a specialized generic alias (`Mixin[str]`). Apply that
            // specialization, so that members are checked against the specialized `__new__`
            // signature instead of one with free typevars.
            let EnumMethodBinding::Function(function) = binding else {
                return Some(EnumMethodBinding::Opaque);
            };
            Some(
                match Type::FunctionLiteral(function)
                    .apply_optional_owner_specialization_to_member(db, specialization)
                {
                    Type::FunctionLiteral(function) => EnumMethodBinding::Function(function),
                    _ => EnumMethodBinding::Opaque,
                },
            )
        })
}

/// Looks up a resolvable method inherited from a known enum class.
fn inherited_known_enum_method<'db>(
    db: &'db dyn Db,
    env: &ProgramEnvironment<'db>,
    class: StaticClassLiteral<'db>,
    name: &str,
) -> Option<FunctionType<'db>> {
    iter_parent_enum_classes(db, env, class)
        .filter(|base| base.known(db).is_some())
        .find_map(
            |base| match custom_enum_method(db, base.body_scope(db), name) {
                Some(EnumMethodBinding::Function(function)) => Some(function),
                Some(EnumMethodBinding::Opaque) | None => None,
            },
        )
}

/// Resolves a user-defined method without falling through an opaque binding to the known default.
fn resolve_enum_method<'db>(
    user_defined: Option<EnumMethodBinding<'db>>,
    known: impl FnOnce() -> Option<FunctionType<'db>>,
) -> ResolvedEnumMethod<'db> {
    match user_defined {
        Some(EnumMethodBinding::Function(function)) => ResolvedEnumMethod::UserDefined(function),
        Some(EnumMethodBinding::Opaque) => ResolvedEnumMethod::Opaque,
        None => known().map_or(
            ResolvedEnumMethod::Absent,
            ResolvedEnumMethod::StandardLibrary,
        ),
    }
}

/// Return the enum's canonical member literals when they exhaust its runtime domain.
pub(crate) fn enum_member_literals<'db>(
    db: &'db dyn Db,
    class: ClassLiteral<'db>,
) -> Option<impl Iterator<Item = Type<'db>>> {
    let enum_class_literal = class.into_enum_class(db)?;
    if !enum_class_literal.members_are_exhaustive(db) {
        return None;
    }
    Some(
        enum_class_literal.member_names(db).iter().map(move |name| {
            Type::enum_literal(EnumLiteralType::new(db, enum_class_literal, name))
        }),
    )
}

/// Return whether the enum has exactly one possible runtime value.
pub(crate) fn is_single_member_enum<'db>(db: &'db dyn Db, class: ClassLiteral<'db>) -> bool {
    class.into_enum_class(db).is_some_and(|enum_class| {
        enum_class.members_are_exhaustive(db) && enum_class.member_count(db) == 1
    })
}

pub(crate) fn is_enum_class<'db>(db: &'db dyn Db, ty: Type<'db>) -> bool {
    match ty {
        Type::ClassLiteral(class_literal) => enum_metadata(db, class_literal).is_some(),
        _ => false,
    }
}

/// Checks if a class is an enum class by inheritance (either a subtype of `Enum`
/// or has a metaclass that is a subtype of `EnumType`).
///
/// This is a lighter-weight check than `enum_metadata`, which additionally
/// verifies that the class has members.
pub(crate) fn is_enum_class_by_inheritance<'db>(
    db: &'db dyn Db,
    env: &ProgramEnvironment<'db>,
    class: StaticClassLiteral<'db>,
) -> bool {
    Type::ClassLiteral(ClassLiteral::Static(class)).is_subtype_of(
        db,
        env,
        KnownClass::Enum.to_subclass_of(db, env),
    ) || class
        .metaclass(db)
        .is_subtype_of(db, env, KnownClass::EnumType.to_subclass_of(db, env))
}

/// Enum namespaces keep descriptors as ordinary class attributes.
pub(super) fn is_enum_descriptor<'db>(
    db: &'db dyn Db,
    env: &ProgramEnvironment<'db>,
    ty: Type<'db>,
) -> bool {
    // Bundled scalar and tuple types have no descriptor methods. Enum member literals,
    // tuple subclasses and types from custom stubs still need descriptor lookup.
    let builtin_value = match ty {
        Type::LiteralValue(literal) => !literal.is_enum(),
        Type::NominalInstance(instance) => instance.known_class(db) == Some(KnownClass::Tuple),
        _ => false,
    };
    if builtin_value && env.program(db).custom_stdlib_search_path(db).is_none() {
        return false;
    }

    matches!(ty, Type::FunctionLiteral(_))
        || ["__get__", "__set__", "__delete__"]
            .into_iter()
            .any(|method| {
                let place = ty
                    .member_lookup_with_policy(
                        db,
                        env,
                        method,
                        MemberLookupPolicy::NO_INSTANCE_FALLBACK,
                    )
                    .place;
                place.is_definitely_bound() && place.raw_type().is_some_and(|ty| !ty.is_dynamic())
            })
}

/// Identify instances of the markers consumed by the enum namespace, including subclasses.
pub(super) fn enum_marker_class<'db>(
    db: &'db dyn Db,
    env: &ProgramEnvironment<'db>,
    ty: Type<'db>,
) -> Option<KnownClass> {
    let instance = ty.as_nominal_instance()?;
    let is_marker = |class: &KnownClass| {
        matches!(
            class,
            KnownClass::Auto | KnownClass::Member | KnownClass::Nonmember
        )
    };
    if let Some(class) = instance.known_class(db) {
        return Some(class).filter(is_marker);
    }
    instance
        .class(db, env)
        .iter_mro(db)
        .filter_map(ClassBase::into_class)
        .filter_map(|class| class.known(db))
        .find(is_marker)
}

/// Both `enum.member` and `enum.nonmember` store their argument in `value`.
pub(super) fn enum_wrapper_value<'db>(
    db: &'db dyn Db,
    env: &ProgramEnvironment<'db>,
    wrapper: Type<'db>,
) -> Type<'db> {
    wrapper
        .member(db, env, "value")
        .place
        .ignore_possibly_undefined()
        .unwrap_or(Type::unknown())
}

/// Extracts the inner value type from an `enum.nonmember()` wrapper.
///
/// At runtime, the enum metaclass unwraps `nonmember(value)`, so accessing the attribute
/// returns the inner value, not the `nonmember` wrapper.
///
/// Returns `Some(value_type)` if the type is a `nonmember[T]`, otherwise `None`.
pub(crate) fn try_unwrap_nonmember_value<'db>(
    db: &'db dyn Db,
    env: &ProgramEnvironment<'db>,
    ty: Type<'db>,
) -> Option<Type<'db>> {
    (enum_marker_class(db, env, ty) == Some(KnownClass::Nonmember))
        .then(|| enum_wrapper_value(db, env, ty))
}
