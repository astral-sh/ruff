use std::borrow::Cow;
use std::cell::{Cell, LazyCell, OnceCell, RefCell};
use std::collections::{HashSet, hash_map};
use std::convert::Infallible;
use std::rc::Rc;

use compact_str::CompactString;
use itertools::Itertools;
use ruff_db::diagnostic::{Annotation, Span, SubDiagnostic, SubDiagnosticSeverity};
use ruff_db::files::File;
use ruff_db::parsed::ParsedModuleRef;
use ruff_db::source::source_text;
use ruff_diagnostics::{Applicability, Edit, Fix};
use ruff_python_ast::helpers::is_dotted_name;
use ruff_python_ast::name::Name;
use ruff_python_ast::{
    self as ast, AnyNodeRef, ArgOrKeyword, ArgumentsSourceOrder, ExprContext, HasNodeIndex,
    PythonVersion,
};
use ruff_python_stdlib::builtins::version_builtin_was_added;
use ruff_python_stdlib::typing::as_pep_585_generic;
use ruff_text_size::{Ranged, TextRange};
use rustc_hash::{FxHashMap, FxHashSet};
use smallvec::SmallVec;
use strum::IntoEnumIterator;
use ty_module_resolver::{ImportingFile, ModuleName, resolve_module};
use ty_python_core::ast_ids::HasScopedUseId;
use ty_python_core::statement::StatementInner;

use super::{
    CollectionUseConstraints, DeferredAndUndecorated, DefinitionInference,
    DefinitionInferenceExtra, DefinitionTypes, ExpressionInference, ExpressionInferenceExtra,
    FrozenMap, FrozenSet, FrozenValueMap, FunctionDecoratorInference, InferenceRegion,
    OtherDefinitionInferenceExtra, ScopeInference, ScopeInferenceExtra, infer_deferred_types,
    infer_definition_types, infer_expression_types, infer_unpack_types,
};
use crate::diagnostic::format_enumeration;
use crate::place::{
    DefinedPlace, Definedness, LookupError, Place, PlaceAndQualifiers, TypeOrigin,
    loop_header_reachability, module_type_implicit_global_declaration,
    module_type_implicit_global_symbol, place_from_binding_declarations,
    place_from_bindings_with_reachability_cache,
};
use crate::place_load::{
    ConstraintKeys, ImplicitPlaceLoad, PlaceLoadMode, PlaceLoadResolver, PlaceLoadSourceKind,
    ResolvedPlaceLoadSource,
};
use crate::reachability::{
    ReachabilityEvaluationCache, evaluate_reachability_with_cache, is_end_of_scope_reachable,
};
use crate::types::abstract_methods::{AbstractMethods, decorator_preserves_concreteness};
use crate::types::add_inferred_python_version_hint_to_diagnostic;
use crate::types::annotation_target::{is_valid_annotation_target, receiver_method_scope};
use crate::types::attribute_write::{
    AssignmentAttributeMembers, assignment_attribute_members, nested_class_instance_override,
};
use crate::types::call::bind::{
    ArgumentContextCache, ArgumentTypeContext, CallableDescription, CheckTypesMode, OverloadSet,
    inferable_typevar_occurrences, requires_overload_evaluation,
};
use crate::types::call::{Binding, Bindings, CallArguments, CallError, CallErrorKind};
use crate::types::callable::CallableTypeKind;
use crate::types::class::{
    ClassLiteral, CodeGeneratorKind, FrozenDataclassDispatch, MethodDecorator,
    TypedDictGetOverloads,
};
use crate::types::constraints::{CandidateSolutions, ConstraintSetBuilder, Solutions};
use crate::types::context::{InferContext, InferContextResult};
use crate::types::dedicated::pydantic;
use crate::types::diagnostic::{
    self, ABSTRACT_CLASS_INSTANTIATION, AssignmentDeclaration, CONFLICTING_DECLARATIONS,
    CYCLIC_TYPE_ALIAS_DEFINITION, DYNAMIC_FUNCTION_DECORATOR_RETURN, GeneratorMismatchKind,
    INEFFECTIVE_FINAL, INVALID_ARGUMENT_TYPE, INVALID_ASSIGNMENT, INVALID_ATTRIBUTE_ACCESS,
    INVALID_DECLARATION, INVALID_ENUM_MEMBER_ANNOTATION, INVALID_LEGACY_TYPE_VARIABLE,
    INVALID_NEWTYPE, INVALID_PARAMSPEC, INVALID_TYPE_ALIAS_TYPE, INVALID_TYPE_FORM,
    INVALID_TYPE_VARIABLE_BOUND, INVALID_TYPE_VARIABLE_CONSTRAINTS, INVALID_TYPE_VARIABLE_DEFAULT,
    MISMATCHED_NEWTYPE_NAME, MISMATCHED_SENTINEL_NAME, MISMATCHED_TYPE_ALIAS_NAME,
    MISSING_ATTRIBUTE, MISSING_UNION_ATTRIBUTE, NOT_CALLABLE, POSSIBLY_MISSING_IMPLICIT_CALL,
    POSSIBLY_MISSING_SUBMODULE, UNRESOLVED_GLOBAL, UNRESOLVED_REFERENCE, UNSOUND_ASSIGNMENT,
    UNSOUND_YIELD, UNSUPPORTED_OPERATOR, YieldKind, add_mismatched_name_fix,
    autofix_with_notimplementederror, hint_if_stdlib_attribute_exists_on_other_versions,
    report_attempted_instantiation_of_abstract_class, report_attempted_protocol_instantiation,
    report_bad_dunder_delattr_call, report_bad_dunder_delete_call, report_call_to_abstract_method,
    report_cannot_pop_required_field_on_typed_dict, report_dynamic_function_decorator_return,
    report_invalid_assignment, report_invalid_class_match_pattern, report_invalid_exception_caught,
    report_invalid_exception_cause, report_invalid_exception_raised,
    report_invalid_exception_tuple_caught, report_invalid_generator_yield_type,
    report_invalid_key_on_typed_dict, report_invalid_match_args_type,
    report_invalid_type_checking_constant,
    report_match_pattern_against_non_runtime_checkable_protocol,
    report_match_pattern_against_typed_dict, report_mismatched_type_name,
    report_possibly_missing_attribute, report_possibly_unresolved_reference,
    report_too_many_positional_patterns_for_class_pattern, report_undefined_reveal,
    report_unsound_assignment, report_unsound_yield, report_unsupported_augmented_assignment,
    report_unsupported_comparison,
};
use crate::types::dict::dict_literal_key_value_types;
use crate::types::display::scope_name_components;
use crate::types::enums::{enum_ignored_names, is_enum_class_by_inheritance};
use crate::types::function::{
    FunctionDecorators, FunctionType, KnownFunction, OverloadLiteral, report_revealed_type,
    same_module_uncached_raw_signature,
};
use crate::types::generics::{
    GenericContext, Specialization, SpecializationBuilder, bind_typevar, typing_self,
};
use crate::types::infer::builder::binary_expressions::{
    BinaryInferenceState, has_in_place_operator,
};
use crate::types::infer::builder::expression_map::ExpressionMap;
use crate::types::infer::builder::named_tuple::NamedTupleKind;
use crate::types::infer::builder::paramspec_validation::validate_paramspec_components;
use crate::types::infer::{
    StatementInference, StatementInferenceInner, StatementInferenceInnerExtra, TruthinessAnalyzer,
    TypeAndRange, TypeContextKind, TypeExpressionFlags, infer_statement_types,
    nearest_enclosing_class, nearest_enclosing_function, original_class_type,
};
use crate::types::match_pattern::{ClassPatternPositionalResult, class_pattern_positional_result};
use crate::types::member::{class_body_declaration_from_bases, inherited_class_body_declaration};
use crate::types::narrow::NarrowingEvaluatorExtension;
use crate::types::narrow::pattern_success_types;
use crate::types::newtype::NewType;
use crate::types::set_theoretic::RecursivelyDefined;
use crate::types::signatures::{
    CallableSignature, ReturnCallableTypeVarScope, lexical_return_type,
};
use crate::types::special_form::TypeQualifier;
use crate::types::subclass_of::SubclassOfInner;
use crate::types::tuple::promotion::TupleSizePromotionConstraints;
use crate::types::tuple::{
    Tuple, TupleLength, TupleSpec, TupleSpecBuilder, TupleType, VariableSegment,
};
use crate::types::type_alias::{
    ManualPEP695TypeAliasType, PEP695TypeAliasType, type_alias_arguments,
};
use crate::types::typed_dict::{TypedDictAssignmentKind, TypedDictKeyAssignment};
use crate::types::typevar::{
    BoundTypeVarIdentity, TypeVarConstraints, TypeVarIdentity, TypeVarInstance, TypeVarSet,
};
use crate::types::unpacker::{
    UnpackResult, fixed_sequence_elements, sequence_from_literal_elements,
    tuple_literal_needs_promotion,
};
use crate::types::visitor::any_over_type_expanding_aliases;
use crate::types::{
    BindingContext, BoundMethodType, BoundTypeVarInstance, CallDunderError, CallableBinding,
    CallableType, ClassType, DeclaredType, DynamicType, GeneratorTypeMode, InferenceFlags,
    InternedConstraintSet, InternedType, IntersectionType, KnownBoundMethodType, KnownClass,
    KnownInstanceType, KnownUnion, LiteralValueType, LiteralValueTypeKind, MemberLookupPolicy,
    ParamSpecAttrKind, Parameter, Parameters, ProgramEnvironment, PropertyDeprecations,
    SentinelInstance, Signature, SpecialFormType, SubclassOfType, Type, TypeAliasType,
    TypeAndQualifiers, TypeContext, TypeQualifiers, TypeVarBoundOrConstraints, TypeVarKind,
    TypeVarVariance, TypingModule, UnionAccumulator, UnionBuilder, UnionType, any_over_type,
    binding_type, extract_fixed_length_iterable_element_types, infer_complete_scope_types,
    infer_scope_types, is_discarded_dict_key_assignment, todo_type,
};
use crate::{AnalysisSettings, Db, DisplaySettings, FxIndexSet, FxOrderSet, SemanticModel};
use ty_python_core::ast_ids::PlaceUse;
use ty_python_core::definition::{
    AnnotatedAssignmentDefinitionKind, AssignmentDefinitionKind, BindingsOwner,
    ComprehensionDefinitionKind, Definition, DefinitionKind, DefinitionNodeKey, DefinitionState,
    ExceptHandlerDefinitionKind, ForStmtDefinitionKind, LambdaParameterDefinitionNodeKind,
    LoopHeaderDefinitionKind, NestedBindingExecution, NestedBindingsDefinitionKind,
    ParameterDefinitionNodeKind, TargetKind, WithItemDefinitionKind,
};
use ty_python_core::expression::{Expression, ExpressionContext, ExpressionKind};
use ty_python_core::narrowing_constraints::ConstraintKey;
use ty_python_core::node_key::NodeKey;
use ty_python_core::place::{PlaceExpr, PlaceExprRef};
use ty_python_core::predicate::PatternPredicate;
use ty_python_core::scope::{FileScopeId, NodeWithScopeKind, NodeWithScopeRef, ScopeId, ScopeKind};
use ty_python_core::symbol::ScopedSymbolId;
use ty_python_core::{
    ApplicableConstraints, EvaluationMode, ProgramFile, SemanticIndex, Truthiness, semantic_index,
    unpack::UnpackPosition,
};
use ty_python_core::{ExpressionNodeKey, Statement};

mod annotation_expression;
mod attribute_assignment;
mod awaitable;
mod binary_expressions;
mod class;
mod dict;
mod dynamic_class;
mod enum_call;
mod expression_map;
mod final_attribute;
mod function;
mod imports;
mod named_tuple;
mod new_class;
mod paramspec_validation;
mod post_inference;
mod subscript;
mod suspicious_conditions;
mod type_call;
mod type_expression;
mod type_form;
mod typed_dict;
mod typeguard;
mod typevar;

use super::comparisons;

/// How to determine the binding type for a definition that also declares its target.
#[derive(Debug, Clone, PartialEq, Eq)]
enum DeclaredAndInferredType<'db> {
    /// The declaration supplies the binding type. A qualifier-only declaration in a stub
    /// binds the name even though its value's type is unknown.
    FromDeclaration(DeclaredType<'db>),
    /// Declared and inferred types might be different, we need to check assignability.
    MightBeDifferent {
        declared_ty: DeclaredType<'db>,
        inferred_ty: Type<'db>,
        /// `true` when the annotation specifies a value type, as in `x: ClassVar[Any]`.
        /// `false` for a bare qualifier such as `x: ClassVar`, even if `declared_ty` contains
        /// an inherited type. For example, if `x` inherits `Any`, assigning `1` to it binds
        /// the name to `Literal[1]` in the class body. An explicit `ClassVar[Any]` binds it to `Any`.
        has_explicit_type: bool,
    },
}

impl<'db> DeclaredAndInferredType<'db> {
    fn are_the_same_type(ty: Type<'db>) -> Self {
        Self::FromDeclaration(DeclaredType::new(
            Some(ty),
            TypeOrigin::Inferred,
            TypeQualifiers::empty(),
        ))
    }
}

fn should_preserve_inferred_binding_type(ty: Type<'_>) -> bool {
    // Dataclass field specifiers carry metadata in the inferred RHS type; replacing it with the
    // declared field type would lose settings like `init=False`.
    matches!(ty, Type::KnownInstance(KnownInstanceType::Field(_)))
}

/// We currently store one dataclass field-specifiers inline, because that covers standard
/// dataclasses. attrs uses 2 specifiers, pydantic and strawberry use 3 specifiers. SQLAlchemy
/// uses 7 field specifiers. We could probably store more inline if this turns out to be a
/// performance problem. For now, we optimize for memory usage.
const NUM_FIELD_SPECIFIERS_INLINE: usize = 1;

enum SourcePlace<'db> {
    Indexed(PlaceExprRef<'db>, PlaceUse),
    Syntax(PlaceExpr),
}

impl SourcePlace<'_> {
    fn place(&self) -> PlaceExprRef<'_> {
        match self {
            Self::Indexed(place, _) => *place,
            Self::Syntax(place) => place.into(),
        }
    }
    fn operand(&self) -> Option<PlaceUse> {
        match self {
            Self::Indexed(_, use_) => Some(*use_),
            Self::Syntax(_) => None,
        }
    }
}

/// Builder to infer all types in a region.
///
/// A builder is used by creating it with [`new()`](TypeInferenceBuilder::new), and then calling
/// [`finish_expression()`](TypeInferenceBuilder::finish_expression), [`finish_definition()`](TypeInferenceBuilder::finish_definition), or [`finish_scope()`](TypeInferenceBuilder::finish_scope) on it, which returns
/// type inference result.
///
/// There are a few different kinds of methods in the type inference builder, and the naming
/// distinctions are a bit subtle.
///
/// The `finish` methods call [`infer_region`](TypeInferenceBuilder::infer_region), which delegates
/// to one of [`infer_region_scope`](TypeInferenceBuilder::infer_region_scope),
/// [`infer_region_definition`](TypeInferenceBuilder::infer_region_definition),
/// [`infer_region_function_decorators`](TypeInferenceBuilder::infer_region_function_decorators),
/// [`infer_region_deferred`](TypeInferenceBuilder::infer_region_deferred), or
/// [`infer_region_expression`](TypeInferenceBuilder::infer_region_expression), depending which
/// kind of [`InferenceRegion`] we are inferring types for.
///
/// Scope inference starts with the scope body, walking all statements and expressions and
/// recording the types of each expression in the inference result. Most of the methods
/// here (with names like `infer_*_statement` or `infer_*_expression` or some other node kind) take
/// a single AST node and are called as part of this AST visit.
///
/// When the visit encounters a node which creates a [`Definition`], we look up the definition in
/// the semantic index and call the [`infer_definition_types()`] query on it, which creates another
/// [`TypeInferenceBuilder`] just for that definition, and we merge the returned inference result
/// into the one we are currently building for the entire scope. Using the query in this way
/// ensures that if we first infer types for some scattered definitions in a scope, and later for
/// the entire scope, we don't re-infer any types, we reuse the cached inference for those
/// definitions and their sub-expressions.
///
/// Functions with a name like `infer_*_definition` take both a node and a [`Definition`], and are
/// called by [`infer_region_definition`](TypeInferenceBuilder::infer_region_definition).
///
/// So for example we have both
/// [`infer_function_definition_statement`](TypeInferenceBuilder::infer_function_definition_statement),
/// which takes just the function AST node, and
/// [`infer_function_definition`](TypeInferenceBuilder::infer_function_definition), which takes
/// both the node and the [`Definition`] id. The former is called as part of walking the AST, and
/// it just looks up the [`Definition`] for that function in the semantic index and calls
/// [`infer_definition_types()`] on it, which will create a new [`TypeInferenceBuilder`] with
/// [`InferenceRegion::Definition`], and in that builder
/// [`infer_region_definition`](TypeInferenceBuilder::infer_region_definition) will call
/// [`infer_function_definition`](TypeInferenceBuilder::infer_function_definition) to actually
/// infer a type for the definition.
///
/// Similarly, when we encounter a standalone-inferable expression (right-hand side of an
/// assignment, type narrowing guard), we use the [`infer_expression_types()`] query to ensure we
/// don't infer its types more than once.
pub(super) struct TypeInferenceBuilder<'db, 'ast> {
    context: InferContext<'db, 'ast>,

    index: &'db SemanticIndex<'db>,
    region: InferenceRegion<'db>,

    /// The types of every expression in this region.
    expressions: ExpressionMap<'db>,

    /// Truthiness overrides for evaluating comparison chains directly as conditions.
    /// See [`ExpressionInferenceExtra::comparison_truthiness`] for why these are stored
    /// separately from expression types.
    comparison_truthiness: FxHashMap<ExpressionNodeKey, Truthiness>,

    /// An expression cache shared across builders during multi-inference.
    expression_cache: Option<Rc<RefCell<ExpressionCache<'db>>>>,

    /// Reachability evaluations reused while inferring this region.
    ///
    /// Most inference regions never evaluate reachability, so allocate the cache lazily. Speculative
    /// builders share an initialized cache with their parent so repeated place lookups performed
    /// during multi-inference can reuse predicate truthiness computed by the parent builder.
    reachability_cache: OnceCell<Rc<ReachabilityEvaluationCache<'db>>>,

    /// Type qualifiers (`Required`, `NotRequired`, etc.) for annotation expressions.
    /// Only populated for expressions that have non-empty qualifiers.
    qualifiers: FxHashMap<ExpressionNodeKey, TypeQualifiers>,

    /// Metadata for type expressions.
    /// Only populated for expressions that have non-empty flags.
    type_expression_flags: FxHashMap<ExpressionNodeKey, TypeExpressionFlags>,

    /// The constraints on any collection initializers that are accessed in this region.
    //
    // TODO: Store projected constraint sets directly here instead of specialized receiver types.
    // Bound-method calls on unconstrained collection initializers can introduce method-local typevars
    // (for example, `list.sort` constrains `T@list` using `SupportsRichComparisonT@sort`). A
    // principled representation would store an owned constraint set over the collection initializer's
    // generic context and existentially quantify away the method-local typevars, so combining
    // `xs.append("x")` with `xs.sort()` yields `str ≤ T ≤ SupportsRichComparison` instead of
    // leaking `SupportsRichComparisonT@sort` into the inferred list element type.
    collection_use_constraints: FxHashMap<Definition<'db>, FxIndexSet<Type<'db>>>,

    /// Expressions that are string annotations
    string_annotations: FxHashSet<ExpressionNodeKey>,

    /// Name loads inferred as deferred.
    deferred_name_loads: FxHashSet<ExpressionNodeKey>,

    /// Expected types for expression nodes tracked for IDE completion.
    expected_types: FxHashMap<ExpressionNodeKey, Type<'db>>,

    /// The scope this region is part of.
    scope: ScopeId<'db>,

    // bindings, declarations, and deferred can only exist in definition, or scope contexts.
    /// The types of every binding in this region.
    ///
    /// The list should only contain one entry per binding at most.
    bindings: VecMap<Definition<'db>, Type<'db>>,

    /// The types and type qualifiers of every valid declaration in this region.
    ///
    /// The list should only contain one entry per declaration at most.
    declarations: VecMap<Definition<'db>, DeclaredType<'db>>,

    /// The definitions with deferred sub-parts.
    ///
    /// The list should only contain one entry per definition.
    deferred: VecSet<Definition<'db>>,

    /// The returned types and their corresponding ranges of the region, if it is a function body.
    return_types_and_ranges: Vec<TypeAndRange<'db>>,

    /// A set of functions that have been defined **and** called in this region.
    ///
    /// This is a set because the same function could be called multiple times in the same region.
    /// This is mainly used in [`post_inference::overloaded_function::check_overloaded_function`] to
    /// check an overloaded function that is shadowed by a function with the same name in this
    /// scope but has been called before. For example:
    ///
    /// ```py
    /// from typing import overload
    ///
    /// @overload
    /// def foo() -> None: ...
    /// @overload
    /// def foo(x: int) -> int: ...
    /// def foo(x: int | None) -> int | None: return x
    ///
    /// foo()  # An overloaded function that was defined in this scope have been called
    ///
    /// def foo(x: int) -> int:
    ///     return x
    /// ```
    ///
    /// To keep the calculation deterministic, we use an `FxIndexSet` whose order is determined by the sequence of insertion calls.
    called_functions: FxIndexSet<FunctionType<'db>>,

    /// Aliases whose type-expression diagnostics are collected once during file checking.
    legacy_aliases: FxIndexSet<Definition<'db>>,

    /// Whether we are in a context that binds unbound typevars.
    typevar_binding_context: Option<Definition<'db>>,

    /// The deferred state of inferring types of certain expressions within the region.
    ///
    /// This is different from [`InferenceRegion::Deferred`] which works on the entire definition
    /// while this is relevant for specific expressions within the region itself and is updated
    /// during the inference process.
    ///
    /// For example, when inferring the types of an annotated assignment, the type of an annotation
    /// expression could be deferred if the file has `from __future__ import annotations` import or
    /// is a stub file but we're still in a non-deferred region.
    deferred_state: DeferredExpressionState,

    /// For decorated function or class definitions, the type before applying decorators.
    undecorated_type: Option<Type<'db>>,

    /// Input types for decorator applications that need validation after inference.
    ///
    /// Recheck these calls after inference so formatting diagnostics cannot pull deferred
    /// function defaults into definition inference cycles, and protocol bases are fully inferred.
    deferred_decorator_calls: Vec<(ExpressionNodeKey, Type<'db>)>,

    /// The fallback type for missing expressions/bindings/declarations or recursive type inference.
    cycle_recovery: Option<Type<'db>>,

    /// If the inference region refers to a definition, whether synthesized dictionary-key
    /// assignments derived from its right-hand side should be discarded.
    discards_dict_key_assignments: bool,

    /// A list of `dataclass_transform` field specifiers that are "active" (when inferring
    /// the right hand side of an annotated assignment in a class that is a dataclass).
    dataclass_field_specifiers: SmallVec<[Type<'db>; NUM_FIELD_SPECIFIERS_INLINE]>,
}

fn transparent_callable_decorator_result<'db>(
    db: &'db dyn Db,
    env: &ProgramEnvironment<'db>,
    bindings: &Bindings<'db>,
    decorated_ty: Type<'db>,
) -> Option<Type<'db>> {
    enum TransparentCallableReturn<'db> {
        TypeVar(BoundTypeVarInstance<'db>),
        Awaitable(BoundTypeVarInstance<'db>),
    }

    impl<'db> TransparentCallableReturn<'db> {
        fn matches(self, db: &'db dyn Db, other: Self) -> bool {
            match (self, other) {
                (Self::TypeVar(left), Self::TypeVar(right))
                | (Self::Awaitable(left), Self::Awaitable(right)) => {
                    left.is_same_typevar_as(db, right)
                }
                _ => false,
            }
        }
    }

    fn callable_paramspec_and_return<'db>(
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        ty: Type<'db>,
    ) -> Option<(BoundTypeVarInstance<'db>, TransparentCallableReturn<'db>)> {
        let callable = ty.resolve_type_alias(db).as_callable()?;
        if callable.kind(db) != CallableTypeKind::Regular {
            return None;
        }
        let [signature] = callable.signatures(db).overloads.as_slice() else {
            return None;
        };
        let paramspec = signature.parameters().as_paramspec()?;
        let return_typevar = if let Some(typevar) = signature.return_ty.as_typevar() {
            TransparentCallableReturn::TypeVar(typevar)
        } else {
            let specialization =
                signature
                    .return_ty
                    .known_specialization(db, env, KnownClass::Awaitable)?;
            let [inner] = specialization.types(db) else {
                return None;
            };
            TransparentCallableReturn::Awaitable(inner.as_typevar()?)
        };
        Some((paramspec, return_typevar))
    }

    if !matches!(decorated_ty, Type::FunctionLiteral(_) | Type::Callable(_)) {
        return None;
    }

    let binding = bindings.single_element()?;
    let (_, overload) = binding.matching_overloads().exactly_one().ok()?;
    let decorator_signature = &overload.signature;
    let bound_signature = binding
        .bound_type
        .map(|bound_type| decorator_signature.bind_self(db, env, Some(bound_type)));
    let decorator_signature = bound_signature.as_ref().unwrap_or(decorator_signature);
    let [parameter] = decorator_signature.parameters().as_slice() else {
        return None;
    };

    // Matching `Callable[[A, B], R]` against `[M: Matrix](M, M) -> M` can
    // equate `A`, `B` and `R` without solving for `R`. The resulting `(R, R) -> R`
    // refers to a variable that went out of scope when the decorator returned.
    // TODO: Carry the callback's bound through call inference so we can solve
    // for the decorator's variables before specializing the returned signature.
    if let Type::Callable(result) = overload.return_ty
        && let [inferred] = result.signatures(db).overloads.as_slice()
        && inferred.generic_context.is_none()
        && let Type::TypeVar(free) = inferred.return_ty
        && let Some(context) = decorator_signature.generic_context
        && context.contains(db, free.identity(db))
        && let Type::Callable(formal) = parameter.annotated_type().resolve_type_alias(db)
        && Type::Callable(formal) == decorator_signature.return_ty.resolve_type_alias(db)
        // A bound on the decorator could restrict inputs more than the callback does.
        && context
            .variables(db)
            .all(|var| var.typevar(db).is_simple(db))
    {
        let callback = decorated_ty
            .try_upcast_to_callable(db, env)?
            .exactly_one()?;
        let [original] = callback.signatures(db).overloads.as_slice() else {
            return None;
        };
        let var = original.return_ty.as_typevar()?;
        if !original.generic_context?.contains(db, var.identity(db))
            || original.parameters().len() != inferred.parameters().len()
        {
            return None;
        }
        let TypeVarBoundOrConstraints::UpperBound(bound) =
            var.require_bound_or_constraints(db, env)
        else {
            return None;
        };

        let mut parameters = Vec::with_capacity(inferred.parameters().len());
        for (param, arg) in std::iter::zip(inferred.parameters(), original.parameters()) {
            if !param.is_positional_only() || !arg.is_positional() {
                return None;
            }
            if param.annotated_type() == Type::TypeVar(free)
                && arg.annotated_type() == Type::TypeVar(var)
            {
                parameters.push(param.clone().with_annotated_type(bound));
            } else if param.annotated_type() == arg.annotated_type() {
                parameters.push(param.clone());
            } else {
                return None;
            }
        }

        // The callback accepts its upper bound. The wrapper might reuse a
        // previous result, so we can't assume it stays generic across calls.
        let signature = Signature::new(Parameters::standard(parameters), Type::unknown());
        return Some(Type::Callable(
            callback.with_signatures(db, CallableSignature::single(signature)),
        ));
    }

    let (parameter_callable_paramspec, parameter_callable_return) =
        callable_paramspec_and_return(db, env, parameter.annotated_type())?;
    let (return_callable_paramspec, return_callable_return) =
        callable_paramspec_and_return(db, env, decorator_signature.return_ty)?;
    if !parameter_callable_paramspec.is_same_typevar_as(db, return_callable_paramspec)
        || !parameter_callable_return.matches(db, return_callable_return)
    {
        return None;
    }

    match decorated_ty {
        Type::FunctionLiteral(function) => Some(Type::Callable(function.into_callable_type(db))),
        Type::Callable(_) => Some(decorated_ty),
        _ => None,
    }
}

/// Method calls whose syntax can rule out overloads before argument inference.
pub(in crate::types) enum MethodCall<'a> {
    Get {
        key: &'a ast::ExprStringLiteral,
        file: File,
    },
    GetWithDefault,
}

impl<'a> MethodCall<'a> {
    fn from_expr(call: &'a ast::ExprCall, file: File) -> Option<Self> {
        if call.func.as_attribute_expr()?.attr.id != "get" || !call.arguments.keywords.is_empty() {
            return None;
        }

        match call.arguments.args.as_ref() {
            [ast::Expr::StringLiteral(key)] => Some(Self::Get { key, file }),
            [ast::Expr::StringLiteral(_), default] if !default.is_starred_expr() => {
                Some(Self::GetWithDefault)
            }
            _ => None,
        }
    }

    /// Decide independently for each bound method in a union. Unrelated methods
    /// keep all their overloads and don't depend on the file's open state.
    pub(in crate::types) fn overloads<'db>(
        &self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        method: BoundMethodType<'db>,
    ) -> Option<TypedDictGetOverloads<'db>> {
        if !TypedDictGetOverloads::applies_to(db, env, method) {
            return None;
        }

        Some(match self {
            Self::Get { key, file } => {
                // Keep all keys for completions or when inference widens the literal.
                let key = if collects_expected_types(db, *file) {
                    None
                } else {
                    TypeInferenceBuilder::string_literal_type(db, key).as_string_literal()
                };
                TypedDictGetOverloads::Key(key)
            }
            Self::GetWithDefault => TypedDictGetOverloads::WithDefault,
        })
    }
}

/// Expected types for string completions are only read for files open in the editor.
fn collects_expected_types(db: &dyn Db, file: File) -> bool {
    db.is_open_file(file)
}

impl<'db, 'ast> TypeInferenceBuilder<'db, 'ast> {
    /// How big a string do we build before bailing?
    ///
    /// This is a fairly arbitrary number. It should be *far* more than enough
    /// for most use cases, but we can reevaluate it later if useful.
    pub(super) const MAX_STRING_LITERAL_SIZE: usize = 4096;

    pub(super) fn for_definition(
        db: &'db dyn Db,
        env: &'ast ProgramEnvironment<'db>,
        definition: Definition<'db>,
        module: &'ast ParsedModuleRef,
    ) -> Self {
        let program_file = definition.program_file(db);
        Self::new(
            db,
            env,
            InferenceRegion::Definition(definition),
            program_file.file(db),
            program_file,
            semantic_index(db, program_file),
            module,
        )
    }

    /// Creates a new builder for inferring types in a region.
    pub(super) fn new(
        db: &'db dyn Db,
        env: &'ast ProgramEnvironment<'db>,
        region: InferenceRegion<'db>,
        file: File,
        program_file: ProgramFile<'db>,
        index: &'db SemanticIndex<'db>,
        module: &'ast ParsedModuleRef,
    ) -> Self {
        let scope = region.scope(db);
        Self {
            context: InferContext::new(db, env, scope, file, program_file, module),
            index,
            region,
            scope,
            return_types_and_ranges: vec![],
            called_functions: FxIndexSet::default(),
            legacy_aliases: FxIndexSet::default(),
            deferred_state: DeferredExpressionState::None,
            expressions: ExpressionMap::default(),
            comparison_truthiness: FxHashMap::default(),
            expression_cache: None,
            reachability_cache: OnceCell::new(),
            qualifiers: FxHashMap::default(),
            type_expression_flags: FxHashMap::default(),
            collection_use_constraints: FxHashMap::default(),
            string_annotations: FxHashSet::default(),
            deferred_name_loads: FxHashSet::default(),
            expected_types: FxHashMap::default(),
            bindings: VecMap::default(),
            declarations: VecMap::default(),
            typevar_binding_context: None,
            deferred: VecSet::default(),
            undecorated_type: None,
            deferred_decorator_calls: Vec::new(),
            cycle_recovery: None,
            discards_dict_key_assignments: false,
            dataclass_field_specifiers: SmallVec::new(),
        }
    }

    fn reachability_cache(&self) -> &ReachabilityEvaluationCache<'db> {
        self.reachability_cache
            .get_or_init(|| {
                let db = self.db();
                let scope = self.scope();
                let reachability_constraints = self
                    .index
                    .use_def_map(db, scope.file_scope_id(db))
                    .reachability_constraints();
                Rc::new(ReachabilityEvaluationCache::new(
                    scope,
                    reachability_constraints,
                ))
            })
            .as_ref()
    }

    fn discard_dict_key_assignments_for(&mut self, definition: Definition<'db>) {
        if matches!(self.region, InferenceRegion::Definition(d) if d == definition) {
            self.discards_dict_key_assignments = true;
        }
    }

    fn fallback_type(&self) -> Option<Type<'db>> {
        self.cycle_recovery
    }

    fn recursive_type_expression_definition(&self) -> Option<Definition<'db>> {
        self.typevar_binding_context.or(match self.region {
            InferenceRegion::Definition(definition)
            | InferenceRegion::FunctionDefaults(definition)
            | InferenceRegion::Deferred(definition) => Some(definition),
            InferenceRegion::Statement(_)
            | InferenceRegion::Expression(_, _)
            | InferenceRegion::FunctionDecorators(_)
            | InferenceRegion::Scope(_, _) => None,
        })
    }

    fn extend_cycle_recovery(&mut self, other: Option<Type<'db>>) {
        let db = self.db();
        if let Some(other) = other {
            match self.cycle_recovery {
                Some(existing) => {
                    self.cycle_recovery = Some(UnionType::from_two_elements(
                        db,
                        self.program_environment(),
                        existing,
                        other,
                    ));
                }
                None => {
                    self.cycle_recovery = Some(other);
                }
            }
        }
    }

    fn extend_definition(
        &mut self,
        definition: Definition<'db>,
        inference: &DefinitionInference<'db>,
    ) {
        #[cfg(debug_assertions)]
        assert_eq!(self.scope, inference.scope);

        self.extend_sorted(inference.expressions.iter().as_slice());
        self.declarations.extend(inference.declarations(definition));

        if self.region.collects_bindings() {
            self.bindings.extend(inference.bindings(definition));
        }

        if let Some(extra) = &inference.extra {
            match extra.as_ref() {
                DefinitionInferenceExtra::Qualifiers(qualifiers) => {
                    self.qualifiers.extend(qualifiers.iter().copied());
                }
                DefinitionInferenceExtra::Deferred(deferred) => {
                    self.deferred.extend(deferred.iter().copied());
                }
                DefinitionInferenceExtra::Context(context) => {
                    self.context.extend(context);
                }
                DefinitionInferenceExtra::InvalidTypeForm => {
                    self.context.mark_invalid_type_form();
                }
                DefinitionInferenceExtra::DeferredAndUndecorated(extra) => {
                    self.deferred.extend(extra.deferred.iter().copied());
                }
                DefinitionInferenceExtra::CalledFunctions(called_functions) => {
                    self.called_functions
                        .extend(called_functions.iter().copied());
                }
                DefinitionInferenceExtra::ExpectedTypes(expected_types) => {
                    self.expected_types.extend(expected_types.iter().copied());
                }
                DefinitionInferenceExtra::StringAnnotations(string_annotations) => {
                    self.string_annotations
                        .extend(string_annotations.iter().copied());
                }
                DefinitionInferenceExtra::DeferredNameLoads(deferred_name_loads) => {
                    self.deferred_name_loads
                        .extend(deferred_name_loads.iter().copied());
                }
                DefinitionInferenceExtra::Undecorated(_)
                | DefinitionInferenceExtra::DiscardsDictKeyAssignments => {}
                DefinitionInferenceExtra::Other(extra) => {
                    self.legacy_aliases
                        .extend(extra.legacy_aliases.iter().copied());
                    self.comparison_truthiness
                        .extend(extra.comparison_truthiness.iter().copied());
                    self.called_functions
                        .extend(extra.called_functions.iter().copied());
                    self.extend_cycle_recovery(extra.cycle_recovery);
                    self.context.extend(&extra.context);
                    self.deferred.extend(extra.deferred.iter().copied());
                    self.string_annotations
                        .extend(extra.string_annotations.iter().copied());
                    self.deferred_name_loads
                        .extend(extra.deferred_name_loads.iter().copied());
                    self.expected_types
                        .extend(extra.expected_types.iter().copied());
                    self.qualifiers.extend(extra.qualifiers.iter().copied());
                    self.type_expression_flags
                        .extend(extra.type_expression_flags.iter().copied());

                    #[expect(
                        clippy::iter_over_hash_type,
                        reason = "constraints for distinct collection definitions are merged \
                            independently"
                    )]
                    for (collection_def, constraints) in &extra.collection_use_constraints {
                        self.collection_use_constraints
                            .entry(*collection_def)
                            .and_modify(|this| this.extend(constraints))
                            .or_insert(constraints.clone());
                    }
                }
            }
        }
    }

    fn extend_statement(&mut self, inference: &StatementInference<'db>) {
        let inference = match inference {
            StatementInference::Other(inference) => inference,
            StatementInference::Expression(inference) => return self.extend_expression(inference),
            StatementInference::Definition(definition, inference) => {
                return self.extend_definition(*definition, inference);
            }
        };

        #[cfg(debug_assertions)]
        assert_eq!(self.scope, inference.scope);

        self.extend_sorted(inference.expressions.iter().as_slice());
        self.declarations.extend(inference.declarations());

        if self.region.collects_bindings() {
            self.bindings.extend(inference.bindings());
        }

        if let Some(extra) = &inference.extra {
            self.legacy_aliases
                .extend(extra.legacy_aliases.iter().copied());
            self.comparison_truthiness
                .extend(extra.comparison_truthiness.iter().copied());
            self.called_functions
                .extend(extra.called_functions.iter().copied());
            self.return_types_and_ranges
                .extend(extra.return_types_and_ranges.iter().copied());
            self.extend_cycle_recovery(extra.cycle_recovery);
            self.context.extend(&extra.context);
            self.deferred.extend(extra.deferred.iter().copied());
            self.string_annotations
                .extend(extra.string_annotations.iter().copied());
            self.deferred_name_loads
                .extend(extra.deferred_name_loads.iter().copied());
            self.expected_types
                .extend(extra.expected_types.iter().copied());
            self.qualifiers.extend(extra.qualifiers.iter().copied());
            self.type_expression_flags
                .extend(extra.type_expression_flags.iter().copied());
        }
    }

    fn extend_expression(&mut self, inference: &ExpressionInference<'db>) {
        #[cfg(debug_assertions)]
        assert_eq!(self.scope, inference.scope);

        self.extend_expression_unchecked(inference);
    }

    fn extend_expression_unchecked(&mut self, inference: &ExpressionInference<'db>) {
        self.extend_expression_without_bindings(inference);

        if let Some(extra) = &inference.extra
            && self.region.collects_bindings()
        {
            self.bindings.extend(extra.bindings.iter().copied());
        }
    }

    /// Merge a frozen region's entries, which have unique keys in ascending order.
    ///
    /// Append a disjoint range directly when no truthiness overrides need clearing.
    fn extend_sorted(&mut self, entries: &[(ExpressionNodeKey, Type<'db>)]) {
        if self.comparison_truthiness.is_empty() {
            self.expressions.extend_sorted(entries);
        } else {
            self.extend_expression_types(entries.iter().copied());
        }
    }

    /// Replacing an expression's type also replaces any truthiness override. A newly inferred
    /// comparison may no longer need an override, so extending the sparse map alone is not enough.
    fn extend_expression_types(
        &mut self,
        expressions: impl IntoIterator<Item = (ExpressionNodeKey, Type<'db>)>,
    ) {
        if self.comparison_truthiness.is_empty() {
            self.expressions.extend(expressions);
        } else {
            for (expression, ty) in expressions {
                self.expressions.insert(expression, ty);
                self.comparison_truthiness.remove(&expression);
            }
        }
    }

    /// Merges expression results without claiming bindings owned by their enclosing statement.
    fn extend_expression_without_bindings(&mut self, inference: &ExpressionInference<'db>) {
        self.extend_sorted(inference.expressions.iter().as_slice());

        if let Some(extra) = &inference.extra {
            self.legacy_aliases
                .extend(extra.legacy_aliases.iter().copied());
            self.comparison_truthiness
                .extend(extra.comparison_truthiness.iter().copied());
            self.context.extend(&extra.context);
            self.extend_cycle_recovery(extra.cycle_recovery);
            self.called_functions
                .extend(extra.called_functions.iter().copied());
            self.string_annotations
                .extend(extra.string_annotations.iter().copied());
            self.deferred_name_loads
                .extend(extra.deferred_name_loads.iter().copied());
            self.expected_types
                .extend(extra.expected_types.iter().copied());
            self.type_expression_flags
                .extend(extra.type_expression_flags.iter().copied());

            #[expect(
                clippy::iter_over_hash_type,
                reason = "constraints for distinct collection definitions are merged independently"
            )]
            for (collection_def, constraints) in &extra.collection_use_constraints {
                self.collection_use_constraints
                    .entry(*collection_def)
                    .and_modify(|this| this.extend(constraints))
                    .or_insert(constraints.clone());
            }
        }
    }

    fn extend_expression_cache_entry(&mut self, inference: &FullExpressionCacheEntry<'db>) {
        #[cfg(debug_assertions)]
        assert_eq!(self.scope, inference.scope);

        self.extend_expression_types(inference.expressions.iter());
        self.comparison_truthiness.extend(
            inference
                .comparison_truthiness
                .iter()
                .map(|(key, truthiness)| (*key, *truthiness)),
        );
        self.context.extend(&inference.context);
        self.extend_cycle_recovery(inference.cycle_recovery);
        self.called_functions
            .extend(inference.called_functions.iter().copied());
        self.legacy_aliases
            .extend(inference.legacy_aliases.iter().copied());
        self.string_annotations
            .extend(inference.string_annotations.iter().copied());
        self.deferred_name_loads
            .extend(inference.deferred_name_loads.iter().copied());
        self.expected_types
            .extend(inference.expected_types.iter().map(|(key, ty)| (*key, *ty)));
        self.type_expression_flags.extend(
            inference
                .type_expression_flags
                .iter()
                .map(|(key, flags)| (*key, *flags)),
        );

        #[expect(
            clippy::iter_over_hash_type,
            reason = "constraints for distinct collection definitions are merged independently"
        )]
        for (collection_def, constraints) in &inference.collection_use_constraints {
            self.collection_use_constraints
                .entry(*collection_def)
                .and_modify(|this| this.extend(constraints))
                .or_insert(constraints.clone());
        }

        if self.region.collects_bindings() {
            self.bindings.extend(
                inference
                    .bindings
                    .iter()
                    .map(|(definition, ty)| (*definition, *ty)),
            );
        }
    }

    fn extend_scope(&mut self, inference: &ScopeInference<'db>) {
        self.extend_expression_types(inference.expressions.iter());

        if let Some(extra) = &inference.extra {
            self.legacy_aliases
                .extend(extra.legacy_aliases.iter().copied());
            self.context.extend(&extra.context);
            self.extend_cycle_recovery(extra.cycle_recovery);
            self.string_annotations
                .extend(extra.string_annotations.iter().copied());
            self.deferred_name_loads
                .extend(extra.deferred_name_loads.iter().copied());
            self.expected_types
                .extend(extra.expected_types.iter().copied());
            self.type_expression_flags
                .extend(extra.type_expression_flags.iter().copied());

            #[expect(
                clippy::iter_over_hash_type,
                reason = "constraints for distinct collection definitions are merged independently"
            )]
            for (collection_def, constraints) in &extra.collection_use_constraints {
                self.collection_use_constraints
                    .entry(*collection_def)
                    .and_modify(|this| this.extend(constraints))
                    .or_insert(constraints.clone());
            }
        }
    }

    fn file(&self) -> File {
        self.context.file()
    }

    fn program_file(&self) -> ProgramFile<'db> {
        self.context.program_file()
    }

    #[inline]
    fn program_environment(&self) -> &'ast ProgramEnvironment<'db> {
        self.context.program_environment()
    }

    fn module(&self) -> &'ast ParsedModuleRef {
        self.context.module()
    }

    fn db(&self) -> &'db dyn Db {
        self.context.db()
    }

    fn scope(&self) -> ScopeId<'db> {
        self.scope
    }

    /// Attaches the call site's scope so generic argument matching can detect recursive calls.
    fn bindings_for_call(
        &self,
        callable_type: Type<'db>,
        call: Option<&ast::ExprCall>,
    ) -> Bindings<'db> {
        let method_call = call.and_then(|expr| MethodCall::from_expr(expr, self.file()));
        callable_type
            .bindings_for_method_call(self.db(), self.program_environment(), method_call.as_ref())
            .with_call_site_scope(self.scope())
    }

    fn settings(&self) -> &AnalysisSettings {
        self.db().analysis_settings(self.file())
    }

    fn is_in_type_checking_block(&self, scope: ScopeId<'db>, node: impl Ranged) -> bool {
        self.index
            .is_in_type_checking_block(scope.file_scope_id(self.db()), node.range())
    }

    /// Returns whether the current scope is the body of a dataclass or dataclass-transform class.
    ///
    /// Methods and nested functions have separate scopes and are not considered class bodies.
    fn is_in_dataclass_like_class_body(&self) -> bool {
        let db = self.db();
        let scope = self.scope();

        self.index.scope(scope.file_scope_id(db)).kind() == ScopeKind::Class
            && nearest_enclosing_class(db, self.index, scope)
                .and_then(|class| CodeGeneratorKind::from_class(db, class.into()))
                .is_some_and(|kind| {
                    matches!(
                        kind,
                        CodeGeneratorKind::DataclassLike(_) | CodeGeneratorKind::Pydantic(_)
                    )
                })
    }

    /// If the current scope is a class body scope of a dataclass-like class, populate
    /// `self.dataclass_field_specifiers` with the field specifiers from the class's
    /// `dataclass_params` or `dataclass_transform` parameters. This is needed so that
    /// calls to field-specifier functions are recognized during type inference of the
    /// right-hand side of annotated assignments.
    fn setup_dataclass_field_specifiers(&mut self) {
        fn field_specifiers<'db>(
            db: &'db dyn Db,
            index: &'db SemanticIndex<'db>,
            scope: ScopeId<'db>,
        ) -> Option<SmallVec<[Type<'db>; NUM_FIELD_SPECIFIERS_INLINE]>> {
            let enclosing_scope = index.scope(scope.file_scope_id(db));
            let class_node = enclosing_scope.node().as_class()?;
            let class_definition = index.expect_single_definition(class_node);
            let class_literal = original_class_type(db, class_definition)?.as_static()?;

            class_literal
                .dataclass_params(db)
                .map(|params| SmallVec::from(params.field_specifiers(db)))
                .or_else(|| {
                    Some(SmallVec::from(
                        CodeGeneratorKind::from_class(db, class_literal.into())?
                            .field_specifiers(db)?,
                    ))
                })
        }

        if let Some(specifiers) = field_specifiers(self.db(), self.index, self.scope()) {
            self.dataclass_field_specifiers = specifiers;
        }
    }

    /// Setup a shared expression cache for multi-inference.
    ///
    /// Returns `false` if the expression cache was already initialized.
    fn setup_expression_cache(&mut self) -> bool {
        if self.expression_cache.is_some() {
            false
        } else {
            self.expression_cache = Some(Rc::new(RefCell::new(ExpressionCache::default())));
            true
        }
    }

    fn teardown_expression_cache(&mut self) {
        self.expression_cache = None;
    }

    /// Are we currently inferring types in file with deferred types?
    /// This is true for stub files, for files with `__future__.annotations`, and
    /// by default for all source files in Python 3.14 and later.
    fn defer_annotations(&self) -> bool {
        let db = self.db();
        self.index.has_future_annotations()
            || self.in_stub()
            || self.program_environment().python_version(db) >= PythonVersion::PY314
    }

    /// Are we currently in a context where name resolution should be deferred
    /// (`__future__.annotations`, stub file, or stringified annotation)?
    fn is_deferred(&self) -> bool {
        self.deferred_state.is_deferred()
    }

    /// Return the node key of the given AST node, or the key of the outermost enclosing string
    /// literal, if the node originates from inside a stringified annotation.
    fn enclosing_node_key(&self, node: AnyNodeRef<'_>) -> NodeKey {
        match self.deferred_state {
            DeferredExpressionState::InStringAnnotation(enclosing_node_key) => enclosing_node_key,
            _ => NodeKey::from_node(node),
        }
    }

    fn in_stub(&self) -> bool {
        self.context.in_stub()
    }

    fn in_string_annotation(&self) -> bool {
        self.deferred_state.in_string_annotation()
    }

    /// Temporarily changes lookup behavior without discarding the current string annotation.
    ///
    /// Parsed string nodes do not belong to the module's semantic index, so their enclosing
    /// annotation must remain available even when nested expressions request another lookup mode.
    fn replace_deferred_state(
        &mut self,
        state: DeferredExpressionState,
    ) -> DeferredExpressionState {
        let previous = self.deferred_state;
        if !previous.in_string_annotation() {
            self.deferred_state = state;
        }
        previous
    }

    /// Get the already-inferred type of an expression node, or Unknown.
    fn expression_type(&self, expr: &ast::Expr) -> Type<'db> {
        self.try_expression_type(expr).unwrap_or_else(Type::unknown)
    }

    fn try_expression_type(&self, expr: &ast::Expr) -> Option<Type<'db>> {
        self.expressions
            .get(expr.into())
            .copied()
            .or(self.fallback_type())
    }

    /// Return an already-inferred type for `expr`, or infer it with `tcx` if needed.
    ///
    /// This is used in places where an expression may already have been inferred earlier with a
    /// more specific type context, and re-inferring it would be redundant or would duplicate
    /// diagnostics.
    fn get_or_infer_expression(&mut self, expr: &ast::Expr, tcx: TypeContext<'db>) -> Type<'db> {
        self.try_expression_type(expr)
            .unwrap_or_else(|| self.infer_expression(expr, tcx))
    }

    /// Store qualifiers for an annotation expression.
    fn store_qualifiers(&mut self, expr: &ast::Expr, qualifiers: TypeQualifiers) {
        if !qualifiers.is_empty() {
            self.qualifiers.insert(expr.into(), qualifiers);
        }
    }

    /// Store metadata for a type expression.
    fn store_type_expression_flags(
        &mut self,
        expr: impl Into<ExpressionNodeKey>,
        flags: TypeExpressionFlags,
    ) {
        if flags.is_empty() {
            return;
        }

        self.type_expression_flags
            .entry(expr.into())
            .or_default()
            .insert(flags);
    }

    /// Get metadata for a type expression from the current inference result.
    fn type_expression_flags(&self, expr: impl Into<ExpressionNodeKey>) -> TypeExpressionFlags {
        self.type_expression_flags
            .get(&expr.into())
            .copied()
            .unwrap_or_default()
    }

    /// Get the type of an expression from any scope in the same file.
    ///
    /// If the expression is in the current scope, and we are inferring the entire scope, just look
    /// up the expression in our own results, otherwise call [`infer_scope_types()`] for the scope
    /// of the expression.
    ///
    /// ## Panics
    ///
    /// If the expression is in the current scope but we haven't yet inferred a type for it.
    ///
    /// Can cause query cycles if the expression is from a different scope and type inference is
    /// already in progress for that scope (further up the stack).
    fn file_expression_type(&self, expression: &ast::Expr) -> Type<'db> {
        let file_scope = self.index.expression_scope_id(expression);
        let expr_scope = file_scope.to_scope_id(self.db(), self.program_file());
        match self.region {
            InferenceRegion::Scope(scope, _) if scope == expr_scope => {
                self.expression_type(expression)
            }
            _ => infer_complete_scope_types(self.db(), expr_scope).expression_type(expression),
        }
    }

    /// Get metadata for a type expression from any scope in the same file.
    fn file_type_expression_flags(&self, expression: &ast::Expr) -> TypeExpressionFlags {
        let file_scope = self.index.expression_scope_id(expression);
        let expr_scope = file_scope.to_scope_id(self.db(), self.program_file());
        match self.region {
            InferenceRegion::Scope(scope, _) if scope == expr_scope => {
                self.type_expression_flags(expression)
            }
            _ => {
                infer_complete_scope_types(self.db(), expr_scope).type_expression_flags(expression)
            }
        }
    }

    /// Infers types in the given [`InferenceRegion`].
    fn infer_region(&mut self) {
        match self.region {
            InferenceRegion::Statement(statement) => self.infer_region_statement(statement),
            InferenceRegion::Scope(scope, tcx) => self.infer_region_scope(scope, tcx),
            InferenceRegion::Definition(definition) => self.infer_region_definition(definition),
            InferenceRegion::FunctionDecorators(definition) => {
                self.infer_region_function_decorators(definition);
            }
            InferenceRegion::FunctionDefaults(definition) => {
                if let DefinitionKind::Function(function) = definition.kind(self.db()) {
                    self.infer_function_defaults(definition, function.node(self.module()));
                }
            }
            InferenceRegion::Deferred(definition) => self.infer_region_deferred(definition),
            InferenceRegion::Expression(expression, tcx) => {
                self.infer_region_expression(expression, tcx);
            }
        }
    }

    fn infer_region_scope(&mut self, scope: ScopeId<'db>, tcx: TypeContext<'db>) {
        let node = scope.node(self.db());
        match node {
            NodeWithScopeKind::Module => {
                self.infer_module(self.module().syntax());
            }
            NodeWithScopeKind::Function(function) => {
                self.infer_function_body(function.node(self.module()));
            }
            NodeWithScopeKind::Lambda(lambda) => {
                self.infer_lambda_body(lambda.node(self.module()), tcx);
            }
            NodeWithScopeKind::Class(class) => self.infer_class_body(class.node(self.module())),
            NodeWithScopeKind::ClassTypeParameters(class) => {
                self.infer_class_type_params(class.node(self.module()));
            }
            NodeWithScopeKind::FunctionTypeParameters(function) => {
                self.infer_function_type_params(function.node(self.module()));
            }
            NodeWithScopeKind::TypeAliasTypeParameters(type_alias) => {
                self.infer_type_alias_type_params(type_alias.node(self.module()));
            }
            NodeWithScopeKind::TypeAlias(type_alias) => {
                self.infer_type_alias(type_alias.node(self.module()));
            }
            NodeWithScopeKind::ListComprehension(comprehension) => {
                self.infer_list_comprehension_expression_scope(
                    comprehension.node(self.module()),
                    tcx,
                );
            }
            NodeWithScopeKind::SetComprehension(comprehension) => {
                self.infer_set_comprehension_expression_scope(
                    comprehension.node(self.module()),
                    tcx,
                );
            }
            NodeWithScopeKind::DictComprehension(comprehension) => {
                self.infer_dict_comprehension_expression_scope(
                    comprehension.node(self.module()),
                    tcx,
                );
            }
            NodeWithScopeKind::GeneratorExpression(generator) => {
                self.infer_generator_expression_scope(generator.node(self.module()), tcx);
            }
        }

        // Infer deferred types for all definitions.
        let deferred_definitions: Vec<_> = std::mem::take(&mut self.deferred).into_iter().collect();
        for definition in &deferred_definitions {
            if let DefinitionKind::Function(function) = definition.kind(self.db()) {
                self.extend_function_deferred(*definition, function.node(self.module()));
            } else {
                self.extend_definition(*definition, infer_deferred_types(self.db(), *definition));
            }
        }

        assert!(
            self.deferred.is_empty(),
            "Inferring deferred types should not add more deferred definitions"
        );

        if self.context.should_check_file() {
            let mut seen_overloaded_places = FxHashSet::default();
            let mut seen_public_functions = FxHashSet::default();

            let mut has_final_declaration = false;
            for (&definition, ty_and_quals) in &self.declarations {
                // A bare `Final` declaration has a qualifier but no inner type.
                has_final_declaration |= ty_and_quals.qualifiers().contains(TypeQualifiers::FINAL);
                let Some(ty) = ty_and_quals.inner_type() else {
                    continue;
                };
                match definition.kind(self.db()) {
                    DefinitionKind::Function(function) => {
                        post_inference::decorator::check_decorator_calls(
                            &self.context,
                            definition,
                            &function.node(self.module()).decorator_list,
                        );
                        let checked_function = post_inference::function::check_function_definition(
                            &self.context,
                            definition,
                            &|expr| self.file_expression_type(expr),
                        );
                        post_inference::overloaded_function::check_overloaded_function(
                            &self.context,
                            ty,
                            definition,
                            self.scope.scope(self.db()).node(),
                            self.index,
                            &mut seen_overloaded_places,
                            &mut seen_public_functions,
                        );
                        post_inference::typeguard::check_type_guard_definition(
                            &self.context,
                            ty,
                            checked_function,
                            function.node(self.module()),
                        );
                    }
                    DefinitionKind::Class(class_node) => {
                        post_inference::decorator::check_decorator_calls(
                            &self.context,
                            definition,
                            &class_node.node(self.module()).decorator_list,
                        );
                        let Some(ClassLiteral::Static(class)) =
                            original_class_type(self.db(), definition)
                        else {
                            continue;
                        };
                        post_inference::static_class::check_static_class_definitions(
                            &self.context,
                            class,
                            class_node.node(self.module()),
                            self.index,
                            &|expr| self.file_expression_type(expr),
                        );
                    }
                    DefinitionKind::AnnotatedAssignment(assignment)
                        if assignment.value(self.module()).is_some()
                            && self
                                .file_expression_type(assignment.annotation(self.module()))
                                .is_typealias_special_form() =>
                    {
                        self.legacy_aliases.insert(definition);
                    }
                    _ => {}
                }
            }

            for definition in &deferred_definitions {
                post_inference::dynamic_class::check_dynamic_class_definition(
                    &self.context,
                    *definition,
                );
            }

            for function in &self.called_functions {
                post_inference::overloaded_function::check_overloaded_function(
                    &self.context,
                    Type::FunctionLiteral(*function),
                    function.definition(self.db()),
                    self.scope.scope(self.db()).node(),
                    self.index,
                    &mut seen_overloaded_places,
                    &mut seen_public_functions,
                );
            }

            if has_final_declaration {
                post_inference::final_variable::check_final_without_value(
                    &self.context,
                    self.index,
                );
            }
        }
    }

    fn infer_region_statement(&mut self, statement: StatementInner<'db>) {
        self.infer_statement(statement.node_ref(self.db()).node(self.module()));
    }

    fn infer_region_definition(&mut self, definition: Definition<'db>) {
        match definition.kind(self.db()) {
            DefinitionKind::Function(function) => {
                self.infer_function_definition(function.node(self.module()), definition);
            }
            DefinitionKind::Class(class) => {
                self.infer_class_definition(class.node(self.module()), definition);
            }
            DefinitionKind::TypeAlias(type_alias) => {
                self.infer_type_alias_definition(type_alias.node(self.module()), definition);
            }
            DefinitionKind::Import(import) => {
                self.infer_import_definition(import.alias(self.module()), definition);
            }
            DefinitionKind::ImportFrom(import_from) => {
                self.infer_import_from_definition(
                    import_from.import(self.module()),
                    import_from.alias(self.module()),
                    definition,
                );
            }
            DefinitionKind::ImportFromSubmodule(import_from) => {
                self.infer_import_from_submodule_definition(
                    import_from.import(self.module()),
                    definition,
                );
            }
            DefinitionKind::StarImport(import) => {
                self.infer_import_from_definition(
                    import.import(self.module()),
                    import.alias(self.module()),
                    definition,
                );
            }
            DefinitionKind::Assignment(assignment) => {
                self.infer_assignment_definition(assignment, definition);
            }
            DefinitionKind::AnnotatedAssignment(annotated_assignment) => {
                self.infer_annotated_assignment_definition(annotated_assignment, definition);
            }
            DefinitionKind::AugmentedAssignment(augmented_assignment) => {
                self.infer_augment_assignment_definition(
                    augmented_assignment.node(self.module()),
                    definition,
                );
            }
            DefinitionKind::DictKeyAssignment(dict_key_assignment) => {
                self.infer_dict_key_assignment_definition(
                    dict_key_assignment.key(self.module()),
                    dict_key_assignment.value(self.module()),
                    dict_key_assignment.assignment(),
                    definition,
                );
            }
            DefinitionKind::For(for_statement_definition) => {
                self.infer_for_statement_definition(for_statement_definition, definition);
            }
            DefinitionKind::NamedExpression(named_expression) => {
                self.infer_named_expression_definition(
                    named_expression.node(self.module()),
                    definition,
                );
            }
            DefinitionKind::Comprehension(comprehension) => {
                self.infer_comprehension_definition(comprehension, definition);
            }
            DefinitionKind::Parameter(
                ParameterDefinitionNodeKind::VariadicPositionalParameter(parameter),
            ) => {
                self.infer_variadic_positional_parameter_definition(
                    parameter.node(self.module()),
                    definition,
                );
            }
            DefinitionKind::Parameter(ParameterDefinitionNodeKind::VariadicKeywordParameter(
                parameter,
            )) => {
                self.infer_variadic_keyword_parameter_definition(
                    parameter.node(self.module()),
                    definition,
                );
            }
            DefinitionKind::Parameter(ParameterDefinitionNodeKind::Parameter(
                parameter_with_default,
            )) => {
                self.infer_parameter_definition(
                    parameter_with_default.node(self.module()),
                    Some(definition),
                );
            }
            DefinitionKind::LambdaParameter(LambdaParameterDefinitionNodeKind {
                index,
                lambda,
                parameter: ParameterDefinitionNodeKind::VariadicPositionalParameter(parameter),
            }) => {
                self.infer_variadic_positional_lambda_parameter_definition(
                    *index,
                    parameter.node(self.module()),
                    lambda.node(self.module()),
                    definition,
                );
            }
            DefinitionKind::LambdaParameter(LambdaParameterDefinitionNodeKind {
                parameter: ParameterDefinitionNodeKind::VariadicKeywordParameter(parameter),
                ..
            }) => {
                self.infer_variadic_keyword_lambda_parameter_definition(
                    parameter.node(self.module()),
                    definition,
                );
            }
            DefinitionKind::LambdaParameter(LambdaParameterDefinitionNodeKind {
                index,
                lambda,
                parameter: ParameterDefinitionNodeKind::Parameter(parameter_with_default),
            }) => {
                self.infer_lambda_parameter_definition(
                    *index,
                    parameter_with_default.node(self.module()),
                    lambda.node(self.module()),
                    definition,
                );
            }
            DefinitionKind::WithItem(with_item_definition) => {
                self.infer_with_item_definition(with_item_definition, definition);
            }
            DefinitionKind::MatchPattern(match_pattern) => {
                self.infer_match_pattern_definition(
                    match_pattern.pattern(self.module()),
                    match_pattern.predicate(),
                    definition,
                );
            }
            DefinitionKind::ExceptHandler(except_handler_definition) => {
                self.infer_except_handler_definition(except_handler_definition, definition);
            }
            DefinitionKind::TypeVar(node) => {
                self.infer_typevar_definition(node.node(self.module()), definition);
            }
            DefinitionKind::ParamSpec(node) => {
                self.infer_paramspec_definition(node.node(self.module()), definition);
            }
            DefinitionKind::TypeVarTuple(node) => {
                self.infer_typevartuple_definition(node.node(self.module()), definition);
            }
            DefinitionKind::LoopHeader(loop_header) => {
                self.infer_loop_header_definition(loop_header, definition);
            }
            DefinitionKind::NestedBindings(nested_bindings) => {
                self.infer_nested_bindings_definition(nested_bindings, definition);
            }
        }
    }

    fn infer_region_function_decorators(&mut self, definition: Definition<'db>) {
        let DefinitionKind::Function(function) = definition.kind(self.db()) else {
            return;
        };

        for decorator in &function.node(self.module()).decorator_list {
            let decorator_type = self.infer_decorator(decorator);
            if let Type::FunctionLiteral(function) = decorator_type
                && let Some(KnownFunction::NoTypeCheck) = function.known(self.db())
            {
                // Match `infer_function_definition`: suppress diagnostics that follow
                // `@no_type_check`, including later decorators.
                self.context.inference_flags |= InferenceFlags::IN_NO_TYPE_CHECK;
            }
        }
    }

    fn infer_region_deferred(&mut self, definition: Definition<'db>) {
        // N.B. We don't defer the types for an annotated assignment here because it is done in
        // the same definition query. It utilizes the deferred expression state instead.
        //
        // This is because for partially stringified annotations like `a: tuple[int, "ForwardRef"]`,
        // we need to defer the types of non-stringified expressions like `tuple` and `int` in the
        // definition query while the stringified expression `"ForwardRef"` would need to deferred
        // to use end-of-scope semantics. This would require custom and possibly a complex
        // implementation to allow this "split" to happen.

        match definition.kind(self.db()) {
            DefinitionKind::Function(function) => {
                self.infer_function_annotations(definition, function.node(self.module()));
            }
            DefinitionKind::Class(class) => {
                self.infer_class_deferred(definition, class.node(self.module()));
            }
            DefinitionKind::TypeVar(typevar) => {
                self.infer_typevar_deferred(typevar.node(self.module()));
            }
            DefinitionKind::ParamSpec(paramspec) => {
                self.infer_paramspec_deferred(paramspec.node(self.module()));
            }
            DefinitionKind::TypeVarTuple(typevartuple) => {
                self.infer_typevartuple_deferred(typevartuple.node(self.module()));
            }
            DefinitionKind::Assignment(assignment) => {
                self.infer_assignment_deferred(
                    assignment.target(self.module()),
                    assignment.value(self.module()),
                );
            }
            _ => {}
        }
    }

    fn infer_region_expression(&mut self, expression: Expression<'db>, tcx: TypeContext<'db>) {
        self.setup_dataclass_field_specifiers();

        match expression.kind(self.db()) {
            ExpressionKind::Callee => {
                self.context.inference_flags |= InferenceFlags::CHECK_UNBOUND_TYPEVARS;
                self.infer_expression_impl(expression.node_ref(self.db()).node(self.module()), tcx);
            }
            ExpressionKind::Normal | ExpressionKind::Predicate { .. } => {
                self.infer_expression_impl(expression.node_ref(self.db()).node(self.module()), tcx);
            }
            ExpressionKind::TypeExpression => {
                self.infer_type_expression(expression.node_ref(self.db()).node(self.module()));
            }
        }
    }

    /// Resolve the declarations that guide inference of the value. Once inferred, pass its
    /// type to [`AddBinding::insert`] to check the assignment and record the binding.
    fn add_binding<'a>(
        &mut self,
        node: AnyNodeRef<'a>,
        binding: Definition<'db>,
    ) -> AddBinding<'db, 'a> {
        let db = self.db();
        debug_assert!(
            binding
                .kind(db)
                .category(self.context.in_stub(), self.module())
                .is_binding()
        );

        let file_scope_id = binding.file_scope(db);
        let place_table = self.index.place_table(file_scope_id);
        let use_def = self.index.use_def_map(db, file_scope_id);
        let place_id = binding.place(db);
        let place = place_table.place(place_id);
        let env = self.program_environment();
        let owner = place_id
            .as_symbol()
            .and_then(|symbol| self.forwarded_assignment_owner(file_scope_id, symbol));
        let is_local = owner.is_none();
        let is_import = binding.kind(db).is_import();
        let resolve = |sources| {
            place_from_binding_declarations(db, env, sources, is_import, self.reachability_cache())
        };
        let declared = if let Some((scope, symbol)) = owner {
            let mut declared = resolve(
                self.index
                    .use_def_map(db, scope)
                    .end_of_scope_declaration_sources(symbol.into()),
            );
            if !is_import && let Some(local) = use_def.declaration_sources_at_binding(binding) {
                declared = declared.with_forwarding_scope(&resolve(local));
            }
            declared
        } else {
            use_def
                .declaration_sources_at_binding(binding)
                .map_or_default(resolve)
        };

        let has_final_declaration = declared.has_final_declaration();
        let qualifier_only = declared.is_qualifier_only();
        let (mut place_and_quals, conflicting) = declared.into_place_and_conflicting_declarations();

        if let Some(conflicting) = conflicting {
            // TODO point out the conflicting declarations in the diagnostic?
            let place = place_table.place(binding.place(db));
            if let Some(builder) = self.context.report_lint(&CONFLICTING_DECLARATIONS, node) {
                builder.into_diagnostic(format_args!(
                    "Conflicting declared types for `{place}`: {}",
                    format_enumeration(conflicting.iter().map(|ty| ty.display(db, env)))
                ));
            }
        }

        if place_and_quals.is_undefined()
            && is_local
            // Avoid allocating inheritance-query cache entries for ordinary local variables.
            && self.index.scope(file_scope_id).kind() == ScopeKind::Class
            && let Some(symbol) = place_id.as_symbol()
            && let Some(inherited) =
                inherited_class_body_declaration(db, binding.scope(db), symbol)
        {
            place_and_quals = inherited.member;
        }

        // Fall back to implicit module globals for (possibly) unbound names
        if !place_and_quals.place.is_definitely_bound()
            && let PlaceExprRef::Symbol(symbol) = place
        {
            let symbol_id = place_id.expect_symbol();

            if self.skip_non_global_scopes(file_scope_id, symbol_id)
                || self.scope.file_scope_id(self.db()).is_global()
            {
                place_and_quals = place_and_quals.or_fall_back_to(db, env, || {
                    module_type_implicit_global_declaration(db, env, symbol.name())
                });
            }
        }

        let PlaceAndQualifiers {
            place: resolved_place,
            qualifiers,
        } = place_and_quals;

        let declaration = match resolved_place {
            Place::Defined(DefinedPlace { provenance, .. }) => provenance
                .definition()
                .filter(|declaration| declaration.file(db) == self.context.file()),
            Place::Undefined => None,
        };

        let type_context = match resolved_place {
            Place::Defined(place) if !qualifier_only => TypeContext::from(place.ty),
            Place::Undefined if !place.is_symbol() => self.fallback_member_type_context(node),
            _ => TypeContext::default(),
        };

        AddBinding {
            type_context,
            declaration,
            binding,
            node,
            qualifiers,
            is_local,
            has_final_declaration,
        }
    }

    /// For a member binding without a live place declaration, obtain its type context from
    /// normal attribute or subscript lookup on its receiver.
    fn fallback_member_type_context(&mut self, node: AnyNodeRef<'_>) -> TypeContext<'db> {
        let db = self.db();
        if let AnyNodeRef::ExprAttribute(ast::ExprAttribute { value, attr, .. }) = node {
            let value_type = self.try_expression_type(value).unwrap_or_else(|| {
                self.infer_maybe_standalone_expression(value, TypeContext::default())
            });
            let member = value_type.member(db, self.program_environment(), attr);
            if let Place::Defined(DefinedPlace {
                ty,
                origin,
                definedness: Definedness::AlwaysDefined,
                ..
            }) = member.place
                // A bare `Final` gets its type from this assignment. It supplies no declared
                // type that could guide inference of the right-hand side.
                && (origin.is_declared() || !member.qualifiers.contains(TypeQualifiers::FINAL))
            {
                return TypeContext::from_origin(ty, origin);
            }
        } else if let AnyNodeRef::ExprSubscript(
            subscript @ ast::ExprSubscript {
                value, slice, ctx, ..
            },
        ) = node
        {
            let value_ty = self.get_or_infer_expression(value, TypeContext::default());
            let slice_ty = self.get_or_infer_expression(slice, TypeContext::default());
            return TypeContext::from(
                self.infer_subscript_expression_types(subscript, value_ty, slice_ty, *ctx)
                    .unwrap_or_else(|recovery_ty| recovery_ty),
            );
        }
        TypeContext::default()
    }

    /// Returns the owner of an assignment redirected by `global` or `nonlocal`.
    ///
    /// `global` assignments target the module symbol, while `nonlocal` assignments target the
    /// closest owning function-like scope. Local assignments and forwarding declarations whose
    /// owner cannot be resolved return `None`.
    ///
    /// ```python
    /// x = 0
    ///
    /// def outer():
    ///     y = 0
    ///
    ///     def inner():
    ///         global x
    ///         nonlocal y
    ///         x = 1  # owned by the module scope
    ///         y = 1  # owned by `outer`
    /// ```
    fn forwarded_assignment_owner(
        &self,
        scope: FileScopeId,
        symbol: ScopedSymbolId,
    ) -> Option<(FileScopeId, ScopedSymbolId)> {
        let scoped_symbol = self.index.place_table(scope).symbol(symbol);

        if scope.is_global() || scoped_symbol.is_local() {
            return None;
        }

        if scoped_symbol.is_global() {
            let global_scope = FileScopeId::global();
            // If this variable appears in a `global` declaration but has no explicit binding in
            // the global scope, return `None` so the caller can fall back to the local scope.
            return self
                .index
                .place_table(global_scope)
                .symbol_id(scoped_symbol.name())
                .map(|symbol| (global_scope, symbol));
        }

        debug_assert!(scoped_symbol.is_nonlocal());

        // Walk up parent scopes looking for the enclosing scope that defines this name.
        // `ancestor_scopes` includes the current scope, so skip that one.
        for (enclosing_scope, enclosing) in self.index.ancestor_scopes(scope).skip(1) {
            // Ignore class scopes and the global scope.
            if !enclosing.kind().is_function_like() {
                continue;
            }
            let place_table = self.index.place_table(enclosing_scope);
            let Some(enclosing_symbol) = place_table.symbol_id(scoped_symbol.name()) else {
                // This ancestor scope doesn't have a binding. Keep going.
                continue;
            };
            let symbol = place_table.symbol(enclosing_symbol);
            if symbol.is_global() {
                // The variable is `global` in this ancestor scope. This breaks the `nonlocal`
                // chain, and it's a syntax error in `infer_nonlocal_statement`. Ignore that here
                // and bail out of this loop.
                break;
            }
            if !symbol.is_local() {
                // The variable is either explicitly `nonlocal` or just a free read in this
                // ancestor scope. Keep going.
                continue;
            }

            // We found the closest definition. Note that (as in `infer_place_load`) this does not
            // need to be a binding. It could be just a declaration, e.g. `x: int`.
            return Some((enclosing_scope, enclosing_symbol));
        }

        // If no ancestor owns the name, return `None` so the caller can fall back to the local
        // scope. This will also be reported as a syntax error in `infer_nonlocal_statement`.
        None
    }

    /// Returns `true` if `symbol_id` should be looked up in the global scope, skipping intervening
    /// local scopes.
    fn skip_non_global_scopes(
        &self,
        file_scope_id: FileScopeId,
        symbol_id: ScopedSymbolId,
    ) -> bool {
        !file_scope_id.is_global()
            && self
                .index
                .symbol_is_global_in_scope(symbol_id, file_scope_id)
    }

    fn add_declaration(
        &mut self,
        node: AnyNodeRef,
        declaration: Definition<'db>,
        ty: DeclaredType<'db>,
    ) {
        let db = self.db();
        debug_assert!(
            declaration
                .kind(self.db())
                .category(self.context.in_stub(), self.module())
                .is_declaration()
        );
        let Some(declared_ty) = ty.inner_type() else {
            self.declarations.insert(declaration, ty);
            return;
        };
        let use_def = self.index.use_def_map(db, declaration.file_scope(db));
        let prior_bindings = use_def.bindings_at_definition(declaration);
        let env = self.program_environment();
        // unbound_ty is Never because for this check we don't care about unbound
        let inferred_ty = place_from_bindings_with_reachability_cache(
            db,
            env,
            prior_bindings,
            self.reachability_cache(),
        )
        .place
        .with_qualifiers(TypeQualifiers::empty())
        .or_fall_back_to(db, env, || {
            // Fallback to bindings declared on `types.ModuleType` if it's a global symbol
            let scope = self.scope().file_scope_id(self.db());
            let place = self
                .index
                .place_table(scope)
                .place(declaration.place(self.db()));

            if let PlaceExprRef::Symbol(symbol) = &place
                && scope.is_global()
            {
                module_type_implicit_global_symbol(db, self.program_file(), symbol.name())
            } else {
                Place::Undefined.into()
            }
        })
        .place
        .ignore_possibly_undefined()
        .unwrap_or(Type::Never);
        let ty = if inferred_ty.is_assignable_to(db, env, declared_ty) {
            ty
        } else {
            if let Some(builder) = self.context.report_lint(&INVALID_DECLARATION, node) {
                builder.into_diagnostic(format_args!(
                    "Cannot declare type `{}` for inferred type `{}`",
                    declared_ty.display(db, env),
                    inferred_ty.display(db, env)
                ));
            }
            DeclaredType::from_type(Type::unknown())
        };
        self.declarations.insert(declaration, ty);
    }

    fn add_declaration_with_binding(
        &mut self,
        node: AnyNodeRef,
        definition: Definition<'db>,
        declared_and_inferred_ty: &DeclaredAndInferredType<'db>,
    ) {
        let db = self.db();
        debug_assert!(
            definition
                .kind(self.db())
                .category(self.context.in_stub(), self.module())
                .is_binding()
        );
        debug_assert!(
            definition
                .kind(self.db())
                .category(self.context.in_stub(), self.module())
                .is_declaration()
        );

        let (declared_ty, inferred_ty) = match *declared_and_inferred_ty {
            DeclaredAndInferredType::FromDeclaration(declared_ty) => {
                (declared_ty, declared_ty.inner_type_or_unknown())
            }
            DeclaredAndInferredType::MightBeDifferent {
                declared_ty,
                inferred_ty,
                has_explicit_type,
            } if let Some(declared_type) = declared_ty.inner_type() => {
                let env = self.program_environment();
                let file_scope_id = self.scope().file_scope_id(self.db());
                if file_scope_id.is_global() {
                    let place_table = self.index.place_table(file_scope_id);
                    let place = place_table.place(definition.place(self.db()));
                    if let Some(module_type_implicit_declaration) = place
                        .as_symbol()
                        .map(|symbol| {
                            module_type_implicit_global_symbol(
                                db,
                                self.program_file(),
                                symbol.name(),
                            )
                        })
                        .and_then(|place| place.place.ignore_possibly_undefined())
                        && !declared_type.is_assignable_to(
                            db,
                            env,
                            module_type_implicit_declaration,
                        )
                        && let Some(builder) = self.context.report_lint(&INVALID_DECLARATION, node)
                    {
                        let mut diagnostic = builder.into_diagnostic(format_args!(
                            "Cannot shadow implicit global attribute `{place}` \
                            with declaration of type `{}`",
                            declared_type.display(db, env)
                        ));
                        diagnostic.info(format_args!(
                            "The global symbol `{place}` \
                            must always have a type assignable to `{}`",
                            module_type_implicit_declaration.display(db, env)
                        ));
                    }
                }
                let binding_ty = if self.validate_assignment_type(
                    node,
                    definition,
                    if has_explicit_type {
                        AssignmentDeclaration::Ordinary(None)
                    } else {
                        AssignmentDeclaration::InheritedClassVar
                    },
                    declared_type,
                    inferred_ty,
                ) {
                    // For `str: "str" = ""`, retaining the binding lets the next cycle
                    // iteration reject the annotation. Unqualified annotations that resolve to
                    // `Unknown` also recover with the inferred value. A type argument to
                    // `Final` or `ClassVar` supplies a declared type even if it is `Unknown`.
                    if has_explicit_type
                        && !should_preserve_inferred_binding_type(inferred_ty)
                        && !matches!(declared_type, Type::Divergent(_))
                        && (!matches!(declared_type, Type::Dynamic(DynamicType::Unknown))
                            || declared_ty
                                .qualifiers()
                                .intersects(TypeQualifiers::FINAL | TypeQualifiers::CLASS_VAR))
                        && declared_type.is_assignable_to(db, env, inferred_ty)
                    {
                        declared_type
                    } else {
                        inferred_ty
                    }
                } else {
                    self.discard_dict_key_assignments_for(definition);
                    declared_type
                };
                (declared_ty, binding_ty)
            }
            DeclaredAndInferredType::MightBeDifferent {
                declared_ty,
                inferred_ty,
                ..
            } => (declared_ty, inferred_ty),
        };

        self.declarations.insert(definition, declared_ty);
        self.bindings.insert(definition, inferred_ty);
    }

    /// Checks an assigned value against its target's declared type and reports any mismatch.
    ///
    /// Returns `true` when the value is assignable, even if the stricter `unsound-assignment`
    /// rule reports that it is not a subtype. Returns `false` when the value is not assignable,
    /// in which case `invalid-assignment` is reported instead.
    ///
    /// The `unsound-assignment` rule is deliberately limited to name bindings; assignments to
    /// attributes and subscripts are outside its scope.
    fn validate_assignment_type(
        &self,
        target_node: AnyNodeRef,
        definition: Definition<'db>,
        declaration: AssignmentDeclaration<'db>,
        target_ty: Type<'db>,
        value_ty: Type<'db>,
    ) -> bool {
        let db = self.db();
        let env = self.program_environment();

        if !value_ty.is_assignable_to(db, env, target_ty) {
            report_invalid_assignment(
                &self.context,
                target_node,
                definition,
                declaration,
                target_ty,
                value_ty,
            );
            return false;
        }

        // N.B. the implementation here is the ~same as for `UNSOUND_YIELD` and `UNSOUND_RETURN`;
        // update those too if updating this!
        if self.context.is_lint_enabled(&UNSOUND_ASSIGNMENT)
            && !self.file().is_stub(db)
            && target_ty.is_fully_static(db, env)
            && !self.is_in_dataclass_like_class_body()
            && !value_ty.is_pure_redundant_with(db, env, target_ty)
        {
            report_unsound_assignment(
                &self.context,
                target_node,
                definition,
                declaration,
                target_ty,
                value_ty,
                |expression| self.expression_type(expression),
            );
        }

        true
    }

    fn record_return_type(&mut self, ty: Type<'db>, range: TextRange) {
        self.return_types_and_ranges
            .push(TypeAndRange { ty, range });
    }

    fn infer_module(&mut self, module: &ast::ModModule) {
        self.infer_scope_body(&module.body);
    }

    fn infer_type_alias_type_params(&mut self, type_alias: &ast::StmtTypeAlias) {
        let type_params = type_alias
            .type_params
            .as_ref()
            .expect("type alias type params scope without type params");

        let binding_context = self.index.expect_single_definition(type_alias);
        let previous_typevar_binding_context =
            self.typevar_binding_context.replace(binding_context);
        self.infer_type_parameters(type_params);
        self.typevar_binding_context = previous_typevar_binding_context;
    }

    fn infer_type_alias(&mut self, type_alias: &ast::StmtTypeAlias) {
        let previous_check_unbound_typevars = self
            .context
            .inference_flags
            .replace(InferenceFlags::CHECK_UNBOUND_TYPEVARS, true);
        self.context.inference_flags |= InferenceFlags::IN_TYPE_ALIAS;
        self.infer_type_expression(&type_alias.value);
        self.context
            .inference_flags
            .remove(InferenceFlags::IN_TYPE_ALIAS);
        self.context.inference_flags.set(
            InferenceFlags::CHECK_UNBOUND_TYPEVARS,
            previous_check_unbound_typevars,
        );

        if let Some(name) = type_alias.name.as_name_expr() {
            self.check_type_alias_cycle(&name.id, &type_alias.value);
        }
    }

    /// Check both alias syntaxes, including union members that disappear during expansion.
    fn check_type_alias_cycle(&mut self, name: &str, value: &ast::Expr) {
        let db = self.db();
        let value_ty = self.expression_type(value);
        let expanded = value_ty.expand_eagerly(db, self.program_environment());
        if (expanded.is_recursive_divergent() || value_ty.has_unguarded_alias_cycle(db))
            && let Some(builder) = self
                .context
                .report_lint(&CYCLIC_TYPE_ALIAS_DEFINITION, value)
        {
            builder.into_diagnostic(format_args!(
                "Type alias `{name}` has a circular definition"
            ));
        }
        if expanded.is_divergent() {
            // Preserve the dynamic recovery type for aliases that cannot be expanded at all.
            // Union cycles retain their non-recursive members for recovery.
            self.expressions.insert(value.into(), expanded);
        }
    }

    /// If the current scope is a method inside an enclosing class,
    /// return `Some(class)` where `class` represents the enclosing class.
    ///
    /// If the current scope is not a method inside an enclosing class,
    /// return `None`.
    ///
    /// Note that this method will only return `Some` if the immediate parent scope
    /// is a class scope OR the immediate parent scope is an annotation scope
    /// and the grandparent scope is a class scope. This means it has different
    /// behaviour to the [`super::nearest_enclosing_class`] function.
    fn class_context_of_current_method(&self) -> Option<ClassType<'db>> {
        let current_scope_id = self.scope().file_scope_id(self.db());
        let class_definition = self.index.class_definition_of_method(current_scope_id)?;
        original_class_type(self.db(), class_definition)
            .map(|class_literal| class_literal.default_specialization(self.db()))
    }

    /// Report an undeclared protocol attribute written through a method receiver.
    ///
    /// The instance or class receiver may be referenced directly, from an eager nested scope, or
    /// through a capture in a nested function.
    fn report_undeclared_protocol_attribute(&self, target: &ast::ExprAttribute) {
        let db = self.db();
        let Some(receiver) = target.value.as_name_expr() else {
            return;
        };
        let Some(method_scope_id) = receiver_method_scope(db, self.index, self.scope(), receiver)
        else {
            return;
        };
        let Some(protocol) = self
            .index
            .class_definition_of_method(method_scope_id)
            .and_then(|definition| original_class_type(db, definition))
            .map(|class| class.default_specialization(db))
            .and_then(|class| class.into_protocol_class(db))
        else {
            return;
        };
        if protocol.interface(db).includes_member(db, target.attr.id())
            || protocol.has_member_declaration(db, target.attr.id())
        {
            return;
        }

        diagnostic::report_undeclared_protocol_attribute(&self.context, target, protocol);
    }

    /// If the current scope is a (non-lambda) function, return that function's AST node.
    ///
    /// If the current scope is not a function (or it is a lambda function), return `None`.
    fn current_function_definition(&self) -> Option<&ast::StmtFunctionDef> {
        let current_scope_id = self.scope().file_scope_id(self.db());
        let current_scope = self.index.scope(current_scope_id);
        if !current_scope.kind().is_non_lambda_function() {
            return None;
        }
        current_scope
            .node()
            .as_function()
            .map(|node_ref| node_ref.node(self.module()))
    }

    fn function_type(&self, function: &ast::StmtFunctionDef) -> Option<FunctionType<'db>> {
        let definition = self.index.expect_single_definition(function);
        infer_definition_types(self.db(), definition).function_type(definition)
    }

    fn current_function_type(&self) -> Option<FunctionType<'db>> {
        self.function_type(self.current_function_definition()?)
    }

    fn function_decorator_types<'a>(
        &'a self,
        function: &'a ast::StmtFunctionDef,
    ) -> impl Iterator<Item = Type<'db>> + 'a {
        let definition = self.index.expect_single_definition(function);

        let definition_types = infer_definition_types(self.db(), definition);

        function
            .decorator_list
            .iter()
            .map(move |decorator| definition_types.expression_type(&decorator.expression))
    }

    /// Returns `true` if the current scope is the function body scope of a function overload (that
    /// is, the stub declaration decorated with `@overload`, not the implementation), or an
    /// abstract method (decorated with `@abstractmethod`.)
    fn in_function_overload_or_abstractmethod(&self) -> bool {
        let Some(function) = self.current_function_definition() else {
            return false;
        };

        self.function_decorator_types(function)
            .any(|decorator_type| {
                match decorator_type {
                    Type::FunctionLiteral(function) => matches!(
                        function.known(self.db()),
                        Some(KnownFunction::Overload | KnownFunction::AbstractMethod)
                    ),
                    Type::Never => {
                        // In unreachable code, we infer `Never` for decorators like `typing.overload`.
                        // Return `true` here to avoid false positive
                        // `invalid-implicit-return-in-function-with-stub-body` lints for
                        // `@overload`ed functions without a body in unreachable code.
                        true
                    }
                    Type::Divergent(_) => true,
                    _ => false,
                }
            })
    }

    /// Infer the body of a module, class, or function scope.
    ///
    /// As a memory optimization, store `LiteralString` for a leading docstring instead of
    /// interning its exact contents. Type inference does not currently use the docstring's type;
    /// if it needs the exact type in the future, infer the docstring normally instead.
    fn infer_scope_body(&mut self, suite: &[ast::Stmt]) {
        if let Some((ast::Stmt::Expr(statement), body)) = suite.split_first()
            && statement.value.is_string_literal_expr()
        {
            self.store_expression_type(&statement.value, Type::literal_string());
            self.infer_body(body);
        } else {
            self.infer_body(suite);
        }
    }

    fn infer_body(&mut self, suite: &[ast::Stmt]) {
        for statement in suite {
            self.infer_maybe_standalone_statement(statement);

            if let ast::Stmt::Expr(ast::StmtExpr {
                range: _,
                node_index: _,
                value,
            }) = statement
            {
                self.check_unused_awaitable(value);
            }
        }

        self.check_suite_for_redundant_conditions(suite);
    }

    fn infer_statement(&mut self, statement: &ast::Stmt) {
        match statement {
            ast::Stmt::FunctionDef(function) => self.infer_function_definition_statement(function),
            ast::Stmt::ClassDef(class) => self.infer_class_definition_statement(class),
            ast::Stmt::Expr(ast::StmtExpr {
                range: _,
                node_index: _,
                value,
            }) => {
                // If this is a call expression, we would have added an `IsNonTerminalCall`
                // constraint, meaning this will be a standalone expression.
                self.infer_maybe_standalone_expression(value, TypeContext::default());
            }
            ast::Stmt::If(if_statement) => self.infer_if_statement(if_statement),
            ast::Stmt::Try(try_statement) => self.infer_try_statement(try_statement),
            ast::Stmt::With(with_statement) => self.infer_with_statement(with_statement),
            ast::Stmt::Match(match_statement) => self.infer_match_statement(match_statement),
            ast::Stmt::Assign(assign) => self.infer_assignment_statement(assign),
            ast::Stmt::AnnAssign(assign) => self.infer_annotated_assignment_statement(assign),
            ast::Stmt::AugAssign(aug_assign) => {
                self.infer_augmented_assignment_statement(aug_assign);
            }
            ast::Stmt::TypeAlias(type_statement) => self.infer_type_alias_statement(type_statement),
            ast::Stmt::For(for_statement) => self.infer_for_statement(for_statement),
            ast::Stmt::While(while_statement) => self.infer_while_statement(while_statement),
            ast::Stmt::Import(import) => self.infer_import_statement(import),
            ast::Stmt::ImportFrom(import) => self.infer_import_from_statement(import),
            ast::Stmt::Assert(assert_statement) => self.infer_assert_statement(assert_statement),
            ast::Stmt::Raise(raise) => self.infer_raise_statement(raise),
            ast::Stmt::Return(ret) => self.infer_return_statement(ret),
            ast::Stmt::Delete(delete) => self.infer_delete_statement(delete),
            ast::Stmt::Global(global) => self.infer_global_statement(global),
            ast::Stmt::Nonlocal(_)
            | ast::Stmt::Break(_)
            | ast::Stmt::Continue(_)
            | ast::Stmt::Pass(_)
            | ast::Stmt::IpyEscapeCommand(_) => {
                // No-op
            }
        }
    }

    fn infer_definition(&mut self, node: impl Into<DefinitionNodeKey> + std::fmt::Debug + Copy) {
        let definition = self.index.expect_single_definition(node);
        let result = infer_definition_types(self.db(), definition);
        self.extend_definition(definition, result);
    }

    fn infer_type_alias_definition(
        &mut self,
        type_alias: &ast::StmtTypeAlias,
        definition: Definition<'db>,
    ) {
        let alias_name = &type_alias.name.as_name_expr().unwrap().id;

        // Check that no type parameter with a default follows a TypeVarTuple
        // in the type alias's PEP 695 type parameter list.
        if let Some(type_params) = type_alias.type_params.as_deref() {
            post_inference::type_param_validation::check_single_typevar_tuple_pep695(
                &self.context,
                type_params,
                post_inference::type_param_validation::TypeParameterOwner::TypeAlias(alias_name),
            );
            post_inference::type_param_validation::check_no_default_after_typevar_tuple_pep695(
                &self.context,
                type_params,
            );
        }

        let type_alias_ty =
            Type::KnownInstance(KnownInstanceType::TypeAliasType(TypeAliasType::PEP695(
                PEP695TypeAliasType::new(self.db(), alias_name, definition, None, None),
            )));

        self.store_expression_type(&type_alias.name, type_alias_ty);

        self.add_declaration_with_binding(
            type_alias.into(),
            definition,
            &DeclaredAndInferredType::are_the_same_type(type_alias_ty),
        );
    }

    fn infer_if_statement(&mut self, if_statement: &ast::StmtIf) {
        let db = self.db();
        let env = self.program_environment();
        let ast::StmtIf {
            range: _,
            node_index: _,
            test,
            body,
            elif_else_clauses,
        } = if_statement;

        let test_ty = self.infer_standalone_expression(test, TypeContext::default());

        if let Err(err) = test_ty.try_bool(db, env) {
            err.report_diagnostic(&self.context, &**test);
        }

        self.infer_body(body);

        for clause in elif_else_clauses {
            let ast::ElifElseClause {
                range: _,
                node_index: _,
                test,
                body,
            } = clause;

            if let Some(test) = &test {
                let test_ty = self.infer_standalone_expression(test, TypeContext::default());

                if let Err(err) = test_ty.try_bool(db, env) {
                    err.report_diagnostic(&self.context, test);
                }
            }

            self.infer_body(body);
        }
    }

    fn infer_try_statement(&mut self, try_statement: &ast::StmtTry) {
        let ast::StmtTry {
            range: _,
            node_index: _,
            body,
            handlers,
            orelse,
            finalbody,
            is_star: _,
        } = try_statement;

        self.infer_body(body);

        for handler in handlers {
            let ast::ExceptHandler::ExceptHandler(handler) = handler;
            let ast::ExceptHandlerExceptHandler {
                type_: handled_exceptions,
                name: symbol_name,
                body,
                range: _,
                node_index: _,
            } = handler;

            // If `symbol_name` is `Some()` and `handled_exceptions` is `None`,
            // it's invalid syntax (something like `except as e:`).
            // However, it's obvious that the user *wanted* `e` to be bound here,
            // so we'll have created a definition in the semantic-index stage anyway.
            if symbol_name.is_some() {
                self.infer_definition(handler);
            } else {
                self.infer_exception(handled_exceptions.as_deref(), try_statement.is_star);
            }

            self.infer_body(body);
        }

        self.infer_body(orelse);
        self.infer_body(finalbody);
    }

    fn infer_with_statement(&mut self, with_statement: &ast::StmtWith) {
        let db = self.db();
        let ast::StmtWith {
            range: _,
            node_index: _,
            is_async,
            items,
            body,
        } = with_statement;
        for item in items {
            let target = item.optional_vars.as_deref();
            if let Some(target) = target {
                self.infer_target(target, &item.context_expr, &|builder, tcx| {
                    // TODO: `infer_with_statement_definition` reports a diagnostic if `ctx_manager_ty` isn't a context manager
                    //  but only if the target is a name. We should report a diagnostic here if the target isn't a name:
                    //  `with not_context_manager as a.x: ...
                    builder
                        .infer_standalone_expression(&item.context_expr, tcx)
                        .enter(db, builder.program_environment())
                });
            } else {
                // Call into the context expression inference to validate that it evaluates
                // to a valid context manager.
                let context_expression_ty = self
                    .infer_maybe_standalone_expression(&item.context_expr, TypeContext::default());
                self.infer_context_expression(&item.context_expr, context_expression_ty, *is_async);
                self.infer_optional_expression(target, TypeContext::default());
            }
        }

        self.infer_body(body);
    }

    fn infer_with_item_definition(
        &mut self,
        with_item: &WithItemDefinitionKind<'db>,
        definition: Definition<'db>,
    ) {
        let context_expr = with_item.context_expr(self.module());
        let target = with_item.target(self.module());

        let target_ty = match with_item.target_kind() {
            TargetKind::Sequence(unpack_position, unpack) => {
                let unpacked = infer_unpack_types(self.db(), unpack);
                if unpack_position == UnpackPosition::First {
                    self.context.extend(unpacked.context_result());
                }
                unpacked.expression_type(target)
            }
            TargetKind::Single => {
                let context_expr_ty =
                    self.infer_standalone_expression(context_expr, TypeContext::default());
                self.infer_context_expression(context_expr, context_expr_ty, with_item.is_async())
            }
        };

        self.store_expression_type(target, target_ty);
        self.add_binding(target.into(), definition)
            .insert(self, target_ty);
    }

    /// Infers the type of a context expression (`with expr`) and returns the target's type
    ///
    /// Returns [`Type::unknown`] if the context expression doesn't implement the context manager protocol.
    ///
    /// ## Terminology
    /// See [PEP343](https://peps.python.org/pep-0343/#standard-terminology).
    fn infer_context_expression(
        &mut self,
        context_expression: &ast::Expr,
        context_expression_type: Type<'db>,
        is_async: bool,
    ) -> Type<'db> {
        let db = self.db();
        let eval_mode = if is_async {
            EvaluationMode::Async
        } else {
            EvaluationMode::Sync
        };

        let env = self.program_environment();
        context_expression_type
            .try_enter_with_mode(db, env, eval_mode)
            .unwrap_or_else(|err| {
                err.report_diagnostic(
                    &self.context,
                    context_expression_type,
                    context_expression.into(),
                );
                err.fallback_enter_type(db, env)
            })
    }

    fn infer_exception(&mut self, node: Option<&ast::Expr>, is_star: bool) -> Type<'db> {
        let db = self.db();
        // If there is no handled exception, it's invalid syntax;
        // a diagnostic will have already been emitted
        let node_ty = node.map_or(Type::unknown(), |ty| {
            self.infer_expression(ty, TypeContext::default())
        });
        let env = self.program_environment();
        let type_base_exception = KnownClass::BaseException.to_subclass_of(db, env);

        // If it's an `except*` handler, this won't actually be the type of the bound symbol;
        // it will actually be the type of the generic parameters to `BaseExceptionGroup` or `ExceptionGroup`.
        let symbol_ty = if let Some(tuple_spec) = node_ty.tuple_instance_spec(db, env) {
            let mut builder = UnionBuilder::new(db, env);
            let mut invalid_elements = vec![];

            for (index, element) in tuple_spec.iter_element_types(self.db()).enumerate() {
                builder.add_in_place(if element.is_assignable_to(db, env, type_base_exception) {
                    element.to_instance_approximation(db, env).expect(
                        "`Type::to_instance()` should always return `Some()` \
                                if called on a type assignable to `type[BaseException]`",
                    )
                } else {
                    invalid_elements.push((index, element));
                    Type::unknown()
                });
            }

            if !invalid_elements.is_empty()
                && let Some(node) = node
            {
                if let ast::Expr::Tuple(tuple) = node
                    && let Some(tuple_length) = tuple_spec.len().into_fixed_length()
                    && let Some(elements) = fixed_sequence_elements(node, tuple_length)
                {
                    let invalid_elements = invalid_elements
                        .iter()
                        .map(|(index, ty)| (&elements[*index], *ty));

                    report_invalid_exception_tuple_caught(
                        &self.context,
                        tuple,
                        node_ty,
                        invalid_elements,
                    );
                } else {
                    report_invalid_exception_caught(&self.context, node, node_ty);
                }
            }

            builder.build()
        } else if let Some(symbol_ty) =
            self.exception_handler_symbol_ty_from_valid_ty(node_ty, type_base_exception)
        {
            symbol_ty
        } else if node_ty.is_assignable_to(
            db,
            env,
            UnionType::from_two_elements(
                db,
                env,
                type_base_exception,
                Type::homogeneous_tuple(db, env, type_base_exception),
            ),
        ) {
            // TODO: Handle valid handler expressions that are opaque to the structural helper
            // above, for example a type variable bounded by the full class-or-tuple union.
            KnownClass::BaseException.to_instance(db, env)
        } else {
            if let Some(node) = node {
                report_invalid_exception_caught(&self.context, node, node_ty);
            }
            Type::unknown()
        };

        if is_star {
            let class =
                if symbol_ty.is_subtype_of(db, env, KnownClass::Exception.to_instance(db, env)) {
                    KnownClass::ExceptionGroup
                } else {
                    KnownClass::BaseExceptionGroup
                };
            class.to_specialized_instance(db, env, &[symbol_ty])
        } else {
            symbol_ty
        }
    }

    fn exception_handler_symbol_ty_from_valid_ty(
        &self,
        ty: Type<'db>,
        type_base_exception: Type<'db>,
    ) -> Option<Type<'db>> {
        let db = self.db();
        let env = self.program_environment();

        let infer_from_tuple = |tuple_spec: &TupleSpec<'db>| {
            UnionType::try_from_elements(
                db,
                env,
                tuple_spec.iter_element_types(db).map(|element| {
                    if element.is_assignable_to(db, env, type_base_exception) {
                        element.to_instance_approximation(db, env)
                    } else {
                        None
                    }
                }),
            )
        };

        let ty = ty.resolve_type_alias(db);

        if let Some(tuple_spec) = ty.tuple_instance_spec(db, env) {
            infer_from_tuple(&tuple_spec)
        } else if ty.is_assignable_to(db, env, type_base_exception) {
            // `except ValueError as e:`
            Some(ty.to_instance_approximation(db, env).expect(
                "`Type::to_instance()` should always return `Some()` \
                    if called on a type assignable to `type[BaseException]`",
            ))
        } else if let Type::Union(union) = ty
            && let Some(caught) = union.try_map(db, env, |element| {
                self.exception_handler_symbol_ty_from_valid_ty(*element, type_base_exception)
            })
        {
            Some(caught)
        } else if ty.is_assignable_to(
            db,
            env,
            Type::homogeneous_tuple(db, env, type_base_exception),
        ) {
            // A tuple can retain its element types in a positive intersection member after
            // narrowing, for example `tuple[type[ValueError], ...] & ~AlwaysFalsy`.
            let caught = ty.as_intersection().and_then(|intersection| {
                intersection.bounded_filter_map_positive(db, env, |member| {
                    infer_from_tuple(member.tuple_instance_spec(db, env)?.as_ref())
                })
            });
            Some(caught.unwrap_or_else(|| KnownClass::BaseException.to_instance(db, env)))
        } else {
            None
        }
    }

    fn infer_except_handler_definition(
        &mut self,
        except_handler_definition: &ExceptHandlerDefinitionKind,
        definition: Definition<'db>,
    ) {
        let symbol_ty = self.infer_exception(
            except_handler_definition.handled_exceptions(self.module()),
            except_handler_definition.is_star(),
        );

        self.add_binding(
            except_handler_definition.node(self.module()).into(),
            definition,
        )
        .insert(self, symbol_ty);
    }

    /// Infer the type for a loop header definition.
    ///
    /// The loop header sees all the bindings that originate in the loop and are visible at a
    /// loop-back edge (either the end of the loop body or a `continue` statement). See `struct
    /// LoopHeader` in the semantic index for more on how all this fits together.
    fn infer_loop_header_definition(
        &mut self,
        loop_header_kind: &LoopHeaderDefinitionKind,
        definition: Definition<'db>,
    ) {
        // This cutoff was chosen by benchmarking real isort to keep loop analysis
        // overhead minimal while preserving diagnostics.
        const MAX_EXACT_LOOP_HEADER_REACHABILITY_NODES: usize = 4096;
        let db = self.db();

        let loop_header = loop_header_reachability(self.db(), definition);
        let use_def = self.index.use_def_map(db, self.scope().file_scope_id(db));

        // Loop-header types are an approximation point for loop fixpoint analysis. Inferring the
        // exact union of every visible loop-back binding can recursively force inference of large
        // boolean expressions and explode on real-world loops.
        if use_def.reachability_constraints().used_interiors().len()
            > MAX_EXACT_LOOP_HEADER_REACHABILITY_NODES
        {
            self.bindings.insert(definition, Type::unknown());
            return;
        }

        let place = loop_header_kind.place();
        let env = self.program_environment();
        let mut union = UnionBuilder::new(db, env).or_recursively_defined(RecursivelyDefined::Yes);

        for reachable_binding in &loop_header.reachable_bindings {
            let binding_ty = binding_type(db, reachable_binding.definition);
            let narrowed_ty = use_def
                .narrowing_evaluator(reachable_binding.narrowing_constraint)
                .narrow(db, env, binding_ty, place);

            union.add_in_place(narrowed_ty);
        }

        self.bindings.insert(definition, union.build());
    }

    fn infer_nested_bindings_definition(
        &mut self,
        nested_bindings_kind: &NestedBindingsDefinitionKind,
        definition: Definition<'db>,
    ) {
        const MAX_EXACT_NESTED_BINDING_REACHABILITY_NODES: usize = 4096;

        let db = self.db();
        let scope_id = definition.file_scope(db);
        let mut binding_sources = nested_bindings_kind
            .visible_binding_sources(db, self.index, scope_id)
            .peekable();
        if binding_sources.peek().is_some()
            && self
                .index
                .use_def_map(db, scope_id)
                .reachability_constraints()
                .used_interiors()
                .len()
                > MAX_EXACT_NESTED_BINDING_REACHABILITY_NODES
        {
            // As with loop header definitions above, use a reachability cutoff to avoid excessive
            // perf costs in complicated projects like `isort`.
            self.bindings.insert(definition, Type::unknown());
            return;
        }

        let recursively_defined = match nested_bindings_kind.execution {
            NestedBindingExecution::Lazy => RecursivelyDefined::Yes,
            NestedBindingExecution::Eager => RecursivelyDefined::No,
        };
        let env = self.program_environment();
        let mut union = UnionBuilder::new(db, env).or_recursively_defined(recursively_defined);
        for bindings in binding_sources {
            if nested_bindings_kind.execution == NestedBindingExecution::Eager {
                // A comprehension can execute repeatedly, so a source that is unreachable in the
                // first modeled iteration may become reachable in a later one. Preserve each
                // source's narrowed type and let the proxy's outer use-def state track boundness.
                for binding in bindings {
                    let DefinitionState::Defined(source) = binding.binding else {
                        continue;
                    };
                    let ty = binding_type(db, source);
                    union.add_in_place(binding.narrowing_constraint.narrow(
                        db,
                        env,
                        ty,
                        source.place(db),
                    ));
                }
                continue;
            }

            let Some(ty) = place_from_bindings_with_reachability_cache(
                db,
                env,
                bindings,
                self.reachability_cache(),
            )
            .place
            .raw_type() else {
                continue;
            };
            union.add_in_place(ty);
        }
        let ty = union.build();
        let ty = match nested_bindings_kind.execution {
            NestedBindingExecution::Lazy => ty,
            NestedBindingExecution::Eager => ty.promote(db, env),
        };
        self.bindings.insert(definition, ty);
    }

    fn infer_match_statement(&mut self, match_statement: &ast::StmtMatch) {
        let db = self.db();
        let ast::StmtMatch {
            range: _,
            node_index: _,
            subject,
            cases,
        } = match_statement;

        self.infer_standalone_expression(subject, TypeContext::default());

        for case in cases {
            let ast::MatchCase {
                range: _,
                node_index: _,
                body,
                pattern,
                guard,
            } = case;
            self.infer_match_pattern(pattern);

            if let Some(guard) = guard.as_deref() {
                let guard_ty = self.infer_standalone_expression(guard, TypeContext::default());

                if let Err(err) = guard_ty.try_bool(db, self.program_environment()) {
                    err.report_diagnostic(&self.context, guard);
                }
            }

            self.infer_body(body);
        }
    }

    fn infer_match_pattern_definition(
        &mut self,
        pattern: &'ast ast::Pattern,
        predicate: PatternPredicate<'db>,
        definition: Definition<'db>,
    ) {
        let ty =
            pattern_success_types(self.db(), predicate).binding_type(definition.place(self.db()));
        self.add_binding(pattern.into(), definition)
            .insert(self, ty);
    }

    fn validate_class_pattern(&mut self, pattern: &ast::PatternMatchClass, cls_ty: Type<'db>) {
        let db = self.db();
        let env = self.program_environment();
        if let Type::SpecialForm(SpecialFormType::CollectionsAbcCallable) = cls_ty {
            if let Some(first_excess_pattern) = pattern.arguments.patterns.first() {
                report_too_many_positional_patterns_for_class_pattern(
                    &self.context,
                    first_excess_pattern,
                    0,
                    pattern.arguments.patterns.len(),
                    "collections.abc.Callable",
                );
            }
            return;
        }

        if let Type::ClassLiteral(class) = cls_ty {
            if class.is_typed_dict(self.db()) {
                report_match_pattern_against_typed_dict(&self.context, &*pattern.cls, class);
                return;
            }
            if let Some(protocol_class) = class.into_protocol_class(self.db())
                && !protocol_class.is_runtime_checkable(self.db())
            {
                report_match_pattern_against_non_runtime_checkable_protocol(
                    &self.context,
                    &*pattern.cls,
                    protocol_class,
                );
                return;
            }

            let positional_patterns = &pattern.arguments.patterns;
            if let [first_positional_pattern, ..] = positional_patterns.as_slice()
                && let Some(result) = class_pattern_positional_result(db, env, class)
            {
                match result {
                    ClassPatternPositionalResult::Limit(limit) => {
                        if let Some(first_excess_pattern) = positional_patterns.get(limit) {
                            report_too_many_positional_patterns_for_class_pattern(
                                &self.context,
                                first_excess_pattern,
                                limit,
                                positional_patterns.len(),
                                cls_ty.display(db, env),
                            );
                        }
                    }
                    ClassPatternPositionalResult::InvalidType(match_args_ty) => {
                        report_invalid_match_args_type(
                            &self.context,
                            first_positional_pattern,
                            match_args_ty,
                            cls_ty,
                        );
                    }
                }
            }
        } else if !cls_ty.is_assignable_to(db, env, KnownClass::Type.to_instance(db, env)) {
            report_invalid_class_match_pattern(&self.context, &*pattern.cls, cls_ty);
        }
    }

    fn infer_match_pattern(&mut self, pattern: &ast::Pattern) {
        // We need to create a standalone expression for each arm of a match statement, since they
        // can introduce constraints on the match subject. (Or more accurately, for the match arm's
        // pattern, since its the pattern that introduces any constraints, not the body.) Ideally,
        // that standalone expression would wrap the match arm's pattern as a whole. But a
        // standalone expression can currently only wrap an ast::Expr, which patterns are not. So,
        // we need to choose an Expr that can “stand in” for the pattern, which we can wrap in a
        // standalone expression.
        //
        // The structural pattern is stored separately on `PatternPredicate`, so analyses that need
        // the complete pattern can inspect its arguments without making them standalone
        // expressions.
        //
        // This function is only called for the top-level pattern of a match arm, and is
        // responsible for inferring the standalone expression for each supported pattern type. It
        // then hands off to `infer_nested_match_pattern` for any subexpressions and subpatterns,
        // where we do NOT have any additional standalone expressions to infer through.
        //
        match pattern {
            ast::Pattern::MatchValue(match_value) => {
                self.infer_standalone_expression(&match_value.value, TypeContext::default());
            }
            ast::Pattern::MatchClass(match_class) => {
                let ast::PatternMatchClass {
                    range: _,
                    node_index: _,
                    cls,
                    arguments,
                } = match_class;
                for pattern in &arguments.patterns {
                    self.infer_nested_match_pattern(pattern);
                }
                for keyword in &arguments.keywords {
                    self.infer_nested_match_pattern(&keyword.pattern);
                }
                let cls_ty = self.infer_standalone_expression(cls, TypeContext::default());
                self.validate_class_pattern(match_class, cls_ty);
            }
            ast::Pattern::MatchOr(match_or) => {
                for pattern in &match_or.patterns {
                    self.infer_match_pattern(pattern);
                }
            }
            _ => {
                self.infer_nested_match_pattern(pattern);
            }
        }
    }

    fn infer_nested_match_pattern(&mut self, pattern: &ast::Pattern) {
        match pattern {
            ast::Pattern::MatchValue(match_value) => {
                self.infer_maybe_standalone_expression(&match_value.value, TypeContext::default());
            }
            ast::Pattern::MatchSequence(match_sequence) => {
                for pattern in &match_sequence.patterns {
                    self.infer_nested_match_pattern(pattern);
                }
            }
            ast::Pattern::MatchMapping(match_mapping) => {
                let ast::PatternMatchMapping {
                    range: _,
                    node_index: _,
                    keys,
                    patterns,
                    rest,
                } = match_mapping;
                for key in keys {
                    self.infer_maybe_standalone_expression(key, TypeContext::default());
                }
                for pattern in patterns {
                    self.infer_nested_match_pattern(pattern);
                }
                if let Some(rest) = rest {
                    self.infer_definition(rest);
                }
            }
            ast::Pattern::MatchClass(match_class) => {
                let ast::PatternMatchClass {
                    range: _,
                    node_index: _,
                    cls,
                    arguments,
                } = match_class;
                for pattern in &arguments.patterns {
                    self.infer_nested_match_pattern(pattern);
                }
                for keyword in &arguments.keywords {
                    self.infer_nested_match_pattern(&keyword.pattern);
                }
                let cls_ty = self.infer_maybe_standalone_expression(cls, TypeContext::default());
                self.validate_class_pattern(match_class, cls_ty);
            }
            ast::Pattern::MatchAs(match_as) => {
                if let Some(pattern) = &match_as.pattern {
                    self.infer_nested_match_pattern(pattern);
                }
                if let Some(name) = &match_as.name {
                    self.infer_definition(name);
                }
            }
            ast::Pattern::MatchOr(match_or) => {
                for pattern in &match_or.patterns {
                    self.infer_nested_match_pattern(pattern);
                }
            }
            ast::Pattern::MatchStar(match_star) => {
                if let Some(name) = &match_star.name {
                    self.infer_definition(name);
                }
            }
            ast::Pattern::MatchSingleton(_) => {}
        }
    }

    fn infer_assignment_statement(&mut self, assignment: &ast::StmtAssign) {
        let ast::StmtAssign {
            range: _,
            node_index: _,
            targets,
            value,
        } = assignment;

        if let [ast::Expr::Name(name)] = targets.as_slice() {
            self.infer_definition(name);
            return;
        }

        let shared_value = self.index.expression(value.as_ref());

        if self.region.collects_bindings() {
            // The statement owns every binding created while evaluating its shared value,
            // including assignment expressions in lambda defaults.
            let inference = infer_expression_types(self.db(), shared_value, TypeContext::default());
            if let Some(extra) = &inference.extra {
                self.bindings.extend(extra.bindings.iter().copied());
            }
        }

        for target in targets {
            if let Some(unpack) = self.index.try_unpack(target) {
                let inference =
                    infer_expression_types(self.db(), shared_value, TypeContext::default());
                self.extend_expression_without_bindings(inference);

                let unpacked = infer_unpack_types(self.db(), unpack);
                self.context.extend(unpacked.context_result());
                self.infer_unpacked_assignment_target(target, value, unpacked);
            } else {
                self.infer_target(target, value, &|builder, tcx| {
                    let inference = infer_expression_types(builder.db(), shared_value, tcx);
                    builder.extend_expression_without_bindings(inference);
                    inference.expression_type(value.as_ref())
                });
            }
        }
    }

    fn infer_unpacked_assignment_target(
        &mut self,
        target: &ast::Expr,
        value: &ast::Expr,
        unpacked: &UnpackResult<'db>,
    ) {
        match target {
            ast::Expr::Starred(ast::ExprStarred { value: target, .. }) => {
                self.infer_unpacked_assignment_target(target, value, unpacked);
            }
            ast::Expr::List(ast::ExprList { elts, .. })
            | ast::Expr::Tuple(ast::ExprTuple { elts, .. }) => {
                for target in elts {
                    self.infer_unpacked_assignment_target(target, value, unpacked);
                }
            }
            _ => {
                let assigned_ty = unpacked.expression_type(target);
                self.infer_target_impl(target, value, Some(&|_, _| assigned_ty));
            }
        }
    }

    /// Infer the (definition) types involved in a `target` expression.
    ///
    /// This is used for assignment statements, for statements, etc. with a single or multiple
    /// targets (unpacking). If `target` is an attribute expression, we check that the assignment
    /// is valid. For 'target's that are definitions, this check happens elsewhere.
    ///
    /// The `infer_value_expr` function is used to infer the type of the `value` expression which
    /// are not `Name` expressions. The returned type is the one that is eventually assigned to the
    /// `target`.
    fn infer_target(
        &mut self,
        target: &ast::Expr,
        value: &ast::Expr,
        infer_value_expr: &dyn Fn(&mut Self, TypeContext<'db>) -> Type<'db>,
    ) {
        match target {
            ast::Expr::Name(_) => {
                self.infer_target_impl(target, value, None);
            }

            _ => self.infer_target_impl(target, value, Some(&infer_value_expr)),
        }
    }

    /// Returns `true` if `property_ty` is a property whose deleter returns `Never`/`NoReturn`
    /// when called for deletion on `object_ty`.
    fn property_deleter_returns_never(&self, property_ty: Type<'db>, object_ty: Type<'db>) -> bool {
        let env = self.program_environment();
        let db = self.db();
        property_ty.as_property_instance().is_some_and(|property| {
            property.deleter(db).is_some_and(|deleter| {
                match deleter.try_call(db, env, &CallArguments::positional([object_ty])) {
                    Ok(result) => result.return_type(db, env).is_never(),
                    Err(err) => err.return_type(db, env).is_never(),
                }
            })
        })
    }

    fn validate_attribute_deletion(
        &mut self,
        target: &ast::ExprAttribute,
        object_ty: Type<'db>,
        attribute: &str,
        emit_diagnostics: bool,
    ) -> bool {
        let env = self.program_environment();
        let db = self.db();

        match object_ty {
            Type::Recursive(recursive) => recursive.unfold(db, env).is_unchanged_or(|unfolded| {
                self.validate_attribute_deletion(target, unfolded, attribute, emit_diagnostics)
            }),
            Type::RecursiveVar(_) => {
                unreachable!("semantic operation on an unbound recursive variable")
            }
            Type::Union(union) => {
                for element_ty in union.elements(db) {
                    if !self.validate_attribute_deletion(
                        target,
                        *element_ty,
                        attribute,
                        emit_diagnostics,
                    ) {
                        return false;
                    }
                }
                true
            }

            Type::Intersection(intersection) => {
                let positive = intersection.positive(db);
                if positive.iter().any(|element_ty| {
                    self.validate_attribute_deletion(target, *element_ty, attribute, false)
                }) {
                    !self.validate_final_attribute_deletion(
                        target,
                        object_ty,
                        attribute,
                        emit_diagnostics,
                    )
                } else {
                    if emit_diagnostics && let Some(element_ty) = positive.first() {
                        self.validate_attribute_deletion(target, *element_ty, attribute, true);
                    }
                    false
                }
            }

            Type::EnumComplement(complement) => self.validate_attribute_deletion(
                target,
                complement.remaining_literal_union(db, env),
                attribute,
                emit_diagnostics,
            ),

            // Type aliases need their own arm so aliased unions and intersections reuse the
            // specialized handling above. `NewType` instances don't: dunder lookup and attribute
            // fallback already delegate through the concrete base type when needed.
            Type::TypeAlias(alias) => self.validate_attribute_deletion(
                target,
                alias.value_type(db),
                attribute,
                emit_diagnostics,
            ),

            Type::TypeVar(typevar) => {
                // Other possible receivers can expose the same name through a descriptor or
                // dynamic type. Check each receiver using its own deletion contract.
                match typevar.require_bound_or_constraints(db, env) {
                    TypeVarBoundOrConstraints::UpperBound(bound) => {
                        self.validate_attribute_deletion(target, bound, attribute, emit_diagnostics)
                    }
                    TypeVarBoundOrConstraints::Constraints(constraints) => {
                        constraints.elements(db).iter().all(|element_ty| {
                            self.validate_attribute_deletion(
                                target,
                                *element_ty,
                                attribute,
                                emit_diagnostics,
                            )
                        })
                    }
                }
            }

            Type::NominalInstance(..)
            | Type::ProtocolInstance(_)
            | Type::LiteralValue(..)
            | Type::SpecialForm(..)
            | Type::ClassLiteral(..)
            | Type::GenericAlias(..)
            | Type::SubclassOf(..)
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
                let members = assignment_attribute_members(db, env, object_ty, attribute);
                let read_only_receiver_member = members
                    .as_ref()
                    .and_then(AssignmentAttributeMembers::receiver_member)
                    .is_some_and(PlaceAndQualifiers::is_read_only);
                let type_member = members.and_then(AssignmentAttributeMembers::type_member);
                if read_only_receiver_member
                    || type_member.is_some_and(|member| {
                        member.qualifiers.contains(TypeQualifiers::NESTED_CLASS)
                            && !member
                                .ignore_possibly_undefined()
                                .is_some_and(|ty| ty.is_data_descriptor(db, env))
                            && nested_class_instance_override(db, env, object_ty, attribute, None)
                                .is_none()
                    })
                {
                    if emit_diagnostics
                        && let Some(builder) = self.context.report_lint(&INVALID_ASSIGNMENT, target)
                    {
                        builder.into_diagnostic(format_args!(
                            "Cannot delete read-only attribute `{attribute}` on type `{}`",
                            object_ty.display(db, env),
                        ));
                    }
                    return false;
                }
                let frozen_dataclass_dispatch = object_ty
                    .nominal_class(db, env)
                    .and_then(|class| class.static_class_literal(db))
                    .and_then(|(class, specialization)| {
                        class.inherited_frozen_dataclass_dispatch(
                            db,
                            specialization,
                            "__delattr__",
                            attribute,
                        )
                    });

                let delattr_receiver = frozen_dataclass_dispatch
                    .map_or(object_ty, |dispatch| dispatch.receiver(db, env, object_ty));

                let mut delattr_arguments =
                    CallArguments::positional([Type::string_literal(db, attribute)]);
                let delattr_dunder_call_result = if matches!(delattr_receiver, Type::BoundSuper(_))
                {
                    match delattr_receiver
                        .member_lookup_with_policy(
                            db,
                            env,
                            "__delattr__",
                            MemberLookupPolicy::MRO_NO_OBJECT_FALLBACK,
                        )
                        .place
                    {
                        Place::Defined(DefinedPlace {
                            ty: delattr,
                            definedness,
                            provenance,
                            ..
                        }) => match delattr.try_call(db, env, &delattr_arguments) {
                            Ok(bindings) if definedness == Definedness::PossiblyUndefined => {
                                Err(CallDunderError::PossiblyUnbound {
                                    bindings: Box::new(bindings),
                                    unbound_on: None,
                                })
                            }
                            Ok(bindings) => Ok(bindings),
                            Err(CallError(kind, bindings)) => {
                                Err(CallDunderError::CallError(kind, bindings, provenance))
                            }
                        },
                        Place::Undefined => Err(CallDunderError::MethodNotAvailable),
                    }
                } else {
                    delattr_receiver.try_call_dunder_with_policy(
                        db,
                        env,
                        "__delattr__",
                        &mut delattr_arguments,
                        TypeContext::default(),
                        MemberLookupPolicy::MRO_NO_OBJECT_FALLBACK,
                    )
                };

                let returns_never = matches!(
                    frozen_dataclass_dispatch,
                    Some(FrozenDataclassDispatch::FrozenField)
                ) || match &delattr_dunder_call_result {
                    Ok(result) => result.return_type(db, env).is_never(),
                    Err(err) => err.return_type(db, env).is_some_and(|ty| ty.is_never()),
                };
                if returns_never {
                    if emit_diagnostics
                        && let Some(builder) = self.context.report_lint(&INVALID_ASSIGNMENT, target)
                    {
                        builder.into_diagnostic(format_args!(
                            "Cannot delete attribute `{attribute}` on type `{}` \
                             whose `__delattr__` method returns `Never`/`NoReturn`",
                            object_ty.display(db, env),
                        ));
                    }
                    return false;
                }

                match delattr_dunder_call_result {
                    Ok(_) | Err(CallDunderError::PossiblyUnbound { .. })
                        if !matches!(
                            frozen_dataclass_dispatch,
                            Some(FrozenDataclassDispatch::Delegate(_))
                        ) =>
                    {
                        if self.validate_final_attribute_deletion(
                            target,
                            object_ty,
                            attribute,
                            emit_diagnostics,
                        ) {
                            return false;
                        }
                        return true;
                    }
                    Ok(_) | Err(CallDunderError::PossiblyUnbound { .. }) => {}
                    Err(CallDunderError::CallError(kind, _bindings, _)) => {
                        if emit_diagnostics {
                            report_bad_dunder_delattr_call(
                                &self.context,
                                attribute,
                                object_ty,
                                target,
                                kind == CallErrorKind::BindingError,
                            );
                        }
                        return false;
                    }
                    Err(CallDunderError::MethodNotAvailable) => {}
                }

                if self.validate_final_attribute_deletion(
                    target,
                    object_ty,
                    attribute,
                    emit_diagnostics,
                ) {
                    return false;
                }

                if let Some(PlaceAndQualifiers {
                    place:
                        Place::Defined(DefinedPlace {
                            ty: attr_ty,
                            definedness: Definedness::AlwaysDefined,
                            ..
                        }),
                    ..
                }) = type_member
                {
                    let attr_ty = attr_ty.bind_self_typevars(db, env, object_ty);
                    let delete_dunder_call_result = attr_ty.try_call_dunder(
                        db,
                        env,
                        "__delete__",
                        CallArguments::positional([object_ty]),
                        TypeContext::default(),
                    );

                    // `Never` supports arbitrary operations only because there can be no runtime
                    // value to mutate; it is not a concrete descriptor with a terminal deleter.
                    let deleter_returns_never = !attr_ty.is_never()
                        && match &delete_dunder_call_result {
                            Ok(bindings) => bindings.return_type(db, env).is_never(),
                            Err(error) => {
                                error.return_type(db, env).is_some_and(|ty| ty.is_never())
                            }
                        };
                    if deleter_returns_never
                        || self.property_deleter_returns_never(attr_ty, object_ty)
                    {
                        if emit_diagnostics
                            && let Some(builder) =
                                self.context.report_lint(&INVALID_ASSIGNMENT, target)
                        {
                            builder.into_diagnostic(format_args!(
                                "Cannot delete attribute `{attribute}` on type `{}` \
                                 whose `__delete__` method returns `Never`/`NoReturn`",
                                object_ty.display(db, env),
                            ));
                        }
                        return false;
                    }

                    match delete_dunder_call_result {
                        Ok(_) | Err(CallDunderError::PossiblyUnbound { .. }) => return true,
                        Err(CallDunderError::CallError(kind, bindings, _)) => {
                            if emit_diagnostics {
                                let failure = CallError(kind, bindings);
                                report_bad_dunder_delete_call(
                                    &self.context,
                                    &failure,
                                    attribute,
                                    object_ty,
                                    target,
                                );
                            }
                            return false;
                        }
                        Err(CallDunderError::MethodNotAvailable) => {}
                    }
                }

                true
            }

            Type::Dynamic(..)
            | Type::Divergent(_)
            | Type::Never
            | Type::ModuleLiteral(..)
            | Type::BoundSuper(..) => true,
        }
    }

    #[expect(clippy::type_complexity)]
    fn infer_target_impl(
        &mut self,
        target: &ast::Expr,
        value: &ast::Expr,
        infer_assigned_ty: Option<&dyn Fn(&mut Self, TypeContext<'db>) -> Type<'db>>,
    ) {
        let db = self.db();
        match target {
            ast::Expr::Name(name) => {
                if let Some(infer_assigned_ty) = infer_assigned_ty {
                    infer_assigned_ty(self, TypeContext::default());
                }

                self.infer_definition(name);
            }
            ast::Expr::Starred(ast::ExprStarred {
                value: starred_value,
                ..
            }) => {
                self.infer_target_impl(starred_value, value, infer_assigned_ty);
            }
            ast::Expr::List(ast::ExprList { elts, .. })
            | ast::Expr::Tuple(ast::ExprTuple { elts, .. }) => {
                let assigned_ty = infer_assigned_ty.map(|f| f(self, TypeContext::default()));

                if let Some(tuple_spec) = assigned_ty
                    .and_then(|ty| ty.tuple_instance_spec(db, self.program_environment()))
                {
                    let assigned_tys = tuple_spec.iter_element_types(self.db()).collect::<Vec<_>>();

                    for (i, element) in elts.iter().enumerate() {
                        match assigned_tys.get(i).copied() {
                            None => self.infer_target_impl(element, value, None),
                            Some(ty) => self.infer_target_impl(element, value, Some(&|_, _| ty)),
                        }
                    }
                } else {
                    for element in elts {
                        self.infer_target_impl(element, value, None);
                    }
                }
            }
            ast::Expr::Attribute(
                attr_expr @ ast::ExprAttribute {
                    value: object,
                    ctx: ExprContext::Store,
                    attr,
                    ..
                },
            ) => {
                let object_ty = self.infer_expression(object, TypeContext::default());
                self.report_undeclared_protocol_attribute(attr_expr);

                if let Some(infer_assigned_ty) = infer_assigned_ty {
                    let infer_assigned_ty = &mut |builder: &mut Self, tcx| {
                        let assigned_ty = infer_assigned_ty(builder, tcx);
                        builder.store_expression_type(target, assigned_ty);
                        assigned_ty
                    };

                    self.validate_attribute_assignment(
                        attr_expr,
                        value,
                        object_ty,
                        attr.id(),
                        infer_assigned_ty,
                        true,
                    );
                }
            }
            ast::Expr::Subscript(subscript_expr) => {
                if let Some(infer_assigned_ty) = infer_assigned_ty {
                    let object_ty =
                        self.infer_expression(&subscript_expr.value, TypeContext::default());
                    let mut infer_slice_ty = |builder: &mut Self, tcx| {
                        builder.infer_expression(&subscript_expr.slice, tcx)
                    };
                    let infer_assigned_ty = &mut |builder: &mut Self, tcx| {
                        let assigned_ty = infer_assigned_ty(builder, tcx);
                        builder.store_expression_type(target, assigned_ty);
                        assigned_ty
                    };

                    self.validate_subscript_assignment(
                        subscript_expr,
                        value,
                        object_ty,
                        &mut infer_slice_ty,
                        infer_assigned_ty,
                    );
                }
            }

            // TODO: Remove this once we handle all possible assignment targets.
            _ => {
                if let Some(infer_assigned_ty) = infer_assigned_ty {
                    infer_assigned_ty(self, TypeContext::default());
                }

                self.infer_expression(target, TypeContext::default());
            }
        }
    }

    fn infer_assignment_definition(
        &mut self,
        assignment: &AssignmentDefinitionKind<'db>,
        definition: Definition<'db>,
    ) {
        let target = assignment.target(self.module());

        let add = self.add_binding(target.into(), definition);
        let target_ty =
            self.infer_assignment_definition_impl(assignment, definition, add.type_context);
        self.store_expression_type(target, target_ty);
        add.insert(self, target_ty);
    }

    fn stub_placeholder_binding_type(&self, value: &ast::Expr) -> Option<Type<'db>> {
        if self.in_stub() && value.is_ellipsis_literal_expr() {
            Some(Type::unknown())
        } else {
            None
        }
    }

    fn infer_assignment_definition_impl(
        &mut self,
        assignment: &AssignmentDefinitionKind<'db>,
        definition: Definition<'db>,
        tcx: TypeContext<'db>,
    ) -> Type<'db> {
        let value = assignment.value(self.module());
        let target = assignment.target(self.module());

        let mut target_ty = match assignment.unpack() {
            Some(unpack) => {
                // The assignment statement owns unpacking diagnostics so that targets without a
                // name definition are still checked, and each diagnostic is reported only once.
                let unpacked = infer_unpack_types(self.db(), unpack);
                unpacked.expression_type(target)
            }
            None => {
                // This could be an implicit type alias (OptionalList = list[T] | None). Use the definition
                // of `OptionalList` as the binding context while inferring the RHS (`list[T] | None`), in
                // order to bind `T` to `OptionalList`.
                let previous_typevar_binding_context =
                    self.typevar_binding_context.replace(definition);

                let value_ty = if let Some(standalone_expression) = self.index.try_expression(value)
                {
                    let inference = infer_expression_types(self.db(), standalone_expression, tcx);
                    match assignment.owner() {
                        BindingsOwner::Definition => {
                            self.extend_expression(inference);
                        }
                        BindingsOwner::Statement => {
                            self.extend_expression_without_bindings(inference);
                        }
                    }
                    inference.expression_type(value)
                } else if let ast::Expr::Call(call_expr) = value {
                    // If the RHS is not a standalone expression, this is a simple assignment
                    // (single target, no unpackings). That means it's a valid syntactic form
                    // for a legacy TypeVar creation; check for that.
                    let callable_type = self.infer_callee(&call_expr.func);

                    let ty = if let Some(namedtuple_kind) =
                        NamedTupleKind::from_type(self.db(), callable_type)
                    {
                        self.infer_namedtuple_call_expression(
                            call_expr,
                            Some(definition),
                            namedtuple_kind,
                        )
                    } else if let Some(typed_dict_module) =
                        TypingModule::from_typed_dict_type(self.db(), callable_type)
                    {
                        self.infer_typeddict_call_expression(
                            call_expr,
                            Some(definition),
                            typed_dict_module,
                        )
                    } else if let Some(function) = callable_type.as_function_literal()
                        && function.is_known(self.db(), KnownFunction::NewClass)
                    {
                        self.infer_new_class_call(call_expr, Some(definition))
                    } else if let Some(base_class) =
                        enum_call::enum_functional_call_base(self.db(), callable_type)
                        && let Some(ty) =
                            self.infer_enum_call_expression(call_expr, Some(definition), base_class)
                    {
                        ty
                    } else {
                        match callable_type
                            .as_class_literal()
                            .and_then(|cls| cls.known(self.db()))
                        {
                            Some(
                                typevar_class @ (KnownClass::TypeVar
                                | KnownClass::ExtensionsTypeVar),
                            ) => self.infer_legacy_typevar(
                                target,
                                call_expr,
                                definition,
                                typevar_class,
                            ),
                            Some(
                                paramspec_class @ (KnownClass::ParamSpec
                                | KnownClass::ExtensionsParamSpec),
                            ) => self.infer_legacy_paramspec(
                                target,
                                call_expr,
                                definition,
                                paramspec_class,
                            ),
                            Some(
                                typevartuple_class @ (KnownClass::TypeVarTuple
                                | KnownClass::ExtensionsTypeVarTuple),
                            ) => self.infer_legacy_typevartuple(
                                target,
                                call_expr,
                                definition,
                                typevartuple_class,
                            ),
                            Some(KnownClass::NewType) => {
                                self.infer_newtype_expression(target, call_expr, definition)
                            }
                            Some(KnownClass::Type) => {
                                // Try to extract the dynamic class with definition.
                                // This returns `None` if it's not a three-arg call to `type()`,
                                // signalling that we must fall back to normal call inference.
                                self.infer_builtins_type_call(call_expr, Some(definition))
                            }
                            Some(known_class)
                                if let Some(typing_module) =
                                    TypingModule::from_type_alias_class(known_class) =>
                            {
                                self.infer_typealiastype_call(
                                    target,
                                    call_expr,
                                    definition,
                                    typing_module,
                                )
                            }
                            Some(KnownClass::Sentinel) => self
                                .infer_sentinel_expression(target, call_expr, definition)
                                .unwrap_or_else(|| {
                                    self.infer_call_expression_impl(call_expr, callable_type, tcx)
                                }),
                            Some(_) | None => {
                                self.infer_call_expression_impl(call_expr, callable_type, tcx)
                            }
                        }
                    };

                    let ty = if target.as_name_expr().is_some()
                        && self
                            .index
                            .scope(self.scope().file_scope_id(self.db()))
                            .kind()
                            == ScopeKind::Class
                    {
                        self.apply_desugared_decorator(callable_type, call_expr, ty)
                    } else {
                        ty
                    };

                    self.store_expression_type(value, ty);
                    ty
                } else {
                    self.infer_expression(value, tcx)
                };

                self.typevar_binding_context = previous_typevar_binding_context;

                // `TYPE_CHECKING` is a special variable that should only be assigned `False`
                // at runtime, but is always considered `True` in type checking.
                // See mdtest/known_constants.md#user-defined-type_checking for details.
                if target.as_name_expr().map(|name| name.id.as_str()) == Some("TYPE_CHECKING") {
                    if !matches!(
                        value.as_boolean_literal_expr(),
                        Some(ast::ExprBooleanLiteral { value: false, .. })
                    ) {
                        report_invalid_type_checking_constant(&self.context, target.into());
                    }
                    Type::bool_literal(true)
                } else {
                    self.stub_placeholder_binding_type(value)
                        .unwrap_or(value_ty)
                }
            }
        };

        if let Some(special_form) = target.as_name_expr().and_then(|name| {
            let db = self.db();
            let importing_file = ImportingFile::File(
                self.file(),
                self.program_environment().resolver_environment(db),
            );
            SpecialFormType::try_from_file_and_name(db, importing_file, &name.id)
        }) {
            target_ty = Type::SpecialForm(special_form);
        }

        target_ty
    }

    fn infer_newtype_expression(
        &mut self,
        target: &ast::Expr,
        call_expr: &ast::ExprCall,
        definition: Definition<'db>,
    ) -> Type<'db> {
        fn error<'db>(
            context: &InferContext<'db, '_>,
            message: impl std::fmt::Display,
            node: impl Ranged,
        ) -> Type<'db> {
            if let Some(builder) = context.report_lint(&INVALID_NEWTYPE, node) {
                builder.into_diagnostic(message);
            }
            Type::unknown()
        }

        let db = self.db();
        let env = self.program_environment();
        let arguments = &call_expr.arguments;

        if !arguments.keywords.is_empty() {
            return error(
                &self.context,
                "Keyword arguments are not supported in `NewType` creation",
                call_expr,
            );
        }

        if let Some(starred) = arguments.args.iter().find(|arg| arg.is_starred_expr()) {
            return error(
                &self.context,
                "Starred arguments are not supported in `NewType` creation",
                starred,
            );
        }

        if arguments.args.len() != 2 {
            return error(
                &self.context,
                format!(
                    "Wrong number of arguments in `NewType` creation: expected 2, found {}",
                    arguments.args.len()
                ),
                call_expr,
            );
        }

        let name_param_ty = self.infer_expression(&arguments.args[0], TypeContext::default());

        let name = name_param_ty
            .resolve_string_literal(db)
            .map(|name| name.value(db));

        if name.is_none()
            && !name_param_ty.is_assignable_to(db, env, KnownClass::Str.to_instance(db, env))
        {
            return error(
                &self.context,
                "The first argument to `NewType` must be a string",
                call_expr,
            );
        }

        let ast::Expr::Name(ast::ExprName {
            id: target_name, ..
        }) = target
        else {
            return error(
                &self.context,
                "A `NewType` definition must be a simple variable assignment",
                target,
            );
        };

        if name != Some(target_name.as_str()) {
            report_mismatched_type_name(
                &self.context,
                &MISMATCHED_NEWTYPE_NAME,
                &arguments.args[0],
                "NewType",
                target_name,
                name.ok_or(name_param_ty),
                Some(Applicability::Safe),
            );
        }

        // Inference of `tp` must be deferred, to avoid cycles.
        self.deferred.insert(definition);

        Type::KnownInstance(KnownInstanceType::NewType(NewType::new(
            db,
            name.unwrap_or(target_name.as_str()),
            definition,
            None,
        )))
    }

    fn infer_sentinel_expression(
        &mut self,
        target: &ast::Expr,
        call_expr: &ast::ExprCall,
        definition: Definition<'db>,
    ) -> Option<Type<'db>> {
        if !self.sentinel_definition_scope_is_supported() {
            return None;
        }

        let ast::Expr::Name(ast::ExprName {
            id: target_name, ..
        }) = target
        else {
            return None;
        };

        let ast::Arguments {
            args,
            keywords,
            range: _,
            node_index: _,
        } = &call_expr.arguments;

        if args.iter().any(ast::Expr::is_starred_expr) {
            return None;
        }

        let (name_arg, mut repr_arg) = match &**args {
            [name_arg] => (name_arg, None),
            [name_arg, repr_arg] => (name_arg, Some(repr_arg)),
            _ => return None,
        };

        for keyword in keywords {
            let Some(keyword_name) = &keyword.arg else {
                return None;
            };

            if keyword_name.as_str() != "repr" || repr_arg.is_some() {
                return None;
            }

            repr_arg = Some(&keyword.value);
        }

        let ast::Expr::StringLiteral(name_literal) = name_arg else {
            return None;
        };

        if repr_arg.is_some_and(|repr_arg| {
            !matches!(repr_arg, ast::Expr::StringLiteral(_)) && !repr_arg.is_none_literal_expr()
        }) {
            return None;
        }

        let sentinel = Type::KnownInstance(KnownInstanceType::Sentinel(SentinelInstance::new(
            self.db(),
            target_name,
            definition,
        )));
        if !self.context.is_lint_enabled(&MISMATCHED_SENTINEL_NAME) {
            return Some(sentinel);
        }

        let name = name_literal.value.to_str();
        let expected_name = self.expected_sentinel_name(name, target_name);

        if name != expected_name
            && let Some(builder) = self
                .context
                .report_lint(&MISMATCHED_SENTINEL_NAME, name_arg)
        {
            let mut diagnostic = builder.into_diagnostic(format_args!(
                "The name passed to `{}` does not match the variable it is assigned to",
                KnownClass::Sentinel.name(self.program_environment().python_version(self.db())),
            ));
            diagnostic.set_primary_annotation_message(format_args!(
                "Expected \"{expected_name}\", got \"{name}\""
            ));
            add_mismatched_name_fix(
                &self.context,
                &mut diagnostic,
                name_arg,
                &expected_name,
                Applicability::Unsafe,
            );
        }

        Some(sentinel)
    }

    /// Returns the expected name for a sentinel assigned to `target_name`. If the supplied name
    /// contains a dot, prefix `target_name` with the names of all enclosing classes.
    ///
    /// The caller checks [`Self::sentinel_definition_scope_is_supported`], so every scope
    /// between the definition and the module is a class scope.
    fn expected_sentinel_name<'a>(&self, name: &str, target_name: &'a str) -> Cow<'a, str> {
        let scope = self.scope.file_scope_id(self.db());
        if !name.contains('.') || scope.is_global() {
            return Cow::Borrowed(target_name);
        }

        // We expect nesting deeper than `Outer.Middle.Inner.MISSING` to be rare, so keep
        // four components inline (three enclosing classes and the sentinel itself).
        let mut components = SmallVec::<[_; 4]>::new();
        components.push(Cow::Borrowed(target_name));
        components.extend(scope_name_components(self.module(), self.index, scope));
        components.reverse();
        Cow::Owned(components.join("."))
    }

    fn sentinel_definition_scope_is_supported(&self) -> bool {
        let db = self.db();
        let mut scope_id = self.scope.file_scope_id(db);

        loop {
            let scope = self.index.scope(scope_id);
            match scope.node().scope_kind() {
                ScopeKind::Module => return true,
                ScopeKind::Class => {}
                ScopeKind::Function
                | ScopeKind::Lambda
                | ScopeKind::Comprehension
                | ScopeKind::TypeAlias
                | ScopeKind::TypeParams => return false,
            }

            let Some(parent) = scope.parent() else {
                return false;
            };
            scope_id = parent;
        }
    }

    fn infer_assignment_deferred(&mut self, target: &ast::Expr, value: &'ast ast::Expr) {
        let db = self.db();
        let env = self.program_environment();
        // Infer deferred bounds/constraints/defaults of a legacy TypeVar / ParamSpec / NewType,
        // and field types for functional TypedDict.
        let ast::Expr::Call(ast::ExprCall {
            func, arguments, ..
        }) = value
        else {
            return;
        };
        let func_ty = self
            .try_expression_type(func)
            .unwrap_or_else(|| self.infer_expression(func, TypeContext::default()));
        if func_ty == Type::SpecialForm(SpecialFormType::NamedTuple) {
            // Only the `fields` argument is deferred for `NamedTuple`;
            // other arguments are inferred eagerly.
            self.infer_typing_namedtuple_fields(&arguments.args[1]);
            return;
        }
        let known_class = func_ty
            .as_class_literal()
            .and_then(|cls| cls.known(self.db()));
        match (known_class, self.region) {
            (Some(KnownClass::NewType), _) => {
                self.infer_newtype_assignment_deferred(arguments);
                return;
            }
            (
                Some(KnownClass::TypeAliasType | KnownClass::ExtensionsTypeAliasType),
                InferenceRegion::Deferred(definition),
            ) => {
                self.infer_typealiastype_assignment_deferred(definition, target, arguments);
                if !arguments.keywords.is_empty() {
                    let mut call_arguments = self.prepare_call_arguments(arguments);
                    // Leave the types of `name`, `value`, and `type_params` unset because
                    // these parameters have their own validation rules.
                    for (index, argument) in arguments.iter_source_order().enumerate() {
                        if let ArgOrKeyword::Keyword(keyword) = argument
                            && let Some(name) = keyword.arg.as_deref()
                            && !matches!(name, "name" | "value" | "type_params")
                        {
                            call_arguments.insert_type(
                                index,
                                TypeContext::default(),
                                self.expression_type(&keyword.value),
                            );
                        }
                    }
                    if let Err(CallError(_, bindings)) = func_ty.try_call(db, env, &call_arguments)
                    {
                        bindings.report_diagnostics(&self.context, value.into());
                    }
                }
                return;
            }
            (Some(KnownClass::Type), InferenceRegion::Deferred(definition)) => {
                self.infer_builtins_type_deferred(definition, value);
                return;
            }
            _ => {}
        }
        if TypingModule::from_typed_dict_type(self.db(), func_ty).is_some() {
            self.infer_functional_typeddict_deferred(arguments);
            return;
        }
        if let InferenceRegion::Deferred(definition) = self.region
            && let Some(function) = func_ty.as_function_literal()
            && function.is_known(self.db(), KnownFunction::NewClass)
        {
            self.infer_new_class_deferred(definition, value);
            return;
        }
        let mut constraint_tys = Vec::new();
        for arg in arguments.args.iter().skip(1) {
            let constraint = self.infer_type_expression(arg);
            constraint_tys.push(constraint);

            if constraint.has_typevar_or_typevar_instance(db, env)
                && let Some(builder) = self
                    .context
                    .report_lint(&INVALID_TYPE_VARIABLE_CONSTRAINTS, arg)
            {
                builder.into_diagnostic("TypeVar constraint cannot be generic");
            }
        }
        let mut bound_or_constraints = if !constraint_tys.is_empty() {
            Some(TypeVarBoundOrConstraints::Constraints(
                TypeVarConstraints::new(self.db(), constraint_tys.into_boxed_slice()),
            ))
        } else {
            None
        };
        if let Some(bound) = arguments.find_keyword("bound") {
            let bound_type = self.infer_type_expression(&bound.value);
            bound_or_constraints = Some(TypeVarBoundOrConstraints::UpperBound(bound_type));

            if bound_type.has_typevar_or_typevar_instance(db, env)
                && let Some(builder) = self
                    .context
                    .report_lint(&INVALID_TYPE_VARIABLE_BOUND, bound)
            {
                builder.into_diagnostic("TypeVar upper bound cannot be generic");
            }
        }
        if let Some(default) = arguments.find_keyword("default") {
            if matches!(
                known_class,
                Some(KnownClass::TypeVarTuple | KnownClass::ExtensionsTypeVarTuple)
            ) {
                self.infer_typevartuple_default(&default.value, None);
            } else if matches!(
                known_class,
                Some(KnownClass::ParamSpec | KnownClass::ExtensionsParamSpec)
            ) {
                // Pass `None` for the name: the outer-scope typevar check inside
                // `infer_paramspec_default` is only relevant for PEP 695 type parameter
                // scopes. Legacy ParamSpec definitions live at module/class-body scope,
                // so the check would be a no-op here. Out-of-scope defaults for legacy
                // typevars are instead validated by `check_legacy_typevar_defaults`
                // (for functions) and `report_invalid_typevar_default_reference`
                // (for classes).
                self.infer_paramspec_default(&default.value, None);
            } else {
                let default_ty = self.infer_type_expression(&default.value);
                let bound_or_constraints_node = arguments
                    .find_keyword("bound")
                    .map(|kw| BoundOrConstraintsNodes::Bound(&kw.value))
                    .or_else(|| {
                        if arguments.args.len() < 3 {
                            return None;
                        }
                        Some(BoundOrConstraintsNodes::Constraints(&arguments.args[1..]))
                    });
                self.validate_typevar_default(
                    target.as_name_expr().map(|name| &*name.id),
                    bound_or_constraints,
                    default_ty,
                    &default.value,
                    bound_or_constraints_node,
                );
            }
        }
    }

    // Infer the deferred base type of a NewType.
    fn infer_newtype_assignment_deferred(&mut self, arguments: &ast::Arguments) {
        let db = self.db();
        let env = self.program_environment();
        let inferred = self.infer_type_expression(&arguments.args[1]);

        if inferred.has_typevar_or_typevar_instance(db, env) {
            if let Some(builder) = self
                .context
                .report_lint(&INVALID_NEWTYPE, &arguments.args[1])
            {
                let mut diag = builder.into_diagnostic("invalid base for `typing.NewType`");
                diag.set_primary_annotation_message("A `NewType` base cannot be generic");
            }
            return;
        }

        match inferred {
            Type::NewTypeInstance(_) | Type::NominalInstance(_) => return,
            // There are exactly two union types allowed as bases for NewType: `int | float` and
            // `int | float | complex`. These are allowed because that's what `float` and `complex`
            // expand into in type position. We don't currently ask whether the union was implicit
            // or explicit, so the explicit version is also allowed.
            Type::Union(union_ty) => {
                if let Some(KnownUnion::Float | KnownUnion::Complex) = union_ty.known(self.db()) {
                    return;
                }
            }
            // `Unknown` is likely to be the result of an unresolved import or a typo, which will
            // already get a diagnostic, so don't pile on an extra diagnostic here.
            Type::Dynamic(DynamicType::Unknown) => return,
            _ => {}
        }
        if let Some(builder) = self
            .context
            .report_lint(&INVALID_NEWTYPE, &arguments.args[1])
        {
            let mut diag = builder.into_diagnostic("invalid base for `typing.NewType`");
            diag.set_primary_annotation_message(format!("type `{}`", inferred.display(db, env)));
            if matches!(inferred, Type::ProtocolInstance(_)) {
                diag.info("The base of a `NewType` is not allowed to be a protocol class.");
            } else if matches!(inferred, Type::TypedDict(_)) {
                diag.info("The base of a `NewType` is not allowed to be a `TypedDict`.");
            } else {
                diag.info("The base of a `NewType` must be a class type or another `NewType`.");
            }
        }
    }

    /// Infer a `TypeAliasType("Name", value)` call in a simple assignment context.
    ///
    /// Follows the same pattern as [`Self::infer_newtype_expression`]: validates the
    /// arguments, constructs a [`ManualPEP695TypeAliasType`], and defers inference of
    /// the value argument.
    fn infer_typealiastype_call(
        &mut self,
        target: &ast::Expr,
        call_expr: &ast::ExprCall,
        definition: Definition<'db>,
        typing_module: TypingModule,
    ) -> Type<'db> {
        fn error<'db>(
            context: &InferContext<'db, '_>,
            message: impl std::fmt::Display,
            node: impl Ranged,
        ) -> Type<'db> {
            if let Some(builder) = context.report_lint(&INVALID_TYPE_ALIAS_TYPE, node) {
                builder.into_diagnostic(message);
            }
            Type::unknown()
        }

        let db = self.db();
        let env = self.program_environment();
        let arguments = &call_expr.arguments;

        if let Some(starred) = arguments.args.iter().find(|arg| arg.is_starred_expr()) {
            return error(
                &self.context,
                "Starred arguments are not supported in `TypeAliasType` creation",
                starred,
            );
        }

        if arguments.args.len() > 2 {
            return error(
                &self.context,
                format_args!(
                    "Expected at most 2 positional arguments to `TypeAliasType`, got {}",
                    arguments.args.len()
                ),
                call_expr,
            );
        }

        let Some((name_arg, _)) = type_alias_arguments(arguments) else {
            return error(
                &self.context,
                "`TypeAliasType` requires both a `name` and a `value` argument",
                call_expr,
            );
        };

        let name_param_ty = self.infer_expression(name_arg, TypeContext::default());

        let name = name_param_ty
            .resolve_string_literal(db)
            .map(|name| name.value(db));

        if name.is_none()
            && !name_param_ty.is_assignable_to(db, env, KnownClass::Str.to_instance(db, env))
        {
            return error(
                &self.context,
                "The `name` argument to `TypeAliasType` must be a string",
                name_arg,
            );
        }

        let ast::Expr::Name(ast::ExprName {
            id: target_name, ..
        }) = target
        else {
            return error(
                &self.context,
                "A `TypeAliasType` definition must be a simple variable assignment",
                target,
            );
        };

        if name != Some(target_name.as_str()) {
            report_mismatched_type_name(
                &self.context,
                &MISMATCHED_TYPE_ALIAS_NAME,
                name_arg,
                "TypeAliasType",
                target_name,
                name.ok_or(name_param_ty),
                Some(Applicability::Safe),
            );
        }

        // Inference of the value argument must be deferred, to avoid cycles.
        self.deferred.insert(definition);

        Type::KnownInstance(KnownInstanceType::TypeAliasType(
            TypeAliasType::ManualPEP695(ManualPEP695TypeAliasType::new(
                db,
                name.unwrap_or(target_name.as_str()),
                definition,
                typing_module,
                None,
                None,
            )),
        ))
    }

    /// Infer the deferred value type of a `TypeAliasType`.
    fn infer_typealiastype_assignment_deferred(
        &mut self,
        definition: Definition<'db>,
        target: &ast::Expr,
        arguments: &ast::Arguments,
    ) {
        let db = self.db();
        let Some((name_arg, value_arg)) = type_alias_arguments(arguments) else {
            return;
        };
        // Match the binding context used by eager assignment inference so legacy type variables
        // in the alias value are bound to the alias definition.
        let previous_context = self.typevar_binding_context.replace(definition);

        let value_ty = self.infer_type_expression(value_arg);
        let mut type_params = FxHashSet::default();
        let mut valid_type_params = true;
        // Infer keyword arguments (e.g. `type_params`) so their types are stored.
        for ast::Keyword { arg, value, .. } in &arguments.keywords {
            if std::ptr::eq(value, name_arg) || std::ptr::eq(value, value_arg) {
                continue;
            }
            self.infer_expression(value, TypeContext::default());

            if arg.as_deref() != Some("type_params") {
                continue;
            }

            let Some(tuple) = value.as_tuple_expr() else {
                valid_type_params = false;
                if let Some(builder) = self.context.report_lint(&INVALID_TYPE_ALIAS_TYPE, value) {
                    builder.into_diagnostic(
                        "The `type_params` argument to `TypeAliasType` must be a tuple literal",
                    );
                }
                continue;
            };

            let db = self.db();
            let mut typevar_with_default = None;
            let mut typevar_tuple: Option<TypeVarInstance> = None;
            let mut reported_default_order_error = false;

            for element in &tuple.elts {
                let bound_typevar = match self.expression_type(element) {
                    Type::KnownInstance(KnownInstanceType::TypeVar(typevar)) => bind_typevar(
                        self.db(),
                        self.index,
                        definition.file_scope(db),
                        Some(definition),
                        typevar,
                    ),
                    _ => None,
                };
                let Some(bound_typevar) = bound_typevar else {
                    valid_type_params = false;
                    if let Some(builder) =
                        self.context.report_lint(&INVALID_TYPE_ALIAS_TYPE, element)
                    {
                        builder.into_diagnostic(
                            "Each `type_params` entry for `TypeAliasType` must be a type variable",
                        );
                    }
                    continue;
                };
                let typevar = bound_typevar.typevar(db);

                if bound_typevar.binding_context(db) != BindingContext::Definition(definition) {
                    valid_type_params = false;
                    if let Some(builder) =
                        self.context.report_lint(&INVALID_TYPE_ALIAS_TYPE, element)
                    {
                        builder.into_diagnostic(format_args!(
                            "Type parameter `{}` is bound in an outer scope \
                            and cannot be used in `type_params`",
                            typevar.name(db),
                        ));
                    }
                    continue;
                }

                if !type_params.insert(bound_typevar.identity(db)) {
                    valid_type_params = false;
                    if let Some(builder) =
                        self.context.report_lint(&INVALID_TYPE_ALIAS_TYPE, element)
                    {
                        builder.into_diagnostic(format_args!(
                            "Type parameter `{}` is duplicated in `type_params`",
                            typevar.name(db),
                        ));
                    }
                }

                if typevar
                    .default_type(db, self.program_environment())
                    .is_some()
                {
                    if let Some(typevar_tuple) = typevar_tuple
                        && !typevar.is_paramspec(db)
                    {
                        valid_type_params = false;
                        if let Some(builder) = self
                            .context
                            .report_lint(&INVALID_TYPE_VARIABLE_DEFAULT, element)
                        {
                            builder.into_diagnostic(format_args!(
                                "Type parameter `{}` with a default follows TypeVarTuple `{}`",
                                typevar.name(db),
                                typevar_tuple.name(db),
                            ));
                        }
                    }
                    typevar_with_default.get_or_insert(typevar);
                } else if let Some(typevar_with_default) = typevar_with_default {
                    valid_type_params = false;
                    if !reported_default_order_error
                        && let Some(builder) = self
                            .context
                            .report_lint(&INVALID_TYPE_VARIABLE_DEFAULT, element)
                    {
                        reported_default_order_error = true;
                        builder.into_diagnostic(format_args!(
                            "Type parameter `{}` without a default \
                            cannot follow earlier parameter `{}` with a default",
                            typevar.name(db),
                            typevar_with_default.name(db),
                        ));
                    }
                }

                if typevar.is_typevartuple(db) {
                    if typevar_tuple.is_some() {
                        valid_type_params = false;
                        if let Some(builder) =
                            self.context.report_lint(&INVALID_TYPE_ALIAS_TYPE, element)
                        {
                            builder.into_diagnostic(
                                "Only one `TypeVarTuple` parameter is allowed in `type_params`",
                            );
                        }
                    } else {
                        typevar_tuple = Some(typevar);
                    }
                }
            }
        }

        if valid_type_params {
            let mut value_typevars = FxOrderSet::default();
            value_ty.find_legacy_typevars(
                db,
                self.program_environment(),
                Some(definition),
                &mut value_typevars,
            );

            for typevar in value_typevars {
                if !type_params.contains(&typevar.identity(self.db()))
                    && let Some(builder) = self
                        .context
                        .report_lint(&INVALID_TYPE_ALIAS_TYPE, value_arg)
                {
                    builder.into_diagnostic(format_args!(
                        "Type parameter `{}` used in the alias value \
                        must be included in `type_params`",
                        typevar.name(self.db()),
                    ));
                }
            }
        }

        self.typevar_binding_context = previous_context;
        if let Some(name) = target.as_name_expr() {
            self.check_type_alias_cycle(&name.id, value_arg);
        }
    }

    fn infer_annotated_assignment_statement(&mut self, assignment: &ast::StmtAnnAssign) {
        let db = self.db();
        let env = self.program_environment();
        if assignment.target.is_name_expr() {
            self.infer_definition(assignment);
        } else {
            // Non-name assignment targets are inferred as ordinary expressions, not definitions.
            let ast::StmtAnnAssign {
                range: _,
                node_index: _,
                annotation,
                value,
                target,
                simple: _,
            } = assignment;
            let annotated = self.infer_annotation_expression(
                annotation,
                DeferredExpressionState::from(self.defer_annotations()),
            );

            if !annotated.qualifiers.is_empty() {
                for qualifier in TypeQualifier::iter() {
                    if !qualifier.is_valid_for_non_name_targets()
                        && annotated
                            .qualifiers
                            .contains(TypeQualifiers::from(qualifier))
                        && let Some(builder) = self
                            .context
                            .report_lint(&INVALID_TYPE_FORM, annotation.as_ref())
                    {
                        builder.into_diagnostic(format_args!(
                            "`{name}` annotations are not allowed for non-name targets",
                            name = qualifier.name()
                        ));
                    }
                }
            }

            // P.args and P.kwargs are only valid as annotations on *args and **kwargs.
            if let Some(Type::TypeVar(typevar)) = annotated.inner_type()
                && typevar.is_paramspec(self.db())
                && let Some(attr) = typevar.paramspec_attr(self.db())
            {
                let name = typevar.name(self.db());
                let (attr_name, variadic) = match attr {
                    ParamSpecAttrKind::Args => ("args", "*args"),
                    ParamSpecAttrKind::Kwargs => ("kwargs", "**kwargs"),
                };
                if let Some(builder) = self
                    .context
                    .report_lint(&INVALID_PARAMSPEC, annotation.as_ref())
                {
                    builder.into_diagnostic(format_args!(
                        "`{name}.{attr_name}` is only valid \
                        for annotating `{variadic}` function parameters",
                    ));
                }
            } else if let ast::Expr::Attribute(attr_expr) = annotation.as_ref()
                && matches!(attr_expr.attr.as_str(), "args" | "kwargs")
            {
                let value_ty = self.expression_type(&attr_expr.value);
                if let Type::KnownInstance(KnownInstanceType::TypeVar(typevar)) = value_ty
                    && typevar.is_paramspec(self.db())
                {
                    let name = typevar.name(self.db());
                    let attr_name = &attr_expr.attr;
                    let variadic = if attr_name == "args" {
                        "*args"
                    } else {
                        "**kwargs"
                    };
                    if let Some(builder) = self
                        .context
                        .report_lint(&INVALID_PARAMSPEC, annotation.as_ref())
                    {
                        builder.into_diagnostic(format_args!(
                            "`{name}.{attr_name}` is only valid \
                            for annotating `{variadic}` function parameters",
                        ));
                    }
                }
            }

            // Disallow annotations on non-name targets unless they are valid receivers (e.g.
            // `self.x: int` or `cls.x: int`).
            if !is_valid_annotation_target(db, self.program_file(), target) {
                let message = match target.as_ref() {
                    ast::Expr::Attribute(_) => {
                        "Type annotations are not allowed on this attribute expression"
                    }
                    ast::Expr::Subscript(_) => {
                        "Type annotations are not allowed on subscripted expressions"
                    }
                    _ => {
                        // For parser-recovered invalid targets, the syntax diagnostic is
                        // sufficient.
                        if let Some(value) = value {
                            self.infer_maybe_standalone_expression(value, TypeContext::default());
                        }
                        self.infer_expression(target, TypeContext::default());
                        return;
                    }
                };

                // For syntactically valid non-name targets, reject the annotation and validate
                // any accompanying assignment.
                if let Some(builder) = self
                    .context
                    .report_lint(&INVALID_TYPE_FORM, annotation.as_ref())
                {
                    builder.into_diagnostic(message);
                }

                if let Some(value) = value {
                    self.infer_target(target, value, &|builder, tcx| {
                        builder.infer_maybe_standalone_expression(value, tcx)
                    });
                } else {
                    self.infer_expression(target, TypeContext::default());
                }
                return;
            }

            let declared_ty = annotated.inner_type();
            let value_ty = value.as_ref().map(|value| {
                self.infer_maybe_standalone_expression(
                    value,
                    TypeContext::annotated_assignment(declared_ty),
                )
            });

            // If we have an annotated assignment like `self.attr: int = 1`, we still need to
            // do type inference on the `self.attr` target to get types for all sub-expressions.
            self.infer_expression(target, TypeContext::default());
            if let ast::Expr::Attribute(target) = target.as_ref() {
                self.report_undeclared_protocol_attribute(target);
            }

            // For annotated assignments like `self.x: Final[int] = 1`, the `Final` qualifier
            // comes from the annotation itself, so we can check it directly rather than
            // looking up qualifiers from the object type (as `validate_final_attribute_assignment`
            // does for augmented assignments).
            if value.is_some()
                && annotated.qualifiers.contains(TypeQualifiers::FINAL)
                && let ast::Expr::Attribute(attr_expr) = target.as_ref()
            {
                let object_ty = self.expression_type(&attr_expr.value);
                self.invalid_assignment_to_final_attribute(
                    object_ty,
                    attr_expr,
                    attr_expr.attr.id(),
                    annotated.qualifiers,
                );
            }

            // But here we explicitly overwrite the type for the overall `self.attr` node.
            // We do not use `store_expression_type` here, because it checks that no type
            // has been stored for the expression before. When there's a value, use the
            // inferred type (matching the name-target definition path); otherwise fall
            // back to the annotated type. If the value is not assignable to the declared
            // type, report an error and fall back to the annotated type.
            let assignment = value.as_deref().zip(value_ty);
            let target_ty = if let Some((value, value_ty)) = assignment
                && let Some(declared_ty) = declared_ty
                && !value_ty.is_assignable_to(db, env, declared_ty)
            {
                if let Some(builder) = self.context.report_lint(&INVALID_ASSIGNMENT, value) {
                    let mut diag = builder.into_diagnostic(format_args!(
                        "Object of type `{}` is not assignable to `{}`",
                        value_ty.display(db, env),
                        declared_ty.display(db, env),
                    ));
                    diag.annotate(
                        self.context
                            .secondary(annotation.as_ref())
                            .message("Declared type"),
                    );
                    diag.set_primary_annotation_message(format_args!(
                        "Incompatible value of type `{}`",
                        value_ty.display(db, env),
                    ));
                }
                declared_ty
            } else {
                if let Some((value, value_ty)) = assignment
                    && let ast::Expr::Attribute(target) = target.as_ref()
                    && let object_ty = self.expression_type(&target.value)
                    && assignment_attribute_members(db, env, object_ty, target.attr.as_str())
                        .is_some_and(|members| {
                            members.effective_members().any(|member| {
                                member.qualifiers.contains(TypeQualifiers::NESTED_CLASS)
                            })
                        })
                {
                    self.validate_attribute_assignment(
                        target,
                        value,
                        object_ty,
                        target.attr.as_str(),
                        &mut |_, _| value_ty,
                        true,
                    );
                }
                value_ty.or(declared_ty).unwrap_or_else(Type::unknown)
            };
            self.expressions.insert((&**target).into(), target_ty);
        }
    }

    /// Infer an annotated assignment's annotation using the file's deferred-annotation semantics.
    fn infer_annotated_assignment_annotation(
        &mut self,
        assignment: &AnnotatedAssignmentDefinitionKind,
    ) -> DeclaredType<'db> {
        let annotation = assignment.annotation(self.module());

        // Pydantic supports field specifiers in annotations via `Annotated[T, Field(...)]`.
        self.setup_dataclass_field_specifiers();
        let declared = self.infer_annotation_expression_allow_pep_613(
            annotation,
            DeferredExpressionState::from(self.defer_annotations()),
        );
        self.dataclass_field_specifiers.clear();

        declared
    }

    /// Resolve the value type for a bare `ClassVar` that repeats an inherited qualifier.
    fn inherited_class_var_type(&self, target: &ast::Expr) -> Option<Type<'db>> {
        let db = self.db();
        let env = self.program_environment();
        let name = target.as_name_expr()?;
        let scope = self.scope();
        let class_node = scope.node(db).as_class()?;
        let class = original_class_type(db, self.index.expect_single_definition(class_node))?
            .as_static()?;
        let inherited = class_body_declaration_from_bases(db, env, class, &name.id)?.member;
        if !inherited.is_class_var() {
            return None;
        }
        let ty = inherited.ignore_possibly_undefined()?;
        // This type becomes a declaration in the subclass. In particular, a protocol
        // must still bind `Self` to each structural implementation of that subclass.
        if ty.supports_self_binding(db, env)
            && let Some(child_self) = typing_self(db, scope, None, class.into())
        {
            Some(ty.bind_self_typevars(db, env, Type::TypeVar(child_self)))
        } else {
            Some(ty)
        }
    }

    /// Initialize a declaration cycle without discarding its annotation diagnostics or metadata.
    pub(super) fn infer_annotated_assignment_cycle_initial(
        mut self,
        definition: Definition<'db>,
        assignment: &AnnotatedAssignmentDefinitionKind,
        cycle_recovery: Type<'db>,
    ) -> DefinitionInference<'db> {
        let declared = self.infer_annotated_assignment_annotation(assignment);
        self.declarations.insert(definition, declared);
        self.cycle_recovery = Some(cycle_recovery);
        self.finish_inferred_definition(definition)
    }

    /// Infer the types in an annotated assignment definition.
    fn infer_annotated_assignment_definition(
        &mut self,
        assignment: &'db AnnotatedAssignmentDefinitionKind,
        definition: Definition<'db>,
    ) {
        let db = self.db();
        let env = self.program_environment();
        let target = assignment.target(self.module());
        let value = assignment.value(self.module());

        if !is_valid_annotation_target(db, self.program_file(), target) {
            // Omit this definition from `self.declarations`; declaration lookup treats an absent
            // inferred declaration as rejected.
            if !definition
                .kind(self.db())
                .category(self.in_stub(), self.module())
                .is_binding()
            {
                return;
            }

            let node = target.into();
            let add = AddBinding {
                type_context: self.fallback_member_type_context(node),
                declaration: None,
                binding: definition,
                node,
                qualifiers: TypeQualifiers::empty(),
                is_local: true,
                has_final_declaration: false,
            };
            let target_ty = if let Some(value) = value {
                // Infer the value as an ordinary assignment without using the rejected annotation
                // as its declared type.
                let value_ty = self.infer_maybe_standalone_expression(value, add.type_context);
                self.stub_placeholder_binding_type(value)
                    .unwrap_or(value_ty)
            } else {
                // Annotation-only definitions are bindings in stubs.
                add.type_context
                    .expected_type()
                    .unwrap_or_else(Type::unknown)
            };
            self.store_expression_type(target, target_ty);
            add.insert(self, target_ty);

            return;
        }

        let annotation = assignment.annotation(self.module());
        let mut declared = self.infer_annotated_assignment_annotation(assignment);

        // P.args and P.kwargs are only valid as annotations on *args and **kwargs,
        // not as variable annotations. Check both resolved type and AST form.
        if let Some(Type::TypeVar(typevar)) = declared.inner_type()
            && typevar.is_paramspec(self.db())
            && let Some(attr) = typevar.paramspec_attr(self.db())
        {
            let name = typevar.name(self.db());
            let (attr_name, variadic) = match attr {
                ParamSpecAttrKind::Args => ("args", "*args"),
                ParamSpecAttrKind::Kwargs => ("kwargs", "**kwargs"),
            };
            if let Some(builder) = self.context.report_lint(&INVALID_PARAMSPEC, annotation) {
                builder.into_diagnostic(format_args!(
                    "`{name}.{attr_name}` is only valid \
                    for annotating `{variadic}` function parameters",
                ));
            }
        } else if let ast::Expr::Attribute(attr_expr) = annotation
            && matches!(attr_expr.attr.as_str(), "args" | "kwargs")
        {
            // Also check the AST form for cases where P isn't bound (e.g., class body
            // annotations). In this case, the type might not resolve to a TypeVar.
            let value_ty = self.expression_type(&attr_expr.value);
            if let Type::KnownInstance(KnownInstanceType::TypeVar(typevar)) = value_ty
                && typevar.is_paramspec(self.db())
            {
                let name = typevar.name(self.db());
                let attr_name = &attr_expr.attr;
                let variadic = if attr_name == "args" {
                    "*args"
                } else {
                    "**kwargs"
                };
                if let Some(builder) = self.context.report_lint(&INVALID_PARAMSPEC, annotation) {
                    builder.into_diagnostic(format_args!(
                        "`{name}.{attr_name}` is only valid \
                        for annotating `{variadic}` function parameters",
                    ));
                }
            }
        }

        let is_pep_613_type_alias = declared
            .inner_type()
            .is_some_and(|ty| ty.is_typealias_special_form());

        if !declared.qualifiers.is_empty() {
            for qualifier in TypeQualifier::iter() {
                if !declared
                    .qualifiers
                    .contains(TypeQualifiers::from(qualifier))
                {
                    continue;
                }
                let current_scope_id = self.scope().file_scope_id(self.db());

                if self.index.scope(current_scope_id).kind() != ScopeKind::Class {
                    match qualifier {
                        TypeQualifier::Final => {}
                        TypeQualifier::ClassVar => {
                            if let Some(builder) =
                                self.context.report_lint(&INVALID_TYPE_FORM, annotation)
                            {
                                builder
                                    .into_diagnostic("`ClassVar` is only allowed in class bodies");
                            }
                        }
                        TypeQualifier::InitVar => {
                            if let Some(builder) =
                                self.context.report_lint(&INVALID_TYPE_FORM, annotation)
                            {
                                builder.into_diagnostic(
                                    "`InitVar` is only allowed in dataclass fields",
                                );
                            }
                        }
                        TypeQualifier::NotRequired
                        | TypeQualifier::ReadOnly
                        | TypeQualifier::Required => {
                            if let Some(builder) =
                                self.context.report_lint(&INVALID_TYPE_FORM, annotation)
                            {
                                builder.into_diagnostic(format_args!(
                                    "`{name}` is only allowed in TypedDict fields",
                                    name = qualifier.name()
                                ));
                            }
                        }
                    }

                    continue;
                }

                let nearest_enclosing_class = nearest_enclosing_class(db, self.index, self.scope());
                let class_kind = nearest_enclosing_class.and_then(|class| {
                    CodeGeneratorKind::from_class(self.db(), ClassLiteral::Static(class))
                });

                match class_kind {
                    Some(CodeGeneratorKind::TypedDict) => {
                        if !qualifier.is_valid_in_typeddict_field()
                            && let Some(builder) =
                                self.context.report_lint(&INVALID_TYPE_FORM, annotation)
                        {
                            builder.into_diagnostic(format_args!(
                                "`{name}` is not allowed in TypedDict fields",
                                name = qualifier.name()
                            ));
                        }
                    }
                    Some(
                        class_kind @ (CodeGeneratorKind::DataclassLike(_)
                        | CodeGeneratorKind::Pydantic(_)),
                    ) => match qualifier {
                        TypeQualifier::NotRequired
                        | TypeQualifier::ReadOnly
                        | TypeQualifier::Required => {
                            let Some(builder) =
                                self.context.report_lint(&INVALID_TYPE_FORM, annotation)
                            else {
                                continue;
                            };
                            let field_kind = class_kind.name();
                            builder.into_diagnostic(format_args!(
                                "`{name}` is not allowed in {field_kind} fields",
                                name = qualifier.name(),
                            ));
                        }
                        TypeQualifier::ClassVar | TypeQualifier::Final | TypeQualifier::InitVar => {
                        }
                    },
                    Some(CodeGeneratorKind::NamedTuple) | None => match qualifier {
                        TypeQualifier::NotRequired
                        | TypeQualifier::Required
                        | TypeQualifier::ReadOnly => {
                            let Some(builder) =
                                self.context.report_lint(&INVALID_TYPE_FORM, annotation)
                            else {
                                continue;
                            };
                            builder.into_diagnostic(format_args!(
                                "`{name}` is only allowed in TypedDict fields",
                                name = qualifier.name()
                            ));
                        }
                        TypeQualifier::InitVar => {
                            let Some(builder) =
                                self.context.report_lint(&INVALID_TYPE_FORM, annotation)
                            else {
                                continue;
                            };
                            builder
                                .into_diagnostic("`InitVar` is only allowed in dataclass fields");
                        }
                        TypeQualifier::ClassVar | TypeQualifier::Final => {}
                    },
                }
            }
        }

        if target
            .as_name_expr()
            .is_some_and(|name| &name.id == "TYPE_CHECKING")
        {
            if let Some(declared_ty) = declared.inner_type()
                && !KnownClass::Bool
                    .to_instance(db, env)
                    .is_assignable_to(db, env, declared_ty)
            {
                // annotation not assignable from `bool` is an error
                report_invalid_type_checking_constant(&self.context, target.into());
            } else if self.in_stub()
                && value
                    .as_ref()
                    .is_none_or(|value| value.is_ellipsis_literal_expr())
            {
                // stub file assigning nothing or `...` is fine
            } else if !matches!(
                value
                    .as_ref()
                    .and_then(|value| value.as_boolean_literal_expr()),
                Some(ast::ExprBooleanLiteral { value: false, .. })
            ) {
                // otherwise, assigning something other than `False` is an error
                report_invalid_type_checking_constant(&self.context, target.into());
            }
            declared.inner = Some(Type::bool_literal(true));
        }

        // Handle various singletons.
        if let Some(name_expr) = target.as_name_expr()
            && let Some(special_form) = SpecialFormType::try_from_file_and_name(
                self.db(),
                ImportingFile::File(
                    self.file(),
                    self.program_environment().resolver_environment(self.db()),
                ),
                &name_expr.id,
            )
        {
            declared.inner = Some(Type::SpecialForm(special_form));
        }

        // If the target of an assignment is not one of the place expressions we support,
        // then they are not definitions, so we can only be here if the target is in a form supported as a place expression.
        // In this case, we can simply store types in `target` below, instead of calling `infer_expression` (which would return `Never`).
        debug_assert!(PlaceExpr::try_from_expr(target).is_some());

        let has_explicit_type = declared.inner_type().is_some();
        if !has_explicit_type && declared.qualifiers() == TypeQualifiers::CLASS_VAR {
            declared.inner = self.inherited_class_var_type(target);
        }

        if let Some(value) = value {
            self.setup_dataclass_field_specifiers();

            // We defer the r.h.s. of PEP-613 `TypeAlias` assignments in stub files.
            let previous_deferred_state = self.deferred_state;

            if is_pep_613_type_alias && self.in_stub() {
                self.replace_deferred_state(DeferredExpressionState::Deferred);
            }

            // This might be a PEP-613 type alias (`OptionalList: TypeAlias = list[T] | None`). Use
            // the definition of `OptionalList` as the binding context while inferring the
            // RHS (`list[T] | None`), in order to bind `T` to `OptionalList`.
            let previous_typevar_binding_context = self.typevar_binding_context.replace(definition);

            let inferred_ty = self.infer_maybe_standalone_expression(
                value,
                TypeContext::annotated_assignment(declared.inner_type()),
            );
            let inferred_ty = if is_pep_613_type_alias && target.is_name_expr() {
                // Alias type inference emits the diagnostic, but this runtime value is
                // retained as the alias binding.
                match inferred_ty {
                    Type::SpecialForm(SpecialFormType::TypingSelf) => {
                        self.expressions.insert(value.into(), Type::unknown());
                        Type::unknown()
                    }
                    Type::KnownInstance(KnownInstanceType::LiteralStringAlias(ty))
                        if ty.inner(self.db()).contains_self(db, env) =>
                    {
                        Type::KnownInstance(KnownInstanceType::LiteralStringAlias(
                            InternedType::new(self.db(), Type::unknown()),
                        ))
                    }
                    _ => inferred_ty,
                }
            } else {
                inferred_ty
            };

            self.typevar_binding_context = previous_typevar_binding_context;
            self.deferred_state = previous_deferred_state;
            self.dataclass_field_specifiers.clear();

            let inferred_ty = if target
                .as_name_expr()
                .is_some_and(|name| &name.id == "TYPE_CHECKING")
            {
                Type::bool_literal(true)
            } else if self.in_stub() && value.is_ellipsis_literal_expr() {
                declared.inner_type_or_unknown()
            } else {
                inferred_ty
            };

            if is_pep_613_type_alias {
                let inferred_ty =
                    if let Type::KnownInstance(KnownInstanceType::TypeVar(typevar)) = inferred_ty {
                        let identity = TypeVarIdentity::new(
                            self.db(),
                            typevar.identity(self.db()).name(self.db()),
                            typevar.identity(self.db()).definition(self.db()),
                            TypeVarKind::Pep613Alias,
                        );
                        Type::KnownInstance(KnownInstanceType::TypeVar(
                            typevar.with_identity(self.db(), identity),
                        ))
                    } else {
                        inferred_ty
                    };
                self.add_declaration_with_binding(
                    target.into(),
                    definition,
                    &DeclaredAndInferredType::FromDeclaration(DeclaredType::from_type(inferred_ty)),
                );
            } else {
                // Check for annotated enum members. The typing spec states that enum
                // members should not have explicit type annotations.
                if let Some(name_expr) = target.as_name_expr()
                    && !name_expr.id.starts_with("__")
                    && !matches!(name_expr.id.as_str(), "_ignore_" | "_value_" | "_name_")
                    // Bare Final is allowed on enum members.
                    && !declared.is_bare_final()
                    && self.index.scope(self.scope().file_scope_id(db)).kind() == ScopeKind::Class
                    && let Some(class) = nearest_enclosing_class(db, self.index, self.scope())
                    && is_enum_class_by_inheritance(db, env, class)
                    && !enum_ignored_names(db, self.scope()).contains(&name_expr.id)
                    // Only check for callable values once we know this could be an enum member.
                    && !inferred_ty.is_subtype_of(db, env, Type::Callable(CallableType::top(db)))
                    && let Some(builder) = self
                        .context
                        .report_lint(&INVALID_ENUM_MEMBER_ANNOTATION, annotation)
                {
                    let mut diag = builder.into_diagnostic(format_args!(
                        "Type annotation on enum member `{}` is not allowed",
                        name_expr.id
                    ));
                    diag.info(
                        "See: https://typing.python.org/en/latest/spec/enums.html#enum-members",
                    );
                }

                self.add_declaration_with_binding(
                    target.into(),
                    definition,
                    &DeclaredAndInferredType::MightBeDifferent {
                        declared_ty: declared,
                        inferred_ty,
                        has_explicit_type,
                    },
                );
            }

            self.store_expression_type(target, inferred_ty);
        } else {
            if is_pep_613_type_alias {
                if let Some(builder) = self.context.report_lint(&INVALID_TYPE_FORM, annotation) {
                    builder.into_diagnostic(
                        "`TypeAlias` must be assigned a value in annotated assignments",
                    );
                }
                declared.inner = Some(Type::unknown());
            }
            if self.in_stub() {
                self.add_declaration_with_binding(
                    target.into(),
                    definition,
                    &DeclaredAndInferredType::FromDeclaration(declared),
                );
            } else {
                self.add_declaration(target.into(), definition, declared);
            }

            self.store_expression_type(target, declared.inner_type_or_unknown());
        }
    }

    fn infer_augmented_assignment_statement(&mut self, assignment: &ast::StmtAugAssign) {
        if assignment.target.is_name_expr() {
            self.infer_definition(assignment);
        } else {
            // Non-name assignment targets are inferred as ordinary expressions, not definitions.
            if let Ok(result_ty) = self.infer_augment_assignment(assignment) {
                let target = assignment.target.as_ref();
                match target {
                    ast::Expr::Attribute(attribute) => {
                        let object_ty = self.expression_type(&attribute.value);
                        self.validate_attribute_assignment(
                            attribute,
                            target,
                            object_ty,
                            attribute.attr.id(),
                            &mut |_, _| result_ty,
                            true,
                        );
                    }
                    ast::Expr::Subscript(subscript) => {
                        let object_ty = self.expression_type(&subscript.value);
                        let slice_ty = self.expression_type(&subscript.slice);
                        self.validate_subscript_assignment(
                            subscript,
                            target,
                            object_ty,
                            &mut |_, _| slice_ty,
                            &mut |_, _| result_ty,
                        );
                    }
                    _ => {}
                }
            }

            if let ast::Expr::Attribute(attr_expr) = assignment.target.as_ref() {
                self.report_undeclared_protocol_attribute(attr_expr);
            }
        }
    }

    /// Infer an augmented operator, returning its recovery type if the operation fails.
    fn infer_augmented_op(
        &mut self,
        assignment: &ast::StmtAugAssign,
        target_type: Type<'db>,
        value_expr: &ast::Expr,
        infer_value_ty: &mut dyn FnMut(&mut Self, TypeContext<'db>) -> Type<'db>,
        state: &mut BinaryInferenceState<'db>,
    ) -> Result<Type<'db>, Type<'db>> {
        let db = self.db();
        let env = self.program_environment();
        // If the target defines, e.g., `__iadd__`, infer the augmented assignment as a call to that
        // dunder.
        let op = assignment.op;

        // Fall back to non-augmented binary operator inference.
        let binary_return_ty =
            |builder: &mut Self, value_ty, state: &mut BinaryInferenceState<'db>| {
                builder
                    .infer_binary_expression_type(
                        assignment.into(),
                        target_type,
                        value_ty,
                        op,
                        state,
                    )
                    .ok_or_else(|| {
                        report_unsupported_augmented_assignment(
                            &builder.context,
                            assignment,
                            target_type,
                            value_ty,
                        );
                        Type::unknown()
                    })
            };

        match target_type {
            Type::Union(union) => {
                let mut infer_value_ty = MultiInferenceGuard::new(infer_value_ty);

                // Perform loud inference without type context, as there may be multiple
                // equally applicable type contexts for each union member.
                let value_ty = infer_value_ty.infer_loud(self, TypeContext::default());

                let mut operation_failed = false;
                let Ok(result_ty) = state.try_map_union(db, env, union, |elem_type, state| {
                    let result_ty = match self.infer_augmented_op(
                        assignment,
                        elem_type,
                        value_expr,
                        &mut |builder, tcx| {
                            if tcx == TypeContext::default() {
                                value_ty
                            } else {
                                infer_value_ty.infer_silent(builder, tcx)
                            }
                        },
                        state,
                    ) {
                        Ok(ty) => ty,
                        Err(recovery_ty) => {
                            operation_failed = true;
                            recovery_ty
                        }
                    };
                    Ok::<_, Infallible>(result_ty)
                });

                if operation_failed {
                    Err(result_ty)
                } else {
                    Ok(result_ty)
                }
            }

            Type::LiteralValue(literal)
                if let Some(class) = literal.kind().known_class()
                    && !has_in_place_operator(db, env.program(db), class, op) =>
            {
                let value_ty = infer_value_ty(self, TypeContext::default());
                binary_return_ty(self, value_ty, state)
            }

            _ => {
                if let Some(typed_dict_update_ty) = self
                    .try_infer_typed_dict_pep_584_augmented_assignment(
                        assignment,
                        target_type,
                        value_expr,
                        infer_value_ty,
                    )
                {
                    return Ok(typed_dict_update_ty);
                }

                let ast_arguments = [ArgOrKeyword::Arg(value_expr)];
                let mut call_arguments = CallArguments::positional([Type::unknown()]);

                let call = self.infer_and_try_call_dunder(
                    target_type,
                    op.in_place_dunder(),
                    MemberLookupPolicy::NO_INSTANCE_FALLBACK,
                    ArgumentsIter::synthesized(&ast_arguments),
                    &mut call_arguments,
                    &mut |builder, (_, _, tcx)| infer_value_ty(builder, tcx),
                    TypeContext::default(),
                );
                match call {
                    Ok(outcome) => {
                        state.deprecated_functions.extend(
                            outcome
                                .deprecated_functions(db)
                                .map(|(_, function)| function),
                        );
                        Ok(outcome.return_type(db, env))
                    }
                    Err(CallDunderError::MethodNotAvailable) => {
                        let value_ty = infer_value_ty(self, TypeContext::default());
                        binary_return_ty(self, value_ty, state)
                    }
                    Err(CallDunderError::PossiblyUnbound {
                        bindings: outcome, ..
                    }) => {
                        state.deprecated_functions.extend(
                            outcome
                                .deprecated_functions(db)
                                .map(|(_, function)| function),
                        );
                        let value_ty = outcome.type_for_argument(&call_arguments, 0);
                        match binary_return_ty(self, value_ty, state) {
                            Ok(binary_ty) => Ok(UnionType::from_two_elements(
                                db,
                                env,
                                outcome.return_type(db, env),
                                binary_ty,
                            )),
                            Err(recovery_ty) => Err(UnionType::from_two_elements(
                                db,
                                env,
                                outcome.return_type(db, env),
                                recovery_ty,
                            )),
                        }
                    }
                    Err(CallDunderError::CallError(_, bindings, _)) => {
                        let value_ty = bindings.type_for_argument(&call_arguments, 0);
                        report_unsupported_augmented_assignment(
                            &self.context,
                            assignment,
                            target_type,
                            value_ty,
                        );
                        Err(bindings.return_type(db, env))
                    }
                }
            }
        }
    }

    fn infer_augment_assignment_definition(
        &mut self,
        assignment: &'ast ast::StmtAugAssign,
        definition: Definition<'db>,
    ) {
        let target_ty = self
            .infer_augment_assignment(assignment)
            .unwrap_or_else(|recovery_ty| recovery_ty);
        self.add_binding(assignment.target.as_ref().into(), definition)
            .insert(self, target_ty);
    }

    fn infer_augment_assignment(
        &mut self,
        assignment: &ast::StmtAugAssign,
    ) -> Result<Type<'db>, Type<'db>> {
        let ast::StmtAugAssign {
            range: _,
            node_index: _,
            target,
            op: _,
            value,
        } = assignment;

        // Resolve the target type, assuming a load context.
        let target_result = match &**target {
            ast::Expr::Name(name) => {
                let previous_value = self.infer_name_load(name);
                self.store_expression_type(target, previous_value);
                Ok(previous_value)
            }
            ast::Expr::Attribute(attr) => {
                let result = self
                    .infer_attribute_load(attr)
                    .map(|ty| ty.inner_type())
                    .map_err(|ty| ty.inner_type());
                let previous_value = result.unwrap_or_else(|recovery_ty| recovery_ty);
                self.store_expression_type(target, previous_value);
                result
            }
            ast::Expr::Subscript(subscript) => {
                let result = self.infer_subscript_load(subscript);
                let previous_value = result.unwrap_or_else(|recovery_ty| recovery_ty);
                self.store_expression_type(target, previous_value);
                result
            }
            _ => Ok(self.infer_expression(target, TypeContext::default())),
        };

        let target_type = target_result.unwrap_or_else(|recovery_ty| recovery_ty);
        let mut state = BinaryInferenceState::default();
        let operation_result = self.infer_augmented_op(
            assignment,
            target_type,
            value,
            &mut |builder, tcx| builder.infer_expression(value, tcx),
            &mut state,
        );
        self.report_deprecated_functions(assignment, state.deprecated_functions);

        match (target_result, operation_result) {
            (Ok(_), Ok(result_ty)) => Ok(result_ty),
            (_, Ok(recovery_ty) | Err(recovery_ty)) => Err(recovery_ty),
        }
    }

    fn infer_dict_key_assignment_definition(
        &mut self,
        key: &'ast ast::Expr,
        value: &'ast ast::Expr,
        assignment: Definition<'db>,
        definition: Definition<'db>,
    ) {
        let value_ty = infer_definition_types(self.db(), assignment).expression_type(value);
        self.add_binding(key.into(), definition)
            .insert(self, value_ty);
    }

    fn infer_type_alias_statement(&mut self, node: &ast::StmtTypeAlias) {
        self.infer_definition(node);
    }

    fn precise_iterable_element_type(
        &self,
        iterable: &ast::Expr,
        expression_type: impl FnMut(&ast::Expr) -> Type<'db>,
    ) -> Option<Type<'db>> {
        let db = self.db();
        let env = self.program_environment();
        if let ast::Expr::Dict(dict) = iterable {
            return dict_literal_key_value_types(db, env, dict, expression_type)
                .map(|(keys, _)| keys);
        }
        let element_types =
            extract_fixed_length_iterable_element_types(db, env, iterable, expression_type)?;

        if element_types.is_empty() {
            None
        } else {
            Some(UnionType::from_elements(
                db,
                env,
                element_types.iter().copied(),
            ))
        }
    }

    fn infer_for_statement(&mut self, for_statement: &ast::StmtFor) {
        let db = self.db();
        let ast::StmtFor {
            range: _,
            node_index: _,
            target,
            iter,
            body,
            orelse,
            is_async,
        } = for_statement;

        self.infer_target(target, iter, &|builder, tcx| {
            // TODO: `infer_for_statement_definition` reports a diagnostic if `iter_ty` isn't iterable
            //  but only if the target is a name. We should report a diagnostic here if the target isn't a name:
            //  `for a.x in not_iterable: ...
            let iterable_type = builder.infer_standalone_expression(iter, tcx);
            if !*is_async
                && let Some(element_type) = builder
                    .precise_iterable_element_type(iter, |expr| builder.expression_type(expr))
            {
                element_type
            } else {
                let env = builder.program_environment();
                iterable_type
                    .iterate(db, env)
                    .homogeneous_element_type(db, env)
            }
        });

        self.infer_body(body);
        self.infer_body(orelse);
    }

    fn infer_for_statement_definition(
        &mut self,
        for_stmt: &ForStmtDefinitionKind<'db>,
        definition: Definition<'db>,
    ) {
        let db = self.db();
        let iterable = for_stmt.iterable(self.module());
        let target = for_stmt.target(self.module());

        let loop_var_value_type = match for_stmt.target_kind() {
            TargetKind::Sequence(unpack_position, unpack) => {
                let unpacked = infer_unpack_types(self.db(), unpack);
                if unpack_position == UnpackPosition::First {
                    self.context.extend(unpacked.context_result());
                }

                unpacked.expression_type(target)
            }
            TargetKind::Single => {
                let iterable_type =
                    self.infer_standalone_expression(iterable, TypeContext::default());

                if !for_stmt.is_async()
                    && let Some(element_type) = self
                        .precise_iterable_element_type(iterable, |expr| self.expression_type(expr))
                {
                    element_type
                } else {
                    let env = self.program_environment();
                    iterable_type
                        .try_iterate_with_mode(
                            db,
                            env,
                            EvaluationMode::from_is_async(for_stmt.is_async()),
                        )
                        .map(|tuple| tuple.homogeneous_element_type(db, env))
                        .unwrap_or_else(|err| {
                            err.report_diagnostic(&self.context, iterable_type, iterable.into());
                            err.fallback_element_type(db, env)
                        })
                }
            }
        };

        self.store_expression_type(target, loop_var_value_type);
        self.add_binding(target.into(), definition)
            .insert(self, loop_var_value_type);
    }

    fn infer_while_statement(&mut self, while_statement: &ast::StmtWhile) {
        let db = self.db();
        let ast::StmtWhile {
            range: _,
            node_index: _,
            test,
            body,
            orelse,
        } = while_statement;

        let test_ty = self.infer_standalone_expression(test, TypeContext::default());

        if let Err(err) = test_ty.try_bool(db, self.program_environment()) {
            err.report_diagnostic(&self.context, &**test);
        }

        self.infer_body(body);
        self.infer_body(orelse);
    }

    fn infer_assert_statement(&mut self, assert: &ast::StmtAssert) {
        let db = self.db();
        let ast::StmtAssert {
            range: _,
            node_index: _,
            test,
            msg,
        } = assert;

        let test_ty = self.infer_standalone_expression(test, TypeContext::default());

        if let Err(err) = test_ty.try_bool(db, self.program_environment()) {
            err.report_diagnostic(&self.context, &**test);
        }

        self.infer_optional_expression(msg.as_deref(), TypeContext::default());
    }

    fn infer_raise_statement(&mut self, raise: &ast::StmtRaise) {
        let db = self.db();
        let ast::StmtRaise {
            range: _,
            node_index: _,
            exc,
            cause,
        } = raise;

        let env = self.program_environment();
        let base_exception_type = KnownClass::BaseException.to_subclass_of(db, env);
        let base_exception_instance = KnownClass::BaseException.to_instance(db, env);

        let can_be_raised =
            UnionType::from_two_elements(db, env, base_exception_type, base_exception_instance);
        let can_be_exception_cause =
            UnionType::from_two_elements(db, env, can_be_raised, Type::none(db, env));

        if let Some(raised) = exc {
            let raised_type = self.infer_expression(raised, TypeContext::default());

            if !raised_type.is_assignable_to(db, env, can_be_raised) {
                report_invalid_exception_raised(&self.context, raised, raised_type);
            }
        }

        if let Some(cause) = cause {
            let cause_type = self.infer_expression(cause, TypeContext::default());

            if !cause_type.is_assignable_to(db, env, can_be_exception_cause) {
                report_invalid_exception_cause(&self.context, cause, cause_type);
            }
        }
    }

    fn infer_return_statement(&mut self, ret: &ast::StmtReturn) {
        let db = self.db();
        let env = self.program_environment();
        let tcx = if ret.value.is_some() {
            nearest_enclosing_function(db, self.index, self.scope()).map_or_default(|func| {
                // When inferring expressions within a function body,
                // the expected type passed should be the "raw" type,
                // i.e. type variables in the return type are non-inferable,
                // and the return types of async functions are not wrapped in `CoroutineType[...]`.
                let Some(return_ty) = lexical_return_type(
                    db,
                    func.definition(db),
                    func.node(db, self.file(), self.module()),
                ) else {
                    return TypeContext::default();
                };

                // For generator functions, the declared return type is e.g.
                // `Generator[YieldType, SendType, ReturnType]`. The type context
                // for a `return` statement should be the `ReturnType` type parameter
                let file_scope_id = self.scope().file_scope_id(self.db());
                let context_ty = if file_scope_id.is_generator_function(self.index) {
                    return_ty
                        .generator_return_type(db, env)
                        .unwrap_or(return_ty)
                } else {
                    return_ty
                };

                TypeContext::preference(Some(context_ty))
            })
        } else {
            TypeContext::default()
        };
        if let Some(ty) = self.infer_optional_expression(ret.value.as_deref(), tcx) {
            let range = ret
                .value
                .as_ref()
                .map_or(ret.range(), |value| value.range());
            self.record_return_type(ty, range);
        } else {
            self.record_return_type(Type::none(db, env), ret.range());
        }
    }

    fn infer_delete_statement(&mut self, delete: &ast::StmtDelete) {
        let ast::StmtDelete {
            range: _,
            node_index: _,
            targets,
        } = delete;
        for target in targets {
            self.infer_expression(target, TypeContext::default());
        }
    }

    fn infer_global_statement(&mut self, global: &ast::StmtGlobal) {
        // CPython allows examples like this, where a global variable is never explicitly defined
        // in the global scope:
        //
        // ```py
        // def f():
        //     global x
        //     x = 1
        // def g():
        //     print(x)
        // ```
        //
        // However, allowing this pattern would make it hard for us to guarantee
        // accurate analysis about the types and boundness of global-scope symbols,
        // so we require the variable to be explicitly defined (either bound or declared)
        // in the global scope.
        let ast::StmtGlobal {
            node_index: _,
            range: _,
            names,
        } = global;
        let global_place_table = self.index.place_table(FileScopeId::global());
        for name in names {
            if let Some(symbol_id) = global_place_table.symbol_id(name) {
                let symbol = global_place_table.symbol(symbol_id);
                if symbol.is_bound() || symbol.is_declared() {
                    // This name is explicitly defined in the global scope (not just in function
                    // bodies that mark it `global`).
                    continue;
                }
            }
            if !module_type_implicit_global_symbol(self.db(), self.program_file(), name)
                .place
                .is_undefined()
            {
                // This name is an implicit global like `__file__` (but not a built-in like `int`).
                continue;
            }
            // This variable isn't explicitly defined in the global scope, nor is it an
            // implicit global from `types.ModuleType`, so we consider this `global` statement invalid.
            let Some(builder) = self.context.report_lint(&UNRESOLVED_GLOBAL, name) else {
                return;
            };
            let mut diag =
                builder.into_diagnostic(format_args!("Invalid global declaration of `{name}`"));
            diag.set_primary_annotation_message(format_args!(
                "`{name}` has no declarations or bindings in the global scope"
            ));
            diag.info(
                "This limits ty's ability to make accurate inferences \
                about the boundness and types of global-scope symbols",
            );
            diag.info(format_args!(
                "Consider adding a declaration to the global scope, e.g. `{name}: int`"
            ));
        }
    }

    fn module_type_from_name(&self, module_name: &ModuleName) -> Option<Type<'db>> {
        let db = self.db();
        let importing_file = ImportingFile::File(
            self.file(),
            self.program_environment().resolver_environment(db),
        );
        resolve_module(db, importing_file, module_name)
            .map(|module| Type::module_literal(self.db(), self.program_file(), module))
    }

    fn infer_decorator(&mut self, decorator: &ast::Decorator) -> Type<'db> {
        let ast::Decorator {
            range: _,
            node_index: _,
            expression,
        } = decorator;

        self.infer_expression(expression, TypeContext::default())
    }

    /// Preserve the descriptor behavior of a transparent callable decorator when it is written
    /// as the equivalent assignment form in a class body.
    fn apply_desugared_decorator(
        &mut self,
        decorator_ty: Type<'db>,
        call_expression: &ast::ExprCall,
        return_ty: Type<'db>,
    ) -> Type<'db> {
        let db = self.db();
        let env = self.program_environment();
        let arguments = &call_expression.arguments;
        let [decorated_expression] = &arguments.args[..] else {
            return return_ty;
        };
        if !arguments.keywords.is_empty() || decorated_expression.is_starred_expr() {
            return return_ty;
        }

        let decorated_ty =
            self.get_or_infer_expression(decorated_expression, TypeContext::default());
        let call_arguments = CallArguments::positional([decorated_ty]);
        let Ok(bindings) = decorator_ty.try_call(db, env, &call_arguments) else {
            return return_ty;
        };

        transparent_callable_decorator_result(db, env, &bindings, decorated_ty).unwrap_or(return_ty)
    }

    /// Apply a decorator to a function or class type and return the resulting type.
    ///
    /// Constructor semantics for class-like decorators are handled by `Type::bindings`, so we
    /// can always use `try_call` here.
    fn apply_decorator(
        &mut self,
        decorator_ty: Type<'db>,
        decorated_ty: Type<'db>,
        decorator_node: &ast::Decorator,
        decorated_function: Option<&ast::StmtFunctionDef>,
    ) -> Type<'db> {
        fn propagate_callable_kind<'d>(
            db: &'d dyn Db,
            env: &ProgramEnvironment<'d>,
            ty: Type<'d>,
            kind: CallableTypeKind,
        ) -> Option<Type<'d>> {
            match ty {
                Type::Recursive(recursive) => {
                    let unfolded = recursive.unfold(db, env).into_unfolded()?;
                    propagate_callable_kind(db, env, unfolded, kind)
                }
                Type::RecursiveVar(_) => {
                    unreachable!("semantic operation on an unbound recursive variable")
                }
                Type::Callable(callable) => Some(Type::Callable(callable.with_kind(db, kind))),
                Type::Union(union) => union.try_map(db, env, |element| {
                    propagate_callable_kind(db, env, *element, kind)
                }),
                Type::TypeAlias(alias) => {
                    propagate_callable_kind(db, env, alias.value_type(db), kind)
                }
                // Intersections are currently not handled here because that would require
                // the decorator to be explicitly annotated as returning an intersection.
                Type::Intersection(_) | Type::EnumComplement(_) => None,
                // All other types cannot have a callable kind propagated to them.
                Type::Dynamic(_)
                | Type::Divergent(_)
                | Type::Never
                | Type::FunctionLiteral(_)
                | Type::BoundMethod(_)
                | Type::KnownBoundMethod(_)
                | Type::WrapperDescriptor(_)
                | Type::DataclassDecorator(_)
                | Type::DataclassTransformer(_)
                | Type::ModuleLiteral(_)
                | Type::ClassLiteral(_)
                | Type::GenericAlias(_)
                | Type::SubclassOf(_)
                | Type::NominalInstance(_)
                | Type::ProtocolInstance(_)
                | Type::SpecialForm(_)
                | Type::KnownInstance(_)
                | Type::PropertyInstance(_)
                | Type::SlotDescriptor(_)
                | Type::AlwaysTruthy
                | Type::AlwaysFalsy
                | Type::LiteralValue(_)
                | Type::TypeVar(_)
                | Type::BoundSuper(_)
                | Type::TypeIs(_)
                | Type::TypeGuard(_)
                | Type::TypeForm(_)
                | Type::TypedDict(_)
                | Type::NewTypeInstance(_) => None,
            }
        }
        let db = self.db();

        let env = self.program_environment();
        // For FunctionLiteral, get the kind directly without computing the full signature.
        // This avoids a query cycle when the function has default parameter values, since
        // computing the signature requires evaluating those defaults which may trigger
        // deferred inference.
        let propagatable_kind = match decorated_ty {
            Type::FunctionLiteral(func) => Some(func.callable_type_kind(db)),
            _ => decorated_ty
                .try_upcast_to_callable(db, env)
                .and_then(|callables| {
                    callables
                        .iter()
                        .map(|callable| callable.kind(db))
                        .all_equal_value()
                        .ok()
                })
                .filter(|kind| {
                    matches!(
                        kind,
                        CallableTypeKind::FunctionLike
                            | CallableTypeKind::StaticMethodLike
                            | CallableTypeKind::ClassMethodLike
                    )
                }),
        };

        let call_arguments = CallArguments::positional([decorated_ty]);
        let (return_ty, decorator_bindings) = match decorator_ty.try_call(db, env, &call_arguments)
        {
            Ok(bindings) => {
                self.report_deprecated_functions(
                    &decorator_node.expression,
                    bindings.deprecated_decorator_functions(db),
                );
                (bindings.return_type(db, env), Some(bindings))
            }
            Err(CallError(_, bindings)) => {
                self.defer_decorator_call(decorator_node, decorated_ty);
                (bindings.return_type(db, env), None)
            }
        };

        // TODO: Remove this special case once the new constraint solver can preserve
        // per-overload ParamSpec/return correlations for transparent callable decorators.
        if let Some(decorator_bindings) = decorator_bindings.as_ref()
            && let Some(result) =
                transparent_callable_decorator_result(db, env, decorator_bindings, decorated_ty)
        {
            return result;
        }

        // When a method on a class is decorated with a function that returns a
        // `Callable`, assume that the returned callable is also function-like (or
        // classmethod-like or staticmethod-like). See "Decorating a method with
        // a `Callable`-typed decorator" in `callables_as_descriptors.md` for the
        // extended explanation.
        let inferred_ty = propagatable_kind
            .and_then(|kind| propagate_callable_kind(db, env, return_ty, kind))
            .unwrap_or(return_ty);

        if let Some(decorated_function) = decorated_function
            && let Some(decorator_bindings) = decorator_bindings.as_ref()
            && self
                .context
                .is_lint_enabled(&DYNAMIC_FUNCTION_DECORATOR_RETURN)
            && inferred_ty.is_equivalent_to(db, env, Type::any())
            && !decorated_ty.is_equivalent_to(db, env, Type::any())
        {
            report_dynamic_function_decorator_return(
                &self.context,
                decorator_node,
                decorated_ty,
                decorator_bindings,
                decorated_function,
                inferred_ty,
            );
        }

        inferred_ty
    }

    fn defer_decorator_call(&mut self, decorator: &ast::Decorator, input_ty: Type<'db>) {
        // We validate deferred decorator applications after inference only to report call errors,
        // such as incompatible argument types or missing arguments. `@no_type_check` suppresses
        // these errors. Skip recording the calls here because the enclosing scope's post-inference
        // diagnostic context does not inherit this definition-local flag.
        if !self
            .inference_flags()
            .contains(InferenceFlags::IN_NO_TYPE_CHECK)
        {
            self.deferred_decorator_calls
                .push(((&decorator.expression).into(), input_ty));
        }
    }

    #[expect(clippy::too_many_arguments)]
    fn infer_and_try_call_dunder(
        &mut self,
        object: Type<'db>,
        name: &str,
        lookup_policy: MemberLookupPolicy,
        ast_arguments: ArgumentsIter<'_>,
        argument_types: &mut CallArguments<'_, 'db>,
        infer_argument_ty: &mut dyn FnMut(&mut Self, ArgExpr<'db, '_>) -> Type<'db>,
        call_expression_tcx: TypeContext<'db>,
    ) -> Result<Bindings<'db>, CallDunderError<'db>> {
        let db = self.db();
        let env = self.program_environment();
        let member = object.member_lookup_with_policy(db, env, name, lookup_policy);
        self.infer_and_try_call_dunder_member(
            member,
            ast_arguments,
            argument_types,
            infer_argument_ty,
            call_expression_tcx,
        )
    }

    fn infer_and_try_call_dunder_member(
        &mut self,
        member: PlaceAndQualifiers<'db>,
        ast_arguments: ArgumentsIter<'_>,
        argument_types: &mut CallArguments<'_, 'db>,
        infer_argument_ty: &mut dyn FnMut(&mut Self, ArgExpr<'db, '_>) -> Type<'db>,
        call_expression_tcx: TypeContext<'db>,
    ) -> Result<Bindings<'db>, CallDunderError<'db>> {
        let db = self.db();
        let env = self.program_environment();
        match member.place {
            Place::Defined(DefinedPlace {
                ty: dunder_callable,
                definedness: boundness,
                provenance,
                ..
            }) => {
                let bindings = self
                    .bindings_for_call(dunder_callable, None)
                    .match_parameters(db, env, argument_types);

                let bindings = self
                    .infer_and_check_argument_types(
                        ast_arguments,
                        argument_types,
                        infer_argument_ty,
                        bindings,
                        call_expression_tcx,
                    )
                    .map_err(|CallError(error, bindings)| {
                        CallDunderError::CallError(error, bindings, provenance)
                    })?
                    .into_bindings();

                if boundness == Definedness::PossiblyUndefined {
                    return Err(CallDunderError::PossiblyUnbound {
                        bindings: Box::new(bindings),
                        unbound_on: None,
                    });
                }
                Ok(bindings)
            }
            Place::Undefined => Err(CallDunderError::MethodNotAvailable),
        }
    }

    /// Returns the maximum number of fixpoint iterations to perform when inferring this generic call.
    fn fixpoint_iteration_limit(
        &self,
        binding: &CallableBinding<'db>,
        overload: &Binding<'db>,
        arguments: &CallArguments<'_, 'db>,
        generic_arguments: &mut [bool],
    ) -> Option<usize> {
        let db = self.db();
        let env = self.program_environment();
        let generic_context = overload.signature.generic_context?;
        let inferable = generic_context.inferable_typevars(db);
        let receiver_offset = usize::from(binding.bound_type.is_some());
        let mut occurrences = 0;
        let mut can_skip_fixpoint = true;
        let mut seen = HashSet::new();

        for (index, matched) in overload.argument_matches().iter().enumerate() {
            let argument_index = index.checked_sub(receiver_offset);
            if argument_index.is_some_and(|index| arguments.is_variadic(index)) {
                can_skip_fixpoint = false;
                continue;
            }

            for parameter in &matched.parameters {
                let ty = overload.signature.parameters()[parameter.index].annotated_type();
                let count = inferable_typevar_occurrences(db, env, ty, inferable);
                if count == 0 {
                    continue;
                }

                if let Some(index) = argument_index {
                    generic_arguments[index] = true;
                    occurrences += count;
                }

                // If every type variable is unconstrained and occurs only once, each argument can
                // be inferred independently, and so we can skip fixpoint iteration.
                //
                // Note that even a call with a single `x: list[T]` parameter may require fixpoint
                // iteration, as a given list element may be influenced by its siblings, hence we
                // limit this optimization to bare type variable occurrences.
                can_skip_fixpoint = can_skip_fixpoint
                    && ty.as_typevar().is_some_and(|var| {
                        var.typevar(db).is_simple(db) && seen.insert(var.identity(db))
                    });
            }
        }

        Some(if can_skip_fixpoint { 0 } else { occurrences })
    }

    fn infer_and_check_argument_types<'args, 'call>(
        &mut self,
        ast_arguments: ArgumentsIter<'_>,
        argument_types: &'args mut CallArguments<'call, 'db>,
        infer_argument_ty: &mut dyn FnMut(&mut Self, ArgExpr<'db, '_>) -> Type<'db>,
        mut bindings: Bindings<'db>,
        call_expression_tcx: TypeContext<'db>,
    ) -> Result<CallArgumentInference<'args, 'call, 'db>, CallError<'db>> {
        const MAX_LITERAL_NARROWING_TARGETS: usize = 64;

        let db = self.db();
        let constraints = ConstraintSetBuilder::new();
        let env = self.program_environment();

        // Keep track of which arguments match generic parameters.
        let mut generic_arguments = SmallVec::<[bool; 8]>::with_capacity(argument_types.len());
        generic_arguments.resize(argument_types.len(), false);

        let mut fixpoint_iteration_limit = 0;
        let mut has_generic_context = false;
        let mut overload_candidates = OverloadSet::new();

        // Compute the upper bound on fixpoint iteration, based on the maximum number of inferable
        // typevar occurrences across all overload candidates. Note that the set of overload candidates
        // stays stable across all iterations.
        bindings.visit_type_context_callables(&mut |binding| {
            let candidate_overload_indices =
                binding.candidate_overload_indices(db, env, argument_types);

            for overload_index in &candidate_overload_indices {
                let overload = &binding.overloads()[*overload_index];
                if let Some(limit) = self.fixpoint_iteration_limit(
                    binding,
                    overload,
                    argument_types,
                    &mut generic_arguments,
                ) {
                    has_generic_context = true;
                    fixpoint_iteration_limit = fixpoint_iteration_limit.max(limit);
                }
            }

            overload_candidates.push(candidate_overload_indices);
        });

        let generic_arguments: SmallVec<_> = generic_arguments
            .into_iter()
            .enumerate()
            .filter_map(|(index, is_generic)| is_generic.then_some(index))
            .collect();

        // This method is faced with the difficult task of determining which subset of the type
        // context to provide to the given generic call when the type context forms a union type.
        // Naively, you might assume that the entire union would provide the most information to
        // the constraint solver, and thus allow us to choose the most compatible specialization.
        // For simple calls, this seems to work well:
        //
        // ```py
        // def _(i: int):
        //     x: int | None = copy(i)
        // ```
        //
        // In the above example, providing the entire union to the constraint solver generates the
        // constraints `int <: T@copy <: int | None`, when combined with the argument constraints.
        // The constraint solver then chooses the solution `T = int`, which seems clearly the
        // intended specialization for the call. The problem, of course, arises with expressions
        // that require type context:
        //
        // ```py
        // class A(TypedDict):
        //     x: list[int]
        //
        // class B(TypedDict):
        //     x: list[str]
        //
        // class C(TypedDict):
        //     x: float
        //
        // def make_list[T](x: T) -> list[T]: ...
        //
        // def _():
        //     x: list[A] | list[B] | list[C] = make_list({"x": []})
        //     reveal_type(x)  # revealed: list[A] | list[B]
        // ```
        //
        // In the above example, providing the union as type context for the call would allow us
        // to infer `A | B` for the dictionary literal. However, this leads to an unsatisfiable set
        // of constraints `((T = A) OR (T = B) OR (T = C)) AND (A | B <: T)`, as we have lost the
        // correlation between the dictionary literal type and the member of the type context it
        // was inferred against.
        //
        // Instead, we treat each member of the type context as a distinct instantiation of the
        // generic call using that member as type context, allowing us to validate the dictionary
        // literal against each candidate `TypedDict` separately. We thus validate two distinct
        // specializations, `T = A` and `T = B`, allowing us to infer `list[A] | list[B]` for
        // the call expression. We term this process a _rank-1 expansion_.
        //
        // Unfortunately, the rank-1 expansion may not be enough to choose a compatible
        // specialization. Instead, we may need to infer the call against an arbitrary subset of
        // the union:
        //
        // ```py
        // def make_list_pair[T, U](x: T, y: U) -> list[T] | list[U]: ...
        //
        // def _(f: float):
        //     x: list[A] | list[B] | list[C] = make_list_pair({"x": []}, {"x": f})
        //     reveal_type(x)  # revealed: list[A] | list[B] | list[C]
        // ```
        //
        // Notice that the above example requires a _rank-2_ expansion to infer the union of the
        // two valid specializations for the call, `list[A] | list[C]` and `list[B] | list[C]`.
        //
        // However, performing expansion attempts to arbitrarily sized subsets of the union
        // is unfeasible in practice due to combinatorial explosion, and so if the rank-1 expansion
        // fails we simply fall back to inferring against the entire union (i.e., the rank-n
        // expansion). This can lead to less correlated results for generic calls that themselves
        // return a union.
        let narrow_targets = call_expression_tcx
            .narrow_targets(db, env)
            // We only need to attempt narrowing on generic calls, otherwise the type
            // context has no effect.
            .filter(|_| has_generic_context)
            // Infer `field(..)` calls with the full type context, to prevent inferring
            // unions like `Field[str] | Field[None]` from a `value: str | None = ...`
            // type context. This allows the field's metadata to be accurately retained.
            .filter(|_| {
                !self
                    .dataclass_field_specifiers
                    .contains(&bindings.callable_type())
            })
            .unwrap_or_default();

        let is_concrete_literal = |ty: &Type<'db>| {
            ty.as_literal_value()
                .is_some_and(|value| !value.is_literal_string())
        };

        let literal_targets = narrow_targets.iter().copied().filter(is_concrete_literal);
        let literal_count = literal_targets.clone().count();
        let should_group_literals = literal_count > MAX_LITERAL_NARROWING_TARGETS;

        // Enable the expression cache if we are going to perform multi-inference.
        let teardown_expression_cache = if fixpoint_iteration_limit > 0
            || requires_overload_evaluation(&overload_candidates)
            || narrow_targets.len() > 1
        {
            self.setup_expression_cache()
        } else {
            false
        };

        let mut infer_and_check_argument_types =
            |builder: &mut Self,
             arguments: &mut CallArguments<'call, 'db>,
             bindings: &mut Bindings<'db>,
             tcx,
             narrowing| {
                if fixpoint_iteration_limit == 0 {
                    builder.infer_and_check_argument_types_simple(
                        ast_arguments.clone(),
                        arguments,
                        infer_argument_ty,
                        bindings,
                        &constraints,
                        tcx,
                        &overload_candidates,
                        narrowing,
                    )
                } else {
                    builder.infer_and_check_argument_types_unified(
                        &ast_arguments,
                        arguments,
                        infer_argument_ty,
                        bindings,
                        &constraints,
                        tcx,
                        &generic_arguments,
                        fixpoint_iteration_limit,
                        &overload_candidates,
                        narrowing,
                    )
                }
            };

        // TODO: For performance reasons, we currently only perform a full union retry for generic
        // calls in an annotated assignment. This can lead to overly narrow inference results
        // for generic calls in other contexts.
        let should_retry_union = call_expression_tcx.is_from_annotated_assignment();

        // Prefer narrowing to concrete subsets of the declared union, unless a dynamic member was
        // inferred directly in a previous round of fixpoint iteration.
        let is_eligible = |ty: &Type<'db>| call_expression_tcx.is_inferred() || !ty.is_dynamic();
        let eligible_targets = narrow_targets.iter().copied().filter(is_eligible);
        let eligible_union = if should_retry_union && !narrow_targets.iter().all(is_eligible) {
            Some(UnionType::from_elements(db, env, eligible_targets.clone()))
        } else {
            None
        };

        let is_compatible_target = |target| {
            bindings.satisfies(|overload| {
                let inferable = overload
                    .signature
                    .generic_context
                    .map(|generic_context| generic_context.inferable_typevars(db))
                    .unwrap_or(TypeVarSet::None);

                overload
                    .return_ty
                    .when_assignable_to_owned(db, env, target, inferable)
                    .query(|_, when| !when.is_never_satisfied(db, env, inferable))
            })
        };

        let mut try_infer = |target_ty| {
            let mut speculative_builder = self.speculate();
            let mut speculative_bindings = bindings.clone();
            let mut speculative_argument_types = argument_types.clone();

            infer_and_check_argument_types(
                &mut speculative_builder,
                &mut speculative_argument_types,
                &mut speculative_bindings,
                call_expression_tcx.with_expected_type(Some(target_ty)),
                true,
            )
            .ok()?;

            // Nested calls can return recovery types after binding fails. Those types can make
            // this call appear compatible with the target, but do not justify committing to it.
            if speculative_builder.context.has_failed_call() {
                return None;
            }

            Some((
                speculative_bindings,
                speculative_argument_types,
                speculative_builder,
            ))
        };

        let mut wide_matches = Vec::new();
        let mut is_compatible_with_expected_ty = None;
        let mut try_narrow = |target_ty: Type<'db>| {
            // Preserve results that were already inferred directly in a previous round of iteration,
            // even if they aren't strictly compatible with a single member of the union, to avoid
            // unnecessary narrowing.
            //
            // For performance reasons, we cannot perform narrowing attempts to arbitrary subsets
            // of the target union. However, inference attempts with partial or even disjoint type
            // context may allow a nested generic call to return a valid result that spans multiple
            // members of the full target union without explicitly providing that subset of the
            // union as type context, which we take advantage of here.
            let expected_ty = call_expression_tcx.expected_type()?;
            let compatible_ty = if call_expression_tcx.is_inferred() {
                expected_ty
            } else {
                target_ty
            };

            // If there is a possibility that we will retry inference against the full declared
            // union, we must attempt to narrow to all eligible members whenever the call's return
            // type is compatible with the full union.
            let return_matches_target = if should_retry_union {
                *is_compatible_with_expected_ty
                    .get_or_insert_with(|| is_compatible_target(expected_ty))
            } else {
                is_compatible_target(compatible_ty)
            };
            if !return_matches_target {
                return None;
            }

            let is_unrelated_to_target_ty = |ty: Type<'db>| {
                ty.as_nominal_instance()
                    .zip(target_ty.as_nominal_instance())
                    .is_some_and(|(ty, target)| ty.has_unrelated_class(db, target))
            };

            // Skip any target members that are unrelated to the return type, and so cannot be
            // used to specialize it, even if partially.
            if should_retry_union && target_ty.is_nominal_instance() {
                let mut all_unrelated = true;
                bindings.visit_overload_set(&overload_candidates, &mut |overload, _| {
                    all_unrelated = all_unrelated && is_unrelated_to_target_ty(overload.return_ty);
                });

                if all_unrelated {
                    return None;
                }
            }

            // Attempt to infer the argument types using the target type context.
            let attempt = try_infer(target_ty)?;
            let return_ty = attempt.0.return_type(db, env);
            if return_ty.is_assignable_to(db, env, compatible_ty) {
                // Successfully inferred a result compatible with the type context.
                return Some(attempt);
            }

            // If we fail to narrow to the chosen union member but the resulting type is assignable
            // to the full declared union, the inference attempt may have exposed gradual argument
            // evidence or an unconstrained type variable that was hidden by other attempts.
            //
            // For example, a gradual argument type can lead to overly narrow results when
            // expanding a call across individual members of the declared union:
            //
            // ```py
            // def combine[T, U](x: T, y: U) -> T | U: ...
            //
            // def _(a: Any):
            //     x: int | None = combine(a, None)
            // ```
            //
            // A naive expansion of the call above would produce `None`, as the gradual argument
            // can materialize to `Never` to permit the narrowing to a single union member. While
            // this is a valid specialization for the call under gradual assignability, it is
            // overly aggressive and generally unsound.
            //
            // Notice that when attempting to narrow to `int`, we infer the wider type `Any | None`
            // due to the concrete `None` argument. If this newly discovered inference does not
            // end up being redundant with other narrowing attempts, we later use it as evidence
            // that our expansion targets are too narrow and retry against the wider union, hence
            // why we keep track of it here.
            if should_retry_union
                && return_ty.is_assignable_to(db, env, eligible_union.unwrap_or(expected_ty))
                // Note that in some cases, a given member provides no useful constraints to the
                // call, leading to an unspecialized inference result which should not be
                // considered evidence to widen the call. Hence we ignore results which cannot
                // have been specialized by the target member.
                //
                // TODO: Though these checks often avoid unnecessary widening in practice,
                // neither disjointness nor unrelatedness is the correct operation to check here.
                // The inferred return type may remain unspecialized despite being related to
                // the target type, e.g., if the target type is an arbitrary subtype of the
                // declared return type.
                && !is_unrelated_to_target_ty(return_ty)
                && !return_ty.is_disjoint_from(db, env, target_ty)
            {
                wide_matches.push(return_ty);
            }
            None
        };

        let mut narrowed = eligible_targets
            // Avoid expanding a very large union of literals.
            .filter(|ty| !should_group_literals || !is_concrete_literal(ty))
            .filter_map(&mut try_narrow)
            .collect::<Vec<_>>();

        // Note that we do not attempt to narrow to arbitrary subsets of the target union
        // in general due to the exponential explosion that would produce. However, we do
        // specifically attempt to narrow to a literal-valued subset of the union, due to
        // common patterns involving `Literal[...] | None`.
        if literal_count > 1
            && literal_count < narrow_targets.len()
            && (should_group_literals || narrowed.is_empty())
            && let Some(result) = try_narrow(UnionType::from_elements(db, env, literal_targets))
        {
            narrowed.push(result);
        }

        let retry_target = if narrowed.is_empty() {
            // We also perform a single narrowing attempt to the concrete subset of the declared
            // union, preventing a single `Any` member from leading to less precise results.
            eligible_union.filter(|ty| ty.is_union())
        } else if !wide_matches.is_empty() {
            // If any narrowing attempt exposed wider inference evidence that is not redundant
            // with other narrowing attempts, we retry against the full union.
            //
            // Note that in principle we should instead fall back to performing a _rank-2_
            // expansion here, that is, to narrow to every two-member subset of the union, but
            // we avoid doing so for performance reasons.
            let expansion_results = UnionType::from_elements(
                db,
                env,
                narrowed
                    .iter()
                    .map(|(bindings, _, _)| bindings.return_type(db, env)),
            );

            // Inferring a call against multiple members of the declared union can result in the
            // same concrete type for each attempt. As such, we only perform the retry if we
            // discovered new inference evidence from a given narrowing attempt.
            if wide_matches
                .into_iter()
                .any(|ty| !ty.is_redundant_with(db, env, expansion_results))
            {
                eligible_union.or(call_expression_tcx.expected_type())
            } else {
                None
            }
        } else {
            None
        };

        if let Some(target) = retry_target
            && let Some(attempt) = try_infer(target)
            // If the solver performed a diagnostic fallback during the retry attempt, we prefer
            // the individual member specializations.
            && (narrowed.is_empty() || !attempt.0.ignored_declared_constraints())
            && attempt
                .0
                .return_type(db, env)
                .is_assignable_to(db, env, target)
        {
            narrowed = vec![attempt];
        }

        let mut narrowed = narrowed.into_iter();
        let result = match narrowed.next() {
            Some((narrowed_bindings, narrowed_arguments, builder)) if narrowed.len() > 0 => {
                // If there are multiple applicable type contexts, infer the arguments without type
                // context as the default inference.
                for (index, argument) in ast_arguments.enumerate() {
                    if !argument.is_variadic() {
                        let ty = infer_argument_ty(
                            self,
                            (index, argument.value(), TypeContext::default()),
                        );
                        argument_types.insert_type(index, TypeContext::default(), ty);
                    }
                }

                self.union_expected_types(&builder.expected_types);

                Ok(CallArgumentInference {
                    first: (narrowed_bindings, Cow::Owned(narrowed_arguments)),
                    rest: narrowed
                        .map(|(bindings, arguments, builder)| {
                            self.union_expected_types(&builder.expected_types);
                            (bindings, Cow::Owned(arguments))
                        })
                        .collect(),
                })
            }

            Some((bindings, arguments, builder)) => {
                *argument_types = arguments;
                self.extend(builder);
                Ok(CallArgumentInference::new(bindings, argument_types))
            }

            None => {
                // Infer against the entire union as a fallback.
                //
                // TODO: We could also attempt an inference without type context, but this
                // leads to similar performance issues.
                match infer_and_check_argument_types(
                    self,
                    argument_types,
                    &mut bindings,
                    call_expression_tcx,
                    false,
                ) {
                    Ok(()) => Ok(CallArgumentInference::new(bindings, argument_types)),
                    Err(error) => Err(CallError(error, Box::new(bindings))),
                }
            }
        };

        if teardown_expression_cache {
            self.teardown_expression_cache();
        }

        result
    }

    #[expect(clippy::too_many_arguments)]
    fn infer_and_check_argument_types_simple<'call>(
        &mut self,
        ast_arguments: ArgumentsIter<'_>,
        argument_types: &mut CallArguments<'call, 'db>,
        infer_argument_ty: &mut dyn FnMut(&mut Self, ArgExpr<'db, '_>) -> Type<'db>,
        bindings: &mut Bindings<'db>,
        constraints: &ConstraintSetBuilder<'db>,
        call_expression_tcx: TypeContext<'db>,
        candidates: &OverloadSet,
        narrowing: bool,
    ) -> Result<(), CallErrorKind> {
        let db = self.db();
        let env = self.program_environment();
        let requires_overload_evaluation = requires_overload_evaluation(candidates);
        let arguments_tcx = self.collect_call_arguments_type_context(
            argument_types,
            bindings,
            requires_overload_evaluation.then_some(candidates),
            constraints,
            call_expression_tcx,
        );

        // If we are not inferring against multiple overloads, we can infer the arguments
        // and check the binding directly.
        if !requires_overload_evaluation {
            self.infer_all_argument_types(
                ast_arguments,
                argument_types,
                &arguments_tcx,
                infer_argument_ty,
                CallArgumentInferenceMode::commit_for(candidates, narrowing),
            );

            return bindings.check_types_impl(
                db,
                env,
                constraints,
                argument_types,
                call_expression_tcx,
                &self.dataclass_field_specifiers,
                CheckTypesMode::Finalize,
            );
        }

        // Otherwise, we first infer the argument types speculatively.
        let mut speculative_builder = self.speculate();
        let mut checked_argument_types = argument_types.clone();
        speculative_builder.infer_all_argument_types(
            ast_arguments.clone(),
            &mut checked_argument_types,
            &arguments_tcx,
            infer_argument_ty,
            // If there are multiple matching overloads, we will re-infer with the final set
            // of matching overloads after overload evaluation, and so can avoid the default
            // inference here.
            CallArgumentInferenceMode::Speculate,
        );

        let result = bindings.check_types_impl(
            db,
            env,
            constraints,
            &checked_argument_types,
            call_expression_tcx,
            &self.dataclass_field_specifiers,
            CheckTypesMode::Finalize,
        );

        // And re-infer argument types after overload evaluation, ensuring that only
        // inferred types and diagnostics from matching overloads are preserved.
        let arguments_tcx = self.collect_call_arguments_type_context(
            &checked_argument_types,
            bindings,
            None,
            constraints,
            call_expression_tcx,
        );
        self.infer_all_argument_types(
            ast_arguments,
            argument_types,
            &arguments_tcx,
            infer_argument_ty,
            CallArgumentInferenceMode::Commit,
        );
        self.union_expected_types(&speculative_builder.expected_types);

        result
    }

    /// Infer generic call arguments under fixpoint iteration, allowing arguments to contribute
    /// type context constraints to other siblings.
    #[expect(clippy::too_many_arguments)]
    fn infer_and_check_argument_types_unified(
        &mut self,
        ast_arguments: &ArgumentsIter<'_>,
        argument_types: &mut CallArguments<'_, 'db>,
        infer_argument_ty: &mut dyn FnMut(&mut Self, ArgExpr<'db, '_>) -> Type<'db>,
        bindings: &mut Bindings<'db>,
        constraints: &ConstraintSetBuilder<'db>,
        call_expression_tcx: TypeContext<'db>,
        generic_arguments: &SmallVec<[usize; 4]>,
        fixpoint_iteration_limit: usize,
        candidates: &OverloadSet,
        narrowing: bool,
    ) -> Result<(), CallErrorKind> {
        let db = self.db();
        let requires_overload_evaluation = requires_overload_evaluation(candidates);

        let mut arguments_tcx = self.collect_call_arguments_type_context(
            argument_types,
            bindings,
            Some(candidates),
            constraints,
            call_expression_tcx,
        );

        let mut iteration = 0;
        let mut next_bindings = bindings.clone();
        let mut prev_argument_types = Cow::Borrowed(&*argument_types);

        let (converged_builder, converged_argument_types) = loop {
            let mut next_argument_types = argument_types.clone();

            // Infer the argument types for the current iteration.
            let mut speculative_builder = self.speculate();
            speculative_builder.infer_all_argument_types(
                ast_arguments.clone(),
                &mut next_argument_types,
                &arguments_tcx,
                infer_argument_ty,
                if requires_overload_evaluation {
                    // If there are multiple matching overloads, we will re-infer with the final set
                    // of matching overloads after overload evaluation, and so can avoid the default
                    // inference here.
                    CallArgumentInferenceMode::Speculate
                } else {
                    CallArgumentInferenceMode::commit_for(candidates, narrowing)
                },
            );

            let inferred_types_converged = next_argument_types
                .inferred_types_equal_at(&prev_argument_types, generic_arguments);

            // The first iteration starts with unchecked bindings. Later iterations can
            // reuse the last check if the argument types have converged.
            if iteration > 0 {
                if inferred_types_converged {
                    break (speculative_builder, next_argument_types);
                }
                next_bindings = bindings.clone();
            }

            let _ = next_bindings.check_types_impl(
                db,
                self.program_environment(),
                constraints,
                &next_argument_types,
                call_expression_tcx,
                &self.dataclass_field_specifiers,
                CheckTypesMode::Provisional,
            );

            // The number of occurrences of inferable typevars forms an upper bound for the number
            // of fixpoint iterations, and so if the types have converged, or we have reached the
            // upper bound, we are done.
            if inferred_types_converged || iteration == fixpoint_iteration_limit {
                break (speculative_builder, next_argument_types);
            }

            // Collect the argument constraints based on the newly inferred types.
            let next_arguments_tcx = self.collect_call_arguments_type_context(
                &next_argument_types,
                &next_bindings,
                Some(candidates),
                constraints,
                call_expression_tcx,
            );

            // If the argument constraints have converged, the inferred types will be identical,
            // and so we can exit early.
            if generic_arguments
                .iter()
                .all(|&index| arguments_tcx.get(index) == next_arguments_tcx.get(index))
            {
                break (speculative_builder, next_argument_types);
            }

            iteration += 1;
            arguments_tcx = next_arguments_tcx;
            prev_argument_types = Cow::Owned(next_argument_types);
        };

        // Discard any non-matching constructors overloads now that the inferred types have converged.
        let result = next_bindings.finalize_argument_inference(
            db,
            self.program_environment(),
            &converged_argument_types,
            &self.dataclass_field_specifiers,
        );

        // If the set of candidate bindings contained multiple matching overloads, re-infer the argument
        // types against the final set of matching overloads, such that only the relevant diagnostics
        // and inferred types are preserved.
        if requires_overload_evaluation {
            let arguments_tcx = self.collect_call_arguments_type_context(
                &converged_argument_types,
                &next_bindings,
                None,
                constraints,
                call_expression_tcx,
            );

            self.infer_all_argument_types(
                ast_arguments.clone(),
                argument_types,
                &arguments_tcx,
                infer_argument_ty,
                CallArgumentInferenceMode::Commit,
            );

            self.union_expected_types(&converged_builder.expected_types);
        } else {
            // Otherwise, we can simply use the newly inferred types.
            *argument_types = converged_argument_types;
            self.extend(converged_builder);
        }

        *bindings = next_bindings;
        result
    }

    /// Collects the type contexts used to infer the arguments of a call expression.
    fn collect_call_arguments_type_context<'bindings>(
        &self,
        argument_types: &CallArguments<'_, 'db>,
        bindings: &'bindings Bindings<'db>,
        candidates: Option<&'bindings OverloadSet>,
        constraints: &ConstraintSetBuilder<'db>,
        call_expression_tcx: TypeContext<'db>,
    ) -> SmallVec<[Option<MatchingArgumentTypeContext<'db>>; 2]> {
        let db = self.db();
        let env = self.program_environment();

        // Collect the set of candidate overloads and bindings.
        let mut overloads_with_binding = SmallVec::<[_; 1]>::new();
        if let Some(candidates) = candidates {
            let count = candidates.iter().map(SmallVec::len).sum();
            overloads_with_binding.reserve_exact(count);
        }
        let mut add_overload = |overload, binding| {
            overloads_with_binding.push((overload, binding, ArgumentContextCache::default()));
        };
        if let Some(candidates) = candidates {
            bindings.visit_overload_set(candidates, &mut add_overload);
        } else {
            bindings.visit_type_context_callables(&mut |binding| {
                let mut matches = binding.matching_overloads().peekable();
                if matches.peek().is_some() {
                    for (_, overload) in matches {
                        add_overload(overload, binding);
                    }
                } else if let Some(overload) = binding.best_failing_overload() {
                    // Infer argument types against the best failing overload for better diagnostics.
                    add_overload(overload, binding);
                }
            });
        }

        // Collect the type context of each argument from each matching overload.
        (0..argument_types.len())
            .map(|argument_index| {
                if argument_types.is_variadic(argument_index) {
                    return None;
                }

                let contexts = overloads_with_binding
                    .iter()
                    .map(|(overload, binding, cache)| {
                        overload.argument_type_context(
                            db,
                            env,
                            constraints,
                            binding,
                            argument_types,
                            argument_index,
                            call_expression_tcx,
                            cache,
                        )
                    });
                Some(match contexts.exactly_one() {
                    Ok(context) => MatchingArgumentTypeContext::Unique(context),
                    Err(contexts) => MatchingArgumentTypeContext::Many(contexts.collect()),
                })
            })
            .collect()
    }

    /// Infers every call argument using the provided set of type context.
    fn infer_all_argument_types(
        &mut self,
        ast_arguments: ArgumentsIter<'_>,
        argument_types: &mut CallArguments<'_, 'db>,
        arguments_tcx: &[Option<MatchingArgumentTypeContext<'db>>],
        infer_argument_ty: &mut dyn FnMut(&mut Self, ArgExpr<'db, '_>) -> Type<'db>,
        mode: CallArgumentInferenceMode,
    ) {
        let insert_argument_ty =
            |argument_index,
             inferred_ty,
             argument_tcx: &Option<ArgumentTypeContext<'db>>,
             argument_types: &mut CallArguments<'_, 'db>| {
                if let Some(argument_tcx) = argument_tcx {
                    argument_tcx.insert_inferred_type_into(
                        argument_types,
                        argument_index,
                        inferred_ty,
                    );
                } else {
                    argument_types.insert_type(argument_index, TypeContext::default(), inferred_ty);
                }
            };

        for (argument_index, ast_argument) in ast_arguments.enumerate() {
            // Splatted arguments are inferred before parameter matching to
            // determine their length.
            //
            // TODO: Re-infer splatted arguments with their type context.
            if ast_argument.is_variadic() {
                continue;
            }
            let ast_argument = ast_argument.value();

            let Some(argument_tcx) = &arguments_tcx[argument_index] else {
                continue;
            };

            match argument_tcx {
                MatchingArgumentTypeContext::Unique(argument_tcx) => {
                    let tcx = argument_tcx.map_or_default(ArgumentTypeContext::type_context);
                    let had_failed_call = self.context.has_failed_call();
                    let inferred_ty = infer_argument_ty(self, (argument_index, ast_argument, tcx));
                    // If this parameter cannot constrain the call's specialization and its
                    // context is independent of the proposed return type, then keep its
                    // diagnostics, but do not let its recovery invalidate union narrowing.
                    if !had_failed_call
                        && self.context.has_failed_call()
                        && matches!(mode, CallArgumentInferenceMode::CommitSingleSignature)
                        && let Some(ArgumentTypeContext::Standard {
                            raw_parameter_type, ..
                        }) = *argument_tcx
                        && !any_over_type_expanding_aliases(
                            self.db(),
                            self.program_environment(),
                            raw_parameter_type,
                            Type::is_type_var,
                        )
                    {
                        self.context.clear_failed_call();
                    }
                    insert_argument_ty(argument_index, inferred_ty, argument_tcx, argument_types);
                }

                MatchingArgumentTypeContext::Many(argument_tcx) => {
                    // TODO: Preserve failed-call information for each inferred argument type so
                    // union narrowing and overload resolution can reject candidates that depend
                    // on error recovery.
                    // https://github.com/astral-sh/ruff/pull/27942
                    let mut inferred_by_cache_key = FxHashMap::default();

                    // If there are multiple applicable type contexts and we are not in
                    // speculative mode, infer the argument without type context as the
                    // default inference.
                    if mode.requires_default_inference() {
                        let inferred_ty = infer_argument_ty(
                            self,
                            (argument_index, ast_argument, TypeContext::default()),
                        );

                        argument_types.insert_type(
                            argument_index,
                            TypeContext::default(),
                            inferred_ty,
                        );

                        inferred_by_cache_key.insert(None, inferred_ty);
                    }

                    // Cache expressions inferred across speculative inference attempts.
                    //
                    // This is important to avoid exponential blowup for deeply nested generic calls,
                    // as inner expressions are repeatedly inferred with the same type context.
                    let teardown_expression_cache = self.setup_expression_cache();

                    for argument_tcx in argument_tcx {
                        let inference_cache_key =
                            argument_tcx.map(ArgumentTypeContext::inference_cache_key);
                        if let Some(inferred_ty) =
                            inferred_by_cache_key.get(&inference_cache_key).copied()
                        {
                            // Even when the inference cache key is identical, this overload may later
                            // look up the inferred type through a different original `ParamSpec`
                            // annotation, so insert through its own context.
                            insert_argument_ty(
                                argument_index,
                                inferred_ty,
                                argument_tcx,
                                argument_types,
                            );

                            continue;
                        }

                        let tcx = argument_tcx.map_or_default(ArgumentTypeContext::type_context);

                        let mut speculative_builder = self.speculate();
                        let inferred_ty = infer_argument_ty(
                            &mut speculative_builder,
                            (argument_index, ast_argument, tcx),
                        );

                        insert_argument_ty(
                            argument_index,
                            inferred_ty,
                            argument_tcx,
                            argument_types,
                        );

                        inferred_by_cache_key.insert(inference_cache_key, inferred_ty);
                        self.union_expected_types(&speculative_builder.expected_types);
                    }

                    if teardown_expression_cache {
                        self.teardown_expression_cache();
                    }
                }
            }
        }
    }

    fn infer_maybe_standalone_statement(&mut self, statement: &ast::Stmt) {
        if let Some(standalone_statement) = self.index.try_statement(statement) {
            self.infer_standalone_statement_impl(standalone_statement);
        } else {
            self.infer_statement(statement);
        }
    }

    fn infer_standalone_statement_impl(&mut self, standalone_statement: Statement<'db>) {
        let types = infer_statement_types(self.db(), standalone_statement);
        self.extend_statement(&types);
    }

    fn infer_optional_expression(
        &mut self,
        expression: Option<&ast::Expr>,
        tcx: TypeContext<'db>,
    ) -> Option<Type<'db>> {
        expression.map(|expr| self.infer_expression(expr, tcx))
    }

    #[track_caller]
    fn infer_expression(&mut self, expression: &ast::Expr, tcx: TypeContext<'db>) -> Type<'db> {
        debug_assert!(
            !self.index.is_standalone_expression(expression),
            "Calling `self.infer_expression` on a standalone-expression \
            is not allowed because it can lead to double-inference. \
            Use `self.infer_standalone_expression` instead."
        );

        self.infer_expression_impl(expression, tcx)
    }

    fn infer_expression_with_state(
        &mut self,
        expression: &ast::Expr,
        tcx: TypeContext<'db>,
        state: DeferredExpressionState,
    ) -> Type<'db> {
        let previous_deferred_state = self.replace_deferred_state(state);
        let ty = self.infer_expression(expression, tcx);
        self.deferred_state = previous_deferred_state;
        ty
    }

    fn infer_maybe_standalone_expression(
        &mut self,
        expression: &ast::Expr,
        tcx: TypeContext<'db>,
    ) -> Type<'db> {
        if let Some(standalone_expression) = self.index.try_expression(expression) {
            self.infer_standalone_expression_impl(expression, standalone_expression, tcx)
        } else {
            self.infer_expression(expression, tcx)
        }
    }

    fn infer_expression_with_collection_literal_peer_context(
        &mut self,
        expression: &ast::Expr,
        tcx: TypeContext<'db>,
        peer_ty: Option<Type<'db>>,
    ) -> Type<'db> {
        self.infer_with_collection_literal_peer_context(expression, tcx, peer_ty, |builder, tcx| {
            builder.infer_expression(expression, tcx)
        })
    }

    fn infer_maybe_standalone_expression_with_collection_literal_peer_context(
        &mut self,
        expression: &ast::Expr,
        tcx: TypeContext<'db>,
        peer_ty: Option<Type<'db>>,
    ) -> Type<'db> {
        self.infer_with_collection_literal_peer_context(expression, tcx, peer_ty, |builder, tcx| {
            builder.infer_maybe_standalone_expression(expression, tcx)
        })
    }

    fn infer_with_collection_literal_peer_context(
        &mut self,
        expression: &ast::Expr,
        tcx: TypeContext<'db>,
        peer_ty: Option<Type<'db>>,
        mut infer_expression: impl FnMut(&mut Self, TypeContext<'db>) -> Type<'db>,
    ) -> Type<'db> {
        let db = self.db();
        let env = self.program_environment();
        let peer_tcx = if is_collection_literal(expression)
            && let Some(peer_ty) = peer_ty
            && prefer_collection_literal_peer_context(db, env, tcx)
        {
            TypeContext::new(Some(peer_ty), TypeContextKind::CollectionPeer)
        } else {
            return infer_expression(self, tcx);
        };

        self.infer_with_type_context_fallback(peer_tcx, tcx, infer_expression)
    }

    /// Tries `tcx`, retrying with `fallback_tcx` if inference reports diagnostics other than
    /// `allowed_lint`. Only the chosen attempt's types and diagnostics are retained.
    ///
    /// For a cast's value, the outer context can introduce errors by supplying parameter types to
    /// an unannotated lambda:
    ///
    /// ```py
    /// from typing import Callable, cast
    ///
    /// def convert(value: int) -> str:
    ///     return str(value)
    ///
    /// def callback() -> Callable[[int | None], str]:
    ///     return cast(Callable[[int | None], str], lambda value: convert(value))  # no diagnostic
    /// ```
    ///
    /// With the outer context, the lambda parameter has type `int | None`, so its call to `convert`
    /// produces an `invalid-argument-type` diagnostic. Retrying without that context leaves the
    /// parameter's type unknown, and the cast is neither redundant nor disjoint. Casts allow
    /// `redundant-cast` diagnostics from nested casts so that those warnings do not interrupt
    /// context propagation.
    fn infer_with_type_context_fallback(
        &mut self,
        tcx: TypeContext<'db>,
        fallback_tcx: TypeContext<'db>,
        mut infer_expression: impl FnMut(&mut Self, TypeContext<'db>) -> Type<'db>,
    ) -> Type<'db> {
        if tcx == fallback_tcx {
            return infer_expression(self, tcx);
        }

        // Cache nested expressions so retries do not lead to exponential inference work.
        let teardown_expression_cache = self.setup_expression_cache();
        let mut speculative_builder = self.speculate();
        let ty = infer_expression(&mut speculative_builder, tcx);

        // This context is only an inference hint. Discard it if inference reports a diagnostic
        // other than the explicitly allowed lint, then infer with the original context.
        let ty = if speculative_builder.context.has_diagnostics() {
            infer_expression(self, fallback_tcx)
        } else {
            self.extend(speculative_builder);
            ty
        };

        if teardown_expression_cache {
            self.teardown_expression_cache();
        }
        ty
    }

    #[track_caller]
    fn infer_standalone_expression(
        &mut self,
        expression: &ast::Expr,
        tcx: TypeContext<'db>,
    ) -> Type<'db> {
        let standalone_expression = self.index.expression(expression);
        self.infer_standalone_expression_impl(expression, standalone_expression, tcx)
    }

    fn infer_standalone_expression_impl(
        &mut self,
        expression: &ast::Expr,
        standalone_expression: Expression<'db>,
        tcx: TypeContext<'db>,
    ) -> Type<'db> {
        let types = infer_expression_types(self.db(), standalone_expression, tcx);
        self.extend_expression(types);

        // Instead of calling `self.expression_type(expr)` after extending here, we get
        // the result from `types` directly because we might be in cycle recovery where
        // `types.cycle_fallback_type` is `Some(fallback_ty)`, which we can retrieve by
        // using `expression_type` on `types`:
        types.expression_type(expression)
    }

    /// Infer the type of an expression.
    fn infer_expression_impl(
        &mut self,
        expression: &ast::Expr,
        tcx: TypeContext<'db>,
    ) -> Type<'db> {
        // A nominal target other than `tuple` supplies no element types to a tuple
        // literal. Drop it before the cache lookup so overloads expecting, for
        // example, `list[str]` and `list[bytes]` can share the same inference.
        let tcx = if expression.is_tuple_expr()
            && let Some(Type::NominalInstance(expected)) = tcx.expected_type()
            && !expected.is_exact_tuple()
        {
            tcx.with_expected_type(None)
        } else {
            tcx
        };

        let Some(expression_cache) = &self.expression_cache else {
            return self.infer_expression_uncached(expression, tcx);
        };

        // A matching string literal annotation suppresses promotion. A mismatched
        // string literal annotation only contributes an expected type for completions.
        let tcx = if let ast::Expr::StringLiteral(literal) = expression
            && let Some(expected) = tcx.expected_type().and_then(Type::as_string_literal)
            && literal.value.to_str() != expected.value(self.db())
            && !collects_expected_types(self.db(), self.file())
        {
            TypeContext::default()
        } else {
            tcx
        };

        // See if we already have a cached entry for this expression.
        let expression_key = expression.into();
        let cache_entry = expression_cache.borrow().get(expression_key, tcx).cloned();

        match cache_entry {
            Some(ExpressionCacheEntry::Small(ty)) => {
                self.store_expression_type(expression, ty);
                ty
            }

            Some(ExpressionCacheEntry::Full(inference)) => {
                let ty = inference.expression_type(expression_key);
                self.extend_expression_cache_entry(&inference);
                ty
            }

            _ => {
                // The expression is uncached, infer it independently and cache the inference results.
                let mut speculative_builder = self.speculate();
                let ty = speculative_builder.infer_expression_uncached(expression, tcx);
                let inference = speculative_builder.into_expression_cache_entry();

                let cached = if inference.is_single_expression(expression_key, ty) {
                    self.store_expression_type(expression, ty);
                    ExpressionCacheEntry::Small(ty)
                } else {
                    self.extend_expression_cache_entry(&inference);
                    ExpressionCacheEntry::Full(Rc::new(inference))
                };

                if let Some(expression_cache) = &self.expression_cache {
                    expression_cache
                        .borrow_mut()
                        .insert(expression_key, tcx, cached);
                }

                ty
            }
        }
    }

    fn infer_expression_uncached(
        &mut self,
        expression: &ast::Expr,
        tcx: TypeContext<'db>,
    ) -> Type<'db> {
        if let Some(target) = tcx.expected_type()
            && let Some(ty) = self.infer_type_form_contextual_expression(expression, target)
        {
            self.store_expression_type(expression, ty);
            return ty;
        }

        self.infer_value_expression_impl(expression, tcx)
    }

    /// Infer an expression without implicitly treating this root as a `TypeForm`.
    ///
    /// Child expressions still use their normal contextual inference, so the
    /// expression's existing bidirectional behavior is preserved.
    fn infer_value_expression_impl(
        &mut self,
        expression: &ast::Expr,
        tcx: TypeContext<'db>,
    ) -> Type<'db> {
        let db = self.db();
        let ty = match expression {
            ast::Expr::NoneLiteral(ast::ExprNoneLiteral {
                range: _,
                node_index: _,
            }) => Type::none(db, self.program_environment()),
            ast::Expr::NumberLiteral(literal) => self.infer_number_literal_expression(literal),
            ast::Expr::BooleanLiteral(literal) => self.infer_boolean_literal_expression(literal),
            ast::Expr::StringLiteral(literal) => self.infer_string_literal_expression(literal, tcx),
            ast::Expr::BytesLiteral(bytes_literal) => {
                self.infer_bytes_literal_expression(bytes_literal)
            }
            ast::Expr::FString(fstring) => self.infer_fstring_expression(fstring),
            ast::Expr::TString(tstring) => self.infer_tstring_expression(tstring),
            ast::Expr::EllipsisLiteral(literal) => self.infer_ellipsis_literal_expression(literal),
            ast::Expr::Tuple(tuple) => self.infer_tuple_expression(tuple, tcx),
            ast::Expr::List(list) => self.infer_list_expression(list, tcx),
            ast::Expr::Set(set) => self.infer_set_expression(set, tcx),
            ast::Expr::Dict(dict) => self.infer_dict_expression(dict, tcx),
            ast::Expr::Generator(generator) => self.infer_generator_expression(generator, tcx),
            ast::Expr::ListComp(listcomp) => {
                self.infer_list_comprehension_expression(listcomp, tcx)
            }
            ast::Expr::DictComp(dictcomp) => {
                self.infer_dict_comprehension_expression(dictcomp, tcx)
            }
            ast::Expr::SetComp(setcomp) => self.infer_set_comprehension_expression(setcomp, tcx),
            ast::Expr::Name(name) => {
                let ty = self.infer_name_expression(name);
                tcx.expected_type().map_or(ty, |target| {
                    self.specialize_generic_class_from_context(ty, target)
                })
            }
            ast::Expr::Attribute(attribute) => {
                let ty = self.infer_attribute_expression(attribute);
                tcx.expected_type().map_or(ty, |target| {
                    self.specialize_generic_class_from_context(ty, target)
                })
            }
            ast::Expr::UnaryOp(unary_op) => self.infer_unary_expression(unary_op),
            ast::Expr::BinOp(binary) => self.infer_binary_expression(binary, tcx),
            ast::Expr::BoolOp(bool_op) => self.infer_boolean_expression(bool_op, tcx),
            ast::Expr::Compare(compare) => self.infer_compare_expression(compare),
            ast::Expr::Subscript(subscript) => self.infer_subscript_expression(subscript),
            ast::Expr::Slice(slice) => self.infer_slice_expression(slice),
            ast::Expr::If(if_expression) => self.infer_if_expression(if_expression, tcx),
            ast::Expr::Lambda(lambda_expression) => {
                self.infer_lambda_expression(lambda_expression, tcx)
            }
            ast::Expr::Call(call_expression) => self.infer_call_expression(call_expression, tcx),
            ast::Expr::Starred(starred) => self.infer_starred_expression(starred, tcx),
            ast::Expr::Yield(yield_expression) => self.infer_yield_expression(yield_expression),
            ast::Expr::YieldFrom(yield_from) => self.infer_yield_from_expression(yield_from),
            ast::Expr::Await(await_expression) => {
                self.infer_await_expression(await_expression, tcx)
            }
            ast::Expr::Named(named) => self.infer_named_expression(named),
            ast::Expr::IpyEscapeCommand(_) => {
                todo_type!("Ipy escape command support")
            }
        };

        self.finish_expression_type(expression, ty, tcx)
    }

    /// Apply context before recording an inferred expression type.
    fn finish_expression_type(
        &mut self,
        expression: &ast::Expr,
        ty: Type<'db>,
        tcx: TypeContext<'db>,
    ) -> Type<'db> {
        let ty = if ty.only_return_estimates(self.db()) {
            ty.observe_return(
                self.db(),
                self.program_environment(),
                self.scope(),
                self.recursive_type_expression_definition(),
            )
        } else {
            ty
        };
        let ty = self.apply_type_context(expression, ty, tcx);
        self.store_expression_type(expression, ty);
        ty
    }

    /// Applies the provided type context to an already inferred type.
    fn apply_type_context(
        &mut self,
        expression: &ast::Expr,
        mut ty: Type<'db>,
        tcx: TypeContext<'db>,
    ) -> Type<'db> {
        let db = self.db();
        let env = self.program_environment();
        // Avoid promoting explicitly annotated literal values.
        if let Type::LiteralValue(literal) = ty
            && let Some(tcx) = tcx.expected_type()
            && let literal_tcx @ (Type::Union(_) | Type::LiteralValue(_)) = tcx
                .resolve_type_alias(db)
                .filter_union(db, env, |ty| ty.as_literal_value().is_some())
            && ty.is_assignable_to(db, env, literal_tcx)
        {
            ty = Type::LiteralValue(literal.to_unpromotable());
        }

        if let Some(tcx) = tcx.expected_type()
            && let Some(collection_def) = self.index.unannotated_collection_initializer(expression)
        {
            self.collection_use_constraints
                .entry(collection_def)
                .or_default()
                .insert(tcx);
        }

        ty
    }

    fn specialize_generic_class_from_callable_context(
        &self,
        class: ClassLiteral<'db>,
        target: Type<'db>,
    ) -> Option<Type<'db>> {
        let db = self.db();
        let env = self.program_environment();
        let ty = Type::ClassLiteral(class);

        // TODO: The constraint-set assignability rules should already be
        // able to determine that `list` (coerced into a callable) is assignable
        // to `Callable[[], list[str]]` when `_T@list = str`. However, when
        // comparing callables, if either is generic, we existentially quantify
        // away its typevars, transforming `∃ _T@list . _T@list = str` into
        // `always`. If we _didn't_ perform that quantification, we would have
        // the information we need to choose an appropriate specialization of
        // `list` given the type context, and we wouldn't have to duplicate all
        // of the logic below.

        let exactly_one_callable = |union: UnionType<'db>| {
            union
                .elements(db)
                .iter()
                .filter_map(|element| element.resolve_type_alias(db).as_callable())
                .exactly_one()
                .ok()
        };
        let target_callable = (match target.resolve_type_alias(db) {
            Type::Callable(callable) => Some(callable),
            Type::Union(union) => exactly_one_callable(union),
            _ => None,
        })?;

        // Callables made entirely of dynamic types provide no constraints for specializing the
        // class. The same is true for a parameterless context whose return type is an
        // unspecialized variable from an enclosing generic call.
        if target_callable.signatures(db).iter().all(|signature| {
            let parameters = signature.parameters().as_slice();
            (signature.return_ty.is_dynamic()
                && parameters
                    .iter()
                    .all(|parameter| parameter.annotated_type().is_dynamic()))
                || (parameters.is_empty()
                    && matches!(
                        signature.return_ty,
                        Type::Dynamic(DynamicType::UnspecializedTypeVar)
                    ))
        }) {
            return Some(ty);
        }
        let Some(class_generic_context) = class.generic_context(db) else {
            return Some(ty);
        };
        let Some(source_callable) = ty.try_upcast_to_callable(db, env) else {
            return Some(ty);
        };
        // The callable relation existentially solves variables bound by each signature. Keep
        // method-local constructor variables scoped there, but expose class variables to this
        // outer contextual-specialization solve.
        let source_callable = source_callable.map(|callable| {
            let signatures = CallableSignature::from_overloads(
                callable.signatures(db).overloads.iter().map(|signature| {
                    let signature_generic_context = signature.generic_context.and_then(|context| {
                        GenericContext::try_from_typevar_instances(
                            db,
                            env,
                            context.variables(db).filter(|typevar| {
                                !class_generic_context.contains(db, typevar.identity(db))
                            }),
                        )
                    });
                    Signature::new_generic(
                        signature_generic_context,
                        signature.parameters().clone(),
                        signature.return_ty,
                    )
                    .with_definition(signature.definition())
                }),
            );
            callable.with_signatures(db, signatures)
        });
        let inferable = class_generic_context.inferable_typevars(db);
        let constraints = ConstraintSetBuilder::new();
        let path_bounds = source_callable
            .to_type(db, env)
            .assignable_solutions_with_inferable(
                db,
                env,
                Type::Callable(target_callable),
                inferable,
            );
        let Solutions::Constrained(solutions) = path_bounds.solve(db, env, &constraints) else {
            return Some(ty);
        };

        let mut type_context_mappings: FxHashMap<BoundTypeVarIdentity<'db>, UnionAccumulator<'db>> =
            FxHashMap::default();
        for solution in solutions.into_vec() {
            for binding in solution.solved_typevars {
                let inferred_ty = binding
                    .solution
                    .filter_union(db, env, |ty| !ty.has_provisional_marker(db, env));
                if inferred_ty.has_provisional_marker(db, env) {
                    continue;
                }

                type_context_mappings
                    .entry(binding.bound_typevar.identity(db))
                    .and_modify(|existing| existing.add(db, env, inferred_ty))
                    .or_insert_with(|| UnionAccumulator::new(inferred_ty));
            }
        }

        if type_context_mappings.is_empty() {
            return Some(ty);
        }

        let type_context_mappings: FxHashMap<BoundTypeVarIdentity<'db>, Type<'db>> =
            type_context_mappings
                .into_iter()
                .map(|(identity, accumulator)| (identity, accumulator.into_type(db, env)))
                .collect();
        let specialized = Type::from(class.apply_specialization(db, |generic_context| {
            generic_context.specialize_recursive(
                db,
                generic_context
                    .variables(db)
                    .map(|typevar| type_context_mappings.get(&typevar.identity(db)).copied()),
            )
        }));
        if specialized.is_assignable_to(db, env, Type::Callable(target_callable)) {
            Some(specialized)
        } else {
            Some(ty)
        }
    }

    /// Specialize a bare generic class value based on type context.
    ///
    /// This allows `list` to be specialized to `list[str]` given the type context
    /// `type[list[str]]` or `Callable[[], list[str]]`.
    fn specialize_generic_class_from_context(&self, ty: Type<'db>, target: Type<'db>) -> Type<'db> {
        let db = self.db();
        let env = self.program_environment();

        let Type::ClassLiteral(class) = ty else {
            return ty;
        };

        if let Some(specialized) =
            self.specialize_generic_class_from_callable_context(class, target)
        {
            return specialized;
        }

        let matching_class_type = |target: Type<'db>| {
            let generic_alias = match target.resolve_type_alias(db) {
                Type::SubclassOf(subclass)
                    if let SubclassOfInner::Class(ClassType::Generic(alias)) =
                        subclass.subclass_of() =>
                {
                    alias
                }
                Type::GenericAlias(alias) => alias,
                _ => return None,
            };

            if class.as_static()? == generic_alias.origin(db) {
                Some(generic_alias)
            } else {
                None
            }
        };

        let class_type = match target.resolve_type_alias(db) {
            Type::Union(union) => union
                .elements(db)
                .iter()
                .filter_map(|element| matching_class_type(*element))
                .exactly_one()
                .ok(),
            target => matching_class_type(target),
        };

        class_type
            .map(Type::GenericAlias)
            .filter(|class_type| !class_type.has_provisional_marker(db, env))
            .unwrap_or(ty)
    }

    #[track_caller]
    fn store_expression_type(&mut self, expression: &ast::Expr, ty: Type<'db>) {
        if self
            .inference_flags()
            .contains(InferenceFlags::IN_RETURN_TYPE)
            && ty.is_return_trial()
            && let Some(d) = self.recursive_type_expression_definition()
            && let DefinitionKind::Function(f) = d.kind(self.db())
            && let Some(annotation) = f.node(self.module()).returns.as_deref()
        {
            self.store_type_expression_flags(annotation, TypeExpressionFlags::READ_RETURN_TRIAL);
        }
        let previous = self.expressions.insert(expression.into(), ty);
        assert_eq!(previous, None);
    }

    fn store_maybe_expected_type(
        &mut self,
        expression: impl Into<ExpressionNodeKey>,
        ty: Type<'db>,
    ) {
        // Cheaper check first so most queries never depend on the open-file state
        if !self.has_string_literal_completion_candidates(ty) {
            return;
        }

        self.store_expected_type(expression, ty);
    }

    fn store_expected_type(&mut self, expression: impl Into<ExpressionNodeKey>, ty: Type<'db>) {
        if !collects_expected_types(self.db(), self.file()) {
            return;
        }

        self.expected_types.insert(expression.into(), ty);
    }

    fn has_string_literal_completion_candidates(&self, ty: Type<'db>) -> bool {
        match ty {
            Type::LiteralValue(literal) => literal.as_string().is_some(),
            Type::Union(union) => union
                .elements(self.db())
                .iter()
                .any(|ty| self.has_string_literal_completion_candidates(*ty)),
            Type::Intersection(intersection) => intersection
                .iter_positive(self.db())
                .any(|ty| self.has_string_literal_completion_candidates(ty)),
            Type::TypeAlias(_) | Type::Recursive(_) => true,
            _ => false,
        }
    }

    fn union_expected_types(&mut self, expected_types: &FxHashMap<ExpressionNodeKey, Type<'db>>) {
        let db = self.db();
        let env = self.program_environment();
        // Non-empty only if the producing inference collected, i.e. the file is open
        if expected_types.is_empty() {
            return;
        }

        #[expect(
            clippy::iter_over_hash_type,
            reason = "expected types for distinct expressions are unioned independently"
        )]
        for (expression, ty) in expected_types {
            self.expected_types
                .entry(*expression)
                .and_modify(|existing| {
                    *existing = UnionType::from_two_elements(db, env, *existing, *ty);
                })
                .or_insert(*ty);
        }
    }

    fn union_narrowed_types(&mut self, narrowed: Vec<(Type<'db>, Self)>) -> Type<'db> {
        UnionType::from_elements(
            self.db(),
            self.program_environment(),
            narrowed.into_iter().map(|(ty, builder)| {
                self.union_expected_types(&builder.expected_types);
                ty
            }),
        )
    }

    fn infer_number_literal_expression(&self, literal: &ast::ExprNumberLiteral) -> Type<'db> {
        let db = self.db();
        let env = self.program_environment();
        let ast::ExprNumberLiteral {
            range: _,
            node_index: _,
            value,
        } = literal;
        match value {
            ast::Number::Int(n) => n
                .as_i64()
                .map(Type::int_literal)
                .unwrap_or_else(|| KnownClass::Int.to_instance(db, env)),
            ast::Number::Float(_) => KnownClass::Float.to_instance(db, env),
            ast::Number::Complex { .. } => KnownClass::Complex.to_instance(db, env),
        }
    }

    #[expect(clippy::unused_self)]
    fn infer_boolean_literal_expression(&self, literal: &ast::ExprBooleanLiteral) -> Type<'db> {
        let ast::ExprBooleanLiteral {
            range: _,
            node_index: _,
            value,
        } = literal;

        Type::bool_literal(*value)
    }

    fn infer_string_literal_expression(
        &mut self,
        literal: &ast::ExprStringLiteral,
        tcx: TypeContext<'db>,
    ) -> Type<'db> {
        if let Some(expected) = tcx.expected_type() {
            self.store_maybe_expected_type(ast::ExprRef::from(literal), expected);
        }

        if tcx.is_typealias() {
            let aliased_type = self.infer_string_type_expression(literal);
            return Type::KnownInstance(KnownInstanceType::LiteralStringAlias(InternedType::new(
                self.db(),
                aliased_type,
            )));
        }
        Self::string_literal_type(self.db(), literal)
    }

    fn string_literal_type(db: &'db dyn Db, literal: &ast::ExprStringLiteral) -> Type<'db> {
        if literal.value.len() <= Self::MAX_STRING_LITERAL_SIZE {
            Type::string_literal(db, literal.value.to_str())
        } else {
            Type::literal_string()
        }
    }

    fn infer_bytes_literal_expression(&mut self, literal: &ast::ExprBytesLiteral) -> Type<'db> {
        let bytes: Cow<'_, [u8]> = (&literal.value).into();
        Type::bytes_literal(self.db(), &bytes)
    }

    fn infer_fstring_expression(&mut self, fstring: &ast::ExprFString) -> Type<'db> {
        let db = self.db();
        let env = self.program_environment();
        let ast::ExprFString {
            range: _,
            node_index: _,
            value,
        } = fstring;

        let mut collector = StringPartsCollector::new();
        for part in value {
            // Make sure we iter through every parts to infer all sub-expressions. The `collector`
            // struct ensures we don't allocate unnecessary strings.
            match part {
                ast::FStringPartRef::Literal(literal) => {
                    collector.push_str(&literal.value);
                }
                ast::FStringPartRef::FString(fstring) => {
                    for element in &fstring.elements {
                        match element {
                            ast::InterpolatedStringElement::Interpolation(expression) => {
                                let ast::InterpolatedElement {
                                    range: _,
                                    node_index: _,
                                    expression,
                                    debug_text,
                                    conversion,
                                    format_spec,
                                } = expression;
                                let ty = self.infer_expression(expression, TypeContext::default());

                                if let Some(format_spec) = format_spec {
                                    for element in format_spec.elements.interpolations() {
                                        self.infer_expression(
                                            &element.expression,
                                            TypeContext::default(),
                                        );
                                    }
                                }

                                // TODO: handle format specifiers by calling a method
                                // (`Type::format`?) that handles the `__format__` method.
                                // Conversion flags should be handled before calling `__format__`.
                                // https://docs.python.org/3/library/string.html#format-string-syntax
                                if debug_text.is_some()
                                    || !conversion.is_none()
                                    || format_spec.is_some()
                                {
                                    collector.add_non_literal_string_expression();
                                } else {
                                    let str_ty = ty.str(db, env);
                                    if let Some(literal) = str_ty.as_string_literal() {
                                        collector.push_str(literal.value(self.db()));
                                    } else if str_ty.is_subtype_of(db, env, Type::literal_string())
                                    {
                                        collector.add_literal_string_expression();
                                    } else {
                                        collector.add_non_literal_string_expression();
                                    }
                                }
                            }
                            ast::InterpolatedStringElement::Literal(literal) => {
                                collector.push_str(&literal.value);
                            }
                        }
                    }
                }
            }
        }
        collector.string_type(&self.context)
    }

    fn infer_tstring_expression(&mut self, tstring: &ast::ExprTString) -> Type<'db> {
        let db = self.db();
        let ast::ExprTString { value, .. } = tstring;
        for tstring in value {
            for element in &tstring.elements {
                match element {
                    ast::InterpolatedStringElement::Interpolation(
                        tstring_interpolation_element,
                    ) => {
                        let ast::InterpolatedElement {
                            expression,
                            format_spec,
                            ..
                        } = tstring_interpolation_element;
                        self.infer_expression(expression, TypeContext::default());
                        if let Some(format_spec) = format_spec {
                            for element in format_spec.elements.interpolations() {
                                self.infer_expression(&element.expression, TypeContext::default());
                            }
                        }
                    }
                    ast::InterpolatedStringElement::Literal(_) => {}
                }
            }
        }
        KnownClass::Template.to_instance(db, self.program_environment())
    }

    fn infer_ellipsis_literal_expression(
        &mut self,
        _literal: &ast::ExprEllipsisLiteral,
    ) -> Type<'db> {
        let db = self.db();
        KnownClass::EllipsisType.to_instance(db, self.program_environment())
    }

    fn infer_tuple_expression(
        &mut self,
        tuple: &ast::ExprTuple,
        tcx: TypeContext<'db>,
    ) -> Type<'db> {
        let db = self.db();
        let env = self.program_environment();

        let Some(narrowed_tys) = tcx.narrow_targets(db, env) else {
            return self.infer_tuple_expression_impl(tuple, tcx);
        };

        // Cache expressions inferred across speculative inference attempts, to avoid
        // exponential blowup.
        let teardown_expression_cache = self.setup_expression_cache();
        let mut narrowed = Vec::new();
        let mode = TupleInferenceMode::for_literal(tuple);
        for &candidate in narrowed_tys.iter().filter(|ty| {
            ty.known_specialization(db, env, KnownClass::Tuple)
                .is_some()
        }) {
            let mut speculative_builder = self.speculate();
            if let Some(inferred_ty) =
                speculative_builder.infer_tuple_for_union_member(tuple, tcx, candidate, mode)
            {
                narrowed.push((inferred_ty, speculative_builder));
            }
        }

        let result = if narrowed.len() > 1 {
            // If there are multiple applicable type contexts, infer the elements without
            // type context as the default inference.
            self.infer_tuple_expression_impl(tuple, TypeContext::default());
            Some(self.union_narrowed_types(narrowed))
        } else {
            narrowed.pop().map(|(ty, builder)| {
                self.extend(builder);
                ty
            })
        };

        if teardown_expression_cache {
            self.teardown_expression_cache();
        }

        result.unwrap_or_else(|| self.infer_tuple_expression_impl(tuple, tcx))
    }

    /// Infers a tuple literal against one member of its expected union. Returns `None` when
    /// the literal cannot match that member.
    ///
    /// ```python
    /// value: tuple[int, list[int]] | tuple[str, list[str]] = ("tag", [])
    /// ```
    ///
    /// `"tag"` rules out the first member before we infer `[]` in that context. The
    /// second member gives `[]` the type `list[str]`. Unpacking and literal promotion
    /// still need whole-tuple inference.
    fn infer_tuple_for_union_member(
        &mut self,
        tuple: &ast::ExprTuple,
        tcx: TypeContext<'db>,
        candidate: Type<'db>,
        mode: TupleInferenceMode,
    ) -> Option<Type<'db>> {
        let db = self.db();
        let env = self.program_environment();
        let inferred = if let TupleInferenceMode::FixedElements = mode
            && let Some(spec) = candidate.exact_tuple_instance_spec(db)
            && let Tuple::Fixed(expected) = spec.as_ref()
        {
            if expected.len() != tuple.elts.len() {
                return None;
            }
            let mut all_trivial_literals = true;
            let mut elements = Vec::with_capacity(expected.len());
            for (index, (elt, expected_ty)) in tuple
                .elts
                .iter()
                .zip(expected.iter_all_elements())
                .enumerate()
            {
                let ty = self.infer_expression(elt, tcx.with_expected_type(Some(expected_ty)));
                elements.push(ty);
                if all_trivial_literals
                    && matches!(ty, Type::LiteralValue(_))
                    && ty.is_trivially_assignable_to(db, expected_ty)
                {
                    continue;
                }
                all_trivial_literals = false;
                // The whole-tuple check below already checks the last element.
                if index + 1 < expected.len() && !ty.is_assignable_to(db, env, expected_ty) {
                    return None;
                }
            }
            let inferred = Type::heterogeneous_tuple(db, env, elements);
            // Tables of literals would otherwise create a query per distinct row.
            // Keep the whole-tuple check for other types because relations can share
            // recursion state across positions and treat nested types differently.
            if all_trivial_literals {
                return Some(inferred);
            }
            inferred
        } else {
            self.infer_tuple_expression_impl(tuple, tcx.with_expected_type(Some(candidate)))
        };
        inferred
            .is_assignable_to(db, env, candidate)
            .then_some(inferred)
    }

    fn infer_tuple_expression_impl(
        &mut self,
        tuple: &ast::ExprTuple,
        tcx: TypeContext<'db>,
    ) -> Type<'db> {
        let db = self.db();
        let env = self.program_environment();
        let ast::ExprTuple {
            range: _,
            node_index: _,
            elts,
            ctx: _,
            parenthesized: _,
        } = tuple;

        // Remove any union elements of the annotation that are unrelated to the tuple type.
        let tcx = tcx.map(|annotation| {
            let inferable = KnownClass::Tuple
                .try_to_class_literal(db, env)
                .and_then(|class| class.generic_context(db))
                .map(|generic_context| generic_context.inferable_typevars(db))
                .unwrap_or(TypeVarSet::None);
            annotation
                .discard_disjoint_union_elements(
                    db,
                    env,
                    Type::homogeneous_tuple(db, env, Type::unknown()),
                    inferable,
                )
                .or_never()
        });

        let mut is_homogeneous_tuple_annotation = false;

        let annotated_tuple = tcx
            .known_specialization(db, env, KnownClass::Tuple)
            .and_then(|specialization| {
                let spec = specialization
                    .tuple(self.db())
                    .expect("the specialization of `KnownClass::Tuple` must have a tuple spec");

                if let Tuple::Variable(tuple) = spec
                    && tuple.prefix_elements().is_empty()
                    && tuple.suffix_elements().is_empty()
                    && matches!(tuple.variable(), VariableSegment::Homogeneous(_))
                {
                    is_homogeneous_tuple_annotation = true;
                }

                spec.resize(db, env, TupleLength::Fixed(elts.len())).ok()
            });

        let mut annotated_elt_tys = annotated_tuple
            .as_ref()
            .into_iter()
            .flat_map(|tuple| tuple.iter_element_types(db));
        let has_starred = elts.iter().any(ast::Expr::is_starred_expr);
        let promote = tuple_literal_needs_promotion(elts);

        // Each expression supplies exactly one element of the final tuple, so use its
        // type directly instead of looking it up again when constructing the tuple.
        if !has_starred && !promote {
            return Type::heterogeneous_tuple(
                db,
                env,
                elts.iter().map(|elt| {
                    self.infer_expression(elt, tcx.with_expected_type(annotated_elt_tys.next()))
                }),
            );
        }

        // TODO: this is a simplification for now.
        //
        // It might be possible to use the type context where the annotation is not a pure-homogeneous
        // tuple and the actual tuple has starred elements in it. It seems complex to reason about,
        // though, and unlikely to come up much.
        let can_use_type_context = is_homogeneous_tuple_annotation || !has_starred;

        for elt in elts {
            let annotated_elt_ty = annotated_elt_tys.next();
            let element_tcx = if can_use_type_context {
                let expected = if elt.is_starred_expr() {
                    let expected_element = annotated_elt_ty.unwrap_or_else(Type::object);
                    Some(KnownClass::Iterable.to_specialized_instance(db, env, &[expected_element]))
                } else {
                    annotated_elt_ty
                };
                tcx.with_expected_type(expected)
            } else {
                TypeContext::default()
            };
            self.infer_expression(elt, element_tcx);
        }

        // Infer expressions once, in evaluation order and with their type context, before
        // recovering literal positions. For `(*[(item := 1), item],)`, both list elements
        // must be inferred before the traversal reads their types.
        let last_promotion = Cell::new(None);
        let inferred_type = |expression: &ast::Expr, promote: bool| {
            let ty = self.expression_type(expression);
            if !promote {
                return ty;
            }

            // In large tables, many distinct literals promote to the same builtin instance.
            if let Type::LiteralValue(literal) = ty
                && literal.is_promotable()
                && let Some(class) = literal.kind().known_class()
            {
                if let Some((previous, instance)) = last_promotion.get()
                    && previous == class
                {
                    return instance;
                }
                let instance = ty.promote(db, env);
                last_promotion.set(Some((class, instance)));
                return instance;
            }

            ty.promote(db, env)
        };
        let spec = sequence_from_literal_elements(
            elts,
            promote,
            &inferred_type,
            &|expression, promote, known_length| {
                // Starred-expression inference has already reported iteration errors.
                let spec = inferred_type(expression, promote)
                    .iterate(db, env)
                    .into_owned();
                known_length
                    .and_then(|length| spec.resize(db, env, TupleLength::Fixed(length)).ok())
                    .unwrap_or(spec)
            },
            &|builder, unpacked| builder.concat(db, env, unpacked),
        );
        Type::tuple(TupleType::new(db, env, &spec))
    }

    fn infer_list_expression(&mut self, list: &ast::ExprList, tcx: TypeContext<'db>) -> Type<'db> {
        let db = self.db();
        let ast::ExprList {
            range: _,
            node_index: _,
            elts,
            ctx: _,
        } = list;

        let elts = elts.iter().map(|elt| [Some(elt)]).collect_vec();
        let mut infer_elt_ty =
            |builder: &mut Self, (_, elt, tcx)| builder.infer_expression(elt, tcx);

        self.infer_collection_literal(
            KnownClass::List,
            Some(list.into()),
            &elts,
            &mut infer_elt_ty,
            tcx,
        )
        .unwrap_or_else(|| {
            KnownClass::List.to_specialized_instance(
                db,
                self.program_environment(),
                &[Type::unknown()],
            )
        })
    }

    fn infer_set_expression(&mut self, set: &ast::ExprSet, tcx: TypeContext<'db>) -> Type<'db> {
        let db = self.db();
        let ast::ExprSet {
            range: _,
            node_index: _,
            elts,
        } = set;

        let elts = elts.iter().map(|elt| [Some(elt)]).collect_vec();
        let fallback_tcx = self.incomplete_typed_dict_key_context(set, tcx);
        let mut infer_elt_ty = |builder: &mut Self, arg: ArgExpr<'db, '_>| {
            let (_, elt, elt_tcx) = arg;
            builder.infer_set_element(elt, elt_tcx, fallback_tcx)
        };

        self.infer_collection_literal(
            KnownClass::Set,
            Some(set.into()),
            &elts,
            &mut infer_elt_ty,
            tcx,
        )
        .unwrap_or_else(|| {
            KnownClass::Set.to_specialized_instance(
                db,
                self.program_environment(),
                &[Type::unknown()],
            )
        })
    }

    /// Infers a set element, optionally with a fallback context for an incomplete `TypedDict` key.
    ///
    /// When normal set element context is available, semantic inference keeps that context. If a
    /// `TypedDict` key fallback is also available, it is only added to the stored expected type used
    /// by IDE string-literal completions.
    fn infer_set_element(
        &mut self,
        elt: &ast::Expr,
        elt_tcx: TypeContext<'db>,
        fallback_tcx: TypeContext<'db>,
    ) -> Type<'db> {
        let db = self.db();
        let inference_tcx = if elt_tcx.expected_type().is_some() {
            elt_tcx
        } else {
            fallback_tcx
        };
        let inferred_ty = self.infer_expression(elt, inference_tcx);

        // `expected_types` is IDE completion metadata. If normal set inference already has a
        // string-literal context, preserve that semantic context for inference while also offering
        // the transient `TypedDict` key fallback as a completion candidate.
        if let (Some(elt_ty), Some(fallback_ty)) =
            (elt_tcx.expected_type(), fallback_tcx.expected_type())
        {
            self.store_expected_type(
                elt,
                UnionType::from_two_elements(db, self.program_environment(), elt_ty, fallback_ty),
            );
        }

        inferred_ty
    }

    /// Returns a fallback type context for completing a `TypedDict` key while editing.
    ///
    /// While editing `{"key": value}` as a `TypedDict` literal, `{"key"}` parses as a set
    /// until the colon is typed. This preserves key completions in that transient state.
    fn incomplete_typed_dict_key_context(
        &self,
        set: &ast::ExprSet,
        tcx: TypeContext<'db>,
    ) -> TypeContext<'db> {
        let [elt] = set.elts.as_slice() else {
            return TypeContext::default();
        };

        if !elt.is_string_literal_expr() {
            return TypeContext::default();
        }

        tcx.with_expected_type(
            tcx.expected_type()
                .and_then(|annotation| self.typed_dict_key_expected_type(annotation)),
        )
    }

    fn infer_dict_expression(&mut self, dict: &ast::ExprDict, tcx: TypeContext<'db>) -> Type<'db> {
        let db = self.db();
        let env = self.program_environment();
        let ast::ExprDict {
            range: _,
            node_index: _,
            items,
        } = dict;

        let mut item_types = FxHashMap::default();

        // Validate `TypedDict` dictionary literal assignments.
        if let Some(annotation) = tcx.expected_type() {
            let mut unpacked_cache = FxHashMap::default();
            let annotation = annotation.expand_top_level_aliases(db, env);
            if let Some(typed_dict) = annotation.as_typed_dict() {
                // If there is a single typed dict annotation, infer against it directly. Expanding
                // first means a union whose arms all alias the same `TypedDict` reaches this
                // branch rather than neither.
                if let Some(ty) = self.infer_typed_dict_expression(
                    dict,
                    typed_dict,
                    tcx,
                    &mut item_types,
                    &mut unpacked_cache,
                ) {
                    return ty;
                }
            } else if let Type::Union(union) = annotation {
                let elements = union
                    .elements(db)
                    .iter()
                    .map(|element| element.resolve_type_alias(db));
                let typed_dicts = elements
                    .clone()
                    .filter_map(Type::as_typed_dict)
                    .collect_vec();

                // A compatible fallback only affects diagnostics for a single `TypedDict`.
                // With zero or multiple candidates, inferring the literal for each fallback
                // would duplicate work without affecting which branch we take.
                if let [typed_dict] = typed_dicts.as_slice()
                    && !elements
                        .filter(|element| !element.is_typed_dict())
                        .any(|element| {
                            self.speculate()
                                .infer_dict_expression(dict, tcx.with_expected_type(Some(element)))
                                .is_assignable_to(db, env, element)
                        })
                {
                    if let Some(ty) = self.infer_typed_dict_expression(
                        dict,
                        *typed_dict,
                        tcx,
                        &mut item_types,
                        &mut unpacked_cache,
                    ) {
                        return ty;
                    }
                } else if !typed_dicts.is_empty() {
                    let mut narrowed = Vec::new();
                    // Reuse nested expressions that receive the same field context across candidates.
                    let teardown_expression_cache = self.setup_expression_cache();
                    for typed_dict in typed_dict::literal_candidates(db, dict, typed_dicts) {
                        let mut builder = self.speculate();
                        builder.infer_typed_dict_items(dict, typed_dict, tcx, &mut item_types);

                        // Keep diagnostics from the keys and values (such as an unresolved name).
                        // Literal validation only reports errors for invalid candidates, whose
                        // results we discard.
                        builder.context.suppress_diagnostics();
                        if let Some(inferred_ty) = builder.validate_typed_dict_items(
                            dict,
                            typed_dict,
                            &item_types,
                            &mut unpacked_cache,
                        ) {
                            narrowed.push((inferred_ty, builder));
                        }

                        item_types.clear();
                    }

                    let result = if narrowed.len() > 1 {
                        // If there are multiple applicable type contexts, infer the elements without
                        // type context as the default inference.
                        for item in items {
                            if let Some(key) = item.key.as_ref() {
                                self.infer_expression(key, TypeContext::default());
                            }

                            self.infer_expression(&item.value, TypeContext::default());
                        }

                        Some(self.union_narrowed_types(narrowed))
                    } else {
                        narrowed.pop().map(|(ty, builder)| {
                            self.extend(builder);
                            ty
                        })
                    };

                    if teardown_expression_cache {
                        self.teardown_expression_cache();
                    }

                    if let Some(ty) = result {
                        return ty;
                    }
                }
            }
        }

        let items = items
            .iter()
            .map(|item| [item.key.as_ref(), Some(&item.value)])
            .collect_vec();

        // Avoid inferring the items multiple times if we already attempted to infer the
        // dictionary literal as a `TypedDict`. This also allows us to infer using the
        // type context of the expected `TypedDict` field.
        let mut infer_elt_ty = |builder: &mut Self, (_, elt, tcx): ArgExpr<'db, '_>| {
            item_types
                .get(&elt.node_index().load())
                .copied()
                .or_else(|| builder.try_expression_type(elt))
                .unwrap_or_else(|| builder.infer_expression(elt, tcx))
        };

        self.infer_collection_literal(
            KnownClass::Dict,
            Some(dict.into()),
            &items,
            &mut infer_elt_ty,
            tcx,
        )
        .unwrap_or_else(|| {
            KnownClass::Dict.to_specialized_instance(db, env, &[Type::unknown(), Type::unknown()])
        })
    }

    // Infer the type of a collection literal expression.
    fn infer_collection_literal<'expr, const N: usize>(
        &mut self,
        collection_class: KnownClass,
        collection_expr: Option<ast::ExprRef<'_>>,
        elts: &[[Option<&'expr ast::Expr>; N]],
        infer_elt_expression: &mut dyn FnMut(&mut Self, ArgExpr<'db, 'expr>) -> Type<'db>,
        tcx: TypeContext<'db>,
    ) -> Option<Type<'db>> {
        self.infer_collection_with_union_context(tcx, |builder, tcx| {
            builder.infer_collection_literal_impl(
                collection_class,
                collection_expr,
                elts,
                infer_elt_expression,
                tcx,
            )
        })
    }

    fn infer_collection_with_union_context(
        &mut self,
        tcx: TypeContext<'db>,
        mut infer: impl FnMut(&mut Self, TypeContext<'db>) -> Option<Type<'db>>,
    ) -> Option<Type<'db>> {
        let db = self.db();
        let env = self.program_environment();
        let Some(narrowed_tys) = tcx.narrow_targets(db, env) else {
            return infer(self, tcx);
        };

        let teardown_expression_cache = self.setup_expression_cache();
        let mut try_narrow = |narrowed_ty| {
            let mut speculative_builder = self.speculate();

            // Attempt to infer the collection using the narrowed type context.
            let inferred_ty = infer(
                &mut speculative_builder,
                tcx.with_expected_type(Some(narrowed_ty)),
            )?;

            // Ensure the inferred return type is assignable to the narrowed declared type.
            if !inferred_ty.is_assignable_to(db, env, narrowed_ty) {
                return None;
            }

            // Successfully narrowed to an element of the union.
            Some((inferred_ty, speculative_builder))
        };

        // If the type context is a union, attempt to narrow to each element.
        let mut narrowed = narrowed_tys
            .iter()
            .filter(|ty| ty.class_specialization(db, env).is_some())
            .filter_map(|ty| try_narrow(*ty))
            .collect::<Vec<_>>();

        let result = if narrowed.len() > 1 {
            // If there are multiple applicable type contexts, infer the elements without
            // type context as the default inference.
            infer(self, TypeContext::default());
            Some(self.union_narrowed_types(narrowed))
        } else {
            narrowed.pop().map(|(ty, builder)| {
                self.extend(builder);
                ty
            })
        };

        if teardown_expression_cache {
            self.teardown_expression_cache();
        }

        result.or_else(|| infer(self, tcx))
    }

    // Infer the type of a collection literal expression.
    fn infer_collection_literal_impl<'expr, const N: usize>(
        &mut self,
        collection_class: KnownClass,
        collection_expr: Option<ast::ExprRef<'_>>,
        elts: &[[Option<&'expr ast::Expr>; N]],
        infer_elt_expression: &mut dyn FnMut(&mut Self, ArgExpr<'db, 'expr>) -> Type<'db>,
        tcx: TypeContext<'db>,
    ) -> Option<Type<'db>> {
        let db = self.db();
        let env = self.program_environment();

        let Some((class, generic_context)) = collection_class
            .try_to_class_literal(db, env)
            .and_then(|class| Some((class, class.generic_context(db)?)))
        else {
            // Infer the element types without type context, and fallback to `Unknown` for
            // custom typesheds.
            for elts in elts {
                for (i, elt) in elts.iter().enumerate() {
                    let Some(elt) = elt else { continue };
                    infer_elt_expression(self, (i, elt, TypeContext::default()));
                }
            }

            return None;
        };

        let elt_tys = generic_context.variables(db);
        let constraints = ConstraintSetBuilder::new();
        let inferable = generic_context.inferable_typevars(db);
        let identity_instance =
            LazyCell::new(|| Type::instance(db, env, class.identity_specialization(db)));
        let mut builder = SpecializationBuilder::new(db, env, &constraints, generic_context);

        // Remove any union elements of that are unrelated to the collection type.
        //
        // For example, we only want the `list[int]` from `annotation: list[int] | None` if
        // `collection_ty` is `list`.
        let tcx = tcx.map(|annotation| {
            let collection_ty = collection_class.to_instance(db, env);
            annotation
                .discard_disjoint_union_elements(db, env, collection_ty, inferable)
                .or_never()
        });

        // Collect type constraints from the declared element types.
        //
        // We use a forward assignability check (`identity_instance ≤ tcx`) to infer what each
        // typevar maps to in the type context. For example, if the type context is `list[int]` and
        // `collection_instance` is `list[T]`, the check produces `T = int`.
        let (elt_tcx_constraints, elt_tcx_variance) = {
            let mut elt_tcx_constraints: FxHashMap<
                BoundTypeVarIdentity<'db>,
                UnionAccumulator<'db>,
            > = FxHashMap::default();
            let mut elt_tcx_variance: FxHashMap<BoundTypeVarIdentity<'_>, TypeVarVariance> =
                FxHashMap::default();

            if let Some(tcx) = tcx.expected_type().map(|tcx| tcx.resolve_type_alias(db))
                && matches!(tcx, Type::NominalInstance(_))
                && let Some(specialization) = tcx.known_specialization(db, env, collection_class)
                && specialization.generic_context(self.db()) == generic_context
                && generic_context.variables(self.db()).all(|typevar| {
                    !typevar.is_paramspec(self.db())
                        && typevar
                            .typevar(self.db())
                            .bound_or_constraints(db, env)
                            .is_none()
                })
            {
                // For an instance of the collection class itself, the identity specialization
                // maps directly to the contextual specialization. Avoid constructing and solving
                // a general assignability constraint set for this common case.
                for (typevar, inferred_ty) in generic_context
                    .variables(self.db())
                    .zip(specialization.types(self.db()))
                {
                    let inferred_ty = inferred_ty
                        .filter_union(db, env, |ty| {
                            !ty.as_typevar()
                                .is_some_and(|tv| tv.is_inferable(self.db(), inferable))
                        })
                        .filter_union(db, env, |ty| !ty.has_unspecialized_type_var(db, env));
                    if inferred_ty.has_unspecialized_type_var(db, env) {
                        continue;
                    }

                    let identity = typevar.identity(self.db());
                    elt_tcx_constraints.insert(identity, UnionAccumulator::new(inferred_ty));
                    elt_tcx_variance.insert(identity, typevar.variance(db));
                }
            } else if let Some(tcx) = tcx.expected_type()
                && tcx.class_specialization(db, env).is_some()
            {
                let db = self.db();

                let path_bounds =
                    identity_instance.assignable_solutions_with_inferable(db, env, tcx, inferable);
                let solutions = path_bounds.solve_with(|variance, path_bound| {
                    let identity = path_bound.bound_typevar.identity(db);
                    elt_tcx_variance
                        .entry(identity)
                        .and_modify(|current| *current = current.join(variance))
                        .or_insert(variance);
                    CandidateSolutions::preliminary_solve(db, env, &constraints, path_bound)
                });

                match solutions {
                    // If the type context is not compatible with the collection type (e.g., a
                    // `list` literal where a `tuple` is expected), the assignability check
                    // produces an unsatisfiable result. In that case, we simply proceed without
                    // type context constraints rather than aborting the entire collection literal
                    // inference.
                    Solutions::Unsatisfiable(_) | Solutions::Unconstrained => {}
                    Solutions::Constrained(solutions) => {
                        for solution in solutions.as_slice() {
                            for binding in &solution.solved_typevars {
                                // The SequentMap's transitivity reasoning can inject
                                // cross-typevar references into the solution bounds.
                                // For example, `_KT ≤ str ∧ str ≤ _VT` derives `_KT ≤ _VT`,
                                // which adds `_KT` to `_VT`'s lower bound. Remove inferable
                                // typevars from the same generic context, since they represent
                                // cross-typevar relationships that are resolved independently.
                                let inferred_ty = builder
                                    .remove_inferable_typevar_artifacts_from_solution(
                                        binding.bound_typevar,
                                        binding.solution,
                                    );

                                // Avoid inferring a preferred type based on partially specialized
                                // type context from an outer generic call. If the type context is
                                // a union, we try to keep any concrete elements.
                                let inferred_ty = inferred_ty.filter_union(db, env, |ty| {
                                    !ty.has_unspecialized_type_var(db, env)
                                });
                                if inferred_ty.has_unspecialized_type_var(db, env) {
                                    continue;
                                }

                                let identity = binding.bound_typevar.identity(db);
                                elt_tcx_constraints
                                    .entry(identity)
                                    .and_modify(|existing| {
                                        existing.add(db, env, inferred_ty);
                                    })
                                    .or_insert_with(|| UnionAccumulator::new(inferred_ty));
                            }
                        }

                        // Remove variance entries for typevars whose solutions were filtered out
                        // (e.g., due to unspecialized typevars). Variance should only be tracked
                        // for typevars with actual type context constraints.
                        elt_tcx_variance
                            .retain(|identity, _| elt_tcx_constraints.contains_key(identity));
                    }
                }
            }

            let elt_tcx_constraints: FxHashMap<BoundTypeVarIdentity<'db>, Type<'db>> =
                elt_tcx_constraints
                    .into_iter()
                    .map(|(identity, accumulator)| (identity, accumulator.into_type(db, env)))
                    .collect();

            (elt_tcx_constraints, elt_tcx_variance)
        };

        // Dictionary unpacking always contributes constraints on the inferred key and value types,
        // even when the unpacked mapping is assignable to the context. Keep it on the general path
        // so gradual types such as `Any` are preserved.
        let has_dict_unpack = collection_class == KnownClass::Dict
            && elts
                .iter()
                .any(|elts| matches!(elts.as_slice(), [None, Some(_)]));

        let mut pre_inferred_elt_tys = None;

        // Avoid projecting and solving a constraint set when contextual inference has already
        // provided the complete specialization and every literal element is compatible with it.
        if !has_dict_unpack
            && tcx.expected_type().is_some()
            && let Some(specialization) = generic_context
                .variables(self.db())
                .map(|typevar| {
                    let identity = typevar.identity(self.db());
                    // Keep this parallel with the slow path below: a covariant context provides
                    // only an upper bound, which does not determine the specialization for an empty
                    // literal. A contravariant context provides a lower bound, for which inference
                    // selects the narrowest valid solution.
                    if elt_tcx_variance
                        .get(&identity)
                        .is_some_and(|variance| variance.is_covariant())
                    {
                        return None;
                    }
                    elt_tcx_constraints.get(&identity).copied()
                })
                .collect::<Option<Vec<_>>>()
        {
            // The slow path below adds the contextual specialization as an invariant mapping,
            // then discards every element constraint that is already assignable to its context.
            // Infer the elements once here and retain their types so that a failed fast-path check
            // does not recursively re-infer nested collection literals on the slow path.
            let mut inferred_elts = Vec::with_capacity(elts.len());
            let mut compatible = true;

            for elts in elts {
                let mut inferred_elt_tys = [None; N];
                for (i, elt, elt_tcx) in itertools::izip!(0.., elts, specialization.iter().copied())
                {
                    let Some(elt) = elt else { continue };
                    let elt_tcx = if elt.is_starred_expr() && collection_class != KnownClass::Dict {
                        Type::homogeneous_tuple(db, env, elt_tcx)
                    } else {
                        elt_tcx
                    };
                    let inferred_elt_ty =
                        infer_elt_expression(self, (i, elt, tcx.with_expected_type(Some(elt_tcx))));
                    inferred_elt_tys[i] = Some(inferred_elt_ty);

                    if !inferred_elt_ty.is_assignable_to(db, env, elt_tcx) {
                        compatible = false;
                    }
                }
                inferred_elts.push(inferred_elt_tys);
            }

            if compatible {
                let class_type = class.apply_specialization(db, |generic_context| {
                    generic_context.specialize_recursive(db, specialization.into_iter().map(Some))
                });
                return Type::from(class_type).to_instance_approximation(db, env);
            }

            pre_inferred_elt_tys = Some(inferred_elts);
        }

        // Create a set of constraints to infer a precise type for `T`.
        let mut tuple_size_promotion_constraints = TupleSizePromotionConstraints::default();
        let mut has_element_context = false;

        for elt_ty in elt_tys.clone() {
            let elt_ty_identity = elt_ty.identity(self.db());
            let elt_tcx = elt_tcx_constraints
                // The annotated type acts as a constraint for `T`.
                //
                // Note that we infer the annotated type _before_ the elements, to more closely match
                // the order of any unions as written in the type annotation.
                .get(&elt_ty_identity)
                .copied();

            if elt_tcx.is_some_and(|elt_tcx| !elt_tcx.is_dynamic()) {
                // Record type annotations that provide concrete shape information in order to
                // disqualify this typevar from tuple size promotion.
                tuple_size_promotion_constraints.record_declared_type(elt_ty_identity);
            }

            // Avoid unnecessarily widening the return type based on a covariant
            // type parameter from the type context.
            //
            // Note that we also avoid unioning  the inferred type with `Unknown` in this
            // case, which is only necessary for invariant collections.
            if elt_tcx_variance
                .get(&elt_ty_identity)
                .is_some_and(|variance| variance.is_covariant())
            {
                continue;
            }

            // If there is no applicable context for this element type variable, we infer from the
            // literal elements directly. This violates the gradual guarantee (we don't know that
            // our inference is compatible with subsequent additions to the collection), but it
            // matches the behavior of other type checkers and is usually the desired behavior.
            if let Some(elt_tcx) = elt_tcx {
                builder.add_type_mapping(elt_ty, elt_tcx, TypeVarVariance::Invariant);
                has_element_context = true;
            }
        }

        if tcx.expected_type().is_none()
            && let Some(collection_expr) = collection_expr
            && let InferenceRegion::Expression(current_expr, _) = self.region
            && current_expr.node_ref(self.db()).index() == *collection_expr.node_index()
            && let Some(assignment) = current_expr.assigned_to(self.db())
            && let Ok(collection_def) =
                DefinitionNodeKey::from_assignment(assignment.node(self.module())).exactly_one()
            && let Some(collection_def) = self.index.try_definition(collection_def)
        {
            // For unannotated collection literals, collect any constraints created by later uses
            // of this definition in the scope.
            for (statement, use_expression) in
                self.index.constraining_collection_uses(collection_def)
            {
                let statement_use_types = infer_statement_types(self.db(), statement);

                if let Some(divergent) = statement_use_types
                    .expression_type(use_expression)
                    .as_divergent()
                {
                    // Infer `collection[Divergent]` for the initial cycle result.
                    let divergent_instance = class.apply_specialization(db, |generic_context| {
                        generic_context.repeat_specialization(self.db(), Type::Divergent(divergent))
                    });

                    builder
                        .infer(
                            *identity_instance,
                            Type::instance(db, env, divergent_instance),
                        )
                        .ok()?;
                } else if let Some(constraints) =
                    statement_use_types.collection_use_constraints(collection_def)
                {
                    for constraint in constraints {
                        if constraint.has_unspecialized_type_var(db, env) {
                            continue;
                        }

                        builder.infer(*identity_instance, *constraint).ok()?;
                    }
                }
            }
        }

        // Keep the element bounds for a retry if the collection doesn't fit its target.
        // In `xs or [None]`, the fresh list can hold both elements of `xs` and `None`
        // even if the resulting list type isn't assignable to the type of `xs`.
        let retry_target = tcx
            .expected_type()
            .filter(|_| has_element_context && tcx.kind() != TypeContextKind::CollectionPeer);
        let mut element_bounds = [const { Vec::new() }; N];

        // Consecutive elements often contribute the same lower bound after literal promotion.
        // Track keys and values separately for dictionaries.
        let mut previous_evidence = [None; N];
        let mut previous_literal = [None; N];
        for (elts_index, elts) in elts.iter().enumerate() {
            // An unpacking expression for a dictionary.
            if let &[None, Some(value_expr)] = elts.as_slice() {
                previous_evidence = [None; N];
                previous_literal = [None; N];
                let unpack_ty = infer_elt_expression(self, (1, value_expr, tcx));

                let Some((unpacked_key_ty, unpacked_value_ty)) =
                    unpack_ty.unpack_keys_and_items(db, env)
                else {
                    if let Some(builder) =
                        self.context.report_lint(&INVALID_ARGUMENT_TYPE, value_expr)
                    {
                        let mut diag = builder
                            .into_diagnostic("Argument expression after ** must be a mapping type");

                        diag.set_primary_annotation_message(format_args!(
                            "Found `{}`",
                            unpack_ty.display(db, env)
                        ));
                    }

                    continue;
                };

                let mut elt_tys = elt_tys.clone();
                if let Some((key_ty, value_ty)) = elt_tys.next_tuple() {
                    tuple_size_promotion_constraints.record_unpromotable_type(
                        db,
                        env,
                        key_ty.identity(self.db()),
                        unpacked_key_ty.promote(db, env),
                    );
                    tuple_size_promotion_constraints.record_unpromotable_type(
                        db,
                        env,
                        value_ty.identity(self.db()),
                        unpacked_value_ty.promote(db, env),
                    );

                    if retry_target.is_some() {
                        element_bounds[0].push(unpacked_key_ty);
                        element_bounds[1].push(unpacked_value_ty);
                    }

                    builder.infer(Type::TypeVar(key_ty), unpacked_key_ty).ok()?;

                    builder
                        .infer(Type::TypeVar(value_ty), unpacked_value_ty)
                        .ok()?;
                }

                continue;
            }

            // The inferred type of each element acts as an additional constraint on `T`.
            for (i, elt, elt_ty) in itertools::izip!(0.., elts, elt_tys.clone()) {
                let Some(elt) = elt else { continue };

                // Note that unlike when preferring the declared type, we use covariant type
                // assignments from the type context to potentially _narrow_ the inferred type,
                // by avoiding promotion.
                let elt_ty_identity = elt_ty.identity(self.db());

                // If the element is a starred expression, we want to apply the type context to each element
                // in the unpacked expression (which we will store as a tuple when inferring it). We
                // therefore wrap the type context in an `tuple[T, ...]` specialization.
                let elt_tcx = elt_tcx_constraints
                    .get(&elt_ty_identity)
                    .copied()
                    .map(|tcx| {
                        if elt.is_starred_expr() && collection_class != KnownClass::Dict {
                            Type::homogeneous_tuple(db, env, tcx)
                        } else {
                            tcx
                        }
                    });

                let inferred_elt_ty = pre_inferred_elt_tys
                    .as_ref()
                    .and_then(|inferred_elts| inferred_elts[elts_index][i])
                    .unwrap_or_else(|| {
                        infer_elt_expression(self, (i, elt, tcx.with_expected_type(elt_tcx)))
                    });

                // Without an element context, consecutive promotable literals of the same
                // builtin class contribute the same bound and tuple-size promotion constraint.
                let literal_class = match inferred_elt_ty {
                    Type::LiteralValue(literal)
                        if elt_tcx.is_none()
                            && literal.is_promotable()
                            && !elt.is_starred_expr() =>
                    {
                        literal.kind().known_class()
                    }
                    _ => None,
                };
                if literal_class.is_some() && previous_literal[i] == literal_class {
                    continue;
                }
                previous_literal[i] = literal_class;

                // Simplify the inference based on a non-covariant declared type.
                let covered_by_context = elt_tcx.is_some_and(|elt_tcx| {
                    !elt_tcx_variance[&elt_ty_identity].is_covariant()
                        && inferred_elt_ty.is_assignable_to(db, env, elt_tcx)
                });

                // A covariant context is an upper bound, so promotion must not widen an otherwise
                // compatible element beyond that bound. In particular, promoting an exact float
                // introduces `int`, which is not assignable to an exact-float context.
                let promoted_elt_ty = inferred_elt_ty.promote(db, env);
                let inferred_elt_ty = if let Some(elt_tcx) = elt_tcx
                    && elt_tcx_variance[&elt_ty_identity].is_covariant()
                    && promoted_elt_ty != inferred_elt_ty
                    && !promoted_elt_ty.is_assignable_to(db, env, elt_tcx)
                    && inferred_elt_ty.is_assignable_to(db, env, elt_tcx)
                {
                    inferred_elt_ty
                } else {
                    promoted_elt_ty
                };

                let inferred_type_for_typevar = if elt.is_starred_expr() {
                    inferred_elt_ty
                        .iterate(db, env)
                        .homogeneous_element_type(db, env)
                } else {
                    inferred_elt_ty
                };

                if retry_target.is_some() {
                    element_bounds[i].push(inferred_type_for_typevar);
                }

                // Only exact tuples depend on the expression for tuple-size promotion.
                // For example, a variable can block promotion even immediately after a
                // tuple literal with the same promoted type.
                let repeated = previous_evidence[i] == Some(inferred_type_for_typevar);
                if repeated
                    && !matches!(inferred_type_for_typevar, Type::NominalInstance(ty) if ty.is_exact_tuple())
                {
                    continue;
                }

                tuple_size_promotion_constraints.record_inferred_expression_type(
                    db,
                    env,
                    elt_ty_identity,
                    elt,
                    inferred_type_for_typevar,
                );

                if !covered_by_context && !repeated {
                    builder
                        .infer(Type::TypeVar(elt_ty), inferred_type_for_typevar)
                        .ok()?;
                    previous_evidence[i] = Some(inferred_type_for_typevar);
                }
            }
        }

        let solve = |builder: &mut SpecializationBuilder<'db, '_>| {
            let class_type = class.apply_specialization(db, |_| {
                builder.build_merged_with(|current_typevar, bounds| {
                    let lower = bounds?.inference_lower()?;

                    let lower = lower.promote_collection_element_type(
                        db,
                        env,
                        tuple_size_promotion_constraints.allow(current_typevar.identity(self.db())),
                        tcx.expected_type().is_none(),
                    );

                    Some(lower)
                })
            });

            Type::from(class_type).to_instance_approximation(db, env)
        };

        let collection_ty = solve(&mut builder)?;

        // If the result collection type is incompatible with the type context, re-solve without
        // type context for more precise diagnostics.
        if let Some(expected) = retry_target
            && !collection_ty.is_assignable_to(db, env, expected)
        {
            let mut builder = SpecializationBuilder::new(db, env, &constraints, generic_context);
            for (typevar, mut bounds) in elt_tys.zip(element_bounds) {
                bounds.dedup();
                for bound in bounds {
                    builder.infer(Type::TypeVar(typevar), bound).ok()?;
                }
            }

            return solve(&mut builder);
        }

        Some(collection_ty)
    }

    /// Infer the type of the `iter` expression of the first comprehension.
    fn infer_first_comprehension_iter(&mut self, comprehensions: &[ast::Comprehension]) {
        let mut comprehensions_iter = comprehensions.iter();
        let Some(first_comprehension) = comprehensions_iter.next() else {
            unreachable!("Comprehension must contain at least one generator");
        };
        self.infer_maybe_standalone_expression(&first_comprehension.iter, TypeContext::default());
    }

    /// Derive the type context for a generator expression's yielded element from the expected type
    /// of the generator expression itself.
    ///
    /// We model the generator expression as a synthetic `GeneratorType[T, None, None]` or
    /// `AsyncGeneratorType[T, None]`, then ask constraint-set assignability to solve for `T` against
    /// the expected annotation. The solved `T` becomes the type context for the expression being
    /// yielded, so normal assignability handles protocols and unions like `Iterable[int] | None`
    /// without adding target-specific special cases here.
    fn generator_yield_type_context(
        &self,
        tcx: TypeContext<'db>,
        evaluation_mode: EvaluationMode,
    ) -> TypeContext<'db> {
        let db = self.db();
        let env = self.program_environment();
        let Some(annotation) = tcx.expected_type() else {
            return TypeContext::default();
        };

        let yield_typevar = BoundTypeVarInstance::synthetic(
            db,
            env,
            Name::new_static("_GeneratorYieldT"),
            TypeVarVariance::Covariant,
        );
        let yield_ty = Type::TypeVar(yield_typevar);
        let none = Type::none(db, env);
        let generator_ty = if evaluation_mode.is_async() {
            KnownClass::AsyncGeneratorType.to_specialized_instance(db, env, &[yield_ty, none])
        } else {
            KnownClass::GeneratorType.to_specialized_instance(db, env, &[yield_ty, none, none])
        };

        let generic_context = GenericContext::from_typevar_instances(db, env, [yield_typevar]);
        let inferable = generic_context.inferable_typevars(db);
        let path_bounds =
            generator_ty.assignable_solutions_with_inferable(db, env, annotation, inferable);
        let constraints = ConstraintSetBuilder::new();
        let Solutions::Constrained(solutions) = path_bounds.solve(db, env, &constraints) else {
            return TypeContext::default();
        };

        let mut yield_tcx: Option<UnionAccumulator<'db>> = None;
        for solution in solutions.into_vec() {
            for binding in solution.solved_typevars {
                if binding.bound_typevar != yield_typevar {
                    continue;
                }
                match &mut yield_tcx {
                    Some(accumulator) => {
                        accumulator.add(db, env, binding.solution);
                    }
                    None => yield_tcx = Some(UnionAccumulator::new(binding.solution)),
                }
            }
        }

        tcx.with_expected_type(yield_tcx.map(|accumulator| accumulator.into_type(db, env)))
    }

    fn infer_generator_expression(
        &mut self,
        generator: &ast::ExprGenerator,
        tcx: TypeContext<'db>,
    ) -> Type<'db> {
        let db = self.db();
        let env = self.program_environment();
        let ast::ExprGenerator {
            range: _,
            node_index: _,
            elt,
            generators,
            parenthesized: _,
        } = generator;

        self.infer_first_comprehension_iter(generators);

        let Some(scope_id) = self
            .index
            .try_node_scope(NodeWithScopeRef::GeneratorExpression(generator))
        else {
            return Type::unknown();
        };
        let evaluation_mode =
            EvaluationMode::from_is_async(scope_id.is_async_comprehension(self.index));
        let yield_tcx = self.generator_yield_type_context(tcx, evaluation_mode);
        let scope = scope_id.to_scope_id(self.db(), self.program_file());
        let inference = infer_scope_types(self.db(), scope, yield_tcx);
        self.extend_scope(inference);
        let yield_type = self.comprehension_element_type(elt, inference);

        if evaluation_mode.is_async() {
            KnownClass::AsyncGeneratorType.to_specialized_instance(
                db,
                env,
                &[yield_type, Type::none(db, env)],
            )
        } else {
            KnownClass::GeneratorType.to_specialized_instance(
                db,
                env,
                &[yield_type, Type::none(db, env), Type::none(db, env)],
            )
        }
    }

    fn comprehension_element_type(
        &self,
        element: &ast::Expr,
        inference: &ScopeInference<'db>,
    ) -> Type<'db> {
        let db = self.db();
        let env = self.program_environment();
        let element_type = inference.expression_type(element);
        if element.is_starred_expr() {
            element_type
                .iterate(db, env)
                .homogeneous_element_type(db, env)
        } else {
            element_type
        }
    }

    /// Return specialization(s) of the collection class (list, dict, set) based on the type context and the inferred
    /// element / key-value types from the comprehension expression.
    fn infer_comprehension_specialization<const N: usize>(
        &mut self,
        collection_class: KnownClass,
        collection_expr: ast::ExprRef<'_>,
        elements: [Option<&ast::Expr>; N],
        scope: ScopeId<'db>,
        tcx: TypeContext<'db>,
    ) -> Option<Type<'db>> {
        self.infer_collection_with_union_context(tcx, |builder, narrowed_tcx| {
            let inference = infer_scope_types(builder.db(), scope, narrowed_tcx);
            builder.extend_scope(inference);

            builder.infer_collection_literal_impl(
                collection_class,
                Some(collection_expr),
                &[elements],
                &mut |_builder, (_, elt, _)| inference.expression_type(elt),
                narrowed_tcx,
            )
        })
    }

    fn infer_list_comprehension_expression(
        &mut self,
        listcomp: &ast::ExprListComp,
        tcx: TypeContext<'db>,
    ) -> Type<'db> {
        let db = self.db();
        let ast::ExprListComp {
            range: _,
            node_index: _,
            elt,
            generators,
        } = listcomp;

        self.infer_first_comprehension_iter(generators);

        let Some(scope_id) = self
            .index
            .try_node_scope(NodeWithScopeRef::ListComprehension(listcomp))
        else {
            return Type::unknown();
        };
        let scope = scope_id.to_scope_id(self.db(), self.program_file());

        self.infer_comprehension_specialization(
            KnownClass::List,
            listcomp.into(),
            [Some(elt)],
            scope,
            tcx,
        )
        .unwrap_or_else(|| {
            KnownClass::List.to_specialized_instance(
                db,
                self.program_environment(),
                &[Type::unknown()],
            )
        })
    }

    fn infer_set_comprehension_expression(
        &mut self,
        setcomp: &ast::ExprSetComp,
        tcx: TypeContext<'db>,
    ) -> Type<'db> {
        let db = self.db();
        let ast::ExprSetComp {
            range: _,
            node_index: _,
            elt,
            generators,
        } = setcomp;

        self.infer_first_comprehension_iter(generators);

        let Some(scope_id) = self
            .index
            .try_node_scope(NodeWithScopeRef::SetComprehension(setcomp))
        else {
            return Type::unknown();
        };
        let scope = scope_id.to_scope_id(self.db(), self.program_file());

        self.infer_comprehension_specialization(
            KnownClass::Set,
            setcomp.into(),
            [Some(elt)],
            scope,
            tcx,
        )
        .unwrap_or_else(|| {
            KnownClass::Set.to_specialized_instance(
                db,
                self.program_environment(),
                &[Type::unknown()],
            )
        })
    }

    fn infer_dict_comprehension_expression(
        &mut self,
        dictcomp: &ast::ExprDictComp,
        tcx: TypeContext<'db>,
    ) -> Type<'db> {
        let db = self.db();
        let ast::ExprDictComp {
            range: _,
            node_index: _,
            key,
            value,
            generators,
        } = dictcomp;

        self.infer_first_comprehension_iter(generators);

        let Some(scope_id) = self
            .index
            .try_node_scope(NodeWithScopeRef::DictComprehension(dictcomp))
        else {
            return Type::unknown();
        };
        let scope = scope_id.to_scope_id(self.db(), self.program_file());

        self.infer_comprehension_specialization(
            KnownClass::Dict,
            dictcomp.into(),
            [key.as_deref(), Some(value)],
            scope,
            tcx,
        )
        .unwrap_or_else(|| {
            KnownClass::Dict.to_specialized_instance(
                db,
                self.program_environment(),
                &[Type::unknown(), Type::unknown()],
            )
        })
    }

    fn infer_generator_expression_scope(
        &mut self,
        generator: &ast::ExprGenerator,
        tcx: TypeContext<'db>,
    ) {
        let db = self.db();
        let ast::ExprGenerator {
            range: _,
            node_index: _,
            elt,
            generators,
            parenthesized: _,
        } = generator;

        let elt_tcx = if elt.is_starred_expr() {
            tcx.map(|yield_ty| {
                KnownClass::Iterable.to_specialized_instance(
                    db,
                    self.program_environment(),
                    &[yield_ty],
                )
            })
        } else {
            tcx
        };
        self.infer_expression(elt, elt_tcx);
        self.infer_comprehensions(generators);
    }

    fn infer_list_comprehension_expression_scope(
        &mut self,
        listcomp: &ast::ExprListComp,
        tcx: TypeContext<'db>,
    ) {
        let ast::ExprListComp {
            range: _,
            node_index: _,
            elt,
            generators,
        } = listcomp;

        // Infer the element type using the outer type context.
        let elts = [[Some(elt.as_ref())]];
        let mut infer_elt_ty =
            |builder: &mut Self, (_, elt, tcx)| builder.infer_expression(elt, tcx);

        self.infer_collection_literal(
            KnownClass::List,
            Some(listcomp.into()),
            &elts,
            &mut infer_elt_ty,
            tcx,
        );

        self.infer_comprehensions(generators);
    }

    fn infer_set_comprehension_expression_scope(
        &mut self,
        setcomp: &ast::ExprSetComp,
        tcx: TypeContext<'db>,
    ) {
        let ast::ExprSetComp {
            range: _,
            node_index: _,
            elt,
            generators,
        } = setcomp;

        // Infer the element type using the outer type context.
        let elts = [[Some(elt.as_ref())]];
        let mut infer_elt_ty =
            |builder: &mut Self, (_, elt, tcx)| builder.infer_expression(elt, tcx);

        self.infer_collection_literal(
            KnownClass::Set,
            Some(setcomp.into()),
            &elts,
            &mut infer_elt_ty,
            tcx,
        );

        self.infer_comprehensions(generators);
    }

    fn infer_dict_comprehension_expression_scope(
        &mut self,
        dictcomp: &ast::ExprDictComp,
        tcx: TypeContext<'db>,
    ) {
        let ast::ExprDictComp {
            range: _,
            node_index: _,
            key,
            value,
            generators,
        } = dictcomp;

        if key.is_some() {
            // Infer the key and value types using the outer type context.
            let elts = [[key.as_deref(), Some(value.as_ref())]];
            let mut infer_elt_ty =
                |builder: &mut Self, (_, elt, tcx)| builder.infer_expression(elt, tcx);

            self.infer_collection_literal(
                KnownClass::Dict,
                Some(dictcomp.into()),
                &elts,
                &mut infer_elt_ty,
                tcx,
            );
        } else {
            // Dict-unpack comprehensions are typed by the outer expression inference. Inferring
            // them through the collection-literal helper here would report the same invalid
            // mapping diagnostic twice.
            self.infer_expression(value, TypeContext::default());
        }

        self.infer_comprehensions(generators);
    }

    fn infer_comprehensions(&mut self, comprehensions: &[ast::Comprehension]) {
        let mut comprehensions_iter = comprehensions.iter();
        let Some(first_comprehension) = comprehensions_iter.next() else {
            unreachable!("Comprehension must contain at least one generator");
        };
        self.infer_comprehension(first_comprehension, true);
        for comprehension in comprehensions_iter {
            self.infer_comprehension(comprehension, false);
        }
    }

    fn infer_comprehension(&mut self, comprehension: &ast::Comprehension, is_first: bool) {
        let db = self.db();
        let env = self.program_environment();
        let ast::Comprehension {
            range: _,
            node_index: _,
            target,
            iter,
            ifs,
            is_async,
        } = comprehension;

        self.infer_target(target, iter, &|builder, tcx| {
            // TODO: `infer_comprehension_definition` reports a diagnostic if `iter_ty` isn't iterable
            //  but only if the target is a name. We should report a diagnostic here if the target isn't a name:
            //  `[... for a.x in not_iterable]
            let (iterable_type, element_type) = if is_first {
                let result =
                    infer_expression_types(builder.db(), builder.index.expression(iter), tcx);
                (
                    result.expression_type(iter),
                    builder
                        .precise_iterable_element_type(iter, |expr| result.expression_type(expr)),
                )
            } else {
                let iterable_type = builder.infer_maybe_standalone_expression(iter, tcx);
                (
                    iterable_type,
                    builder
                        .precise_iterable_element_type(iter, |expr| builder.expression_type(expr)),
                )
            };
            if !*is_async && let Some(element_type) = element_type {
                element_type
            } else {
                iterable_type
                    .iterate(db, env)
                    .homogeneous_element_type(db, env)
            }
        });

        for expr in ifs {
            let test_ty = self.infer_maybe_standalone_expression(expr, TypeContext::default());

            if let Err(err) = test_ty.try_bool(db, env) {
                err.report_diagnostic(&self.context, expr);
            }

            self.check_condition_redundancy(expr, test_ty);
        }
    }

    fn infer_comprehension_definition(
        &mut self,
        comprehension: &ComprehensionDefinitionKind<'db>,
        definition: Definition<'db>,
    ) {
        let db = self.db();
        let iterable = comprehension.iterable(self.module());
        let target = comprehension.target(self.module());

        let mut infer_iterable_type = || {
            let expression = self.index.expression(iterable);
            let result = infer_expression_types(self.db(), expression, TypeContext::default());
            let iterable_type = result.expression_type(iterable);
            let element_type = if comprehension.is_async() {
                None
            } else {
                self.precise_iterable_element_type(iterable, |expr| result.expression_type(expr))
            };

            // Two things are different if it's the first comprehension:
            // (1) We must lookup the `ScopedExpressionId` of the iterable expression in the outer scope,
            //     because that's the scope we visit it in the semantic index builder
            // (2) We must *not* call `self.extend()` on the result of the type inference,
            //     because `ScopedExpressionId`s are only meaningful within their own scope, so
            //     we'd add types for random wrong expressions in the current scope
            if !(comprehension.is_first() && target.is_name_expr()) {
                self.extend_expression_unchecked(result);
            }

            (iterable_type, element_type)
        };

        let target_type = match comprehension.target_kind() {
            TargetKind::Sequence(unpack_position, unpack) => {
                let unpacked = infer_unpack_types(self.db(), unpack);
                if unpack_position == UnpackPosition::First {
                    self.context.extend(unpacked.context_result());
                }

                unpacked.expression_type(target)
            }
            TargetKind::Single => {
                let (iterable_type, element_type) = infer_iterable_type();

                if let Some(element_type) = element_type {
                    element_type
                } else {
                    let env = self.program_environment();
                    iterable_type
                        .try_iterate_with_mode(
                            db,
                            env,
                            EvaluationMode::from_is_async(comprehension.is_async()),
                        )
                        .map(|tuple| tuple.homogeneous_element_type(db, env))
                        .unwrap_or_else(|err| {
                            err.report_diagnostic(&self.context, iterable_type, iterable.into());
                            err.fallback_element_type(db, env)
                        })
                }
            }
        };

        self.expressions.insert(target.into(), target_type);
        self.add_binding(target.into(), definition)
            .insert(self, target_type);
    }

    fn infer_named_expression(&mut self, named: &ast::ExprNamed) -> Type<'db> {
        // See https://peps.python.org/pep-0572/#differences-between-assignment-expressions-and-assignment-statements
        if named.target.is_name_expr() && !self.in_string_annotation() {
            let definition = self.index.expect_single_definition(named);
            let result = infer_definition_types(self.db(), definition);
            self.extend_definition(definition, result);
            result.binding_type(definition)
        } else {
            // String annotations have no indexed definitions, and syntactically invalid targets
            // cannot define a name. Both sides still need inference to preserve their diagnostics.
            self.infer_expression(&named.target, TypeContext::default());
            self.infer_expression(&named.value, TypeContext::default());
            Type::unknown()
        }
    }

    fn infer_named_expression_definition(
        &mut self,
        named: &'ast ast::ExprNamed,
        definition: Definition<'db>,
    ) -> Type<'db> {
        let ast::ExprNamed {
            range: _,
            node_index: _,
            target,
            value,
        } = named;

        let add = self.add_binding(named.target.as_ref().into(), definition);

        let ty = self.infer_expression(value, add.type_context);
        self.store_expression_type(target, ty);
        add.insert(self, ty)
    }

    /// Evaluate an already-inferred expression, preserving the absence of a result.
    fn expression_truthiness(
        &self,
        expression: &ast::Expr,
        context: ExpressionContext,
    ) -> Truthiness {
        TruthinessAnalyzer::new(
            self.db(),
            self.program_environment(),
            |node| self.expression_type(node),
            |node| self.comparison_truthiness.get(&node.into()).copied(),
        )
        .truthiness(expression, context)
    }

    /// Truthiness is genuinely ambiguous for a gradual value. An unfinished
    /// scalar return has no truthiness yet. In a return annotation, defer
    /// the choice until its input is known, without forwarding any bounds
    /// or evidence from the condition to the result.
    fn pending_condition(&self, test: &ast::Expr) -> Option<Type<'db>> {
        if !self
            .inference_flags()
            .contains(InferenceFlags::IN_RETURN_TYPE)
        {
            return None;
        }
        let db = self.db();
        let env = self.program_environment();
        let waiting = std::cell::Cell::new(None);
        // Use the same evaluation paths as the test itself. A skipped
        // operand or an unknown list element need not affect the condition.
        TruthinessAnalyzer::new(
            db,
            env,
            |node| {
                let ty = self.expression_type(node);
                if waiting.get().is_none() {
                    waiting.set(
                        ty.expose_return_reference(db, env)
                            .pending_truth_input(db, env),
                    );
                }
                ty
            },
            |node| self.comparison_truthiness.get(&node.into()).copied(),
        )
        .truthiness(test, ExpressionContext::Condition);

        waiting
            .get()
            .or_else(|| {
                self.expressions
                    .get(test.into())?
                    .pending_truthiness(db, env)
            })
            .filter(|ty| {
                ty.observe_return(
                    db,
                    env,
                    self.scope(),
                    self.recursive_type_expression_definition(),
                )
                .only_return_estimates(db)
            })
    }

    fn delayed_value(&self, expression: &ast::Expr, value: Type<'db>) -> Option<Type<'db>> {
        if !self
            .inference_flags()
            .contains(InferenceFlags::IN_RETURN_TYPE)
            || !matches!(
                expression,
                ast::Expr::BoolOp(_)
                    | ast::Expr::If(_)
                    | ast::Expr::BinOp(_)
                    | ast::Expr::UnaryOp(_)
                    | ast::Expr::Compare(_)
            )
            || !value.needs_return_calculation(self.db())
        {
            return None;
        }
        let db = self.db();
        let def = self.recursive_type_expression_definition()?;
        if def.scope(db) != self.scope() {
            return None;
        }
        let operands = ReturnExpression::operands(db, None, self.index, expression, |k| {
            self.expressions.get(k).copied()
        })?;
        if !operands
            .iter()
            .any(|(_, v)| v.calculation_input(db).is_some())
        {
            return None;
        }
        let expr = ReturnExpression::new(
            db,
            def,
            self.enclosing_node_key(expression.into()),
            NodeKey::from_node(expression),
            operands.into_boxed_slice(),
        );
        let result = value.delayed_response(db, expr)?;
        if let ast::Expr::If(e) = expression
            && let Some(prefix) = self.skipped_condition(
                &e.test,
                self.expression_type(&e.body),
                self.expression_type(&e.orelse),
            )
            && let Some(result) = result.with_prefix(db, self.program_environment(), prefix)
        {
            return Some(result);
        }
        Some(result)
    }

    /// A short-circuit prefix can independently supply one arm even while
    /// the condition's other paths depend on a pending return.
    fn skipped_condition(
        &self,
        test: &ast::Expr,
        yes: Type<'db>,
        no: Type<'db>,
    ) -> Option<Type<'db>> {
        let db = self.db();
        let env = self.program_environment();
        // Determine which paths can finish using only supplied inputs.
        // Suppress the paths needing a missing value or a missing implicit
        // truthiness result in this read only. If none finish we have no
        // prefix to contribute. This calculation cannot prove divergence.
        let answer = TruthinessAnalyzer::new(
            db,
            env,
            |node| {
                let v = self.expression_type(node);
                if v.only_return_estimates(db) || v.pending_truthiness(db, env).is_some() {
                    Type::Never
                } else if let Some(u) = v.as_union()
                    && u.elements(db).iter().any(|t| t.is_return_estimate())
                {
                    UnionType::from_elements(
                        db,
                        env,
                        u.elements(db)
                            .iter()
                            .copied()
                            .filter(|t| !t.is_return_estimate()),
                    )
                } else {
                    v
                }
            },
            |node| self.comparison_truthiness.get(&node.into()).copied(),
        )
        .truthiness(test, ExpressionContext::Condition);
        match answer {
            Truthiness::Uninhabited => None,
            Truthiness::AlwaysTrue => Some(yes),
            Truthiness::AlwaysFalse => Some(no),
            Truthiness::Ambiguous => Some(UnionType::from_two_elements(db, env, yes, no)),
        }
        .filter(|v| *v != Type::Never)
    }

    /// Is this input necessary for the condition to complete? Keep other
    /// inputs gradual so optional paths remain possible.
    fn pending_test(&self, test: &ast::Expr, ty: Type<'db>, pending: Type<'db>) -> Type<'db> {
        let required = pending.waiting_on_condition(self.db(), ty);
        if required != pending {
            return required;
        }
        let found = std::cell::Cell::new(None);
        let db = self.db();
        let truth = TruthinessAnalyzer::new(
            db,
            self.program_environment(),
            |node| {
                let v = self.expression_type(node);
                let candidate = pending.waiting_on_condition(db, v);
                if candidate != pending {
                    found.set(Some(candidate));
                    Type::Never
                } else {
                    Type::unknown()
                }
            },
            |_| None,
        )
        .truthiness(test, ExpressionContext::Condition);
        if truth.is_uninhabited() {
            found.get().unwrap_or(pending)
        } else {
            pending
        }
    }

    fn infer_if_expression(
        &mut self,
        if_expression: &ast::ExprIf,
        tcx: TypeContext<'db>,
    ) -> Type<'db> {
        let db = self.db();
        let env = self.program_environment();
        let ast::ExprIf {
            range: _,
            node_index: _,
            test,
            body,
            orelse,
        } = if_expression;

        let test_ty = self.infer_maybe_standalone_expression(test, TypeContext::default());
        let (body_ty, orelse_ty) = if is_collection_literal(body)
            && prefer_collection_literal_peer_context(db, env, tcx)
            && !is_nonempty_collection_literal_with_empty_peer(body, orelse)
        {
            // Infer the peer branch first so the body can use its type as context.
            let orelse_ty = self.infer_expression(orelse, tcx);
            let body_ty = self.infer_expression_with_collection_literal_peer_context(
                body,
                tcx,
                Some(orelse_ty),
            );
            (body_ty, orelse_ty)
        } else {
            let body_ty = self.infer_expression(body, tcx);
            let orelse_ty = self.infer_expression_with_collection_literal_peer_context(
                orelse,
                tcx,
                Some(body_ty),
            );
            (body_ty, orelse_ty)
        };

        let test_truthiness = match test_ty.try_bool(db, env) {
            Ok(_) => self.expression_truthiness(test, ExpressionContext::Condition),
            Err(err) => {
                err.report_diagnostic(&self.context, &**test);
                err.fallback_truthiness()
            }
        };

        self.check_condition_redundancy(test, test_ty);

        // Both arms of a nested test can be truthy even when evaluating
        // its condition never finishes. Wait for a pending condition
        // before treating the outer branch as independently reachable.
        let waiting = self
            .inference_flags()
            .contains(InferenceFlags::IN_RETURN_TYPE)
            && test_ty.only_return_estimates(db);
        if (test_truthiness.is_ambiguous() || (waiting && !test_truthiness.is_uninhabited()))
            && (body_ty != Type::Never || orelse_ty != Type::Never)
            && let Some(pending) = self.pending_condition(test)
        {
            return pending
                .pending_choice(db, env, test_ty, body_ty, orelse_ty, false)
                .unwrap_or_else(|| {
                    let wait = self.pending_test(test, test_ty, pending);
                    self.skipped_condition(test, body_ty, orelse_ty)
                        .map(|arm| UnionType::from_annotation_pair(db, env, arm, wait))
                        .unwrap_or(wait)
                });
        }

        match test_truthiness {
            Truthiness::AlwaysTrue => body_ty,
            Truthiness::AlwaysFalse => orelse_ty,
            Truthiness::Ambiguous
                if self
                    .inference_flags()
                    .contains(InferenceFlags::IN_RETURN_TYPE)
                    && (body_ty.is_return_estimate() || orelse_ty.is_return_estimate())
                    && test_ty.is_fixed_arm(db, env) =>
            {
                body_ty
                    .pending_union(db, env, orelse_ty)
                    .or_else(|| orelse_ty.pending_union(db, env, body_ty))
                    .unwrap_or_else(|| UnionType::from_two_elements(db, env, body_ty, orelse_ty))
            }
            Truthiness::Ambiguous => UnionType::from_two_elements(db, env, body_ty, orelse_ty),
            Truthiness::Uninhabited => Type::Never,
        }
    }

    fn infer_lambda_body(&mut self, lambda_expression: &ast::ExprLambda, tcx: TypeContext<'db>) {
        self.infer_expression(&lambda_expression.body, tcx);
    }

    fn infer_lambda_expression(
        &mut self,
        lambda_expression: &ast::ExprLambda,
        tcx: TypeContext<'db>,
    ) -> Type<'db> {
        let db = self.db();
        let env = self.program_environment();
        let ast::ExprLambda {
            range: _,
            node_index: _,
            parameters,
            body: _,
        } = lambda_expression;

        // In stub files, default values may reference names that are defined later in the file.
        let previous_deferred_state = self.replace_deferred_state(self.in_stub().into());

        // TODO: We could perform multi-inference here if there are multiple `Callable` annotations
        // in the union/intersection.
        let callable_tcx = if let Some(tcx) = tcx.expected_type()
            && let Some(callable) = tcx
                .filter_union(db, env, Type::is_callable_type)
                .resolve_type_alias(db)
                .as_callable()
        {
            match callable.signatures(self.db()).overloads.as_slice() {
                [signature] => Some(signature),
                // TODO: We could similarly perform multi-inference here if there are multiple overloads.
                _ => None,
            }
        } else {
            None
        };

        // The synthetic `P.args` and `P.kwargs` describe an entire ParamSpec tail.
        // Only the fixed prefix gives types for individual positional lambda parameters.
        let mut parameter_types = match callable_tcx.map(Signature::parameters) {
            Some(params) if let Some((prefix, _)) = params.as_paramspec_with_prefix() => prefix,
            Some(params) => params.as_slice(),
            None => &[],
        }
        .iter()
        .map(|parameter| {
            let ty = parameter.annotated_type();
            (!ty.is_provisional_marker()).then_some(ty)
        });

        let parameters = if let Some(parameters) = parameters {
            let positional_only = parameters
                .posonlyargs
                .iter()
                .map(|param| {
                    let parameter = Parameter::positional_only(Some(param.name().id.clone()))
                        .with_inferred_type(Type::Dynamic(DynamicType::UnknownLambdaParameter))
                        .with_optional_default_type(param.default().map(|default_expr| {
                            self.infer_expression(default_expr, TypeContext::default())
                                .replace_parameter_defaults(db, env)
                        }));

                    if let Some(annotated_type) = parameter_types.next().flatten() {
                        parameter.with_annotated_type(annotated_type)
                    } else {
                        parameter
                    }
                })
                .collect::<Vec<_>>();
            let positional_or_keyword = parameters
                .args
                .iter()
                .map(|param| {
                    let parameter = Parameter::positional_or_keyword(param.name().id.clone())
                        .with_inferred_type(Type::Dynamic(DynamicType::UnknownLambdaParameter))
                        .with_optional_default_type(param.default().map(|default_expr| {
                            self.infer_expression(default_expr, TypeContext::default())
                                .replace_parameter_defaults(db, env)
                        }));

                    if let Some(annotated_type) = parameter_types.next().flatten() {
                        parameter.with_annotated_type(annotated_type)
                    } else {
                        parameter
                    }
                })
                .collect::<Vec<_>>();
            let variadic = parameters.vararg.as_ref().map(|param| {
                Parameter::variadic(param.name().id.clone())
                    .with_inferred_type(Type::Dynamic(DynamicType::UnknownLambdaParameter))
            });
            let keyword_only = parameters
                .kwonlyargs
                .iter()
                .map(|param| {
                    Parameter::keyword_only(param.name().id.clone())
                        .with_inferred_type(Type::Dynamic(DynamicType::UnknownLambdaParameter))
                        .with_optional_default_type(param.default().map(|default_expr| {
                            self.infer_expression(default_expr, TypeContext::default())
                                .replace_parameter_defaults(db, env)
                        }))
                })
                .collect::<Vec<_>>();
            let keyword_variadic = parameters.kwarg.as_ref().map(|param| {
                Parameter::keyword_variadic(param.name().id.clone())
                    .with_inferred_type(Type::Dynamic(DynamicType::UnknownLambdaParameter))
            });

            let parameters = positional_only
                .into_iter()
                .chain(positional_or_keyword)
                .chain(variadic)
                .chain(keyword_only)
                .chain(keyword_variadic);

            Parameters::from_annotation(db, parameters)
        } else {
            Parameters::empty()
        };

        self.deferred_state = previous_deferred_state;

        let Some(scope_id) = self
            .index
            .try_node_scope(NodeWithScopeRef::Lambda(lambda_expression))
        else {
            return Type::unknown();
        };

        let scope = scope_id.to_scope_id(self.db(), self.program_file());

        // If we have a direct `Callable` type context, we can infer the body with the annotated
        // return type as type context.
        let return_tcx = if let Some(signature) = callable_tcx {
            match signature.return_ty {
                Type::Dynamic(DynamicType::Unknown) => TypeContext::preference(None),
                _ => tcx.with_expected_type(Some(signature.return_ty)),
            }
        } else {
            // TODO: Useful inference of a lambda's return type will require a different approach,
            // which does the inference of the body expression based on arguments at each call site,
            // rather than eagerly computing a return type without knowing the argument types.
            TypeContext::preference(None)
        };

        let inference = infer_scope_types(self.db(), scope, return_tcx);
        self.extend_scope(inference);

        let return_ty = inference.expression_type(lambda_expression.body.as_ref());
        Type::Callable(CallableType::new(
            self.db(),
            CallableSignature::single(Signature::new(parameters, return_ty)),
            CallableTypeKind::FunctionLike,
        ))
    }

    /// Attempt to narrow a splatted dictionary argument based on the narrowed types of individual
    /// keys, if any.
    ///
    /// Returns the intersection between the dictionary type and a synthesized typed dict of any narrowed
    /// keys, or `None` otherwise.
    fn try_narrow_dict_kwargs(
        &self,
        argument_type: Type<'db>,
        argument: &'ast ast::ArgOrKeyword,
    ) -> Option<Type<'db>> {
        // Parsed string annotations are not indexed, so their keyword arguments have no
        // use-definition information from which to narrow dictionary keys.
        if self.in_string_annotation() {
            return None;
        }

        let env = self.program_environment();
        let db = self.db();
        let file_scope_id = self.scope().file_scope_id(db);
        let use_def = self.index.use_def_map(db, file_scope_id);

        let keyword = argument.as_variadic()?;

        if !argument_type
            .as_nominal_instance()?
            .has_known_class(db, KnownClass::Dict)
        {
            return None;
        }

        let definition_key = |definition: Definition<'_>| {
            let key = match definition.kind(db) {
                DefinitionKind::DictKeyAssignment(assignment) => assignment.key(self.module()),
                DefinitionKind::Assignment(assignment) => {
                    &assignment.target(self.module()).as_subscript_expr()?.slice
                }
                DefinitionKind::AnnotatedAssignment(assignment) => {
                    &assignment.target(self.module()).as_subscript_expr()?.slice
                }
                _ => return None,
            };

            Some(key.as_string_literal_expr()?.value.to_str())
        };

        // Collect the types of each distinct key.
        let mut elements: Vec<(&str, Type<'db>)> = Vec::new();
        for bindings in
            use_def.multi_bindings_at_use(keyword.scoped_use_id(db, self.program_file()))
        {
            let place = place_from_bindings_with_reachability_cache(
                db,
                env,
                bindings.clone(),
                self.reachability_cache(),
            );
            let Some(key) = place.first_definition.and_then(definition_key) else {
                continue;
            };

            if let Place::Defined(DefinedPlace {
                ty: field_ty,
                definedness: Definedness::AlwaysDefined,
                ..
            }) = place.place
            {
                elements.push((key, field_ty));
            }
        }

        if elements.is_empty() {
            return None;
        }

        // Synthesize overloads for `__getitem__` based on known dictionary elements.
        let getitem_overloads = elements.into_iter().map(|(name, ty)| {
            Signature::new(
                Parameters::standard([
                    Parameter::positional_only(Some(Name::new_static("self"))),
                    Parameter::positional_or_keyword(Name::new_static("key"))
                        .with_annotated_type(Type::string_literal(db, name)),
                ]),
                ty,
            )
        });

        let getitem_protocol = Type::protocol_with_methods(
            db,
            env,
            [(
                "__getitem__",
                CallableType::new(
                    db,
                    CallableSignature::from_overloads(getitem_overloads),
                    CallableTypeKind::FunctionLike,
                ),
            )],
        );

        // Note that we return an intersection to preserve the original dictionary type,
        // as it may contain keys that were not explicitly assigned to.
        Some(IntersectionType::from_elements(
            db,
            env,
            [argument_type, getitem_protocol],
        ))
    }

    /// Infer the variadic argument types needed for call binding and emit the shared diagnostics
    /// for invalid `*args` and `**kwargs` inputs.
    fn prepare_call_arguments<'a>(
        &mut self,
        arguments: &'a ast::Arguments,
    ) -> CallArguments<'a, 'db> {
        let db = self.db();
        let env = self.program_environment();
        let call_arguments =
            CallArguments::from_arguments(arguments, |arg_or_keyword, splatted_value| {
                let ty = self.get_or_infer_expression(splatted_value, TypeContext::default());
                if let ast::ArgOrKeyword::Arg(argument) = arg_or_keyword
                    && argument.is_starred_expr()
                {
                    self.store_expression_type(argument, ty);
                } else if let Some(ty) = self.try_narrow_dict_kwargs(ty, arg_or_keyword) {
                    return ty;
                }

                ty
            })
            .with_known_unpacking(arguments, |expression| self.try_expression_type(expression));

        for arg in &arguments.args {
            if let ast::Expr::Starred(ast::ExprStarred { value, .. }) = arg {
                let iterable_type = self.expression_type(value);
                if let Err(err) = iterable_type.try_iterate(db, env) {
                    err.report_diagnostic(&self.context, iterable_type, value.as_ref().into());
                }
            }
        }

        for keyword in arguments
            .keywords
            .iter()
            .filter(|keyword| keyword.arg.is_none())
        {
            let mapping_type = self.expression_type(&keyword.value);

            if mapping_type.as_paramspec_typevar(self.db()).is_some()
                || mapping_type.unpack_keys_and_items(db, env).is_some()
            {
                continue;
            }

            let Some(builder) = self
                .context
                .report_lint(&INVALID_ARGUMENT_TYPE, &keyword.value)
            else {
                continue;
            };

            builder
                .into_diagnostic("Argument expression after ** must be a mapping type")
                .set_primary_annotation_message(format_args!(
                    "Found `{}`",
                    mapping_type.display(db, env)
                ));
        }

        call_arguments
    }

    // TODO: This should not be needed once we use constraint sets to track the usages of each
    // container literal across a scope.
    // https://github.com/astral-sh/ty/issues/3507
    fn collection_use_constraint_from_specialization(
        &self,
        identity_instance: Type<'db>,
        receiver_generic_context: Option<GenericContext<'db>>,
        call_specialization: Specialization<'db>,
    ) -> Option<Type<'db>> {
        let db = self.db();
        let env = self.program_environment();
        let constraint = identity_instance.apply_specialization(db, call_specialization);
        let Some(receiver_generic_context) = receiver_generic_context else {
            return Some(constraint);
        };

        // Method-local typevars describe requirements imposed by the method, not concrete element
        // types learned for the collection. Until collection-use constraints are represented as
        // projected constraint sets, avoid leaking those method-local typevars into the inferred
        // collection literal type.
        if any_over_type(db, env, constraint, false, |ty| {
            ty.as_typevar().is_some_and(|typevar| {
                !receiver_generic_context.contains(self.db(), typevar.identity(self.db()))
            })
        }) {
            return None;
        }

        Some(constraint)
    }

    fn infer_call_expression(
        &mut self,
        call_expression: &ast::ExprCall,
        tcx: TypeContext<'db>,
    ) -> Type<'db> {
        let callable_type = self.infer_callee(&call_expression.func);

        self.infer_call_expression_impl(call_expression, callable_type, tcx)
    }

    /// Infer a callable expression without introducing new type variable bindings.
    ///
    /// An assignment such as `items = list[T]()` creates an instance, not a generic alias.
    /// Unlike `Items = list[T]`, it requires `T` to be bound in an enclosing generic scope.
    fn infer_callee(&mut self, expression: &ast::Expr) -> Type<'db> {
        let previous_binding_context = self.typevar_binding_context.take();
        let previous_check_unbound = self
            .context
            .inference_flags
            .replace(InferenceFlags::CHECK_UNBOUND_TYPEVARS, true);
        let callable_type =
            self.infer_maybe_standalone_expression(expression, TypeContext::default());
        self.context.inference_flags.set(
            InferenceFlags::CHECK_UNBOUND_TYPEVARS,
            previous_check_unbound,
        );
        self.typevar_binding_context = previous_binding_context;
        callable_type
    }

    fn infer_empty_list_or_set_constructor(
        &mut self,
        collection_class: KnownClass,
        call_expression: &ast::ExprCall,
        tcx: TypeContext<'db>,
    ) -> Option<Type<'db>> {
        let elements: [[Option<&ast::Expr>; 1]; 0] = [];
        let mut infer_element_ty = |_: &mut Self, _| Type::unknown();

        self.infer_collection_literal(
            collection_class,
            Some(call_expression.into()),
            &elements,
            &mut infer_element_ty,
            tcx,
        )
    }

    /// Infers a truthiness-refined `range` instance for literal built-in `range(...)` calls.
    ///
    /// The refinement only records whether the constructed range is statically non-empty. Dynamic
    /// arguments, keyword arguments, starred arguments, shadowed `range` callables, and invalid
    /// literal forms fall back to the ordinary `range` instance.
    ///
    /// This uses the argument types inferred by normal call binding; it does not re-infer
    /// arguments just to compute the refinement.
    ///
    /// ```python
    /// range(3)        # known non-empty
    /// range(3, 0, -1) # known non-empty
    /// range(n)        # ordinary range
    /// ```
    fn infer_builtin_range_instance_type(
        &self,
        callable_type: Type<'db>,
        arguments: &ast::Arguments,
        call_arguments: &CallArguments<'_, 'db>,
    ) -> Option<Type<'db>> {
        let Type::ClassLiteral(class) = callable_type else {
            return None;
        };
        if !class.is_known(self.db(), KnownClass::Range)
            || !arguments.keywords.is_empty()
            || arguments.args.iter().any(ast::Expr::is_starred_expr)
        {
            return None;
        }

        let int_literal = |argument_index: usize| {
            call_arguments
                .source_types(argument_index)?
                .get_default()?
                .as_int_literal()
        };

        let is_non_empty = match arguments.args.len() {
            1 => int_literal(0)? > 0,
            2 => int_literal(0)? < int_literal(1)?,
            3 => {
                let start = int_literal(0)?;
                let stop = int_literal(1)?;
                let step = int_literal(2)?;

                match step.cmp(&0) {
                    std::cmp::Ordering::Greater => start < stop,
                    std::cmp::Ordering::Less => start > stop,
                    std::cmp::Ordering::Equal => return None,
                }
            }
            _ => return None,
        };

        Some(Type::KnownInstance(KnownInstanceType::Range {
            is_non_empty,
        }))
    }

    /// For `Any` and `Unknown`, `Signature::dynamic` accepts every argument, gives it
    /// no expected type, and returns the callee's type. We can skip binding unless
    /// the call needs additional checks or contributes to collection inference.
    fn can_skip_dynamic_call_binding(
        &self,
        call: &ast::ExprCall,
        callable_type: Type<'db>,
    ) -> bool {
        if !matches!(
            callable_type,
            Type::Dynamic(DynamicType::Any | DynamicType::Unknown)
        ) {
            return false;
        }

        // Check for unpacking before inferring any arguments. Even a trailing
        // `*args` or `**kwargs` sends the entire call through `prepare_call_arguments`.
        if call
            .arguments
            .iter_source_order()
            .any(ArgOrKeyword::is_variadic)
        {
            return false;
        }

        let Some(attribute) = call.func.as_attribute_expr() else {
            return true;
        };

        // The full call path validates TypedDict keys and records constraints
        // on the element types of unannotated collections.
        let receiver = &attribute.value;
        !matches!(self.expression_type(receiver), Type::TypedDict(_))
            && self
                .index
                .unannotated_collection_initializer(receiver)
                .is_none()
    }

    fn infer_call_expression_impl(
        &mut self,
        call_expression: &ast::ExprCall,
        mut callable_type: Type<'db>,
        call_expression_tcx: TypeContext<'db>,
    ) -> Type<'db> {
        fn report_missing_implicit_constructor_call<'db>(
            context: &InferContext<'db, '_>,
            callable_type: Type<'db>,
            call_expression: &ast::ExprCall,
            bindings: &Bindings<'db>,
        ) {
            let db = context.db();
            let env = context.program_environment();
            if bindings.has_implicit_dunder_new_is_possibly_unbound() {
                if let Some(builder) =
                    context.report_lint(&POSSIBLY_MISSING_IMPLICIT_CALL, call_expression)
                {
                    builder.into_diagnostic(format_args!(
                        "Method `__new__` on type `{}` may be missing.",
                        callable_type.display(db, env),
                    ));
                }
            }

            if bindings.has_implicit_dunder_init_is_possibly_unbound() {
                if let Some(builder) =
                    context.report_lint(&POSSIBLY_MISSING_IMPLICIT_CALL, call_expression)
                {
                    builder.into_diagnostic(format_args!(
                        "Method `__init__` on type `{}` may be missing.",
                        callable_type.display(db, env),
                    ));
                }
            }
        }

        let db = self.db();
        let env = self.program_environment();
        let ast::ExprCall {
            range_start: _,
            node_index: _,
            func,
            arguments,
        } = call_expression;

        // A saved bound method exposes its mutable receiver through `__self__`. Preserve literal
        // elements only when the view method is called directly on the dictionary literal.
        if let ast::Expr::Attribute(attribute) = func.as_ref()
            && matches!(attribute.attr.as_str(), "keys" | "values" | "items")
            && let ast::Expr::Dict(dict) = attribute.value.as_ref()
            && let Some((keys, values)) =
                dict_literal_key_value_types(db, env, dict, |expr| self.expression_type(expr))
        {
            let receiver = KnownClass::Dict.to_specialized_instance(db, env, &[keys, values]);
            callable_type = receiver
                .member(db, env, attribute.attr.as_str())
                .place
                .ignore_possibly_undefined()
                .unwrap_or(callable_type);
        }

        if self.can_skip_dynamic_call_binding(call_expression, callable_type) {
            for argument in arguments.iter_source_order() {
                self.infer_expression(argument.value(), TypeContext::default());
            }
            return callable_type;
        }

        // Semantic indexing recognizes only bare empty constructor calls. Confirm that the name
        // still resolves to the corresponding builtin before using later collection constraints.
        let collection_initializer_class = if arguments.is_empty()
            && self
                .index
                .try_expression(call_expression)
                .and_then(|expression| expression.assigned_to(self.db()))
                .is_some()
            && let Some(name) = func.as_name_expr()
            && let Some(known_class) = callable_type
                .as_class_literal()
                .and_then(|class| class.known(self.db()))
            && matches!(
                (name.id.as_str(), known_class),
                ("list", KnownClass::List) | ("set", KnownClass::Set) | ("dict", KnownClass::Dict)
            ) {
            Some(known_class)
        } else {
            None
        };

        if callable_type
            .as_class_literal()
            .is_some_and(|class_literal| class_literal.is_known(self.db(), KnownClass::Dict))
            && let Some(ty) = self.infer_keyword_only_dict_call(
                func,
                arguments,
                (collection_initializer_class == Some(KnownClass::Dict))
                    .then_some(call_expression.into()),
                call_expression_tcx,
            )
        {
            return ty;
        }

        // Handle 3-argument `type(name, bases, dict)`.
        if let Type::ClassLiteral(class) = callable_type
            && class.is_known(self.db(), KnownClass::Type)
        {
            return self.infer_builtins_type_call(call_expression, None);
        }

        // Handle `types.new_class(name, bases, ...)`.
        if let Some(function) = callable_type.as_function_literal()
            && function.is_known(self.db(), KnownFunction::NewClass)
        {
            return self.infer_new_class_call(call_expression, None);
        }

        // Handle `typing.NamedTuple(typename, fields)` and `collections.namedtuple(typename, field_names)`.
        if let Some(namedtuple_kind) = NamedTupleKind::from_type(self.db(), callable_type) {
            return self.infer_namedtuple_call_expression(call_expression, None, namedtuple_kind);
        }

        // Handle `Enum(name, members)`.
        if let Some(base_class) = enum_call::enum_functional_call_base(self.db(), callable_type)
            && let Some(ty) = self.infer_enum_call_expression(call_expression, None, base_class)
        {
            return ty;
        }

        if let Some(typed_dict_module) =
            TypingModule::from_typed_dict_type(self.db(), callable_type)
        {
            return self.infer_typeddict_call_expression(call_expression, None, typed_dict_module);
        }

        if callable_type == Type::SpecialForm(SpecialFormType::TypeForm) {
            return self.infer_type_form_call_expression(call_expression);
        }

        if callable_type.is_notimplemented(self.db()) {
            if let Some(builder) = self.context.report_lint(&NOT_CALLABLE, call_expression) {
                let mut diagnostic = builder.into_diagnostic("`NotImplemented` is not callable");
                diagnostic.annotate(
                    self.context
                        .secondary(&**func)
                        .message("Did you mean `NotImplementedError`?"),
                );
                diagnostic.set_concise_message(
                    "`NotImplemented` is not callable - did you mean `NotImplementedError`?",
                );
                autofix_with_notimplementederror(&self.context, &mut diagnostic, func);
            }
            return Type::unknown();
        }

        let class = match callable_type {
            Type::ClassLiteral(class) => Some(ClassType::NonGeneric(class)),
            Type::GenericAlias(generic) => Some(ClassType::Generic(generic)),
            Type::SubclassOf(subclass) => subclass.subclass_of().into_class(db, env),
            _ => None,
        };

        if let Some(class) = class
            && class.is_typed_dict(db)
        {
            return self.infer_typed_dict_constructor(
                callable_type,
                class,
                call_expression,
                call_expression_tcx,
            );
        }

        // We don't call `Type::try_call`, because we want to perform type inference on the
        // arguments after matching them to parameters, but before checking that the argument types
        // are assignable to any parameter annotations.
        let mut call_arguments = self.prepare_call_arguments(arguments);

        // Special handling for `TypedDict` method calls
        if let ast::Expr::Attribute(ast::ExprAttribute { value, attr, .. }) = func.as_ref() {
            let value_type = self.expression_type(value);
            let method_name = attr.id.as_str();

            if let Type::TypedDict(typed_dict_ty) = value_type
                && matches!(method_name, "get" | "pop" | "setdefault")
                && !arguments.args.is_empty()
                && let Some(first_arg) = (
                    // Validate the key argument for `TypedDict` methods
                    arguments.args.first()
                )
                && let Some(key) = (match first_arg {
                    ast::Expr::StringLiteral(ast::ExprStringLiteral {
                        value: key_literal, ..
                    }) => Some(key_literal.to_str()),
                    _ => self
                        .speculate()
                        .get_or_infer_expression(first_arg, TypeContext::default())
                        .as_string_literal()
                        .map(|key_literal| key_literal.value(self.db())),
                })
            {
                let is_declared = typed_dict_ty.items(self.db()).contains_key(key);

                if let Some(field) = typed_dict_ty.item(self.db(), key) {
                    // Key exists - check if it's a `pop()` on a required field
                    if is_declared && method_name == "pop" && field.is_required() {
                        report_cannot_pop_required_field_on_typed_dict(
                            &self.context,
                            first_arg.into(),
                            Type::TypedDict(typed_dict_ty),
                            key,
                        );
                        return Type::unknown();
                    }

                    if !is_declared
                        && method_name == "get"
                        && arguments.keywords.is_empty()
                        && matches!(arguments.args.len(), 1 | 2)
                    {
                        let default_ty = if let Some(default) = arguments.args.get(1) {
                            self.get_or_infer_expression(
                                default,
                                TypeContext::preference(Some(field.declared_ty)),
                            )
                        } else {
                            Type::none(db, env)
                        };
                        return UnionType::from_two_elements(
                            db,
                            env,
                            field.declared_ty,
                            default_ty,
                        );
                    }

                    if field.is_read_only() {
                        let mutation = match method_name {
                            "pop"
                                if arguments.keywords.is_empty()
                                    && matches!(arguments.args.len(), 1 | 2) =>
                            {
                                Some(("pop", "from"))
                            }
                            "setdefault"
                                if arguments.keywords.is_empty() && arguments.args.len() == 2 =>
                            {
                                Some(("set default for", "on"))
                            }
                            _ => None,
                        };
                        if let Some((action, preposition)) = mutation {
                            // Report errors within the arguments even though this mutation is invalid.
                            for argument in &arguments.args {
                                self.get_or_infer_expression(argument, TypeContext::default());
                            }
                            if let Some(builder) =
                                self.context.report_lint(&INVALID_ARGUMENT_TYPE, first_arg)
                            {
                                let kind = if is_declared { "key" } else { "extra item" };
                                builder.into_diagnostic(format_args!(
                                    "Cannot {action} read-only {kind} \
                                    \"{key}\" {preposition} TypedDict `{}`",
                                    Type::TypedDict(typed_dict_ty).display(db, env),
                                ));
                            }
                            return Type::unknown();
                        }
                    }

                    // Unknown literal keys are concrete extra items, so mutating operations can
                    // use their extra-items type even when arbitrary `str` keys are unsafe.
                    if !is_declared && !field.is_read_only() {
                        match method_name {
                            "pop"
                                if arguments.keywords.is_empty()
                                    && matches!(arguments.args.len(), 1 | 2) =>
                            {
                                return arguments.args.get(1).map_or(
                                    field.declared_ty,
                                    |default| {
                                        UnionType::from_two_elements(
                                            db,
                                            env,
                                            field.declared_ty,
                                            self.get_or_infer_expression(
                                                default,
                                                TypeContext::preference(Some(field.declared_ty)),
                                            ),
                                        )
                                    },
                                );
                            }
                            "setdefault"
                                if arguments.keywords.is_empty() && arguments.args.len() == 2 =>
                            {
                                let default = &arguments.args[1];
                                let default_ty = self.get_or_infer_expression(
                                    default,
                                    TypeContext::preference(Some(field.declared_ty)),
                                );
                                TypedDictKeyAssignment {
                                    context: &self.context,
                                    typed_dict: typed_dict_ty,
                                    full_object_ty: None,
                                    key,
                                    value_ty: default_ty,
                                    typed_dict_node: value.as_ref().into(),
                                    key_node: first_arg.into(),
                                    value_node: default.into(),
                                    assignment_kind: TypedDictAssignmentKind::Constructor,
                                    emit_diagnostic: true,
                                }
                                .validate();
                                return field.declared_ty;
                            }
                            _ => {}
                        }
                    }
                } else if method_name != "get" {
                    // Key not found, report error with suggestion and return early
                    let key_ty = Type::string_literal(self.db(), key);
                    report_invalid_key_on_typed_dict(
                        &self.context,
                        first_arg.into(),
                        first_arg.into(),
                        typed_dict_ty,
                        None,
                        key_ty,
                        &diagnostic::INVALID_TYPED_DICT_KEY,
                    );
                    // Return `Unknown` to prevent the overload system from generating its own error
                    return Type::unknown();
                }
            }
        }

        if let Type::FunctionLiteral(function) = callable_type {
            // Make sure that the `function.definition` is only called when the function is defined
            // in the same file as the one we're currently inferring the types for. This is because
            // the `definition` method accesses the semantic index, which could create a
            // cross-module AST dependency.
            if function.file(self.db()) == self.file()
                && function.definition(self.db()).scope(self.db()) == self.scope()
            {
                self.called_functions.insert(function);
            }

            // Warn when `final()` is called as a function (not a decorator).
            // Type checkers cannot interpret this usage and will not prevent subclassing.
            if function.is_known(self.db(), KnownFunction::Final) {
                if let Some(builder) = self
                    .context
                    .report_lint(&INEFFECTIVE_FINAL, call_expression)
                {
                    let mut diagnostic = builder.into_diagnostic(
                        "Type checkers will not prevent subclassing \
                        when `final()` is called as a function",
                    );
                    diagnostic.info("Use `@final` as a decorator on a class or method instead");
                }
            }
        }

        // Check for unsound calls to abstract classmethods/staticmethods on class objects
        match callable_type {
            Type::BoundMethod(bound_method) => {
                if let Some(function) = bound_method.function(self.db())
                    && let Some(class) = bound_method.self_instance(self.db()).to_class_type(db)
                    && bound_method.class_method(self.db())
                    && function.as_abstract_method(self.db(), class).is_some()
                    && function.has_trivial_body(self.db())
                {
                    report_call_to_abstract_method(
                        &self.context,
                        call_expression,
                        function,
                        "classmethod",
                    );
                }
            }
            Type::FunctionLiteral(function) if function.has_staticmethod_declaration(self.db()) => {
                if let ast::Expr::Attribute(ast::ExprAttribute { value, .. }) = func.as_ref() {
                    let value_type = self.expression_type(value);
                    if let Some(class) = value_type.to_class_type(db) {
                        if function.as_abstract_method(self.db(), class).is_some()
                            && function.has_trivial_body(self.db())
                        {
                            report_call_to_abstract_method(
                                &self.context,
                                call_expression,
                                function,
                                "staticmethod",
                            );
                        }
                    }
                }
            }
            _ => {}
        }

        if let Some(class) = class {
            // It might look odd here that we emit an error for class-literals and generic aliases but not
            // `type[]` types. But it's deliberate! The typing spec explicitly mandates that `type[]` types
            // can be called even though class-literals cannot. This is because even though a protocol class
            // `SomeProtocol` is always an abstract class, `type[SomeProtocol]` can be a concrete subclass of
            // that protocol -- and indeed, according to the spec, type checkers must disallow abstract
            // subclasses of the protocol to be passed to parameters that accept `type[SomeProtocol]`.
            // <https://typing.python.org/en/latest/spec/protocol.html#type-and-class-objects-vs-protocols>.
            if !callable_type.is_subclass_of()
                && self.context.is_lint_enabled(&ABSTRACT_CLASS_INSTANTIATION)
            {
                if let Some(protocol) = class.into_protocol_class(db) {
                    report_attempted_protocol_instantiation(
                        &self.context,
                        call_expression,
                        protocol,
                    );
                } else {
                    let abstract_methods = AbstractMethods::of_class(db, class);
                    if !abstract_methods.is_empty() {
                        report_attempted_instantiation_of_abstract_class(
                            &self.context,
                            call_expression,
                            class,
                            &abstract_methods,
                        );
                    }
                }
            }

            // Inference of correctly-placed `TypeVar`, `ParamSpec`, `NewType`, and
            // `TypeAliasType` definitions is done in `infer_legacy_typevar`,
            // `infer_paramspec`, `infer_newtype_expression`, and
            // `infer_typealiastype_call`, and doesn't use the full call-binding
            // machinery. If we reach here, it means that someone is trying to
            // instantiate one of these in an invalid context.
            match class.known(self.db()) {
                Some(KnownClass::TypeVar | KnownClass::ExtensionsTypeVar) => {
                    if let Some(builder) = self
                        .context
                        .report_lint(&INVALID_LEGACY_TYPE_VARIABLE, call_expression)
                    {
                        builder.into_diagnostic(
                            "A `TypeVar` definition must be a simple variable assignment",
                        );
                    }
                }
                Some(KnownClass::ParamSpec | KnownClass::ExtensionsParamSpec) => {
                    if let Some(builder) = self
                        .context
                        .report_lint(&INVALID_PARAMSPEC, call_expression)
                    {
                        builder.into_diagnostic(
                            "A `ParamSpec` definition must be a simple variable assignment",
                        );
                    }
                }
                Some(KnownClass::TypeVarTuple | KnownClass::ExtensionsTypeVarTuple) => {
                    if let Some(builder) = self
                        .context
                        .report_lint(&INVALID_LEGACY_TYPE_VARIABLE, call_expression)
                    {
                        builder.into_diagnostic(
                            "A `TypeVarTuple` definition must be a simple variable assignment",
                        );
                    }
                }
                Some(KnownClass::NewType) => {
                    if let Some(builder) =
                        self.context.report_lint(&INVALID_NEWTYPE, call_expression)
                    {
                        builder.into_diagnostic(
                            "A `NewType` definition must be a simple variable assignment",
                        );
                    }
                }
                Some(KnownClass::TypeAliasType | KnownClass::ExtensionsTypeAliasType) => {
                    if let Some(builder) = self
                        .context
                        .report_lint(&INVALID_TYPE_ALIAS_TYPE, call_expression)
                    {
                        builder.into_diagnostic(
                            "A `TypeAliasType` definition must be a simple variable assignment",
                        );
                    }
                }
                _ => {}
            }
        }
        let bindings = self
            .bindings_for_call(callable_type, Some(call_expression))
            .match_parameters(db, env, &call_arguments);

        report_missing_implicit_constructor_call(
            &self.context,
            callable_type,
            call_expression,
            &bindings,
        );

        // We ignore type context from the value parameter when inferring the value expression of
        // calls to `cast` or `assert_never`, as the declared parameter type can unintentionally
        // influence the type of nested generic calls, leading to misleading diagnostics.
        let value_context = match callable_type
            .as_function_literal()
            .and_then(|function| function.known(db))
        {
            Some(KnownFunction::Cast) => arguments
                .find_argument_value("val", 1)
                // The outer context can make this cast redundant, but must not introduce errors in
                // its value, such as missing keys in a partial `TypedDict` literal. Redundant casts
                // inside the value are also an intended result of propagation.
                .map(|value| (value, call_expression_tcx)),
            Some(KnownFunction::AssertNever) => arguments
                .find_positional(0)
                .map(|value| (value, TypeContext::default())),
            _ => None,
        };

        let bindings_result = self.infer_and_check_argument_types(
            ArgumentsIter::from_ast(arguments),
            &mut call_arguments,
            &mut |builder, (_, expr, tcx)| {
                if let Some((value, value_tcx)) = value_context
                    && std::ptr::eq(expr, value)
                {
                    return builder.infer_with_type_context_fallback(
                        value_tcx,
                        TypeContext::default(),
                        |builder, tcx| builder.infer_expression(value, tcx),
                    );
                }

                // Permit bare ParamSpecs only in direct names and dotted attributes, so nested
                // type expressions and calls retain their ordinary validation.
                if matches!(
                    callable_type,
                    Type::KnownBoundMethod(
                        KnownBoundMethodType::ConstraintSetLowerBound
                            | KnownBoundMethodType::ConstraintSetUpperBound
                            | KnownBoundMethodType::ConstraintSetEquality
                            | KnownBoundMethodType::ConstraintSetRange
                    )
                ) && is_dotted_name(expr)
                {
                    let previously_allowed = builder
                        .context
                        .inference_flags
                        .replace(InferenceFlags::ALLOW_PARAMSPEC_TYPE_EXPR, true);
                    let ty = builder.infer_expression(expr, tcx);
                    builder.context.inference_flags.set(
                        InferenceFlags::ALLOW_PARAMSPEC_TYPE_EXPR,
                        previously_allowed,
                    );
                    ty
                } else {
                    builder.infer_expression(expr, tcx)
                }
            },
            bindings,
            call_expression_tcx,
        );

        let inferred = match bindings_result {
            Ok(inferred) => inferred,
            Err(CallError(_, bindings)) => {
                self.context.mark_failed_call(call_expression);
                bindings.report_diagnostics(&self.context, call_expression.into());
                return bindings.return_type(db, env);
            }
        };
        let revealed_type = self.revealed_type_for_call(&inferred);
        let mut bindings = inferred.into_bindings();

        self.report_deprecated_call(
            func.as_ref(),
            callable_type,
            bindings
                .deprecated_functions(db)
                .map(|(_, function)| function),
        );

        if let Some(class) = class {
            pydantic::report_discarded_extra_arguments(&self.context, class, arguments, &bindings);
        }

        self.check_type_observations(&bindings, revealed_type, call_expression);

        for binding in bindings.iter_flat_mut() {
            let binding_type = binding.callable_type;
            for (_, overload) in binding.matching_overloads_mut() {
                match binding_type {
                    Type::FunctionLiteral(function_literal) => {
                        if let Some(known_function) = function_literal.known(self.db()) {
                            known_function.check_call(self, overload, call_expression);
                        }
                    }
                    Type::ClassLiteral(class) => {
                        if let Some(known_class) = class.known(self.db()) {
                            known_class.check_call(
                                &self.context,
                                self.index,
                                overload,
                                call_expression,
                            );
                        }
                    }
                    Type::Never => {
                        // In unreachable sections of code, we infer `Never` for symbols that were
                        // defined outside the unreachable part. We still want to emit revealed-type
                        // diagnostics in these sections, so check on the name of the callable here
                        // and assume that it's actually `typing.reveal_type`.
                        let is_reveal_type = match func.as_ref() {
                            ast::Expr::Name(name) => name.id == "reveal_type",
                            ast::Expr::Attribute(attr) => {
                                attr.attr.id == "reveal_type" && is_dotted_name(func)
                            }
                            _ => false,
                        };
                        if is_reveal_type && let Some(first_arg) = arguments.args.first() {
                            let revealed_ty = self.expression_type(first_arg);
                            report_revealed_type(&self.context, revealed_ty, first_arg);
                        }
                    }
                    _ => {}
                }
            }
        }

        // Record the constraints for the receiver of a bound method call, if the receiver is an
        // unannotated collection initializer.
        if let ast::Expr::Attribute(attribute @ ast::ExprAttribute { value, .. }) = func.as_ref() {
            let value_type = self.expression_type(value);

            if let Some(collection_def) = self.index.unannotated_collection_initializer(value)
                && let Some((collection_literal, _)) = value_type.class_specialization(db, env)
            {
                let identity_instance =
                    Type::instance(db, env, collection_literal.identity_specialization(db));
                let collection_generic_context = collection_literal.generic_context(db);
                let identity_bindings = self
                    .infer_attribute_load_impl(attribute, identity_instance)
                    .unwrap_or_else(|recovery_ty| recovery_ty)
                    .inner_type()
                    .bindings(db, env)
                    .match_parameters(db, env, &call_arguments)
                    // Perform inference against the type variables on the receiver's generic context.
                    .with_generic_context(self.db(), collection_generic_context);

                let call_result = self
                    .speculate_without_diagnostics()
                    .infer_and_check_argument_types(
                        ArgumentsIter::from_ast(arguments),
                        &mut call_arguments,
                        // TODO: The argument types have already been inferred and stored in `call_arguments`.
                        // However, `value` would have been inferred to a be a collection with `Divergent`
                        // element types, meaning the type context for a given argument, by which the inferred
                        // type is keyed, may not be the same as the type context we get here. It is not immediately
                        // clear how to retrieve those types, and so we just re-infer the argument expressions
                        // for simplicity.
                        &mut |builder, (_, expr, tcx)| builder.infer_expression(expr, tcx),
                        identity_bindings,
                        call_expression_tcx,
                    );

                if let Ok(inferred) = call_result {
                    let db = self.db();
                    let identity_bindings = inferred.into_bindings();
                    for call_specialization in identity_bindings
                        .iter_flat()
                        .flat_map(CallableBinding::matching_overloads)
                        .filter_map(|(_, identity_overload)| {
                            identity_overload.partial_specialization(db, env)
                        })
                    {
                        // Record the constraints on the receiver's generic context formed by
                        // the arguments to this bound method call.
                        let Some(constraints) = self.collection_use_constraint_from_specialization(
                            identity_instance,
                            collection_generic_context,
                            call_specialization,
                        ) else {
                            continue;
                        };

                        self.collection_use_constraints
                            .entry(collection_def)
                            .or_default()
                            .insert(constraints);
                    }
                }
            }
        }

        // `range(...)` always constructs a `range`, but with literal arguments we can preserve
        // whether that range is statically non-empty on the constructed instance itself.
        if let Some(instance_ty) =
            self.infer_builtin_range_instance_type(callable_type, arguments, &call_arguments)
        {
            bindings = bindings.with_constructed_instance_type(db, instance_ty);
        }

        let db = self.db();
        let return_ty = bindings.return_type(db, env);
        let return_ty = match collection_initializer_class {
            Some(collection_class @ (KnownClass::List | KnownClass::Set))
                if return_ty
                    .class_specialization(db, env)
                    .is_some_and(|(class, _)| class.is_known(db, collection_class)) =>
            {
                self.infer_empty_list_or_set_constructor(
                    collection_class,
                    call_expression,
                    call_expression_tcx,
                )
                .unwrap_or(return_ty)
            }
            _ => return_ty,
        };

        if return_ty.only_return_estimates(db)
            && let Some(single) = bindings.single_element()
            && let Ok((_, overload)) = single.matching_overloads().exactly_one()
            && let Some(producer) = overload.signature.definition
        {
            let observer = self.recursive_type_expression_definition();
            // An active recursive read of this declaration needs its
            // result, even when the last estimate describes several other
            // inputs. A positive restriction on that same declaration
            // within a disjunction also belongs to the producer. Don't
            // forward it as a bound on the whole result.
            if self
                .inference_flags()
                .contains(InferenceFlags::IN_RETURN_TYPE)
                && overload.signature.generic_context.is_none()
                && let Some(reader) = observer
            {
                let key = crate::types::DivergentType::return_estimate(
                    crate::types::signatures::return_annotation::ReturnAnnotation::new(
                        db, producer,
                    ),
                );
                if reader == producer
                    || return_ty.as_union().is_some_and(|u| {
                        u.elements(db).iter().any(|t| {
                            t.as_divergent().is_some_and(|m| {
                                m.same_marker(key)
                                    && m.preserves_empty()
                                    && m.flags().contains(crate::types::DivergentFlags::STRICT)
                            })
                        })
                    })
                {
                    return Type::Divergent(key);
                }
            }
            // The operand named by an unfinished calculation can already
            // have an answer. Observe the actual producer of the result.
            if return_ty
                .as_divergent()
                .is_some_and(crate::types::DivergentType::is_named_calculation)
            {
                return return_ty.observe_computation(db, producer, self.scope(), observer);
            }
        }
        typeguard::bind_type_guard_return_type(db, self.scope(), return_ty, &bindings, arguments)
    }

    fn infer_starred_expression(
        &mut self,
        starred: &ast::ExprStarred,
        tcx: TypeContext<'db>,
    ) -> Type<'db> {
        let env = self.program_environment();
        let ast::ExprStarred {
            range: _,
            node_index: _,
            value,
            ctx: _,
        } = starred;

        let db = self.db();
        let iterable_type = self.infer_expression(value, tcx);
        let typevartuple = match iterable_type {
            Type::KnownInstance(KnownInstanceType::TypeVar(typevar))
                if typevar.is_typevartuple(db) =>
            {
                bind_typevar(
                    self.db(),
                    self.index,
                    self.scope().file_scope_id(db),
                    self.typevar_binding_context,
                    typevar,
                )
            }
            Type::TypeVar(typevar) if typevar.is_typevartuple(db) => Some(typevar),
            _ => None,
        };
        if let Some(typevartuple) = typevartuple {
            return Type::tuple(TupleType::new(
                db,
                env,
                &TupleSpecBuilder::with_capacity(0)
                    .concat_variadic_typevar(db, env, typevartuple)
                    .build(),
            ));
        }
        iterable_type
            .try_iterate(db, env)
            .map(|spec| Type::tuple(TupleType::new(db, env, &spec)))
            .unwrap_or_else(|err| {
                err.report_diagnostic(&self.context, iterable_type, value.as_ref().into());
                Type::homogeneous_tuple(db, env, err.fallback_element_type(db, env))
            })
    }

    fn infer_yield_expression(&mut self, yield_expression: &ast::ExprYield) -> Type<'db> {
        let db = self.db();
        let env = self.program_environment();
        let ast::ExprYield {
            range: _,
            node_index: _,
            value,
        } = yield_expression;
        let Some(enclosing_function) = nearest_enclosing_function(db, self.index, self.scope())
        else {
            let _ = self.infer_optional_expression(value.as_deref(), TypeContext::default());
            return Type::unknown();
        };
        let declared_return_ty = same_module_uncached_raw_signature(
            db,
            enclosing_function,
            ReturnCallableTypeVarScope::Public,
        )
        .return_ty;
        let return_type_span = enclosing_function.spans(db).return_type;

        let Some(generator_type_params) =
            declared_return_ty.generator_types(db, env, GeneratorTypeMode::IteratorDefaults)
        else {
            let _ = self.infer_optional_expression(value.as_deref(), TypeContext::default());
            return Type::unknown();
        };

        // An unannotated generator's synthesized `Unknown` supplies no expected type.
        let expected_yield_ty = generator_type_params
            .yield_ty
            .filter(|_| return_type_span.is_some());
        let tcx = TypeContext::preference(expected_yield_ty);
        let yielded_ty = self
            .infer_optional_expression(value.as_deref(), tcx)
            .unwrap_or_else(|| Type::none(db, env));
        let diagnostic_node: AnyNodeRef = value
            .as_deref()
            .map_or_else(|| yield_expression.into(), AnyNodeRef::from);

        if let Some(expected_yield_ty) = expected_yield_ty {
            self.validate_generator_yield_type(
                diagnostic_node,
                YieldKind::Yield,
                return_type_span,
                expected_yield_ty,
                yielded_ty,
            );
        }

        generator_type_params.send_ty.unwrap_or_else(Type::unknown)
    }

    fn infer_yield_from_expression(&mut self, yield_from: &ast::ExprYieldFrom) -> Type<'db> {
        let db = self.db();
        let env = self.program_environment();
        let ast::ExprYieldFrom {
            range: _,
            node_index: _,
            value,
        } = yield_from;

        let Some(enclosing_function) = nearest_enclosing_function(db, self.index, self.scope())
        else {
            let _ = self.infer_expression(value, TypeContext::default());
            return Type::unknown();
        };
        let annotated_return_ty = same_module_uncached_raw_signature(
            db,
            enclosing_function,
            ReturnCallableTypeVarScope::Public,
        )
        .return_ty;

        let Some(outer_expected) =
            annotated_return_ty.generator_types(db, env, GeneratorTypeMode::IteratorDefaults)
        else {
            let _ = self.infer_expression(value, TypeContext::default());
            return Type::unknown();
        };
        let return_type_span = enclosing_function.spans(db).return_type;

        let outer_yield_ty = outer_expected
            .yield_ty
            .filter(|_| return_type_span.is_some());
        let tcx = TypeContext::preference(outer_yield_ty.map(|yielded_ty| {
            KnownClass::Iterable.to_specialized_instance(db, env, &[yielded_ty])
        }));
        let iterable_type = self.infer_expression(value, tcx);

        let known_inner_yield_type = match iterable_type.try_iterate(db, env) {
            Ok(tuple) => Some(tuple.homogeneous_element_type(db, env)),
            Err(err) => {
                err.report_diagnostic(&self.context, iterable_type, AnyNodeRef::from(&**value));
                err.element_type(db, env)
            }
        };

        if let Some(outer_yield_ty) = outer_yield_ty
            && let Some(known_inner_yield_type) = known_inner_yield_type
        {
            self.validate_generator_yield_type(
                &**value,
                YieldKind::YieldFrom,
                return_type_span.clone(),
                outer_yield_ty,
                known_inner_yield_type,
            );
        }

        // `yield from x` delegates to `iter(x)`, so the send and return types of the
        // expression are those of the *iterator*. If `x` is itself a generator, that's `x`.
        // Otherwise, e.g. for an instance of a class whose `__iter__` method is a
        // generator function, we look at the return type of `x.__iter__()`.
        let inner_generator = iterable_type
            .generator_types(db, env, GeneratorTypeMode::GeneratorOnly)
            .map(|types| (iterable_type, types))
            .or_else(|| {
                let iterator_type = match iterable_type.try_call_dunder(
                    db,
                    env,
                    "__iter__",
                    CallArguments::none(),
                    TypeContext::default(),
                ) {
                    Ok(bindings) => Some(bindings.return_type(db, env)),
                    Err(CallDunderError::PossiblyUnbound { .. }) => {
                        // Iteration can fall back to `__getitem__` where `__iter__` is absent.
                        // The available `__iter__` bindings do not describe those alternatives.
                        None
                    }
                    Err(err) => err.return_type(db, env),
                }?;
                // `Iterator` has no type parameter for `StopIteration.value`.
                iterator_type
                    .generator_types(db, env, GeneratorTypeMode::GeneratorOnly)
                    .map(|types| (iterator_type, types))
            });

        // `Iterator` annotations constrain yielded values but do not expose a send method.
        if let Some(outer_send_ty) = annotated_return_ty.generator_annotation_send_type(db, env) {
            let incompatible_send_ty = match inner_generator {
                Some((iterator_type, _)) => {
                    iterator_type.incompatible_yield_from_send_type(db, env, outer_send_ty)
                }
                None => {
                    let none = Type::none(db, env);
                    (!outer_send_ty.is_assignable_to(db, env, none)).then_some(none)
                }
            };
            if let Some(inner_send_ty) = incompatible_send_ty {
                report_invalid_generator_yield_type(
                    &self.context,
                    value.as_ref(),
                    return_type_span,
                    outer_send_ty,
                    inner_send_ty,
                    GeneratorMismatchKind::SendType,
                );
            }
        }

        inner_generator
            .and_then(|(_, generator_types)| generator_types.return_ty)
            .unwrap_or_else(Type::unknown)
    }

    fn validate_generator_yield_type(
        &self,
        yielded_value: impl Ranged,
        yield_kind: YieldKind,
        return_type_span: Option<Span>,
        expected_yield_ty: Type<'db>,
        yielded_ty: Type<'db>,
    ) {
        let db = self.db();
        let env = self.program_environment();

        if !yielded_ty.is_assignable_to(db, env, expected_yield_ty) {
            report_invalid_generator_yield_type(
                &self.context,
                yielded_value,
                return_type_span,
                expected_yield_ty,
                yielded_ty,
                GeneratorMismatchKind::YieldType,
            );
        } else if self.context.is_lint_enabled(&UNSOUND_YIELD)
            && expected_yield_ty.is_fully_static(db, env)
            && !yielded_ty.is_pure_redundant_with(db, env, expected_yield_ty)
        {
            // N.B. the implementation here is the ~same as for `UNSOUND_RETURN` and `UNSOUND_ASSIGNMENT`;
            // update those too if updating this!
            report_unsound_yield(
                &self.context,
                yielded_value,
                yield_kind,
                return_type_span,
                expected_yield_ty,
                yielded_ty,
            );
        }
    }

    // Perform narrowing with applicable constraints between the current scope and the enclosing scope.
    fn narrow_place_with_applicable_constraints(
        &self,
        expr: PlaceExprRef,
        operand: Option<PlaceUse>,
        mut ty: Type<'db>,
        constraint_keys: &[(FileScopeId, ConstraintKey)],
    ) -> Type<'db> {
        let db = self.db();
        let env = self.program_environment();
        for (enclosing_scope_file_id, constraint_key) in constraint_keys {
            let use_def = self.index.use_def_map(db, *enclosing_scope_file_id);
            let place_table = self.index.place_table(*enclosing_scope_file_id);
            let place = operand
                .filter(|op| op.scope == *enclosing_scope_file_id)
                .map_or_else(|| place_table.place_id(expr).unwrap(), |op| op.place);

            match use_def.applicable_constraints(
                db,
                *constraint_key,
                *enclosing_scope_file_id,
                expr,
                self.index,
            ) {
                ApplicableConstraints::UnboundBinding(constraint) => {
                    ty = constraint.narrow(db, env, ty, place);
                }
                // Performs narrowing based on constrained bindings.
                // This handling must be performed even if narrowing is attempted and failed using `infer_place_load`.
                // The result of `infer_place_load` can be applied as is only when its boundness is `Bound`.
                // For example, this handling is required in the following case:
                // ```python
                // class C:
                //     x: int | None = None
                // c = C()
                // # c.x: int | None = <unbound>
                // if c.x is None:
                //     c.x = 1
                // # else: c.x: int = <unbound>
                // # `c.x` is not definitely bound here
                // reveal_type(c.x)  # revealed: int
                // ```
                ApplicableConstraints::ConstrainedBindings(bindings) => {
                    let reachability_constraints = bindings.reachability_constraints();
                    let predicates = bindings.predicates();
                    let mut types = SmallVec::<[Type<'db>; 1]>::new();
                    let mut loop_header_fallbacks = FxHashMap::default();
                    for binding in bindings {
                        let static_reachability = evaluate_reachability_with_cache(
                            db,
                            Some(self.reachability_cache()),
                            reachability_constraints,
                            predicates,
                            binding.reachability_constraint,
                        );
                        if static_reachability.is_always_false() {
                            continue;
                        }
                        let binding_ty = match binding.binding {
                            DefinitionState::Defined(definition)
                                if !is_discarded_dict_key_assignment(db, definition) =>
                            {
                                let mut binding_ty = binding_type(db, definition);
                                if definition.kind(db).is_loop_header() {
                                    let fallback_ty = self.loop_header_fallback_type(
                                        definition,
                                        ty,
                                        &mut loop_header_fallbacks,
                                    );
                                    binding_ty = UnionType::from_elements(
                                        db,
                                        env,
                                        [binding_ty, fallback_ty],
                                    );
                                }
                                binding_ty
                            }
                            DefinitionState::Defined(_)
                            | DefinitionState::Undefined
                            | DefinitionState::Deleted => ty,
                        };
                        types.push(
                            binding
                                .narrowing_constraint
                                .narrow(db, env, binding_ty, place),
                        );
                    }
                    // If there are no visible bindings, the union becomes `Never`.
                    // Since an unbound binding is recorded even for an undefined place,
                    // this can only happen if the code is unreachable
                    // and therefore it is correct to set the result to `Never`.
                    ty = UnionType::normalize_place_types(db, env, &types);
                }
            }
        }
        ty
    }

    /// Compute the type for reads such as `box.value` or `items[0]` in loop iterations after
    /// `box` or `items` has been assigned a new object.
    ///
    /// A check on `box.value` before `box = Box()` describes the old box, not the new one.
    /// We start again from the type given by attribute lookup, then apply any checks made
    /// after the assignment. For example:
    ///
    /// ```py
    /// class Box:
    ///     value: int | None
    ///
    /// def f(box: Box):
    ///     assert box.value is not None
    ///     for _ in range(2):
    ///         reveal_type(box.value)  # revealed: int
    ///         box = Box()
    ///         assert box.value is not None
    /// ```
    ///
    /// The first assertion gives `int` for the first iteration. After `box = Box()`, the
    /// new box's value could be `None`; the second assertion narrows it to `int` for the
    /// next iteration. This helper computes that contribution from the previous iteration.
    ///
    /// `fallback_ty` is the starting type before applying those later checks: `int | None`
    /// here. The caller obtains it when inferring the attribute or item read being checked,
    /// including any narrowing already applied from enclosing scopes. This helper reuses
    /// that type; it does not look it up at the assignment or at the end of the loop.
    /// Recursive calls preserve checks made after the assignment within nested loops as well.
    fn loop_header_fallback_type(
        &self,
        definition: Definition<'db>,
        fallback_ty: Type<'db>,
        cache: &mut FxHashMap<Definition<'db>, Type<'db>>,
    ) -> Type<'db> {
        // Inner headers can be reached through multiple containing headers. The fallback type
        // is fixed for this traversal, so each definition's contribution only needs computing once.
        if let Some(ty) = cache.get(&definition) {
            return *ty;
        }

        let db = self.db();
        let env = self.program_environment();
        let header = loop_header_reachability(db, definition);
        let use_def = self.index.use_def_map(db, definition.file_scope(db));
        let place = definition.place(db);
        let mut union = UnionBuilder::new(db, env);

        for constraint in &header.deleted_narrowing_constraints {
            union.add_in_place(use_def.narrowing_evaluator(*constraint).narrow(
                db,
                env,
                fallback_ty,
                place,
            ));
        }
        for binding in &header.reachable_bindings {
            if binding.definition.kind(db).is_loop_header() {
                let ty = self.loop_header_fallback_type(binding.definition, fallback_ty, cache);
                union.add_in_place(
                    use_def
                        .narrowing_evaluator(binding.narrowing_constraint)
                        .narrow(db, env, ty, place),
                );
            }
        }

        let ty = union.build();
        cache.insert(definition, ty);
        ty
    }

    /// Check if the given ty is `@deprecated` or not
    fn check_deprecated<T: Ranged>(&self, ranged: T, ty: Type<'db>) {
        // First handle classes
        if let Type::ClassLiteral(class_literal) = ty {
            let Some(deprecated) = class_literal.deprecated(self.db()) else {
                return;
            };

            let Some(builder) = self.context.report_lint(&diagnostic::DEPRECATED, ranged) else {
                return;
            };

            let class_name = class_literal.name(self.db());
            let mut diag =
                builder.into_diagnostic(format_args!(r#"The class `{class_name}` is deprecated"#));
            if let Some(message) = deprecated.message {
                diag.set_primary_annotation_message(message.value(self.db()));
            }
            diag.add_primary_tag(ruff_db::diagnostic::DiagnosticTag::Deprecated);
            return;
        }

        // Next handle functions
        let function = match ty {
            Type::FunctionLiteral(function) => function,
            Type::BoundMethod(bound) => {
                self.check_deprecated(ranged, bound.func(self.db()));
                return;
            }
            Type::Callable(callable) => {
                self.report_deprecated_functions(ranged, callable.deprecated(self.db()));
                return;
            }
            _ => return,
        };

        // References to a function only check its implementation. Deprecated overloads are
        // checked at call sites, after resolving which signatures accept the arguments.
        let Some(deprecated) = function.implementation_deprecated(self.db()) else {
            return;
        };

        let Some(builder) = self
            .context
            .report_lint(&crate::types::diagnostic::DEPRECATED, ranged)
        else {
            return;
        };

        let func_name = function.name(self.db());
        let mut diag =
            builder.into_diagnostic(format_args!(r#"The function `{func_name}` is deprecated"#));
        if let Some(message) = deprecated.message {
            diag.set_primary_annotation_message(message.value(self.db()));
        }
        diag.add_primary_tag(ruff_db::diagnostic::DiagnosticTag::Deprecated);
    }

    /// Report the distinct deprecated targets of one operation in a single diagnostic.
    /// Deduplicate by source function or overload. Keep a shared deprecation message in the
    /// primary annotation so it appears in concise output. Put differing messages in separate
    /// subdiagnostics with their declarations so each message's prose and line breaks remain
    /// readable. The summary names the possible deprecated targets in both output formats.
    fn report_deprecated_functions(
        &self,
        ranged: impl Ranged,
        functions: impl IntoIterator<Item = OverloadLiteral<'db>>,
    ) {
        let db = self.db();
        let functions: SmallVec<[_; 1]> = functions.into_iter().unique().collect();
        let Some(first) = functions.first() else {
            return;
        };
        let Some(builder) = self.context.report_lint(&diagnostic::DEPRECATED, ranged) else {
            return;
        };
        let shared_message = functions
            .iter()
            .filter_map(|function| function.deprecated(db)?.message)
            .map(|message| message.value(db))
            .filter(|message| !message.is_empty())
            .all_equal_value()
            .ok();
        let mut diagnostic = if functions.len() == 1 {
            let kind = if first.is_overload(db) {
                "overload of"
            } else {
                "function"
            };
            builder.into_diagnostic(format_args!(
                "The {kind} `{}` is deprecated",
                first.name(db)
            ))
        } else {
            let mut names = FxOrderSet::default();
            let mut all_methods = true;
            for function in &functions {
                let description = CallableDescription::from_overload(db, *function);
                names.insert(description.name());
                all_methods &= description.kind() == Some("method");
            }
            let kind = if all_methods { "method" } else { "function" };
            let plural = if names.len() == 1 { "" } else { "s" };
            let names = names
                .iter()
                .format_with(", ", |name, f| f(&format_args!("`{name}`")));
            let mut diagnostic = builder.into_diagnostic(format_args!(
                "Possible use of deprecated {kind}{plural}: {names}"
            ));
            for function in &functions {
                if shared_message.is_some() {
                    diagnostic.annotate(Annotation::secondary(function.spans(db).name));
                    continue;
                }
                let message = function
                    .deprecated(db)
                    .and_then(|deprecated| deprecated.message)
                    .map(|message| message.value(db))
                    .filter(|message| !message.is_empty())
                    .unwrap_or("Deprecated function defined here");
                let mut sub = SubDiagnostic::new(SubDiagnosticSeverity::Info, message);
                sub.annotate(Annotation::primary(function.spans(db).name));
                diagnostic.sub(sub);
            }
            diagnostic
        };
        if let Some(message) = shared_message {
            diagnostic.set_primary_annotation_message(message);
        }
        diagnostic.add_primary_tag(ruff_db::diagnostic::DiagnosticTag::Deprecated);
    }

    /// Report deprecations selected by a call, excluding implementations already reported by
    /// explicit function references. Calls on other objects can invoke deprecated methods
    /// implicitly, so their implementations still need to be reported.
    fn report_deprecated_call(
        &self,
        ranged: impl Ranged,
        callable_type: Type<'db>,
        functions: impl IntoIterator<Item = OverloadLiteral<'db>>,
    ) {
        let db = self.db();
        let is_function_reference = matches!(
            callable_type,
            Type::FunctionLiteral(_) | Type::BoundMethod(_) | Type::Callable(_)
        );
        self.report_deprecated_functions(
            ranged,
            functions
                .into_iter()
                .filter(|function| function.is_overload(db) || !is_function_reference),
        );
    }

    /// Check the accessor invoked by an attribute operation, using the deprecations
    /// retained by member lookup or assignment validation. `access` describes the operation,
    /// which may differ from the AST context: an augmented assignment also reads its target.
    ///
    /// ```python
    /// from typing_extensions import deprecated
    ///
    /// class C:
    ///     @property
    ///     @deprecated("old getter")
    ///     def value(self) -> int:
    ///         return 0
    ///
    ///     @value.setter
    ///     def value(self, new: int) -> None: ...
    ///
    /// c = C()
    /// c.value = 1   # Only invokes the non-deprecated setter.
    /// c.value += 1  # Also invokes the deprecated getter.
    /// ```
    fn check_deprecated_property(
        &self,
        attribute: &ast::ExprAttribute,
        properties: PropertyDeprecations<'db>,
        access: ExprContext,
    ) {
        self.report_deprecated_functions(
            &attribute.attr,
            properties.functions(self.db(), access).iter().copied(),
        );
    }

    /// Retrieve the lexical operand produced for this expression in the current scope.
    fn indexed_source_place(&self, expr: ast::ExprRef<'_>) -> Option<SourcePlace<'db>> {
        if !self.in_string_annotation()
            && let Some(operand) = self.index.expression_place_use(expr)
            && self.index.scope_id(operand.scope) == self.scope()
        {
            let place = self.index.place_table(operand.scope).place(operand.place);
            Some(SourcePlace::Indexed(place, operand))
        } else {
            None
        }
    }

    /// Separately parsed annotations and synthetic references resolve from their syntax.
    fn source_place(&self, expr: ast::ExprRef<'_>) -> Option<SourcePlace<'db>> {
        self.indexed_source_place(expr)
            .or_else(|| PlaceExpr::try_from_expr(expr).map(SourcePlace::Syntax))
    }

    fn infer_name_load(&mut self, name_node: &ast::ExprName) -> Type<'db> {
        self.infer_name_load_with_definition(name_node).0
    }

    /// Resolve a name once, retaining its definition for type-alias interpretation.
    fn infer_name_load_with_definition(
        &mut self,
        name_node: &ast::ExprName,
    ) -> (Type<'db>, Option<Definition<'db>>) {
        let db = self.db();
        let expr = ast::ExprRef::Name(name_node);
        let place_expr = self
            .indexed_source_place(expr)
            .unwrap_or_else(|| SourcePlace::Syntax(PlaceExpr::from_expr_name(name_node)));

        let (resolved, _) = self.infer_place_load(&place_expr, expr);
        let definition = match resolved.place {
            Place::Defined(place) => place.provenance.definition(),
            Place::Undefined => None,
        };
        let env = self.program_environment();

        let ty = resolved.unwrap_with_diagnostic(db, env, |lookup_error| match lookup_error {
            LookupError::Undefined(qualifiers) => {
                self.report_unresolved_reference(name_node);
                TypeAndQualifiers::new(Type::unknown(), TypeOrigin::Inferred, qualifiers)
            }
            LookupError::PossiblyUndefined(type_when_bound) => {
                report_possibly_unresolved_reference(&self.context, name_node);
                type_when_bound
            }
        });

        (ty.inner_type(), definition)
    }

    /// Infer the type of the value read from a place expression.
    ///
    /// This also returns the [`ConstraintKey`]s used by expression-level narrowing.
    fn infer_place_load(
        &mut self,
        source_place: &SourcePlace,
        expr_ref: ast::ExprRef,
    ) -> (PlaceAndQualifiers<'db>, ConstraintKeys) {
        let mode = if self.is_deferred() && self.in_string_annotation() {
            PlaceLoadMode::StringAnnotation
        } else if self.is_deferred() {
            PlaceLoadMode::Deferred
        } else {
            PlaceLoadMode::AtExpression(expr_ref)
        };
        if matches!(mode, PlaceLoadMode::Deferred) && expr_ref.is_name_expr() {
            self.deferred_name_loads.insert(expr_ref.into());
        }

        let resolver = PlaceLoadResolver::from_source(
            self.db(),
            self.program_environment(),
            self.index,
            self.program_file(),
            self.scope(),
            source_place.place(),
            mode,
            source_place.operand(),
            Some(self.reachability_cache()),
        );

        let resolved_load = resolver.resolve(|source| {
            if matches!(
                source.kind(),
                PlaceLoadSourceKind::Implicit(ImplicitPlaceLoad::UnimportedRevealType)
            ) && let Some(name) = expr_ref.as_name_expr()
                && !self.in_stub()
                && !self.is_in_type_checking_block(self.scope(), name)
            {
                report_undefined_reveal(&self.context, name);
            }

            self.narrow_place_load_source(source_place.place(), source_place.operand(), source);
        });

        if let Some(ty) = resolved_load.deprecation_target.ignore_possibly_undefined() {
            self.check_deprecated(expr_ref, ty);
        }

        (resolved_load.place, resolved_load.constraint_keys)
    }

    fn narrow_place_load_source(
        &self,
        place_expr: PlaceExprRef,
        operand: Option<PlaceUse>,
        source: &mut ResolvedPlaceLoadSource<'_, 'db>,
    ) {
        if !source.constraint_keys().is_empty()
            && let Some(ty) = source.place().ignore_possibly_undefined()
        {
            let narrowed = self.narrow_place_with_applicable_constraints(
                place_expr,
                operand,
                ty,
                source.constraint_keys(),
            );
            source.set_narrowed_type(narrowed);
        }
    }

    fn report_unresolved_reference(&self, expr_name_node: &ast::ExprName) {
        let db = self.db();
        let env = self.program_environment();
        let Some(builder) = self
            .context
            .report_lint(&UNRESOLVED_REFERENCE, expr_name_node)
        else {
            return;
        };

        let ast::ExprName { id, .. } = expr_name_node;
        let mut diagnostic =
            builder.into_diagnostic(format_args!("Name `{id}` used when not defined"));

        // ===
        // Subdiagnostic (1): check to see if it was added as a builtin in a later version of Python.
        // ===
        if let Some(version_added_to_builtins) = version_builtin_was_added(id) {
            diagnostic.info(format_args!(
                "`{id}` was added as a builtin in Python 3.{version_added_to_builtins}"
            ));
            add_inferred_python_version_hint_to_diagnostic(
                db,
                self.file(),
                &mut diagnostic,
                "resolving types",
            );
        }

        // ===
        // Subdiagnostic (2): check to see if it's a capitalized older type hint that is available as lowercase in this version of Python.
        // ===
        // We don't need to check for typing_extensions.Type,
        // because it's already caught by typing.Type.
        if self.program_environment().python_version(db) >= PythonVersion::PY39 {
            if let Some(("", builtin_name)) = as_pep_585_generic("typing", id) {
                diagnostic
                    .set_primary_annotation_message(format_args!("Did you mean `{builtin_name}`?"));
                if SemanticModel::new(db, self.program_file())
                    .definitely_has_builtin_binding(builtin_name, expr_name_node.into())
                {
                    diagnostic.help(format_args!("Replace with `{builtin_name}`"));
                    diagnostic.set_fix(Fix::unsafe_edit(Edit::range_replacement(
                        builtin_name.to_string(),
                        expr_name_node.range(),
                    )));
                }
            }
        }

        // ===
        // Subdiagnostic (3):
        // - If it's an instance method, check to see if it's available as an attribute on `self`;
        // - If it's a classmethod, check to see if it's available as an attribute on `cls`
        // ===
        let Some(current_function) = self.current_function_definition() else {
            return;
        };

        let function_parameters = &*current_function.parameters;

        // `self`/`cls` can't be a keyword-only parameter.
        if function_parameters.posonlyargs.is_empty() && function_parameters.args.is_empty() {
            return;
        }

        let Some(first_parameter) = function_parameters.iter_non_variadic_params().next() else {
            return;
        };

        let Some(class) = self.class_context_of_current_method() else {
            return;
        };

        let first_parameter_name = first_parameter.name();

        let Some(function_type) = self.current_function_type() else {
            return;
        };

        let attribute_exists = match MethodDecorator::try_from_fn_type(self.db(), function_type) {
            Some(MethodDecorator::ClassMethod) => !Type::instance(db, env, class)
                .class_member(db, env, id)
                .place
                .is_undefined(),
            Some(MethodDecorator::None) => !Type::instance(db, env, class)
                .member(db, env, id)
                .place
                .is_undefined(),
            Some(MethodDecorator::StaticMethod) | None => false,
        };

        if attribute_exists {
            diagnostic.info(format_args!(
                "An attribute `{id}` is available: consider using `{first_parameter_name}.{id}`"
            ));
        }
    }

    fn infer_name_expression(&mut self, name: &ast::ExprName) -> Type<'db> {
        match name.ctx {
            ExprContext::Load => self.infer_name_load(name),
            ExprContext::Store => Type::Never,
            ExprContext::Del => {
                self.infer_name_load(name);
                Type::Never
            }
            ExprContext::Invalid => Type::unknown(),
        }
    }

    fn narrow_source_place(
        &self,
        place: Option<&SourcePlace>,
        ty: Type<'db>,
        constraint_keys: &ConstraintKeys,
    ) -> Type<'db> {
        place.map_or(ty, |p| {
            self.narrow_place_with_applicable_constraints(
                p.place(),
                p.operand(),
                ty,
                constraint_keys.as_slice(),
            )
        })
    }

    /// Infer an attribute load, returning its recovery type if lookup fails.
    fn infer_attribute_load(
        &mut self,
        attribute: &ast::ExprAttribute,
    ) -> Result<TypeAndQualifiers<'db>, TypeAndQualifiers<'db>> {
        let value_type =
            self.infer_maybe_standalone_expression(&attribute.value, TypeContext::default());
        self.infer_attribute_load_impl(attribute, value_type)
    }

    /// Reject access to a generic instance attribute through a class while retaining the normal
    /// attribute type for recovery. Reads and writes use the same restriction.
    fn validate_generic_class_attribute_access(
        &self,
        attribute: &ast::ExprAttribute,
        object_ty: Type<'db>,
        emit_diagnostics: bool,
    ) -> bool {
        if !object_ty.has_generic_instance_attribute(
            self.db(),
            self.program_environment(),
            &attribute.attr.id,
        ) {
            return true;
        }
        if emit_diagnostics
            && let Some(builder) = self
                .context
                .report_lint(&INVALID_ATTRIBUTE_ACCESS, attribute)
        {
            builder.into_diagnostic(format_args!(
                "Cannot access generic instance attribute `{}` through a class",
                attribute.attr.id,
            ));
        }
        false
    }

    /// Infer an attribute load on a known receiver, returning its recovery type if lookup fails.
    fn infer_attribute_load_impl(
        &mut self,
        attribute: &ast::ExprAttribute,
        mut value_type: Type<'db>,
    ) -> Result<TypeAndQualifiers<'db>, TypeAndQualifiers<'db>> {
        fn union_elements_missing_attribute<'db>(
            db: &'db dyn Db,
            env: &ProgramEnvironment<'db>,
            ty: Type<'db>,
            attr_name: &str,
            missing_types: &mut FxIndexSet<Type<'db>>,
        ) {
            if let Some(union) = ty.as_union_like(db) {
                for element in union.elements(db) {
                    union_elements_missing_attribute(db, env, *element, attr_name, missing_types);
                }
            } else if ty.member(db, env, attr_name).place.is_undefined() {
                missing_types.insert(ty);
            }
        }

        let env = self.program_environment();
        let ast::ExprAttribute { value, attr, .. } = attribute;

        let db = self.db();
        let mut constraint_keys = ConstraintKeys::default();

        if let Type::KnownInstance(KnownInstanceType::TypeVar(typevar)) = value_type
            && typevar.is_paramspec(db)
            && let Some(bound_typevar) = bind_typevar(
                db,
                self.index,
                self.scope().file_scope_id(db),
                self.typevar_binding_context,
                typevar,
            )
        {
            value_type = Type::TypeVar(bound_typevar);
        }

        let mut assigned_type = None;
        let place_expr = self.source_place(ast::ExprRef::Attribute(attribute));
        if let Some(place_expr) = &place_expr {
            let (resolved, keys) =
                self.infer_place_load(place_expr, ast::ExprRef::Attribute(attribute));
            constraint_keys = keys;
            if let Place::Defined(
                place @ DefinedPlace {
                    definedness: Definedness::AlwaysDefined,
                    ..
                },
            ) = resolved.place
            {
                assigned_type = Some(
                    TypeAndQualifiers::new(place.ty, place.origin, resolved.qualifiers)
                        .with_provenance(place.provenance),
                );
            }
        }
        let member_lookup = value_type
            .try_member_lookup(db, env, &attr.id)
            .unwrap_or_else(|error| {
                error.report_diagnostic(
                    &self.context,
                    value_type,
                    attribute,
                    assigned_type.map(|ty| ty.inner_type()),
                );
                error.fallback_member(db)
            });
        let fallback_place = member_lookup
            .member(db)
            .map_type(|ty| self.narrow_source_place(place_expr.as_ref(), ty, &constraint_keys));

        // An augmented assignment also loads its target, but its write validation reports this
        // error. Avoid reporting the same invalid access twice.
        if !attribute.ctx.is_store() {
            self.validate_generic_class_attribute_access(attribute, value_type, true);
        }

        let attr_name = &attr.id;
        let lookup_result = fallback_place.into_lookup_result(db, env);
        let resolved_type = lookup_result.unwrap_or_else(|lookup_err| {
            match lookup_err {
                LookupError::Undefined(_) => {
                    let fallback = || {
                        TypeAndQualifiers::new(
                            Type::unknown(),
                            TypeOrigin::Inferred,
                            TypeQualifiers::empty(),
                        )
                    };

                    let bound_on_instance = match value_type {
                        Type::ClassLiteral(class) => {
                            !class.instance_member(db, env, None, attr).is_undefined()
                        }
                        Type::SubclassOf(subclass_of @ SubclassOfType { .. }) => {
                            match subclass_of.subclass_of() {
                                SubclassOfInner::Class(class) => {
                                    !class.instance_member(db, env, attr).is_undefined()
                                }
                                SubclassOfInner::Dynamic(_) => unreachable!(
                                    "Attribute lookup on a dynamic `SubclassOf` type \
                                    should always return a bound symbol"
                                ),
                                SubclassOfInner::Protocol(_) => false,
                                SubclassOfInner::TypeVar(_) => false,
                            }
                        }
                        _ => false,
                    };

                    if let Type::ModuleLiteral(module) = value_type {
                        let module = module.module(db);
                        let module_name = module.name(db);
                        if module.kind(db).is_package()
                            && let Some(relative_submodule) = ModuleName::new(attr_name)
                        {
                            let mut maybe_submodule_name = module_name.clone();
                            maybe_submodule_name.extend(&relative_submodule);
                            if resolve_module(
                                db,
                                ImportingFile::File(
                                    self.file(),
                                    self.program_environment().resolver_environment(db),
                                ),
                                &maybe_submodule_name,
                            )
                            .is_some()
                            {
                                if let Some(builder) = self
                                    .context
                                    .report_lint(&POSSIBLY_MISSING_SUBMODULE, attribute)
                                {
                                    let mut diag = builder.into_diagnostic(format_args!(
                                        "Submodule `{attr_name}` might not have been imported"
                                    ));
                                    diag.help(format_args!(
                                        "Consider explicitly importing `{maybe_submodule_name}`"
                                    ));
                                }
                                return fallback();
                            }
                        }
                    }

                    if let Type::SpecialForm(special_form) = value_type {
                        if let Some(builder) =
                            self.context.report_lint(&MISSING_ATTRIBUTE, attribute)
                        {
                            let mut diag = builder.into_diagnostic(format_args!(
                                "Special form `{special_form}` has no attribute `{attr_name}`",
                            ));
                            if let Ok(defined_type) = value_type.in_type_expression(
                                db,
                                self.scope(),
                                self.typevar_binding_context,
                                self.inference_flags(),
                            ) && !defined_type.member(db, env, attr_name).place.is_undefined()
                            {
                                diag.help(format_args!(
                                    "Objects with type `{ty}` have a{maybe_n} `{attr_name}` \
                                    attribute, but the symbol `{special_form}` \
                                    does not itself inhabit the type `{ty}`",
                                    maybe_n = if attr_name.starts_with(['a', 'e', 'i', 'o', 'u']) {
                                        "n"
                                    } else {
                                        ""
                                    },
                                    ty = defined_type.display(db, env)
                                ));
                                if is_dotted_name(value) {
                                    let source =
                                        &source_text(self.db(), self.file())[value.range()];
                                    diag.help(format_args!(
                                        "This error may indicate that `{source}` was defined as \
                                        `{source} = {special_form}` when \
                                        `{source}: {special_form}` was intended"
                                    ));
                                }
                            }
                        }
                        return fallback();
                    }

                    let Some(builder) = self.context.report_lint(&MISSING_ATTRIBUTE, attribute)
                    else {
                        return fallback();
                    };

                    if bound_on_instance {
                        builder.into_diagnostic(format_args!(
                            "Attribute `{attr_name}` can only be accessed on instances, \
                            not on the class object `{}` itself.",
                            value_type.display(db, env)
                        ));
                        return fallback();
                    }

                    let mut diagnostic = match value_type {
                        Type::ModuleLiteral(module) => builder.into_diagnostic(format_args!(
                            "Module `{module_name}` has no member `{attr_name}`",
                            module_name = module.module(db).name(db),
                        )),
                        Type::ClassLiteral(class) => builder.into_diagnostic(format_args!(
                            "Class `{}` has no attribute `{attr_name}`",
                            class.name(db),
                        )),
                        Type::GenericAlias(alias) => builder.into_diagnostic(format_args!(
                            "Class `{}` has no attribute `{attr_name}`",
                            alias.display(db, env),
                        )),
                        Type::FunctionLiteral(function) => builder.into_diagnostic(format_args!(
                            "Function `{}` has no attribute `{attr_name}`",
                            function.name(db),
                        )),
                        _ => builder.into_diagnostic(format_args!(
                            "Object of type `{}` has no attribute `{attr_name}`",
                            value_type.display(db, env),
                        )),
                    };

                    if value_type.is_callable_type()
                        && KnownClass::FunctionType
                            .to_instance(db, env)
                            .member(db, env, attr_name)
                            .place
                            .is_definitely_bound()
                    {
                        diagnostic.help(format_args!(
                            "Function objects have a{maybe_n} `{attr_name}` attribute, \
                            but not all callable objects are functions",
                            maybe_n = if attr_name
                                .trim_start_matches('_')
                                .starts_with(['a', 'e', 'i', 'o', 'u'])
                            {
                                "n"
                            } else {
                                ""
                            },
                        ));

                        // without the <> around the URL, if you double click on the URL in the terminal it tries to load
                        // https://docs.astral.sh/ty/reference/typing-faq/#why-does-ty-say-callable-has-no-attribute-__name
                        // (without the __ suffix at the end of the URL). That doesn't exist, so the page loaded in the
                        // browser opens at the top of the FAQs page instead of taking you directly to the relevant FAQ.
                        diagnostic.help(
                            "See this FAQ for more information: \
                            <https://docs.astral.sh/ty/reference/typing-faq/\
                            #why-does-ty-say-callable-has-no-attribute-__name__>",
                        );
                    } else {
                        hint_if_stdlib_attribute_exists_on_other_versions(
                            db,
                            self.program_file(),
                            diagnostic,
                            value_type,
                            attr_name,
                            &format!("resolving the `{attr_name}` attribute"),
                        );
                    }

                    fallback()
                }
                LookupError::PossiblyUndefined(type_when_bound) => {
                    // `PossiblyUndefined` is ambiguous here. It could be because an attribute is
                    // conditionally defined, for example:
                    // ```
                    // class Foo:
                    //     if flag:
                    //         x = 42
                    // ```
                    // Report `possibly-missing-attribute` for such conditional definitions.
                    //
                    // If a union member definitely lacks the attribute, report
                    // `missing-union-attribute`. Use `as_union_like` to handle type aliases of
                    // unions and `NewType`s of float/complex in addition to explicit unions.
                    //
                    // Attribute lookup on a bounded type variable delegates to its upper bound, so
                    // use that bound here too when determining whether the lookup was on a union.
                    let union_like_type = if let Type::TypeVar(typevar) = value_type
                        && let Some(bound) = typevar.typevar(db).upper_bound(db, env)
                    {
                        bound
                    } else {
                        value_type
                    };

                    if let Some(union) = union_like_type.as_union_like(db) {
                        let mut elements_missing_the_attribute = FxIndexSet::default();
                        for element in union.elements(db) {
                            union_elements_missing_attribute(
                                db,
                                env,
                                *element,
                                attr_name,
                                &mut elements_missing_the_attribute,
                            );
                        }

                        if !elements_missing_the_attribute.is_empty() {
                            if let Some(builder) = self
                                .context
                                .report_lint(&MISSING_UNION_ATTRIBUTE, attribute)
                            {
                                let types = std::iter::once(union_like_type)
                                    .chain(elements_missing_the_attribute.iter().copied());
                                let settings =
                                    DisplaySettings::from_possibly_ambiguous_types(db, env, types);
                                let missing_types = elements_missing_the_attribute
                                    .iter()
                                    .map(|ty| {
                                        format!("`{}`", ty.display_with(db, env, settings.clone()))
                                    })
                                    .collect::<Vec<_>>()
                                    .join(", ");

                                builder.into_diagnostic(format_args!(
                                    "Attribute `{attr_name}` is not defined on {} \
                                    in union `{union_like_type}`",
                                    missing_types,
                                    union_like_type =
                                        union_like_type.display_with(db, env, settings),
                                ));
                            }
                            return type_when_bound;
                        }
                    }

                    report_possibly_missing_attribute(
                        &self.context,
                        attribute,
                        &attr.id,
                        value_type,
                    );

                    type_when_bound
                }
            }
        });

        self.check_deprecated(attr, resolved_type.inner_type());

        // Deleting an attribute does not invoke its getter. Augmented assignment, however,
        // reads the property here even though its AST target has a store context.
        if let Some(properties) = member_lookup.deprecated_properties(db) {
            self.check_deprecated_property(
                attribute,
                properties,
                if attribute.ctx == ExprContext::Del {
                    ExprContext::Del
                } else {
                    ExprContext::Load
                },
            );
        }

        // Even if we can obtain the attribute type based on the assignments, we still perform default type inference
        // (to report errors).
        let inferred_type = assigned_type.unwrap_or(resolved_type);
        lookup_result
            .map(|_| inferred_type)
            .map_err(|_| inferred_type)
    }

    fn infer_attribute_expression(&mut self, attribute: &ast::ExprAttribute) -> Type<'db> {
        let ast::ExprAttribute {
            value,
            attr,
            range: _,
            node_index: _,
            ctx,
        } = attribute;

        match ctx {
            ExprContext::Load => self
                .infer_attribute_load(attribute)
                .unwrap_or_else(|recovery_ty| recovery_ty)
                .inner_type(),
            ExprContext::Store => {
                self.infer_expression(value, TypeContext::default());
                Type::Never
            }
            ExprContext::Del => {
                let _ = self.infer_attribute_load(attribute);
                self.validate_attribute_deletion(
                    attribute,
                    self.expression_type(value),
                    attr.as_str(),
                    true,
                );
                Type::Never
            }
            ExprContext::Invalid => {
                self.infer_expression(value, TypeContext::default());
                Type::unknown()
            }
        }
    }

    fn report_unsupported_unary_operator(
        &self,
        unary: &ast::ExprUnaryOp,
        op: ast::UnaryOp,
        operand_type: Type<'db>,
        unary_dunder_method: &str,
        error: Option<&CallDunderError<'db>>,
    ) {
        let db = self.db();
        let env = self.program_environment();
        let Some(builder) = self.context.report_lint(&UNSUPPORTED_OPERATOR, unary) else {
            return;
        };

        let mut diagnostic = builder.into_diagnostic(format_args!(
            "Unary operator `{op}` is not supported for object of type `{}`",
            operand_type.display(db, env),
        ));

        if let Some(CallDunderError::PossiblyUnbound {
            unbound_on: Some(unbound_on),
            ..
        }) = error
        {
            for ty in unbound_on.iter().copied() {
                diagnostic.info(format_args!(
                    "`{}` does not implement `{unary_dunder_method}`",
                    ty.display(db, env)
                ));
            }
        }
    }

    fn infer_unary_expression(&mut self, unary: &ast::ExprUnaryOp) -> Type<'db> {
        let operand_type = self.infer_expression(&unary.operand, TypeContext::default());

        // Either sign preserves the built-in float type of a literal. The `float` return
        // annotation on `__pos__` and `__neg__` would also admit `int`.
        if matches!(unary.op, ast::UnaryOp::UAdd | ast::UnaryOp::USub)
            && let ast::Expr::NumberLiteral(literal) = unary.operand.as_ref()
            && matches!(literal.value, ast::Number::Float(_))
        {
            return operand_type;
        }

        self.infer_unary_expression_type(unary, operand_type, None)
    }

    fn infer_unary_expression_type(
        &mut self,
        unary: &ast::ExprUnaryOp,
        operand_type: Type<'db>,
        receiver: Option<Type<'db>>,
    ) -> Type<'db> {
        let db = self.db();
        let env = self.program_environment();
        let op = unary.op;
        let fallback_unary_expression_type = || {
            let unary_dunder_method = match op {
                ast::UnaryOp::Invert => "__invert__",
                ast::UnaryOp::UAdd => "__pos__",
                ast::UnaryOp::USub => "__neg__",
                ast::UnaryOp::Not => {
                    unreachable!("Not operator is handled in its own case");
                }
            };

            match operand_type.try_call_unary_dunder(db, env, unary_dunder_method, receiver) {
                Ok(outcome) => {
                    self.report_deprecated_functions(unary, outcome.deprecated_functions);
                    outcome.return_type
                }
                Err(e) => {
                    self.report_deprecated_functions(unary, e.deprecated_functions(db));
                    self.report_unsupported_unary_operator(
                        unary,
                        op,
                        operand_type,
                        unary_dunder_method,
                        Some(&e),
                    );
                    e.fallback_return_type(db, env)
                }
            }
        };

        match (op, operand_type) {
            (_, Type::RecursiveVar(_)) => {
                unreachable!("semantic operation on an unbound recursive variable")
            }
            (ast::UnaryOp::Not, Type::Divergent(_))
                if self
                    .inference_flags()
                    .contains(InferenceFlags::IN_RETURN_TYPE) =>
            {
                operand_type
                    .pending_choice(
                        db,
                        env,
                        operand_type,
                        Type::bool_literal(false),
                        Type::bool_literal(true),
                        false,
                    )
                    .unwrap_or_else(|| operand_type.computed_return())
            }
            (ast::UnaryOp::Invert | ast::UnaryOp::UAdd | ast::UnaryOp::USub, Type::Dynamic(_))
            | (_, Type::Divergent(_)) => operand_type.computed_return(),
            (_, Type::Never) => Type::Never,

            (_, Type::TypeAlias(alias)) => {
                self.infer_unary_expression_type(unary, alias.value_type(db), receiver)
            }

            (ast::UnaryOp::UAdd, Type::LiteralValue(literal)) => match literal.kind() {
                LiteralValueTypeKind::Int(value) => Type::int_literal(value.as_i64()),
                LiteralValueTypeKind::Bool(value) => Type::int_literal(i64::from(value)),
                _ => fallback_unary_expression_type(),
            },

            (ast::UnaryOp::USub, Type::LiteralValue(literal)) => match literal.kind() {
                LiteralValueTypeKind::Int(value) => value
                    .as_i64()
                    .checked_neg()
                    .map(Type::int_literal)
                    .unwrap_or_else(|| KnownClass::Int.to_instance(db, env)),
                LiteralValueTypeKind::Bool(value) => Type::int_literal(-i64::from(value)),
                _ => fallback_unary_expression_type(),
            },

            (ast::UnaryOp::Invert, Type::LiteralValue(literal)) => match literal.kind() {
                LiteralValueTypeKind::Int(value) => Type::int_literal(!value.as_i64()),
                LiteralValueTypeKind::Bool(value) => {
                    // `~bool` is currently deprecated in typeshed. Technically we should
                    // similarly check for deprecation of dunder methods on all our literal
                    // type fast paths, but we choose not to pay that extra cost, since it is
                    // implausible that e.g. `int.__neg__` would ever be deprecated.
                    if let Some(dunder) = literal
                        .fallback_instance(db, env)
                        .member_lookup_with_policy(
                            db,
                            env,
                            "__invert__",
                            MemberLookupPolicy::NO_INSTANCE_FALLBACK,
                        )
                        .place
                        .ignore_possibly_undefined()
                    {
                        self.check_deprecated(unary, dunder);
                    }
                    Type::int_literal(!i64::from(value))
                }
                _ => fallback_unary_expression_type(),
            },

            (ast::UnaryOp::Invert, Type::KnownInstance(KnownInstanceType::ConstraintSet(set))) => {
                let constraints = ConstraintSetBuilder::new();
                let result = constraints.into_owned(|constraints| {
                    let set = constraints.load(db, env, set.constraints(self.db()));
                    set.negate(self.db(), constraints)
                });
                Type::KnownInstance(KnownInstanceType::ConstraintSet(
                    InternedConstraintSet::new(self.db(), result),
                ))
            }

            (ast::UnaryOp::Not, ty) => {
                let original_truthiness = ty.try_bool(db, env).unwrap_or_else(|err| {
                    err.report_diagnostic(&self.context, unary);
                    err.fallback_truthiness()
                });

                self.check_negation_redundancy(unary);

                Type::from_truthiness(db, env, original_truthiness.negate())
            }
            (_, Type::Recursive(_)) => fallback_unary_expression_type(),
            // Handle constrained TypeVars specially: check each constraint individually.
            //
            // TODO: We expect to replace this with more general support once we migrate to the new
            // solver.
            (
                op @ (ast::UnaryOp::UAdd | ast::UnaryOp::USub | ast::UnaryOp::Invert),
                Type::TypeVar(tvar),
            ) => {
                let unary_dunder_method = match op {
                    ast::UnaryOp::Invert => "__invert__",
                    ast::UnaryOp::UAdd => "__pos__",
                    ast::UnaryOp::USub => "__neg__",
                    ast::UnaryOp::Not => unreachable!(),
                };

                match tvar.typevar(self.db()).bound_or_constraints(db, env) {
                    Some(TypeVarBoundOrConstraints::Constraints(constraints)) => {
                        // Call the dunder method for every constraint up front so deprecation
                        // reporting doesn't depend on whether any constraint fails.
                        let mut deprecated_functions = Vec::new();
                        let return_types: Vec<_> = constraints
                            .elements(db)
                            .iter()
                            .map(|constraint| {
                                match constraint.try_call_unary_dunder(
                                    db,
                                    env,
                                    unary_dunder_method,
                                    None,
                                ) {
                                    Ok(result) => {
                                        deprecated_functions.extend(result.deprecated_functions);
                                        Some(result.return_type)
                                    }
                                    Err(error) => {
                                        deprecated_functions.extend(error.deprecated_functions(db));
                                        None
                                    }
                                }
                            })
                            .collect();
                        self.report_deprecated_functions(unary, deprecated_functions);

                        let mut return_types = return_types.into_iter();
                        let result = Self::map_constrained_typevar_constraints(
                            db,
                            env,
                            operand_type,
                            constraints,
                            |_constraint| return_types.next().flatten(),
                        );
                        match result {
                            Some(ty) => ty,
                            None => {
                                // At least one constraint failed; report error.
                                self.report_unsupported_unary_operator(
                                    unary,
                                    op,
                                    operand_type,
                                    unary_dunder_method,
                                    None,
                                );
                                operand_type
                                    .try_call_dunder(
                                        db,
                                        env,
                                        unary_dunder_method,
                                        CallArguments::none(),
                                        TypeContext::default(),
                                    )
                                    .map_or_else(
                                        |e| e.fallback_return_type(db, env),
                                        |bindings| bindings.return_type(db, env),
                                    )
                            }
                        }
                    }
                    // Recurse on the upper bound so literal bounds reach the constant-folding
                    // cases above. If we fall back to a dunder call, keep the original type
                    // variable as the receiver so a method returning `Self` preserves it.
                    Some(TypeVarBoundOrConstraints::UpperBound(bound)) => self
                        .infer_unary_expression_type(unary, bound, receiver.or(Some(operand_type))),
                    None => fallback_unary_expression_type(),
                }
            }

            (
                ast::UnaryOp::UAdd | ast::UnaryOp::USub | ast::UnaryOp::Invert,
                Type::FunctionLiteral(_)
                | Type::Callable(..)
                | Type::WrapperDescriptor(_)
                | Type::KnownBoundMethod(_)
                | Type::DataclassDecorator(_)
                | Type::DataclassTransformer(_)
                | Type::BoundMethod(_)
                | Type::ModuleLiteral(_)
                | Type::ClassLiteral(_)
                | Type::GenericAlias(_)
                | Type::SubclassOf(_)
                | Type::NominalInstance(_)
                | Type::ProtocolInstance(_)
                | Type::SpecialForm(_)
                | Type::KnownInstance(_)
                | Type::PropertyInstance(_)
                | Type::SlotDescriptor(_)
                | Type::Union(_)
                | Type::Intersection(_)
                | Type::EnumComplement(_)
                | Type::AlwaysTruthy
                | Type::AlwaysFalsy
                | Type::BoundSuper(_)
                | Type::TypeIs(_)
                | Type::TypeGuard(_)
                | Type::TypeForm(_)
                | Type::TypedDict(_)
                | Type::NewTypeInstance(_),
            ) => fallback_unary_expression_type(),
        }
    }

    fn infer_boolean_expression(
        &mut self,
        bool_op: &ast::ExprBoolOp,
        tcx: TypeContext<'db>,
    ) -> Type<'db> {
        let ast::ExprBoolOp {
            range: _,
            node_index: _,
            op,
            values,
        } = bool_op;
        // The first operand has no peers. If no later operand is a collection literal,
        // accumulating prior types cannot affect inference.
        let track_peer_types = values.iter().skip(1).any(is_collection_literal)
            && prefer_collection_literal_peer_context(self.db(), self.program_environment(), tcx);
        let result = self.infer_chained_boolean_types(
            *op,
            track_peer_types,
            values.iter().enumerate(),
            |(_, value)| is_collection_literal(value),
            |builder, (index, value), peer_ty| {
                let ty = if index == values.len() - 1 {
                    builder
                        .infer_expression_with_collection_literal_peer_context(value, tcx, peer_ty)
                } else {
                    builder.infer_maybe_standalone_expression_with_collection_literal_peer_context(
                        value, tcx, peer_ty,
                    )
                };

                (ty, value.range())
            },
        );
        if matches!(result.preceding_truthiness, Truthiness::Ambiguous)
            && let Some((at, pending)) = values
                .iter()
                .enumerate()
                .find_map(|(i, expr)| self.pending_condition(expr).map(|wait| (i, wait)))
        {
            let db = self.db();
            let env = self.program_environment();
            let first = self.expression_type(&values[at]);
            let continues = Truthiness::from(op.is_and());
            let collect = |operands: &[ast::Expr], complete: bool| {
                let mut out = Type::Never;
                for (pos, operand) in operands.iter().enumerate() {
                    let ty = self.expression_type(operand);
                    if complete && ty == first {
                        if pos + 1 < operands.len() {
                            continue;
                        }
                        if out == Type::Never {
                            return Some(ty);
                        }
                    }
                    if !ty.is_fixed_arm(db, env)
                        || (complete && self.pending_condition(operand).is_some())
                    {
                        return None;
                    }
                    if complete && pos + 1 == operands.len() {
                        return Some(UnionType::from_two_elements(db, env, out, ty));
                    }
                    match ty.try_bool(db, env).ok()? {
                        Truthiness::Ambiguous => {
                            out = UnionType::from_two_elements(
                                db,
                                env,
                                out,
                                ty.short_circuit_value(db, env, op.is_or()),
                            );
                        }
                        t if t == continues => {}
                        t if complete && !t.is_ambiguous() => {
                            return Some(UnionType::from_two_elements(db, env, out, ty));
                        }
                        _ => return None,
                    }
                }
                Some(out)
            };
            let last = at + 1 == values.len();
            if let Some(prefix) = collect(&values[..at], false)
                && let Some(suffix) = if last {
                    Some(first)
                } else {
                    collect(&values[at + 1..], true)
                }
            {
                let (yes, no) = if op.is_and() {
                    (suffix, first)
                } else {
                    (first, suffix)
                };
                if let Some(choice) = pending.pending_choice(db, env, first, yes, no, !last)
                    && let Some(out) = choice.with_prefix(db, env, prefix)
                {
                    return out;
                }
            }
            if !last {
                return pending;
            }
        }

        result.value_type
    }

    /// Computes the output of a chain of (one) boolean operation, consuming as input an iterator
    /// of operations and calling the `infer_ty` for each to infer their types.
    /// The iterator is consumed even if the boolean evaluation can be short-circuited,
    /// in order to ensure the invariant that all expressions are evaluated when inferring types.
    /// Returns the value type and the combined truthiness of all but the final operand, which
    /// is not converted to a boolean when evaluating the chain as a value.
    ///
    /// `infer_ty` receives the unguarded union of previous operand types that may contribute to the
    /// result. This can be used as a type context without losing generic specialization information
    /// to the truthiness guards applied to the final result type. `needs_peer_type` determines
    /// whether that union is materialized for each operand.
    fn infer_chained_boolean_types<Iterator, Item, NeedsPeerType, InferType>(
        &mut self,
        op: ast::BoolOp,
        track_peer_types: bool,
        operations: Iterator,
        needs_peer_type: NeedsPeerType,
        mut infer_ty: InferType,
    ) -> ChainedBooleanResult<'db>
    where
        Iterator: IntoIterator<Item = Item>,
        NeedsPeerType: Fn(&Item) -> bool,
        InferType: FnMut(&mut Self, Item, Option<Type<'db>>) -> (Type<'db>, TextRange),
    {
        let db = self.db();
        let env = self.program_environment();
        let mut done = false;
        let mut preceding_truthiness = Truthiness::from(op.is_and());
        let mut peer_types: Option<UnionAccumulator<'db>> = None;

        let elements = operations
            .into_iter()
            .with_position()
            .map(|(position, item)| {
                let peer_ty = if done || !track_peer_types || !needs_peer_type(&item) {
                    None
                } else {
                    peer_types
                        .as_mut()
                        .map(|peer_types| peer_types.get_or_build(db, env))
                };
                let (ty, range) = infer_ty(self, item, peer_ty);

                let is_last = position.is_last();

                if is_last {
                    if done { Type::Never } else { ty }
                } else {
                    let truthiness = ty.try_bool(db, env).unwrap_or_else(|err| {
                        err.report_diagnostic(&self.context, range);
                        err.fallback_truthiness()
                    });
                    preceding_truthiness = match op {
                        ast::BoolOp::And => preceding_truthiness.and(truthiness),
                        ast::BoolOp::Or => preceding_truthiness.or(truthiness),
                    };

                    if done {
                        return Type::Never;
                    }

                    match (truthiness, op) {
                        (Truthiness::Uninhabited, _) => {
                            done = true;
                            Type::Never
                        }
                        (Truthiness::AlwaysTrue, ast::BoolOp::And) => Type::Never,
                        (Truthiness::AlwaysFalse, ast::BoolOp::Or) => Type::Never,

                        (Truthiness::AlwaysFalse, ast::BoolOp::And)
                        | (Truthiness::AlwaysTrue, ast::BoolOp::Or) => {
                            done = true;
                            ty
                        }

                        (Truthiness::Ambiguous, _) => {
                            if track_peer_types {
                                match &mut peer_types {
                                    Some(peer_types) => peer_types.add(db, env, ty),
                                    None => peer_types = Some(UnionAccumulator::new(ty)),
                                }
                            }
                            ty.short_circuit_value(db, env, op.is_or())
                        }
                    }
                }
            });

        let value_type = UnionType::from_elements(db, env, elements);
        ChainedBooleanResult {
            value_type,
            preceding_truthiness,
        }
    }

    fn infer_compare_expression(&mut self, compare: &ast::ExprCompare) -> Type<'db> {
        let db = self.db();
        self.infer_expression(compare.first_operand(), TypeContext::default());
        let mut last_comparison_ty = Type::unknown();

        // https://docs.python.org/3/reference/expressions.html#comparisons
        // > Formally, if `a, b, c, …, y, z` are expressions and `op1, op2, …, opN` are comparison
        // > operators, then `a op1 b op2 c ... y opN z` is equivalent to `a op1 b and b op2 c and
        // ... > y opN z`, except that each expression is evaluated at most once.
        //
        // As some operators (==, !=, <, <=, >, >=) *can* return an arbitrary type, the logic below
        // is shared with the one in `infer_binary_type_comparison`.
        let ChainedBooleanResult {
            value_type: ty,
            preceding_truthiness,
        } = self.infer_chained_boolean_types(
            ast::BoolOp::And,
            false,
            compare.iter(),
            |_| false,
            |builder, (left, op, right), _peer_ty| {
                let left_ty = builder.expression_type(left);
                let right_ty = builder.infer_expression(right, TypeContext::default());

                let range = TextRange::new(left.start(), right.end());

                let literal_membership = comparisons::infer_literal_membership_comparison(
                    &builder.context,
                    left_ty,
                    *op,
                    right,
                    |element| builder.expression_type(element),
                );

                let comparison = match literal_membership {
                    Some(ty) => Ok(ty),
                    None => comparisons::infer_binary_type_comparison(
                        &builder.context,
                        left_ty,
                        *op,
                        right_ty,
                        range,
                    ),
                };
                let ty = comparison.unwrap_or_else(|error| {
                    report_unsupported_comparison(
                        &builder.context,
                        &error,
                        range,
                        left,
                        right,
                        left_ty,
                        right_ty,
                    );

                    match op {
                        // `in, not in, is, is not` always return bool instances
                        ast::CmpOp::In | ast::CmpOp::NotIn | ast::CmpOp::Is | ast::CmpOp::IsNot => {
                            KnownClass::Bool.to_instance(db, builder.program_environment())
                        }
                        // Other operators can return arbitrary types
                        _ => Type::unknown(),
                    }
                });

                last_comparison_ty = ty;
                (ty, range)
            },
        );

        if compare.ops.len() > 1 {
            // Individual comparisons within a chain have no expression nodes whose result types
            // reachability can look up later. Retain their combined condition truthiness here;
            // `and`/`or` conditions can instead be reconstructed by walking their operand nodes.
            // See `ExpressionInferenceExtra::comparison_truthiness` for why the chain's value
            // type is not sufficient.
            //
            // As a condition, the chain is truthy only if both its prefix and final comparison are
            // truthy. Skip the final comparison's truthiness computation when the prefix is
            // already always false.
            let truthiness = preceding_truthiness
                .and_then(|| last_comparison_ty.bool(db, self.program_environment()));
            let expression = ast::ExprRef::Compare(compare).into();
            if truthiness != ty.bool(db, self.program_environment()) {
                self.comparison_truthiness.insert(expression, truthiness);
            } else {
                self.comparison_truthiness.remove(&expression);
            }
        }

        ty
    }

    fn infer_type_parameters(&mut self, type_parameters: &ast::TypeParams) {
        let ast::TypeParams {
            range: _,
            node_index: _,
            type_params,
        } = type_parameters;
        for type_param in type_params {
            match type_param {
                ast::TypeParam::TypeVar(node) => self.infer_definition(node),
                ast::TypeParam::ParamSpec(node) => self.infer_definition(node),
                ast::TypeParam::TypeVarTuple(node) => self.infer_definition(node),
            }
        }
    }

    pub(super) fn finish_expression(mut self) -> ExpressionInference<'db> {
        self.infer_region();
        self.into_expression_inference()
    }

    /// Consume the results already collected by this builder without inferring its region.
    fn into_expression_inference(self) -> ExpressionInference<'db> {
        let region = self.region;
        self.into_expression_cache_entry()
            .into_expression_inference(region)
    }

    /// Consume the results already collected by this builder without compacting them.
    fn into_expression_cache_entry(self) -> FullExpressionCacheEntry<'db> {
        let Self {
            legacy_aliases,
            context,
            expressions,
            comparison_truthiness,
            qualifiers: _,
            type_expression_flags,
            collection_use_constraints,
            string_annotations,
            deferred_name_loads,
            expected_types,
            scope,
            bindings,
            declarations,
            deferred,
            cycle_recovery,
            dataclass_field_specifiers: _,

            // Ignored; only relevant to definition regions
            undecorated_type: _,
            deferred_decorator_calls: _,
            discards_dict_key_assignments: _,

            // builder only state
            expression_cache: _,
            reachability_cache: _,
            typevar_binding_context: _,
            deferred_state: _,
            called_functions,
            index: _,
            region: _,
            return_types_and_ranges: _,
        } = self;

        let context = context.finish_uncompacted();
        let _ = scope;

        assert!(
            declarations.is_empty(),
            "Expression region can't have declarations"
        );
        assert!(
            deferred.is_empty(),
            "Expression region can't have deferred definitions"
        );

        FullExpressionCacheEntry {
            legacy_aliases,
            expressions,
            comparison_truthiness,
            type_expression_flags,
            collection_use_constraints,
            string_annotations,
            deferred_name_loads,
            expected_types,
            bindings,
            context,
            called_functions,
            cycle_recovery,
            #[cfg(debug_assertions)]
            scope,
        }
    }

    pub(super) fn finish_statement(mut self) -> StatementInferenceInner<'db> {
        self.infer_region();

        let Self {
            legacy_aliases,
            context,
            expressions,
            comparison_truthiness,
            qualifiers,
            type_expression_flags,
            mut collection_use_constraints,
            string_annotations,
            deferred_name_loads,
            expected_types,
            scope,
            bindings,
            declarations,
            deferred,
            cycle_recovery,
            called_functions,
            mut return_types_and_ranges,

            // Ignored; only relevant to definition regions
            undecorated_type: _,
            deferred_decorator_calls: _,
            discards_dict_key_assignments: _,

            // builder only state
            expression_cache: _,
            reachability_cache: _,
            dataclass_field_specifiers: _,
            typevar_binding_context: _,
            deferred_state: _,
            index: _,
            region: _,
        } = self;

        let _ = scope;
        let context = context.finish();

        let extra = (!legacy_aliases.is_empty()
            || !context.is_empty()
            || !comparison_truthiness.is_empty()
            || !string_annotations.is_empty()
            || !deferred_name_loads.is_empty()
            || cycle_recovery.is_some()
            || !expected_types.is_empty()
            || !deferred.is_empty()
            || !called_functions.is_empty()
            || !return_types_and_ranges.is_empty()
            || !qualifiers.is_empty()
            || !type_expression_flags.is_empty()
            || !collection_use_constraints.is_empty())
        .then(|| {
            collection_use_constraints.shrink_to_fit();
            return_types_and_ranges.shrink_to_fit();
            Box::new(StatementInferenceInnerExtra {
                legacy_aliases: legacy_aliases.into_iter().collect(),
                comparison_truthiness: FrozenMap::from(comparison_truthiness),
                string_annotations: FrozenSet::from(string_annotations),
                deferred_name_loads: FrozenSet::from(deferred_name_loads),
                expected_types: FrozenMap::from(expected_types),
                called_functions: called_functions
                    .into_iter()
                    .collect::<Vec<_>>()
                    .into_boxed_slice(),
                return_types_and_ranges: return_types_and_ranges.into_boxed_slice(),
                type_expression_flags: FrozenMap::from(type_expression_flags),
                collection_use_constraints,
                cycle_recovery,
                deferred: deferred.into_boxed_slice(),
                context,
                qualifiers: FrozenMap::from(qualifiers),
            })
        });

        if bindings.len() > 20 {
            tracing::debug!(
                "Inferred statement region `{:?}` contains {} bindings. \
                Lookups by linear scan might be slow.",
                self.region,
                bindings.len(),
            );
        }

        if declarations.len() > 20 {
            tracing::debug!(
                "Inferred statement region `{:?}` contains {} declarations. \
                Lookups by linear scan might be slow.",
                self.region,
                declarations.len(),
            );
        }

        StatementInferenceInner {
            expressions: expressions.freeze(),
            #[cfg(debug_assertions)]
            scope,
            bindings: bindings.into_boxed_slice(),
            declarations: declarations.into_boxed_slice(),
            extra,
        }
    }

    pub(super) fn finish_function_decorator_inference(mut self) -> FunctionDecoratorInference<'db> {
        self.infer_region();

        let mut known_decorators = FunctionDecorators::empty();
        let mut may_produce_abstract_method = true;
        if let InferenceRegion::FunctionDecorators(definition) = self.region
            && let DefinitionKind::Function(function) = definition.kind(self.db())
        {
            may_produce_abstract_method = false;
            for decorator in &function.node(self.module()).decorator_list {
                let ty = self.expression_type(&decorator.expression);
                let flags = FunctionDecorators::from_decorator_type(self.db(), ty);
                known_decorators |= flags;
                if may_produce_abstract_method
                    || !flags.is_empty()
                    || matches!(ty, Type::ClassLiteral(class)
                        if class.known(self.db()) == Some(KnownClass::Property))
                {
                    continue;
                }
                // Even if the decorator preserves concreteness, a later TypeGuard in the
                // class body can narrow the member's type to that of an abstract method.
                let db = self.db();
                let bindings = self.index.use_def_map(db, definition.file_scope(db));
                may_produce_abstract_method = bindings.may_narrow(definition.place(db))
                    || !decorator_preserves_concreteness(db, self.program_environment(), ty);
            }
            may_produce_abstract_method |=
                known_decorators.contains(FunctionDecorators::ABSTRACT_METHOD);
        }

        let Self {
            legacy_aliases,
            context,
            expressions,
            comparison_truthiness: _,
            bindings,
            called_functions,
            expression_cache: _,
            reachability_cache: _,
            declarations: _,
            deferred: _,
            scope: _,
            string_annotations: _,
            deferred_name_loads,
            expected_types: _,
            return_types_and_ranges: _,
            collection_use_constraints: _,
            dataclass_field_specifiers: _,
            undecorated_type: _,
            deferred_decorator_calls: _,
            discards_dict_key_assignments: _,
            typevar_binding_context: _,
            deferred_state: _,
            index: _,
            region: _,
            cycle_recovery: _,
            qualifiers: _,
            type_expression_flags: _,
        } = self;
        let context = context.finish();

        FunctionDecoratorInference {
            legacy_aliases: legacy_aliases.into_iter().collect(),
            deferred_name_loads: FrozenSet::from(deferred_name_loads),
            expression_types: expressions.freeze(),
            bindings: bindings.into_boxed_slice(),
            called_functions: called_functions
                .into_iter()
                .collect::<Vec<_>>()
                .into_boxed_slice(),
            known_decorators,
            may_produce_abstract_method,
            context,
        }
    }

    pub(super) fn finish_definition(
        mut self,
        definition: Definition<'db>,
    ) -> DefinitionInference<'db> {
        self.infer_region();
        self.finish_inferred_definition(definition)
    }

    fn finish_inferred_definition(self, definition: Definition<'db>) -> DefinitionInference<'db> {
        let Self {
            legacy_aliases,
            context,
            expressions,
            comparison_truthiness,
            qualifiers,
            type_expression_flags,
            mut collection_use_constraints,
            string_annotations,
            deferred_name_loads,
            expected_types,
            scope,
            bindings,
            declarations,
            deferred,
            cycle_recovery,
            undecorated_type,
            deferred_decorator_calls,
            discards_dict_key_assignments,
            called_functions,

            // builder only state
            expression_cache: _,
            reachability_cache: _,
            dataclass_field_specifiers: _,
            typevar_binding_context: _,
            deferred_state: _,
            index: _,
            region: _,
            return_types_and_ranges: _,
        } = self;

        let _ = scope;
        let context = context.finish();

        let non_undecorated_extra_field_count = usize::from(!string_annotations.is_empty())
            + usize::from(!legacy_aliases.is_empty())
            + usize::from(!deferred_name_loads.is_empty())
            + usize::from(!comparison_truthiness.is_empty())
            + usize::from(!expected_types.is_empty())
            + usize::from(!collection_use_constraints.is_empty())
            + usize::from(!called_functions.is_empty())
            + usize::from(!type_expression_flags.is_empty())
            + usize::from(cycle_recovery.is_some())
            + usize::from(!deferred.is_empty())
            + usize::from(!deferred_decorator_calls.is_empty())
            + usize::from(!context.is_empty())
            + usize::from(discards_dict_key_assignments)
            + usize::from(!qualifiers.is_empty());

        let extra = match (non_undecorated_extra_field_count, undecorated_type) {
            (0, None) => None,
            (1, None) if !qualifiers.is_empty() => Some(Box::new(
                DefinitionInferenceExtra::Qualifiers(FrozenMap::from(qualifiers)),
            )),
            (1, None) if !deferred.is_empty() => Some(Box::new(
                DefinitionInferenceExtra::Deferred(deferred.into_boxed_slice()),
            )),
            (1, None) if !context.is_empty() => Some(Box::new(
                if context.diagnostics.is_empty() && !context.has_failed_call {
                    DefinitionInferenceExtra::InvalidTypeForm
                } else {
                    DefinitionInferenceExtra::Context(Box::new(context))
                },
            )),
            (1, None) if !called_functions.is_empty() => {
                Some(Box::new(DefinitionInferenceExtra::CalledFunctions(
                    called_functions
                        .into_iter()
                        .collect::<Vec<_>>()
                        .into_boxed_slice(),
                )))
            }
            (1, None) if !expected_types.is_empty() => Some(Box::new(
                DefinitionInferenceExtra::ExpectedTypes(FrozenMap::from(expected_types)),
            )),
            (1, None) if !string_annotations.is_empty() => Some(Box::new(
                DefinitionInferenceExtra::StringAnnotations(FrozenSet::from(string_annotations)),
            )),
            (1, None) if !deferred_name_loads.is_empty() => Some(Box::new(
                DefinitionInferenceExtra::DeferredNameLoads(FrozenSet::from(deferred_name_loads)),
            )),
            (1, None) if discards_dict_key_assignments => Some(Box::new(
                DefinitionInferenceExtra::DiscardsDictKeyAssignments,
            )),
            (0, Some(undecorated_type)) => Some(Box::new(DefinitionInferenceExtra::Undecorated(
                Box::new(undecorated_type),
            ))),
            (1, Some(undecorated_type)) if !deferred.is_empty() => {
                Some(Box::new(DefinitionInferenceExtra::DeferredAndUndecorated(
                    Box::new(DeferredAndUndecorated {
                        deferred: deferred.into_boxed_slice(),
                        undecorated_type,
                    }),
                )))
            }
            (_, undecorated_type) => {
                collection_use_constraints.shrink_to_fit();
                let extra = OtherDefinitionInferenceExtra {
                    legacy_aliases: legacy_aliases.into_iter().collect(),
                    comparison_truthiness: FrozenMap::from(comparison_truthiness),
                    string_annotations: FrozenSet::from(string_annotations),
                    deferred_name_loads: FrozenSet::from(deferred_name_loads),
                    expected_types: FrozenMap::from(expected_types),
                    collection_use_constraints,
                    called_functions: called_functions
                        .into_iter()
                        .collect::<Vec<_>>()
                        .into_boxed_slice(),
                    type_expression_flags: FrozenMap::from(type_expression_flags),
                    cycle_recovery,
                    deferred: deferred.into_boxed_slice(),
                    context,
                    undecorated_type,
                    deferred_decorator_calls: deferred_decorator_calls.into_iter().collect(),
                    discards_dict_key_assignments,
                    qualifiers: FrozenMap::from(qualifiers),
                };
                Some(Box::new(DefinitionInferenceExtra::Other(Box::new(extra))))
            }
        };

        if bindings.len() > 20 {
            tracing::debug!(
                "Inferred definition region `{:?}` contains {} bindings. \
                Lookups by linear scan might be slow.",
                self.region,
                bindings.len(),
            );
        }

        if declarations.len() > 20 {
            tracing::debug!(
                "Inferred declaration region `{:?}` contains {} declarations. \
                Lookups by linear scan might be slow.",
                self.region,
                declarations.len(),
            );
        }

        DefinitionInference {
            expressions: expressions.freeze(),
            #[cfg(debug_assertions)]
            scope,
            types: DefinitionTypes::from_parts(
                definition,
                bindings.into_vec(),
                declarations.into_vec(),
            ),
            extra,
        }
    }

    /// Infer the return type of a function body based on the types of
    /// expressions in reachable `return` statements.
    fn inferred_return_type(&self) -> Option<Type<'db>> {
        if !self.settings().return_type_inference.is_active() {
            return None;
        }

        let db = self.db();
        let function = self.scope().node(db).as_function()?.node(self.module());

        // We never infer types for functions with an explicit return type annotation
        if function.returns.is_some() {
            return None;
        }

        // TODO: Support return type inference for async functions and generators
        if function.is_async
            || self
                .scope()
                .file_scope_id(db)
                .is_generator_function(self.index)
        {
            return None;
        }

        let env = self.program_environment();
        let mut return_type = UnionBuilder::new(db, env);

        // During cycle recovery, include `Divergent` to avoid inferring `Never`,
        // which could make code after a recursive call appear unreachable.
        if let Some(fallback) = self.cycle_recovery {
            return_type = return_type.add(fallback);
        }

        // Union the types of all expressions in reachable `return` statements
        for returned in &self.return_types_and_ranges {
            if self.context.is_range_reachable(returned.range) {
                return_type = return_type.add(returned.ty);
            }
        }

        // Add `None` if the function can implicitly return it
        if is_end_of_scope_reachable(db, self.scope()) {
            return_type = return_type.add(Type::none(db, env));
        }

        Some(return_type.build())
    }

    pub(super) fn finish_scope(mut self) -> ScopeInference<'db> {
        self.infer_region();
        let return_type = self.inferred_return_type();

        let Self {
            legacy_aliases,
            context,
            string_annotations,
            deferred_name_loads,
            expected_types,
            type_expression_flags,
            mut collection_use_constraints,
            expressions,
            comparison_truthiness: _,
            scope,
            cycle_recovery,
            qualifiers,

            // Ignored, never leaked into other scopes
            deferred: _,
            bindings: _,
            declarations: _,

            // Ignored; only relevant to definition regions
            undecorated_type: _,
            deferred_decorator_calls: _,
            discards_dict_key_assignments: _,

            // Builder only state
            expression_cache: _,
            reachability_cache: _,
            dataclass_field_specifiers: _,
            typevar_binding_context: _,
            deferred_state: _,
            called_functions: _,
            index: _,
            region: _,
            return_types_and_ranges: _,
        } = self;

        let _ = scope;
        let context = context.finish();

        let extra = (!legacy_aliases.is_empty()
            || !string_annotations.is_empty()
            || !deferred_name_loads.is_empty()
            || !expected_types.is_empty()
            || !context.is_empty()
            || cycle_recovery.is_some()
            || !type_expression_flags.is_empty()
            || !collection_use_constraints.is_empty()
            || !qualifiers.is_empty()
            || return_type.is_some())
        .then(|| {
            collection_use_constraints.shrink_to_fit();
            Box::new(ScopeInferenceExtra {
                legacy_aliases: legacy_aliases.into_iter().collect(),
                string_annotations: FrozenSet::from(string_annotations),
                deferred_name_loads: FrozenSet::from(deferred_name_loads),
                qualifiers: FrozenMap::from(qualifiers),
                expected_types: FrozenMap::from(expected_types),
                type_expression_flags: FrozenMap::from(type_expression_flags),
                collection_use_constraints,
                cycle_recovery,
                context,
                return_type,
            })
        });

        ScopeInference {
            expressions: FrozenValueMap::from_sorted(expressions.into_sorted()),
            extra,
        }
    }

    const fn inference_flags(&self) -> InferenceFlags {
        self.context.inference_flags
    }

    /// Returns a fresh [`TypeInferenceBuilder`] for the current scope that can be used
    /// to speculatively infer expressions during multi-inference.
    ///
    /// The inference results can be merged into the current inference region using
    /// [`TypeInferenceBuilder::extend`].
    fn speculate(&self) -> Self {
        let db = self.db();
        let Self {
            region,
            index,
            cycle_recovery,
            deferred_state,
            typevar_binding_context,
            ref expression_cache,
            ref reachability_cache,
            ref return_types_and_ranges,
            ref dataclass_field_specifiers,

            // These fields are type inference results, but do not affect the inference of a given
            // expression.
            legacy_aliases: _,
            context: _,
            collection_use_constraints: _,
            expressions: _,
            comparison_truthiness: _,
            string_annotations: _,
            deferred_name_loads: _,
            expected_types: _,
            scope: _,
            bindings: _,
            declarations: _,
            deferred: _,
            called_functions: _,
            undecorated_type: _,
            deferred_decorator_calls: _,
            discards_dict_key_assignments: _,
            qualifiers: _,
            type_expression_flags: _,
        } = *self;

        let mut builder = TypeInferenceBuilder::new(
            db,
            self.program_environment(),
            region,
            self.file(),
            self.program_file(),
            index,
            self.module(),
        );

        // Speculated builders are often discarded immediately.
        builder.context.defuse();

        // Ensure the speculative builder has the same inference context as the current one.
        builder.cycle_recovery = cycle_recovery;
        builder.deferred_state = deferred_state;
        builder.typevar_binding_context = typevar_binding_context;
        builder.context.inference_flags = self.inference_flags();
        if self.context.is_type_expression_explanation() {
            builder.context.collect_type_expression_diagnostics();
        }
        builder.expression_cache.clone_from(expression_cache);
        builder.reachability_cache.clone_from(reachability_cache);
        builder
            .return_types_and_ranges
            .clone_from(return_types_and_ranges);
        builder
            .dataclass_field_specifiers
            .clone_from(dataclass_field_specifiers);

        builder
    }

    /// Returns a speculative builder that does not construct diagnostics.
    ///
    /// Note that this method may lead to lost diagnostics if the expression cache
    /// is enabled, as future multi-inference attempts may reuse inference results
    /// in which diagnostics were suppressed.
    fn speculate_without_diagnostics(&self) -> Self {
        let mut builder = self.speculate();
        builder.context.suppress_diagnostics();
        builder
    }

    /// Extend the current region with the results of a speculative [`TypeInferenceBuilder`].
    fn extend(&mut self, other: Self) {
        let Self {
            legacy_aliases,
            context,
            expressions,
            comparison_truthiness,
            type_expression_flags,
            collection_use_constraints,
            string_annotations,
            deferred_name_loads,
            expected_types,
            scope,
            bindings,
            declarations,
            deferred,
            cycle_recovery,
            dataclass_field_specifiers: _,

            // Ignored; only relevant to definition regions
            undecorated_type: _,
            deferred_decorator_calls: _,
            discards_dict_key_assignments: _,

            // builder only state
            expression_cache: _,
            reachability_cache: _,
            typevar_binding_context: _,
            deferred_state: _,
            called_functions,
            index: _,
            region: _,
            return_types_and_ranges: _,
            qualifiers: _,
        } = other;

        let context = context.finish();
        let _ = scope;

        assert!(
            declarations.is_empty(),
            "speculative `TypeInferenceBuilder` should only be used for expression inference"
        );
        assert!(
            deferred.is_empty(),
            "speculative `TypeInferenceBuilder` should only be used for expression inference"
        );

        self.extend_expression_types(expressions.freeze().iter().copied());
        self.comparison_truthiness.extend(comparison_truthiness);
        self.context.extend(&context);
        self.extend_cycle_recovery(cycle_recovery);
        self.string_annotations
            .extend(string_annotations.iter().copied());
        self.deferred_name_loads.extend(deferred_name_loads);
        self.expected_types.extend(expected_types.iter());
        self.type_expression_flags
            .extend(type_expression_flags.iter());
        self.called_functions.extend(called_functions);
        self.legacy_aliases.extend(legacy_aliases);

        if self.region.collects_bindings() {
            self.bindings
                .extend(bindings.iter().map(|(def, ty)| (*def, *ty)));
        }

        #[expect(
            clippy::iter_over_hash_type,
            reason = "constraints for distinct collection definitions are merged independently"
        )]
        for (collection_def, constraints) in &collection_use_constraints {
            self.collection_use_constraints
                .entry(*collection_def)
                .and_modify(|this| this.extend(constraints))
                .or_insert(constraints.clone());
        }
    }
}

/// The inferred result of a boolean or comparison chain.
struct ChainedBooleanResult<'db> {
    value_type: Type<'db>,
    /// Combined truthiness of all operands except the last.
    ///
    /// For `a < b < c`, evaluating the chain as a value tests `a < b` to decide whether to
    /// short-circuit, but returns `b < c` without testing it if evaluation continues.
    /// Keeping the preceding checks separate lets comparison inference combine this result
    /// with the final comparison's truthiness when analyzing the chain as a condition.
    /// Using `value_type` instead would model testing the returned object again, which can
    /// give a different answer when a comparison returns an object with mutable truthiness.
    preceding_truthiness: Truthiness,
}

/// An expression cache shared across builders during multi-inference.
///
/// This provides a cheap way of reusing inference results without the overhead
/// of Salsa standalone expressions.
#[derive(Default)]
struct ExpressionCache<'db> {
    entries: FxHashMap<ExpressionNodeKey, ExpressionCacheEntries<'db>>,
}

impl<'db> ExpressionCache<'db> {
    fn get(
        &self,
        expression: ExpressionNodeKey,
        tcx: TypeContext<'db>,
    ) -> Option<&ExpressionCacheEntry<'db>> {
        self.entries.get(&expression)?.get(tcx)
    }

    fn insert(
        &mut self,
        expression: ExpressionNodeKey,
        tcx: TypeContext<'db>,
        value: ExpressionCacheEntry<'db>,
    ) {
        match self.entries.entry(expression) {
            hash_map::Entry::Occupied(mut entry) => {
                entry.get_mut().insert(tcx, value);
            }
            hash_map::Entry::Vacant(entry) => {
                entry.insert(ExpressionCacheEntries::Single(tcx, value));
            }
        }
    }
}

/// The inferred types of a given expression, keyed by type context.
enum ExpressionCacheEntries<'db> {
    Operand(ExpressionCacheEntry<'db>),
    Single(TypeContext<'db>, ExpressionCacheEntry<'db>),
    Many(FxHashMap<TypeContext<'db>, ExpressionCacheEntry<'db>>),
}

impl<'db> ExpressionCacheEntries<'db> {
    fn get(&self, tcx: TypeContext<'db>) -> Option<&ExpressionCacheEntry<'db>> {
        match self {
            Self::Operand(value) => Some(value),
            Self::Single(cached_tcx, value) if *cached_tcx == tcx => Some(value),
            Self::Single(_, _) => None,
            Self::Many(values) => values.get(&tcx),
        }
    }

    fn insert(&mut self, tcx: TypeContext<'db>, value: ExpressionCacheEntry<'db>) {
        if let Self::Single(cached_tcx, cached_value) = self
            && *cached_tcx == tcx
        {
            *cached_value = value;
            return;
        }

        let previous = std::mem::replace(self, Self::Many(FxHashMap::default()));
        *self = match previous {
            Self::Operand(operand) => Self::Operand(operand),
            Self::Single(cached_tcx, cached_value) => Self::Many(FxHashMap::from_iter([
                (cached_tcx, cached_value),
                (tcx, value),
            ])),
            Self::Many(mut values) => {
                values.insert(tcx, value);
                Self::Many(values)
            }
        };
    }
}

/// The inferred types for an expression region under a given type context.
#[derive(Clone)]
enum ExpressionCacheEntry<'db> {
    Small(Type<'db>),
    Full(Rc<FullExpressionCacheEntry<'db>>),
}

/// The full inference results for an expression region.
///
/// Unlike [`ExpressionInference`], this type is short-lived, and avoids the cost of compaction
/// that is otherwise performed for Salsa results.
struct FullExpressionCacheEntry<'db> {
    legacy_aliases: FxIndexSet<Definition<'db>>,
    expressions: ExpressionMap<'db>,
    comparison_truthiness: FxHashMap<ExpressionNodeKey, Truthiness>,
    type_expression_flags: FxHashMap<ExpressionNodeKey, TypeExpressionFlags>,
    collection_use_constraints: CollectionUseConstraints<'db>,
    string_annotations: FxHashSet<ExpressionNodeKey>,
    deferred_name_loads: FxHashSet<ExpressionNodeKey>,
    expected_types: FxHashMap<ExpressionNodeKey, Type<'db>>,
    bindings: VecMap<Definition<'db>, Type<'db>>,
    context: InferContextResult,
    called_functions: FxIndexSet<FunctionType<'db>>,
    cycle_recovery: Option<Type<'db>>,
    #[cfg(debug_assertions)]
    scope: ScopeId<'db>,
}

impl<'db> FullExpressionCacheEntry<'db> {
    fn expression_type(&self, expression: ExpressionNodeKey) -> Type<'db> {
        self.expressions
            .get(expression)
            .copied()
            .or(self.cycle_recovery)
            .unwrap_or_else(Type::unknown)
    }

    fn is_single_expression(&self, expression: ExpressionNodeKey, ty: Type<'db>) -> bool {
        self.expressions.len() == 1
            && self.expressions.get(expression) == Some(&ty)
            && !self.has_extra()
    }

    fn has_extra(&self) -> bool {
        !self.legacy_aliases.is_empty()
            || !self.string_annotations.is_empty()
            || !self.deferred_name_loads.is_empty()
            || !self.comparison_truthiness.is_empty()
            || !self.type_expression_flags.is_empty()
            || !self.collection_use_constraints.is_empty()
            || !self.expected_types.is_empty()
            || self.cycle_recovery.is_some()
            || !self.bindings.is_empty()
            || !self.called_functions.is_empty()
            || !self.context.is_empty()
    }

    fn into_expression_inference(
        mut self,
        region: InferenceRegion<'db>,
    ) -> ExpressionInference<'db> {
        let extra = self.has_extra().then(|| {
            if self.bindings.len() > 20 {
                tracing::debug!(
                    "Inferred expression region `{:?}` contains {} bindings. \
                    Lookups by linear scan might be slow.",
                    region,
                    self.bindings.len()
                );
            }

            self.collection_use_constraints.shrink_to_fit();
            self.context.diagnostics.shrink_to_fit();
            Box::new(ExpressionInferenceExtra {
                legacy_aliases: self.legacy_aliases.into_iter().collect(),
                string_annotations: FrozenSet::from(self.string_annotations),
                deferred_name_loads: FrozenSet::from(self.deferred_name_loads),
                comparison_truthiness: FrozenMap::from(self.comparison_truthiness),
                expected_types: FrozenMap::from(self.expected_types),
                type_expression_flags: FrozenMap::from(self.type_expression_flags),
                bindings: self.bindings.into_boxed_slice(),
                context: self.context,
                called_functions: self.called_functions.into_iter().collect(),
                cycle_recovery: self.cycle_recovery,
                collection_use_constraints: self.collection_use_constraints,
            })
        });

        ExpressionInference {
            expressions: self.expressions.freeze(),
            extra,
            #[cfg(debug_assertions)]
            scope: self.scope,
        }
    }
}

/// Manages the inference of a given expression.
struct MultiInferenceGuard<'db, 'ast, 'infer> {
    infer_expr:
        &'infer mut dyn FnMut(&mut TypeInferenceBuilder<'db, 'ast>, TypeContext<'db>) -> Type<'db>,
    last_tcx: Option<TypeContext<'db>>,
    finalized: bool,
}

impl<'db, 'ast, 'infer> MultiInferenceGuard<'db, 'ast, 'infer> {
    /// Creates a [`MultiInferenceGuard`] for the given expression.
    fn new(
        infer_expr: &'infer mut dyn FnMut(
            &mut TypeInferenceBuilder<'db, 'ast>,
            TypeContext<'db>,
        ) -> Type<'db>,
    ) -> Self {
        Self {
            infer_expr,
            last_tcx: None,
            finalized: false,
        }
    }

    /// Infer the expression with diagnostics enabled.
    ///
    /// This method must be called exactly once in the lifetime of the [`MultiInferenceGuard`].
    fn infer_loud(
        &mut self,
        builder: &mut TypeInferenceBuilder<'db, 'ast>,
        tcx: TypeContext<'db>,
    ) -> Type<'db> {
        debug_assert!(
            !self.finalized,
            "called `infer_loud` multiple times on a `MultiInferenceGuard`"
        );

        self.finalized = true;
        (self.infer_expr)(builder, tcx)
    }

    /// Infer the expression silently, with diagnostics disabled.
    ///
    /// This method may be called an unlimited number of times.
    fn infer_silent(
        &mut self,
        builder: &mut TypeInferenceBuilder<'db, 'ast>,
        tcx: TypeContext<'db>,
    ) -> Type<'db> {
        self.last_tcx = Some(tcx);
        (self.infer_expr)(&mut builder.speculate_without_diagnostics(), tcx)
    }

    fn last_tcx(&self) -> TypeContext<'db> {
        self.last_tcx.unwrap_or_default()
    }
}

impl Drop for MultiInferenceGuard<'_, '_, '_> {
    fn drop(&mut self) {
        debug_assert!(
            self.finalized,
            "dropped `MultiInferenceGuard` without calling `infer_loud`"
        );
    }
}

/// An expression representing the function argument at the given index, along with its type
/// context.
type ArgExpr<'db, 'ast> = (usize, &'ast ast::Expr, TypeContext<'db>);

type CallAttempt<'args, 'call, 'db> = (Bindings<'db>, Cow<'args, CallArguments<'call, 'db>>);

/// The set of successful inference attempts for a given call expression.
struct CallArgumentInference<'args, 'call, 'db> {
    first: CallAttempt<'args, 'call, 'db>,
    rest: Vec<CallAttempt<'args, 'call, 'db>>,
}

impl<'args, 'call, 'db> CallArgumentInference<'args, 'call, 'db> {
    fn new(bindings: Bindings<'db>, arguments: &'args CallArguments<'call, 'db>) -> Self {
        Self {
            first: (bindings, Cow::Borrowed(arguments)),
            rest: Vec::new(),
        }
    }

    fn iter(&self) -> impl Iterator<Item = (&Bindings<'db>, &CallArguments<'call, 'db>)> {
        std::iter::once(&self.first)
            .chain(&self.rest)
            .map(|(bindings, arguments)| (bindings, arguments.as_ref()))
    }

    fn into_bindings(self) -> Bindings<'db> {
        let (first, _) = self.first;

        if self.rest.is_empty() {
            first
        } else {
            // If there are multiple valid specializations for the call, we return the union of
            // all inferred bindings.
            Bindings::from_union(
                first.callable_type(),
                std::iter::once(first).chain(self.rest.into_iter().map(|(bindings, _)| bindings)),
            )
        }
    }
}

/// How a tuple literal can be inferred against members of its expected union.
/// With [`Self::FixedElements`], an incompatible element can rule out a fixed-length
/// tuple member before we infer the remaining elements.
#[derive(Clone, Copy)]
enum TupleInferenceMode {
    FixedElements,
    WholeTuple,
}

impl TupleInferenceMode {
    /// Selects whole-tuple inference when unpacking can change element positions or
    /// when the tuple is large enough to require literal promotion.
    fn for_literal(tuple: &ast::ExprTuple) -> Self {
        if tuple.elts.iter().any(ast::Expr::is_starred_expr)
            || tuple_literal_needs_promotion(&tuple.elts)
        {
            Self::WholeTuple
        } else {
            Self::FixedElements
        }
    }
}

#[derive(Clone, Copy)]
enum CallArgumentInferenceMode {
    /// Infer against every candidate type context entirely speculatively.
    Speculate,

    /// Commit a default inference without type context, if there are multiple
    /// applicable type contexts.
    Commit,

    /// Commit arguments for a call with exactly one candidate signature.
    CommitSingleSignature,
}

impl CallArgumentInferenceMode {
    fn requires_default_inference(self) -> bool {
        !matches!(self, Self::Speculate)
    }

    fn commit_for(candidates: &OverloadSet, narrowing: bool) -> Self {
        if narrowing && matches!(candidates.as_slice(), [overloads] if overloads.len() == 1) {
            Self::CommitSingleSignature
        } else {
            Self::Commit
        }
    }
}

/// The set of type contexts to use when inferring a call-site argument, across all matching overloads.
#[derive(Debug, PartialEq, Eq)]
enum MatchingArgumentTypeContext<'db> {
    Unique(Option<ArgumentTypeContext<'db>>),
    Many(Vec<Option<ArgumentTypeContext<'db>>>),
}

fn is_collection_literal(expression: &ast::Expr) -> bool {
    matches!(
        expression,
        ast::Expr::List(_) | ast::Expr::Set(_) | ast::Expr::Dict(_)
    )
}

// An empty literal cannot provide element types for the other branch. Infer the
// nonempty branch first so the empty branch can use those types as context.
fn is_nonempty_collection_literal_with_empty_peer(
    expression: &ast::Expr,
    peer: &ast::Expr,
) -> bool {
    match (expression, peer) {
        (ast::Expr::List(expression), ast::Expr::List(peer)) => {
            !expression.elts.is_empty() && peer.elts.is_empty()
        }
        (ast::Expr::Dict(expression), ast::Expr::Dict(peer)) => {
            !expression.items.is_empty() && peer.items.is_empty()
        }
        _ => false,
    }
}

fn prefer_collection_literal_peer_context<'db>(
    db: &'db dyn Db,
    env: &ProgramEnvironment<'db>,
    tcx: TypeContext<'db>,
) -> bool {
    tcx.expected_type().is_none()
        // Peer type context should be preferred over `list[UnspecializedTypeVar]`, which
        // provides no useful element type.
        || tcx
            .expected_type()
            .and_then(|annotation| annotation.class_specialization(db, env))
            .is_some_and(|(_, specialization)| {
                specialization
                    .types(db)
                    .iter()
                    .all(|ty| *ty == Type::Dynamic(DynamicType::UnspecializedTypeVar))
            })
}

/// An iterator over arguments to a functional call.
#[derive(Clone)]
enum ArgumentsIter<'a> {
    FromAst(ArgumentsSourceOrder<'a>),
    Synthesized(std::slice::Iter<'a, ArgOrKeyword<'a>>),
}

impl<'a> ArgumentsIter<'a> {
    fn from_ast(arguments: &'a ast::Arguments) -> Self {
        Self::FromAst(arguments.iter_source_order())
    }

    fn synthesized(arguments: &'a [ArgOrKeyword<'a>]) -> Self {
        Self::Synthesized(arguments.iter())
    }
}

impl<'a> Iterator for ArgumentsIter<'a> {
    type Item = ArgOrKeyword<'a>;

    fn next(&mut self) -> Option<Self::Item> {
        match self {
            ArgumentsIter::FromAst(args) => args.next(),
            ArgumentsIter::Synthesized(args) => args.next().copied(),
        }
    }
}

/// The deferred state of a specific expression in an inference region.
#[derive(Default, Debug, Clone, Copy)]
enum DeferredExpressionState {
    /// The expression is not deferred.
    #[default]
    None,

    /// The expression is deferred.
    ///
    /// In the following example,
    /// ```py
    /// from __future__ import annotation
    ///
    /// a: tuple[int, "ForwardRef"] = ...
    /// ```
    ///
    /// The expression `tuple` and `int` are deferred but `ForwardRef` (after parsing) is both
    /// deferred and in a string annotation context.
    Deferred,

    /// The expression is in a string annotation context.
    ///
    /// This is required to differentiate between a deferred annotation and a string annotation.
    /// The former can occur when there's a `from __future__ import annotations` statement or we're
    /// in a stub file.
    ///
    /// In the following example,
    /// ```py
    /// a: "List[int]" = ...
    /// b: tuple[int, "ForwardRef"] = ...
    /// ```
    ///
    /// The annotation of `a` is completely inside a string while for `b`, it's only partially
    /// stringified.
    ///
    /// This variant wraps a [`NodeKey`] that allows us to retrieve the original
    /// [`ast::ExprStringLiteral`] node which created the string annotation.
    InStringAnnotation(NodeKey),
}

impl DeferredExpressionState {
    const fn is_deferred(self) -> bool {
        matches!(
            self,
            DeferredExpressionState::Deferred | DeferredExpressionState::InStringAnnotation(_)
        )
    }

    const fn in_string_annotation(self) -> bool {
        matches!(self, DeferredExpressionState::InStringAnnotation(_))
    }
}

impl From<bool> for DeferredExpressionState {
    fn from(value: bool) -> Self {
        if value {
            DeferredExpressionState::Deferred
        } else {
            DeferredExpressionState::None
        }
    }
}

/// Struct collecting string parts when inferring a formatted string. Infers a string literal if the
/// concatenated string is small enough, otherwise infers a literal string.
///
/// If the formatted string contains an expression (with a representation unknown at compile time),
/// infers an instance of `builtins.str`.
#[derive(Debug)]
struct StringPartsCollector {
    concatenated: Option<CompactString>,
    contains_non_literal_str: bool,
}

impl StringPartsCollector {
    fn new() -> Self {
        Self {
            concatenated: Some(CompactString::new("")),
            contains_non_literal_str: false,
        }
    }

    fn push_str(&mut self, literal: &str) {
        if let Some(mut concatenated) = self.concatenated.take() {
            if concatenated.len().saturating_add(literal.len())
                <= TypeInferenceBuilder::MAX_STRING_LITERAL_SIZE
            {
                concatenated.push_str(literal);
                self.concatenated = Some(concatenated);
            } else {
                self.concatenated = None;
            }
        }
    }

    /// Add an expression whose `__str__` return type is `LiteralString`.
    /// The exact value is unknown, so we can't track the concatenated string,
    /// but the result is still `LiteralString`.
    fn add_literal_string_expression(&mut self) {
        self.concatenated = None;
    }

    /// Add an expression whose `__str__` return type is not `LiteralString`.
    /// The result will degrade to `str`.
    fn add_non_literal_string_expression(&mut self) {
        self.concatenated = None;
        self.contains_non_literal_str = true;
    }

    fn string_type<'db>(self, context: &InferContext<'db, '_>) -> Type<'db> {
        let db = context.db();
        if self.contains_non_literal_str {
            KnownClass::Str.to_instance(db, context.program_environment())
        } else if let Some(concatenated) = self.concatenated {
            Type::string_literal(db, &concatenated)
        } else {
            Type::LiteralValue(LiteralValueType::promotable(
                LiteralValueTypeKind::LiteralString,
            ))
        }
    }
}

/// Map based on a `Vec`. It doesn't enforce
/// uniqueness on insertion. Instead, it relies on the caller
/// that elements are unique. For example, the way we visit definitions
/// in the `TypeInference` builder already implicitly guarantees that each definition
/// is only visited once.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct VecMap<K, V>(Vec<(K, V)>);

impl<K, V> VecMap<K, V> {
    #[inline]
    fn len(&self) -> usize {
        self.0.len()
    }

    #[inline]
    fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    fn iter(&self) -> VecMapIterator<'_, K, V> {
        VecMapIterator {
            inner: self.0.iter(),
        }
    }

    fn into_boxed_slice(self) -> Box<[(K, V)]> {
        self.0.into_boxed_slice()
    }

    fn into_vec(self) -> Vec<(K, V)> {
        self.0
    }
}

impl<K, V> VecMap<K, V>
where
    K: Eq,
    K: std::fmt::Debug,
    V: std::fmt::Debug,
{
    fn insert(&mut self, key: K, value: V) {
        debug_assert!(
            !self.0.iter().any(|(existing, _)| existing == &key),
            "An existing entry already exists for key {key:?}",
        );

        self.0.push((key, value));
    }

    #[inline]
    fn extend<T: IntoIterator<Item = (K, V)>>(&mut self, iter: T) {
        if cfg!(debug_assertions) {
            for (key, value) in iter {
                self.insert(key, value);
            }
        } else {
            self.0.extend(iter);
        }
    }
}

impl<K, V> Default for VecMap<K, V> {
    fn default() -> Self {
        Self(Vec::default())
    }
}

impl<'a, K, V> IntoIterator for &'a VecMap<K, V> {
    type Item = (&'a K, &'a V);
    type IntoIter = VecMapIterator<'a, K, V>;

    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}

struct VecMapIterator<'a, K, V> {
    inner: std::slice::Iter<'a, (K, V)>,
}

impl<'a, K, V> Iterator for VecMapIterator<'a, K, V> {
    type Item = (&'a K, &'a V);

    fn next(&mut self) -> Option<Self::Item> {
        self.inner.next().map(|(k, v)| (k, v))
    }
}

impl<K, V> std::iter::FusedIterator for VecMapIterator<'_, K, V> {}

impl<K, V> ExactSizeIterator for VecMapIterator<'_, K, V> {
    fn len(&self) -> usize {
        self.inner.len()
    }
}

/// Set based on a `Vec`. It doesn't enforce
/// uniqueness on insertion. Instead, it relies on the caller
/// that elements are unique. For example, the way we visit definitions
/// in the `TypeInference` builder make already implicitly guarantees that each definition
/// is only visited once.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct VecSet<V>(Vec<V>);

impl<V> VecSet<V> {
    #[inline]
    fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    fn into_boxed_slice(self) -> Box<[V]> {
        self.0.into_boxed_slice()
    }
}

impl<V> VecSet<V>
where
    V: Eq,
    V: std::fmt::Debug,
{
    fn insert(&mut self, value: V) {
        debug_assert!(
            !self.0.iter().any(|existing| existing == &value),
            "An existing entry already exists for {value:?}",
        );

        self.0.push(value);
    }

    #[inline]
    fn extend<T: IntoIterator<Item = V>>(&mut self, iter: T) {
        if cfg!(debug_assertions) {
            for value in iter {
                self.insert(value);
            }
        } else {
            self.0.extend(iter);
        }
    }
}

impl<V> Default for VecSet<V> {
    fn default() -> Self {
        Self(Vec::default())
    }
}

impl<V> IntoIterator for VecSet<V> {
    type Item = V;
    type IntoIter = std::vec::IntoIter<V>;

    fn into_iter(self) -> Self::IntoIter {
        self.0.into_iter()
    }
}

#[must_use]
struct AddBinding<'db, 'ast> {
    type_context: TypeContext<'db>,
    declaration: Option<Definition<'db>>,
    binding: Definition<'db>,
    node: AnyNodeRef<'ast>,
    qualifiers: TypeQualifiers,
    is_local: bool,
    /// Whether `Final` comes from an actual declaration, rather than an import.
    has_final_declaration: bool,
}

impl<'db, 'ast> AddBinding<'db, 'ast> {
    fn insert(
        self,
        builder: &mut TypeInferenceBuilder<'db, 'ast>,
        inferred_ty: Type<'db>,
    ) -> Type<'db> {
        let env = builder.program_environment();
        let declared_ty = self.type_context.expected_type();
        let db = builder.db();

        let mut bound_ty = inferred_ty;

        if self.qualifiers.contains(TypeQualifiers::FINAL) {
            let file_scope_id = self.binding.file_scope(db);
            let use_def = builder.index.use_def_map(db, file_scope_id);
            let mut previous_bindings = use_def.bindings_at_definition(self.binding);

            // An assignment to a local `Final`-qualified symbol is only an error if there are prior bindings

            let previous_definition = previous_bindings.find_map(|r| r.binding.definition());

            if !self.is_local || previous_definition.is_some() {
                let place = builder
                    .index
                    .place_table(file_scope_id)
                    .place(self.binding.place(db));
                if let Some(diag_builder) = builder.context.report_lint(
                    &INVALID_ASSIGNMENT,
                    self.binding.full_range(builder.db(), builder.module()),
                ) {
                    let mut diagnostic = diag_builder.into_diagnostic(format_args!(
                        "Reassignment of `Final` symbol `{place}` is not allowed"
                    ));

                    diagnostic.set_primary_annotation_message("Reassignment of `Final` symbol");

                    if self.has_final_declaration
                        && let Some(previous_definition) = previous_definition
                        && !previous_definition.kind(db).is_import()
                    {
                        // Imported `Final` has no local declaration to point to: an earlier invalid
                        // assignment is not its declaration. Ideally, we would show the original
                        // definition in the external module.
                        let annotation = if let DefinitionKind::AnnotatedAssignment(assignment) =
                            previous_definition.kind(db)
                        {
                            builder
                                .context
                                .secondary(assignment.annotation(builder.module()).range())
                        } else {
                            builder
                                .context
                                .secondary(previous_definition.full_range(db, builder.module()))
                        };
                        diagnostic.annotate(annotation.message("Symbol declared as `Final` here"));
                        diagnostic.set_primary_annotation_message("Symbol later reassigned here");
                    }
                }
            }
        }

        if let Some(declared_ty) = declared_ty
            && !builder.validate_assignment_type(
                self.node,
                self.binding,
                AssignmentDeclaration::Ordinary(self.declaration),
                declared_ty,
                bound_ty,
            )
        {
            builder.discard_dict_key_assignments_for(self.binding);

            // Allow declarations to override inference in case of invalid assignment.
            bound_ty = declared_ty;
        }
        // In the following cases, the bound type may not be the same as the RHS value type.
        if let AnyNodeRef::ExprAttribute(ast::ExprAttribute { value, attr, .. }) = self.node {
            let value_ty = builder.try_expression_type(value).unwrap_or_else(|| {
                builder.infer_maybe_standalone_expression(value, TypeContext::default())
            });
            // A read supplied by `__getattr__` need not return the assigned value. Keep
            // narrowing known attributes, including fields on classes with custom setters.
            let uses_getattr = |ty: Type<'db>| {
                // Module literals ignore the synthetic `ModuleType.__getattr__` in typeshed.
                // A real module-level `__getattr__` is shadowed by an assigned attribute.
                if matches!(ty, Type::ModuleLiteral(_)) {
                    return false;
                }

                !ty.class_member(db, env, "__getattr__").place.is_undefined()
                    && ty
                        .member_lookup_with_policy(
                            db,
                            env,
                            &attr.id,
                            MemberLookupPolicy::NO_GETATTR_LOOKUP,
                        )
                        .place
                        .is_undefined()
            };
            let lookup_ty = value_ty.resolve_type_alias(db);
            let lookup_ty = if let Type::TypeVar(typevar) = lookup_ty
                && let Some(bound_or_constraints) =
                    typevar.typevar(db).bound_or_constraints(db, env)
            {
                bound_or_constraints.as_type(db, env)
            } else {
                lookup_ty
            };
            let uses_getattr = match lookup_ty.expand_top_level_aliases(db, env) {
                Type::Union(union) => union.elements(db).iter().copied().any(uses_getattr),
                ty => uses_getattr(ty),
            };

            // Arbitrary data descriptors can transform the assigned value, but slot descriptors
            // write it directly into instance storage.
            if uses_getattr
                || assignment_attribute_members(db, env, value_ty, &attr.id)
                    .and_then(AssignmentAttributeMembers::type_member)
                    .and_then(|member| member.place.ignore_possibly_undefined())
                    .is_some_and(|ty| {
                        ty.may_be_data_descriptor(db, env) && !matches!(ty, Type::SlotDescriptor(_))
                    })
            {
                builder.discard_dict_key_assignments_for(self.binding);
                bound_ty = declared_ty.unwrap_or_else(Type::unknown);
            }
        } else if let AnyNodeRef::ExprSubscript(ast::ExprSubscript { value, .. }) = self.node {
            let value_ty = builder
                .try_expression_type(value)
                .unwrap_or_else(|| builder.infer_expression(value, TypeContext::default()));

            if !value_ty.is_typed_dict() && !Self::is_safe_mutable_class(db, env, value_ty) {
                builder.discard_dict_key_assignments_for(self.binding);
                bound_ty = declared_ty.unwrap_or_else(Type::unknown);
            }
        }

        builder.bindings.insert(self.binding, bound_ty);

        inferred_ty
    }

    /// Arbitrary `__getitem__`/`__setitem__` methods on a class do not
    /// necessarily guarantee that the passed-in value for `__setitem__` is stored and
    /// can be retrieved unmodified via `__getitem__`. Therefore, we currently only
    /// perform assignment-based narrowing on a few built-in classes (`list`, `dict`,
    /// `bytesarray`, `TypedDict`, and `collections` types) where we are confident that
    /// this kind of narrowing can be performed soundly. This is the same approach as
    /// pyright. TODO: Other standard library classes may also be considered safe. Also,
    /// subclasses of these safe classes that do not override `__getitem__/__setitem__`
    /// may be considered safe.
    fn is_safe_mutable_class(
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        ty: Type<'db>,
    ) -> bool {
        const SAFE_MUTABLE_CLASSES: &[KnownClass] = &[
            KnownClass::List,
            KnownClass::Dict,
            KnownClass::Bytearray,
            KnownClass::DefaultDict,
            KnownClass::ChainMap,
            KnownClass::Counter,
            KnownClass::Deque,
            KnownClass::OrderedDict,
        ];

        SAFE_MUTABLE_CLASSES
            .iter()
            .map(|class| class.to_instance(db, env))
            .any(|safe_mutable_class| {
                ty.is_equivalent_to(db, env, safe_mutable_class)
                    || ty
                        .generic_origin(db, env)
                        .zip(safe_mutable_class.generic_origin(db, env))
                        .is_some_and(|(l, r)| l == r)
            })
    }
}

#[derive(Copy, Clone, Debug)]
enum BoundOrConstraintsNodes<'ast> {
    Bound(&'ast ast::Expr),
    Constraints(&'ast [ast::Expr]),
}

/// A single local calculation on call results inside a recursive annotation.
/// Keep syntax by its original index, including the enclosing string literal.
/// Evaluate through ordinary inference once all the operands are supplied.
#[salsa::interned(debug, heap_size=ruff_memory_usage::heap_size)]
pub(in crate::types) struct ReturnExpression<'db> {
    #[returns(copy)]
    pub(in crate::types) definition: Definition<'db>,
    #[returns(copy)]
    enclosing: NodeKey,
    #[returns(copy)]
    expression: NodeKey,
    #[returns(ref)]
    slots: Box<[(ExpressionNodeKey, Type<'db>)]>,
}

impl get_size2::GetSize for ReturnExpression<'_> {}

/// Scalar values for computations on locally supplied operands. In a
/// Boolean-only expression the tracked evaluator can also test an instance
/// using its ordinary truth methods.
fn supported_value<'db>(db: &'db dyn Db, ty: Type<'db>) -> bool {
    match ty {
        Type::Never | Type::AlwaysTruthy | Type::AlwaysFalsy => true,
        Type::Union(u) => u.elements(db).iter().all(|&v| supported_value(db, v)),
        Type::Intersection(i) => i
            .positive(db)
            .iter()
            .chain(i.negative(db))
            .all(|&v| supported_value(db, v)),
        Type::NominalInstance(i) => {
            ty.is_none(db)
                || matches!(
                    i.known_class(db),
                    Some(KnownClass::Int | KnownClass::Bool | KnownClass::Str | KnownClass::Bytes)
                )
        }
        _ => {
            ty == Type::unknown()
                || ty == Type::any()
                || ty.is_int_literal()
                || ty.is_bool_literal()
                || ty.is_string_literal()
        }
    }
}

impl<'db> ReturnExpression<'db> {
    /// Both capture and evaluation use this walk. A binding is an operand
    /// which has already been inferred. All calculations use ordinary syntax.
    fn operands(
        db: &'db dyn Db,
        caller: Option<&ProgramEnvironment<'db>>,
        index: &SemanticIndex<'db>,
        expression: &ast::Expr,
        read: impl Fn(ExpressionNodeKey) -> Option<Type<'db>>,
    ) -> Option<Vec<(ExpressionNodeKey, Type<'db>)>> {
        let literal = |e: &ast::Expr| {
            matches!(
                e,
                ast::Expr::NumberLiteral(_)
                    | ast::Expr::NoneLiteral(_)
                    | ast::Expr::BooleanLiteral(_)
                    | ast::Expr::StringLiteral(_)
            )
        };
        let mut nodes = vec![expression];
        let mut leaves = Vec::new();
        let mut boolean = true;
        let mut truth_only = false;
        while let Some(expr) = nodes.pop() {
            if index.is_standalone_expression(expr) {
                return None;
            }
            match expr {
                ast::Expr::If(e) => {
                    nodes.push(&e.orelse);
                    nodes.push(&e.body);
                    nodes.push(&e.test);
                }
                ast::Expr::UnaryOp(op) => {
                    boolean &= op.op == ast::UnaryOp::Not;
                    nodes.push(&op.operand);
                }
                ast::Expr::BinOp(op) => {
                    boolean = false;
                    nodes.push(&op.right);
                    nodes.push(&op.left);
                }
                ast::Expr::BoolOp(op) => nodes.extend(op.values.iter().rev()),
                ast::Expr::Compare(op) => {
                    boolean = false;
                    nodes.extend(op.iter().map(|(_, _, right)| right));
                    nodes.push(op.first_operand());
                }
                ast::Expr::Tuple(t) if t.elts.iter().all(literal) => {}
                _ if literal(expr) => {}
                ast::Expr::Call(c)
                    if c.func.is_name_expr()
                        && c.arguments.args.len() == 1
                        && c.arguments.keywords.is_empty()
                        && matches!(read(c.func.as_ref().into()), Some(Type::ClassLiteral(k))
                            if k.known(db) == Some(KnownClass::Bool)) =>
                {
                    let key = c.func.as_ref().into();
                    leaves.push((key, read(key)?));
                    nodes.push(&c.arguments.args[0]);
                }
                ast::Expr::Call(_) | ast::Expr::Subscript(_) | ast::Expr::Attribute(_) => {
                    let ty = read(expr.into())?;
                    // Reuse a binding or projection only if its operands
                    // could already be evaluated. During application we only
                    // have the checked leaves, in the original slot order.
                    let missing = |child: Type<'db>| {
                        child.is_return_trial()
                            || child.is_divergent()
                            || child.is_never()
                            || child.as_union().is_some_and(|u| {
                                u.elements(db)
                                    .iter()
                                    .any(|v| v.is_divergent() || v.is_return_trial())
                            })
                    };
                    if caller.is_none()
                        && ruff_python_ast::helpers::any_over_expr(expr, |node| {
                            !std::ptr::eq(node, expr) && read(node.into()).is_none_or(missing)
                        })
                    {
                        return None;
                    }
                    if ty.calculation_input(db).is_none() && !supported_value(db, ty) {
                        if !ty.truth_operand(db, caller?) {
                            return None;
                        }
                        truth_only = true;
                    }
                    leaves.push((expr.into(), ty));
                }
                _ => return None,
            }
        }
        (boolean || !truth_only).then_some(leaves)
    }

    pub(in crate::types) fn same_site(self, db: &'db dyn Db, other: Self) -> bool {
        self.definition(db) == other.definition(db)
            && self.enclosing(db) == other.enclosing(db)
            && self.expression(db) == other.expression(db)
    }

    pub(in crate::types) fn inputs(self, db: &'db dyn Db) -> impl Iterator<Item = Type<'db>> + 'db {
        self.slots(db).iter().map(|(_, ty)| *ty)
    }

    pub(in crate::types) fn apply(
        self,
        db: &'db dyn Db,
        resolve: impl Fn(Type<'db>) -> Option<Type<'db>>,
    ) -> Option<Type<'db>> {
        let values = self
            .inputs(db)
            .map(|v| {
                if v.calculation_input(db).is_none() {
                    Some(v)
                } else {
                    resolve(v)
                }
            })
            .collect::<Option<Vec<_>>>()?;
        apply_return_expression(db, self, values)
    }
}

/// The tracked read of the original module also invalidates an operation if
/// an edit changes its meaning while leaving the operand indices unchanged.
#[salsa::tracked(returns(copy), cycle_result=|_, _, _, _| None, heap_size=ruff_memory_usage::heap_size)]
fn apply_return_expression<'db>(
    db: &'db dyn Db,
    expression: ReturnExpression<'db>,
    values: Vec<Type<'db>>,
) -> Option<Type<'db>> {
    let definition = expression.definition(db);
    let env = ProgramEnvironment::from_definition(definition);
    let module = ruff_db::parsed::parsed_module(db, definition.python_file(db)).load(db);
    let index = expression.enclosing(db).index();
    if index.as_u32()? as usize >= module.node_count() {
        return None;
    }
    let ast::AnyRootNodeRef::Expr(root) = module.get_by_index(index) else {
        return None;
    };
    let mut builder = TypeInferenceBuilder::for_definition(db, &env, definition, &module);
    builder.context.defuse();
    let parsed;
    let root = if expression.expression(db) == expression.enclosing(db) {
        root
    } else {
        let ast::Expr::StringLiteral(string) = root else {
            return None;
        };
        parsed = crate::types::string_annotation::parse_string_annotation(
            &builder.context,
            builder.inference_flags(),
            string,
        )?;
        builder.deferred_state =
            DeferredExpressionState::InStringAnnotation(expression.enclosing(db));
        parsed.expr()
    };
    let count = values.len();
    let operands: FxHashMap<_, _> = expression
        .slots(db)
        .iter()
        .map(|t| t.0)
        .zip(values)
        .collect();
    let mut result = None;
    ruff_python_ast::helpers::any_over_expr(root, |expr| {
        if NodeKey::from_node(expr) != expression.expression(db) {
            return false;
        }
        let Some(leaves) = ReturnExpression::operands(db, Some(&env), builder.index, expr, |key| {
            operands.get(&key).copied()
        }) else {
            return true;
        };
        if leaves.len() != count
            || leaves.len() != operands.len()
            || !leaves
                .iter()
                .map(|(k, _)| *k)
                .eq(expression.slots(db).iter().map(|t| t.0))
        {
            return true;
        }
        let mut cache = ExpressionCache::default();
        for (key, value) in leaves {
            cache.entries.insert(
                key,
                ExpressionCacheEntries::Operand(ExpressionCacheEntry::Small(value)),
            );
        }
        builder.expression_cache = Some(Rc::new(RefCell::new(cache)));
        let out = builder.infer_expression(expr, TypeContext::default());
        if out.truth_operand(db, &env)
            && operands
                .iter()
                .all(|(k, v)| builder.expressions.get(*k) == Some(v))
        {
            result = Some(out);
        }
        true
    });
    let ctx = builder.context.finish_uncompacted();
    let out = result?;
    if ctx.has_failed_call
        || ctx.has_invalid_type_form
        || (out == Type::Never && !ctx.diagnostics.is_empty())
    {
        return None;
    }
    // A finite computation can have more results than either operand.
    // Widen at the recursive position, never on that cardinality change.
    Some(out)
}
