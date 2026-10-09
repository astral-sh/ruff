//! Compatibility of the values read from and written to inherited attributes.

use std::cell::{LazyCell, OnceCell};

use ruff_db::diagnostic::{Annotation, Span};
use ruff_db::parsed::parsed_module;
use ruff_python_ast::name::Name;
use ruff_python_stdlib::identifiers::is_mangled_private;
use ty_python_core::{
    definition::{Definition, DefinitionKind},
    place_table,
};

use crate::{
    Db, Program, ProgramEnvironment,
    lint::LintMetadata,
    place::{DefinedPlace, Place, PlaceAndQualifiers, TypeOrigin},
    types::{
        ClassBase, ClassLiteral, ClassType, InstanceFallbackShadowsNonDataDescriptor,
        IntersectionType, KnownInstanceType, MemberLookupPolicy, StaticClassLiteral, Type,
        TypeQualifiers,
        attribute_write::{
            AttributeWriteFailure, DescriptorSetterDomain, attribute_write_requirement,
            descriptor_setter_domain,
        },
        class::CodeGeneratorKind,
        context::InferContext,
        dedicated::{django, pydantic},
        diagnostic::{
            INCOMPATIBLE_ATTRIBUTE_OVERRIDE, INCOMPATIBLE_MUTABLE_OVERRIDE,
            INCOMPATIBLE_PROPERTY_OVERRIDE,
        },
    },
};

/// The operations promised by one attribute declaration.
///
/// A descriptor can accept a different type from the one it returns. Ordinary mutable
/// attributes use the same type for both operations, making their types invariant.
struct AttributeContract<'db> {
    /// A descriptor whose getter rejects the receiver provides no read on that receiver.
    instance_read: Option<Type<'db>>,
    /// A `ClassVar` also promises reads through the class, where `__get__` receives `None`.
    class_read: Option<Type<'db>>,
    write: Option<Type<'db>>,
    /// Whether this member establishes read/write type constraints for overrides.
    ///
    /// Declared types (including inherited annotations) and descriptors establish such
    /// constraints. An inferred default does not: its value can still be checked against
    /// a base's declared read type, but its narrow inferred type does not restrict later
    /// writes. A descriptor's getter and setter provide the constraints instead of an
    /// attribute annotation. A read-only descriptor can have this flag set while
    /// `write` is `None`.
    ///
    /// ```python
    /// class Declared:
    ///     value: int = 0   # has_type_contract = true
    ///
    /// class Same(Declared):
    ///     value = 1        # true: retains the inherited int annotation
    ///
    /// class Number:
    ///     value = 1        # false: only an inferred default
    ///
    /// class Text:
    ///     value = "text"   # false: only an inferred default
    ///
    /// class Compatible(Number, Declared): ...  # 1 is an int; later int writes are fine
    /// class Incompatible(Text, Declared): ...  # error: "text" is not an int
    /// ```
    ///
    /// In `Compatible`, `Number.value` has an instance read type but no type contract. When
    /// checking it as an override, compare that read with `Declared.value`; do not treat
    /// `Literal[1]` as the only permitted write. When a member without a type contract
    /// is the target, it imposes no declared read/write type on the override. Storage
    /// (for example, `ClassVar` versus instance storage) is checked independently.
    has_type_contract: bool,
    is_property: bool,
    method_kind: AttributeMethodKind,
    is_frozen_field: bool,
    qualifiers: TypeQualifiers,
    // Methods, properties, and defaults whose inherited declaration is unknown
    // do not establish a class-vs-instance storage contract.
    variable_kind: Option<super::VariableKind>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum AttributeMethodKind {
    Method,
    Wrapper,
    Other,
}

/// The declaration selected from one owner, before binding descriptor access or `Self`.
#[derive(Clone, Debug, PartialEq, Eq, get_size2::GetSize, salsa::SalsaValue)]
struct UnboundAttribute<'db> {
    literal: StaticClassLiteral<'db>,
    ty: Type<'db>,
    class_member: PlaceAndQualifiers<'db>,
    instance_member: PlaceAndQualifiers<'db>,
    has_type_contract: bool,
    is_descriptor: bool,
    is_method: bool,
}

/// Selects the declaration that supplies an attribute's override contract.
///
/// A class default can retain an inherited annotation while a receiver annotation
/// introduces a different type. Check each definition separately, then preserve the
/// receiver declaration when checking explicit overrides in further subclasses:
///
/// ```python
/// class Base:
///     value: int
///
/// class Parent(Base):
///     value = 0
///
///     def __init__(self) -> None:
///         self.value: str = ""
///
/// class Child(Parent):
///     value: str
/// ```
///
/// `ClassBody` uses the inherited `int` contract for `Parent.value`. `Receiver`
/// checks its explicit `str` annotation and reports the incompatible override.
/// `Inherited` retains that `str` declaration when checking `Child`, so repeating
/// the annotation does not report the parent's conflict again.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, get_size2::GetSize, salsa::SalsaValue)]
enum AttributeContractKind {
    /// Prefer the class member, including inherited annotations on unannotated defaults.
    ClassBody,
    /// Check a receiver annotation independently of any class default or descriptor.
    Receiver,
    /// Prefer a receiver declaration over an ordinary default, preserving descriptor and
    /// `ClassVar` contracts.
    Inherited,
}

/// Whether every alternative has method binding behavior rather than only a call signature.
fn is_method_type<'db>(db: &'db dyn Db, ty: Type<'db>) -> bool {
    ty.as_union()
        .map_or(std::slice::from_ref(&ty), |union| union.elements(db))
        .iter()
        .all(|ty| {
            matches!(ty, Type::FunctionLiteral(_))
                || matches!(ty, Type::Callable(callable) if callable.is_method_like(db))
        })
}

/// Resolve an owner's declaration as seen through the receiver being checked.
///
/// Keep the owner's generic specialization, but bind `Self` and descriptor access to
/// `receiver`. Looking up the name directly on the receiver would hide an overridden
/// declaration before its contract could be compared. Fields handled by dedicated
/// override rules return `None`.
///
/// `kind` selects the declaration being checked. For inherited contracts, an explicit
/// receiver declaration takes precedence over an ordinary class default, while
/// descriptors retain their access semantics.
///
/// ```python
/// class Base:
///     value: int
///
/// class Child(Base):
///     value: str
/// ```
///
/// With `owner = Base` and a `Child` receiver, the read contract remains `int`.
fn attribute_contract<'db>(
    db: &'db dyn Db,
    env: &ProgramEnvironment<'db>,
    owner: ClassType<'db>,
    receiver: Type<'db>,
    name: &str,
    kind: AttributeContractKind,
) -> Option<AttributeContract<'db>> {
    let attribute = unbound_attribute_contract(db, env, owner, name, kind)?;
    bind_attribute(db, env, owner, receiver, name, &attribute)
}

fn unbound_attribute_contract<'db>(
    db: &'db dyn Db,
    env: &ProgramEnvironment<'db>,
    owner: ClassType<'db>,
    name: &str,
    kind: AttributeContractKind,
) -> Option<UnboundAttribute<'db>> {
    // Object metadata depends on the receiver's class and instance layout. Not every
    // object supports hashing, dictionary storage, or weak references.
    if owner.is_object(db)
        && matches!(
            name,
            "__class__" | "__hash__" | "__dict__" | "__weakref__" | "__doc__"
        )
    {
        return None;
    }
    let literal = owner.static_class_literal(db)?;
    // Slots describe this class's contribution to instance layout.
    if name == "__slots__" {
        return None;
    }
    // NamedTuple fields have a dedicated override rule, including synthesized properties.
    if CodeGeneratorKind::NamedTuple.matches(db, literal.into())
        && literal
            .own_fields(db, None, CodeGeneratorKind::NamedTuple)
            .contains_key(name)
    {
        return None;
    }
    let mut class_member = if kind == AttributeContractKind::Receiver {
        PlaceAndQualifiers::unbound()
    } else {
        owner.own_class_member(db, env, None, name).inner
    };
    let instance_member = owner.own_instance_member(db, env, name).inner;
    let inherit_instance_contract = kind != AttributeContractKind::Receiver
        && class_member.place.is_undefined()
        && matches!(instance_member.place, Place::Defined(place) if place.origin == TypeOrigin::Inferred);
    if inherit_instance_contract {
        // An unannotated `self.x = ...` retains a class-body annotation or descriptor
        // inherited by this owner.
        class_member = owner.class_member(db, env, name, MemberLookupPolicy::default());
    }
    let instance_member = if matches!(
        class_member.ignore_possibly_undefined(),
        Some(Type::SlotDescriptor(_))
    ) || inherit_instance_contract
    {
        // A slot provides storage without replacing an inherited annotation:
        //
        // ```python
        // class Base:
        //     value: int
        //
        // class Slotted(Base):
        //     __slots__ = ("value",)
        //
        //     def set_value(self, value):
        //         self.value = value
        //
        // class Child(Slotted):
        //     value: str  # Incompatible with Base.value.
        // ```
        //
        // For `owner = Slotted`, looking only at its own assignments would infer `Unknown`
        // for `value`. The same applies to other unannotated instance assignments. Full lookup
        // on the owner preserves annotations inherited by that owner. Looking on the receiver
        // instead would pick up declarations from unrelated bases and hide real conflicts.
        owner.instance_member(db, env, name)
    } else {
        instance_member
    };
    let has_receiver_declaration = matches!(
        instance_member.place,
        Place::Defined(DefinedPlace { origin: TypeOrigin::Declared, provenance, .. })
            if provenance.definition().is_some_and(|definition| definition.place(db).is_member())
    );
    // An annotation such as `type[Any]` permits values that act as descriptors, but it
    // still declares a writable attribute unless its type supplies a descriptor method.
    let has_descriptor_method = !class_member.is_class_var()
        && class_member.ignore_possibly_undefined().is_some_and(|ty| {
            !ty.class_member_with_policy(db, env, "__get__", MemberLookupPolicy::REQUIRE_CONCRETE)
                .is_undefined()
                || ty.has_data_descriptor_method(db, env)
        });
    if kind == AttributeContractKind::Inherited
        && has_receiver_declaration
        && !class_member.is_class_var()
        && !has_descriptor_method
    {
        // An unannotated default may inherit an ancestor's type. It must not hide the
        // receiver declaration when this class is compared with its own subclasses.
        class_member = Place::Undefined.into();
    }
    let qualifiers = class_member.qualifiers | instance_member.qualifiers;
    let is_class_var = qualifiers.contains(TypeQualifiers::CLASS_VAR);
    let is_descriptor = has_descriptor_method && !is_class_var;
    let own_place = match (class_member.place, instance_member.place) {
        // An inherited, unannotated class default does not constrain values stored
        // on an instance. Keep the inferred assignment when no descriptor governs it.
        (Place::Defined(class), Place::Defined(instance))
            if inherit_instance_contract && !class.origin.is_declared() && !is_descriptor =>
        {
            instance
        }
        (Place::Defined(place), _) | (_, Place::Defined(place)) => place,
        (Place::Undefined, Place::Undefined) => return None,
    };
    // An alias used in an annotation is an attribute type, so it still participates
    // in override checking. Only the alias object itself is exempt.
    if matches!(
        own_place.ty,
        Type::KnownInstance(KnownInstanceType::TypeAliasType(_))
    ) {
        return None;
    }
    // A bare mutable `ClassVar` promises the public type inferred from its initializer.
    let inferred_class_var = is_class_var
        && !qualifiers.contains(TypeQualifiers::FINAL)
        && !own_place.origin.is_declared();
    let ty = if inferred_class_var {
        own_place.public_type(db, env)
    } else {
        own_place.ty
    };
    // A decorator can turn a function into a property, in which case its exposed
    // value must be checked instead of the original function's signature.
    Some(UnboundAttribute {
        literal,
        ty,
        class_member,
        instance_member,
        has_type_contract: own_place.origin.is_declared() || is_descriptor || inferred_class_var,
        is_descriptor,
        is_method: is_method_type(db, own_place.ty),
    })
}

fn bind_attribute<'db>(
    db: &'db dyn Db,
    env: &ProgramEnvironment<'db>,
    owner: ClassType<'db>,
    receiver: Type<'db>,
    name: &str,
    attribute: &UnboundAttribute<'db>,
) -> Option<AttributeContract<'db>> {
    let UnboundAttribute {
        literal,
        ty,
        class_member,
        instance_member,
        has_type_contract,
        is_descriptor,
        is_method,
    } = *attribute;
    let qualifiers = class_member.qualifiers | instance_member.qualifiers;
    let is_nested_class = qualifiers.contains(TypeQualifiers::NESTED_CLASS);
    let is_class_var = qualifiers.contains(TypeQualifiers::CLASS_VAR);
    let is_method_wrapper = matches!(ty, Type::KnownInstance(KnownInstanceType::MethodWrapper(_)));
    let (instance_read, class_read, write) = if is_class_var {
        // A class variable has no instance storage. Both reads bind its descriptor, but
        // assignment through the class replaces the stored value without calling its setter.
        let stored = ty.bind_self_typevars(db, env, receiver);
        let owner = receiver.to_meta_type(db, env);
        let read = |instance| stored.class_variable_read_type(db, env, instance, owner);
        (read(Some(receiver)), read(None), Some(stored))
    } else if is_descriptor {
        let member = Type::resolve_descriptor_access(
            db,
            env,
            class_member,
            receiver,
            instance_member.into(),
            InstanceFallbackShadowsNonDataDescriptor::No,
        )
        .ok()?
        .member(db);
        let read = member
            .place
            .ignore_possibly_undefined()?
            .bind_self_typevars(db, env, receiver);
        let read = if member.qualifiers.contains(TypeQualifiers::NESTED_CLASS) {
            read.promote_class_literals(db, env)
        } else if is_method || is_method_wrapper {
            // Explicit `staticmethod(f)` and `classmethod(f)` assignments expose method
            // signatures, just like decorated definitions; the function's identity can change.
            read.try_upcast_to_callable(db, env)?.to_type(db, env)
        } else {
            read
        };
        let write = if matches!(ty, Type::SlotDescriptor(_)) {
            Some(
                owner
                    .converter_input_type_for_field(db, name)
                    .unwrap_or(read),
            )
        } else {
            descriptor_write_domain(
                db,
                env,
                ty,
                receiver,
                ty.method_shadowing_contract(db, env, receiver)
                    .unwrap_or(read),
            )
        };
        (Some(read), None, write)
    } else {
        // The selected declaration defines the contract, including inherited annotations.
        // Inferred instance assignments do not narrow a class-body declaration.
        let read = ty.bind_self_typevars(db, env, receiver);
        let read = if is_nested_class {
            read.promote_class_literals(db, env)
        } else {
            read
        };
        (
            Some(read),
            None,
            Some(
                owner
                    .converter_input_type_for_field(db, name)
                    .unwrap_or(read),
            ),
        )
    };
    let alternatives = ty
        .as_union()
        .map_or(std::slice::from_ref(&ty), |union| union.elements(db));
    let is_frozen = literal.is_frozen_dataclass(db) == Some(true);
    // An unannotated assignment in this class is checked as an assignment.
    // Inherited values still have readable types.
    let check_read = has_type_contract
        || receiver
            .nominal_class(db, env)
            .is_some_and(|class| class != owner);
    Some(AttributeContract {
        has_type_contract,
        instance_read: if check_read { instance_read } else { None },
        class_read,
        // Attributes on `object` are included here because typeshed declares attributes such as
        // `__module__: str` on `object`, which normally implies writable instance attributes. But
        // `object()` provides no instance-attribute storage, so it does not actually guarantee
        // writability of these attributes.
        write: if owner.is_object(db)
            || qualifiers.contains(TypeQualifiers::FINAL)
            || is_nested_class && !ty.is_data_descriptor(db, env)
            || !is_class_var && is_frozen
        {
            None
        } else {
            write
        },
        is_property: alternatives.iter().any(Type::is_property_instance),
        method_kind: if is_method {
            AttributeMethodKind::Method
        } else if is_descriptor && is_method_wrapper {
            AttributeMethodKind::Wrapper
        } else {
            AttributeMethodKind::Other
        },
        is_frozen_field: is_frozen && literal.is_own_dataclass_instance_field(db, name),
        qualifiers,
        variable_kind: super::variable_kind(db, env, owner, name, class_member, instance_member),
    })
}

/// Return the input type accepted by every possible descriptor or instance-storage path.
///
/// Union alternatives require the intersection of their accepted types. A non-data
/// descriptor can be shadowed by instance storage; a read-only data descriptor cannot.
/// `None` means writes are unavailable, while `Some(Unknown)` defers checks for setters
/// whose input domain cannot yet be represented.
fn descriptor_write_domain<'db>(
    db: &'db dyn Db,
    env: &ProgramEnvironment<'db>,
    descriptor: Type<'db>,
    receiver: Type<'db>,
    storage_type: Type<'db>,
) -> Option<Type<'db>> {
    let descriptor = descriptor.resolve_type_alias(db);
    if let Type::Union(union) = descriptor {
        let domains = union
            .elements(db)
            .iter()
            .map(|element| descriptor_write_domain(db, env, *element, receiver, storage_type))
            .collect::<Option<Vec<_>>>()?;
        return Some(
            IntersectionType::bounded_from_elements(db, env, domains).unwrap_or_else(Type::unknown),
        );
    }
    match descriptor_setter_domain(db, env, descriptor, receiver) {
        DescriptorSetterDomain::Known(ty) => Some(ty),
        DescriptorSetterDomain::Deferred => Some(Type::unknown()),
        DescriptorSetterDomain::Missing if descriptor.has_data_descriptor_method(db, env) => None,
        DescriptorSetterDomain::Missing => Some(storage_type),
    }
}

#[derive(Clone, Copy)]
enum ReadAccess {
    Instance,
    Class,
}

impl ReadAccess {
    const fn unavailable_message(self) -> &'static str {
        match self {
            Self::Instance => "Attribute cannot be read through an instance",
            Self::Class => "Attribute cannot be read through the class",
        }
    }
}

enum AttributeViolation<'db> {
    Read {
        source: Type<'db>,
        target: Type<'db>,
    },
    Write {
        target: Type<'db>,
        reason: Option<AttributeWriteFailure<'db>>,
    },
    Unreadable(ReadAccess),
    ReadOnly,
    Storage {
        source: super::VariableKind,
        target: super::VariableKind,
    },
}

impl AttributeViolation<'_> {
    /// Storage conflicts use the attribute rule; other property violations have a
    /// dedicated rule, including incompatible writes.
    const fn rule(&self, involves_property: bool) -> &'static LintMetadata {
        match self {
            Self::Storage { .. } => &INCOMPATIBLE_ATTRIBUTE_OVERRIDE,
            _ if involves_property => &INCOMPATIBLE_PROPERTY_OVERRIDE,
            Self::Write { .. } => &INCOMPATIBLE_MUTABLE_OVERRIDE,
            Self::Read { .. } | Self::Unreadable(_) | Self::ReadOnly => {
                &INCOMPATIBLE_ATTRIBUTE_OVERRIDE
            }
        }
    }
}

/// Find the first class in the MRO that supplies an attribute contract.
fn attribute_owner<'db>(
    db: &'db dyn Db,
    env: &ProgramEnvironment<'db>,
    class: ClassType<'db>,
    name: &str,
) -> Option<ClassType<'db>> {
    class
        .iter_mro(db)
        .filter_map(ClassBase::into_class)
        .find(|base| {
            !base.own_class_member(db, env, None, name).is_undefined()
                || !base.own_instance_member(db, env, name).is_undefined()
        })
}

/// Whether any base that supplies this declaration permits an instance write.
/// Probe with an unspecified value because a descriptor can accept a different type
/// than it returns on reads.
fn permits_instance_write<'db>(
    db: &'db dyn Db,
    env: &ProgramEnvironment<'db>,
    class: ClassType<'db>,
    owner: ClassType<'db>,
    name: &str,
) -> bool {
    let writable = |base| {
        Type::instance(db, env, base).is_attribute_writable_with(db, env, name, Type::unknown())
    };
    // An intermediate base can add an instance dictionary without redeclaring the attribute.
    writable(owner)
        || class
            .iter_mro(db)
            .skip(1)
            .filter_map(ClassBase::into_class)
            .take_while(|base| *base != owner)
            .any(|base| attribute_owner(db, env, base, name) == Some(owner) && writable(base))
}

/// Find the first read or write that the overriding contract fails to preserve.
///
/// Both contracts are bound to the subclass receiver. The base instance determines
/// which writes the overriding attribute must support.
/// Read types are covariant and write types are contravariant.
fn attribute_violation<'db>(
    db: &'db dyn Db,
    env: &ProgramEnvironment<'db>,
    class: ClassType<'db>,
    target_owner: ClassType<'db>,
    name: &str,
    source: &AttributeContract<'db>,
    target: &AttributeContract<'db>,
) -> Option<AttributeViolation<'db>> {
    let receiver = Type::instance(db, env, class);
    // Django encourages a pattern where nested `Meta` classes are used for model configuration
    // that would lead to invalid override errors. We suppress errors for that exact pattern.
    if name == "Meta"
        && receiver
            .nominal_class(db, env)
            .and_then(|class| class.static_class_literal(db))
            .is_some_and(|class| django::is_model(db, class))
    {
        return None;
    }
    let source_is_method = source.method_kind == AttributeMethodKind::Method;
    let target_is_method = target.method_kind == AttributeMethodKind::Method;
    if source_is_method && target_is_method || target.qualifiers.contains(TypeQualifiers::FINAL) {
        return None;
    }
    let target_receiver = Type::instance(db, env, target_owner);
    if let (Some(source_kind), Some(target_kind)) = (source.variable_kind, target.variable_kind)
        && !source_kind.can_override(target_kind, target_receiver.is_protocol_instance())
        && (target_kind == super::VariableKind::Class
            || target.write.is_some_and(|write| !write.is_never())
                && permits_instance_write(db, env, class, target_owner, name))
    {
        return Some(AttributeViolation::Storage {
            source: source_kind,
            target: target_kind,
        });
    }
    if !target.has_type_contract || !source.has_type_contract && source.instance_read.is_none() {
        return None;
    }
    for access in [ReadAccess::Instance, ReadAccess::Class] {
        let (source, target) = match access {
            ReadAccess::Instance => (source.instance_read, target.instance_read),
            ReadAccess::Class if source.qualifiers.contains(TypeQualifiers::CLASS_VAR) => {
                (source.class_read, target.class_read)
            }
            ReadAccess::Class => continue,
        };
        let Some(target) = target else { continue };
        let Some(source) = source else {
            return Some(AttributeViolation::Unreadable(access));
        };
        if !source.is_assignable_to(db, env, target) {
            return Some(AttributeViolation::Read { source, target });
        }
    }
    // An inferred default does not restrict later writes to its narrow inferred type.
    if !source.has_type_contract {
        return None;
    }
    if target.method_kind != AttributeMethodKind::Other {
        // ty allows methods to be shadowed with instance attributes. For example, it allows
        // `def method(self) -> object` on `Base` to be shadowed via `base.method = lambda: 1`
        // (where `base: Base` could also be an instance of a subclass of `Base`).
        //
        // We also allow overrides where the return type is covariantly narrowed because
        // that's what users expect. We skip the write check to preserve that behavior.
        //
        // These two rules are unsound together. The assignment above is valid through a
        // `Base` reference, but it would break a subclass with a return type of `str`.
        return None;
    }
    // Nested class declarations also constrain class access. A property returning a compatible
    // value on instances does not necessarily preserve the class-side operation.
    let class_read = |instance: Type<'db>| {
        instance
            .to_meta_type(db, env)
            .member(db, env, name)
            .ignore_possibly_undefined()
            .map(|ty| ty.promote_class_literals(db, env))
    };
    if target.qualifiers.contains(TypeQualifiers::NESTED_CLASS)
        && let Some(source) = class_read(receiver)
        && let Some(target) = class_read(target_receiver)
        && !source.is_assignable_to(db, env, target)
    {
        return Some(AttributeViolation::Read { source, target });
    }
    let write = target.write?;
    // A neutral dataclass-transform base explicitly permits frozen subclasses. Its
    // fields can become read-only there, even though writes to the base are allowed.
    // Preserve this permission when that frozen field is inherited by another subclass.
    if !target.is_property
        && target_owner
            .static_class_literal(db)
            .is_some_and(|literal| literal.is_neutral_dataclass(db))
        && source.is_frozen_field
    {
        return None;
    }
    let receiver = if target.qualifiers.contains(TypeQualifiers::CLASS_VAR) {
        receiver.to_meta_type(db, env)
    } else {
        receiver
    };
    let target_receiver = if target.qualifiers.contains(TypeQualifiers::CLASS_VAR) {
        target_receiver.to_meta_type(db, env)
    } else {
        target_receiver
    };
    let receiver_writable =
        source.write.is_some() && receiver.is_attribute_writable_with(db, env, name, write);
    if !source
        .write
        .is_some_and(|source_write| write.is_assignable_to(db, env, source_write))
        || !receiver_writable
    {
        // Do not require a write that the superclass itself cannot perform, for example
        // when a descriptor or custom `__setattr__` rejects the declared value type.
        if !target_receiver.is_attribute_writable_with(db, env, name, write) {
            return None;
        }
        return Some(if source.write.is_none() {
            AttributeViolation::ReadOnly
        } else {
            AttributeViolation::Write {
                target: write,
                reason: if receiver_writable {
                    None
                } else {
                    attribute_write_requirement(db, env, receiver, name, None)
                        .failure_reason(db, env, name)
                },
            }
        });
    }
    None
}

/// Select the checker from the members' access semantics before applying diagnostic settings.
pub(super) enum OverrideCheck<'db> {
    /// Compare an overriding method with an inherited callable's signature.
    Callable,
    /// Attribute checking is complete. `None` includes compatible pairs and conflicts
    /// already present in a base class.
    Attribute(Option<AttributeOverrideViolation<'db>>),
    /// At least one member has no attribute contract that we can check.
    Unavailable,
}

pub(super) struct AttributeOverrideViolation<'db> {
    violation: AttributeViolation<'db>,
    involves_property: bool,
}

impl<'db> AttributeOverrideViolation<'db> {
    pub(super) fn rule(&self) -> &'static LintMetadata {
        self.violation.rule(self.involves_property)
    }

    pub(super) fn report(
        &self,
        context: &InferContext<'db, '_>,
        superclass: ClassType<'db>,
        name: &Name,
        definition: Definition<'db>,
        superclass_definition: Option<Definition<'db>>,
    ) {
        let db = context.db();
        let env = &context.program_environment();
        let rule = self.rule();
        let Some(builder) = context.report_lint(rule, definition.focus_range(db, context.module()))
        else {
            return;
        };
        let mut diagnostic =
            builder.into_diagnostic(format_args!("Invalid override of attribute `{name}`"));
        match self.violation {
            AttributeViolation::Read { source, target } => {
                if self.involves_property {
                    diagnostic.set_primary_annotation_message(format_args!(
                        "Read type `{}` is not assignable to inherited read type `{}`",
                        source.display(db, env),
                        target.display(db, env),
                    ));
                } else {
                    diagnostic.set_primary_annotation_message(format_args!(
                        "Type `{}` is not assignable to inherited type `{}`",
                        source.display(db, env),
                        target.display(db, env),
                    ));
                }
            }
            AttributeViolation::Write { target, reason } => {
                diagnostic.set_primary_annotation_message(format_args!(
                    "Override does not accept writes of type `{}`",
                    target.display(db, env),
                ));
                match reason {
                    Some(AttributeWriteFailure::MissingSlot) => {
                        diagnostic.info(format_args!(
                            "Attribute `{name}` is not included in `__slots__`, and the class has no instance dictionary",
                        ));
                    }
                    Some(AttributeWriteFailure::SetAttr {
                        definition,
                        missing_slot,
                    }) => {
                        if missing_slot {
                            diagnostic.info(format_args!(
                                "Attribute `{name}` is missing from `__slots__` and the class has no \
                                 instance dictionary, so this override relies on `__setattr__` \
                                 accepting writes",
                            ));
                        } else {
                            diagnostic.info(format_args!(
                                "Writes to attribute `{name}` are handled by `__setattr__`",
                            ));
                        }
                        if let Some(definition) = definition {
                            let module = parsed_module(db, definition.python_file(db)).load(db);
                            diagnostic.annotate(
                                Annotation::secondary(Span::from(
                                    definition.focus_range(db, &module),
                                ))
                                .message(format_args!(
                                    "This `__setattr__` does not accept writes of type `{}`",
                                    target.display(db, env),
                                )),
                            );
                        }
                    }
                    None => {}
                }
            }
            AttributeViolation::Unreadable(access) => {
                diagnostic.set_primary_annotation_message(access.unavailable_message());
            }
            AttributeViolation::ReadOnly => diagnostic.set_primary_annotation_message(
                "Read-only attribute overrides a writable attribute",
            ),
            AttributeViolation::Storage { source, target } => diagnostic
                .set_primary_annotation_message(format_args!(
                    "{} cannot override {} `{}.{name}`",
                    source.description(),
                    target.description(),
                    superclass.name(db),
                )),
        }
        if let Some(base_definition) = superclass_definition
            && base_definition.file(db) == context.file()
        {
            diagnostic.annotate(
                Annotation::secondary(
                    context.span(base_definition.focus_range(db, context.module())),
                )
                .message(format_args!(
                    "`{}.{name}` declared here",
                    superclass.name(db)
                )),
            );
        }
    }
}

/// Classify an override and check attribute compatibility without emitting diagnostics.
///
/// Declared attributes compare the values exposed after descriptor access. An
/// inferred callable default has no declared attribute contract, but an overriding
/// method must still preserve its call signature. Methods replacing final callable
/// attributes also retain signature checking, independently of finality diagnostics.
/// Diagnostic settings do not affect which check applies.
pub(super) fn check_override<'db>(
    db: &'db dyn Db,
    env: &ProgramEnvironment<'db>,
    class: ClassType<'db>,
    superclass: ClassType<'db>,
    inherited_owner: Option<ClassType<'db>>,
    name: &Name,
    definition: Definition<'db>,
) -> OverrideCheck<'db> {
    // Classify methods before constructing attribute contracts: some members, such as
    // `object.__hash__`, have method signatures but no general attribute contract.
    // Receiver annotations still describe instance storage even if a method with
    // the same name exists in the class body.
    if definition.place(db).is_symbol()
        && [class, superclass].into_iter().all(|owner| {
            owner
                .own_class_member(db, env, None, name)
                .inner
                .place
                .ignore_possibly_undefined()
                .is_some_and(|ty| is_method_type(db, ty))
        })
    {
        return OverrideCheck::Callable;
    }
    let receiver = Type::instance(db, env, class);
    let source_kind = if definition.place(db).is_member() {
        AttributeContractKind::Receiver
    } else {
        AttributeContractKind::ClassBody
    };
    // An unannotated class default retains its inherited class-body annotation. Compare
    // it with the same contracts on the bases, rather than rechecking receiver declarations.
    let inherited_kind = if matches!(
        definition.kind(db),
        DefinitionKind::Assignment(_) | DefinitionKind::AugmentedAssignment(_)
    ) {
        AttributeContractKind::ClassBody
    } else {
        AttributeContractKind::Inherited
    };
    let Some(source) = attribute_contract(db, env, class, receiver, name, source_kind) else {
        return OverrideCheck::Unavailable;
    };
    let Some(target) = attribute_contract(db, env, superclass, receiver, name, inherited_kind)
    else {
        return OverrideCheck::Unavailable;
    };
    // Inferred callable defaults have no declared type contract, and final attributes
    // are exempt from attribute compatibility checks. An overriding method must still
    // preserve their call signature.
    if source.method_kind == AttributeMethodKind::Method
        && (!target.has_type_contract || target.qualifiers.contains(TypeQualifiers::FINAL))
        && target
            .instance_read
            .is_some_and(|read| read.try_upcast_to_callable(db, env).is_some())
    {
        return OverrideCheck::Callable;
    }
    let Some(violation) = attribute_violation(db, env, class, superclass, name, &source, &target)
    else {
        return OverrideCheck::Attribute(None);
    };
    // Suppress only conflicts already present with the parent's own specialization of
    // this ancestor. An unrelated base, or a newly incompatible specialization in the
    // child, must still be checked.
    if let Some(parent) = inherited_owner
        && parent != superclass
    {
        let parent_receiver = Type::instance(db, env, parent);
        if let Some(parent_source) =
            attribute_contract(db, env, parent, parent_receiver, name, inherited_kind)
            && parent
                .iter_mro(db)
                .skip(1)
                .filter_map(ClassBase::into_class)
                .chain(parent.iter_explicit_ancestors(db, env).skip(1))
                .filter(|ancestor| ancestor.class_literal(db) == superclass.class_literal(db))
                .any(|ancestor| {
                    attribute_contract(db, env, ancestor, parent_receiver, name, inherited_kind)
                        .is_some_and(|parent_target| {
                            attribute_violation(
                                db,
                                env,
                                parent,
                                ancestor,
                                name,
                                &parent_source,
                                &parent_target,
                            )
                            .is_some()
                        })
                })
        {
            return OverrideCheck::Attribute(None);
        }
    }
    if already_inherited(db, env, class, superclass, name, &source, inherited_kind) {
        return OverrideCheck::Attribute(None);
    }
    OverrideCheck::Attribute(Some(AttributeOverrideViolation {
        violation,
        involves_property: source.is_property || target.is_property,
    }))
}

/// Check receiver annotations that introduce declarations outside the class body.
///
/// Only explicit receiver annotations introduce a new contract; ordinary assignments
/// use the inherited one. Check base names before inferring the receiver declarations
/// to avoid evaluating unrelated method bodies. Class-body declarations are handled
/// by the class-member pass, but slots and unannotated defaults do not replace a
/// receiver declaration.
///
/// ```python
/// class Base:
///     value: int
///
/// class Child(Base):
///     def __init__(self) -> None:
///         self.value: str = ""  # Declares an incompatible override of Base.value.
/// ```
pub(super) fn check_instance_overrides<'db>(
    context: &InferContext<'db, '_>,
    class: ClassType<'db>,
    bases: &[ClassBase<'db>],
) {
    let db = context.db();
    let env = &context.program_environment();
    let Some(literal) = class.static_class_literal(db) else {
        return;
    };
    for name in super::declared_instance_attribute_names(db, literal.body_scope(db)) {
        // Ordinary assignments introduce no override contract. Do not infer their method
        // bodies just to discard the inferred type; a lazy cache can depend on its own reads.
        if is_mangled_private(name) || name == "__hash__" {
            continue;
        }
        // Avoid inferring method bodies for names that do not override anything. Ordinary
        // assignments in a base do not replace the inherited declaration's owner.
        let Some(inherited_owner) =
            bases
                .iter()
                .filter_map(|base| base.into_class())
                .find(|base| {
                    !base.own_class_member(db, env, None, name).is_undefined()
                        || matches!(
                            base.own_instance_member(db, env, name).inner.place,
                            Place::Defined(DefinedPlace {
                                origin: TypeOrigin::Declared,
                                ..
                            })
                        )
                })
        else {
            continue;
        };
        let Place::Defined(place) = class.own_instance_member(db, env, name).inner.place else {
            continue;
        };
        if place.origin != TypeOrigin::Declared {
            continue;
        }
        let Some(definition) = place.provenance.definition() else {
            continue;
        };
        if definition.place(db).is_symbol() {
            // `own_instance_member` can return a class-body declaration, which the
            // class-member pass has already checked.
            continue;
        }
        for base in bases.iter().filter_map(|base| base.into_class()) {
            let base_member = base.own_instance_member(db, env, name).inner;
            let base_definition = match base_member.place {
                Place::Defined(place) => place.provenance.definition(),
                Place::Undefined => None,
            }
            .or_else(
                || match base.own_class_member(db, env, None, name).inner.place {
                    Place::Defined(place) => place.provenance.definition(),
                    Place::Undefined => None,
                },
            );
            if let OverrideCheck::Attribute(Some(violation)) = check_override(
                db,
                env,
                class,
                base,
                Some(inherited_owner),
                name,
                definition,
            ) {
                violation.report(context, base, name, definition, base_definition);
                if context.is_lint_enabled(violation.rule()) {
                    break;
                }
            }
        }
    }
}

/// Whether a parent already contains the same incompatible attribute contract.
///
/// Inspect every parent hierarchy, since the conflicting parent need not be first in
/// the child's MRO. Match the selected read/write contract in the child's context, then
/// recheck the conflict with the parent's own specializations. A parent that satisfies
/// `Base[Any]` cannot suppress a conflict with a newly inherited `Base[int]`.
fn already_inherited<'db>(
    db: &'db dyn Db,
    env: &ProgramEnvironment<'db>,
    class: ClassType<'db>,
    target_owner: ClassType<'db>,
    name: &Name,
    source: &AttributeContract<'db>,
    kind: AttributeContractKind,
) -> bool {
    let child_receiver = Type::instance(db, env, class);
    let program = env.program(db);
    let target = target_owner.class_literal(db);
    class
        .iter_mro(db)
        .skip(1)
        .filter_map(ClassBase::into_class)
        .any(|parent| {
            let Some(owner) =
                conflicting_parent_member(db, program, parent, target, name.clone(), kind)
            else {
                return false;
            };
            let Some(inherited) = attribute_contract(db, env, owner, child_receiver, name, kind)
            else {
                return false;
            };
            inherited.instance_read == source.instance_read
                && inherited.class_read == source.class_read
                && inherited.write == source.write
                && inherited.has_type_contract == source.has_type_contract
                && inherited.variable_kind == source.variable_kind
                && inherited.is_frozen_field == source.is_frozen_field
                && inherited.qualifiers == source.qualifiers
        })
}

/// Return the owner of the parent's selected attribute if that declaration already violates
/// a specialization of `target`. These comparisons bind to the parent, so every child can
/// reuse them. The caller still checks how the selected declaration binds to its receiver.
#[allow(
    clippy::needless_pass_by_value,
    reason = "Salsa requires owned query keys, and lint expectations cannot observe diagnostics from the generated function"
)]
#[salsa::tracked(returns(copy), cycle_initial=|_, _, _, _, _, _, _, _| None, heap_size=ruff_memory_usage::heap_size)]
fn conflicting_parent_member<'db>(
    db: &'db dyn Db,
    program: Program<'db>,
    parent: ClassType<'db>,
    target: ClassLiteral<'db>,
    name: Name,
    kind: AttributeContractKind,
) -> Option<ClassType<'db>> {
    let env = ProgramEnvironment::from_program(program);
    let mut ancestors = parent
        .iter_mro(db)
        .skip(1)
        .filter_map(ClassBase::into_class)
        .chain(parent.iter_explicit_ancestors(db, &env).skip(1))
        .filter(|ancestor| ancestor.class_literal(db) == target)
        .peekable();
    ancestors.peek()?;
    let owner = attribute_owner(db, &env, parent, &name)?;
    let receiver = Type::instance(db, &env, parent);
    let Some(source) = attribute_contract(db, &env, owner, receiver, &name, kind) else {
        return None;
    };
    ancestors
        .any(|ancestor| {
            let Some(target) = attribute_contract(db, &env, ancestor, receiver, &name, kind) else {
                return false;
            };
            attribute_violation(db, &env, parent, ancestor, &name, &source, &target).is_some()
        })
        .then_some(owner)
}

/// Look up the declaration shared by subclasses that inherit the same name from `owner`.
/// Descriptor access and `Self` still need to be bound to each subclass separately.
#[allow(
    clippy::needless_pass_by_value,
    reason = "Salsa requires owned query keys, and lint expectations cannot observe diagnostics from the generated function"
)]
#[salsa::tracked(returns(clone), cycle_initial=|_, _, _, _, _, _| None, heap_size=ruff_memory_usage::heap_size)]
fn cached_inherited_attribute<'db>(
    db: &'db dyn Db,
    program: Program<'db>,
    owner: ClassLiteral<'db>,
    name: Name,
) -> Option<UnboundAttribute<'db>> {
    let env = ProgramEnvironment::from_program(program);
    lookup_inherited_attribute(db, &env, ClassType::NonGeneric(owner), &name)
}

fn lookup_inherited_attribute<'db>(
    db: &'db dyn Db,
    env: &ProgramEnvironment<'db>,
    owner: ClassType<'db>,
    name: &Name,
) -> Option<UnboundAttribute<'db>> {
    unbound_attribute_contract(db, env, owner, name, AttributeContractKind::Inherited)
}

/// Check the selected attribute against every inherited declaration of that name.
///
/// Explicit overrides are checked separately. All inherited generic specializations remain
/// target contracts, and conflicts already present in a parent hierarchy are suppressed.
///
/// ```python
/// class Integer:
///     value: int
///
/// class String:
///     value: str
///
/// class Combined(Integer, String): ...  # Integer.value cannot satisfy String.value.
/// ```
pub(super) fn check_inherited_conflict<'db>(
    context: &InferContext<'db, '_>,
    class: StaticClassLiteral<'db>,
    class_type: ClassType<'db>,
    owner: ClassType<'db>,
    contracts: impl Iterator<Item = ClassType<'db>>,
    name: &Name,
) {
    let db = context.db();
    let env = &context.program_environment();
    let receiver = Type::instance(db, env, class_type);
    let kind = AttributeContractKind::Inherited;
    // Most inherited names occur on just one base. Only look up the selected declaration
    // once we know another base supplies a contract for the same name.
    let inherited_attribute = |owner| match owner {
        ClassType::NonGeneric(literal) => {
            cached_inherited_attribute(db, env.program(db), literal, name.clone())
        }
        // Each subclass can specialize the same base differently. Caching even misses
        // would retain an entry per subclass for every shared name.
        ClassType::Generic(_) => lookup_inherited_attribute(db, env, owner, name),
    };
    let declaration = LazyCell::new(|| inherited_attribute(owner));
    let source = OnceCell::new();
    for target_owner in contracts {
        let Some(target) = inherited_attribute(target_owner) else {
            continue;
        };
        let Some(declaration) = &*declaration else {
            return;
        };
        // `attribute_violation` accepts two methods regardless of their read and write types,
        // so we can skip binding them to the subclass.
        if declaration.is_method && target.is_method {
            continue;
        }
        // This owner is itself a parent of the child. If its own selected declaration already
        // conflicts with the target, `already_inherited` would match this same declaration
        // bound to the child. No comparison on this receiver can introduce a new error.
        if conflicting_parent_member(
            db,
            env.program(db),
            owner,
            target_owner.class_literal(db),
            name.clone(),
            kind,
        ) == Some(owner)
        {
            continue;
        }
        let Some(target) = bind_attribute(db, env, target_owner, receiver, name, &target) else {
            continue;
        };
        let Some(source) =
            source.get_or_init(|| bind_attribute(db, env, owner, receiver, name, declaration))
        else {
            return;
        };
        let Some(violation) =
            attribute_violation(db, env, class_type, target_owner, name, source, &target)
        else {
            continue;
        };
        if pydantic::merges_inherited_attribute(db, env, class, name, [owner, target_owner]) {
            continue;
        }
        if already_inherited(db, env, class_type, target_owner, name, source, kind) {
            continue;
        }
        let rule = violation.rule(source.is_property || target.is_property);
        let Some(builder) = context.report_lint(rule, class.header_range(db)) else {
            continue;
        };
        let mut diagnostic =
            builder.into_diagnostic(format_args!("Incompatible inherited attribute `{name}`"));
        diagnostic.set_primary_annotation_message(format_args!(
            "`{}.{name}` is incompatible with `{}.{name}`",
            owner.name(db),
            target_owner.name(db),
        ));
        match violation {
            AttributeViolation::Read { source, target } => diagnostic.info(format_args!(
                "Type `{}` is not assignable to inherited type `{}`",
                source.display(db, env),
                target.display(db, env),
            )),
            AttributeViolation::Write { target, .. } => diagnostic.info(format_args!(
                "Inherited attribute does not accept writes of type `{}`",
                target.display(db, env),
            )),
            AttributeViolation::Unreadable(access) => {
                diagnostic.info(access.unavailable_message());
            }
            AttributeViolation::ReadOnly => {
                diagnostic.info("Inherited read-only attribute replaces a writable attribute");
            }
            AttributeViolation::Storage { source, target } => {
                diagnostic.info(format_args!(
                    "{} cannot replace {}",
                    source.description(),
                    target.description(),
                ));
            }
        }
        for owner in [owner, target_owner] {
            let Some(literal) = owner.static_class_literal(db) else {
                continue;
            };
            let definition = place_table(db, literal.body_scope(db))
                .symbol_id(name)
                .and_then(|id| super::symbol_definition(db, literal.body_scope(db), id))
                .or_else(
                    || match owner.own_instance_member(db, env, name).inner.place {
                        Place::Defined(place) => place.provenance.definition(),
                        Place::Undefined => None,
                    },
                );
            if let Some(definition) = definition
                && definition.file(db) == context.file()
            {
                diagnostic.annotate(
                    Annotation::secondary(
                        context.span(definition.focus_range(db, context.module())),
                    )
                    .message(format_args!("`{}.{name}` declared here", owner.name(db))),
                );
            }
        }
        break;
    }
}
