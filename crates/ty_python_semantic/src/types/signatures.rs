//! _Signatures_ describe the expected parameters and return type of a function or other callable.
//! Overloads and unions add complexity to this simple description.
//!
//! In a call expression, the type of the callable might be a union of several types. The call must
//! be compatible with _all_ of these types, since at runtime the callable might be an instance of
//! any of them.
//!
//! Each of the atomic types in the union must be callable. Each callable might be _overloaded_,
//! containing multiple _overload signatures_, each of which describes a different combination of
//! argument types and return types. For each callable type in the union, the call expression's
//! arguments must match _at least one_ overload.

use crate::ProgramEnvironment;
use std::cell::LazyCell;
use std::fmt;
use std::num::NonZeroU32;
use std::slice::Iter;
use std::sync::Arc;

use itertools::{Either, EitherOrBoth, Itertools};
use rustc_hash::{FxHashMap, FxHashSet};
use smallvec::{SmallVec, smallvec_inline};

use super::{DynamicType, Type, TypeVarVariance, UnionType, any_over_type, semantic_index};
use crate::types::constraints::{
    CandidateSolutions, CollectConstraints, ConstraintGoal, ConstraintProvenance, ConstraintSet,
    ConstraintSetBuilder, Construction, ConstructionBudget, IteratorConstraintsExtension,
};
use crate::types::cyclic::ActiveRecursionDetector;
use crate::types::generics::{
    AliasPolicy, ApplySpecialization, GenericContext, Specialization, SpecializationBuilder,
    TypeVarInference, walk_generic_context,
};
use crate::types::infer::{
    TypeExpressionFlags, infer_deferred_types, infer_function_default_types,
};
use crate::types::relation::{
    RelationVisitors, TypeRelation, TypeRelationChecker, TypeVarEvaluation, try_constraint,
};
use crate::types::tuple::{Tuple, TupleType, VariableSegment};
use crate::types::typed_dict::unpacked_typed_dict_from_kwargs_annotation;
use crate::types::typevar::{TypeVarFreshening, TypeVarInstance, TypeVarSet, freshening_delta};
use crate::types::{
    ApplyTypeMappingVisitor, BindingContext, BoundTypeVarIdentity, BoundTypeVarInstance,
    CallableType, ClassLiteral, ErrorContext, ErrorContextTree, FindLegacyTypeVarsVisitor,
    MaterializationKind, ParamSpecAttrKind, ParamSpecValue, ParameterDescription, SelfBinding,
    SelfTypeVarOrigin, TypeContext, TypeMapping, TypeVarBoundOrConstraints, TypedDictType,
    UnionBuilder, VarianceContext, VarianceInferable, VarianceTerm, infer_complete_scope_types,
    todo_type,
};
use crate::{Db, FxOrderSet};
use ruff_db::parsed::parsed_module;
use ruff_python_ast::{self as ast, name::Name};
use ty_python_core::SemanticIndex;
use ty_python_core::definition::{Definition, DefinitionKind, ParameterDefinitionNodeKind};
use ty_python_core::scope::NodeWithScopeRef;

/// Selects which binding context to use for type variables that only appear in a return-position
/// `Callable`.
#[derive(Debug, Copy, Clone, Eq, Hash, PartialEq)]
pub(super) enum ReturnCallableTypeVarScope {
    /// Keep the type variables bound to the function's lexical generic context.
    Lexical,
    /// Move the type variables to the returned `Callable`'s generic context.
    Public,
}

/// Infer the type of a parameter or return annotation in a function signature.
///
/// This is very similar to `definition_expression_type`, but knows that `TypeInferenceBuilder`
/// will always infer the parameters and return of a function in its PEP-695 typevar scope, if
/// there is one; otherwise they will be inferred in the function definition scope, but will always
/// be deferred. (This prevents spurious salsa cycles when we need the signature of the function
/// while in the middle of inferring its definition scope — for instance, when applying
/// decorators.)
pub(super) fn function_signature_expression_type<'db>(
    db: &'db dyn Db,
    definition: Definition<'db>,
    expression: &ast::Expr,
) -> Type<'db> {
    let file = definition.program_file(db);
    let index = semantic_index(db, file);
    let file_scope = index.expression_scope_id(expression);
    let scope = file_scope.to_scope_id(db, file);
    if scope == definition.scope(db) {
        // expression is in the function definition scope, but always deferred
        infer_deferred_types(db, definition).expression_type(expression)
    } else {
        // expression is in the PEP-695 type params sub-scope
        infer_complete_scope_types(db, scope).expression_type(expression)
    }
}

/// The return annotation in the function's lexical scope, before callable type variables
/// are rescoped or the return type of an async function is wrapped.
pub(super) fn lexical_return_type<'db>(
    db: &'db dyn Db,
    definition: Definition<'db>,
    function: &ast::StmtFunctionDef,
) -> Option<Type<'db>> {
    function
        .returns
        .as_deref()
        .map(|returns| function_signature_expression_type(db, definition, returns))
}

/// The signature of a single callable. If the callable is overloaded, there is a separate
/// [`Signature`] for each overload.
#[derive(Clone, Debug, PartialEq, Eq, Hash, get_size2::GetSize, salsa::SalsaValue)]
pub struct CallableSignature<'db> {
    /// The signatures of each overload of this callable. Will be empty if the type is not
    /// callable.
    pub(crate) overloads: SmallVec<[Signature<'db>; 1]>,
}

fn merge_receiver_constraints<'db>(
    first: Option<&ReceiverConstraints<'db>>,
    second: Option<&ReceiverConstraints<'db>>,
) -> Option<ReceiverConstraints<'db>> {
    match (first, second) {
        (None, None) => None,
        (Some(constraints), None) | (None, Some(constraints)) => Some((*constraints).clone()),
        (Some(first), Some(second)) => Some(ReceiverConstraints {
            impossible: first.impossible || second.impossible,
            relations: first
                .relations
                .iter()
                .chain(&second.relations)
                .copied()
                .unique()
                .collect(),
        }),
    }
}

impl<'db> CallableSignature<'db> {
    pub(crate) fn single(signature: Signature<'db>) -> Self {
        Self {
            overloads: smallvec_inline![signature],
        }
    }

    pub(crate) fn bottom() -> Self {
        Self::single(Signature::bottom())
    }

    pub(crate) fn cycle_initial(
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        id: salsa::Id,
    ) -> Self {
        Self::single(Signature::new(
            Parameters::bottom(),
            Type::divergent(id).bottom_materialization(db, env),
        ))
    }

    fn is_cycle_initial(&self) -> bool {
        matches!(
            self.overloads.as_slice(),
            [signature]
                if signature.generic_context.is_none()
                    && signature.definition.is_none()
                    && signature.parameters.is_bottom()
                    && signature.return_ty.is_divergent()
        )
    }

    /// Creates a new `CallableSignature` from an iterator of [`Signature`]s. Returns a
    /// non-callable signature if the iterator is empty.
    pub(crate) fn from_overloads<I>(overloads: I) -> Self
    where
        I: IntoIterator<Item = Signature<'db>>,
    {
        Self {
            overloads: overloads.into_iter().collect(),
        }
    }

    pub(crate) fn iter(&self) -> std::slice::Iter<'_, Signature<'db>> {
        self.overloads.iter()
    }

    /// Whether the parameter lists rule out subtyping in both directions, even
    /// after bottom materialization.
    pub(super) fn has_incomparable_parameters(&self, other: &Self) -> bool {
        let ([left], [right]) = (self.overloads.as_slice(), other.overloads.as_slice()) else {
            return false;
        };
        let (left, right) = (left.parameters(), right.parameters());
        if !left.is_standard() || !right.is_standard() {
            return false;
        }

        for pair in left.iter().zip_longest(right.iter()) {
            match pair {
                EitherOrBoth::Both(a, b) if a.is_positional() && b.is_positional() => {
                    if let (Some(x), Some(y)) = (a.keyword_name(), b.keyword_name())
                        && x != y
                    {
                        // An optional slot can be omitted if another parameter accepts the keyword.
                        return !a.has_default() && !b.has_default();
                    }
                }
                EitherOrBoth::Left(extra) | EitherOrBoth::Right(extra) => {
                    return extra.is_positional() && !extra.has_default();
                }
                EitherOrBoth::Both(..) => break,
            }
        }
        false
    }

    /// Returns the union of all overload return types, or `Unknown` if there are no overloads.
    pub(crate) fn overload_return_type_or_unknown(
        &self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
    ) -> Type<'db> {
        match self.overloads.as_slice() {
            [] => Type::unknown(),
            [signature] => signature.return_ty,
            overloads => {
                UnionType::from_elements(db, env, overloads.iter().map(|sig| sig.return_ty))
            }
        }
    }

    /// Replaces each overload's `*args` annotation when `map` returns a type.
    pub(super) fn map_variadic_types(
        &self,
        mut map: impl FnMut(Type<'db>) -> Option<Type<'db>>,
    ) -> Self {
        let mut signature = self.clone();

        for overload in &mut signature.overloads {
            if let Some((index, args)) = overload.parameters.variadic()
                && let Some(ty) = map(args.annotated_type())
            {
                Arc::make_mut(&mut overload.parameters.data).value[index].annotated_type = ty;
            }
        }

        signature
    }

    pub(crate) fn with_inherited_generic_context(
        &self,
        db: &'db dyn Db,
        inherited_generic_context: GenericContext<'db>,
    ) -> Self {
        Self::from_overloads(self.overloads.iter().map(|signature| {
            signature
                .clone()
                .with_inherited_generic_context(db, inherited_generic_context)
        }))
    }

    pub(super) fn freshen_for_owner_specialization(
        &self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        specialization: Specialization<'db>,
    ) -> Self {
        Self::from_overloads(
            self.overloads.iter().map(|signature| {
                signature.freshen_for_owner_specialization(db, env, specialization)
            }),
        )
    }

    /// Keeps the first source declaration for each distinct reduced partial signature.
    pub(super) fn from_partial_overloads(
        overloads: impl IntoIterator<Item = Signature<'db>>,
    ) -> Self {
        let mut seen_overloads = FxHashSet::default();
        Self::from_overloads(overloads.into_iter().filter(|signature| {
            seen_overloads.insert(
                signature
                    .clone()
                    .with_definition(None)
                    .with_source_overload_index(None),
            )
        }))
    }

    pub(crate) fn cycle_normalized(
        &self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        previous: &Self,
        cycle: &salsa::Cycle,
    ) -> Self {
        // A nested query can return its cycle-initial signature after an earlier iteration saw
        // the declaration. Its synthetic parameters have no counterparts in that declaration.
        if self.is_cycle_initial() {
            return self.clone();
        }

        if previous.overloads.len() == self.overloads.len() {
            Self {
                overloads: self
                    .overloads
                    .iter()
                    .zip(previous.overloads.iter())
                    .map(|(curr, prev)| curr.cycle_normalized(db, env, prev, cycle))
                    .collect(),
            }
        } else {
            debug_assert!(previous.is_cycle_initial());
            self.clone()
        }
    }

    pub(super) fn recursive_type_normalized_impl(
        &self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        div: Type<'db>,
        nested: bool,
    ) -> Option<Self> {
        Some(Self {
            overloads: self
                .overloads
                .iter()
                .map(|signature| signature.recursive_type_normalized_impl(db, env, div, nested))
                .collect::<Option<SmallVec<_>>>()?,
        })
    }

    pub(crate) fn apply_type_mapping_impl<'a>(
        &self,
        db: &'db dyn Db,
        type_mapping: &TypeMapping<'a, 'db>,
        tcx: TypeContext<'db>,
        visitor: &ApplyTypeMappingVisitor<'_, 'db>,
    ) -> Self {
        fn try_apply_type_mapping_for_paramspec<'db>(
            db: &'db dyn Db,
            self_signature: &Signature<'db>,
            prefix_parameters: &[Parameter<'db>],
            paramspec_value: ParamSpecValue<'db>,
            type_mapping: &TypeMapping<'_, 'db>,
            tcx: TypeContext<'db>,
            visitor: &ApplyTypeMappingVisitor<'_, 'db>,
        ) -> Option<CallableSignature<'db>> {
            match paramspec_value {
                ParamSpecValue::ParamSpec(typevar) => {
                    let prefix_parameters = prefix_parameters
                        .iter()
                        .map(|param| param.apply_type_mapping_impl(db, type_mapping, tcx, visitor))
                        .collect::<Vec<_>>();
                    let mut parameters = if prefix_parameters.is_empty() {
                        Parameters::paramspec(db, typevar)
                    } else {
                        Parameters::concatenate(
                            db,
                            prefix_parameters,
                            ConcatenateTail::ParamSpec(typevar),
                        )
                    };

                    // The synthesized ParamSpec parameters still correspond to the original
                    // `*args` and `**kwargs` annotations. Keep their positions for diagnostics.
                    for (parameter, source) in Arc::make_mut(&mut parameters.data)
                        .value
                        .iter_mut()
                        .zip(self_signature.parameters.iter())
                    {
                        parameter.source_parameter_index = source.source_parameter_index;
                    }

                    Some(CallableSignature::single(Signature {
                        generic_context: self_signature.generic_context.and_then(|context| {
                            type_mapping.update_signature_generic_context(db, context, visitor)
                        }),
                        definition: self_signature.definition,
                        extras: SignatureExtras::new(
                            self_signature.source_overload_index_raw(),
                            self_signature.map_receiver_constraints(db, type_mapping, tcx, visitor),
                            self_signature.is_paramspec_value(),
                        ),
                        parameters,
                        return_ty: if self_signature.is_paramspec_value() {
                            self_signature.return_ty
                        } else {
                            self_signature.return_ty.apply_type_mapping_impl(
                                db,
                                type_mapping,
                                tcx,
                                visitor,
                            )
                        },
                    }))
                }
                ParamSpecValue::Callable(callable) => {
                    Some(CallableSignature::from_overloads(
                        callable.signatures(db).iter().map(|signature| Signature {
                            generic_context: GenericContext::merge_optional(
                                db,
                                signature.generic_context,
                                self_signature.generic_context.and_then(|context| {
                                    type_mapping
                                        .update_signature_generic_context(db, context, visitor)
                                }),
                            ),
                            // Keep the enclosing method's definition for binding `Self` and
                            // other receiver type variables after specializing its parameters.
                            definition: self_signature.definition,
                            extras: SignatureExtras::new(
                                signature.source_overload_index_raw(),
                                {
                                    let mapped = self_signature.map_receiver_constraints(
                                        db,
                                        type_mapping,
                                        tcx,
                                        visitor,
                                    );
                                    merge_receiver_constraints(
                                        signature.receiver_constraints(),
                                        mapped.as_ref(),
                                    )
                                },
                                self_signature.is_paramspec_value(),
                            ),
                            parameters: signature.parameters().with_prefix(
                                prefix_parameters.iter().map(|param| {
                                    param.apply_type_mapping_impl(db, type_mapping, tcx, visitor)
                                }),
                            ),
                            return_ty: if self_signature.is_paramspec_value() {
                                self_signature.return_ty
                            } else {
                                self_signature.return_ty.apply_type_mapping_impl(
                                    db,
                                    type_mapping,
                                    tcx,
                                    visitor,
                                )
                            },
                        }),
                    ))
                }
                // Preserving intersections requires a `Type` result rather than a
                // `CallableSignature`. `Type::apply_type_mapping_impl` performs that expansion.
                ParamSpecValue::Intersection(_) => None,
            }
        }

        if let TypeMapping::ApplySpecialization(specialization)
        | TypeMapping::ApplySpecializationWithMaterialization { specialization, .. } =
            type_mapping
        {
            Self::from_overloads(self.overloads.iter().flat_map(|signature| {
                if let Some((prefix, paramspec)) = signature.parameters.as_paramspec_with_prefix()
                    && let Some(value) = specialization.get_parameter_list(db, paramspec)
                    && let Some(value) = value.as_paramspec_value(db)
                    && let Some(result) = try_apply_type_mapping_for_paramspec(
                        db,
                        signature,
                        prefix,
                        value,
                        type_mapping,
                        tcx,
                        visitor,
                    )
                {
                    result.overloads
                } else {
                    smallvec_inline![signature.apply_type_mapping_impl(
                        db,
                        type_mapping,
                        tcx,
                        visitor
                    )]
                }
            }))
        } else {
            Self::from_overloads(
                self.overloads.iter().map(|signature| {
                    signature.apply_type_mapping_impl(db, type_mapping, tcx, visitor)
                }),
            )
        }
    }

    pub(crate) fn find_legacy_typevars_impl(
        &self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        binding_context: Option<Definition<'db>>,
        typevars: &mut FxOrderSet<BoundTypeVarInstance<'db>>,
        visitor: &FindLegacyTypeVarsVisitor<'db>,
    ) {
        for signature in &self.overloads {
            signature.find_legacy_typevars_impl(db, env, binding_context, typevars, visitor);
        }
    }

    /// Binds the receiver using its runtime type while using `typing_self_type` to replace
    /// occurrences of `typing.Self`.
    ///
    /// These differ for class methods: the runtime receiver is a class object, while
    /// `typing.Self` denotes an instance of that class.
    ///
    /// Most callers should use [`Self::bind_method_receiver`] instead, which also specializes
    /// type variables determined by the receiver and filters incompatible overloads.
    pub(crate) fn bind_self_with_receiver(
        &self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        receiver_type: Option<Type<'db>>,
        typing_self_type: Option<Type<'db>>,
    ) -> Self {
        Self {
            overloads: self
                .overloads
                .iter()
                .map(|signature| {
                    signature.bind_self_with_receiver(db, env, receiver_type, typing_self_type)
                })
                .collect(),
        }
    }

    /// Binds a method receiver after specializing type variables determined by it and filtering
    /// overloads whose explicit receiver annotations are incompatible with it.
    pub(super) fn bind_method_receiver(
        &self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        receiver_type: Type<'db>,
        typing_self_type: Type<'db>,
    ) -> Self {
        let specialized = match self.overloads.as_slice() {
            [signature] => {
                if signature.has_receiver_determined_method_typevar(db, env) {
                    signature.specialize_for_bound_receiver(
                        db,
                        env,
                        receiver_type,
                        typing_self_type,
                    )
                } else {
                    None
                }
            }
            signatures
                if signatures
                    .iter()
                    .any(Signature::has_explicit_positional_receiver_annotation) =>
            {
                Some(Self::from_overloads(
                    signatures
                        .iter()
                        .filter(|signature| signature.can_bind_self_to(db, env, receiver_type))
                        .filter_map(|signature| {
                            signature.specialize_for_bound_receiver(
                                db,
                                env,
                                receiver_type,
                                typing_self_type,
                            )
                        })
                        .flat_map(|signature| signature.overloads),
                ))
            }
            _ => None,
        };

        specialized
            .as_ref()
            .unwrap_or(self)
            .bind_self_with_receiver(db, env, Some(receiver_type), Some(typing_self_type))
    }

    pub(crate) fn has_parameters(&self) -> bool {
        self.overloads
            .iter()
            .any(|signature| !signature.parameters().as_slice().is_empty())
    }

    /// Replaces `typing.Self` while supplying the runtime receiver for a previously bound
    /// explicit receiver annotation. This does not bind a visible receiver parameter.
    pub(crate) fn apply_self_with_receiver(
        &self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        receiver_type: Type<'db>,
        self_type: Type<'db>,
    ) -> Self {
        Self {
            overloads: self
                .overloads
                .iter()
                .map(|signature| {
                    signature.apply_self_with_receiver(db, env, receiver_type, self_type)
                })
                .collect(),
        }
    }

    pub(crate) fn is_single_paramspec(
        &self,
    ) -> Option<(BoundTypeVarInstance<'db>, &Signature<'db>)> {
        Self::signatures_is_single_paramspec(&self.overloads)
    }

    /// Checks whether the given slice contains a single signature, and that signature is a
    /// `ParamSpec` signature. If so, returns the [`BoundTypeVarInstance`] for the `ParamSpec`
    /// along with the signature.
    fn signatures_is_single_paramspec<'a>(
        signatures: &'a [Signature<'db>],
    ) -> Option<(BoundTypeVarInstance<'db>, &'a Signature<'db>)> {
        // TODO: This might need updating once we support `Concatenate`
        let [signature] = signatures else {
            return None;
        };
        signature
            .parameters
            .as_paramspec()
            .map(|bound_typevar| (bound_typevar, signature))
    }

    pub(super) fn when_constraint_set_assignable_from<'c>(
        &self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        source: &[Signature<'db>],
        constraints: Construction<'_, 'c, 'db>,
        inferable: TypeVarSet<'db>,
    ) -> ConstraintSet<'db, 'c> {
        let visitors = RelationVisitors::new(constraints);
        let materialization_visitor = ApplyTypeMappingVisitor::new(env);
        let checker = TypeRelationChecker::constraint_set_assignability(
            inferable,
            &visitors,
            &materialization_visitor,
        );
        checker.check_callable_signature_pair_inner(db, source, &self.overloads)
    }
}

impl<'a, 'db> IntoIterator for &'a CallableSignature<'db> {
    type Item = &'a Signature<'db>;
    type IntoIter = std::slice::Iter<'a, Signature<'db>>;

    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}

impl<'db> VarianceInferable<'db> for &CallableSignature<'db> {
    // TODO: possibly need to replace self
    fn build_variance_term(self, context: &VarianceContext<'_, 'db>) -> VarianceTerm<'db> {
        VarianceTerm::join(
            context.db,
            self.overloads
                .iter()
                .map(|signature| signature.build_variance_term(context)),
        )
    }
}

/// The signature of one of the overloads of a callable.
#[derive(Clone, Debug, get_size2::GetSize, PartialEq, Eq, Hash, salsa::SalsaValue)]
pub struct Signature<'db> {
    /// The type variables bound by this signature, if it is generic. Variables captured from an
    /// enclosing scope are excluded.
    pub(crate) generic_context: Option<GenericContext<'db>>,

    /// The original definition associated with this function, if available.
    /// This is useful for locating and extracting docstring information for the signature.
    pub(crate) definition: Option<Definition<'db>>,

    /// Information that is only present for overloads or signatures with a bound receiver.
    extras: Option<Box<SignatureExtras<'db>>>,

    /// Parameters, in source order.
    ///
    /// The ordering of parameters in a valid signature must be: first positional-only parameters,
    /// then positional-or-keyword, then optionally the variadic parameter, then keyword-only
    /// parameters, and last, optionally the variadic keywords parameter. Parameters with defaults
    /// must come after parameters without defaults.
    ///
    /// We may get invalid signatures, though, and need to handle them without panicking.
    parameters: Parameters<'db>,

    /// Return type. If no annotation was provided, this is `Unknown`.
    pub(crate) return_ty: Type<'db>,
}

/// Signature data needed only for overload diagnostics, receiver binding, or `ParamSpec` values.
#[derive(Clone, Debug, get_size2::GetSize, PartialEq, Eq, Hash, salsa::SalsaValue)]
struct SignatureExtras<'db> {
    /// Position of this overload in the original function definition.
    ///
    /// Filtering, receiver binding, and partial application can leave a signature at a different
    /// position in the active overload list. Preserve its source position for call diagnostics.
    source_overload_index: Option<NonZeroU32>,

    /// The constraint introduced by binding an explicitly annotated receiver, if any.
    receiver_constraints: Option<ReceiverConstraints<'db>>,

    /// Whether this signature is part of the value assigned to a `ParamSpec`.
    ///
    /// `ParamSpecs` only match the parameter list of a callable, so the values assigned to them do
    /// not "have" return types. We store the return type as `Unknown`, since that is usually the
    /// correct interpretation when _forced_ to consider the non-existent return type. But many
    /// callers should instead _ignore_ the `return_ty` field of a `paramspec_value` — for
    /// instance, when visiting, mapping, or comparing types.
    is_paramspec_value: bool,
}

impl<'db> SignatureExtras<'db> {
    fn new(
        source_overload_index: Option<NonZeroU32>,
        receiver_constraints: Option<ReceiverConstraints<'db>>,
        is_paramspec_value: bool,
    ) -> Option<Box<Self>> {
        (source_overload_index.is_some() || receiver_constraints.is_some() || is_paramspec_value)
            .then(|| {
                Box::new(Self {
                    source_overload_index,
                    receiver_constraints,
                    is_paramspec_value,
                })
            })
    }
}

/// Receiver comparisons are evaluated in the inference scope of the call or signature relation.
#[derive(Clone, Debug, get_size2::GetSize, PartialEq, Eq, Hash, salsa::SalsaValue)]
struct ReceiverConstraints<'db> {
    impossible: bool,
    relations: Box<[(Type<'db>, Type<'db>)]>,
}

impl<'db> ReceiverConstraints<'db> {
    fn new(
        impossible: bool,
        relations: impl IntoIterator<Item = (Type<'db>, Type<'db>)>,
    ) -> Option<Self> {
        let constraints = Self {
            impossible,
            // Drop relations that hold even for subtyping. Keep direct type variables because
            // even an upper bound of `object` or a lower bound of `Never` can inform inference.
            relations: relations
                .into_iter()
                .filter(|&(receiver, annotation)| !Self::is_trivial(receiver, annotation, |_| true))
                .collect(),
        };
        (impossible || !constraints.relations.is_empty()).then_some(constraints)
    }

    fn is_trivial(
        receiver: Type<'db>,
        annotation: Type<'db>,
        is_inferable: impl Fn(BoundTypeVarInstance<'db>) -> bool,
    ) -> bool {
        (receiver == Type::Never || annotation == Type::object())
            && !matches!(receiver, Type::TypeVar(var) if is_inferable(var))
            && !matches!(annotation, Type::TypeVar(var) if is_inferable(var))
    }

    fn apply_type_mapping(
        &self,
        db: &'db dyn Db,
        type_mapping: &TypeMapping<'_, 'db>,
        tcx: TypeContext<'db>,
        visitor: &ApplyTypeMappingVisitor<'_, 'db>,
    ) -> Option<Self> {
        let relations = self.relations.iter().map(|&(receiver, annotation)| {
            (
                receiver.apply_type_mapping_impl(db, type_mapping, tcx, visitor),
                annotation.apply_type_mapping_impl(db, type_mapping, tcx, visitor),
            )
        });
        Self::new(self.impossible, relations)
    }

    fn requires_lazy_evaluation(
        &self,
        db: &'db dyn Db,
        checker: &TypeRelationChecker<'_, '_, 'db>,
    ) -> bool {
        self.types().any(|ty| {
            // Aliases can hide type variables; leave their evaluation to the checker.
            any_over_type(db, checker.env, ty, false, |ty| {
                matches!(ty, Type::TypeVar(_) | Type::TypeAlias(_))
            })
        })
    }

    fn types(&self) -> impl Iterator<Item = Type<'db>> + '_ {
        self.relations
            .iter()
            .flat_map(|&(receiver, annotation)| [receiver, annotation])
    }

    fn when_assignable<'c>(
        &self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        constraints: Construction<'_, 'c, 'db>,
        compare: impl Fn(Type<'db>, Type<'db>) -> ConstraintSet<'db, 'c>,
    ) -> ConstraintSet<'db, 'c> {
        if self.impossible {
            return ConstraintSet::never(constraints.builder);
        }
        self.relations
            .iter()
            .when_all(db, constraints, |&(receiver, annotation)| {
                // TODO: Also intersect nested receiver type variables, such as the `T` in
                // `self: list[T]`, with their valid specializations when constructing or solving
                // the receiver constraint set.
                let receiver_typevar = match annotation {
                    Type::TypeVar(typevar) => Some(typevar),
                    Type::TypeAlias(_) => annotation.resolve_type_alias(db).as_typevar(),
                    _ => None,
                };
                if receiver_typevar.is_some_and(|typevar| {
                    Signature::receiver_violates_typevar_domain(db, env, receiver, typevar)
                }) {
                    ConstraintSet::never(constraints.builder)
                } else {
                    compare(receiver, annotation)
                }
            })
    }
}

/// Whether one callable signature's parameters are compatible with another's.
pub(crate) enum ParameterConsistency<'db> {
    /// The parameters are compatible.
    Consistent,
    /// The parameters are incompatible, with context explaining the incompatibility.
    Inconsistent(ErrorContextTree<'db>),
}

/// Whether one callable signature's return type is compatible with another's.
pub(crate) enum ReturnTypeConsistency<'db> {
    /// The return types are compatible.
    Consistent,
    /// The return types are incompatible, with context explaining the incompatibility.
    Inconsistent(ErrorContextTree<'db>),
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub(crate) struct SignatureRelationKey<'db> {
    // Signature recursion for recursive protocols keeps revisiting the same method declarations
    // under ever-growing specializations. We key the guard on declaration identity so it can
    // break that active cycle, while synthetic `Callable[...]` signatures still fall through to
    // the ordinary relation logic because they do not carry definitions.
    source_definition: Definition<'db>,
    target_definition: Definition<'db>,
    relation: TypeRelation,
    // Recursive comparisons may introduce fresh copies of the same signature's type variables.
    // The active recursion guard must recognize the declaration pair across those scopes.
    collects_constraints: bool,
}

impl<'db> SignatureRelationKey<'db> {
    fn from_signatures(
        source: &Signature<'db>,
        target: &Signature<'db>,
        relation: TypeRelation,
        typevar_evaluation: TypeVarEvaluation,
    ) -> Option<Self> {
        Some(Self {
            source_definition: source.definition?,
            target_definition: target.definition?,
            relation,
            collects_constraints: typevar_evaluation.is_lazy(),
        })
    }
}

pub(crate) type SignatureRelationVisitor<'db> = ActiveRecursionDetector<SignatureRelationKey<'db>>;

pub(super) fn walk_signature<'db, V: super::visitor::TypeVisitor<'db> + ?Sized>(
    db: &'db dyn Db,
    signature: &Signature<'db>,
    visitor: &V,
) {
    if let Some(generic_context) = &signature.generic_context {
        walk_generic_context(db, *generic_context, visitor);
    }
    for ty in signature.receiver_constraint_types() {
        visitor.visit_type(db, ty);
    }
    for parameter in &signature.parameters {
        visitor.visit_parameter(db, parameter);
    }
    if !signature.is_paramspec_value() {
        visitor.visit_type(db, signature.return_ty);
    }
}

/// Describes how a `functools.partial(...)` call binds one overload's parameters.
///
/// `call/bind.rs` computes this from argument matching. Signature rewriting then consumes this
/// summary to synthesize the reduced callable that a partial object exposes.
#[derive(Clone, Debug)]
pub(crate) struct PartialApplication<'db> {
    positionally_bound: Box<[bool]>,
    keyword_defaults: Box<[Option<Type<'db>>]>,
    keyword_bound: Box<[bool]>,
}

impl<'db> PartialApplication<'db> {
    /// Creates an empty partial-application summary for a signature with `parameter_count`
    /// parameters.
    pub(crate) fn new(parameter_count: usize) -> Self {
        Self {
            positionally_bound: vec![false; parameter_count].into_boxed_slice(),
            keyword_defaults: vec![None; parameter_count].into_boxed_slice(),
            keyword_bound: vec![false; parameter_count].into_boxed_slice(),
        }
    }

    /// Marks the parameter at `parameter_index` as consumed by a positional binding.
    pub(crate) fn bind_positionally(&mut self, parameter_index: usize) {
        self.positionally_bound[parameter_index] = true;
    }

    /// Marks the parameter at `parameter_index` as bound by keyword and records the synthesized
    /// default type that should appear in the reduced signature, if any.
    pub(crate) fn bind_by_keyword(
        &mut self,
        parameter_index: usize,
        default_ty: Option<Type<'db>>,
    ) {
        self.keyword_bound[parameter_index] = true;
        self.keyword_defaults[parameter_index] = default_ty;
    }

    /// Returns `true` if the parameter at `parameter_index` is removed from the reduced signature
    /// because it was already supplied positionally to `functools.partial(...)`.
    pub(crate) fn is_positionally_bound(&self, parameter_index: usize) -> bool {
        self.positionally_bound[parameter_index]
    }

    fn keyword_default(&self, parameter_index: usize) -> Option<Type<'db>> {
        self.keyword_defaults[parameter_index]
    }

    fn is_keyword_bound(&self, parameter_index: usize) -> bool {
        self.keyword_bound[parameter_index]
    }
}

impl<'db> Signature<'db> {
    pub(crate) fn new(parameters: Parameters<'db>, return_ty: Type<'db>) -> Self {
        Self {
            generic_context: None,
            definition: None,
            extras: None,
            parameters,
            return_ty,
        }
    }

    pub(crate) fn new_generic(
        generic_context: Option<GenericContext<'db>>,
        parameters: Parameters<'db>,
        return_ty: Type<'db>,
    ) -> Self {
        Self {
            generic_context,
            definition: None,
            extras: None,
            parameters,
            return_ty,
        }
    }

    /// Registers a generated method's `Self` and connects class-scoped field annotations to it.
    pub(super) fn with_inferable_self(
        mut self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        self_typevar: BoundTypeVarInstance<'db>,
    ) -> Self {
        self.generic_context = Some(GenericContext::from_typevar_instances(
            db,
            env,
            self.generic_context
                .iter()
                .flat_map(|context| context.variables(db))
                .chain(std::iter::once(self_typevar)),
        ));
        self.apply_type_mapping_impl(
            db,
            &TypeMapping::BindSelf(SelfBinding::new(db, env, Type::TypeVar(self_typevar), None)),
            TypeContext::default(),
            &ApplyTypeMappingVisitor::new(env),
        )
    }

    pub(super) fn into_paramspec_value(mut self) -> Self {
        self.return_ty = Type::unknown();
        if let Some(extras) = self.extras.as_mut() {
            extras.is_paramspec_value = true;
        } else {
            self.extras = SignatureExtras::new(None, None, true);
        }
        self
    }

    fn is_paramspec_value(&self) -> bool {
        self.extras
            .as_ref()
            .is_some_and(|extras| extras.is_paramspec_value)
    }

    /// A captured parameter list refers to typevars owned by the surrounding call inference.
    /// Eager comparisons still use its generic context to simplify bounds for compatibility.
    fn local_generic_context(&self, evaluation: TypeVarEvaluation) -> Option<GenericContext<'db>> {
        self.generic_context
            .filter(|_| !evaluation.is_lazy() || !self.is_paramspec_value())
    }

    /// A dynamically callable value accepts arbitrary arguments and supplies no expected
    /// type for their expressions.
    pub(crate) fn dynamic(return_ty: Type<'db>) -> Self {
        let parameters = Parameters::new(
            [
                Parameter::variadic(Name::new_static("args")),
                Parameter::keyword_variadic(Name::new_static("kwargs")),
            ],
            ParametersKind::Gradual,
        );
        Self::new(parameters, return_ty)
    }

    /// Return a typed signature from a function definition.
    pub(super) fn from_function(
        db: &'db dyn Db,
        pep695_generic_context: Option<GenericContext<'db>>,
        definition: Definition<'db>,
        function_node: &ast::StmtFunctionDef,
        has_implicitly_positional_first_parameter: bool,
        return_callable_typevar_scope: ReturnCallableTypeVarScope,
    ) -> Self {
        let file = definition.program_file(db);
        let index = semantic_index(db, file);
        // All annotations in a signature are inferred together, either in the type-parameter
        // scope or in the function's deferred definition. An unannotated signature needs neither.
        let inference = LazyCell::new(|| {
            if function_node.type_params.is_some() {
                let scope =
                    index.node_scope(NodeWithScopeRef::FunctionTypeParameters(function_node));
                Either::Left(infer_complete_scope_types(db, scope.to_scope_id(db, file)))
            } else {
                Either::Right(infer_deferred_types(db, definition))
            }
        });
        let annotation = |expression: &ast::Expr| match *inference {
            Either::Left(types) => (
                types.expression_type(expression),
                types.type_expression_flags(expression),
            ),
            Either::Right(types) => (
                types.expression_type(expression),
                types.type_expression_flags(expression),
            ),
        };
        let parameters = Parameters::from_parameters(
            db,
            index,
            function_node.parameters.as_ref(),
            has_implicitly_positional_first_parameter,
            &annotation,
        );
        let return_ty = function_node
            .returns
            .as_deref()
            .map(|returns| annotation(returns).0)
            .unwrap_or_else(Type::unknown);
        let legacy_generic_context =
            GenericContext::from_function_params(db, definition, &parameters, return_ty);
        let full_generic_context = GenericContext::merge_pep695_and_legacy(
            db,
            pep695_generic_context,
            legacy_generic_context,
        );

        let (generic_context, return_ty) = match return_callable_typevar_scope {
            ReturnCallableTypeVarScope::Lexical => (full_generic_context, return_ty),
            ReturnCallableTypeVarScope::Public => {
                // Look for any typevars bound by this function that are only mentioned in a
                // Callable return type. (We do this after merging the legacy and PEP-695 contexts
                // because we need to apply this heuristic to PEP-695 typevars as well.)
                GenericContext::remove_callable_only_typevars(
                    db,
                    full_generic_context,
                    &parameters,
                    return_ty,
                    definition,
                )
            }
        };

        Self {
            generic_context,
            definition: Some(definition),
            extras: None,
            parameters,
            return_ty,
        }
    }

    /// Returns the binding referenced by a direct `P.args` or `P.kwargs` variadic parameter.
    ///
    /// Returns `None` if this signature has no `ParamSpec` component parameters, or if none of
    /// their `ParamSpec`s has the same identity as `typevar`.
    ///
    /// This also exposes captured bindings that are intentionally absent from the function's own
    /// generic context.
    pub(super) fn paramspec_component_binding(
        &self,
        db: &'db dyn Db,
        typevar: TypeVarInstance<'db>,
    ) -> Option<BoundTypeVarInstance<'db>> {
        self.parameters
            .paramspec_component_bindings(db)
            .find(|bound| bound.typevar(db).identity(db) == typevar.identity(db))
    }

    /// Returns the signature which accepts any parameters and returns an `Unknown` type.
    pub(crate) fn unknown() -> Self {
        Self::new(Parameters::unknown(), Type::unknown())
    }

    /// Return the "bottom" signature, subtype of all other fully-static signatures.
    pub(crate) fn bottom() -> Self {
        Self::new(Parameters::bottom(), Type::Never)
    }

    /// Returns whether this is the bottom signature, which is assignable to all other signatures.
    /// (It accepts all parameter lists, and returns `Never`.)
    fn is_bottom(&self) -> bool {
        self.return_ty.is_never()
            && self.parameters.is_bottom()
            && self.receiver_constraints().is_none()
    }

    /// Returns whether this is the top signature, which is assignable from all other signatures.
    /// (It permits no calls, and has return type `object`.)
    fn is_top(&self) -> bool {
        self.return_ty.is_object()
            && self.parameters.is_top()
            && self.receiver_constraints().is_none()
    }

    /// Returns `true` if `Self` should be hidden from the generic context display.
    ///
    /// `Self` is hidden if it does not appear in:
    /// 1. The return type
    /// 2. Any explicitly annotated parameter (not inferred)
    pub(crate) fn should_hide_self_from_display(
        &self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
    ) -> bool {
        !self.return_ty.contains_self(db, env)
            && !self.parameters().iter().any(|p| {
                p.should_annotation_be_displayed() && p.annotated_type().contains_self(db, env)
            })
    }

    fn with_inherited_generic_context(
        mut self,
        db: &'db dyn Db,
        inherited_generic_context: GenericContext<'db>,
    ) -> Self {
        match self.generic_context.as_mut() {
            Some(generic_context) => {
                *generic_context = generic_context.merge(db, inherited_generic_context);
            }
            None => {
                self.generic_context = Some(inherited_generic_context);
            }
        }
        self
    }

    fn cycle_normalized(
        &self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        previous: &Self,
        cycle: &salsa::Cycle,
    ) -> Self {
        let return_ty = self
            .return_ty
            .cycle_normalized(db, env, previous.return_ty, cycle);

        let parameters = if self.parameters.len() == previous.parameters.len() {
            Parameters::new(
                self.parameters
                    .iter()
                    .zip(previous.parameters.iter())
                    .map(|(curr, prev)| curr.cycle_normalized(db, env, prev, cycle))
                    .collect::<Box<[_]>>(),
                self.parameters.kind(),
            )
        } else {
            debug_assert_eq!(previous.parameters, Parameters::bottom());
            self.parameters.clone()
        };

        Self {
            generic_context: self.generic_context,
            definition: self.definition,
            extras: self.extras.clone(),
            parameters,
            return_ty,
        }
    }

    fn recursive_type_normalized_impl(
        &self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        div: Type<'db>,
        nested: bool,
    ) -> Option<Self> {
        let return_ty = if nested {
            self.return_ty
                .recursive_type_normalized_impl(db, env, div, true)?
        } else {
            self.return_ty
                .recursive_type_normalized_impl(db, env, div, true)
                .unwrap_or(div)
        };
        let parameters = {
            let mut parameters = Vec::with_capacity(self.parameters.len());
            for param in &self.parameters {
                parameters.push(param.recursive_type_normalized_impl(db, env, div, nested)?);
            }
            Parameters::new(parameters, self.parameters.kind())
        };
        Some(Self {
            generic_context: self.generic_context,
            definition: self.definition,
            extras: self.extras.clone(),
            parameters,
            return_ty,
        })
    }

    pub(super) fn apply_type_mapping_impl<'a>(
        &self,
        db: &'db dyn Db,
        type_mapping: &TypeMapping<'a, 'db>,
        tcx: TypeContext<'db>,
        visitor: &ApplyTypeMappingVisitor<'_, 'db>,
    ) -> Self {
        Self {
            generic_context: self.generic_context.and_then(|context| {
                type_mapping.update_signature_generic_context(db, context, visitor)
            }),
            definition: self.definition,
            extras: SignatureExtras::new(
                self.source_overload_index_raw(),
                self.map_receiver_constraints(db, type_mapping, tcx, visitor),
                self.is_paramspec_value(),
            ),
            parameters: self
                .parameters
                .apply_type_mapping_impl(db, type_mapping, tcx, visitor),
            return_ty: if self.is_paramspec_value() {
                self.return_ty
            } else {
                self.return_ty
                    .apply_type_mapping_impl(db, type_mapping, tcx, visitor)
            },
        }
    }

    pub(crate) fn freshen_bound_typevars(
        &self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        delta: u32,
    ) -> Self {
        let Some(context) = self.generic_context else {
            return self.clone();
        };
        self.freshen_context(db, env, context, TypeVarFreshening::Offset(delta))
    }

    fn freshen_context(
        &self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        generic_context: GenericContext<'db>,
        freshening: TypeVarFreshening<'db>,
    ) -> Self {
        self.apply_type_mapping_impl(
            db,
            &TypeMapping::FreshenBoundTypeVars {
                generic_context,
                freshening,
            },
            TypeContext::default(),
            &ApplyTypeMappingVisitor::new(env),
        )
    }

    /// Keep incoming class arguments separate from this method's own type parameters.
    fn freshen_for_owner_specialization(
        &self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        specialization: Specialization<'db>,
    ) -> Self {
        let Some(generic_context) = self.generic_context else {
            return self.clone();
        };
        let arguments = specialization
            .generic_context(db)
            .variables(db)
            .zip(specialization.types(db))
            .filter_map(|(parameter, &argument)| {
                (argument
                    .as_typevar()
                    .is_none_or(|var| !var.is_same_typevar_as(db, parameter)))
                .then_some(argument)
            });
        if let Some(delta) = freshening_delta(db, arguments, generic_context) {
            // Accessing `Box[T]` inside `Box.method[T]` must keep the class argument separate
            // from the projected method's local T. Rename the method's binders before
            // substituting the class arguments, while those occurrences are distinguishable.
            self.freshen_bound_typevars(db, env, delta)
        } else {
            // Identity substitutions introduce no new occurrences. A different nonce already
            // distinguishes two occurrences; freshening just because they share a declaration
            // would introduce unbounded new identities during recursive member projection.
            self.clone()
        }
    }

    fn types_for_freshening(&self, db: &'db dyn Db) -> impl Iterator<Item = Type<'db>> {
        let typevars = self
            .generic_context
            .into_iter()
            .flat_map(|context| context.variables(db))
            .map(Type::TypeVar);
        let parameters = self.parameters.iter().flat_map(|parameter| {
            std::iter::once(parameter.annotated_type()).chain(parameter.eager_default_type())
        });
        typevars
            .chain(self.receiver_constraint_types())
            .chain(parameters)
            .chain(std::iter::once(self.return_ty))
    }

    pub(crate) fn find_legacy_typevars_impl(
        &self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        binding_context: Option<Definition<'db>>,
        typevars: &mut FxOrderSet<BoundTypeVarInstance<'db>>,
        visitor: &FindLegacyTypeVarsVisitor<'db>,
    ) {
        for ty in self.receiver_constraint_types() {
            ty.find_legacy_typevars_impl(db, env, binding_context, typevars, visitor);
        }
        for param in &self.parameters {
            param.annotated_type().find_legacy_typevars_impl(
                db,
                env,
                binding_context,
                typevars,
                visitor,
            );
            if let Some(ty) = param.eager_default_type() {
                ty.find_legacy_typevars_impl(db, env, binding_context, typevars, visitor);
            }
        }
        self.return_ty
            .find_legacy_typevars_impl(db, env, binding_context, typevars, visitor);
    }

    /// Return the parameters in this signature.
    pub(crate) fn parameters(&self) -> &Parameters<'db> {
        &self.parameters
    }

    /// Adjusts just the part of this overload identified by the first failed check.
    /// Returns `None` if we can't isolate that change.
    ///
    /// Comparing the adjusted signature with the target tells us whether the rest of
    /// the overload matches, even if the original comparison stopped at its return type.
    fn with_mismatch_resolved(&self, target: &Self, reason: &ErrorContext<'db>) -> Option<Self> {
        // Clear the definition so the recursion guard can distinguish the adjusted
        // signature from the original declaration.
        let source = self.clone().with_definition(None);
        if matches!(reason, ErrorContext::IncompatibleReturnTypes { .. }) {
            return Some(source.with_return_type(target.return_ty));
        }
        if !self.parameters.is_standard() || !target.parameters.is_standard() {
            return None;
        }

        let mut parameters = self.parameters.as_slice().to_vec();
        match reason {
            ErrorContext::IncompatibleParameterTypes {
                parameter,
                target: ty,
                ..
            } => {
                let index = target.parameters.index_of(parameter)?;
                let expected = target.parameters.get(index)?;
                let (position, _) = match expected.kind() {
                    ParameterKind::PositionalOnly { .. }
                    | ParameterKind::PositionalOrKeyword { .. } => self
                        .parameters
                        .variadic()
                        .map(|(i, param)| (index.min(i), param))
                        .unwrap_or((index, expected)),
                    ParameterKind::KeywordOnly { name, .. } => self
                        .parameters
                        .keyword_by_name(name)
                        .or_else(|| self.parameters.keyword_variadic())?,
                    ParameterKind::Variadic { .. } => self.parameters.variadic()?,
                    ParameterKind::KeywordVariadic { .. } => self.parameters.keyword_variadic()?,
                };
                parameters.get_mut(position)?.annotated_type = *ty;
            }
            ErrorContext::ParameterMustAcceptKeywordArguments { target_name, .. }
            | ErrorContext::ParameterNameMismatch { target_name, .. } => {
                let (index, expected) = target.parameters.keyword_by_name(target_name)?;
                let (position, _) = if expected.is_keyword_only() {
                    self.parameters.positional_only_by_name(target_name)?
                } else {
                    (index, expected)
                };
                let parameter = parameters.get_mut(position)?;
                parameter.kind = ParameterKind::PositionalOrKeyword {
                    name: target_name.clone(),
                    default_type: parameter.default(),
                };
            }
            ErrorContext::ParameterMustAcceptPositionalArguments { name } => {
                let (index, _) = self.parameters.keyword_by_name(name)?;
                let parameter = parameters.get_mut(index)?;
                parameter.kind = ParameterKind::PositionalOrKeyword {
                    name: name.clone(),
                    default_type: parameter.default(),
                };
            }
            ErrorContext::ExtraRequiredParameter { parameter }
            | ErrorContext::RequiredParameterMustHaveDefault { parameter } => {
                let index = self.parameters.index_of(parameter)?;
                let parameter = parameters.get_mut(index)?;
                if parameter.is_variadic() || parameter.is_keyword_variadic() {
                    return None;
                }
                *parameter = parameter.clone().with_default_type(Type::unknown());
            }
            ErrorContext::MissingParameter { parameter } => {
                let index = target.parameters.index_of(parameter)?;
                parameters.insert(
                    index.min(parameters.len()),
                    target.parameters.get(index)?.clone(),
                );
            }
            ErrorContext::MissingVariadicPositionalParameter => {
                let (index, parameter) = target.parameters.variadic()?;
                parameters.insert(index.min(parameters.len()), parameter.clone());
            }
            ErrorContext::MissingVariadicKeywordParameter => {
                parameters.push(target.parameters.keyword_variadic()?.1.clone());
            }
            _ => return None,
        }
        Some(source.with_parameters(Parameters::standard(parameters)))
    }

    fn single_required_positional_parameter_type(&self) -> Option<Type<'db>> {
        match self.parameters.as_slice() {
            [parameter] if parameter.is_positional() && !parameter.has_default() => {
                Some(parameter.annotated_type())
            }
            _ => None,
        }
    }

    /// Aggregation checks only parameter and return types. A receiver check must hold
    /// unconditionally and contribute no inference bounds. A `ParamSpec` value has no
    /// meaningful return type.
    fn supports_overload_aggregation(&self, db: &'db dyn Db, inferable: TypeVarSet<'db>) -> bool {
        !self.is_paramspec_value()
            && self.receiver_constraints().is_none_or(|constraints| {
                !constraints.impossible
                    && constraints.relations.iter().all(|&(receiver, annotation)| {
                        ReceiverConstraints::is_trivial(receiver, annotation, |var| {
                            var.is_inferable(db, inferable)
                                || var.is_inferable(db, self.inferable_typevars(db))
                        })
                    })
            })
    }

    /// Restrict the base signature to positional calls for parameters whose keyword name
    /// is lost in every overriding overload. This comparison-only signature may contain
    /// a positional-only parameter after a positional-or-keyword parameter so that we
    /// can still check keyword calls for the names that the override retains.
    pub(super) fn with_relaxed_override_keywords(
        &self,
        overriding: &CallableSignature<'db>,
    ) -> Self {
        let mut adapted = self.clone();
        for (index, parameter) in self.parameters.positional().enumerate() {
            let ParameterKind::PositionalOrKeyword { name, default_type } = parameter.kind() else {
                continue;
            };
            if overriding.iter().all(|signature| {
                let parameters = signature.parameters();
                parameters.get_positional(index).is_some_and(|positional| {
                    // Keep the keyword requirement if it can bind to a named parameter or
                    // to **kwargs without also needing a positional argument in its slot.
                    // In that case normal assignability must still check the keyword's type.
                    parameters.keyword_by_name(name).is_none()
                        && !(parameters.keyword_variadic().is_some() && positional.has_default())
                        && positional.keyword_name().is_none_or(|keyword| {
                            self.parameters.keyword_by_name(keyword).is_none()
                                && self.parameters.keyword_variadic().is_none()
                        })
                })
            }) {
                Arc::make_mut(&mut adapted.parameters.data).value[index].kind =
                    ParameterKind::PositionalOnly {
                        name: Some(name.clone()),
                        default_type: *default_type,
                    };
                // Recursive comparisons of the declarations must use their original signatures.
                adapted.definition = None;
            }
        }
        adapted
    }

    pub(super) fn with_nominal_protocol_receiver(
        &self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        origin: ClassLiteral<'db>,
        self_type: Type<'db>,
    ) -> Option<Self> {
        if !self.has_explicit_positional_receiver_annotation() {
            return None;
        }
        let receiver = self
            .parameters
            .get(0)?
            .annotated_type()
            .resolve_type_alias(db);
        let protocol = receiver.as_protocol_instance()?;
        if protocol.materialization_kind(db).is_some()
            || protocol.class_origin(db)?.class_literal(db) != origin
        {
            return None;
        }
        // The receiver is implicit at call sites, so its name and default do not participate
        // in signature compatibility.
        let receiver = Parameter::positional_only(None)
            .with_annotated_type(Type::NominalInstance(protocol.nominal_origin_instance(db)?));
        let parameters = self.parameters.with_transformed_parameters(
            std::iter::once(receiver).chain(self.parameters.iter().skip(1).cloned()),
        );
        Some(
            self.clone()
                .with_parameters(parameters)
                .apply_type_mapping_impl(
                    db,
                    &TypeMapping::BindSelf(SelfBinding::new(
                        db,
                        env,
                        self_type,
                        self.definition.map(BindingContext::Definition),
                    )),
                    TypeContext::default(),
                    &ApplyTypeMappingVisitor::new(env),
                ),
        )
    }

    /// Adds an implicit annotation to the first parameter of this signature, if that parameter is
    /// positional and does not already have an annotation. We do not check whether that's the
    /// right thing to do! The caller must determine whether the first parameter is actually a
    /// `self` or `cls` parameter, and must determine the correct type to use as the implicit
    /// annotation.
    pub(crate) fn add_implicit_self_annotation(
        &mut self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        self_type: impl FnOnce() -> Option<Type<'db>>,
    ) {
        if let Some(first_parameter) = self.parameters.data.value.first()
            && first_parameter.is_positional()
            && first_parameter.annotated_type.is_unknown()
            && first_parameter.inferred_annotation
            && let Some(self_type) = self_type()
            && let Some(first_parameter) =
                Arc::make_mut(&mut self.parameters.data).value.first_mut()
        {
            first_parameter.annotated_type = self_type;

            // If we've added an implicit `self` annotation, we might need to update the
            // signature's generic context, too. (The generic context should include any synthetic
            // typevars created for `typing.Self`, even if the `typing.Self` annotation was added
            // implicitly.)
            let self_typevar = match self_type {
                Type::TypeVar(self_typevar) => Some(self_typevar),
                Type::SubclassOf(subclass_of) => subclass_of.into_type_var(),
                _ => None,
            };

            if let Some(self_typevar) = self_typevar {
                match self.generic_context.as_mut() {
                    Some(generic_context)
                        if generic_context
                            .binds_typevar(db, self_typevar.typevar(db))
                            .is_some() => {}
                    Some(generic_context) => {
                        *generic_context = GenericContext::from_typevar_instances(
                            db,
                            env,
                            std::iter::once(self_typevar).chain(generic_context.variables(db)),
                        );
                    }
                    None => {
                        self.generic_context = Some(GenericContext::from_typevar_instances(
                            db,
                            env,
                            std::iter::once(self_typevar),
                        ));
                    }
                }
            }
        }
    }

    /// Return the definition associated with this signature, if any.
    pub(crate) fn definition(&self) -> Option<Definition<'db>> {
        self.definition
    }

    pub(crate) fn bind_self(
        &self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        self_type: Option<Type<'db>>,
    ) -> Self {
        self.bind_self_with_receiver(db, env, self_type, self_type)
    }

    /// Binds the receiver while preserving the relation between its runtime type and annotation.
    ///
    /// `typing_self_type` is used separately to replace `typing.Self`; it differs from
    /// `receiver_type` for class methods.
    pub(crate) fn bind_self_with_receiver(
        &self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        receiver_type: Option<Type<'db>>,
        typing_self_type: Option<Type<'db>>,
    ) -> Self {
        // A fixed unpacked tuple has a known first positional argument, even though it is
        // declared with `*args`. Expand it before consuming the receiver.
        let binding_parameters = if self.parameters.get(0).is_some_and(|parameter| {
            parameter.is_variadic()
                && parameter.has_starred_annotation()
                && parameter
                    .annotated_type()
                    .exact_tuple_instance_spec(db)
                    .is_some_and(|tuple| matches!(tuple.as_ref(), Tuple::Fixed(_)))
        }) {
            self.parameters.expand_starred_variadic_annotations(db)
        } else {
            self.parameters.clone()
        };
        let removed_receiver = binding_parameters
            .get(0)
            .is_some_and(Parameter::is_positional);
        let first_parameter = binding_parameters.get(0);
        let explicit_receiver = first_parameter.filter(|parameter| {
            (parameter.is_positional()
                || (parameter.is_variadic() && !parameter.has_starred_annotation()))
                && !parameter.inferred_annotation
        });
        // If no parameter can receive the implicit positional argument, keep the signature
        // for bound-method diagnostics but make it incompatible with callable contracts.
        let impossible_receiver = binding_parameters.is_standard()
            && !removed_receiver
            && !first_parameter.is_some_and(Parameter::is_variadic);

        // TODO: Binding a receiver through a variable-length unpacked tuple needs to account for
        // its possible positional prefixes and suffixes.
        let mut parameters = if removed_receiver {
            binding_parameters.without_first()
        } else {
            binding_parameters.clone()
        };
        let mut return_ty = self.return_ty;
        let binding_context = self.definition.map(BindingContext::Definition);
        let self_mapping = |self_type| {
            // In `P[Self].method`, the owner argument and the method's own `Self` can have
            // the same declaration. Only the occurrence bound by this signature is the receiver.
            if let Some(context) = self.generic_context
                && let Some(typevar) = context.variables(db).find(|typevar| {
                    Some(typevar.binding_context(db)) == binding_context
                        && typevar.typevar(db).is_self(db)
                })
            {
                TypeMapping::ApplySpecialization(ApplySpecialization::Single(
                    typevar,
                    self_type,
                    AliasPolicy::Expand,
                ))
            } else {
                TypeMapping::BindSelf(SelfBinding::new(db, env, self_type, binding_context))
            }
        };
        let receiver_constraint = ReceiverConstraints::new(
            impossible_receiver,
            explicit_receiver.map(|parameter| {
                let receiver = receiver_type.unwrap_or_else(|| {
                    Type::TypeVar(BoundTypeVarInstance::synthetic_self(
                        db,
                        SelfTypeVarOrigin::ReceiverPlaceholder,
                        Type::object(),
                        BindingContext::Synthetic(env.program(db)),
                    ))
                });
                let annotation = if let Some(typing_self_type) = typing_self_type {
                    let mapping = self_mapping(typing_self_type);
                    parameter.annotated_type().apply_type_mapping(
                        db,
                        env,
                        &mapping,
                        TypeContext::default(),
                    )
                } else {
                    parameter.annotated_type()
                };
                (receiver, annotation)
            }),
        );
        let receiver_constraints =
            merge_receiver_constraints(self.receiver_constraints(), receiver_constraint.as_ref());
        if let Some(self_type) = typing_self_type
            && self.needs_self_mapping(db, env, parameters.as_slice())
        {
            let self_mapping = self_mapping(self_type);
            parameters = parameters.apply_type_mapping_impl(
                db,
                &self_mapping,
                TypeContext::default(),
                &ApplyTypeMappingVisitor::new(env),
            );
            return_ty =
                return_ty.apply_type_mapping(db, env, &self_mapping, TypeContext::default());
        }
        Self {
            generic_context: self
                .generic_context
                .and_then(|generic_context| generic_context.remove_self(db, binding_context)),
            definition: self.definition,
            extras: SignatureExtras::new(
                self.source_overload_index_raw(),
                receiver_constraints,
                self.is_paramspec_value(),
            ),
            parameters,
            return_ty,
        }
    }

    /// Returns whether a concrete receiver violates a direct receiver type variable's domain.
    ///
    /// Unbounded or non-concrete receivers do not provably violate the domain and return `false`,
    /// leaving the original receiver relation available to normal inference. Transparent PEP 695
    /// receiver aliases are resolved by the caller before this check.
    ///
    /// ```python
    /// class C:
    ///     def method[T: int](self: T) -> None: ...
    /// ```
    fn receiver_violates_typevar_domain(
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        receiver: Type<'db>,
        typevar: BoundTypeVarInstance<'db>,
    ) -> bool {
        let Some(domain) = typevar.typevar(db).bound_or_constraints(db, env) else {
            return false;
        };
        if receiver.has_typevar(db, env) {
            return false;
        }

        !match domain {
            TypeVarBoundOrConstraints::UpperBound(bound) => {
                receiver.is_assignable_to(db, env, bound.top_materialization(db, env))
            }
            TypeVarBoundOrConstraints::Constraints(constraints) => {
                constraints.elements(db).iter().any(|constraint| {
                    receiver.is_assignable_to(db, env, constraint.top_materialization(db, env))
                })
            }
        }
    }

    /// Specializes this signature using the type variables determined by its bound receiver.
    ///
    /// Matching the receiver can constrain type variables that occur elsewhere in the signature.
    /// Exact bounds determine an unambiguous specialization; one-sided constraints remain
    /// available to normal call inference. A `ParamSpec` can capture multiple overloads, so one
    /// signature can expand into several. The receiver remains in each returned signature so
    /// bound-method calls can still check it and report receiver-related diagnostics.
    pub(crate) fn specialize_for_bound_receiver(
        &self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        receiver_type: Type<'db>,
        typing_self_type: Type<'db>,
    ) -> Option<CallableSignature<'db>> {
        let bound_signature =
            self.bind_self_with_receiver(db, env, Some(receiver_type), Some(typing_self_type));
        let Some(receiver_constraints) = bound_signature.receiver_constraints() else {
            return Some(CallableSignature::single(self.clone()));
        };

        let inferable = self.inferable_typevars(db);
        let constraints = ConstraintSetBuilder::new();
        let budget = ConstructionBudget::default();
        let build = constraints.with_budget(&budget);
        let when = receiver_constraints.when_assignable(db, env, build, |receiver, annotation| {
            // A stand-alone receiver check has no active signature comparison to reuse.
            let Some(when) = receiver.inference_relation(
                db,
                env,
                annotation,
                inferable,
                ConstraintProvenance::INFERRED,
            ) else {
                return ConstraintSet::BudgetExceeded;
            };
            build.load_with_provenance(db, env, &when, ConstraintProvenance::INFERRED)
        });

        match when.try_solution_count_up_to(db, env, inferable, 2, &budget) {
            Ok(Some(0)) => return None,
            Ok(Some(1)) => {}
            // Each receiver path can leave a different type variable unconstrained. Preserve the
            // original relation when there are multiple paths or we cannot finish the search.
            _ => return Some(CallableSignature::single(self.clone())),
        }

        let Some(generic_context) = self.generic_context else {
            return Some(CallableSignature::single(self.clone()));
        };

        let mut builder = SpecializationBuilder::new(db, env, &constraints, generic_context);
        builder.add_constraint_set(when).ok()?;
        let concrete_class_receiver =
            matches!(receiver_type, Type::ClassLiteral(_) | Type::GenericAlias(_));
        let callable_receiver = generic_context
            .variables(db)
            .any(|typevar| typevar.is_paramspec(db))
            && receiver_type.try_upcast_to_callable(db, env).is_some();
        let specialization = builder.build_merged_with(|typevar, bounds| {
            if let Some(bounds) = bounds
                && bounds.as_exact(db, env).is_some()
                && let Some(solution) =
                    CandidateSolutions::default_solve(db, env, &constraints, bounds).as_type()
            {
                return Some(solution);
            }

            // A callable receiver supplies its parameter list even when the bound method uses
            // the ParamSpec only in contravariant parameter positions.
            if let Some(bounds) = bounds
                && (concrete_class_receiver || callable_receiver)
                && (typevar.is_paramspec(db)
                    || bound_signature
                        .variance_of(db, env, typevar.identity(db))
                        .evaluate(db)
                        .is_covariant())
                && bounds
                    .inference_lower()
                    .is_some_and(|lower| !lower.is_never())
                && let Some(solution) =
                    CandidateSolutions::default_solve(db, env, &constraints, bounds).as_type()
            {
                return Some(solution);
            }

            Some(Type::TypeVar(typevar))
        });

        let type_mapping =
            TypeMapping::ApplySpecialization(ApplySpecialization::specialization(specialization));
        let mut specialized = CallableSignature::single(self.clone()).apply_type_mapping_impl(
            db,
            &type_mapping,
            TypeContext::default(),
            &ApplyTypeMappingVisitor::new(env),
        );

        // The captured `ParamSpec` can carry overload indices from another callable. Keep
        // this method's overload index so call diagnostics refer to the correct declaration.
        for signature in &mut specialized.overloads {
            signature.set_source_overload_index(self.source_overload_index_raw());
        }

        Some(specialized)
    }

    /// Returns `true` if this signature's first parameter can accept the bound `self` type.
    ///
    /// This is used to prune impossible overloads when a method is bound to a concrete receiver.
    /// If a signature has no positional first parameter, we conservatively keep it.
    fn can_bind_self_to(
        &self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        self_type: Type<'db>,
    ) -> bool {
        // A dynamic receiver might be compatible with any explicit receiver annotation.
        if self_type.is_dynamic() {
            return true;
        }

        // Without a first parameter, there is no receiver annotation to check.
        let Some(first_parameter) = self.parameters.get(0) else {
            return true;
        };

        // If there is no positional receiver, this signature cannot be pruned based on `self`.
        if !first_parameter.is_positional() {
            return true;
        }

        // Inferred receiver annotations describe the method owner, rather than constraining which
        // overload is exposed for a bound receiver. Only explicit receiver annotations can prune.
        if first_parameter.inferred_annotation {
            return true;
        }

        let mut expected_self_ty = first_parameter.annotated_type();
        let accepts_any_or_exact_self =
            |ty: Type<'db>| ty.is_dynamic() || ty.is_object() || ty == self_type;

        // Avoid the more expensive normalization below for receiver annotations that already
        // accept all values, or already exactly match the bound receiver.
        if accepts_any_or_exact_self(expected_self_ty) {
            return true;
        }

        expected_self_ty = expected_self_ty.bind_self_typevars(db, env, self_type);

        // `Self` binding can make the receiver annotation trivially compatible.
        if accepts_any_or_exact_self(expected_self_ty) {
            return true;
        }

        // A specialized receiver can make generic receiver annotations concrete enough to compare.
        if let Some((_, self_specialization)) = self_type.class_specialization(db, env) {
            expected_self_ty =
                expected_self_ty.apply_optional_specialization(db, Some(self_specialization));

            // Specialization can also make the receiver annotation trivially compatible.
            if accepts_any_or_exact_self(expected_self_ty) {
                return true;
            }
        }

        let constraints = ConstraintSetBuilder::new();
        let inferable = self.inferable_typevars(db);
        self_type
            .when_assignable_to(
                db,
                env,
                expected_self_ty,
                constraints.unlimited(),
                inferable,
            )
            .is_always_satisfied(db, env, inferable)
    }

    pub(crate) fn has_explicit_positional_receiver_annotation(&self) -> bool {
        self.parameters
            .get(0)
            .is_some_and(|parameter| parameter.is_positional() && !parameter.inferred_annotation)
    }

    /// Returns whether the receiver can determine a method type variable used elsewhere.
    ///
    /// Receiver-only variables cannot affect the rest of the signature, class type variables are
    /// handled by class or constructor inference, and `typing.Self` is handled by receiver binding.
    pub(crate) fn has_receiver_determined_method_typevar(
        &self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
    ) -> bool {
        let Some(receiver) = self
            .parameters
            .get(0)
            .filter(|parameter| parameter.is_positional() && !parameter.inferred_annotation)
        else {
            return false;
        };
        let Some(generic_context) = self.generic_context else {
            return false;
        };
        let Some(definition) = self.definition else {
            return false;
        };
        let annotation = receiver.annotated_type();

        let mut typevars = match annotation {
            Type::TypeVar(typevar) => Either::Left(std::iter::once(typevar)),
            Type::SubclassOf(subclass) if let Some(typevar) = subclass.into_type_var() => {
                Either::Left(std::iter::once(typevar))
            }
            _ => Either::Right(generic_context.variables(db)),
        };

        typevars.any(|typevar| {
            let variable = typevar.typevar(db);
            let identity = variable.identity(db);

            typevar.binding_context(db).definition() == Some(definition)
                && !variable.is_self(db)
                && annotation.references_typevar_through_aliases(db, env, identity)
                && (self
                    .return_ty
                    .references_typevar_through_aliases(db, env, identity)
                    || self.parameters.iter().skip(1).any(|parameter| {
                        parameter
                            .annotated_type()
                            .references_typevar_through_aliases(db, env, identity)
                    }))
        })
    }

    pub(crate) fn has_implicit_positional_receiver_annotation(&self) -> bool {
        self.parameters
            .get(0)
            .is_some_and(|parameter| parameter.is_positional() && parameter.inferred_annotation)
    }

    /// Returns the receiver's `Self` type variable if it is unused in the rest of the signature.
    fn unused_self_typevar(
        &self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
    ) -> Option<BoundTypeVarInstance<'db>> {
        let (receiver, parameters) = self.parameters.as_slice().split_first()?;
        let typevar = match receiver.annotated_type() {
            Type::TypeVar(typevar) => typevar,
            Type::SubclassOf(subclass) => subclass.into_type_var()?,
            _ => return None,
        };
        (receiver.is_positional()
            && typevar.typevar(db).is_self(db)
            && !self.needs_self_mapping(db, env, parameters))
        .then_some(typevar)
    }

    /// Replaces an unused implicit `Self` receiver with its upper bound.
    pub(super) fn with_unused_self_upper_bound(
        &self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
    ) -> Option<Self> {
        let context = self.generic_context?;
        if context.len(db) != 1 || !self.has_implicit_positional_receiver_annotation() {
            return None;
        }
        let self_typevar = self.unused_self_typevar(db, env)?;
        if !context.contains(db, self_typevar.identity(db)) {
            return None;
        }

        let bound = self_typevar.typevar(db).upper_bound(db, env)?;
        let mut signature = self.clone();
        let receiver = Arc::make_mut(&mut signature.parameters.data)
            .value
            .first_mut()?;
        receiver.annotated_type = match receiver.annotated_type() {
            Type::SubclassOf(_) => bound.to_meta_type(db, env),
            _ => bound,
        };
        signature.generic_context = None;
        Some(signature)
    }

    /// Binds the `Self` receiver if it is unused in the rest of the signature.
    ///
    /// This is purely a performance optimization. Eagerly binding the type of `Self` prevents
    /// unnecessary work from being performed by the constraint solver.
    pub(super) fn bind_unused_self(
        &self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        self_type: Type<'db>,
    ) -> Option<Self> {
        let context = self.generic_context?;
        let self_typevar = self.unused_self_typevar(db, env)?;

        // Also ensure that the receiver satisfies the upper bound of `Self`.
        let bound = self_typevar.typevar(db).upper_bound(db, env)?;
        if !self_type.is_assignable_to(db, env, bound) {
            return None;
        }

        // And that `Self` is not referenced by any other type variable, in which case removing it
        // from the generic context may leave it unspecialized.
        //
        // TODO: References to `Self` inside of bounds or defaults should not generally be permitted
        // in the first place, but we still avoid leaving dangling references to `Self` out of principle.
        for typevar in context.variables(db) {
            if typevar.identity(db) == self_typevar.identity(db) {
                continue;
            }

            let bound = typevar.typevar(db).bound_or_constraints(db, env);
            if bound.is_some_and(|bound| match bound {
                TypeVarBoundOrConstraints::UpperBound(bound) => bound.contains_self(db, env),
                TypeVarBoundOrConstraints::Constraints(constraints) => constraints
                    .elements(db)
                    .iter()
                    .any(|constraint| constraint.contains_self(db, env)),
            }) {
                return None;
            }

            if typevar
                .default_type(db)
                .is_some_and(|ty| ty.contains_self(db, env))
            {
                return None;
            }
        }

        let mapping = TypeMapping::ApplySpecialization(ApplySpecialization::Single(
            self_typevar,
            self_type,
            AliasPolicy::Expand,
        ));
        Some(self.apply_type_mapping_impl(
            db,
            &mapping,
            TypeContext::default(),
            &ApplyTypeMappingVisitor::new(env),
        ))
    }

    fn apply_self_with_receiver(
        &self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        receiver_type: Type<'db>,
        self_type: Type<'db>,
    ) -> Self {
        let binding_context = self.definition.map(BindingContext::Definition);
        let receiver_mapping = TypeMapping::BindSelf(SelfBinding::new(
            db,
            env,
            receiver_type,
            Some(BindingContext::Synthetic(env.program(db))),
        ));
        let self_mapping =
            TypeMapping::BindSelf(SelfBinding::new(db, env, self_type, binding_context));
        let receiver_visitor = ApplyTypeMappingVisitor::new(env);
        let self_visitor = ApplyTypeMappingVisitor::new(env);
        let receiver_constraints = self
            .map_receiver_constraints(
                db,
                &receiver_mapping,
                TypeContext::default(),
                &receiver_visitor,
            )
            .and_then(|constraints| {
                constraints.apply_type_mapping(
                    db,
                    &self_mapping,
                    TypeContext::default(),
                    &self_visitor,
                )
            });
        if !self.needs_self_mapping(db, env, self.parameters.as_slice()) {
            return Self {
                extras: SignatureExtras::new(
                    self.source_overload_index_raw(),
                    receiver_constraints,
                    self.is_paramspec_value(),
                ),
                ..self.clone()
            };
        }

        let parameters = self.parameters.apply_type_mapping_impl(
            db,
            &self_mapping,
            TypeContext::default(),
            &self_visitor,
        );
        let return_ty = self.return_ty.apply_type_mapping_impl(
            db,
            &self_mapping,
            TypeContext::default(),
            &self_visitor,
        );
        Self {
            generic_context: self.generic_context,
            definition: self.definition,
            extras: SignatureExtras::new(
                self.source_overload_index_raw(),
                receiver_constraints,
                self.is_paramspec_value(),
            ),
            parameters,
            return_ty,
        }
    }

    fn receiver_constraints_when_satisfied<'c>(
        &self,
        db: &'db dyn Db,
        checker: &TypeRelationChecker<'_, 'c, 'db>,
    ) -> ConstraintSet<'db, 'c> {
        let Some(constraints) = self.receiver_constraints() else {
            return checker.always();
        };
        // A receiver can refer to the protocol whose method we are comparing. Keep these checks
        // in the same relation so the receiver does not restart comparisons of those signatures.
        let mut assignability_checker = checker.clone();
        assignability_checker.relation = TypeRelation::Assignability;
        assignability_checker.typevar_evaluation = TypeVarEvaluation::Lazy;
        let assignability = constraints.when_assignable(
            db,
            checker.env,
            checker.constraints,
            |receiver, annotation| {
                // Computing receiver eligibility is silent. Isolate it while collecting
                // diagnostics so its recursive comparisons cannot change the explanation.
                if checker.is_context_collection_enabled() {
                    let when = receiver.when_constraint_set_assignable_to_owned(
                        db,
                        checker.env,
                        annotation,
                        checker.inferable,
                    );
                    checker.constraints.load_with_provenance(
                        db,
                        checker.env,
                        &when,
                        checker.provenance,
                    )
                } else {
                    assignability_checker.check_type_pair(db, receiver, annotation)
                }
            },
        );
        if checker.relation == TypeRelation::Assignability {
            return assignability;
        }
        assignability.and(db, checker.constraints, || {
            constraints.relations.iter().when_all(
                db,
                checker.constraints,
                |&(receiver, annotation)| checker.check_type_pair(db, receiver, annotation),
            )
        })
    }

    fn map_receiver_constraints(
        &self,
        db: &'db dyn Db,
        type_mapping: &TypeMapping<'_, 'db>,
        tcx: TypeContext<'db>,
        visitor: &ApplyTypeMappingVisitor<'_, 'db>,
    ) -> Option<ReceiverConstraints<'db>> {
        self.receiver_constraints()?
            .apply_type_mapping(db, type_mapping, tcx, visitor)
    }

    pub(super) fn receiver_constraint_types(&self) -> impl Iterator<Item = Type<'db>> + '_ {
        self.receiver_constraints()
            .into_iter()
            .flat_map(ReceiverConstraints::types)
    }

    /// Returns this signature with the given specialization applied to parameters and return type.
    fn apply_specialization(&self, db: &'db dyn Db, specialization: Specialization<'db>) -> Self {
        let env = &ProgramEnvironment::from_program(specialization.generic_context(db).program(db));
        let type_mapping =
            TypeMapping::ApplySpecialization(ApplySpecialization::specialization(specialization));
        self.apply_type_mapping_impl(
            db,
            &type_mapping,
            TypeContext::default(),
            &ApplyTypeMappingVisitor::new(env),
        )
    }

    /// Specializes a partial's full signature before matching its bound arguments again.
    pub(crate) fn specialize_for_partial_application(
        &self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        partial_application: &PartialApplication<'db>,
        inference: Option<TypeVarInference<'db>>,
        unspecialized_return_ty: Type<'db>,
    ) -> Self {
        let signature_specialization =
            self.partial_application_specialization(db, env, partial_application, inference);
        let signature = signature_specialization.map_or_else(
            || self.clone(),
            |specialization| self.apply_specialization(db, specialization),
        );

        let return_ty = signature_specialization.map_or_else(
            || unspecialized_return_ty,
            |specialization| unspecialized_return_ty.apply_specialization(db, specialization),
        );

        signature.with_return_type(return_ty)
    }

    /// Reduces a specialized signature using bindings matched against that same signature.
    pub(crate) fn partially_apply(
        &self,
        db: &'db dyn Db,
        partial_application: &PartialApplication<'db>,
    ) -> Self {
        let parameters = self.parameters().as_slice();
        let mut remaining = Vec::with_capacity(parameters.len());
        let mut first_keyword_bound_positional_or_keyword = None;
        for (index, parameter) in parameters.iter().enumerate() {
            if partial_application.is_positionally_bound(index) {
                continue;
            }

            let parameter = partial_application.keyword_default(index).map_or_else(
                || parameter.clone(),
                |default_ty| parameter.clone().with_default_type(default_ty),
            );

            if first_keyword_bound_positional_or_keyword.is_none()
                && partial_application.is_keyword_bound(index)
                && matches!(parameter.kind(), ParameterKind::PositionalOrKeyword { .. })
            {
                first_keyword_bound_positional_or_keyword = Some(remaining.len());
            }

            remaining.push(parameter);
        }

        // Expand `P.args`/`P.kwargs` while the pair is still adjacent. The keyword-only reshuffle
        // below can separate them, which would otherwise prevent expansion.
        let remaining = self
            .parameters
            .with_transformed_parameters(remaining)
            .expand_paramspec_variadics(db);

        let mut reordered = Vec::with_capacity(remaining.len());
        let mut keyword_only = Vec::new();
        let mut keyword_variadic = Vec::new();
        for (index, parameter) in remaining.iter().cloned().enumerate() {
            let parameter = if first_keyword_bound_positional_or_keyword
                .is_some_and(|first_bound_index| index >= first_bound_index)
                && matches!(parameter.kind(), ParameterKind::PositionalOrKeyword { .. })
            {
                parameter.positional_or_keyword_to_keyword_only()
            } else {
                parameter
            };

            if parameter.is_keyword_variadic() {
                keyword_variadic.push(parameter);
            } else if parameter.is_keyword_only() {
                keyword_only.push(parameter);
            } else {
                reordered.push(parameter);
            }
        }

        reordered.extend(keyword_only);
        reordered.extend(keyword_variadic);

        let reordered = remaining.with_transformed_parameters(reordered);

        self.clone().with_parameters(reordered)
    }

    /// Requires the caller to supply an override for a keyword bound by a partial.
    pub(super) fn requiring_keyword(self, name: &str, expected: Type<'db>) -> Option<Self> {
        let mut parameters = self.parameters.as_slice().to_vec();
        let default = parameters
            .iter_mut()
            .find_map(|parameter| match &mut parameter.kind {
                ParameterKind::PositionalOrKeyword {
                    name: keyword,
                    default_type,
                }
                | ParameterKind::KeywordOnly {
                    name: keyword,
                    default_type,
                } if keyword == name => Some(default_type),
                _ => None,
            });
        if let Some(default) = default {
            *default = None;
        } else if let Some((index, kwargs)) = self.parameters.keyword_variadic() {
            let keyword = Parameter::keyword_only(Name::new(name))
                .with_annotated_type(expected)
                .with_definition(kwargs.definition())
                .with_source_parameter_index(kwargs.source_parameter_index());
            parameters.insert(index, keyword);
        } else {
            return None;
        }
        let parameters = self.parameters.with_transformed_parameters(parameters);
        Some(self.with_parameters(parameters))
    }

    /// Returns the specialization used for the callable signature exposed by a partial object.
    ///
    /// Surviving type variables that still appear in the reduced parameter list may need a more
    /// specific specialization than the plain return-type view.
    fn partial_application_specialization(
        &self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        partial_application: &PartialApplication<'db>,
        inference: Option<TypeVarInference<'db>>,
    ) -> Option<Specialization<'db>> {
        let inference = inference?;
        let generic_context = self
            .generic_context
            .unwrap_or_else(|| inference.generic_context(db));

        let promoted_typevars: FxHashSet<BoundTypeVarIdentity<'db>> = generic_context
            .variables(db)
            .filter(|typevar| {
                self.parameters
                    .iter()
                    .enumerate()
                    .filter(|(index, _)| !partial_application.is_positionally_bound(*index))
                    .any(|(_, parameter)| {
                        parameter.annotated_type().references_typevar(
                            db,
                            env,
                            typevar.typevar(db).identity(db),
                        )
                    })
            })
            .map(|typevar| typevar.identity(db))
            .collect();

        if promoted_typevars.is_empty() {
            return Some(inference.merged_specialization(db));
        }

        Some(
            inference.merged_specialization_with(db, |typevar, inferred| {
                promoted_typevars
                    .contains(&typevar.identity(db))
                    .then(|| inferred.map_or(Type::TypeVar(typevar), |ty| ty.promote(db, env)))
            }),
        )
    }

    fn needs_self_mapping(
        &self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        parameters: &[Parameter<'db>],
    ) -> bool {
        self.return_ty.contains_self(db, env)
            || parameters
                .iter()
                .any(|parameter| parameter.annotated_type().contains_self(db, env))
    }

    fn inferable_typevars(&self, db: &'db dyn Db) -> TypeVarSet<'db> {
        match self.generic_context {
            Some(generic_context) => generic_context.inferable_typevars(db),
            None => TypeVarSet::None,
        }
    }

    pub(crate) fn is_non_generic(&self) -> bool {
        self.generic_context.is_none()
    }

    /// Return whether this non-generic implementation accepts the arguments of a non-generic
    /// overload, and the relation error context if it does not.
    ///
    /// This is a deliberately narrow first pass for overload implementation consistency. Generic
    /// signatures need additional type-variable-domain handling and should be left to the full
    /// implementation.
    pub(crate) fn non_generic_implementation_parameters_consistency_with(
        &self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        overload: &Self,
    ) -> ParameterConsistency<'db> {
        debug_assert!(self.is_non_generic());
        debug_assert!(overload.is_non_generic());

        let implementation = self.clone().with_return_type(Type::unknown());
        let overload = overload.clone().with_return_type(Type::unknown());
        let constraints = ConstraintSetBuilder::new();
        let visitors = RelationVisitors::new(constraints.unlimited());
        let materialization_visitor = ApplyTypeMappingVisitor::new(env);
        let checker = TypeRelationChecker::constraint_set_assignability(
            TypeVarSet::None,
            &visitors,
            &materialization_visitor,
        )
        .with_error_context();

        let is_consistent = checker
            .check_signature_pair(db, &implementation, &overload, checker.report_context())
            .is_always_satisfied(db, env, TypeVarSet::None);

        if is_consistent {
            ParameterConsistency::Consistent
        } else {
            ParameterConsistency::Inconsistent(checker.into_error_context())
        }
    }

    /// Return whether a non-generic overload return type is assignable to a non-generic
    /// implementation return type, and the relation error context if it is not.
    pub(crate) fn non_generic_implementation_return_type_consistency_with(
        &self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        overload: &Self,
    ) -> ReturnTypeConsistency<'db> {
        debug_assert!(self.is_non_generic());
        debug_assert!(overload.is_non_generic());

        let constraints = ConstraintSetBuilder::new();
        let visitors = RelationVisitors::new(constraints.unlimited());
        let materialization_visitor = ApplyTypeMappingVisitor::new(env);
        let checker = TypeRelationChecker::new(
            TypeRelation::Assignability,
            TypeVarSet::None,
            &visitors,
            &materialization_visitor,
        )
        .with_error_context();

        let is_consistent = checker
            .check_type_pair(db, overload.return_ty, self.return_ty)
            .is_always_satisfied(db, env, TypeVarSet::None);

        if is_consistent {
            ReturnTypeConsistency::Consistent
        } else {
            ReturnTypeConsistency::Inconsistent(checker.into_error_context())
        }
    }

    /// Create a new signature with the given definition.
    pub(crate) fn with_definition(self, definition: Option<Definition<'db>>) -> Self {
        Self { definition, ..self }
    }

    /// Records this signature's position in its defining function's overload list.
    pub(crate) fn with_source_overload_index(mut self, index: Option<usize>) -> Self {
        let index = index
            .and_then(|index| u32::try_from(index).ok())
            .and_then(|index| index.checked_add(1))
            .and_then(NonZeroU32::new);
        self.set_source_overload_index(index);
        self
    }

    fn set_source_overload_index(&mut self, index: Option<NonZeroU32>) {
        if let Some(extras) = self.extras.as_deref_mut() {
            extras.source_overload_index = index;
            if index.is_none()
                && extras.receiver_constraints.is_none()
                && !extras.is_paramspec_value
            {
                self.extras = None;
            }
        } else {
            self.extras = SignatureExtras::new(index, None, false);
        }
    }

    fn source_overload_index_raw(&self) -> Option<NonZeroU32> {
        self.extras
            .as_ref()
            .and_then(|extras| extras.source_overload_index)
    }

    fn receiver_constraints(&self) -> Option<&ReceiverConstraints<'db>> {
        self.extras
            .as_ref()
            .and_then(|extras| extras.receiver_constraints.as_ref())
    }

    /// Returns this signature's position in its defining function's overload list.
    pub(crate) fn source_overload_index(&self) -> Option<usize> {
        self.source_overload_index_raw()
            .map(|index| index.get() as usize - 1)
    }

    /// Create a new signature with the given parameters.
    fn with_parameters(self, parameters: Parameters<'db>) -> Self {
        Self { parameters, ..self }
    }

    /// Create a new signature with the given return type.
    pub(crate) fn with_return_type(self, return_ty: Type<'db>) -> Self {
        Self { return_ty, ..self }
    }
}

impl<'db> VarianceInferable<'db> for &Signature<'db> {
    fn build_variance_term(self, context: &VarianceContext<'_, 'db>) -> VarianceTerm<'db> {
        tracing::trace!(
            "Checking variance of `{tvar}` in `{self:?}`",
            tvar = context.typevar.identity.name(context.db)
        );

        let parameter_variance = |parameter: &Parameter<'db>| {
            parameter
                .annotated_type()
                .with_polarity(TypeVarVariance::Contravariant)
                .build_variance_term(context)
        };

        let parameter_variances = if let Some((prefix_parameters, paramspec)) =
            self.parameters.as_paramspec_with_prefix()
        {
            Either::Left(
                prefix_parameters
                    .iter()
                    .map(parameter_variance)
                    .chain(std::iter::once(
                        Type::TypeVar(paramspec)
                            .with_polarity(TypeVarVariance::Contravariant)
                            .build_variance_term(context),
                    )),
            )
        } else {
            Either::Right(self.parameters.iter().map(parameter_variance))
        };

        VarianceTerm::join(
            context.db,
            itertools::chain(
                parameter_variances,
                Some(self.return_ty.build_variance_term(context)),
            ),
        )
    }
}

impl<'c, 'db> TypeRelationChecker<'_, 'c, 'db> {
    /// Fast path for unary callable assignability: compare overload sets by aggregating
    /// overlapping parameter domains and return types.
    ///
    /// This is intentionally accept-only. If the probe does not definitely succeed, it returns
    /// `None` and callers should fall back to legacy per-overload relation checks.
    fn try_unary_overload_aggregate_relation(
        &self,
        db: &'db dyn Db,
        source_signatures: &[Signature<'db>],
        target_signature: &Signature<'db>,
    ) -> Option<ConstraintSet<'db, 'c>> {
        if !target_signature.supports_overload_aggregation(db, self.inferable)
            || !source_signatures
                .iter()
                .all(|signature| signature.supports_overload_aggregation(db, self.inferable))
        {
            return None;
        }

        let other_parameter_type = target_signature.single_required_positional_parameter_type()?;
        // Keep this aggregate path narrowly scoped to unary target callables whose parameter
        // domain is an explicit union.
        //
        // Broader overload-set assignability (non-union unary domains, higher arity,
        // typevars/dynamic interactions) needs dedicated relation logic.
        if !matches!(other_parameter_type, Type::Union(_)) {
            return None;
        }

        let env = self.env;
        let is_unary_overload_aggregate_candidate_type = |ty: Type<'db>| {
            // Keep aggregate probing away from inference-sensitive shapes and defer them to the
            // legacy path, which already handles dynamic/typevar interactions.
            !ty.has_dynamic(db, env) && !ty.has_typevar_or_typevar_instance(db, env)
        };

        if !is_unary_overload_aggregate_candidate_type(other_parameter_type)
            || !is_unary_overload_aggregate_candidate_type(target_signature.return_ty)
        {
            return None;
        }

        let mut parameter_type_union = UnionBuilder::new(db, env);
        let mut return_type_union = UnionBuilder::new(db, env);
        let mut has_overlapping_domain = false;

        for self_signature in source_signatures {
            let self_parameter_type = self_signature.single_required_positional_parameter_type()?;
            if !is_unary_overload_aggregate_candidate_type(self_parameter_type)
                || !is_unary_overload_aggregate_candidate_type(self_signature.return_ty)
            {
                return None;
            }
            let disjoint = self.as_disjointness_checker().check_type_pair(
                db,
                self_parameter_type,
                other_parameter_type,
            );

            if try_constraint!(self.try_is_always_satisfied(db, disjoint)) {
                continue;
            }

            has_overlapping_domain = true;
            parameter_type_union = parameter_type_union.add(self_parameter_type);
            return_type_union = return_type_union.add(self_signature.return_ty);
        }

        if !has_overlapping_domain {
            return None;
        }

        // Function assignability here is parameter-contravariant and return-covariant.
        let parameters_cover_target =
            self.check_type_pair(db, other_parameter_type, parameter_type_union.build());
        let returns_match_target =
            || self.check_type_pair(db, return_type_union.build(), target_signature.return_ty);
        let aggregate_relation =
            parameters_cover_target.and(db, self.constraints, returns_match_target);
        try_constraint!(self.try_is_always_satisfied(db, aggregate_relation))
            .then_some(aggregate_relation)
    }

    pub(super) fn check_callable_signature_pair(
        &self,
        db: &'db dyn Db,
        source: &CallableSignature<'db>,
        target: &CallableSignature<'db>,
    ) -> ConstraintSet<'db, 'c> {
        self.check_callable_signature_pair_inner(db, &source.overloads, &target.overloads)
    }

    /// If both `P` and `Q` capture the same callback, each can specialize its binders
    /// independently. Keying a binder by the receiving `ParamSpec` also preserves its
    /// identity when the solver re-derives the capture after a return type substitution.
    fn paramspec_capture(
        &self,
        db: &'db dyn Db,
        signatures: &[Signature<'db>],
        other: &[Signature<'db>],
    ) -> Option<TypeVarFreshening<'db>> {
        let [other] = other else { return None };
        let (prefix, paramspec) = other.parameters.as_paramspec_with_prefix()?;
        if !paramspec.is_inferable(db, self.inferable) {
            return None;
        }
        if let [signature] = signatures
            && let Some((own_prefix, _)) = signature.parameters.as_paramspec_with_prefix()
            && own_prefix.len() <= prefix.len()
        {
            return None;
        }
        Some(TypeVarFreshening::Capture(paramspec.identity(db)))
    }

    /// A captured signature retains its binders for the forwarded call. Give them
    /// fresh identities so a same-source variable in the caller remains fixed.
    fn freshen_for_paramspec_match(
        &self,
        db: &'db dyn Db,
        overloads: &[Signature<'db>],
        other: &[Signature<'db>],
        inferable: &mut TypeVarSet<'db>,
    ) -> Option<SmallVec<[Signature<'db>; 1]>> {
        let local_context =
            |signature: &Signature<'db>| signature.local_generic_context(self.typevar_evaluation);
        if !overloads.iter().any(|sig| local_context(sig).is_some()) {
            return None;
        }
        let capture = self.paramspec_capture(db, overloads, other);
        let mut contexts = SmallVec::<[GenericContext<'db>; 1]>::new();
        let freshen = |signature: &Signature<'db>| {
            let Some(context) = local_context(signature) else {
                return signature.clone();
            };
            let freshening = capture.or_else(|| {
                // Check for collisions with earlier overloads before interning the combined scope.
                let preceding = contexts.iter().flat_map(|context| context.variables(db));
                let types = signature
                    .types_for_freshening(db)
                    .chain(
                        other
                            .iter()
                            .flat_map(|signature| signature.types_for_freshening(db)),
                    )
                    .chain(inferable.iter(db).chain(preceding).map(Type::TypeVar));
                freshening_delta(db, types, context).map(TypeVarFreshening::Offset)
            });
            let signature = freshening.map_or_else(
                || signature.clone(),
                |freshening| signature.freshen_context(db, self.env, context, freshening),
            );
            contexts.extend(signature.generic_context);
            signature
        };
        let signatures = overloads.iter().map(freshen).collect();
        *inferable = inferable.merge(db, TypeVarSet::from_contexts(db, &contexts));
        Some(signatures)
    }

    /// Implementation of subtyping and assignability between two, possible overloaded, callable
    /// types.
    fn check_callable_signature_pair_inner(
        &self,
        db: &'db dyn Db,
        source: &[Signature<'db>],
        target: &[Signature<'db>],
    ) -> ConstraintSet<'db, 'c> {
        let Ok(result) =
            self.query_callable_signatures(db, source, target, None, CollectConstraints);
        result
    }

    /// Compares two sets of signatures. When checking one target overload at a time,
    /// `target_overload` retains the full set for checking possible fixes and the
    /// current signature's index for finding its counterpart in the source.
    pub(super) fn query_callable_signatures<G: ConstraintGoal<'db, 'c>>(
        &self,
        db: &'db dyn Db,
        source_overloads: &[Signature<'db>],
        target_overloads: &[Signature<'db>],
        target_overload: Option<(&[Signature<'db>], usize)>,
        goal: G,
    ) -> Result<ConstraintSet<'db, 'c>, G::Break> {
        let has_bare_paramspec = || {
            [source_overloads, target_overloads]
                .into_iter()
                .any(|signatures| {
                    CallableSignature::signatures_is_single_paramspec(signatures).is_some()
                })
        };
        // For a single pair, ordinary signature comparison specializes a callback's own
        // ParamSpec. A ParamSpec in the caller's scope can capture the opposite signature.
        // Across overloads, a bare ParamSpec matches the entire set of parameter lists.
        let match_paramspecs = self.typevar_evaluation.is_lazy()
            && match (source_overloads, target_overloads) {
                ([source], [target]) => [source, target].iter().any(|signature| {
                    signature
                        .parameters
                        .as_paramspec_with_prefix()
                        .is_some_and(|(_, paramspec)| paramspec.is_inferable(db, self.inferable))
                }),
                _ => has_bare_paramspec(),
            };
        if match_paramspecs && self.inferable != TypeVarSet::All {
            let mut inferable = self.inferable;
            let source = self.freshen_for_paramspec_match(
                db,
                source_overloads,
                target_overloads,
                &mut inferable,
            );
            let target = self.freshen_for_paramspec_match(
                db,
                target_overloads,
                source_overloads,
                &mut inferable,
            );
            let Ok(when) = self
                .with_inferable_typevars(inferable)
                .check_callable_overloads(
                    db,
                    source.as_deref().unwrap_or(source_overloads),
                    target.as_deref().unwrap_or(target_overloads),
                    None,
                    match_paramspecs,
                    CollectConstraints,
                );
            if has_bare_paramspec() {
                // A bare P can capture the whole generic signature, including its binders.
                return Ok(when.reduce_uncaptured_typevars(
                    db,
                    self.env,
                    self.inferable,
                    inferable,
                    self.constraints.budget,
                ));
            }
            // Matching `[T](x: T, y: T) -> T` against `Callable[Concatenate[int, P], R]`
            // gives `int <= T <= R`. Project out the local T to preserve `int <= R` for the
            // enclosing call. The parameter list captured by P still binds T for `y`.
            // TODO(#30566): If the enclosing call forwards arguments through `P`, defer
            // projection until those arguments have also constrained `T`.
            let locals = inferable.difference(db, self.inferable);
            return Ok(when.reduce_inferable(db, self.env, self.constraints, locals, inferable));
        }
        self.check_callable_overloads(
            db,
            source_overloads,
            target_overloads,
            target_overload,
            match_paramspecs,
            goal,
        )
    }

    fn check_callable_overloads<G: ConstraintGoal<'db, 'c>>(
        &self,
        db: &'db dyn Db,
        source_overloads: &[Signature<'db>],
        target_overloads: &[Signature<'db>],
        target_overload: Option<(&[Signature<'db>], usize)>,
        match_paramspecs: bool,
        goal: G,
    ) -> Result<ConstraintSet<'db, 'c>, G::Break> {
        if match_paramspecs {
            if let ([source], [target]) = (source_overloads, target_overloads) {
                return Ok(self.check_signature_pair_inner(
                    db,
                    source,
                    target,
                    self.report_context(),
                ));
            }

            // TODO: Oof, maybe ParamSpec needs to live at CallableSignature, not Signature?
            let source_is_single_paramspec =
                CallableSignature::signatures_is_single_paramspec(source_overloads);
            let target_is_single_paramspec =
                CallableSignature::signatures_is_single_paramspec(target_overloads);

            let capture_parameters = |signature: &Signature<'db>| {
                Signature::new_generic(
                    signature.generic_context,
                    signature.parameters().clone(),
                    Type::unknown(),
                )
                .with_source_overload_index(signature.source_overload_index())
            };

            // TODO: Adding proper support for overloads with ParamSpec will likely require some
            // changes here.

            // Here a ParamSpec binds the whole overload set.
            match (source_is_single_paramspec, target_is_single_paramspec) {
                (Some((source_tvar, source_signature)), None) if target_overloads.len() > 1 => {
                    let upper = Type::Callable(CallableType::paramspec_value_from_signatures(
                        db,
                        CallableSignature::from_overloads(
                            target_overloads.iter().map(capture_parameters),
                        ),
                    ));
                    let param_spec_matches =
                        self.check_type_pair(db, Type::TypeVar(source_tvar), upper);
                    let return_types_match = || {
                        // TODO: Similar to how we do this for unions, we should collect error
                        // context for all elements and report it if *all* checks fail.
                        self.without_context_collection(|| {
                            target_overloads.iter().when_any(
                                db,
                                self.constraints,
                                |target_signature| {
                                    self.check_signature_return_pair(
                                        db,
                                        source_signature,
                                        target_signature,
                                    )
                                },
                            )
                        })
                    };
                    return Ok(param_spec_matches.and(db, self.constraints, return_types_match));
                }

                (None, Some((target_tvar, target_signature))) if source_overloads.len() > 1 => {
                    // TODO: Ideally, the constraint solver should use the return type constraint
                    // to remove unmatched overloads from the `ParamSpec` specialization instead
                    // of filtering them here.
                    let mut matching = SmallVec::<[Signature<'db>; 1]>::new();
                    for signature in source_overloads {
                        let returns = self.without_context_collection(|| {
                            self.check_signature_return_pair(db, signature, target_signature)
                        });
                        let Ok(never) = self.try_is_never_satisfied(db, returns) else {
                            return Ok(ConstraintSet::BudgetExceeded);
                        };
                        if !never {
                            matching.push(capture_parameters(signature));
                        }
                    }
                    let lower = Type::Callable(CallableType::paramspec_value_from_signatures(
                        db,
                        CallableSignature::from_overloads(matching),
                    ));
                    let param_spec_matches =
                        self.check_type_pair(db, lower, Type::TypeVar(target_tvar));
                    let return_types_match = || {
                        // TODO: Similar to how we do this for unions, we should collect error
                        // context for all elements and report it if *all* checks fail.
                        self.without_context_collection(|| {
                            source_overloads.iter().when_any(
                                db,
                                self.constraints,
                                |source_signature| {
                                    self.check_paramspec_return_pair(
                                        db,
                                        source_signature,
                                        target_signature,
                                    )
                                },
                            )
                        })
                    };
                    return Ok(param_spec_matches.and(db, self.constraints, return_types_match));
                }

                _ => {}
            }
        }

        Ok(match (source_overloads, target_overloads) {
            ([source_signature], [target_signature]) => {
                // Base case: both callable types contain a single signature.
                self.check_signature_pair(
                    db,
                    source_signature,
                    target_signature,
                    self.report_context(),
                )
            }

            (_, [target_signature]) => self.check_overloaded_source(
                db,
                source_overloads,
                target_signature,
                target_overload,
            ),

            // Each target overload must match at least one source signature.
            (_, _) => {
                return goal.when_all(
                    db,
                    self.constraints,
                    target_overloads.iter().enumerate(),
                    |(index, target_signature)| {
                        let Ok(when) = self.query_callable_signatures(
                            db,
                            source_overloads,
                            std::slice::from_ref(target_signature),
                            Some((target_overloads, index)),
                            CollectConstraints,
                        );
                        when
                    },
                );
            }
        })
    }

    /// Checks whether the source overloads cover one target signature.
    fn check_overloaded_source(
        &self,
        db: &'db dyn Db,
        source_overloads: &[Signature<'db>],
        target_signature: &Signature<'db>,
        target_overload: Option<(&[Signature<'db>], usize)>,
    ) -> ConstraintSet<'db, 'c> {
        let target = std::slice::from_ref(target_signature);
        // Substituting a type variable in a captured ParamSpec can change just one of its
        // overloads. For each unchanged signature, try its counterpart first. An unconditional
        // match satisfies the disjunction on its own.
        let mut checked = None;
        if let Some((targets, index)) = target_overload
            && targets.len() == source_overloads.len()
            && target_signature.is_paramspec_value()
            && target_signature.parameters().as_paramspec().is_none()
            && source_overloads[index] == *target_signature
        {
            let when = self.without_context_collection(|| {
                self.check_callable_signature_pair_inner(db, target, target)
            });
            if when.is_trivially_always_satisfied() {
                return when;
            }
            // Combine conditional matches in their original source order.
            checked = Some((index, when));
        }

        if let Some(aggregate_relation) =
            self.try_unary_overload_aggregate_relation(db, source_overloads, target_signature)
        {
            return aggregate_relation;
        }

        // Preserve any explanation of an incompatible union element from the aggregate
        // check. Lazy comparisons must go through `query_callable_signatures` to handle
        // inferable ParamSpecs. Only eager comparisons can check the pair directly.
        let context = self
            .report_context()
            .filter(|context| context.is_empty() && !self.typevar_evaluation.is_lazy());
        let candidate = context.map(|_| ErrorContextTree::new(self.relation));
        let mut failures = Vec::new();
        let result = self.without_context_collection(|| {
            source_overloads.iter().enumerate().when_any(
                db,
                self.constraints,
                |(index, source_signature)| {
                    if let Some((position, when)) = checked
                        && index == position
                    {
                        return when;
                    }
                    let Some(candidate) = &candidate else {
                        return self.check_callable_signature_pair_inner(
                            db,
                            std::slice::from_ref(source_signature),
                            target,
                        );
                    };
                    // Capture only the signature mismatch. Recursively explaining every
                    // overload's parameter and return types can produce very large trees.
                    let when = self.check_signature_pair(
                        db,
                        source_signature,
                        target_signature,
                        Some(candidate),
                    );
                    let reason = candidate.take_root_context();
                    if !matches!(reason, ErrorContext::Empty) {
                        failures.push((index, reason));
                    }
                    when
                },
            )
        });
        if let Some(context) = context
            && !failures.is_empty()
            && result.is_never_satisfied(db, self.env, self.inferable)
        {
            self.explain_overload_failure(
                db,
                source_overloads,
                target_signature,
                target_overload.map_or(target, |(targets, _)| targets),
                context,
                failures,
            );
        }
        result
    }

    /// Reports a mismatch once if every source overload fails for the same reason.
    /// Otherwise, reports the overloads whose individual changes would satisfy the
    /// full target, provided there are at most three such alternatives.
    fn explain_overload_failure(
        &self,
        db: &'db dyn Db,
        sources: &[Signature<'db>],
        target: &Signature<'db>,
        targets: &[Signature<'db>],
        context: &ErrorContextTree<'db>,
        failures: Vec<(usize, ErrorContext<'db>)>,
    ) {
        // A long list of alternatives would bury the primary error. If more than three
        // overloads are equally close, don't single out an arbitrary subset.
        const MAX_ALTERNATIVES: usize = 3;

        if failures.len() == sources.len()
            && let Ok(shared) = failures
                .iter()
                .map(|(_, failure)| failure)
                .all_equal_value()
        {
            context.push(shared.clone());
            return;
        }

        // A `SmallVec` would not give us any meaningful gains over a `Vec` here, because
        // `collect` can reuse the buffer from `failures.into_iter()`. Each `(usize, ErrorContext)`
        // yields at most one `ErrorContextTree`, which is smaller and has the same alignment.
        let candidates: Vec<_> = failures
            .into_iter()
            .filter_map(|(index, reason)| {
                let source = &sources[index];
                let adjusted = source.with_mismatch_resolved(target, &reason)?;
                let matches = self.without_context_collection(|| {
                    let when = self.check_signature_pair(db, &adjusted, target, None);
                    if targets.len() == 1 || when.is_trivially_never_satisfied() {
                        return when;
                    }
                    // Replacing a parameter type can fix this comparison while breaking
                    // the match for another target overload.
                    let mut adjusted_sources = sources.to_vec();
                    adjusted_sources[index] = adjusted;
                    self.check_callable_signature_pair_inner(db, &adjusted_sources, targets)
                });
                if !matches.is_always_satisfied(db, self.env, self.inferable) {
                    return None;
                }
                let mismatch = ErrorContext::OverloadMismatch {
                    index: source.source_overload_index().unwrap_or(index),
                    reason: Box::new(reason),
                };
                Some(ErrorContextTree::from_context(mismatch, self.relation))
            })
            .take(MAX_ALTERNATIVES + 1)
            .collect();
        match candidates.as_slice() {
            [] => {}
            [single] => context.replace(single),
            alternatives if alternatives.len() <= MAX_ALTERNATIVES => {
                context.set(
                    ErrorContext::NoMatchingOverload {
                        is_override_error: false,
                    },
                    candidates,
                );
            }
            _ => {}
        }
    }

    /// Compares two signatures and records any signature mismatch in `error_context`.
    /// Overload checks use a separate tree here to record the failing parameter or
    /// return type while `without_context_collection` suppresses nested explanations.
    fn check_signature_pair(
        &self,
        db: &'db dyn Db,
        source: &Signature<'db>,
        target: &Signature<'db>,
        error_context: Option<&ErrorContextTree<'db>>,
    ) -> ConstraintSet<'db, 'c> {
        let may_contain_typevars = |signature: &Signature<'db>| {
            signature.generic_context.is_some()
                || signature.receiver_constraints().is_some()
                || std::iter::once(signature.return_ty)
                    .chain(signature.parameters.iter().map(Parameter::annotated_type))
                    .any(|ty| {
                        // Aliases and recursive types can hide typevars. Avoid expanding them just
                        // to decide whether to take a fast path.
                        any_over_type(db, self.env, ty, false, |ty| {
                            matches!(
                                ty,
                                Type::TypeVar(_) | Type::TypeAlias(_) | Type::Recursive(_)
                            )
                        })
                    })
        };

        // Fast path: If the source is the bottom signature or the target is the top signature,
        // assignability holds no matter what, and we can return without spending the time matching
        // parameter lists. However, the opposite signature's typevars still need inference
        // bounds: even `Never ≤ T` or `T ≤ object` can determine an inferred type.
        if (source.is_bottom() && !may_contain_typevars(target))
            || (target.is_top() && !may_contain_typevars(source))
        {
            return self.always();
        }

        let env = self.env;
        let signature_context =
            |signature: &Signature<'db>| signature.local_generic_context(self.typevar_evaluation);
        // If either signature is generic, freshen that signature's typevars before considering
        // them inferable for this relation. The relation only needs to find one specialization of
        // each generic callable that causes the check to succeed, but those callable-local
        // specializations must not collide with any same-source typevars in the other signature.
        let freshened_source;
        let source = if signature_context(source) != signature_context(target)
            && let Some(generic_context) = signature_context(source)
            && let Some(delta) =
                freshening_delta(db, target.types_for_freshening(db), generic_context)
        {
            freshened_source = source.freshen_bound_typevars(db, env, delta);
            &freshened_source
        } else {
            source
        };

        let freshened_target;
        let target = if let Some(generic_context) = signature_context(target)
            && let Some(delta) =
                freshening_delta(db, source.types_for_freshening(db), generic_context)
        {
            freshened_target = target.freshen_bound_typevars(db, env, delta);
            &freshened_target
        } else {
            target
        };

        let signature_typevars = |signature: &Signature<'db>| {
            signature_context(signature)
                .map_or(TypeVarSet::None, |context| context.inferable_typevars(db))
        };
        let source_inferable = signature_typevars(source);
        let target_inferable = signature_typevars(target);
        let signature_inferable = source_inferable.merge(db, target_inferable);

        let inferable = self.inferable.merge(db, signature_inferable);

        // `inner` will create a constraint set that references these newly inferable typevars.
        let mut checker = self.with_inferable_typevars(inferable);
        // Preserve receiver typevar constraints until the complete signature relation is solved.
        if [source, target].iter().any(|signature| {
            signature
                .receiver_constraints()
                .is_some_and(|constraints| constraints.requires_lazy_evaluation(db, &checker))
        }) {
            checker.typevar_evaluation = if self.is_eager_assignability()
                || self.typevar_evaluation == TypeVarEvaluation::LazyWithEagerBounds
            {
                TypeVarEvaluation::LazyWithEagerBounds
            } else {
                TypeVarEvaluation::Lazy
            };
        }
        let check_parameters_and_return = || {
            let result = checker.check_signature_pair_inner(db, source, target, error_context);
            if matches!(checker.relation, TypeRelation::Redundancy { .. })
                && source.parameters.is_gradual()
                && target.parameters.is_gradual()
            {
                // Unrestricted tails tell us which calls each union member accepts. Also compare
                // the fixed parameters alone: a zero-argument function can implement `(...)`
                // but cannot implement `(str, /, ...)`.
                let fixed = |signature: &Signature<'db>| {
                    signature
                        .clone()
                        .with_parameters(signature.parameters.without_variadics())
                };
                return result.and(db, checker.constraints, || {
                    checker.check_signature_pair_inner(
                        db,
                        &fixed(source),
                        &fixed(target),
                        error_context,
                    )
                });
            }
            if matches!(
                checker.typevar_evaluation,
                TypeVarEvaluation::Lazy | TypeVarEvaluation::LazyWithEagerBounds
            ) && target.parameters.is_gradual()
                && !source.parameters.is_top()
                && try_constraint!(checker.try_is_never_satisfied(db, result))
            {
                // Preserve return-type inference for an incompatible object-variadic callback.
                // A compatible prefix contributes its own inference bounds in the comparison above.
                let parameters = source.parameters.expand_starred_variadic_annotations(db);
                if parameters.has_unrestricted_variadics(db) {
                    return checker.check_signature_return_pair(db, source, target);
                }
            }
            result
        };
        let when = checker.with_signature_recursion_guard(source, target, || {
            // A target that permits no calls imposes no receiver requirements. Still compare
            // return types so that their constraints contribute to inference.
            if target.parameters.is_top() {
                return check_parameters_and_return();
            }

            source
                .receiver_constraints_when_satisfied(db, &checker)
                .and(db, self.constraints, || {
                    // Once its receiver is eligible, a source accepting every argument list
                    // accepts every call permitted by the target, regardless of the target's
                    // receiver restriction. Parameter and return types still contribute
                    // inference bounds.
                    if source.parameters.is_bottom() {
                        return check_parameters_and_return();
                    }

                    target
                        .receiver_constraints_when_satisfied(db, &checker)
                        .and(db, self.constraints, check_parameters_and_return)
                })
        });

        // But the caller does not need to consider those extra typevars. Whatever constraint set
        // we produce, we reduce it back down to the inferable set that the caller asked about.
        // If we introduced new inferable typevars, those will be existentially quantified away
        // before returning.
        when.reduce_inferable(db, env, self.constraints, signature_inferable, inferable)
    }

    fn with_signature_recursion_guard(
        &self,
        source: &Signature<'db>,
        target: &Signature<'db>,
        work: impl FnOnce() -> ConstraintSet<'db, 'c>,
    ) -> ConstraintSet<'db, 'c> {
        let Some(key) = SignatureRelationKey::from_signatures(
            source,
            target,
            self.relation,
            self.typevar_evaluation,
        ) else {
            return work();
        };

        // Signature recursion through recursive protocols is coinductive in the same way as
        // recursive type-relation checks: if checking this signature pair asks for the same
        // declaration pair again, the inner obligation is the assumption currently being proved.
        // Use `always` as the cycle value so valid fixed points can close; any real mismatch in
        // the finite layer still bubbles out of `work`, because only exact active revisits take
        // this branch and the result is not memoized.
        self.visitors.signatures.visit(&key, || self.always(), work)
    }

    fn check_paramspec_equivalence(
        &self,
        db: &'db dyn Db,
        source: BoundTypeVarInstance<'db>,
        target: BoundTypeVarInstance<'db>,
    ) -> ConstraintSet<'db, 'c> {
        let (subject, bound) = if source.is_inferable(db, self.inferable) {
            (source, target)
        } else if target.is_inferable(db, self.inferable) {
            (target, source)
        } else {
            return self.when(source.is_same_typevar_as(db, target));
        };
        ConstraintSet::constrain_typevar_equivalence_bound(
            db,
            self.env,
            self.constraints,
            self.provenance,
            self.inferable,
            subject,
            Type::TypeVar(bound),
        )
    }

    fn check_signature_return_pair(
        &self,
        db: &'db dyn Db,
        source: &Signature<'db>,
        target: &Signature<'db>,
    ) -> ConstraintSet<'db, 'c> {
        if source.is_paramspec_value() || target.is_paramspec_value() {
            self.always()
        } else {
            self.check_type_pair(db, source.return_ty, target.return_ty)
        }
    }

    /// When comparing `list[S] -> list[S | T]` to `list[L] -> list[L]`,
    /// the parameter check requires `L ≤ S`, which implies `L ≤ S | T`.
    /// Only `S | T ≤ L` remains to check for the invariant return. This
    /// avoids choosing between `S` and `T` independently for every member of `L`.
    fn simplify_invariant_return(
        &self,
        db: &'db dyn Db,
        source: &Signature<'db>,
        target: &Signature<'db>,
    ) -> Option<(Type<'db>, Type<'db>)> {
        let context = source.generic_context?;
        let input = source.single_required_positional_parameter_type()?;
        let expected = target.single_required_positional_parameter_type()?;
        if self.typevar_evaluation != TypeVarEvaluation::Lazy
            || !self.relation.is_assignability()
            || expected.resolve_type_alias(db) != target.return_ty.resolve_type_alias(db)
        {
            return None;
        }
        let argument = |ty: Type<'db>| {
            let instance = ty.resolve_type_alias(db).as_nominal_instance()?;
            let alias = instance.class(db, self.env).into_generic_alias()?;
            let args = alias.specialization(db);
            let &[arg] = args.types(db) else { return None };
            (!instance.inherits_from_explicit_any() && args.materialization_kind(db).is_none())
                .then_some((alias.origin(db), arg))
        };
        let (class, parameter) = argument(input)?;
        let (return_class, output) = argument(source.return_ty)?;
        let (target_class, expected) = argument(expected)?;
        let slot = class.generic_context(db)?.variables(db).next()?;
        (class == target_class
            && class == return_class
            && context.contains(db, parameter.as_typevar()?.identity(db))
            && expected.resolve_type_alias(db).is_union()
            && output.as_union()?.elements(db).contains(&parameter)
            && slot.variance(db) == TypeVarVariance::Invariant)
            .then_some((output, expected))
    }

    fn check_paramspec_return_pair(
        &self,
        db: &'db dyn Db,
        source: &Signature<'db>,
        target: &Signature<'db>,
    ) -> ConstraintSet<'db, 'c> {
        if source.is_paramspec_value() || target.is_paramspec_value() {
            return self.always();
        }

        let target = target.return_ty;
        if self.relation.is_assignability()
            && self.typevar_evaluation.is_lazy()
            && target.resolve_type_alias(db).is_dynamic()
            && let Type::TypeVar(typevar) = source.return_ty.resolve_type_alias(db)
            && source.parameters().iter().any(|parameter| {
                any_over_type(db, self.env, parameter.annotated_type(), false, |ty| {
                    matches!(ty, Type::TypeVar(other) if other.is_same_typevar_as(db, typevar))
                })
            })
        {
            // Comparing the generic callable `(value: T) -> T` against the declared type
            // `Callable[P, Any]` contributes the constraint `T <= Any`, despite the gradual return
            // type not constraining the callable-scoped type variable, so we ignore the constraints
            // in this case.
            //
            // TODO: Remove this special case once `ParamSpec` inference correctly handles captured
            // type variables when solving return-type constraints.
            self.always()
        } else {
            self.check_type_pair(db, source.return_ty, target)
        }
    }

    fn check_signature_pair_inner(
        &self,
        db: &'db dyn Db,
        source: &Signature<'db>,
        target: &Signature<'db>,
        error_context: Option<&ErrorContextTree<'db>>,
    ) -> ConstraintSet<'db, 'c> {
        /// A helper struct to zip two slices of parameters together that provides control over the
        /// two iterators individually. It also keeps track of the current parameter in each
        /// iterator.
        struct ParametersZip<'a, 'db> {
            current_source: Option<&'a Parameter<'db>>,
            current_target: Option<&'a Parameter<'db>>,
            source_iter: Iter<'a, Parameter<'db>>,
            target_iter: Iter<'a, Parameter<'db>>,
        }

        impl<'a, 'db> ParametersZip<'a, 'db> {
            /// Move to the next parameter in both the `source` and `target` parameter iterators,
            /// [`None`] if both iterators are exhausted.
            fn next(&mut self) -> Option<EitherOrBoth<&'a Parameter<'db>, &'a Parameter<'db>>> {
                match (self.next_source(), self.next_target()) {
                    (Some(source_param), Some(target_param)) => {
                        Some(EitherOrBoth::Both(source_param, target_param))
                    }
                    (Some(source_param), None) => Some(EitherOrBoth::Left(source_param)),
                    (None, Some(target_param)) => Some(EitherOrBoth::Right(target_param)),
                    (None, None) => None,
                }
            }

            /// Move to the next target parameter while reusing the current source parameter.
            fn next_reusing_source(
                &mut self,
            ) -> Option<EitherOrBoth<&'a Parameter<'db>, &'a Parameter<'db>>> {
                match (self.current_source, self.next_target()) {
                    (Some(source_param), Some(target_param)) => {
                        Some(EitherOrBoth::Both(source_param, target_param))
                    }
                    (Some(source_param), None) => Some(EitherOrBoth::Left(source_param)),
                    (None, Some(target_param)) => Some(EitherOrBoth::Right(target_param)),
                    (None, None) => None,
                }
            }

            /// Move to the next parameter in the `source` parameter iterator, [`None`] if the
            /// iterator is exhausted.
            fn next_source(&mut self) -> Option<&'a Parameter<'db>> {
                self.current_source = self.source_iter.next();
                self.current_source
            }

            /// Move to the next parameter in the `target` parameter iterator, [`None`] if the
            /// iterator is exhausted.
            fn next_target(&mut self) -> Option<&'a Parameter<'db>> {
                self.current_target = self.target_iter.next();
                self.current_target
            }

            /// Peek at the next parameter in the `target` parameter iterator without consuming it.
            fn peek_target(&mut self) -> Option<&'a Parameter<'db>> {
                self.target_iter.clone().next()
            }

            /// Consumes the `ParametersZip` and returns a two-element tuple containing the
            /// remaining parameters in the `source` and `target` iterators respectively.
            ///
            /// The returned iterators starts with the current parameter, if any, followed by the
            /// remaining parameters in the respective iterators.
            fn into_remaining(
                self,
            ) -> (
                impl Iterator<Item = &'a Parameter<'db>>,
                impl Iterator<Item = &'a Parameter<'db>>,
            ) {
                (
                    self.current_source.into_iter().chain(self.source_iter),
                    self.current_target.into_iter().chain(self.target_iter),
                )
            }
        }

        let mut source_parameters = source.parameters.expand_starred_variadic_annotations(db);
        let mut target_parameters = target.parameters.expand_starred_variadic_annotations(db);

        // Expanding `*args: *tuple[*tuple[int, ...], str]` creates a synthetic positional `str`
        // parameter immediately after the variadic `int` parameter. Check whether either
        // signature contains such a positional suffix.
        let source_has_unpacked_suffix = source_parameters.variadic().is_some_and(|(index, _)| {
            source_parameters
                .get(index + 1)
                .is_some_and(Parameter::is_positional)
        });
        let target_has_unpacked_suffix = target_parameters.variadic().is_some_and(|(index, _)| {
            target_parameters
                .get(index + 1)
                .is_some_and(Parameter::is_positional)
        });

        // Gradual variadics and TypeVarTuples need their original suffix boundaries for
        // materialization and inference. Named source prefixes must also remain visible when a
        // target keyword could fill the same parameter.
        if let (Some((_, source_variadic)), Some((_, target_variadic))) =
            (source_parameters.variadic(), target_parameters.variadic())
            && !source_variadic.has_starred_annotation()
            && !target_variadic.has_starred_annotation()
            && source_variadic.annotated_type().resolve_type_alias(db)
                == target_variadic.annotated_type().resolve_type_alias(db)
            && !source_variadic
                .annotated_type()
                .resolve_type_alias(db)
                .is_dynamic()
            && source_parameters.positional().all(|source_parameter| {
                source_parameter.is_positional_only()
                    || source_parameter.name().is_none_or(|name| {
                        match target_parameters.keyword_by_name(name) {
                            Some((_, parameter)) => {
                                !parameter.is_keyword_only()
                                    || parameter.annotated_type().resolve_type_alias(db).is_never()
                            }
                            None => {
                                target_parameters
                                    .keyword_variadic()
                                    .is_none_or(|(_, parameter)| {
                                        parameter.annotated_type().resolve_type_alias(db).is_never()
                                    })
                            }
                        }
                    })
            })
        {
            source_parameters = source_parameters.with_homogeneous_variadic_suffix_in_prefix(db);
            target_parameters = target_parameters.with_homogeneous_variadic_suffix_in_prefix(db);
        }

        let target_typevartuple = target_parameters.variadic().and_then(|(index, parameter)| {
            if parameter.has_starred_annotation()
                && let Type::TypeVar(typevartuple) = parameter.annotated_type()
                && typevartuple.is_typevartuple(db)
                && self.collects(db, typevartuple)
            {
                Some((index, typevartuple))
            } else {
                None
            }
        });

        // Fast path: if the target accepts positional calls that the source cannot accept, reject
        // without checking return types or individual parameter types. The full parameter
        // comparison below reaches the same result, but only after doing work that is expensive for
        // large overload sets. An unpacked target TypeVarTuple bypasses this fast path so it can be
        // constrained from the source parameters.
        if source_parameters.is_standard()
            && target_parameters.is_standard()
            && source_parameters.variadic().is_none()
            && target_typevartuple.is_none()
        {
            let source_positional = source_parameters.positional().count();
            let target_positional = target_parameters.positional().count();
            let target_variadic = target_parameters.variadic();

            // A subdiagnostic telling the user that `source` is missing a `*args` parameter
            // is only guaranteed to be correct when `target` has a plain, open-ended variadic tail.
            // (Well: we might be able to do better here in the future, but we simplify the logic here
            // for now.)
            //
            // An unpacked annotation may represent a fixed-length tuple, and a variadic parameter
            // followed by positional parameters may represent an unpacked tuple with a required suffix
            // instead of an open-ended tail.
            let target_has_open_ended_variadic = || {
                target_variadic.is_some_and(|(index, parameter)| {
                    !parameter.has_starred_annotation()
                        && !target_parameters
                            .iter()
                            .skip(index)
                            .any(Parameter::is_positional)
                })
            };

            let target_accepts_extra_positionals =
                target_positional > source_positional || target_variadic.is_some();

            if target_accepts_extra_positionals {
                if let Some(context) = error_context
                    && (target_positional > source_positional || target_has_open_ended_variadic())
                {
                    let error_context = if target_positional > source_positional {
                        let source_parameter_kind = source_parameters
                            .get(source_positional)
                            .map(Parameter::kind);

                        match source_parameter_kind {
                            Some(ParameterKind::KeywordOnly { name, .. }) => {
                                ErrorContext::ParameterMustAcceptPositionalArguments {
                                    name: name.clone(),
                                }
                            }
                            Some(ParameterKind::KeywordVariadic { .. }) | None => {
                                let parameter = target_parameters
                                    .get_positional(source_positional)
                                    .and_then(Parameter::name);
                                ErrorContext::MissingParameter {
                                    parameter: ParameterDescription::new(
                                        source_positional,
                                        parameter,
                                    ),
                                }
                            }
                            Some(
                                ParameterKind::PositionalOnly { .. }
                                | ParameterKind::PositionalOrKeyword { .. }
                                | ParameterKind::Variadic { .. },
                            ) => unreachable!(
                                "the first parameter after the positional prefix \
                                cannot be positional or variadic"
                            ),
                        }
                    } else {
                        ErrorContext::MissingVariadicPositionalParameter
                    };
                    context.push(error_context);
                }

                return self.never();
            }
        }

        let env = self.env;
        let mut result = self.always();

        // Avoid returning early after checking the return types in case there is a `ParamSpec` type
        // variable in either signature to ensure that the `ParamSpec` binding is still applied even
        // if the return types are incompatible.
        let return_type_constraints = if target_parameters.as_paramspec_with_prefix().is_some() {
            self.check_paramspec_return_pair(db, source, target)
        } else if !source.is_paramspec_value()
            && !target.is_paramspec_value()
            && let Some((output, expected)) = self.simplify_invariant_return(db, source, target)
        {
            self.check_type_pair(db, output, expected)
        } else {
            self.check_signature_return_pair(db, source, target)
        };
        result.intersect(db, self.constraints, return_type_constraints);
        let return_type_checks = !try_constraint!(self.try_is_never_satisfied(db, result));
        if let Some(context) = error_context
            && !return_type_checks
        {
            context.push(ErrorContext::IncompatibleReturnTypes {
                source: source.return_ty,
                target: target.return_ty,
                source_definition: source.definition,
                target_definition: target.definition,
            });
        }

        // Concrete target keywords can collide with a fixed source prefix even when the source
        // has a gradual or ParamSpec tail. Check them before those specialized paths can return.
        let mut keyword_collision_checks = true;
        let source_is_gradual = source_parameters.is_gradual();
        let target_is_gradual = target_parameters.is_gradual();
        // A bottom-materialized gradual tail accepts arbitrary positional and keyword arguments.
        // Its fixed parameters can bind the same calls as in the original signature.
        let match_variadic_prefix = source_is_gradual
            || target_is_gradual
            || source_parameters.has_unrestricted_variadics(db);
        let specialize_target_tail = target_is_gradual && self.relation.is_assignability();
        // Keep every fixed parameter for both keyword collisions and ordinary matching. A
        // gradual target can specialize its tail to the source's remaining parameters. Strict
        // subtyping must also hold when the tail accepts unrestricted arguments.
        let gradual_target = (target_is_gradual
            && !(specialize_target_tail && target_parameters.is_fully_gradual()))
        .then(|| {
            if specialize_target_tail {
                target_parameters.without_variadics()
            } else {
                target_parameters.with_unrestricted_variadics()
            }
        });
        if (target_parameters.is_standard()
            && (source_has_unpacked_suffix || target_has_unpacked_suffix || match_variadic_prefix))
            || gradual_target.is_some()
        {
            let target_parameters = gradual_target.as_ref().unwrap_or(&target_parameters);
            let target_variadic = target_parameters.variadic();
            let keyword_variadic = target_parameters.keyword_variadic();
            let positional_count = target_parameters.positional().count();
            let positional_limit = LazyCell::new(|| {
                let is_never = |parameter: &Parameter<'db>| {
                    parameter.annotated_type().resolve_type_alias(db).is_never()
                };
                if let Some(index) = target_parameters.positional().position(is_never) {
                    return Some(index);
                }
                // A `*args: Never` segment is empty, but its required suffix still binds.
                if target_variadic.is_some_and(|(_, variadic)| is_never(variadic)) {
                    return Some(
                        target_parameters
                            .iter()
                            .filter(|p| p.is_positional())
                            .count(),
                    );
                }
                None
            });
            // A target call can fill a source parameter positionally and also pass its name as a
            // keyword. A matching target prefix protects that name only when the same call must
            // already have filled the target parameter, including every prefix before a suffix.
            for (source_index, source_parameter) in source_parameters.positional().enumerate() {
                let Some(source_name) = source_parameter.keyword_name() else {
                    continue;
                };

                if target_variadic.is_none() && source_index >= positional_count {
                    continue;
                }

                let target_keyword = target_parameters.keyword_by_name(source_name.as_str());
                if target_keyword.is_some_and(|(target_index, target_parameter)| {
                    target_parameter.is_positional()
                        && (target_index <= source_index || target_has_unpacked_suffix)
                }) {
                    continue;
                }

                let Some((_, keyword)) = target_keyword.or(keyword_variadic) else {
                    continue;
                };

                // Beyond an uninhabited positional parameter, the keyword can only bind by name.
                // Otherwise the keyword must be uninhabited to avoid binding the source twice.
                let keyword_type = if positional_limit.is_some_and(|limit| source_index >= limit) {
                    source_parameter.annotated_type()
                } else {
                    Type::Never
                };
                let no_collision = self.check_type_pair(db, keyword.annotated_type(), keyword_type);
                result.intersect(db, self.constraints, no_collision);
                if try_constraint!(self.try_is_never_satisfied(db, result)) {
                    // Still allow the ParamSpec handling below to preserve its inferred binding.
                    keyword_collision_checks = false;
                    break;
                }
            }
        }

        let check_types = |result: &mut ConstraintSet<'db, 'c>,
                           target_ty: Type<'db>,
                           source_ty: Type<'db>,
                           target_name: Option<&Name>,
                           target_index: usize| {
            match (target_ty, source_ty) {
                // This is a special case where the _same_ components of two different `ParamSpec`
                // type variables are assignable to each other when they're both in an inferable
                // position.
                //
                // `ParamSpec` type variables can only occur in parameter lists so this special case
                // is present here instead of in `TypeRelationChecker::check_type_pair`.
                (Type::TypeVar(typevar1), Type::TypeVar(typevar2))
                    if typevar1.paramspec_attr(db).is_some()
                        && typevar1.paramspec_attr(db) == typevar2.paramspec_attr(db)
                        && typevar1
                            .without_paramspec_attr(db)
                            .is_inferable(db, self.inferable)
                        && typevar2
                            .without_paramspec_attr(db)
                            .is_inferable(db, self.inferable) =>
                {
                    return true;
                }
                _ => {}
            }

            let constraint_set = self.check_type_pair(db, target_ty, source_ty);
            if let Some(context) = error_context
                && constraint_set.is_never_satisfied(db, env, self.inferable)
            {
                let parameter = ParameterDescription::new(target_index, target_name);
                context.push(ErrorContext::IncompatibleParameterTypes {
                    source: source_ty,
                    target: target_ty,
                    parameter,
                });
            }
            // Continuing past a nonterminal contradiction can bind later `ParamSpec`s or
            // replace the diagnostic context that explains the incompatible parameter.
            result.intersect(db, self.constraints, constraint_set);
            match self.try_is_never_satisfied(db, *result) {
                Ok(never) => !never,
                Err(_) => {
                    *result = ConstraintSet::BudgetExceeded;
                    false
                }
            }
        };
        let parameter_must_have_default = |parameter: &Parameter<'db>, index: usize| {
            ErrorContext::RequiredParameterMustHaveDefault {
                parameter: ParameterDescription::new(index, parameter.name()),
            }
        };

        // The top signature is supertype of (and assignable from) all other signatures. It is a
        // subtype of no signature except itself, and assignable only to the gradual signature.
        if target_parameters.is_top() {
            return result;
        }

        if self.typevar_evaluation.is_lazy() {
            let source_paramspec = source_parameters.as_paramspec_with_prefix();
            let target_paramspec = target_parameters.as_paramspec_with_prefix();

            // If either signature is a ParamSpec, the constraint set should bind the ParamSpec to
            // the other signature before the return-type and gradual/top fast paths can return
            // early. We also need to compare the return types here so a return-type mismatch still
            // preserves the inferred ParamSpec binding.
            match (source_paramspec, target_paramspec) {
                // self: `P`
                // other: `P`
                (Some(([], source_bound_typevar)), Some(([], target_bound_typevar))) => {
                    let param_spec_matches = self.check_paramspec_equivalence(
                        db,
                        source_bound_typevar,
                        target_bound_typevar,
                    );
                    result.intersect(db, self.constraints, param_spec_matches);
                    return result;
                }

                // self: `Concatenate[<prefix_params>, P]`
                // other: `P`
                (
                    Some((source_prefix_params, source_bound_typevar)),
                    Some(([], target_bound_typevar)),
                ) => {
                    let lower = Type::Callable(CallableType::paramspec_value_from_signatures(
                        db,
                        CallableSignature::single(Signature::new_generic(
                            source.generic_context,
                            Parameters::concatenate(
                                db,
                                source_prefix_params.to_vec(),
                                ConcatenateTail::ParamSpec(source_bound_typevar),
                            ),
                            Type::unknown(),
                        )),
                    ));
                    let param_spec_prefix_matches =
                        self.check_type_pair(db, lower, Type::TypeVar(target_bound_typevar));
                    result.intersect(db, self.constraints, param_spec_prefix_matches);
                    return result;
                }

                // self: `P`
                // other: `Concatenate[<prefix_params>, P]`
                (
                    Some(([], source_bound_typevar)),
                    Some((target_prefix_params, target_bound_typevar)),
                ) => {
                    let upper = Type::Callable(CallableType::paramspec_value_from_signatures(
                        db,
                        CallableSignature::single(Signature::new_generic(
                            target.generic_context,
                            Parameters::concatenate(
                                db,
                                target_prefix_params.to_vec(),
                                ConcatenateTail::ParamSpec(target_bound_typevar),
                            ),
                            Type::unknown(),
                        )),
                    ));
                    let param_spec_matches =
                        self.check_type_pair(db, Type::TypeVar(source_bound_typevar), upper);
                    result.intersect(db, self.constraints, param_spec_matches);
                    return result;
                }

                // self: `Concatenate[<prefix_params>, P]`
                // other: `Concatenate[<prefix_params>, P]`
                (
                    Some((source_prefix_params, source_bound_typevar)),
                    Some((target_prefix_params, target_bound_typevar)),
                ) => {
                    let mut parameters = ParametersZip {
                        current_source: None,
                        current_target: None,
                        source_iter: source_prefix_params.iter(),
                        target_iter: target_prefix_params.iter(),
                    };

                    // Note that in the following loop, the `Concatenate` case could come from a
                    // regular function signature like:
                    //
                    // ```python
                    // def test[**P](fn: Callable[P, None], /, x: int, *args: P.args, **kwargs: P.kwargs) -> None: ...
                    // ```
                    //
                    // Here, `fn` is positional-only parameter because of the `/` while `x` is a
                    // positional-or-keyword parameter.

                    let mut target_index = 0usize;
                    while let Some(EitherOrBoth::Both(source_param, target_param)) =
                        parameters.next()
                    {
                        match (source_param.kind(), target_param.kind()) {
                            (
                                ParameterKind::PositionalOnly {
                                    default_type: source_default,
                                    ..
                                }
                                | ParameterKind::PositionalOrKeyword {
                                    default_type: source_default,
                                    ..
                                },
                                ParameterKind::PositionalOnly {
                                    default_type: other_default,
                                    ..
                                },
                            ) => {
                                if source_default.is_none() && other_default.is_some() {
                                    return self.never();
                                }
                                if !check_types(
                                    &mut result,
                                    target_param.annotated_type(),
                                    source_param.annotated_type(),
                                    target_param.name(),
                                    target_index,
                                ) {
                                    return result;
                                }
                            }

                            (
                                ParameterKind::PositionalOrKeyword {
                                    name: self_name,
                                    default_type: source_default,
                                },
                                ParameterKind::PositionalOrKeyword {
                                    name: other_name,
                                    default_type: other_default,
                                },
                            ) => {
                                if self_name != other_name {
                                    if let Some(context) = error_context {
                                        context.push(ErrorContext::ParameterNameMismatch {
                                            source_name: self_name.clone(),
                                            target_name: other_name.clone(),
                                        });
                                    }
                                    return self.never();
                                }
                                // The following checks are the same as positional-only parameters.
                                if source_default.is_none() && other_default.is_some() {
                                    return self.never();
                                }
                                if !check_types(
                                    &mut result,
                                    target_param.annotated_type(),
                                    source_param.annotated_type(),
                                    target_param.name(),
                                    target_index,
                                ) {
                                    return result;
                                }
                            }

                            _ => return self.never(),
                        }
                        target_index += 1;
                    }

                    let (mut source_params, mut target_params) = parameters.into_remaining();

                    // At this point, we should've exhausted at least one of the parameter lists,
                    // so only one side can have remaining prefix parameters.
                    if let Some(source_param) = source_params.next() {
                        let lower = Type::Callable(CallableType::paramspec_value_from_signatures(
                            db,
                            CallableSignature::single(
                                Signature::new_generic(
                                    source.generic_context,
                                    Parameters::concatenate(
                                        db,
                                        std::iter::once(source_param.clone())
                                            .chain(source_params.cloned())
                                            .collect(),
                                        ConcatenateTail::ParamSpec(source_bound_typevar),
                                    ),
                                    Type::unknown(),
                                )
                                .with_source_overload_index(source.source_overload_index()),
                            ),
                        ));
                        let param_spec_prefix_matches =
                            self.check_type_pair(db, lower, Type::TypeVar(target_bound_typevar));
                        result.intersect(db, self.constraints, param_spec_prefix_matches);
                    } else if let Some(target_param) = target_params.next() {
                        let upper = Type::Callable(CallableType::paramspec_value_from_signatures(
                            db,
                            CallableSignature::single(
                                Signature::new_generic(
                                    target.generic_context,
                                    Parameters::concatenate(
                                        db,
                                        std::iter::once(target_param.clone())
                                            .chain(target_params.cloned())
                                            .collect(),
                                        ConcatenateTail::ParamSpec(target_bound_typevar),
                                    ),
                                    Type::unknown(),
                                )
                                .with_source_overload_index(target.source_overload_index()),
                            ),
                        ));
                        let param_spec_prefix_matches =
                            self.check_type_pair(db, Type::TypeVar(source_bound_typevar), upper);
                        result.intersect(db, self.constraints, param_spec_prefix_matches);
                    } else {
                        // When the prefixes match exactly, we just relate the remaining tails.
                        let param_spec_matches = self.check_paramspec_equivalence(
                            db,
                            source_bound_typevar,
                            target_bound_typevar,
                        );
                        result.intersect(db, self.constraints, param_spec_matches);
                    }
                    return result;
                }

                // self: callable without ParamSpec
                // other: `P`
                (None, Some(([], target_bound_typevar))) => {
                    let lower = Type::Callable(CallableType::paramspec_value_from_signatures(
                        db,
                        CallableSignature::single(
                            Signature::new_generic(
                                source.generic_context,
                                source_parameters.clone(),
                                Type::unknown(),
                            )
                            .with_source_overload_index(source.source_overload_index()),
                        ),
                    ));
                    let param_spec_matches =
                        self.check_type_pair(db, lower, Type::TypeVar(target_bound_typevar));
                    result.intersect(db, self.constraints, param_spec_matches);
                    return result;
                }

                // self: callable without ParamSpec
                // other: `Concatenate[<prefix_params>, P]`
                (None, Some((target_prefix_params, target_bound_typevar))) => {
                    // Loop over self parameters and target_prefix_params in a similar manner to the
                    // above loop
                    let mut parameters = ParametersZip {
                        current_source: None,
                        current_target: None,
                        source_iter: source_parameters.iter(),
                        target_iter: target_prefix_params.iter(),
                    };

                    let mut target_index = 0usize;
                    while let Some(next_parameter) = parameters.next() {
                        match next_parameter {
                            EitherOrBoth::Left(_) => {
                                // If the non-Concatenate callable has remaining parameters, they
                                // should be bound to the `ParamSpec` in other.
                                break;
                            }
                            EitherOrBoth::Right(_) => {
                                return self.never();
                            }
                            EitherOrBoth::Both(source_param, target_param) => {
                                match (source_param.kind(), target_param.kind()) {
                                    (
                                        ParameterKind::PositionalOnly {
                                            default_type: source_default,
                                            ..
                                        }
                                        | ParameterKind::PositionalOrKeyword {
                                            default_type: source_default,
                                            ..
                                        },
                                        ParameterKind::PositionalOnly {
                                            default_type: target_default,
                                            ..
                                        },
                                    ) => {
                                        if source_default.is_none() && target_default.is_some() {
                                            return self.never();
                                        }
                                        if !check_types(
                                            &mut result,
                                            target_param.annotated_type(),
                                            source_param.annotated_type(),
                                            target_param.name(),
                                            target_index,
                                        ) {
                                            return result;
                                        }
                                    }

                                    (
                                        ParameterKind::PositionalOrKeyword {
                                            name: source_name,
                                            default_type: source_default,
                                        },
                                        ParameterKind::PositionalOrKeyword {
                                            name: target_name,
                                            default_type: target_default,
                                        },
                                    ) => {
                                        if source_name != target_name {
                                            return self.never();
                                        }
                                        // The following checks are the same as positional-only parameters.
                                        if source_default.is_none() && target_default.is_some() {
                                            return self.never();
                                        }
                                        if !check_types(
                                            &mut result,
                                            target_param.annotated_type(),
                                            source_param.annotated_type(),
                                            target_param.name(),
                                            target_index,
                                        ) {
                                            return result;
                                        }
                                    }

                                    (
                                        ParameterKind::Variadic { .. },
                                        ParameterKind::PositionalOnly { .. }
                                        | ParameterKind::PositionalOrKeyword { .. },
                                    ) => {
                                        if !check_types(
                                            &mut result,
                                            target_param.annotated_type(),
                                            source_param.annotated_type(),
                                            target_param.name(),
                                            target_index,
                                        ) {
                                            return result;
                                        }

                                        while let Some(target_param) = parameters.peek_target() {
                                            target_index += 1;
                                            if !check_types(
                                                &mut result,
                                                target_param.annotated_type(),
                                                source_param.annotated_type(),
                                                target_param.name(),
                                                target_index,
                                            ) {
                                                return result;
                                            }
                                            parameters.next_target();
                                        }

                                        break;
                                    }

                                    _ => return self.never(),
                                }
                            }
                        }
                        target_index += 1;
                    }

                    let (source_params, _) = parameters.into_remaining();
                    let source_params =
                        source_parameters.with_transformed_parameters(source_params.cloned());
                    let lower = Type::Callable(CallableType::paramspec_value_from_signatures(
                        db,
                        CallableSignature::single(
                            Signature::new_generic(
                                source.generic_context,
                                source_params,
                                Type::unknown(),
                            )
                            .with_source_overload_index(source.source_overload_index()),
                        ),
                    ));
                    let param_spec_prefix_matches =
                        self.check_type_pair(db, lower, Type::TypeVar(target_bound_typevar));
                    result.intersect(db, self.constraints, param_spec_prefix_matches);

                    return result;
                }

                // self: `P`
                // other: callable without ParamSpec
                (Some(([], source_bound_typevar)), None) => {
                    let upper = Type::Callable(CallableType::paramspec_value_from_signatures(
                        db,
                        CallableSignature::single(
                            Signature::new_generic(
                                target.generic_context,
                                target_parameters.clone(),
                                Type::unknown(),
                            )
                            .with_source_overload_index(target.source_overload_index()),
                        ),
                    ));
                    let param_spec_matches =
                        self.check_type_pair(db, Type::TypeVar(source_bound_typevar), upper);
                    result.intersect(db, self.constraints, param_spec_matches);
                    return result;
                }

                // self: `Concatenate[<prefix_params>, P]`
                // other: callable without ParamSpec
                (Some((source_prefix_params, source_bound_typevar)), None) => {
                    let mut parameters = ParametersZip {
                        current_source: None,
                        current_target: None,
                        source_iter: source_prefix_params.iter(),
                        target_iter: target_parameters.iter(),
                    };

                    if target_parameters.kind() != ParametersKind::Gradual {
                        let mut target_index = 0usize;
                        while let Some(next_parameter) = parameters.next() {
                            match next_parameter {
                                EitherOrBoth::Left(_) => {
                                    return self.never();
                                }
                                EitherOrBoth::Right(_) => {
                                    // If the non-Concatenate callable has remaining parameters, they
                                    // should be bound to the `ParamSpec` in self.
                                    break;
                                }
                                EitherOrBoth::Both(source_param, target_param) => {
                                    match (source_param.kind(), target_param.kind()) {
                                        (
                                            ParameterKind::PositionalOnly {
                                                default_type: source_default,
                                                ..
                                            }
                                            | ParameterKind::PositionalOrKeyword {
                                                default_type: source_default,
                                                ..
                                            },
                                            ParameterKind::PositionalOnly {
                                                default_type: target_default,
                                                ..
                                            },
                                        ) => {
                                            if source_default.is_none() && target_default.is_some()
                                            {
                                                return self.never();
                                            }
                                            if !check_types(
                                                &mut result,
                                                target_param.annotated_type(),
                                                source_param.annotated_type(),
                                                target_param.name(),
                                                target_index,
                                            ) {
                                                return result;
                                            }
                                        }

                                        (
                                            ParameterKind::PositionalOrKeyword {
                                                name: source_name,
                                                default_type: source_default,
                                            },
                                            ParameterKind::PositionalOrKeyword {
                                                name: target_name,
                                                default_type: target_default,
                                            },
                                        ) => {
                                            if source_name != target_name {
                                                return self.never();
                                            }
                                            // The following checks are the same as positional-only parameters.
                                            if source_default.is_none() && target_default.is_some()
                                            {
                                                return self.never();
                                            }
                                            if !check_types(
                                                &mut result,
                                                target_param.annotated_type(),
                                                source_param.annotated_type(),
                                                target_param.name(),
                                                target_index,
                                            ) {
                                                return result;
                                            }
                                        }

                                        _ => return self.never(),
                                    }
                                }
                            }
                            target_index += 1;
                        }
                    }

                    let (_, target_params) = parameters.into_remaining();
                    let target_params =
                        target_parameters.with_transformed_parameters(target_params.cloned());
                    let upper = Type::Callable(CallableType::paramspec_value_from_signatures(
                        db,
                        CallableSignature::single(
                            Signature::new_generic(
                                target.generic_context,
                                target_params,
                                Type::unknown(),
                            )
                            .with_source_overload_index(target.source_overload_index()),
                        ),
                    ));
                    let param_spec_prefix_matches =
                        self.check_type_pair(db, Type::TypeVar(source_bound_typevar), upper);
                    result.intersect(db, self.constraints, param_spec_prefix_matches);

                    return result;
                }

                // Both self and other are callables without ParamSpecs
                (None, None) => {}
            }
        }

        if !return_type_checks || !keyword_collision_checks {
            return result;
        }

        if source_parameters.is_top() {
            if target_is_gradual {
                return if self.relation == TypeRelation::Assignability {
                    result
                } else {
                    self.never()
                };
            }
            if let Some(context) = error_context {
                context.push(ErrorContext::TopCallableAssignedToNonTop {
                    return_type: source.return_ty,
                });
            }
            return self.never();
        }

        // Keep an unpacked target TypeVarTuple for the parameter loop so it can infer the pack.
        if target_typevartuple.is_none() {
            if self.relation.is_assignability()
                && (source_parameters.is_fully_gradual() || target_parameters.is_fully_gradual())
            {
                return result;
            }
            if source_is_gradual && !self.relation.is_assignability() {
                if target_is_gradual && matches!(self.relation, TypeRelation::Redundancy { .. }) {
                    source_parameters = source_parameters.with_unrestricted_variadics();
                } else {
                    // Some materialization of the source could require an extra argument.
                    return self.never();
                }
            }
            if let Some(parameters) = gradual_target {
                target_parameters = parameters;
                if specialize_target_tail
                    && let Some((prefix, tail)) = source_parameters.as_paramspec_with_prefix()
                    && !tail.is_inferable(db, self.inferable)
                {
                    // Only the fixed prefix of a caller-owned ParamSpec is guaranteed.
                    source_parameters = Parameters::standard(prefix.iter().cloned());
                }
            }
        }

        // Align the fixed target prefix and suffix before entering the parameter loop so that the
        // target TypeVarTuple captures only the source parameter entries between them.
        let typevartuple_source_parameter_count = if let Some((typevartuple_index, _)) =
            target_typevartuple
        {
            let source_positional_len = source_parameters
                .iter()
                .take_while(|parameter| parameter.is_positional() || parameter.is_variadic())
                .count();
            let target_suffix_len = target_parameters.as_slice()[typevartuple_index + 1..]
                .iter()
                .take_while(|parameter| parameter.is_positional())
                .count();

            let source_capture_start = if let Some((source_variadic_index, _)) = source_parameters
                .variadic()
                .filter(|(index, _)| *index < source_positional_len)
            {
                let source_suffix_len = source_positional_len - source_variadic_index - 1;
                if source_suffix_len < target_suffix_len {
                    return self.never();
                }

                if source_variadic_index < typevartuple_index {
                    source_variadic_index + 1
                } else {
                    typevartuple_index
                }
            } else {
                typevartuple_index
            };
            let Some(source_parameter_count) = source_positional_len
                .checked_sub(source_capture_start)
                .and_then(|len| len.checked_sub(target_suffix_len))
            else {
                return self.never();
            };
            Some(source_parameter_count)
        } else {
            None
        };
        let as_target_typevartuple = |parameter: &Parameter<'db>| match (
            target_typevartuple,
            typevartuple_source_parameter_count,
        ) {
            (Some((_, typevartuple)), Some(source_parameter_count))
                if parameter.is_variadic()
                    && parameter.has_starred_annotation()
                    && parameter.annotated_type() == Type::TypeVar(typevartuple) =>
            {
                Some(source_parameter_count)
            }
            _ => None,
        };
        let mut parameters = ParametersZip {
            current_source: None,
            current_target: None,
            source_iter: source_parameters.iter(),
            target_iter: target_parameters.iter(),
        };

        // Target parameters whose positional form has matched but whose keyword form
        // binds a different source parameter.
        let mut target_keywords = Vec::new();
        let mut target_index = 0usize;
        let mut reuse_current_source = false;

        loop {
            let next_parameter = if std::mem::take(&mut reuse_current_source) {
                parameters.next_reusing_source()
            } else {
                parameters.next()
            };
            let Some(next_parameter) = next_parameter else {
                if target_keywords.is_empty() {
                    // All parameters have been checked or both the parameter lists were empty.
                    // In either case, `source` is a subtype of `target`.
                    return result;
                }
                // Check the remaining keyword forms by name below.
                break;
            };

            match next_parameter {
                EitherOrBoth::Left(source_parameter) => {
                    if source_parameter.is_variadic()
                        && source_parameter.has_starred_annotation()
                        && let Type::TypeVar(typevartuple) = source_parameter.annotated_type()
                        && typevartuple.is_typevartuple(db)
                    {
                        return self.never();
                    }
                    match source_parameter.kind() {
                        ParameterKind::KeywordOnly { .. }
                        | ParameterKind::KeywordVariadic { .. }
                            if !target_keywords.is_empty() =>
                        {
                            // If there are any unmatched keyword parameters in `other`, they need
                            // to be checked against the keyword-only / keyword-variadic parameters
                            // that will be done after this loop.
                            break;
                        }
                        ParameterKind::PositionalOnly { default_type, .. }
                        | ParameterKind::PositionalOrKeyword { default_type, .. }
                        | ParameterKind::KeywordOnly { default_type, .. } => {
                            // For `source <: target` to be valid, if there are no more parameters
                            // in `target`, then the non-variadic parameters in `source` must have a
                            // default value.
                            if default_type.is_none() && !specialize_target_tail {
                                if let Some(context) = error_context {
                                    let parameter = ParameterDescription::new(
                                        target_index,
                                        source_parameter.name(),
                                    );
                                    context
                                        .push(ErrorContext::ExtraRequiredParameter { parameter });
                                }
                                return self.never();
                            }
                        }
                        ParameterKind::Variadic { .. } | ParameterKind::KeywordVariadic { .. } => {
                            // Variadic parameters don't have any restrictions in this context, so
                            // we'll just continue to the next parameter set.
                        }
                    }
                }

                EitherOrBoth::Right(target_parameter) => {
                    if let Some(source_parameter_count) = as_target_typevartuple(target_parameter) {
                        assert_eq!(
                            source_parameter_count, 0,
                            "an exhausted source signature cannot provide parameters \
                            to a TypeVarTuple"
                        );
                        if !check_types(
                            &mut result,
                            target_parameter.annotated_type(),
                            Type::empty_tuple(db, env),
                            target_parameter.name(),
                            target_index,
                        ) {
                            return result;
                        }
                        target_index += 1;
                        continue;
                    }

                    // If there are more parameters in `target` than in `source`, then `source` is
                    // not a subtype of `target`.
                    if let Some(context) = error_context
                        && target_parameters.as_paramspec_with_prefix().is_none()
                    {
                        let error_context = match target_parameter.kind() {
                            ParameterKind::PositionalOnly { .. }
                            | ParameterKind::PositionalOrKeyword { .. }
                            | ParameterKind::KeywordOnly { .. } => ErrorContext::MissingParameter {
                                parameter: ParameterDescription::new(
                                    target_index,
                                    target_parameter.name(),
                                ),
                            },
                            ParameterKind::Variadic { .. } => {
                                ErrorContext::MissingVariadicPositionalParameter
                            }
                            ParameterKind::KeywordVariadic { .. } => {
                                ErrorContext::MissingVariadicKeywordParameter
                            }
                        };
                        context.push(error_context);
                    }
                    return self.never();
                }

                EitherOrBoth::Both(source_param, target_param) => {
                    match (source_param.kind(), target_param.kind()) {
                        (
                            _,
                            ParameterKind::PositionalOnly { .. }
                            | ParameterKind::PositionalOrKeyword { .. },
                        ) if source_param.is_positional() => {
                            if let Some(target_name) = target_param.keyword_name()
                                && source_param.keyword_name() != Some(target_name)
                            {
                                if !source_param.has_default() || !match_variadic_prefix {
                                    if let Some(context) = error_context {
                                        context.push(match source_param.keyword_name() {
                                            Some(name) => ErrorContext::ParameterNameMismatch {
                                                source_name: name.clone(),
                                                target_name: target_name.clone(),
                                            },
                                            None => {
                                                ErrorContext::ParameterMustAcceptKeywordArguments {
                                                    source_name: source_param.name().cloned(),
                                                    target_name: target_name.clone(),
                                                }
                                            }
                                        });
                                    }
                                    return self.never();
                                }
                                // Positional calls bind this slot. Keyword calls omit it and
                                // must be accepted by a different slot or by **kwargs.
                                target_keywords.push(target_param);
                            }
                            if !source_param.has_default() && target_param.has_default() {
                                if let Some(context) = error_context {
                                    context.push(parameter_must_have_default(
                                        source_param,
                                        target_index,
                                    ));
                                }
                                return self.never();
                            }
                            if !check_types(
                                &mut result,
                                target_param.annotated_type(),
                                source_param.annotated_type(),
                                target_param.name(),
                                target_index,
                            ) {
                                return result;
                            }
                        }

                        (
                            ParameterKind::Variadic { .. },
                            ParameterKind::PositionalOnly { .. }
                            | ParameterKind::PositionalOrKeyword { .. },
                        ) => {
                            if !check_types(
                                &mut result,
                                target_param.annotated_type(),
                                source_param.annotated_type(),
                                target_param.name(),
                                target_index,
                            ) {
                                return result;
                            }

                            if matches!(
                                target_param.kind(),
                                ParameterKind::PositionalOrKeyword { .. }
                            ) {
                                target_keywords.push(target_param);
                            }

                            // We've reached a variadic parameter in `source` which means there can
                            // be no more positional parameters after this in a valid AST. But, the
                            // current parameter in `target` is a positional-only which means there
                            // can be more positional parameters after this which could be either
                            // more positional-only parameters, standard parameters or a variadic
                            // parameter.
                            //
                            // So, any remaining positional parameters in `target` would need to be
                            // checked against the variadic parameter in `source`. This loop does
                            // that by only moving the `other` iterator forward.
                            while let Some(target_parameter) = parameters.peek_target() {
                                if as_target_typevartuple(target_parameter).is_some() {
                                    break;
                                }
                                match target_parameter.kind() {
                                    ParameterKind::PositionalOrKeyword { .. } => {
                                        target_keywords.push(target_parameter);
                                    }
                                    ParameterKind::PositionalOnly { .. }
                                    | ParameterKind::Variadic { .. } => {}
                                    _ => {
                                        // Any other parameter kind cannot be checked against a
                                        // variadic parameter and is deferred to the next iteration.
                                        break;
                                    }
                                }
                                target_index += 1;
                                if !check_types(
                                    &mut result,
                                    target_parameter.annotated_type(),
                                    source_param.annotated_type(),
                                    target_parameter.name(),
                                    target_index,
                                ) {
                                    return result;
                                }
                                parameters.next_target();
                            }
                        }

                        (_, ParameterKind::Variadic { .. }) => {
                            if let Some(source_parameter_count) =
                                as_target_typevartuple(target_param)
                            {
                                let source_tail = parameters.source_iter.as_slice();
                                let captured_source_parameters = || {
                                    std::iter::once(source_param)
                                        .chain(source_tail)
                                        .take(source_parameter_count)
                                };
                                let inferred_tuple =
                                    if let Some((source_variadic_index, source_variadic)) =
                                        captured_source_parameters()
                                            .find_position(|parameter| parameter.is_variadic())
                                    {
                                        let variable = match source_variadic.annotated_type() {
                                            Type::TypeVar(typevartuple)
                                                if typevartuple.is_typevartuple(db) =>
                                            {
                                                VariableSegment::TypeVarTuple(typevartuple)
                                            }
                                            element => VariableSegment::Homogeneous(element),
                                        };
                                        Type::tuple(TupleType::mixed_with_segment(
                                            db,
                                            env,
                                            captured_source_parameters()
                                                .take(source_variadic_index)
                                                .map(Parameter::annotated_type),
                                            variable,
                                            captured_source_parameters()
                                                .skip(source_variadic_index + 1)
                                                .map(Parameter::annotated_type),
                                        ))
                                    } else {
                                        Type::heterogeneous_tuple(
                                            db,
                                            env,
                                            captured_source_parameters()
                                                .map(Parameter::annotated_type),
                                        )
                                    };

                                reuse_current_source = source_parameter_count == 0;
                                for _ in 1..source_parameter_count {
                                    parameters.next_source();
                                }

                                if !check_types(
                                    &mut result,
                                    target_param.annotated_type(),
                                    inferred_tuple,
                                    target_param.name(),
                                    target_index,
                                ) {
                                    return result;
                                }
                                target_index += 1;

                                if source_parameters.is_gradual() {
                                    return match self.relation {
                                        TypeRelation::Assignability => result,
                                        TypeRelation::Subtyping
                                        | TypeRelation::Redundancy { .. } => self.never(),
                                    };
                                }
                                continue;
                            }

                            let target_suffix_len = parameters
                                .target_iter
                                .as_slice()
                                .iter()
                                .take_while(|parameter| parameter.is_positional())
                                .count();
                            let mut source_param = source_param;
                            let mut prefix_len = 0;
                            while match_variadic_prefix
                                && !source_has_unpacked_suffix
                                && source_param.is_positional()
                                && (prefix_len < target_suffix_len || source_param.has_default())
                            {
                                // The suffix sets the minimum number of remaining positional
                                // arguments. Each source slot can receive a variadic element or
                                // any suffix element up to the same position.
                                prefix_len += 1;
                                let suffix = parameters
                                    .target_iter
                                    .clone()
                                    .take(prefix_len.min(target_suffix_len));
                                for (offset, argument) in
                                    std::iter::once(target_param).chain(suffix).enumerate()
                                {
                                    if !check_types(
                                        &mut result,
                                        argument.annotated_type(),
                                        source_param.annotated_type(),
                                        argument.name(),
                                        target_index + offset,
                                    ) {
                                        return result;
                                    }
                                }
                                let Some(next) = parameters.next_source() else {
                                    return self.never();
                                };
                                source_param = next;
                            }
                            if !source_param.is_variadic() {
                                if let Some(context) = error_context
                                    && target_parameters.as_paramspec_with_prefix().is_none()
                                {
                                    let parameter = ParameterDescription::new(
                                        target_index,
                                        source_param.name(),
                                    );
                                    context
                                        .push(ErrorContext::ExtraRequiredParameter { parameter });
                                }
                                return self.never();
                            }
                            if !check_types(
                                &mut result,
                                target_param.annotated_type(),
                                source_param.annotated_type(),
                                target_param.name(),
                                target_index,
                            ) {
                                return result;
                            }

                            // Align fixed suffixes from the end, reusing the source variadic for
                            // any additional target suffix elements.
                            let source_suffix_len = parameters
                                .source_iter
                                .as_slice()
                                .iter()
                                .take_while(|parameter| parameter.is_positional())
                                .count();
                            for _ in source_suffix_len..target_suffix_len {
                                let Some(target_parameter) = parameters.peek_target() else {
                                    break;
                                };
                                target_index += 1;
                                if !check_types(
                                    &mut result,
                                    target_parameter.annotated_type(),
                                    source_param.annotated_type(),
                                    target_parameter.name(),
                                    target_index,
                                ) {
                                    return result;
                                }
                                parameters.next_target();
                            }
                        }

                        (
                            ParameterKind::KeywordOnly { name, .. },
                            ParameterKind::PositionalOnly { .. }
                            | ParameterKind::PositionalOrKeyword { .. },
                        ) => {
                            if let Some(context) = error_context {
                                context.push(
                                    ErrorContext::ParameterMustAcceptPositionalArguments {
                                        name: name.clone(),
                                    },
                                );
                            }
                            return self.never();
                        }

                        (
                            _,
                            ParameterKind::KeywordOnly { .. }
                            | ParameterKind::KeywordVariadic { .. },
                        ) => {
                            // Keyword parameters are not considered in this loop as the order of
                            // parameters is not important for them and so they are checked by
                            // doing name-based lookups.
                            break;
                        }

                        _ => return self.never(),
                    }
                    target_index += 1;
                }
            }
        }

        // At this point, the remaining parameters in `target` are keyword-only or keyword-variadic.
        // But, `source` could contain any unmatched positional parameters.
        let (source_params, target_params) = parameters.into_remaining();

        // Collect all the keyword-only parameters and the unmatched standard parameters.
        let mut source_keywords = FxHashMap::default();

        // Type of the variadic keyword parameter in `source`.
        //
        // This is an option representing the presence (and annotated type) of a keyword-variadic
        // parameter in `source`.
        let mut source_keyword_variadic: Option<Type<'db>> = None;

        for source_param in source_params {
            match source_param.kind() {
                ParameterKind::KeywordOnly { name, .. }
                | ParameterKind::PositionalOrKeyword { name, .. } => {
                    source_keywords.insert(name.as_str(), source_param);
                }
                ParameterKind::KeywordVariadic { .. } => {
                    source_keyword_variadic = Some(source_param.annotated_type());
                }
                ParameterKind::PositionalOnly { default_type, .. } => {
                    // These are the unmatched positional-only parameters in `source` from the
                    // previous loop. They cannot be matched against any parameter in `target` which
                    // only contains keyword-only and keyword-variadic parameters. However, if the
                    // parameter has a default, it's valid because callers don't need to provide it.
                    if default_type.is_none() && !specialize_target_tail {
                        if let Some(context) = error_context {
                            if let Some(source_name) = source_param.name()
                                && target_parameters
                                    .iter()
                                    .any(|target_param| target_param.name() == Some(source_name))
                            {
                                context.push(ErrorContext::ParameterMustAcceptKeywordArguments {
                                    source_name: Some(source_name.clone()),
                                    target_name: source_name.clone(),
                                });
                            } else {
                                let parameter =
                                    ParameterDescription::new(target_index, source_param.name());
                                context.push(ErrorContext::ExtraRequiredParameter { parameter });
                            }
                        }
                        return self.never();
                    }
                }
                ParameterKind::Variadic { .. } => {}
            }
        }

        for target_param in target_keywords.into_iter().chain(target_params) {
            match target_param.kind() {
                ParameterKind::KeywordOnly {
                    name: target_name,
                    default_type: target_default,
                }
                | ParameterKind::PositionalOrKeyword {
                    name: target_name,
                    default_type: target_default,
                } => {
                    let source_param = source_keywords.remove(&**target_name).or_else(|| {
                        // For a deferred keyword, its destination may already have been
                        // compared positionally with a different target parameter.
                        if target_param.is_positional() {
                            source_parameters
                                .keyword_by_name(target_name)
                                .map(|(_, param)| param)
                        } else {
                            None
                        }
                    });
                    if let Some(source_param) = source_param {
                        // The positional form of this call fills a different source slot.
                        if !source_param.has_default() && target_param.is_positional() {
                            if let Some(context) = error_context {
                                context.push(ErrorContext::ExtraRequiredParameter {
                                    parameter: ParameterDescription::new(
                                        target_index,
                                        source_param.name(),
                                    ),
                                });
                            }
                            return self.never();
                        }

                        match source_param.kind() {
                            ParameterKind::PositionalOrKeyword {
                                default_type: source_default,
                                ..
                            }
                            | ParameterKind::KeywordOnly {
                                default_type: source_default,
                                ..
                            } => {
                                if source_default.is_none() && target_default.is_some() {
                                    if let Some(context) = error_context {
                                        context.push(parameter_must_have_default(
                                            source_param,
                                            target_index,
                                        ));
                                    }
                                    return self.never();
                                }
                                if !check_types(
                                    &mut result,
                                    target_param.annotated_type(),
                                    source_param.annotated_type(),
                                    target_param.name(),
                                    target_index,
                                ) {
                                    return result;
                                }
                            }
                            _ => unreachable!(
                                "`source_keywords` should only contain keyword-only or standard parameters"
                            ),
                        }
                    } else if let Some(source_keyword_variadic) = source_keyword_variadic {
                        if !check_types(
                            &mut result,
                            target_param.annotated_type(),
                            source_keyword_variadic,
                            target_param.name(),
                            target_index,
                        ) {
                            return result;
                        }
                    } else {
                        if let Some(context) = error_context {
                            let parameter =
                                ParameterDescription::new(target_index, target_param.name());
                            context.push(ErrorContext::MissingParameter { parameter });
                        }
                        return self.never();
                    }
                }
                ParameterKind::KeywordVariadic { .. } => {
                    let Some(source_keyword_variadic) = source_keyword_variadic else {
                        // For a `source <: target` relationship, if `target` has a keyword variadic
                        // parameter, `source` must also have a keyword variadic parameter.
                        if let Some(context) = error_context
                            && target_parameters.as_paramspec_with_prefix().is_none()
                        {
                            context.push(ErrorContext::MissingVariadicKeywordParameter);
                        }
                        return self.never();
                    };

                    // An explicit source keyword takes precedence over its `**kwargs`. Unless
                    // the target also binds that name explicitly, values from its keyword
                    // variadic must therefore be compatible with the source parameter too.
                    for source_param in &source_parameters {
                        let Some(source_name) = source_param.keyword_name() else {
                            continue;
                        };
                        if !source_keywords.contains_key(source_name.as_str())
                            || target_parameters
                                .keyword_by_name(source_name.as_str())
                                .is_some()
                        {
                            continue;
                        }
                        if !check_types(
                            &mut result,
                            target_param.annotated_type(),
                            source_param.annotated_type(),
                            Some(source_name),
                            target_index,
                        ) {
                            return result;
                        }
                    }

                    if !check_types(
                        &mut result,
                        target_param.annotated_type(),
                        source_keyword_variadic,
                        target_param.name(),
                        target_index,
                    ) {
                        return result;
                    }
                }
                _ => {
                    // This can only occur in case of a syntax error.
                    return self.never();
                }
            }
        }

        // If there are still unmatched keyword parameters from `source`, then they should be
        // optional otherwise the subtype relation is invalid.
        #[expect(
            clippy::iter_over_hash_type,
            reason = "any required unmatched keyword parameter makes the relation invalid"
        )]
        for (_, source_param) in source_keywords {
            if !source_param.has_default() && !specialize_target_tail {
                if let Some(context) = error_context {
                    let parameter = ParameterDescription::new(target_index, source_param.name());
                    context.push(ErrorContext::ExtraRequiredParameter { parameter });
                }
                return self.never();
            }
        }

        result
    }
}

/// The tail of a `Concatenate[T1, T2, Tn, tail]` form.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash, get_size2::GetSize, salsa::SalsaValue)]
pub(crate) enum ConcatenateTail<'db> {
    /// Represents the `Concatenate[T1, T2, Tn, ...]` form where the prefix parameters are followed
    /// by a gradual `*args: Any, **kwargs: Any`.
    Gradual,

    /// Represents the `Concatenate[T1, T2, Tn, P]` form where the prefix parameters are followed by
    /// a `ParamSpec` type variable.
    ParamSpec(BoundTypeVarInstance<'db>),
}

/// The kind of parameter list represented.
///
/// For annotation-derived parameter lists, the kind records the form of the original annotation
/// and must be preserved when its parameter types are transformed. In particular, specializing a
/// standard `(*args: T, **kwargs: T)` parameter list with `T = Any` does not make it gradual.
#[derive(
    Copy, Clone, Debug, Default, PartialEq, Eq, Hash, get_size2::GetSize, salsa::SalsaValue,
)]
pub(crate) enum ParametersKind<'db> {
    /// A standard parameter list.
    #[default]
    Standard,

    /// A parameter list with a gradual variadic pair, optionally alongside fixed parameters.
    ///
    /// Per [the typing specification], the pair `*args: Any, **kwargs: Any` is equivalent to
    /// `...`. Other parameters retain their names, kinds, types, and defaults. A positional-only
    /// prefix followed by the pair is represented by `Concatenate(ConcatenateTail::Gradual)`.
    ///
    /// Note: This flag can also result from invalid forms of `Callable` annotations.
    ///
    /// [the typing specification]: https://typing.python.org/en/latest/spec/callables.html#meaning-of-in-callable
    Gradual,

    /// Represents the "top" parameters: top materialization of Gradual parameters, or infinite
    /// union of all possible parameter signatures.
    Top,

    /// Represents a parameter list containing a `ParamSpec` as the _only_ parameter.
    ///
    /// Note that this is distinct from a parameter list _containing_ a `ParamSpec` which is
    /// represented using the `Concatenate` variant.
    ParamSpec(BoundTypeVarInstance<'db>),

    /// Represents a parameter list containing positional-only parameters followed by either a
    /// gradual form (`...`) or a `ParamSpec`.
    ///
    /// This is used to represent the parameter list of a `Concatenate[T1, T2, Tn, ...]` and
    /// `Concatenate[T1, T2, Tn, P]` form.
    Concatenate(ConcatenateTail<'db>),
}

/// Represents a list of parameters in a function signature.
///
/// ## Representation
///
/// The way this is represented internally is a bit subtle given that both `value` and `kind` fields
/// need to follow certain invariants to correctly represent the different forms of parameter lists.
///
/// The `value` field should contain the parameters that participate in the callable signature
/// proper. For example, even if this represents a `Gradual` form, the `value` field should still
/// contain the `*args: Any` and `**kwargs: Any` parameter. A `**kwargs: Unpack[TypedDict]`
/// parameter is normalized to the keyword-only parameters exposed to callers plus a possible
/// trailing `**kwargs` parameter for explicit extra items or an open `TypedDict`.
///
/// The `kind` field is used to indicate the specific form of the parameter list which can,
/// optionally, include additional information such as the bound `ParamSpec` type variable.
// TODO: Given how the current structure is laid out which needs to follow certain invariants
// between the `value` and `kind` field, it would be better to structure it such that these
// invariants are followed at the type level instead.
#[derive(Clone, Debug, PartialEq, Eq, Hash, get_size2::GetSize, salsa::SalsaValue)]
struct ParametersData<'db> {
    // TODO: use SmallVec here once invariance bug is fixed
    value: Box<[Parameter<'db>]>,
    kind: ParametersKind<'db>,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash, get_size2::GetSize, salsa::SalsaValue)]
pub(crate) struct Parameters<'db> {
    data: Arc<ParametersData<'db>>,
}

impl<'db> Parameters<'db> {
    /// Create a parameter list with an explicit kind.
    ///
    /// This constructor does not infer the kind from the parameter types or normalize an unpacked
    /// `TypedDict`. Use [`Self::standard`] for a known standard parameter list and
    /// [`Self::from_annotation`] when the kind should be inferred from annotations; preserve the
    /// existing kind when transforming a parameter list.
    fn new(value: impl Into<Box<[Parameter<'db>]>>, kind: ParametersKind<'db>) -> Self {
        let value = value.into();
        if value.is_empty() && kind == ParametersKind::Standard {
            return Self::empty();
        }
        Self {
            data: Arc::new(ParametersData { value, kind }),
        }
    }

    /// Create a parameter list, normalizing it and inferring its kind from annotations.
    ///
    /// Unpacking a bottom tuple produces [top parameters](Self::top), since no call is valid.
    /// The kind of the parameter list is determined based on the provided parameters. Specifically,
    /// if the parameter list contains `*args` and `**kwargs`, then it checks their annotated types
    /// and the presence of other parameter kinds to determine if they represent a gradual form, a
    /// `ParamSpec`, or a `Concatenate` form. `**kwargs: Unpack[TypedDict]` is normalized here by
    /// synthesizing keyword-only parameters for the unpacked keys and a possible trailing
    /// `**kwargs` parameter for explicit extra items or an open `TypedDict`.
    pub(crate) fn from_annotation(
        db: &'db dyn Db,
        parameters: impl IntoIterator<Item = Parameter<'db>>,
    ) -> Self {
        let parameters = parameters.into_iter();
        let mut value: Vec<Parameter<'db>> = Vec::with_capacity(parameters.size_hint().0);

        for parameter in parameters {
            if let Some(unpacked_typed_dict) = parameter.unpacked_typed_dict(db) {
                Self::push_unpacked_typed_dict(db, &mut value, &parameter, unpacked_typed_dict);
            } else {
                value.push(parameter);
            }
        }

        Self::from_normalized(db, value)
    }

    fn push_unpacked_typed_dict(
        db: &'db dyn Db,
        value: &mut Vec<Parameter<'db>>,
        parameter: &Parameter<'db>,
        unpacked_typed_dict: TypedDictType<'db>,
    ) {
        let kwargs_name = parameter
            .name()
            .expect("keyword variadic parameter always has a name")
            .clone();

        // The schema already has unique keys. Only parameters preceding `**kwargs`
        // can shadow a field.
        let preceding = value.len();
        for (name, field) in unpacked_typed_dict.items(db) {
            if value[..preceding]
                .iter()
                .any(|existing| existing.callable_by_name(name.as_str()))
            {
                continue;
            }

            value.push(
                Parameter::keyword_only(name.clone())
                    .with_annotated_type(field.declared_ty)
                    .with_optional_default_type((!field.is_required()).then_some(Type::unknown()))
                    .with_definition(field.first_declaration())
                    .with_source_parameter_index(parameter.source_parameter_index()),
            );
        }

        if let Some(extra_items) = unpacked_typed_dict.openness(db).effective_extra_items() {
            value.push(
                Parameter::keyword_variadic(kwargs_name)
                    .with_annotated_type(extra_items.declared_ty)
                    .with_source_parameter_index(parameter.source_parameter_index()),
            );
        }
    }

    fn from_normalized(db: &'db dyn Db, value: Vec<Parameter<'db>>) -> Self {
        let mut kind = ParametersKind::Standard;

        let variadic_param = value.iter().find_position(|param| param.is_variadic());
        // An unpacked bottom tuple admits no argument list, including the empty one.
        if let Some((_, variadic)) = variadic_param
            && variadic.has_starred_annotation()
            && variadic
                .annotated_type()
                .exact_tuple_instance_spec(db)
                .is_some_and(|tuple| tuple.has_bottom_segment())
        {
            return Self::top();
        }

        let keyword_variadic_param = value
            .iter()
            .find_position(|param| param.is_keyword_variadic());

        if let (
            Some((variadic_index, variadic)),
            Some((keyword_variadic_index, keyword_variadic)),
        ) = (variadic_param, keyword_variadic_param)
        {
            let prefix_params = value.get(..variadic_index).unwrap_or(&[]);
            let keyword_only_params = value
                .get(variadic_index + 1..keyword_variadic_index)
                .unwrap_or(&[]);

            match (variadic.annotated_type(), keyword_variadic.annotated_type()) {
                // > If the input signature in a function definition includes both a `*args` and
                // > `**kwargs` parameter and both are typed as Any (explicitly or implicitly
                // > because it has no annotation), a type checker should treat this as the
                // > equivalent of `...`. Any other parameters in the signature are unaffected and
                // > are retained as part of the signature.
                //
                // https://typing.python.org/en/latest/spec/callables.html#meaning-of-in-callable
                (Type::Dynamic(_), Type::Dynamic(_)) => {
                    if keyword_only_params.is_empty()
                        && !prefix_params.is_empty()
                        && prefix_params.iter().all(Parameter::is_positional_only)
                    {
                        kind = ParametersKind::Concatenate(ConcatenateTail::Gradual);
                    } else {
                        kind = ParametersKind::Gradual;
                    }
                }

                // > A function declared as
                // > `def inner(a: A, b: B, *args: P.args, **kwargs: P.kwargs) -> R`
                // > has type `Callable[Concatenate[A, B, P], R]`. Placing keyword-only parameters
                // > between the `*args` and `**kwargs` is forbidden.
                //
                // https://typing.python.org/en/latest/spec/generics.html#id5
                (Type::TypeVar(variadic_typevar), Type::TypeVar(keyword_variadic_typevar))
                    if keyword_only_params.is_empty() =>
                {
                    if let (Some(ParamSpecAttrKind::Args), Some(ParamSpecAttrKind::Kwargs)) = (
                        variadic_typevar.paramspec_attr(db),
                        keyword_variadic_typevar.paramspec_attr(db),
                    ) {
                        let typevar = variadic_typevar.without_paramspec_attr(db);
                        if typevar.is_same_typevar_as(
                            db,
                            keyword_variadic_typevar.without_paramspec_attr(db),
                        ) {
                            if prefix_params.is_empty() {
                                kind = ParametersKind::ParamSpec(typevar);
                            } else if prefix_params.iter().all(Parameter::is_positional) {
                                // TODO: Currently, we accept both positional-only and
                                // positional-or-keyword parameter but we should raise a warning to
                                // let users know that these parameters should be positional-only
                                kind = ParametersKind::Concatenate(ConcatenateTail::ParamSpec(
                                    typevar,
                                ));
                            }
                        }
                    }
                }
                _ => {}
            }
        }

        Self::new(value, kind)
    }

    /// Create an empty parameter list.
    pub(crate) fn empty() -> Self {
        // Binding a receiver often leaves no parameters. Give each worker its own empty list
        // so that cloning these signatures does not contend on one shared reference count.
        thread_local! {
            static EMPTY: Parameters<'static> = Parameters {
                data: Arc::new(ParametersData {
                    value: Box::default(),
                    kind: ParametersKind::Standard,
                }),
            };
        }
        EMPTY.with(Clone::clone)
    }

    /// Create a standard parameter list without inferring its kind or normalizing annotations.
    pub(crate) fn standard(parameters: impl IntoIterator<Item = Parameter<'db>>) -> Self {
        Self::new(
            parameters.into_iter().collect::<Box<[_]>>(),
            ParametersKind::Standard,
        )
    }

    pub(crate) fn as_slice(&self) -> &[Parameter<'db>] {
        &self.data.value
    }

    pub(crate) fn kind(&self) -> ParametersKind<'db> {
        self.data.kind
    }

    /// Return a copy of this parameter list with the given prefix parameters.
    fn with_prefix(&self, prefix_parameters: impl IntoIterator<Item = Parameter<'db>>) -> Self {
        let mut prefix_parameters = prefix_parameters.into_iter().collect::<Vec<_>>();
        if prefix_parameters.is_empty() || self.is_top() {
            return self.clone();
        }

        let kind = match self.data.kind {
            ParametersKind::Standard => ParametersKind::Standard,
            ParametersKind::Gradual
                if prefix_parameters.iter().all(Parameter::is_positional_only)
                    && matches!(
                        self.data.value.as_ref(),
                        [variadic, keyword_variadic]
                            if variadic.is_variadic()
                                && keyword_variadic.is_keyword_variadic()
                    ) =>
            {
                ParametersKind::Concatenate(ConcatenateTail::Gradual)
            }
            ParametersKind::Gradual => ParametersKind::Gradual,
            ParametersKind::ParamSpec(typevar) => {
                ParametersKind::Concatenate(ConcatenateTail::ParamSpec(typevar))
            }
            ParametersKind::Concatenate(tail) => ParametersKind::Concatenate(tail),
            ParametersKind::Top => return self.clone(),
        };

        prefix_parameters.extend(self.iter().cloned());
        Self::new(prefix_parameters, kind)
    }

    /// Rebuild this parameter list after transforming its existing parameters.
    ///
    /// Unlike [`Self::from_annotation`], this preserves the provenance of the original parameter
    /// list instead of inferring a new kind from the transformed annotation types. Structural
    /// kinds are normalized when a transformation removes or rearranges their tail parameters.
    fn with_transformed_parameters(
        &self,
        parameters: impl IntoIterator<Item = Parameter<'db>>,
    ) -> Self {
        let parameters = parameters.into_iter().collect::<Box<[_]>>();
        let variadic_index = parameters.iter().position(Parameter::is_variadic);
        let keyword_variadic_index = parameters.iter().position(Parameter::is_keyword_variadic);

        let kind = match self.data.kind {
            ParametersKind::Standard => ParametersKind::Standard,
            ParametersKind::Gradual
                if variadic_index.is_some() && keyword_variadic_index.is_some() =>
            {
                ParametersKind::Gradual
            }
            ParametersKind::Gradual => ParametersKind::Standard,
            ParametersKind::Top => ParametersKind::Top,
            ParametersKind::ParamSpec(typevar) => {
                if matches!((variadic_index, keyword_variadic_index), (Some(0), Some(1)))
                    && parameters.len() == 2
                {
                    ParametersKind::ParamSpec(typevar)
                } else {
                    ParametersKind::Standard
                }
            }
            ParametersKind::Concatenate(tail) => {
                let Some(variadic_index) = variadic_index else {
                    return Self::standard(parameters);
                };
                let Some(keyword_variadic_index) = keyword_variadic_index else {
                    return Self::standard(parameters);
                };
                let prefix = &parameters[..variadic_index];
                let has_adjacent_tail = keyword_variadic_index == variadic_index + 1;

                match tail {
                    ConcatenateTail::Gradual => {
                        if has_adjacent_tail
                            && !prefix.is_empty()
                            && prefix.iter().all(Parameter::is_positional_only)
                        {
                            ParametersKind::Concatenate(tail)
                        } else {
                            ParametersKind::Gradual
                        }
                    }
                    ConcatenateTail::ParamSpec(typevar) if has_adjacent_tail => {
                        if prefix.is_empty() {
                            ParametersKind::ParamSpec(typevar)
                        } else if prefix.iter().all(Parameter::is_positional) {
                            ParametersKind::Concatenate(tail)
                        } else {
                            ParametersKind::Standard
                        }
                    }
                    ConcatenateTail::ParamSpec(_) => ParametersKind::Standard,
                }
            }
        };

        Self::new(parameters, kind)
    }

    /// Return a copy of this parameter list without its first parameter.
    ///
    /// Removing the only prefix parameter from a `Concatenate` form leaves the tail as a plain
    /// gradual or `ParamSpec` parameter list.
    fn without_first(&self) -> Self {
        self.with_transformed_parameters(self.iter().skip(1).cloned())
    }

    /// Returns whether the parameter list contains a gradual variadic pair.
    pub(crate) fn is_gradual(&self) -> bool {
        matches!(
            self.data.kind,
            ParametersKind::Gradual | ParametersKind::Concatenate(ConcatenateTail::Gradual)
        )
    }

    /// Returns whether the entire parameter list is gradual, with no fixed parameters.
    pub(super) fn is_fully_gradual(&self) -> bool {
        self.kind() == ParametersKind::Gradual && self.len() == 2
    }

    fn without_variadics(&self) -> Self {
        Self::standard(
            self.iter()
                .filter(|param| !param.is_variadic() && !param.is_keyword_variadic())
                .cloned(),
        )
    }

    fn with_unrestricted_variadics(&self) -> Self {
        Self::standard(self.iter().cloned().map(|param| {
            if param.is_variadic() || param.is_keyword_variadic() {
                param.with_annotated_type(Type::object())
            } else {
                param
            }
        }))
    }

    fn has_unrestricted_variadics(&self, db: &'db dyn Db) -> bool {
        let is_object = |(_, parameter): (usize, &Parameter<'db>)| {
            parameter
                .annotated_type()
                .resolve_type_alias(db)
                .is_object()
        };
        self.variadic().is_some_and(is_object) && self.keyword_variadic().is_some_and(is_object)
    }

    pub(crate) fn is_top(&self) -> bool {
        matches!(self.data.kind, ParametersKind::Top)
    }

    /// Returns whether this is the bottom parameter list, `(*args: object, **kwargs: object)`,
    /// which accepts every call.
    pub(crate) fn is_bottom(&self) -> bool {
        // `Parameters::top()` stores the same parameter list, but `ParametersKind::Top`
        // makes it reject every call. Bottom parameters use `ParametersKind::Standard`,
        // so check the kind before checking the parameter types.
        self.is_standard()
            && matches!(
                self.as_slice(),
                [variadic, keyword_variadic]
                    if variadic.is_variadic()
                        && variadic.annotated_type().is_object()
                        && keyword_variadic.is_keyword_variadic()
                        && keyword_variadic.annotated_type().is_object()
            )
    }

    /// Returns `true` if the parameters are a standard parameter list (not gradual, top,
    /// `ParamSpec`, or `Concatenate`).
    pub(crate) fn is_standard(&self) -> bool {
        matches!(self.data.kind, ParametersKind::Standard)
    }

    /// Returns the bound `ParamSpec` type variable if the parameter list is exactly `P`.
    ///
    /// For either `P` or `Concatenate[<prefix-params>, P]`, use [`as_paramspec_with_prefix`].
    ///
    /// [`as_paramspec_with_prefix`]: Self::as_paramspec_with_prefix
    pub(crate) fn as_paramspec(&self) -> Option<BoundTypeVarInstance<'db>> {
        match self.data.kind {
            ParametersKind::ParamSpec(bound_typevar) => Some(bound_typevar),
            _ => None,
        }
    }

    /// Returns the prefix parameters and bound `ParamSpec` if this parameter list is either `P` or
    /// `Concatenate[<prefix-params>, P]`.
    ///
    /// For the narrower bare-`P` case, use [`as_paramspec`].
    ///
    /// [`as_paramspec`]: Self::as_paramspec
    pub(crate) fn as_paramspec_with_prefix<'a>(
        &'a self,
    ) -> Option<(&'a [Parameter<'db>], BoundTypeVarInstance<'db>)> {
        match self.data.kind {
            ParametersKind::ParamSpec(typevar) => Some((&[], typevar)),
            ParametersKind::Concatenate(ConcatenateTail::ParamSpec(typevar)) => Some((
                &self.data.value[..self.data.value.len().saturating_sub(2)],
                typevar,
            )),
            _ => None,
        }
    }

    /// Return todo parameters: (*args: Todo, **kwargs: Todo)
    pub(crate) fn todo() -> Self {
        Self::new(
            [
                Parameter::variadic(Name::new_static("args"))
                    .with_annotated_type(todo_type!("todo signature *args")),
                Parameter::keyword_variadic(Name::new_static("kwargs"))
                    .with_annotated_type(todo_type!("todo signature **kwargs")),
            ],
            ParametersKind::Gradual,
        )
    }

    /// Return parameters that represents a gradual form using `...` as the only parameter.
    ///
    /// Internally, this is represented as `(*Any, **Any)` that accepts parameters of type [`Any`].
    ///
    /// [`Any`]: DynamicType::Any
    pub(crate) fn gradual_form() -> Self {
        Self::new(
            [
                Parameter::variadic(Name::new_static("args"))
                    .with_annotated_type(Type::Dynamic(DynamicType::Any)),
                Parameter::keyword_variadic(Name::new_static("kwargs"))
                    .with_annotated_type(Type::Dynamic(DynamicType::Any)),
            ],
            ParametersKind::Gradual,
        )
    }

    pub(crate) fn paramspec(db: &'db dyn Db, typevar: BoundTypeVarInstance<'db>) -> Self {
        Self::new(
            [
                Parameter::variadic(Name::new_static("args")).with_annotated_type(Type::TypeVar(
                    typevar.with_paramspec_attr(db, ParamSpecAttrKind::Args),
                )),
                Parameter::keyword_variadic(Name::new_static("kwargs")).with_annotated_type(
                    Type::TypeVar(typevar.with_paramspec_attr(db, ParamSpecAttrKind::Kwargs)),
                ),
            ],
            ParametersKind::ParamSpec(typevar),
        )
    }

    /// Create a parameter list representing a `Concatenate` form with the given prefix parameters
    /// and the tail (either gradual or a `ParamSpec`).
    ///
    /// Internally, this is represented as either:
    /// - `(<prefix_params>, /, *args: Any, **kwargs: Any)` for the gradual form, or
    /// - `(<prefix_params>, /, *args: P.args, **kwargs: P.kwargs)` for the `ParamSpec` form.
    pub(crate) fn concatenate(
        db: &'db dyn Db,
        mut prefix_params: Vec<Parameter<'db>>,
        concatenate_tail: ConcatenateTail<'db>,
    ) -> Self {
        let (args_type, kwargs_type) = match concatenate_tail {
            ConcatenateTail::Gradual => (Type::any(), Type::any()),
            ConcatenateTail::ParamSpec(typevar) => (
                Type::TypeVar(typevar.with_paramspec_attr(db, ParamSpecAttrKind::Args)),
                Type::TypeVar(typevar.with_paramspec_attr(db, ParamSpecAttrKind::Kwargs)),
            ),
        };
        prefix_params.extend([
            Parameter::variadic(Name::new_static("args")).with_annotated_type(args_type),
            Parameter::keyword_variadic(Name::new_static("kwargs"))
                .with_annotated_type(kwargs_type),
        ]);
        Self::new(prefix_params, ParametersKind::Concatenate(concatenate_tail))
    }

    /// Return parameters that represents an unknown list of parameters.
    ///
    /// Internally, this is represented as `(*Unknown, **Unknown)` that accepts parameters of type
    /// [`Unknown`].
    ///
    /// [`Unknown`]: crate::types::DynamicType::Unknown
    pub(crate) fn unknown() -> Self {
        Self::new(
            [
                Parameter::variadic(Name::new_static("args"))
                    .with_annotated_type(Type::Dynamic(DynamicType::Unknown)),
                Parameter::keyword_variadic(Name::new_static("kwargs"))
                    .with_annotated_type(Type::Dynamic(DynamicType::Unknown)),
            ],
            ParametersKind::Gradual,
        )
    }

    /// Return parameters that represents `(*args: object, **kwargs: object)`, the bottom signature
    /// (accepts any call, so subtype of all other signatures.)
    pub(crate) fn bottom() -> Self {
        Self::new(
            [
                Parameter::variadic(Name::new_static("args")).with_annotated_type(Type::object()),
                Parameter::keyword_variadic(Name::new_static("kwargs"))
                    .with_annotated_type(Type::object()),
            ],
            ParametersKind::Standard,
        )
    }

    /// Return the "top" parameters (infinite union of all possible parameters), which cannot
    /// accept any call, since there is no possible call that satisfies all possible parameter
    /// signatures. This is not `(*Never, **Never)`, which is equivalent to no parameters at all
    /// and still accepts the empty call `()`; it has to be represented instead as a special
    /// `ParametersKind`.
    pub(crate) fn top() -> Self {
        Self::new(
            // We always emit `called-top-callable` for any call to the top callable (based on the
            // `kind` below), so we otherwise give it the most permissive signature`(*object,
            // **object)`, so that we avoid emitting any other errors about arity mismatches.
            [
                Parameter::variadic(Name::new_static("args")).with_annotated_type(Type::object()),
                Parameter::keyword_variadic(Name::new_static("kwargs"))
                    .with_annotated_type(Type::object()),
            ],
            ParametersKind::Top,
        )
    }

    fn from_parameters(
        db: &'db dyn Db,
        index: &SemanticIndex<'db>,
        parameters: &ast::Parameters,
        has_implicitly_positional_first_parameter: bool,
        annotation: &impl Fn(&ast::Expr) -> (Type<'db>, TypeExpressionFlags),
    ) -> Self {
        let ast::Parameters {
            posonlyargs,
            args,
            vararg,
            kwonlyargs,
            kwarg,
            range: _,
            node_index: _,
        } = parameters;

        let default_type = |param: &ast::ParameterWithDefault| {
            param.default().map(|_| {
                ParameterDefault::Deferred(index.expect_single_definition(db, &param.parameter))
            })
        };

        let pos_only_param = |param: &ast::ParameterWithDefault| {
            Parameter::from_node_and_kind(
                db,
                index,
                annotation,
                &param.parameter,
                ParameterKind::PositionalOnly {
                    name: Some(param.parameter.name.id.clone()),
                    default_type: default_type(param),
                },
            )
        };

        let mut positional_only: Vec<Parameter> = posonlyargs.iter().map(pos_only_param).collect();

        let mut pos_or_keyword_iter = args.iter();

        // If there are no PEP-570 positional-only parameters, check for the legacy PEP-484 convention
        // for denoting positional-only parameters (parameters that start with `__` and do not end with `__`)
        if positional_only.is_empty() {
            let pos_or_keyword_iter = pos_or_keyword_iter.by_ref();

            if has_implicitly_positional_first_parameter {
                positional_only.extend(pos_or_keyword_iter.next().map(pos_only_param));
            }

            positional_only.extend(
                pos_or_keyword_iter
                    .peeking_take_while(|param| param.uses_pep_484_positional_only_convention())
                    .map(pos_only_param),
            );
        }

        let positional_or_keyword = pos_or_keyword_iter.map(|arg| {
            Parameter::from_node_and_kind(
                db,
                index,
                annotation,
                &arg.parameter,
                ParameterKind::PositionalOrKeyword {
                    name: arg.parameter.name.id.clone(),
                    default_type: default_type(arg),
                },
            )
        });

        let variadic = vararg.as_ref().map(|arg| {
            Parameter::from_node_and_kind(
                db,
                index,
                annotation,
                arg,
                ParameterKind::Variadic {
                    name: arg.name.id.clone(),
                },
            )
        });

        let keyword_only = kwonlyargs.iter().map(|arg| {
            Parameter::from_node_and_kind(
                db,
                index,
                annotation,
                &arg.parameter,
                ParameterKind::KeywordOnly {
                    name: arg.parameter.name.id.clone(),
                    default_type: default_type(arg),
                },
            )
        });

        let keywords = kwarg.as_ref().map(|arg| {
            Parameter::from_node_and_kind(
                db,
                index,
                annotation,
                arg,
                ParameterKind::KeywordVariadic {
                    name: arg.name.id.clone(),
                },
            )
        });

        Self::from_annotation(
            db,
            positional_only
                .into_iter()
                .chain(positional_or_keyword)
                .chain(variadic)
                .chain(keyword_only)
                .chain(keywords)
                .enumerate()
                .map(|(index, parameter)| parameter.with_source_parameter_index(Some(index))),
        )
    }

    fn apply_type_mapping_impl<'a>(
        &self,
        db: &'db dyn Db,
        type_mapping: &TypeMapping<'a, 'db>,
        tcx: TypeContext<'db>,
        visitor: &ApplyTypeMappingVisitor<'_, 'db>,
    ) -> Self {
        let kind = if let TypeMapping::Materialize(materialization_kind) = type_mapping
            && self.is_gradual()
        {
            match materialization_kind {
                // A gradual tail may require additional arguments, so no call is guaranteed.
                MaterializationKind::Top => return Self::top(),
                MaterializationKind::Bottom if self.is_fully_gradual() => return Self::bottom(),
                // Materializing the parameter types below turns the gradual variadics into
                // `*object, **object` and retains any explicit parameters.
                MaterializationKind::Bottom => ParametersKind::Standard,
            }
        } else if matches!(type_mapping, TypeMapping::FreshenBoundTypeVars { .. }) {
            let freshen = |paramspec| {
                Type::TypeVar(paramspec)
                    .apply_type_mapping_impl(db, type_mapping, tcx, visitor)
                    .as_typevar()
                    .unwrap_or(paramspec)
            };
            // The structural tail and its two component annotations identify the same ParamSpec.
            match self.data.kind {
                ParametersKind::ParamSpec(paramspec) => {
                    ParametersKind::ParamSpec(freshen(paramspec))
                }
                ParametersKind::Concatenate(ConcatenateTail::ParamSpec(paramspec)) => {
                    ParametersKind::Concatenate(ConcatenateTail::ParamSpec(freshen(paramspec)))
                }
                kind => kind,
            }
        } else {
            self.data.kind
        };

        // Parameters are in contravariant position, so we need to flip the type mapping.
        let type_mapping = type_mapping.flip();
        let mut mapped = self
            .iter()
            .map(|param| param.apply_type_mapping_impl(db, &type_mapping, tcx, visitor));

        // A specialization can affect only the return type. Keep sharing the parameter
        // list until the mapping changes a parameter or the kind of the list.
        let parameters = if kind != self.data.kind {
            Self::new(mapped.collect::<Box<[_]>>(), kind)
        } else if let Some((index, changed)) = mapped
            .by_ref()
            .enumerate()
            .find(|(index, parameter)| *parameter != self.data.value[*index])
        {
            let mut value = Vec::with_capacity(self.len());
            value.extend_from_slice(&self.data.value[..index]);
            value.push(changed);
            value.extend(mapped);
            Self::new(value, kind)
        } else {
            self.clone()
        };
        if matches!(type_mapping, TypeMapping::FreshenBoundTypeVars { .. })
            && let Some((_, variadic)) = parameters.variadic()
            && variadic.has_starred_annotation()
            && variadic
                .annotated_type()
                .exact_tuple_instance_spec(db)
                .is_some_and(|tuple| tuple.is_variadic())
        {
            // Resolving typevar identities does not specialize a pack. Keep its fixed boundaries
            // in the starred annotation so call binding can infer the residual tuple shape.
            parameters
        } else {
            // TODO: Make expansion an explicit operation for consumers that need it. Type
            // mappings can otherwise introduce positional suffixes after unsolved variadics,
            // which call binding does not handle correctly. This also happens when specializing
            // a class parameter unrelated to a method's pack.
            parameters.expand_starred_variadic_annotations(db)
        }
    }
    pub(crate) fn len(&self) -> usize {
        self.data.value.len()
    }

    pub(crate) fn iter(&self) -> std::slice::Iter<'_, Parameter<'db>> {
        self.data.value.iter()
    }

    /// Iterates over the `ParamSpec` bindings referenced by direct variadic component annotations.
    ///
    /// The returned bindings represent `P` itself, with the `args` or `kwargs` component removed.
    fn paramspec_component_bindings(
        &self,
        db: &'db dyn Db,
    ) -> impl Iterator<Item = BoundTypeVarInstance<'db>> + '_ {
        self.iter()
            .filter(|parameter| parameter.is_variadic() || parameter.is_keyword_variadic())
            .filter_map(move |parameter| match parameter.annotated_type() {
                Type::TypeVar(typevar)
                    if typevar.is_paramspec(db) && typevar.paramspec_attr(db).is_some() =>
                {
                    Some(typevar.without_paramspec_attr(db))
                }
                _ => None,
            })
    }

    /// Iterate initial positional parameters, not including variadic parameter, if any.
    ///
    /// For a valid signature, this will be all positional parameters. In an invalid signature,
    /// there could be non-initial positional parameters; effectively, we just won't consider those
    /// to be positional, which is fine.
    pub(crate) fn positional(&self) -> impl Iterator<Item = &Parameter<'db>> {
        self.iter().take_while(|param| param.is_positional())
    }

    /// Return parameter at given index, or `None` if index is out-of-range.
    pub(crate) fn get(&self, index: usize) -> Option<&Parameter<'db>> {
        self.data.value.get(index)
    }

    fn index_of(&self, parameter: &ParameterDescription) -> Option<usize> {
        match parameter {
            ParameterDescription::Index(index) => Some(*index),
            ParameterDescription::Named(name) => self.iter().position(|p| p.name() == Some(name)),
        }
    }

    /// Return positional parameter at given index, or `None` if `index` is out of range.
    ///
    /// Does not return variadic parameter.
    pub(crate) fn get_positional(&self, index: usize) -> Option<&Parameter<'db>> {
        self.get(index)
            .and_then(|parameter| parameter.is_positional().then_some(parameter))
    }

    /// Return a positional-only parameter (with index) with the given name.
    pub(crate) fn positional_only_by_name(&self, name: &str) -> Option<(usize, &Parameter<'db>)> {
        self.iter().enumerate().find(|(_, parameter)| {
            parameter.is_positional_only()
                && parameter
                    .name()
                    .map(|p_name| p_name == name)
                    .unwrap_or(false)
        })
    }

    /// Return the variadic parameter (`*args`), if any, and its index, or `None`.
    pub(crate) fn variadic(&self) -> Option<(usize, &Parameter<'db>)> {
        self.iter()
            .enumerate()
            .find(|(_, parameter)| parameter.is_variadic())
    }

    /// Return parameter (with index) for given name, or `None` if no such parameter.
    ///
    /// Does not return keywords (`**kwargs`) parameter.
    ///
    /// In an invalid signature, there could be multiple parameters with the same name; we will
    /// just return the first that matches.
    pub(crate) fn keyword_by_name(&self, name: &str) -> Option<(usize, &Parameter<'db>)> {
        self.iter()
            .enumerate()
            .find(|(_, parameter)| parameter.callable_by_name(name))
    }

    /// Return the keywords parameter (`**kwargs`), if any, and its index, or `None`.
    pub(crate) fn keyword_variadic(&self) -> Option<(usize, &Parameter<'db>)> {
        self.iter()
            .enumerate()
            .rfind(|(_, parameter)| parameter.is_keyword_variadic())
    }

    /// Moves required suffix elements that match a homogeneous variadic into its prefix.
    fn with_homogeneous_variadic_suffix_in_prefix(self, db: &'db dyn Db) -> Self {
        let Some((variadic_index, variadic)) = self.variadic() else {
            return self;
        };

        let matching_suffix_len = self.as_slice()[variadic_index + 1..]
            .iter()
            .take_while(|parameter| {
                parameter.is_positional_only()
                    && parameter.annotated_type().resolve_type_alias(db)
                        == variadic.annotated_type().resolve_type_alias(db)
            })
            .count();

        if matching_suffix_len == 0
            || self
                .as_slice()
                .get(variadic_index + matching_suffix_len + 1)
                .is_some_and(Parameter::is_positional)
        {
            return self;
        }

        let mut parameters = self.as_slice().to_vec();
        parameters[variadic_index..=variadic_index + matching_suffix_len].rotate_left(1);
        self.with_transformed_parameters(parameters)
    }

    /// Expands an unpacked `*args` annotation into its logical callable parameters.
    ///
    /// Preserve the original `*args` definition and source position on every expanded parameter
    /// so diagnostics can identify its declaration after specialization or overload filtering.
    ///
    /// TODO: This also expands unsolved packs, producing positional suffixes that call binding
    /// does not support. Type mappings should preserve starred annotations and leave expansion
    /// to consumers that support the expanded representation, such as signature comparison.
    ///
    /// ```python
    /// from typing import Unpack
    ///
    /// def callback(*args: Unpack[tuple[int, str]]) -> None: ...
    /// ```
    fn expand_starred_variadic_annotations(&self, db: &'db dyn Db) -> Self {
        if !self
            .data
            .value
            .iter()
            .any(|parameter| parameter.is_variadic() && parameter.has_starred_annotation())
        {
            return self.clone();
        }

        let mut expanded = false;
        let mut parameters = Vec::with_capacity(self.data.value.len());
        for parameter in &self.data.value {
            if parameter.is_variadic()
                && parameter.has_starred_annotation()
                && let Some(tuple) = parameter.annotated_type().exact_tuple_instance_spec(db)
            {
                expanded = true;
                let positional_parameter = |ty| {
                    Parameter::positional_only(None)
                        .with_annotated_type(ty)
                        .with_definition(parameter.definition())
                        .with_source_parameter_index(parameter.source_parameter_index())
                };
                match tuple.as_ref() {
                    Tuple::Fixed(tuple) => {
                        parameters.extend(tuple.iter_all_elements().map(positional_parameter));
                    }
                    Tuple::Variable(variable) => {
                        parameters
                            .extend(variable.iter_prefix_elements().map(positional_parameter));
                        let name = parameter
                            .name()
                            .cloned()
                            .unwrap_or_else(|| Name::new_static("args"));
                        let variadic = Parameter::variadic(name);
                        let variadic = match variable.variable() {
                            // Materializing `*Ts` can introduce a bottom tuple after the signature
                            // was created. Even a call supplying every fixed argument is unsafe.
                            VariableSegment::Bottom => return Self::top(),
                            VariableSegment::Homogeneous(element) => {
                                variadic.with_annotated_type(element)
                            }
                            VariableSegment::TypeVarTuple(typevartuple) => variadic
                                .with_annotated_type(Type::TypeVar(typevartuple))
                                .with_starred_annotation(),
                        };
                        parameters.push(
                            variadic
                                .with_definition(parameter.definition())
                                .with_source_parameter_index(parameter.source_parameter_index()),
                        );
                        parameters
                            .extend(variable.iter_suffix_elements().map(positional_parameter));
                    }
                }
            } else {
                parameters.push(parameter.clone());
            }
        }

        if expanded {
            self.with_transformed_parameters(parameters)
        } else {
            self.clone()
        }
    }

    /// Expands adjacent `P.args`/`P.kwargs` placeholders into their mapped parameters.
    fn expand_paramspec_variadics(&self, db: &'db dyn Db) -> Self {
        let mut variadic_index = None;
        let mut paramspec_callable = None;

        for (index, parameter) in self.iter().enumerate() {
            if !parameter.is_variadic() {
                continue;
            }

            let Some(ParamSpecValue::Callable(callable)) =
                parameter.annotated_type().as_paramspec_value(db)
            else {
                continue;
            };

            variadic_index = Some(index);
            paramspec_callable = Some(callable);
            break;
        }

        let Some(variadic_index) = variadic_index else {
            return self.clone();
        };
        let Some(paramspec_callable) = paramspec_callable else {
            return self.clone();
        };

        let Some(keyword_variadic) = self.get(variadic_index + 1) else {
            return self.clone();
        };
        if !keyword_variadic.is_keyword_variadic() {
            return self.clone();
        }

        if keyword_variadic.annotated_type().as_paramspec_value(db)
            != Some(ParamSpecValue::Callable(paramspec_callable))
        {
            return self.clone();
        }

        let [mapped_signature] = paramspec_callable.signatures(db).overloads.as_slice() else {
            return self.clone();
        };

        let expanded = mapped_signature
            .parameters()
            .with_prefix(self.data.value[..variadic_index].iter().cloned());
        if variadic_index + 2 == self.len() {
            expanded
        } else {
            let parameters = expanded
                .iter()
                .cloned()
                .chain(self.data.value[variadic_index + 2..].iter().cloned());
            expanded.with_transformed_parameters(parameters)
        }
    }
}

impl<'db, 'a> IntoIterator for &'a Parameters<'db> {
    type Item = &'a Parameter<'db>;
    type IntoIter = std::slice::Iter<'a, Parameter<'db>>;

    fn into_iter(self) -> Self::IntoIter {
        self.data.value.iter()
    }
}

impl<'db> std::ops::Index<usize> for Parameters<'db> {
    type Output = Parameter<'db>;

    fn index(&self, index: usize) -> &Self::Output {
        &self.data.value[index]
    }
}

#[derive(Clone, Debug, PartialEq, Eq, get_size2::GetSize)]
pub(crate) struct ParameterDisplayName<N> {
    name: N,
    prefix: ParameterNamePrefix,
}

impl ParameterDisplayName<&Name> {
    pub(crate) fn into_owned(self) -> ParameterDisplayName<Name> {
        ParameterDisplayName {
            name: (*self.name).clone(),
            prefix: self.prefix,
        }
    }
}

impl<N: AsRef<str>> fmt::Display for ParameterDisplayName<N> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.prefix.as_str())?;
        f.write_str(self.name.as_ref())
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, get_size2::GetSize)]
enum ParameterNamePrefix {
    None,
    Variadic,
    KeywordVariadic,
}

impl ParameterNamePrefix {
    const fn as_str(self) -> &'static str {
        match self {
            Self::None => "",
            Self::Variadic => "*",
            Self::KeywordVariadic => "**",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Hash, get_size2::GetSize, salsa::SalsaValue)]
pub(crate) struct Parameter<'db> {
    /// Annotated type of the parameter. If no annotation was provided, this is `Unknown`.
    annotated_type: Type<'db>,

    /// The source definition represented by this parameter, if any.
    ///
    /// For source-backed signatures, this is the definition of the parameter itself. For
    /// synthesized signatures, this can point to the field or declaration that the synthesized
    /// parameter represents, such as a dataclass field or `TypedDict` item. IDE features use this to
    /// navigate from keyword arguments back to the declaration that defines the accepted keyword.
    definition: Option<Definition<'db>>,

    /// Does the type of this parameter come from an explicit annotation, or was it inferred from
    /// the context, like `Unknown` for any normal un-annotated parameter, `Self` for the `self`
    /// parameter of instance method, or `type[Self]` for `cls` parameter of classmethods.
    pub(crate) inferred_annotation: bool,

    /// Syntax-level annotation kind for cases where the annotation has special parameter semantics.
    annotation_kind: ParameterAnnotationKind,

    /// Position of the source parameter that owns this logical parameter.
    ///
    /// Expanded tuple and `TypedDict` parameters retain the position of their original `*args` or
    /// `**kwargs` declaration. Store positions one-based so `None` does not increase the size of
    /// this struct.
    source_parameter_index: Option<NonZeroU32>,

    kind: ParameterKind<'db>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, get_size2::GetSize)]
enum ParameterAnnotationKind {
    Normal,

    /// Variadic parameters can have starred annotations, e.g.
    /// - `*args: *Ts`
    /// - `*args: *tuple[int, ...]`
    /// - `*args: *tuple[int, *tuple[str, ...], bytes]`
    ///
    /// The `*` prior to the type gives the annotation a different meaning,
    /// so this must be propagated upwards.
    Starred,

    /// The parameter was declared as `**kwargs: Unpack[TypedDict]`.
    UnpackedTypedDictKwargs,
}

impl<'db> Parameter<'db> {
    pub(crate) fn positional_only(name: Option<Name>) -> Self {
        Self {
            annotated_type: Type::unknown(),
            definition: None,
            inferred_annotation: true,
            annotation_kind: ParameterAnnotationKind::Normal,
            source_parameter_index: None,
            kind: ParameterKind::PositionalOnly {
                name,
                default_type: None,
            },
        }
    }

    pub(crate) fn positional_or_keyword(name: Name) -> Self {
        Self {
            annotated_type: Type::unknown(),
            definition: None,
            inferred_annotation: true,
            annotation_kind: ParameterAnnotationKind::Normal,
            source_parameter_index: None,
            kind: ParameterKind::PositionalOrKeyword {
                name,
                default_type: None,
            },
        }
    }

    pub(crate) fn variadic(name: Name) -> Self {
        Self {
            annotated_type: Type::unknown(),
            definition: None,
            inferred_annotation: true,
            annotation_kind: ParameterAnnotationKind::Normal,
            source_parameter_index: None,
            kind: ParameterKind::Variadic { name },
        }
    }

    pub(crate) fn keyword_only(name: Name) -> Self {
        Self {
            annotated_type: Type::unknown(),
            definition: None,
            inferred_annotation: true,
            annotation_kind: ParameterAnnotationKind::Normal,
            source_parameter_index: None,
            kind: ParameterKind::KeywordOnly {
                name,
                default_type: None,
            },
        }
    }

    pub(crate) fn keyword_variadic(name: Name) -> Self {
        Self {
            annotated_type: Type::unknown(),
            definition: None,
            inferred_annotation: true,
            annotation_kind: ParameterAnnotationKind::Normal,
            source_parameter_index: None,
            kind: ParameterKind::KeywordVariadic { name },
        }
    }

    /// Set the annotated type for this parameter. This also marks the annotation as explicit
    /// (not inferred), so it will be displayed.
    pub(crate) fn with_annotated_type(mut self, annotated_type: Type<'db>) -> Self {
        self.annotated_type = annotated_type;
        self.inferred_annotation = false;
        self
    }

    /// Set the inferred type without displaying it as an explicit annotation.
    pub(super) fn with_inferred_type(mut self, inferred_type: Type<'db>) -> Self {
        self.annotated_type = inferred_type;
        self.inferred_annotation = true;
        self
    }

    pub(crate) fn with_starred_annotation(mut self) -> Self {
        self.annotation_kind = ParameterAnnotationKind::Starred;
        self
    }

    pub(crate) fn with_default_type(mut self, default: Type<'db>) -> Self {
        match &mut self.kind {
            ParameterKind::PositionalOnly { default_type, .. }
            | ParameterKind::PositionalOrKeyword { default_type, .. }
            | ParameterKind::KeywordOnly { default_type, .. } => {
                *default_type = Some(ParameterDefault::Inferred(default));
            }
            ParameterKind::Variadic { .. } | ParameterKind::KeywordVariadic { .. } => {
                panic!("cannot set default value for variadic parameter")
            }
        }
        self
    }

    pub(crate) fn with_optional_default_type(self, default: Option<Type<'db>>) -> Self {
        if let Some(default) = default {
            self.with_default_type(default)
        } else {
            self
        }
    }

    /// Set the source definition represented by this parameter.
    pub(crate) fn with_definition(mut self, definition: Option<Definition<'db>>) -> Self {
        self.definition = definition;
        self
    }

    /// Records the source position without replacing a synthesized parameter's IDE definition.
    ///
    /// A `TypedDict` field can then keep its declaration for navigation while diagnostics refer
    /// to the enclosing `**kwargs` parameter.
    fn with_source_parameter_index(mut self, index: Option<usize>) -> Self {
        self.source_parameter_index = index
            .and_then(|index| u32::try_from(index).ok())
            .and_then(|index| index.checked_add(1))
            .and_then(NonZeroU32::new);
        self
    }

    /// Returns the original source parameter's position before variadic expansion.
    pub(crate) fn source_parameter_index(&self) -> Option<usize> {
        self.source_parameter_index
            .map(|index| index.get() as usize - 1)
    }

    fn apply_type_mapping_impl<'a>(
        &self,
        db: &'db dyn Db,
        type_mapping: &TypeMapping<'a, 'db>,
        tcx: TypeContext<'db>,
        visitor: &ApplyTypeMappingVisitor<'_, 'db>,
    ) -> Self {
        Self {
            annotated_type: self.annotated_type.apply_type_mapping_impl(
                db,
                type_mapping,
                tcx,
                visitor,
            ),
            definition: self.definition,
            kind: self
                .kind
                .apply_type_mapping_impl(db, type_mapping, tcx, visitor),
            inferred_annotation: self.inferred_annotation,
            annotation_kind: self.annotation_kind,
            source_parameter_index: self.source_parameter_index,
        }
    }

    fn cycle_normalized(
        &self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        previous: &Self,
        cycle: &salsa::Cycle,
    ) -> Self {
        let annotated_type =
            self.annotated_type
                .cycle_normalized(db, env, previous.annotated_type, cycle);

        let kind = self.kind.cycle_normalized(db, env, &previous.kind, cycle);

        Self {
            annotated_type,
            definition: self.definition,
            inferred_annotation: self.inferred_annotation,
            annotation_kind: self.annotation_kind,
            source_parameter_index: self.source_parameter_index,
            kind,
        }
    }

    fn recursive_type_normalized_impl(
        &self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        div: Type<'db>,
        nested: bool,
    ) -> Option<Self> {
        let Parameter {
            annotated_type,
            definition,
            annotation_kind,
            inferred_annotation,
            source_parameter_index,
            kind,
        } = self;

        let normalize_type = |ty: Type<'db>| {
            let normalized = ty.recursive_type_normalized_impl(db, env, div, true);
            if nested {
                normalized
            } else {
                Some(normalized.unwrap_or(div))
            }
        };
        let annotated_type = normalize_type(*annotated_type)?;

        let mut kind = kind.clone();
        match &mut kind {
            ParameterKind::PositionalOnly { default_type, .. }
            | ParameterKind::PositionalOrKeyword { default_type, .. }
            | ParameterKind::KeywordOnly { default_type, .. } => {
                if let Some(ParameterDefault::Inferred(ty)) = default_type {
                    *ty = normalize_type(*ty)?;
                }
            }
            ParameterKind::Variadic { .. } | ParameterKind::KeywordVariadic { .. } => {}
        }

        Some(Self {
            annotated_type,
            definition: *definition,
            inferred_annotation: *inferred_annotation,
            annotation_kind: *annotation_kind,
            source_parameter_index: *source_parameter_index,
            kind,
        })
    }

    fn from_node_and_kind(
        db: &'db dyn Db,
        index: &SemanticIndex<'db>,
        infer_annotation: &impl Fn(&ast::Expr) -> (Type<'db>, TypeExpressionFlags),
        parameter: &ast::Parameter,
        kind: ParameterKind<'db>,
    ) -> Self {
        let definition = Some(index.expect_single_definition(db, parameter));

        let (annotated_type, inferred_annotation, annotation_flags, has_starred_annotation) =
            if let Some(annotation) = parameter.annotation() {
                let (ty, flags) = infer_annotation(annotation);
                (ty, false, flags, annotation.is_starred_expr())
            } else {
                (Type::unknown(), true, TypeExpressionFlags::empty(), false)
            };
        let has_unpacked_variadic_annotation = matches!(&kind, ParameterKind::Variadic { .. })
            && annotation_flags.contains(TypeExpressionFlags::UNPACK);
        let is_unpacked_typed_dict_kwargs = matches!(&kind, ParameterKind::KeywordVariadic { .. })
            && unpacked_typed_dict_from_kwargs_annotation(db, annotated_type, annotation_flags)
                .is_some();
        let annotation_kind = if is_unpacked_typed_dict_kwargs {
            ParameterAnnotationKind::UnpackedTypedDictKwargs
        } else if has_starred_annotation || has_unpacked_variadic_annotation {
            ParameterAnnotationKind::Starred
        } else {
            ParameterAnnotationKind::Normal
        };
        Self {
            annotated_type,
            definition,
            inferred_annotation,
            annotation_kind,
            source_parameter_index: None,
            kind,
        }
    }

    /// Returns `true` if this is a keyword-only parameter.
    pub(crate) fn is_keyword_only(&self) -> bool {
        matches!(self.kind, ParameterKind::KeywordOnly { .. })
    }

    /// Returns `true` if this is a positional-only parameter.
    pub(crate) fn is_positional_only(&self) -> bool {
        matches!(self.kind, ParameterKind::PositionalOnly { .. })
    }

    /// Returns `true` if this is a variadic parameter.
    pub(crate) fn is_variadic(&self) -> bool {
        matches!(self.kind, ParameterKind::Variadic { .. })
    }

    /// Returns `true` if this is a keyword-variadic parameter.
    pub(crate) fn is_keyword_variadic(&self) -> bool {
        matches!(self.kind, ParameterKind::KeywordVariadic { .. })
    }

    /// Returns `true` if this is either a positional-only or standard (positional or keyword)
    /// parameter.
    pub(crate) fn is_positional(&self) -> bool {
        matches!(
            self.kind,
            ParameterKind::PositionalOnly { .. } | ParameterKind::PositionalOrKeyword { .. }
        )
    }

    /// Returns the name of this parameter if it is a keyword-only or standard parameter.
    pub(crate) fn keyword_name(&self) -> Option<&Name> {
        match &self.kind {
            ParameterKind::PositionalOrKeyword { name, .. }
            | ParameterKind::KeywordOnly { name, .. } => Some(name),
            _ => None,
        }
    }

    fn callable_by_name(&self, name: &str) -> bool {
        match &self.kind {
            ParameterKind::PositionalOrKeyword {
                name: param_name, ..
            }
            | ParameterKind::KeywordOnly {
                name: param_name, ..
            } => param_name == name,
            _ => false,
        }
    }

    fn unpacked_typed_dict(&self, db: &'db dyn Db) -> Option<TypedDictType<'db>> {
        (self.is_keyword_variadic()
            && matches!(
                self.annotation_kind,
                ParameterAnnotationKind::UnpackedTypedDictKwargs
            ))
        .then(|| self.annotated_type.resolve_type_alias(db).as_typed_dict())
        .flatten()
    }

    /// Annotated type of the parameter. If no annotation was provided, this is `Unknown`.
    pub(crate) fn annotated_type(&self) -> Type<'db> {
        self.annotated_type
    }

    pub(super) fn argument_context_type(&self) -> Option<Type<'db>> {
        // The fallback `Unknown` for a missing annotation provides no context for an argument.
        if self.inferred_annotation && self.annotated_type == Type::unknown() {
            return None;
        }

        Some(self.annotated_type)
    }

    /// Returns the source definition represented by this parameter, if any.
    pub(crate) fn definition(&self) -> Option<Definition<'db>> {
        self.definition
    }

    /// Return `true` if this parameter has an unpacked variadic annotation,
    /// e.g. `*args: *Ts`, `*args: Unpack[Ts]`, or
    /// `*args: *tuple[int, *tuple[str, ...], bytes]`.
    pub(crate) fn has_starred_annotation(&self) -> bool {
        matches!(self.annotation_kind, ParameterAnnotationKind::Starred)
    }

    /// Kind of the parameter.
    pub(crate) fn kind(&self) -> &ParameterKind<'db> {
        &self.kind
    }

    /// Whether or not the type of this parameter should be displayed.
    pub(crate) fn should_annotation_be_displayed(&self) -> bool {
        !self.inferred_annotation
    }

    /// Name of the parameter (if it has one).
    pub(crate) fn name(&self) -> Option<&ast::name::Name> {
        match &self.kind {
            ParameterKind::PositionalOnly { name, .. } => name.as_ref(),
            ParameterKind::PositionalOrKeyword { name, .. } => Some(name),
            ParameterKind::Variadic { name } => Some(name),
            ParameterKind::KeywordOnly { name, .. } => Some(name),
            ParameterKind::KeywordVariadic { name } => Some(name),
        }
    }

    /// Display name of the parameter, if it has one.
    pub(crate) fn display_name(&self) -> Option<ParameterDisplayName<&Name>> {
        let prefix = match self.kind {
            ParameterKind::Variadic { .. } => ParameterNamePrefix::Variadic,
            ParameterKind::KeywordVariadic { .. } => ParameterNamePrefix::KeywordVariadic,
            _ => ParameterNamePrefix::None,
        };
        self.name()
            .map(|name| ParameterDisplayName { name, prefix })
    }

    /// Returns whether this parameter has a default without inferring its type.
    pub(crate) fn has_default(&self) -> bool {
        self.default().is_some()
    }

    fn default(&self) -> Option<ParameterDefault<'db>> {
        match self.kind {
            ParameterKind::PositionalOnly { default_type, .. }
            | ParameterKind::PositionalOrKeyword { default_type, .. }
            | ParameterKind::KeywordOnly { default_type, .. } => default_type,
            ParameterKind::Variadic { .. } | ParameterKind::KeywordVariadic { .. } => None,
        }
    }

    /// Infer the default-value type only when its value is needed, such as for display or a
    /// dataclass field specifier. Callable compatibility only needs [`Self::has_default`].
    pub(crate) fn default_type(&self, db: &'db dyn Db) -> Option<Type<'db>> {
        self.default().map(|default| default.ty(db))
    }

    /// Returns a default type stored directly in the signature, without running inference.
    /// Deferred source defaults return `None`, even if their type is already cached. Use
    /// [`Self::default_type`] when the actual default type is needed.
    pub(crate) fn eager_default_type(&self) -> Option<Type<'db>> {
        self.default().and_then(ParameterDefault::eager_type)
    }

    /// Rewrites a positional-or-keyword parameter as keyword-only while preserving its metadata.
    fn positional_or_keyword_to_keyword_only(&self) -> Self {
        let mut result = self.clone();
        if let ParameterKind::PositionalOrKeyword { name, default_type } = &self.kind {
            result.kind = ParameterKind::KeywordOnly {
                name: name.clone(),
                default_type: *default_type,
            };
        }
        result
    }
}

/// A parameter default whose presence is known without evaluating its type.
///
/// Defaults on function definitions retain the parameter's stable definition identity. Synthesized
/// signatures, including partially applied callables, can instead supply an already inferred type.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, get_size2::GetSize, salsa::SalsaValue)]
pub enum ParameterDefault<'db> {
    /// An already inferred default.
    Inferred(Type<'db>),
    /// A source parameter whose default is inferred on demand.
    Deferred(Definition<'db>),
}

impl<'db> ParameterDefault<'db> {
    fn ty(self, db: &'db dyn Db) -> Type<'db> {
        match self {
            Self::Inferred(ty) => ty,
            Self::Deferred(parameter) => parameter_default_type(db, parameter),
        }
    }

    fn eager_type(self) -> Option<Type<'db>> {
        match self {
            Self::Inferred(ty) => Some(ty),
            Self::Deferred(_) => None,
        }
    }

    fn map_type(self, f: impl FnOnce(Type<'db>) -> Type<'db>) -> Self {
        match self {
            Self::Inferred(ty) => Self::Inferred(f(ty)),
            // A source default is a runtime value, not part of the callable's type parameters.
            // Specializing or otherwise transforming the signature must not evaluate it.
            Self::Deferred(_) => self,
        }
    }
}

#[salsa::tracked(
    returns(copy),
    cycle_initial=|_, id, _, _| Type::divergent(id),
    cycle_fn=|db, cycle, previous: &Type<'db>, ty: Type<'db>, parameter: Definition<'db>| {
        ty.cycle_normalized(db, &ProgramEnvironment::from_definition(parameter), *previous, cycle)
    },
    heap_size=ruff_memory_usage::heap_size
)]
fn parameter_default_type<'db>(db: &'db dyn Db, parameter: Definition<'db>) -> Type<'db> {
    let DefinitionKind::Parameter(ParameterDefinitionNodeKind::Parameter(node)) =
        parameter.kind(db)
    else {
        return Type::unknown();
    };
    let Some(function) = parameter.scope(db).node(db).as_function() else {
        return Type::unknown();
    };
    let program_file = parameter.program_file(db);
    let function = semantic_index(db, program_file).expect_single_definition(db, function);
    let module = parsed_module(db, program_file.python_file(db)).load(db);
    let Some(default) = node.node(&module).default() else {
        return Type::unknown();
    };
    // Use the function's default inference so the default retains its annotation context.
    // Nested callable defaults still need the existing cycle-breaking normalization.
    infer_function_default_types(db, function)
        .expression_type(default)
        .replace_parameter_defaults(db, &ProgramEnvironment::from_definition(function))
}

#[derive(Clone, Debug, PartialEq, Eq, Hash, get_size2::GetSize, salsa::SalsaValue)]
pub enum ParameterKind<'db> {
    /// Positional-only parameter, e.g. `def f(x, /): ...`
    PositionalOnly {
        /// Parameter name.
        ///
        /// It is possible for signatures to be defined in ways that leave positional-only parameters
        /// nameless (e.g. via `Callable` annotations).
        name: Option<Name>,
        default_type: Option<ParameterDefault<'db>>,
    },

    /// Positional-or-keyword parameter, e.g. `def f(x): ...`
    PositionalOrKeyword {
        /// Parameter name.
        name: Name,
        default_type: Option<ParameterDefault<'db>>,
    },

    /// Variadic parameter, e.g. `def f(*args): ...`
    Variadic {
        /// Parameter name.
        name: Name,
    },

    /// Keyword-only parameter, e.g. `def f(*, x): ...`
    KeywordOnly {
        /// Parameter name.
        name: Name,
        default_type: Option<ParameterDefault<'db>>,
    },

    /// Variadic keywords parameter, e.g. `def f(**kwargs): ...`
    KeywordVariadic {
        /// Parameter name.
        name: Name,
    },
}

impl<'db> ParameterKind<'db> {
    #[expect(clippy::ref_option)]
    fn cycle_normalized_default(
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        current: &Option<ParameterDefault<'db>>,
        previous: &Option<ParameterDefault<'db>>,
        cycle: &salsa::Cycle,
    ) -> Option<ParameterDefault<'db>> {
        current.map(|current| {
            current.map_type(|ty| match previous.and_then(ParameterDefault::eager_type) {
                Some(previous) => ty.cycle_normalized(db, env, previous, cycle),
                None => ty.recursive_type_normalized(db, env, cycle),
            })
        })
    }

    fn cycle_normalized(
        &self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        previous: &Self,
        cycle: &salsa::Cycle,
    ) -> Self {
        match (self, previous) {
            (
                ParameterKind::PositionalOnly { name, default_type },
                ParameterKind::PositionalOnly {
                    default_type: prev_default,
                    ..
                },
            ) => ParameterKind::PositionalOnly {
                name: name.clone(),
                default_type: Self::cycle_normalized_default(
                    db,
                    env,
                    default_type,
                    prev_default,
                    cycle,
                ),
            },
            (
                ParameterKind::PositionalOrKeyword { name, default_type },
                ParameterKind::PositionalOrKeyword {
                    default_type: prev_default,
                    ..
                },
            ) => ParameterKind::PositionalOrKeyword {
                name: name.clone(),
                default_type: Self::cycle_normalized_default(
                    db,
                    env,
                    default_type,
                    prev_default,
                    cycle,
                ),
            },
            (
                ParameterKind::KeywordOnly { name, default_type },
                ParameterKind::KeywordOnly {
                    default_type: prev_default,
                    ..
                },
            ) => ParameterKind::KeywordOnly {
                name: name.clone(),
                default_type: Self::cycle_normalized_default(
                    db,
                    env,
                    default_type,
                    prev_default,
                    cycle,
                ),
            },
            // Variadic / KeywordVariadic have no types to normalize.
            // Also, if the current `ParameterKind` is different from `previous`, it means that `previous` is the cycle initial value,
            // and the current value should take precedence.
            _ => self.clone(),
        }
    }

    fn apply_type_mapping_impl<'a>(
        &self,
        db: &'db dyn Db,
        type_mapping: &TypeMapping<'a, 'db>,
        tcx: TypeContext<'db>,
        visitor: &ApplyTypeMappingVisitor<'_, 'db>,
    ) -> Self {
        let apply_to_default_type = |default_type: &Option<ParameterDefault<'db>>| {
            default_type.map(|default| match type_mapping {
                TypeMapping::ReplaceParameterDefaults => {
                    ParameterDefault::Inferred(Type::unknown())
                }
                // Defaults describe values, not the set of accepted arguments. Promoting the
                // enclosing callable must not widen those values.
                TypeMapping::Promote(..) => default,
                _ => default
                    .map_type(|ty| ty.apply_type_mapping_impl(db, type_mapping, tcx, visitor)),
            })
        };

        match self {
            Self::PositionalOnly { default_type, name } => Self::PositionalOnly {
                default_type: apply_to_default_type(default_type),
                name: name.clone(),
            },
            Self::PositionalOrKeyword { default_type, name } => Self::PositionalOrKeyword {
                default_type: apply_to_default_type(default_type),
                name: name.clone(),
            },
            Self::KeywordOnly { default_type, name } => Self::KeywordOnly {
                default_type: apply_to_default_type(default_type),
                name: name.clone(),
            },
            Self::Variadic { .. } | Self::KeywordVariadic { .. } => self.clone(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::tests::{TestDb, setup_db};
    use crate::place::global_symbol;
    use crate::types::{FunctionType, KnownClass, LiteralValueType};
    use ruff_db::system::DbWithWritableSystem as _;
    use ty_python_core::ProgramFile;

    #[track_caller]
    fn get_function_f<'db>(db: &'db TestDb, file: &'static str) -> FunctionType<'db> {
        let module = ruff_db::files::system_path_to_file(db, file).unwrap();
        let module = ProgramFile::new(db, module, db.program_environment().program(db));
        global_symbol(db, module, "f")
            .place
            .expect_type()
            .expect_function_literal()
    }

    #[track_caller]
    fn assert_params<'db>(
        db: &'db dyn Db,
        signature: &Signature<'db>,
        expected: &[Parameter<'db>],
    ) {
        let without_definition = |parameter: &Parameter<'db>| {
            parameter
                .clone()
                .with_definition(None)
                .with_source_parameter_index(None)
                .with_optional_default_type(parameter.default_type(db))
        };
        assert_eq!(
            signature
                .parameters
                .iter()
                .map(without_definition)
                .collect::<Vec<_>>(),
            expected.iter().map(without_definition).collect::<Vec<_>>(),
        );
    }

    #[track_caller]
    fn assert_params_have_definitions(signature: &Signature<'_>) {
        for parameter in &signature.parameters {
            assert!(
                parameter.definition().is_some(),
                "source-backed parameter should have a definition"
            );
        }
    }

    #[test]
    fn paramspec_identity_specialization_preserves_source_positions() {
        for prefix in ["", "first: int, "] {
            let mut db = setup_db();
            db.write_dedented(
                "/src/a.py",
                &format!("def f[**P]({prefix}*args: P.args, **kwargs: P.kwargs) -> None: ..."),
            )
            .unwrap();
            let signature = get_function_f(&db, "/src/a.py")
                .literal(&db)
                .last_definition
                .signature(&db);
            let generic_context = signature.generic_context.expect("f has a ParamSpec");
            let expected_positions = (0..signature.parameters.len())
                .map(Some)
                .collect::<Vec<_>>();
            let specialized = CallableSignature::single(signature).apply_type_mapping_impl(
                &db,
                &TypeMapping::ApplySpecialization(ApplySpecialization::specialization(
                    generic_context.identity_specialization(&db),
                )),
                TypeContext::default(),
                &ApplyTypeMappingVisitor::new(&db.program_environment()),
            );

            assert_eq!(specialized.overloads.len(), 1);
            for signature in &specialized.overloads {
                assert_eq!(
                    signature
                        .parameters()
                        .iter()
                        .map(Parameter::source_parameter_index)
                        .collect::<Vec<_>>(),
                    expected_positions,
                );
            }
        }
    }

    #[test]
    fn always_satisfied_receiver_constraints_are_discarded() {
        let always = ReceiverConstraints::new(
            false,
            [(Type::any(), Type::object()), (Type::Never, Type::any())],
        );
        assert!(always.is_none());
        let impossible = ReceiverConstraints::new(true, []);
        assert!(impossible.is_some());
        assert_eq!(
            merge_receiver_constraints(always.as_ref(), impossible.as_ref()),
            impossible
        );
    }

    #[test]
    fn gradual_receiver_constraints_are_retained() {
        let gradual = ReceiverConstraints::new(false, [(Type::any(), Type::any())]);
        assert!(gradual.is_some());
        assert_eq!(merge_receiver_constraints(gradual.as_ref(), None), gradual);
        assert_eq!(
            merge_receiver_constraints(gradual.as_ref(), gradual.as_ref()),
            gradual
        );
    }

    #[test]
    fn materialization_can_discharge_receiver_constraints() {
        let db = setup_db();
        let env = db.program_environment();
        let gradual = ReceiverConstraints::new(false, [(Type::any(), Type::any())]).unwrap();
        for kind in [MaterializationKind::Top, MaterializationKind::Bottom] {
            assert!(
                gradual
                    .apply_type_mapping(
                        &db,
                        &TypeMapping::Materialize(kind),
                        TypeContext::default(),
                        &ApplyTypeMappingVisitor::new(&env),
                    )
                    .is_none()
            );
        }
    }

    #[test]
    fn empty() {
        let mut db = setup_db();
        db.write_dedented("/src/a.py", "def f(): ...").unwrap();
        let func = get_function_f(&db, "/src/a.py")
            .literal(&db)
            .last_definition;

        let sig = func.signature(&db);

        assert!(sig.return_ty.is_unknown());
        assert_params(&db, &sig, &[]);
    }

    #[test]
    #[allow(clippy::many_single_char_names)]
    fn full() {
        let mut db = setup_db();
        db.write_dedented(
            "/src/a.py",
            "
            from typing import Literal

            def f(a, b: int, c = 1, d: int = 2, /,
                  e = 3, f: Literal[4] = 4, *args: object,
                  g = 5, h: Literal[6] = 6, **kwargs: str) -> bytes: ...
            ",
        )
        .unwrap();
        let func = get_function_f(&db, "/src/a.py")
            .literal(&db)
            .last_definition;

        let sig = func.signature(&db);

        assert_eq!(
            sig.return_ty
                .display(&db, &db.program_environment())
                .to_string(),
            "bytes"
        );
        assert_params_have_definitions(&sig);
        assert_params(
            &db,
            &sig,
            &[
                Parameter::positional_only(Some(Name::new_static("a"))),
                Parameter::positional_only(Some(Name::new_static("b"))).with_annotated_type(
                    KnownClass::Int.to_instance(&db, &db.program_environment()),
                ),
                Parameter::positional_only(Some(Name::new_static("c")))
                    .with_default_type(Type::int_literal(1)),
                Parameter::positional_only(Some(Name::new_static("d")))
                    .with_annotated_type(
                        KnownClass::Int.to_instance(&db, &db.program_environment()),
                    )
                    .with_default_type(Type::int_literal(2)),
                Parameter::positional_or_keyword(Name::new_static("e"))
                    .with_default_type(Type::int_literal(3)),
                Parameter::positional_or_keyword(Name::new_static("f"))
                    .with_annotated_type(LiteralValueType::unpromotable(4).into())
                    .with_default_type(LiteralValueType::unpromotable(4).into()),
                Parameter::variadic(Name::new_static("args")).with_annotated_type(Type::object()),
                Parameter::keyword_only(Name::new_static("g"))
                    .with_default_type(Type::int_literal(5)),
                Parameter::keyword_only(Name::new_static("h"))
                    .with_annotated_type(LiteralValueType::unpromotable(6).into())
                    .with_default_type(LiteralValueType::unpromotable(6).into()),
                Parameter::keyword_variadic(Name::new_static("kwargs")).with_annotated_type(
                    KnownClass::Str.to_instance(&db, &db.program_environment()),
                ),
            ],
        );
    }

    #[test]
    fn not_deferred() {
        let mut db = setup_db();
        db.write_dedented(
            "/src/a.py",
            "
            class A: ...
            class B: ...

            alias = A

            def f(a: alias): ...

            alias = B
            ",
        )
        .unwrap();
        let func = get_function_f(&db, "/src/a.py")
            .literal(&db)
            .last_definition;

        let sig = func.signature(&db);

        let [
            Parameter {
                annotated_type,
                kind: ParameterKind::PositionalOrKeyword { name, .. },
                ..
            },
        ] = sig.parameters.as_slice()
        else {
            panic!("expected one positional-or-keyword parameter");
        };
        assert_eq!(name, "a");
        // Parameter resolution not deferred; we should see A not B
        assert_eq!(
            annotated_type
                .display(&db, &db.program_environment())
                .to_string(),
            "A"
        );
    }

    #[test]
    fn deferred_in_stub() {
        let mut db = setup_db();
        db.write_dedented(
            "/src/a.pyi",
            "
            class A: ...
            class B: ...

            alias = A

            def f(a: alias): ...

            alias = B
            ",
        )
        .unwrap();
        let func = get_function_f(&db, "/src/a.pyi")
            .literal(&db)
            .last_definition;

        let sig = func.signature(&db);

        let [
            Parameter {
                annotated_type,
                kind: ParameterKind::PositionalOrKeyword { name, .. },
                ..
            },
        ] = sig.parameters.as_slice()
        else {
            panic!("expected one positional-or-keyword parameter");
        };
        assert_eq!(name, "a");
        // Parameter resolution deferred:
        assert_eq!(
            annotated_type
                .display(&db, &db.program_environment())
                .to_string(),
            "A | B"
        );
    }

    #[test]
    fn generic_not_deferred() {
        let mut db = setup_db();
        db.write_dedented(
            "/src/a.py",
            "
            class A: ...
            class B: ...

            alias = A

            def f[T](a: alias, b: T) -> T: ...

            alias = B
            ",
        )
        .unwrap();
        let func = get_function_f(&db, "/src/a.py")
            .literal(&db)
            .last_definition;

        let sig = func.signature(&db);

        let [
            Parameter {
                annotated_type: a_annotated_ty,
                kind: ParameterKind::PositionalOrKeyword { name: a_name, .. },
                ..
            },
            Parameter {
                annotated_type: b_annotated_ty,
                kind: ParameterKind::PositionalOrKeyword { name: b_name, .. },
                ..
            },
        ] = sig.parameters.as_slice()
        else {
            panic!("expected two positional-or-keyword parameters");
        };
        assert_eq!(a_name, "a");
        assert_eq!(b_name, "b");
        assert_eq!(
            a_annotated_ty
                .display(&db, &db.program_environment())
                .to_string(),
            "A"
        );
        assert_eq!(
            b_annotated_ty
                .display(&db, &db.program_environment())
                .to_string(),
            "T@f"
        );
    }

    #[test]
    fn generic_deferred_in_stub() {
        let mut db = setup_db();
        db.write_dedented(
            "/src/a.pyi",
            "
            class A: ...
            class B: ...

            alias = A

            def f[T](a: alias, b: T) -> T: ...

            alias = B
            ",
        )
        .unwrap();
        let func = get_function_f(&db, "/src/a.pyi")
            .literal(&db)
            .last_definition;

        let sig = func.signature(&db);

        let [
            Parameter {
                annotated_type: a_annotated_ty,
                kind: ParameterKind::PositionalOrKeyword { name: a_name, .. },
                ..
            },
            Parameter {
                annotated_type: b_annotated_ty,
                kind: ParameterKind::PositionalOrKeyword { name: b_name, .. },
                ..
            },
        ] = sig.parameters.as_slice()
        else {
            panic!("expected two positional-or-keyword parameters");
        };
        assert_eq!(a_name, "a");
        assert_eq!(b_name, "b");
        // Parameter resolution deferred:
        assert_eq!(
            a_annotated_ty
                .display(&db, &db.program_environment())
                .to_string(),
            "A | B"
        );
        assert_eq!(
            b_annotated_ty
                .display(&db, &db.program_environment())
                .to_string(),
            "T@f"
        );
    }

    #[test]
    fn external_signature_no_decorator() {
        let mut db = setup_db();
        db.write_dedented(
            "/src/a.py",
            "
            def f(a: int) -> int: ...
            ",
        )
        .unwrap();
        let func = get_function_f(&db, "/src/a.py");

        let overload = func.literal(&db).last_definition;
        let expected_sig = overload.signature(&db);

        // With no decorators, internal and external signature are the same
        assert_eq!(
            func.signature(&db),
            &CallableSignature::single(expected_sig)
        );
    }
}
