//! Attribute-write resolution shared by assignment inference, protocol compatibility, and variance.
//!
//! This module resolves the Python lookup semantics for `object.attribute = value` into an
//! [`AttributeWriteRequirement`]. The requirement retains alternatives such as union elements,
//! descriptors, instance fallbacks, and `__setattr__` instead of deciding whether a particular
//! value type is valid. Assignment inference can therefore provide contextual inference and
//! diagnostics, while protocol checking can evaluate the same lookup result using its active type
//! relation and constraint set.

use crate::Db;
use smallvec::SmallVec;
use ty_module_resolver::KnownModule;
use ty_python_core::{definition::Definition, use_def_map};

use super::call::{Binding, Bindings, CallArguments, CallDunderError, CallableBinding};
use super::callable::CallableTypeKind;
use super::class::FrozenDataclassDispatch;
use super::constraints::{ConstraintSet, IteratorConstraintsExtension, OptionConstraintsExtension};
use super::dedicated::pydantic;
use super::relation::{TypeRelation, TypeRelationChecker, TypeVarEvaluation};
use super::type_expansion::expand_elements;
use super::visitor::may_contain_typevar_matching;
use super::{
    BindingContext, ClassBase, IntersectionType, KnownClass, KnownInstanceType, MemberLookupPolicy,
    Parameter, Parameters, PropertyInstanceType, SelfBinding, Signature, Type, TypeContext,
    TypeMapping, TypeQualifiers, TypeVarBoundOrConstraints, TypeVarSet, UnionType, UpcastPolicy,
    expand_type,
};
use crate::place::{
    DefinedPlace, Definedness, Place, PlaceAndQualifiers, TypeOrigin, builtins_symbol,
    place_from_bindings,
};
use crate::{FxIndexSet, Program, ProgramEnvironment};

/// The operation required to write an attribute.
///
/// This representation is shared between real assignments and synthetic protocol
/// writes. It deliberately does not infer a value expression, emit diagnostics, or
/// decide whether assigning to a `Final` member is allowed: those decisions differ
/// between its two consumers.
pub(super) enum AttributeWriteRequirement<'db> {
    /// A write must be valid for every union element or type-variable constraint.
    All {
        object_ty: Type<'db>,
        element_tys: &'db [Type<'db>],
        receiver: Option<Type<'db>>,
    },
    /// A write to an intersection may target any positive intersection element.
    Any {
        object_ty: Type<'db>,
        intersection: IntersectionType<'db>,
        receiver: Option<Type<'db>>,
    },
    /// A value may be assigned without an attribute-specific constraint.
    Unconstrained,
    /// The attribute cannot be assigned.
    CannotAssign,
    /// A module symbol, with its type and origin when the symbol is known.
    ///
    /// `None` represents an unresolved module attribute rather than an unconstrained write.
    Module(Option<(Type<'db>, TypeOrigin)>),
    /// The effective instance-write requirement of a declared protocol member.
    ///
    /// `write` is `None` for a read-only member. Qualifiers are retained so assignment inference
    /// can distinguish `Final` and `ClassVar` diagnostics from other non-writable members.
    /// `receiver_ty` is the receiver used to resolve `write`.
    ProtocolMember {
        receiver_ty: Type<'db>,
        write: Option<ProtocolMemberWriteRequirement<'db>>,
        qualifiers: TypeQualifiers,
    },
    /// A write through an instance, resolved against its class and instance attributes.
    Instance {
        object_ty: Type<'db>,
        receiver: Option<Type<'db>>,
        member: InstanceAttributeWriteMember<'db>,
    },
    /// A write through a class object, resolved against its metaclass and class attributes.
    Class {
        object_ty: Type<'db>,
        member: ClassAttributeWriteMember<'db>,
    },
}

impl<'db> AttributeWriteRequirement<'db> {
    /// Explain a failed write that falls back to `__setattr__`.
    /// Callers must first check that the write actually fails, since a custom setter can accept it.
    pub(super) fn failure_reason(
        &self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        attribute: &str,
    ) -> Option<AttributeWriteFailure<'db>> {
        let Self::Instance {
            object_ty,
            receiver,
            member: InstanceAttributeWriteMember::SetAttr,
        } = self
        else {
            return None;
        };
        let missing_slot = object_ty
            .nominal_class(db, env)
            .and_then(|class| class.static_class_literal(db))
            .is_some_and(|(class, _)| class.lacks_instance_storage(db, attribute));
        match attribute_setattr_member(
            db,
            env,
            *object_ty,
            *receiver,
            instance_setattr_dispatch(db, env, *object_ty, attribute),
        )
        .place
        {
            Place::Defined(setattr) => Some(AttributeWriteFailure::SetAttr {
                definition: setattr.provenance.definition(),
                missing_slot,
            }),
            Place::Undefined => missing_slot.then_some(AttributeWriteFailure::MissingSlot),
        }
    }
}

/// Context for a failed write when neither a descriptor nor instance storage handles it.
#[derive(Clone, Copy)]
pub(super) enum AttributeWriteFailure<'db> {
    MissingSlot,
    SetAttr {
        definition: Option<Definition<'db>>,
        missing_slot: bool,
    },
}

/// How a writable protocol member validates an assigned value.
pub(super) enum ProtocolMemberWriteRequirement<'db> {
    /// Check the assigned value against a directly representable write type.
    AssignableTo(Type<'db>),
    /// Invoke every possible descriptor setter with the assigned value.
    ///
    /// `domain` is the precisely derived write type when that domain fits in [`Type`]. A
    /// representable domain constrains contextual inference, assignment, and protocol
    /// compatibility. Calling the original descriptor still validates the complete setter
    /// contract. `None` preserves a known write capability whose generic or set-theoretic domain
    /// cannot be represented precisely.
    Descriptor {
        descriptor_ty: Type<'db>,
        domain: Option<Type<'db>>,
    },
}

impl<'db> ProtocolMemberWriteRequirement<'db> {
    /// Which type is accepted in a write to this protocol member?
    ///
    /// Returns `None` if that type cannot be represented directly (if the protocol
    /// member is a custom descriptor whose domain cannot be represented directly).
    pub(super) fn accepted_type(&self) -> Option<Type<'db>> {
        match self {
            Self::AssignableTo(ty) => Some(*ty),
            Self::Descriptor { domain, .. } => *domain,
        }
    }
}

/// The member that governs a write through an instance.
///
/// A declared class member takes precedence over an instance fallback. A custom `__setattr__` is
/// used only when neither lookup produces a declared write target; callers separately account for
/// a terminal `__setattr__` that blocks every write.
pub(super) enum InstanceAttributeWriteMember<'db> {
    /// The resolved declaration is a `ClassVar`, which cannot be assigned through an instance.
    ClassVar,
    /// A class or MRO member governs the write.
    ///
    /// The fallback is also required when the explicit member is only possibly defined.
    Explicit {
        member: ExplicitAttributeWriteRequirement<'db>,
        fallback: Option<FallbackAttributeWriteRequirement<'db>>,
    },
    /// No class member governs the write, but an instance declaration does.
    Instance(FallbackAttributeWriteRequirement<'db>),
    /// No declared member was found, so the write is governed by `__setattr__`.
    SetAttr,
}

/// Resolve attribute-specific dispatch through inherited frozen-dataclass setters.
pub(super) fn instance_setattr_dispatch<'db>(
    db: &'db dyn Db,
    env: &ProgramEnvironment<'db>,
    object_ty: Type<'db>,
    attribute: &str,
) -> Option<FrozenDataclassDispatch<'db>> {
    object_ty
        .nominal_class(db, env)
        .and_then(|class| class.static_class_literal(db))
        .and_then(|(class, specialization)| {
            class.inherited_frozen_dataclass_dispatch(db, specialization, "__setattr__", attribute)
        })
}

/// Resolve `__setattr__` on the selected lookup alternative, preserving the original receiver
/// for `Self` while checking the method's receiver parameter against that alternative.
pub(super) fn attribute_setattr_member<'db>(
    db: &'db dyn Db,
    env: &ProgramEnvironment<'db>,
    object_ty: Type<'db>,
    receiver: Option<Type<'db>>,
    frozen_dataclass_dispatch: Option<FrozenDataclassDispatch<'db>>,
) -> PlaceAndQualifiers<'db> {
    let lookup_ty = frozen_dataclass_dispatch
        .map_or(object_ty, |dispatch| dispatch.receiver(db, env, object_ty));
    // A generated frozen setter delegates with an explicit `super().__setattr__` call.
    let policy = if matches!(lookup_ty, Type::BoundSuper(_)) {
        MemberLookupPolicy::MRO_NO_OBJECT_FALLBACK
    } else {
        MemberLookupPolicy::MRO_NO_OBJECT_FALLBACK | MemberLookupPolicy::NO_INSTANCE_FALLBACK
    };
    let member = lookup_ty.member_lookup_with_policy(db, env, "__setattr__", policy);
    let Some(receiver) = receiver else {
        return member;
    };
    let bind_receiver = |ty| match ty {
        Type::BoundMethod(method) => {
            let receiver = if method.class_method(db) {
                receiver.to_meta_type(db, env)
            } else {
                receiver
            };
            Type::BoundMethod(method.with_constrained_receiver(
                db,
                receiver,
                method.signature_receiver(db),
            ))
        }
        _ => ty,
    };
    member.map_type(|ty| match ty {
        Type::Union(union) => union.map(db, env, |ty| bind_receiver(*ty)),
        _ => bind_receiver(ty),
    })
}

/// Return the full range of a matching overload and concrete types to try within it.
/// For example, `list[T]` with `T: (int, str)` can reject both `list[int]` and `list[str]`.
/// Substituting their union alone would miss both invariant specializations.
fn setattr_value_types<'db>(
    db: &'db dyn Db,
    env: &ProgramEnvironment<'db>,
    callable: &CallableBinding<'db>,
    overload: &Binding<'db>,
    name: Type<'db>,
) -> Option<(Type<'db>, SmallVec<[Type<'db>; 1]>)> {
    let argument = |index| {
        let ty = overload.declared_argument_type(callable, index)?;
        Some(match callable.typing_self_type(db) {
            Some(receiver) => ty.bind_self_typevars(db, env, receiver),
            None => ty,
        })
    };
    let mut values = SmallVec::new();
    let value = argument(1)?;
    let name_parameter = argument(0);
    let mut add = |specialization| {
        if name_parameter.is_none_or(|ty| {
            name.is_assignable_to(
                db,
                env,
                ty.apply_optional_specialization(db, specialization),
            )
        }) {
            values.push(value.apply_optional_specialization(db, specialization));
        }
    };
    let domain = if let Some(context) = overload.signature.generic_context {
        let types: Vec<_> = context
            .variables(db)
            .map(|var| var.require_bound_or_constraints(db, env).as_type(db, env))
            .collect();
        let expanded = expand_elements(db, env, types.iter().copied());
        for types in std::iter::once(types).chain(expanded.into_iter().flatten()) {
            add(Some(
                context.specialize_recursive(db, types.into_iter().map(Some)),
            ));
        }
        // Earlier generic overloads can also accept other specializations.
        value.apply_specialization(db, context.unknown_specialization(db, None))
    } else {
        add(None);
        value
    };
    (!values.is_empty()).then_some((domain, values))
}

/// A setter overload can itself require the protocol whose writes we are checking.
/// A circular call cannot establish that a narrower write is rejected.
#[salsa::tracked(
    returns(copy),
    cycle_result=|_, _, _, _, _, _| false,
    heap_size=ruff_memory_usage::heap_size
)]
fn rejects_setattr_call<'db>(
    db: &'db dyn Db,
    program: Program<'db>,
    setter: Type<'db>,
    name: Type<'db>,
    value: Type<'db>,
) -> bool {
    let env = &ProgramEnvironment::from_program(program);
    setter
        .try_call(db, env, &CallArguments::positional([name, value]))
        .is_ok_and(|bindings| bindings.has_non_returning_case(db, env))
}

/// Whether any selected setter call blocks the write by returning `Never`.
pub(super) fn setattr_returns_never<'db>(
    db: &'db dyn Db,
    env: &ProgramEnvironment<'db>,
    result: &Result<Bindings<'db>, CallDunderError<'db>>,
) -> bool {
    match result {
        Ok(bindings) => bindings.has_non_returning_case(db, env),
        Err(CallDunderError::PossiblyUnbound { bindings, .. }) => {
            bindings.has_non_returning_case(db, env)
        }
        Err(error) => error
            .fallback_return_type(db, env)
            .resolve_type_alias(db)
            .is_never(),
    }
}

/// Some generated setters determine writability independently of their signature.
/// Otherwise, the caller must check whether the selected setter returns `Never`.
pub(super) fn instance_attribute_write_override<'db>(
    db: &'db dyn Db,
    env: &ProgramEnvironment<'db>,
    object_ty: Type<'db>,
    member: &InstanceAttributeWriteMember<'_>,
    attribute: &str,
    frozen_dataclass_dispatch: Option<FrozenDataclassDispatch<'db>>,
) -> Option<bool> {
    match pydantic::setattr_behavior(db, env, object_ty, attribute) {
        Some(pydantic::SetAttrBehavior::Frozen) => Some(
            matches!(member, InstanceAttributeWriteMember::Explicit { .. })
                && pydantic::is_private_attribute(attribute),
        ),
        Some(pydantic::SetAttrBehavior::NonFrozen) => Some(true),
        Some(pydantic::SetAttrBehavior::CustomSetAttr) | None => matches!(
            frozen_dataclass_dispatch,
            Some(FrozenDataclassDispatch::FrozenField)
        )
        .then_some(false),
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum SetAttrRole {
    /// The setter must accept the write.
    Fallback,
    /// A declaration supplies the write type. Only a non-returning setter can veto it.
    DeclaredMember,
}

/// The member that governs a write through a class object.
///
/// A data descriptor on the metaclass takes precedence over the class object's own attributes,
/// which in turn take precedence over definitely non-data metaclass members. If the metaclass
/// member is absent, possibly undefined, or could be a non-data descriptor, the class object's own
/// attributes form the fallback.
pub(super) enum ClassAttributeWriteMember<'db> {
    /// A metaclass member governs the write, optionally alongside a class-attribute fallback.
    Explicit {
        member: ExplicitAttributeWriteRequirement<'db>,
        fallback: Option<FallbackAttributeWriteRequirement<'db>>,
    },
    /// No metaclass member governs the write, but a class attribute does.
    ClassAttribute(FallbackAttributeWriteRequirement<'db>),
    /// Neither lookup found a writable declaration.
    ///
    /// `has_instance_attribute` distinguishes assigning an instance-only declaration through the
    /// class from assigning a wholly unknown attribute.
    Unresolved { has_instance_attribute: bool },
}

/// How an explicitly resolved member accepts a write.
pub(super) enum ExplicitAttributeWriteRequirement<'db> {
    /// Invoke a concrete descriptor's `__set__` method.
    Descriptor {
        descriptor_ty: Type<'db>,
        receiver_ty: Type<'db>,
        qualifiers: TypeQualifiers,
    },
    /// Check the assigned value directly against the member's effective write type.
    AssignableTo {
        ty: Type<'db>,
        origin: TypeOrigin,
        qualifiers: TypeQualifiers,
    },
}

impl ExplicitAttributeWriteRequirement<'_> {
    pub(super) fn qualifiers(&self) -> TypeQualifiers {
        match self {
            Self::Descriptor { qualifiers, .. } | Self::AssignableTo { qualifiers, .. } => {
                *qualifiers
            }
        }
    }
}

/// A receiver-level write target that can govern the write instead of the type member.
pub(super) enum FallbackAttributeWriteRequirement<'db> {
    /// Check the value against `ty`, retaining whether the declaration may be absent at runtime.
    AssignableTo {
        ty: Type<'db>,
        origin: TypeOrigin,
        qualifiers: TypeQualifiers,
        possibly_missing: bool,
    },
    /// The fallback may exist, but lookup did not produce a usable write type.
    PossiblyMissing,
}

/// The members that can govern an attribute write.
///
/// For a class-object receiver, the type member is found on the metaclass while the receiver member
/// is found on the class's own MRO:
///
/// ```python
/// class Descriptor:
///     def __set__(self, instance: object, value: object) -> None: ...
///
/// class Meta(type):
///     data = Descriptor()  # Type member: Meta.data
///     plain = object()  # Type member: Meta.plain
///
/// class C(metaclass=Meta):
///     data: int  # Receiver member: C.data
///     plain: int  # Receiver member: C.plain
///
/// C.data = 1
/// C.plain = 1
/// ```
pub(super) enum AssignmentAttributeMembers<'db> {
    /// The type member governs the write, as `Meta.data` does above because it is a data descriptor.
    /// If the type member may be missing or may be a non-data descriptor, the corresponding
    /// receiver member (`C.data`) is retained as `receiver_fallback`.
    TypeMember {
        member: PlaceAndQualifiers<'db>,
        receiver_fallback: Option<PlaceAndQualifiers<'db>>,
    },
    /// The receiver member governs the write, as `C.plain` does above because `Meta.plain` is
    /// definitely not a data descriptor.
    ReceiverMember(PlaceAndQualifiers<'db>),
}

impl<'db> AssignmentAttributeMembers<'db> {
    /// Return the member whose descriptor protocol applies to the receiver, if any.
    pub(super) fn type_member(self) -> Option<PlaceAndQualifiers<'db>> {
        match self {
            Self::TypeMember { member, .. } => Some(member),
            Self::ReceiverMember(_) => None,
        }
    }

    pub(super) fn receiver_member(&self) -> Option<&PlaceAndQualifiers<'db>> {
        match self {
            Self::ReceiverMember(member) => Some(member),
            Self::TypeMember {
                receiver_fallback, ..
            } => receiver_fallback.as_ref(),
        }
    }

    /// Iterate over every member that can govern the write at runtime.
    pub(super) fn effective_members(self) -> impl Iterator<Item = PlaceAndQualifiers<'db>> {
        let receiver_member = self.receiver_member().copied();
        [self.type_member(), receiver_member].into_iter().flatten()
    }
}

/// Resolve the receiver-level requirements for writing `object_ty.attribute`.
///
/// This expands aliases, preserves the all-arms rule for unions and the any-positive-arm rule for
/// intersections, and dispatches instance and class-object writes to their respective lookup
/// paths. It does not compare the assigned value with the resulting types.
///
/// When expanding a type variable's bounds or constraints, `receiver` retains the original type
/// variable for `Self` binding while `object_ty` selects the lookup alternative.
pub(super) fn attribute_write_requirement<'db>(
    db: &'db dyn Db,
    env: &ProgramEnvironment<'db>,
    object_ty: Type<'db>,
    attribute: &str,
    receiver: Option<Type<'db>>,
) -> AttributeWriteRequirement<'db> {
    match object_ty {
        Type::RecursiveVar(_) => {
            unreachable!("semantic operation on an unbound recursive variable")
        }
        Type::Union(union) => AttributeWriteRequirement::All {
            object_ty: receiver.unwrap_or(object_ty),
            element_tys: union.elements(db),
            receiver,
        },

        Type::Intersection(intersection) => {
            // TODO: Handle negative intersection elements.
            AttributeWriteRequirement::Any {
                object_ty: receiver.unwrap_or(object_ty),
                intersection,
                receiver,
            }
        }

        Type::EnumComplement(complement) => attribute_write_requirement(
            db,
            env,
            complement.remaining_literal_union(db, env),
            attribute,
            receiver,
        ),

        Type::TypeAlias(alias) => {
            attribute_write_requirement(db, env, alias.value_type(db), attribute, receiver)
        }
        Type::Recursive(recursive) => recursive
            .unfold(db, env)
            .map(|unfolded| attribute_write_requirement(db, env, unfolded, attribute, receiver))
            .unwrap_or(AttributeWriteRequirement::Unconstrained),

        Type::TypeVar(typevar) => {
            // Normal member lookup combines raw member types. Resolve each receiver separately
            // so writable instance storage is not mistaken for a descriptor alternative.
            match typevar.typevar(db).bound_or_constraints(db, env) {
                Some(TypeVarBoundOrConstraints::UpperBound(bound)) if bound != object_ty => {
                    attribute_write_requirement(
                        db,
                        env,
                        bound,
                        attribute,
                        Some(receiver.unwrap_or(object_ty)),
                    )
                }
                Some(TypeVarBoundOrConstraints::Constraints(constraints)) => {
                    AttributeWriteRequirement::All {
                        object_ty,
                        element_tys: constraints.elements(db),
                        receiver: Some(receiver.unwrap_or(object_ty)),
                    }
                }
                _ => member_attribute_write_requirement(db, env, object_ty, attribute, receiver),
            }
        }

        Type::NominalInstance(instance) if instance.has_known_class(db, KnownClass::Super) => {
            AttributeWriteRequirement::CannotAssign
        }
        Type::BoundSuper(_) => AttributeWriteRequirement::CannotAssign,

        Type::Dynamic(..) | Type::Divergent(_) | Type::Never => {
            AttributeWriteRequirement::Unconstrained
        }

        Type::ProtocolInstance(protocol) => protocol
            .interface(db)
            .instance_write_requirement(db, env, receiver.unwrap_or(object_ty), attribute)
            .map_or_else(
                || member_attribute_write_requirement(db, env, object_ty, attribute, receiver),
                |(write, qualifiers)| {
                    // `Final` permits initialization by its owner. Retain the declaration so
                    // normal assignment validation can distinguish that from a later write.
                    if qualifiers.contains(TypeQualifiers::FINAL) {
                        return member_attribute_write_requirement(
                            db, env, object_ty, attribute, receiver,
                        );
                    }
                    // An attribute annotation's definition need not be the definition that owns
                    // its `Self`. Retain the protocol's MRO when the original receiver is a type
                    // variable with several possible bounds or constraints.
                    let bind_self =
                        |ty| bind_attribute_self_typevars(db, env, ty, object_ty, receiver);
                    AttributeWriteRequirement::ProtocolMember {
                        receiver_ty: receiver.map_or(object_ty, |receiver| {
                            IntersectionType::from_two_elements(db, env, object_ty, receiver)
                        }),
                        write: write.map(|write| match write {
                            ProtocolMemberWriteRequirement::AssignableTo(ty) => {
                                ProtocolMemberWriteRequirement::AssignableTo(bind_self(ty))
                            }
                            ProtocolMemberWriteRequirement::Descriptor {
                                descriptor_ty,
                                domain,
                            } => ProtocolMemberWriteRequirement::Descriptor {
                                descriptor_ty: bind_self(descriptor_ty),
                                domain: domain.map(bind_self),
                            },
                        }),
                        qualifiers,
                    }
                },
            ),

        Type::NominalInstance(..)
        | Type::LiteralValue(..)
        | Type::SpecialForm(..)
        | Type::KnownInstance(..)
        | Type::PropertyInstance(..)
        | Type::SlotDescriptor(..)
        | Type::FunctionLiteral(..)
        | Type::Callable(..)
        | Type::BoundMethod(_)
        | Type::KnownBoundMethod(_)
        | Type::WrapperDescriptor(_)
        | Type::DataclassDecorator(_)
        | Type::DataclassTransformer(_)
        | Type::AlwaysTruthy
        | Type::AlwaysFalsy
        | Type::TypeIs(_)
        | Type::TypeGuard(_)
        | Type::TypeForm(_)
        | Type::TypedDict(_)
        | Type::NewTypeInstance(_) => {
            member_attribute_write_requirement(db, env, object_ty, attribute, receiver)
        }

        Type::SubclassOf(subclass_of) => subclass_of
            .meta_write_requirement(db, env, attribute)
            .map_or_else(
                || member_attribute_write_requirement(db, env, object_ty, attribute, None),
                |(write_ty, qualifiers)| AttributeWriteRequirement::ProtocolMember {
                    receiver_ty: object_ty,
                    write: write_ty.map(ProtocolMemberWriteRequirement::AssignableTo),
                    qualifiers,
                },
            ),

        Type::ClassLiteral(..) | Type::GenericAlias(..) => {
            member_attribute_write_requirement(db, env, object_ty, attribute, None)
        }

        Type::ModuleLiteral(module) => {
            let resolved_module = module.module(db);
            let symbol = if resolved_module
                .known(db)
                .is_some_and(KnownModule::is_builtins)
            {
                builtins_symbol(db, env, attribute)
            } else {
                module
                    .static_member(db, env, attribute)
                    .map_or_else(|_| Place::Undefined.into(), |member| member.member(db))
            };
            AttributeWriteRequirement::Module(match symbol.place {
                Place::Defined(DefinedPlace { ty, origin, .. }) => Some((ty, origin)),
                Place::Undefined => None,
            })
        }
    }
}

fn member_attribute_write_requirement<'db>(
    db: &'db dyn Db,
    env: &ProgramEnvironment<'db>,
    object_ty: Type<'db>,
    attribute: &str,
    receiver: Option<Type<'db>>,
) -> AttributeWriteRequirement<'db> {
    let members = assignment_attribute_members(db, env, object_ty, attribute);
    // A conditional nested class can dispatch to a descriptor setter on one branch and
    // ordinary storage on another. Conservatively reject the write when those paths differ.
    if let Some(AssignmentAttributeMembers::TypeMember { member, .. }) = &members
        && member.qualifiers.contains(TypeQualifiers::NESTED_CLASS)
        && let Some(ty) = member.ignore_possibly_undefined()
        && ty.resolve_type_alias(db).is_union()
        && ty.may_be_data_descriptor(db, env)
        && !ty.is_data_descriptor(db, env)
    {
        return AttributeWriteRequirement::CannotAssign;
    }
    if matches!(
        object_ty,
        Type::ClassLiteral(_) | Type::GenericAlias(_) | Type::SubclassOf(_)
    ) {
        class_attribute_write_requirement(db, env, object_ty, attribute, members)
    } else {
        instance_attribute_write_requirement(
            db,
            env,
            object_ty,
            attribute,
            receiver,
            members.as_ref(),
        )
    }
}

/// Return a receiver annotation that redeclares an inherited nested class as instance storage.
/// Class objects use receiver annotations declared on their metaclass.
/// The caller has resolved the attribute to a nested class on the receiver's type and excluded
/// data descriptors.
///
/// A subclass can add writes while preserving the inherited read type:
///
/// ```python
/// class Base:
///     class Meta: ...
///
/// class Child(Base):
///     def __init__(self):
///         self.Meta: type[Base.Meta] = Base.Meta
/// ```
///
/// A nearer nested class definition restores the read-only contract, including when the receiver
/// annotation and nested class definition belong to the same class.
pub(super) fn nested_class_instance_override<'db>(
    db: &'db dyn Db,
    env: &ProgramEnvironment<'db>,
    object_ty: Type<'db>,
    attribute: &str,
    receiver: Option<Type<'db>>,
) -> Option<PlaceAndQualifiers<'db>> {
    let class = match object_ty {
        Type::ClassLiteral(_) | Type::GenericAlias(_) | Type::SubclassOf(_) => object_ty
            .to_meta_type(db, env)
            .to_instance_approximation(db, env)?
            .nominal_class(db, env)?,
        _ => object_ty.nominal_class(db, env)?,
    };
    for owner in class.iter_mro(db).filter_map(ClassBase::into_class) {
        let class_member = owner.own_class_member(db, env, None, attribute).inner;
        if class_member
            .qualifiers
            .intersects(TypeQualifiers::NESTED_CLASS | TypeQualifiers::CLASS_VAR)
        {
            return None;
        }
        let member = owner.own_instance_member(db, env, attribute).inner;
        if matches!(
            member.place,
            Place::Defined(DefinedPlace {
                origin: TypeOrigin::Declared,
                definedness: Definedness::AlwaysDefined,
                ..
            })
        ) {
            return Some(member.map_type(|ty| {
                bind_attribute_self_typevars(
                    db,
                    env,
                    ty,
                    Type::instance(db, env, owner),
                    Some(receiver.unwrap_or(object_ty)),
                )
            }));
        }
    }
    None
}

/// Resolve the declared member that governs an instance attribute write.
///
/// The returned requirement preserves a possibly-defined class member and its instance fallback,
/// because both runtime paths must accept the write. If neither exists, the caller must evaluate
/// `__setattr__`.
fn instance_attribute_write_requirement<'db>(
    db: &'db dyn Db,
    env: &ProgramEnvironment<'db>,
    object_ty: Type<'db>,
    attribute: &str,
    receiver: Option<Type<'db>>,
    members: Option<&AssignmentAttributeMembers<'db>>,
) -> AttributeWriteRequirement<'db> {
    let instance = |member| AttributeWriteRequirement::Instance {
        object_ty,
        receiver,
        member,
    };
    let fallback_requirement = |member| {
        instance_fallback_write_requirement(db, env, object_ty, attribute, member, receiver)
    };
    let (type_member, receiver_fallback) = match members {
        Some(&AssignmentAttributeMembers::TypeMember {
            member,
            receiver_fallback,
        }) => (member, receiver_fallback),
        Some(&AssignmentAttributeMembers::ReceiverMember(member)) => {
            return instance(InstanceAttributeWriteMember::Instance(
                fallback_requirement(member),
            ));
        }
        None => return instance(InstanceAttributeWriteMember::SetAttr),
    };

    let member = match type_member {
        type_member if type_member.is_class_var() => InstanceAttributeWriteMember::ClassVar,
        PlaceAndQualifiers {
            place: Place::Defined(DefinedPlace { ty, origin, .. }),
            qualifiers,
        } => {
            // A receiver annotation can make an inherited nested class writable, but it cannot
            // bypass a data descriptor's setter or provide storage omitted by `__slots__`.
            let instance_override = if qualifiers.contains(TypeQualifiers::NESTED_CLASS)
                && !ty.is_data_descriptor(db, env)
            {
                let Some(member) =
                    nested_class_instance_override(db, env, object_ty, attribute, receiver)
                else {
                    return AttributeWriteRequirement::CannotAssign;
                };
                Some(member)
            } else {
                None
            };
            let member = explicit_attribute_write_requirement(
                db,
                env,
                object_ty,
                attribute,
                (
                    bind_attribute_self_typevars(db, env, ty, object_ty, receiver),
                    origin,
                ),
                qualifiers,
                receiver,
            );

            // Built-in classes can expose writable C-level descriptors that their stubs model as
            // plain annotations. Only a known slot layout rules out that additional storage.
            if matches!(
                member,
                ExplicitAttributeWriteRequirement::AssignableTo { .. }
            ) && ty.is_definitely_non_data_descriptor(db, env)
                && object_ty
                    .nominal_class(db, env)
                    .and_then(|class| class.static_class_literal(db))
                    .is_some_and(|(class, _)| class.lacks_instance_storage(db, attribute))
            {
                InstanceAttributeWriteMember::SetAttr
            } else if let Some(instance_override) = instance_override {
                InstanceAttributeWriteMember::Instance(fallback_requirement(instance_override))
            } else {
                InstanceAttributeWriteMember::Explicit {
                    member,
                    fallback: receiver_fallback.map(fallback_requirement),
                }
            }
        }
        PlaceAndQualifiers {
            place: Place::Undefined,
            ..
        } => match receiver_fallback {
            Some(
                fallback @ PlaceAndQualifiers {
                    place: Place::Defined(_),
                    ..
                },
            ) => InstanceAttributeWriteMember::Instance(fallback_requirement(fallback)),
            _ => InstanceAttributeWriteMember::SetAttr,
        },
    };
    instance(member)
}

/// Resolve a class-object write against the metaclass and then the class object's attributes.
///
/// The receiver must be convertible to an instance type so that `Self` in class-attribute
/// declarations can be bound consistently with normal class-object member lookup.
fn class_attribute_write_requirement<'db>(
    db: &'db dyn Db,
    env: &ProgramEnvironment<'db>,
    object_ty: Type<'db>,
    attribute: &str,
    members: Option<AssignmentAttributeMembers<'db>>,
) -> AttributeWriteRequirement<'db> {
    let Some(members) = members else {
        return AttributeWriteRequirement::Unconstrained;
    };
    if members
        .receiver_member()
        .is_some_and(PlaceAndQualifiers::is_read_only)
    {
        return AttributeWriteRequirement::CannotAssign;
    }
    let Some(class_attr_self_ty) = object_ty.to_instance_approximation(db, env) else {
        return AttributeWriteRequirement::Unconstrained;
    };
    let (type_member, receiver_fallback) = match members {
        AssignmentAttributeMembers::TypeMember {
            member,
            receiver_fallback,
        } => (member, receiver_fallback),
        AssignmentAttributeMembers::ReceiverMember(member) => {
            return AttributeWriteRequirement::Class {
                object_ty,
                member: ClassAttributeWriteMember::ClassAttribute(
                    class_fallback_write_requirement(
                        db,
                        env,
                        object_ty,
                        class_attr_self_ty,
                        member,
                    ),
                ),
            };
        }
    };

    let member = match type_member {
        PlaceAndQualifiers {
            place: Place::Defined(place @ DefinedPlace { ty, .. }),
            qualifiers,
        } => {
            let descriptor_ty = receiver_fallback
                .and_then(|_| possible_class_attribute_descriptor(db, env, place))
                .unwrap_or(ty);
            if qualifiers.contains(TypeQualifiers::NESTED_CLASS)
                && !descriptor_ty.is_data_descriptor(db, env)
            {
                let Some(member) =
                    nested_class_instance_override(db, env, object_ty, attribute, None)
                else {
                    return AttributeWriteRequirement::CannotAssign;
                };
                return AttributeWriteRequirement::Class {
                    object_ty,
                    member: ClassAttributeWriteMember::ClassAttribute(
                        instance_fallback_write_requirement(
                            db, env, object_ty, attribute, member, None,
                        ),
                    ),
                };
            }
            ClassAttributeWriteMember::Explicit {
                member: explicit_attribute_write_requirement(
                    db,
                    env,
                    object_ty,
                    attribute,
                    (descriptor_ty, place.origin),
                    qualifiers,
                    None,
                ),
                fallback: receiver_fallback.map(|fallback| {
                    class_fallback_write_requirement(
                        db,
                        env,
                        object_ty,
                        class_attr_self_ty,
                        fallback,
                    )
                }),
            }
        }
        PlaceAndQualifiers {
            place: Place::Undefined,
            ..
        } => match receiver_fallback {
            Some(
                fallback @ PlaceAndQualifiers {
                    place: Place::Defined(_),
                    ..
                },
            ) => ClassAttributeWriteMember::ClassAttribute(class_fallback_write_requirement(
                db,
                env,
                object_ty,
                class_attr_self_ty,
                fallback,
            )),
            _ => ClassAttributeWriteMember::Unresolved {
                has_instance_attribute: !class_attr_self_ty
                    .instance_member(db, env, attribute)
                    .place
                    .is_undefined(),
            },
        },
    };

    AttributeWriteRequirement::Class { object_ty, member }
}

/// Recover the concrete descriptor hidden by an uncertain metaclass-member annotation.
///
/// The declared type describes the descriptor object, not the values accepted by its setter.
/// Inspecting the binding preserves the setter's actual value contract:
///
/// ```python
/// class DescriptorMeta(type):
///     def __set__(self, instance: object, value: str) -> None: ...
///
/// class Descriptor(metaclass=DescriptorMeta): ...
///
/// class Meta(type):
///     attribute: type[object] = Descriptor
/// ```
fn possible_class_attribute_descriptor<'db>(
    db: &'db dyn Db,
    env: &ProgramEnvironment<'db>,
    member: DefinedPlace<'db>,
) -> Option<Type<'db>> {
    if member.ty.is_data_descriptor(db, env) || member.ty.is_definitely_non_data_descriptor(db, env)
    {
        return None;
    }

    let definition = member.provenance.definition()?;
    let use_def = use_def_map(db, definition.scope(db));
    let descriptor_ty =
        place_from_bindings(db, env, use_def.end_of_scope_bindings(definition.place(db)))
            .place
            .ignore_possibly_undefined()?;
    let descriptor_ty = match descriptor_ty.resolve_type_alias(db) {
        Type::TypeForm(typeform) => typeform.type_argument(db).to_meta_type(db, env),
        descriptor_ty => descriptor_ty,
    };

    descriptor_ty
        .is_data_descriptor(db, env)
        .then_some(descriptor_ty)
}

/// Convert an explicitly resolved member into either a descriptor call or a direct type check.
///
/// A slot descriptor writes directly to instance storage, so the receiver's instance declaration
/// determines its write type even when a subclass overrides the slot owner's annotation.
///
/// Descriptor behavior is used only when `__set__` is found with
/// [`MemberLookupPolicy::REQUIRE_CONCRETE`]. An `Any` or `Unknown` base therefore does not cause an
/// ordinary attribute to be treated as a data descriptor.
fn explicit_attribute_write_requirement<'db>(
    db: &'db dyn Db,
    env: &ProgramEnvironment<'db>,
    object_ty: Type<'db>,
    attribute: &str,
    (attr_ty, origin): (Type<'db>, TypeOrigin),
    qualifiers: TypeQualifiers,
    receiver: Option<Type<'db>>,
) -> ExplicitAttributeWriteRequirement<'db> {
    if matches!(attr_ty, Type::SlotDescriptor(_))
        && let PlaceAndQualifiers {
            place: Place::Defined(DefinedPlace { ty, origin, .. }),
            qualifiers: storage_qualifiers,
        } = object_ty.instance_member(db, env, attribute)
    {
        return ExplicitAttributeWriteRequirement::AssignableTo {
            ty: converter_write_type(db, env, object_ty, attribute, receiver)
                .unwrap_or_else(|| bind_attribute_self_typevars(db, env, ty, object_ty, receiver)),
            origin,
            qualifiers: qualifiers.union(storage_qualifiers),
        };
    }

    if let Place::Defined(_) = attr_ty
        .class_member_with_policy(db, env, "__set__", MemberLookupPolicy::REQUIRE_CONCRETE)
        .place
    {
        ExplicitAttributeWriteRequirement::Descriptor {
            descriptor_ty: attr_ty,
            // Keep the original receiver's identity while selecting this alternative's
            // descriptor. A setter can constrain its receiver as well as its assigned value.
            receiver_ty: receiver.map_or(object_ty, |receiver| {
                IntersectionType::from_two_elements(db, env, object_ty, receiver)
            }),
            qualifiers,
        }
    } else {
        ExplicitAttributeWriteRequirement::AssignableTo {
            ty: converter_write_type(db, env, object_ty, attribute, receiver).unwrap_or_else(
                || {
                    attr_ty
                        .method_shadowing_contract(db, env, receiver.unwrap_or(object_ty))
                        .unwrap_or_else(|| shadowed_descriptor_write_type(db, env, attr_ty))
                },
            ),
            origin,
            qualifiers,
        }
    }
}

/// A staticmethod found on the receiver's type can be shadowed by its underlying function.
/// This also applies to a class object shadowing a staticmethod on its metaclass. Replacing a
/// descriptor in the owner's namespace instead goes through the receiver fallback and retains
/// the descriptor type.
fn shadowed_descriptor_write_type<'db>(
    db: &'db dyn Db,
    env: &ProgramEnvironment<'db>,
    attr_ty: Type<'db>,
) -> Type<'db> {
    match attr_ty {
        Type::Union(union) => {
            union.map_leave_aliases(db, env, |ty| shadowed_descriptor_write_type(db, env, *ty))
        }
        Type::TypeAlias(alias) => {
            let value = alias.value_type(db);
            let write_ty = shadowed_descriptor_write_type(db, env, value);
            if write_ty == value { attr_ty } else { write_ty }
        }
        _ if attr_ty.function_like_kind(db) == Some(CallableTypeKind::StaticMethodLike) => {
            attr_ty.underlying_function(db)
        }
        _ => attr_ty,
    }
}

/// Convert an instance fallback into a write type, binding `Self` to the receiver.
///
/// This also applies dataclass converter semantics and preserves possible undefinedness for the
/// assignment diagnostic layer.
fn instance_fallback_write_requirement<'db>(
    db: &'db dyn Db,
    env: &ProgramEnvironment<'db>,
    object_ty: Type<'db>,
    attribute: &str,
    fallback: PlaceAndQualifiers<'db>,
    receiver: Option<Type<'db>>,
) -> FallbackAttributeWriteRequirement<'db> {
    let PlaceAndQualifiers {
        place:
            Place::Defined(DefinedPlace {
                ty,
                origin,
                definedness,
                ..
            }),
        qualifiers,
    } = fallback
    else {
        return FallbackAttributeWriteRequirement::PossiblyMissing;
    };
    FallbackAttributeWriteRequirement::AssignableTo {
        ty: converter_write_type(db, env, object_ty, attribute, receiver)
            .unwrap_or_else(|| bind_attribute_self_typevars(db, env, ty, object_ty, receiver)),
        origin,
        qualifiers,
        possibly_missing: definedness == Definedness::PossiblyUndefined,
    }
}

/// Bind an annotation using the selected lookup class and the original receiver.
///
/// A constrained type variable has no single nominal class. The concrete lookup alternative
/// identifies which `Self` variables belong to this receiver without widening them to its bound.
fn bind_attribute_self_typevars<'db>(
    db: &'db dyn Db,
    env: &ProgramEnvironment<'db>,
    ty: Type<'db>,
    object_ty: Type<'db>,
    receiver: Option<Type<'db>>,
) -> Type<'db> {
    let Some(receiver) = receiver else {
        return ty.bind_self_typevars(db, env, object_ty);
    };
    if let Type::Union(union) = ty {
        return union.map(db, env, |ty| {
            bind_attribute_self_typevars(db, env, *ty, object_ty, Some(receiver))
        });
    }
    ty.bind_self_typevars_for_lookup(db, env, object_ty, receiver)
}

/// Convert a class-attribute fallback into a write type, binding `Self` to the class instance.
fn class_fallback_write_requirement<'db>(
    db: &'db dyn Db,
    env: &ProgramEnvironment<'db>,
    object_ty: Type<'db>,
    class_attr_self_ty: Type<'db>,
    fallback: PlaceAndQualifiers<'db>,
) -> FallbackAttributeWriteRequirement<'db> {
    let PlaceAndQualifiers {
        place:
            Place::Defined(DefinedPlace {
                ty,
                origin,
                definedness,
                ..
            }),
        qualifiers,
    } = fallback
    else {
        return FallbackAttributeWriteRequirement::PossiblyMissing;
    };
    let ty = ty.bind_self_typevars(db, env, class_attr_self_ty);
    let ty = if matches!(object_ty, Type::ClassLiteral(_))
        && let Type::FunctionLiteral(function) = ty
        && function.callable_type_kind(db) == CallableTypeKind::FunctionLike
    {
        Type::Callable(function.into_callable_type(db))
    } else {
        ty
    };
    FallbackAttributeWriteRequirement::AssignableTo {
        ty,
        origin,
        qualifiers,
        possibly_missing: definedness == Definedness::PossiblyUndefined,
    }
}

/// A dataclass field with a converter accepts the converter's input type, not
/// the field's post-conversion type. For example, a field declared as `int` with a
/// `(str) -> int` converter is read as `int` but accepts `str` assignments.
fn converter_write_type<'db>(
    db: &'db dyn Db,
    env: &ProgramEnvironment<'db>,
    object_ty: Type<'db>,
    attribute: &str,
    receiver: Option<Type<'db>>,
) -> Option<Type<'db>> {
    let class = object_ty.nominal_class(db, env)?;
    let ty = class.converter_input_type_for_field(db, attribute)?;
    Some(bind_attribute_self_typevars(
        db, env, ty, object_ty, receiver,
    ))
}

/// Return whether a property setter is terminal for this receiver and value type.
///
/// This is intentionally specific to `property`: other descriptors are governed by the result of
/// their concrete `__set__` call. Both successful and failed call bindings retain the declared
/// return type, so either can establish that the selected setter returns `Never`/`NoReturn`.
///
/// ```python
/// from typing import Never
///
/// class Model:
///     @property
///     def value(self) -> int: ...
///
///     @value.setter
///     def value(self, value: int) -> Never: ...
/// ```
pub(super) fn property_setter_returns_never<'db>(
    db: &'db dyn Db,
    env: &ProgramEnvironment<'db>,
    property_ty: Type<'db>,
    object_ty: Type<'db>,
    value_ty: Type<'db>,
) -> bool {
    property_ty.as_property_instance().is_some_and(|property| {
        property.setter(db).is_some_and(|setter| {
            match setter.try_call(db, env, &CallArguments::positional([object_ty, value_ty])) {
                Ok(result) => result.return_type(db, env).is_never(),
                Err(error) => error.return_type(db, env).is_never(),
            }
        })
    })
}

/// Resolve class-object members when a class attribute can shadow its metaclass member.
///
/// A definitely non-data metaclass member is shadowed entirely. If the metaclass member's
/// descriptor status is uncertain, both members remain possible write targets.
///
/// ```python
/// class Meta(type):
///     attribute = object()
///
/// class C(metaclass=Meta):
///     attribute: int
///
/// C.attribute = 1
/// ```
fn class_object_assignment_members<'db>(
    db: &'db dyn Db,
    env: &ProgramEnvironment<'db>,
    object_ty: Type<'db>,
    attribute: &str,
    type_member: PlaceAndQualifiers<'db>,
) -> Option<AssignmentAttributeMembers<'db>> {
    if !matches!(
        object_ty,
        Type::ClassLiteral(..) | Type::GenericAlias(..) | Type::SubclassOf(..)
    ) {
        return None;
    }

    let type_member_ty = type_member.place.ignore_possibly_undefined()?;
    let definitely_non_data_descriptor = type_member_ty.is_definitely_non_data_descriptor(db, env);
    if !definitely_non_data_descriptor
        && (type_member_ty.is_divergent() || type_member_ty.is_data_descriptor(db, env))
    {
        return None;
    }

    let receiver_member = object_ty
        .find_name_in_mro_with_policy(db, env, attribute, MemberLookupPolicy::default())
        .filter(|class_attr| !class_attr.place.is_undefined())?;

    Some(if definitely_non_data_descriptor {
        AssignmentAttributeMembers::ReceiverMember(receiver_member)
    } else {
        AssignmentAttributeMembers::TypeMember {
            member: type_member,
            receiver_fallback: Some(receiver_member),
        }
    })
}

/// Return the members considered by attribute assignment in lookup-precedence order.
///
/// The type member comes from class-member lookup. A member found directly on the receiver is
/// queried when the type member is absent or possibly undefined. For class objects, a class-MRO
/// member instead takes precedence over a definitely non-data metaclass member and remains an
/// alternative when the metaclass member's descriptor status is uncertain. Composite and dynamic
/// receiver types return `None`; their callers either decompose them before this point or handle
/// them without member lookup.
///
/// This helper deliberately does not bind `Self` or interpret descriptors so that assignment,
/// protocol compatibility, and `Final` validation share exactly the same lookup precedence.
pub(super) fn assignment_attribute_members<'db>(
    db: &'db dyn Db,
    env: &ProgramEnvironment<'db>,
    object_ty: Type<'db>,
    attribute: &str,
) -> Option<AssignmentAttributeMembers<'db>> {
    // Precise `functools.partial` instances synthesize a refined `__call__` member instead of
    // using the broad signature from typeshed.
    let type_member = if attribute == "__call__"
        && matches!(
            object_ty,
            Type::KnownInstance(KnownInstanceType::FunctoolsPartial(_))
        ) {
        object_ty.member(db, env, attribute)
    } else if let Type::ProtocolInstance(protocol) = object_ty
        && let Some(origin) = protocol.materialized_origin_property(db, attribute)
    {
        Type::instance(db, env, *origin).class_member(db, env, attribute)
    } else {
        object_ty.class_member(db, env, attribute)
    };
    if let Some(members) =
        class_object_assignment_members(db, env, object_ty, attribute, type_member)
    {
        return Some(members);
    }
    let needs_receiver_fallback = matches!(
        type_member.place,
        Place::Defined(DefinedPlace {
            definedness: Definedness::PossiblyUndefined,
            ..
        }) | Place::Undefined
    );
    let receiver_fallback = if needs_receiver_fallback {
        Some(match object_ty {
            Type::RecursiveVar(_) => {
                unreachable!("semantic operation on an unbound recursive variable")
            }
            Type::NominalInstance(..)
            | Type::ProtocolInstance(_)
            | Type::LiteralValue(..)
            | Type::SpecialForm(..)
            | Type::KnownInstance(..)
            | Type::PropertyInstance(..)
            | Type::SlotDescriptor(..)
            | Type::FunctionLiteral(..)
            | Type::Callable(..)
            | Type::BoundMethod(_)
            | Type::KnownBoundMethod(_)
            | Type::WrapperDescriptor(_)
            | Type::DataclassDecorator(_)
            | Type::DataclassTransformer(_)
            | Type::EnumComplement(_)
            | Type::TypeVar(..)
            | Type::AlwaysTruthy
            | Type::AlwaysFalsy
            | Type::TypeIs(_)
            | Type::TypeGuard(_)
            | Type::TypeForm(_)
            | Type::TypedDict(_)
            | Type::NewTypeInstance(_) => object_ty.instance_member(db, env, attribute),
            Type::ClassLiteral(..) | Type::GenericAlias(..) | Type::SubclassOf(..) => {
                object_ty.class_object_member(db, env, attribute, MemberLookupPolicy::default())
            }
            Type::Union(..)
            | Type::Intersection(..)
            | Type::TypeAlias(..)
            | Type::Recursive(_)
            | Type::Dynamic(..)
            | Type::Divergent(_)
            | Type::Never
            | Type::ModuleLiteral(..)
            | Type::BoundSuper(..) => return None,
        })
    } else {
        None
    };
    Some(AssignmentAttributeMembers::TypeMember {
        member: type_member,
        receiver_fallback,
    })
}

fn descriptor_setter<'db>(
    db: &'db dyn Db,
    env: &ProgramEnvironment<'db>,
    descriptor_ty: Type<'db>,
) -> Place<'db> {
    descriptor_ty
        .member_lookup_with_policy(
            db,
            env,
            "__set__",
            MemberLookupPolicy::REQUIRE_CONCRETE | MemberLookupPolicy::NO_INSTANCE_FALLBACK,
        )
        .place
}

/// Checks whether `__set__` can be called with this receiver without constraining the written
/// value. The receiver's type can require the same writable protocol member that this descriptor
/// implements. Treat a recursive check of the same descriptor and receiver as provisionally
/// successful; the outer protocol check still validates the member's read and write types.
#[salsa::tracked(returns(copy), cycle_initial=|_, _, _, _, _, _| true, heap_size=ruff_memory_usage::heap_size)]
fn descriptor_setter_accepts_receiver<'db>(
    db: &'db dyn Db,
    program: Program<'db>,
    descriptor_ty: Type<'db>,
    receiver_ty: Type<'db>,
) -> bool {
    !matches!(
        descriptor_ty.try_call_dunder_with_policy(
            db,
            &ProgramEnvironment::from_program(program),
            "__set__",
            &mut CallArguments::positional([receiver_ty, Type::unknown()]),
            TypeContext::default(),
            MemberLookupPolicy::REQUIRE_CONCRETE,
        ),
        Err(CallDunderError::CallError(..) | CallDunderError::MethodNotAvailable)
    )
}

/// The values accepted by a descriptor setter, when representable as a single type.
#[derive(Copy, Clone)]
pub(super) enum DescriptorSetterDomain<'db> {
    Missing,
    Known(Type<'db>),
    Deferred,
}

/// Derive the values accepted by every possible descriptor setter when they fit in [`Type`].
pub(super) fn descriptor_setter_domain<'db>(
    db: &'db dyn Db,
    env: &ProgramEnvironment<'db>,
    descriptor_ty: Type<'db>,
    receiver_ty: Type<'db>,
) -> DescriptorSetterDomain<'db> {
    let descriptor_ty = descriptor_ty.resolve_type_alias(db);
    match descriptor_ty {
        Type::Union(union) => {
            let mut write_types = Vec::with_capacity(union.elements(db).len());
            for descriptor_ty in union.elements(db) {
                match single_descriptor_setter_domain(db, env, *descriptor_ty, receiver_ty) {
                    DescriptorSetterDomain::Missing => return DescriptorSetterDomain::Missing,
                    DescriptorSetterDomain::Known(write_ty) => write_types.push(write_ty),
                    DescriptorSetterDomain::Deferred => return DescriptorSetterDomain::Deferred,
                }
            }
            IntersectionType::bounded_from_elements(db, env, write_types).map_or(
                DescriptorSetterDomain::Deferred,
                DescriptorSetterDomain::Known,
            )
        }
        _ => single_descriptor_setter_domain(db, env, descriptor_ty, receiver_ty),
    }
}

/// Derive the values accepted by one possible runtime descriptor.
fn single_descriptor_setter_domain<'db>(
    db: &'db dyn Db,
    env: &ProgramEnvironment<'db>,
    descriptor_ty: Type<'db>,
    receiver_ty: Type<'db>,
) -> DescriptorSetterDomain<'db> {
    let (setter_ty, self_ty) = if let Type::PropertyInstance(property) = descriptor_ty {
        // The synthesized `property.__set__` signature accepts `object`, but the property's
        // setter provides the actual value type. An owner method's `Self` refers to that owner.
        let Some(setter_ty) = property.setter(db) else {
            return DescriptorSetterDomain::Missing;
        };
        (setter_ty, receiver_ty)
    } else {
        let Place::Defined(DefinedPlace {
            ty: setter_ty,
            definedness: Definedness::AlwaysDefined,
            ..
        }) = descriptor_setter(db, env, descriptor_ty)
        else {
            return DescriptorSetterDomain::Missing;
        };
        (setter_ty, descriptor_ty)
    };

    let Some(callables) = setter_ty.try_upcast_to_callable(db, env) else {
        return DescriptorSetterDomain::Deferred;
    };
    let mut callable_domains = Vec::with_capacity(callables.iter().len());
    for callable in &callables {
        let mut write_types = Vec::new();
        for signature in callable.signatures(db) {
            match descriptor_setter_signature_domain(db, env, signature, self_ty, receiver_ty) {
                DescriptorSetterSignatureDomain::Inapplicable => {}
                DescriptorSetterSignatureDomain::Known(write_ty) => write_types.push(write_ty),
                DescriptorSetterSignatureDomain::Deferred => {
                    return DescriptorSetterDomain::Deferred;
                }
            }
        }
        callable_domains.push(UnionType::from_elements(db, env, write_types));
    }
    IntersectionType::bounded_from_elements(db, env, callable_domains).map_or(
        DescriptorSetterDomain::Deferred,
        DescriptorSetterDomain::Known,
    )
}

enum DescriptorSetterSignatureDomain<'db> {
    Inapplicable,
    Known(Type<'db>),
    Deferred,
}

/// Derive the values accepted by one setter overload when they fit in [`Type`].
fn descriptor_setter_signature_domain<'db>(
    db: &'db dyn Db,
    env: &ProgramEnvironment<'db>,
    signature: &Signature<'db>,
    self_ty: Type<'db>,
    receiver_ty: Type<'db>,
) -> DescriptorSetterSignatureDomain<'db> {
    let parameters = signature.parameters();
    let missing_required_parameter = || {
        if parameters.is_gradual() || parameters.as_slice().iter().any(Parameter::is_variadic) {
            DescriptorSetterSignatureDomain::Deferred
        } else {
            DescriptorSetterSignatureDomain::Inapplicable
        }
    };
    let Some(trailing_parameters) = parameters.as_slice().get(2..) else {
        return missing_required_parameter();
    };
    if !trailing_parameters.iter().all(|parameter| {
        parameter.has_default()
            || ((parameters.is_standard() || parameters.is_gradual())
                && (parameter.is_variadic() || parameter.is_keyword_variadic()))
    }) {
        return DescriptorSetterSignatureDomain::Inapplicable;
    }

    let Some(receiver_parameter) = parameters.get_positional(0) else {
        return missing_required_parameter();
    };
    let receiver_parameter = receiver_parameter
        .annotated_type()
        .bind_self_typevars(db, env, self_ty);
    if may_contain_signature_typevar(db, env, signature, receiver_parameter) {
        return DescriptorSetterSignatureDomain::Deferred;
    }
    if !receiver_ty.is_assignable_to(db, env, receiver_parameter) {
        return DescriptorSetterSignatureDomain::Inapplicable;
    }

    let Some(write_parameter) = parameters.get_positional(1) else {
        return missing_required_parameter();
    };
    let write_ty = write_parameter
        .annotated_type()
        .bind_self_typevars(db, env, self_ty);
    if !may_contain_signature_typevar(db, env, signature, write_ty) {
        return DescriptorSetterSignatureDomain::Known(write_ty);
    }

    let Type::TypeVar(typevar) = write_ty else {
        return DescriptorSetterSignatureDomain::Deferred;
    };
    let Some(generic_context) = signature.generic_context else {
        return DescriptorSetterSignatureDomain::Deferred;
    };
    if !generic_context.contains(db, typevar.identity(db))
        || !typevar
            .binding_context(db)
            .definition()
            .is_some_and(|definition| definition.kind(db).is_function_def())
    {
        return DescriptorSetterSignatureDomain::Deferred;
    }

    match typevar.require_bound_or_constraints(db, env) {
        TypeVarBoundOrConstraints::UpperBound(bound) => {
            DescriptorSetterSignatureDomain::Known(bound.bind_self_typevars(db, env, self_ty))
        }
        TypeVarBoundOrConstraints::Constraints(_) => DescriptorSetterSignatureDomain::Deferred,
    }
}

fn may_contain_signature_typevar<'db>(
    db: &'db dyn Db,
    env: &ProgramEnvironment<'db>,
    signature: &Signature<'db>,
    ty: Type<'db>,
) -> bool {
    signature.generic_context.is_some_and(|generic_context| {
        may_contain_typevar_matching(db, env, ty, |typevar| {
            generic_context.contains(db, typevar.identity(db))
        })
    })
}

/// Union the value parameter types accepted by a property's setter overloads.
///
/// Keep the first available signature definition so callers can bind `Self` in the
/// setter's defining context. Return `None` if the setter is not callable or a signature
/// has no positional value parameter.
///
/// ```python
/// from typing import Self
///
/// class Node:
///     @property
///     def next(self) -> Self: ...
///
///     @next.setter
///     def next(self, value: Self) -> None: ...
/// ```
///
/// This returns the unbound `Self` and the setter definition; callers choose its receiver.
pub(super) fn property_setter_value_type<'db>(
    db: &'db dyn Db,
    env: &ProgramEnvironment<'db>,
    setter: Type<'db>,
) -> Option<(Type<'db>, Option<Definition<'db>>)> {
    let mut set_types = Vec::new();
    let mut definition = None;
    for callable in &setter.try_upcast_to_callable(db, env)? {
        for signature in callable.signatures(db) {
            set_types.push(signature.parameters().get_positional(1)?.annotated_type());
            definition = definition.or(signature.definition());
        }
    }
    Some((UnionType::from_elements(db, env, set_types), definition))
}

/// Bind the setter's accepted value type to the receiver used for this write.
/// The setter definition retained by [`property_setter_value_type`] identifies which
/// `Self` variables belong to the property, including when the property is inherited.
fn property_set_type<'db>(
    db: &'db dyn Db,
    env: &ProgramEnvironment<'db>,
    property: PropertyInstanceType<'db>,
    receiver_ty: Type<'db>,
) -> Option<Type<'db>> {
    // A method-scoped type variable can be inferred afresh for each write. Comparing
    // directly against that variable would incorrectly require one fixed type for all calls.
    if let DescriptorSetterDomain::Known(domain) =
        descriptor_setter_domain(db, env, Type::PropertyInstance(property), receiver_ty)
    {
        return Some(domain);
    }
    let (ty, definition) = property_setter_value_type(db, env, property.setter(db)?)?;
    if !ty.contains_self(db, env) {
        return Some(ty);
    }
    Some(ty.apply_type_mapping(
        db,
        env,
        &TypeMapping::BindSelf(SelfBinding::new(
            db,
            env,
            receiver_ty,
            definition.map(BindingContext::Definition),
        )),
        TypeContext::default(),
    ))
}

impl<'c, 'db> TypeRelationChecker<'_, 'c, 'db> {
    /// Checks a required attribute write using normal attribute-assignment lookup.
    ///
    /// Resolution is shared with real assignments, but this path evaluates the result using the
    /// active type relation and constraints instead of inferring an expression or emitting an
    /// assignment diagnostic.
    pub(super) fn check_attribute_write(
        &self,
        db: &'db dyn Db,
        ty: Type<'db>,
        member_name: &str,
        value_ty: Type<'db>,
    ) -> ConstraintSet<'db, 'c> {
        let env = self.env;
        let requirement = attribute_write_requirement(db, env, ty, member_name, None);
        self.check_attribute_write_requirement(db, &requirement, member_name, value_ty)
    }

    fn check_attribute_write_requirement(
        &self,
        db: &'db dyn Db,
        requirement: &AttributeWriteRequirement<'db>,
        member_name: &str,
        value_ty: Type<'db>,
    ) -> ConstraintSet<'db, 'c> {
        match requirement {
            AttributeWriteRequirement::All {
                element_tys,
                receiver,
                ..
            } => {
                let env = self.env;
                let mut result = self.always();
                for element_ty in *element_tys {
                    let requirement =
                        attribute_write_requirement(db, env, *element_ty, member_name, *receiver);
                    let element_result = self.check_attribute_write_requirement(
                        db,
                        &requirement,
                        member_name,
                        value_ty,
                    );
                    result = result.and(db, self.constraints, || element_result);
                    if result.short_circuits_and() {
                        break;
                    }
                }
                result
            }
            AttributeWriteRequirement::Any {
                intersection,
                receiver,
                ..
            } => {
                let env = self.env;
                let mut result = self.never();
                for element_ty in intersection.positive(db) {
                    let requirement =
                        attribute_write_requirement(db, env, *element_ty, member_name, *receiver);
                    let element_result = self.check_attribute_write_requirement(
                        db,
                        &requirement,
                        member_name,
                        value_ty,
                    );
                    result = result.or(db, self.constraints, || element_result);
                    if result.short_circuits_or() {
                        break;
                    }
                }
                result
            }
            AttributeWriteRequirement::Unconstrained => self.always(),
            AttributeWriteRequirement::CannotAssign => self.never(),
            AttributeWriteRequirement::Module(Some((write_ty, _))) => {
                self.check_type_pair(db, value_ty, *write_ty)
            }
            AttributeWriteRequirement::ProtocolMember {
                write: Some(ProtocolMemberWriteRequirement::AssignableTo(write_ty)),
                ..
            } => self.check_type_pair(db, value_ty, *write_ty),
            AttributeWriteRequirement::ProtocolMember {
                write: Some(ProtocolMemberWriteRequirement::Descriptor { domain, .. }),
                ..
            } => self.check_type_pair(db, value_ty, domain.unwrap_or_else(Type::unknown)),
            AttributeWriteRequirement::Module(None)
            | AttributeWriteRequirement::ProtocolMember { write: None, .. } => self.never(),
            AttributeWriteRequirement::Instance {
                object_ty,
                receiver,
                member,
            } => self.check_instance_attribute_write(
                db,
                *object_ty,
                *receiver,
                member,
                member_name,
                value_ty,
            ),
            AttributeWriteRequirement::Class { member, .. } => {
                self.check_class_attribute_write(db, member, value_ty)
            }
        }
    }

    fn check_instance_attribute_write(
        &self,
        db: &'db dyn Db,
        object_ty: Type<'db>,
        receiver: Option<Type<'db>>,
        member: &InstanceAttributeWriteMember<'db>,
        member_name: &str,
        value_ty: Type<'db>,
    ) -> ConstraintSet<'db, 'c> {
        let env = self.env;
        let frozen_dataclass_dispatch = instance_setattr_dispatch(db, env, object_ty, member_name);
        let writable = instance_attribute_write_override(
            db,
            env,
            object_ty,
            member,
            member_name,
            frozen_dataclass_dispatch,
        );
        if writable == Some(false) {
            return self.never();
        }

        let writes = match member {
            InstanceAttributeWriteMember::ClassVar => self.never(),
            InstanceAttributeWriteMember::Explicit { member, fallback } => {
                let member_result = self.check_explicit_attribute_write(db, member, value_ty);
                if member_result.is_budget_exceeded()
                    || (member_result.is_trivially_never_satisfied()
                        && !self.is_context_collection_enabled())
                {
                    return member_result;
                }
                if let Some(fallback) = fallback {
                    let fallback_result =
                        self.check_fallback_attribute_write(db, fallback, value_ty);
                    member_result.and(db, self.constraints, || fallback_result)
                } else {
                    member_result
                }
            }
            InstanceAttributeWriteMember::Instance(fallback) => {
                self.check_fallback_attribute_write(db, fallback, value_ty)
            }
            InstanceAttributeWriteMember::SetAttr => self.always(),
        };
        writes.and(db, self.constraints, || {
            let role = if matches!(member, InstanceAttributeWriteMember::SetAttr) {
                SetAttrRole::Fallback
            } else if writable == Some(true) {
                return self.always();
            } else {
                SetAttrRole::DeclaredMember
            };
            let setter =
                attribute_setattr_member(db, env, object_ty, receiver, frozen_dataclass_dispatch);
            self.check_setattr_attribute_write(db, setter, member_name, value_ty, role)
        })
    }

    fn check_class_attribute_write(
        &self,
        db: &'db dyn Db,
        member: &ClassAttributeWriteMember<'db>,
        value_ty: Type<'db>,
    ) -> ConstraintSet<'db, 'c> {
        match member {
            ClassAttributeWriteMember::Explicit { member, fallback } => {
                let member_result = self.check_explicit_attribute_write(db, member, value_ty);
                if let Some(fallback) = fallback {
                    member_result.and(db, self.constraints, || {
                        self.check_fallback_attribute_write(db, fallback, value_ty)
                    })
                } else {
                    member_result
                }
            }
            ClassAttributeWriteMember::ClassAttribute(fallback) => {
                self.check_fallback_attribute_write(db, fallback, value_ty)
            }
            ClassAttributeWriteMember::Unresolved { .. } => self.never(),
        }
    }

    fn check_explicit_attribute_write(
        &self,
        db: &'db dyn Db,
        requirement: &ExplicitAttributeWriteRequirement<'db>,
        value_ty: Type<'db>,
    ) -> ConstraintSet<'db, 'c> {
        if requirement.qualifiers().contains(TypeQualifiers::FINAL) {
            return self.never();
        }
        match requirement {
            ExplicitAttributeWriteRequirement::Descriptor {
                descriptor_ty,
                receiver_ty,
                ..
            } => {
                if let Some(property) = descriptor_ty.as_property_instance()
                    && let Some(set_type) = property_set_type(db, self.env, property, *receiver_ty)
                {
                    return self.check_type_pair(db, value_ty, set_type);
                }
                self.check_descriptor_attribute_write(db, *descriptor_ty, *receiver_ty, value_ty)
            }
            ExplicitAttributeWriteRequirement::AssignableTo { ty, .. } => {
                self.check_type_pair(db, value_ty, *ty)
            }
        }
    }

    fn check_descriptor_attribute_write(
        &self,
        db: &'db dyn Db,
        descriptor_ty: Type<'db>,
        object_ty: Type<'db>,
        value_ty: Type<'db>,
    ) -> ConstraintSet<'db, 'c> {
        let env = self.env;
        let descriptor_ty = descriptor_ty.resolve_type_alias(db);
        if let Type::Union(union) = descriptor_ty {
            return union
                .elements(db)
                .iter()
                .when_all(db, self.constraints, |descriptor_ty| {
                    self.check_descriptor_attribute_write(db, *descriptor_ty, object_ty, value_ty)
                });
        }
        if !descriptor_setter_accepts_receiver(db, env.program(db), descriptor_ty, object_ty) {
            return self.never();
        }
        let Place::Defined(DefinedPlace { ty: setter_ty, .. }) =
            descriptor_setter(db, env, descriptor_ty)
        else {
            return self.never();
        };

        self.check_callable_write_parameter(db, setter_ty, 1, descriptor_ty, value_ty)
    }

    /// Check the bound `__setattr__` call for a protocol write.
    fn check_setattr_attribute_write(
        &self,
        db: &'db dyn Db,
        setattr_member: PlaceAndQualifiers<'db>,
        member_name: &str,
        value: Type<'db>,
        role: SetAttrRole,
    ) -> ConstraintSet<'db, 'c> {
        let declared = role == SetAttrRole::DeclaredMember;
        let Some(setter) = setattr_member.place.ignore_possibly_undefined() else {
            return self.when(declared);
        };
        let name = Type::string_literal(db, member_name);
        let env = self.env;

        // Calling the setter before inference can fail or select a fallback. A generic
        // callback assignment can finish without ever making a concrete call.
        let inferable = self.inferable != TypeVarSet::None
            && [value, setter].into_iter().any(|ty| {
                may_contain_typevar_matching(db, env, ty, |var| {
                    var.is_inferable(db, self.inferable)
                })
            });
        if !inferable {
            let result = Type::try_call_dunder_member_impl(
                db,
                env,
                setattr_member.into(),
                &mut CallArguments::positional([name, value]),
                TypeContext::default(),
            );
            if setattr_returns_never(db, env, &result) {
                return self.never();
            }
            if !declared && !matches!(result, Ok(_) | Err(CallDunderError::PossiblyUnbound { .. }))
            {
                return self.never();
            }
        }

        let writes = if declared && !inferable {
            self.always()
        } else {
            self.check_setattr_signatures(db, setter, name, value, role, inferable)
        };
        writes.and(db, self.constraints, || {
            self.check_narrower_setattr_writes(db, setter, name, value)
        })
    }

    /// Comparing signatures enforces strict subtyping and collects bounds. For example,
    /// writing `T` to an `int` setter contributes the upper bound `T <= int`.
    fn check_setattr_signatures(
        &self,
        db: &'db dyn Db,
        setter: Type<'db>,
        name: Type<'db>,
        value: Type<'db>,
        role: SetAttrRole,
        inferable: bool,
    ) -> ConstraintSet<'db, 'c> {
        let env = self.env;
        let declared = role == SetAttrRole::DeclaredMember;
        let mut checker = self.clone();
        if checker.typevar_evaluation == TypeVarEvaluation::Eager {
            checker.typevar_evaluation = TypeVarEvaluation::LazyWithEagerBounds;
        }
        let required = |value| {
            let parameters = Parameters::standard(
                [name, value].map(|ty| Parameter::positional_only(None).with_annotated_type(ty)),
            );
            Signature::new(parameters, Type::object())
        };
        let variants = || expand_type(db, env, value.expand_top_level_aliases(db, env));
        let Some(callables) = setter
            .try_upcast_to_callable_with_policy(db, env, UpcastPolicy::from(self.relation))
            .filter(|callables| {
                callables
                    .signatures(db)
                    .any(|signature| signature.returns_never(db))
            })
        else {
            if declared {
                return self.always();
            }
            let check = |value| {
                checker.check_type_pair(db, setter, Type::single_callable(db, required(value)))
            };
            return check(value).or(db, self.constraints, || {
                variants().when_some_and(db, self.constraints, |variants| {
                    variants.into_iter().when_all(db, self.constraints, check)
                })
            });
        };

        callables.iter().when_all(db, self.constraints, |callable| {
            // Work backwards so an earlier match takes precedence. For concrete writes
            // the binder already ruled out a non-returning call, including ambiguous
            // calls with gradual arguments.
            let check = |value, mut accepts: ConstraintSet<'db, 'c>| {
                let required = required(value);
                for signature in callable.signatures(db).overloads.iter().rev() {
                    let rejects = signature.returns_never(db);
                    if rejects && !inferable {
                        continue;
                    }
                    let matches = checker.check_signature_pair(db, signature, &required);
                    accepts = if rejects {
                        matches
                            .negate(db, self.constraints)
                            .and(db, self.constraints, || accepts)
                    } else {
                        matches.or(db, self.constraints, || accepts)
                    };
                }
                accepts
            };

            // Separate overloads can cover the write only if no overload matches the
            // whole argument. A matching `Never` overload takes precedence over expansion.
            let fallback = self.when(declared).or(db, self.constraints, || {
                variants().when_some_and(db, self.constraints, |variants| {
                    variants
                        .into_iter()
                        .when_all(db, self.constraints, |variant| check(variant, self.never()))
                })
            });
            check(value, fallback)
        })
    }

    /// A successful write of an `object` can hide an `int` overload that raises.
    /// Collect narrower calls before binding the broad write can discard part of
    /// an intersection. Rebind each call on the original setter to respect overload
    /// order, receiver constraints, and shared type variables.
    fn check_narrower_setattr_writes(
        &self,
        db: &'db dyn Db,
        setter: Type<'db>,
        name: Type<'db>,
        value: Type<'db>,
    ) -> ConstraintSet<'db, 'c> {
        let env = self.env;
        let bindings = setter.bindings(db, env);
        if !bindings.iter_flat().any(|callable| {
            callable
                .overloads()
                .iter()
                .any(|overload| overload.signature.returns_never(db))
        }) {
            return self.always();
        }

        // Keep the combined call as well as its alternatives. An overload can
        // cover the entire union even when earlier overloads cover its members.
        let mut candidates = FxIndexSet::default();
        let add = |candidates: &mut FxIndexSet<_>, ty: Type<'db>| {
            let ty = ty.expand_top_level_aliases(db, env);
            candidates.insert(ty.top_materialization(db, env));
            if let Some(variants) = expand_type(db, env, ty) {
                candidates.extend(
                    variants
                        .into_iter()
                        .map(|variant| variant.top_materialization(db, env)),
                );
            }
        };
        // Preserve the recursion guard when the required value is itself a protocol.
        let mut subtype = self.clone();
        subtype.relation = TypeRelation::Subtyping;
        subtype.typevar_evaluation = TypeVarEvaluation::Lazy;

        let infer_value = value
            .resolve_type_alias(db)
            .as_typevar()
            .is_some_and(|var| var.is_inferable(db, self.inferable));
        let mut bounds = self.always();
        let bindings =
            bindings.match_parameters(db, env, &CallArguments::positional([name, value]));
        for callable in bindings.iter_flat() {
            let mut earlier = Type::Never;
            for (_, overload) in callable.matching_overloads() {
                let signature = &overload.signature;
                let rejecting = signature.returns_never(db);
                if !rejecting && !infer_value {
                    continue;
                }
                let Some((domain, values)) = setattr_value_types(db, env, callable, overload, name)
                else {
                    continue;
                };
                if rejecting {
                    for parameter in values {
                        add(&mut candidates, parameter);
                        let domain = parameter.top_materialization(db, env);
                        if !infer_value
                            || !rejects_setattr_call(db, env.program(db), setter, name, domain)
                        {
                            continue;
                        }
                        // Excluding just `int <= T` would still allow T to include bool.
                        // An earlier overload may explicitly accept part of that domain.
                        let allowed =
                            UnionType::from_two_elements(db, env, earlier, domain.negate(db, env));
                        bounds = bounds.and(db, self.constraints, || {
                            subtype.check_type_pair(db, value, allowed)
                        });
                    }
                }
                if infer_value {
                    earlier = UnionType::from_two_elements(
                        db,
                        env,
                        earlier,
                        domain.top_materialization(db, env),
                    );
                }
            }
        }
        if candidates.is_empty() {
            return self.always();
        }

        // For assignability a rejected write must be permitted by every materialization.
        // For subtyping a single materialization that permits it suffices.
        let required = if self.relation.is_assignability() {
            value.bottom_materialization(db, env)
        } else {
            value.top_materialization(db, env)
        };
        add(&mut candidates, value);

        bounds.and(db, self.constraints, || {
            candidates
                .into_iter()
                .filter(|&ty| ty != value && !ty.is_never())
                .when_all(db, self.constraints, |ty| {
                    let permitted = subtype
                        .without_context_collection(|| subtype.check_type_pair(db, ty, required));
                    permitted.implies(db, self.constraints, || {
                        self.when(!rejects_setattr_call(db, env.program(db), setter, name, ty))
                    })
                })
        })
    }

    fn check_callable_write_parameter(
        &self,
        db: &'db dyn Db,
        callable_ty: Type<'db>,
        parameter_index: usize,
        self_ty: Type<'db>,
        value_ty: Type<'db>,
    ) -> ConstraintSet<'db, 'c> {
        if let Type::Union(union) = value_ty {
            return union
                .elements(db)
                .iter()
                .when_all(db, self.constraints, |value_ty| {
                    self.check_callable_write_parameter(
                        db,
                        callable_ty,
                        parameter_index,
                        self_ty,
                        *value_ty,
                    )
                });
        }

        let env = self.env;
        callable_ty
            .try_upcast_to_callable_with_policy(db, env, UpcastPolicy::from(self.relation))
            .when_some_and(db, self.constraints, |callables| {
                callables.iter().when_all(db, self.constraints, |callable| {
                    callable.signatures(db).into_iter().when_any(
                        db,
                        self.constraints,
                        |signature| {
                            let parameters = signature.parameters();
                            parameters
                                .get_positional(parameter_index)
                                .or_else(|| {
                                    parameters.variadic().and_then(|(index, parameter)| {
                                        (index <= parameter_index).then_some(parameter)
                                    })
                                })
                                .map(|parameter| {
                                    parameter
                                        .annotated_type()
                                        .bind_self_typevars(db, env, self_ty)
                                })
                                .when_some_and(db, self.constraints, |write_ty| {
                                    self.check_type_pair(db, value_ty, write_ty)
                                })
                        },
                    )
                })
            })
    }

    fn check_fallback_attribute_write(
        &self,
        db: &'db dyn Db,
        requirement: &FallbackAttributeWriteRequirement<'db>,
        value_ty: Type<'db>,
    ) -> ConstraintSet<'db, 'c> {
        match requirement {
            FallbackAttributeWriteRequirement::AssignableTo { ty, qualifiers, .. } => {
                if qualifiers.contains(TypeQualifiers::FINAL) {
                    self.never()
                } else {
                    self.check_type_pair(db, value_ty, *ty)
                }
            }
            FallbackAttributeWriteRequirement::PossiblyMissing => self.always(),
        }
    }
}
