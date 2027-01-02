//! When analyzing a call site, we create _bindings_, which match and type-check the actual
//! arguments against the parameters of the callable.
//!
//! ### Tracing
//!
//! This module is instrumented with debug-level `tracing` messages. You can set the `TY_LOG`
//! environment variable to see this output when testing locally. `tracing` log messages typically
//! have a `target` field, which is the name of the module the message appears in — in this case,
//! `ty_python_semantic::types::call::bind`.

mod constructor;
mod property;

use std::borrow::Cow;
use std::cell::{Cell, OnceCell, RefCell};
use std::fmt;
use std::num::NonZeroU32;
use std::ops::ControlFlow;

use itertools::{Either, Itertools};
use ruff_db::parsed::parsed_module;
use ruff_python_ast::name::Name;
use ruff_text_size::{Ranged, TextRange};
use rustc_hash::{FxHashMap, FxHashSet};
use smallvec::{SmallVec, smallvec, smallvec_inline};

use ty_python_core::scope::ScopeId;

use self::constructor::{ConstructorBinding, ConstructorContext};
use super::ambiguous::merge_ambiguous_returns;
use super::{Argument, CallArguments, CallError, CallErrorKind, InferContext, Signature, Type};
use crate::db::Db;
use crate::dunder_all::dunder_all_names;
use crate::lint::LintMetadata;
use crate::place::{DefinedPlace, Definedness, LookupError, Place};
use crate::subscript::PyIndex;
use crate::types::ProgramEnvironment;
use crate::types::call::arguments::{
    CallArgument, CallArgumentExpansions, Expansion, KeywordArgument, VariadicArgument,
};
use crate::types::constraints::projection::{ProjectionTypeBudget, SolutionBudget};
use crate::types::constraints::resolution::SolutionType;
use crate::types::constraints::{
    CandidateSolutions, CandidateTypeVarSolution, ConstraintFailureEvidence, ConstraintProvenance,
    ConstraintSet, ConstraintSetBuilder, Construction, ConstructionBudget, OwnedConstraintSet,
    PathBoundSolution, ReportDiagnostics, SolutionPaths, Solutions,
};
use crate::types::context::LintDiagnosticGuardBuilder;
use crate::types::cyclic::PairVisitor;
use crate::types::dedicated::attrs;
use crate::types::dedicated::pydantic::{self, ConfigBoolean};
use crate::types::diagnostic::{
    CALL_TO_FUNCTION_WITH_UNKNOWN_SIGNATURE, INVALID_ARGUMENT_TYPE, INVALID_DATACLASS,
    MISSING_ARGUMENT, NO_MATCHING_OVERLOAD, NOT_CALLABLE, PARAMETER_ALREADY_ASSIGNED,
    POSITIONAL_ONLY_PARAMETER_AS_KWARG, TOO_MANY_POSITIONAL_ARGUMENTS, UNKNOWN_ARGUMENT,
    add_invariant_generic_hints, note_numbers_module_not_supported,
};
use crate::types::enums::is_enum_class;
use crate::types::function::{
    DataclassTransformerFlags, DataclassTransformerParams, FunctionType, KnownFunction,
    OverloadLiteral,
};
use crate::types::generics::{
    ApplySpecialization, GenericContext, Specialization, SpecializationBuilder,
    SpecializationError, TypeVarInference, TypeVarInferenceSolutions, walk_specialization_types,
};
use crate::types::infer::{ExpectedTypeUse, TypeContextKind, original_class_type};
use crate::types::known_instance::{
    FieldInstance, InternedConstraintSetSolution, MethodWrapper, MethodWrapperKind,
};
use crate::types::protocol_class::has_all_protocol_members_defined;
use crate::types::signatures::{
    CallableSignature, Parameter, ParameterDisplayName, ParameterKind, Parameters, ParametersKind,
    PartialApplication,
};
use crate::types::tuple::{TupleLength, TupleSpec, TupleSpecBuilder, TupleType};
use crate::types::type_alias::walk_type_alias_arguments;
use crate::types::typed_dict::TypedDictOpenness;
use crate::types::typevar::{
    BoundTypeVarIdentity, TypeVarFreshening, TypeVarKind, TypeVarNonceGenerator, TypeVarSet,
};
use crate::types::variance::VarianceInferable;
use crate::types::visitor::{
    TypeCollector, TypeKind, TypeVisitor, any_over_type, any_over_type_expanding_aliases,
    walk_non_atomic_type, walk_type_with_recursion_guard,
};
use crate::types::{
    BoundTypeVarInstance, CallableType, CallableTypes, ClassLiteral, CycleDetector,
    DATACLASS_FLAGS, DataclassFlags, DataclassParams, DynamicType, GenericAlias,
    InternedConstraintSet, IntersectionType, KnownBoundMethodType, KnownClass, KnownInstanceType,
    LiteralValueTypeKind, NominalInstanceType, ParamSpecValue, PropertyInstanceType, RecursiveType,
    StringLiteralType, TypeAliasType, TypeContext, TypeIdentity, TypeMapping, TypePair,
    TypeVarBoundOrConstraints, TypeVarVariance, UnionAccumulator, UnionBuilder, UnionType,
    WrapperDescriptorKind, enums, factory_name_literal, is_property_method, list_members,
};
use crate::{DisplaySettings, FxIndexSet, FxOrderSet};
use ruff_db::diagnostic::{Annotation, Diagnostic, Span, SubDiagnostic, SubDiagnosticSeverity};
use ruff_python_ast::{self as ast, AnyNodeRef, ArgOrKeyword, PythonVersion};
use ty_python_core::definition::Definition;
use ty_python_core::{Program, ProgramFile, semantic_index};

pub(crate) use self::constructor::ConstructorCallableKind;

/// Overrides the lint and headline message for a call diagnostic emitted from an implicit call.
///
/// The original call-error message is retained on the primary annotation if the call reporter
/// does not supply its own annotation message, or as an info sub-diagnostic otherwise. `info`
/// explains why the call happened. `argument_ranges` maps synthetic call arguments back to source
/// ranges.
pub(crate) struct CallDiagnosticOverride<'a> {
    pub(crate) lint: &'static LintMetadata,
    pub(crate) message: String,
    pub(crate) info: &'a str,
    pub(crate) argument_ranges: &'a [TextRange],
}

struct CallDiagnosticContext<'context, 'overrides, 'db, 'ast> {
    context: &'context InferContext<'db, 'ast>,
    overrides: Option<&'context CallDiagnosticOverride<'overrides>>,
    argument_index_offset: usize,
}

impl<'db> CallDiagnosticContext<'_, '_, 'db, '_> {
    fn report_lint<'env, T: Ranged>(
        &'env self,
        lint: &'static LintMetadata,
        ranged: T,
    ) -> Option<LintDiagnosticGuardBuilder<'env, 'db>> {
        let lint = self.overrides.map_or(lint, |overrides| overrides.lint);
        self.context.report_lint(lint, ranged).map(|builder| {
            if let Some(overrides) = self.overrides {
                builder.with_message_override(overrides.message.clone(), overrides.info)
            } else {
                builder
            }
        })
    }

    fn get_range(&self, node: ast::AnyNodeRef<'_>, argument_index: Option<usize>) -> TextRange {
        let argument_index = argument_index.map(|index| index + self.argument_index_offset);
        self.overrides
            .and_then(|overrides| {
                argument_index.and_then(|index| overrides.argument_ranges.get(index))
            })
            .copied()
            .unwrap_or_else(|| BindingError::get_node(node, argument_index).range())
    }
}

impl<'db, 'ast> std::ops::Deref for CallDiagnosticContext<'_, '_, 'db, 'ast> {
    type Target = InferContext<'db, 'ast>;

    fn deref(&self) -> &Self::Target {
        self.context
    }
}

fn generic_contexts_mentioned_in_type<'db>(
    db: &'db dyn Db,
    env: &ProgramEnvironment<'db>,
    ty: Type<'db>,
) -> FxOrderSet<GenericContext<'db>> {
    struct GenericContextCollector<'a, 'db> {
        env: &'a ProgramEnvironment<'db>,
        generic_contexts: RefCell<FxOrderSet<GenericContext<'db>>>,
        recursion_guard: TypeCollector<'db>,
    }

    impl<'db> GenericContextCollector<'_, 'db> {
        fn visit_signature(&self, db: &'db dyn Db, signature: &Signature<'db>) {
            if let Some(generic_context) = signature.generic_context {
                self.generic_contexts.borrow_mut().insert(generic_context);
            }
            for parameter in signature.parameters() {
                self.visit_type(db, parameter.annotated_type());
                if let Some(default_ty) = parameter.eager_default_type() {
                    self.visit_type(db, default_ty);
                }
            }
            self.visit_type(db, signature.return_ty);
        }
    }

    impl<'db> TypeVisitor<'db> for GenericContextCollector<'_, 'db> {
        fn program_environment(&self) -> &ProgramEnvironment<'db> {
            self.env
        }

        fn should_visit_lazy_type_attributes(&self) -> bool {
            false
        }

        fn visit_callable_type(&self, db: &'db dyn Db, callable: CallableType<'db>) {
            for signature in &callable.signatures(db).overloads {
                self.visit_signature(db, signature);
            }
        }

        fn visit_function_type(&self, db: &'db dyn Db, function: FunctionType<'db>) {
            for signature in &function.signature(db).overloads {
                self.visit_signature(db, signature);
            }
            self.visit_signature(db, function.last_definition_signature(db));
        }

        fn visit_type(&self, db: &'db dyn Db, ty: Type<'db>) {
            walk_type_with_recursion_guard(db, ty, self, &self.recursion_guard);
        }
    }

    let collector = GenericContextCollector {
        env,
        generic_contexts: RefCell::default(),
        recursion_guard: TypeCollector::default(),
    };
    collector.visit_type(db, ty);
    collector.generic_contexts.into_inner()
}

fn freshen_generic_contexts_in_type<'db>(
    db: &'db dyn Db,
    env: &ProgramEnvironment<'db>,
    ty: Type<'db>,
    generic_contexts: FxOrderSet<GenericContext<'db>>,
    nonce_generator: &TypeVarNonceGenerator<'db>,
) -> Type<'db> {
    generic_contexts
        .into_iter()
        .fold(ty, |ty, generic_context| {
            ty.apply_type_mapping(
                db,
                env,
                &TypeMapping::FreshenBoundTypeVars {
                    generic_context,
                    freshening: TypeVarFreshening::Offset(nonce_generator.next().value()),
                },
                TypeContext::default(),
            )
        })
}

fn inferable_typevars_from_tuple<'db>(
    db: &'db dyn Db,
    env: &ProgramEnvironment<'db>,
    instance: &NominalInstanceType<'db>,
) -> Option<TypeVarSet<'db>> {
    let typevars: Option<Vec<_>> = instance
        .tuple_spec(db, env)?
        .fixed_elements()
        .map(|ty| ty.as_typevar())
        .collect();
    typevars.map(|typevars| TypeVarSet::from_typevars(db, typevars))
}

/// Converts a bound from an internal `ConstraintSet` constructor to its solver representation.
/// A bare `ParamSpec` requires parameter lists; ordinary typevars and `ParamSpec` components keep
/// their type bounds. `None` indicates an invalid supplied bound, not an omitted endpoint.
fn normalize_constraint_bound<'db>(
    db: &'db dyn Db,
    env: &ProgramEnvironment<'db>,
    typevar: BoundTypeVarInstance<'db>,
    bound: Type<'db>,
) -> Option<Type<'db>> {
    let bound = bound.project_type_form(db, env);
    if !typevar.is_paramspec(db) || typevar.paramspec_attr(db).is_some() {
        return Some(bound);
    }
    match bound.resolve_type_alias(db) {
        Type::Callable(callable)
            if let [signature] = callable.signatures(db).overloads.as_slice()
                && signature.generic_context.is_none()
                && let Some(paramspec) = signature.parameters().as_paramspec() =>
        {
            Some(Type::TypeVar(paramspec))
        }
        Type::Callable(callable) => Some(Type::Callable(callable.into_paramspec_value(db))),
        Type::TypeVar(bound) if bound.is_paramspec(db) && bound.paramspec_attr(db).is_none() => {
            Some(Type::TypeVar(bound))
        }
        _ => None,
    }
}

/// Priority levels for call errors in intersection types.
/// Higher values indicate more specific errors that should take precedence.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum CallErrorPriority {
    /// Object is not callable at all (no `__call__` method).
    NotCallable = 0,
    /// Object is a top callable (e.g., `Top[Callable[..., object]]`) with unknown signature.
    TopCallable = 1,
    /// Specific binding error (invalid argument type, missing argument, etc.).
    BindingError = 2,
}

fn generic_context_has_paramspec<'db>(
    db: &'db dyn Db,
    generic_context: GenericContext<'db>,
) -> bool {
    generic_context
        .variables(db)
        .any(|typevar| typevar.is_paramspec(db))
}

fn paramspec_has_generic_signature<'db>(db: &'db dyn Db, binding: Type<'db>) -> bool {
    match binding {
        Type::Callable(callable) => callable
            .signatures(db)
            .iter()
            .any(|signature| signature.generic_context.is_some()),
        Type::Intersection(intersection) => intersection
            .iter_positive(db)
            .any(|member| paramspec_has_generic_signature(db, member)),
        _ => false,
    }
}

fn uses_legacy_inference<'db>(db: &'db dyn Db, generic_context: GenericContext<'db>) -> bool {
    generic_context
        .variables(db)
        .any(|typevar| typevar.is_paramspec(db) || typevar.is_typevartuple(db))
}

fn typevar_identity_for_inference<'db>(
    db: &'db dyn Db,
    ty: Type<'db>,
) -> Option<BoundTypeVarIdentity<'db>> {
    let Type::TypeVar(variable) = ty else {
        return None;
    };
    // Signatures expose `P.args` and `P.kwargs`, which contribute to the same binding as `P`.
    Some(variable.identity(db).binder())
}

/// A single callable item within the union/intersection structure.
/// Either a regular callable, or a constructor callable.
#[derive(Debug, Clone, get_size2::GetSize, salsa::SalsaValue)]
enum CallableItem<'db> {
    Regular(CallableBinding<'db>),
    Constructor(ConstructorBinding<'db>),
}

impl<'db> CallableItem<'db> {
    fn callable(&self) -> &CallableBinding<'db> {
        match self {
            CallableItem::Regular(binding) => binding,
            CallableItem::Constructor(binding) => binding.callable(),
        }
    }

    fn callable_mut(&mut self) -> &mut CallableBinding<'db> {
        match self {
            CallableItem::Regular(binding) => binding,
            CallableItem::Constructor(binding) => binding.callable_mut(),
        }
    }

    fn return_type(&self, db: &'db dyn Db, env: &ProgramEnvironment<'db>) -> Type<'db> {
        match self {
            CallableItem::Regular(binding) => binding.return_type(),
            CallableItem::Constructor(binding) => binding.return_type(db, env),
        }
    }

    fn check_types(
        &mut self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        constraints: &ConstraintSetBuilder<'db>,
        argument_types: &CallArguments<'_, 'db>,
        call_expression_tcx: TypeContext<'db>,
        mode: CheckTypesMode,
    ) {
        match self {
            CallableItem::Regular(binding) => {
                binding.check_types(
                    db,
                    env,
                    constraints,
                    argument_types,
                    call_expression_tcx,
                    mode,
                );
            }
            CallableItem::Constructor(binding) => {
                binding.check_types(
                    db,
                    env,
                    constraints,
                    argument_types,
                    call_expression_tcx,
                    mode,
                );
            }
        }
    }

    fn match_parameters(
        &mut self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        arguments: &CallArguments<'_, 'db>,
    ) {
        match self {
            CallableItem::Regular(binding) => {
                binding.match_parameters(db, env, arguments);
            }
            CallableItem::Constructor(binding) => {
                binding.match_parameters(db, env, arguments);
            }
        }
    }

    fn as_constructor(&self) -> Option<&ConstructorBinding<'db>> {
        match self {
            CallableItem::Regular(_) => None,
            CallableItem::Constructor(binding) => Some(binding),
        }
    }

    fn as_constructor_mut(&mut self) -> Option<&mut ConstructorBinding<'db>> {
        match self {
            CallableItem::Regular(_) => None,
            CallableItem::Constructor(binding) => Some(binding),
        }
    }

    fn set_downstream_constructor(&mut self, bindings: &Bindings<'db>) {
        if let Some(binding) = self.as_constructor_mut() {
            binding.set_downstream_constructor(bindings.clone());
        }
    }

    fn freshen_generic_contexts_in_place(
        &mut self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        nonce_generator: &TypeVarNonceGenerator<'db>,
    ) {
        match self {
            CallableItem::Regular(binding) => {
                binding.freshen_generic_contexts_in_place(db, env, nonce_generator);
            }
            CallableItem::Constructor(binding) => {
                binding.freshen_generic_contexts_in_place(db, env, nonce_generator);
            }
        }
    }

    fn as_result(&self, db: &'db dyn Db) -> Result<(), CallErrorKind> {
        self.callable().as_result()?;

        self.as_constructor()
            .and_then(|binding| binding.downstream_constructor())
            .map_or(Ok(()), |bindings| bindings.as_result(db))
    }

    fn has_own_diagnostics(&self) -> bool {
        self.callable().as_result().is_err()
    }

    fn error_priority(&self, db: &'db dyn Db) -> CallErrorPriority {
        let priority = self.callable().error_priority();
        self.as_constructor()
            .and_then(|binding| binding.downstream_constructor())
            .map_or(priority, |bindings| {
                priority.max(bindings.error_priority(db))
            })
    }

    fn is_callable(&self) -> bool {
        self.callable().is_callable()
    }

    /// Returns the possible reduced callables for this item, one per distinct stored argument case.
    fn functools_partial_callables<'a>(
        &self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        partial_overload: &mut Binding<'db>,
        bound_call_arguments: &CallArguments<'a, 'db>,
    ) -> Option<SmallVec<[CallableType<'db>; 1]>> {
        match self {
            CallableItem::Regular(binding) => {
                binding.partially_applied_callables(db, env, partial_overload, bound_call_arguments)
            }
            CallableItem::Constructor(_) => None,
        }
    }

    fn map<F>(self, f: &F) -> CallableItem<'db>
    where
        F: Fn(CallableBinding<'db>) -> CallableBinding<'db>,
    {
        match self {
            CallableItem::Regular(binding) => CallableItem::Regular(f(binding)),
            CallableItem::Constructor(binding) => CallableItem::Constructor(binding.map(f)),
        }
    }

    fn wrap_as_constructor(
        self,
        constructed_instance_type: Type<'db>,
        constructor_kind: ConstructorCallableKind,
    ) -> CallableItem<'db> {
        match self {
            CallableItem::Regular(binding) => CallableItem::Constructor(ConstructorBinding::new(
                binding,
                ConstructorContext::new(constructed_instance_type, constructor_kind),
            )),
            CallableItem::Constructor(binding) => CallableItem::Constructor(binding),
        }
    }
}

/// A single element in a union of callables.
/// This could be a single callable or an intersection of callables.
/// If there are multiple items, they form an intersection.
#[derive(Debug, Clone, get_size2::GetSize, salsa::SalsaValue)]
struct BindingsElement<'db> {
    /// The callable type associated with this union element. For an intersection, retain the
    /// complete source type because its bindings can omit negative contributions or represent
    /// constructor methods instead of the called class objects.
    callable_type: Type<'db>,
    items: SmallVec<[CallableItem<'db>; 1]>,
}

impl<'db> BindingsElement<'db> {
    fn items(&self) -> impl Iterator<Item = &CallableItem<'db>> {
        self.items.iter()
    }

    fn items_mut(&mut self) -> impl Iterator<Item = &mut CallableItem<'db>> {
        self.items.iter_mut()
    }

    fn callables(&self) -> impl Iterator<Item = &CallableBinding<'db>> + Clone {
        self.items.iter().map(CallableItem::callable)
    }

    fn callables_mut(&mut self) -> impl Iterator<Item = &mut CallableBinding<'db>> {
        self.items.iter_mut().map(CallableItem::callable_mut)
    }

    fn iter_constructor_items_mut(&mut self) -> impl Iterator<Item = &mut ConstructorBinding<'db>> {
        self.items_mut()
            .filter_map(CallableItem::as_constructor_mut)
    }

    /// Returns true if this element is an intersection of multiple callables.
    fn is_intersection(&self) -> bool {
        self.items.len() > 1
    }

    fn return_type(&self, db: &'db dyn Db, env: &ProgramEnvironment<'db>) -> Type<'db> {
        if self.is_callable() {
            IntersectionType::from_elements(
                db,
                env,
                self.items
                    .iter()
                    .filter(|item| item.is_callable())
                    .map(|item| item.return_type(db, env)),
            )
        } else {
            Type::unknown()
        }
    }

    /// Whether this element is a single bound `TypedDict` method with signature
    /// `(self: Self) -> Self`. With no explicit arguments, only the receiver
    /// contributes argument constraints on the return type.
    fn is_typed_dict_method_returning_self(&self, db: &'db dyn Db) -> bool {
        let [CallableItem::Regular(binding)] = self.items.as_slice() else {
            return false;
        };
        let [overload] = binding.overloads() else {
            return false;
        };
        let [receiver] = overload.signature.parameters().as_slice() else {
            return false;
        };
        matches!(binding.bound_type, Some(Type::TypedDict(_)))
            && receiver.annotated_type() == overload.return_ty
            && matches!(overload.return_ty, Type::TypeVar(tv) if tv.typevar(db).is_self(db))
    }

    /// Whether this finalized element rules out narrowing the call to a non-generic class.
    fn rules_out_target(
        &self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        target: NominalInstanceType<'db>,
    ) -> bool {
        if self.as_result(db).is_err() {
            return true;
        }

        // Forming the union can remove a subtype that fails a structural check.
        // For a non-generic class target, an unrelated class rules out the entire call.
        let result = self.return_type(db, env);
        result
            .as_nominal_instance()
            .is_some_and(|ty| ty.has_unrelated_class(db, target))
            && !result.is_assignable_to(db, env, Type::NominalInstance(target))
    }

    /// Check types for all bindings in this element.
    #[expect(clippy::too_many_arguments)]
    fn check_types(
        &mut self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        constraints: &ConstraintSetBuilder<'db>,
        call_arguments: &CallArguments<'_, 'db>,
        call_expression_tcx: TypeContext<'db>,
        dataclass_field_specifiers: &[Type<'db>],
        mode: CheckTypesMode,
    ) {
        for item in &mut self.items {
            item.check_types(
                db,
                env,
                constraints,
                call_arguments,
                call_expression_tcx,
                mode,
            );
        }

        // Keep the set of overloads stable until the final round of fixpoint iteration.
        if mode.is_provisional() {
            return;
        }

        self.evaluate_known_cases(db, env, call_arguments, dataclass_field_specifiers);

        // For constructor bindings with deferred downstream checks, validate downstream
        // bindings if the matched overload is instance-returning.
        for downstream in self
            .iter_constructor_items_mut()
            .filter_map(ConstructorBinding::downstream_constructor_mut)
        {
            downstream.check_types_impl(
                db,
                env,
                constraints,
                call_arguments,
                call_expression_tcx,
                dataclass_field_specifiers,
                mode,
            );
        }
        self.retain_successful(db);
    }

    /// Returns the result of calling this element.
    /// For intersections, if any binding succeeds, the element succeeds.
    /// When all bindings fail, returns the error from the highest-priority binding.
    fn as_result(&self, db: &'db dyn Db) -> Result<(), CallErrorKind> {
        // If any binding succeeds, the element succeeds
        if self.items.iter().any(|b| b.as_result(db).is_ok()) {
            return Ok(());
        }

        // All bindings failed - find highest priority and return that error kind
        let max_priority = self.error_priority(db);

        // Return the error from the first binding with the highest priority
        Err(self
            .items
            .iter()
            .find(|b| b.error_priority(db) == max_priority)
            .map(|b| b.as_result(db).unwrap_err())
            .unwrap_or(CallErrorKind::NotCallable))
    }

    /// Filter bindings in an intersection once at least one binding succeeded.
    ///
    /// We keep successful bindings, and also keep top-callable failures. Top callables contribute
    /// useful return-type information (e.g. `Awaitable[object]`) for narrowed intersections like
    /// `f: KnownCallable & Top[Callable[..., Awaitable[object]]]`, even though the top-callable
    /// call itself is unsafe. (We know that somewhere in the infinite-union of the top callable,
    /// there is a callable with the right parameters to match the call.)
    ///
    /// Likewise, a narrowed class can provide a more specific constructor signature than `type[T]`.
    /// Even when the `type[T]` constructor rejects the arguments, its return type still constrains
    /// the successful constructor call.
    fn retain_successful(&mut self, db: &'db dyn Db) {
        if self.is_intersection() && self.as_result(db).is_ok() {
            self.items.retain(|item| {
                item.as_result(db).is_ok()
                    || item.error_priority(db) == CallErrorPriority::TopCallable
                    || item.as_constructor().is_some_and(|constructor| {
                        matches!(constructor.constructed_instance_type(), Type::TypeVar(_))
                    })
            });
        }
    }

    /// Returns the error priority for this element (used when all bindings failed).
    fn error_priority(&self, db: &'db dyn Db) -> CallErrorPriority {
        self.items
            .iter()
            .map(|item| item.error_priority(db))
            .max()
            .unwrap_or(CallErrorPriority::NotCallable)
    }

    /// Report a single callable's errors or the highest-priority errors of a failing intersection.
    fn report_diagnostics(
        &self,
        context: &CallDiagnosticContext<'_, '_, 'db, '_>,
        node: ast::AnyNodeRef,
        union: Option<&UnionDiagnosticContext<'db>>,
    ) {
        if let [item] = self.items.as_slice() {
            if item.has_own_diagnostics() {
                let variant = union.map(|union| CompoundDiagnostic::UnionVariant {
                    variant: self.callable_type,
                    union,
                });
                item.callable()
                    .report_diagnostics(context, node, variant.as_ref());
            }
            return;
        }

        let db = context.db();
        if self.as_result(db).is_ok() {
            return;
        }

        let max_priority = self.error_priority(db);
        for item in &self.items {
            if item.error_priority(db) != max_priority || !item.has_own_diagnostics() {
                continue;
            }
            let binding = item.callable();
            let diagnostic = CompoundDiagnostic::IntersectionElement {
                element: binding.callable_type,
                intersection: self.callable_type,
                union,
            };
            binding.report_diagnostics(context, node, Some(&diagnostic));
        }
    }

    /// Returns true if any binding in this element is callable.
    fn is_callable(&self) -> bool {
        self.items.iter().any(CallableItem::is_callable)
    }
}

/// Binding information for a union of callables, where each union element may be an intersection.
///
/// This structure represents a union (possibly size one) of callable elements, where each element
/// is an intersection (possibly size one) of callable bindings.
///
/// For the union level: At a call site, the arguments must be compatible with _all_ elements
/// in the union for the call to be valid. Return types are combined using union.
///
/// For the intersection level within each element: We try each binding and discard bindings
/// where the call fails. If at least one binding succeeds, the element succeeds. Return types
/// are combined using intersection.
#[derive(Debug, Clone, get_size2::GetSize, salsa::SalsaValue)]
pub(crate) struct Bindings<'db> {
    /// The type that is (hopefully) callable.
    callable_type: Type<'db>,

    /// Whether implicit `__new__` calls may be missing in constructor bindings.
    implicit_dunder_new_is_possibly_unbound: bool,

    /// Whether implicit `__init__` calls may be missing in constructor bindings.
    implicit_dunder_init_is_possibly_unbound: bool,

    /// The elements of this binding. For a union, each element is a union variant.
    /// Each element may contain multiple `CallableBinding`s if it came from an intersection.
    elements: Vec<BindingsElement<'db>>,

    /// The lexical scope used to detect recursive generic calls.
    call_site_scope: Option<ScopeId<'db>>,
}

/// The set of overload candidates at a given call-site, before argument type inference.
///
/// This set is kept stable across fixpoint iterations during generic call inference, ensuring
/// that all inferred argument types are available during overload evaluation.
pub(crate) type OverloadSet = SmallVec<[SmallVec<[usize; 1]>; 1]>;

/// The contexts set aside when narrowing overloads for one argument.
#[derive(Default)]
pub(crate) struct DeferredArgumentContexts<'db> {
    /// Contexts to infer if the binder needs argument expansion or error recovery.
    pub(crate) contexts: Vec<Option<ArgumentTypeContext<'db>>>,
    /// The first raw parameter type, if retained only to preserve inference order.
    inference_only: Option<Type<'db>>,
}

impl<'db> DeferredArgumentContexts<'db> {
    /// Whether a retained context can supply completion candidates.
    pub(crate) fn allows_completions(&self, context: Option<&ArgumentTypeContext<'db>>) -> bool {
        match context {
            Some(ArgumentTypeContext::Standard {
                raw_parameter_type, ..
            }) => self.inference_only != Some(*raw_parameter_type),
            Some(ArgumentTypeContext::ParamSpec { .. }) | None => true,
        }
    }
}

/// Arity-compatible overloads, narrowed by each positional argument as it is inferred.
pub(crate) struct DirectCandidates<'a, 'db> {
    bindings: &'a Bindings<'db>,
    candidates: &'a OverloadSet,
    remaining: OverloadSet,
}

impl<'db> DirectCandidates<'_, 'db> {
    pub(crate) fn observe_argument(
        &mut self,
        db: &'db dyn Db,
        index: usize,
        arg: &CallArgument<'_, 'db>,
    ) {
        for ((callable, candidates), remaining) in self
            .bindings
            .iter_flat()
            .zip(self.candidates)
            .zip(&mut self.remaining)
        {
            // An overload that wins on arity is checked as a regular call, even on a mismatch.
            if candidates.len() == 1 {
                continue;
            }
            remaining.retain(|candidate| {
                let overload = &callable.overloads[*candidate];
                let matched = overload
                    .matched_argument_for_call_argument(callable, index)
                    .unwrap();
                !overload.is_disjoint_literal_argument(db, matched, arg)
            });
        }
    }

    /// Defer additional contexts needed only by overloads ruled out so far.
    /// Inference stores results by raw parameter type. Keep all writers to a
    /// required type in their original order across all callables.
    pub(crate) fn defer_contexts(
        &self,
        index: usize,
        contexts: &mut Vec<Option<ArgumentTypeContext<'db>>>,
    ) -> DeferredArgumentContexts<'db> {
        if self.remaining == *self.candidates
            // A callable with no direct candidates will need all contexts for recovery.
            || self.remaining.iter().any(SmallVec::is_empty)
        {
            return DeferredArgumentContexts::default();
        }
        let Some(Some(ArgumentTypeContext::Standard {
            raw_parameter_type: first,
            ..
        })) = contexts.first()
        else {
            return DeferredArgumentContexts::default();
        };
        let mut has_other_type = false;
        for context in &contexts[1..] {
            let Some(ArgumentTypeContext::Standard {
                raw_parameter_type, ..
            }) = context
            else {
                return DeferredArgumentContexts::default();
            };
            has_other_type |= raw_parameter_type != first;
        }
        if !has_other_type {
            return DeferredArgumentContexts::default();
        }

        let mut required = FxHashSet::default();
        for (callable, remaining) in self.bindings.iter_flat().zip(&self.remaining) {
            for &candidate in remaining {
                let overload = &callable.overloads[candidate];
                let matched = overload
                    .matched_argument_for_call_argument(callable, index)
                    .unwrap();
                let [parameter] = matched.parameters.as_slice() else {
                    return DeferredArgumentContexts::default();
                };
                // A projected or context-free lookup can depend on the full set of types.
                let raw = overload.signature.parameters()[parameter.index].annotated_type();
                if parameter.expected_type.is_some()
                    || TypeContext::from(raw).expected_type().is_none()
                {
                    return DeferredArgumentContexts::default();
                }
                required.insert(raw);
            }
        }
        // The first context determines the initial traversal of the argument,
        // including which loop-carried definitions start inference cycles. If no
        // remaining overload needs it, keep it without offering its completions.
        let inference_only = required.insert(*first).then_some(*first);
        let deferred = contexts
            .extract_if(.., |context| {
                matches!(context, Some(ArgumentTypeContext::Standard { raw_parameter_type, .. })
                if !required.contains(raw_parameter_type))
            })
            .collect();
        DeferredArgumentContexts {
            contexts: deferred,
            inference_only,
        }
    }

    pub(crate) fn finish(self) -> OverloadSet {
        self.remaining
    }
}

/// Returns whether overload evaluation is required for the given set of overload candidates.
pub(crate) fn requires_overload_evaluation(candidates: &OverloadSet) -> bool {
    // TODO: This only recognizes overloads within the same callable binding, ignoring intersections
    // that may need to be evaluated. `OverloadSet` should preserve the union-of-intersections
    // representation of callables.
    candidates.iter().any(|indices| indices.len() > 1)
}

/// Controls the behavior of a given call to [`Bindings::check_types`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum CheckTypesMode {
    /// After checking, retain only the callable bindings that contribute to the call
    /// evaluation.
    Finalize,

    /// Finalize the call with inferred parameter types for every arity-compatible overload.
    /// Signature help and keyword completion also display parameters from unmatched overloads.
    SignatureDetails,

    /// Preserve all callable bindings, regardless of whether they evaluate successfully.
    ///
    /// Generic call inference may perform fixpoint iteration in order to unify
    /// type context across call arguments, and so all callable bindings should
    /// remain candidates until the final round is finalized.
    Provisional,
}

impl CheckTypesMode {
    fn is_provisional(self) -> bool {
        matches!(self, Self::Provisional)
    }
}

impl<'db> Bindings<'db> {
    /// Return the outcome of the call after all bindings have been finalized.
    pub(in crate::types) fn as_result(&self, db: &'db dyn Db) -> Result<(), CallErrorKind> {
        let mut all_ok = true;
        let mut any_binding_error = false;
        let mut all_not_callable = true;

        for element in &self.elements {
            let result = element.as_result(db);
            all_ok &= result.is_ok();
            any_binding_error |= matches!(result, Err(CallErrorKind::BindingError));
            all_not_callable &= matches!(result, Err(CallErrorKind::NotCallable));
        }

        if all_ok {
            Ok(())
        } else if any_binding_error {
            Err(CallErrorKind::BindingError)
        } else if all_not_callable {
            Err(CallErrorKind::NotCallable)
        } else {
            Err(CallErrorKind::PossiblyNotCallable)
        }
    }

    fn error_priority(&self, db: &'db dyn Db) -> CallErrorPriority {
        self.elements
            .iter()
            .map(|element| element.error_priority(db))
            .max()
            .unwrap_or(CallErrorPriority::NotCallable)
    }

    fn set_constructor_instance_type_in_place(
        &mut self,
        db: &'db dyn Db,
        constructor_instance_type: Type<'db>,
    ) {
        for element in &mut self.elements {
            for item in &mut element.items {
                match item {
                    CallableItem::Regular(_) => {}
                    CallableItem::Constructor(binding) => {
                        binding.set_constructed_instance_type(constructor_instance_type);
                        let constructor_context = binding.context();
                        for overload in &mut binding.entry.overloads {
                            overload.set_constructor_context(db, constructor_context);
                        }

                        // Deferred downstream constructor bindings still need constructor instance
                        // context for generic specialization inference (including literal
                        // promotion).
                        if let Some(downstream) = binding.downstream_constructor_mut() {
                            downstream.set_constructor_instance_type_in_place(
                                db,
                                constructor_instance_type,
                            );
                        }
                    }
                }
            }
        }
    }

    fn apply_generic_context_in_place(
        &mut self,
        db: &'db dyn Db,
        generic_context: GenericContext<'db>,
    ) {
        for element in &mut self.elements {
            for item in &mut element.items {
                match item {
                    CallableItem::Regular(binding) => {
                        for overload in &mut binding.overloads {
                            overload.signature.generic_context = GenericContext::merge_optional(
                                db,
                                overload.signature.generic_context,
                                Some(generic_context),
                            );
                        }
                    }
                    CallableItem::Constructor(binding) => {
                        for overload in &mut binding.entry.overloads {
                            overload.signature.generic_context = GenericContext::merge_optional(
                                db,
                                overload.signature.generic_context,
                                Some(generic_context),
                            );
                        }
                        if let Some(downstream) = binding.downstream_constructor_mut() {
                            downstream.apply_generic_context_in_place(db, generic_context);
                        }
                    }
                }
            }
        }
    }

    /// Creates a new `Bindings` from an iterator of [`Bindings`]s for a union type.
    /// Each input `Bindings` becomes a union element, preserving any intersection structure.
    /// Panics if the iterator is empty.
    pub(crate) fn from_union<I>(callable_type: Type<'db>, bindings_iter: I) -> Self
    where
        I: IntoIterator<Item = Bindings<'db>>,
    {
        let mut bindings_iter = bindings_iter.into_iter();
        // Use the first binding as the accumulator to reuse its elements buffer.
        let Self {
            callable_type: _,
            mut implicit_dunder_new_is_possibly_unbound,
            mut implicit_dunder_init_is_possibly_unbound,
            mut elements,
            call_site_scope: _,
        } = bindings_iter.next().expect("bindings must not be empty");

        for bindings in bindings_iter {
            implicit_dunder_new_is_possibly_unbound |=
                bindings.implicit_dunder_new_is_possibly_unbound;
            implicit_dunder_init_is_possibly_unbound |=
                bindings.implicit_dunder_init_is_possibly_unbound;
            elements.extend(bindings.elements);
        }

        assert!(!elements.is_empty());
        Self {
            callable_type,
            implicit_dunder_new_is_possibly_unbound,
            implicit_dunder_init_is_possibly_unbound,
            elements,
            call_site_scope: None,
        }
    }

    /// Creates a new `Bindings` from an iterator of [`Bindings`]s for an intersection type.
    /// All input bindings are combined into a single intersection element.
    /// Panics if the iterator is empty.
    pub(crate) fn from_intersection<I>(callable_type: Type<'db>, bindings_iter: I) -> Self
    where
        I: IntoIterator<Item = Bindings<'db>>,
    {
        // Flatten all input bindings into a single intersection element
        let mut implicit_dunder_new_is_possibly_unbound = true;
        let mut implicit_dunder_init_is_possibly_unbound = true;
        let mut inner_items_acc = SmallVec::new();

        for set in bindings_iter {
            implicit_dunder_new_is_possibly_unbound &= set.implicit_dunder_new_is_possibly_unbound;
            implicit_dunder_init_is_possibly_unbound &=
                set.implicit_dunder_init_is_possibly_unbound;
            for element in set.elements {
                inner_items_acc.extend(element.items);
            }
        }
        assert!(!inner_items_acc.is_empty());
        let elements = vec![BindingsElement {
            callable_type,
            items: inner_items_acc,
        }];
        Self {
            callable_type,
            implicit_dunder_new_is_possibly_unbound,
            implicit_dunder_init_is_possibly_unbound,
            elements,
            call_site_scope: None,
        }
    }

    pub(crate) fn replace_callable_type(&mut self, before: Type<'db>, after: Type<'db>) {
        if self.callable_type == before {
            self.callable_type = after;
        }
        for element in &mut self.elements {
            if element.callable_type == before {
                element.callable_type = after;
            }
            for binding in element.callables_mut() {
                binding.replace_callable_type(before, after);
            }
        }
    }

    /// Set the overall receiver without replacing individual callables.
    pub(crate) fn with_callable_type(mut self, callable_type: Type<'db>) -> Self {
        self.callable_type = callable_type;
        for element in &mut self.elements {
            element.callable_type = callable_type;
        }
        self
    }

    pub(crate) fn with_constructed_instance_type(
        mut self,
        db: &'db dyn Db,
        constructor_instance_type: Type<'db>,
    ) -> Self {
        self.set_constructor_instance_type_in_place(db, constructor_instance_type);
        self
    }

    pub(crate) fn into_constructor_bindings(
        mut self,
        constructor_instance_type: Type<'db>,
        constructor_kind: ConstructorCallableKind,
    ) -> Self {
        self.set_implicitly_invoked();
        for element in &mut self.elements {
            element.items = std::mem::take(&mut element.items)
                .into_iter()
                .map(|item| item.wrap_as_constructor(constructor_instance_type, constructor_kind))
                .collect();
        }
        self
    }

    pub(crate) fn with_generic_context(
        mut self,
        db: &'db dyn Db,
        generic_context: Option<GenericContext<'db>>,
    ) -> Self {
        let Some(generic_context) = generic_context else {
            return self;
        };
        self.apply_generic_context_in_place(db, generic_context);
        self
    }

    /// Releases excess capacity in a constructor template before Salsa retains it.
    pub(crate) fn shrink_to_fit(&mut self) {
        self.elements.shrink_to_fit();
        for element in &mut self.elements {
            element.items.shrink_to_fit();
            for item in &mut element.items {
                item.callable_mut().overloads.shrink_to_fit();
                if let Some(constructor) = item.as_constructor_mut()
                    && let Some(downstream) = &mut constructor.downstream_constructor
                {
                    downstream.shrink_to_fit();
                }
            }
        }
    }

    pub(crate) fn with_call_site_scope(mut self, scope: ScopeId<'db>) -> Self {
        self.call_site_scope = Some(scope);
        self
    }

    pub(crate) fn set_downstream_constructor(&mut self, bindings: &Bindings<'db>) {
        for item in self.iter_callable_items_mut() {
            item.set_downstream_constructor(bindings);
        }
    }

    pub(crate) fn set_dunder_call_is_possibly_unbound(&mut self) {
        for binding in self.iter_flat_mut() {
            binding.dunder_call_is_possibly_unbound = true;
        }
    }

    /// Record that these bindings were reached through an implicit method lookup.
    pub(crate) fn set_implicitly_invoked(&mut self) {
        for binding in self.iter_flat_mut() {
            binding.is_implicitly_invoked = true;
        }
    }

    pub(crate) fn set_implicit_dunder_new_is_possibly_unbound(&mut self) {
        self.implicit_dunder_new_is_possibly_unbound = true;
    }

    pub(crate) fn set_implicit_dunder_init_is_possibly_unbound(&mut self) {
        self.implicit_dunder_init_is_possibly_unbound = true;
    }

    pub(crate) fn has_implicit_dunder_new_is_possibly_unbound(&self) -> bool {
        self.implicit_dunder_new_is_possibly_unbound
    }

    pub(crate) fn has_implicit_dunder_init_is_possibly_unbound(&self) -> bool {
        self.implicit_dunder_init_is_possibly_unbound
    }

    /// Returns the deprecated functions invoked by each union alternative, including downstream
    /// constructor methods. An intersection only reports deprecations if every member that could
    /// implement the call is deprecated.
    /// The same source can appear in multiple alternatives; callers deduplicate per expression.
    ///
    /// For call-site diagnostics, finalize argument inference first so skipped constructor
    /// methods have been removed. For example, this call does not invoke the deprecated initializer:
    ///
    /// ```python
    /// from typing_extensions import deprecated
    ///
    /// class C:
    ///     def __new__(cls) -> int:
    ///         return 0
    ///
    ///     @deprecated("old initializer")
    ///     def __init__(self) -> None: ...
    ///
    /// C()  # No initializer deprecation: `__new__` returns an unrelated type.
    /// ```
    pub(crate) fn deprecated_functions(
        &self,
        db: &'db dyn Db,
    ) -> impl Iterator<Item = (&CallableBinding<'db>, OverloadLiteral<'db>)> {
        /// Append deprecations without discarding earlier union alternatives when a
        /// non-deprecated intersection member suppresses the current alternative's warnings.
        fn collect<'a, 'db>(
            db: &'db dyn Db,
            bindings: &'a Bindings<'db>,
            functions: &mut SmallVec<[(&'a CallableBinding<'db>, OverloadLiteral<'db>); 1]>,
        ) {
            for element in &bindings.elements {
                let start = functions.len();
                for item in &element.items {
                    let item_start = functions.len();
                    let callable = item.callable();
                    functions.extend(
                        callable
                            .deprecated_functions(db)
                            .map(|function| (callable, function)),
                    );
                    if let Some(constructor) = item.as_constructor()
                        && let Some(downstream) = constructor.downstream_constructor()
                    {
                        collect(db, downstream, functions);
                    }
                    if functions.len() == item_start {
                        // This intersection member provides a non-deprecated alternative.
                        functions.truncate(start);
                        break;
                    }
                }
            }
        }

        let mut functions = SmallVec::new();
        collect(db, self, &mut functions);
        functions.into_iter()
    }

    /// Return deprecations that need to be reported when applying a decorator. Direct function
    /// implementations are checked at references, while overloads and implicit methods are only
    /// known after applying the decorator. Filter after collecting all deprecations so that
    /// intersection members retain their usual role in suppressing a warning.
    pub(crate) fn deprecated_decorator_functions(
        &self,
        db: &'db dyn Db,
    ) -> impl Iterator<Item = OverloadLiteral<'db>> {
        self.deprecated_functions(db)
            .filter_map(move |(callable, function)| {
                (function.is_overload(db) || callable.is_implicitly_invoked).then_some(function)
            })
    }

    /// Returns an iterator over all `CallableBinding`s, flattening the two-level structure.
    ///
    /// Note: This loses the union/intersection distinction. The returned iterator yields
    /// all `CallableBinding`s from all elements, which can then be further flattened to
    /// individual `Binding`s via `CallableBinding`'s `IntoIterator` implementation.
    pub(crate) fn iter_flat(&self) -> impl Iterator<Item = &CallableBinding<'db>> {
        self.elements.iter().flat_map(BindingsElement::callables)
    }

    /// Returns a mutable iterator over all `CallableBinding`s, flattening the two-level structure.
    ///
    /// Note: This loses the union/intersection distinction. Use only when you need to
    /// modify all bindings regardless of their union/intersection grouping.
    pub(crate) fn iter_flat_mut(&mut self) -> impl Iterator<Item = &mut CallableBinding<'db>> {
        self.elements
            .iter_mut()
            .flat_map(BindingsElement::callables_mut)
    }

    fn iter_callable_items(&self) -> impl Iterator<Item = &CallableItem<'db>> {
        self.elements.iter().flat_map(BindingsElement::items)
    }

    fn iter_callable_items_mut(&mut self) -> impl Iterator<Item = &mut CallableItem<'db>> {
        self.elements
            .iter_mut()
            .flat_map(BindingsElement::items_mut)
    }

    fn iter_constructor_items(&self) -> impl Iterator<Item = &ConstructorBinding<'db>> {
        self.iter_callable_items()
            .filter_map(CallableItem::as_constructor)
    }

    /// Return whether every callable uses ordinary constructor binding semantics.
    pub(crate) fn has_only_constructor_items(&self) -> bool {
        self.iter_callable_items()
            .all(|item| item.as_constructor().is_some())
    }

    fn iter_constructor_items_mut(&mut self) -> impl Iterator<Item = &mut ConstructorBinding<'db>> {
        self.elements
            .iter_mut()
            .flat_map(BindingsElement::iter_constructor_items_mut)
    }

    /// Return `true` if `argument_index` is matched to the keyword-variadic parameter of an
    /// `__init__` constructor.
    pub(crate) fn constructor_init_argument_matches_keyword_variadic(
        &self,
        argument_index: usize,
    ) -> bool {
        self.iter_constructor_items()
            .any(|constructor| constructor.init_argument_matches_keyword_variadic(argument_index))
    }

    fn clear_deferred_constructor_errors_for_partial_application(&mut self) {
        for binding in self.iter_flat_mut() {
            binding.clear_deferred_constructor_errors_for_partial_application();
        }

        for constructor in self.iter_constructor_items_mut() {
            if let Some(downstream) = constructor.downstream_constructor_mut() {
                downstream.clear_deferred_constructor_errors_for_partial_application();
            }
        }
    }

    /// Visits the callables that should contribute argument type context, including deferred
    /// constructor callables that are relevant to the matched upstream constructor path.
    pub(crate) fn visit_type_context_callables<'a>(
        &'a self,
        visit: &mut impl FnMut(&'a CallableBinding<'db>),
    ) {
        for item in self.iter_callable_items() {
            visit(item.callable());

            if let Some(constructor) = item.as_constructor()
                && let Some(downstream) = &constructor.downstream_constructor
            {
                downstream.visit_type_context_callables(visit);
            }
        }
    }

    /// Visits the given set of overload candidates, invoking the provided callback for each
    /// binding.
    pub(crate) fn visit_overload_set<'a>(
        &'a self,
        candidates: &'a OverloadSet,
        visit: &mut impl FnMut(&'a Binding<'db>, &'a CallableBinding<'db>),
    ) {
        let mut candidate_overloads = candidates.iter();
        self.visit_type_context_callables(&mut |binding| {
            let overloads = candidate_overloads
                .next()
                .expect("checked bindings are stable across fixpoint iterations");

            if overloads.is_empty() {
                // If there is a single non-matching overload, we infer against it for better
                // diagnostics.
                if let [overload] = binding.overloads() {
                    visit(overload, binding);
                }
            } else {
                for &overload in overloads {
                    visit(&binding.overloads()[overload], binding);
                }
            }
        });
    }

    /// Track overloads that may match without argument expansion. Constructor chains and
    /// forwarded calls need contexts from additional signatures. Arity failures may also
    /// use the full set of contexts for diagnostics.
    pub(crate) fn direct_candidates<'a>(
        &'a self,
        candidates: &'a OverloadSet,
        arguments: &CallArguments<'_, 'db>,
    ) -> Option<DirectCandidates<'a, 'db>> {
        // Splats can change arity on expansion, and special handling of keyword arguments
        // (e.g. dataclass field specifiers) may consult their context-independent type.
        if arguments.len() < 2
            || !arguments
                .iter()
                .all(|arg| matches!(arg, CallArgument::Positional(_)))
        {
            return None;
        }
        for (item, indices) in self.iter_callable_items().zip(candidates) {
            if item.as_constructor().is_some() || indices.is_empty() {
                return None;
            }
            for &index in indices {
                let overload = &item.callable().overloads[index];
                if !overload.can_defer_literal_mismatches() {
                    return None;
                }
            }
        }
        Some(DirectCandidates {
            bindings: self,
            candidates,
            remaining: candidates.clone(),
        })
    }

    /// Whether the solver retried without the declared type for any selected overload.
    pub(crate) fn ignored_declared_constraints(&self) -> bool {
        let mut ignored_declared_constraints = false;
        self.visit_type_context_callables(&mut |callable| {
            ignored_declared_constraints |= callable.ignored_declared_constraints();
        });
        ignored_declared_constraints
    }

    /// Returns `true` if every element of the union contains an intersection element with a matching
    /// overload that satisfies the provided closure, or `false` otherwise.
    pub(crate) fn satisfies(&self, f: impl Fn(&Binding<'db>) -> bool) -> bool {
        self.elements.iter().all(|element| {
            element
                .callables()
                .flat_map(CallableBinding::matching_overloads)
                .any(|(_, overload)| f(overload))
        })
    }

    /// Maps each `CallableBinding` to a type and combines results while preserving
    /// the union-of-intersections structure:
    ///
    /// - callable bindings inside an element are intersected
    /// - elements are unioned
    pub(crate) fn map_types(
        &self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        mut map: impl FnMut(&CallableBinding<'db>) -> Option<Type<'db>>,
    ) -> Type<'db> {
        let mut element_types = Vec::with_capacity(self.elements.len());
        for element in &self.elements {
            let mut binding_types = Vec::new();
            for binding in element.callables() {
                if let Some(ty) = map(binding) {
                    binding_types.push(ty);
                }
            }

            if !binding_types.is_empty() {
                element_types.push(IntersectionType::from_elements(db, env, binding_types));
            }
        }

        UnionType::from_elements(db, env, element_types)
    }

    /// Maps each `CallableItem` to a type and combines results while preserving
    /// the union-of-intersections structure:
    ///
    /// - callable items inside an element are intersected
    /// - elements are unioned
    fn map_item_types(
        &self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        mut map: impl FnMut(&CallableItem<'db>) -> Option<Type<'db>>,
    ) -> Type<'db> {
        let mut element_types = Vec::with_capacity(self.elements.len());
        for element in &self.elements {
            let mut item_types = Vec::new();
            for item in element.items() {
                if let Some(ty) = map(item) {
                    item_types.push(ty);
                }
            }

            if !item_types.is_empty() {
                element_types.push(IntersectionType::from_elements(db, env, item_types));
            }
        }

        UnionType::from_elements(db, env, element_types)
    }

    /// Builds matched bindings for the callable wrapped by `functools.partial(...)`.
    ///
    /// This handles the shared partial-specific preprocessing (callable validation and argument
    /// normalization) used by both inference and known-call evaluation.
    fn functools_partial_matched_bindings<'a>(
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        wrapped_callable_ty: Type<'db>,
        call_arguments: &CallArguments<'a, 'db>,
    ) -> Option<(CallArguments<'a, 'db>, Bindings<'db>, bool)> {
        // We can only infer bound-argument context from an actual callable.
        wrapped_callable_ty.try_upcast_to_callable(db, env)?;

        let (bound_call_arguments, can_synthesize_signature) =
            call_arguments.functools_partial_bound_arguments(db, env)?;

        let mut partial_bindings = wrapped_callable_ty.bindings(db, env);
        for binding in partial_bindings.iter_flat_mut() {
            for overload in &mut binding.overloads {
                overload.is_partial_application = true;
            }
        }
        partial_bindings = partial_bindings.match_parameters(db, env, &bound_call_arguments);
        for constructor in partial_bindings.iter_constructor_items_mut() {
            if let Some(downstream) = constructor.downstream_constructor_mut() {
                downstream.clear_deferred_constructor_errors_for_partial_application();
            }
        }
        Some((
            bound_call_arguments,
            partial_bindings,
            can_synthesize_signature,
        ))
    }

    /// Synthesizes the precise `functools.partial(...)` type for the already-matched bindings.
    ///
    /// Wrapped unions and intersections keep their original callable structure by partially
    /// applying each callable item independently. Expanding a bound keyword can also produce a
    /// union, since a later call must work for every value the partial could store.
    fn functools_partial_type<'a>(
        &self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        wrapped_callable_ty: Type<'db>,
        partial_overload: &mut Binding<'db>,
        bound_call_arguments: &CallArguments<'a, 'db>,
    ) -> Type<'db> {
        let mut reduce = |item: &CallableItem<'db>| {
            item.functools_partial_callables(db, env, partial_overload, bound_call_arguments)
        };
        if wrapped_callable_ty.is_union()
            || wrapped_callable_ty.is_intersection()
            || self
                .iter_flat()
                .any(|binding| binding.partial_keyword_cases().is_some())
        {
            return self.map_item_types(db, env, |item| {
                Some(UnionType::from_elements(
                    db,
                    env,
                    reduce(item)?.into_iter().map(|callable| {
                        callable.into_precise_functools_partial_instance(db, wrapped_callable_ty)
                    }),
                ))
            });
        }

        let partial_callables: SmallVec<[CallableType<'db>; 1]> = self
            .iter_callable_items()
            .filter_map(reduce)
            .flatten()
            .collect();

        if partial_callables.is_empty() {
            Type::Never
        } else {
            CallableTypes::from_elements(partial_callables)
                .into_precise_functools_partial_instance(db, wrapped_callable_ty)
        }
    }

    fn map_with<F>(self, f: &F) -> Self
    where
        F: Fn(CallableBinding<'db>) -> CallableBinding<'db>,
    {
        Self {
            callable_type: self.callable_type,
            implicit_dunder_new_is_possibly_unbound: self.implicit_dunder_new_is_possibly_unbound,
            implicit_dunder_init_is_possibly_unbound: self.implicit_dunder_init_is_possibly_unbound,
            call_site_scope: self.call_site_scope,
            elements: self
                .elements
                .into_iter()
                .map(|elem| BindingsElement {
                    callable_type: elem.callable_type,
                    items: elem.items.into_iter().map(|item| item.map(f)).collect(),
                })
                .collect(),
        }
    }

    pub(crate) fn map(self, f: impl Fn(CallableBinding<'db>) -> CallableBinding<'db>) -> Self {
        self.map_with(&f)
    }

    fn freshen_generic_contexts_in_place(
        &mut self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        nonce_generator: &TypeVarNonceGenerator<'db>,
    ) {
        for item in self.iter_callable_items_mut() {
            item.freshen_generic_contexts_in_place(db, env, nonce_generator);
        }
    }

    /// Match the arguments of a call site against the parameters of a collection of possibly
    /// unioned, possibly overloaded signatures.
    ///
    /// The returned bindings tell you which parameter (in each signature) each argument was
    /// matched against. You can then perform type inference on each argument with extra context
    /// about the expected parameter types.
    ///
    /// Once you have argument types available, you can call [`check_types`][Self::check_types] to
    /// verify that each argument type is assignable to the corresponding parameter type.
    pub(crate) fn match_parameters(
        mut self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        arguments: &CallArguments<'_, 'db>,
    ) -> Self {
        let nonce_generator = TypeVarNonceGenerator::new(self.call_site_scope);
        self.freshen_generic_contexts_in_place(db, env, &nonce_generator);
        self.match_parameters_in_place(db, env, arguments);
        self
    }

    fn match_parameters_in_place(
        &mut self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        arguments: &CallArguments<'_, 'db>,
    ) {
        for item in self.iter_callable_items_mut() {
            item.match_parameters(db, env, arguments);
        }
    }

    /// Verify that each argument type is assignable to its matched parameter type.
    ///
    /// `call_arguments` must come from the same arguments passed to [`Self::match_parameters`].
    ///
    /// The type context of the call expression is also used to infer the specialization of generic
    /// calls.
    ///
    /// For each overload we type-check, the binding records its return type, bound parameter
    /// types, and errors. An overload ruled out by a disjoint literal or a preferred variadic
    /// match can remain in [`CallableBinding::overloads`] with no bound parameter types and only
    /// [`BindingError::UnmatchedOverload`]. Call [`Self::check_types_impl`] with
    /// [`CheckTypesMode::SignatureDetails`] for inferred types from every arity-compatible overload.
    pub(crate) fn check_types(
        mut self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        constraints: &ConstraintSetBuilder<'db>,
        call_arguments: &CallArguments<'_, 'db>,
        call_expression_tcx: TypeContext<'db>,
        dataclass_field_specifiers: &[Type<'db>],
    ) -> Result<Self, CallError<'db>> {
        self.check_types_impl(
            db,
            env,
            constraints,
            call_arguments,
            call_expression_tcx,
            dataclass_field_specifiers,
            CheckTypesMode::Finalize,
        );
        self.into_result(db)
    }

    pub(in crate::types) fn into_result(self, db: &'db dyn Db) -> Result<Self, CallError<'db>> {
        match self.as_result(db) {
            Ok(()) => Ok(self),
            Err(err) => Err(CallError(err, Box::new(self))),
        }
    }

    #[expect(clippy::too_many_arguments)]
    pub(crate) fn check_types_impl(
        &mut self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        constraints: &ConstraintSetBuilder<'db>,
        call_arguments: &CallArguments<'_, 'db>,
        call_expression_tcx: TypeContext<'db>,
        dataclass_field_specifiers: &[Type<'db>],
        mode: CheckTypesMode,
    ) {
        let _ = self.check_union_elements(
            db,
            env,
            constraints,
            call_arguments,
            call_expression_tcx,
            dataclass_field_specifiers,
            mode,
            None,
        );
    }

    /// Check each union element, stopping if one rules out a required return type.
    /// On an early exit, the caller must discard these bindings.
    #[expect(clippy::too_many_arguments)]
    pub(in crate::types) fn check_union_elements(
        &mut self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        constraints: &ConstraintSetBuilder<'db>,
        call_arguments: &CallArguments<'_, 'db>,
        call_expression_tcx: TypeContext<'db>,
        dataclass_field_specifiers: &[Type<'db>],
        mode: CheckTypesMode,
        required_return_ty: Option<Type<'db>>,
    ) -> ControlFlow<()> {
        debug_assert!(required_return_ty.is_none() || mode == CheckTypesMode::Finalize);
        let required_return_ty = required_return_ty.filter(|_| self.elements.len() > 1);
        let target = required_return_ty
            .and_then(Type::as_nominal_instance)
            .filter(|ty| !ty.is_definition_generic(db));

        // A mixed union can absorb a conflicting variant. Only reject a tag
        // mismatch when every successful call returns a TypedDict.
        let tagged_target = required_return_ty
            .and_then(Type::as_typed_dict)
            .filter(|_| {
                call_arguments.is_empty()
                    && self
                        .elements
                        .iter()
                        .all(|element| element.is_typed_dict_method_returning_self(db))
            });

        for element in &mut self.elements {
            element.check_types(
                db,
                env,
                constraints,
                call_arguments,
                call_expression_tcx,
                dataclass_field_specifiers,
                mode,
            );

            if target.is_some_and(|target| element.rules_out_target(db, env, target)) {
                return ControlFlow::Break(());
            }

            // Distinct TypedDict results survive union simplification. A required
            // literal tag that contradicts the target therefore rules out this
            // narrowing attempt, regardless of the remaining results.
            if let Some(target) = tagged_target
                && let Type::TypedDict(result) = element.return_type(db, env)
                && result.has_conflicting_tag(db, target)
            {
                return ControlFlow::Break(());
            }
        }

        ControlFlow::Continue(())
    }

    /// Check callables in order until one needs complete arguments for expansion or recovery.
    pub(crate) fn check_direct_overloads<'a>(
        &'a mut self,
        db: &'db dyn Db,
        env: &'a ProgramEnvironment<'db>,
        constraints: &'a ConstraintSetBuilder<'db>,
        arguments: &CallArguments<'_, 'db>,
        call_expression_tcx: TypeContext<'db>,
        direct_candidates: &OverloadSet,
    ) -> Option<PendingOverloadChecks<'a, 'db>> {
        debug_assert!(self.iter_constructor_items().next().is_none());
        debug_assert_eq!(self.iter_flat().count(), direct_candidates.len());
        let check = OverloadCheckContext {
            db,
            env,
            constraints,
            call_expression_tcx,
        };
        let mut bindings = self.iter_flat_mut();
        let pending =
            bindings
                .by_ref()
                .zip(direct_candidates)
                .find_map(|(binding, candidates)| {
                    let arguments = arguments.with_self(binding.bound_type);
                    binding.check_direct_overloads(
                        check,
                        &arguments,
                        OverloadTypeCheckingPass::Preselected(candidates),
                    )
                })?;
        Some(PendingOverloadChecks {
            pending: Box::new(pending),
            remaining: bindings.collect(),
        })
    }

    /// Finalize the bindings after a provisional check, retaining only those that contribute
    /// to the final call evaluation.
    pub(crate) fn finalize_argument_inference(
        &mut self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        call_arguments: &CallArguments<'_, 'db>,
        dataclass_field_specifiers: &[Type<'db>],
    ) {
        for element in &mut self.elements {
            element.evaluate_known_cases(db, env, call_arguments, dataclass_field_specifiers);
        }

        for constructor in self.iter_constructor_items_mut() {
            if constructor.discard_downstream_constructor(db, env)
                && let Some(downstream) = constructor.downstream_constructor_mut()
            {
                downstream.finalize_argument_inference(
                    db,
                    env,
                    call_arguments,
                    dataclass_field_specifiers,
                );
            }
        }

        for element in &mut self.elements {
            element.retain_successful(db);
        }
    }

    /// Returns true if this is a single callable (not a union or intersection).
    pub(crate) fn is_single(&self) -> bool {
        match &*self.elements {
            [single] => single.items.len() == 1,
            _ => false,
        }
    }

    /// Returns the single `CallableBinding` if this is not a union or intersection.
    pub(crate) fn single_element(&self) -> Option<&CallableBinding<'db>> {
        if self.is_single() {
            self.elements
                .first()
                .and_then(|e| e.items.first())
                .map(CallableItem::callable)
        } else {
            None
        }
    }

    fn single_item(&self) -> Option<&CallableItem<'db>> {
        if self.is_single() {
            self.elements.first().and_then(|e| e.items.first())
        } else {
            None
        }
    }

    pub(crate) fn callable_type(&self) -> Type<'db> {
        self.callable_type
    }

    /// Returns the return type of the call. For successful calls, this is the actual return type.
    /// For calls with binding errors, this is a type that best approximates the return type. For
    /// types that are not callable, returns `Type::Unknown`.
    pub(crate) fn return_type(&self, db: &'db dyn Db, env: &ProgramEnvironment<'db>) -> Type<'db> {
        UnionType::from_elements(
            db,
            env,
            self.elements
                .iter()
                .map(|element| element.return_type(db, env)),
        )
    }

    /// Returns the inferred type for the argument at the specified index.
    pub(crate) fn type_for_argument<'a>(
        &'a self,
        call_arguments: &'a CallArguments<'a, 'db>,
        argument_index: usize,
    ) -> Type<'db> {
        let argument_types = call_arguments
            .source_types(argument_index)
            .expect("argument index should be valid");

        // If there is a single matching parameter, return the argument type inferred against
        // its declared type.
        if let Some(binding) = self.single_element()
            && let Ok((_, overload)) = binding.matching_overloads().exactly_one()
            && let Some(matched) =
                overload.matched_argument_for_call_argument(binding, argument_index)
            && let [matched_parameter] = matched.parameters.as_slice()
        {
            let parameter = &overload.signature.parameters()[matched_parameter.index];
            return argument_types
                .get_for_declared_type(matched_parameter.argument_context_type(parameter));
        }

        // Otherwise, return the default type.
        argument_types.get_default().unwrap_or(Type::unknown())
    }

    /// Report diagnostics for all of the errors that occurred when trying to match actual
    /// arguments to formal parameters. If the callable is a union, or has multiple overloads, we
    /// report a single diagnostic if we couldn't match any union element or overload.
    pub(crate) fn report_diagnostics(
        &self,
        context: &InferContext<'db, '_>,
        node: ast::AnyNodeRef,
    ) {
        self.report_diagnostics_impl(
            &CallDiagnosticContext {
                context,
                overrides: None,
                argument_index_offset: 0,
            },
            node,
        );
    }

    pub(crate) fn report_diagnostics_with_override(
        &self,
        context: &InferContext<'db, '_>,
        node: ast::AnyNodeRef,
        overrides: &CallDiagnosticOverride<'_>,
    ) {
        self.report_diagnostics_impl(
            &CallDiagnosticContext {
                context,
                overrides: Some(overrides),
                argument_index_offset: 0,
            },
            node,
        );
    }

    fn report_diagnostics_impl(
        &self,
        context: &CallDiagnosticContext<'_, '_, 'db, '_>,
        node: ast::AnyNodeRef,
    ) {
        let db = context.db();
        let env = context.program_environment();
        // If all elements are not callable, report that the type as a whole is not callable.
        if self.elements.iter().all(|e| !e.is_callable()) {
            let range = all_arguments_range(node);
            if let Some(builder) = context.report_lint(&NOT_CALLABLE, range) {
                builder.into_diagnostic(format_args!(
                    "Object of type `{}` is not callable",
                    self.callable_type().display(db, env)
                ));
            }
            return;
        }

        let union =
            (self.elements.len() > 1).then(|| UnionDiagnosticContext::new(self.callable_type()));
        for element in &self.elements {
            element.report_diagnostics(context, node, union.as_ref());
        }

        // Report deferred constructor diagnostics when the matched overload is instance-returning.
        let mut reported_ctor_init_callables = FxHashSet::default();
        for constructor in self.iter_constructor_items() {
            let Some(downstream_bindings) = constructor.downstream_constructor() else {
                continue;
            };
            // Inherited initializers can have identical signatures despite different receivers.
            // Deduplicate by bound signature to retain distinct generic specializations.
            let callable = match downstream_bindings.callable_type() {
                Type::BoundMethod(method) if let Some(callable) = method.into_callable_type(db) => {
                    Type::Callable(callable)
                }
                ty => ty,
            };
            if !reported_ctor_init_callables.insert(callable) {
                continue;
            }
            downstream_bindings.report_diagnostics_impl(context, node);
        }
    }
}

impl<'db> BindingsElement<'db> {
    /// Evaluates the return type of certain known callables, where we have special-case logic to
    /// determine the return type in a way that isn't directly expressible in the type system.
    fn evaluate_known_cases(
        &mut self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        call_arguments: &CallArguments<'_, 'db>,
        dataclass_field_specifiers: &[Type<'db>],
    ) {
        let to_bool = |ty: &Option<Type<'_>>, default| {
            ty.map_or(Some(default), |ty| match ty.as_literal_value_kind() {
                Some(LiteralValueTypeKind::Bool(value)) => Some(value),
                _ => None,
            })
        };

        // Each special case listed here should have a corresponding clause in `Type::bindings`.
        for binding in self.callables_mut() {
            let binding_type = binding.callable_type;
            for (overload_index, overload) in binding.matching_overloads_mut() {
                match binding_type {
                    Type::KnownBoundMethod(KnownBoundMethodType::FunctionTypeDunderGet(
                        function,
                    )) => {
                        if let [Some(instance), owner] = overload.parameter_types()
                            && let Some(result) = function.inner(db).function_like_dunder_get(
                                db,
                                env,
                                (!instance.is_none(db)).then_some(*instance),
                                *owner,
                            )
                        {
                            overload.set_return_type(result);
                        }
                    }

                    Type::WrapperDescriptor(WrapperDescriptorKind::FunctionTypeDunderGet) => {
                        if let [Some(function), Some(instance), owner] = overload.parameter_types()
                            && let Some(result) = function.function_like_dunder_get(
                                db,
                                env,
                                (!instance.is_none(db)).then_some(*instance),
                                *owner,
                            )
                        {
                            overload.set_return_type(result);
                        }
                    }

                    Type::WrapperDescriptor(WrapperDescriptorKind::PropertyDunderGet) => {
                        match overload.parameter_types() {
                            [
                                Some(property @ Type::PropertyInstance(_)),
                                Some(instance),
                                ..,
                            ] if instance.is_none(db) => {
                                overload.set_return_type(*property);
                            }

                            [
                                Some(Type::PropertyInstance(property)),
                                Some(Type::KnownInstance(KnownInstanceType::TypeAliasType(
                                    type_alias,
                                ))),
                                ..,
                            ] if property.getter(db).is_some_and(|getter| {
                                getter
                                    .as_function_literal()
                                    .is_some_and(|f| f.name(db) == "__name__")
                            }) =>
                            {
                                let name_type = match type_alias {
                                    TypeAliasType::PEP695(alias) => {
                                        Type::string_literal(db, alias.name(db))
                                    }
                                    TypeAliasType::ManualPEP695(alias) => {
                                        factory_name_literal(db, alias.definition(db))
                                            .map(|name| Type::string_literal(db, name.value(db)))
                                            .unwrap_or_else(|| KnownClass::Str.to_instance(db, env))
                                    }
                                };
                                overload.set_return_type(name_type);
                            }

                            [
                                Some(Type::PropertyInstance(property)),
                                Some(Type::KnownInstance(KnownInstanceType::TypeVar(typevar))),
                                ..,
                            ] => match property.getter(db).and_then(Type::as_function_literal) {
                                Some(getter) if getter.name(db) == "__name__" => {
                                    let name_type = match (typevar.kind(db), typevar.definition(db))
                                    {
                                        (
                                            TypeVarKind::LegacyTypeVar
                                            | TypeVarKind::LegacyParamSpec
                                            | TypeVarKind::LegacyTypeVarTuple,
                                            Some(definition),
                                        ) => factory_name_literal(db, definition)
                                            .map(|name| Type::string_literal(db, name.value(db)))
                                            .unwrap_or_else(|| {
                                                KnownClass::Str.to_instance(db, env)
                                            }),
                                        _ => Type::string_literal(db, typevar.name(db)),
                                    };
                                    overload.set_return_type(name_type);
                                }
                                Some(getter) if getter.name(db) == "__bound__" => {
                                    overload.set_return_type(
                                        typevar
                                            .upper_bound(db, env)
                                            .unwrap_or_else(|| Type::none(db, env)),
                                    );
                                }
                                Some(getter) if getter.name(db) == "__constraints__" => {
                                    overload.set_return_type(Type::heterogeneous_tuple(
                                        db,
                                        env,
                                        typevar.constraints(db, env).into_iter().flatten(),
                                    ));
                                }
                                Some(getter) if getter.name(db) == "__default__" => {
                                    overload.set_return_type(
                                        typevar.default_type(db, env).unwrap_or_else(|| {
                                            KnownClass::NoDefaultType.to_instance(db, env)
                                        }),
                                    );
                                }
                                _ => {}
                            },

                            [Some(Type::PropertyInstance(property)), Some(instance), ..] => {
                                if let Some(getter) = property.getter(db) {
                                    overload.check_property_getter(db, env, getter, *instance, 1);
                                } else {
                                    overload
                                        .errors
                                        .push(BindingError::PropertyHasNoGetter(*property));
                                    overload.set_return_type(Type::Never);
                                }
                            }

                            [
                                Some(property @ Type::NominalInstance(_)),
                                Some(instance),
                                ..,
                            ] if instance.is_none(db) => {
                                overload.set_return_type(*property);
                            }

                            _ => {}
                        }
                    }

                    Type::KnownBoundMethod(KnownBoundMethodType::PropertyDunderGet(property)) => {
                        match overload.parameter_types() {
                            [Some(instance), ..] if instance.is_none(db) => {
                                overload.set_return_type(Type::PropertyInstance(property));
                            }
                            [Some(instance), ..] => {
                                if let Some(getter) = property.getter(db) {
                                    overload.check_property_getter(db, env, getter, *instance, 0);
                                } else {
                                    overload.set_return_type(Type::Never);
                                    overload
                                        .errors
                                        .push(BindingError::PropertyHasNoGetter(property));
                                }
                            }
                            _ => {}
                        }
                    }

                    Type::WrapperDescriptor(WrapperDescriptorKind::PropertyDunderSet) => {
                        if let [
                            Some(Type::PropertyInstance(property)),
                            Some(instance),
                            Some(value),
                            ..,
                        ] = overload.parameter_types()
                        {
                            if let Some(setter) = property.setter(db) {
                                overload
                                    .check_property_setter(db, env, setter, *instance, *value, 1);
                            } else {
                                overload
                                    .errors
                                    .push(BindingError::PropertyHasNoSetter(*property));
                            }
                        }
                    }

                    Type::WrapperDescriptor(WrapperDescriptorKind::PropertyDunderDelete) => {
                        if let [Some(Type::PropertyInstance(property)), Some(instance), ..] =
                            overload.parameter_types()
                        {
                            if let Some(deleter) = property.deleter(db) {
                                if let Ok(return_ty) = deleter
                                    .try_call(db, env, &CallArguments::positional([*instance]))
                                    .map(|binding| binding.return_type(db, env))
                                {
                                    // `property.__delete__` returns `None` for ordinary deleters,
                                    // but preserving `Never` keeps non-returning deleters divergent.
                                    overload.set_return_type(if return_ty.is_never() {
                                        return_ty
                                    } else {
                                        Type::none(db, env)
                                    });
                                } else {
                                    overload.errors.push(BindingError::InternalCallError(
                                        "calling the deleter failed",
                                    ));
                                    overload.set_return_type(Type::unknown());
                                }
                            } else {
                                overload
                                    .errors
                                    .push(BindingError::PropertyHasNoDeleter(*property));
                            }
                        }
                    }

                    Type::KnownBoundMethod(KnownBoundMethodType::PropertyDunderSet(property)) => {
                        if let [Some(instance), Some(value), ..] = overload.parameter_types() {
                            if let Some(setter) = property.setter(db) {
                                overload
                                    .check_property_setter(db, env, setter, *instance, *value, 0);
                            } else {
                                overload
                                    .errors
                                    .push(BindingError::PropertyHasNoSetter(property));
                            }
                        }
                    }

                    Type::KnownBoundMethod(KnownBoundMethodType::PropertyDunderDelete(
                        property,
                    )) => {
                        if let [Some(instance), ..] = overload.parameter_types() {
                            if let Some(deleter) = property.deleter(db) {
                                if let Ok(return_ty) = deleter
                                    .try_call(db, env, &CallArguments::positional([*instance]))
                                    .map(|binding| binding.return_type(db, env))
                                {
                                    // `property.__delete__` returns `None` for ordinary deleters,
                                    // but preserving `Never` keeps non-returning deleters divergent.
                                    overload.set_return_type(if return_ty.is_never() {
                                        return_ty
                                    } else {
                                        Type::none(db, env)
                                    });
                                } else {
                                    overload.errors.push(BindingError::InternalCallError(
                                        "calling the deleter failed",
                                    ));
                                    overload.set_return_type(Type::unknown());
                                }
                            } else {
                                overload
                                    .errors
                                    .push(BindingError::PropertyHasNoDeleter(property));
                            }
                        }
                    }

                    Type::KnownBoundMethod(KnownBoundMethodType::StrStartswith(literal)) => {
                        if let [Some(first), None, None] = overload.parameter_types()
                            && let Some(prefix) = first.as_string_literal()
                        {
                            overload.set_return_type(Type::bool_literal(
                                literal.value(db).starts_with(prefix.value(db)),
                            ));
                        }
                    }

                    Type::DataclassTransformer(params) => {
                        if let [Some(Type::FunctionLiteral(function))] = overload.parameter_types()
                        {
                            overload.set_return_type(Type::FunctionLiteral(
                                function.with_dataclass_transformer_params(db, params),
                            ));
                        }
                    }

                    Type::DataclassDecorator(params) => match overload.parameter_types() {
                        [Some(Type::ClassLiteral(class_literal))] => {
                            if let Some(target) = invalid_dataclass_target(db, class_literal) {
                                overload
                                    .errors
                                    .push(BindingError::InvalidDataclassApplication(target));
                            } else {
                                overload.set_return_type(Type::from(
                                    class_literal.with_dataclass_params(db, Some(params)),
                                ));
                            }
                        }
                        [Some(Type::GenericAlias(generic_alias))] => {
                            let new_origin = generic_alias
                                .origin(db)
                                .with_dataclass_params(db, Some(params));
                            overload.set_return_type(Type::GenericAlias(GenericAlias::new(
                                db,
                                new_origin,
                                generic_alias.specialization(db),
                            )));
                        }
                        _ => {}
                    },

                    Type::BoundMethod(bound_method)
                        if let Type::PropertyInstance(property) =
                            bound_method.self_instance(db)
                            && let Some(function) = bound_method.function(db)
                            && is_property_method(db, env, function) =>
                    {
                        match function.name(db).as_str() {
                            "setter" => {
                                if let [Some(_), Some(setter)] = overload.parameter_types() {
                                    overload.set_return_type(Type::PropertyInstance(
                                        property.with_accessors(
                                            db,
                                            property.getter(db),
                                            Some(*setter),
                                            property.deleter(db),
                                        ),
                                    ));
                                }
                            }
                            "getter" => {
                                if let [Some(_), Some(getter)] = overload.parameter_types() {
                                    overload.set_return_type(Type::PropertyInstance(
                                        property.with_accessors(
                                            db,
                                            Some(*getter),
                                            property.setter(db),
                                            property.deleter(db),
                                        ),
                                    ));
                                }
                            }
                            "deleter" => {
                                if let [Some(_), Some(deleter)] = overload.parameter_types() {
                                    overload.set_return_type(Type::PropertyInstance(
                                        property.with_accessors(
                                            db,
                                            property.getter(db),
                                            property.setter(db),
                                            Some(*deleter),
                                        ),
                                    ));
                                }
                            }
                            _ => {
                                // Fall back to typeshed stubs for all other methods
                            }
                        }
                    }

                    function @ Type::FunctionLiteral(function_type)
                        if dataclass_field_specifiers.contains(&function) =>
                    {
                        // Helper to get the type of a keyword argument by name. We first try to get it from
                        // the parameter binding (for explicit parameters), and then fall back to checking the
                        // call site arguments (for field-specifier functions that use a `**kwargs` parameter,
                        // instead of specifying `init`, `default` etc. explicitly).
                        let get_argument_type = |name, fallback_to_default| -> Option<Type<'db>> {
                            if let Ok(ty) =
                                overload.parameter_type_by_name(db, name, fallback_to_default)
                            {
                                return ty;
                            }
                            call_arguments.iter().find_map(|argument| {
                                let arg = argument.kind();
                                let types = argument.source_types();
                                if matches!(arg, Argument::Keyword(arg_name) if arg_name == name) {
                                    types.get_default()
                                } else {
                                    None
                                }
                            })
                        };

                        let default = get_argument_type("default", false);
                        let has_default_value = get_argument_type("default_factory", false)
                            .is_some()
                            || get_argument_type("factory", false).is_some()
                            || default.is_some_and(|default| {
                                pydantic::field_provides_default(db, function_type, default)
                            });

                        let init = get_argument_type("init", true);
                        let kw_only = get_argument_type("kw_only", true);
                        let alias = get_argument_type("alias", true);
                        let validation_alias = get_argument_type("validation_alias", true);
                        let converter = get_argument_type("converter", true);
                        // `Field(strict=None)` inherits the model-global strictness configuration,
                        // so treat it like an unspecified field-level value.
                        let strict = get_argument_type("strict", false).map_or(
                            ConfigBoolean::Unspecified,
                            |strict| {
                                if strict.is_none(db) {
                                    ConfigBoolean::Unspecified
                                } else {
                                    ConfigBoolean::from_type(strict)
                                }
                            },
                        );
                        // Unlike `strict=None`, `Field(frozen=None)` is an explicit value that
                        // leaves the field mutable and overrides an earlier `frozen=True`.
                        let frozen = get_argument_type("frozen", false).map_or(
                            ConfigBoolean::Unspecified,
                            |frozen| {
                                if frozen.is_none(db) {
                                    ConfigBoolean::Disabled
                                } else {
                                    ConfigBoolean::from_type(frozen)
                                }
                            },
                        );

                        // `dataclasses.field` and field-specifier functions of commonly used
                        // libraries like `pydantic`, `attrs`, and `SQLAlchemy` all return
                        // the default type for the field (or `Any`) instead of an actual `Field`
                        // instance, even if this is not what happens at runtime (see also below).
                        // We still make use of this fact and pretend that all field specifiers
                        // return the type of the default value:
                        let default_ty = if has_default_value {
                            Some(overload.return_ty)
                        } else {
                            None
                        };

                        let init = init
                            .map(|init| !init.bool(db, env).is_always_false())
                            .unwrap_or(true);

                        // Only the standard-library field specifier requires Python 3.10 for
                        // `kw_only`; third-party field specifiers can support it earlier.
                        let kw_only = if env.python_version(db) >= PythonVersion::PY310
                            || !function_type.is_known(db, KnownFunction::Field)
                        {
                            match kw_only.and_then(Type::as_literal_value_kind) {
                                // We are more conservative here when turning the type for `kw_only`
                                // into a bool, because a field specifier in a stub might use
                                // `kw_only: bool = ...` and the truthiness of `...` is always true.
                                // This is different from `init` above because may need to fall back
                                // to `kw_only_default`, whereas `init_default` does not exist.
                                Some(LiteralValueTypeKind::Bool(yes)) => Some(yes),
                                _ => None,
                            }
                        } else {
                            None
                        };

                        // A Pydantic validation alias takes precedence over the ordinary alias for
                        // constructor input. `FieldInstance::alias` only models the constructor
                        // parameter name, so the ordinary alias does not need to be retained here.
                        let alias = validation_alias
                            .and_then(Type::as_string_literal)
                            .or_else(|| alias.and_then(Type::as_string_literal))
                            .map(|literal| Box::from(literal.value(db)));

                        // Extract the first positional parameter type and the return type from the
                        // converter callable. The input type determines the "input type" for this
                        // field in the `__init__` signature and when assigning to this field on
                        // instances (`my_model.field = …`). The output type is used to validate
                        // that the converter's return type is assignable to the field's declared type.
                        let converter = converter.and_then(|converter_ty| {
                            let mut input_types = UnionBuilder::new(db, env);
                            let mut output_types = UnionBuilder::new(db, env);
                            let mut found_any = false;
                            let bindings = converter_ty.bindings(db, env);
                            // Note: `iter_callable_items` collapses the union/intersection
                            // structure. In principle, if the converter is a union of callables,
                            // we should only accept the intersection of all first parameter
                            // types for the input type. This seems unlikely to be a real world
                            // use case, so we currently don't have any special handling for this.
                            for item in bindings.iter_callable_items() {
                                let binding = item.callable();
                                // The index of the "actual" first parameters depends on whether or not there
                                // is a bound `self` parameter in the converter callable.
                                let first_index = usize::from(binding.bound_type.is_some());
                                // TODO: for generic converters, we currently use the default
                                // specialization so as not to produce any false-positives on
                                // the field declarations. Ideally, we would treat the type
                                // variables as inferable and use the declared field type as
                                // type context to solve them, but no other type checker seems
                                // to support this at the moment, and `converter` is not a
                                // widely used feature anyway.
                                let class_default_specialization = item
                                    .as_constructor()
                                    .map(ConstructorBinding::constructed_instance_type)
                                    .and_then(|ty| ty.class_specialization(db, env))
                                    .map(|(_, specialization)| {
                                        specialization
                                            .generic_context(db)
                                            .default_specialization(db, None)
                                    });
                                for overload in binding {
                                    let params = overload.signature.parameters();
                                    let mut return_ty = overload.return_ty;

                                    let default_specialization = class_default_specialization
                                        .or_else(|| {
                                            overload.signature.generic_context.map(
                                                |generic_context| {
                                                    generic_context.default_specialization(db, None)
                                                },
                                            )
                                        });

                                    if let Some(first_param) = params.get_positional(first_index) {
                                        let mut input_ty = first_param.annotated_type();
                                        if let Some(specialization) = default_specialization {
                                            input_ty =
                                                input_ty.apply_specialization(db, specialization);
                                        }
                                        input_types = input_types.add(input_ty);
                                        if let Some(specialization) = default_specialization {
                                            return_ty =
                                                return_ty.apply_specialization(db, specialization);
                                        }
                                        output_types = output_types.add(return_ty);
                                        found_any = true;
                                    } else if let Some((_, variadic)) = params.variadic() {
                                        let mut input_ty = variadic.annotated_type();
                                        if let Some(specialization) = default_specialization {
                                            input_ty =
                                                input_ty.apply_specialization(db, specialization);
                                            return_ty =
                                                return_ty.apply_specialization(db, specialization);
                                        }
                                        input_types = input_types.add(input_ty);
                                        output_types = output_types.add(return_ty);
                                        found_any = true;
                                    } else if params.is_gradual() {
                                        input_types = input_types.add(Type::unknown());
                                        if let Some(specialization) = default_specialization {
                                            return_ty =
                                                return_ty.apply_specialization(db, specialization);
                                        }
                                        output_types = output_types.add(return_ty);
                                        found_any = true;
                                    }
                                }
                            }
                            found_any.then(|| (input_types.build(), output_types.build()))
                        });

                        let field_instance_kind = attrs::field_instance_kind(db, function_type);

                        // `typeshed` pretends that `dataclasses.field()` returns the type of the
                        // default value directly. At runtime, however, this function returns an
                        // instance of `dataclasses.Field`. We also model it this way and return
                        // a known-instance type with information about the field. The drawback
                        // of this approach is that we need to pretend that instances of `Field`
                        // are assignable to `T` if the default type of the field is assignable
                        // to `T`. Otherwise, we would error on `name: str = field(default="")`.
                        overload.set_return_type(Type::KnownInstance(KnownInstanceType::Field(
                            FieldInstance::new(
                                db,
                                field_instance_kind,
                                default_ty,
                                init,
                                kw_only,
                                alias,
                                converter,
                                strict,
                                frozen,
                            ),
                        )));
                    }

                    Type::FunctionLiteral(function_type) => match function_type.known(db) {
                        Some(KnownFunction::IsEquivalentTo) => {
                            if let [Some(ty_a), Some(ty_b)] = overload.parameter_types() {
                                let ty_a = ty_a.project_type_form(db, env);
                                let ty_b = ty_b.project_type_form(db, env);
                                let constraints = ConstraintSetBuilder::new();
                                let result = constraints.into_owned(|constraints| {
                                    ty_a.when_equivalent_to(db, env, ty_b, constraints)
                                });
                                let tracked = InternedConstraintSet::new(db, result);
                                overload.set_return_type(Type::KnownInstance(
                                    KnownInstanceType::ConstraintSet(tracked),
                                ));
                            }
                        }

                        Some(
                            known @ (KnownFunction::IsSubtypeOf
                            | KnownFunction::IsConstraintSetSubtypeOf),
                        ) => {
                            if let [Some(ty_a), Some(ty_b)] = overload.parameter_types() {
                                let ty_a = ty_a.project_type_form(db, env);
                                let ty_b = ty_b.project_type_form(db, env);
                                let constraints = ConstraintSetBuilder::new();
                                let result = constraints.into_owned(|constraints| {
                                    if known == KnownFunction::IsConstraintSetSubtypeOf {
                                        ty_a.when_constraint_set_subtype_of(
                                            db,
                                            env,
                                            ty_b,
                                            constraints,
                                            TypeVarSet::All,
                                        )
                                    } else {
                                        ty_a.when_subtype_of(
                                            db,
                                            env,
                                            ty_b,
                                            constraints,
                                            TypeVarSet::None,
                                        )
                                    }
                                });
                                let tracked = InternedConstraintSet::new(db, result);
                                overload.set_return_type(Type::KnownInstance(
                                    KnownInstanceType::ConstraintSet(tracked),
                                ));
                            }
                        }

                        Some(KnownFunction::IsAssignableTo) => {
                            if let [Some(ty_a), Some(ty_b)] = overload.parameter_types() {
                                let ty_a = ty_a.project_type_form(db, env);
                                let ty_b = ty_b.project_type_form(db, env);
                                let constraints = ConstraintSetBuilder::new();
                                let result = constraints.into_owned(|constraints| {
                                    ty_a.when_assignable_to(
                                        db,
                                        env,
                                        ty_b,
                                        constraints,
                                        TypeVarSet::None,
                                    )
                                });
                                let tracked = InternedConstraintSet::new(db, result);
                                overload.set_return_type(Type::KnownInstance(
                                    KnownInstanceType::ConstraintSet(tracked),
                                ));
                            }
                        }

                        Some(KnownFunction::IsConstraintSetAssignableTo) => {
                            if let [Some(ty_a), Some(ty_b)] = overload.parameter_types() {
                                let ty_a = ty_a.project_type_form(db, env);
                                let ty_b = ty_b.project_type_form(db, env);
                                let constraints = ConstraintSetBuilder::new();
                                let result = constraints.into_owned(|constraints| {
                                    ty_a.when_constraint_set_assignable_to(
                                        db,
                                        env,
                                        ty_b,
                                        constraints,
                                        TypeVarSet::All,
                                    )
                                });
                                let tracked = InternedConstraintSet::new(db, result);
                                overload.set_return_type(Type::KnownInstance(
                                    KnownInstanceType::ConstraintSet(tracked),
                                ));
                            }
                        }

                        Some(KnownFunction::IsDisjointFrom) => {
                            if let [Some(ty_a), Some(ty_b)] = overload.parameter_types() {
                                let ty_a = ty_a.project_type_form(db, env);
                                let ty_b = ty_b.project_type_form(db, env);
                                let constraints = ConstraintSetBuilder::new();
                                let result = constraints.into_owned(|constraints| {
                                    ty_a.when_disjoint_from(
                                        db,
                                        env,
                                        ty_b,
                                        constraints,
                                        TypeVarSet::None,
                                    )
                                });
                                let tracked = InternedConstraintSet::new(db, result);
                                overload.set_return_type(Type::KnownInstance(
                                    KnownInstanceType::ConstraintSet(tracked),
                                ));
                            }
                        }

                        Some(KnownFunction::IsSingleton) => {
                            if let [Some(ty)] = overload.parameter_types() {
                                overload.set_return_type(Type::bool_literal(
                                    ty.project_type_form(db, env).is_singleton(db, env),
                                ));
                            }
                        }

                        Some(KnownFunction::GenericContext) => {
                            if let [Some(ty)] = overload.parameter_types() {
                                let wrap_generic_context = |generic_context| {
                                    Type::KnownInstance(KnownInstanceType::GenericContext(
                                        generic_context,
                                    ))
                                };

                                let signature_generic_context =
                                    |signature: &CallableSignature<'db>| {
                                        UnionType::try_from_elements(
                                            db,
                                            env,
                                            signature.overloads.iter().map(|signature| {
                                                signature.generic_context.map(wrap_generic_context)
                                            }),
                                        )
                                    };

                                let generic_context_for_simple_type = |ty: Type<'db>| match ty {
                                    Type::ClassLiteral(class) => {
                                        class.generic_context(db).map(wrap_generic_context)
                                    }

                                    Type::FunctionLiteral(function) => {
                                        signature_generic_context(function.signature(db))
                                    }

                                    Type::BoundMethod(bound_method) => bound_method
                                        .unbound_signatures(db)
                                        .and_then(signature_generic_context),

                                    Type::Callable(callable) => {
                                        signature_generic_context(callable.signatures(db))
                                    }

                                    Type::KnownInstance(KnownInstanceType::TypeAliasType(
                                        alias,
                                    )) => alias.generic_context(db).map(wrap_generic_context),

                                    _ => None,
                                };

                                let generic_context = match ty {
                                    Type::Union(union_type) => UnionType::try_from_elements(
                                        db,
                                        env,
                                        union_type
                                            .elements(db)
                                            .iter()
                                            .map(|ty| generic_context_for_simple_type(*ty)),
                                    ),
                                    _ => generic_context_for_simple_type(*ty),
                                };

                                overload.set_return_type(
                                    generic_context.unwrap_or_else(|| Type::none(db, env)),
                                );
                            }
                        }

                        Some(
                            into_callable @ (KnownFunction::IntoCallable
                            | KnownFunction::IntoRegularCallable),
                        ) => {
                            let [Some(ty)] = overload.parameter_types() else {
                                continue;
                            };
                            let Some(callables) =
                                ty.try_upcast_to_callable(db, env).map(|callables| {
                                    if into_callable == KnownFunction::IntoRegularCallable {
                                        callables.map(|callable| callable.into_regular(db))
                                    } else {
                                        callables
                                    }
                                })
                            else {
                                continue;
                            };
                            overload.set_return_type(callables.to_type(db, env));
                        }

                        Some(KnownFunction::DunderAllNames) => {
                            if let [Some(ty)] = overload.parameter_types() {
                                overload.set_return_type(match ty {
                                    Type::ModuleLiteral(module_literal) => {
                                        let all_names = module_literal
                                            .module(db)
                                            .file(db)
                                            .map(|file| ProgramFile::new(db, file, env.program(db)))
                                            .map_or_default(|file| dunder_all_names(db, file));
                                        match all_names {
                                            Some(names) => {
                                                let mut names = names.iter().collect::<Vec<_>>();
                                                names.sort();
                                                Type::heterogeneous_tuple(
                                                    db,
                                                    env,
                                                    names.iter().map(|name| {
                                                        Type::string_literal(db, *name)
                                                    }),
                                                )
                                            }
                                            None => Type::none(db, env),
                                        }
                                    }
                                    _ => Type::none(db, env),
                                });
                            }
                        }

                        Some(KnownFunction::EnumMembers) => {
                            if let [Some(ty)] = overload.parameter_types() {
                                let return_ty = match ty {
                                    Type::ClassLiteral(class) => {
                                        if let Some(metadata) = enums::enum_metadata(db, *class)
                                            && metadata.aliases_are_known
                                        {
                                            Type::heterogeneous_tuple(
                                                db,
                                                env,
                                                metadata
                                                    .members
                                                    .keys()
                                                    .map(|member| Type::string_literal(db, member)),
                                            )
                                        } else {
                                            Type::unknown()
                                        }
                                    }
                                    _ => Type::unknown(),
                                };

                                overload.set_return_type(return_ty);
                            }
                        }

                        Some(KnownFunction::AllMembers) => {
                            if let [Some(ty)] = overload.parameter_types() {
                                overload.set_return_type(Type::heterogeneous_tuple(
                                    db,
                                    env,
                                    list_members::all_members(db, env, *ty)
                                        .into_iter()
                                        .sorted()
                                        .map(|member| Type::string_literal(db, &member.name)),
                                ));
                            }
                        }

                        Some(KnownFunction::Len) => {
                            if let [Some(first_arg)] = overload.parameter_types()
                                && let Some(len_ty) = first_arg.len(db, env)
                            {
                                overload.set_return_type(len_ty);
                            }
                        }

                        Some(KnownFunction::Repr) => {
                            if let [Some(first_arg)] = overload.parameter_types() {
                                overload.set_return_type(first_arg.repr(db, env));
                            }
                        }

                        Some(KnownFunction::Cast) => {
                            if let [Some(casted_ty), Some(_)] = overload.parameter_types() {
                                overload.set_return_type(casted_ty.project_type_form(db, env));
                            }
                        }

                        Some(KnownFunction::IsProtocol) => {
                            if let [Some(ty)] = overload.parameter_types() {
                                // We evaluate this to `Literal[True]` only if the runtime function `typing.is_protocol`
                                // would return `True` for the given type. Internally we consider `SupportsAbs[int]` to
                                // be a "(specialised) protocol class", but `typing.is_protocol(SupportsAbs[int])` returns
                                // `False` at runtime, so we do not set the return type to `Literal[True]` in this case.
                                overload.set_return_type(Type::bool_literal(
                                    ty.as_class_literal()
                                        .is_some_and(|class| class.is_protocol(db)),
                                ));
                            }
                        }

                        Some(KnownFunction::GetProtocolMembers) => {
                            // Similarly to `is_protocol`, we only evaluate to this a frozenset of literal strings if a
                            // class-literal is passed in, not if a generic alias is passed in, to emulate the behaviour
                            // of `typing.get_protocol_members` at runtime.
                            if let [Some(Type::ClassLiteral(class))] = overload.parameter_types()
                                && let Some(protocol_class) = class.into_protocol_class(db)
                            {
                                let member_names = protocol_class
                                    .interface(db)
                                    .members(db)
                                    .map(|member| Type::string_literal(db, member.name()));
                                let specialization =
                                    UnionType::from_elements(db, env, member_names);
                                overload.set_return_type(
                                    KnownClass::FrozenSet.to_specialized_instance(
                                        db,
                                        env,
                                        &[specialization],
                                    ),
                                );
                            }
                        }

                        Some(KnownFunction::GetAttr) => {
                            if let [Some(object), Some(name), default @ ..] =
                                overload.parameter_types()
                                && let Some(return_type) = getattr_return_type(
                                    db,
                                    env,
                                    *object,
                                    *name,
                                    default.first().copied().flatten(),
                                    overload.return_type(),
                                )
                            {
                                overload.set_return_type(return_type);
                            }
                        }

                        Some(KnownFunction::GetattrStatic) => {
                            let [Some(instance_ty), Some(attr_name), default] =
                                overload.parameter_types()
                            else {
                                continue;
                            };

                            let Some(attr_name) = attr_name.as_string_literal() else {
                                continue;
                            };

                            let default = if let Some(default) = default {
                                *default
                            } else {
                                Type::Never
                            };

                            let union_with_default =
                                |ty| UnionType::from_two_elements(db, env, ty, default);

                            // TODO: we could emit a diagnostic here (if default is not set)
                            overload.set_return_type(
                                match instance_ty.static_member(db, env, attr_name.value(db)) {
                                    Place::Defined(DefinedPlace {
                                        ty,
                                        definedness: Definedness::AlwaysDefined,
                                        ..
                                    }) => {
                                        if ty.is_dynamic() {
                                            // Here, we attempt to model the fact that an attribute lookup on
                                            // a dynamic type could fail

                                            union_with_default(ty)
                                        } else {
                                            ty
                                        }
                                    }
                                    Place::Defined(DefinedPlace {
                                        ty,
                                        definedness: Definedness::PossiblyUndefined,
                                        ..
                                    }) => union_with_default(ty),
                                    Place::Undefined => default,
                                },
                            );
                        }

                        Some(KnownFunction::Dataclass) => {
                            let parameter_types = overload.parameter_types();
                            let (cls_argument, dataclass_parameter_types) = overload
                                .signature
                                .parameters()
                                .positional_only_by_name("cls")
                                .map(|(index, _)| {
                                    (parameter_types[index], &parameter_types[index + 1..])
                                })
                                .unwrap_or((None, parameter_types));

                            if let [
                                init,
                                repr,
                                eq,
                                order,
                                unsafe_hash,
                                frozen,
                                versioned_parameters @ ..,
                            ] = dataclass_parameter_types
                            {
                                let mut flags = DataclassFlags::empty();
                                let invalid_order = to_bool(order, false) == Some(true)
                                    && to_bool(eq, true) == Some(false);
                                let mut invalid_weakref_slot = false;

                                // TODO: Emit a diagnostic if a dataclass flag is not statically
                                // known.
                                if to_bool(init, true).unwrap_or(true) {
                                    flags |= DataclassFlags::INIT;
                                }
                                if to_bool(repr, true).unwrap_or(true) {
                                    flags |= DataclassFlags::REPR;
                                }
                                if to_bool(eq, true).unwrap_or(true) {
                                    flags |= DataclassFlags::EQ;
                                }
                                if to_bool(order, false).unwrap_or(false) {
                                    flags |= DataclassFlags::ORDER;
                                }
                                if to_bool(unsafe_hash, false).unwrap_or(false) {
                                    flags |= DataclassFlags::UNSAFE_HASH;
                                }
                                if to_bool(frozen, false).unwrap_or(false) {
                                    flags |= DataclassFlags::FROZEN;
                                }
                                match versioned_parameters {
                                    // Python < 3.10.
                                    [] => {}
                                    // Python 3.10.
                                    [match_args, kw_only, slots] => {
                                        if to_bool(match_args, true).unwrap_or(true) {
                                            flags |= DataclassFlags::MATCH_ARGS;
                                        }
                                        if to_bool(kw_only, false).unwrap_or(false) {
                                            flags |= DataclassFlags::KW_ONLY;
                                        }
                                        if to_bool(slots, false).unwrap_or(false) {
                                            flags |= DataclassFlags::SLOTS;
                                        }
                                    }
                                    // Python >= 3.11.
                                    [match_args, kw_only, slots, weakref_slot] => {
                                        if to_bool(match_args, true).unwrap_or(true) {
                                            flags |= DataclassFlags::MATCH_ARGS;
                                        }
                                        if to_bool(kw_only, false).unwrap_or(false) {
                                            flags |= DataclassFlags::KW_ONLY;
                                        }
                                        if to_bool(slots, false).unwrap_or(false) {
                                            flags |= DataclassFlags::SLOTS;
                                        }
                                        if to_bool(weakref_slot, false).unwrap_or(false) {
                                            flags |= DataclassFlags::WEAKREF_SLOT;
                                        }
                                        if to_bool(weakref_slot, false) == Some(true)
                                            && to_bool(slots, false) == Some(false)
                                        {
                                            invalid_weakref_slot = true;
                                        }
                                    }
                                    _ => {}
                                }

                                let params = DataclassParams::from_flags(db, env, flags);

                                if cls_argument.is_none_or(|cls_ty| cls_ty.is_none(db)) {
                                    overload.set_return_type(Type::DataclassDecorator(params));
                                }

                                if invalid_order {
                                    overload.errors.push(BindingError::InvalidDataclassArgument(
                                        InvalidDataclassArgument::OrderRequiresEq,
                                    ));
                                }
                                if invalid_weakref_slot {
                                    overload.errors.push(BindingError::InvalidDataclassArgument(
                                        InvalidDataclassArgument::WeakrefSlotRequiresSlots,
                                    ));
                                }

                                // `dataclass` being used as a non-decorator (i.e., `dataclass(SomeClass)`).
                                if let Some(Type::ClassLiteral(class_literal)) =
                                    cls_argument.as_ref()
                                {
                                    if let Some(target) =
                                        invalid_dataclass_target(db, class_literal)
                                    {
                                        overload.errors.push(
                                            BindingError::InvalidDataclassApplication(target),
                                        );
                                    } else {
                                        overload.set_return_type(Type::from(
                                            class_literal.with_dataclass_params(db, Some(params)),
                                        ));
                                    }
                                }
                            }
                        }

                        Some(KnownFunction::DataclassTransform) => {
                            // Use named parameter lookup to handle custom
                            // `__dataclass_transform__` functions that follow older versions
                            // of the spec.
                            let mut flags = DataclassTransformerFlags::empty();

                            let eq_default = overload
                                .parameter_type_by_name(db, "eq_default", false)
                                .ok()
                                .flatten();
                            let order_default = overload
                                .parameter_type_by_name(db, "order_default", false)
                                .ok()
                                .flatten();
                            let kw_only_default = overload
                                .parameter_type_by_name(db, "kw_only_default", false)
                                .ok()
                                .flatten();
                            let frozen_default = overload
                                .parameter_type_by_name(db, "frozen_default", false)
                                .ok()
                                .flatten();
                            let slots_default = overload
                                .parameter_type_by_name(db, "slots_default", false)
                                .ok()
                                .flatten()
                                .or_else(|| {
                                    // Older `__dataclass_transform__` signatures can accept
                                    // extensions through `**kwargs`.
                                    call_arguments.iter().find_map(|argument| {
                                        if let Argument::Keyword("slots_default") = argument.kind()
                                        {
                                            argument.source_type()
                                        } else {
                                            None
                                        }
                                    })
                                });

                            if to_bool(&eq_default, true).unwrap_or(true) {
                                flags |= DataclassTransformerFlags::EQ_DEFAULT;
                            }
                            if to_bool(&order_default, false).unwrap_or(false) {
                                flags |= DataclassTransformerFlags::ORDER_DEFAULT;
                            }
                            if to_bool(&kw_only_default, false).unwrap_or(false) {
                                flags |= DataclassTransformerFlags::KW_ONLY_DEFAULT;
                            }
                            if to_bool(&frozen_default, false).unwrap_or(false) {
                                flags |= DataclassTransformerFlags::FROZEN_DEFAULT;
                            }
                            if to_bool(&slots_default, false).unwrap_or(false) {
                                flags |= DataclassTransformerFlags::SLOTS_DEFAULT;
                            }

                            // Accept both `field_specifiers` (current name) and
                            // `field_descriptors` (legacy name).
                            let field_specifiers_param = overload
                                .parameter_type_by_name(db, "field_specifiers", false)
                                .ok()
                                .flatten()
                                .or_else(|| {
                                    overload
                                        .parameter_type_by_name(db, "field_descriptors", false)
                                        .ok()
                                        .flatten()
                                });

                            let field_specifiers: Box<[Type<'db>]> = field_specifiers_param
                                .map_or_default(|tuple_type| {
                                    tuple_type
                                        .exact_tuple_instance_spec(db)
                                        .iter()
                                        .flat_map(|tuple_spec| tuple_spec.fixed_elements())
                                        .copied()
                                        .collect::<Vec<_>>()
                                        .into_boxed_slice()
                                });

                            let params =
                                DataclassTransformerParams::new(db, flags, field_specifiers);

                            overload.set_return_type(Type::DataclassTransformer(params));
                        }

                        Some(KnownFunction::Unpack | KnownFunction::UnpackFrom) => {
                            let [Some(format), Some(_buffer), ..] = overload.parameter_types()
                            else {
                                continue;
                            };

                            let Some(format_literal) = format.as_string_literal() else {
                                continue;
                            };

                            let return_type =
                                parse_struct_format(db, env, format_literal.value(db))
                                    .map(|elements| Type::heterogeneous_tuple(db, env, elements))
                                    .unwrap_or_else(|| {
                                        Type::homogeneous_tuple(db, env, Type::unknown())
                                    });

                            overload.set_return_type(return_type);
                        }

                        _ => {
                            if let Some(dataclass_params) = function_type.dataclass_params(db) {
                                // If this function was called with a keyword argument like
                                // `order=False`, we extract the argument type and overwrite
                                // the corresponding flag in `dataclass_params`.
                                let mut flags = dataclass_params.flags(db);

                                for (param, flag) in DATACLASS_FLAGS {
                                    if let Some(ty) = call_arguments.iter().find_map(|argument| {
                                        let arg = argument.kind();
                                        let arg_types = argument.source_types();
                                        if let Argument::Keyword(arg_name) = arg
                                            && *arg_name == **param
                                        {
                                            arg_types.get_default()
                                        } else {
                                            None
                                        }
                                    }) && let Some(LiteralValueTypeKind::Bool(value)) =
                                        ty.as_literal_value_kind()
                                    {
                                        flags.set(*flag, value);
                                    }
                                }

                                let dataclass_params = DataclassParams::new(
                                    db,
                                    flags,
                                    dataclass_params.field_specifiers(db),
                                );

                                // The dataclass_transform spec doesn't clarify how to tell whether
                                // a decorated function is a decorator or a decorator factory. We
                                // use heuristics based on the number and type of positional arguments:
                                //
                                // - Zero positional arguments: assume it's a decorator factory.
                                // - More than one positional argument: assume it's a decorator factory.
                                // - Exactly one positional argument that's a class: ambiguous, so check
                                //   the return type to disambiguate (class-like means decorate directly).
                                let mut positional_args = overload
                                    .signature
                                    .parameters()
                                    .iter()
                                    .zip(overload.parameter_types())
                                    .filter(|(param, ty)| ty.is_some() && !param.is_keyword_only())
                                    .map(|(_, ty)| ty);

                                let first_positional = positional_args.next();
                                let has_more = positional_args.next().is_some();

                                // Only attempt direct decoration if exactly one positional argument.
                                if !has_more {
                                    // Helper to check if return type is class-like.
                                    let returns_class = || {
                                        matches!(
                                            overload.return_type(),
                                            Type::ClassLiteral(_)
                                                | Type::GenericAlias(_)
                                                | Type::SubclassOf(_)
                                        )
                                    };

                                    match first_positional {
                                        Some(Some(Type::ClassLiteral(class_literal)))
                                            if returns_class() =>
                                        {
                                            overload.set_return_type(Type::from(
                                                class_literal.with_dataclass_params(
                                                    db,
                                                    Some(dataclass_params),
                                                ),
                                            ));
                                            continue;
                                        }
                                        Some(Some(Type::GenericAlias(generic_alias)))
                                            if returns_class() =>
                                        {
                                            let new_origin = generic_alias
                                                .origin(db)
                                                .with_dataclass_params(db, Some(dataclass_params));
                                            overload.set_return_type(Type::GenericAlias(
                                                GenericAlias::new(
                                                    db,
                                                    new_origin,
                                                    generic_alias.specialization(db),
                                                ),
                                            ));
                                            continue;
                                        }
                                        _ => {}
                                    }
                                }

                                // Zero or more than one positional argument, or the argument is
                                // not a class: assume it's a decorator factory.
                                overload
                                    .set_return_type(Type::DataclassDecorator(dataclass_params));
                            }
                        }
                    },

                    Type::KnownBoundMethod(KnownBoundMethodType::ConstraintSetLowerBound) => {
                        let [Some(lower), Some(typevar)] = overload.parameter_types() else {
                            return;
                        };
                        let typevar = typevar.project_type_form(db, env);
                        let Type::TypeVar(typevar) = typevar else {
                            return;
                        };
                        let constraints = ConstraintSetBuilder::new();
                        let result = constraints.into_owned(|constraints| {
                            let Some(lower) = normalize_constraint_bound(db, env, typevar, *lower)
                            else {
                                return ConstraintSet::never(constraints.builder);
                            };
                            ConstraintSet::constrain_typevar_lower_bound(
                                db,
                                env,
                                constraints,
                                ConstraintProvenance::INFERRED,
                                TypeVarSet::All,
                                typevar,
                                lower,
                            )
                        });
                        let tracked = InternedConstraintSet::new(db, result);
                        overload.set_return_type(Type::KnownInstance(
                            KnownInstanceType::ConstraintSet(tracked),
                        ));
                    }

                    Type::KnownBoundMethod(KnownBoundMethodType::ConstraintSetUpperBound) => {
                        let [Some(typevar), Some(upper)] = overload.parameter_types() else {
                            return;
                        };
                        let typevar = typevar.project_type_form(db, env);
                        let Type::TypeVar(typevar) = typevar else {
                            return;
                        };
                        let constraints = ConstraintSetBuilder::new();
                        let result = constraints.into_owned(|constraints| {
                            let Some(upper) = normalize_constraint_bound(db, env, typevar, *upper)
                            else {
                                return ConstraintSet::never(constraints.builder);
                            };
                            ConstraintSet::constrain_typevar_upper_bound(
                                db,
                                env,
                                constraints,
                                ConstraintProvenance::INFERRED,
                                TypeVarSet::All,
                                typevar,
                                upper,
                            )
                        });
                        let tracked = InternedConstraintSet::new(db, result);
                        overload.set_return_type(Type::KnownInstance(
                            KnownInstanceType::ConstraintSet(tracked),
                        ));
                    }

                    Type::KnownBoundMethod(KnownBoundMethodType::ConstraintSetEquality) => {
                        let [Some(typevar), Some(value)] = overload.parameter_types() else {
                            return;
                        };
                        let typevar = typevar.project_type_form(db, env);
                        let Type::TypeVar(typevar) = typevar else {
                            return;
                        };
                        let constraints = ConstraintSetBuilder::new();
                        let result = constraints.into_owned(|constraints| {
                            let Some(value) = normalize_constraint_bound(db, env, typevar, *value)
                            else {
                                return ConstraintSet::never(constraints.builder);
                            };
                            ConstraintSet::constrain_typevar_equivalence_bound(
                                db,
                                env,
                                constraints,
                                ConstraintProvenance::INFERRED,
                                TypeVarSet::All,
                                typevar,
                                value,
                            )
                        });
                        let tracked = InternedConstraintSet::new(db, result);
                        overload.set_return_type(Type::KnownInstance(
                            KnownInstanceType::ConstraintSet(tracked),
                        ));
                    }

                    Type::KnownBoundMethod(KnownBoundMethodType::ConstraintSetRange) => {
                        let [Some(lower), Some(typevar), Some(upper)] = overload.parameter_types()
                        else {
                            return;
                        };
                        let typevar = typevar.project_type_form(db, env);
                        let Type::TypeVar(typevar) = typevar else {
                            return;
                        };
                        let constraints = ConstraintSetBuilder::new();
                        let result = constraints.into_owned(|constraints| {
                            let (Some(lower), Some(upper)) = (
                                normalize_constraint_bound(db, env, typevar, *lower),
                                normalize_constraint_bound(db, env, typevar, *upper),
                            ) else {
                                return ConstraintSet::never(constraints.builder);
                            };
                            ConstraintSet::constrain_typevar(
                                db,
                                env,
                                constraints,
                                ConstraintProvenance::INFERRED,
                                TypeVarSet::All,
                                typevar,
                                lower,
                                upper,
                            )
                        });
                        let tracked = InternedConstraintSet::new(db, result);
                        overload.set_return_type(Type::KnownInstance(
                            KnownInstanceType::ConstraintSet(tracked),
                        ));
                    }

                    Type::KnownBoundMethod(KnownBoundMethodType::ConstraintSetAlways) => {
                        if !overload.parameter_types().is_empty() {
                            return;
                        }
                        let tracked = InternedConstraintSet::new(db, OwnedConstraintSet::always());
                        overload.set_return_type(Type::KnownInstance(
                            KnownInstanceType::ConstraintSet(tracked),
                        ));
                    }

                    Type::KnownBoundMethod(KnownBoundMethodType::ConstraintSetNever) => {
                        if !overload.parameter_types().is_empty() {
                            return;
                        }
                        let tracked = InternedConstraintSet::new(db, OwnedConstraintSet::default());
                        overload.set_return_type(Type::KnownInstance(
                            KnownInstanceType::ConstraintSet(tracked),
                        ));
                    }

                    Type::KnownBoundMethod(
                        KnownBoundMethodType::ConstraintSetImpliesSubtypeOf(tracked),
                    ) => {
                        let [Some(ty_a), Some(ty_b)] = overload.parameter_types() else {
                            continue;
                        };
                        let ty_a = ty_a.project_type_form(db, env);
                        let ty_b = ty_b.project_type_form(db, env);

                        let nonce_generator = TypeVarNonceGenerator::default();
                        let ty_a = freshen_generic_contexts_in_type(
                            db,
                            env,
                            ty_a,
                            generic_contexts_mentioned_in_type(db, env, ty_a),
                            &nonce_generator,
                        );
                        let ty_b = freshen_generic_contexts_in_type(
                            db,
                            env,
                            ty_b,
                            generic_contexts_mentioned_in_type(db, env, ty_b),
                            &nonce_generator,
                        );

                        let constraints = ConstraintSetBuilder::new();
                        let result = constraints.into_owned(|constraints| {
                            constraints
                                .load(db, env, tracked.constraints(db))
                                .implies_subtype_of(db, env, constraints, ty_a, ty_b)
                        });
                        let tracked = InternedConstraintSet::new(db, result);
                        overload.set_return_type(Type::KnownInstance(
                            KnownInstanceType::ConstraintSet(tracked),
                        ));
                    }

                    Type::KnownBoundMethod(KnownBoundMethodType::ConstraintSetSatisfies(
                        tracked,
                    )) => {
                        let [Some(other)] = overload.parameter_types() else {
                            continue;
                        };
                        let Type::KnownInstance(KnownInstanceType::ConstraintSet(other)) = other
                        else {
                            continue;
                        };

                        let constraints = ConstraintSetBuilder::new();
                        let result = constraints.into_owned(|constraints| {
                            let lhs = constraints.load(db, env, tracked.constraints(db));
                            let rhs = constraints.load(db, env, other.constraints(db));
                            lhs.implies(db, constraints, || rhs)
                        });
                        let tracked = InternedConstraintSet::new(db, result);
                        overload.set_return_type(Type::KnownInstance(
                            KnownInstanceType::ConstraintSet(tracked),
                        ));
                    }

                    Type::KnownBoundMethod(
                        method @ (KnownBoundMethodType::ConstraintSetExists(tracked)
                        | KnownBoundMethodType::ConstraintSetForAll(tracked)),
                    ) => {
                        let [Some(typevars)] = overload.parameter_types() else {
                            continue;
                        };
                        let Type::NominalInstance(instance) = typevars.project_type_form(db, env)
                        else {
                            continue;
                        };
                        let Some(typevars) = inferable_typevars_from_tuple(db, env, &instance)
                        else {
                            continue;
                        };

                        let constraints = ConstraintSetBuilder::new();
                        let result = constraints.into_owned(|constraints| {
                            let set = constraints.load(db, env, tracked.constraints(db));
                            if matches!(method, KnownBoundMethodType::ConstraintSetExists(_)) {
                                set.reduce_inferable(
                                    db,
                                    env,
                                    constraints,
                                    typevars,
                                    TypeVarSet::All,
                                )
                            } else {
                                set.for_all(db, env, constraints, typevars, TypeVarSet::All)
                            }
                        });
                        let tracked = InternedConstraintSet::new(db, result);
                        overload.set_return_type(Type::KnownInstance(
                            KnownInstanceType::ConstraintSet(tracked),
                        ));
                    }

                    Type::KnownBoundMethod(KnownBoundMethodType::ConstraintSetSolutionsFor(
                        tracked,
                    )) => {
                        let [Some(typevar), Some(inferable)] = overload.parameter_types() else {
                            continue;
                        };
                        let Type::TypeVar(typevar) = typevar.project_type_form(db, env) else {
                            continue;
                        };
                        let Some(inferable) =
                            overload.constraint_solver_scope(db, env, tracked, *inferable)
                        else {
                            continue;
                        };

                        let constraints = ConstraintSetBuilder::new();
                        let set = constraints
                            .unlimited()
                            .load(db, env, tracked.constraints(db));
                        let result = match set.solutions(db, env, inferable) {
                            Ok(Solutions::Constrained(paths)) => Type::heterogeneous_tuple(
                                db,
                                env,
                                paths.into_vec().into_iter().map(|path| {
                                    let path: Box<[_]> = path
                                        .solved_typevars
                                        .into_iter()
                                        .filter(|binding| binding.bound_typevar == typevar)
                                        .collect();
                                    Type::KnownInstance(KnownInstanceType::ConstraintSetSolution(
                                        InternedConstraintSetSolution::new(db, path),
                                    ))
                                }),
                            ),
                            Ok(Solutions::Unsatisfiable(_)) => Type::none(db, env),
                            Ok(Solutions::Unconstrained) => Type::empty_tuple(db, env),
                            Err(_) => Type::unknown(),
                        };
                        overload.set_return_type(result);
                    }

                    Type::KnownBoundMethod(
                        method @ (KnownBoundMethodType::ConstraintSetIsAlwaysSatisfied(tracked)
                        | KnownBoundMethodType::ConstraintSetIsNeverSatisfied(tracked)),
                    ) => {
                        let [Some(inferable)] = overload.parameter_types() else {
                            continue;
                        };
                        let Some(inferable) =
                            overload.constraint_solver_scope(db, env, tracked, *inferable)
                        else {
                            continue;
                        };

                        let result = tracked.constraints(db).query(|_builder, set| {
                            if matches!(
                                method,
                                KnownBoundMethodType::ConstraintSetIsAlwaysSatisfied(_)
                            ) {
                                set.is_always_satisfied_bounded(db, env, inferable)
                            } else {
                                set.is_never_satisfied_bounded(db, env, inferable)
                            }
                        });
                        overload.set_return_type(result.map_or_else(
                            || KnownClass::Bool.to_instance(db, env),
                            Type::bool_literal,
                        ));
                    }

                    Type::KnownBoundMethod(
                        method @ (KnownBoundMethodType::ConstraintSetIsTriviallyAlwaysSatisfied(
                            tracked,
                        )
                        | KnownBoundMethodType::ConstraintSetIsTriviallyNeverSatisfied(
                            tracked,
                        )),
                    ) => {
                        let result = tracked.constraints(db).query(|_builder, set| {
                            if matches!(
                                method,
                                KnownBoundMethodType::ConstraintSetIsTriviallyAlwaysSatisfied(_)
                            ) {
                                set.is_trivially_always_satisfied()
                            } else {
                                set.is_trivially_never_satisfied()
                            }
                        });
                        overload.set_return_type(Type::bool_literal(result));
                    }

                    Type::KnownBoundMethod(KnownBoundMethodType::ConstraintSetSolutions(
                        tracked,
                    )) => {
                        let [Some(inferable)] = overload.parameter_types() else {
                            continue;
                        };
                        let Some(inferable) =
                            overload.constraint_solver_scope(db, env, tracked, *inferable)
                        else {
                            continue;
                        };

                        let constraints = ConstraintSetBuilder::new();
                        let set = constraints
                            .unlimited()
                            .load(db, env, tracked.constraints(db));
                        let result = match set.solutions(db, env, inferable) {
                            Ok(Solutions::Constrained(paths)) => Type::heterogeneous_tuple(
                                db,
                                env,
                                paths.into_vec().into_iter().map(|path| {
                                    Type::KnownInstance(KnownInstanceType::ConstraintSetSolution(
                                        InternedConstraintSetSolution::new(
                                            db,
                                            path.solved_typevars.into_boxed_slice(),
                                        ),
                                    ))
                                }),
                            ),
                            Ok(Solutions::Unsatisfiable(_)) => Type::none(db, env),
                            Ok(Solutions::Unconstrained) => Type::empty_tuple(db, env),
                            Err(_) => Type::unknown(),
                        };
                        overload.set_return_type(result);
                    }

                    Type::KnownBoundMethod(
                        KnownBoundMethodType::ConstraintSetWithDetailedDisplay(tracked),
                    ) => {
                        let tracked = tracked.with_detailed_display(db);
                        overload.set_return_type(Type::KnownInstance(
                            KnownInstanceType::ConstraintSet(tracked),
                        ));
                    }

                    Type::ClassLiteral(class) => match class.known(db) {
                        Some(KnownClass::Bool) => match overload.parameter_types() {
                            [Some(arg)] => {
                                // Keep the constructor's declared return type when its argument
                                // cannot produce a value. Reachability tracks non-completion.
                                let truthiness = arg.bool(db, env);
                                if !truthiness.is_uninhabited() {
                                    overload.set_return_type(Type::from_truthiness(
                                        db, env, truthiness,
                                    ));
                                }
                            }
                            [None] => overload.set_return_type(Type::bool_literal(false)),
                            _ => {}
                        },

                        Some(KnownClass::Str) if overload_index == 0 => {
                            match overload.parameter_types() {
                                [Some(arg)] => {
                                    overload.set_return_type(arg.str(db, env));
                                }
                                [None] => {
                                    overload.set_return_type(Type::string_literal(db, ""));
                                }
                                _ => {}
                            }
                        }

                        Some(KnownClass::Type) if overload_index == 0 => {
                            if let [Some(arg)] = overload.parameter_types() {
                                overload.set_return_type(arg.dunder_class(db, env));
                            }
                        }

                        Some(class @ (KnownClass::Classmethod | KnownClass::Staticmethod)) => {
                            if let [Some(wrapped)] = overload.parameter_types() {
                                let kind = match class {
                                    KnownClass::Classmethod => MethodWrapperKind::Classmethod,
                                    _ => MethodWrapperKind::Staticmethod,
                                };
                                overload
                                    .set_return_type(MethodWrapper::wrap(db, env, *wrapped, kind));
                            }
                        }

                        Some(KnownClass::Property) => {
                            if let [getter, setter, deleter, ..] = overload.parameter_types() {
                                let getter = getter.filter(|ty| !ty.is_none(db));
                                let setter = setter.filter(|ty| !ty.is_none(db));
                                let deleter = deleter.filter(|ty| !ty.is_none(db));
                                overload.set_return_type(Type::PropertyInstance(
                                    PropertyInstanceType::new(db, getter, setter, deleter),
                                ));
                            }
                        }

                        Some(KnownClass::FunctoolsPartial) => {
                            if let Some(new_return_type) =
                                overload.functools_partial_return_type(db, env, call_arguments)
                            {
                                overload.set_return_type(new_return_type);
                            }
                        }

                        Some(KnownClass::Tuple) if overload_index == 1 => {
                            // `tuple(range(42))` => `tuple[int, ...]`
                            // BUT `tuple((1, 2))` => `tuple[Literal[1], Literal[2]]` rather than `tuple[Literal[1, 2], ...]`
                            if let [Some(argument)] = overload.parameter_types() {
                                // We deliberately use `.iterate()` here (falling back to `Unknown` if it isn't iterable)
                                // rather than `.try_iterate().expect()`. Even though we know at this point that the input
                                // type is assignable to `Iterable`, that doesn't mean that the input type is *actually*
                                // iterable (it could be a Liskov-uncompliant subtype of the `Iterable` class that sets
                                // `__iter__ = None`, for example). That would be badly written Python code, but we still
                                // need to be able to handle it without crashing.
                                let to_tuple = |ty: &Type<'db>| {
                                    Type::tuple(TupleType::new(
                                        db,
                                        env.program(db),
                                        ty.iterate(db, env),
                                    ))
                                };
                                let return_type = match argument {
                                    Type::Union(union) => union.map(db, env, to_tuple),
                                    _ => to_tuple(argument),
                                };
                                overload.set_return_type(return_type);
                            }
                        }

                        _ => {}
                    },

                    // Not a special case
                    _ => {}
                }
            }

            // Known method overrides can resolve ambiguity or change the shared return structure.
            if matches!(
                binding.overload_call_result,
                Some(OverloadCallResult::Ambiguous(_))
            ) {
                binding.overload_call_result = if binding
                    .matching_overloads()
                    .map(|(_, overload)| overload.return_type())
                    .all_equal_value()
                    .is_ok()
                {
                    None
                } else {
                    Some(OverloadCallResult::Ambiguous(
                        binding.merge_ambiguous_return_types(db, env),
                    ))
                };
            }
        }

        self.evaluate_property_calls(db, env, call_arguments);
    }
}

impl<'db> From<CallableBinding<'db>> for Bindings<'db> {
    fn from(from: CallableBinding<'db>) -> Bindings<'db> {
        Bindings {
            callable_type: from.callable_type,
            elements: vec![BindingsElement {
                callable_type: from.callable_type,
                items: smallvec_inline![CallableItem::Regular(from)],
            }],
            implicit_dunder_new_is_possibly_unbound: false,
            implicit_dunder_init_is_possibly_unbound: false,
            call_site_scope: None,
        }
    }
}

impl<'db> From<Binding<'db>> for Bindings<'db> {
    fn from(from: Binding<'db>) -> Bindings<'db> {
        let callable_type = from.callable_type;
        let signature_type = from.signature_type;
        let callable_binding = CallableBinding {
            callable_type,
            signature_type,
            is_implicitly_invoked: false,
            dunder_call_is_possibly_unbound: false,
            bound_type: None,
            overload_call_result: None,
            matching_overload_before_type_checking: None,
            overloads: smallvec_inline![from],
        };
        callable_binding.into()
    }
}

#[derive(Clone, Copy)]
struct OverloadCheckContext<'a, 'db> {
    db: &'db dyn Db,
    env: &'a ProgramEnvironment<'db>,
    constraints: &'a ConstraintSetBuilder<'db>,
    call_expression_tcx: TypeContext<'db>,
}

/// A pass over the arity-compatible overloads in step 2, before argument expansion.
enum OverloadTypeCheckingPass<'a> {
    /// Check every candidate, then retry all overloads with expanded arguments.
    ProvisionalArity,
    /// Signature help and provisional inference need types even for losing candidates.
    All,
    /// Argument inference supplied these candidates in declaration order.
    Preselected(&'a [usize]),
    /// Try the literal-compatible candidates that step 4 would prefer.
    Variadic,
    /// Try all remaining candidates except those ruled out by a literal argument.
    LiteralCompatible,
}

impl OverloadTypeCheckingPass<'_> {
    /// Visit candidates in declaration order, consuming preselected indexes as we go.
    fn should_check<'db>(
        &mut self,
        db: &'db dyn Db,
        arguments: &CallArguments<'_, 'db>,
        index: usize,
        overload: &Binding<'db>,
    ) -> bool {
        match self {
            Self::ProvisionalArity | Self::All => true,
            Self::Preselected(indexes) => {
                let Some(rest) = indexes.strip_prefix(&[index]) else {
                    return false;
                };
                *indexes = rest;
                true
            }
            Self::Variadic => {
                overload.variadic_argument_matched_to_variadic_parameter
                    && !overload.has_disjoint_literal_argument(db, arguments)
            }
            Self::LiteralCompatible => !overload.has_disjoint_literal_argument(db, arguments),
        }
    }
}

/// Resume with the same callable after inferring the outstanding argument contexts.
/// Checking another callable first can change which definition starts an inference cycle.
pub(crate) struct PendingOverloadChecks<'a, 'db> {
    pending: Box<PendingOverloadCheck<'a, 'db>>,
    remaining: Vec<&'a mut CallableBinding<'db>>,
}

impl<'db> PendingOverloadChecks<'_, 'db> {
    pub(crate) fn finish(self, arguments: &CallArguments<'_, 'db>) {
        let check = self.pending.check;
        let bound = arguments.with_self(self.pending.binding.bound_type);
        let expansions = bound.expansions(check.db, check.env);
        self.pending.finish_bound(&bound, &expansions);
        for binding in self.remaining {
            binding.check_types(
                check.db,
                check.env,
                check.constraints,
                arguments,
                check.call_expression_tcx,
                CheckTypesMode::Finalize,
            );
        }
    }
}

/// The state needed to resume overload resolution after direct checking.
///
/// We keep the partially checked binding but leave the arguments with
/// the caller, so it can infer additional argument types before resuming.
struct PendingOverloadCheck<'a, 'db> {
    binding: &'a mut CallableBinding<'db>,
    check: OverloadCheckContext<'a, 'db>,

    /// Overloads that we skipped during direct checking. We still need
    /// their inferred types and diagnostics for error recovery.
    deferred: SmallVec<[usize; 4]>,

    /// Overloads whose binding state we must preserve across argument
    /// expansion. This includes overloads that failed direct checking
    /// and, if arity matching was provisional, all overloads.
    overloads_for_expansion: Vec<usize>,
}

impl<'db> PendingOverloadCheck<'_, 'db> {
    fn finish_bound(
        self,
        arguments: &CallArguments<'_, 'db>,
        expansions: &CallArgumentExpansions<'_, '_, 'db>,
    ) {
        let Self {
            binding,
            check,
            deferred,
            overloads_for_expansion,
        } = self;
        // If we deferred any overloads, checking them might give us a direct
        // match. When arity matching is provisional, we never defer overloads
        // and must try expansion even if we already have a direct match.
        if !deferred.is_empty() {
            for index in deferred {
                binding.overloads[index].check_types(
                    check.db,
                    check.env,
                    arguments,
                    check.call_expression_tcx,
                );
            }
            if binding.resolve_direct_match(check, arguments) {
                return;
            }
        }
        binding.expand_arguments(check, arguments, expansions, overloads_for_expansion);
    }
}

/// Binding information for a single callable. If the callable is overloaded, there is a separate
/// [`Binding`] for each overload.
///
/// For a successful binding, each argument is mapped to one of the callable's formal parameters.
/// If the callable has multiple overloads, the first one that matches is used as the overall
/// binding match.
///
/// If the arguments cannot be matched to formal parameters, we store information about the
/// specific errors that occurred when trying to match them up. If the callable has multiple
/// overloads, we store this error information for each overload.
#[derive(Debug, Clone, get_size2::GetSize, salsa::SalsaValue)]
pub(crate) struct CallableBinding<'db> {
    /// The type that is (hopefully) callable.
    pub(crate) callable_type: Type<'db>,

    /// The type we'll use for error messages referring to details of the called signature. For
    /// calls to functions this will be the same as `callable_type`; for other callable instances
    /// it may be a `__call__` method.
    pub(crate) signature_type: Type<'db>,

    /// Whether the callable is reached through an implicit `__call__` or constructor lookup,
    /// rather than being called directly. Its implementation cannot be checked at the reference.
    is_implicitly_invoked: bool,

    /// If this is a callable object (i.e. called via a `__call__` method), the boundness of
    /// that call method.
    dunder_call_is_possibly_unbound: bool,

    /// The type of the bound `self` or `cls` parameter if this signature is for a bound method.
    pub(crate) bound_type: Option<Type<'db>>,

    /// The result of evaluating this overloaded callable when a single overload does not
    /// determine its return type.
    ///
    /// This is [`Some`] only in the following cases:
    /// 1. Argument type expansion was performed and one of the expansions evaluated successfully
    ///    for all of the argument lists, or
    /// 2. Overload call evaluation was ambiguous, meaning that multiple overloads matched the
    ///    argument lists, but their return types were not equivalent, or
    /// 3. Argument type expansion reached its limit.
    ///
    /// For (1), the final return type is the union of the results of the expanded argument
    /// lists. We retain each list's matching overloads for deprecation reporting.
    ///
    /// For (2), shared structure in the return types is preserved, with differing parts replaced
    /// by [`Unknown`]. For (3), the final return type is [`Unknown`].
    ///
    /// [`Unknown`]: crate::types::DynamicType::Unknown
    overload_call_result: Option<OverloadCallResult<'db>>,

    /// The index of the overload that matched for this overloaded callable before type checking.
    ///
    /// This is [`Some`] only for step 1 of the [overload call evaluation algorithm][1] to surface
    /// the diagnostics for the matching overload directly instead of using the
    /// `no-matching-overload` diagnostic. The [`Self::matching_overload_index`] method cannot be
    /// used here because a single overload could be matched in step 1 but then filtered out in the
    /// following steps.
    ///
    /// [1]: https://typing.python.org/en/latest/spec/overload.html#overload-call-evaluation
    matching_overload_before_type_checking: Option<usize>,

    /// The bindings of each overload of this callable. Will be empty if the type is not callable.
    ///
    /// By using `SmallVec`, we avoid an extra heap allocation for the common case of a
    /// non-overloaded callable.
    overloads: SmallVec<[Binding<'db>; 1]>,
}

#[derive(Copy, Clone)]
enum FailingOverloadSelection {
    /// Consider all errors that participate in overload filtering.
    AffectsOverloadResolution,
    /// Consider only errors that are reported during `functools.partial(...)` construction.
    ReportableForPartial,
}

impl FailingOverloadSelection {
    /// Returns whether this selection mode should count the given error.
    fn includes(self, error: &BindingError<'_>) -> bool {
        match self {
            Self::AffectsOverloadResolution => error.affects_overload_resolution(),
            Self::ReportableForPartial => error.is_relevant_for_partial_application(),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, get_size2::GetSize, salsa::SalsaValue)]
struct OverloadFilterSlot<'db> {
    parameter: Type<'db>,
    argument: Type<'db>,
    variadic_argument: Option<Type<'db>>,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash, get_size2::GetSize, salsa::SalsaValue)]
struct OverloadFilterCandidate<'db> {
    inferable: TypeVarSet<'db>,
    slots: Box<[OverloadFilterSlot<'db>]>,
}

/// What we can prove about a union of parameter types without simplifying it.
///
/// For example, neither `bytes` nor `int` accepts a plain `object()`, so their
/// union cannot cover an argument of type `Any`. Adding an arm of type `Any`
/// makes the union accept every argument.
#[derive(Clone, Copy, PartialEq, Eq)]
enum ParameterCoverage {
    ExcludesObject,
    Unknown,
    Universal,
}

impl ParameterCoverage {
    /// Once an arm might accept a plain object, we only need to look for a
    /// universal arm. A divergent cycle marker is provisional.
    fn add<'db>(&mut self, db: &'db dyn Db, env: &ProgramEnvironment<'db>, ty: Type<'db>) {
        let mut add_arm = |arm: Type<'db>| {
            if arm.is_object() || arm.is_non_divergent_dynamic() {
                *self = Self::Universal;
            } else if *self == Self::ExcludesObject {
                let excludes = match arm {
                    Type::ProtocolInstance(protocol) => !has_all_protocol_members_defined(
                        db,
                        env,
                        Type::object(),
                        Type::object(),
                        protocol,
                    ),
                    _ => excludes_plain_object(arm),
                };
                if !excludes {
                    *self = Self::Unknown;
                }
            }
        };
        match ty.resolve_type_alias(db) {
            Type::Union(union) if union.has_aliases(db) => {
                union.for_each_expanded_element(db, add_arm);
            }
            Type::Union(union) => union.elements(db).iter().copied().for_each(add_arm),
            ty => add_arm(ty),
        }
    }
}

/// Each of these alternatives excludes a plain object even in a union. Leave
/// intersections to the full check because complementary arms can cover it together.
fn excludes_plain_object(ty: Type<'_>) -> bool {
    match ty {
        Type::LiteralValue(_)
        | Type::ClassLiteral(_)
        | Type::GenericAlias(_)
        | Type::SubclassOf(_)
        | Type::TypedDict(_) => true,
        Type::NominalInstance(instance) => !instance.is_object(),
        _ => false,
    }
}

/// A purely negative intersection like `~None` still includes a plain object
/// if none of the excluded types can contain one.
fn requires_plain_object<'db>(db: &'db dyn Db, ty: Type<'db>) -> bool {
    ty.is_object()
        || matches!(ty, Type::Intersection(intersection)
        if intersection.positive(db).is_empty()
            && intersection.iter_negative(db).all(excludes_plain_object))
}

/// The specialized argument and parameter types that affect step 5 of overload resolution.
#[salsa::interned(heap_size=ruff_memory_usage::heap_size)]
struct OverloadFilter<'db> {
    #[returns(copy)]
    program: Program<'db>,
    #[returns(deref)]
    candidates: Box<[OverloadFilterCandidate<'db>]>,
}

impl<'db> OverloadFilter<'db> {
    /// Find the first prefix whose parameters accept every materialization of the arguments.
    /// Keep all candidates if no prefix covers them.
    #[expect(
        clippy::unnecessary_wraps,
        reason = "Salsa supplies None when an overload comparison participates in a cycle"
    )]
    fn covering_prefix_len(self, db: &'db dyn Db) -> usize {
        #[salsa::tracked(returns(copy), cycle_result=|_, _, _| None, heap_size=ruff_memory_usage::heap_size)]
        fn cached<'db>(db: &'db dyn Db, filter: OverloadFilter<'db>) -> Option<usize> {
            Some(filter.compute_covering_prefix_len(db))
        }

        // A provisional type can change which prefix covers the arguments on the next iteration.
        cached(db, self).unwrap_or_else(|| self.compute_covering_prefix_len(db))
    }

    fn compute_covering_prefix_len(self, db: &'db dyn Db) -> usize {
        let env = &ProgramEnvironment::from_program(self.program(db));
        let candidates = self.candidates(db);
        let max_slot_count = candidates
            .iter()
            .map(|candidate| candidate.slots.len())
            .max()
            .unwrap_or(0);

        // Each overload adds its parameter types to the same prefix. Keep the builders so
        // earlier parameters don't need to be compared for redundancy again at every step.
        let mut union_parameter_types = Vec::with_capacity(max_slot_count);
        // Inspect each position only as far as needed. A failure in the first
        // position can spare us from expanding recursive aliases in the others.
        let mut coverage = vec![(0, ParameterCoverage::ExcludesObject); max_slot_count];

        // Variadic contributions come from the entire candidate set. Only the ordinary
        // argument types can change between prefixes, through contextual inference.
        let mut prefix_len = 0;
        let mut built = 0;
        for group in candidates[..candidates.len() - 1].chunk_by(|left, right| {
            left.slots
                .iter()
                .map(|slot| slot.argument)
                .eq(right.slots.iter().map(|slot| slot.argument))
        }) {
            let arguments = &group[0].slots;
            let mut union_argument_type_builders =
                std::iter::repeat_with(|| UnionBuilder::new(db, env))
                    .take(max_slot_count)
                    .collect::<Vec<_>>();

            for candidate in candidates {
                for (slot_index, slot) in candidate.slots.iter().enumerate() {
                    let argument_type = slot.variadic_argument.unwrap_or_else(|| {
                        arguments
                            .get(slot_index)
                            .map_or(Type::unknown(), |slot| slot.argument)
                    });
                    union_argument_type_builders[slot_index]
                        .add_in_place(argument_type.top_materialization(db, env));
                }
            }

            // Every argument slot occurs in at least one candidate. Even an empty union
            // (`Never`) occupies a position in the tuple.
            let argument_types = TupleSpec::heterogeneous(
                union_argument_type_builders
                    .into_iter()
                    .map(UnionBuilder::build),
            );

            let mut materialized = None;
            for current in group {
                prefix_len += 1;
                let mut coverage_at = |index: usize| {
                    let (examined, known) = &mut coverage[index];
                    for candidate in &candidates[*examined..prefix_len] {
                        if *known == ParameterCoverage::Universal {
                            break;
                        }
                        if let Some(slot) = candidate.slots.get(index) {
                            known.add(db, env, slot.parameter);
                        }
                    }
                    *examined = prefix_len;
                    *known
                };

                if argument_types
                    .fixed_elements()
                    .enumerate()
                    .any(|(index, &arg)| {
                        requires_plain_object(db, arg)
                            && coverage_at(index) == ParameterCoverage::ExcludesObject
                    })
                {
                    continue;
                }
                if (0..max_slot_count)
                    .all(|index| coverage_at(index) == ParameterCoverage::Universal)
                {
                    return prefix_len;
                }
                let top_materialized_argument_type = *materialized.get_or_insert_with(|| {
                    Type::tuple(TupleType::new(db, env.program(db), &argument_types))
                });
                // Earlier overloads still contribute, even when the argument context changes.
                for candidate in &candidates[built..prefix_len] {
                    // Only include parameter slots seen in this prefix, even if a later
                    // overload matches more parameters to an unpacked argument.
                    if candidate.slots.len() > union_parameter_types.len() {
                        union_parameter_types
                            .resize_with(candidate.slots.len(), || UnionBuilder::new(db, env));
                    }
                    for (builder, slot) in union_parameter_types.iter_mut().zip(&candidate.slots) {
                        builder.add_in_place(slot.parameter);
                    }
                }
                built = prefix_len;

                let parameter_types = Type::heterogeneous_tuple(
                    db,
                    env,
                    union_parameter_types
                        .iter()
                        .cloned()
                        .map(UnionBuilder::build),
                );

                let inferable = current.inferable;
                if top_materialized_argument_type
                    .when_assignable_to_owned(db, env, parameter_types, inferable)
                    .query(|_, when| when.is_always_satisfied(db, env, inferable))
                {
                    return prefix_len;
                }
            }
        }

        candidates.len()
    }
}

impl<'db> CallableBinding<'db> {
    pub(crate) fn from_overloads(
        signature_type: Type<'db>,
        overloads: impl IntoIterator<Item = Signature<'db>>,
    ) -> Self {
        let overloads = overloads.into_iter();
        let mut binding = Self::with_capacity(signature_type, overloads.size_hint().0);
        for signature in overloads {
            binding.push_overload(signature);
        }
        binding
    }

    /// Preserve the original declaration index when signatures were filtered or reordered.
    pub(crate) fn push_overload(&mut self, signature: Signature<'db>) {
        let index = signature
            .source_overload_index()
            .unwrap_or(self.overloads.len());
        self.overloads.push(
            Binding::single(self.signature_type, signature).with_source_overload_index(index),
        );
    }

    pub(crate) fn not_callable(signature_type: Type<'db>) -> Self {
        Self::with_capacity(signature_type, 0)
    }

    pub(crate) fn with_capacity(signature_type: Type<'db>, capacity: usize) -> Self {
        Self {
            callable_type: signature_type,
            signature_type,
            is_implicitly_invoked: false,
            dunder_call_is_possibly_unbound: false,
            bound_type: None,
            overload_call_result: None,
            matching_overload_before_type_checking: None,
            overloads: SmallVec::with_capacity(capacity),
        }
    }

    /// Rewrites overload signatures as if an implicit bound receiver argument had already been
    /// consumed, preserving the corresponding source-parameter offset for diagnostics.
    pub(crate) fn bake_bound_type_into_overloads(
        &mut self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
    ) {
        let Some(bound_self) = self.bound_type.take() else {
            return;
        };
        let typing_self = match self.callable_type {
            Type::BoundMethod(bound_method) => bound_method.typing_self_type(db),
            _ => bound_self,
        };
        for overload in &mut self.overloads {
            let removed_receiver = overload
                .signature
                .parameters()
                .get(0)
                .is_some_and(Parameter::is_positional);
            overload.signature = overload.signature.bind_self_with_receiver(
                db,
                env,
                Some(bound_self),
                Some(typing_self),
            );
            overload.return_ty = overload.initial_return_type(db);
            overload.source_parameter_index_offset += usize::from(removed_receiver);
        }
    }

    fn freshen_generic_contexts_in_place(
        &mut self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        nonce_generator: &TypeVarNonceGenerator<'db>,
    ) {
        if self
            .overloads
            .iter()
            .all(|overload| overload.signature.generic_context.is_none())
        {
            return;
        }

        // ParamSpec freshening needs relation-side support so `Callable[P, R]` inference doesn't
        // quantify away `P` before call specialization can use it.
        if self.overloads.iter().any(|overload| {
            overload
                .signature
                .generic_context
                .is_some_and(|generic_context| generic_context_has_paramspec(db, generic_context))
        }) {
            return;
        }

        // If any of the overloads being called are generic, we need to "freshen" their generic
        // contexts. The typevars bound by this generic context might collide with other visible
        // occurrences of the same generic context. This happens most often when referring to a
        // generic function recursively within its body: the recursive reference should bind new
        // copies of the typevars.
        //
        // Synthesized overloads can share a context. The first occurrence keeps its
        // type variables unless it refers to an enclosing definition. Later occurrences
        // use the same fresh nonce for this callable.
        let nonce = nonce_generator.next();
        for overload in &mut self.overloads {
            let Some(generic_context) = overload.signature.generic_context else {
                continue;
            };
            if nonce_generator.should_freshen(db, generic_context) {
                overload.freshen_bound_typevars(db, env, nonce.value());
            }
        }
    }

    /// Ignore downstream constructor call-shape errors when constructing
    /// `functools.partial(...)`.
    ///
    /// The merged partial signature decides which parameters remain callable, so downstream
    /// arity/name mismatches caused by as-yet-unbound constructor parameters should not reject
    /// partial construction. Explicit bound-argument type errors are still preserved.
    fn clear_deferred_constructor_errors_for_partial_application(&mut self) {
        for overload in &mut self.overloads {
            overload.clear_deferred_constructor_errors_for_partial_application();
        }
    }

    /// Chooses which overload to use as the source for diagnostics when no overload fully matches.
    ///
    /// If step 1 of overload resolution identified a single arity match, we keep using that
    /// overload as the diagnostic source. Otherwise, we rank failing overloads by error quality:
    /// fewer unknown-argument errors and fewer relevant errors are preferred.
    fn best_failing_overload_index(&self, selection: FailingOverloadSelection) -> Option<usize> {
        self.matching_overload_before_type_checking.or_else(|| {
            self.overloads
                .iter()
                .enumerate()
                .filter_map(|(index, overload)| {
                    let mut relevant_count = 0;
                    let mut unknown_argument_count = 0;

                    for error in &overload.errors {
                        if !selection.includes(error) {
                            continue;
                        }
                        relevant_count += 1;
                        if matches!(
                            error,
                            BindingError::UnknownArgument { .. }
                                | BindingError::UnknownKeywordVariadicArgument { .. }
                        ) {
                            unknown_argument_count += 1;
                        }
                    }

                    (relevant_count > 0).then_some((index, unknown_argument_count, relevant_count))
                })
                .min_by_key(|(_, unknown_argument_count, relevant_count)| {
                    (*unknown_argument_count, *relevant_count)
                })
                .map(|(index, _, _)| index)
        })
    }

    /// The argument lists for the different values of a stored keyword.
    fn partial_keyword_cases(&self) -> Option<&[ExpandedCallEvaluation<'db>]> {
        let OverloadCallResult::ArgumentTypeExpansion(expanded) =
            self.overload_call_result.as_ref()?
        else {
            return None;
        };
        expanded.expanded_partial_keyword.then_some(&expanded.cases)
    }

    /// Reduces the compatible overloads and reports invalid bound arguments to the outer partial.
    fn partially_applied_callables<'a>(
        &self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        partial_overload: &mut Binding<'db>,
        bound_call_arguments: &CallArguments<'a, 'db>,
    ) -> Option<SmallVec<[CallableType<'db>; 1]>> {
        if self.overloads().is_empty() {
            return None;
        }

        let mut selected_overload_indexes: SmallVec<[usize; 1]> = self
            .overloads
            .iter()
            .positions(|overload| {
                !overload
                    .errors
                    .iter()
                    .any(BindingError::is_relevant_for_partial_application)
            })
            .collect();
        if selected_overload_indexes.is_empty() {
            let source_overload_index = self
                .best_failing_overload_index(FailingOverloadSelection::ReportableForPartial)
                .unwrap_or(0);
            let source_errors = &self.overloads()[source_overload_index].errors;
            for error in source_errors {
                if error.is_relevant_for_partial_application() {
                    let error = error.clone().maybe_apply_argument_index_offset(Some(1));
                    if !partial_overload.errors.contains(&error) {
                        partial_overload.errors.push(error);
                    }
                }
            }

            // When no overload is compatible with the bound arguments, don't manufacture a
            // precise reduced signature from an arbitrary overloaded callable shape.
            if self.overloads().len() > 1 {
                return None;
            }

            selected_overload_indexes.push(source_overload_index);
        }

        let signature_arguments = bound_call_arguments.with_self(self.bound_type);
        let signatures: SmallVec<[(usize, Signature<'db>); 1]> = selected_overload_indexes
            .into_iter()
            .map(|index| {
                let overload = &self.overloads()[index];
                // TODO: Preserve intersected parameter lists when synthesizing partial signatures.
                if let Some((_, paramspec)) =
                    overload.signature.parameters().as_paramspec_with_prefix()
                    && let Some(value) = overload
                        .merged_specialization(db)
                        .and_then(|specialization| specialization.get(db, paramspec))
                    && matches!(
                        value.as_paramspec_value(db),
                        Some(ParamSpecValue::Intersection(_))
                    )
                {
                    return None;
                }
                Some((
                    index,
                    overload.partially_applied_signature(db, env, signature_arguments.as_ref()),
                ))
            })
            .collect::<Option<_>>()?;
        if let Some(cases) = self.partial_keyword_cases() {
            return cases
                .iter()
                .map(|case| case.partial_callable(db, &signatures, bound_call_arguments))
                .collect();
        }

        CallableType::from_partial_overloads(
            db,
            signatures.into_iter().map(|(_, signature)| signature),
        )
        .map(|callable| smallvec_inline![callable])
    }

    pub(crate) fn with_bound_type(mut self, bound_type: Type<'db>) -> Self {
        self.bound_type = Some(bound_type);
        self
    }

    fn argument_matches_keyword_variadic(&self, argument_index: usize) -> bool {
        let argument_index = argument_index + usize::from(self.bound_type.is_some());
        self.matching_overloads().any(|(_, overload)| {
            overload
                .argument_matches()
                .get(argument_index)
                .is_some_and(|argument| {
                    argument.parameters.iter().any(|parameter| {
                        overload.signature.parameters()[parameter.index].is_keyword_variadic()
                    })
                })
        })
    }

    /// Returns the distinct source overload indexes that should be shown in diagnostics.
    ///
    /// Bound method overloads preserve their source indexes after receiver filtering. Receiver
    /// specialization can expand one source overload into multiple signatures. Method wrapper
    /// overloads are synthesized from `__get__`, so their indexes do not correspond to the overload
    /// declarations of the underlying function.
    fn diagnostic_overload_indexes(
        &self,
        db: &'db dyn Db,
        kind: FunctionKind,
        function: FunctionType<'db>,
    ) -> SmallVec<[usize; 1]> {
        if matches!(kind, FunctionKind::MethodWrapper) {
            let (overloads, _) = function.overloads_and_implementation(db);
            return (0..overloads.len()).collect();
        }

        self.overloads
            .iter()
            .map(Binding::source_overload_index)
            .unique()
            .collect()
    }

    fn replace_callable_type(&mut self, before: Type<'db>, after: Type<'db>) {
        if self.callable_type == before {
            self.callable_type = after;
        }
        for binding in &mut self.overloads {
            binding.replace_callable_type(before, after);
        }
    }

    fn match_parameters(
        &mut self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        arguments: &CallArguments<'_, 'db>,
    ) {
        // Positional matches only need the receiver's position. Avoid cloning the arguments
        // to prepend it until an overload needs the full argument matcher.
        let positional = arguments.iter().all(|argument| {
            matches!(
                argument,
                CallArgument::Positional(_) | CallArgument::Synthetic(_)
            )
        });
        let count = arguments.len() + usize::from(self.bound_type.is_some());
        let mut bound_arguments = None;
        for overload in &mut self.overloads {
            if positional && overload.try_match_positional_prefix(count) {
                continue;
            }
            let arguments =
                bound_arguments.get_or_insert_with(|| arguments.with_self(self.bound_type));
            overload.match_parameters(db, env, arguments.as_ref());
        }
    }

    fn check_types(
        &mut self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        constraints: &ConstraintSetBuilder<'db>,
        call_arguments: &CallArguments<'_, 'db>,
        call_expression_tcx: TypeContext<'db>,
        mode: CheckTypesMode,
    ) {
        // If this callable is a bound method, prepend the self instance onto the arguments list
        // before checking.
        let call_arguments = call_arguments.with_self(self.bound_type);

        let _span = tracing::trace_span!(
            "CallableBinding::check_types",
            arguments = %call_arguments.display(db, env),
            signature = %self.signature_type.display(db, env),
        )
        .entered();

        let argument_expansions = call_arguments.expansions(db, env);
        let pass = if self.should_retry_after_provisional_arity(&argument_expansions) {
            OverloadTypeCheckingPass::ProvisionalArity
        } else {
            match mode {
                CheckTypesMode::Finalize => OverloadTypeCheckingPass::Variadic,
                CheckTypesMode::SignatureDetails | CheckTypesMode::Provisional => {
                    OverloadTypeCheckingPass::All
                }
            }
        };
        let check = OverloadCheckContext {
            db,
            env,
            constraints,
            call_expression_tcx,
        };
        if let Some(pending) = self.check_direct_overloads(check, &call_arguments, pass) {
            pending.finish_bound(&call_arguments, &argument_expansions);
        }
    }

    /// Check whether we can resolve this call without checking every overload
    /// or expanding the arguments.
    ///
    /// Returns `None` if overload resolution is complete, even if the call
    /// failed. Otherwise, the caller must finish the pending check, which
    /// may require argument types inferred under additional type contexts.
    fn check_direct_overloads<'a>(
        &'a mut self,
        check: OverloadCheckContext<'a, 'db>,
        call_arguments: &CallArguments<'_, 'db>,
        mut pass: OverloadTypeCheckingPass<'_>,
    ) -> Option<PendingOverloadCheck<'a, 'db>> {
        let OverloadCheckContext {
            db,
            env,
            call_expression_tcx,
            ..
        } = check;
        tracing::trace!(
            target: "ty_python_semantic::types::call::bind",
            matching_overload_index = ?self.matching_overload_index(),
            "after step 1",
        );

        // Step 1: Check the result of the arity check which is done by `match_parameters`

        // For overloaded calls with expandable `*args`, any arity-based overload pruning is only
        // provisional. If we have an arity-2 overload and an arity-3 overload, and the call has
        // `*arg` where `arg` is a union of a 2-tuple and a 3-tuple, we shouldn't eliminate any
        // overload for arity reasons before trying argument expansion.
        let overloads_for_expansion = if matches!(pass, OverloadTypeCheckingPass::ProvisionalArity)
        {
            // We will retry all overloads after argument expansion.
            (0..self.overloads.len()).collect()
        } else {
            match self.matching_overload_index() {
                MatchingOverloadIndex::None => {
                    // If no candidate overloads remain from the arity check, we can stop here. We
                    // still perform type checking for non-overloaded function to provide better
                    // user experience.
                    if let [overload] = self.overloads.as_mut_slice() {
                        overload.check_types(db, env, call_arguments, call_expression_tcx);
                    }
                    return None;
                }
                MatchingOverloadIndex::Single(index) => {
                    // If only one candidate overload remains, it is the winning match. Evaluate
                    // it as a regular (non-overloaded) call.
                    self.matching_overload_before_type_checking = Some(index);
                    self.overloads[index].check_types(db, env, call_arguments, call_expression_tcx);
                    return None;
                }
                MatchingOverloadIndex::Multiple(indexes) => indexes,
            }
        };

        // Step 2: Evaluate each remaining overload as a regular (non-overloaded) call to determine
        // whether it is compatible with the supplied argument list.
        if matches!(pass, OverloadTypeCheckingPass::Variadic)
            && !self.prefers_variadic_overloads(&overloads_for_expansion)
        {
            pass = OverloadTypeCheckingPass::LiteralCompatible;
        }

        let mut deferred = SmallVec::<[usize; 4]>::new();
        loop {
            let mut found_match = false;
            for (index, overload) in self.matching_overloads_mut() {
                if pass.should_check(db, call_arguments, index, overload) {
                    overload.check_types(db, env, call_arguments, call_expression_tcx);
                    found_match =
                        found_match || !overload.has_errors_affecting_overload_resolution();
                } else {
                    deferred.push(index);
                }
            }

            match pass {
                OverloadTypeCheckingPass::ProvisionalArity => break,
                _ if found_match => {
                    for index in deferred {
                        self.overloads[index].mark_as_unmatched_overload();
                    }
                    self.resolve_direct_match(check, call_arguments);
                    return None;
                }
                OverloadTypeCheckingPass::Variadic if !deferred.is_empty() => {
                    // No preferred overload matched, so step 4 can't rule out any others.
                    // Failed overloads are already excluded by `matching_overloads_mut`.
                    pass = OverloadTypeCheckingPass::LiteralCompatible;
                    deferred.clear();
                }
                _ => break,
            }
        }
        Some(PendingOverloadCheck {
            binding: self,
            check,
            deferred,
            overloads_for_expansion,
        })
    }

    fn resolve_direct_match(
        &mut self,
        check: OverloadCheckContext<'_, 'db>,
        call_arguments: &CallArguments<'_, 'db>,
    ) -> bool {
        tracing::trace!(
            target: "ty_python_semantic::types::call::bind",
            matching_overload_index = ?self.matching_overload_index(),
            "after step 2",
        );

        match self.matching_overload_index() {
            MatchingOverloadIndex::None => false,
            MatchingOverloadIndex::Single(_) => true,
            MatchingOverloadIndex::Multiple(indexes) => {
                self.disambiguate_overloads(
                    check.db,
                    check.env,
                    check.constraints.unlimited(),
                    call_arguments,
                    &indexes,
                );
                true
            }
        }
    }

    fn expand_arguments(
        &mut self,
        check: OverloadCheckContext<'_, 'db>,
        call_arguments: &CallArguments<'_, 'db>,
        argument_expansions: &CallArgumentExpansions<'_, '_, 'db>,
        overloads_for_expansion: Vec<usize>,
    ) {
        let OverloadCheckContext {
            db,
            env,
            constraints,
            call_expression_tcx,
        } = check;
        let constraints = constraints.unlimited();

        // Step 3: Perform "argument type expansion". Reference:
        // https://typing.python.org/en/latest/spec/overload.html#argument-type-expansion
        if !(0..call_arguments.len()).any(|index| argument_expansions.is_expandable(index)) {
            return;
        }

        // An argument that no overload accepts must expand for the call to succeed.
        // Defer splitting other bounds so generic overloads can preserve those type variables.
        let mut deferred_bounds = FxIndexSet::default();
        for (argument_index, call_argument) in call_arguments.iter().enumerate() {
            let argument = call_argument.kind();
            // TODO: Remove `Keywords` once `**kwargs` support is added
            if matches!(argument, Argument::Synthetic | Argument::Keywords) {
                continue;
            }
            // TODO: For types inferred multiple times with distinct type context, we currently only
            // expand the default inference.
            let Some(argument_type) = call_argument.source_type() else {
                continue;
            };
            let matches_any_overload = |argument: &CallArgument<'_, 'db>| {
                self.overloads.iter().any(|overload| {
                    overload.accepts_argument(db, env, constraints, argument_index, argument)
                })
            };
            if argument_expansions.can_defer_bounds(argument_index, matches_any_overload) {
                deferred_bounds.insert(argument_index);
            } else if !argument_expansions.is_expandable(argument_index)
                && !matches_any_overload(call_argument)
            {
                tracing::debug!(
                    "Argument at {argument_index} (`{}`) is not assignable to any of the \
                    remaining overloads, skipping argument type expansion",
                    argument_type.display(db, env)
                );
                return;
            }
        }

        let snapshotter = CallableBindingSnapshotter::new(overloads_for_expansion);

        // State of the bindings _after_ evaluating (type checking) the matching overloads using
        // the non-expanded argument types.
        let post_evaluation_snapshot = snapshotter.take(self);

        for expansion in argument_expansions.iter(&deferred_bounds) {
            let expanded_argument_lists = match expansion {
                Expansion::LimitReached(index) => {
                    snapshotter.restore(self, post_evaluation_snapshot);
                    self.overload_call_result =
                        Some(OverloadCallResult::ArgumentTypeExpansionLimitReached(index));
                    return;
                }
                Expansion::Expanded(argument_lists) => argument_lists,
            };

            let mut cases = Vec::with_capacity(expanded_argument_lists.len());

            for expanded_arguments in &expanded_argument_lists {
                // Ambiguity belongs to one expanded argument list. In particular, an earlier
                // ambiguous case must not replace a later case's equivalent return types.
                self.overload_call_result = None;
                // The spec mentions that each expanded argument list should be re-evaluated from
                // step 2 but we need to re-evaluate from step 1 because our step 1 does more than
                // what the spec mentions. Step 1 of the spec means only "eliminate impossible
                // overloads due to arity mismatch" while our step 1 (`match_parameters`) also
                // includes "match arguments to the parameters". This is important because it
                // allows us to correctly handle cases involving a variadic argument that could
                // expand into different number of arguments with each expansion. Refer to
                // https://github.com/astral-sh/ty/issues/735 for more details.
                for overload in &mut self.overloads {
                    // Clear the state of all overloads before re-evaluating from step 1
                    overload.reset(db);
                    overload.match_parameters(db, env, expanded_arguments);
                }

                tracing::trace!(
                    target: "ty_python_semantic::types::call::bind",
                    matching_overload_index = ?self.matching_overload_index(),
                    "after step 1",
                );

                for (_, overload) in self.matching_overloads_mut() {
                    overload.check_types(db, env, expanded_arguments, call_expression_tcx);
                }

                tracing::trace!(
                    target: "ty_python_semantic::types::call::bind",
                    matching_overload_index = ?self.matching_overload_index(),
                    "after step 2",
                );

                let return_type = match self.matching_overload_index() {
                    MatchingOverloadIndex::None => None,
                    MatchingOverloadIndex::Single(index) => {
                        Some(self.overloads[index].return_type())
                    }
                    MatchingOverloadIndex::Multiple(indexes) => {
                        self.disambiguate_overloads(
                            db,
                            env,
                            constraints,
                            expanded_arguments,
                            &indexes,
                        );
                        Some(self.return_type())
                    }
                };

                if let Some(return_type) = return_type {
                    cases.push(ExpandedCallEvaluation {
                        return_type,
                        matching_overloads: self
                            .matching_overloads()
                            .map(|(index, _)| index)
                            .collect(),
                        snapshot: snapshotter.take(self),
                    });
                } else {
                    // No need to check the remaining argument lists if the current argument list
                    // doesn't evaluate successfully. Move on to expanding the next argument type.
                    break;
                }
            }

            if cases.len() == expanded_argument_lists.len()
                && let Some((first, rest)) = cases.split_first()
            {
                // The merged view supports consumers that need one binding per overload. Keep
                // the individual evaluations as well: the same generic overload can infer a
                // different specialization for each expanded argument list.
                let mut merged_evaluation_state = first.snapshot.clone();
                for case in rest {
                    merged_evaluation_state.update(&case.snapshot);
                }
                snapshotter.restore(self, merged_evaluation_state);

                // Every expanded argument list must succeed. Alternative matches within a case
                // cannot compensate for a different argument list with no matches.
                self.overload_call_result = Some(OverloadCallResult::ArgumentTypeExpansion(
                    Box::new(ExpandedOverloadCall {
                        expanded_partial_keyword: self.is_partial_application()
                            && expanded_argument_lists.first().is_some_and(|expanded| {
                                call_arguments.iter().zip(expanded.iter()).any(
                                    |(original, value)| {
                                        matches!(
                                            original.kind(),
                                            Argument::Keyword(_) | Argument::Keywords
                                        ) && original != value
                                    },
                                )
                            }),
                        return_type: UnionType::from_elements(
                            db,
                            env,
                            cases.iter().map(|case| case.return_type),
                        ),
                        cases: cases.into_boxed_slice(),
                    }),
                ));

                return;
            }
        }

        // If the type expansion didn't yield any successful return type, we need to restore the
        // bindings state back to the one after the type checking step using the non-expanded
        // argument types. This is necessary because we restore the state to the pre-evaluation
        // snapshot when processing the expanded argument lists.
        snapshotter.restore(self, post_evaluation_snapshot);
    }

    /// Returns the set of overload candidates that may contribute to the call evaluation.
    ///
    /// Overloads removed by provisional arity matching are typically ignored. However, they remain
    /// candidates in the presence of an expandable `*args` argument, that may lead to overload
    /// evaluation retrying with the expanded argument.
    pub(crate) fn candidate_overload_indices(
        &self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        call_arguments: &CallArguments<'_, 'db>,
    ) -> SmallVec<[usize; 1]> {
        if self.should_retry_after_provisional_arity(&call_arguments.expansions(db, env)) {
            (0..self.overloads.len()).collect()
        } else {
            self.matching_overloads().map(|(index, _)| index).collect()
        }
    }

    fn should_retry_after_provisional_arity(
        &self,
        expansions: &CallArgumentExpansions<'_, '_, 'db>,
    ) -> bool {
        self.overloads.len() > 1
            && self.matching_overloads().count() < self.overloads.len()
            && expansions.has_expandable_variadic()
    }

    /// Apply steps 4 and 5 of overload resolution when multiple overloads accept the arguments.
    fn disambiguate_overloads(
        &mut self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        constraints: Construction<'_, '_, 'db>,
        arguments: &CallArguments<'_, 'db>,
        indexes: &[usize],
    ) {
        // A later call to a partial can select any overload compatible with its bound
        // arguments. Keep those overloads for each expanded argument list as well.
        if self.is_partial_application() {
            return;
        }

        if self.prefers_variadic_overloads(indexes) {
            for &index in indexes {
                let overload = &mut self.overloads[index];
                if !overload.variadic_argument_matched_to_variadic_parameter {
                    overload.mark_as_unmatched_overload();
                }
            }
        }
        tracing::trace!(
            target: "ty_python_semantic::types::call::bind",
            matching_overload_index = ?self.matching_overload_index(),
            "after step 4",
        );

        if let MatchingOverloadIndex::Multiple(indexes) = self.matching_overload_index() {
            self.filter_overloads_using_any_or_unknown(db, env, constraints, arguments, &indexes);
            tracing::trace!(
                target: "ty_python_semantic::types::call::bind",
                matching_overload_index = ?self.matching_overload_index(),
                "after step 5",
            );
        }
    }

    fn is_partial_application(&self) -> bool {
        self.overloads
            .first()
            .is_some_and(|overload| overload.is_partial_application)
    }

    /// [Step 4] prefers overloads that match an indeterminate number of arguments to
    /// a variadic parameter. Partial applications keep all candidates for a later call.
    ///
    /// [Step 4]: https://typing.python.org/en/latest/spec/overload.html#overload-call-evaluation
    fn prefers_variadic_overloads(&self, indexes: &[usize]) -> bool {
        !self.is_partial_application()
            && indexes
                .iter()
                .any(|&index| self.overloads[index].variadic_argument_matched_to_variadic_parameter)
    }

    /// Filter overloads based on [`Any`] or [`Unknown`] argument types.
    ///
    /// This is the step 5 of the [overload call evaluation algorithm][1].
    ///
    /// The filtering works on the remaining overloads that are present at the
    /// `matching_overload_indexes` and are filtered out by marking them as unmatched overloads
    /// using the [`mark_as_unmatched_overload`] method.
    ///
    /// Records whether the remaining overloads have non-equivalent return types, leaving the
    /// call ambiguous. Otherwise, step 6 selects the first remaining overload.
    ///
    /// [`Any`]: crate::types::DynamicType::Any
    /// [`Unknown`]: crate::types::DynamicType::Unknown
    /// [`mark_as_unmatched_overload`]: Binding::mark_as_unmatched_overload
    /// [1]: https://typing.python.org/en/latest/spec/overload.html#overload-call-evaluation
    #[expect(
        clippy::unnecessary_wraps,
        reason = "Salsa supplies None when an overload comparison participates in a cycle"
    )]
    fn filter_overloads_using_any_or_unknown(
        &mut self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        constraints: Construction<'_, '_, 'db>,
        arguments: &CallArguments<'_, 'db>,
        matching_overload_indexes: &[usize],
    ) {
        /// Step 5 compares specialized types without inferring any type variables. Calls
        /// with different arguments can still compare the same parameters or return types.
        #[salsa::tracked(returns(copy), cycle_result=|_, _, _| None, heap_size=ruff_memory_usage::heap_size)]
        fn equivalent_overload_types<'db>(db: &'db dyn Db, pair: TypePair<'db>) -> Option<bool> {
            let env = &ProgramEnvironment::from_program(pair.program(db));
            Some(
                pair.first(db)
                    .when_equivalent_to(
                        db,
                        env,
                        pair.second(db),
                        ConstraintSetBuilder::new().unlimited(),
                    )
                    .is_always_satisfied(db, env, TypeVarSet::None),
            )
        }

        let equivalent = |first: Type<'db>, second: Type<'db>| {
            first == second
                || equivalent_overload_types(db, TypePair::new(db, env.program(db), first, second))
                    .unwrap_or_else(|| {
                        first
                            .when_equivalent_to(db, env, second, constraints)
                            .is_always_satisfied(db, env, TypeVarSet::None)
                    })
        };

        let matching_overload_slots = matching_overload_indexes
            .iter()
            .map(|&index| {
                let overload = &self.overloads[index];
                let slots = overload
                    .argument_matches
                    .iter()
                    .zip(arguments.iter())
                    .flat_map(move |(matched_argument, argument)| {
                        matched_argument.iter().map(move |matched_parameter| {
                            // TODO: For an unannotated `self` / `cls` parameter, the type should be
                            // `typing.Self` / `type[typing.Self]`
                            let parameter =
                                &overload.signature.parameters()[matched_parameter.index];
                            let raw_parameter_type = matched_parameter.declared_type(parameter);
                            let parameter_type = raw_parameter_type.apply_optional_specialization(
                                db,
                                overload.merged_specialization(db),
                            );
                            OverloadFilterSlot {
                                parameter: parameter_type,
                                // Argument types are cached by the raw parameter type, even when
                                // they were inferred using a return-context specialization.
                                argument: argument.source_types().get_for_declared_type(
                                    matched_parameter.argument_context_type(parameter),
                                ),
                                variadic_argument: matched_parameter.argument_type,
                            }
                        })
                    })
                    .collect::<Vec<_>>();
                (index, slots)
            })
            .collect::<Vec<_>>();

        let max_slot_count = matching_overload_slots
            .iter()
            .map(|(_, slots)| slots.len())
            .max()
            .unwrap_or(0);

        let mut participating_slot_indices = Vec::new();
        for slot_index in 0..max_slot_count {
            let mut first_parameter_type: Option<Type<'db>> = None;
            for (_, overload_slots) in &matching_overload_slots {
                let current_parameter_type =
                    overload_slots.get(slot_index).map(|slot| slot.parameter);
                match (first_parameter_type, current_parameter_type) {
                    (Some(first_parameter_type), Some(current_parameter_type)) => {
                        if !equivalent(first_parameter_type, current_parameter_type) {
                            participating_slot_indices.push(slot_index);
                            break;
                        }
                    }
                    (Some(_), None) => {
                        participating_slot_indices.push(slot_index);
                        break;
                    }
                    (None, Some(current_parameter_type)) => {
                        first_parameter_type = Some(current_parameter_type);
                    }
                    (None, None) => {}
                }
            }
        }

        // Project every overload onto the same participating slots. Calls that differ only
        // in the other arguments can share the search for a covering prefix.
        let candidates = matching_overload_slots
            .iter()
            .map(|(index, slots)| OverloadFilterCandidate {
                inferable: self.overloads[*index].inferable_typevars,
                slots: participating_slot_indices
                    .iter()
                    .filter_map(|&index| slots.get(index).copied())
                    .collect(),
            })
            .collect::<Box<[_]>>();
        let prefix_len =
            OverloadFilter::new(db, env.program(db), candidates).covering_prefix_len(db);
        for &index in &matching_overload_indexes[prefix_len..] {
            self.overloads[index].mark_as_unmatched_overload();
        }

        // Once this filtering process is applied for all arguments, examine the return types of
        // the remaining overloads. If the resulting return types for all remaining overloads are
        // equivalent, proceed to step 6.
        let are_return_types_equivalent_for_all_matching_overloads = {
            let mut matching_overloads = self.matching_overloads();
            if let Some(first_overload_return_type) = matching_overloads
                .next()
                .map(|(_, overload)| overload.return_type())
            {
                matching_overloads.all(|(_, overload)| {
                    equivalent(overload.return_type(), first_overload_return_type)
                })
            } else {
                // No matching overload
                true
            }
        };

        if !are_return_types_equivalent_for_all_matching_overloads {
            // Overload matching is ambiguous.
            self.overload_call_result = Some(OverloadCallResult::Ambiguous(
                self.merge_ambiguous_return_types(db, env),
            ));
        }
    }

    fn merge_ambiguous_return_types(
        &self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
    ) -> Type<'db> {
        let return_types: SmallVec<[_; 4]> = self
            .matching_overloads()
            .map(|(_, overload)| overload.return_type())
            .collect();
        merge_ambiguous_returns(db, env, &return_types)
    }

    fn as_result(&self) -> Result<(), CallErrorKind> {
        if !self.is_callable() {
            return Err(CallErrorKind::NotCallable);
        }

        if self.has_binding_errors() {
            return Err(CallErrorKind::BindingError);
        }

        if self.dunder_call_is_possibly_unbound {
            return Err(CallErrorKind::PossiblyNotCallable);
        }

        Ok(())
    }

    fn is_callable(&self) -> bool {
        !self.overloads.is_empty()
    }

    /// Returns the error priority for this binding, used to determine which errors
    /// to show when all intersection elements fail.
    fn error_priority(&self) -> CallErrorPriority {
        if !self.is_callable() {
            return CallErrorPriority::NotCallable;
        }

        // Check if this is a top-callable error
        for overload in &self.overloads {
            for error in &overload.errors {
                if matches!(error, BindingError::CalledTopCallable(_)) {
                    return CallErrorPriority::TopCallable;
                }
            }
        }

        // Any other binding error
        CallErrorPriority::BindingError
    }

    /// Returns whether there were any errors binding this call site.
    ///
    /// This is true if either:
    /// - No overloads matched (all had type/arity errors).
    /// - A matching overload has errors (including semantic errors that don't affect
    ///   overload resolution, like applying `@dataclass` to a `NamedTuple`).
    fn has_binding_errors(&self) -> bool {
        let mut matching_overloads = self.matching_overloads();

        // If there are no matching overloads, we have binding errors.
        let Some((_, first_overload)) = matching_overloads.next() else {
            return true;
        };

        // If any matching overload has semantic errors (that don't affect overload
        // resolution), we have binding errors.
        if !first_overload.errors.is_empty() {
            return true;
        }
        for (_, overload) in matching_overloads {
            if !overload.errors.is_empty() {
                return true;
            }
        }

        false
    }

    /// Returns the index of the matching overload in the form of [`MatchingOverloadIndex`].
    fn matching_overload_index(&self) -> MatchingOverloadIndex {
        let mut matching_overloads = self.matching_overloads();
        match matching_overloads.next() {
            None => MatchingOverloadIndex::None,
            Some((first, _)) => {
                if let Some((second, _)) = matching_overloads.next() {
                    let mut indexes = vec![first, second];
                    for (index, _) in matching_overloads {
                        indexes.push(index);
                    }
                    MatchingOverloadIndex::Multiple(indexes)
                } else {
                    MatchingOverloadIndex::Single(first)
                }
            }
        }
    }

    /// Returns all overloads for this call binding, including overloads that did not match.
    pub(crate) fn overloads(&self) -> &[Binding<'db>] {
        self.overloads.as_slice()
    }

    /// Returns an iterator over all the overloads that matched for this call binding.
    pub(crate) fn matching_overloads(
        &self,
    ) -> impl Iterator<Item = (usize, &Binding<'db>)> + Clone {
        self.overloads
            .iter()
            .enumerate()
            .filter(|(_, overload)| !overload.has_errors_affecting_overload_resolution())
    }

    /// Returns the overloads selected without argument expansion. After expansion, use
    /// [`ExpandedCallEvaluation::selected_overloads`] for each argument list instead.
    fn directly_selected_overloads(&self) -> impl Iterator<Item = (usize, &Binding<'db>)> {
        let limit =
            selected_overload_limit(self.overload_call_result.as_ref(), self.overloads.len());
        self.matching_overloads().take(limit)
    }

    fn ignored_declared_constraints(&self) -> bool {
        // The declared constraints may have been discarded for a single expanded argument list.
        if let Some(OverloadCallResult::ArgumentTypeExpansion(expanded)) =
            &self.overload_call_result
        {
            return expanded.cases.iter().any(|case| {
                case.snapshot
                    .matching_overloads
                    .iter()
                    .any(|(index, binding)| {
                        binding.ignored_declared_constraints
                            && case.selected_overloads().contains(index)
                    })
            });
        }

        self.directly_selected_overloads()
            .any(|(_, overload)| overload.ignored_declared_constraints)
    }

    /// Returns the deprecated implementation, taking precedence over any deprecated overloads.
    /// Otherwise, returns the selected overloads for each argument list where every matching
    /// overload is deprecated.
    fn deprecated_functions(
        &self,
        db: &'db dyn Db,
    ) -> impl Iterator<Item = OverloadLiteral<'db>> + Clone {
        let signature_type = match self.signature_type {
            Type::BoundMethod(bound) => bound.func(db),
            ty => ty,
        };
        if let Type::Callable(callable) = signature_type {
            return Either::Left(callable.deprecated(db).into_iter());
        }
        let function = match signature_type {
            Type::FunctionLiteral(function) => Some(function),
            Type::BoundMethod(bound) => bound.function(db),
            _ => None,
        };
        let (overloads, implementation) =
            function.map_or_default(|function| function.overloads_and_implementation(db));
        let implementation = implementation.filter(|function| function.deprecated(db).is_some());
        if implementation.is_some() || overloads.is_empty() {
            return Either::Left(implementation.into_iter());
        }

        // Receiver compatibility filtering can change the indexes of the remaining overloads.
        let source_overload = |index: usize| {
            overloads
                .get(self.overloads[index].source_overload_index())
                .copied()
        };
        // A gradual argument might match a non-deprecated overload even if equivalent return
        // types cause step 6 to select a deprecated one. Check all matches before that tie-break.
        let is_deprecated = |index| {
            source_overload(index).is_some_and(|overload| overload.deprecated(db).is_some())
        };
        let mut selected = SmallVec::<[usize; 2]>::new();
        if let Some(OverloadCallResult::ArgumentTypeExpansion(expanded)) =
            &self.overload_call_result
        {
            // A non-deprecated match for one union member doesn't help the others.
            for case in &expanded.cases {
                if case.matching_overloads.iter().copied().all(is_deprecated) {
                    selected.extend_from_slice(case.selected_overloads());
                }
            }
            selected.sort_unstable();
            selected.dedup();
        } else if self
            .matching_overloads()
            .all(|(index, _)| is_deprecated(index))
        {
            selected.extend(self.directly_selected_overloads().map(|(index, _)| index));
        }
        Either::Right(selected.into_iter().filter_map(source_overload))
    }

    /// Returns the overload which call arguments should be inferred against, if every overload is
    /// non-matching.
    pub(crate) fn best_failing_overload(&self) -> Option<&Binding<'db>> {
        self.best_failing_overload_index(FailingOverloadSelection::AffectsOverloadResolution)
            .and_then(|index| self.overloads.get(index))
    }

    /// Returns a failing overload only when the call's argument shape selected it uniquely.
    ///
    /// The overload chosen for diagnostics can be arbitrary when multiple signatures accept the
    /// same argument shape. Its specialization must not determine a constructor's return type:
    /// for example, `dict(value)` may match the shapes of both mapping and iterable overloads.
    fn unambiguous_failing_overload(&self) -> Option<&Binding<'db>> {
        match self.overloads.as_slice() {
            [overload] => Some(overload),
            _ => self
                .matching_overload_before_type_checking
                .and_then(|index| self.overloads.get(index)),
        }
    }

    /// Returns an iterator over all the mutable overloads that matched for this call binding.
    pub(crate) fn matching_overloads_mut(
        &mut self,
    ) -> impl Iterator<Item = (usize, &mut Binding<'db>)> {
        self.overloads
            .iter_mut()
            .enumerate()
            .filter(|(_, overload)| !overload.has_errors_affecting_overload_resolution())
    }

    /// Returns the return type of this call.
    ///
    /// For a valid call, this is the return type of either a successful argument type expansion of
    /// an overloaded function, or the return type of the first overload that the arguments matched
    /// against.
    ///
    /// For an invalid call to a non-overloaded function, this is the return type of the function.
    ///
    /// For an invalid call to an overloaded function, we return `Type::unknown`, since we cannot
    /// make any useful conclusions about which overload was intended to be called.
    fn return_type(&self) -> Type<'db> {
        if let Some(overload_call_result) = &self.overload_call_result {
            return match overload_call_result {
                OverloadCallResult::ArgumentTypeExpansion(expanded) => expanded.return_type,
                OverloadCallResult::ArgumentTypeExpansionLimitReached(_) => Type::unknown(),
                OverloadCallResult::Ambiguous(return_type) => *return_type,
            };
        }
        if let Some((_, first_overload)) = self.matching_overloads().next() {
            return first_overload.return_type();
        }
        if let [overload] = self.overloads.as_slice() {
            return overload.return_type();
        }
        Type::unknown()
    }

    fn report_diagnostics(
        &self,
        context: &CallDiagnosticContext<'_, '_, 'db, '_>,
        node: ast::AnyNodeRef,
        compound_diag: Option<&CompoundDiagnostic<'_, 'db>>,
    ) {
        let db = context.db();
        let env = context.program_environment();

        if !self.is_callable() {
            let range = all_arguments_range(node);
            if let Some(builder) = context.report_lint(&NOT_CALLABLE, range) {
                let mut diag = builder.into_diagnostic(format_args!(
                    "Object of type `{}` is not callable",
                    self.callable_type.display(db, env),
                ));
                if let Some(compound_diag) = compound_diag {
                    compound_diag.add_context(db, env, &mut diag);
                }
            }
            return;
        }

        if self.dunder_call_is_possibly_unbound {
            let range = all_arguments_range(node);
            if let Some(builder) = context.report_lint(&NOT_CALLABLE, range) {
                let mut diag = builder.into_diagnostic(format_args!(
                    "Object of type `{}` is not callable (possibly missing `__call__` method)",
                    self.callable_type.display(db, env),
                ));
                if let Some(compound_diag) = compound_diag {
                    compound_diag.add_context(db, env, &mut diag);
                }
            }
            return;
        }

        match self.overloads.as_slice() {
            [] => {}
            [overload] => {
                overload.report_diagnostics(
                    context,
                    node,
                    self.signature_type,
                    compound_diag,
                    None,
                );
            }
            _overloads => {
                // TODO: This should probably be adapted to handle more
                // types of callables[1]. At present, it just handles
                // standard function and method calls.
                //
                // [1]: https://github.com/astral-sh/ty/issues/274#issuecomment-2881856028
                let function_type_and_kind = match self.signature_type {
                    Type::FunctionLiteral(function) => Some((FunctionKind::Function, function)),
                    Type::BoundMethod(bound_method) => bound_method
                        .function(context.db())
                        .map(|function| (FunctionKind::BoundMethod, function)),
                    Type::KnownBoundMethod(KnownBoundMethodType::FunctionTypeDunderGet(
                        function,
                    )) => function
                        .inner(db)
                        .as_function_literal()
                        .map(|function| (FunctionKind::MethodWrapper, function)),
                    _ => None,
                };

                // If only one overload passed arity check, report its errors directly.
                if let Some(matching_overload_index) = self.matching_overload_before_type_checking {
                    let matching_overload =
                        function_type_and_kind.map(|(kind, function)| MatchingOverloadLiteral {
                            index: self.overloads[matching_overload_index].source_overload_index(),
                            kind,
                            function,
                            candidate_indexes: self.diagnostic_overload_indexes(db, kind, function),
                        });
                    self.overloads[matching_overload_index].report_diagnostics(
                        context,
                        node,
                        self.signature_type,
                        compound_diag,
                        matching_overload.as_ref(),
                    );
                    return;
                }

                // If multiple overloads passed arity check but only one matched types
                // (possibly with semantic errors), report its errors directly instead
                // of the generic "no matching overload" message.
                if let Ok((matching_overload_index, _)) = self.matching_overloads().exactly_one() {
                    let matching_overload =
                        function_type_and_kind.map(|(kind, function)| MatchingOverloadLiteral {
                            index: self.overloads[matching_overload_index].source_overload_index(),
                            kind,
                            function,
                            candidate_indexes: self.diagnostic_overload_indexes(db, kind, function),
                        });
                    self.overloads[matching_overload_index].report_diagnostics(
                        context,
                        node,
                        self.signature_type,
                        compound_diag,
                        matching_overload.as_ref(),
                    );
                    return;
                }

                let range = all_arguments_range(node);
                let Some(builder) = context.report_lint(&NO_MATCHING_OVERLOAD, range) else {
                    return;
                };
                let callable_description = CallableDescription::new(db, self.callable_type);
                let mut diag = builder.into_diagnostic(format_args!(
                    "No overload{} matches arguments",
                    callable_description.map_or_default(|description| format!(" of {description}"))
                ));

                if let Some(OverloadCallResult::ArgumentTypeExpansionLimitReached(index)) =
                    &self.overload_call_result
                {
                    diag.info(format_args!(
                        "Limit of argument type expansion reached at argument {index}"
                    ));
                }

                if let Some((kind, function)) = function_type_and_kind {
                    let (overloads, implementation) =
                        function.overloads_and_implementation(context.db());
                    let diagnostic_overload_indexes =
                        self.diagnostic_overload_indexes(db, kind, function);
                    let possible_overloads = diagnostic_overload_indexes
                        .iter()
                        .filter_map(|&index| overloads.get(index).copied())
                        .collect_vec();

                    if let Some(overload) = possible_overloads.first() {
                        let mut sub = SubDiagnostic::new(
                            SubDiagnosticSeverity::Info,
                            "First overload defined here",
                        );
                        let file = function.file(context.db());
                        let module =
                            parsed_module(context.db(), function.python_file(context.db()))
                                .load(context.db());
                        let node =
                            overload.node(context.db(), function.file(context.db()), &module);
                        let span = if node.body.len() == 1 {
                            Span::from(file).with_range(node.range())
                        } else {
                            overload.spans(context.db()).decorators_and_header
                        };
                        sub.annotate(
                            Annotation::primary(span).message("First overload defined here"),
                        );
                        diag.sub(sub);
                    }

                    diag.info(format_args!(
                        "Possible overloads for {kind} `{}`:",
                        function.name(context.db())
                    ));

                    let possible_signatures = if possible_overloads.is_empty() {
                        // Receiver specialization can introduce overloads through a `ParamSpec`
                        // even when the method has no overload declarations of its own.
                        Either::Left(self.overloads.iter().map(|overload| {
                            if self.bound_type.is_some() {
                                overload.signature.bind_self(db, env, None)
                            } else {
                                overload.signature.clone()
                            }
                        }))
                    } else {
                        Either::Right(
                            possible_overloads
                                .iter()
                                .map(|overload| overload.signature(db)),
                        )
                    };
                    let possible_overload_count = possible_signatures.len();
                    for signature in possible_signatures.take(MAXIMUM_OVERLOADS) {
                        diag.info(format_args!("  {}", signature.display(db, env)));
                    }
                    if possible_overload_count > MAXIMUM_OVERLOADS {
                        diag.info(format_args!(
                            "... omitted {remaining} overloads",
                            remaining = possible_overload_count - MAXIMUM_OVERLOADS
                        ));
                    }

                    if let Some(implementation) = implementation {
                        let mut sub = SubDiagnostic::new(
                            SubDiagnosticSeverity::Info,
                            "Overload implementation defined here",
                        );
                        sub.annotate(Annotation::primary(
                            implementation.spans(context.db()).signature,
                        ));
                        diag.sub(sub);
                    }
                }

                if let Some(compound_diag) = compound_diag {
                    compound_diag.add_context(db, env, &mut diag);
                }
            }
        }
    }
}

impl<'a, 'db> IntoIterator for &'a CallableBinding<'db> {
    type Item = &'a Binding<'db>;
    type IntoIter = std::slice::Iter<'a, Binding<'db>>;

    fn into_iter(self) -> Self::IntoIter {
        self.overloads.iter()
    }
}

impl<'db> IntoIterator for CallableBinding<'db> {
    type Item = Binding<'db>;
    type IntoIter = smallvec::IntoIter<[Binding<'db>; 1]>;

    fn into_iter(self) -> Self::IntoIter {
        self.overloads.into_iter()
    }
}

/// An overload call whose result requires more than the first matching signature.
#[derive(Debug, Clone, get_size2::GetSize, salsa::SalsaValue)]
enum OverloadCallResult<'db> {
    /// Successful argument expansion, boxed to keep other call bindings small.
    ArgumentTypeExpansion(Box<ExpandedOverloadCall<'db>>),
    /// Argument expansion stopped at this argument's expansion limit.
    ArgumentTypeExpansionLimitReached(usize),
    /// Several overloads remain with non-equivalent return types. Their shared structure is
    /// preserved, with each differing part replaced by `DynamicType::AmbiguousOverload`, which
    /// displays as `Unknown`.
    Ambiguous(Type<'db>),
}

/// Returns the maximum number of matches selected for a single argument list.
/// Equivalent return types select the first match; ambiguous calls retain every match.
/// Expansion has no direct selection because each expanded argument list is evaluated separately.
fn selected_overload_limit(
    result: Option<&OverloadCallResult<'_>>,
    candidate_count: usize,
) -> usize {
    match result {
        None => candidate_count.min(1),
        Some(OverloadCallResult::Ambiguous(_)) => candidate_count,
        Some(
            OverloadCallResult::ArgumentTypeExpansion(_)
            | OverloadCallResult::ArgumentTypeExpansionLimitReached(_),
        ) => 0,
    }
}

/// The combined return type and matching overloads from successful argument expansion.
#[derive(Debug, Clone, get_size2::GetSize, salsa::SalsaValue)]
struct ExpandedOverloadCall<'db> {
    /// At least one of the keywords stored by a partial was expanded into alternatives.
    expanded_partial_keyword: bool,
    return_type: Type<'db>,
    cases: Box<[ExpandedCallEvaluation<'db>]>,
}

/// One successful expanded argument list, before its bindings are merged with other cases.
#[derive(Debug, Clone, get_size2::GetSize, salsa::SalsaValue)]
struct ExpandedCallEvaluation<'db> {
    return_type: Type<'db>,
    /// Indexes of all matches before breaking ties on equivalent return types. The snapshot
    /// only tracks candidates chosen before expansion. For example, unpacking `**kwargs` can
    /// remove a keyword that previously ruled out an overload.
    matching_overloads: SmallVec<[usize; 2]>,
    snapshot: CallableBindingSnapshot<'db>,
}

impl<'db> ExpandedCallEvaluation<'db> {
    /// Returns the overloads that determine this expanded argument list's result.
    fn selected_overloads(&self) -> &[usize] {
        let limit = selected_overload_limit(
            self.snapshot.overload_result.as_ref(),
            self.matching_overloads.len(),
        );
        &self.matching_overloads[..limit]
    }

    /// A partial stores one of the expanded argument lists. For this list, an overload
    /// that rejected a stored keyword is still available if the caller overrides it.
    fn partial_callable(
        &self,
        db: &'db dyn Db,
        signatures: &[(usize, Signature<'db>)],
        arguments: &CallArguments<'_, 'db>,
    ) -> Option<CallableType<'db>> {
        let snapshots = &self.snapshot.matching_overloads;
        CallableType::from_partial_overloads(
            db,
            signatures.iter().filter_map(|(index, signature)| {
                let position = snapshots
                    .binary_search_by_key(index, |(index, _)| *index)
                    .ok()?;
                let (_, snapshot) = &snapshots[position];
                snapshot
                    .errors
                    .iter()
                    .filter(|error| error.is_relevant_for_partial_application())
                    .try_fold(signature.clone(), |reduced, error| {
                        let (name, expected) =
                            error.partial_keyword_override(db, arguments, signature)?;
                        reduced.requiring_keyword(name, expected)
                    })
            }),
        )
    }
}

#[derive(Debug)]
pub(crate) enum MatchingOverloadIndex {
    /// No matching overloads found.
    None,

    /// Exactly one matching overload found at the given index.
    Single(usize),

    /// Multiple matching overloads found at the given indexes.
    Multiple(Vec<usize>),
}

bitflags::bitflags! {
    #[derive(Clone, Copy)]
    struct ParameterInfo: u8 {
        const MATCHED = 1 << 0;
        /// A keyword targeting this positional-only parameter already produced a diagnostic.
        const SUPPRESS_MISSING_ERROR = 1 << 1;
        /// Reserved for a named argument or a required key in a known keyword unpack.
        const EXPLICIT_KEYWORD = 1 << 2;
    }
}

/// The pack and its fixed prefix and suffix lengths in a starred variadic annotation.
fn typevartuple_parameter<'db>(
    db: &'db dyn Db,
    annotation: Type<'db>,
) -> Option<(BoundTypeVarInstance<'db>, usize, usize)> {
    if let Type::TypeVar(ts) = annotation {
        return ts.is_typevartuple(db).then_some((ts, 0, 0));
    }
    let tuple = annotation.exact_tuple_instance_spec(db)?;
    let TupleSpec::Variable(tuple) = tuple.as_ref() else {
        return None;
    };
    Some((
        tuple.variable().typevartuple()?,
        tuple.prefix_elements().len(),
        tuple.suffix_elements().len(),
    ))
}

struct ArgumentMatcher<'a, 'db> {
    arguments: &'a CallArguments<'a, 'db>,
    parameters: &'a Parameters<'db>,
    errors: &'a mut Vec<BindingError<'db>>,
    is_partial_application: bool,

    argument_matches: Vec<MatchedArgument<'db>>,
    // On 64-bit targets, 16 one-byte entries fit inline in the space of a Vec.
    parameter_info: SmallVec<[ParameterInfo; 16]>,
    next_positional: usize,
    first_excess_positional: Option<usize>,
    num_synthetic_args: usize,
    /// Forwarded argument indices and the lengths of their fixed tuple prefixes and suffixes.
    variable_length_positional_arguments: SmallVec<[(usize, usize, usize); 1]>,
    variadic_argument_matched_to_variadic_parameter: bool,
    explicit_keywords_marked: bool,
}

impl<'a, 'db> ArgumentMatcher<'a, 'db> {
    fn new(
        arguments: &'a CallArguments<'a, 'db>,
        parameters: &'a Parameters<'db>,
        errors: &'a mut Vec<BindingError<'db>>,
        is_partial_application: bool,
    ) -> Self {
        Self {
            arguments,
            parameters,
            errors,
            is_partial_application,
            argument_matches: vec![MatchedArgument::default(); arguments.len()],
            parameter_info: smallvec![ParameterInfo::empty(); parameters.len()],
            next_positional: 0,
            first_excess_positional: None,
            num_synthetic_args: 0,
            variable_length_positional_arguments: SmallVec::new(),
            variadic_argument_matched_to_variadic_parameter: false,
            explicit_keywords_marked: false,
        }
    }

    /// Mark parameters that a variable-length positional unpack must leave for keywords.
    /// For example, in `f(*items, limit=10)`, the variable part of `items` stops at `limit`.
    fn mark_explicit_keywords(&mut self) {
        let mut mark = |name: &str| {
            if let Some((index, _)) = self.parameters.keyword_by_name(name) {
                self.parameter_info[index].insert(ParameterInfo::EXPLICIT_KEYWORD);
            }
        };
        for argument in self.arguments.iter() {
            match argument {
                CallArgument::Keyword { name, .. } => mark(name),
                CallArgument::Keywords(keywords) => {
                    for name in keywords.explicit_keyword_names() {
                        mark(name);
                    }
                }
                CallArgument::Synthetic(_)
                | CallArgument::Positional(_)
                | CallArgument::Variadic(_) => {}
            }
        }
        self.explicit_keywords_marked = true;
    }

    fn has_later_positional_input(&self, argument_index: usize) -> bool {
        self.arguments
            .iter()
            .skip(argument_index + 1)
            .any(|argument| {
                let argument = argument.kind();
                matches!(
                    argument,
                    Argument::Synthetic | Argument::Positional | Argument::Variadic
                )
            })
    }

    /// Returns the minimum number of positional values supplied by the arguments after the
    /// argument at `argument_index`.
    ///
    /// In `f(*args, x, *tail)`, this counts one value for `x` plus the minimum length of `tail`.
    /// Unlike [`Self::has_later_positional_input`], this ignores iterables that might be empty.
    fn later_minimum_positional_count(
        &self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        argument_index: usize,
    ) -> usize {
        self.arguments
            .iter()
            .skip(argument_index + 1)
            .map(|argument| match argument {
                CallArgument::Synthetic(_) | CallArgument::Positional(_) => 1,
                CallArgument::Variadic(variadic) => variadic
                    .sequence(db, env)
                    .map_or(0, |sequence| sequence.len().minimum()),
                CallArgument::Keyword { .. } | CallArgument::Keywords(_) => 0,
            })
            .sum()
    }

    /// Returns the number of positional parameters, starting at `next_positional`, that can still
    /// be filled positionally. This stops at the first parameter that has an explicit keyword
    /// argument, or that cannot be filled positionally (a keyword-only or variadic parameter).
    fn available_positional_parameter_count(&self) -> usize {
        (self.next_positional..self.parameters.len())
            .take_while(|index| {
                self.parameters.get_positional(*index).is_some()
                    && !self.parameter_info[*index].contains(ParameterInfo::EXPLICIT_KEYWORD)
            })
            .count()
    }

    fn get_argument_index(&self, argument_index: usize) -> Option<usize> {
        if argument_index >= self.num_synthetic_args {
            // Adjust the argument index to skip synthetic args, which don't appear at the call
            // site and thus won't be in the Call node arguments list.
            Some(argument_index - self.num_synthetic_args)
        } else {
            // we are erroring on a synthetic argument, we'll just emit the diagnostic on the
            // entire Call node, since there's no argument node for this argument at the call site
            None
        }
    }

    #[expect(clippy::too_many_arguments)]
    fn assign_argument(
        &mut self,
        argument_index: usize,
        argument: Argument<'a>,
        argument_type: Option<Type<'db>>,
        provenance: InvalidArgumentTypeProvenance<'db>,
        parameter_index: usize,
        parameter: &Parameter<'db>,
        positional: bool,
        variable_argument_length: bool,
    ) {
        if self.parameter_info[parameter_index].contains(ParameterInfo::MATCHED)
            && !parameter.is_variadic()
            && !parameter.is_keyword_variadic()
            // Repeated explicit keywords are already reported as syntax errors.
            && !matches!(
                argument,
                Argument::Keyword(name)
                    if self.arguments.iter().take(argument_index).any(|previous| {
                        let previous = previous.kind();
                        matches!(previous, Argument::Keyword(previous_name) if previous_name == name)
                    })
            )
        {
            self.errors.push(BindingError::ParameterAlreadyAssigned {
                argument_index: self.get_argument_index(argument_index),
                parameter: ParameterContext::new(parameter, parameter_index, positional),
            });
        }
        if variable_argument_length
            && matches!(
                (argument, parameter.kind()),
                (Argument::Variadic, ParameterKind::Variadic { .. })
                    | (Argument::Keywords, ParameterKind::KeywordVariadic { .. })
            )
        {
            self.variadic_argument_matched_to_variadic_parameter = true;
        }
        let matched_argument = &mut self.argument_matches[argument_index];
        matched_argument.parameters.push(MatchedParameter {
            index: parameter_index,
            argument_type,
            expected_type: None,
            provenance,
        });
        matched_argument.matched = true;
        self.parameter_info[parameter_index].insert(ParameterInfo::MATCHED);
    }

    fn match_positional(
        &mut self,
        argument_index: usize,
        argument: Argument<'a>,
        argument_type: Option<Type<'db>>,
        variable_argument_length: bool,
    ) -> Result<(), ()> {
        if matches!(argument, Argument::Synthetic) {
            self.num_synthetic_args += 1;
        }
        let Some((parameter_index, parameter)) = self
            .parameters
            .get_positional(self.next_positional)
            .map(|param| (self.next_positional, param))
            .or_else(|| self.parameters.variadic())
        else {
            self.first_excess_positional.get_or_insert(argument_index);
            self.next_positional += 1;
            return Err(());
        };
        self.next_positional += 1;
        self.assign_argument(
            argument_index,
            argument,
            argument_type,
            InvalidArgumentTypeProvenance::Argument,
            parameter_index,
            parameter,
            !parameter.is_variadic(),
            variable_argument_length,
        );
        Ok(())
    }

    fn match_keyword(
        &mut self,
        argument_index: usize,
        argument: Argument<'a>,
        argument_type: Option<Type<'db>>,
        name: &str,
        provenance: InvalidArgumentTypeProvenance<'db>,
    ) -> Result<(), ()> {
        let Some((parameter_index, parameter)) = self
            .parameters
            .keyword_by_name(name)
            .or_else(|| self.parameters.keyword_variadic())
        else {
            if let Some((parameter_index, parameter)) =
                self.parameters.positional_only_by_name(name)
            {
                self.errors
                    .push(BindingError::PositionalOnlyParameterAsKwarg {
                        argument_index: self.get_argument_index(argument_index),
                        parameter: ParameterContext::new(parameter, parameter_index, true),
                    });
                self.parameter_info[parameter_index].insert(ParameterInfo::SUPPRESS_MISSING_ERROR);
            } else {
                self.errors.push(BindingError::UnknownArgument {
                    argument_name: ast::name::Name::new(name),
                    argument_index: self.get_argument_index(argument_index),
                });
            }
            return Err(());
        };
        self.assign_argument(
            argument_index,
            argument,
            argument_type,
            provenance,
            parameter_index,
            parameter,
            false,
            false,
        );
        Ok(())
    }

    /// Match a variadic argument to the remaining positional, standard or variadic parameters.
    fn match_variadic(
        &mut self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        argument_index: usize,
        variadic: &VariadicArgument<'db>,
    ) -> Result<(), ()> {
        let argument = Argument::Variadic;
        let has_variadic_parameter = self.parameters.variadic().is_some();
        let reserved_positional_parameters = if !has_variadic_parameter {
            self.later_minimum_positional_count(db, env, argument_index)
        } else {
            // For `def f(a: str, *args: object)`, a later argument could fill `a` or `args`.
            // Keep matching greedily until we can consider both possibilities.
            0
        };
        // Correlations between tuple-union lengths and element types are only safe to
        // combine when later arguments cannot shift their positional slots.
        let mut unpacked = variadic.matching(
            db,
            env,
            !has_variadic_parameter && !self.has_later_positional_input(argument_index),
        );
        if unpacked.length.is_variable() && !self.explicit_keywords_marked {
            self.mark_explicit_keywords();
        }
        // Choose an unpacked length that leaves room for later positional values. Resizing
        // preserves both fixed ends: truncating the element iterator could discard a required
        // suffix, or treat the variable element as a required value when that segment is empty.
        // Keep at least the minimum length so excess required elements are still reported.
        if reserved_positional_parameters > 0
            && unpacked.length.is_variable()
            && unpacked.variable_element.is_some()
            && let Some(sequence) = variadic.sequence(db, env)
            && let Ok(sequence) = sequence.resize(
                db,
                env,
                TupleLength::Fixed(
                    self.available_positional_parameter_count()
                        .saturating_sub(reserved_positional_parameters)
                        .max(unpacked.length.minimum()),
                ),
            )
        {
            unpacked.types = sequence.iter_element_types(db).collect();
            unpacked.length = sequence.len();
            unpacked.variable_element = None;
        }
        let argument_types = unpacked.types;
        let length = unpacked.length;
        let variable_element = unpacked.variable_element;

        let mut argument_types = argument_types.iter().copied();
        // This can be true either if we have a true variable-length tuple (in which case
        // `variable_element.is_some()`) or if we have a union of different fixed-length tuples (in
        // which case `variable_element.is_none()`).
        let is_variable = length.is_variable();
        if let TupleLength::Variable(prefix, suffix) = length {
            self.variable_length_positional_arguments
                .push((argument_index, prefix, suffix));
        }
        let has_fixed_union_tail = is_variable && variable_element.is_none();

        // Count all elements of a fixed sequence, including excess arguments, so the
        // diagnostic reports the complete argument count.
        let mut matched = true;
        for _ in 0..length.minimum() {
            matched &= self
                .match_positional(
                    argument_index,
                    argument,
                    argument_types.next().or(variable_element),
                    is_variable,
                )
                .is_ok();
            if !matched && is_variable {
                return Err(());
            }
        }
        if !is_variable {
            self.argument_matches[argument_index].matched = matched;
            return matched.ok_or(());
        }

        // For a union of fixed-length tuples, positions beyond the guaranteed minimum are only
        // present in the longer union members. They therefore cannot satisfy a required
        // positional parameter, because the shorter members would still be missing that argument.
        if has_fixed_union_tail {
            while let Some(parameter) = self.parameters.get_positional(self.next_positional) {
                if self.parameter_info[self.next_positional]
                    .contains(ParameterInfo::EXPLICIT_KEYWORD)
                {
                    break;
                }
                let Some(argument_type) = argument_types.next() else {
                    break;
                };
                if !parameter.has_default() {
                    return Err(());
                }
                self.match_positional(argument_index, argument, Some(argument_type), is_variable)?;
            }
        // If the tuple is truly variable-length, we assume that it will soak up all remaining
        // positional parameters, stopping only when we reach a parameter that has an explicit
        // keyword argument or a parameter that can only be provided via keyword argument, or if
        // we run out of `argument_types` and have no `variable_element`. If the callable has no
        // variadic parameter, we also leave room for the minimum number of positional values
        // supplied by later arguments, since the unpacked iterable could be short enough to fit.
        } else {
            let available = self
                .available_positional_parameter_count()
                .saturating_sub(reserved_positional_parameters);
            for _ in 0..available {
                let Some(argument_type) = argument_types.next().or(variable_element) else {
                    break;
                };
                self.match_positional(argument_index, argument, Some(argument_type), is_variable)?;
            }
        }

        // A "variable" length with no `variable_element` only comes from a union of different
        // fixed-length tuples. Any remaining `argument_types` are therefore still concrete
        // positions from the longer union members, not an open-ended variadic tail. Feed them back
        // through normal positional matching so we report the same errors as a concrete longer
        // tuple would (`too-many-positional-arguments`, or a later
        // `parameter-already-assigned` when an explicit keyword also targets that parameter)
        // instead of silently dropping those extra positions.
        if has_fixed_union_tail {
            for argument_type in argument_types.by_ref() {
                self.match_positional(argument_index, argument, Some(argument_type), is_variable)?;
            }
        }

        // Finally, if there is a variadic parameter we can match any of the remaining unpacked
        // argument types to it, but only if there is at least one remaining argument type. This is
        // because a variadic parameter is optional, so if this was done unconditionally, ty could
        // raise a false positive as "too many arguments".
        if has_variadic_parameter
            && let Some(argument_type) = argument_types.next().or(variable_element)
        {
            self.match_positional(argument_index, argument, Some(argument_type), is_variable)?;
            for argument_type in argument_types {
                self.match_positional(argument_index, argument, Some(argument_type), is_variable)?;
            }
        }

        Ok(())
    }

    fn match_keyword_variadic(
        &mut self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        argument_index: usize,
        keywords: &KeywordArgument<'db>,
    ) {
        if let Some(unpacked) = keywords.unpack(db, env) {
            let openness = unpacked.openness;
            let mut matched = true;

            // An unknown key must not prevent later keys from matching their parameters.
            for (name, unpacked_key) in unpacked.keys {
                // A caller can override each stored keyword separately, even when several
                // keys in a dictionary literal bind to the same **kwargs parameter.
                let provenance = if self.is_partial_application
                    && matches!(keywords, KeywordArgument::Known { .. })
                {
                    InvalidArgumentTypeProvenance::UnpackedKeyword(StringLiteralType::new(
                        db,
                        name.as_str(),
                    ))
                } else {
                    InvalidArgumentTypeProvenance::Argument
                };
                matched &= self
                    .match_keyword(
                        argument_index,
                        Argument::Keywords,
                        Some(unpacked_key.value_ty),
                        name.as_str(),
                        provenance,
                    )
                    .is_ok();
            }
            if keywords.is_complete() {
                self.argument_matches[argument_index].matched = matched;
            }
            self.match_typed_dict_openness(argument_index, openness);
        } else {
            for (parameter_index, parameter) in self.parameters.iter().enumerate() {
                if self.parameter_info[parameter_index].contains(ParameterInfo::MATCHED)
                    && !parameter.is_keyword_variadic()
                {
                    continue;
                }

                if matches!(
                    parameter.kind(),
                    ParameterKind::PositionalOnly { .. } | ParameterKind::Variadic { .. }
                ) {
                    continue;
                }

                let parameter_name = self.parameters[parameter_index]
                    .keyword_name()
                    .map(Name::as_str);

                let value_type = keywords.value_type(db, env, parameter_name);

                self.assign_argument(
                    argument_index,
                    Argument::Keywords,
                    Some(value_type),
                    InvalidArgumentTypeProvenance::Argument,
                    parameter_index,
                    parameter,
                    false,
                    true,
                );
            }
        }
    }

    /// Match the possible arbitrary keyword arguments represented by a `TypedDict`'s openness.
    ///
    /// Explicit extra items can constrain named parameters without satisfying required parameters,
    /// and require a keyword-variadic parameter to accept all remaining names. An open `TypedDict`
    /// only constrains an existing keyword-variadic parameter.
    fn match_typed_dict_openness(
        &mut self,
        argument_index: usize,
        openness: TypedDictOpenness<'db>,
    ) {
        let (extra_items_ty, has_explicit_extra_items) = match openness {
            TypedDictOpenness::ImplicitlyOpen => (Type::object(), false),
            TypedDictOpenness::Closed => return,
            TypedDictOpenness::Extra(extra_items) => (extra_items.declared_ty, true),
        };

        if has_explicit_extra_items {
            for (parameter_index, parameter) in self.parameters.iter().enumerate() {
                if self.parameter_info[parameter_index].contains(ParameterInfo::MATCHED)
                    || parameter.keyword_name().is_none()
                {
                    continue;
                }
                let matched_argument = &mut self.argument_matches[argument_index];
                matched_argument.parameters.push(MatchedParameter {
                    index: parameter_index,
                    argument_type: Some(extra_items_ty),
                    expected_type: None,
                    provenance: InvalidArgumentTypeProvenance::Argument,
                });
            }
        }

        if let Some((parameter_index, parameter)) = self.parameters.keyword_variadic() {
            self.assign_argument(
                argument_index,
                Argument::Keywords,
                Some(extra_items_ty),
                if openness.is_implicitly_open() {
                    InvalidArgumentTypeProvenance::OpenTypedDictExtraItems
                } else {
                    InvalidArgumentTypeProvenance::Argument
                },
                parameter_index,
                parameter,
                false,
                true,
            );
        } else if has_explicit_extra_items {
            self.errors
                .push(BindingError::UnknownKeywordVariadicArgument {
                    argument_index: self.get_argument_index(argument_index),
                });
        }
    }

    /// Checks the positional requirements encoded inside an unpacked variadic annotation.
    ///
    /// Unlike ordinary `*args`, an unpacked tuple can require arguments and prescribe a different
    /// type for each position:
    ///
    /// ```python
    /// def callback(*args: *tuple[int, *tuple[str, ...], bytes]) -> None: ...
    ///
    /// callback(1, b"last")
    /// callback(1, "middle", b"last")
    /// ```
    ///
    /// Store each matched tuple element separately so ordinary argument checking and inference can
    /// use its type instead of the complete tuple annotation.
    fn match_unpacked_variadic(
        &mut self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        missing: &mut Vec<ParameterContext>,
    ) {
        let Some((parameter_index, parameter)) = self.parameters.variadic() else {
            return;
        };
        if !parameter.has_starred_annotation() {
            return;
        }
        let annotation = parameter.annotated_type();
        let tuple = annotation.exact_tuple_instance_spec(db);
        let pack = typevartuple_parameter(db, annotation);
        if tuple.is_none() && pack.is_none() {
            return;
        }

        let mut fixed_arguments = SmallVec::<[usize; 4]>::new();
        let maximum = tuple.as_ref().and_then(|tuple| tuple.len().maximum());
        let mut argument_count = 0;
        let mut first_variable = None;
        let mut last_variable = None;
        let mut first_excess_argument_index = None;

        let mut variable_arguments = self.variable_length_positional_arguments.iter().peekable();
        for (argument_index, argument) in self.argument_matches.iter().enumerate() {
            let match_count = argument.parameters.len();
            let variable_segment =
                variable_arguments.next_if(|(index, _, _)| *index == argument_index);

            for (position, matched) in argument.parameters.iter().enumerate() {
                if matched.index != parameter_index {
                    continue;
                }

                if maximum == Some(argument_count) {
                    first_excess_argument_index = self.get_argument_index(argument_index);
                }

                if variable_segment.is_some_and(|(_, prefix, suffix)| {
                    position >= *prefix && position < match_count.saturating_sub(*suffix)
                }) {
                    if first_variable.is_none() {
                        first_variable = Some(argument_count);
                    }
                    last_variable = Some(argument_count);
                } else if pack.is_some() {
                    fixed_arguments.push(argument_index);
                }

                argument_count += 1;
            }
        }

        let match_pack = |arguments: &mut [MatchedArgument<'db>]| {
            let Some((_, prefix, suffix)) = pack else {
                return;
            };
            // Only guaranteed elements count toward the fixed boundaries. Even if the
            // variable part of a splat matched an earlier parameter, that splat can still
            // change the position of every argument after it.
            let first_open = self
                .variable_length_positional_arguments
                .first()
                .map(|&(index, _, _)| index);
            fixed_arguments.truncate(fixed_arguments.len().saturating_sub(suffix));
            for (position, index) in fixed_arguments.into_iter().skip(prefix).enumerate() {
                let argument = &mut arguments[index];
                if self.arguments.is_variadic(index) {
                    continue;
                }
                // Tuple resizing uses `object` for a symbolic pack element. Keep the raw
                // annotation as the lookup key for this argument's inferred type.
                argument.parameters[0].expected_type = None;
                if first_open.is_none_or(|open| index < open) {
                    argument.typevartuple_index =
                        u32::try_from(position + 1).ok().and_then(NonZeroU32::new);
                }
            }
        };
        let Some(tuple) = tuple else {
            match_pack(&mut self.argument_matches);
            return;
        };
        let argument_length = first_variable
            .zip(last_variable)
            .map_or(TupleLength::Fixed(argument_count), |(first, last)| {
                TupleLength::Variable(first, argument_count.saturating_sub(last + 1))
            });

        if !argument_length.is_variable() && argument_count < tuple.len().minimum() {
            missing.push(ParameterContext::new(parameter, parameter_index, false));
            // TODO: Check matched tuple elements even when required elements are missing.
            return;
        }

        if let Some(maximum) = maximum
            && argument_length.minimum() > maximum
        {
            self.errors.push(BindingError::TooManyPositionalArguments {
                first_excess_argument_index,
                expected_positional_count: self.parameters.positional().count() + maximum,
                provided_positional_count: self.next_positional,
            });
            // TODO: Check matched tuple elements without inferring from excess arguments.
            return;
        }

        let Ok(expected) = tuple.resize(db, env, argument_length) else {
            return;
        };
        let variable_type = expected.variable_element_type(db);
        let mut expected_types = expected.iter_element_types(db);
        for (position, matched) in self
            .argument_matches
            .iter_mut()
            .flat_map(|argument| argument.parameters.iter_mut())
            .filter(|matched| matched.index == parameter_index)
            .enumerate()
        {
            matched.expected_type = if first_variable
                .zip(last_variable)
                .is_some_and(|(first, last)| position > first && position <= last)
            {
                variable_type
            } else {
                expected_types.next()
            };
        }
        match_pack(&mut self.argument_matches);
    }

    fn finish(
        mut self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
    ) -> Box<[MatchedArgument<'db>]> {
        if let Some(first_excess_argument_index) = self.first_excess_positional {
            self.errors.push(BindingError::TooManyPositionalArguments {
                first_excess_argument_index: self.get_argument_index(first_excess_argument_index),
                expected_positional_count: self.parameters.positional().count(),
                provided_positional_count: self.next_positional,
            });
        }

        // For ParamSpec parameters, both *args and **kwargs are required since we don't know
        // what arguments the underlying callable expects. For all other callables, variadic
        // and keyword_variadic parameters are optional.
        let paramspec = self.parameters.as_paramspec();

        let mut missing = vec![];
        for (index, info) in self.parameter_info.iter().enumerate() {
            if info.intersects(ParameterInfo::MATCHED | ParameterInfo::SUPPRESS_MISSING_ERROR) {
                continue;
            }
            let param = &self.parameters[index];
            if paramspec.is_none() && (param.is_variadic() || param.is_keyword_variadic())
                || param.has_default()
            {
                // variadic/keywords and defaulted arguments are not required
                // (unless the parameters represent a ParamSpec)
                continue;
            }
            missing.push(ParameterContext::new(param, index, false));
        }
        self.match_unpacked_variadic(db, env, &mut missing);
        // Callers supply the remaining arguments when they invoke the partial. Defer this
        // check on every match, including retries after overload argument expansion.
        if !self.is_partial_application && !missing.is_empty() {
            self.errors.push(BindingError::MissingArguments {
                parameters: ParameterContexts(missing),
                paramspec,
            });
        }

        self.argument_matches.into_boxed_slice()
    }
}

struct ArgumentTypeChecker<'a, 'db> {
    db: &'db dyn Db,
    env: &'a ProgramEnvironment<'db>,
    signature_type: Type<'db>,
    constructor_kind: Option<ConstructorCallableKind>,
    signature: &'a Signature<'db>,
    arguments: &'a CallArguments<'a, 'db>,
    argument_matches: &'a [MatchedArgument<'db>],
    parameter_tys: &'a mut [Option<Type<'db>>],
    parameter_ty_builders: Vec<Option<UnionBuilder<'db>>>,
    call_expression_tcx: TypeContext<'db>,
    /// Final return type after applying this call's inferred type arguments.
    return_ty: Type<'db>,
    errors: &'a mut Vec<BindingError<'db>>,

    inferable_typevars: TypeVarSet<'db>,

    /// Type arguments inferred before argument validation begins.
    inference: Option<TypeVarInference<'db>>,

    /// Whether validated specializations provided the call's return type. The later
    /// `check_argument_type` pass uses the union-merged specialization, which can reject a call
    /// that is valid under the separate alternatives.
    ///
    /// For example, suppose `Sink[T]` is contravariant, and `ASink` and `BSink` inherit from
    /// `Sink[A]` and `Sink[B]`, respectively. Passing an `ASink & BSink` to a `Sink[T]` parameter
    /// is valid with either `T = A` or `T = B`. But merging those assignments gives `Sink[A | B]`,
    /// which neither intersection member is assignable to. Rechecking that merged specialization
    /// would incorrectly report an argument error after both alternatives have passed validation.
    ///
    /// This flag skips only the merged assignability check; parameter-type bookkeeping and other
    /// argument checks still run. It can be removed once argument validation consistently uses
    /// the separate inference alternatives instead of their merged specialization.
    arguments_validated: bool,

    /// Argument indices for which specialization inference has already produced a sufficiently
    /// precise argument mismatch. We can then silence `check_argument_type` for those arguments to
    /// avoid duplicate diagnostics.
    ///
    /// TODO: Once specialization inference fully owns generic argument validation, this field can
    /// be removed.
    constraint_set_errors: Vec<bool>,
}

/// The formal and actual types associated with one matched argument-parameter pair.
///
/// An unpacked argument can produce multiple relations, each with its own matched parameter and
/// actual element type.
#[derive(Clone, Copy, Debug)]
struct ArgumentRelation<'db> {
    argument_index: usize,

    /// The source argument index, or `None` for a synthetic receiver.
    adjusted_argument_index: Option<usize>,

    matched_parameter: MatchedParameter<'db>,
    declared_type: Type<'db>,
    argument_type: Type<'db>,
    has_starred_annotation: bool,
}

impl<'db> ArgumentRelation<'db> {
    fn new(
        argument_index: usize,
        adjusted_argument_index: Option<usize>,
        parameter: &Parameter<'db>,
        matched_parameter: MatchedParameter<'db>,
        argument_type: Type<'db>,
    ) -> Self {
        Self {
            argument_index,
            adjusted_argument_index,
            matched_parameter,
            declared_type: matched_parameter.declared_type(parameter),
            argument_type,
            has_starred_annotation: parameter.has_starred_annotation(),
        }
    }
}

/// Result of checking only the key type of a keyword-unpack argument.
enum KeywordUnpackKeyTypeCheck<'db> {
    /// The argument type is handled by a more specific path, or does not expose mapping keys.
    NotApplicable,
    /// The argument exposes mapping keys, and they are assignable to `str`.
    Valid,
    /// The argument exposes mapping keys, but the key type is not assignable to `str`.
    Invalid(Type<'db>),
}

/// Validate the key type of a keyword-unpack argument without checking its value type.
fn validate_keyword_unpack_key_type<'db>(
    db: &'db dyn Db,
    env: &ProgramEnvironment<'db>,
    constraints: &ConstraintSetBuilder<'db>,
    argument_type: Type<'db>,
    inferable_typevars: TypeVarSet<'db>,
) -> KeywordUnpackKeyTypeCheck<'db> {
    if matches!(argument_type, Type::TypedDict(_))
        || argument_type.as_paramspec_typevar(db).is_some()
    {
        return KeywordUnpackKeyTypeCheck::NotApplicable;
    }

    let Some((key_type, _)) = argument_type.unpack_keys_and_items(db, env) else {
        return KeywordUnpackKeyTypeCheck::NotApplicable;
    };

    if key_type
        .when_assignable_to(
            db,
            env,
            KnownClass::Str.to_instance(db, env),
            constraints.unlimited(),
            inferable_typevars,
        )
        .is_always_satisfied(db, env, inferable_typevars)
    {
        KeywordUnpackKeyTypeCheck::Valid
    } else {
        KeywordUnpackKeyTypeCheck::Invalid(key_type)
    }
}

impl<'a, 'db> ArgumentTypeChecker<'a, 'db> {
    #[expect(clippy::too_many_arguments)]
    fn new(
        db: &'db dyn Db,
        env: &'a ProgramEnvironment<'db>,
        signature_type: Type<'db>,
        constructor_kind: Option<ConstructorCallableKind>,
        signature: &'a Signature<'db>,
        arguments: &'a CallArguments<'a, 'db>,
        argument_matches: &'a [MatchedArgument<'db>],
        parameter_tys: &'a mut [Option<Type<'db>>],
        call_expression_tcx: TypeContext<'db>,
        errors: &'a mut Vec<BindingError<'db>>,
        inferred: InferredCall<'db>,
    ) -> Self {
        let InferredCall {
            inferable_typevars,
            inference,
            return_ty,
            arguments_validated,
            errors: inference_errors,
            constraint_set_errors,
            ignored_declared_constraints: _,
        } = inferred;
        errors.extend(inference_errors);
        Self {
            db,
            env,
            signature_type,
            constructor_kind,
            signature,
            arguments,
            argument_matches,
            parameter_tys,
            parameter_ty_builders: Vec::new(),
            call_expression_tcx,
            return_ty,
            errors,
            inferable_typevars,
            inference,
            arguments_validated,
            constraint_set_errors,
        }
    }
}

fn enumerate_argument_types<'a, 'db>(
    arguments: &'a CallArguments<'a, 'db>,
) -> impl Iterator<
    Item = (
        usize,
        Option<usize>,
        Argument<'a>,
        &'a CallArgument<'a, 'db>,
    ),
> + 'a {
    let mut iter = arguments.iter().enumerate();
    let mut num_synthetic_args = 0;
    std::iter::from_fn(move || {
        let (argument_index, call_argument) = iter.next()?;
        let argument = call_argument.kind();
        let adjusted_argument_index = if matches!(argument, Argument::Synthetic) {
            // If we are erroring on a synthetic argument, we'll just emit the
            // diagnostic on the entire Call node, since there's no argument node for
            // this argument at the call site
            num_synthetic_args += 1;
            None
        } else {
            // Adjust the argument index to skip synthetic args, which don't appear at
            // the call site and thus won't be in the Call node arguments list.
            Some(argument_index - num_synthetic_args)
        };
        Some((
            argument_index,
            adjusted_argument_index,
            argument,
            call_argument,
        ))
    })
}

/// The return annotation and expected type that constrain argument inference.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, get_size2::GetSize, salsa::SalsaValue)]
struct ReturnTypeContext<'db> {
    return_ty: Type<'db>,
    expected: Type<'db>,
    kind: TypeContextKind,
}

impl<'db> ReturnTypeContext<'db> {
    fn bounds(
        &self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        generic_context: GenericContext<'db>,
    ) -> &'db CandidateSolutions<'db> {
        self.return_ty.assignable_solutions_for_argument_context(
            db,
            env,
            self.expected,
            generic_context.inferable_typevars(db),
        )
    }
}

/// The inputs to parameter specialization for one pass of argument inference.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, salsa::Supertype)]
enum ParameterContextKey<'db> {
    Uninferred(GenericContext<'db>),
    Inferred(TypeVarInference<'db>),
    Explicit(ExplicitParameterContext<'db>),
}

#[salsa::interned(debug, heap_size=ruff_memory_usage::heap_size)]
struct ExplicitParameterContext<'db> {
    #[returns(copy)]
    generic_context: GenericContext<'db>,
    #[returns(copy)]
    program: Program<'db>,
    #[returns(copy)]
    inference: Option<TypeVarInference<'db>>,
    #[returns(copy)]
    return_context: Option<ReturnTypeContext<'db>>,
}

impl<'db> ParameterContextKey<'db> {
    fn new(
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        generic_context: GenericContext<'db>,
        inference: Option<TypeVarInference<'db>>,
        return_context: Option<ReturnTypeContext<'db>>,
    ) -> Self {
        let program = env.program(db);
        if return_context.is_none() {
            let Some(inference) = inference else {
                return Self::Uninferred(generic_context);
            };
            if inference.generic_context(db) == generic_context
                && generic_context.program(db) == program
            {
                return Self::Inferred(inference);
            }
        }
        Self::Explicit(ExplicitParameterContext::new(
            db,
            generic_context,
            program,
            inference,
            return_context,
        ))
    }
}

/// Given the type arguments inferred from a call's arguments and expected return type, returns
/// the specialization of `generic_context` to apply to parameter annotations on the next pass.
fn inferred_parameter_specialization<'db>(
    db: &'db dyn Db,
    env: &ProgramEnvironment<'db>,
    generic_context: GenericContext<'db>,
    inference: TypeVarInference<'db>,
    return_type_solutions: &FxHashMap<BoundTypeVarIdentity<'db>, Type<'db>>,
    return_bounds: Option<&CandidateSolutions<'db>>,
) -> Specialization<'db> {
    // The marker distinguishes unsolved type variables without defaults from gradual types
    // inferred from arguments. Only the former are ignored during fixpoint iteration.
    let unsolved = Type::Dynamic(DynamicType::UnspecializedTypeVar);
    let argument_specialization = inference.merged_specialization_with(db, |typevar, inferred| {
        (inferred.is_none() && typevar.default_type(db).is_none()).then_some(unsolved)
    });

    // TODO: Note that specializing parameter types for type context using this specialization is
    // not strictly correct, as it requires eagerly choosing a solution for a given type variable,
    // which may conflate upper and lower bounds when applied transitively to parameter types
    // in which the type variable may be in invariant or contravariant position. A more correct
    // approach would be to propagate constraint sets as type context, making bidirectional
    // inference constraint-set-aware, or to infer constraint sets directly for argument types,
    // and avoid the need to construct type context before call inference has completed.
    let mut literal_arguments = SmallVec::<[_; 2]>::new();
    let widest = generic_context.specialize_recursive(
        db,
        generic_context
            .variables(db)
            .enumerate()
            .map(|(index, typevar)| {
                let Some(ty) = argument_specialization
                    .get(db, typevar)
                    .filter(|ty| !ty.is_recursive_divergent() && !ty.is_provisional_marker())
                else {
                    return Some(unsolved);
                };
                let promoted = ty.promote(db, env);
                // Context for other arguments must still satisfy the type variable's
                // bound. For example, `Literal["a"]` satisfies `LiteralString`, but
                // promoting it to `str` would violate that bound.
                if let Some(bound) = typevar.typevar(db).upper_bound(db, env)
                    && let bound = bound.apply_specialization(db, argument_specialization)
                    && !promoted.is_assignable_to(db, env, bound)
                {
                    // TODO: Diagnostic recovery can sometimes solve a type variable to
                    // a type incompatible with its bound, and so we avoid using an incompatible
                    // inference as type context.
                    return Some(if ty.is_assignable_to(db, env, bound) {
                        ty
                    } else {
                        bound
                    });
                }
                if promoted != ty && return_type_solutions.contains_key(&typevar.identity(db)) {
                    literal_arguments.push((index, ty));
                }
                Some(promoted)
            }),
    );
    if let Some(bounds) = return_bounds
        && !literal_arguments.is_empty()
    {
        let mut original = widest.types(db).to_vec();
        for (index, ty) in literal_arguments {
            original[index] = ty;
        }
        bounds.promote_for_argument_context(
            db,
            env,
            generic_context.specialize(db, original),
            widest,
        )
    } else {
        widest
    }
}

/// Combines the expected return type and the type arguments inferred so far
/// into the context for the next argument-inference pass.
fn parameter_context_specialization<'db>(
    db: &'db dyn Db,
    env: &ProgramEnvironment<'db>,
    generic_context: GenericContext<'db>,
    inference: Option<TypeVarInference<'db>>,
    return_context: Option<ReturnTypeContext<'db>>,
) -> ArgumentContextSpecialization<'db> {
    let mut return_type_solutions: FxHashMap<BoundTypeVarIdentity<'db>, Type<'db>> =
        FxHashMap::default();
    let return_bounds = return_context.map(|context| context.bounds(db, env, generic_context));
    if let Some(bounds) = return_bounds
        && let Solutions::Constrained(solutions) = bounds.solve_for_argument_context(db, env)
    {
        for solution in solutions.into_vec() {
            for binding in solution.solved_typevars {
                let identity = binding.bound_typevar.identity(db);
                return_type_solutions
                    .entry(identity)
                    .and_modify(|existing| {
                        *existing =
                            UnionType::from_two_elements(db, env, *existing, binding.solution);
                    })
                    .or_insert(binding.solution);
            }
        }
    }

    let specialization = if let Some(inference) = inference {
        inferred_parameter_specialization(
            db,
            env,
            generic_context,
            inference,
            &return_type_solutions,
            return_bounds,
        )
    } else {
        // Mark variables without a solution so the concrete parts of the parameter type can
        // still provide context for argument inference.
        generic_context.specialize_recursive(
            db,
            generic_context.variables(db).map(|typevar| {
                Some(
                    return_type_solutions
                        .get(&typevar.identity(db))
                        .copied()
                        .unwrap_or(Type::Dynamic(DynamicType::UnspecializedTypeVar)),
                )
            }),
        )
    };

    let kinds = specialization
        .generic_context(db)
        .variables(db)
        .map(|typevar| {
            let identity = typevar.identity(db);
            let Some(&return_ty) = return_type_solutions.get(&identity) else {
                return inference
                    .is_some_and(|inference| inference.has_inferred_type(db, identity))
                    .then_some(TypeContextKind::Inferred);
            };

            let kind = return_context?.kind;

            // Propagate the type context as originating from an annotated assignment only if the
            // annotated type directly specialized the type variable.
            if kind == TypeContextKind::annotated_assignment()
                && specialization.get(db, typevar) != Some(return_ty)
            {
                return Some(TypeContextKind::preference());
            }

            Some(kind)
        })
        .collect();

    ArgumentContextSpecialization {
        specialization,
        kinds,
    }
}

/// Inputs to generic inference, including the source and strength of any
/// constraint supplied by the expected return type.
#[salsa::interned(debug, heap_size=ruff_memory_usage::heap_size)]
struct GenericArguments<'db> {
    #[returns(copy)]
    context: GenericContext<'db>,
    #[returns(copy)]
    return_ty: Type<'db>,
    #[returns(copy)]
    tcx: TypeContext<'db>,
    #[returns(deref)]
    relations: Box<[(Type<'db>, Type<'db>)]>,
}

/// What two calls with the same generic inference inputs can share.
/// Argument validation and diagnostics still belong to each call site.
#[derive(Clone, Copy, Debug, Eq, PartialEq, get_size2::GetSize, salsa::SalsaValue)]
enum GenericSolution<'db> {
    /// The expected return type was incompatible. Retry with just argument evidence.
    Retry,
    /// A single specialization determines the return type independently of the arguments.
    Merged(TypeVarInference<'db>, Type<'db>),
    /// The caller must check its own arguments to choose between correlated alternatives.
    Alternatives(TypeVarInference<'db>, Option<(Type<'db>, Type<'db>)>),
}

/// Solve the location-independent part of a generic call. A cycle or an error that
/// needs an argument location falls back to inference with the original arguments.
#[salsa::tracked(
    returns(copy),
    cycle_result=|_, _, _| None,
    heap_size=ruff_memory_usage::heap_size
)]
fn infer_generic_arguments<'db>(
    db: &'db dyn Db,
    arguments: GenericArguments<'db>,
) -> Option<GenericSolution<'db>> {
    let context = arguments.context(db);
    let env = &ProgramEnvironment::from_program(context.program(db));
    let constraints = &ConstraintSetBuilder::new();
    let mut builder = SpecializationBuilder::new(db, env, constraints, context);
    let relations = arguments.relations(db);
    for &(formal, actual) in relations {
        builder.infer(formal, actual).ok()?;
    }
    let return_ty = arguments.return_ty(db);
    let tcx = arguments.tcx(db);
    // Intersecting with return constraints cannot make the argument constraints satisfiable.
    // Retry without the expected type to recover a specialization for diagnostics.
    if tcx.expected_type().is_some() && builder.is_trivially_never_satisfied() {
        return Some(GenericSolution::Retry);
    }
    let return_context = infer_return_constraints(
        db,
        env,
        &mut builder,
        context.inferable_typevars(db),
        return_ty,
        tcx,
    );
    let report = if return_context.is_some() {
        ReportDiagnostics::No
    } else {
        ReportDiagnostics::Yes
    };
    let choose = |_: BoundTypeVarInstance<'db>, bounds: Option<&CandidateTypeVarSolution<'db>>| {
        bounds.map(|bounds| {
            CallInference::solve_typevar(
                db,
                env,
                return_ty,
                constraints,
                bounds,
                tcx.should_prefer_expected_type(),
            )
        })
    };
    let inference = match builder.build_inference_with(report, choose) {
        Ok(inference) => inference,
        Err(_) if return_context.is_some() => return Some(GenericSolution::Retry),
        // Even if the constraints are unsatisfiable, the arguments can yield a
        // partial specialization. With no solver errors there are no locations to recover.
        Err(errors) if errors.is_empty() => {
            builder.build_diagnostic_inference_with(relations.iter().copied(), choose)
        }
        Err(_) => return None,
    };
    if matches!(
        inference.solutions(db),
        TypeVarInferenceSolutions::Alternatives(_)
    ) {
        return Some(GenericSolution::Alternatives(inference, return_context));
    }

    let selected = return_ty.apply_specialization(db, inference.merged_specialization(db));
    if matches_return_context(
        db,
        env,
        inference,
        return_ty,
        selected,
        false,
        return_context,
    ) {
        Some(GenericSolution::Merged(inference, selected))
    } else {
        Some(GenericSolution::Retry)
    }
}

/// Check the selected specialization against the same type that supplied the constraints.
fn matches_return_context<'db>(
    db: &'db dyn Db,
    env: &ProgramEnvironment<'db>,
    inference: TypeVarInference<'db>,
    return_ty: Type<'db>,
    selected: Type<'db>,
    arguments_validated: bool,
    return_context: Option<(Type<'db>, Type<'db>)>,
) -> bool {
    let Some((contextual_return_ty, tcx)) = return_context else {
        return true;
    };
    // An unchecked merge may still contain union members discarded when constraining
    // the return type. Validate just the members that contributed constraints.
    let selected = if arguments_validated || contextual_return_ty == return_ty {
        selected
    } else {
        contextual_return_ty.apply_specialization(db, inference.merged_specialization(db))
    };
    selected.is_assignable_to(db, env, tcx)
}

/// Add constraints from the expected type and retain the narrowed pair for validation.
fn infer_return_constraints<'db>(
    db: &'db dyn Db,
    env: &ProgramEnvironment<'db>,
    builder: &mut SpecializationBuilder<'db, '_>,
    inferable: TypeVarSet<'db>,
    return_ty: Type<'db>,
    context: TypeContext<'db>,
) -> Option<(Type<'db>, Type<'db>)> {
    let tcx = context.expected_type()?;
    let return_ty = return_ty
        .discard_disjoint_union_elements(db, env, tcx, inferable)
        .or_never();
    let tcx = tcx
        .discard_disjoint_union_elements(db, env, return_ty, inferable)
        .or_never();
    let provenance = if context.kind() == TypeContextKind::Validity {
        ConstraintProvenance::VALIDITY
    } else {
        ConstraintProvenance::DECLARED
    };
    builder.record_return_context(return_ty, tcx, provenance);
    Some((return_ty, tcx))
}

/// Completed inference and its diagnostics, passed together to argument validation.
/// The suppression flags correspond to the retained errors, including after a retry.
struct InferredCall<'db> {
    /// Type variables from the signature that this call is allowed to solve.
    inferable_typevars: TypeVarSet<'db>,
    /// Inferred type arguments, or `None` when the signature is not generic.
    inference: Option<TypeVarInference<'db>>,
    return_ty: Type<'db>,
    /// Whether inference has checked argument assignability for the selected return type.
    arguments_validated: bool,
    /// Whether the solver retried without the declared type.
    ignored_declared_constraints: bool,
    /// Inference errors retained after any retry without the expected return type.
    errors: Vec<BindingError<'db>>,
    /// Flags indexed by call argument, including synthetic receivers, to suppress duplicate errors.
    constraint_set_errors: Vec<bool>,
}

/// Fixed inputs used to infer a call before its arguments are validated.
/// No validation result can be written through this object.
struct CallInference<'a, 'db> {
    db: &'db dyn Db,
    env: &'a ProgramEnvironment<'db>,
    /// Signature used for argument matching, before this call's specialization.
    signature: &'a Signature<'db>,
    /// Argument types for each available type context, including synthetic receivers.
    arguments: &'a CallArguments<'a, 'db>,
    /// Parameter matches indexed by `arguments`; unpacked arguments can match multiple parameters.
    argument_matches: &'a [MatchedArgument<'db>],
    /// Expected result type used to prefer solutions compatible with the argument evidence.
    call_expression_tcx: TypeContext<'db>,
    /// Return type before applying this call's inferred type arguments.
    return_ty: Type<'db>,
    /// Whether a partial may leave variadic arguments for a later call.
    is_partial_application: bool,
    is_constructor: bool,
    /// Type variables from the signature that this call is allowed to solve.
    inferable_typevars: TypeVarSet<'db>,
}

impl<'a, 'db> CallInference<'a, 'db> {
    fn new(
        db: &'db dyn Db,
        env: &'a ProgramEnvironment<'db>,
        binding: &'a Binding<'db>,
        arguments: &'a CallArguments<'a, 'db>,
        call_expression_tcx: TypeContext<'db>,
    ) -> Self {
        Self {
            db,
            env,
            signature: &binding.signature,
            arguments,
            argument_matches: &binding.argument_matches,
            call_expression_tcx,
            return_ty: binding.return_ty,
            is_partial_application: binding.is_partial_application,
            is_constructor: binding.constructor_context.is_some(),
            inferable_typevars: binding
                .signature
                .generic_context
                .map_or(TypeVarSet::None, |context| context.inferable_typevars(db)),
        }
    }

    /// Yields the effective formal and actual types for each matched argument-parameter pair.
    ///
    /// Gradual variadic parameters do not contribute constraints. For unpacked tuple parameters,
    /// the matched parameter can provide a more specific formal type for the corresponding element.
    fn argument_relations(&self) -> impl Iterator<Item = ArgumentRelation<'db>> + 'a {
        let parameters: &'a Parameters<'db> = self.signature.parameters();
        let argument_matches: &'a [MatchedArgument<'db>] = self.argument_matches;

        enumerate_argument_types(self.arguments).flat_map(
            move |(argument_index, adjusted_argument_index, _, argument_types)| {
                argument_matches[argument_index]
                    .iter()
                    .filter_map(move |matched_parameter| {
                        let parameter_index = matched_parameter.index;
                        if ArgumentTypeChecker::is_gradual_variadic_parameter(
                            parameters,
                            parameter_index,
                        ) {
                            return None;
                        }

                        let parameter = &parameters[parameter_index];
                        let argument_type = argument_types.matched_type(
                            matched_parameter.argument_context_type(parameter),
                            matched_parameter.argument_type,
                        )?;

                        Some(ArgumentRelation::new(
                            argument_index,
                            adjusted_argument_index,
                            parameter,
                            matched_parameter,
                            argument_type,
                        ))
                    })
            },
        )
    }
}

impl<'db> ArgumentTypeChecker<'_, 'db> {
    /// Returns the source callable whose parameters supplied a `ParamSpec` specialization.
    ///
    /// Forwarded arguments are checked against the wrapped callable, not the wrapper's
    /// `Callable[P, R]` parameter. Retaining that callable also lets diagnostics account for bound
    /// receivers and leading parameters consumed by `Concatenate`.
    ///
    /// Return `None` when the callback has no source declaration, so diagnostics can fall back to
    /// the forwarding function's actual variadic parameter instead of an unrelated parameter.
    /// Callable objects and constructors use their existing bindings to preserve the active
    /// constructor stage and any consumed receiver.
    /// A `functools.partial` also requires accounting for arguments that were supplied before the
    /// remaining signature was forwarded.
    ///
    /// ```python
    /// from typing import Callable
    ///
    /// def wrapper[**P](fn: Callable[P, None], *args: P.args, **kwargs: P.kwargs): ...
    /// def target(*, value: int) -> None: ...
    /// wrapper(target, value="bad")  # The parameter source is `target`.
    /// ```
    fn paramspec_parameter_source(
        &self,
        paramspec: BoundTypeVarInstance<'db>,
        overload_index: usize,
    ) -> Option<ForwardedParameterSource<'db>> {
        let db = self.db;
        let env = self.env;

        // TODO: Track which callback supplied the inferred parameter list. With repeated
        // ParamSpecs, a later callback can determine the signature, so selecting the first
        // callback can point a diagnostic at an unrelated parameter declaration. Fall back to
        // the forwarding function's parameter when no single source can be identified.
        enumerate_argument_types(self.arguments).find_map(
            |(argument_index, _, argument, argument_types)| {
                if matches!(argument, Argument::Synthetic) {
                    return None;
                }

                self.argument_matches[argument_index]
                    .iter()
                    .find_map(|matched_parameter| {
                        let parameter = &self.signature.parameters()[matched_parameter.index];
                        let declared_type = matched_parameter.declared_type(parameter);
                        let argument_type = if matches!(argument, Argument::Variadic) {
                            matched_parameter.argument_type?
                        } else {
                            argument_types.source_types().get_for_declared_type(
                                matched_parameter.argument_context_type(parameter),
                            )
                        };
                        let paramspec_prefix_len = |candidate: Type<'db>| {
                            candidate
                                .try_upcast_to_callable(db, env)?
                                .iter()
                                .find_map(|callable| {
                                    callable.signatures(db).iter().find_map(|signature| {
                                        let (prefix, declared_paramspec) =
                                            signature.parameters().as_paramspec_with_prefix()?;
                                        (declared_paramspec == paramspec).then_some(prefix.len())
                                    })
                                })
                        };
                        let prefix_len =
                            if let Type::Union(union) = declared_type.resolve_type_alias(db) {
                                union.elements(db).iter().find_map(|candidate| {
                                    let specialized_candidate = candidate
                                        .apply_optional_specialization(
                                            db,
                                            self.merged_specialization(),
                                        );
                                    argument_type
                                        .is_assignable_to(db, env, specialized_candidate)
                                        .then_some(*candidate)
                                        .and_then(paramspec_prefix_len)
                                })
                            } else {
                                paramspec_prefix_len(declared_type)
                            }?;
                        let (source_type, partial_signature) = match argument_type {
                            Type::KnownInstance(
                                KnownInstanceType::FunctoolsPartial(partial)
                                | KnownInstanceType::FunctoolsPartialCall(partial),
                            ) => {
                                let signatures = &partial.partial(db).signatures(db).overloads;
                                (
                                    partial.wrapped(db).inner(db),
                                    signatures
                                        .iter()
                                        .find(|signature| {
                                            signature.source_overload_index()
                                                == Some(overload_index)
                                        })
                                        .or_else(|| signatures.get(overload_index)),
                                )
                            }
                            _ => (argument_type, None),
                        };
                        let argument_bindings = source_type.bindings(db, env);
                        let callable = argument_bindings.single_item()?.callable();
                        let (function, is_bound_method) = match callable.signature_type {
                            Type::FunctionLiteral(function) => (function, false),
                            Type::BoundMethod(method) => (method.function(db)?, true),
                            _ => return None,
                        };
                        let source_binding = callable
                            .overloads()
                            .iter()
                            .find(|binding| binding.source_overload_index() == overload_index)
                            .or_else(|| callable.overloads().get(overload_index))
                            .or_else(|| callable.overloads().first());
                        let overload_index =
                            source_binding.map_or(overload_index, Binding::source_overload_index);
                        let source_parameter_index_offset = source_binding
                            .map_or(0, |binding| binding.source_parameter_index_offset)
                            + usize::from(callable.bound_type.is_some());
                        let source_parameter_index_offset =
                            partial_signature
                                .zip(source_binding)
                                .and_then(|(partial_signature, source_binding)| {
                                    let definition = partial_signature
                                        .parameters()
                                        .iter()
                                        .find_map(Parameter::definition)?;
                                    source_binding.signature.parameters().iter().position(
                                        |parameter| parameter.definition() == Some(definition),
                                    )
                                })
                                .map_or(source_parameter_index_offset, |index| {
                                    index.max(source_parameter_index_offset)
                                });

                        Some(ForwardedParameterSource {
                            function,
                            is_bound_method,
                            parameter_index_offset: prefix_len + source_parameter_index_offset,
                            overload_index,
                        })
                    })
            },
        )
    }

    fn merged_specialization(&self) -> Option<Specialization<'db>> {
        let db = self.db;
        self.inference
            .map(|inference| inference.merged_specialization(db))
    }
}

impl<'db> CallInference<'_, 'db> {
    /// Conservatively checks whether two inferred returns differ in an invariant component.
    /// Matching tuple positions and generic arguments can vary independently of fixed mutable
    /// components, as in `tuple[A, list[int]]` versus `tuple[B, list[int]]`.
    fn has_invariant_return_difference(
        &self,
        left: Type<'db>,
        right: Type<'db>,
        visitor: &PairVisitor<'db, (), bool>,
    ) -> bool {
        let db = self.db;
        let env = self.env;
        let left = left.resolve_type_alias(db);
        let right = right.resolve_type_alias(db);
        if left == right {
            return false;
        }
        visitor.visit(db, (left, right), || {
            let class_specialization = |ty| match ty {
                Type::GenericAlias(alias) => Some((alias.origin(db), alias.specialization(db))),
                Type::NominalInstance(_) => ty.class_specialization(db, env),
                // A pending protocol materialization affects its members, not just its arguments.
                Type::ProtocolInstance(protocol) if protocol.materialization_kind(db).is_none() => {
                    ty.class_specialization(db, env)
                }
                _ => None,
            };
            let has_invariant_component = |ty| {
                any_over_type_expanding_aliases(db, env, ty, |nested| {
                    // TypedDict fields and protocol members can be invariant without generic
                    // parameters. Treat distinct structural types conservatively without forcing
                    // their lazy definitions: even a read-only member can contain a mutable value.
                    // Callables can also capture state linking their inputs and outputs: a closure
                    // that remembers its first argument can have type `(A) -> A` or `(B) -> B`,
                    // but giving it both signatures would let it store an A and return it as a B.
                    matches!(
                        nested,
                        Type::TypedDict(_)
                            | Type::ProtocolInstance(_)
                            | Type::Callable(_)
                            | Type::FunctionLiteral(_)
                            | Type::BoundMethod(_)
                            | Type::KnownBoundMethod(_)
                            | Type::KnownInstance(
                                KnownInstanceType::FunctoolsPartial(_)
                                    | KnownInstanceType::FunctoolsPartialCall(_)
                                    | KnownInstanceType::MethodWrapper(_)
                            )
                    ) || class_specialization(nested).is_some_and(|(_, specialization)| {
                        specialization
                            .generic_context(db)
                            .variables(db)
                            .any(|variable| variable.variance(db) == TypeVarVariance::Invariant)
                    })
                })
            };
            if !has_invariant_component(left) && !has_invariant_component(right) {
                return false;
            }

            if left.is_union() || right.is_union() {
                // Immutable union members can vary when all invariant-bearing members agree
                // as whole types. For example, `P` and `P | int` share the same protocol `P`.
                // Do not just check that one union contains the other: comparing `list[A] | list[B]`
                // with each of `list[A]` and `list[B]` must still detect the incompatible lists.
                let invariant_elements = |ty| {
                    let elements = match ty {
                        Type::Union(union) => union.elements(db),
                        _ => std::slice::from_ref(&ty),
                    };
                    elements
                        .iter()
                        .copied()
                        .filter(|&element| has_invariant_component(element))
                        .collect::<FxHashSet<_>>()
                };
                return invariant_elements(left) != invariant_elements(right);
            }

            if let (Some(left), Some(right)) = (
                left.exact_tuple_instance_spec(db),
                right.exact_tuple_instance_spec(db),
            ) && let (TupleSpec::Fixed(left), TupleSpec::Fixed(right)) = (&*left, &*right)
                && left.len() == right.len()
            {
                return left.iter_all_elements().zip(right.iter_all_elements()).any(
                    |(left, right)| self.has_invariant_return_difference(left, right, visitor),
                );
            }

            if matches!(
                (left, right),
                (Type::NominalInstance(_), Type::NominalInstance(_))
                    | (Type::GenericAlias(_), Type::GenericAlias(_))
                    | (Type::ProtocolInstance(_), Type::ProtocolInstance(_))
            ) && let (Some((left_class, left)), Some((right_class, right))) =
                (class_specialization(left), class_specialization(right))
                && left_class == right_class
                && left.generic_context(db) == right.generic_context(db)
                && left.materialization_kind(db) == right.materialization_kind(db)
                && left.tuple(db).is_none()
                && right.tuple(db).is_none()
            {
                return left
                    .generic_context(db)
                    .variables(db)
                    .zip(left.types(db).iter().zip(right.types(db)))
                    .any(|(variable, (&left, &right))| {
                        if variable.variance(db) == TypeVarVariance::Invariant {
                            left != right
                        } else {
                            self.has_invariant_return_difference(left, right, visitor)
                        }
                    });
            }

            // Do not match invariant descendants by membership alone. In particular, union
            // alternatives can correlate the same mutable types with different sibling types.
            true
        })
    }

    /// Chooses the return type of a call, potentially correlating multiple compatible specializations.
    ///
    /// This method also returns a flag indicating whether the call arguments were validated against
    /// the relevant specializations. If it is `false`, the caller must validate the arguments
    /// against the merged specialization and report any relevant diagnostics.
    fn select_return_type(&self, inference: TypeVarInference<'db>) -> (Type<'db>, bool) {
        let db = self.db;
        let env = self.env;

        let merged_specialization = inference.merged_specialization(db);
        let specialize_return_ty = |specialization: Specialization<'db>| {
            self.return_ty.apply_specialization(db, specialization)
        };

        // TODO: Project correlated alternatives through constructor stages and partial signatures.
        // Their remaining parameters and return types must use the same specialization.
        if self.is_partial_application || self.is_constructor {
            return (specialize_return_ty(merged_specialization), false);
        }
        let TypeVarInferenceSolutions::Alternatives(alternatives) = inference.solutions(db) else {
            // `Single` already has the same specialization under either projection.
            return (specialize_return_ty(merged_specialization), false);
        };
        let resolved_type = |binding| match binding {
            SolutionType::Resolved(ty) => Some(ty),
            SolutionType::Unresolved(_) => None,
        };
        let generic_context = inference.generic_context(db);
        // TODO: Account for variadic-tuple bindings when refining returns. For `ParamSpec`,
        // support non-callable returns and account for shared state in nested returns such as
        // `Callable[P, Callable[P, R]]`.
        // In particular, `Callable[P, R]` can capture state linking its inputs and output.
        if generic_context
            .variables(db)
            .any(|variable| variable.is_typevartuple(db))
        {
            return (specialize_return_ty(merged_specialization), false);
        }
        // TODO: Check forwarded arguments against each overload before refining the return.
        // An overload can match the callback type but require an argument the caller omitted.
        if generic_context_has_paramspec(db, generic_context)
            && (self
                .signature
                .parameters()
                .as_paramspec_with_prefix()
                .is_some()
                || !matches!(self.return_ty.resolve_type_alias(db), Type::Callable(_)))
        {
            return (specialize_return_ty(merged_specialization), false);
        }
        // An unresolved dependency does not make an alternative invalid. Keep the merged fallback
        // for the whole call rather than silently dropping that sibling.
        // Unresolved bindings can contain cycles, so none may reach recursive specialization.
        if alternatives.iter().any(|types| {
            types
                .iter()
                .flatten()
                .any(|binding| matches!(binding, SolutionType::Unresolved(_)))
        }) {
            return (specialize_return_ty(merged_specialization), false);
        }
        let return_variables: SmallVec<[_; 4]> = generic_context
            .variables(db)
            .enumerate()
            .filter(|(_, variable)| {
                any_over_type_expanding_aliases(db, env, self.return_ty, |ty| {
                    typevar_identity_for_inference(db, ty) == Some(variable.identity(db))
                })
            })
            .collect();
        let mut can_intersect = true;
        // A return variable missing from every alternative can use its default (or `Unknown`)
        // while other variables refine the return. The resulting specializations must still
        // validate every argument. Partial bindings still require the fallback.
        for &(index, variable) in &return_variables {
            if alternatives.iter().all(|types| types[index].is_some()) {
                continue;
            }
            if !matches!(
                variable.kind(db),
                TypeVarKind::LegacyTypeVar | TypeVarKind::Pep695TypeVar
            ) {
                return (specialize_return_ty(merged_specialization), false);
            }

            if alternatives.iter().any(|types| types[index].is_some()) {
                can_intersect = false;
            }
        }

        // Apply defaults separately in each alternative, preserving dependencies such as
        // `U = list[T]` before validating arguments or projecting the return type.
        let specializations = Vec::from_iter(alternatives.iter().map(|types| {
            generic_context.specialize_recursive(
                db,
                types.iter().map(|binding| binding.and_then(resolved_type)),
            )
        }));

        let is_compatible_return = |ty: Type<'db>| {
            let expected_return = self.call_expression_tcx.expected_type().filter(|_| {
                matches!(
                    self.call_expression_tcx.kind(),
                    TypeContextKind::Expected { .. } | TypeContextKind::CollectionPeer
                )
            });

            expected_return
                .is_none_or(|expected_return| ty.is_assignable_to(db, env, expected_return))
        };

        // Prefer the correlated return specialization if it is compatible with the expected type.
        let intersected_return = can_intersect
            .then(|| self.intersect_specialized_returns(&specializations, &return_variables))
            .flatten();

        if let Some(intersected_return) = intersected_return
            && is_compatible_return(intersected_return)
        {
            return (intersected_return, true);
        }

        // Otherwise, infer the merged specialization if it is compatible.
        let accepts_merged_arguments = self.accepts_arguments(merged_specialization);
        if accepts_merged_arguments {
            let merged_return = specialize_return_ty(merged_specialization);

            if is_compatible_return(merged_return) {
                return (merged_return, true);
            }
        }

        // If the merged specialization is incompatible, infer the union of all compatible
        // return specializations.
        //
        // TODO: We could attempt to intersect the alternatives that are compatible with the
        // expected type. However, generic call narrowing means we do not have access to the full
        // expected type here.
        let mut compatible_returns = Vec::new();
        let mut fallback_returns = Vec::new();
        let arguments_validated = intersected_return.is_some() || accepts_merged_arguments;
        let mut budget = ProjectionTypeBudget::new(SolutionBudget::default().type_terms);
        for specialization in specializations {
            if !self.accepts_arguments(specialization) {
                continue;
            }

            let ty = specialize_return_ty(specialization);
            if budget.charge_type(db, ty).is_err() {
                let fallback = intersected_return
                    .unwrap_or_else(|| specialize_return_ty(merged_specialization));
                return (fallback, arguments_validated);
            }

            if is_compatible_return(ty) {
                compatible_returns.push(ty);
            } else if !arguments_validated && compatible_returns.is_empty() {
                // If no return fits the expected type, fall back to argument-compatible
                // specializations for diagnostics.
                fallback_returns.push(ty);
            }
        }

        if !compatible_returns.is_empty() {
            (UnionType::from_elements(db, env, compatible_returns), true)
        } else if !fallback_returns.is_empty() {
            (UnionType::from_elements(db, env, fallback_returns), true)
        } else {
            let fallback =
                intersected_return.unwrap_or_else(|| specialize_return_ty(merged_specialization));
            (fallback, arguments_validated)
        }
    }

    /// Intersects the specialized return types when they can hold simultaneously for the same call.
    fn intersect_specialized_returns(
        &self,
        specializations: &[Specialization<'db>],
        return_variables: &[(usize, BoundTypeVarInstance<'db>)],
    ) -> Option<Type<'db>> {
        let db = self.db;
        let env = self.env;

        let mentions_inferable = |ty| {
            any_over_type_expanding_aliases(db, env, ty, |nested| {
                typevar_identity_for_inference(db, nested)
                    .is_some_and(|identity| identity.is_inferable(db, self.inferable_typevars))
            })
        };
        let relations: Vec<_> = self
            .argument_relations()
            .map(|relation| {
                let contributes_to_inference = [relation.declared_type, relation.argument_type]
                    .into_iter()
                    .any(mentions_inferable);
                (relation, contributes_to_inference)
            })
            .collect();

        let mut validated = Vec::with_capacity(specializations.len());
        let mut returns = Vec::with_capacity(specializations.len());
        let mut budget = ProjectionTypeBudget::new(SolutionBudget::default().type_terms);
        'specializations: for &specialization in specializations {
            // Recheck the original relations, including requirements that recursive protocol
            // inference may omit.
            for (relation, contributes_to_inference) in &relations {
                let actual = relation
                    .argument_type
                    .apply_specialization(db, specialization);
                let formal = relation
                    .declared_type
                    .apply_specialization(db, specialization);
                let accepts = if *contributes_to_inference {
                    // Gradual assignability alone can accept different materializations in
                    // each alternative: `Any` matching both `int` and `str` does not prove
                    // that the argument has type `int & str`.
                    // Generic callbacks can match through a specialization of their own
                    // type variables.
                    // TODO: If the constraint solver tracks internally which paths depend on
                    // gradual evidence, then we shouldn't need to re-check for that here.
                    // TODO: Ordinary callable subtyping can match a later, shadowed overload.
                    // Account for overload order before intersecting the inferred returns.
                    actual.is_constraint_set_subtype_of(db, env, formal)
                } else {
                    actual.is_assignable_to(db, env, formal)
                };
                if !accepts {
                    // A captured parameter like `x: Any` can fail the subtype check even
                    // against itself. Prefer the merged fallback to dropping a valid signature.
                    if *contributes_to_inference
                        && return_variables.iter().any(|&(index, variable)| {
                            variable.is_paramspec(db)
                                && !specialization.types(db)[index].is_fully_static(db, env)
                        })
                        && self.accepts_arguments(specialization)
                    {
                        return None;
                    }
                    continue 'specializations;
                }
            }
            validated.push(specialization);

            let return_ty = self.return_ty.apply_specialization(db, specialization);
            budget.charge_type(db, return_ty).ok()?;
            // Expose aliased unions to the intersection constructor's expansion budget.
            returns.push(match return_ty.resolve_type_alias(db) {
                Type::Union(union) => union.expand_aliases(db, env),
                ty => ty,
            });
        }

        let bindings = |index: usize| {
            validated
                .iter()
                .map(move |specialization| specialization.types(db)[index])
        };

        // TODO: Remove this fallback once callable subtyping checks every specialization
        // of a generic target. The subtype check below can currently discard a generic
        // signature in favor of one that accepts fewer calls.
        if return_variables.iter().any(|&(index, variable)| {
            variable.is_paramspec(db)
                && !bindings(index).all_equal()
                && bindings(index).any(|binding| paramspec_has_generic_signature(db, binding))
        }) {
            return None;
        }

        // If one valid specialization's return type is a subtype of all the others, use it
        // directly. For example, `int` can be selected over `int | list[int]`, even though the
        // invariant-type check below would otherwise prevent intersecting them. Compare complete
        // return types: substituting a narrower type argument can produce an incomparable
        // (`list[T]`) or wider (`Callable[[T], None]`) return type.
        //
        // Find a candidate in one pass, then check it against every return type; two
        // incomparable returns may still have a later return that is a subtype of both.
        let mut candidate = *returns.first()?;
        for &return_ty in returns.iter().skip(1) {
            if return_ty != candidate && return_ty.is_subtype_of(db, env, candidate) {
                candidate = return_ty;
            }
        }
        if returns
            .iter()
            .all(|&return_ty| candidate == return_ty || candidate.is_subtype_of(db, env, return_ty))
        {
            return Some(candidate);
        }

        // A fresh invariant container can receive its specialization from context: the same
        // expression `[]` is valid as either `list[A]` or `list[B]`. These typings make different,
        // mutually exclusive choices for the allocated list's static element type, rather than
        // establish simultaneous properties of one returned value. Their intersection is `Never`,
        // which would incorrectly imply that the function cannot return.
        // Apply this check only to valid specializations: a rejected sibling cannot prevent a
        // single remaining specialization from providing its own return type.
        // Combine the return variances of all variables whose bindings differ: `Callable[[T], U]`
        // can capture state linking its input and output even though neither variable is invariant
        // on its own. Output-only callables can still refine their covariant return types.
        let mut variance = TypeVarVariance::Bivariant;
        let invariant_visitor = PairVisitor::new(true);
        let mut remaining_comparisons = SolutionBudget::default().visits;
        let has_invariant_difference = return_variables.iter().any(|&(index, variable)| {
            let types = bindings(index).unique();
            if types.clone().all_equal() {
                return false;
            }
            variance = variance.join(
                self.return_ty
                    .variance_of(db, env, variable.identity(db))
                    .evaluate(db),
            );
            if variance == TypeVarVariance::Invariant {
                return true;
            }
            // ParamSpec bindings use callable types to represent parameter lists. The pairwise
            // check would treat those callables as potentially stateful.
            if variable.is_paramspec(db) {
                return false;
            }
            // Whole-union comparisons are more conservative than tuple decomposition,
            // so compatibility with one alternative is not transitive. Check every
            // pair, falling back conservatively if the quadratic work exceeds budget.
            types.array_combinations().any(|[left, right]| {
                let Some(remaining) = remaining_comparisons.checked_sub(1) else {
                    return true;
                };
                remaining_comparisons = remaining;
                self.has_invariant_return_difference(left, right, &invariant_visitor)
            })
        });

        if has_invariant_difference {
            return None;
        }

        IntersectionType::bounded_from_elements(db, env, returns)
    }

    fn accepts_arguments(&self, specialization: Specialization<'db>) -> bool {
        let db = self.db;
        self.argument_relations().all(|relation| {
            let actual = relation
                .argument_type
                .apply_specialization(db, specialization);
            let formal = relation
                .declared_type
                .apply_specialization(db, specialization);
            actual.is_assignable_to(db, self.env, formal)
        })
    }

    /// Prefer the element type of a list passed to `T | list[T]`. A sibling
    /// or the expected return type can require the list itself to be `T`.
    /// Try all restrictions together, falling back to the original parameters
    /// if the resulting specialization doesn't work for the whole call.
    fn infer_structured(
        &self,
        constraints: &ConstraintSetBuilder<'db>,
    ) -> Option<InferredCall<'db>> {
        self.signature.generic_context?;
        let db = self.db;
        let env = self.env;
        let vars = self.inferable_typevars;
        let mut restricted = None;
        let matches = self.argument_matches.iter().zip(self.arguments.iter());
        for (index, (matched, argument)) in matches.enumerate() {
            for (i, param) in matched.iter().enumerate() {
                let parameter = &self.signature.parameters()[param.index];
                let formal = param
                    .declared_type(parameter)
                    .expand_top_level_aliases(db, env);
                let Some(union) = formal.as_union() else {
                    continue;
                };
                let Some(actual) = argument
                    .matched_type(param.argument_context_type(parameter), param.argument_type)
                else {
                    continue;
                };
                // In T | list[T] | list[U], removing T still lets the same list bind U.
                // Narrowing T in a purely contravariant return would widen the result.
                let mut bare = SmallVec::<[_; 1]>::new();
                for &member in union.elements(db) {
                    if let Some(var) = member.as_typevar()
                        && var.is_inferable(db, vars)
                        && let Some(nested) = nested_members(db, env, formal, var)
                        && self.can_match(constraints, actual, nested)
                        && self
                            .return_ty
                            .variance_of(db, env, var.identity(db))
                            .evaluate(db)
                            != TypeVarVariance::Contravariant
                    {
                        bare.push(member);
                    }
                }
                if !bare.is_empty() {
                    let matches = restricted.get_or_insert_with(|| self.argument_matches.to_vec());
                    matches[index].parameters[i]
                        .restrict_to(actual, union.filter(db, |member| !bare.contains(member)));
                }
            }
        }
        let call = CallInference {
            argument_matches: restricted.as_deref()?,
            ..*self
        };
        let result = call.infer(constraints);
        let inference = result.inference?;
        // Prefer the restricted call only if inference completed without binding or
        // constraint errors or budget exhaustion, the merged specialization accepts
        // every argument, and the return type fits the expected type.
        (result.errors.is_empty()
            && !result.constraint_set_errors.contains(&true)
            && inference.solutions(db).is_complete()
            && call.accepts_arguments(inference.merged_specialization(db))
            && self
                .call_expression_tcx
                .expected_type()
                .is_none_or(|expected| result.return_ty.is_assignable_to(db, env, expected)))
        .then_some(result)
    }

    /// Test whether assigning `actual` to the candidate arm `formal` produces
    /// satisfiable constraints on this call's type variables. For example,
    /// `list[int]` can match `list[T]`, but an enclosing function's unconstrained
    /// `U` cannot be assumed to be a list.
    ///
    /// The full solve checks declared bounds and constraints, sibling arguments,
    /// and the expected return type. If this preliminary check exhausts its
    /// budget, return `false` so we don't restrict the parameter on that basis.
    fn can_match(
        &self,
        constraints: &ConstraintSetBuilder<'db>,
        actual: Type<'db>,
        formal: Type<'db>,
    ) -> bool {
        let vars = self.inferable_typevars;
        actual
            .when_assignable_to(
                self.db,
                self.env,
                formal,
                constraints.with_budget(&ConstructionBudget::default()),
                vars,
            )
            .is_never_satisfied_bounded(self.db, self.env, vars)
            == Some(false)
    }

    fn infer(&self, constraints: &ConstraintSetBuilder<'db>) -> InferredCall<'db> {
        let db = self.db;
        let mut constraint_set_errors = vec![false; self.arguments.len()];
        let Some(generic_context) = self.signature.generic_context else {
            return InferredCall {
                inferable_typevars: self.inferable_typevars,
                inference: None,
                return_ty: self.return_ty,
                arguments_validated: false,
                ignored_declared_constraints: false,
                errors: Vec::new(),
                constraint_set_errors,
            };
        };

        if uses_legacy_inference(db, generic_context) {
            return self.infer_legacy(constraints, generic_context, constraint_set_errors);
        }

        // A starred parameter annotation depends on the complete argument list. Other calls
        // can share the solver result while validating each call's own arguments.
        if generic_context.program(db) == self.env.program(db)
            && self
                .signature
                .parameters()
                .variadic()
                .is_none_or(|(_, parameter)| !parameter.has_starred_annotation())
        {
            // Each call still validates all arguments against its own overloads.
            let relations: SmallVec<[_; 4]> = self
                .argument_relations()
                .map(|r| (r.declared_type, r.argument_type))
                .filter(|&(formal, actual)| {
                    !generic_context.is_unconstrained_argument(db, self.env, formal, actual)
                })
                .collect();
            let context = self.call_expression_tcx;
            // Inferred and preferred contexts produce the same constraints. A validity
            // constraint has its own provenance. On retry, discard the expected type
            // but preserve the original solver preference.
            let preference = TypeContextKind::Expected {
                prefer: context.should_prefer_expected_type(),
                from_annotated_assignment: false,
            };
            let retry = context
                .expected_type()
                .map(|_| TypeContext::new(None, preference));
            let context = if context.kind() == TypeContextKind::Validity && retry.is_some() {
                context
            } else {
                TypeContext::new(context.expected_type(), preference)
            };
            for (attempt, tcx) in std::iter::once(context).chain(retry).enumerate() {
                let arguments = GenericArguments::new(
                    db,
                    generic_context,
                    self.return_ty,
                    tcx,
                    relations.as_slice(),
                );
                let (inference, return_ty, arguments_validated) =
                    match infer_generic_arguments(db, arguments) {
                        // Resolve cycles and errors requiring argument locations in the caller.
                        None => break,
                        Some(GenericSolution::Retry) => continue,
                        Some(GenericSolution::Merged(inference, selected)) => {
                            (inference, selected, false)
                        }
                        Some(GenericSolution::Alternatives(inference, context)) => {
                            let Ok(solution) = self.validate_return_type(inference, context) else {
                                continue;
                            };
                            solution
                        }
                    };
                return InferredCall {
                    inferable_typevars: self.inferable_typevars,
                    inference: Some(inference),
                    return_ty,
                    arguments_validated,
                    ignored_declared_constraints: attempt > 0,
                    errors: Vec::new(),
                    constraint_set_errors,
                };
            }
        }

        let mut specialization_errors = Vec::new();
        let mut builder = SpecializationBuilder::new(db, self.env, constraints, generic_context);

        self.infer_argument_constraints(
            &mut builder,
            &FxHashMap::default(),
            &FxHashSet::default(),
            &mut specialization_errors,
            &mut constraint_set_errors,
        );

        let return_context = infer_return_constraints(
            db,
            self.env,
            &mut builder,
            self.inferable_typevars,
            self.return_ty,
            self.call_expression_tcx,
        );

        let mut solution = self.solve(constraints, &mut builder, return_context);

        // If we failed to infer a compatible specialization, retry without the expected return type.
        //
        // Note that this retry only exists to provide more precise diagnostics in cases where
        // the declared type may partially influence the type inferred for the call, leading to
        // confusing results.
        let ignored_declared_constraints = return_context.is_some() && solution.is_err();
        if ignored_declared_constraints {
            builder = SpecializationBuilder::new(db, self.env, constraints, generic_context);
            specialization_errors.clear();
            constraint_set_errors.fill(false);

            self.infer_argument_constraints(
                &mut builder,
                &FxHashMap::default(),
                &FxHashSet::default(),
                &mut specialization_errors,
                &mut constraint_set_errors,
            );

            solution = self.solve(constraints, &mut builder, None);
        }

        let (inference, return_ty, arguments_validated) = solution.unwrap_or_else(|errors| {
            let inference = self.inference_recovery(
                &mut builder,
                errors,
                &mut specialization_errors,
                |_, bounds| {
                    bounds.map(|bounds| {
                        Self::solve_typevar(
                            self.db,
                            self.env,
                            self.return_ty,
                            constraints,
                            bounds,
                            self.call_expression_tcx.should_prefer_expected_type(),
                        )
                    })
                },
            );
            let (return_ty, arguments_validated) = self.select_return_type(inference);
            (inference, return_ty, arguments_validated)
        });

        InferredCall {
            inferable_typevars: self.inferable_typevars,
            inference: Some(inference),
            return_ty,
            arguments_validated,
            ignored_declared_constraints,
            errors: specialization_errors,
            constraint_set_errors,
        }
    }

    // TODO: This method should go away once `ParamSpec` and `TypeVarTuple` are migrated to the constraint solver.
    fn infer_legacy(
        &self,
        constraints: &ConstraintSetBuilder<'db>,
        generic_context: GenericContext<'db>,
        mut constraint_set_errors: Vec<bool>,
    ) -> InferredCall<'db> {
        let db = self.db;
        let mut builder = SpecializationBuilder::new(db, self.env, constraints, generic_context);

        // Type variables for which we inferred a declared type based on a partially specialized
        // type from an outer generic context. For these type variables, we may infer types that
        // are not assignable to the concrete subset of the declared type, as they may be assignable
        // to a wider declared type after specialization.
        let mut partially_specialized_declared_type: FxHashSet<BoundTypeVarIdentity<'_>> =
            FxHashSet::default();

        // Attempt to solve the specialization while preferring the declared type of non-covariant
        // type parameters from generic classes, or callable types.
        //
        // We use an assignability check (`return_ty ≤ tcx`) to infer what each typevar in the
        // function's return type maps to in the type context. (We use _constraint set_
        // assignability so that we get a constraint set describing the typevars.) For example, if
        // the return type is `list[T]` and the type context is `list[int]`, the check produces
        // `T = int`, from which we extract the preferred type `int`.
        //
        // TODO: Remove preferred-type extraction once ParamSpec and TypeVarTuple use the
        // constraint solver.
        let (preferred_type_mappings, preferred_solutions_incomplete) = self
            .call_expression_tcx
            .expected_type()
            .and_then(|tcx| {
                if !tcx
                    .filter_union(db, self.env, |ty| ty.may_prefer_declared_type(db, self.env))
                    .may_prefer_declared_type(db, self.env)
                {
                    return None;
                }

                let return_ty = self
                    .return_ty
                    .discard_disjoint_union_elements(db, self.env, tcx, self.inferable_typevars)
                    .or_never();
                let tcx = tcx
                    .discard_disjoint_union_elements(
                        db,
                        self.env,
                        return_ty,
                        self.inferable_typevars,
                    )
                    .or_never();
                let path_bounds = return_ty.assignable_solutions_with_inferable(
                    db,
                    self.env,
                    tcx,
                    self.inferable_typevars,
                );

                let preliminary_solver = CandidateSolutions::preliminary_solver(db, self.env);
                let solutions = path_bounds.solve_with(db, self.env, |variance, path_bound| {
                    let outcome = preliminary_solver(path_bound);
                    // Each path has already combined its lower and upper evidence; having both
                    // makes its variance invariant. Paths are alternatives, so invariant evidence
                    // on one path cannot justify selecting an upper-only preference on another.
                    // Apply the contextual-preference policy per path, without discarding
                    // unsatisfiability or incomplete-solution status.
                    if variance.is_covariant() {
                        match outcome {
                            PathBoundSolution::Solved(_) => PathBoundSolution::Unsolved,
                            PathBoundSolution::BudgetExceeded { .. } => {
                                PathBoundSolution::BudgetExceeded { fallback: None }
                            }
                            outcome => outcome,
                        }
                    } else {
                        outcome
                    }
                });

                let Solutions::Constrained(solutions) = solutions else {
                    return None;
                };

                let mut preferred: FxHashMap<BoundTypeVarIdentity<'db>, UnionAccumulator<'db>> =
                    FxHashMap::default();

                for solution in solutions.as_slice() {
                    for binding in &solution.solved_typevars {
                        let identity = binding.bound_typevar.identity(db);

                        let inferred_ty = binding.solution.filter_union(db, self.env, |ty| {
                            if ty.has_provisional_marker(db, self.env) {
                                partially_specialized_declared_type.insert(identity);
                                return false;
                            }
                            true
                        });
                        if inferred_ty.has_provisional_marker(db, self.env) {
                            continue;
                        }

                        // Skip preferred types where every non-TypeVar union element still
                        // deeply contains non-inferable typevars. Such types (e.g.,
                        // `T@h | list[T@h]` from an outer generic scope) don't provide
                        // useful concrete information and would cause over-expansion.
                        let concrete_content = inferred_ty
                            .filter_union(db, self.env, |ty| !ty.has_typevar(db, self.env));
                        if concrete_content.is_never() && inferred_ty.has_typevar(db, self.env) {
                            continue;
                        }

                        preferred
                            .entry(identity)
                            .and_modify(|existing| {
                                existing.add(db, self.env, inferred_ty);
                            })
                            .or_insert_with(|| UnionAccumulator::new(inferred_ty));
                    }
                }

                let preferred: FxHashMap<BoundTypeVarIdentity<'db>, Type<'db>> = preferred
                    .into_iter()
                    .map(|(identity, accumulator)| (identity, accumulator.into_type(db, self.env)))
                    .collect();

                // Add preferred types to the builder so they serve as the base mapping
                // when argument inference adds more types.
                for solution in solutions.as_slice() {
                    for binding in &solution.solved_typevars {
                        let identity = binding.bound_typevar.identity(db);
                        // A `ParamSpec` keeps its first binding, so seeding it here would discard
                        // the inferred parameter list of the argument.
                        if binding.bound_typevar.is_paramspec(db) {
                            continue;
                        }

                        if let Some(&ty) = preferred.get(&identity) {
                            builder.add_type_mapping(
                                binding.bound_typevar,
                                ty,
                                TypeVarVariance::Invariant,
                            );
                        }
                    }
                }

                Some((
                    preferred,
                    matches!(solutions, SolutionPaths::BudgetExceeded(_)),
                ))
            })
            .unwrap_or_default();

        let mut specialization_errors = Vec::new();
        let assignable_to_declared_type = self.infer_argument_constraints(
            &mut builder,
            &preferred_type_mappings,
            &partially_specialized_declared_type,
            &mut specialization_errors,
            &mut constraint_set_errors,
        );

        // If we failed to prefer the declared type, attempt inference again, ignoring
        // the declared type.
        //
        // Note that this will still lead to an invalid specialization, but may
        // produce more precise diagnostics.
        if !assignable_to_declared_type {
            builder = SpecializationBuilder::new(db, self.env, constraints, generic_context);
            specialization_errors.clear();
            constraint_set_errors.fill(false);

            self.infer_argument_constraints(
                &mut builder,
                &FxHashMap::default(),
                &FxHashSet::default(),
                &mut specialization_errors,
                &mut constraint_set_errors,
            );
        }

        let inference = self.solve_legacy(
            constraints,
            generic_context,
            builder,
            &preferred_type_mappings,
            preferred_solutions_incomplete,
            &mut specialization_errors,
        );

        let (return_ty, arguments_validated) = self.select_return_type(inference);
        InferredCall {
            inferable_typevars: self.inferable_typevars,
            inference: Some(inference),
            return_ty,
            arguments_validated,
            ignored_declared_constraints: !assignable_to_declared_type,
            errors: specialization_errors,
            constraint_set_errors,
        }
    }

    fn solve(
        &self,
        constraints: &ConstraintSetBuilder<'db>,
        builder: &mut SpecializationBuilder<'db, '_>,
        return_context: Option<(Type<'db>, Type<'db>)>,
    ) -> Result<(TypeVarInference<'db>, Type<'db>, bool), Vec<SpecializationError<'db>>> {
        let report_diagnostics = if return_context.is_some() {
            // Note that we perform a retry for failures performed with return context, and so can
            // avoid constructing expensive diagnostics on the initial failure in that case.
            ReportDiagnostics::No
        } else {
            ReportDiagnostics::Yes
        };

        let inference = builder.build_inference_with(report_diagnostics, |_, bounds| {
            bounds.map(|bounds| {
                Self::solve_typevar(
                    self.db,
                    self.env,
                    self.return_ty,
                    constraints,
                    bounds,
                    self.call_expression_tcx.should_prefer_expected_type(),
                )
            })
        })?;
        self.validate_return_type(inference, return_context)
    }

    /// Select a return type using this call's arguments and check it against the expected type.
    fn validate_return_type(
        &self,
        inference: TypeVarInference<'db>,
        return_context: Option<(Type<'db>, Type<'db>)>,
    ) -> Result<(TypeVarInference<'db>, Type<'db>, bool), Vec<SpecializationError<'db>>> {
        let (return_ty, arguments_validated) = self.select_return_type(inference);
        if matches_return_context(
            self.db,
            self.env,
            inference,
            self.return_ty,
            return_ty,
            arguments_validated,
            return_context,
        ) {
            Ok((inference, return_ty, arguments_validated))
        } else {
            Err(Vec::new())
        }
    }

    fn solve_typevar(
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        return_ty: Type<'db>,
        constraints: &ConstraintSetBuilder<'db>,
        bounds: &CandidateTypeVarSolution<'db>,
        prefer_declared: bool,
    ) -> PathBoundSolution<'db> {
        let typevar = bounds.bound_typevar;

        CandidateSolutions::solve_with_preference(db, env, constraints, bounds, prefer_declared)
            .map(|solution| {
                let bound_or_constraints = typevar.typevar(db).bound_or_constraints(db, env);

                // For constrained TypeVars, the inferred type is already one of the
                // constraints. Promoting literals would produce a type that doesn't
                // match any constraint.
                if matches!(
                    bound_or_constraints,
                    Some(TypeVarBoundOrConstraints::Constraints(_))
                ) {
                    return solution;
                }

                let mut variance_in_return = TypeVarVariance::Bivariant;

                // Find all occurrences of the type variable in the return type.
                return_ty.visit_specialization(db, env, |ty, variance| {
                    if ty != Type::TypeVar(typevar) {
                        return;
                    }

                    variance_in_return = variance_in_return.join(variance);
                });

                // Promotion is only useful if the type variable is in non-covariant position
                // in the return type.
                if variance_in_return.is_covariant() {
                    return solution;
                }

                let promoted = solution.promote(db, env);

                // If the TypeVar has an upper bound, only use the promoted type if it
                // still satisfies the bound.
                if let Some(TypeVarBoundOrConstraints::UpperBound(bound)) = bound_or_constraints
                    && !promoted.is_assignable_to(db, env, bound)
                {
                    return solution;
                }

                // The promoted type must still be compatible with the constraints on this type variable.
                //
                // Note that legacy mappings are stored as equivalence mappings and so generally cannot
                // be promoted, as we do not have access to the original constraints to validate the
                // promotion.
                if promoted != solution && !bounds.accepts_candidate(db, env, constraints, promoted)
                {
                    solution
                } else {
                    promoted
                }
            })
    }

    /// Solve the collected constraints, consuming the builder before argument validation.
    ///
    /// `preferred_type_mappings` contains choices from the expected result type, such as `T = object`
    /// for `list[T]` in a `list[object]` context, used only when compatible with the argument evidence.
    /// `preferred_solutions_incomplete` marks inference as incomplete when it uses preferences whose
    /// computation reached a work limit.
    fn solve_legacy(
        &self,
        constraints: &ConstraintSetBuilder<'db>,
        generic_context: GenericContext<'db>,
        mut builder: SpecializationBuilder<'db, '_>,
        preferred_type_mappings: &FxHashMap<BoundTypeVarIdentity<'db>, Type<'db>>,
        preferred_solutions_incomplete: bool,
        specialization_errors: &mut Vec<BindingError<'db>>,
    ) -> TypeVarInference<'db> {
        let db = self.db;

        let preferred_specialization = (!preferred_type_mappings.is_empty()).then(|| {
            generic_context.specialize(
                db,
                generic_context
                    .variables(db)
                    .map(|typevar| {
                        preferred_type_mappings
                            .get(&typevar.identity(db))
                            .copied()
                            .unwrap_or(Type::TypeVar(typevar))
                    })
                    .collect::<Vec<_>>(),
            )
        });

        let mut choose = |typevar: BoundTypeVarInstance<'db>,
                          bounds: Option<&CandidateTypeVarSolution<'db>>| {
            let preferred_ty = preferred_type_mappings.get(&typevar.identity(db)).copied();

            if let Some(bounds) = bounds {
                let lower = bounds.inference_lower()?;
                // Transitivity can introduce unsolved typevars into a lower bound. For example,
                // `dict(m)` with a recursive value type can acquire `dict[str, _VT]` as a bound
                // on `_VT` through the constructor's `Self`. Check that bound with the proposed
                // contextual types substituted, rather than rejecting the preference because
                // `_VT` is still unsolved. Variables without a preference retain their identity.
                if preferred_ty.is_none_or(|ty| {
                    !lower
                        .apply_optional_specialization(db, preferred_specialization)
                        .is_assignable_to(db, self.env, ty)
                }) {
                    return Some(Self::solve_typevar(
                        self.db,
                        self.env,
                        self.return_ty,
                        constraints,
                        bounds,
                        true,
                    ));
                }
            }

            // A contextual fallback remains incomplete when selected for the call.
            preferred_ty.map(|ty| {
                if preferred_solutions_incomplete {
                    PathBoundSolution::BudgetExceeded { fallback: Some(ty) }
                } else {
                    PathBoundSolution::Solved(ty)
                }
            })
        };

        builder
            .build_inference_with(ReportDiagnostics::Yes, &mut choose)
            .unwrap_or_else(|errors| {
                self.inference_recovery(&mut builder, errors, specialization_errors, choose)
            })
    }

    fn inference_recovery(
        &self,
        builder: &mut SpecializationBuilder<'db, '_>,
        errors: Vec<SpecializationError<'db>>,
        specialization_errors: &mut Vec<BindingError<'db>>,
        choose: impl FnMut(
            BoundTypeVarInstance<'db>,
            Option<&CandidateTypeVarSolution<'db>>,
        ) -> Option<PathBoundSolution<'db>>,
    ) -> TypeVarInference<'db> {
        for error in errors {
            // Report at-most one failure per type variable to avoid redundant diagnostics.
            if specialization_errors.iter().any(|existing| {
                matches!(
                    existing,
                    BindingError::SpecializationError { error: existing, .. }
                        if existing.bound_typevar() == error.bound_typevar()
                )
            }) {
                continue;
            }

            specialization_errors.push(BindingError::SpecializationError {
                error,
                argument_index: None,
                argument: None,
            });
        }

        builder.build_diagnostic_inference_with(
            self.argument_relations()
                .map(|relation| (relation.declared_type, relation.argument_type)),
            choose,
        )
    }

    /// Infers a variadic type variable tuple from every argument matched to `*args`.
    ///
    /// Comparing the complete argument tuple with the declared tuple preserves fixed elements,
    /// nested type variable tuples, and the unbounded shape of splatted arguments.
    /// If requested, checks the preferred type context as well. A `false` result tells the caller
    /// to retry inference using only argument constraints.
    ///
    /// ```py
    /// def collect[*Ts](*args: *Ts) -> tuple[*Ts]: ...
    /// def nested[*Ts, *Us](*args: *tuple[tuple[*Us], *Ts]) -> tuple[tuple[*Us], tuple[*Ts]]: ...
    ///
    /// collect(1, "value")
    /// nested((1, "value"), True, b"last")
    /// ```
    fn infer_typevartuple_argument_constraints<'c>(
        &self,
        builder: &mut SpecializationBuilder<'db, 'c>,
        check_type_context: bool,
        specialization_errors: &mut Vec<BindingError<'db>>,
    ) -> bool {
        let db = self.db;
        let Some((parameter_index, parameter)) = self.signature.parameters().variadic() else {
            return true;
        };
        if !parameter.has_starred_annotation() {
            return true;
        }

        // An untouched variadic parameter remains available to future calls of a partial. In
        // contrast, an ordinary completed call with no variadic arguments infers an empty pack.
        if self.is_partial_application
            && !self.argument_matches.iter().any(|argument| {
                argument
                    .iter()
                    .any(|matched| matched.index == parameter_index)
            })
        {
            return true;
        }

        let annotation = parameter.annotated_type();
        let Some((typevartuple, _, _)) = typevartuple_parameter(db, annotation) else {
            return true;
        };
        let formal = if annotation.is_type_var() {
            Type::tuple(TupleType::unpacked_typevartuple(db, self.env, typevartuple))
        } else {
            annotation
        };

        if !self.can_infer_typevartuple_arguments(parameter_index, typevartuple) {
            return true;
        }

        let Some((actual, argument_indices)) =
            self.collect_typevartuple_arguments(parameter_index, parameter, formal)
        else {
            return true;
        };

        if let Err(error) = builder.infer(formal, actual) {
            // Fixed elements may already have produced the same specialization error.
            if !specialization_errors.iter().any(|existing| {
                matches!(
                    existing,
                    BindingError::SpecializationError {
                        error: existing,
                        ..
                    } if existing == &error
                )
            }) {
                specialization_errors.push(BindingError::SpecializationError {
                    error,
                    argument_index: argument_indices
                        .and_then(|(first, last)| (first == last).then_some(first)),
                    argument: Some(SpecializationErrorContext {
                        parameter_definition: parameter.definition(),
                        provenance: InvalidArgumentTypeProvenance::Argument,
                        expected_ty: formal,
                        provided_ty: None,
                    }),
                });
            }
            return !check_type_context;
        }

        if self.signature.generic_context.is_some() {
            let specialization = builder.build_merged_with(|_, _| None);
            let expected_ty = formal.apply_specialization(db, specialization);

            // The legacy solver keeps the first pack when another occurrence has a different length.
            if let (Some(expected_tuple), Some(actual_tuple)) = (
                expected_ty.exact_tuple_instance_spec(db),
                actual.exact_tuple_instance_spec(db),
            ) && let (TupleLength::Fixed(expected), TupleLength::Fixed(provided)) =
                (expected_tuple.len(), actual_tuple.len())
                && expected != provided
            {
                specialization_errors.push(BindingError::InvalidArgumentType {
                    parameter: ParameterContext::new(parameter, parameter_index, false),
                    argument_index: argument_indices.map(|(first, _)| first),
                    last_argument_index: argument_indices.map(|(_, last)| last),
                    expected_ty,
                    provided_ty: actual,
                    provenance: InvalidArgumentTypeProvenance::Argument,
                    parameter_source: None,
                });
            }

            // A preferred return context can fix the pack before argument inference reaches it.
            // Check the complete arguments against that specialization, including the empty tuple
            // from `A()`, so an incompatible `A[*Us, int]` is retried without the context.
            return !check_type_context
                || self.is_partial_application
                || actual
                    .apply_specialization(db, specialization)
                    .is_assignable_to(db, self.env, expected_ty);
        }

        true
    }

    /// Returns whether a type variable tuple can be inferred from its variadic arguments.
    ///
    /// The old solver stores one specialization per pack, so it can merge covariant occurrences
    /// but cannot combine their lower bounds with the upper bounds from a callable parameter.
    ///
    /// ```py
    /// from collections.abc import Callable
    ///
    /// def repeat[*Ts](expected: tuple[*Ts], *args: *Ts) -> tuple[*Ts]: ...
    /// def invoke[*Ts](callback: Callable[[*Ts], None], *args: *Ts) -> None: ...
    /// def accepts_str(value: str) -> None: ...
    ///
    /// repeat((1, "value"), 1, 2)  # safe to infer `Ts = (int, str | int)`
    /// invoke(accepts_str, 1)  # do not widen the callback's `str` parameter
    /// ```
    ///
    /// TODO: Remove this guard when the new constraint solver can represent and solve both bounds.
    fn can_infer_typevartuple_arguments(
        &self,
        parameter_index: usize,
        typevartuple: BoundTypeVarInstance<'db>,
    ) -> bool {
        let db = self.db;
        !enumerate_argument_types(self.arguments).any(|(argument_index, _, argument, _)| {
            !matches!(argument, Argument::Synthetic)
                && self.argument_matches[argument_index].iter().any(|matched| {
                    matched.index != parameter_index
                        && !self.signature.parameters()[matched.index]
                            .annotated_type()
                            .variance_of(db, self.env, typevartuple.identity(db))
                            .evaluate(db)
                            .is_covariant()
                })
        })
    }

    /// Collects arguments matched to a starred parameter into their complete tuple shape.
    ///
    /// Direct arguments and splatted values are collected in call order. Values already consumed
    /// by earlier parameters are removed from splats, and open tuples are resized to expose any
    /// required fixed prefix or suffix. The returned indices cover all contributing source
    /// arguments and are used for diagnostics.
    ///
    /// ```py
    /// def tail[*Ts](head: int, *args: *Ts) -> tuple[*Ts]: ...
    /// def prefixed[*Ts](*args: *tuple[int, *Ts]) -> tuple[*Ts]: ...
    ///
    /// def example(values: tuple[int, str, bytes], numbers: list[int]) -> None:
    ///     tail(*values)  # collected `*args`: tuple[str, bytes]
    ///     prefixed(*numbers)  # collected `*args`: tuple[int, *tuple[int, ...]]
    /// ```
    fn collect_typevartuple_arguments(
        &self,
        parameter_index: usize,
        parameter: &Parameter<'db>,
        formal: Type<'db>,
    ) -> Option<(Type<'db>, Option<(usize, usize)>)> {
        let db = self.db;
        let mut actual = TupleSpecBuilder::with_capacity(self.arguments.len());
        // Source indices of the first and last arguments matched to the variadic parameter.
        let mut argument_indices: Option<(usize, usize)> = None;
        for (argument_index, adjusted_argument_index, _, argument_types) in
            enumerate_argument_types(self.arguments)
        {
            let matches = &self.argument_matches[argument_index];
            if !matches
                .iter()
                .any(|matched| matched.index == parameter_index)
            {
                continue;
            }

            if let Some(index) = adjusted_argument_index {
                argument_indices =
                    Some((argument_indices.map_or(index, |(first, _)| first), index));
            }

            if let CallArgument::Variadic(variadic) = argument_types {
                let mut argument_tuple = variadic.sequence(db, self.env)?;
                let consumed_prefix = matches
                    .parameters
                    .iter()
                    .take_while(|matched| matched.index != parameter_index)
                    .count();
                if consumed_prefix != 0 {
                    let consumed_prefix = i32::try_from(consumed_prefix).ok()?;
                    let sliced = argument_tuple
                        .py_slice_type(db, self.env, Some(consumed_prefix), None, None)
                        .ok()?;
                    argument_tuple = sliced.exact_tuple_instance_spec(db)?;
                }
                actual = actual.concat(db, self.env, &argument_tuple);
                continue;
            }

            for matched in matches
                .iter()
                .filter(|matched| matched.index == parameter_index)
            {
                let declared_type = matched.argument_context_type(parameter);
                actual.push(
                    argument_types
                        .matched_type(declared_type, matched.argument_type)
                        .unwrap_or(Type::unknown()),
                );
            }
        }

        let mut actual = actual.build();
        if let Some(formal_tuple) = formal.exact_tuple_instance_spec(db)
            && let (TupleSpec::Variable(formal), TupleSpec::Variable(provided)) =
                (formal_tuple.as_ref(), &actual)
            && provided
                .variable()
                .homogeneous_type()
                .is_some_and(|element| !element.resolve_type_alias(db).is_never())
        {
            // Expose required boundaries without discarding fixed values the splat already has.
            let target_length = TupleLength::Variable(
                formal
                    .prefix_elements()
                    .len()
                    .max(provided.prefix_elements().len()),
                formal
                    .suffix_elements()
                    .len()
                    .max(provided.suffix_elements().len()),
            );
            if actual.len() != target_length
                && let Ok(resized) = actual.resize(db, self.env, target_length)
            {
                actual = resized;
            }
        }

        Some((
            Type::tuple(TupleType::new(db, self.env.program(db), actual)),
            argument_indices,
        ))
    }

    fn infer_argument_constraints<'c>(
        &self,
        builder: &mut SpecializationBuilder<'db, 'c>,
        preferred_type_mappings: &FxHashMap<BoundTypeVarIdentity<'db>, Type<'db>>,
        partially_specialized_declared_type: &FxHashSet<BoundTypeVarIdentity<'_>>,
        specialization_errors: &mut Vec<BindingError<'db>>,
        constraint_set_errors: &mut [bool],
    ) -> bool {
        let db = self.db;
        for relation in self.argument_relations() {
            // Fixed elements can infer normally; the complete variadic pack is inferred below.
            if relation.has_starred_annotation
                && relation.matched_parameter.expected_type.is_none()
                && typevartuple_parameter(db, relation.declared_type).is_some()
            {
                continue;
            }

            if let Err(error) = builder.infer(relation.declared_type, relation.argument_type) {
                constraint_set_errors[relation.argument_index] = true;
                specialization_errors.push(BindingError::SpecializationError {
                    error,
                    argument_index: relation.adjusted_argument_index,
                    argument: Some(SpecializationErrorContext {
                        parameter_definition: self.signature.parameters()
                            [relation.matched_parameter.index]
                            .definition(),
                        provenance: relation.matched_parameter.provenance,
                        expected_ty: relation.declared_type,
                        provided_ty: Some(relation.argument_type),
                    }),
                });
            }
        }

        self.infer_typevartuple_argument_constraints(
            builder,
            !preferred_type_mappings.is_empty(),
            specialization_errors,
        ) && preferred_type_mappings
            .iter()
            .all(|(&identity, &preferred_ty)| {
                partially_specialized_declared_type.contains(&identity)
                    || builder.inferred_type_is_assignable_to(identity, preferred_ty)
            })
    }
}

impl<'a, 'db> ArgumentTypeChecker<'a, 'db> {
    fn check_argument_type(&mut self, argument: Argument<'a>, relation: ArgumentRelation<'db>) {
        let ArgumentRelation {
            argument_index,
            adjusted_argument_index,
            matched_parameter,
            declared_type,
            mut argument_type,
            has_starred_annotation,
        } = relation;
        let db = self.db;
        let parameter_index = matched_parameter.index;
        let parameters = self.signature.parameters();
        let parameter = &parameters[parameter_index];
        if Self::is_gradual_variadic_parameter(parameters, parameter_index) {
            return;
        }

        // Constraint inference has already checked the synthetic `cls`. For example:
        //
        // ```py
        // from collections.abc import Callable
        // from typing import Any, Self, overload
        //
        // @overload
        // def callback[T](value: frozenset[T]) -> T: ...
        // @overload
        // def callback[T](value: T) -> T: ...
        //
        // class Mapper[R]:
        //     def __new__[T](cls, callback: Callable[[T], R], values: list[T]) -> Self: ...
        //
        // values: Any
        // Mapper(callback, values)
        // ```
        //
        // The overloads provide alternative, correlated solutions for `T` and `R`. Argument
        // checking merges each TypeVar's solutions separately, losing that correlation. Applying
        // the merged specialization to `cls` a second time then changes the receiver from
        // `type[Mapper[frozenset[Never]]]` to
        // `type[Mapper[frozenset[frozenset[Never]]]]`, incorrectly rejecting the valid call.
        //
        // A decorator using `Concatenate[type[U], P]` can also replace the inferred `type[Self]`
        // receiver with its own `type[U]`, possibly through a type alias. Constraint inference has
        // already checked the actual class against `type[U]`. If the other arguments cannot solve
        // `U`, independently checking the class against `type[U]` again would reject the call
        // solely because `U` remains unsolved.
        //
        // TODO: Remove this special case once argument checking preserves correlations between
        // TypeVars across alternative inference paths and constructor calls are solved in a single
        // constraint set, so decorator-scoped receiver variables are not rechecked independently.
        let constructor_receiver = matches!(argument, Argument::Synthetic)
            && self.constructor_kind == Some(ConstructorCallableKind::New)
            && matches!(
                parameter.annotated_type().resolve_type_alias(db),
                Type::SubclassOf(subclass_of) if subclass_of.into_type_var().is_some()
            );

        let mut expected_ty = declared_type;
        if let Some(specialization) = self.merged_specialization() {
            if !constructor_receiver {
                argument_type = argument_type.apply_specialization(db, specialization);
            }
            expected_ty = expected_ty.apply_specialization(db, specialization);
        }

        // Some typing special forms are valid class-info arguments at runtime but are not
        // assignable to typeshed's `isinstance`/`issubclass` class-info annotation.
        let is_valid_isinstance_target = || {
            parameter_index == 1
                && adjusted_argument_index == Some(1)
                && matches!(
                    self.signature_type
                        .as_function_literal()
                        .and_then(|function| function.known(db)),
                    Some(KnownFunction::IsInstance | KnownFunction::IsSubclass)
                )
                && ClassInfoValidator {
                    env: self.env,
                    expected: expected_ty,
                    visitor: CycleDetector::new(true),
                    constructors: CycleDetector::new(true),
                }
                .validate(db, argument_type)
        };

        // This is one of the few places where we want to check if there's _any_ specialization
        // where assignability holds; normally we want to check that assignability holds for
        // _all_ specializations.
        //
        // Note that we silence diagnostics here if we already got a SpecializationError from the
        // new constraint set solver for this argument. The constraint-set solver is the authority
        // for these parameters, and this assignability check would re-detect the same
        // incompatibility against a less-informative fallback specialization.
        //
        // TODO: Soon we will go further, and build the actual specializations from the
        // constraint set that we get from this assignability check, instead of inferring and
        // building them in an earlier separate step.
        //
        // An unresolved `*Ts` still has no per-element expected type.
        if !self.arguments_validated
            && !self.constraint_set_errors[argument_index]
            && !constructor_receiver
            && (!has_starred_annotation || matched_parameter.expected_type.is_some())
            && !is_valid_isinstance_target()
            && argument_type
                .when_assignable_to_owned(db, self.env, expected_ty, self.inferable_typevars)
                .query(|_, when| when.is_never_satisfied(db, self.env, self.inferable_typevars))
            && !self.should_defer_typevartuple_callable_check(
                parameter.annotated_type(),
                expected_ty,
                argument_type,
            )
        {
            let positional = matches!(argument, Argument::Positional | Argument::Synthetic)
                && !parameter.is_variadic();
            self.errors.push(BindingError::InvalidArgumentType {
                parameter: ParameterContext::new(parameter, parameter_index, positional),
                argument_index: adjusted_argument_index,
                last_argument_index: None,
                expected_ty,
                provided_ty: argument_type,
                provenance: matched_parameter.provenance,
                parameter_source: None,
            });
        }
        // We still update the actual type of the parameter in this binding to match the argument,
        // even if the argument type is not assignable to the expected parameter type.
        //
        // Generic inference and argument checking use the individual arguments. For an
        // ordinary function the combined variadic type doesn't affect the return type,
        // so keep the expected type as we do for variadics accepting `object`.
        // A dataclass transform can use it to recognize a class passed through `*args`.
        // Leave overloads alone because any of them could carry the transform.
        if (parameter.is_variadic() || parameter.is_keyword_variadic())
            && (expected_ty.is_object()
                || self
                    .signature_type
                    .as_function_literal()
                    .is_some_and(|function| {
                        let ([], Some(definition)) = function.overloads_and_implementation(db)
                        else {
                            return false;
                        };
                        definition.known(db).is_none()
                            && definition.dataclass_transformer_params(db).is_none()
                    }))
        {
            self.parameter_tys[parameter_index].get_or_insert(expected_ty);
            return;
        }

        if let Some(builder) = self
            .parameter_ty_builders
            .get_mut(parameter_index)
            .and_then(Option::as_mut)
        {
            builder.add_in_place(argument_type);
        } else if let Some(existing) = self.parameter_tys[parameter_index] {
            let mut builder = UnionBuilder::new(db, self.env);
            builder.add_in_place(existing);
            builder.add_in_place(argument_type);
            if self.parameter_ty_builders.is_empty() {
                self.parameter_ty_builders = std::iter::repeat_with(|| None)
                    .take(self.parameter_tys.len())
                    .collect();
            }
            self.parameter_ty_builders[parameter_index] = Some(builder);
        } else {
            self.parameter_tys[parameter_index] = Some(argument_type);
        }
    }

    fn is_gradual_variadic_parameter(parameters: &Parameters<'db>, parameter_index: usize) -> bool {
        let parameter = &parameters[parameter_index];

        matches!(parameters.kind(), ParametersKind::Gradual)
            && matches!(parameter.annotated_type(), Type::Dynamic(_))
            && (parameter.is_variadic() || parameter.is_keyword_variadic())
    }

    // TODO: Remove this workaround once call binding can infer a `TypeVarTuple` from `*args` and
    // callable argument checking preserves correlations across overloads.
    fn should_defer_typevartuple_callable_check(
        &self,
        declared_type: Type<'db>,
        expected_type: Type<'db>,
        argument_type: Type<'db>,
    ) -> bool {
        let db = self.db;
        let Some(declared_callables) = declared_type.try_upcast_to_callable(db, self.env) else {
            return false;
        };
        let parameters_contain_typevartuple = declared_callables.iter().any(|callable| {
            callable.signatures(db).iter().any(|signature| {
                signature.parameters().iter().any(|parameter| {
                    any_over_type(db, self.env, parameter.annotated_type(), false, |ty| {
                        matches!(
                            ty,
                            Type::TypeVar(typevar) if typevar.is_typevartuple(db)
                        )
                    })
                })
            })
        });
        if !parameters_contain_typevartuple {
            return false;
        }

        let Some(argument_callables) = argument_type.try_upcast_to_callable(db, self.env) else {
            return false;
        };
        if argument_callables
            .iter()
            .any(|callable| callable.signatures(db).overloads.len() > 1)
        {
            return true;
        }

        let argument_is_generic = argument_callables.iter().any(|callable| {
            callable
                .signatures(db)
                .iter()
                .any(|signature| signature.generic_context.is_some())
        });
        argument_is_generic
            && expected_type
                .try_upcast_to_callable(db, self.env)
                .is_some_and(|callables| {
                    callables.iter().any(|callable| {
                        callable.signatures(db).iter().any(|signature| {
                            signature
                                .parameters()
                                .variadic()
                                .is_some_and(|(_, parameter)| {
                                    parameter.annotated_type().is_dynamic()
                                })
                        })
                    })
                })
    }

    fn check_argument_types(&mut self, constraints: &ConstraintSetBuilder<'db>) {
        let paramspec = self.signature.parameters().as_paramspec_with_prefix();
        let paramspec_component_start = paramspec.and_then(|(prefix, paramspec)| {
            self.evaluate_paramspec_sub_call(constraints, prefix, paramspec)
                .then_some(prefix.len())
        });

        let is_paramspec_component_parameter = |parameter_index: usize| {
            paramspec_component_start.is_some_and(|start| parameter_index >= start)
        };

        for (argument_index, adjusted_argument_index, argument, argument_types) in
            enumerate_argument_types(self.arguments)
        {
            let matched_parameters = &self.argument_matches[argument_index].parameters;
            if !matched_parameters.is_empty()
                && matched_parameters
                    .iter()
                    .all(|parameter| is_paramspec_component_parameter(parameter.index))
            {
                continue;
            }

            match argument_types {
                CallArgument::Variadic(_) => self.check_variadic_argument_type(
                    argument_index,
                    adjusted_argument_index,
                    argument,
                    paramspec_component_start,
                ),
                CallArgument::Keywords(keywords) => self.check_keyword_variadic_argument_type(
                    constraints,
                    argument_index,
                    adjusted_argument_index,
                    keywords,
                    paramspec_component_start,
                ),
                CallArgument::Synthetic(types)
                | CallArgument::Positional(types)
                | CallArgument::Keyword { types, .. } => {
                    // If the argument isn't splatted, just check its type directly.
                    for matched_parameter in self.argument_matches[argument_index].iter() {
                        let parameter_index = matched_parameter.index;
                        if is_paramspec_component_parameter(parameter_index) {
                            continue;
                        }

                        let parameter = &self.signature.parameters()[parameter_index];
                        let argument_type = types.get_for_declared_type(
                            matched_parameter.argument_context_type(parameter),
                        );
                        let relation = ArgumentRelation::new(
                            argument_index,
                            adjusted_argument_index,
                            parameter,
                            matched_parameter,
                            argument_type,
                        );

                        self.check_argument_type(argument, relation);
                    }
                }
            }
        }
    }

    /// Invoke a sub-call for the given `ParamSpec` type variable, using the forwarded arguments.
    ///
    /// Even when no arguments are forwarded, the sub-call can produce diagnostics.
    ///
    /// ```py
    /// from typing import Callable
    ///
    /// def foo[**P](f: Callable[P, None], *args: P.args, **kwargs: P.kwargs) -> None: ...
    /// def f(x: int) -> None: ...
    ///
    /// foo(f)  # P specializes to `(x: int)`, so `f` is checked with no arguments.
    /// ```
    ///
    /// Returns whether the sub-call checked forwarded arguments against the captured parameters.
    fn evaluate_paramspec_sub_call(
        &mut self,
        constraints: &ConstraintSetBuilder<'db>,
        prefix: &[Parameter<'db>],
        paramspec: BoundTypeVarInstance<'db>,
    ) -> bool {
        let db = self.db;
        let Some(callable) = self
            .merged_specialization()
            .and_then(|specialization| specialization.get(db, paramspec))
            .and_then(|value| value.as_paramspec_value(db))
            .and_then(|value| value.to_callable_type(db, self.env))
        else {
            return false;
        };

        let (sub_arguments, sources) =
            select_paramspec_arguments(db, self.env, self.arguments, self.argument_matches, prefix);

        let mut bindings = callable.bindings(db, self.env);
        // TODO: Remove this fallback once https://github.com/astral-sh/ruff/pull/30566
        // lands. The outer call will then solve for its result using the forwarded arguments.
        //
        // The outer result can still refer to the callback's type variables. Give that
        // result to the existing argument check so it can apply its usual return context
        // and literal promotion rules. Overloads may have different return types.
        let mut free_in_result = None;
        if let Ok(callable) = bindings.iter_flat_mut().exactly_one()
            && let [binding] = callable.overloads.as_mut_slice()
            && let Some(context) = binding.signature.generic_context
        {
            let free = self.return_ty.free_typevars(db, self.env).0;
            if context.variables(db).any(|var| var.is_inferable(db, free))
                // An indeterminate unpack may change which argument binds to a parameter.
                && sub_arguments.iter().all(|arg| match arg {
                    CallArgument::Variadic(arg) => arg
                        .sequence(db, self.env)
                        .is_some_and(|seq| seq.as_fixed_length().is_some()),
                    CallArgument::Keywords(arg) => arg.is_complete(),
                    _ => true,
                })
                // Substitution would also specialize the callback if the wrapper returns P.
                // Enforcing the wrapper's own bounds requires solving both calls together.
                && !self.signature.return_ty.free_typevars(db, self.env).0.iter(db).any(|var| {
                    var.is_same_typevar_as(db, paramspec)
                        || var.typevar(db).bound_or_constraints(db, self.env).is_some()
                })
            {
                binding.set_return_type(self.return_ty);
                free_in_result = Some(free);
            }
        }
        let bindings = match bindings
            .match_parameters(db, self.env, &sub_arguments)
            .check_types(
                db,
                self.env,
                constraints,
                &sub_arguments,
                self.call_expression_tcx,
                &[],
            ) {
            Ok(bindings) => {
                // An unsolved variable with no default would become Unknown and could
                // hide an incompatible assignment.
                if let Some(free) = free_in_result
                    && let Some(callable) = bindings.single_element()
                    && let [binding] = callable.overloads()
                    && let Some(inference) = binding.inference
                    && inference.generic_context(db).variables(db).all(|var| {
                        !var.is_inferable(db, free)
                            || inference.has_inferred_type(db, var.identity(db))
                            || var.default_type(db).is_some()
                    })
                {
                    self.return_ty = binding.return_type();
                }
                bindings
            }
            Err(CallError(_, bindings)) => *bindings,
        };

        let mut extend_errors = |binding: &Binding<'db>| {
            let parameter_source = binding
                .errors
                .iter()
                .find(|error| matches!(error, BindingError::InvalidArgumentType { .. }))
                .and_then(|_| {
                    self.paramspec_parameter_source(paramspec, binding.source_overload_index())
                });

            self.errors
                .extend(binding.errors.iter().cloned().map(|mut error| {
                    if let BindingError::InvalidArgumentType {
                        parameter,
                        argument_index,
                        parameter_source: error_parameter_source,
                        ..
                    } = &mut error
                        && error_parameter_source.is_none()
                    {
                        if let Some(parameter_source) = parameter_source
                            && parameter_source
                                .source_parameter_index(db, parameter)
                                .is_some()
                        {
                            *error_parameter_source = Some(parameter_source);
                        } else if let Some(source) =
                            argument_index.and_then(|index| sources.get(index))
                        {
                            let index = source.signature_parameter_index;
                            let wrapper_parameter = &self.signature.parameters()[index];

                            parameter.signature_parameter_index = index;
                            parameter.source_parameter_index =
                                wrapper_parameter.source_parameter_index();
                        }
                    }

                    error.map_argument_indices(|index| Some(sources.get(index?)?.argument_index));
                    error
                }));
        };

        for element in &bindings.elements {
            if element.as_result(db).is_ok() {
                continue;
            }
            let priority = element.error_priority(db);
            for item in &element.items {
                if item.error_priority(db) != priority {
                    continue;
                }
                let callable_binding = item.callable();
                let mut matching_overloads = callable_binding.matching_overloads();
                match (matching_overloads.next(), matching_overloads.next()) {
                    (None, _) => {
                        if let [binding] = callable_binding.overloads() {
                            // This is not an overloaded function, so we can propagate its errors to the
                            // outer bindings.
                            extend_errors(binding);
                        } else {
                            let index = callable_binding
                                .best_failing_overload_index(
                                    FailingOverloadSelection::AffectsOverloadResolution,
                                )
                                .unwrap_or(0);
                            // TODO: We should also update the specialization for the `ParamSpec` to reflect
                            // the matching overload here.
                            extend_errors(&callable_binding.overloads()[index]);
                        }
                    }
                    (Some((_, binding)), None) => {
                        // TODO: We should also update the specialization for the `ParamSpec` to reflect the
                        // matching overload here.
                        extend_errors(binding);
                    }
                    (Some(_), Some(_)) => {
                        if !matches!(
                            callable_binding.overload_call_result,
                            Some(OverloadCallResult::ArgumentTypeExpansion(_))
                        ) {
                            extend_errors(&callable_binding.overloads()[0]);
                        }
                    }
                }
            }
        }

        !sub_arguments.is_empty()
    }

    fn check_variadic_argument_type(
        &mut self,
        argument_index: usize,
        adjusted_argument_index: Option<usize>,
        argument: Argument<'a>,
        paramspec_component_start: Option<usize>,
    ) {
        for matched_parameter in self.argument_matches[argument_index].iter() {
            let parameter_index = matched_parameter.index;
            if paramspec_component_start.is_some_and(|start| parameter_index >= start) {
                continue;
            }

            let relation = ArgumentRelation::new(
                argument_index,
                adjusted_argument_index,
                &self.signature.parameters()[parameter_index],
                matched_parameter,
                matched_parameter
                    .argument_type
                    .unwrap_or_else(Type::unknown),
            );

            self.check_argument_type(argument, relation);
        }
    }

    fn check_keyword_variadic_argument_type(
        &mut self,
        constraints: &ConstraintSetBuilder<'db>,
        argument_index: usize,
        adjusted_argument_index: Option<usize>,
        keywords: &KeywordArgument<'db>,
        paramspec_component_start: Option<usize>,
    ) {
        let db = self.db;
        if keywords.unpack(db, self.env).is_some() {
            self.check_variadic_argument_type(
                argument_index,
                adjusted_argument_index,
                Argument::Keywords,
                paramspec_component_start,
            );
            return;
        }

        let argument_type = keywords.source_type().unwrap_or(Type::unknown());
        let value_type_paramspec = if let Some(paramspec) = argument_type.as_paramspec_typevar(db) {
            Some(paramspec)
        } else {
            match validate_keyword_unpack_key_type(
                db,
                self.env,
                constraints,
                argument_type,
                self.inferable_typevars,
            ) {
                KeywordUnpackKeyTypeCheck::NotApplicable => return,
                KeywordUnpackKeyTypeCheck::Valid => {}
                KeywordUnpackKeyTypeCheck::Invalid(provided_ty) => {
                    self.errors.push(BindingError::InvalidKeyType {
                        argument_index: adjusted_argument_index,
                        provided_ty,
                    });
                }
            }

            None
        };

        for matched_parameter in self.argument_matches[argument_index].iter() {
            let parameter_index = matched_parameter.index;
            if paramspec_component_start.is_some_and(|start| parameter_index >= start) {
                continue;
            }

            let value_type = if let Some(value_type) = value_type_paramspec {
                value_type
            } else {
                let parameter_name = self.signature.parameters()[parameter_index]
                    .keyword_name()
                    .map(Name::as_str);

                keywords.value_type(db, self.env, parameter_name)
            };

            let relation = ArgumentRelation::new(
                argument_index,
                adjusted_argument_index,
                &self.signature.parameters()[parameter_index],
                matched_parameter,
                value_type,
            );

            self.check_argument_type(Argument::Keywords, relation);
        }
    }

    fn finish(self) -> (TypeVarSet<'db>, Option<TypeVarInference<'db>>, Type<'db>) {
        for (parameter_ty, builder) in self
            .parameter_tys
            .iter_mut()
            .zip(self.parameter_ty_builders)
        {
            if let Some(builder) = builder {
                *parameter_ty = Some(builder.build());
            }
        }

        (self.inferable_typevars, self.inference, self.return_ty)
    }
}

/// Information about which parameter(s) an argument was matched against. This is tracked
/// separately for each overload.
#[derive(Clone, Debug, Default, get_size2::GetSize, salsa::SalsaValue)]
pub struct MatchedArgument<'db> {
    /// The parameters that an argument was matched against. A splatted argument might be matched
    /// against multiple parameters.
    pub parameters: SmallVec<[MatchedParameter<'db>; 1]>,

    /// Whether there were errors matching this argument. For a splatted argument, _all_ splatted
    /// elements must have been successfully matched. (That means that this can be `false` while
    /// the `parameters` field is non-empty.)
    pub matched: bool,

    /// One-based position of a direct argument in a `TypeVarTuple`, when known.
    /// The nonzero index fits alongside `matched` without enlarging every argument.
    typevartuple_index: Option<NonZeroU32>,
}

/// One parameter matched to an argument.
#[derive(Clone, Copy, Debug, get_size2::GetSize, salsa::SalsaValue)]
pub struct MatchedParameter<'db> {
    /// The index of the matched parameter.
    pub index: usize,

    /// The type contributed by an unpacked positional or keyword argument, or the known
    /// argument type when retrying inference with a restricted parameter type.
    argument_type: Option<Type<'db>>,

    /// The expected type for this match when it differs from the parameter annotation, such as
    /// an unpacked tuple element or a union member selected during argument inference.
    expected_type: Option<Type<'db>>,

    /// Why this parameter match exists.
    provenance: InvalidArgumentTypeProvenance<'db>,
}

impl<'db> MatchedParameter<'db> {
    /// Returns the formal type to check for this match.
    fn declared_type(self, parameter: &Parameter<'db>) -> Type<'db> {
        self.expected_type
            .unwrap_or_else(|| parameter.annotated_type())
    }

    /// Returns the unspecialized type used to store and retrieve this argument's inferred type.
    ///
    /// Two overloads with the same unpacked tuple annotation can match different elements
    /// to the same argument if their positional prefixes have different lengths.
    fn argument_context_type(self, parameter: &Parameter<'db>) -> Option<Type<'db>> {
        self.expected_type
            .or_else(|| parameter.argument_context_type())
    }

    /// Restricts the formal type for another inference attempt. Keep the actual type because
    /// the argument was inferred against the original formal type, before this restriction.
    fn restrict_to(&mut self, actual: Type<'db>, formal: Type<'db>) {
        self.argument_type = Some(actual);
        self.expected_type = Some(formal);
    }
}

impl<'db> MatchedArgument<'db> {
    /// Returns an iterator over the matched parameters.
    fn iter(&self) -> impl Iterator<Item = MatchedParameter<'db>> + '_ {
        self.parameters.iter().copied()
    }
}

/// For both `T | list[T]` and `T & list[T]`, `list[T]` can bind the
/// same variable as the bare `T`, but to the type of a list element.
fn nested_members<'db>(
    db: &'db dyn Db,
    env: &ProgramEnvironment<'db>,
    ty: Type<'db>,
    var: BoundTypeVarInstance<'db>,
) -> Option<Type<'db>> {
    let bare = Type::TypeVar(var);
    let members = match ty {
        Type::Union(u) if u.contains_member(db, bare) => {
            Either::Left(u.elements(db).iter().copied())
        }
        Type::Intersection(i) if i.positive(db).contains(&bare) => {
            Either::Right(i.iter_positive(db))
        }
        _ => return None,
    };
    let vars = TypeVarSet::from_typevars(db, [var]);
    let nested = UnionType::from_elements(
        db,
        env,
        members.filter(|&member| {
            !member.is_type_var() && inferable_typevar_occurrences(db, env, member, vars) > 0
        }),
    );
    (!nested.is_never()).then_some(nested)
}

/// Specializations shared by all arguments of one overload during an inference pass.
#[derive(Default)]
pub(crate) struct ArgumentContextCache<'db> {
    ordinary: OnceCell<Cow<'db, ArgumentContextSpecialization<'db>>>,
    siblings: OnceCell<Option<SiblingHint<'db>>>,
}

struct SiblingHint<'db> {
    specialization: Specialization<'db>,
    /// Restrict the hint to these parameters if the nested matches couldn't
    /// supply a common element type to the rest of the arguments.
    parameters: Option<FxHashSet<usize>>,
}

/// The call specialization inferred during fixpoint generic call inference.
#[derive(Clone, Debug, PartialEq, Eq, get_size2::GetSize, salsa::SalsaValue)]
struct ArgumentContextSpecialization<'db> {
    specialization: Specialization<'db>,
    kinds: Vec<Option<TypeContextKind>>,
}

impl<'db> ArgumentContextSpecialization<'db> {
    fn kind_for(
        &self,
        db: &'db dyn Db,
        variable: BoundTypeVarInstance<'db>,
    ) -> Option<TypeContextKind> {
        let index = self
            .specialization
            .generic_context(db)
            .variable_index(db, variable.identity(db))?;

        self.kinds[index]
    }
}

/// The type context to use when inferring a call-site argument, for a given binding.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ArgumentTypeContext<'db> {
    Standard {
        /// The unspecialized parameter type for this argument, including any tuple projection.
        raw_parameter_type: Type<'db>,
        /// The expected parameter type, possibly specialized from the call expression's context.
        context: TypeContext<'db>,
    },

    ParamSpec {
        /// The `P.args` or `P.kwargs` parameter that this argument is bound to.
        paramspec_parameter_type: Type<'db>,
        /// The declared type of this argument on the callable stored in the `ParamSpec`.
        declared_type: Type<'db>,
    },
}

impl<'db> ArgumentTypeContext<'db> {
    /// Creates a context for ordinary parameter annotations.
    ///
    /// `raw_parameter_type` is the lookup key used by later type checking. `context` is the
    /// possibly-specialized context used to infer the argument expression.
    fn standard(raw_parameter_type: Type<'db>, context: TypeContext<'db>) -> Self {
        Self::Standard {
            raw_parameter_type,
            context,
        }
    }

    /// Creates a context for an argument forwarded through a `ParamSpec` component.
    ///
    /// `paramspec_parameter_type` is the original `P.args` or `P.kwargs` lookup key on the wrapper
    /// call. `declared_type` is the concrete parameter type on the callable stored in the
    /// `ParamSpec`.
    fn paramspec(paramspec_parameter_type: Type<'db>, declared_type: Type<'db>) -> Self {
        Self::ParamSpec {
            paramspec_parameter_type,
            declared_type,
        }
    }

    /// Returns the type context used for inferring the argument expression.
    pub(crate) fn type_context(self) -> TypeContext<'db> {
        match self {
            Self::Standard { context, .. } => context,
            Self::ParamSpec { declared_type, .. } => TypeContext::preference(Some(declared_type)),
        }
    }

    /// Returns the key used to deduplicate speculative inference attempts.
    ///
    /// Standard parameters are cached by their raw parameter type, since later type checking asks
    /// for that type. `ParamSpec` arguments are cached by the concrete forwarded parameter type,
    /// but still inserted through their full context so the original `P.args` or `P.kwargs` lookup
    /// key is populated too.
    pub(crate) fn inference_cache_key(self) -> TypeContext<'db> {
        match self {
            Self::Standard {
                raw_parameter_type,
                context,
            } => context.with_expected_type(Some(raw_parameter_type)),
            Self::ParamSpec { declared_type, .. } => TypeContext::preference(Some(declared_type)),
        }
    }

    /// Stores an inferred argument type under every declared-type key that can later request it.
    ///
    /// For a forwarded `ParamSpec` argument, the expression is inferred against the specialized
    /// wrapped parameter but may still be looked up through the original `P.args` or `P.kwargs`
    /// annotation during the outer wrapper call check.
    pub(crate) fn insert_inferred_type_into(
        self,
        arguments_types: &mut CallArguments<'_, 'db>,
        argument_index: usize,
        inferred_ty: Type<'db>,
    ) {
        match self {
            Self::Standard {
                raw_parameter_type, ..
            } => {
                arguments_types.insert_type(argument_index, raw_parameter_type, inferred_ty);
            }
            Self::ParamSpec {
                paramspec_parameter_type,
                declared_type,
            } => {
                arguments_types.insert_type(argument_index, declared_type, inferred_ty);
                if declared_type != paramspec_parameter_type {
                    arguments_types.insert_type(
                        argument_index,
                        paramspec_parameter_type,
                        inferred_ty,
                    );
                }
            }
        }
    }
}

/// The original call argument and wrapper parameter for a forwarded argument.
struct ParamSpecArgumentSource {
    argument_index: usize,
    signature_parameter_index: usize,
}

/// Select the arguments forwarded to a `ParamSpec` sub-call. Each selected argument
/// supplies one sub-call argument, even when the wrapper consumes part of an unpack.
///
/// ```py
/// def wrapper[**P, R](func: Callable[P, R], *args: P.args, **kwargs: P.kwargs) -> R: ...
/// wrapper(*(f, value))  # forward only `value`
/// wrapper(TagSet=[...], func=f)  # forward only `TagSet`
/// ```
fn select_paramspec_arguments<'a, 'db>(
    db: &'db dyn Db,
    env: &ProgramEnvironment<'db>,
    arguments: &'a CallArguments<'a, 'db>,
    matches: &[MatchedArgument<'db>],
    prefix: &[Parameter<'db>],
) -> (CallArguments<'a, 'db>, Vec<ParamSpecArgumentSource>) {
    let mut sub_arguments = CallArguments::none();
    let mut sources = Vec::new();
    let mut has_forwarded_argument = false;
    for ((_, source_index, _, argument), matched) in
        enumerate_argument_types(arguments).zip(matches)
    {
        let Some(parameter) = matched.iter().find(|p| p.index >= prefix.len()) else {
            continue;
        };
        let consumed = matched.iter().filter(|p| p.index < prefix.len()).count();
        let mut argument = argument.clone();
        match &mut argument {
            _ if consumed == 0 => has_forwarded_argument = true,
            CallArgument::Variadic(variadic)
                if let Some(suffix) = variadic.without_prefix(db, env, consumed) =>
            {
                *variadic = suffix;
                has_forwarded_argument = true;
            }
            CallArgument::Keywords(argument) => {
                has_forwarded_argument |= argument.is_complete();
                if let KeywordArgument::Known { keywords, .. } = argument {
                    keywords.keys = keywords
                        .keys
                        .iter()
                        .filter(|(name, _)| !prefix.iter().any(|p| p.keyword_name() == Some(name)))
                        .cloned()
                        .collect();
                }
            }
            _ => {}
        }
        sub_arguments.push(argument);
        // Sub-call diagnostics already exclude synthetic arguments from their indices.
        if let Some(argument_index) = source_index {
            sources.push(ParamSpecArgumentSource {
                argument_index,
                signature_parameter_index: parameter.index,
            });
        }
    }

    if has_forwarded_argument {
        (sub_arguments, sources)
    } else {
        // If every unpack overlaps the prefix ambiguously, check the empty sub-call
        // for missing arguments and let the wrapper check the unpacks.
        (CallArguments::none(), Vec::new())
    }
}

/// Indicates that a parameter of the given name was not found.
#[derive(Debug, Clone, Copy)]
pub(crate) struct UnknownParameterNameError;

#[derive(Clone)]
struct ParamSpecArgumentContext<'a, 'call, 'db> {
    db: &'db dyn Db,
    env: &'a ProgramEnvironment<'db>,
    constraints: &'a ConstraintSetBuilder<'db>,
    binding: &'a CallableBinding<'db>,
    paramspec_value: ParamSpecValue<'db>,
    arguments_types: &'a CallArguments<'call, 'db>,
    argument_index: usize,
    call_expression_tcx: TypeContext<'db>,
}

/// Returns the number of occurrences of inferable type variables in the provided type.
pub(crate) fn inferable_typevar_occurrences<'db>(
    db: &'db dyn Db,
    env: &ProgramEnvironment<'db>,
    ty: Type<'db>,
    inferable: TypeVarSet<'db>,
) -> usize {
    struct InferableTypeVarVisitor<'a, 'db> {
        env: &'a ProgramEnvironment<'db>,
        inferable: TypeVarSet<'db>,
        count: Cell<usize>,
        stack: RefCell<SmallVec<[Type<'db>; 8]>>,
    }

    impl<'db> TypeVisitor<'db> for InferableTypeVarVisitor<'_, 'db> {
        fn program_environment(&self) -> &ProgramEnvironment<'db> {
            self.env
        }

        fn should_visit_lazy_type_attributes(&self) -> bool {
            false
        }

        fn visit_type_alias_type(&self, db: &'db dyn Db, alias: TypeAliasType<'db>) {
            walk_type_alias_arguments(db, alias, self);
        }

        fn visit_type_alias_object(&self, db: &'db dyn Db, alias: TypeAliasType<'db>) {
            walk_type_alias_arguments(db, alias, self);
        }

        fn visit_recursive_type(&self, db: &'db dyn Db, recursive: RecursiveType<'db>) {
            if let Some(arguments) = recursive.arguments(db) {
                walk_specialization_types(db, arguments, self);
            }
        }

        fn visit_type(&self, db: &'db dyn Db, ty: Type<'db>) {
            if let Type::TypeVar(typevar) = ty {
                if typevar
                    .identity(db)
                    .binder()
                    .is_inferable(db, self.inferable)
                {
                    self.count.set(self.count.get() + 1);
                }
                return;
            }

            let TypeKind::NonAtomic(non_atomic_type) = TypeKind::from(ty) else {
                return;
            };
            if self.stack.borrow().contains(&ty) {
                return;
            }

            self.stack.borrow_mut().push(ty);
            walk_non_atomic_type(db, non_atomic_type, self);
            self.stack.borrow_mut().pop();
        }
    }

    let visitor = InferableTypeVarVisitor {
        env,
        inferable,
        count: Cell::new(0),
        stack: RefCell::default(),
    };
    visitor.visit_type(db, ty);
    visitor.count.get()
}

/// Binding information for one of the overloads of a callable.
#[derive(Debug, Clone, get_size2::GetSize, salsa::SalsaValue)]
pub(crate) struct Binding<'db> {
    pub(crate) signature: Signature<'db>,

    /// The overload's position in the underlying function definition list.
    ///
    /// For example, if a function defines overloads at indexes `0`, `1`, and `2`, and we later
    /// filter a bound method down to only the last two overloads, those bindings still store `1`
    /// and `2` here so diagnostics can point at the source declarations.
    source_overload_index: usize,

    /// The number of leading source parameters consumed while constructing this binding.
    ///
    /// Forwarded `ParamSpec` arguments can lack a source index. Use this offset to
    /// find the corresponding parameter in the original signature.
    source_parameter_index_offset: usize,

    /// The type that is (hopefully) callable.
    callable_type: Type<'db>,

    /// The type we'll use for error messages referring to details of the called signature. For
    /// calls to functions this will be the same as `callable_type`; for other callable instances
    /// it may be a `__call__` method.
    signature_type: Type<'db>,

    /// Return type of the call.
    pub(crate) return_ty: Type<'db>,

    /// Constructor metadata used to normalize the declared return type before type checking.
    constructor_context: Option<ConstructorContext<'db>>,

    /// The inferable typevars in this signature.
    inferable_typevars: TypeVarSet<'db>,

    /// The type-variable inference result for this binding, if the callable is generic.
    inference: Option<TypeVarInference<'db>>,

    /// Whether the solver retried without the declared type.
    ignored_declared_constraints: bool,

    /// Whether these arguments construct a partial instead of completing a call.
    is_partial_application: bool,

    /// Information about which parameter(s) each argument was matched with, in argument source
    /// order.
    argument_matches: Box<[MatchedArgument<'db>]>,

    /// Whether an argument that supplies an indeterminate number of positional or keyword
    /// arguments is mapped to a variadic parameter (`*args` or `**kwargs`).
    variadic_argument_matched_to_variadic_parameter: bool,

    /// Bound types for parameters, in parameter source order, or `None` if no argument was matched
    /// to that parameter.
    parameter_tys: Box<[Option<Type<'db>>]>,

    /// Call binding errors, if any.
    errors: Vec<BindingError<'db>>,
}

impl<'db> Binding<'db> {
    /// Could this argument match on its own, ignoring the other arguments?
    fn accepts_argument(
        &self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        constraints: Construction<'_, '_, 'db>,
        argument_index: usize,
        call_argument: &CallArgument<'_, 'db>,
    ) -> bool {
        let matched_parameters = &self.argument_matches[argument_index].parameters;
        if matched_parameters.is_empty() {
            return matches!(
                call_argument,
                CallArgument::Variadic(variadic)
                    if variadic.sequence(db, env).is_some_and(|sequence| sequence.len().minimum() == 0)
            );
        }

        // A starred argument contributes its individual element types, not the type of
        // the iterable itself, and each element must match its corresponding parameter.
        matched_parameters.iter().all(|matched_parameter| {
            let parameter = &self.signature.parameters()[matched_parameter.index];
            if parameter.has_starred_annotation() && matched_parameter.expected_type.is_none() {
                return true;
            }

            let declared_type = matched_parameter.argument_context_type(parameter);
            let argument_type = call_argument
                .matched_type(declared_type, matched_parameter.argument_type)
                .unwrap_or(Type::unknown());

            argument_type
                .when_assignable_to(
                    db,
                    env,
                    declared_type.unwrap_or_else(|| parameter.annotated_type()),
                    constraints,
                    self.inferable_typevars,
                )
                .is_always_satisfied(db, env, self.inferable_typevars)
        })
    }

    // TODO: Move the `inferable` parameter from `ConstraintSet.solutions` to each of the
    // various constructors.
    fn constraint_solver_scope(
        &mut self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        tracked: InternedConstraintSet<'db>,
        inferable: Type<'db>,
    ) -> Option<TypeVarSet<'db>> {
        let Type::NominalInstance(instance) = inferable.project_type_form(db, env) else {
            return None;
        };
        let inferable = inferable_typevars_from_tuple(db, env, &instance)?;
        if !tracked
            .constraints(db)
            .query(|_, set| set.has_inferable_subjects(db, inferable))
        {
            self.errors.push(BindingError::InternalCallError(
                "`inferable` must include every type variable constrained by this set",
            ));
            self.set_return_type(Type::unknown());
            return None;
        }
        Some(inferable)
    }

    /// Checks the getter invoked by `property.__get__`, retaining its error and recovery type.
    fn check_property_getter(
        &mut self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        getter: Type<'db>,
        instance: Type<'db>,
        argument_index_offset: usize,
    ) {
        match getter.try_call(db, env, &CallArguments::positional([instance])) {
            Ok(bindings) => self.set_return_type(bindings.return_type(db, env)),
            Err(CallError(_, bindings)) => {
                self.set_return_type(bindings.return_type(db, env));
                self.errors.push(BindingError::PropertyGetterCallError(
                    PropertyAccessorCallError {
                        bindings,
                        argument_index_offset,
                    },
                ));
            }
        }
    }

    fn check_property_setter(
        &mut self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        setter: Type<'db>,
        instance: Type<'db>,
        value: Type<'db>,
        argument_index_offset: usize,
    ) {
        match setter.try_call(db, env, &CallArguments::positional([instance, value])) {
            Ok(bindings) => {
                let return_ty = bindings.return_type(db, env);
                // `property.__set__` returns `None` for ordinary setters, but preserving `Never`
                // keeps non-returning setters divergent.
                self.set_return_type(if return_ty.is_never() {
                    return_ty
                } else {
                    Type::none(db, env)
                });
            }
            Err(CallError(_, bindings)) => {
                self.errors.push(BindingError::PropertySetterCallError(
                    PropertyAccessorCallError {
                        bindings,
                        argument_index_offset,
                    },
                ));
                self.set_return_type(Type::unknown());
            }
        }
    }

    pub(crate) fn single(signature_type: Type<'db>, signature: Signature<'db>) -> Binding<'db> {
        let return_ty = signature.return_ty;
        Binding {
            signature,
            source_overload_index: 0,
            source_parameter_index_offset: 0,
            callable_type: signature_type,
            signature_type,
            return_ty,
            constructor_context: None,
            inferable_typevars: TypeVarSet::None,
            inference: None,
            ignored_declared_constraints: false,
            is_partial_application: false,
            argument_matches: Box::from([]),
            variadic_argument_matched_to_variadic_parameter: false,
            parameter_tys: Box::from([]),
            errors: vec![],
        }
    }

    /// Returns the matched-argument entry for a source call argument.
    ///
    /// [`CallableBinding`] prepends a synthetic bound receiver before matching bound methods, while
    /// inference still iterates over source call arguments. This method centralizes that offset.
    fn matched_argument_for_call_argument(
        &self,
        binding: &CallableBinding<'db>,
        argument_index: usize,
    ) -> Option<&MatchedArgument<'db>> {
        self.argument_matches
            .get(argument_index + usize::from(binding.bound_type.is_some()))
    }

    /// Returns the specialized wrapped-call parameter type for a forwarded argument.
    ///
    /// The forwarded outer arguments are first projected into a sub-call against the callable stored
    /// in `P`. The parameter matched by `argument_index` in that sub-call becomes the context for
    /// bidirectional inference.
    ///
    /// ```py
    /// def put_object(*, TagSet: list[Tag]) -> None: ...
    /// def wrapper[**P, R](func: Callable[P, R], /, **kwargs: P.kwargs) -> R: ...
    /// wrapper(put_object, TagSet=[{"Key": "k", "Value": "v"}])  # context is `list[Tag]`
    /// ```
    fn paramspec_argument_context(
        &self,
        context: &ParamSpecArgumentContext<'_, '_, 'db>,
    ) -> Option<Type<'db>> {
        let ParamSpecArgumentContext {
            db,
            env,
            constraints,
            binding,
            paramspec_value,
            arguments_types,
            argument_index,
            call_expression_tcx,
        } = *context;
        let callable = paramspec_value.to_callable_type(db, env)?;

        let (prefix, _) = self.signature.parameters().as_paramspec_with_prefix()?;
        let bound_argument_offset = usize::from(binding.bound_type.is_some());
        let (mut sub_arguments, sources) = select_paramspec_arguments(
            db,
            env,
            arguments_types,
            &self.argument_matches[bound_argument_offset..],
            prefix,
        );
        let sub_argument_index = sources
            .iter()
            .position(|source| source.argument_index == argument_index)?;
        // Clear the previously inferred type for this argument, if it was inferred in the previous
        // fixpoint iteration.
        sub_arguments.clear_types(sub_argument_index);

        let mut specialized_bindings =
            callable
                .bindings(db, env)
                .match_parameters(db, env, &sub_arguments);
        specialized_bindings.check_types_impl(
            db,
            env,
            constraints,
            &sub_arguments,
            call_expression_tcx,
            &[],
            CheckTypesMode::Finalize,
        );

        let mut contexts = Vec::new();
        for specialized_binding in specialized_bindings.iter_flat() {
            for (_, specialized_overload) in specialized_binding.matching_overloads() {
                let [specialized_parameter] = specialized_overload
                    .argument_matches()
                    .get(sub_argument_index)?
                    .parameters
                    .as_slice()
                else {
                    return None;
                };

                let parameter =
                    &specialized_overload.signature.parameters()[specialized_parameter.index];
                let mut parameter_type = specialized_parameter.argument_context_type(parameter)?;
                // Preserve gradual context such as `Callable[[int], Any]`, while marking unsolved
                // type variables in the same way as for arguments to an ordinary generic call.
                if let Some(generic) = specialized_overload.signature.generic_context {
                    let context = specialized_overload.argument_type_context_specialization(
                        db,
                        env,
                        generic,
                        specialized_overload.inference,
                        call_expression_tcx,
                    );
                    parameter_type =
                        parameter_type.apply_specialization(db, context.specialization);
                }
                contexts.push(parameter_type);
            }
        }
        (!contexts.is_empty()).then(|| UnionType::from_elements(db, env, contexts))
    }

    /// Prefer the corresponding element of an expected tuple return type. Otherwise,
    /// use the pack inferred from the receiver or arguments in the previous pass.
    fn typevartuple_argument_context(
        &self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        typevartuple: BoundTypeVarInstance<'db>,
        index: Option<NonZeroU32>,
        call_expression_tcx: TypeContext<'db>,
    ) -> TypeContext<'db> {
        // The entire pack is never a useful hint for a single argument.
        let Some(index) = index else {
            return TypeContext::default();
        };
        let index = index.get() as usize - 1;
        if let Some(expected_return_ty) = call_expression_tcx.expected_type()
            && let Some(element) =
                self.typevartuple_return_element(db, env, typevartuple, index, expected_return_ty)
        {
            return call_expression_tcx.with_expected_type(Some(element));
        }

        // The argument itself may have supplied this element. Feeding the promoted
        // parameter type back into it would widen literals on the next inference pass.
        let element = self
            .merged_specialization(db)
            .and_then(|specialization| specialization.get(db, typevartuple))
            .and_then(|ty| ty.exact_tuple_instance_spec(db))
            .and_then(|tuple| tuple.py_index(db, env, i32::try_from(index).ok()?).ok());
        TypeContext::new(element, TypeContextKind::Inferred)
    }

    /// For `result: tuple[Payload, list[int]] = collect({"value": 1}, [])`, the arguments
    /// receive `Payload` and `list[int]` as context without overriding their inferred types.
    fn typevartuple_return_element(
        &self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        typevartuple: BoundTypeVarInstance<'db>,
        pack_index: usize,
        expected_return_ty: Type<'db>,
    ) -> Option<Type<'db>> {
        let return_tuple = self.signature.return_ty.exact_tuple_instance_spec(db)?;
        let TupleSpec::Variable(return_tuple) = return_tuple.as_ref() else {
            return None;
        };
        if return_tuple.variable().typevartuple()?.identity(db) != typevartuple.identity(db) {
            return None;
        }

        let tuple_index = return_tuple.prefix_elements().len() + pack_index;
        let expected = expected_return_ty.exact_tuple_instance_spec(db)?;
        if expected
            .len()
            .maximum()
            .is_some_and(|length| tuple_index + return_tuple.suffix_elements().len() >= length)
        {
            return None;
        }
        expected
            .py_index(db, env, i32::try_from(tuple_index).ok()?)
            .ok()
    }

    /// Returns the type context to use for bidirectional inference of a source call argument.
    ///
    /// Request the shared argument specialization only when this parameter needs it. Unmatched
    /// arguments and parameters that use their type variable's upper bound do not need one.
    ///
    /// If no specialization of the parameter type can affect inference of the argument,
    /// retain the original annotation as the lookup key and omit the expected type.
    ///
    /// This method also handles `ParamSpec` forwarding, where a wrapper argument receives context
    /// from the wrapped callable's parameter.
    ///
    /// ```py
    /// def put_tags(tags: list[Tag], /) -> None: ...
    /// def wrapper[**P, R](func: Callable[P, R], /, *args: P.args) -> R: ...
    /// wrapper(put_tags, [{"Key": "k", "Value": "v"}])  # forwarded list gets `list[Tag]`
    /// ```
    #[expect(clippy::too_many_arguments)]
    pub(crate) fn argument_type_context(
        &self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        constraints: &ConstraintSetBuilder<'db>,
        binding: &CallableBinding<'db>,
        arguments_types: &CallArguments<'_, 'db>,
        argument_index: usize,
        expected_type_use: ExpectedTypeUse,
        call_expression_tcx: TypeContext<'db>,
        cache: &ArgumentContextCache<'db>,
    ) -> Option<ArgumentTypeContext<'db>> {
        let argument_matches = self.matched_argument_for_call_argument(binding, argument_index)?;
        let [matched_parameter] = argument_matches.parameters.as_slice() else {
            return None;
        };

        let parameter = &self.signature.parameters()[matched_parameter.index];
        let original_parameter_type = parameter.annotated_type();

        if parameter.has_starred_annotation()
            && matched_parameter.expected_type.is_none()
            && let Some((ts, _, _)) = typevartuple_parameter(db, original_parameter_type)
        {
            let context = self.typevartuple_argument_context(
                db,
                env,
                ts,
                argument_matches.typevartuple_index,
                call_expression_tcx,
            );
            return Some(ArgumentTypeContext::standard(
                original_parameter_type,
                context,
            ));
        }

        let raw_parameter_type = matched_parameter.argument_context_type(parameter)?;
        let mut parameter_type = raw_parameter_type;

        // If the parameter is a single non-ParamSpec type variable with an upper bound,
        // e.g., `typing.Self`, use the upper bound as type context. ParamSpec components
        // need to reach generic call specialization below, where earlier arguments can
        // specialize the full `ParamSpec`.
        if let Type::TypeVar(typevar) = parameter_type
            && !typevar.is_paramspec(db)
            && let Some(TypeVarBoundOrConstraints::UpperBound(bound)) =
                typevar.typevar(db).bound_or_constraints(db, env)
        {
            return Some(ArgumentTypeContext::standard(
                raw_parameter_type,
                TypeContext::new(Some(bound), TypeContextKind::Validity),
            ));
        }

        // Overloads can project different elements from the same unpacked tuple.
        // They share a lookup key, so preserve the context kind for each projection.
        if matched_parameter.expected_type.is_none()
            && !expected_type_use.needs_parameter_type(db, parameter_type)
        {
            return Some(ArgumentTypeContext::standard(
                original_parameter_type,
                TypeContext::default(),
            ));
        }

        let mut tcx_kind = TypeContextKind::preference();

        // If this is a generic call, specialize the parameter type using the computed constraints.
        if let Some(generic_context) = self.signature.generic_context {
            let ordinary_context = || {
                if let Some(context) = cache.ordinary.get() {
                    return Cow::Borrowed(context.as_ref());
                }
                let specialize = |tcx| {
                    self.argument_type_context_specialization(
                        db,
                        env,
                        generic_context,
                        self.inference,
                        tcx,
                    )
                };
                let uses_initial_annotation =
                    self.inference.is_none() && matched_parameter.expected_type.is_none();
                if uses_initial_annotation
                    && call_expression_tcx.expected_type().is_some()
                    && !parameter_type.may_depend_on_specialization(db, env)
                {
                    // An annotation such as `list[str] | None` can use the same specialization
                    // for every expected result. Leave the per-overload cache empty here,
                    // since another parameter may need this call's return constraints.
                    return specialize(TypeContext::default());
                }
                Cow::Borrowed(
                    cache
                        .ordinary
                        .get_or_init(|| specialize(call_expression_tcx)),
                )
            };

            // A `P.args`/`P.kwargs` parameter receives context from the `ParamSpec` specialization
            // checked during the previous fixpoint round.
            if let Type::TypeVar(typevar) = original_parameter_type
                && typevar.is_paramspec(db)
                && typevar.paramspec_attr(db).is_some()
            {
                // Specializing `P.args` or `P.kwargs` directly yields the entire parameter list,
                // which is not a valid type context for an individual argument.
                let paramspec = typevar.without_paramspec_attr(db);
                let paramspec_value = self
                    .merged_specialization(db)
                    .and_then(|merged| merged.get(db, paramspec))
                    .or_else(|| ordinary_context().specialization.get(db, paramspec))?
                    .as_paramspec_value(db)?;
                let specialized_parameter_type =
                    self.paramspec_argument_context(&ParamSpecArgumentContext {
                        db,
                        env,
                        constraints,
                        binding,
                        paramspec_value,
                        arguments_types,
                        argument_index,
                        call_expression_tcx,
                    })?;
                return Some(ArgumentTypeContext::paramspec(
                    original_parameter_type,
                    specialized_parameter_type,
                ));
            }

            let ordinary_context = ordinary_context();
            if let Type::TypeVar(variable) = parameter_type.resolve_type_alias(db)
                && let Some(parameter_tcx_kind) = ordinary_context.kind_for(db, variable)
            {
                tcx_kind = parameter_tcx_kind;
            }

            let mut specialization = ordinary_context.specialization;
            if self.inference.is_some()
                && let Some(hint) = cache.siblings.get_or_init(|| {
                    self.sibling_specialization(
                        db,
                        env,
                        binding,
                        arguments_types,
                        call_expression_tcx,
                        specialization,
                    )
                })
                && hint
                    .parameters
                    .as_ref()
                    .is_none_or(|params| params.contains(&matched_parameter.index))
            {
                specialization = hint.specialization;
            }
            let specialize = |ty: Type<'db>| {
                if specialization == ordinary_context.specialization
                    || !specialization
                        .types(db)
                        .contains(&Type::Dynamic(DynamicType::UnspecializedTypeVar))
                {
                    ty.apply_specialization(db, specialization)
                } else {
                    ty.apply_type_mapping(
                        db,
                        env,
                        &TypeMapping::ApplySpecialization(ApplySpecialization::ArgumentHint {
                            siblings: specialization,
                            ordinary: ordinary_context.specialization,
                            flipped: false,
                        }),
                        TypeContext::default(),
                    )
                }
            };
            // In T | Tree[T], a subtype in T can supply a hint for a subclass's
            // own type parameters. As in cycle recovery, flatten and deduplicate
            // the temporary union without dropping subtypes. Validation still
            // specializes the ordinary parameter type.
            parameter_type = match parameter_type.expand_top_level_aliases(db, env) {
                Type::Union(union)
                    if union.elements(db).iter().any(|member| {
                        member.as_typevar().is_some_and(|var| {
                            nested_members(db, env, Type::Union(union), var).is_some()
                        })
                    }) =>
                {
                    UnionType::from_elements_cycle_recovery(
                        db,
                        env,
                        union
                            .elements(db)
                            .iter()
                            .map(|&ty| specialize(ty).expand_top_level_aliases(db, env)),
                    )
                }
                _ => specialize(parameter_type),
            };
        }

        // A parameter specialized from type context that supplies no preference should preserve
        // that behavior.
        //
        // TODO: The concrete portion of a mixed parameter type such as `tuple[str, T]` should still
        // provide a solver preference. However, we conservatively disable the preference for the
        // entire type if `T` was specialized from type context that does not.
        if tcx_kind == TypeContextKind::preference()
            && !call_expression_tcx.should_prefer_expected_type()
            && parameter_type != raw_parameter_type
        {
            tcx_kind = call_expression_tcx.kind();
        }

        Some(ArgumentTypeContext::standard(
            raw_parameter_type,
            TypeContext::new(Some(parameter_type), tcx_kind),
        ))
    }

    /// For `x: T | list[T]`, a `list[int]` argument can match `T` with `T = list[int]` or
    /// `list[T]` with `T = int`. Using both bindings to specialize `list[T]` gives the next
    /// inference pass a hint of `list[int | list[int]]`. Repeating this can add more list layers.
    ///
    /// If the previous pass combined both matches, solve again for a hint.
    /// Given `def f[T](*xs: T | list[T])` and `f([1], [], [])`, keep the
    /// `list[T]` match of `[1]` and the expected return type. Exclude both
    /// empty lists together so neither can pass a growing element type back
    /// to the other. Call validation still uses all arguments.
    fn sibling_specialization(
        &self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        binding: &CallableBinding<'db>,
        arguments: &CallArguments<'_, 'db>,
        tcx: TypeContext<'db>,
        ordinary: Specialization<'db>,
    ) -> Option<SiblingHint<'db>> {
        let generic = ordinary.generic_context(db);
        // A single binding can't combine the bare and nested matches.
        let hints: SmallVec<[_; 2]> = generic
            .variables(db)
            .zip(ordinary.types(db))
            .filter_map(|(var, hint)| Some((var, hint.as_union()?)))
            .collect();
        if hints.is_empty() {
            return None;
        }
        let constraints = &ConstraintSetBuilder::new();
        let arguments = arguments.with_self(binding.bound_type);
        let call = CallInference {
            return_ty: self.unspecialized_return_type(db),
            inferable_typevars: self.inferable_typevars,
            ..CallInference::new(db, env, self, &arguments, tcx)
        };
        let mut ambiguous = FxHashSet::default();
        let mut siblings = self.argument_matches.to_vec();
        let mut recursive = FxHashSet::default();
        for (matched, argument) in siblings.iter_mut().zip(arguments.iter()) {
            matched.parameters.retain(|param| {
                let parameter = &self.signature.parameters()[param.index];
                let Some(actual) = argument
                    .matched_type(param.argument_context_type(parameter), param.argument_type)
                else {
                    return false;
                };
                let formal = param
                    .declared_type(parameter)
                    .expand_top_level_aliases(db, env);
                let members = actual
                    .as_union()
                    .map_or(std::slice::from_ref(&actual), |u| u.elements(db));
                let mut omit = false;
                let mut arms = SmallVec::<[_; 1]>::new();
                for &(var, hint) in &hints {
                    if let Some(nested) = nested_members(db, env, formal, var) {
                        if members
                            .iter()
                            .any(|&ty| call.can_match(constraints, ty, nested))
                        {
                            ambiguous.insert(var);
                            arms.push(nested);
                        }
                    } else if any_over_type(db, env, formal, false, |part| {
                        // In tuple[T | list[T]], look for a list among the bindings for T.
                        nested_members(db, env, part, var).is_some_and(|nested| {
                            hint.elements(db)
                                .iter()
                                .any(|&ty| call.can_match(constraints, ty, nested))
                        })
                    }) {
                        ambiguous.insert(var);
                        omit = true;
                    }
                }
                if !omit && arms.is_empty() {
                    return true;
                }
                recursive.insert(param.index);
                if omit || !formal.is_union() || actual.is_union() {
                    // We can't isolate one match inside a tuple, an intersection,
                    // or an argument whose type already combines both matches.
                    return false;
                }
                // Branch[Unknown] doesn't supply an element type yet. Let the
                // other arguments and the expected return type fill it in.
                if any_over_type(db, env, actual, false, |ty| ty.is_unknown()) {
                    return false;
                }
                param.restrict_to(actual, UnionType::from_elements(db, env, arms));
                true
            });
        }
        if ambiguous.is_empty() {
            return None;
        }
        let restricted = CallInference {
            argument_matches: &siblings,
            ..call
        };
        let inference = restricted.infer(constraints).inference?;
        let valid = restricted.accepts_arguments(inference.merged_specialization(db));
        let initial = self
            .argument_type_context_specialization(db, env, generic, None, tcx)
            .specialization;
        let specialization = inference.merged_specialization_with(db, |var, inferred| {
            if !ambiguous.contains(&var) {
                return ordinary.get(db, var);
            }
            let expected = initial.get(db, var)?;
            if valid && (expected.is_dynamic() || expected.has_unspecialized_type_var(db, env)) {
                inferred.or(Some(expected))
            } else {
                Some(expected)
            }
        });
        // If an argument needs to match the bare T, a list[T] sibling needs
        // the whole argument among its element types. Keep the ordinary hint
        // for such siblings unless the new hint works for the full call.
        Some(SiblingHint {
            specialization,
            parameters: (!valid || !call.accepts_arguments(specialization)).then_some(recursive),
        })
    }

    /// Returns the specialization that should be applied to the parameters of this overload for
    /// type context.
    ///
    /// Parameter types are specialized based on the constraints from the declared type of the
    /// call expression, as well as the argument types inferred from the previous round of
    /// fixpoint iteration.
    #[expect(
        clippy::unnecessary_wraps,
        reason = "Salsa supplies None while the inferred parameter context is resolving a cycle"
    )]
    fn argument_type_context_specialization(
        &self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        generic_context: GenericContext<'db>,
        inference: Option<TypeVarInference<'db>>,
        call_expression_tcx: TypeContext<'db>,
    ) -> Cow<'db, ArgumentContextSpecialization<'db>> {
        #[salsa::tracked(
            returns(as_ref),
            cycle_initial = |_, _, _, _| None,
            heap_size = ruff_memory_usage::heap_size,
        )]
        fn inferred_parameter_context<'db>(
            db: &'db dyn Db,
            key: ParameterContextKey<'db>,
        ) -> Option<ArgumentContextSpecialization<'db>> {
            let (generic_context, program, inference, return_context) = match key {
                ParameterContextKey::Uninferred(context) => {
                    return Some(ArgumentContextSpecialization {
                        specialization: context.repeat_specialization(
                            db,
                            Type::Dynamic(DynamicType::UnspecializedTypeVar),
                        ),
                        kinds: vec![None; context.len(db)],
                    });
                }
                ParameterContextKey::Inferred(inference) => {
                    let context = inference.generic_context(db);
                    (context, context.program(db), Some(inference), None)
                }
                ParameterContextKey::Explicit(key) => (
                    key.generic_context(db),
                    key.program(db),
                    key.inference(db),
                    key.return_context(db),
                ),
            };
            Some(parameter_context_specialization(
                db,
                &ProgramEnvironment::from_program(program),
                generic_context,
                inference,
                return_context,
            ))
        }

        // Calls whose expected type contributes no bounds can share a cache entry
        // with calls that have no expected type.
        let return_context = call_expression_tcx
            .expected_type()
            .map(|expected| ReturnTypeContext {
                return_ty: self.unspecialized_return_type(db),
                expected,
                kind: call_expression_tcx.kind(),
            })
            .filter(|context| {
                matches!(
                    context.bounds(db, env, generic_context),
                    CandidateSolutions::Constrained(_)
                )
            });
        if let Some(specialization) = inferred_parameter_context(
            db,
            ParameterContextKey::new(db, env, generic_context, inference, return_context),
        ) {
            return Cow::Borrowed(specialization);
        }
        Cow::Owned(parameter_context_specialization(
            db,
            env,
            generic_context,
            inference,
            return_context,
        ))
    }

    /// Records the overload's source definition index for later diagnostics.
    fn with_source_overload_index(mut self, source_overload_index: usize) -> Self {
        self.source_overload_index = source_overload_index;
        self
    }

    /// Returns the overload's source position in the defining function's overload list.
    fn source_overload_index(&self) -> usize {
        self.source_overload_index
    }

    fn replace_callable_type(&mut self, before: Type<'db>, after: Type<'db>) {
        if self.callable_type == before {
            self.callable_type = after;
        }
    }

    #[expect(clippy::unnecessary_wraps, reason = "Salsa returns None during cycles")]
    fn freshen_bound_typevars(
        &mut self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        delta: u32,
    ) {
        // Only regular callables reach this method. Constructors use `freshen_class_typevars` to
        // update each overload's instance type alongside its signature.
        // TODO: Express the distinction between regular and constructor bindings in the type system.
        debug_assert!(self.constructor_context.is_none());
        if self.signature.generic_context.is_none() {
            return;
        }
        // Synthesized overloads, such as those for TypedDict.get, often need the
        // same renaming at many call sites. Keep nonce selection local to the call.
        #[salsa::interned(debug, heap_size=ruff_memory_usage::heap_size)]
        struct Freshening<'db> {
            #[returns(copy)]
            program: crate::Program<'db>,
            #[returns(ref)]
            signature: Signature<'db>,
            #[returns(copy)]
            delta: u32,
        }

        #[salsa::tracked(
            returns(as_ref),
            cycle_result=|_, _, _| None,
            heap_size=ruff_memory_usage::heap_size
        )]
        fn freshened_signature<'db>(
            db: &'db dyn Db,
            key: Freshening<'db>,
        ) -> Option<Signature<'db>> {
            let env = &ProgramEnvironment::from_program(key.program(db));
            Some(
                key.signature(db)
                    .freshen_bound_typevars(db, env, key.delta(db)),
            )
        }

        let key = Freshening::new(db, env.program(db), &self.signature, delta);
        self.signature = freshened_signature(db, key)
            .cloned()
            .unwrap_or_else(|| self.signature.freshen_bound_typevars(db, env, delta));
        self.return_ty = self.initial_return_type(db);
    }

    /// A positional prefix followed only by defaulted parameters maps directly by index.
    /// Variadic parameters have no defaults and always go through the full matcher.
    fn try_match_positional_prefix(&mut self, count: usize) -> bool {
        let parameters = self.signature.parameters();
        if count > parameters.len()
            || !parameters.iter().take(count).all(Parameter::is_positional)
            || !parameters.iter().skip(count).all(Parameter::has_default)
        {
            return false;
        }

        self.argument_matches = (0..count)
            .map(|index| MatchedArgument {
                parameters: smallvec![MatchedParameter {
                    index,
                    argument_type: None,
                    expected_type: None,
                    provenance: InvalidArgumentTypeProvenance::Argument,
                }],
                matched: true,
                typevartuple_index: None,
            })
            .collect();
        self.parameter_tys = vec![None; parameters.len()].into_boxed_slice();
        self.variadic_argument_matched_to_variadic_parameter = false;
        true
    }

    fn match_parameters(
        &mut self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        arguments: &CallArguments<'_, 'db>,
    ) {
        let parameters = self.signature.parameters();
        let mut matcher = ArgumentMatcher::new(
            arguments,
            parameters,
            &mut self.errors,
            self.is_partial_application,
        );
        let mut keywords_arguments = vec![];
        for (argument_index, argument) in arguments.iter().enumerate() {
            match argument {
                CallArgument::Positional(_) | CallArgument::Synthetic(_) => {
                    let _ = matcher.match_positional(argument_index, argument.kind(), None, false);
                }
                CallArgument::Keyword { name, .. } => {
                    let _ = matcher.match_keyword(
                        argument_index,
                        argument.kind(),
                        None,
                        name,
                        InvalidArgumentTypeProvenance::Argument,
                    );
                }
                CallArgument::Variadic(variadic) => {
                    let _ = matcher.match_variadic(db, env, argument_index, variadic);
                }
                CallArgument::Keywords(keywords) => {
                    keywords_arguments.push((argument_index, keywords));
                }
            }
        }
        for (keywords_index, keywords_type) in keywords_arguments {
            matcher.match_keyword_variadic(db, env, keywords_index, keywords_type);
        }
        self.parameter_tys = vec![None; parameters.len()].into_boxed_slice();
        self.variadic_argument_matched_to_variadic_parameter =
            matcher.variadic_argument_matched_to_variadic_parameter;
        self.argument_matches = matcher.finish(db, env);
    }

    /// A disjoint literal argument rules out an overload regardless of how its type variables
    /// are specialized. For example, a `TypedDict` lookup can skip overloads for other literal keys.
    fn has_disjoint_literal_argument(
        &self,
        db: &'db dyn Db,
        arguments: &CallArguments<'_, 'db>,
    ) -> bool {
        self.can_defer_literal_mismatches()
            && self
                .argument_matches
                .iter()
                .zip(arguments.iter())
                .any(|(matched, argument)| self.is_disjoint_literal_argument(db, matched, argument))
    }

    fn can_defer_literal_mismatches(&self) -> bool {
        !self.is_partial_application
            && self
                .signature
                .parameters()
                .as_paramspec_with_prefix()
                .is_none()
    }

    fn is_disjoint_literal_argument(
        &self,
        db: &'db dyn Db,
        matched: &MatchedArgument<'db>,
        argument: &CallArgument<'_, 'db>,
    ) -> bool {
        if !matches!(
            argument,
            CallArgument::Positional(_) | CallArgument::Keyword { .. }
        ) {
            return false;
        }
        let [matched] = matched.parameters.as_slice() else {
            return false;
        };
        let parameter = &self.signature.parameters()[matched.index];
        if parameter.is_variadic()
            || parameter.is_keyword_variadic()
            || matched.expected_type.is_some()
        {
            return false;
        }
        let declared = parameter.annotated_type();
        let Some(actual) = argument
            .matched_type(declared, matched.argument_type)
            .and_then(Type::as_literal_value)
        else {
            return false;
        };
        match declared {
            Type::LiteralValue(expected) => actual.is_disjoint_from(db, expected),
            Type::Union(union) => union.elements(db).iter().all(|element| {
                element
                    .as_literal_value()
                    .is_some_and(|expected| actual.is_disjoint_from(db, expected))
            }),
            _ => false,
        }
    }

    fn check_types(
        &mut self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        arguments: &CallArguments<'_, 'db>,
        call_expression_tcx: TypeContext<'db>,
    ) {
        // Each overload is an independent inference problem. Two candidates can contain
        // typevars with the same identity but different specialized bounds, so sharing a
        // builder would make the second candidate reuse the first candidate's bounds.
        //
        // TODO: Ideally reuse of a `ConstraintSetBuilder` across any inference scope would be
        // semantically safe. Currently this is not true because the `ConstraintSetBuilder` interns
        // typevars by identity and pulls bounds/constraints off the first interned instance of a
        // given identity, but our current typevar representation explicitly allows multiple
        // `TypeVarInstance` for a single `TypeVarIdentity`, with bounds/constraints carried by the
        // `TypeVarInstance`. And we have cases (`Self` specialization, materialization) where we
        // create multiple instances of a single typevar identity with different
        // bounds/constraints. We should reconcile the invariants expected by the constraint solver
        // with those actually enforced by our typevar representation.
        let constraints = &ConstraintSetBuilder::new();
        let parameters = self.signature.parameters();

        if parameters.is_top() {
            self.errors
                .push(BindingError::CalledTopCallable(self.signature_type));
            return;
        }

        if matches!(parameters.kind(), ParametersKind::Gradual)
            && parameters
                .as_slice()
                .iter()
                .all(|parameter| parameter.is_variadic() || parameter.is_keyword_variadic())
        {
            self.check_keyword_unpack_key_types(db, env, constraints, arguments);
            return;
        }

        let call = CallInference::new(db, env, self, arguments, call_expression_tcx);
        let inferred = call
            .infer_structured(constraints)
            .unwrap_or_else(|| call.infer(constraints));
        self.ignored_declared_constraints = inferred.ignored_declared_constraints;

        let mut checker = ArgumentTypeChecker::new(
            db,
            env,
            self.signature_type,
            self.constructor_context.map(ConstructorContext::kind),
            &self.signature,
            arguments,
            &self.argument_matches,
            &mut self.parameter_tys,
            call_expression_tcx,
            &mut self.errors,
            inferred,
        );
        checker.check_argument_types(constraints);
        (self.inferable_typevars, self.inference, self.return_ty) = checker.finish();
    }

    fn check_keyword_unpack_key_types(
        &mut self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        constraints: &ConstraintSetBuilder<'db>,
        arguments: &CallArguments<'_, 'db>,
    ) {
        let mut num_synthetic_args = 0;

        for (argument_index, call_argument) in arguments.iter().enumerate() {
            let argument = call_argument.kind();
            let adjusted_argument_index = if matches!(argument, Argument::Synthetic) {
                num_synthetic_args += 1;
                None
            } else {
                Some(argument_index - num_synthetic_args)
            };

            let CallArgument::Keywords(keywords) = call_argument else {
                continue;
            };

            let argument_type = keywords.source_type().unwrap_or(Type::unknown());
            if let KeywordUnpackKeyTypeCheck::Invalid(provided_ty) =
                validate_keyword_unpack_key_type(
                    db,
                    env,
                    constraints,
                    argument_type,
                    TypeVarSet::None,
                )
            {
                self.errors.push(BindingError::InvalidKeyType {
                    argument_index: adjusted_argument_index,
                    provided_ty,
                });
            }
        }
    }

    pub(crate) fn set_return_type(&mut self, return_ty: Type<'db>) {
        self.return_ty = return_ty;
    }

    fn return_type(&self) -> Type<'db> {
        self.return_ty
    }

    /// Returns the bound types for each parameter, in parameter source order, or `None` if no
    /// argument was matched to that parameter.
    pub(crate) fn parameter_types(&self) -> &[Option<Type<'db>>] {
        &self.parameter_tys
    }

    /// Returns the reduced callable type exposed by this `functools.partial(...)` overload.
    fn functools_partial_return_type<'a>(
        &mut self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        call_arguments: &CallArguments<'a, 'db>,
    ) -> Option<Type<'db>> {
        // `partial(...)` receives the wrapped callable as its first explicit argument (after
        // constructor receiver handling).
        let func_ty = match self.parameter_types() {
            [Some(func_ty), ..] => *func_ty,
            _ => return None,
        };
        let imprecise_return_type = self.return_ty;
        let failed_synthesis_return_type =
            KnownClass::FunctoolsPartial.to_specialized_instance(db, env, &[Type::unknown()]);

        let (bound_call_arguments, partial_bindings, can_synthesize_signature) =
            Bindings::functools_partial_matched_bindings(db, env, func_ty, call_arguments)?;

        // Reuse call-binding machinery to resolve which wrapped overloads are compatible with
        // bound arguments and to surface binding diagnostics.
        let partial_bindings = match partial_bindings.check_types(
            db,
            env,
            &ConstraintSetBuilder::new(),
            &bound_call_arguments,
            TypeContext::default(),
            &[],
        ) {
            Ok(bindings) => bindings,
            Err(CallError(_, bindings)) => *bindings,
        };
        let new_return_type =
            partial_bindings.functools_partial_type(db, env, func_ty, self, &bound_call_arguments);

        Some(if !can_synthesize_signature {
            imprecise_return_type
        } else if new_return_type.is_never() {
            failed_synthesis_return_type
        } else {
            new_return_type
        })
    }

    /// Downstream constructor validation is deferred until after partial signatures are merged.
    fn clear_deferred_constructor_errors_for_partial_application(&mut self) {
        self.is_partial_application = true;
        self.errors.retain(|error| {
            !matches!(
                error,
                BindingError::MissingArguments { .. }
                    | BindingError::UnknownArgument { .. }
                    | BindingError::UnknownKeywordVariadicArgument { .. }
                    | BindingError::PositionalOnlyParameterAsKwarg { .. }
                    | BindingError::TooManyPositionalArguments { .. }
                    | BindingError::ParameterAlreadyAssigned { .. }
            )
        });
    }

    /// Collects the parameter-level effects of a `functools.partial(...)` application.
    fn partial_application(&self, arguments: &CallArguments<'_, 'db>) -> PartialApplication<'db> {
        let parameters = self.signature.parameters().as_slice();
        let mut partial_application = PartialApplication::new(parameters.len());

        for (argument, argument_matches) in arguments.iter().zip(&self.argument_matches) {
            match argument.kind() {
                Argument::Positional | Argument::Synthetic | Argument::Variadic => {
                    for matched_parameter in argument_matches.iter() {
                        let parameter_index = matched_parameter.index;
                        let parameter = &parameters[parameter_index];
                        if parameter.is_positional()
                            && parameter.annotated_type() != Type::Never
                            && !parameter.is_variadic()
                            && !parameter.is_keyword_variadic()
                        {
                            partial_application.bind_positionally(parameter_index);
                        }
                    }
                }
                Argument::Keyword(_) | Argument::Keywords => {
                    for matched_parameter in argument_matches.iter() {
                        let parameter_index = matched_parameter.index;
                        if partial_application.is_positionally_bound(parameter_index) {
                            continue;
                        }

                        let parameter = &parameters[parameter_index];
                        if parameter.is_positional_only()
                            || parameter.is_variadic()
                            || parameter.is_keyword_variadic()
                        {
                            continue;
                        }

                        partial_application.bind_by_keyword(
                            parameter_index,
                            (parameter.annotated_type() != Type::Never).then(|| {
                                argument
                                    .default_matched_type(matched_parameter.argument_type)
                                    .unwrap_or_else(Type::unknown)
                            }),
                        );
                    }
                }
            }
        }

        partial_application
    }

    /// Synthesizes this overload's reduced partial signature.
    fn partially_applied_signature(
        &self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        arguments: &CallArguments<'_, 'db>,
    ) -> Signature<'db> {
        let partial_application = self.partial_application(arguments);
        let signature = self.signature.specialize_for_partial_application(
            db,
            env,
            &partial_application,
            self.inference,
            self.unspecialized_return_type(db),
        );

        if signature.parameters() == self.signature.parameters() {
            return signature.partially_apply(db, &partial_application);
        }

        // Specializing `*args: *Ts` can replace one parameter with several positional parameters.
        // Rematch before reducing so bound arguments consume those positions and keyword bindings
        // still refer to the correct parameters after the expansion.
        let mut binding = Self::single(self.signature_type, signature);
        binding.match_parameters(db, env, arguments);
        let partial_application = binding.partial_application(arguments);
        binding.signature.partially_apply(db, &partial_application)
    }

    /// Returns the bound type for the specified parameter, or `None` if no argument was matched to
    /// that parameter.
    ///
    /// Returns an error if the parameter name is not found.
    pub(crate) fn parameter_type_by_name(
        &self,
        db: &'db dyn Db,
        parameter_name: &str,
        fallback_to_default: bool,
    ) -> Result<Option<Type<'db>>, UnknownParameterNameError> {
        let parameters = self.signature.parameters();

        let index = parameters
            .keyword_by_name(parameter_name)
            .map(|(i, _)| i)
            .ok_or(UnknownParameterNameError)?;

        let parameter_ty = self.parameter_tys[index];

        if parameter_ty.is_some() {
            Ok(parameter_ty)
        } else if fallback_to_default {
            Ok(parameters[index].default_type(db))
        } else {
            Ok(None)
        }
    }

    pub(crate) fn arguments_for_parameter<'a>(
        &'a self,
        call_arguments: &'a CallArguments<'a, 'db>,
        parameter_index: usize,
    ) -> impl Iterator<Item = (Argument<'a>, Type<'db>)> + 'a {
        call_arguments
            .iter()
            .zip(&self.argument_matches)
            .filter_map(move |(argument, argument_matches)| {
                let matched = argument_matches
                    .iter()
                    .find(|matched| matched.index == parameter_index)?;
                let parameter = &self.signature.parameters()[parameter_index];
                Some((
                    argument.kind(),
                    argument
                        .source_types()
                        .get_for_declared_type(matched.argument_context_type(parameter)),
                ))
            })
    }

    /// Mark this overload binding as an unmatched overload.
    fn mark_as_unmatched_overload(&mut self) {
        self.errors.push(BindingError::UnmatchedOverload);
    }

    fn report_diagnostics(
        &self,
        context: &CallDiagnosticContext<'_, '_, 'db, '_>,
        node: ast::AnyNodeRef,
        callable_ty: Type<'db>,
        compound_diag: Option<&CompoundDiagnostic<'_, 'db>>,
        matching_overload: Option<&MatchingOverloadLiteral<'db>>,
    ) {
        let mut reported_argument_errors: FxHashMap<_, SmallVec<[_; 1]>> = FxHashMap::default();
        for error in &self.errors {
            // Multiple elements of one starred argument can produce the same type error for a
            // variadic parameter. Deduplicate only when reporting: overload selection uses the
            // number of binding errors, so removing errors earlier could change inference.
            if let BindingError::InvalidArgumentType { argument_index, .. } = error {
                let reported = reported_argument_errors.entry(argument_index).or_default();
                if reported.contains(&error) {
                    continue;
                }
                reported.push(error);
            }

            error.report_diagnostic(context, node, callable_ty, compound_diag, matching_overload);
        }
    }

    fn has_errors_affecting_overload_resolution(&self) -> bool {
        self.errors
            .iter()
            .any(BindingError::affects_overload_resolution)
    }

    fn snapshot(&self) -> BindingSnapshot<'db> {
        BindingSnapshot {
            return_ty: self.return_ty,
            inferable_typevars: self.inferable_typevars,
            inference: self.inference,
            ignored_declared_constraints: self.ignored_declared_constraints,
            argument_matches: self.argument_matches.clone(),
            parameter_tys: self.parameter_tys.clone(),
            errors: self.errors.clone(),
        }
    }

    fn restore(&mut self, snapshot: BindingSnapshot<'db>) {
        let BindingSnapshot {
            return_ty,
            inferable_typevars,
            inference,
            ignored_declared_constraints,
            argument_matches,
            parameter_tys,
            errors,
        } = snapshot;

        self.return_ty = return_ty;
        self.inferable_typevars = inferable_typevars;
        self.inference = inference;
        self.ignored_declared_constraints = ignored_declared_constraints;
        self.argument_matches = argument_matches;
        self.parameter_tys = parameter_tys;
        self.errors = errors;
    }

    /// Returns a vector where each index corresponds to an argument position,
    /// and the value is the parameter index that argument maps to (if any).
    pub(crate) fn argument_matches(&self) -> &[MatchedArgument<'db>] {
        &self.argument_matches
    }

    pub(crate) fn merged_specialization(&self, db: &'db dyn Db) -> Option<Specialization<'db>> {
        self.inference
            .map(|inference| inference.merged_specialization(db))
    }

    /// Returns the merged specialization for this call while retaining missing bindings as
    /// unspecialized.
    pub(crate) fn partial_specialization(
        &self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
    ) -> Option<Specialization<'db>> {
        self.inference.map(|inference| {
            inference.merged_specialization_with(db, |_, inferred| {
                Some(
                    inferred
                        .filter(|ty| !ty.has_provisional_marker(db, env))
                        .unwrap_or(Type::Dynamic(DynamicType::UnspecializedTypeVar)),
                )
            })
        })
    }

    pub(crate) fn errors(&self) -> &[BindingError<'db>] {
        &self.errors
    }

    /// Resets the state of this binding to its initial state.
    fn reset(&mut self, db: &'db dyn Db) {
        self.return_ty = self.initial_return_type(db);
        self.inferable_typevars = TypeVarSet::None;
        self.inference = None;
        self.ignored_declared_constraints = false;
        self.argument_matches = Box::from([]);
        self.parameter_tys = Box::from([]);
        self.errors.clear();
    }
}

#[derive(Clone, Debug, get_size2::GetSize, salsa::SalsaValue)]
struct BindingSnapshot<'db> {
    return_ty: Type<'db>,
    inferable_typevars: TypeVarSet<'db>,
    inference: Option<TypeVarInference<'db>>,
    ignored_declared_constraints: bool,
    argument_matches: Box<[MatchedArgument<'db>]>,
    parameter_tys: Box<[Option<Type<'db>>]>,
    errors: Vec<BindingError<'db>>,
}

#[derive(Clone, Debug, get_size2::GetSize, salsa::SalsaValue)]
struct CallableBindingSnapshot<'db> {
    overload_result: Option<OverloadCallResult<'db>>,

    /// Represents the snapshot of the matched overload bindings.
    ///
    /// Usually this contains only the overloads that survived the initial arity check, to avoid
    /// duplicating errors when merging snapshots after a successful evaluation of all expanded
    /// argument lists. For provisional arity retries on expandable `*args`, however, it can also
    /// include overloads that were filtered out in step 1 so those overloads can be reconsidered
    /// against concrete expanded argument lists.
    matching_overloads: Vec<(usize, BindingSnapshot<'db>)>,
}

impl CallableBindingSnapshot<'_> {
    /// Merge another expanded argument list's bindings into this snapshot. Both snapshots must
    /// originate from the same snapshotter, so their overload indexes have the same order.
    fn update(&mut self, other: &Self) {
        for ((index, snapshot), (other_index, binding)) in self
            .matching_overloads
            .iter_mut()
            .zip(&other.matching_overloads)
        {
            debug_assert_eq!(index, other_index);
            if binding.errors.is_empty() {
                // If the binding has no errors, this means that the current argument list was
                // evaluated successfully and this is the matching overload.
                //
                // Clear the errors from the snapshot of this overload to signal this change ...
                snapshot.errors.clear();

                // ... and update the snapshot with the current state of the binding.
                snapshot.return_ty = binding.return_ty;
                snapshot.inferable_typevars = binding.inferable_typevars;
                snapshot.inference = binding.inference;
                snapshot.ignored_declared_constraints = binding.ignored_declared_constraints;
                snapshot
                    .argument_matches
                    .clone_from(&binding.argument_matches);
                snapshot.parameter_tys.clone_from(&binding.parameter_tys);
            }

            // If the errors in the snapshot was empty, then this binding is the matching overload
            // for a previously evaluated argument list. This means that we don't need to change
            // any information for an already matched overload binding.
            //
            // If it does have errors, we could extend it with the errors from evaluating the
            // current argument list. Arguably, this isn't required, since the errors in the
            // snapshot should already signal that this is an unmatched overload which is why we
            // don't do it. Similarly, due to this being an unmatched overload, there's no point in
            // updating the binding state.
        }
    }
}

/// A helper to take snapshots of the matched overload bindings for the current state of the
/// bindings.
struct CallableBindingSnapshotter(Vec<usize>);

impl CallableBindingSnapshotter {
    /// Creates a new snapshotter for the given indexes of the matched overloads.
    fn new(indexes: Vec<usize>) -> Self {
        debug_assert!(indexes.len() > 1);
        CallableBindingSnapshotter(indexes)
    }

    /// Takes a snapshot of the current state of the matched overload bindings.
    ///
    /// # Panics
    ///
    /// Panics if the indexes of the matched overloads are not valid for the given binding.
    fn take<'db>(&self, binding: &CallableBinding<'db>) -> CallableBindingSnapshot<'db> {
        CallableBindingSnapshot {
            overload_result: binding.overload_call_result.clone(),
            matching_overloads: self
                .0
                .iter()
                .map(|index| (*index, binding.overloads[*index].snapshot()))
                .collect(),
        }
    }

    /// Restores the state of the matched overload bindings from the given snapshot.
    fn restore<'db>(
        &self,
        binding: &mut CallableBinding<'db>,
        snapshot: CallableBindingSnapshot<'db>,
    ) {
        debug_assert_eq!(self.0.len(), snapshot.matching_overloads.len());
        binding.overload_call_result = snapshot.overload_result;
        for (index, snapshot) in snapshot.matching_overloads {
            binding.overloads[index].restore(snapshot);
        }
    }
}

/// Describes a callable for the purposes of diagnostics.
#[derive(Debug, Clone, PartialEq, Eq, get_size2::GetSize)]
pub(crate) struct CallableDescription<'a> {
    name: Cow<'a, str>,
    kind: Option<&'static str>,
}

#[salsa::tracked]
impl<'db> CallableDescription<'db> {
    /// Describe a function definition without inferring its signature, qualifying methods by
    /// their defining class. Cache the syntax lookup to avoid direct AST dependencies in callers.
    #[salsa::tracked(returns(ref), heap_size=ruff_memory_usage::heap_size)]
    pub(crate) fn from_overload(
        db: &'db dyn Db,
        function: OverloadLiteral<'db>,
    ) -> CallableDescription<'static> {
        let body_scope = function.body_scope(db);
        let index = semantic_index(db, body_scope.program_file(db));
        let class = index.class_definition_of_method(db, body_scope.file_scope_id(db));
        let mut name = class.and_then(|class| class.name(db)).map_or_else(
            || function.name(db).as_str().to_owned(),
            |class_name| format!("{class_name}.{}", function.name(db)),
        );
        name.shrink_to_fit();
        CallableDescription {
            name: Cow::Owned(name),
            kind: Some(if class.is_some() {
                "method"
            } else {
                "function"
            }),
        }
    }

    pub(crate) fn defining_class(
        db: &'db dyn Db,
        callable_type: Type<'db>,
    ) -> Option<ClassLiteral<'db>> {
        let function = match callable_type {
            Type::FunctionLiteral(function) => function,
            Type::BoundMethod(method) => method.function(db)?,
            Type::ClassLiteral(class) => return Some(class),
            _ => return None,
        };

        let semantic_index = semantic_index(db, function.program_file(db));
        let enclosing_scope = semantic_index.scope(function.definition(db).file_scope(db));
        let class_node = enclosing_scope.node().as_class()?;

        original_class_type(db, semantic_index.expect_single_definition(db, class_node))
    }

    pub(crate) fn new(
        db: &'db dyn Db,
        callable_type: Type<'db>,
    ) -> Option<CallableDescription<'db>> {
        Self::new_with_settings(db, callable_type, None)
    }

    pub(crate) fn name(&self) -> &str {
        &self.name
    }

    pub(crate) fn kind(&self) -> Option<&'static str> {
        self.kind
    }

    fn new_with_settings(
        db: &'db dyn Db,
        callable_type: Type<'db>,
        settings: Option<&DisplaySettings<'db>>,
    ) -> Option<CallableDescription<'db>> {
        fn qualified_function_name<'db>(
            db: &'db dyn Db,
            function: FunctionType<'db>,
            settings: Option<&DisplaySettings<'db>>,
        ) -> Cow<'db, str> {
            if let Some(settings) = settings
                && let Some(class) =
                    CallableDescription::defining_class(db, Type::FunctionLiteral(function))
            {
                Cow::Owned(format!(
                    "{}.{}",
                    class.display_with(db, settings.clone()),
                    function.name(db)
                ))
            } else {
                Cow::Borrowed(
                    CallableDescription::from_overload(db, function.literal(db).last_definition)
                        .name(),
                )
            }
        }

        match callable_type {
            Type::FunctionLiteral(function) => Some(CallableDescription {
                kind: Some(if function.name(db) == "__new__" {
                    "constructor"
                } else {
                    "function"
                }),
                name: qualified_function_name(db, function, settings),
            }),
            Type::ClassLiteral(class_type) => Some(CallableDescription {
                kind: Some("class"),
                name: settings
                    .map(|settings| {
                        Cow::Owned(class_type.display_with(db, settings.clone()).to_string())
                    })
                    .unwrap_or_else(|| Cow::Borrowed(class_type.name(db).as_str())),
            }),
            Type::SubclassOf(subclass) if let Some(typevar) = subclass.into_type_var() => {
                Some(CallableDescription {
                    kind: None,
                    name: Cow::Owned(format!("type[{}]", typevar.name(db))),
                })
            }
            Type::BoundMethod(bound_method) => Some({
                let function = bound_method.function(db)?;
                let kind = if function.name(db) == "__init__" {
                    None
                } else {
                    Some("bound method")
                };
                CallableDescription {
                    kind,
                    name: qualified_function_name(db, function, settings),
                }
            }),
            Type::KnownBoundMethod(KnownBoundMethodType::FunctionTypeDunderGet(function)) => {
                Some(match function.inner(db).as_function_literal() {
                    Some(function) => CallableDescription {
                        kind: Some("method wrapper `__get__` of function"),
                        name: Cow::Borrowed(function.name(db)),
                    },
                    None => CallableDescription {
                        kind: Some("method wrapper"),
                        name: Cow::Borrowed("__get__"),
                    },
                })
            }
            Type::KnownBoundMethod(KnownBoundMethodType::PropertyDunderGet(_)) => {
                Some(CallableDescription {
                    kind: Some("method wrapper"),
                    name: Cow::Borrowed("`__get__` of property"),
                })
            }
            Type::KnownBoundMethod(KnownBoundMethodType::PropertyDunderDelete(_)) => {
                Some(CallableDescription {
                    kind: Some("method wrapper"),
                    name: Cow::Borrowed("`__delete__` of property"),
                })
            }
            Type::WrapperDescriptor(kind) => Some(CallableDescription {
                kind: Some("wrapper descriptor"),
                name: Cow::Borrowed(match kind {
                    WrapperDescriptorKind::FunctionTypeDunderGet => "FunctionType.__get__",
                    WrapperDescriptorKind::PropertyDunderGet => "property.__get__",
                    WrapperDescriptorKind::PropertyDunderSet => "property.__set__",
                    WrapperDescriptorKind::PropertyDunderDelete => "property.__delete__",
                }),
            }),
            _ => None,
        }
    }
}

impl std::fmt::Display for CallableDescription<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        if let Some(kind) = self.kind {
            write!(f, "{kind} `{}`", self.name)
        } else {
            write!(f, "`{}`", self.name)
        }
    }
}

/// Information needed to emit a diagnostic regarding a parameter.
#[derive(Clone, Debug, PartialEq, Eq, get_size2::GetSize)]
pub(crate) struct ParameterContext {
    name: Option<ParameterDisplayName<Name>>,

    /// Position in the current, possibly specialized or expanded signature.
    signature_parameter_index: usize,

    /// Position of the original source declaration, before any parameter expansion.
    source_parameter_index: Option<usize>,

    /// Was the argument for this parameter passed positionally, and matched to a non-variadic
    /// positional parameter? (If so, we will provide the index in the diagnostic, not just the
    /// name.)
    positional: bool,
}

impl ParameterContext {
    fn new(parameter: &Parameter, index: usize, positional: bool) -> Self {
        Self {
            name: parameter
                .display_name()
                .map(ParameterDisplayName::into_owned),
            signature_parameter_index: index,
            source_parameter_index: parameter.source_parameter_index(),
            positional,
        }
    }
}

impl std::fmt::Display for ParameterContext {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        if let Some(name) = &self.name {
            if self.positional {
                write!(f, "{} (`{name}`)", self.signature_parameter_index + 1)
            } else {
                write!(f, "`{name}`")
            }
        } else {
            write!(f, "{}", self.signature_parameter_index + 1)
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, get_size2::GetSize)]
pub(crate) struct ParameterContexts(Vec<ParameterContext>);

impl std::fmt::Display for ParameterContexts {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let mut iter = self.0.iter();
        if let Some(first) = iter.next() {
            write!(f, "{first}")?;
            for param in iter {
                f.write_str(", ")?;
                write!(f, "{param}")?;
            }
        }
        Ok(())
    }
}

/// The function and source offsets used to locate a forwarded `ParamSpec` parameter.
#[derive(Clone, Copy, Debug, PartialEq, Eq, get_size2::GetSize, salsa::SalsaValue)]
pub(crate) struct ForwardedParameterSource<'db> {
    function: FunctionType<'db>,
    is_bound_method: bool,
    parameter_index_offset: usize,
    overload_index: usize,
}

impl<'db> ForwardedParameterSource<'db> {
    /// Locates the source parameter that accepted a forwarded argument.
    ///
    /// An unpacked variadic annotation can expand one source declaration into several callable
    /// parameters. Map each expanded parameter back to its shared `*args` or `**kwargs`
    /// declaration instead of interpreting its position as a source parameter index. Looking up
    /// the original position through the cached signature also avoids making the caller depend on
    /// the callback's entire AST.
    ///
    /// ```python
    /// from typing import Unpack
    ///
    /// def callback(*args: Unpack[tuple[int, str]]) -> None: ...
    /// ```
    fn source_parameter_index(
        self,
        db: &'db dyn Db,
        parameter: &ParameterContext,
    ) -> Option<usize> {
        let parameters = self
            .function
            .signature(db)
            .overloads
            .get(self.overload_index)?
            .parameters();
        if let Some(index) = parameter.source_parameter_index {
            return parameters
                .iter()
                .any(|source| source.source_parameter_index() == Some(index))
                .then_some(index);
        }

        // A synthesized parameter may only have a position in the forwarded signature.
        // Restore the omitted prefix before looking up its declaration.
        parameters
            .get(parameter.signature_parameter_index + self.parameter_index_offset)?
            .source_parameter_index()
    }

    /// Locates the matched source overload after restoring omitted receiver and prefix parameters.
    fn parameter_span(self, db: &'db dyn Db, parameter: &ParameterContext) -> (Span, Span) {
        let parameter_index = self.source_parameter_index(db, parameter);
        let (overloads, implementation) = self.function.overloads_and_implementation(db);
        overloads
            .get(self.overload_index)
            .copied()
            .or(implementation)
            .map(|overload| overload.parameter_span(db, parameter_index))
            .unwrap_or_else(|| self.function.parameter_span(db, parameter_index))
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, get_size2::GetSize, salsa::SalsaValue)]
pub(crate) enum InvalidArgumentTypeProvenance<'db> {
    Argument,
    OpenTypedDictExtraItems,
    UnpackedKeyword(StringLiteralType<'db>),
}

/// A statically known combination of arguments that makes a stdlib `dataclass` decorator invalid.
///
/// Each variant represents a combination that causes the returned decorator to raise when applied
/// to a class.
#[derive(Clone, Copy, Debug, PartialEq, Eq, get_size2::GetSize)]
pub(crate) enum InvalidDataclassArgument {
    /// `order=True` combined with `eq=False`.
    OrderRequiresEq,
    /// `weakref_slot=True` combined with `slots=False`.
    WeakrefSlotRequiresSlots,
}

/// Argument and parameter context for a specialization error.
///
/// This preserves the expected type, the provided type when available, and the parameter
/// definition so diagnostics can explain the failed inference in terms of the original call.
#[derive(Clone, Debug, PartialEq, Eq, get_size2::GetSize, salsa::SalsaValue)]
pub(crate) struct SpecializationErrorContext<'db> {
    parameter_definition: Option<Definition<'db>>,
    provenance: InvalidArgumentTypeProvenance<'db>,
    expected_ty: Type<'db>,
    /// Absent when inference combines multiple arguments into a variadic tuple.
    provided_ty: Option<Type<'db>>,
}

#[derive(Clone, Debug, PartialEq, Eq, get_size2::GetSize, salsa::SalsaValue)]
pub(crate) enum BindingError<'db> {
    /// The type of an argument is not assignable to the annotated type of its corresponding
    /// parameter.
    InvalidArgumentType {
        parameter: ParameterContext,
        argument_index: Option<usize>,
        /// Last argument when this error describes all arguments matched to a variadic parameter.
        last_argument_index: Option<usize>,
        expected_ty: Type<'db>,
        provided_ty: Type<'db>,
        provenance: InvalidArgumentTypeProvenance<'db>,
        /// The callable that actually declared the parameter, when reached through a `ParamSpec`.
        parameter_source: Option<ForwardedParameterSource<'db>>,
    },
    /// The type of the keyword-variadic argument's key is not `str`.
    InvalidKeyType {
        argument_index: Option<usize>,
        provided_ty: Type<'db>,
    },
    /// One or more required parameters (that is, with no default) is not supplied by any argument.
    MissingArguments {
        parameters: ParameterContexts,
        /// If the missing arguments are for a `ParamSpec`, this contains the `ParamSpec` typevar.
        /// This is used to provide more informative error messages explaining why `*args` and
        /// `**kwargs` are required.
        paramspec: Option<BoundTypeVarInstance<'db>>,
    },
    /// A call argument can't be matched to any parameter.
    UnknownArgument {
        argument_name: ast::name::Name,
        argument_index: Option<usize>,
    },
    /// An unpacked keyword argument may contain names that don't match any parameter.
    UnknownKeywordVariadicArgument {
        argument_index: Option<usize>,
    },
    /// A positional-only parameter is passed as keyword argument.
    PositionalOnlyParameterAsKwarg {
        argument_index: Option<usize>,
        parameter: ParameterContext,
    },
    /// More positional arguments are provided in the call than can be handled by the signature.
    TooManyPositionalArguments {
        first_excess_argument_index: Option<usize>,
        expected_positional_count: usize,
        provided_positional_count: usize,
    },
    /// Multiple arguments were provided for a single parameter.
    ParameterAlreadyAssigned {
        argument_index: Option<usize>,
        parameter: ParameterContext,
    },
    /// An inferred specialization was invalid.
    SpecializationError {
        error: SpecializationError<'db>,
        argument_index: Option<usize>,
        argument: Option<SpecializationErrorContext<'db>>,
    },
    PropertyHasNoGetter(PropertyInstanceType<'db>),
    PropertyHasNoSetter(PropertyInstanceType<'db>),
    PropertyHasNoDeleter(PropertyInstanceType<'db>),
    PropertyGetterCallError(PropertyAccessorCallError<'db>),
    PropertySetterCallError(PropertyAccessorCallError<'db>),
    /// The call itself might be well constructed, but an error occurred while evaluating the call.
    /// We use this variant to report errors in `property.__delete__`, which can occur when the
    /// call to the underlying deleter fails.
    InternalCallError(&'static str),
    /// This overload binding of the callable does not match the arguments.
    // TODO: We could expand this with an enum to specify why the overload is unmatched.
    UnmatchedOverload,
    /// The callable type is a top materialization (e.g., `Top[Callable[..., object]]`), which
    /// represents the infinite union of all callables. While such types *are* callable (they pass
    /// `callable()`), any specific call should fail because we don't know the actual signature.
    CalledTopCallable(Type<'db>),
    /// The `@dataclass` decorator was applied to an invalid target.
    InvalidDataclassApplication(InvalidDataclassTarget),
    /// The stdlib `dataclass` decorator factory was called with incompatible arguments.
    InvalidDataclassArgument(InvalidDataclassArgument),
}

#[derive(Clone, Debug, get_size2::GetSize, salsa::SalsaValue)]
pub(crate) struct PropertyAccessorCallError<'db> {
    bindings: Box<Bindings<'db>>,
    argument_index_offset: usize,
}

impl PartialEq for PropertyAccessorCallError<'_> {
    fn eq(&self, other: &Self) -> bool {
        self.argument_index_offset == other.argument_index_offset
            && self.bindings.callable_type() == other.bindings.callable_type()
            && self
                .bindings
                .iter_flat()
                .flatten()
                .flat_map(Binding::errors)
                .eq(other
                    .bindings
                    .iter_flat()
                    .flatten()
                    .flat_map(Binding::errors))
    }
}

impl Eq for PropertyAccessorCallError<'_> {}

impl BindingError<'_> {
    /// Returns whether this error is relevant to `functools.partial(...)` construction.
    ///
    /// These errors are used both to filter incompatible wrapped overloads and to report
    /// statically-detectable call-shape errors at construction time. (Runtime `functools.partial`
    /// can defer some call-shape errors until invocation.)
    ///
    /// For example, `partial(f, 1)` should ignore `MissingArguments` for the parameters that stay
    /// unbound, while `partial(f, "x")` should still report `InvalidArgumentType` immediately.
    fn is_relevant_for_partial_application(&self) -> bool {
        matches!(
            self,
            Self::InvalidArgumentType { .. }
                | Self::InvalidKeyType { .. }
                | Self::UnknownArgument { .. }
                | Self::UnknownKeywordVariadicArgument { .. }
                | Self::PositionalOnlyParameterAsKwarg { .. }
                | Self::TooManyPositionalArguments { .. }
                | Self::ParameterAlreadyAssigned { .. }
                | Self::SpecializationError { .. }
        )
    }

    fn maybe_apply_argument_index_offset(mut self, offset: Option<usize>) -> Self {
        if let Some(offset) = offset {
            self.apply_argument_index_offset(offset);
        }
        self
    }

    /// Rewrites every stored argument index with the provided mapping function.
    /// An index mapped to `None` reports the error on the whole call expression.
    ///
    /// This supports both simple offsets and sparse sub-call remapping. For a forwarded `ParamSpec`
    /// call, the sub-call only contains the arguments supplied to `P`. An error at sub-call
    /// argument `0` might therefore refer to outer-call argument `1`:
    ///
    /// ```py
    /// def wrapper[**P, R](func: Callable[P, R], /, *args: P.args) -> R: ...
    /// wrapper(func, "bad")  # sub-call index 0 maps back to the outer `"bad"` argument
    /// ```
    fn map_argument_indices(&mut self, mut map: impl FnMut(Option<usize>) -> Option<usize>) {
        let mut remap = |argument_index: &mut Option<usize>| {
            *argument_index = map(*argument_index);
        };
        match self {
            BindingError::InvalidArgumentType {
                argument_index,
                last_argument_index,
                ..
            } => {
                remap(argument_index);
                remap(last_argument_index);
            }

            BindingError::InvalidKeyType { argument_index, .. }
            | BindingError::UnknownArgument { argument_index, .. }
            | BindingError::UnknownKeywordVariadicArgument { argument_index }
            | BindingError::PositionalOnlyParameterAsKwarg { argument_index, .. }
            | BindingError::ParameterAlreadyAssigned { argument_index, .. }
            | BindingError::SpecializationError { argument_index, .. } => {
                remap(argument_index);
            }

            BindingError::TooManyPositionalArguments {
                first_excess_argument_index,
                ..
            } => {
                remap(first_excess_argument_index);
            }

            BindingError::CalledTopCallable(..)
            | BindingError::InternalCallError(..)
            | BindingError::InvalidDataclassApplication(..)
            | BindingError::InvalidDataclassArgument(..)
            | BindingError::MissingArguments { .. }
            | BindingError::UnmatchedOverload
            | BindingError::PropertyHasNoGetter(..)
            | BindingError::PropertyHasNoSetter(..)
            | BindingError::PropertyHasNoDeleter(..)
            | BindingError::PropertyGetterCallError(..)
            | BindingError::PropertySetterCallError(..) => {}
        }
    }

    /// Applies the given offset to the argument indices in this error, if any.
    ///
    /// This is mainly used to adjust error argument indices for errors that were generated in a
    /// sub-call for a `ParamSpec`, where the argument indices are relative to the sub-call's
    /// argument list rather than the original call's argument list. The `offset` should be the
    /// number of arguments in the original call that were matched before the `ParamSpec` component.
    fn apply_argument_index_offset(&mut self, offset: usize) {
        self.map_argument_indices(|argument_index| argument_index.map(|index| index + offset));
    }
}

/// The target of an invalid `@dataclass` application.
#[derive(Debug, Clone, Copy, PartialEq, Eq, get_size2::GetSize)]
pub(crate) enum InvalidDataclassTarget {
    NamedTuple,
    TypedDict,
    Enum,
    Protocol,
}

/// Returns the type of a `getattr` call, or `None` to keep typeshed's return type.
///
/// `declared_return_type` is included in the result if the attribute is possibly missing.
fn getattr_return_type<'db>(
    db: &'db dyn Db,
    env: &ProgramEnvironment<'db>,
    object: Type<'db>,
    name: Type<'db>,
    default: Option<Type<'db>>,
    declared_return_type: Type<'db>,
) -> Option<Type<'db>> {
    // A union of literals would lose the connection between each name and its attribute, which
    // leads to false positives in `for name in ("min", "max"): getattr(obj, name)()`.
    let name = name.resolve_string_literal(db)?.value(db);

    let (attribute, fallback) = match object.member(db, env, name).into_lookup_result(db, env) {
        // We consider many attributes to be always defined even though they may be missing at
        // runtime, so the default is always a possible result.
        Ok(member) => (member.inner_type(), default.unwrap_or(Type::Never)),
        Err(LookupError::PossiblyUndefined(member)) => (member.inner_type(), declared_return_type),
        Err(LookupError::Undefined(_)) => return None,
    };

    // `hasattr(obj, "attr")` narrows an undeclared attribute to `object`. Keep `Any` so that the
    // result remains usable.
    if attribute.is_object() {
        return None;
    }

    Some(UnionType::from_two_elements(db, env, attribute, fallback))
}

/// Returns the invalid dataclass target for a class literal, if any.
fn invalid_dataclass_target<'db>(
    db: &'db dyn Db,
    class_literal: &ClassLiteral<'db>,
) -> Option<InvalidDataclassTarget> {
    if matches!(class_literal, ClassLiteral::DynamicNamedTuple(_))
        || class_literal
            .as_static()
            .is_some_and(|class| class.has_named_tuple_class_in_mro(db))
    {
        Some(InvalidDataclassTarget::NamedTuple)
    } else if class_literal.is_typed_dict(db) {
        Some(InvalidDataclassTarget::TypedDict)
    } else if is_enum_class(db, Type::from(*class_literal)) {
        Some(InvalidDataclassTarget::Enum)
    } else if class_literal.is_protocol(db) {
        Some(InvalidDataclassTarget::Protocol)
    } else {
        None
    }
}

impl<'db> BindingError<'db> {
    /// Which stored keyword must the caller replace to make this overload applicable?
    /// A positional argument or an incompatible call shape cannot be repaired by an override.
    fn partial_keyword_override<'a>(
        &self,
        db: &'db dyn Db,
        arguments: &'a CallArguments<'_, 'db>,
        signature: &Signature<'db>,
    ) -> Option<(&'a str, Type<'db>)> {
        let (index, provenance, expected) = match self {
            Self::InvalidArgumentType {
                argument_index: Some(index),
                expected_ty,
                provenance,
                ..
            } => (index, provenance, Some(*expected_ty)),
            Self::SpecializationError {
                argument_index: Some(index),
                argument: Some(argument),
                ..
            } => (index, &argument.provenance, None),
            _ => return None,
        };
        let name = match (arguments.get(*index)?.kind(), provenance) {
            (Argument::Keyword(name), _) => name,
            (Argument::Keywords, InvalidArgumentTypeProvenance::UnpackedKeyword(name)) => {
                name.value(db)
            }
            _ => return None,
        };
        let expected = expected.or_else(|| {
            let parameters = signature.parameters();
            let (_, parameter) = parameters
                .keyword_by_name(name)
                .or_else(|| parameters.keyword_variadic())?;
            Some(parameter.annotated_type())
        })?;
        Some((name, expected))
    }

    /// Returns `true` if this error indicates the overload didn't match the call arguments.
    ///
    /// Returns `false` for semantic errors where the overload matched the types but the
    /// usage is invalid for other reasons (e.g., applying `@dataclass` to a `NamedTuple`).
    /// These semantic errors should be reported directly rather than causing "no matching
    /// overload" errors.
    fn affects_overload_resolution(&self) -> bool {
        match self {
            // Semantic errors: the overload matched, but the usage is invalid
            Self::InvalidDataclassApplication(_)
            | Self::InvalidDataclassArgument(_)
            | Self::PropertyHasNoGetter(_)
            | Self::PropertyHasNoSetter(_)
            | Self::PropertyHasNoDeleter(_)
            | Self::PropertyGetterCallError(_)
            | Self::PropertySetterCallError(_)
            | Self::CalledTopCallable(_)
            | Self::InternalCallError(_) => false,

            // Matching errors: the overload doesn't apply to these arguments
            Self::InvalidArgumentType { .. }
            | Self::InvalidKeyType { .. }
            | Self::MissingArguments { .. }
            | Self::UnknownArgument { .. }
            | Self::UnknownKeywordVariadicArgument { .. }
            | Self::PositionalOnlyParameterAsKwarg { .. }
            | Self::TooManyPositionalArguments { .. }
            | Self::ParameterAlreadyAssigned { .. }
            | Self::SpecializationError { .. }
            | Self::UnmatchedOverload => true,
        }
    }

    fn report_diagnostic(
        &self,
        context: &CallDiagnosticContext<'_, '_, 'db, '_>,
        node: ast::AnyNodeRef,
        callable_ty: Type<'db>,
        compound_diag: Option<&CompoundDiagnostic<'_, 'db>>,
        matching_overload: Option<&MatchingOverloadLiteral<'_>>,
    ) {
        let db = context.db();
        let env = context.program_environment();
        let describe_callable = || CallableDescription::new(db, callable_ty);
        let callable_kind = match callable_ty {
            Type::FunctionLiteral(_) => "Function",
            Type::BoundMethod(_) => "Method",
            _ => "Callable",
        };

        match self {
            Self::InvalidArgumentType {
                parameter,
                argument_index,
                last_argument_index,
                expected_ty,
                provided_ty,
                provenance,
                parameter_source,
            } => {
                // TODO: Ideally we would not emit diagnostics for `TypedDict` literal arguments
                // here (see `diagnostic::is_invalid_typed_dict_literal`). However, we may have
                // silenced diagnostics during overload evaluation, and rely on the assignability
                // diagnostic being emitted here.

                let mut range = context.get_range(node, *argument_index);
                if let Some(last) = last_argument_index {
                    range = range.cover(context.get_range(node, Some(*last)));
                }
                let Some(builder) = context.report_lint(&INVALID_ARGUMENT_TYPE, range) else {
                    return;
                };

                let defining_class =
                    CallableDescription::defining_class(db, callable_ty).map(Type::ClassLiteral);
                let types = [*provided_ty, *expected_ty]
                    .into_iter()
                    .chain(defining_class);
                let display_settings =
                    DisplaySettings::from_possibly_ambiguous_types(db, env, types);
                let callable_description = CallableDescription::new_with_settings(
                    db,
                    callable_ty,
                    Some(&display_settings),
                );
                let provided_ty_display =
                    provided_ty.display_with(db, env, display_settings.clone());
                let expected_ty_display = expected_ty.display_with(db, env, display_settings);

                let mut diag = builder.into_diagnostic(format_args!(
                    "Argument{} is incorrect",
                    callable_description.map_or_default(|description| format!(" to {description}"))
                ));
                if matches!(
                    provenance,
                    InvalidArgumentTypeProvenance::OpenTypedDictExtraItems
                ) {
                    diag.set_primary_annotation_message(format_args!(
                        "Possible extra items in unpacked open `TypedDict` have type \
                         `{provided_ty_display}`, expected `{expected_ty_display}`"
                    ));
                } else {
                    diag.set_primary_annotation_message(format_args!(
                        "Expected `{expected_ty_display}`, found `{provided_ty_display}`"
                    ));
                }

                let error_context = provided_ty.assignability_error_context(db, env, *expected_ty);
                error_context.attach_to(db, env, &mut diag);

                if let Some(parameter_source) = parameter_source {
                    let (name_span, parameter_span) =
                        parameter_source.parameter_span(db, parameter);
                    let callable_kind = if parameter_source.is_bound_method {
                        "Method"
                    } else {
                        "Function"
                    };
                    let mut sub = SubDiagnostic::new(
                        SubDiagnosticSeverity::Info,
                        format_args!("{callable_kind} defined here"),
                    );
                    sub.annotate(Annotation::primary(name_span));
                    sub.annotate(
                        Annotation::secondary(parameter_span).message("Parameter declared here"),
                    );
                    diag.sub(sub);
                }

                if let Some(matching_overload) = matching_overload {
                    if let Some(overload_literal) = matching_overload.get(db) {
                        let mut sub = SubDiagnostic::new(
                            SubDiagnosticSeverity::Info,
                            "Matching overload defined here",
                        );
                        let parameter_index = if parameter_source.is_some() {
                            let argument_is_positional = Self::get_argument_node(
                                node,
                                argument_index.map(|index| index + context.argument_index_offset),
                            )
                            .map_or(parameter.positional, |argument| {
                                matches!(argument, ArgOrKeyword::Arg(_))
                            });
                            overload_literal
                                .signature(db)
                                .parameters()
                                .iter()
                                .find(|candidate| {
                                    if argument_is_positional {
                                        candidate.is_variadic()
                                    } else {
                                        candidate.is_keyword_variadic()
                                    }
                                })
                                .and_then(Parameter::source_parameter_index)
                        } else {
                            parameter.source_parameter_index
                        };
                        let (name_span, parameter_span) =
                            overload_literal.parameter_span(db, parameter_index);
                        sub.annotate(Annotation::primary(name_span));
                        sub.annotate(
                            Annotation::secondary(parameter_span)
                                .message("Parameter declared here"),
                        );
                        diag.sub(sub);
                        diag.info(format_args!(
                            "Non-matching overloads for {} `{}`:",
                            matching_overload.kind,
                            matching_overload.function.name(context.db())
                        ));
                        for (overload_index, overload) in matching_overload
                            .candidate_overloads(db)
                            .take(MAXIMUM_OVERLOADS)
                        {
                            if overload_index == matching_overload.index {
                                continue;
                            }
                            diag.info(format_args!(
                                "  {}",
                                overload.signature(db).display(db, env)
                            ));
                        }
                        if matching_overload.candidate_count() > MAXIMUM_OVERLOADS {
                            diag.info(format_args!(
                                "... omitted {remaining} overloads",
                                remaining = matching_overload.candidate_count() - MAXIMUM_OVERLOADS
                            ));
                        }
                    }
                } else if parameter_source.is_none()
                    && let Some((name_span, parameter_span)) =
                        callable_ty.parameter_span(context.db(), parameter.source_parameter_index)
                {
                    let mut sub = SubDiagnostic::new(
                        SubDiagnosticSeverity::Info,
                        format_args!("{callable_kind} defined here"),
                    );
                    sub.annotate(Annotation::primary(name_span));
                    sub.annotate(
                        Annotation::secondary(parameter_span).message("Parameter declared here"),
                    );
                    diag.sub(sub);
                }

                if let Some(compound_diag) = compound_diag {
                    compound_diag.add_context(db, env, &mut diag);
                }

                // If the type comes from first-party code, the user may have some control over
                // the parameter annotation; provide additional context to help them fix it.
                if callable_ty
                    .definition(db, env)
                    .and_then(|definition| definition.file(context.db()))
                    .is_some_and(|file| context.db().should_check_file(file))
                {
                    note_numbers_module_not_supported(
                        db,
                        env,
                        &mut diag,
                        *expected_ty,
                        *provided_ty,
                    );
                }

                add_invariant_generic_hints(db, env, &mut diag, *expected_ty, *provided_ty);
            }

            Self::InvalidKeyType {
                argument_index,
                provided_ty,
            } => {
                let range = context.get_range(node, *argument_index);
                let Some(builder) = context.report_lint(&INVALID_ARGUMENT_TYPE, range) else {
                    return;
                };
                let provided_ty_display = provided_ty.display(db, env);
                let mut diag = builder.into_diagnostic(
                    "Argument expression after ** must be a mapping with `str` key type",
                );
                diag.set_primary_annotation_message(format_args!("Found `{provided_ty_display}`"));

                if let Some(compound_diag) = compound_diag {
                    compound_diag.add_context(db, env, &mut diag);
                }
            }

            Self::TooManyPositionalArguments {
                first_excess_argument_index,
                expected_positional_count,
                provided_positional_count,
            } => {
                let range = context.get_range(node, *first_excess_argument_index);
                if let Some(builder) = context.report_lint(&TOO_MANY_POSITIONAL_ARGUMENTS, range) {
                    let mut diag = builder.into_diagnostic(format_args!(
                        "Too many positional arguments{}: expected \
                        {expected_positional_count}, got {provided_positional_count}",
                        describe_callable()
                            .map_or_default(|description| format!(" to {description}"))
                    ));
                    if let Some(compound_diag) = compound_diag {
                        compound_diag.add_context(db, env, &mut diag);
                    } else if let Some(spans) = callable_ty.function_spans(context.db()) {
                        let mut sub = SubDiagnostic::new(
                            SubDiagnosticSeverity::Info,
                            format_args!("{callable_kind} signature here"),
                        );
                        sub.annotate(Annotation::primary(spans.signature));
                        diag.sub(sub);
                    }
                }
            }

            Self::MissingArguments {
                parameters,
                paramspec,
            } => {
                let range = all_arguments_range(node);
                if let Some(builder) = context.report_lint(&MISSING_ARGUMENT, range) {
                    let s = if parameters.0.len() == 1 { "" } else { "s" };
                    let mut diag = builder.into_diagnostic(format_args!(
                        "No argument{s} provided for required parameter{s} {parameters}{}",
                        describe_callable()
                            .map_or_default(|description| format!(" of {description}"))
                    ));
                    if let Some(compound_diag) = compound_diag {
                        compound_diag.add_context(db, env, &mut diag);
                    } else {
                        let span = callable_ty.parameter_span(
                            context.db(),
                            match parameters.0.as_slice() {
                                [parameter] => parameter.source_parameter_index,
                                _ => None,
                            },
                        );
                        if let Some((_, parameter_span)) = span {
                            let mut sub = SubDiagnostic::new(
                                SubDiagnosticSeverity::Info,
                                format_args!("Parameter{s} declared here"),
                            );
                            sub.annotate(Annotation::primary(parameter_span));
                            diag.sub(sub);
                        }
                    }
                    if let Some(paramspec) = paramspec {
                        let paramspec_name = paramspec.name(context.db());
                        diag.sub(SubDiagnostic::new(
                            SubDiagnosticSeverity::Info,
                            format_args!(
                                "These arguments are required because `ParamSpec` `{paramspec_name}` \
                                 could represent any set of parameters at runtime"
                            ),
                        ));
                    }
                }
            }

            Self::UnknownArgument {
                argument_name,
                argument_index,
            } => {
                let range = context.get_range(node, *argument_index);
                if let Some(builder) = context.report_lint(&UNKNOWN_ARGUMENT, range) {
                    let mut diag = builder.into_diagnostic(format_args!(
                        "Argument `{argument_name}` does not match any known parameter{}",
                        describe_callable()
                            .map_or_default(|description| format!(" of {description}"))
                    ));
                    if let Some(compound_diag) = compound_diag {
                        compound_diag.add_context(db, env, &mut diag);
                    } else if let Some(spans) = callable_ty.function_spans(context.db()) {
                        let mut sub = SubDiagnostic::new(
                            SubDiagnosticSeverity::Info,
                            format_args!("{callable_kind} signature here"),
                        );
                        sub.annotate(Annotation::primary(spans.signature));
                        diag.sub(sub);
                    }
                }
            }

            Self::UnknownKeywordVariadicArgument { argument_index } => {
                let range = context.get_range(node, *argument_index);
                if let Some(builder) = context.report_lint(&UNKNOWN_ARGUMENT, range) {
                    let mut diag = builder.into_diagnostic(format_args!(
                        "Unpacked argument may contain keyword arguments that do not match any known parameter{}",
                        describe_callable()
                            .map_or_default(|description| format!(" of {description}"))
                    ));
                    if let Some(compound_diag) = compound_diag {
                        compound_diag.add_context(db, env, &mut diag);
                    } else if let Some(spans) = callable_ty.function_spans(context.db()) {
                        let mut sub = SubDiagnostic::new(
                            SubDiagnosticSeverity::Info,
                            format_args!("{callable_kind} signature here"),
                        );
                        sub.annotate(Annotation::primary(spans.signature));
                        diag.sub(sub);
                    }
                }
            }

            Self::PositionalOnlyParameterAsKwarg {
                argument_index,
                parameter,
            } => {
                let range = context.get_range(node, *argument_index);
                if let Some(builder) =
                    context.report_lint(&POSITIONAL_ONLY_PARAMETER_AS_KWARG, range)
                {
                    let mut diag = builder.into_diagnostic(format_args!(
                        "Positional-only parameter {parameter} passed as keyword argument{}",
                        describe_callable()
                            .map_or_default(|description| format!(" of {description}"))
                    ));
                    if let Some(compound_diag) = compound_diag {
                        compound_diag.add_context(db, env, &mut diag);
                    } else if let Some(spans) = callable_ty.function_spans(context.db()) {
                        let mut sub = SubDiagnostic::new(
                            SubDiagnosticSeverity::Info,
                            format_args!("{callable_kind} signature here"),
                        );
                        sub.annotate(Annotation::primary(spans.signature));
                        diag.sub(sub);
                    }
                }
            }

            Self::ParameterAlreadyAssigned {
                argument_index,
                parameter,
            } => {
                let range = context.get_range(node, *argument_index);
                if let Some(builder) = context.report_lint(&PARAMETER_ALREADY_ASSIGNED, range) {
                    let mut diag = builder.into_diagnostic(format_args!(
                        "Multiple values provided for parameter {parameter}{}",
                        describe_callable()
                            .map_or_default(|description| format!(" of {description}"))
                    ));
                    if let Some(compound_diag) = compound_diag {
                        compound_diag.add_context(db, env, &mut diag);
                    }
                }
            }

            Self::SpecializationError {
                error,
                argument_index,
                argument,
            } => {
                let range = context.get_range(node, *argument_index);
                let Some(builder) = context.report_lint(&INVALID_ARGUMENT_TYPE, range) else {
                    return;
                };
                let (constraint_evidence, constraints) = match error {
                    SpecializationError::MismatchedConstraint {
                        constraints,
                        evidence,
                        ..
                    } => {
                        let types = match evidence {
                            ConstraintFailureEvidence::Lower(bound) => std::slice::from_ref(bound),
                            ConstraintFailureEvidence::Upper(bounds) => bounds.as_ref(),
                            ConstraintFailureEvidence::UpperUnknown => &[],
                        };
                        (Some(types), Some(constraints.elements(db)))
                    }
                    SpecializationError::MismatchedBound { .. } => (None, None),
                };
                let defining_class =
                    CallableDescription::defining_class(db, callable_ty).map(Type::ClassLiteral);
                let types = argument
                    .iter()
                    .flat_map(|argument| [Some(argument.expected_ty), argument.provided_ty])
                    .flatten()
                    .chain(constraint_evidence.into_iter().flatten().copied())
                    .chain(constraints.into_iter().flatten().copied())
                    .chain(defining_class);
                let display_settings =
                    DisplaySettings::from_possibly_ambiguous_types(db, env, types);
                let callable_description = CallableDescription::new_with_settings(
                    db,
                    callable_ty,
                    constraint_evidence.map(|_| &display_settings),
                );
                let mut diag = builder.into_diagnostic(format_args!(
                    "Argument{} is incorrect",
                    callable_description.map_or_default(|description| format!(" to {description}"))
                ));

                match error {
                    SpecializationError::MismatchedBound {
                        bound_typevar,
                        argument,
                    } => {
                        let argument_ty_display = argument.display(db, env);
                        let typevar = bound_typevar.typevar(context.db());
                        let typevar_name = typevar.name(context.db());
                        diag.set_primary_annotation_message(format_args!(
                            "Argument type `{argument_ty_display}` does not \
                                satisfy upper bound `{}` of type variable `{typevar_name}`",
                            typevar
                                .upper_bound(db, env)
                                .expect(
                                    "type variable should have an upper bound if this error occurs"
                                )
                                .display(db, env)
                        ));
                    }
                    SpecializationError::MismatchedConstraint {
                        bound_typevar,
                        constraints,
                        evidence,
                    } => {
                        let typevar_name = bound_typevar.typevar(db).name(db);
                        let explanation = match evidence {
                            ConstraintFailureEvidence::Lower(bound) => {
                                let bound = bound.display_with(db, env, display_settings.clone());
                                format!(
                                    "Inferred lower bound `{bound}` does not satisfy \
                                     constraints ({}) of type variable `{typevar_name}`",
                                    constraints.elements(db).iter().format_with(", ", |ty, f| f(
                                        &format_args!(
                                            "`{}`",
                                            ty.display_with(db, env, display_settings.clone())
                                        )
                                    ))
                                )
                            }
                            ConstraintFailureEvidence::Upper(bounds) => {
                                if let [bound] = bounds.as_ref() {
                                    format!(
                                        "No allowed specialization of `{typevar_name}` satisfies \
                                         the inferred upper bound `{}`",
                                        bound.display_with(db, env, display_settings.clone())
                                    )
                                } else {
                                    format!(
                                        "No allowed specialization of `{typevar_name}` satisfies \
                                         all inferred upper bounds: {}",
                                        bounds.iter().format_with(", ", |ty, f| f(&format_args!(
                                            "`{}`",
                                            ty.display_with(db, env, display_settings.clone())
                                        )))
                                    )
                                }
                            }
                            ConstraintFailureEvidence::UpperUnknown => {
                                format!(
                                    "No allowed specialization of `{typevar_name}` satisfies \
                                     the inferred upper bounds"
                                )
                            }
                        };

                        if let Some(argument) = argument
                            && let Some(provided_ty) = argument.provided_ty
                        {
                            let provided =
                                provided_ty.display_with(db, env, display_settings.clone());
                            let expected =
                                argument.expected_ty.display_with(db, env, display_settings);
                            diag.set_primary_annotation_message(format_args!(
                                "Expected `{expected}`, found `{provided}`"
                            ));
                            let concise_message =
                                format!("{}: {explanation}", diag.concise_message());
                            diag.set_concise_message(concise_message);
                            diag.info(explanation);
                        } else {
                            diag.set_primary_annotation_message(explanation);
                        }

                        if let Some(definition) = argument
                            .as_ref()
                            .and_then(|argument| argument.parameter_definition)
                        {
                            let module = parsed_module(db, definition.python_file(db)).load(db);
                            let mut sub = SubDiagnostic::new(
                                SubDiagnosticSeverity::Info,
                                "Parameter declared here",
                            );
                            sub.annotate(Annotation::primary(
                                definition.full_range(db, &module).into(),
                            ));
                            diag.sub(sub);
                        }
                    }
                }

                if let Some(typevar_definition) = error
                    .bound_typevar()
                    .typevar(context.db())
                    .definition(context.db())
                {
                    let module =
                        parsed_module(context.db(), typevar_definition.python_file(context.db()))
                            .load(context.db());
                    let typevar_range = typevar_definition.full_range(context.db(), &module);
                    let mut sub = SubDiagnostic::new(
                        SubDiagnosticSeverity::Info,
                        "Type variable defined here",
                    );
                    sub.annotate(Annotation::primary(typevar_range.into()));
                    diag.sub(sub);
                }

                if let Some(compound_diag) = compound_diag {
                    compound_diag.add_context(db, env, &mut diag);
                }
            }

            Self::PropertyHasNoGetter(_) => {
                BindingError::InternalCallError("property has no getter").report_diagnostic(
                    context,
                    node,
                    callable_ty,
                    compound_diag,
                    matching_overload,
                );
            }

            Self::PropertyHasNoSetter(_) => {
                BindingError::InternalCallError("property has no setter").report_diagnostic(
                    context,
                    node,
                    callable_ty,
                    compound_diag,
                    matching_overload,
                );
            }

            Self::PropertyHasNoDeleter(_) => {
                BindingError::InternalCallError("property has no deleter").report_diagnostic(
                    context,
                    node,
                    callable_ty,
                    compound_diag,
                    matching_overload,
                );
            }

            Self::PropertyGetterCallError(error) | Self::PropertySetterCallError(error) => {
                let context = CallDiagnosticContext {
                    context: context.context,
                    overrides: context.overrides,
                    argument_index_offset: error.argument_index_offset,
                };
                error.bindings.report_diagnostics_impl(&context, node);
            }

            Self::InternalCallError(reason) => {
                let range = context.get_range(node, None);
                if let Some(builder) = context.report_lint(&NOT_CALLABLE, range) {
                    let mut diag = builder.into_diagnostic(format_args!(
                        "Call{} failed: {reason}",
                        describe_callable()
                            .map_or_default(|description| format!(" of {description}"))
                    ));
                    if let Some(compound_diag) = compound_diag {
                        compound_diag.add_context(db, env, &mut diag);
                    }
                }
            }

            Self::UnmatchedOverload => {}

            Self::CalledTopCallable(callable_ty) => {
                let range = context.get_range(node, None);
                if let Some(builder) =
                    context.report_lint(&CALL_TO_FUNCTION_WITH_UNKNOWN_SIGNATURE, range)
                {
                    let callable_ty_display = callable_ty.display(db, env);
                    let mut diag = builder.into_diagnostic(format_args!(
                        "Object of type `{callable_ty_display}` is not safe to call; \
                        its signature is not known"
                    ));
                    diag.info(
                        "This type includes all possible callables, so it cannot safely be called \
                        because there is no valid set of arguments for it",
                    );
                    if let Some(compound_diag) = compound_diag {
                        compound_diag.add_context(db, env, &mut diag);
                    }
                }
            }

            Self::InvalidDataclassApplication(target) => {
                let range = context.get_range(node, None);
                if let Some(builder) = context.report_lint(&INVALID_DATACLASS, range) {
                    let (message, info) = match target {
                        InvalidDataclassTarget::NamedTuple => (
                            "Cannot use `dataclass()` on a `NamedTuple` class",
                            "An exception will be raised when instantiating the class at runtime",
                        ),
                        InvalidDataclassTarget::TypedDict => (
                            "Cannot use `dataclass()` on a `TypedDict` class",
                            "An exception will often be raised when instantiating the class at runtime",
                        ),
                        InvalidDataclassTarget::Enum => (
                            "Cannot use `dataclass()` on an enum class",
                            "Applying `@dataclass` to an enum is not supported at runtime",
                        ),
                        InvalidDataclassTarget::Protocol => (
                            "Cannot use `dataclass()` on a protocol class",
                            "Protocols define abstract interfaces and cannot be instantiated",
                        ),
                    };
                    let mut diag = builder.into_diagnostic(message);
                    diag.info(info);
                }
            }

            Self::InvalidDataclassArgument(argument) => {
                let range = context.get_range(node, None);
                if let Some(builder) = context.report_lint(&INVALID_DATACLASS, range) {
                    builder.into_diagnostic(match argument {
                        InvalidDataclassArgument::OrderRequiresEq => {
                            "`order=True` requires `eq=True`"
                        }
                        InvalidDataclassArgument::WeakrefSlotRequiresSlots => {
                            "`weakref_slot=True` requires `slots=True`"
                        }
                    });
                }
            }
        }
    }

    fn get_node(node: ast::AnyNodeRef<'_>, argument_index: Option<usize>) -> ast::AnyNodeRef<'_> {
        // If we have a Call node and an argument index, report the diagnostic on the correct
        // argument node; otherwise, report it on the entire provided node.
        match (Self::get_argument_node(node, argument_index), node) {
            (Some(ast::ArgOrKeyword::Arg(expr)), _) => expr.into(),
            (Some(ast::ArgOrKeyword::Keyword(expr)), _) => expr.into(),
            (None, ast::AnyNodeRef::StmtClassDef(class_def)) => class_def
                .arguments
                .as_deref()
                .map(ast::AnyNodeRef::Arguments)
                .unwrap_or(node),
            (None, _) => node,
        }
    }

    fn get_argument_node(
        node: ast::AnyNodeRef<'_>,
        argument_index: Option<usize>,
    ) -> Option<ArgOrKeyword<'_>> {
        match (node, argument_index) {
            (ast::AnyNodeRef::ExprCall(call_node), Some(argument_index)) => Some(
                call_node
                    .arguments
                    .iter_source_order()
                    .nth(argument_index)
                    .expect("argument index should not be out of range"),
            ),
            // If we've been passed a `ClassDef` node, it indicates that we're reporting an error
            // relating to the class's keyword arguments. Keyword arguments are passed to `__init_subclass__`,
            // or `__new__`/`__prepare__` on the metaclass -- but positional arguments are not, and neither
            // is the special keyword argument `metaclass`. These need to be excluded from the
            // argument index when looking up the relevant keyword-argument node.
            (ast::AnyNodeRef::StmtClassDef(class_def), Some(argument_index)) => {
                class_def.arguments.as_deref().and_then(|args| {
                    args.iter_source_order()
                        .filter_map(ArgOrKeyword::as_keyword)
                        .filter(|keyword| {
                            keyword.arg.as_deref().is_none_or(|arg| arg != "metaclass")
                        })
                        .nth(argument_index)
                        .map(ast::ArgOrKeyword::Keyword)
                })
            }
            _ => None,
        }
    }
}

/// All failing variants of a call share this note. Format the union only if we emit a diagnostic.
struct UnionDiagnosticContext<'db> {
    ty: Type<'db>,
    message: OnceCell<String>,
}

impl<'db> UnionDiagnosticContext<'db> {
    fn new(ty: Type<'db>) -> Self {
        Self {
            ty,
            message: OnceCell::new(),
        }
    }

    fn message(&self, db: &'db dyn Db, env: &ProgramEnvironment<'db>) -> &str {
        self.message.get_or_init(|| {
            format!(
                "Attempted to call union type `{}`",
                self.ty.display(db, env)
            )
        })
    }
}

/// Identifies the part of a compound callable that failed to bind.
enum CompoundDiagnostic<'a, 'db> {
    UnionVariant {
        variant: Type<'db>,
        union: &'a UnionDiagnosticContext<'db>,
    },
    IntersectionElement {
        element: Type<'db>,
        intersection: Type<'db>,
        union: Option<&'a UnionDiagnosticContext<'db>>,
    },
}

impl<'db> CompoundDiagnostic<'_, 'db> {
    /// Describe the failing member first, then the enclosing intersection and union, if any.
    fn add_context(&self, db: &'db dyn Db, env: &ProgramEnvironment<'db>, diag: &mut Diagnostic) {
        let union = match *self {
            Self::UnionVariant { variant, union } => {
                diag.info(format_args!(
                    "Union variant `{}` is incompatible with this call site",
                    variant.display(db, env)
                ));
                Some(union)
            }
            Self::IntersectionElement {
                element,
                intersection,
                union,
            } => {
                diag.info(format_args!(
                    "Intersection element `{}` is incompatible with this call site",
                    element.display(db, env)
                ));
                diag.info(format_args!(
                    "Attempted to call intersection type `{}`",
                    intersection.display(db, env)
                ));
                union
            }
        };
        if let Some(union) = union {
            diag.info(union.message(db, env));
        }
    }
}

/// Represents the matching overload of a function literal that was found via the overload call
/// evaluation algorithm.
struct MatchingOverloadLiteral<'db> {
    /// The position of the matching overload in the list of overloads.
    index: usize,
    /// The source overload positions that remained after any callable-specific filtering.
    candidate_indexes: SmallVec<[usize; 1]>,
    /// The kind of function this overload is for.
    kind: FunctionKind,
    /// The function literal that this overload belongs to.
    ///
    /// This is used to retrieve the overload at the given index.
    function: FunctionType<'db>,
}

impl<'db> MatchingOverloadLiteral<'db> {
    /// Returns the [`OverloadLiteral`] representing this matching overload.
    fn get(&self, db: &'db dyn Db) -> Option<OverloadLiteral<'db>> {
        let (overloads, _) = self.function.overloads_and_implementation(db);

        // TODO: This should actually be safe to index directly but isn't so as of this writing.
        // The main reason is that we've custom overload signatures that are constructed manually
        // and does not belong to any file. For example, the `__get__` method of a function literal
        // has a custom overloaded signature. So, when we try to retrieve the actual overloads
        // above, we get an empty list of overloads because the implementation of that method
        // relies on it existing in the file.
        overloads.get(self.index).copied()
    }

    /// Iterates the overload literals that remain diagnostic candidates, paired with their
    /// source overload-definition index.
    fn candidate_overloads(
        &self,
        db: &'db dyn Db,
    ) -> impl Iterator<Item = (usize, OverloadLiteral<'db>)> + '_ {
        let (overloads, _) = self.function.overloads_and_implementation(db);
        self.candidate_indexes.iter().filter_map(|&index| {
            overloads
                .get(index)
                .copied()
                .map(|overload| (index, overload))
        })
    }

    /// Returns the number of overloads considered diagnostic candidates.
    fn candidate_count(&self) -> usize {
        self.candidate_indexes.len()
    }
}

#[derive(Clone, Copy, Debug)]
enum FunctionKind {
    Function,
    BoundMethod,
    MethodWrapper,
}

impl fmt::Display for FunctionKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            FunctionKind::Function => write!(f, "function"),
            FunctionKind::BoundMethod => write!(f, "bound method"),
            FunctionKind::MethodWrapper => write!(f, "method wrapper `__get__` of function"),
        }
    }
}

// When the number of unmatched overloads exceeds this number, we stop printing them to avoid
// excessive output.
//
// An example of a routine with many many overloads:
// https://github.com/henribru/google-api-python-client-stubs/blob/master/googleapiclient-stubs/discovery.pyi
const MAXIMUM_OVERLOADS: usize = 50;

/// Maximum repetition count for struct format specifiers.
/// Larger counts fall back to `tuple[Unknown, ...]`.
const STRUCT_FORMAT_MAX_REPETITION: usize = 32;

/// Parse a `struct` module format string and return the element types.
///
/// Returns `None` if the format contains unsupported specifiers or
/// repetition counts exceed the limit, indicating a fallback to `tuple[Unknown, ...]`.
fn parse_struct_format<'db>(
    db: &'db dyn Db,
    env: &ProgramEnvironment<'db>,
    format_string: &str,
) -> Option<Vec<Type<'db>>> {
    // Strip the byte order/size/alignment prefix
    let format = format_string.trim_start_matches(['@', '=', '<', '>', '!']);
    let mut chars = format.chars().peekable();
    let mut elements = Vec::new();

    while chars.peek().is_some() {
        // Skip whitespace between format specifiers
        while chars.next_if(char::is_ascii_whitespace).is_some() {}

        // Parse optional repeat count (defaults to 1)
        let mut count: usize = 1;
        if let Some(digit) = chars.next_if(char::is_ascii_digit) {
            count = digit.to_digit(10).unwrap() as usize;
            while let Some(digit) = chars.next_if(char::is_ascii_digit) {
                count = count
                    .saturating_mul(10)
                    .saturating_add(digit.to_digit(10).unwrap() as usize);
            }
        }

        let Some(specifier) = chars.next() else {
            break;
        };

        // Map specifier to (type, repeat_count). For 's'/'p', count is byte length, not repetition.
        let (ty, repeat) = match specifier {
            'x' => continue, // Pad byte: no value produced
            's' | 'p' => (KnownClass::Bytes.to_instance(db, env), 1),
            'c' => (KnownClass::Bytes.to_instance(db, env), count),
            'b' | 'B' | 'h' | 'H' | 'i' | 'I' | 'l' | 'L' | 'q' | 'Q' | 'n' | 'N' | 'P' => {
                (KnownClass::Int.to_instance(db, env), count)
            }
            '?' => (KnownClass::Bool.to_instance(db, env), count),
            'e' | 'f' | 'd' => (KnownClass::Float.to_instance(db, env), count),
            'F' | 'D' if env.python_version(db) >= PythonVersion::PY314 => {
                (KnownClass::Complex.to_instance(db, env), count)
            }
            _ => return None,
        };

        if repeat > STRUCT_FORMAT_MAX_REPETITION {
            return None;
        }
        elements.extend(std::iter::repeat_n(ty, repeat));
    }

    Some(elements)
}

/// Return the range for a binding diagnostic that is not related to one specific
/// argument.
///
/// For a normal function call, this is just the range of the entire call.
/// If we're reporting diagnostics for bad arguments in a class definition,
/// however,
/// restrict the range to just the range of the class name + its arguments.
fn all_arguments_range(node: AnyNodeRef) -> TextRange {
    node.as_stmt_class_def()
        .map(|class| {
            TextRange::new(
                class.start(),
                class
                    .arguments
                    .as_deref()
                    .map(Ranged::end)
                    .unwrap_or(class.name.end()),
            )
        })
        .unwrap_or(node.range())
}

/// Validate class-info values, including typing special forms in nested tuples.
struct ClassInfoValidator<'a, 'db> {
    env: &'a ProgramEnvironment<'db>,
    expected: Type<'db>,
    visitor: CycleDetector<'db, KnownFunction, Type<'db>, bool, 1>,
    constructors: CycleDetector<'db, KnownFunction, Type<'db>, bool, 1>,
}

impl<'db> ClassInfoValidator<'_, 'db> {
    fn validate(&self, db: &'db dyn Db, ty: Type<'db>) -> bool {
        self.visitor
            .try_visit(
                db,
                ty,
                |_| true,
                || self.validate_impl(db, ty, |ty| self.validate(db, ty)),
            )
            .unwrap_or_else(|ty| self.validate_constructor(db, ty))
    }

    fn validate_constructor(&self, db: &'db dyn Db, ty: Type<'db>) -> bool {
        // A growing recursive application is valid if its constructor is valid
        // independently of its arguments. Keep formal parameters unspecialized.
        let ty =
            match ty {
                Type::TypeAlias(alias)
                    if matches!(ty.to_type_identity(db), TypeIdentity::GrowingTypeAlias(_)) =>
                {
                    Type::TypeAlias(alias.apply_specialization(db, |parameters| {
                        parameters.identity_specialization(db)
                    }))
                }
                Type::Recursive(recursive) if recursive.may_have_unbounded_specialization(db) => {
                    Type::Recursive(recursive.constructor(db))
                }
                _ => ty,
            };
        self.constructors.visit(db, ty, || {
            self.validate_impl(db, ty, |ty| self.validate_constructor(db, ty))
        })
    }

    fn validate_impl(
        &self,
        db: &'db dyn Db,
        ty: Type<'db>,
        mut validate: impl FnMut(Type<'db>) -> bool,
    ) -> bool {
        match ty {
            Type::SpecialForm(special) if special.is_valid_isinstance_target() => true,
            Type::Union(union) => union.elements(db).iter().copied().all(validate),
            Type::TypeAlias(alias) => validate(alias.value_type(db)),
            Type::Recursive(recursive) => recursive.unfold(db, self.env).is_unfolded_and(validate),
            _ => {
                if let Some(tuple) = ty.tuple_instance_spec(db, self.env) {
                    tuple.iter_element_types(db).all(validate)
                } else {
                    ty.is_assignable_to(db, self.env, self.expected)
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    use ruff_db::files::system_path_to_file;
    use ruff_db::system::DbWithWritableSystem;

    use crate::db::tests::{TestDb, setup_db};
    use crate::place::global_symbol;
    use crate::types::constraints::resolution::SolutionType::Resolved;
    use crate::types::generics::TypeVarInferenceSolutions;

    fn call_inference<'db>(
        db: &'db TestDb,
        callable: Type<'db>,
        arguments: impl IntoIterator<Item = Type<'db>>,
        type_context: TypeContext<'db>,
    ) -> anyhow::Result<TypeVarInference<'db>> {
        let env = db.program_environment();
        let arguments = CallArguments::positional(arguments);
        let constraints = ConstraintSetBuilder::new();
        let bindings = callable
            .bindings(db, &env)
            .match_parameters(db, &env, &arguments)
            .check_types(db, &env, &constraints, &arguments, type_context, &[])
            .map_err(|error| anyhow::anyhow!("call binding failed: {error:?}"))?;
        let (_, binding) = bindings
            .iter_flat()
            .flat_map(CallableBinding::matching_overloads)
            .exactly_one()
            .map_err(|_| anyhow::anyhow!("expected one matching call binding"))?;
        binding
            .inference
            .ok_or_else(|| anyhow::anyhow!("expected generic call inference"))
    }

    // TODO: Replace this with an mdtest once callback revalidation exposes the correlated return.
    #[test]
    fn generic_callback_resolves_dependencies_per_alternative() -> anyhow::Result<()> {
        let mut db = setup_db();
        db.write_dedented(
            "/src/a.py",
            r#"
from typing import Callable, overload

class A: ...
class B: ...
a: A
b: B

def infer_result[T, R](callback: Callable[[T], R], consumer: Callable[[T], None]) -> R:
    raise NotImplementedError

def identity[T](value: T) -> T:
    return value

@overload
def consume(value: A) -> None: ...
@overload
def consume(value: B) -> None: ...
def consume(value: A | B) -> None: ...
"#,
        )?;
        let db = &db;
        let env = db.program_environment();
        let file = system_path_to_file(db, "/src/a.py")?;
        let file = ProgramFile::new(db, file, env.program(db));
        let callable = global_symbol(db, file, "infer_result").place.expect_type();
        let callback = global_symbol(db, file, "identity").place.expect_type();
        let consumer = global_symbol(db, file, "consume").place.expect_type();
        let inference = call_inference(db, callable, [callback, consumer], TypeContext::default())?;
        let TypeVarInferenceSolutions::Alternatives(paths) = inference.solutions(db) else {
            anyhow::bail!("expected correlated alternatives");
        };
        let a = global_symbol(db, file, "a").place.expect_type();
        let b = global_symbol(db, file, "b").place.expect_type();

        // The callback relates R to T. Each consumer overload selects a different T, and
        // resolving R within that alternative preserves the relationship between them.
        assert_eq!(
            paths.iter().map(AsRef::as_ref).collect::<FxHashSet<_>>(),
            FxHashSet::from_iter([
                [Some(Resolved(a)); 2].as_slice(),
                [Some(Resolved(b)); 2].as_slice(),
            ])
        );
        let union = UnionType::from_two_elements(db, &env, a, b);
        assert!(
            inference
                .merged_specialization(db)
                .types(db)
                .iter()
                .all(|ty| ty.is_equivalent_to(db, &env, union))
        );
        Ok(())
    }

    #[test]
    fn contextual_preference_preserves_incomplete_inference() -> anyhow::Result<()> {
        let mut db = setup_db();
        db.write_dedented(
            "/src/a.py",
            r#"
class A: ...
class B: ...
class C: ...
class D: ...
class E: ...

def make[T, U](value: T) -> tuple[list[T], U, U]:
    raise NotImplementedError

expected: tuple[list[object], A | B, C | D | E]
"#,
        )?;
        let db = &db;
        let env = db.program_environment();
        let file = system_path_to_file(db, "/src/a.py")?;
        let file = ProgramFile::new(db, file, env.program(db));
        let callable = global_symbol(db, file, "make").place.expect_type();
        let expected = global_symbol(db, file, "expected").place.expect_type();
        let int = KnownClass::Int.to_instance(db, &env);

        // The contextual upper bound for U is (A | B) & (C | D | E): six non-disjoint
        // terms exceed the four-term construction budget. T still has the preferred type object.
        // Selecting that preference must preserve the contextual family's incompleteness,
        // even though only one argument-inference alternative remains.
        let inference = call_inference(db, callable, [int], expected.into())?;
        let TypeVarInferenceSolutions::Incomplete(paths) = inference.solutions(db) else {
            anyhow::bail!(
                "expected incomplete inference, got {:?}",
                inference.solutions(db)
            );
        };
        assert_eq!(
            paths.iter().map(AsRef::as_ref).collect::<Vec<_>>(),
            [[Some(Resolved(Type::object())), None].as_slice()]
        );
        Ok(())
    }
}
