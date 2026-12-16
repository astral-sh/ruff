use crate::{Program, ProgramEnvironment};
use std::borrow::Cow;
use std::cell::{Cell, LazyCell, RefCell};
use std::collections::hash_map::Entry;

use itertools::Itertools;
use ruff_python_ast as ast;
use rustc_hash::{FxHashMap, FxHashSet};
use smallvec::SmallVec;

use crate::types::callable::walk_callable_type;
use crate::types::class::ClassType;
use crate::types::class_base::ClassBase;
use crate::types::constraints::projection::{ProjectionError, SolutionBudget, SolutionProjection};
use crate::types::constraints::resolution::{SolutionType, resolve_solution};
use crate::types::constraints::{
    CandidateSolutions, CandidateTypeVarSolution, ConstraintFailureEvidence, ConstraintProvenance,
    ConstraintSet, ConstraintSetBuilder, Construction, ConstructionBudget,
    IteratorConstraintsExtension, PathBoundSolution, ReportDiagnostics, Solution, SolutionPaths,
    SolutionViolation, SolutionViolationKind, Solutions, TypeVarSolution,
};
use crate::types::cyclic::{ActiveRecursionDetector, CycleDetector, HasIdentity, TypeIdentity};
use crate::types::infer::original_class_type;
use crate::types::relation::{
    DisjointnessChecker, TypeRelation, TypeRelationChecker, TypeVarEvaluation, try_constraint,
};
use crate::types::signatures::{Parameters, ReturnCallableTypeVarScope};
use crate::types::tuple::{
    TupleSpec, TupleSpecBuilder, TupleType, VariableSegment, walk_tuple_type,
};
use crate::types::type_alias::walk_type_alias_arguments;
use crate::types::typevar::{
    BoundTypeVarIdentity, TypeVarConstraints, TypeVarDomain, TypeVarIdentity, TypeVarInstance,
    TypeVarSet,
};
use crate::types::variance::VarianceInferable;
use crate::types::visitor::{
    TypeCollector, TypeVisitor, any_over_type, any_over_type_expanding_aliases,
    any_over_type_including_alias_arguments, walk_type_with_recursion_guard,
};
use crate::types::{
    ApplyTypeMappingVisitor, BindingContext, BoundTypeVarInstance, CallableType, CallableTypes,
    ClassLiteral, DynamicType, ErrorContext, FindLegacyTypeVarsVisitor, IntersectionType,
    KnownClass, KnownInstanceType, MaterializationKind, RecursiveType, RecursiveTypeNormalizer,
    SelfTypeVarOrigin, SubclassOfInner, Type, TypeAliasType, TypeContext, TypeMapping,
    TypeVarBoundOrConstraints, TypeVarKind, TypeVarVariance, UnionAccumulator, UnionType,
    binding_type, infer_definition_types, inferred_declaration,
};
use crate::{Db, FxIndexMap, FxOrderMap, FxOrderSet};
use ty_python_core::definition::{Definition, DefinitionKind};
use ty_python_core::scope::{FileScopeId, NodeWithScopeKey, NodeWithScopeKind, ScopeId};
use ty_python_core::{SemanticIndex, semantic_index};

/// Returns an iterator of any generic context introduced by the given scope or any enclosing
/// scope.
pub(crate) fn enclosing_generic_contexts<'db>(
    db: &'db dyn Db,
    index: &SemanticIndex<'db>,
    scope: FileScopeId,
) -> impl Iterator<Item = GenericContext<'db>> {
    index
        .ancestor_scopes(scope)
        .filter_map(|(_, ancestor_scope)| GenericContext::of_node(db, ancestor_scope.node(), index))
}

/// Returns the binding contexts introduced by the given scope or any enclosing scope.
pub(crate) fn enclosing_binding_contexts<'db>(
    db: &'db dyn Db,
    index: &SemanticIndex<'db>,
    scope: FileScopeId,
) -> impl Iterator<Item = BindingContext<'db>> {
    index
        .ancestor_scopes(scope)
        .filter_map(|(_, ancestor_scope)| {
            let definition = match ancestor_scope.node() {
                NodeWithScopeKind::Class(node) => index.expect_single_definition(db, node),
                NodeWithScopeKind::Function(node) => index.expect_single_definition(db, node),
                NodeWithScopeKind::TypeAlias(node) => index.expect_single_definition(db, node),
                _ => return None,
            };
            Some(definition.into())
        })
}

/// Binds an unbound typevar.
///
/// When a typevar is first created, we will have a [`TypeVarInstance`] which does not have an
/// associated binding context. When the typevar is used in a generic class or function, we "bind"
/// it, adding the [`Definition`] of the generic class or function as its "binding context".
///
/// When an expression resolves to a typevar, our inferred type will refer to the unbound
/// [`TypeVarInstance`] from when the typevar was first created. This function walks the scopes
/// that enclosing the expression, looking for the innermost binding context that binds the
/// typevar.
///
/// If no enclosing scope has already bound the typevar, we might be in a syntactic position that
/// is about to bind it (indicated by a non-`None` `typevar_binding_context`), in which case we
/// bind the typevar with that new binding context.
pub(crate) fn bind_typevar<'db>(
    db: &'db dyn Db,
    index: &SemanticIndex<'db>,
    containing_scope: FileScopeId,
    typevar_binding_context: Option<Definition<'db>>,
    typevar: TypeVarInstance<'db>,
) -> Option<BoundTypeVarInstance<'db>> {
    find_typevar_binding(
        db,
        index,
        containing_scope,
        typevar,
        ReturnCallableTypeVarScope::Public,
    )
    .or_else(|| {
        typevar_binding_context.map(|typevar_binding_context| {
            typevar.with_binding_context(db, typevar_binding_context)
        })
    })
}

/// Resolves a reference to a type variable that must already be bound.
///
/// Unlike [`bind_typevar`], this function never introduces a binding in the current context. It
/// also uses the lexical form of enclosing function signatures, in which type variables moved to
/// a returned callable's public generic context are still visible within the function body. This
/// lets `P.args` and `P.kwargs` validation establish that an enclosing `ParamSpec` is in scope
/// without changing the binding selected for the current function's signature.
pub(crate) fn resolve_typevar_reference<'db>(
    db: &'db dyn Db,
    index: &SemanticIndex<'db>,
    containing_scope: FileScopeId,
    typevar: TypeVarInstance<'db>,
) -> Option<BoundTypeVarInstance<'db>> {
    find_typevar_binding(
        db,
        index,
        containing_scope,
        typevar,
        ReturnCallableTypeVarScope::Lexical,
    )
}

/// Finds the nearest visible binding under the requested treatment of return-only callable type
/// variables.
///
/// Captured `ParamSpec` bindings are recovered from component annotations because those bindings
/// are deliberately excluded from a nested function's own generic context. A legacy binding owned
/// by a class is hidden after the search crosses a nested class boundary. PEP 695 type parameters
/// remain visible in inner scopes.
fn find_typevar_binding<'db>(
    db: &'db dyn Db,
    index: &SemanticIndex<'db>,
    containing_scope: FileScopeId,
    typevar: TypeVarInstance<'db>,
    return_callable_typevar_scope: ReturnCallableTypeVarScope,
) -> Option<BoundTypeVarInstance<'db>> {
    /// Returns whether a binding remains visible after crossing an inner class boundary.
    ///
    /// Class-owned bindings are hidden by the inner class; function-owned and synthetic bindings
    /// remain visible.
    fn is_visible_across_class_boundary<'db>(
        db: &'db dyn Db,
        bound: BoundTypeVarInstance<'db>,
        crossed_class_scope: bool,
    ) -> bool {
        !crossed_class_scope
            || !bound
                .binding_context(db)
                .definition()
                .is_some_and(|definition| matches!(definition.kind(db), DefinitionKind::Class(_)))
    }

    // In a class-body annotation, `Self` binds to that class. Inside a method, it binds to
    // the outermost method of the nearest enclosing class. To find that method, we look for
    // a (function, class) pair in the scope hierarchy. The caller (`typing_self`) is responsible for
    // ensuring that `containing_scope` starts from the function body scope rather than the scope
    // where the function is defined, so that the function itself appears in the ancestor chain.
    //
    // We also match `FunctionTypeParameters` as a valid inner scope because for generic methods
    // (e.g., `def foo[T](self) -> Self`), the type-params scope sits between the function body
    // and the class body in the ancestor chain.
    if matches!(typevar.kind(db), TypeVarKind::TypingSelf { .. }) {
        if let Some(class_node) = index.scope(containing_scope).node().as_class() {
            let definition = index.expect_single_definition(db, class_node);
            return Some(typevar.with_binding_context(db, definition));
        }

        for ((_, inner), (_, outer)) in index.ancestor_scopes(containing_scope).tuple_windows() {
            if outer.kind().is_class() {
                match inner.node() {
                    NodeWithScopeKind::Function(function)
                    | NodeWithScopeKind::FunctionTypeParameters(function) => {
                        let definition = index.expect_single_definition(db, function);
                        return Some(typevar.with_binding_context(db, definition));
                    }
                    _ => {}
                }
            }
        }
    }
    // Walk ancestor scopes, tracking whether we've crossed a class scope boundary.
    // Legacy class-scoped type variables are not visible from inner class scopes. PEP 695 type
    // parameters have lexical scopes that include nested classes, so they do not use this barrier.
    let is_pep695 = typevar.kind(db).is_pep695();
    let mut crossed_class_scope = false;
    for (ancestor_scope_id, ancestor_scope) in index.ancestor_scopes(containing_scope) {
        let is_class_scope = ancestor_scope.kind().is_class();
        if let NodeWithScopeKind::FunctionTypeParameters(function) = ancestor_scope.node() {
            // PEP 695 type parameters are defined in the function's type-parameter scope.
            // Check that directly instead of reconstructing the function's signature.
            if typevar
                .definition(db)
                .is_some_and(|definition| definition.file_scope(db) == ancestor_scope_id)
            {
                let definition = index.expect_single_definition(db, function);
                return Some(typevar.with_binding_context(db, definition));
            }
            continue;
        }
        if typevar.is_paramspec(db)
            && let NodeWithScopeKind::Function(function) = ancestor_scope.node()
        {
            let definition = index.expect_single_definition(db, function);
            if let Some(function_ty) =
                infer_definition_types(db, definition).function_type(definition)
            {
                let signature = function_ty
                    .last_definition_raw_signature(db, ReturnCallableTypeVarScope::Lexical);
                if let Some(bound) = signature.paramspec_component_binding(db, typevar)
                    && bound.binding_context(db).definition() != Some(definition)
                    && is_visible_across_class_boundary(db, bound, crossed_class_scope)
                {
                    return Some(bound);
                }
            }
        }
        let generic_context = match return_callable_typevar_scope {
            ReturnCallableTypeVarScope::Lexical => {
                GenericContext::lexical_of_node(db, ancestor_scope.node(), index)
            }
            ReturnCallableTypeVarScope::Public => {
                GenericContext::of_node(db, ancestor_scope.node(), index)
            }
        };
        // If we've already crossed a class boundary, skip class-scoped generic contexts.
        // This prevents inner classes from accessing legacy type variables bound by outer classes.
        // An enclosing function's context can also retain a type variable originally bound by its
        // enclosing class, so check the binding context as well as the ancestor node.
        if (!is_class_scope || !crossed_class_scope)
            && let Some(generic_context) = generic_context
            && let Some(bound) = generic_context.binds_typevar(db, typevar)
            && is_visible_across_class_boundary(db, bound, crossed_class_scope)
        {
            return Some(bound);
        }
        if is_class_scope && !is_pep695 {
            crossed_class_scope = true;
        }
    }
    None
}

/// Create a `typing.Self` type variable for a given class.
pub(crate) fn typing_self<'db>(
    db: &'db dyn Db,
    scope_id: ScopeId<'db>,
    typevar_binding_context: Option<Definition<'db>>,
    class: ClassLiteral<'db>,
) -> Option<BoundTypeVarInstance<'db>> {
    let env = ProgramEnvironment::from_scope(scope_id);
    let index = semantic_index(db, scope_id.program_file(db));

    let identity = TypeVarIdentity::new(
        db,
        ast::name::Name::new_static("Self"),
        // `Self` has a different upper bound dependent on the containing class,
        // so pointing to the definition of the symbol `typing.Self` itself is
        // not useful here. We could point to the class definition, but the full
        // range of the class definition is much larger than the full range of a
        // TypeVar would usually be, which leads to bugs like
        // https://github.com/astral-sh/ty/issues/2514. So we just pass `None`
        // for the definition field here.
        None,
        TypeVarKind::TypingSelf {
            origin: SelfTypeVarOrigin::Class(class),
        },
    );
    let bounds = TypeVarBoundOrConstraints::UpperBound(Type::instance(
        db,
        &env,
        class.identity_specialization(db),
    ));
    let typevar = TypeVarInstance::new(
        db,
        identity,
        Some(bounds.into()),
        // According to the [spec], we can consider `Self`
        // equivalent to an invariant type variable
        // [spec]: https://typing.python.org/en/latest/spec/generics.html#self
        Some(TypeVarVariance::Invariant),
        None,
    );

    // The `bind_typevar` Self loop walks ancestor scopes looking for a (function, class) pair.
    // For this to work correctly, the walk must start from the function's own body scope, not the
    // scope where the function is defined (e.g., the class body), so that the function itself
    // appears in the ancestor chain. When `typevar_binding_context` is a function definition, we
    // use the function's body scope; otherwise we fall back to the passed-in scope.
    //
    // For example, given:
    //
    // ```python
    // class Outer:
    //     def method(self) -> None:
    //         class Inner:
    //             def get(self) -> Self: ...
    // ```
    //
    // Starting from `get`'s body scope, the ancestor chain is:
    //
    //   get body -> Inner class body -> method body -> Outer class body -> module
    //
    // The first (function, class) pair found is (get, Inner) -- correct.
    //
    // If we instead started from the scope where `get` is defined (i.e., the Inner class body),
    // the chain would be:
    //
    //   Inner class body -> method body -> Outer class body -> module
    //
    // and the first match would be (method, Outer) -- wrong.
    let containing_scope = typevar_binding_context
        .and_then(|def| {
            let DefinitionKind::Function(func_ref) = def.kind(db) else {
                return None;
            };
            Some(index.node_scope_by_key(NodeWithScopeKey::Function(func_ref.node_key())))
        })
        .unwrap_or_else(|| scope_id.file_scope_id(db));

    bind_typevar(
        db,
        index,
        containing_scope,
        typevar_binding_context,
        typevar,
    )
}

/// A list of formal type variables for a generic function, class, type alias, or fresh callable
/// occurrence.
///
/// Variables are keyed by bound occurrence identity, so freshened copies of the same source-level
/// generic context can coexist without collapsing into each other.
///
/// A generic context always contains at least one type variable. Use `Option<GenericContext>`
/// to represent a context that may be absent or empty.
#[salsa::interned(debug, constructor=new_internal, heap_size=ruff_memory_usage::heap_size)]
pub struct GenericContext<'db> {
    #[returns(copy)]
    pub(crate) program: Program<'db>,

    #[returns(ref)]
    variables_inner: FxOrderMap<BoundTypeVarIdentity<'db>, GenericParameter<'db>>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, get_size2::GetSize, salsa::SalsaValue)]
pub struct GenericParameter<'db> {
    variable: BoundTypeVarInstance<'db>,
    explicit_variance: Option<TypeVarVariance>,
}

pub(super) fn walk_generic_context<'db, V: TypeVisitor<'db> + ?Sized>(
    db: &'db dyn Db,
    context: GenericContext<'db>,
    visitor: &V,
) {
    for bound_typevar in context.variables(db) {
        visitor.visit_bound_type_var_type(db, bound_typevar);
    }
}

// The Salsa heap is tracked separately.
impl get_size2::GetSize for GenericContext<'_> {}

#[salsa::tracked]
impl<'db> GenericContext<'db> {
    /// Creates a generic context from a list of PEP-695 type parameters.
    pub(crate) fn from_type_params(
        db: &'db dyn Db,
        index: &SemanticIndex<'db>,
        binding_context: Definition<'db>,
        type_params_node: &ast::TypeParams,
    ) -> Option<Self> {
        let variables = type_params_node.iter().filter_map(|type_param| {
            Self::variable_from_type_param(db, index, binding_context, type_param)
        });

        Self::try_from_typevar_instances_in_program(db, binding_context.program(db), variables)
    }

    pub(crate) fn of_node(
        db: &'db dyn Db,
        node: &NodeWithScopeKind,
        index: &SemanticIndex<'db>,
    ) -> Option<Self> {
        match node {
            NodeWithScopeKind::Class(class) => {
                let definition = index.expect_single_definition(db, class);
                original_class_type(db, definition)?.generic_context(db)
            }
            NodeWithScopeKind::Function(function) => {
                let definition = index.expect_single_definition(db, function);
                infer_definition_types(db, definition)
                    .function_type(definition)?
                    .last_definition_signature(db)
                    .generic_context
            }
            NodeWithScopeKind::TypeAlias(type_alias) => {
                let definition = index.expect_single_definition(db, type_alias);
                binding_type(db, definition)
                    .as_type_alias()?
                    .as_pep_695_type_alias()?
                    .generic_context(db)
            }
            _ => None,
        }
    }

    /// Returns the generic context visible while checking the scope introduced by `node`.
    ///
    /// For functions, this retains type variables that are moved to a returned callable in the
    /// externally visible signature. Other scope kinds have identical lexical and public contexts.
    fn lexical_of_node(
        db: &'db dyn Db,
        node: &NodeWithScopeKind,
        index: &SemanticIndex<'db>,
    ) -> Option<Self> {
        if let NodeWithScopeKind::Function(function) = node {
            let definition = index.expect_single_definition(db, function);
            infer_definition_types(db, definition)
                .function_type(definition)?
                .last_definition_raw_signature(db, ReturnCallableTypeVarScope::Lexical)
                .generic_context
        } else {
            Self::of_node(db, node, index)
        }
    }

    /// Creates a generic context from a nonempty list of `BoundTypeVarInstance`s.
    ///
    /// # Panics
    ///
    /// Panics if `type_params` is empty. Use [`Self::try_from_typevar_instances`] to return `None`
    /// instead of panicking on empty input.
    pub(crate) fn from_typevar_instances(
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        type_params: impl IntoIterator<Item = BoundTypeVarInstance<'db>>,
    ) -> Self {
        Self::from_typevar_instances_in_program(db, env.program(db), type_params)
    }

    /// Creates a generic context, returning `None` if there are no type variables.
    pub(crate) fn try_from_typevar_instances(
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        type_params: impl IntoIterator<Item = BoundTypeVarInstance<'db>>,
    ) -> Option<Self> {
        Self::try_from_typevar_instances_in_program(db, env.program(db), type_params)
    }

    fn try_from_typevar_instances_in_program(
        db: &'db dyn Db,
        program: Program<'db>,
        type_params: impl IntoIterator<Item = BoundTypeVarInstance<'db>>,
    ) -> Option<Self> {
        let mut type_params = type_params.into_iter().peekable();
        type_params.peek()?;
        Some(Self::from_typevar_instances_in_program(
            db,
            program,
            type_params,
        ))
    }

    fn from_typevar_instances_in_program(
        db: &'db dyn Db,
        program: Program<'db>,
        type_params: impl IntoIterator<Item = BoundTypeVarInstance<'db>>,
    ) -> Self {
        let mut variables = type_params
            .into_iter()
            .map(|variable| {
                let parameter = GenericParameter {
                    variable,
                    explicit_variance: variable.typevar(db).explicit_variance(db),
                };
                (variable.identity(db), parameter)
            })
            .collect::<FxOrderMap<_, _>>();
        assert!(!variables.is_empty(), "a generic context must be nonempty");
        variables.shrink_to_fit();
        Self::new_internal(db, program, variables)
    }

    /// Merge this generic context with another, returning a new generic context that
    /// contains type variables from both contexts.
    pub(crate) fn merge(self, db: &'db dyn Db, other: Self) -> Self {
        let program = self.program(db);
        debug_assert_eq!(program, other.program(db));
        Self::from_typevar_instances_in_program(
            db,
            program,
            self.variables(db).chain(other.variables(db)),
        )
    }

    pub(crate) fn merge_optional(
        db: &'db dyn Db,
        left: Option<Self>,
        right: Option<Self>,
    ) -> Option<Self> {
        match (left, right) {
            (None, None) => None,
            (Some(one), None) | (None, Some(one)) => Some(one),
            (Some(left), Some(right)) => Some(left.merge(db, right)),
        }
    }

    pub(crate) fn remove_self(
        self,
        db: &'db dyn Db,
        binding_context: Option<BindingContext<'db>>,
    ) -> Option<Self> {
        #[salsa::tracked(returns(copy), heap_size=ruff_memory_usage::heap_size)]
        fn remove_self_inner<'db>(
            db: &'db dyn Db,
            generic_context: GenericContext<'db>,
            binding_context: Option<BindingContext<'db>>,
        ) -> Option<GenericContext<'db>> {
            GenericContext::try_from_typevar_instances_in_program(
                db,
                generic_context.program(db),
                generic_context.variables(db).filter(|bound_typevar| {
                    !(bound_typevar.typevar(db).is_self(db)
                        && binding_context.is_none_or(|binding_context| {
                            bound_typevar.binding_context(db) == binding_context
                        }))
                }),
            )
        }

        remove_self_inner(db, self, binding_context)
    }

    /// Returns the typevars directly bound by this generic context.
    ///
    /// Argument inference reuses this set for each parameter of each candidate overload.
    #[salsa::tracked(returns(copy), heap_size=ruff_memory_usage::heap_size)]
    pub(crate) fn inferable_typevars(self, db: &'db dyn Db) -> TypeVarSet<'db> {
        TypeVarSet::from_typevars(db, self.variables(db))
    }

    /// Returns whether omitting this argument preserves inference and diagnostic recovery.
    ///
    /// Structural inference can extract bounds from a matching union member or replace
    /// a literal with its fallback instance. Even when inference has nothing to do,
    /// recovery still needs the original pair if it can fail or constrain a variable.
    pub(super) fn is_unconstrained_argument(
        self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        formal: Type<'db>,
        actual: Type<'db>,
    ) -> bool {
        if formal == actual {
            return true;
        }

        match inference_step(db, env, self, formal, actual) {
            InferenceStep::Structural(..) => false,
            InferenceStep::Skip | InferenceStep::Relate => actual
                .inference_relation(
                    db,
                    env,
                    formal,
                    self.inferable_typevars(db),
                    ConstraintProvenance::INFERRED,
                )
                .is_some_and(|relation| {
                    relation.query(|_, when| when.is_trivially_always_satisfied())
                }),
        }
    }

    pub(crate) fn variables(
        self,
        db: &'db dyn Db,
    ) -> impl ExactSizeIterator<Item = BoundTypeVarInstance<'db>> + Clone {
        self.variables_inner(db)
            .values()
            .map(|parameter| parameter.variable)
    }

    pub(super) fn variable_index(
        self,
        db: &'db dyn Db,
        typevar: BoundTypeVarIdentity<'db>,
    ) -> Option<usize> {
        self.variables_inner(db).get_index_of(&typevar)
    }

    pub(crate) fn contains(
        self,
        db: &'db dyn Db,
        bound_typevar: BoundTypeVarIdentity<'db>,
    ) -> bool {
        self.variables_inner(db)
            .contains_key(&bound_typevar.binder())
    }
    /// Returns `true` if this generic context contains exactly one `ParamSpec` and no other type
    /// variables.
    ///
    /// For example:
    /// ```py
    /// class Foo[**P]: ...  # true
    /// class Bar[T, **P]: ...  # false
    /// class Baz[T]: ...  # false
    /// ```
    pub(crate) fn exactly_one_paramspec(self, db: &'db dyn Db) -> bool {
        self.variables(db)
            .exactly_one()
            .is_ok_and(|bound_typevar| bound_typevar.is_paramspec(db))
    }

    fn variable_from_type_param(
        db: &'db dyn Db,
        index: &SemanticIndex<'db>,
        binding_context: Definition<'db>,
        type_param_node: &ast::TypeParam,
    ) -> Option<BoundTypeVarInstance<'db>> {
        let definition = match type_param_node {
            ast::TypeParam::TypeVar(node) => index.expect_single_definition(db, node),
            ast::TypeParam::ParamSpec(node) => index.expect_single_definition(db, node),
            ast::TypeParam::TypeVarTuple(node) => index.expect_single_definition(db, node),
        };
        let declared = inferred_declaration(db, definition).declared()?;
        let Type::KnownInstance(KnownInstanceType::TypeVar(typevar)) = declared.inner_type()?
        else {
            return None;
        };
        Some(typevar.with_binding_context(db, binding_context))
    }

    /// Creates a generic context from the legacy `TypeVar`s that appear in a function parameter
    /// list.
    pub(crate) fn from_function_params(
        db: &'db dyn Db,
        definition: Definition<'db>,
        parameters: &Parameters<'db>,
        return_type: Type<'db>,
    ) -> Option<Self> {
        let env = ProgramEnvironment::from_definition(definition);
        // Find all of the legacy typevars mentioned in the function signature.
        let mut variables = FxOrderSet::default();
        for param in parameters {
            param
                .annotated_type()
                .find_legacy_typevars(db, &env, Some(definition), &mut variables);
            if let Some(ty) = param.eager_default_type() {
                ty.find_legacy_typevars(db, &env, Some(definition), &mut variables);
            }
        }
        return_type.find_legacy_typevars(db, &env, Some(definition), &mut variables);

        if variables.is_empty() {
            return None;
        }
        Some(Self::from_typevar_instances(db, &env, variables))
    }

    pub(crate) fn merge_pep695_and_legacy(
        db: &'db dyn Db,
        pep695_generic_context: Option<Self>,
        legacy_generic_context: Option<Self>,
    ) -> Option<Self> {
        match (legacy_generic_context, pep695_generic_context) {
            (Some(legacy_ctx), Some(env)) => {
                if legacy_ctx
                    .variables(db)
                    .exactly_one()
                    .is_ok_and(|bound_typevar| bound_typevar.typevar(db).is_self(db))
                {
                    Some(legacy_ctx.merge(db, env))
                } else {
                    // Invalid mixes retained in the inferred signature are reported during
                    // post-inference validation.
                    Some(env)
                }
            }
            (left, right) => left.or(right),
        }
    }

    /// Creates a generic context from the legacy `TypeVar`s that appear in class's base class
    /// list.
    pub(crate) fn from_base_classes(
        db: &'db dyn Db,
        definition: Definition<'db>,
        bases: impl Iterator<Item = Type<'db>>,
    ) -> Option<Self> {
        let env = ProgramEnvironment::from_definition(definition);
        let mut variables = FxOrderSet::default();
        for base in bases {
            base.find_legacy_typevars(db, &env, Some(definition), &mut variables);
        }
        if variables.is_empty() {
            return None;
        }
        Some(Self::from_typevar_instances(db, &env, variables))
    }

    pub(crate) fn remove_callable_only_typevars(
        db: &'db dyn Db,
        generic_context: Option<Self>,
        parameters: &Parameters<'db>,
        return_type: Type<'db>,
        function_definition: Definition<'db>,
    ) -> (Option<Self>, Type<'db>) {
        #[derive(Default)]
        struct TypeVarLocations<'db> {
            /// The set of typevars that appear somewhere other than in a `Callable` in the return
            /// type.
            found_outside_callable_return: FxHashSet<BoundTypeVarInstance<'db>>,
            /// A map containing all of the `Callable`s in the return type, along with the typevars
            /// that appear in each. (Note that at this point, we have not yet determined if those
            /// typevars _only_ appear there.)
            found_inside_callable_return:
                FxHashMap<CallableType<'db>, FxOrderSet<BoundTypeVarInstance<'db>>>,
        }

        impl<'db> TypeVarLocations<'db> {
            /// Returns a set of all of the typevars that _only_ appear in a `Callable` in the
            /// return type, along with a "replacement map" for those `Callable`s. (The key of the
            /// map will be a `Callable` as it originally appears in the return type — i.e., with
            /// no generic context. The corresponding value will be the updated `Callable` with a
            /// generic context.)
            fn finalize(
                self,
                db: &'db dyn Db,
                function_definition: Definition<'db>,
            ) -> (
                FxHashSet<BoundTypeVarInstance<'db>>,
                FxHashMap<CallableType<'db>, CallableType<'db>>,
            ) {
                let env = ProgramEnvironment::from_definition(function_definition);
                let mut found_only_inside_callable_return = FxHashSet::default();
                let replacements = self
                    .found_inside_callable_return
                    .into_iter()
                    .filter_map(|(callable, mut bound_typevars)| {
                        // Only keep typevars that appear _only_ in this callable and are
                        // actually bound by this function. If we renamed typevars bound by an
                        // enclosing generic context (e.g., class typevars in a method), we'd
                        // disconnect them from class specialization.
                        bound_typevars.retain(|bound_typevar| {
                            !self.found_outside_callable_return.contains(bound_typevar)
                                && bound_typevar.binding_context(db).definition()
                                    == Some(function_definition)
                        });
                        if bound_typevars.is_empty() {
                            return None;
                        }

                        // We're going to use this later to trim the function's generic context. So
                        // it's important that we do this first, so that we're tracking the
                        // original, not-yet-renamed typevars.
                        found_only_inside_callable_return.extend(bound_typevars.iter().copied());

                        // Then create a new typevar, with a 'return suffix, for each of the
                        // typevars that only appear in this callable, and update the callable's
                        // signature (and generic context) to use those new typevars.
                        let typevar_replacements: FxIndexMap<_, _> = bound_typevars
                            .iter()
                            .map(|bound_typevar| {
                                (*bound_typevar, bound_typevar.with_name_suffix(db, "return"))
                            })
                            .collect();
                        let apply = ApplySpecialization::ReturnCallables(&typevar_replacements);
                        let signatures = callable.signatures(db).apply_type_mapping_impl(
                            db,
                            &TypeMapping::ApplySpecialization(apply),
                            TypeContext::default(),
                            &ApplyTypeMappingVisitor::new(&env),
                        );
                        let generic_context = GenericContext::from_typevar_instances(
                            db,
                            &env,
                            typevar_replacements.values().copied(),
                        );
                        let signatures =
                            signatures.with_inherited_generic_context(db, generic_context);
                        let replacement = callable.with_signatures(db, signatures);

                        Some((callable, replacement))
                    })
                    .collect();

                (found_only_inside_callable_return, replacements)
            }
        }

        /// A visitor that walks through the parameter and return type annotations, recording
        /// whether each typevar appears inside and/or outside of a return type `Callable`.
        struct FindTypeVarLocations<'a, 'db> {
            env: &'a ProgramEnvironment<'db>,
            locations: RefCell<TypeVarLocations<'db>>,
            recursion_guard: TypeCollector<'db>,
            active_aliases: ActiveRecursionDetector<TypeIdentity<'db>>,
            in_return_type: bool,
            in_callable_type: Cell<Option<CallableType<'db>>>,
        }

        impl<'db> TypeVisitor<'db> for FindTypeVarLocations<'_, 'db> {
            fn program_environment(&self) -> &ProgramEnvironment<'db> {
                self.env
            }

            fn should_visit_lazy_type_attributes(&self) -> bool {
                false
            }

            fn visit_bound_type_var_type(
                &self,
                db: &'db dyn Db,
                bound_typevar: BoundTypeVarInstance<'db>,
            ) {
                let bound_typevar = if bound_typevar.is_paramspec(db) {
                    bound_typevar.without_paramspec_attr(db)
                } else {
                    bound_typevar
                };

                let mut locations = self.locations.borrow_mut();
                if self.in_return_type
                    && let Some(callable) = self.in_callable_type.get()
                {
                    locations
                        .found_inside_callable_return
                        .entry(callable)
                        .or_default()
                        .insert(bound_typevar);
                } else {
                    locations
                        .found_outside_callable_return
                        .insert(bound_typevar);
                }
            }

            fn visit_callable_type(&self, db: &'db dyn Db, callable: CallableType<'db>) {
                // Note: We only consider the outermost Callables in the return type.
                if self.in_return_type && self.in_callable_type.get().is_none() {
                    self.in_callable_type.set(Some(callable));
                    walk_callable_type(db, callable, self);
                    self.in_callable_type.set(None);
                } else {
                    walk_callable_type(db, callable, self);
                }
            }

            fn visit_type_alias_object(&self, db: &'db dyn Db, alias: TypeAliasType<'db>) {
                walk_type_alias_arguments(db, alias, self);
            }

            fn visit_type_alias_type(&self, db: &'db dyn Db, type_alias: TypeAliasType<'db>) {
                // The default implementation would do this for us if we returned `true` from
                // `should_visit_lazy_type_attributes`. However, this is the _only_ lazy type
                // attribute that we want to recurse into, so we do it by hand.
                self.active_aliases.visit(
                    &Type::TypeAlias(type_alias).to_type_identity(db),
                    || (),
                    || self.visit_type(db, type_alias.value_type(db)),
                );
            }

            fn visit_recursive_type(&self, db: &'db dyn Db, recursive: RecursiveType<'db>) {
                self.active_aliases.visit(
                    &Type::Recursive(recursive).to_type_identity(db),
                    || (),
                    || self.visit_type(db, recursive.unfold(db, self.env).into_type()),
                );
            }

            fn visit_type(&self, db: &'db dyn Db, ty: Type<'db>) {
                walk_type_with_recursion_guard(db, ty, self, &self.recursion_guard);
            }
        }

        // If the function in question is not generic, then there are no typevars, and we don't
        // have to worry about which ones appear in return type Callables.
        let Some(generic_context) = generic_context else {
            return (None, return_type);
        };
        let env = ProgramEnvironment::from_definition(function_definition);

        // Find whether each typevar appears inside and/or outside a return type Callable.
        let mut find_typevar_locations = FindTypeVarLocations {
            env: &env,
            locations: RefCell::default(),
            recursion_guard: TypeCollector::default(),
            active_aliases: ActiveRecursionDetector::default(),
            in_return_type: false,
            in_callable_type: Cell::default(),
        };
        for param in parameters {
            find_typevar_locations.visit_type(db, param.annotated_type());
        }
        find_typevar_locations.in_return_type = true;
        find_typevar_locations.visit_type(db, return_type);

        // Then update those return type Callables to be generic, with their generic context
        // containing the typevars that don't appear outside any return type Callable.
        let (found_only_inside_callable_return, replacements) = find_typevar_locations
            .locations
            .into_inner()
            .finalize(db, function_definition);
        let type_mapping = TypeMapping::RescopeReturnCallables(&replacements);
        let return_type =
            return_type.apply_type_mapping(db, &env, &type_mapping, TypeContext::default());

        // And lastly remove those typevars from the function's generic context.
        let kept_typevars = generic_context
            .variables(db)
            .filter(|bound_typevar| !found_only_inside_callable_return.contains(bound_typevar));
        let generic_context = GenericContext::try_from_typevar_instances(db, &env, kept_typevars);

        (generic_context, return_type)
    }

    pub(crate) fn len(self, db: &'db dyn Db) -> usize {
        self.variables_inner(db).len()
    }

    pub(crate) fn default_specialization(
        self,
        db: &'db dyn Db,
        known_class: Option<KnownClass>,
    ) -> Specialization<'db> {
        let partial = self.specialize_partial(db, std::iter::repeat_n(None, self.len(db)));
        if known_class == Some(KnownClass::Tuple) {
            let env = ProgramEnvironment::from_program(self.program(db));
            Specialization::new(
                db,
                self,
                partial.types(db),
                None,
                Some(TupleType::homogeneous(db, &env, Type::unknown())),
            )
        } else {
            partial
        }
    }

    /// Returns a specialization of this generic context where each typevar is mapped to itself.
    pub(crate) fn identity_specialization(self, db: &'db dyn Db) -> Specialization<'db> {
        let types: Vec<Type> = self.variables(db).map(Type::TypeVar).collect();
        self.specialize(db, types)
    }

    /// Returns a specialization of this generic context where each typevar is mapped to the same type.
    pub(crate) fn repeat_specialization(
        self,
        db: &'db dyn Db,
        ty: Type<'db>,
    ) -> Specialization<'db> {
        let types: Vec<Type> = self.variables(db).map(|_| ty).collect();
        self.specialize(db, types)
    }

    /// Specializes every type parameter to its unknown form.
    ///
    /// The built-in `tuple` also needs an explicit variable-length tuple shape so that
    /// materialization can preserve its element type.
    pub(crate) fn unknown_specialization(
        self,
        db: &'db dyn Db,
        known_class: Option<KnownClass>,
    ) -> Specialization<'db> {
        let env = ProgramEnvironment::from_program(self.program(db));
        Specialization::new(
            db,
            self,
            self.variables(db)
                .map(|typevar| typevar.unknown_value(db, &env))
                .collect::<Box<[_]>>(),
            None,
            (known_class == Some(KnownClass::Tuple))
                .then(|| TupleType::homogeneous(db, &env, Type::unknown())),
        )
    }

    pub(crate) fn is_subset_of(self, db: &'db dyn Db, other: GenericContext<'db>) -> bool {
        let other_variables = other.variables_inner(db);
        self.variables(db)
            .all(|bound_typevar| other_variables.contains_key(&bound_typevar.identity(db)))
    }

    pub(crate) fn binds_named_typevar(
        self,
        db: &'db dyn Db,
        name: &'db ast::name::Name,
    ) -> Option<BoundTypeVarInstance<'db>> {
        self.variables(db)
            .find(|self_bound_typevar| self_bound_typevar.typevar(db).name(db) == name)
    }

    pub(crate) fn binds_typevar(
        self,
        db: &'db dyn Db,
        typevar: TypeVarInstance<'db>,
    ) -> Option<BoundTypeVarInstance<'db>> {
        self.variables(db).find(|self_bound_typevar| {
            self_bound_typevar.typevar(db).identity(db) == typevar.identity(db)
        })
    }

    /// Creates a specialization of this generic context. Panics if the length of `types` does not
    /// match the number of typevars in the generic context.
    ///
    /// You must provide a specific type for each typevar; no defaults are used. (Use
    /// [`specialize_partial`](Self::specialize_partial) if you might not have types for every
    /// typevar.)
    ///
    /// The types you provide should not mention any of the typevars in this generic context;
    /// otherwise, you will be left with a partial specialization. (Use
    /// [`specialize_recursive`](Self::specialize_recursive) if your types might mention typevars
    /// in this generic context.)
    pub(crate) fn specialize<'t, T>(self, db: &'db dyn Db, types: T) -> Specialization<'db>
    where
        T: Into<Cow<'t, [Type<'db>]>>,
        'db: 't,
    {
        let types = types.into();

        assert_eq!(self.len(db), types.len());
        Specialization::new(db, self, types, None, None)
    }

    /// Creates a specialization of this generic context. Panics if the length of `types` does not
    /// match the number of typevars in the generic context.
    ///
    /// If any provided type is `None`, we will use the corresponding typevar's default type. You
    /// are allowed to provide types that mention the typevars in this generic context.
    pub(crate) fn specialize_recursive<I>(self, db: &'db dyn Db, types: I) -> Specialization<'db>
    where
        I: IntoIterator<Item = Option<Type<'db>>>,
        I::IntoIter: ExactSizeIterator,
    {
        let mut types = self.fill_in_defaults(db, types);
        let env = ProgramEnvironment::from_program(self.program(db));
        let substitute = |ty: Type<'db>, var, replacement| {
            ty.substitute_one_typevar(db, &env, var, replacement, AliasPolicy::Preserve)
        };

        // A bare T = T preserves an unresolved variable. Elsewhere in its own binding, T
        // contributes the bottom of its domain. Do this before substituting peers, since
        // applying a ParamSpec can rebuild the callable that contains it.
        let mut pending = Vec::new();
        for (i, (var, ty)) in self.variables(db).zip(&mut types).enumerate() {
            if *ty == Type::TypeVar(var) {
                continue;
            }
            *ty = substitute(*ty, var, var.domain(db).bottom(db));
            pending.push((i, var));
        }

        // Independent bindings, including types from the caller, are already stable under
        // substitution. Checking them together avoids visiting every pair of bindings.
        let specialization = self.specialize(db, types.as_ref());
        if types
            .iter()
            .all(|ty| ty.apply_specialization(db, specialization) == *ty)
        {
            return specialization;
        }

        // Eliminate one variable from the other bindings at a time. Repeatedly substituting
        // all of them at once can keep reintroducing the same union members in a different order.
        let mut alias_cycles = Vec::new();
        while let Some(&(_, first)) = pending.first() {
            // With B = B & C and C = B, eliminating C leaves B free. Picking the
            // fixed point Never for B first would discard that solution. Try bindings
            // without self-references before choosing a fixed point for a cycle.
            let mut fixed_point = None;
            let independent = pending.iter().enumerate().find_map(|(slot, &(i, var))| {
                let binding = types[i];
                if binding == Type::TypeVar(var) {
                    return Some((slot, binding));
                }
                let candidate = substitute(binding, var, var.domain(db).bottom(db));
                if candidate == binding {
                    return Some((slot, binding));
                }
                if fixed_point.is_none()
                    && candidate.is_equivalent_to(db, &env, substitute(binding, var, candidate))
                {
                    fixed_point = Some((slot, candidate));
                }
                None
            });
            let (slot, solution) = independent
                .or(fixed_point)
                .unwrap_or_else(|| (0, first.unknown_value(db, &env)));
            let (i, var) = pending.remove(slot);
            types[i] = solution;
            if solution == Type::TypeVar(var) {
                alias_cycles.push(var);
                continue;
            }
            for (j, ty) in types.iter_mut().enumerate() {
                if j != i {
                    *ty = substitute(*ty, var, solution);
                }
            }
        }
        // An indirect alias can acquire this binding on the last substitution. Choose
        // a representative after all such aliases, and their declared bounds, are known.
        for var in alias_cycles {
            let representative = self.alias_cycle_representative(db, &env, var, &types);
            if representative != var {
                for ty in &mut types {
                    *ty = substitute(*ty, var, Type::TypeVar(representative));
                }
            }
        }
        Specialization::new(db, self, types, None, None)
    }

    /// Substitution can leave several variables bound to one another: for `T = S, S = T`,
    /// both slots end up containing whichever variable was eliminated last. If `S: int`
    /// and `T` is unbounded, only `S` preserves what we know about both slots.
    fn alias_cycle_representative(
        self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        last: BoundTypeVarInstance<'db>,
        types: &[Type<'db>],
    ) -> BoundTypeVarInstance<'db> {
        let aliases = || {
            self.variables(db)
                .zip(types)
                .filter_map(|(var, ty)| (*ty == Type::TypeVar(last)).then_some(var))
        };
        std::iter::once(last)
            .chain(aliases())
            .find(|&candidate| {
                aliases().all(|alias| candidate.can_specialize_typevar(db, env, alias))
            })
            .unwrap_or(last)
    }

    /// Creates a specialization of this generic context for the `tuple` class.
    pub(crate) fn specialize_tuple(
        self,
        db: &'db dyn Db,
        element_type: Type<'db>,
        tuple: TupleType<'db>,
    ) -> Specialization<'db> {
        Specialization::new(db, self, [element_type].as_slice(), None, Some(tuple))
    }

    fn fill_in_defaults<I>(self, db: &'db dyn Db, types: I) -> Box<[Type<'db>]>
    where
        I: IntoIterator<Item = Option<Type<'db>>>,
        I::IntoIter: ExactSizeIterator,
    {
        let env = ProgramEnvironment::from_program(self.program(db));
        let types = types.into_iter();
        let variables = self.variables(db);
        assert_eq!(self.len(db), types.len());

        // Typevars can have other typevars as their default values, e.g.
        //
        // ```py
        // class C[T, U = T]: ...
        // ```
        //
        // If there is a mapping for `T`, we want to map `U` to that type, not to `T`.
        // Fill each argument in order so defaults can use the preceding arguments.
        let mut expanded = Vec::with_capacity(types.len());
        for (ty, typevar) in types.zip(variables) {
            let ty = if let Some(ty) = ty {
                ty
            } else if let Some(default) = typevar.default_type(db) {
                // Typevars are only allowed to refer to earlier typevars in their defaults.
                // This is statically enforced for PEP 695 contexts, and explicitly required
                // for legacy contexts.
                let specialization = ApplySpecialization::Partial {
                    generic_context: self,
                    types: &expanded,
                };
                default.apply_type_mapping(
                    db,
                    &env,
                    &TypeMapping::ApplySpecialization(specialization),
                    TypeContext::default(),
                )
            } else {
                typevar.unknown_value(db, &env)
            };
            expanded.push(ty);
        }

        expanded.into_boxed_slice()
    }

    /// Creates a specialization of this generic context. Panics if the length of `types` does not
    /// match the number of typevars in the generic context. If any provided type is `None`, we
    /// will use the corresponding typevar's default type.
    pub(crate) fn specialize_partial<I>(self, db: &'db dyn Db, types: I) -> Specialization<'db>
    where
        I: IntoIterator<Item = Option<Type<'db>>>,
        I::IntoIter: ExactSizeIterator,
    {
        Specialization::new(db, self, self.fill_in_defaults(db, types), None, None)
    }
}

/// An assignment of a specific type to each type variable in a generic scope.
///
/// TODO: Handle nested specializations better, with actual parent links to the specialization of
/// the lexically containing context.
#[salsa::interned(debug, constructor=new_internal, heap_size=ruff_memory_usage::heap_size)]
pub struct Specialization<'db> {
    #[returns(ref)]
    fields: SpecializationFields<'db>,
}

/// Store the fields together so mapping nested arguments only needs one Salsa lookup
/// per specialization. The interner owns the arguments, but a lookup can borrow them.
#[derive(Clone, Debug, PartialEq, Eq, Hash, get_size2::GetSize, salsa::SalsaValue)]
pub struct SpecializationFields<'db, T = Box<[Type<'db>]>> {
    generic_context: GenericContext<'db>,
    types: T,
    /// The materialization kind of the specialization. For example, given an invariant
    /// generic type `A`, `Top[A[Any]]` is a supertype of all materializations of `A[Any]`,
    /// and is represented here with `Some(MaterializationKind::Top)`. Similarly,
    /// `Bottom[A[Any]]` is a subtype of all materializations of `A[Any]`, and is represented
    /// with `Some(MaterializationKind::Bottom)`.
    /// The `materialization_kind` field may be non-`None` only if the specialization contains
    /// dynamic types in invariant positions or positions with constrained type variables.
    materialization_kind: Option<MaterializationKind>,

    /// For specializations of `tuple`, we also store more detailed information about the tuple's
    /// elements, above what the class's (single) typevar can represent.
    tuple_inner: Option<TupleType<'db>>,
}

/// Use the same fields and hash for lookups as for stored specializations.
/// The wrapper keeps our lookup implementation disjoint from Salsa's blanket
/// implementation of `Lookup<T> for T` when the caller already owns a boxed slice.
#[derive(Hash)]
struct SpecializationKey<'db, T>(SpecializationFields<'db, T>);

impl<'db, T: salsa::Lookup<Box<[Type<'db>]>>> salsa::Lookup<SpecializationFields<'db>>
    for SpecializationKey<'db, T>
{
    fn into_owned(self) -> SpecializationFields<'db> {
        let SpecializationFields {
            generic_context,
            types,
            materialization_kind,
            tuple_inner,
        } = self.0;
        SpecializationFields {
            generic_context,
            types: types.into_owned(),
            materialization_kind,
            tuple_inner,
        }
    }
}

impl<'db, T> salsa::HashEqLike<SpecializationKey<'db, T>> for SpecializationFields<'db>
where
    Box<[Type<'db>]>: salsa::HashEqLike<T>,
{
    fn eq(&self, key: &SpecializationKey<'db, T>) -> bool {
        let SpecializationFields {
            generic_context,
            ref types,
            materialization_kind,
            tuple_inner,
        } = key.0;
        self.generic_context == generic_context
            && salsa::HashEqLike::eq(&self.types, types)
            && self.materialization_kind == materialization_kind
            && self.tuple_inner == tuple_inner
    }
}

// The Salsa heap is tracked separately.
impl get_size2::GetSize for Specialization<'_> {}

/// Keep a single replacement on the stack so we can pass a borrowed slice to
/// Salsa. Only a new specialization needs to allocate storage for that argument.
enum MappedArguments<'db> {
    Unchanged,
    One(Type<'db>),
    Many(Vec<Type<'db>>),
}

impl<'db> SpecializationFields<'db> {
    fn map_arguments(
        &self,
        db: &'db dyn Db,
        mut map: impl FnMut(usize, GenericParameter<'db>, Type<'db>) -> Type<'db>,
    ) -> MappedArguments<'db> {
        let types = &self.types;
        let mut changed = Vec::new();
        let mut parameters = self.generic_context.variables_inner(db).values().copied();
        for (index, &ty) in types.iter().enumerate() {
            let Some(parameter) = parameters.next() else {
                break;
            };
            let mapped = map(index, parameter, ty);
            if changed.is_empty() {
                if mapped == ty {
                    continue;
                }
                if types.len() == 1 {
                    return MappedArguments::One(mapped);
                }
                changed.reserve_exact(types.len());
                changed.extend_from_slice(&types[..index]);
            }
            changed.push(mapped);
        }

        if changed.is_empty() {
            MappedArguments::Unchanged
        } else {
            MappedArguments::Many(changed)
        }
    }

    fn with_mapped_arguments(
        &self,
        db: &'db dyn Db,
        mapped: MappedArguments<'db>,
        materialization_kind: Option<MaterializationKind>,
        tuple_inner: Option<TupleType<'db>>,
    ) -> Specialization<'db> {
        let types = match mapped {
            MappedArguments::Unchanged => Cow::Borrowed(self.types.as_ref()),
            MappedArguments::One(ref ty) => Cow::Borrowed(std::slice::from_ref(ty)),
            MappedArguments::Many(types) => Cow::Owned(types),
        };
        Specialization::new(
            db,
            self.generic_context,
            types,
            materialization_kind,
            tuple_inner,
        )
    }
}

/// Visit specialization arguments and the generic declaration.
pub(super) fn walk_specialization<'db, V: TypeVisitor<'db> + ?Sized>(
    db: &'db dyn Db,
    specialization: Specialization<'db>,
    visitor: &V,
) {
    walk_generic_context(db, specialization.generic_context(db), visitor);
    walk_specialization_types(db, specialization, visitor);
}

/// Visit specialization arguments without walking the generic declaration.
pub(super) fn walk_specialization_types<'db, V: TypeVisitor<'db> + ?Sized>(
    db: &'db dyn Db,
    specialization: Specialization<'db>,
    visitor: &V,
) {
    for ty in specialization.types(db) {
        visitor.visit_type(db, *ty);
    }
    if let Some(tuple) = specialization.tuple_inner(db) {
        walk_tuple_type(db, tuple, visitor);
    }
}

impl<'db> Specialization<'db> {
    pub(crate) fn new<T>(
        db: &'db dyn Db,
        generic_context: GenericContext<'db>,
        types: T,
        materialization_kind: Option<MaterializationKind>,
        tuple_inner: Option<TupleType<'db>>,
    ) -> Self
    where
        T: salsa::Lookup<Box<[Type<'db>]>> + std::hash::Hash,
        Box<[Type<'db>]>: salsa::HashEqLike<T>,
    {
        Self::new_internal(
            db,
            SpecializationKey(SpecializationFields {
                generic_context,
                types,
                materialization_kind,
                tuple_inner,
            }),
        )
    }

    pub(crate) fn generic_context(self, db: &'db dyn Db) -> GenericContext<'db> {
        self.fields(db).generic_context
    }

    pub(crate) fn types(self, db: &'db dyn Db) -> &'db [Type<'db>] {
        &self.fields(db).types
    }

    pub(crate) fn materialization_kind(self, db: &'db dyn Db) -> Option<MaterializationKind> {
        self.fields(db).materialization_kind
    }

    fn tuple_inner(self, db: &'db dyn Db) -> Option<TupleType<'db>> {
        self.fields(db).tuple_inner
    }

    /// Check whether disjoint literal arguments rule out subtyping in both directions.
    ///
    /// Every argument must satisfy its variance check. Materialization preserves a
    /// literal argument even when it changes other arguments, so one disjoint pair
    /// suffices for covariance, contravariance, or invariance. Inferred bivariance
    /// defaults to covariance. Tuples compare their elements instead.
    pub(super) fn has_incomparable_literal_argument(self, db: &'db dyn Db, other: Self) -> bool {
        let left = self.fields(db);
        let right = other.fields(db);
        if left.tuple_inner.is_some()
            || right.tuple_inner.is_some()
            || left.materialization_kind.is_some()
            || right.materialization_kind.is_some()
        {
            return false;
        }

        left.types
            .iter()
            .zip(right.types.iter())
            .any(|(a, b)| match (a, b) {
                (Type::LiteralValue(a), Type::LiteralValue(b)) => a.is_disjoint_from(db, *b),
                _ => false,
            })
    }

    /// Merge cycle iterations that differ only by gradual `Unknown` type arguments.
    ///
    /// Known argument mismatches are not merged because doing so would be unsound for invariant
    /// type variables; the caller must retain the outer semantic union in that case.
    pub(super) fn merge_cycle_recovery(self, db: &'db dyn Db, previous: Self) -> Option<Self> {
        if self.generic_context(db) != previous.generic_context(db)
            || self.materialization_kind(db) != previous.materialization_kind(db)
            || self.tuple_inner(db) != previous.tuple_inner(db)
        {
            return None;
        }

        let types: Box<[_]> = previous
            .types(db)
            .iter()
            .zip(self.types(db))
            .map(|(previous, current)| match (*previous, *current) {
                (previous, current) if previous == current => Some(current),
                (previous, current)
                    if previous == Type::unknown() || current == Type::unknown() =>
                {
                    Some(Type::unknown())
                }
                _ => None,
            })
            .collect::<Option<Box<[_]>>>()?;

        Some(Self::new(
            db,
            self.generic_context(db),
            types,
            self.materialization_kind(db),
            self.tuple_inner(db),
        ))
    }

    /// Maps the specialization's types, returning [`Cow::Borrowed`] without allocating if every
    /// type is unchanged and [`Cow::Owned`] otherwise.
    fn map_types(
        self,
        db: &'db dyn Db,
        map: impl FnMut(usize, GenericParameter<'db>, Type<'db>) -> Type<'db>,
    ) -> Cow<'db, [Type<'db>]> {
        let original = self.fields(db);
        match original.map_arguments(db, map) {
            MappedArguments::Unchanged => Cow::Borrowed(&original.types),
            MappedArguments::One(ty) => Cow::Owned(vec![ty]),
            MappedArguments::Many(mapped) => Cow::Owned(mapped),
        }
    }

    /// Intersects gradual type arguments with their type parameters' upper bounds.
    ///
    /// For example, in a protocol `P[T: str]`, a member typed as `T` remains bounded by
    /// `str` when the argument is `Any`. Using `Any & str` lets structural comparisons
    /// materialize the member in either direction without losing that bound.
    pub(super) fn with_typevar_bounds(self, db: &'db dyn Db) -> Self {
        let env = ProgramEnvironment::from_program(self.generic_context(db).program(db));
        let types = self.map_types(db, |_, parameter, ty| {
            if !any_over_type_expanding_aliases(db, &env, ty, |ty| ty.is_dynamic()) {
                return ty;
            }
            let Some(upper_bound) = parameter.variable.top_materialized_upper_bound(db) else {
                return ty;
            };
            IntersectionType::from_two_elements(db, &env, ty, upper_bound)
        });
        if matches!(types, Cow::Borrowed(_)) {
            return self;
        }
        Self::new(
            db,
            self.generic_context(db),
            types.into_owned().into_boxed_slice(),
            self.materialization_kind(db),
            self.tuple_inner(db),
        )
    }

    /// Restricts this specialization to only include the typevars in a generic context. If the
    /// specialization does not include all of those typevars, returns `None`.
    pub(crate) fn restrict(
        self,
        db: &'db dyn Db,
        generic_context: GenericContext<'db>,
    ) -> Option<Self> {
        let self_variables = self.generic_context(db).variables_inner(db);
        let self_types = self.types(db);
        let restricted_variables = generic_context.variables(db);
        let restricted_types: Option<Box<[_]>> = restricted_variables
            .map(|variable| {
                let index = self_variables.get_index_of(&variable.identity(db))?;
                self_types.get(index).copied()
            })
            .collect();
        Some(Self::new(
            db,
            generic_context,
            restricted_types?,
            self.materialization_kind(db),
            None,
        ))
    }

    /// Returns the tuple spec for a specialization of the `tuple` class.
    pub(crate) fn tuple(self, db: &'db dyn Db) -> Option<&'db TupleSpec<'db>> {
        self.tuple_inner(db).map(|tuple_type| tuple_type.tuple(db))
    }

    /// Returns the specialization to use when the builtin tuple type parameter represents an
    /// individual runtime element.
    ///
    /// The builtin tuple class's type parameter describes the type produced by runtime element
    /// access. An unpacked `TypeVarTuple` describes those elements collectively, so project it to
    /// `object` for tuple members and base classes while retaining the symbolic pack in the tuple's
    /// own specialization.
    pub(crate) fn tuple_runtime_element_specialization(self, db: &'db dyn Db) -> Self {
        let Some(tuple) = self.tuple_inner(db) else {
            return self;
        };
        // Ordinary tuple specializations already use their runtime element type as the tuple
        // class's generic argument. Rebuilding them would add allocation and interning work to
        // every tuple member and MRO lookup, both of which are hot paths in tuple-heavy programs.
        if !matches!(
            tuple.tuple(db),
            TupleSpec::Variable(tuple)
                if matches!(tuple.variable(), VariableSegment::TypeVarTuple(_))
        ) {
            return self;
        }

        let env = ProgramEnvironment::from_program(self.generic_context(db).program(db));
        Self::new(
            db,
            self.generic_context(db),
            [tuple.tuple(db).homogeneous_element_type(db, &env)].as_slice(),
            self.materialization_kind(db),
            None,
        )
    }

    /// Returns the type that a typevar is mapped to, or None if the typevar isn't part of this
    /// mapping.
    pub(crate) fn get(
        self,
        db: &'db dyn Db,
        bound_typevar: BoundTypeVarInstance<'db>,
    ) -> Option<Type<'db>> {
        let index = self
            .generic_context(db)
            .variable_index(db, bound_typevar.identity(db))?;
        self.types(db).get(index).copied()
    }

    /// Applies a specialization to this specialization. This is used, for instance, when a generic
    /// class inherits from a generic alias:
    ///
    /// ```py
    /// class A[T]: ...
    /// class B[U](A[U]): ...
    /// ```
    ///
    /// `B` is a generic class, whose MRO includes the generic alias `A[U]`, which specializes `A`
    /// with the specialization `{T: U}`. If `B` is specialized to `B[int]`, with specialization
    /// `{U: int}`, we can apply the second specialization to the first, resulting in `T: int`.
    /// That lets us produce the generic alias `A[int]`, which is the corresponding entry in the
    /// MRO of `B[int]`.
    fn apply_specialization(self, db: &'db dyn Db, other: Specialization<'db>) -> Self {
        let env = &ProgramEnvironment::from_program(other.generic_context(db).program(db));
        self.apply_specialization_impl(db, other, false, &ApplyTypeMappingVisitor::new(env))
    }

    /// Compose specializations while preserving the enclosing transformation's recursion guard.
    pub(super) fn apply_specialization_impl(
        self,
        db: &'db dyn Db,
        other: Specialization<'db>,
        specialize_self_domain: bool,
        visitor: &ApplyTypeMappingVisitor<'_, 'db>,
    ) -> Self {
        let specialized = self.apply_type_mapping_impl(
            db,
            &TypeMapping::ApplySpecialization(ApplySpecialization::Specialization {
                specialization: other,
                specialize_self_domain,
            }),
            &[],
            visitor,
        );
        match other.materialization_kind(db) {
            None => specialized,
            Some(kind) => specialized.materialize_impl(db, kind, visitor),
        }
    }

    pub(crate) fn with_materialization_kind(
        self,
        db: &'db dyn Db,
        materialization_kind: Option<MaterializationKind>,
    ) -> Self {
        Specialization::new(
            db,
            self.generic_context(db),
            self.types(db),
            materialization_kind,
            self.tuple_inner(db),
        )
    }

    pub(crate) fn apply_type_mapping_impl<'a>(
        self,
        db: &'db dyn Db,
        type_mapping: &TypeMapping<'a, 'db>,
        tcx: &[Type<'db>],
        visitor: &ApplyTypeMappingVisitor<'_, 'db>,
    ) -> Self {
        if let TypeMapping::Materialize(materialization_kind) = type_mapping {
            return self.materialize_impl(db, *materialization_kind, visitor);
        }

        let original = self.fields(db);
        let mut new_materialization_kind = original.materialization_kind;
        let mapped = original.map_arguments(db, |i, parameter, ty| {
            let tcx = TypeContext::preference(tcx.get(i).copied());
            if type_mapping.is_structural() {
                return ty.apply_type_mapping_impl(db, type_mapping, tcx, visitor);
            }
            let variance = parameter
                .explicit_variance
                .unwrap_or_else(|| parameter.variable.variance(db));
            match (variance, type_mapping) {
                (
                    TypeVarVariance::Invariant,
                    TypeMapping::ApplySpecializationWithMaterialization {
                        specialization,
                        materialization_kind,
                    },
                ) => {
                    // An invariant type argument cannot be materialized in isolation. Keep the
                    // specialized argument and record the materialization on this specialization.
                    // Comparing both mappings distinguishes substituted gradual types from
                    // unrelated gradual types already present in the argument.
                    let specialized = ty.apply_type_mapping_impl(
                        db,
                        &TypeMapping::ApplySpecialization(*specialization),
                        tcx,
                        visitor,
                    );

                    if new_materialization_kind.is_none() {
                        let materialized =
                            ty.apply_type_mapping_impl(db, type_mapping, tcx, visitor);
                        if specialized != materialized {
                            new_materialization_kind = Some(*materialization_kind);
                        }
                    }

                    specialized
                }
                (
                    TypeVarVariance::Invariant,
                    TypeMapping::ApplySpecialization(ApplySpecialization::ArgumentHint { .. }),
                ) => ty.apply_type_mapping_impl(db, type_mapping, tcx, visitor),
                (variance, _) if variance.is_covariant() => {
                    ty.apply_type_mapping_impl(db, type_mapping, tcx, visitor)
                }
                _ => ty.apply_type_mapping_impl(db, &type_mapping.flip(), tcx, visitor),
            }
        });

        let tuple_inner = original.tuple_inner.map(|tuple| {
            tuple.apply_type_mapping_impl(db, type_mapping, TypeContext::default(), visitor)
        });

        // Tuple shape and materialization can change independently of the arguments.
        if matches!(mapped, MappedArguments::Unchanged)
            && tuple_inner == original.tuple_inner
            && new_materialization_kind == original.materialization_kind
        {
            return self;
        }

        original.with_mapped_arguments(db, mapped, new_materialization_kind, tuple_inner)
    }

    /// Applies an optional specialization to this specialization.
    pub(crate) fn apply_optional_specialization(
        self,
        db: &'db dyn Db,
        other: Option<Specialization<'db>>,
    ) -> Self {
        if let Some(other) = other {
            self.apply_specialization(db, other)
        } else {
            self
        }
    }

    pub(super) fn recursive_type_normalized_impl(
        self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        div: Type<'db>,
        nested: bool,
    ) -> Option<Self> {
        self.normalize_recursive(db, &mut RecursiveTypeNormalizer::new(env, div), nested)
    }

    pub(super) fn normalize_recursive(
        self,
        db: &'db dyn Db,
        normalizer: &mut RecursiveTypeNormalizer<'_, 'db>,
        nested: bool,
    ) -> Option<Self> {
        let original_types = self.types(db);
        let mut types = Cow::Borrowed(original_types);
        for (index, ty) in original_types.iter().enumerate() {
            let normalized = normalizer.normalize_argument(db, *ty, nested)?;
            if normalized != *ty {
                types.to_mut()[index] = normalized;
            }
        }
        let original_tuple_inner = self.tuple_inner(db);
        let tuple_inner = match original_tuple_inner {
            Some(tuple) => Some(tuple.normalize_recursive(db, normalizer, nested)?),
            None => None,
        };
        if matches!(types, Cow::Borrowed(_)) && tuple_inner == original_tuple_inner {
            return Some(self);
        }
        Some(Self::new(
            db,
            self.generic_context(db),
            types,
            self.materialization_kind(db),
            tuple_inner,
        ))
    }

    pub(super) fn materialize_impl(
        self,
        db: &'db dyn Db,
        materialization_kind: MaterializationKind,
        visitor: &ApplyTypeMappingVisitor<'_, 'db>,
    ) -> Self {
        // The top and bottom materializations are fully static types already, so materializing them
        // further does nothing.
        if self.materialization_kind(db).is_some() {
            return self;
        }
        let mut has_unsimplified_dynamic_typevar = false;
        let types = self.map_types(db, |_, parameter, vartype| {
            let bound_typevar = parameter.variable;
            let variance = specialization_variance(db, bound_typevar);
            // Recomputing the top materialization doubles the work at each covariant layer.
            let top_materialization =
                LazyCell::new(|| vartype.materialize(db, MaterializationKind::Top, visitor));
            // Equivalence can recursively inspect a protocol's requirements. Only check it when
            // the result affects this materialization.
            let has_dynamic_type = LazyCell::new(|| {
                !visitor.is_equivalent_to_materialization(db, vartype, *top_materialization)
            });

            match variance {
                TypeVarVariance::Bivariant => {
                    // With bivariance, all specializations are subtypes of each other,
                    // so any materialization is acceptable.
                    *top_materialization
                }
                TypeVarVariance::Covariant | TypeVarVariance::Contravariant
                    if bound_typevar.typevar(db).is_constrained(db) && *has_dynamic_type =>
                {
                    has_unsimplified_dynamic_typevar = true;
                    vartype
                }
                TypeVarVariance::Covariant | TypeVarVariance::Contravariant => {
                    let effective_materialization_kind = if variance.is_covariant() {
                        materialization_kind
                    } else {
                        materialization_kind.flip()
                    };
                    let materialized = match effective_materialization_kind {
                        MaterializationKind::Top => *top_materialization,
                        MaterializationKind::Bottom => {
                            vartype.materialize(db, MaterializationKind::Bottom, visitor)
                        }
                    };

                    if effective_materialization_kind == MaterializationKind::Top
                        && let Some(upper_bound) = bound_typevar.top_materialized_upper_bound(db)
                        && *has_dynamic_type
                    {
                        IntersectionType::from_two_elements(
                            db,
                            visitor.env,
                            materialized,
                            upper_bound,
                        )
                    } else {
                        materialized
                    }
                }
                TypeVarVariance::Invariant => {
                    has_unsimplified_dynamic_typevar |= *has_dynamic_type;
                    vartype
                }
            }
        });
        let original_tuple_inner = self.tuple_inner(db);
        let tuple_inner = original_tuple_inner.map(|tuple| {
            // Tuples are immutable, so tuple element types are always in covariant position.
            tuple.apply_type_mapping_impl(
                db,
                &TypeMapping::Materialize(materialization_kind),
                TypeContext::default(),
                visitor,
            )
        });
        let new_materialization_kind =
            has_unsimplified_dynamic_typevar.then_some(materialization_kind);
        // Keep this check in sync with every field that can be transformed above.
        let specialization_unchanged = matches!(&types, Cow::Borrowed(_))
            && tuple_inner == original_tuple_inner
            && new_materialization_kind == self.materialization_kind(db);
        if specialization_unchanged {
            self
        } else {
            Specialization::new(
                db,
                self.generic_context(db),
                types,
                new_materialization_kind,
                tuple_inner,
            )
        }
    }

    pub(super) fn is_disjoint_from(
        self,
        db: &'db dyn Db,
        other: Self,
        checker: &DisjointnessChecker<'_, '_, 'db>,
    ) -> Result<bool, ProjectionError> {
        checker
            .check_specialization_pair(db, self, other)
            .try_is_always_satisfied(
                db,
                checker.env,
                checker.inferable,
                checker.constraints.budget,
            )
    }

    pub(crate) fn find_legacy_typevars_impl(
        self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        binding_context: Option<Definition<'db>>,
        typevars: &mut FxOrderSet<BoundTypeVarInstance<'db>>,
        visitor: &FindLegacyTypeVarsVisitor<'db>,
    ) {
        if let Some(tuple) = self.tuple_inner(db) {
            tuple.find_legacy_typevars_impl(db, env, binding_context, typevars, visitor);
        } else {
            for ty in self.types(db) {
                ty.find_legacy_typevars_impl(db, env, binding_context, typevars, visitor);
            }
        }
    }
}

impl<'c, 'db> TypeRelationChecker<'_, 'c, 'db> {
    pub(super) fn check_specialization_pair(
        &self,
        db: &'db dyn Db,
        source: Specialization<'db>,
        target: Specialization<'db>,
    ) -> ConstraintSet<'db, 'c> {
        let generic_context = source.generic_context(db);
        if generic_context != target.generic_context(db) {
            return self.never();
        }

        if let (Some(source_tuple), Some(target_tuple)) =
            (source.tuple_inner(db), target.tuple_inner(db))
        {
            return self.check_tuple_type_pair(db, source_tuple, target_tuple);
        }

        let env = self.env;

        // A gradual specialization is a subtype of a fully static specialization when all its
        // valid materializations are subtypes. Materializing the source applies declared bounds
        // and constraints before comparing arguments. This establishes `C[Any] <: Top[C[Any]]`
        // and lets negative `isinstance` narrowing exclude every specialization of `C`.
        //
        // This transformation is sound for directional subtyping and non-pure redundancy.
        // Assignability and pure redundancy must retain the source's gradual semantics.
        if matches!(
            self.relation,
            TypeRelation::Subtyping | TypeRelation::Redundancy { pure: false }
        ) && (
            // Explicitly materialized sources are already static and cannot advance further.
            source.materialization_kind(db).is_none()
        ) && (
            // Performance only: `source_top != source` below already handles unchanged
            // arguments. Without expanding aliases, treat them as potentially gradual.
            source.types(db).iter().any(|ty| {
                any_over_type(db, env, *ty, false, |ty| {
                    ty.is_dynamic() || matches!(ty, Type::TypeAlias(_))
                })
            })
        ) && (
            // Only non-pure redundancy needs a target already equal to its top.
            // Materializing the source otherwise loses the bottom needed to
            // simplify `Covariant[Any] | Covariant[Any | str]`. Comparing both
            // top and bottom is a possible alternative, but it gets more complex
            // due to the need to preserve Divergent markers.
            // TODO: Resolve that issue so we can compare top/bottom subtyping here.
            !matches!(self.relation, TypeRelation::Redundancy { pure: false })
                || target
                    == target.materialize_impl(
                        db,
                        MaterializationKind::Top,
                        self.materialization_visitor,
                    )
        ) {
            let source_top =
                source.materialize_impl(db, MaterializationKind::Top, self.materialization_visitor);
            // Dynamic arguments can still be unchanged by top materialization; retrying
            // the same pair would recurse indefinitely.
            if source_top != source {
                return self.check_specialization_pair(db, source_top, target);
            }
        }

        let source_materialization_kind = source.materialization_kind(db);
        let target_materialization_kind = target.materialization_kind(db);

        let types = itertools::izip!(
            generic_context.variables(db),
            source.types(db),
            target.types(db)
        );

        types.when_all(
            db,
            self.constraints,
            |(bound_typevar, source_type, target_type)| {
                let variance = specialization_variance(db, bound_typevar);

                // Subtyping/assignability of each type in the specialization depends on the variance
                // of the corresponding typevar:
                //   - covariant: verify that source_type <: target_type
                //   - contravariant: verify that target_type <: source_type
                //   - invariant: verify that source_type <: target_type AND target_type <: source_type
                //   - bivariant: skip, can't make subtyping/assignability false
                match variance {
                    TypeVarVariance::Invariant => self.check_relation_in_invariant_position(
                        db,
                        *source_type,
                        source_materialization_kind,
                        *target_type,
                        target_materialization_kind,
                    ),
                    TypeVarVariance::Covariant | TypeVarVariance::Contravariant => {
                        let (
                            source_type,
                            source_materialization,
                            target_type,
                            target_materialization,
                        ) = if variance.is_covariant() {
                            (
                                *source_type,
                                source_materialization_kind,
                                *target_type,
                                target_materialization_kind,
                            )
                        } else {
                            (
                                *target_type,
                                target_materialization_kind.map(MaterializationKind::flip),
                                *source_type,
                                source_materialization_kind.map(MaterializationKind::flip),
                            )
                        };

                        self.check_type_pair(
                            db,
                            self.materialize_constrained_type_argument(
                                db,
                                bound_typevar,
                                source_type,
                                source_materialization,
                            ),
                            self.materialize_constrained_type_argument(
                                db,
                                bound_typevar,
                                target_type,
                                target_materialization,
                            ),
                        )
                    }
                    TypeVarVariance::Bivariant => self.always(),
                }
            },
        )
    }

    /// Materializes a constrained covariant or contravariant argument for a relation check.
    ///
    /// A constrained type variable can only take one of its declared alternatives. For example,
    /// replacing `Any` with `int | str` for `class C[T: (int, str)]` would create the invalid
    /// specialization `C[int | str]`. The caller preserves the enclosing `Top[C[Any]]`; this
    /// helper combines the reachable constraints into `int | str` only for the relation check,
    /// without constructing `C[int | str]`.
    fn materialize_constrained_type_argument(
        &self,
        db: &'db dyn Db,
        bound_typevar: BoundTypeVarInstance<'db>,
        ty: Type<'db>,
        materialization: Option<MaterializationKind>,
    ) -> Type<'db> {
        let Some(materialization) = materialization else {
            return ty;
        };

        // A lazy upper bound may refer back to the enclosing specialization. Check whether this
        // type variable is constrained before evaluating its bounds or constraints.

        let typevar = bound_typevar.typevar(db);
        if !typevar.is_constrained(db) {
            return ty;
        }

        let argument_top =
            ty.materialize(db, MaterializationKind::Top, self.materialization_visitor);
        if self
            .materialization_visitor
            .is_equivalent_to_materialization(db, ty, argument_top)
        {
            return ty;
        }
        let env = self.env;
        let Some(constraints) = typevar.constraints(db, env) else {
            return ty;
        };
        let argument_bottom = ty.materialize(
            db,
            MaterializationKind::Bottom,
            self.materialization_visitor,
        );

        let viable_constraints = constraints.iter().filter_map(|constraint| {
            let constraint_top =
                constraint.materialize(db, MaterializationKind::Top, self.materialization_visitor);

            // A viable constraint must overlap the argument's upper materialization and contain
            // its lower materialization. The upper check matters for `Intersection[int, Any]`,
            // and the lower check matters for `Any | int`.
            if argument_top.is_disjoint_from(db, env, constraint_top)
                || !argument_bottom.is_subtype_of(db, env, constraint_top)
            {
                return None;
            }

            Some(match materialization {
                MaterializationKind::Top => constraint_top,
                MaterializationKind::Bottom => constraint.materialize(
                    db,
                    MaterializationKind::Bottom,
                    self.materialization_visitor,
                ),
            })
        });

        match materialization {
            MaterializationKind::Top => IntersectionType::from_two_elements(
                db,
                env,
                argument_top,
                UnionType::from_elements(db, env, viable_constraints),
            ),
            MaterializationKind::Bottom => UnionType::from_two_elements(
                db,
                env,
                argument_bottom,
                IntersectionType::from_elements(db, env, viable_constraints),
            ),
        }
    }

    /// Whether two types encountered in an invariant position
    /// have a relation (subtyping or assignability), taking into account
    /// that the two types may come from a top or bottom materialization.
    pub(super) fn check_relation_in_invariant_position(
        &self,
        db: &'db dyn Db,
        source_type: Type<'db>,
        source_materialization: Option<MaterializationKind>,
        target_type: Type<'db>,
        target_materialization: Option<MaterializationKind>,
    ) -> ConstraintSet<'db, 'c> {
        match (
            source_materialization,
            target_materialization,
            self.relation,
        ) {
            // Top and bottom materializations are fully static types, so subtyping
            // is the same as assignability.
            (Some(source_mat), Some(target_mat), _) => self.check_subtyping_in_invariant_position(
                db,
                source_type,
                source_mat,
                target_type,
                target_mat,
            ),
            // Subtyping between invariant type parameters without a top/bottom materialization necessitates
            // checking the subtyping relation both ways: `A` must be a subtype of `B` *and* `B` must be a
            // subtype of `A`. The same applies to assignability.
            //
            // For subtyping between fully static types, this is the same as equivalence. However, we cannot
            // use `is_equivalent_to` (or `when_equivalent_to`) here, because we (correctly) understand
            // `list[Any]` as being equivalent to `list[Any]`, but we don't want `list[Any]` to be
            // considered a subtype of `list[Any]`. For assignability, we would have the opposite issue if
            // we simply checked for equivalence here: `Foo[Any]` should be considered assignable to
            // `Foo[list[Any]]` even if `Foo` is invariant, and even though `Any` is not equivalent to
            // `list[Any]`, because `Any` is assignable to `list[Any]` and `list[Any]` is assignable to
            // `Any`.
            //
            // For lazy type-variable evaluation, those two directions describe a single
            // constraint. Constructing it directly avoids combinatorial path expansion when many
            // invariant specializations are combined in a union. Subtyping uses the gradual
            // type's materialization range, while assignability uses the type itself for both
            // bounds.
            (None, None, _) => {
                if self.typevar_evaluation.is_lazy()
                    && let (Type::TypeVar(typevar), ty) | (ty, Type::TypeVar(typevar)) =
                        (source_type, target_type)
                    && typevar.is_inferable(db, self.inferable)
                    && !ty.is_type_var()
                    && (
                        // Preserve union distribution before constructing constraints. Storing the
                        // entire union as an exact bound makes solving common generic calls involving
                        // large unions significantly more expensive.
                        !ty.is_union()
                    )
                {
                    let ty = ty.materialized_divergent_fallback().unwrap_or(ty);
                    let env = self.env;
                    let (lower, upper) = if self.relation.is_subtyping() {
                        (
                            ty.top_materialization(db, env),
                            ty.bottom_materialization(db, env),
                        )
                    } else {
                        (ty, ty)
                    };
                    let inferred = ConstraintSet::constrain_typevar(
                        db,
                        env,
                        self.constraints,
                        self.provenance,
                        self.inferable,
                        typevar,
                        lower,
                        upper,
                    );
                    self.check_declared_typevar_bounds(db, ty, typevar, inferred)
                } else {
                    self.check_type_pair(db, target_type, source_type).and(
                        db,
                        self.constraints,
                        || self.check_type_pair(db, source_type, target_type),
                    )
                }
            }
            // For gradual types, A <: B (subtyping) is defined as Top[A] <: Bottom[B]
            (None, Some(target_mat), TypeRelation::Subtyping | TypeRelation::Redundancy { .. }) => {
                self.check_subtyping_in_invariant_position(
                    db,
                    source_type,
                    MaterializationKind::Top,
                    target_type,
                    target_mat,
                )
            }
            (Some(source_mat), None, TypeRelation::Subtyping | TypeRelation::Redundancy { .. }) => {
                self.check_subtyping_in_invariant_position(
                    db,
                    source_type,
                    source_mat,
                    target_type,
                    MaterializationKind::Bottom,
                )
            }
            // And A <~ B (assignability) is Bottom[A] <: Top[B]
            (None, Some(target_mat), TypeRelation::Assignability) => self
                .check_subtyping_in_invariant_position(
                    db,
                    source_type,
                    MaterializationKind::Bottom,
                    target_type,
                    target_mat,
                ),
            (Some(source_mat), None, TypeRelation::Assignability) => self
                .check_subtyping_in_invariant_position(
                    db,
                    source_type,
                    source_mat,
                    target_type,
                    MaterializationKind::Top,
                ),
        }
    }

    pub(super) fn check_subtyping_in_invariant_position(
        &self,
        db: &'db dyn Db,
        source_type: Type<'db>,
        source_materialization: MaterializationKind,
        target_type: Type<'db>,
        target_materialization: MaterializationKind,
    ) -> ConstraintSet<'db, 'c> {
        // `tuple[Any, ...]` can materialize to a builtin tuple type of any length. Its top
        // materialization, `tuple[object, ...]`, is correct. Our bottom materialization is
        // incorrect: it becomes `tuple[()]`, which is not a subtype of every fixed-length
        // tuple. The endpoint comparisons below therefore cannot establish
        // `Box[tuple[int]] <: Top[Box[tuple[Any, ...]]]` for an invariant `Box`.
        // Handle this unrestricted materialization family directly. Tuple subclasses do not
        // qualify: `Box[MyTuple]` is not a materialization of `Box[tuple[Any, ...]]`.
        // TODO: Correct bottom materialization for gradual tuple arity, including required prefixes
        // and suffixes, and handle these materialization families in the general invariant comparison.
        // Then remove this entire special-case block.
        let tuple_spec = |ty: Type<'db>| {
            // A TypeVarTuple may be stored as a bare type variable in an identity specialization.
            let ty = if let Type::TypeVar(typevar) = ty
                && typevar.is_typevartuple(db)
            {
                Type::tuple(TupleType::unpacked_typevartuple(db, self.env, typevar))
            } else {
                ty
            };

            ty.exact_tuple_instance_spec(db)
        };

        if let (Some(source_tuple), Some(target_tuple)) =
            (tuple_spec(source_type), tuple_spec(target_type))
        {
            let is_unrestricted = |tuple: &TupleSpec<'db>| {
                if let TupleSpec::Variable(tuple) = tuple
                    && tuple.prefix_elements().is_empty()
                    && tuple.suffix_elements().is_empty()
                    && let VariableSegment::Homogeneous(element) = tuple.variable()
                {
                    // Follow element aliases, stopping at the first non-alias type. A non-dynamic
                    // type or an alias cycle rules out this unrestricted materialization family.
                    !any_over_type_expanding_aliases(db, self.env, element, |ty| {
                        !matches!(ty, Type::TypeAlias(_) | Type::Dynamic(_))
                    })
                } else {
                    false
                }
            };
            // Top preserves family inclusion, Bottom reverses it, and Bottom-to-Top needs
            // only an overlap, so either unrestricted family is enough in that case.
            if (target_materialization == MaterializationKind::Top
                && is_unrestricted(&target_tuple))
                || (source_materialization == MaterializationKind::Bottom
                    && is_unrestricted(&source_tuple))
            {
                return self.always();
            }
        }

        let source_top =
            source_type.materialize(db, MaterializationKind::Top, self.materialization_visitor);
        let source_bottom = source_type.materialize(
            db,
            MaterializationKind::Bottom,
            self.materialization_visitor,
        );
        let target_top =
            target_type.materialize(db, MaterializationKind::Top, self.materialization_visitor);
        let target_bottom = target_type.materialize(
            db,
            MaterializationKind::Bottom,
            self.materialization_visitor,
        );

        let is_subtype_of = |source, target| self.check_type_pair(db, source, target);
        match (source_materialization, target_materialization) {
            // `source` is a subtype of `target` if the range of materializations covered by `source`
            // is a subset of the range covered by `target`.
            (MaterializationKind::Top, MaterializationKind::Top) => {
                is_subtype_of(target_bottom, source_bottom).and(db, self.constraints, || {
                    is_subtype_of(source_top, target_top)
                })
            }
            // One bottom is a subtype of another if it covers a strictly larger set of materializations.
            (MaterializationKind::Bottom, MaterializationKind::Bottom) => {
                is_subtype_of(source_bottom, target_bottom).and(db, self.constraints, || {
                    is_subtype_of(target_top, source_top)
                })
            }
            // The ranges overlap when each lower bound is a subtype of the other upper bound.
            // Their common materialization can lie strictly inside both ranges: neither the
            // lower bounds nor the upper bounds need to be comparable to each other.
            (MaterializationKind::Bottom, MaterializationKind::Top) => {
                is_subtype_of(source_bottom, target_top).and(db, self.constraints, || {
                    is_subtype_of(target_bottom, source_top)
                })
            }
            // A top materialization is a subtype of a bottom materialization only if both original
            // un-materialized types are the same fully static type.
            (MaterializationKind::Top, MaterializationKind::Bottom) => {
                is_subtype_of(source_top, target_bottom).and(db, self.constraints, || {
                    is_subtype_of(target_top, source_bottom)
                })
            }
        }
    }
}

pub(super) fn specialization_variance<'db>(
    db: &'db dyn Db,
    bound_typevar: BoundTypeVarInstance<'db>,
) -> TypeVarVariance {
    let variance = bound_typevar.variance(db);
    if bound_typevar.is_paramspec(db) {
        // `ParamSpec` specializations are represented as callable-shaped values. Their relation
        // and materialization already use callable parameter contravariance, so flip the generic
        // variance here to avoid applying that direction twice.
        variance.flip()
    } else {
        variance
    }
}

impl<'c, 'db> DisjointnessChecker<'_, 'c, 'db> {
    pub(super) fn check_specialization_pair(
        &self,
        db: &'db dyn Db,
        left: Specialization<'db>,
        right: Specialization<'db>,
    ) -> ConstraintSet<'db, 'c> {
        let generic_context = left.generic_context(db);
        if generic_context != right.generic_context(db) {
            return self.always();
        }

        if let (Some(left_tuple), Some(right_tuple)) = (left.tuple_inner(db), right.tuple_inner(db))
        {
            return self.check_tuple_type_pair(db, left_tuple, right_tuple);
        }

        let types = itertools::izip!(
            generic_context.variables(db),
            left.types(db),
            right.types(db)
        );

        types.when_any(
            db,
            self.constraints,
            |(bound_typevar, left_type, right_type)| match bound_typevar.variance(db) {
                TypeVarVariance::Invariant => {
                    let left_type = left_type.resolve_type_alias(db);
                    let right_type = right_type.resolve_type_alias(db);

                    // Ordinary type variables with upper bounds can both specialize to `Never`,
                    // even when those upper bounds are disjoint. A constrained variable instead
                    // has to select one of its declared alternatives.
                    let can_choose_never = |var: BoundTypeVarInstance<'db>| {
                        matches!(
                            var.kind(db),
                            TypeVarKind::LegacyTypeVar | TypeVarKind::Pep695TypeVar
                        ) && !var.typevar(db).is_constrained(db)
                    };
                    if let (Type::TypeVar(left_var), Type::TypeVar(right_var)) =
                        (left_type, right_type)
                        && can_choose_never(left_var)
                        && can_choose_never(right_var)
                    {
                        return self.never();
                    }

                    // Disjointness needs only one common specialization. Each unrestricted
                    // variable can equal the whole literal union, avoiding a diagram for all
                    // the ways to partition those literals among the variables.
                    if let (Type::Union(left), Type::Union(right)) = (left_type, right_type) {
                        for (variables, literals) in [(left, right), (right, left)] {
                            if variables.elements(db).iter().all(|ty| {
                                ty.as_typevar().is_some_and(|v| v.typevar(db).is_simple(db))
                            }) && literals
                                .elements(db)
                                .iter()
                                .all(|ty| matches!(ty, Type::LiteralValue(_)))
                            {
                                return self.never();
                            }
                        }
                    }

                    // `Bottom[L] <: Top[R]` asks whether the materialization ranges for `L`
                    // and `R` have any common materialization, so this is symmetric despite
                    // using a directional subtyping checker.
                    // Keep type-variable comparisons as constraints: `list[T]` can equal
                    // `list[int]` when `T = int`, but cannot equal `int` for any `T`. Disjointness
                    // requires that no valid specialization satisfies the overlap constraints,
                    // including the type variables' declared bounds and constraints.
                    // These variables stand for specializations we have yet to choose. Keep
                    // their declared domains intact: materializing `T: Any` to `T: Never`
                    // would incorrectly rule out the valid choice `T = str`.
                    let mut checker = self.as_relation_checker(TypeRelation::Subtyping);
                    // Nested overlap checks can recurse through materialization equivalence.
                    // Retain that guard while starting fresh transformation caches.
                    let materialization_visitor = ApplyTypeMappingVisitor {
                        materialize_typevar_bounds_and_defaults: false,
                        ..checker
                            .materialization_visitor
                            .for_new_materialization_root()
                    };
                    checker.typevar_evaluation = TypeVarEvaluation::Lazy;
                    checker.inferable = TypeVarSet::All;
                    checker.materialization_visitor = &materialization_visitor;
                    let result = self
                        .check_relation_with_context(db, checker, |checker| {
                            let overlap = checker.check_subtyping_in_invariant_position(
                                db,
                                left_type,
                                MaterializationKind::Bottom,
                                right_type,
                                MaterializationKind::Top,
                            );
                            let disjoint = try_constraint!(overlap.try_has_no_valid_solutions(
                                db,
                                self.env,
                                self.constraints.budget
                            ));
                            self.when(!disjoint)
                        })
                        .negate(db, self.constraints);
                    if let Some(context) = self.report_context()
                        && result.is_trivially_always_satisfied()
                    {
                        context.push(ErrorContext::InvariantTypeArgument {
                            left: left_type,
                            right: right_type,
                        });
                    }
                    result
                }

                // If `Foo[T]` is covariant in `T`, `Foo[Never]` is a subtype of `Foo[A]` and `Foo[B]`
                TypeVarVariance::Covariant => self.never(),

                // If `Foo[T]` is contravariant in `T`, `Foo[A | B]` is a subtype of `Foo[A]` and `Foo[B]`
                TypeVarVariance::Contravariant => self.never(),

                // If `Foo[T]` is bivariant in `T`, `Foo[A]` and `Foo[B]` are mutual subtypes.
                TypeVarVariance::Bivariant => self.never(),
            },
        )
    }
}

/// How single-variable substitution handles a type alias such as `Tree[T]`.
///
/// TODO: Remove this enum and always use `Preserve`. Alias specializations need to record
/// substitutions for captured variables, such as the enclosing `T` in `type Items = tuple[T, ...]`.
/// Constraint propagation must also avoid reprocessing equivalent bounds when successive
/// substitutions into a recursive alias produce structurally different types.
#[derive(Clone, Copy, Debug, Eq, PartialEq, get_size2::GetSize)]
pub enum AliasPolicy {
    /// Keep the alias and substitute into its type arguments.
    Preserve,
    /// Expand the alias body to substitute occurrences of the variable there.
    Expand,
}

/// A mapping between type variables and types.
///
/// You will usually use [`Specialization`] instead of this type. This type is used when we need to
/// substitute types for type variables before we have fully constructed a [`Specialization`].
#[derive(Clone, Copy, Debug, Eq, PartialEq, get_size2::GetSize)]
pub enum ApplySpecialization<'a, 'db> {
    /// A hint inferred from independent siblings. If they leave `T` unsolved,
    /// a callback input can still use all the possible bindings for `T`.
    /// In `tuple[T | list[T], Callable[[T], int]]` this supplies the lambda
    /// parameter type without feeding the same bindings back into `list[T]`.
    ArgumentHint {
        siblings: Specialization<'db>,
        ordinary: Specialization<'db>,
        flipped: bool,
    },
    Specialization {
        specialization: Specialization<'db>,
        /// Whether to substitute free owner variables in the declared domain of a retained
        /// synthetic `Self`.
        ///
        /// This is only set when projecting a member from its enclosing generic owner. Ordinary
        /// specialization preserves that domain as fixed evidence.
        specialize_self_domain: bool,
    },
    TypeAlias(Specialization<'db>),
    Partial {
        generic_context: GenericContext<'db>,
        types: &'a [Type<'db>],
    },
    ReturnCallables(&'a FxIndexMap<BoundTypeVarInstance<'db>, BoundTypeVarInstance<'db>>),
    /// Maps a single type variable to its replacement.
    Single(BoundTypeVarInstance<'db>, Type<'db>, AliasPolicy),
    /// Selects parameter lists for the current callable's outer signatures. Ordinary type
    /// variable lookups still use the underlying specialization.
    WithBindings {
        specialization: &'a ApplySpecialization<'a, 'db>,
        bindings: &'a [(BoundTypeVarInstance<'db>, Type<'db>)],
    },
}

impl<'db> ApplySpecialization<'_, 'db> {
    pub(crate) fn specialization(specialization: Specialization<'db>) -> Self {
        Self::Specialization {
            specialization,
            specialize_self_domain: false,
        }
    }

    pub(crate) fn specialize_self_domain(self) -> bool {
        match self {
            Self::Specialization {
                specialize_self_domain,
                ..
            } => specialize_self_domain,
            Self::WithBindings { specialization, .. } => specialization.specialize_self_domain(),
            _ => false,
        }
    }

    /// Returns `true` if this mapping should leave unevaluated function signatures unchanged.
    pub(super) fn preserves_lazy_signatures(self) -> bool {
        match self {
            Self::ReturnCallables(_) | Self::TypeAlias(_) => true,
            Self::WithBindings { specialization, .. } => specialization.preserves_lazy_signatures(),
            _ => false,
        }
    }

    /// Returns the parameter list to substitute for `paramspec` in the current callable signature.
    ///
    /// Choosing one parameter list for a signature must preserve the full `ParamSpec` in nested types.
    ///
    /// For example, if `f` has type `Callable[P, Callable[P, None]]` and `P` supports both
    /// `(int, /)` and `(str, /)`, then `f(1)("text")` is valid. Narrowing both occurrences
    /// of `P` to `(int, /)` would incorrectly reject the second call.
    pub(super) fn get_parameter_list(
        self,
        db: &'db dyn Db,
        paramspec: BoundTypeVarInstance<'db>,
    ) -> Option<Type<'db>> {
        debug_assert!(
            paramspec.is_paramspec(db),
            "Expected a ParamSpec, got {:?}",
            paramspec.kind(db)
        );

        if let Self::WithBindings { bindings, .. } = self
            && let Some((_, value)) = bindings
                .iter()
                .find(|(variable, _)| variable.is_same_typevar_as(db, paramspec))
        {
            return Some(*value);
        }
        self.get(db, paramspec)
    }

    /// Returns the type that a typevar is mapped to, or None if the typevar isn't part of this
    /// mapping.
    pub(crate) fn get(
        &self,
        db: &'db dyn Db,
        bound_typevar: BoundTypeVarInstance<'db>,
    ) -> Option<Type<'db>> {
        match self {
            ApplySpecialization::Specialization { specialization, .. }
            | ApplySpecialization::TypeAlias(specialization) => {
                specialization.get(db, bound_typevar)
            }
            ApplySpecialization::Partial {
                generic_context,
                types,
            } => {
                let index = generic_context
                    .variables_inner(db)
                    .get_index_of(&bound_typevar.identity(db))?;
                types.get(index).copied()
            }
            ApplySpecialization::ArgumentHint {
                siblings,
                ordinary,
                flipped,
            } => {
                let ty = siblings.get(db, bound_typevar)?;
                if *flipped && ty == Type::Dynamic(DynamicType::UnspecializedTypeVar) {
                    ordinary.get(db, bound_typevar)
                } else {
                    Some(ty)
                }
            }
            ApplySpecialization::ReturnCallables(replacements) => {
                replacements.get(&bound_typevar).copied().map(Type::TypeVar)
            }
            ApplySpecialization::Single(typevar, ty, _) => {
                if bound_typevar.is_same_typevar_as(db, *typevar) {
                    Some(*ty)
                } else {
                    None
                }
            }
            ApplySpecialization::WithBindings { specialization, .. } => {
                specialization.get(db, bound_typevar)
            }
        }
    }

    /// Convert this specialization mapping to a concrete specialization over its own generic context.
    pub(crate) fn as_specialization(self, db: &'db dyn Db) -> Option<Specialization<'db>> {
        match self {
            ApplySpecialization::Specialization { specialization, .. }
            | ApplySpecialization::TypeAlias(specialization) => Some(specialization),
            ApplySpecialization::Partial {
                generic_context, ..
            } => Some(
                generic_context.specialize(
                    db,
                    generic_context
                        .variables(db)
                        .map(|variable| self.get(db, variable).unwrap_or(Type::TypeVar(variable)))
                        .collect::<Vec<_>>(),
                ),
            ),
            ApplySpecialization::ReturnCallables(_)
            | ApplySpecialization::Single(..)
            | ApplySpecialization::ArgumentHint { .. } => None,
            ApplySpecialization::WithBindings { specialization, .. } => {
                specialization.as_specialization(db)
            }
        }
    }
}

impl<'db> Type<'db> {
    pub(crate) fn substitute_one_typevar(
        self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        bound_typevar: BoundTypeVarInstance<'db>,
        replacement: Type<'db>,
        alias_policy: AliasPolicy,
    ) -> Type<'db> {
        self.apply_type_mapping(
            db,
            env,
            &TypeMapping::ApplySpecialization(ApplySpecialization::Single(
                bound_typevar,
                replacement,
                alias_policy,
            )),
            TypeContext::default(),
        )
    }
}

/// Tracks recursive inference separately for each pair of types and variance polarity.
type InferSpecializationVisitor<'db> = CycleDetector<
    'db,
    InferSpecialization<'db>,
    InferSpecialization<'db>,
    Result<(), SpecializationError<'db>>,
    1,
>;

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
struct InferSpecialization<'db> {
    formal: Type<'db>,
    actual: Type<'db>,
    polarity: TypeVarVariance,
    generic_context: GenericContext<'db>,
}

impl<'db> InferSpecialization<'db> {
    /// Keep parameter positions and variances when abstracting a growing specialization.
    /// A variable can first become visible after moving through several recursive arguments.
    /// Each position has only four variances, so this still gives a finite recursion guard.
    fn type_identity(
        self,
        db: &'db dyn Db,
        ty: Type<'db>,
    ) -> (TypeIdentity<'db>, Box<[TypeVarVariance]>) {
        let identity = ty.to_type_identity(db);
        if matches!(identity, TypeIdentity::Other(_)) {
            return (identity, Box::default());
        }
        let env = ProgramEnvironment::from_program(self.generic_context.program(db));
        let specialization = match ty {
            Type::TypeAlias(alias) => alias.specialization(db),
            Type::Recursive(recursive) => recursive.arguments(db),
            _ => ty
                .class_specialization(db, &env)
                .map(|(_, specialization)| specialization),
        };
        let variances = specialization
            .into_iter()
            .flat_map(|specialization| specialization.types(db))
            .flat_map(|argument| {
                self.generic_context.variables(db).map(|typevar| {
                    argument
                        .variance_of(db, &env, typevar.identity(db))
                        .evaluate(db)
                })
            })
            .collect();
        (identity, variances)
    }
}

impl<'db> HasIdentity<'db> for InferSpecialization<'db> {
    type Id = (
        (TypeIdentity<'db>, Box<[TypeVarVariance]>),
        TypeVarVariance,
        (TypeIdentity<'db>, Box<[TypeVarVariance]>),
    );

    fn may_share_identity(&self, db: &'db dyn Db, other: &Self) -> bool {
        self.polarity == other.polarity
            && self.formal.may_share_type_identity(db, other.formal)
            && self.actual.may_share_type_identity(db, other.actual)
    }

    fn to_identity(&self, db: &'db dyn Db) -> Self::Id {
        (
            self.type_identity(db, self.formal),
            self.polarity,
            self.type_identity(db, self.actual),
        )
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, get_size2::GetSize, salsa::SalsaValue)]
enum InferenceStep<'db> {
    /// The pair contributes no bounds. Argument validation still checks compatibility.
    Skip,
    /// Use the assignability relation between the original types.
    Relate,
    /// Infer structurally, possibly after filtering disjoint union members.
    Structural(Type<'db>, Type<'db>),
}

/// Decide how to infer from these types without adding constraints to the caller's specialization.
/// Overloads can share this decision even when they accumulate different constraints.
#[expect(clippy::unnecessary_wraps, reason = "Salsa returns None during cycles")]
fn inference_step<'db>(
    db: &'db dyn Db,
    env: &ProgramEnvironment<'db>,
    generic_context: GenericContext<'db>,
    formal: Type<'db>,
    actual: Type<'db>,
) -> InferenceStep<'db> {
    #[salsa::tracked(returns(copy), cycle_result=|_, _, _, _, _, _| None, heap_size=ruff_memory_usage::heap_size)]
    fn cached_union_inference<'db>(
        db: &'db dyn Db,
        program: Program<'db>,
        generic_context: GenericContext<'db>,
        formal: Type<'db>,
        actual: Type<'db>,
    ) -> Option<InferenceStep<'db>> {
        let env = ProgramEnvironment::from_program(program);
        Some(compute(db, &env, generic_context, formal, actual))
    }

    fn compute<'db>(
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        generic_context: GenericContext<'db>,
        formal: Type<'db>,
        actual: Type<'db>,
    ) -> InferenceStep<'db> {
        let inferable = generic_context.inferable_typevars(db);
        // Keep alternative matches in one constraint set until all arguments have contributed
        // their evidence. Filtering either union first can discard an obligation or apply a
        // variable's bound to an argument member that matches a different formal member.
        // TypeVarTuple retains its existing inference path, as does direct gradual evidence:
        // `Any <= T | None` is unconditional and would lose the mapping `T = Any`.
        // Recursive aliases retain their unfolding path, which collects leaf evidence for
        // variables in types such as `Tree[T] = T | tuple[Tree[T]]`.
        if formal.resolve_type_alias(db).is_union()
            && !inferable
                .iter(db)
                .any(|typevar| typevar.is_typevartuple(db))
            && !SpecializationBuilder::requires_memberwise_union_inference(db, env, formal, actual)
        {
            return InferenceStep::Relate;
        }

        // Remove the union elements from `actual` that are not related to `formal`, and vice
        // versa.
        //
        // For example, if `formal` is `list[T]` and `actual` is `list[int] | None`, we want to
        // specialize `T` to `int`, and so ignore the `None`.
        //
        // Replace inferable variables with `Unknown` for this filter to avoid solving
        // specialization constraints separately for each actual union member. Inference below
        // uses the original formal type to determine the specialization and validate its bounds.
        //
        // If no elements survive, keep the original union: inferring from `Never` would discard
        // its type variables and skip the bound checks that reject the argument.
        let actual = if actual.resolve_type_alias(db).is_union() {
            let formal =
                formal.apply_specialization(db, generic_context.unknown_specialization(db, None));
            actual
                .discard_disjoint_union_elements(db, env, formal, inferable)
                .unless_all_disjoint(actual)
        } else {
            actual
        };
        // Ignore inferable variables' bounds when deciding which formal members can match.
        // `list[T]` must survive a comparison with `list[object]` even if `T: str`, so that
        // inference can report the bound violation. It can still be discarded when the
        // argument is `str | None`, since no specialization of `list[T]` can match it.
        let builder = ConstraintSetBuilder::new();
        let constraints = builder.unlimited();
        let formal = formal.filter_union(db, env, |element| {
            !element
                .apply_specialization(db, generic_context.unknown_specialization(db, None))
                .when_disjoint_from(db, env, actual, constraints, inferable)
                .is_always_satisfied(db, env, inferable)
        });

        InferenceStep::Structural(formal, actual)
    }

    match (formal, actual) {
        (Type::Dynamic(_), Type::NominalInstance(_) | Type::LiteralValue(_) | Type::Dynamic(_)) => {
            return InferenceStep::Skip;
        }
        // Nominal inference matches tuple elements or the formal class's type arguments.
        // Even a non-generic subclass of tuple can have a tuple shape. A literal
        // would retry this same step with its fallback instance.
        (Type::NominalInstance(instance), Type::NominalInstance(_) | Type::LiteralValue(_))
            if !instance.is_definition_generic(db)
                && instance.tuple_spec(db, env).is_none()
                && actual.as_literal_value().is_none_or(|literal| {
                    literal.fallback_instance(db, env).is_nominal_instance()
                }) =>
        {
            return InferenceStep::Skip;
        }
        _ => {}
    }

    if !formal.resolve_type_alias(db).is_union() && !actual.resolve_type_alias(db).is_union() {
        return InferenceStep::Structural(formal, actual);
    }

    // Recompute against the current provisional types while resolving a cycle.
    cached_union_inference(db, env.program(db), generic_context, formal, actual)
        .unwrap_or_else(|| compute(db, env, generic_context, formal, actual))
}

/// Performs type inference between parameter annotations and argument types, producing a
/// specialization of a generic function.
pub(crate) struct SpecializationBuilder<'db, 'c> {
    db: &'db dyn Db,
    env: &'c ProgramEnvironment<'db>,
    constraints: &'c ConstraintSetBuilder<'db>,
    generic_context: GenericContext<'db>,
    inferable: TypeVarSet<'db>,
    pending: ConstraintSet<'db, 'c>,
    types: LegacyTypeMappings<'db>,
}

/// The legacy mapping is usable only if no accepted relation was omitted in its entirety.
/// Missing evidence from one argument can make the other arguments' inferred types too narrow.
enum LegacyTypeMappings<'db> {
    Available(FxHashMap<BoundTypeVarIdentity<'db>, UnionAccumulator<'db>>),
    BudgetExceeded,
}

/// Correlated type-variable inference, together with the merged projection used by consumers
/// that still require a single specialization.
///
/// A `None` entry means no type was inferred for that variable. Defaults are applied only when a
/// consumer requests a specialization, after selecting its projection.
#[salsa::interned(debug, heap_size=ruff_memory_usage::heap_size)]
pub(crate) struct TypeVarInference<'db> {
    #[returns(copy)]
    pub(crate) generic_context: GenericContext<'db>,
    /// Inferred types in generic-context order. Multiple solutions are union-merged per variable,
    /// including fallback types from incomplete solution families. This projection loses
    /// correlations and completeness; `solutions` retains that information. When correlated
    /// solutions are unavailable, this holds the compatibility or diagnostic recovery mapping.
    /// For ParamSpec, we currently hold the first parameter-list.
    #[returns(deref)]
    merged_types: Box<[Option<Type<'db>>]>,
    #[returns(ref)]
    pub(crate) solutions: TypeVarInferenceSolutions<'db>,
}

// The Salsa heap is tracked separately.
impl get_size2::GetSize for TypeVarInference<'_> {}

impl<'db> TypeVarInference<'db> {
    /// Whether inference supplied a type for this variable, before applying defaults.
    pub(super) fn has_inferred_type(
        self,
        db: &'db dyn Db,
        typevar: BoundTypeVarIdentity<'db>,
    ) -> bool {
        self.generic_context(db)
            .variable_index(db, typevar)
            .is_some_and(|index| self.merged_types(db)[index].is_some())
    }

    /// Merge the alternatives into one closed specialization, discarding their correlations and
    /// completeness. Compatibility and diagnostic results use their recovery mapping.
    pub(crate) fn merged_specialization(self, db: &'db dyn Db) -> Specialization<'db> {
        #[salsa::tracked(
            returns(copy),
            cycle_initial=|db, _, _, inference: TypeVarInference<'db>| {
                inference.generic_context(db).unknown_specialization(db, None)
            },
            cycle_fn=|db, cycle: &salsa::Cycle, previous: &Specialization<'db>, current: Specialization<'db>, inference: TypeVarInference<'db>| {
                if cycle.iteration() <= crate::TAINTED_CYCLES {
                    current
                } else {
                    current
                        .merge_cycle_recovery(db, *previous)
                        .unwrap_or_else(|| inference.generic_context(db).unknown_specialization(db, None))
                }
            }
        )]
        fn merged_specialization_inner<'db>(
            db: &'db dyn Db,
            inference: TypeVarInference<'db>,
        ) -> Specialization<'db> {
            inference.merged_specialization_with(db, |_, _| None)
        }

        merged_specialization_inner(db, self)
    }

    /// Project the merged inference result into a specialization with explicit handling for each
    /// type variable. Alternatives are merged before applying defaults or the projection hook.
    ///
    /// The hook receives the type variable and its inferred type, if any. Returning `Some` overrides
    /// the projection for that variable. Returning `None` uses the inferred type if present,
    /// otherwise the type variable's default.
    pub(crate) fn merged_specialization_with(
        self,
        db: &'db dyn Db,
        mut choose: impl FnMut(BoundTypeVarInstance<'db>, Option<Type<'db>>) -> Option<Type<'db>>,
    ) -> Specialization<'db> {
        let types = self
            .generic_context(db)
            .variables(db)
            .zip(self.merged_types(db).iter().copied())
            .map(|(typevar, inferred)| choose(typevar, inferred).or(inferred));

        self.generic_context(db).specialize_recursive(db, types)
    }
}

/// The alternatives retained when solving the pending constraints, before merging each
/// variable's inferred types.
///
/// These describe the constraints recorded in `SpecializationBuilder::pending`. Argument inference
/// can simplify argument and parameter types first: for example, it drops `None` when comparing
/// `list[int] | None` with `list[T]`. A complete solve of the resulting constraints does not imply
/// that the original argument is assignable to the parameter.
///
/// Each alternative stores bindings in the generic context's variable order, with `None` when
/// no evidence selects a type. References to inferable variables are resolved within each path,
/// without applying defaults. A binding is unresolved if it depends on missing evidence or a
/// cycle; references to outer, non-inferable variables preserve their identity.
///
/// Completeness means all retained paths were solved without budget-exhaustion fallback, not
/// that every variable has a resolved binding. Defaults are applied only when a consumer creates
/// a specialization.
///
/// If a retained path exhausts its budget, the family is incomplete even if its siblings were
/// solved without fallback. Such a family cannot be treated as an exhaustive account of the
/// constraint set's specializations.
#[derive(Clone, Debug, Eq, Hash, PartialEq, get_size2::GetSize, salsa::SalsaValue)]
pub(crate) enum TypeVarInferenceSolutions<'db> {
    /// The sole solution is already stored in `merged_types`, and every present binding is resolved.
    Single,
    /// Correlated alternatives, none relying on budget-exhaustion fallback. A sole solution is
    /// retained here when it has unresolved bindings or differs from the merged projection.
    Alternatives(Box<[Box<[Option<SolutionType<'db>>]>]>),
    /// Retained alternatives, including fallback bindings from budget-exhausted solutions.
    /// Siblings solved without fallback are kept, but the family as a whole is incomplete.
    Incomplete(Box<[Box<[Option<SolutionType<'db>>]>]>),
    /// Only a compatibility or diagnostic mapping is available, not correlated solutions.
    Unavailable(TypeVarInferenceFallback),
}

impl TypeVarInferenceSolutions<'_> {
    /// Whether the solver returned a complete set of alternatives without fallback.
    pub(crate) fn is_complete(&self) -> bool {
        matches!(self, Self::Single | Self::Alternatives(_))
    }
}

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, get_size2::GetSize, salsa::SalsaValue)]
pub(crate) enum TypeVarInferenceFallback {
    Unconstrained,
    TypeVarTuple,
    Unsatisfiable,
    BudgetExceeded,
}

/// An owned projection before allocating a cached inference result. Correlated callers retain
/// `SolutionPaths`; merged-only callers use `()` and never allocate an alternative family.
struct PendingInference<'db, T> {
    merged_types: FxHashMap<BoundTypeVarIdentity<'db>, Type<'db>>,
    solutions: Result<T, TypeVarInferenceFallback>,
}

/// The available solutions of a constraint set, or evidence for why it is unsatisfiable.
///
/// Failed paths can occur alongside valid paths, but their declaration failures matter only when
/// every path is rejected. Preserve that evidence exclusively for unsatisfiable constraint sets.
/// Per-variable budget exhaustion retains fallback bindings and completeness information. If
/// collecting the whole relation exceeds a limit, no partial family is available for projection.
enum ConstraintSetAnalysis<'db> {
    Unsatisfiable(SmallVec<[ConstraintFailure<'db>; 1]>),
    Unconstrained,
    Constrained(SolutionPaths<'db>),
    /// A collection or result limit was exceeded. No partial family is safe to project.
    BudgetExceeded,
}

impl<'db> ConstraintSetAnalysis<'db> {
    /// Reports why a type variable's declared bound or constraints cannot be satisfied.
    ///
    /// Paths whose lower bounds violate the same declared upper bound in a contravariant position
    /// are combined into an intersection. For example, paths rejecting `int` and `bool` for
    /// `T: bytes` report `bool`, their intersection.
    ///
    /// The inference API returns at most one declaration error per relation. Failures involving
    /// declared constraints describe alternatives across paths, so only the first path's evidence
    /// is reported. Intersecting rejected lower bounds could produce a type that satisfies the
    /// constraints. Invariant paths and failures involving different declarations or type variables
    /// also report only the first failure.
    fn specialization_error(
        &self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
    ) -> Option<SpecializationError<'db>> {
        let Self::Unsatisfiable(failures) = self else {
            return None;
        };

        let first = failures.first()?;
        // TODO: Rank incompatible failures by their diagnostic usefulness, or report them
        // separately.
        let mut error = first.error.clone();
        if failures.len() < 2 || first.variance != TypeVarVariance::Contravariant {
            return Some(error);
        }

        let SpecializationError::MismatchedBound { argument, .. } = &mut error else {
            return Some(error);
        };

        let lower_bounds = failures.iter().map(|failure| {
            if failure.variance != first.variance
                || failure.error.bound_typevar() != first.error.bound_typevar()
            {
                return None;
            }
            match &failure.error {
                SpecializationError::MismatchedBound { argument, .. } => Some(*argument),
                SpecializationError::MismatchedConstraint { .. } => None,
            }
        });
        if lower_bounds.clone().all(|bound| bound.is_some()) {
            *argument = IntersectionType::bounded_from_elements(db, env, lower_bounds.flatten())
                .unwrap_or(*argument);
        }
        Some(error)
    }
}

/// A declared type-variable bound or constraint rejected while solving one alternative.
///
/// The variance identifies whether rejected lower-bound evidence can be combined across paths.
struct ConstraintFailure<'db> {
    error: SpecializationError<'db>,
    variance: TypeVarVariance,
}

/// Returns the directional comparisons required by this comparison's polarity.
///
/// A covariant comparison requires `actual <= formal`, a contravariant comparison requires
/// `formal <= actual`, and an invariant comparison requires both. Bivariant comparisons add
/// no constraints.
fn relation_directions<T: Copy>(
    formal: T,
    actual: T,
    polarity: TypeVarVariance,
) -> impl Iterator<Item = (T, T)> {
    [
        (!polarity.is_contravariant()).then_some((actual, formal)),
        (!polarity.is_covariant()).then_some((formal, actual)),
    ]
    .into_iter()
    .flatten()
}

impl<'db, 'c> SpecializationBuilder<'db, 'c> {
    pub(crate) fn new(
        db: &'db dyn Db,
        env: &'c ProgramEnvironment<'db>,
        constraints: &'c ConstraintSetBuilder<'db>,
        generic_context: GenericContext<'db>,
    ) -> Self {
        Self {
            db,
            env,
            constraints,
            generic_context,
            inferable: generic_context.inferable_typevars(db),
            pending: ConstraintSet::always(constraints),
            types: LegacyTypeMappings::Available(FxHashMap::default()),
        }
    }

    /// Adds a constraint set to the pending specialization and projects its valid solutions into
    /// the legacy type mappings.
    pub(crate) fn add_constraint_set(
        &mut self,
        set: ConstraintSet<'db, 'c>,
    ) -> Result<(), SpecializationError<'db>> {
        self.infer_from_constraint_set(set)
    }

    /// Build a merged specialization, using a caller-provided hook to select the solution for
    /// each typevar. This compatibility API discards correlations and solving completeness.
    ///
    /// The `choose` hook is called for each typevar on the generic context with the typevar's
    /// explicit lower and upper bounds.
    /// Unmapped typevars receive `None` for their bounds and fall back to their default
    /// specialization if an alternative default type is not chosen.
    ///
    /// The hook should return `Some(ty)` to use `ty` as the specialization for this typevar, or
    /// `None` to use the inferred type unchanged.
    pub(crate) fn build_merged_with(
        &mut self,
        mut choose: impl FnMut(
            BoundTypeVarInstance<'db>,
            Option<&CandidateTypeVarSolution<'db>>,
        ) -> Option<Type<'db>>,
    ) -> Specialization<'db> {
        let db = self.db;
        let mut choose_solution = |typevar, bounds: Option<&CandidateTypeVarSolution<'db>>| {
            choose(typevar, bounds).map(PathBoundSolution::Solved)
        };
        let inference = self
            .solve_pending_projection(&mut choose_solution, |builder, choose| {
                builder.pending.try_fold_solutions(
                    db,
                    builder.env,
                    builder.inferable,
                    SolutionBudget::default(),
                    |_variance, path_bound| {
                        let outcome = choose(path_bound.bound_typevar, Some(path_bound))
                            .unwrap_or_else(|| {
                                CandidateSolutions::default_solve(
                                    db,
                                    builder.env,
                                    builder.constraints,
                                    path_bound,
                                )
                            });
                        // Only this explicitly merged projection accepts fallback bindings as
                        // ordinary types. Correlated inference retains their incomplete outcome.
                        match outcome {
                            PathBoundSolution::BudgetExceeded { fallback } => fallback
                                .map_or(PathBoundSolution::Unsolved, PathBoundSolution::Solved),
                            outcome => outcome,
                        }
                    },
                    PendingInference {
                        merged_types: FxHashMap::default(),
                        solutions: Ok(()),
                    },
                    |mut inference, solution, budget| {
                        for binding in solution {
                            budget.charge_type(db, binding.solution)?;
                        }
                        builder.merge_solution(&mut inference.merged_types, solution);
                        Ok(inference)
                    },
                )
            })
            .unwrap_or_else(|()| {
                self.compatibility_inference_with(
                    TypeVarInferenceFallback::Unsatisfiable,
                    &mut choose_solution,
                )
            });
        let types = self
            .generic_context
            .variables_inner(db)
            .iter()
            .map(|(identity, parameter)| {
                inference
                    .merged_types
                    .get(identity)
                    .copied()
                    .or_else(|| choose(parameter.variable, None))
            });
        self.generic_context.specialize_recursive(db, types)
    }

    /// Build correlated type-variable inference, preserving missing evidence and incomplete
    /// solutions. The hook must retain whether an override is only a fallback.
    ///
    /// Returns an error if the call-wide pending constraints are unsatisfiable.
    pub(crate) fn build_inference_with(
        &mut self,
        report_diagnostics: ReportDiagnostics,
        mut choose: impl FnMut(
            BoundTypeVarInstance<'db>,
            Option<&CandidateTypeVarSolution<'db>>,
        ) -> Option<PathBoundSolution<'db>>,
    ) -> Result<TypeVarInference<'db>, Vec<SpecializationError<'db>>> {
        self.solve_pending_with(SolutionBudget::default(), report_diagnostics, &mut choose)
    }

    /// Build a diagnostic specialization after the call-wide constraints were unsatisfiable.
    ///
    /// Each argument relation is solved independently, then its solutions are merged into the
    /// legacy type map. This preserves enough information to report the conflicting arguments
    /// even when a migrated inference path only populated `pending`.
    pub(crate) fn build_diagnostic_inference_with(
        &mut self,
        argument_relations: impl IntoIterator<Item = (Type<'db>, Type<'db>)>,
        mut choose: impl FnMut(
            BoundTypeVarInstance<'db>,
            Option<&CandidateTypeVarSolution<'db>>,
        ) -> Option<PathBoundSolution<'db>>,
    ) -> TypeVarInference<'db> {
        let db = self.db;
        for (formal, actual) in argument_relations {
            // Once a relation exceeds the budget, later arguments can't restore the mapping.
            if matches!(self.types, LegacyTypeMappings::BudgetExceeded) {
                break;
            }
            let Some(when) =
                self.constraint_for_relation(formal, actual, TypeVarVariance::Covariant)
            else {
                break;
            };
            let analysis = self.analyze_constraint_set(when);
            if matches!(&analysis, ConstraintSetAnalysis::Unsatisfiable(failures) if failures.is_empty())
                && let Type::Union(actual_union) = actual.resolve_type_alias(db)
            {
                // An invalid member must reject the whole call, but other members can still
                // provide useful diagnostic evidence, such as `int` in `list[int] | None`.
                // Do not merge separate solutions of an already-rejected declaration: for
                // `T: (str, bytes)`, valid `str` and `bytes` members cannot be combined into T.
                // Keep that evidence out of `pending`, and never retry an exhausted relation.
                for actual in actual_union.elements(db) {
                    if matches!(self.types, LegacyTypeMappings::BudgetExceeded) {
                        break;
                    }
                    let Some(when) =
                        self.constraint_for_relation(formal, *actual, TypeVarVariance::Covariant)
                    else {
                        break;
                    };
                    let analysis = self.analyze_constraint_set(when);
                    self.project_for_legacy_fallback(&analysis);
                }
            }
            self.project_for_legacy_fallback(&analysis);
        }

        let inference =
            self.compatibility_inference_with(TypeVarInferenceFallback::Unsatisfiable, &mut choose);
        self.finish_inference(inference, SolutionBudget::default())
    }

    /// Builds a recovery mapping from the already accumulated per-relation solutions. This must
    /// not rerun the call-wide solver or present a merged legacy mapping as a correlated solution.
    fn compatibility_inference_with<T>(
        &mut self,
        reason: TypeVarInferenceFallback,
        choose: &mut impl FnMut(
            BoundTypeVarInstance<'db>,
            Option<&CandidateTypeVarSolution<'db>>,
        ) -> Option<PathBoundSolution<'db>>,
    ) -> PendingInference<'db, T> {
        let mut merged_types = self
            .solve_hash_map_with(self.generic_context, &mut |typevar, bounds| {
                choose(typevar, bounds).and_then(PathBoundSolution::as_type)
            });
        if reason == TypeVarInferenceFallback::Unsatisfiable {
            self.remove_expanding_cycles(&mut merged_types);
        }
        PendingInference {
            merged_types,
            solutions: Err(reason),
        }
    }

    fn typevar_inference(
        &self,
        types: &FxHashMap<BoundTypeVarIdentity<'db>, Type<'db>>,
        solutions: TypeVarInferenceSolutions<'db>,
    ) -> TypeVarInference<'db> {
        TypeVarInference::new(
            self.db,
            self.generic_context,
            self.types_in_context_order(types),
            solutions,
        )
    }

    fn types_in_context_order(
        &self,
        types: &FxHashMap<BoundTypeVarIdentity<'db>, Type<'db>>,
    ) -> Box<[Option<Type<'db>>]> {
        let db = self.db;
        self.generic_context
            .variables_inner(db)
            .keys()
            .map(|identity| types.get(identity).copied())
            .collect()
    }

    /// Solves the call once, retaining correlated alternatives and deriving their compatibility
    /// projection from the same bindings.
    fn solve_pending_with(
        &mut self,
        budget: SolutionBudget,
        report_diagnostics: ReportDiagnostics,
        choose: &mut impl FnMut(
            BoundTypeVarInstance<'db>,
            Option<&CandidateTypeVarSolution<'db>>,
        ) -> Option<PathBoundSolution<'db>>,
    ) -> Result<TypeVarInference<'db>, Vec<SpecializationError<'db>>> {
        let db = self.db;
        let mut specialization_errors = Vec::new();
        let inference = self.solve_pending_projection(choose, |builder, choose| {
            let solutions = builder.pending.solutions_with(
                db,
                builder.env,
                builder.inferable,
                budget,
                report_diagnostics,
                |_variance, path_bound| {
                    choose(path_bound.bound_typevar, Some(path_bound)).unwrap_or_else(|| {
                        CandidateSolutions::default_solve(
                            db,
                            builder.env,
                            builder.constraints,
                            path_bound,
                        )
                    })
                },
            )?;
            Ok(match solutions {
                Solutions::Unsatisfiable(solutions) => {
                    if report_diagnostics.is_yes() && let SolutionPaths::Complete(paths) = solutions {
                        specialization_errors = paths
                            .iter()
                            .flat_map(Solution::violations)
                            .filter_map(|violation| builder.constraint_failure_from_violation(violation))
                            .map(|failure| failure.error)
                            .collect();
                    }
                    SolutionProjection::Unsatisfiable
                }
                Solutions::Unconstrained => SolutionProjection::Unconstrained,
                Solutions::Constrained(solutions) => {
                    let mut merged_types = FxHashMap::default();
                    for solution in solutions.as_slice() {
                        builder.merge_solution(&mut merged_types, &solution.solved_typevars);
                    }

                    // Solving charges only present bindings, but context-aligned alternatives
                    // also allocate slots for unsolved variables. Bound those slots before
                    // allocating any arrays. A complete single solution can reuse `merged_types`;
                    // `finish_inference` checks its storage budget if resolution changes it.
                    let solutions = if matches!(&solutions, SolutionPaths::Complete(paths) if paths.len() == 1)
                        || solutions
                            .as_slice()
                            .len()
                            .checked_mul(builder.generic_context.len(db))
                            .is_some_and(|slots| slots <= budget.type_terms)
                    {
                        Ok(solutions)
                    } else {
                        // The merged projection is still valid when only alternative storage
                        // exceeds its limit.
                        Err(TypeVarInferenceFallback::BudgetExceeded)
                    };
                    SolutionProjection::Constrained(PendingInference {
                        merged_types,
                        solutions,
                    })
                }
            })
        })
        .map_err(|()| specialization_errors)?;

        Ok(self.finish_inference(inference, budget))
    }

    fn merge_solution(
        &self,
        types: &mut FxHashMap<BoundTypeVarIdentity<'db>, Type<'db>>,
        solution: &[TypeVarSolution<'db>],
    ) {
        let db = self.db;
        // TODO: Distinguish a ParamSpec binding lost to budget exhaustion from missing evidence.
        // Without that distinction, defaults can apply after budget exhaustion.
        for binding in solution {
            // TODO: Remove this shortcut once merging ParamSpec solution alternatives is supported.
            if binding.bound_typevar.is_paramspec(db) {
                types
                    .entry(binding.bound_typevar.identity(db))
                    .or_insert(binding.solution);
                continue;
            }
            types
                .entry(binding.bound_typevar.identity(db))
                .and_modify(|existing| {
                    *existing =
                        UnionType::from_two_elements(db, self.env, *existing, binding.solution);
                })
                .or_insert(binding.solution);
        }
    }

    /// Shares recovery and normalization between streaming merged projection and correlated
    /// solution collection. The projection decides which solved evidence it needs to retain.
    fn solve_pending_projection<T, Choose>(
        &mut self,
        choose: &mut Choose,
        project: impl FnOnce(
            &Self,
            &mut Choose,
        )
            -> Result<SolutionProjection<PendingInference<'db, T>>, ProjectionError>,
    ) -> Result<PendingInference<'db, T>, ()>
    where
        Choose: FnMut(
            BoundTypeVarInstance<'db>,
            Option<&CandidateTypeVarSolution<'db>>,
        ) -> Option<PathBoundSolution<'db>>,
    {
        let db = self.db;
        let generic_context = self.generic_context;
        // TODO: Move `TypeVarTuple` handling to the new constraint solver.
        if generic_context
            .variables(db)
            .any(|typevar| typevar.is_typevartuple(db))
        {
            return Ok(
                self.compatibility_inference_with(TypeVarInferenceFallback::TypeVarTuple, choose)
            );
        }

        // TODO: This projection / solve can be expensive for large-union collection-literal type
        // contexts. During the pending-constraint-set migration, pydantic and hydra-zen regressed
        // on empty dict literals with a context equivalent to
        // `dict[Hashable, pydantic_core.core_schema.CoreSchema]`. `CoreSchema` is a large union,
        // so the invariant `_VT@dict = CoreSchema` constraint expands to many lower-bound
        // constraints; combined with `_KT@dict = Hashable`, PathAssignments/SequentMap traversal
        // derives cross-typevar facts such as `TypedDictSchema <= _VT@dict <= Hashable`.
        //
        // See the `ty_micro[pydantic_core_schema_dict]` benchmark for a minimized reproducer.
        let mut inference = match project(self, choose) {
            Ok(SolutionProjection::Unsatisfiable) => return Err(()),
            Ok(SolutionProjection::Unconstrained) => {
                return Ok(self.compatibility_inference_with(
                    TypeVarInferenceFallback::Unconstrained,
                    choose,
                ));
            }
            Err(_) => {
                // A partial mapping may be narrower than the unvisited alternatives. Recover
                // without choosing a witness or repeating the exhausted traversal/construction.
                return Ok(PendingInference {
                    merged_types: self.unknown_type_mappings(generic_context),
                    solutions: Err(TypeVarInferenceFallback::BudgetExceeded),
                });
            }
            Ok(SolutionProjection::Constrained(inference)) => inference,
        };

        // Sequent-map transitivity can add relationships between inferable typevars to path
        // bounds. Those relationships are important while solving, but should not become recursive
        // specialization outputs when concrete bounds are available. (This is tested in "Generic
        // callable chains" in the call/function.md mdtest.)
        //
        // TODO: This is a solution-level projection. A more principled version would live in the
        // constraint-set solution extraction layer, taking an explicit domain of typevars to solve
        // for and existentially quantifying away the other typevars in that domain.
        for (identity, parameter) in generic_context.variables_inner(db) {
            if let Some(ty) = inference.merged_types.get_mut(identity) {
                *ty =
                    self.remove_inferable_typevar_artifacts_from_solution(parameter.variable, *ty);
            }
        }

        Ok(inference)
    }

    fn finish_inference(
        &self,
        inference: PendingInference<'db, SolutionPaths<'db>>,
        budget: SolutionBudget,
    ) -> TypeVarInference<'db> {
        let db = self.db;
        let generic_context = self.generic_context;
        let PendingInference {
            merged_types: types,
            solutions,
        } = inference;
        let solutions = match solutions {
            Ok(solutions) => solutions,
            Err(reason) => {
                return self
                    .typevar_inference(&types, TypeVarInferenceSolutions::Unavailable(reason));
            }
        };
        let complete = matches!(solutions, SolutionPaths::Complete(_));
        let single = complete && solutions.as_slice().len() == 1;

        // The compatibility projection must be cleaned after merging, independently of these
        // alternatives: a bare `U` survives on one path, but is removed from a merged `U | int`.
        let mut paths = Vec::with_capacity(solutions.as_slice().len());
        for mut path in solutions.into_vec() {
            path.solved_typevars.retain_mut(|binding| {
                if !generic_context.contains(db, binding.bound_typevar.identity(db)) {
                    return false;
                }
                binding.solution = self.remove_inferable_typevar_artifacts_from_solution(
                    binding.bound_typevar,
                    binding.solution,
                );
                true
            });
            let resolved = resolve_solution(db, self.env, self.inferable, &path.solved_typevars);
            let path_types: FxHashMap<_, _> = path
                .solved_typevars
                .iter()
                .zip(resolved)
                .map(|(binding, ty)| (binding.bound_typevar.identity(db), ty))
                .collect();
            if single
                && generic_context.variables_inner(db).keys().all(|identity| {
                    match (path_types.get(identity), types.get(identity)) {
                        (None, None) => true,
                        (Some(SolutionType::Resolved(resolved)), Some(merged)) => {
                            resolved == merged
                        }
                        _ => false,
                    }
                })
            {
                return self.typevar_inference(&types, TypeVarInferenceSolutions::Single);
            }
            if single && generic_context.len(db) > budget.type_terms {
                return self.typevar_inference(
                    &types,
                    TypeVarInferenceSolutions::Unavailable(
                        TypeVarInferenceFallback::BudgetExceeded,
                    ),
                );
            }
            paths.push(
                generic_context
                    .variables_inner(db)
                    .keys()
                    .map(|identity| path_types.get(identity).copied())
                    .collect(),
            );
        }

        let paths = paths.into_boxed_slice();
        let solutions = if complete {
            TypeVarInferenceSolutions::Alternatives(paths)
        } else {
            TypeVarInferenceSolutions::Incomplete(paths)
        };
        self.typevar_inference(&types, solutions)
    }

    fn has_expanding_cycle(
        &self,
        types: &FxHashMap<BoundTypeVarIdentity<'db>, Type<'db>>,
        identity: BoundTypeVarIdentity<'db>,
        ty: Type<'db>,
    ) -> bool {
        // Self references are not followed, so a cycle needs at least two pending mappings.
        if types.len() <= 1 {
            return false;
        }

        let db = self.db;
        match ty {
            // A bare `T = U` edge only replaces one typevar with another; it does not wrap the
            // replacement in additional structure and therefore cannot grow during repeated
            // specialization.
            Type::TypeVar(_) => false,
            // Unions and intersections are flattened and deduplicated as they are constructed.
            // A cyclic reference directly inside one can add elements but cannot create
            // unbounded nesting. Keep looking inside its elements for a genuinely embedded edge.
            Type::Union(union) => union
                .elements(db)
                .iter()
                .any(|element| self.has_expanding_cycle(types, identity, *element)),
            Type::Intersection(intersection) => intersection
                .iter_positive(db)
                .chain(intersection.iter_negative(db))
                .any(|element| self.has_expanding_cycle(types, identity, element)),
            _ => self.reaches_pending_typevar(types, identity, ty, identity, &RefCell::default()),
        }
    }

    fn reaches_pending_typevar(
        &self,
        types: &FxHashMap<BoundTypeVarIdentity<'db>, Type<'db>>,
        source: BoundTypeVarIdentity<'db>,
        ty: Type<'db>,
        target: BoundTypeVarIdentity<'db>,
        visited: &RefCell<FxHashSet<BoundTypeVarIdentity<'db>>>,
    ) -> bool {
        let db = self.db;
        any_over_type_including_alias_arguments(db, self.env, ty, |nested| {
            let Some(typevar) = nested.as_typevar() else {
                return false;
            };
            let dependency = typevar.identity(db);
            // Recursive specialization skips a typevar's own slot. Only references
            // through other mappings can recursively expand.
            if dependency == source || !self.generic_context.contains(db, dependency) {
                return false;
            }
            if dependency == target {
                return true;
            }
            if !visited.borrow_mut().insert(dependency) {
                return false;
            }
            types.get(&dependency).is_some_and(|ty| {
                self.reaches_pending_typevar(types, dependency, *ty, target, visited)
            })
        })
    }

    fn is_inferable_typevar_artifact(
        &self,
        target: BoundTypeVarInstance<'db>,
        ty: Type<'db>,
    ) -> bool {
        let db = self.db;
        let target = target.identity(db);
        ty.as_typevar().is_some_and(|typevar| {
            // Relationships across binding contexts can intentionally remap one generic context
            // onto another, as with constructor `self` annotations. Relationships across fresh
            // occurrences preserve an outer generic value through a recursive call. Synthetic
            // contexts do not identify a single source-level binding, so they are not safe to
            // project either.
            !matches!(target.binding_context(db), BindingContext::Synthetic(_))
                && typevar.is_inferable(db, self.inferable)
                && typevar.identity(db).shares_binding(target)
        })
    }

    /// Remove inferable type variables introduced by transitivity within the target's binding
    /// context while preserving intentional relationships to other generic contexts.
    pub(crate) fn remove_inferable_typevar_artifacts_from_solution(
        &self,
        target: BoundTypeVarInstance<'db>,
        ty: Type<'db>,
    ) -> Type<'db> {
        let db = self.db;
        match ty {
            Type::Intersection(intersection)
                if intersection
                    .iter_positive(db)
                    .any(|element| !self.is_inferable_typevar_artifact(target, element)) =>
            {
                intersection.map_positive(db, self.env, |element| {
                    if self.is_inferable_typevar_artifact(target, *element) {
                        Type::object()
                    } else {
                        *element
                    }
                })
            }
            Type::Union(union)
                if union
                    .elements(db)
                    .iter()
                    .any(|element| !self.is_inferable_typevar_artifact(target, *element)) =>
            {
                union.map(db, self.env, |element| {
                    if self.is_inferable_typevar_artifact(target, *element) {
                        Type::Never
                    } else {
                        self.remove_inferable_typevar_artifacts_from_solution(target, *element)
                    }
                })
            }
            _ => ty,
        }
    }

    fn solve_hash_map_with(
        &mut self,
        generic_context: GenericContext<'db>,
        choose: &mut impl FnMut(
            BoundTypeVarInstance<'db>,
            Option<&CandidateTypeVarSolution<'db>>,
        ) -> Option<Type<'db>>,
    ) -> FxHashMap<BoundTypeVarIdentity<'db>, Type<'db>> {
        let db = self.db;
        let LegacyTypeMappings::Available(types) = &mut self.types else {
            return self.unknown_type_mappings(generic_context);
        };
        generic_context
            .variables_inner(db)
            .iter()
            .filter_map(|(identity, GenericParameter { variable, .. })| {
                let mapped_ty = types
                    .get_mut(identity)
                    .map(|accumulator| accumulator.get_or_build(db, self.env));
                let chosen = match mapped_ty {
                    Some(mapped_ty) => {
                        // The legacy map has already merged its solutions and discarded their
                        // directional bounds. Treat the resulting mapping as an exact equality.
                        let candidate = CandidateTypeVarSolution::from_equivalence(
                            *variable,
                            mapped_ty,
                            self.inferable,
                        );
                        choose(*variable, Some(&candidate)).unwrap_or(mapped_ty)
                    }
                    None => choose(*variable, None)?,
                };
                // The legacy recovery map can retain a union of parameter lists. Keep the first
                // parameter list so argument validation reports the incompatible callbacks.
                let chosen = if variable.domain(db) == TypeVarDomain::ParameterSignature
                    && let Type::Union(union) = chosen
                {
                    *union.elements(db).first()?
                } else {
                    chosen
                };
                Some((*identity, chosen))
            })
            .collect()
    }

    /// Solving argument relations independently can introduce a cycle when their solutions are
    /// merged. For example, if `A = int | list[B]` and `B = A`, keep the independent evidence
    /// for `A` so we can still diagnose arguments that require an incompatible type.
    fn remove_expanding_cycles(&self, types: &mut FxHashMap<BoundTypeVarIdentity<'db>, Type<'db>>) {
        let db = self.db;
        // Check every binding against the original map so recovery is independent of iteration order.
        let mut replacements = Vec::new();
        for (&identity, parameter) in self.generic_context.variables_inner(db) {
            let Some(&ty) = types.get(&identity) else {
                continue;
            };
            let expands = |ty| self.has_expanding_cycle(types, identity, ty);
            if !expands(ty) {
                continue;
            }
            let replacement = if let Type::Union(union) = ty
                && let retained = union.filter(db, |element| !expands(*element))
                && !retained.is_never()
            {
                retained
            } else {
                parameter.variable.unknown_value(db, self.env)
            };
            replacements.push((identity, replacement));
        }
        types.extend(replacements);
    }

    fn unknown_type_mappings(
        &self,
        generic_context: GenericContext<'db>,
    ) -> FxHashMap<BoundTypeVarIdentity<'db>, Type<'db>> {
        let db = self.db;
        generic_context
            .variables_inner(db)
            .iter()
            .map(|(&identity, parameter)| {
                (identity, parameter.variable.unknown_value(db, self.env))
            })
            .collect()
    }

    fn insert_hash_map_type_mapping(
        &mut self,
        bound_typevar: BoundTypeVarInstance<'db>,
        ty: Type<'db>,
    ) {
        let db = self.db;
        let identity = bound_typevar.identity(db);
        let LegacyTypeMappings::Available(types) = &mut self.types else {
            return;
        };
        match types.entry(identity) {
            Entry::Occupied(mut entry) => {
                match bound_typevar.kind(db) {
                    TypeVarKind::LegacyParamSpec | TypeVarKind::Pep695ParamSpec => {
                        // TODO: The spec says that when a ParamSpec is used multiple times in a signature,
                        // the type checker can solve it to a common behavioral supertype. We don't
                        // implement that yet so in case there are multiple ParamSpecs, use the
                        // specialization from the first occurrence.
                        // https://github.com/astral-sh/ty/issues/1778
                        // https://github.com/astral-sh/ruff/pull/21445#discussion_r2591510145
                    }
                    TypeVarKind::LegacyTypeVarTuple | TypeVarKind::Pep695TypeVarTuple => {
                        // Repeated uses of a `TypeVarTuple` must have the same length, but the typing
                        // spec leaves the exact inference behavior unspecified. Merge equal-length
                        // candidates element-wise using unions.
                        // https://typing.python.org/en/latest/spec/generics.html#type-variable-tuple-equality
                        let accumulator = entry.get_mut();
                        let existing = accumulator.get_or_build(db, self.env);
                        if existing == ty {
                            return;
                        }
                        let Some(existing_tuple) = existing.exact_tuple_instance_spec(db) else {
                            return;
                        };
                        let Some(new_tuple) = ty.exact_tuple_instance_spec(db) else {
                            return;
                        };
                        if existing_tuple.len() != new_tuple.len() {
                            return;
                        }
                        let unioned = TupleSpecBuilder::from(existing_tuple.as_ref())
                            .union(db, self.env, &new_tuple)
                            .build();
                        *accumulator = UnionAccumulator::new(Type::tuple(TupleType::new(
                            db, self.env, &unioned,
                        )));
                    }
                    _ => {
                        entry.get_mut().add(db, self.env, ty);
                    }
                }
            }
            Entry::Vacant(entry) => {
                entry.insert(UnionAccumulator::new(ty));
            }
        }
    }

    pub(crate) fn inferred_type_is_assignable_to(
        &mut self,
        bound_typevar: BoundTypeVarIdentity<'db>,
        ty: Type<'db>,
    ) -> bool {
        let db = self.db;
        let LegacyTypeMappings::Available(types) = &mut self.types else {
            return false;
        };

        // An unsolved type variable is always compatible.
        types.get_mut(&bound_typevar).is_none_or(|inferred_ty| {
            inferred_ty
                .get_or_build(db, self.env)
                .is_assignable_to(db, self.env, ty)
        })
    }

    /// Add a type mapping for a bound typevar using the given variance to determine how the
    /// inferred type constrains the typevar.
    pub(crate) fn add_type_mapping(
        &mut self,
        bound_typevar: BoundTypeVarInstance<'db>,
        ty: Type<'db>,
        variance: TypeVarVariance,
    ) {
        self.insert_hash_map_type_mapping(bound_typevar, ty);
        self.insert_pending_type_mapping(bound_typevar, ty, variance);
    }

    fn insert_pending_type_mapping(
        &mut self,
        bound_typevar: BoundTypeVarInstance<'db>,
        ty: Type<'db>,
        variance: TypeVarVariance,
    ) {
        if self.pending.is_budget_exceeded() {
            return;
        }
        let constrain = match variance {
            TypeVarVariance::Covariant => ConstraintSet::constrain_typevar_lower_bound,
            TypeVarVariance::Contravariant => ConstraintSet::constrain_typevar_upper_bound,
            TypeVarVariance::Invariant => ConstraintSet::constrain_typevar_equivalence_bound,
            TypeVarVariance::Bivariant => return,
        };
        let constraint = constrain(
            self.db,
            self.env,
            self.constraints.with_budget(&ConstructionBudget::default()),
            ConstraintProvenance::INFERRED,
            self.inferable,
            bound_typevar,
            ty,
        );
        self.record_constraint_set(constraint);
    }

    /// Solves one relation without recording it or changing the legacy type mappings.
    fn analyze_constraint_set(&self, set: ConstraintSet<'db, 'c>) -> ConstraintSetAnalysis<'db> {
        let db = self.db;
        let preliminary_solver = CandidateSolutions::preliminary_solver(db, self.env);
        let solutions = set.solutions_with(
            db,
            self.env,
            self.inferable,
            SolutionBudget::default(),
            ReportDiagnostics::Yes,
            |_variance, path_bound| preliminary_solver(path_bound),
        );

        match solutions {
            Ok(Solutions::Unsatisfiable(solutions)) => {
                let failures = solutions
                    .as_slice()
                    .iter()
                    .flat_map(Solution::violations)
                    .filter_map(|violation| self.constraint_failure_from_violation(violation))
                    .collect();
                ConstraintSetAnalysis::Unsatisfiable(failures)
            }
            Ok(Solutions::Unconstrained) => ConstraintSetAnalysis::Unconstrained,
            Ok(Solutions::Constrained(solutions)) => ConstraintSetAnalysis::Constrained(solutions),
            Err(_) => ConstraintSetAnalysis::BudgetExceeded,
        }
    }

    /// Adds available solutions, including fallback bindings, to the legacy recovery mapping.
    /// Only accepted relations can contribute; omitted evidence makes precise recovery unsafe.
    fn project_for_legacy_fallback(&mut self, analysis: &ConstraintSetAnalysis<'db>) {
        if matches!(analysis, ConstraintSetAnalysis::BudgetExceeded) {
            self.types = LegacyTypeMappings::BudgetExceeded;
            return;
        }
        if matches!(self.types, LegacyTypeMappings::BudgetExceeded) {
            return;
        }
        let ConstraintSetAnalysis::Constrained(solutions) = analysis else {
            return;
        };

        for solution in solutions.as_slice() {
            for binding in &solution.solved_typevars {
                let solution = self.remove_inferable_typevar_artifacts_from_solution(
                    binding.bound_typevar,
                    binding.solution,
                );
                self.insert_hash_map_type_mapping(binding.bound_typevar, solution);
            }
        }
    }

    /// Converts a solver-reported solution violation into a diagnostic failure.
    fn constraint_failure_from_violation(
        &self,
        violation: &SolutionViolation<'db>,
    ) -> Option<ConstraintFailure<'db>> {
        let bound_typevar = violation.bound_typevar;
        if !bound_typevar.is_inferable(self.db, self.inferable) {
            return None;
        }

        let error = match &violation.kind {
            SolutionViolationKind::UpperBound(argument) => SpecializationError::MismatchedBound {
                bound_typevar,
                argument: (*argument)?,
            },
            SolutionViolationKind::Constraints {
                constraints,
                evidence,
            } => SpecializationError::MismatchedConstraint {
                bound_typevar,
                constraints: *constraints,
                evidence: evidence.clone(),
            },
        };
        Some(ConstraintFailure {
            error,
            variance: violation.variance,
        })
    }

    /// A cached relation can be compact in its original atom order but expand
    /// exponentially on import. Bound construction in this builder too.
    fn build_constraints<T>(
        &mut self,
        build: impl FnOnce(&Self, Construction<'_, 'c, 'db>) -> Result<T, ProjectionError>,
    ) -> Option<T> {
        // Even after exhaustion, later arguments can violate a declared bound or constraint.
        if self.pending.is_budget_exceeded()
            && self
                .generic_context
                .variables(self.db)
                .all(|var| var.typevar(self.db).is_simple(self.db))
        {
            return None;
        }
        let budget = ConstructionBudget::default();
        let result = build(self, self.constraints.with_budget(&budget));
        if result.is_err() {
            // Neither projection may use partial evidence from this call.
            self.pending = ConstraintSet::BudgetExceeded;
            self.types = LegacyTypeMappings::BudgetExceeded;
        }
        result.ok()
    }

    /// Has the conjunction of the constraints collected so far reduced to `never`?
    pub(super) fn is_trivially_never_satisfied(&self) -> bool {
        self.pending.is_trivially_never_satisfied()
    }

    pub(super) fn record_return_context(
        &mut self,
        return_ty: Type<'db>,
        expected: Type<'db>,
        provenance: ConstraintProvenance,
    ) {
        if !self.pending.is_budget_exceeded()
            && let Some(when) = self.build_constraints(|builder, constraints| {
                builder
                    .load_relation(return_ty, expected, provenance, constraints)
                    .check_budget()
            })
        {
            self.record_constraint_set(when);
        }
    }

    /// Records one relation in the call-wide constraint set.
    ///
    /// Generic unsatisfiability is retained in `pending` rather than reported as a misleading
    /// type-variable declaration error.
    fn record_constraint_set(&mut self, when: ConstraintSet<'db, 'c>) {
        let budget = ConstructionBudget::default();
        self.pending
            .intersect(self.db, self.constraints.with_budget(&budget), when);
        if self.pending.is_budget_exceeded() {
            self.types = LegacyTypeMappings::BudgetExceeded;
        }
    }

    /// Records a relation and projects its solutions into the legacy type mapping.
    ///
    /// Contextual preference checks, variadic inference, and recursive-specialization recovery
    /// require the projected mapping while processing the call.
    fn infer_from_constraint_set(
        &mut self,
        when: ConstraintSet<'db, 'c>,
    ) -> Result<(), SpecializationError<'db>> {
        let db = self.db;
        let analysis = self.analyze_constraint_set(when);
        self.record_constraint_set(when);
        if let Some(error) = analysis.specialization_error(db, self.env) {
            return Err(error);
        }
        self.project_for_legacy_fallback(&analysis);
        Ok(())
    }

    fn infer_relation(
        &mut self,
        formal: Type<'db>,
        actual: Type<'db>,
        polarity: TypeVarVariance,
    ) -> Result<(), SpecializationError<'db>> {
        let Some(when) = self.constraint_for_relation(formal, actual, polarity) else {
            return Ok(());
        };
        self.infer_from_constraint_set(when)
    }

    /// Returns the assignability constraints required by this comparison's polarity.
    fn constraint_for_relation(
        &mut self,
        formal: Type<'db>,
        actual: Type<'db>,
        polarity: TypeVarVariance,
    ) -> Option<ConstraintSet<'db, 'c>> {
        self.build_constraints(|builder, build| {
            relation_directions(formal, actual, polarity)
                .when_all(builder.db, build, |(source, target)| {
                    builder.load_relation(source, target, ConstraintProvenance::INFERRED, build)
                })
                .check_budget()
        })
    }

    fn load_relation(
        &self,
        source: Type<'db>,
        target: Type<'db>,
        provenance: ConstraintProvenance,
        constraints: Construction<'_, 'c, 'db>,
    ) -> ConstraintSet<'db, 'c> {
        let Some(owned) =
            source.inference_relation(self.db, self.env, target, self.inferable, provenance)
        else {
            return ConstraintSet::BudgetExceeded;
        };
        constraints.load(self.db, self.env, &owned)
    }

    /// Returns common protocol constraints for the `TypedDict` members of a union when every such
    /// member has the same constraints as their shared `Mapping[str, object]` fallback.
    fn common_typed_dict_protocol_constraints(
        &self,
        formal: Type<'db>,
        actual: UnionType<'db>,
    ) -> Option<ConstraintSet<'db, 'c>> {
        fn is_string_keyed_mapping<'db>(
            db: &'db dyn Db,
            env: &ProgramEnvironment<'db>,
            ty: Type<'db>,
        ) -> bool {
            let Type::NominalInstance(instance) = ty.resolve_type_alias(db) else {
                return false;
            };

            matches!(
                instance.class(db, env).known(db),
                Some(
                    KnownClass::Dict
                        | KnownClass::Mapping
                        | KnownClass::MutableMapping
                        | KnownClass::DefaultDict
                        | KnownClass::ChainMap
                        | KnownClass::OrderedDict
                )
            ) && instance
                .class(db, env)
                .into_generic_alias()
                .is_some_and(|alias| {
                    matches!(
                        alias.specialization(db).types(db),
                        [key, _] if key.resolve_type_alias(db) == KnownClass::Str.to_instance(db, env)
                    )
                })
        }

        fn collect_typed_dicts<'db>(
            db: &'db dyn Db,
            env: &ProgramEnvironment<'db>,
            ty: Type<'db>,
            resolving: &mut FxHashSet<Type<'db>>,
            completed: &mut FxHashMap<Type<'db>, bool>,
            typed_dicts: &mut FxOrderSet<Type<'db>>,
            other_types: &mut FxOrderSet<Type<'db>>,
        ) -> bool {
            let ty = ty.resolve_type_alias(db);
            if let Some(result) = completed.get(&ty) {
                return *result;
            }

            let result = match ty {
                Type::TypedDict(_) => {
                    typed_dicts.insert(ty);
                    true
                }
                Type::Union(union) => {
                    if !resolving.insert(ty) {
                        return false;
                    }
                    let result = union.elements(db).iter().all(|element| {
                        collect_typed_dicts(
                            db,
                            env,
                            *element,
                            resolving,
                            completed,
                            typed_dicts,
                            other_types,
                        )
                    });
                    resolving.remove(&ty);
                    result
                }
                Type::Intersection(intersection)
                    if intersection.negative(db).is_empty()
                        && intersection
                            .iter_positive(db)
                            .any(|element| element.resolve_type_alias(db).is_typed_dict())
                        && intersection.iter_positive(db).all(|element| {
                            let element = element.resolve_type_alias(db);
                            element.is_typed_dict()
                                || element
                                    == KnownClass::Dict
                                        .to_instance_unknown(db, env)
                                        .top_materialization(db, env)
                        }) =>
                {
                    // `isinstance(value, dict)` narrows a `TypedDict` to an intersection with
                    // `Top[dict[Unknown, Unknown]]`. Other conjuncts may contribute gradual
                    // constraints that the shared mapping would erase.
                    typed_dicts.insert(ty);
                    true
                }
                Type::Intersection(intersection)
                    if intersection.negative(db).is_empty()
                        && intersection
                            .iter_positive(db)
                            .any(|element| is_string_keyed_mapping(db, env, element))
                        && intersection.iter_positive(db).all(|element| {
                            let element = element.resolve_type_alias(db);
                            is_string_keyed_mapping(db, env, element)
                                || element
                                    == KnownClass::Dict
                                        .to_instance_unknown(db, env)
                                        .top_materialization(db, env)
                        }) =>
                {
                    // `isinstance(value, dict)` can also narrow a mapping to an intersection with
                    // `Top[dict[Unknown, Unknown]]`. Retain the full intersection so its original
                    // key and value constraints are preserved.
                    other_types.insert(ty);
                    true
                }
                Type::NominalInstance(_) if is_string_keyed_mapping(db, env, ty) => {
                    other_types.insert(ty);
                    true
                }
                _ => false,
            };
            completed.insert(ty, result);
            result
        }
        let db = self.db;

        let mut resolving = FxHashSet::default();
        let mut completed = FxHashMap::default();
        let mut typed_dicts = FxOrderSet::default();
        let mut other_types = FxOrderSet::default();
        let env = self.env;

        if !actual.elements(db).iter().all(|element| {
            collect_typed_dicts(
                db,
                env,
                *element,
                &mut resolving,
                &mut completed,
                &mut typed_dicts,
                &mut other_types,
            )
        }) {
            return None;
        }
        if typed_dicts.is_empty() {
            return None;
        }
        // Other protocols can observe key-specific or gradual evidence that the shared mapping
        // fallback erases; restrict mixed unions to the protocol used by dictionary constructors.
        if !other_types.is_empty()
            && !matches!(formal, Type::ProtocolInstance(protocol)
            if protocol.class_origin(db).is_some_and(|class| {
                class.is_known(db, KnownClass::SupportsKeysAndGetItem)
            }))
        {
            return None;
        }

        // Use the read-only `Mapping[str, object]` as the fallback rather than `dict[str, object]`.
        // The current constraint solver can consider mutable protocol constraints equivalent even
        // when a `TypedDict` preserves more precise correlations between its keys and values.
        let spec = &[KnownClass::Str.to_instance(db, env), Type::object()];
        let mapping = KnownClass::Mapping.to_specialized_instance(db, env, spec);
        let budget = ConstructionBudget::default();
        let constraints = self.constraints.with_budget(&budget);
        let load = |ty| self.load_relation(ty, formal, ConstraintProvenance::INFERRED, constraints);
        let mapping_when = load(mapping);
        // Logically equivalent constraints can still infer different solutions, such as `Any`
        // instead of `object`; preserve the original constraints when gradual evidence differs
        // or either solution collection exceeds its budget.
        let solutions = |when: ConstraintSet<'db, 'c>| {
            when.solutions_during_construction(db, env, self.inferable, &budget)
                .ok()
        };
        let mapping_solutions = solutions(mapping_when)?;
        for element in typed_dicts {
            let when = load(element);
            if !when
                .is_equivalent_to(db, env, mapping_when, self.inferable, &budget)
                .ok()?
                || solutions(when)? != mapping_solutions
            {
                return None;
            }
        }

        // Reuse one constraint for all equivalent TypedDicts, but retain each mapping arm's
        // original constraints.
        mapping_when
            .and(db, constraints, || {
                other_types.into_iter().when_all(db, constraints, load)
            })
            .check_budget()
            .ok()
    }

    /// Infer type mappings by comparing formal callable signatures against actual callables.
    ///
    /// Unsatisfiable relations are recorded in `pending`; only type-variable declaration failures
    /// are returned for immediate diagnosis.
    fn infer_from_callable_signature(
        &mut self,
        formal: CallableType<'db>,
        actual_callables: CallableTypes<'db>,
        polarity: TypeVarVariance,
    ) -> Result<(), SpecializationError<'db>> {
        let db = self.db;
        if !matches!(polarity, TypeVarVariance::Covariant) {
            let actual = actual_callables
                .map(|callable| callable.into_regular(db))
                .to_type(db, self.env);
            let formal = Type::Callable(formal.into_regular(db));
            return self.infer_relation(formal, actual, polarity);
        }

        let env = self.env;
        let formal_signature = formal.signatures(db);
        let compare = |builder: &mut Self, signatures: &[_]| {
            builder.build_constraints(|builder, constraints| {
                formal_signature
                    .when_constraint_set_assignable_from(
                        db,
                        env,
                        signatures,
                        constraints,
                        builder.inferable,
                    )
                    .check_budget()
            })
        };
        let formal_is_single_paramspec = formal_signature.is_single_paramspec().is_some();
        for actual_callable in &actual_callables {
            let signatures = actual_callable.signatures(db);
            if formal_is_single_paramspec {
                let Some(when) = compare(self, &signatures.overloads) else {
                    return Ok(());
                };
                self.infer_from_constraint_set(when)?;
            } else {
                // An overloaded actual callable is compatible if at least one overload matches.
                // Analyze every alternative without changing the builder; only accepted overloads
                // contribute mappings after their combined relation has been committed.

                let mut first_rejection = None;
                let mut accepted =
                    SmallVec::<[(ConstraintSet<'db, 'c>, ConstraintSetAnalysis<'db>); 1]>::new();
                for signature in &signatures.overloads {
                    let Some(when) = compare(self, std::slice::from_ref(signature)) else {
                        return Ok(());
                    };
                    let analysis = self.analyze_constraint_set(when);
                    match analysis {
                        rejected @ ConstraintSetAnalysis::Unsatisfiable(_) => {
                            first_rejection.get_or_insert(rejected);
                        }
                        analysis => accepted.push((when, analysis)),
                    }
                }

                let Some(((first, _), rest)) = accepted.split_first() else {
                    self.record_constraint_set(ConstraintSet::never(self.constraints));
                    return first_rejection
                        .and_then(|analysis| analysis.specialization_error(db, env))
                        .map_or(Ok(()), Err);
                };
                let Some(combined) = self.build_constraints(|_, constraints| {
                    rest.iter().try_fold(*first, |left, (right, _)| {
                        left.or(db, constraints, || *right).check_budget()
                    })
                }) else {
                    return Ok(());
                };

                // Retain every alternative that was not proved unsatisfiable. Solving the
                // combined TDD here would repeat their potentially expensive path traversals.
                self.record_constraint_set(combined);
                for (_, analysis) in accepted {
                    self.project_for_legacy_fallback(&analysis);
                }
            }
        }
        Ok(())
    }

    /// Infer type mappings for the specialization based on a given type and its declared type.
    pub(crate) fn infer(
        &mut self,
        formal: Type<'db>,
        actual: Type<'db>,
    ) -> Result<(), SpecializationError<'db>> {
        self.infer_map_impl(
            formal,
            actual,
            TypeVarVariance::Covariant,
            &InferSpecializationVisitor::new(Ok(())),
        )
    }

    /// Checks whether recursion or gradual evidence requires matching union members separately.
    ///
    /// The formal type limits which gradual types we look for in the actual type; we do not
    /// match corresponding positions to determine whether that evidence reaches a type variable.
    fn requires_memberwise_union_inference(
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        formal: Type<'db>,
        actual: Type<'db>,
    ) -> bool {
        let union = formal.resolve_type_alias(db);
        let has_nested_union = Cell::new(false);
        let instances = RefCell::new(FxOrderSet::default());

        // Only a base that appears in the formal type can contribute inherited gradual
        // evidence. Collect instances while checking for recursion, but look up their
        // classes only if we encounter a generic base of the argument. For example,
        // looking up the class of a tuple requires specializing it with its element types.
        let recursive = any_over_type_expanding_aliases(db, env, formal, |ty| {
            match ty {
                Type::Recursive(_) => return true,
                Type::Union(_) if ty != union => has_nested_union.set(true),
                Type::NominalInstance(_) | Type::ProtocolInstance(_) => {
                    instances.borrow_mut().insert(ty);
                }
                _ => {}
            }
            false
        });
        if recursive {
            return true;
        }

        // `Box[Any] <= Box[T | None] | int` loses the nested `Any` before reaching `T`, too.
        // Keep this compatibility case until relations preserve gradual evidence. A plain
        // `Box[T] | int` can infer `Any` directly, and a concrete `dict[str, Any]` arm must not
        // prevent inference from other members of an argument union.
        if has_nested_union.get()
            && Self::has_nested_gradual_evidence(
                db,
                env,
                &instances.into_inner(),
                actual,
                &RefCell::default(),
                &ActiveRecursionDetector::default(),
            )
        {
            return true;
        }

        let mut pending: SmallVec<[Type<'db>; 4]> = smallvec::smallvec![actual];
        let mut seen = FxHashSet::default();
        let mut seen_recursive_types = FxHashSet::default();
        while let Some(actual) = pending.pop() {
            if !seen.insert(actual) {
                continue;
            }
            match actual {
                Type::Dynamic(_) => return true,
                Type::TypeAlias(alias) => {
                    // Recursive aliases can grow their specialization on every expansion.
                    // An incomplete walk cannot establish that gradual evidence is absent.
                    if !seen_recursive_types.insert(actual.to_type_identity(db)) {
                        return true;
                    }
                    pending.push(alias.value_type(db));
                }
                Type::Recursive(recursive) => {
                    if !seen_recursive_types.insert(actual.to_type_identity(db)) {
                        return true;
                    }
                    pending.push(recursive.unfold(db, env).into_type());
                }
                Type::Union(union) => pending.extend(union.elements(db).iter().copied()),
                Type::Intersection(intersection) => pending.extend(intersection.iter_positive(db)),
                Type::NominalInstance(instance)
                    if instance
                        .class(db, env)
                        .iter_mro(db)
                        .any(|base| matches!(base, ClassBase::Any | ClassBase::Dynamic(_))) =>
                {
                    return true;
                }
                _ => {}
            }
        }
        false
    }

    fn has_nested_gradual_evidence(
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        instances: &FxOrderSet<Type<'db>>,
        actual: Type<'db>,
        seen_classes: &RefCell<FxHashSet<ClassType<'db>>>,
        active_classes: &ActiveRecursionDetector<ClassLiteral<'db>>,
    ) -> bool {
        let in_formal = |origin| {
            instances.iter().any(|ty| {
                ty.nominal_class(db, env)
                    .is_some_and(|class| class.class_literal(db) == origin)
            })
        };
        any_over_type_expanding_aliases(db, env, actual, |nested| match nested {
            Type::Dynamic(_) => true,
            Type::NominalInstance(instance) => {
                let class = instance.class(db, env);
                // Exact recursion adds no evidence, as when `str` inherits `Sequence[str]`.
                if !seen_classes.borrow_mut().insert(class) {
                    return false;
                }
                // A subtype can inherit gradual evidence without having explicit type arguments,
                // as in `class AnyBox(Box[Any])`. Base arguments can themselves contain subtypes.
                // Stop growing specializations such as `C[T](Box[C[list[T]]])` conservatively.
                active_classes.visit(
                    &class.class_literal(db),
                    || true,
                    || {
                        // The type visitor already checks this class's own arguments.
                        class.iter_mro(db).skip(1).any(|base| match base {
                            ClassBase::Any | ClassBase::Dynamic(_) => true,
                            ClassBase::Class(ClassType::Generic(base))
                                if in_formal(ClassLiteral::Static(base.origin(db))) =>
                            {
                                // Only bases present in the formal type can supply this evidence:
                                // `str` inheriting `Container[Any]` does not make it gradual here.
                                base.specialization(db).types(db).iter().any(|&ty| {
                                    Self::has_nested_gradual_evidence(
                                        db,
                                        env,
                                        instances,
                                        ty,
                                        seen_classes,
                                        active_classes,
                                    )
                                })
                            }
                            _ => false,
                        })
                    },
                )
            }
            _ => false,
        })
    }

    fn infer_map_impl(
        &mut self,
        formal: Type<'db>,
        actual: Type<'db>,
        polarity: TypeVarVariance,
        visitor: &InferSpecializationVisitor<'db>,
    ) -> Result<(), SpecializationError<'db>> {
        if formal == actual {
            return Ok(());
        }

        let comparison = InferSpecialization {
            formal,
            actual,
            polarity,
            generic_context: self.generic_context,
        };
        visitor.visit(self.db, comparison, || {
            self.infer_map_inner(formal, actual, polarity, visitor)
        })
    }

    /// Infer constraints for a pair already protected by `infer_map_impl`'s recursion guard.
    fn infer_map_inner(
        &mut self,
        formal: Type<'db>,
        actual: Type<'db>,
        polarity: TypeVarVariance,
        visitor: &InferSpecializationVisitor<'db>,
    ) -> Result<(), SpecializationError<'db>> {
        let db = self.db;
        // TODO: Eventually, the builder will maintain a constraint set, instead of a hash-map of
        // type mappings, to represent the specialization that we are building up. At that point,
        // this method will just need to compare `actual ≤ formal`, using constraint set
        // assignability, and AND the result into the constraint set we are building.
        //
        // To make progress on that migration, we use constraint set assignability whenever
        // possible when adding any new heuristics here. See the `Callable` clause below for an
        // example.

        let (formal, actual) =
            match inference_step(db, self.env, self.generic_context, formal, actual) {
                InferenceStep::Skip => return Ok(()),
                InferenceStep::Relate => return self.infer_relation(formal, actual, polarity),
                InferenceStep::Structural(formal, actual) => (formal, actual),
            };

        // Parameter-list inference extracts the actual signature's shape, including a
        // Concatenate tail. Argument validation separately checks the enclosing variance.
        let relation_polarity = if !polarity.is_covariant()
            && (any_over_type(db, self.env, formal, false, |ty| {
                ty.as_typevar().is_some_and(|typevar| {
                    typevar.is_paramspec(db)
                        && typevar
                            .without_paramspec_attr(db)
                            .is_inferable(db, self.inferable)
                })
            })
                // TODO: Apply full polarity once TypeVarTuple inference is migrated.
                || self
                    .inferable
                    .iter(db)
                    .any(|typevar| typevar.is_typevartuple(db)))
        {
            TypeVarVariance::Covariant
        } else {
            polarity
        };

        let exact = self.constraints.unlimited();
        match (formal, actual) {
            // Expand type aliases in the formal type.
            // This is necessary for solving generics like `def head[T](my_list: MyList[T]) -> T`.
            (Type::TypeAlias(alias), _) => {
                return self.infer_map_impl(alias.value_type(db), actual, polarity, visitor);
            }
            (Type::Recursive(recursive), _) => {
                return self.infer_map_impl(
                    recursive.unfold(db, self.env).into_type(),
                    actual,
                    polarity,
                    visitor,
                );
            }

            (Type::TypeForm(formal_typeform), Type::TypeForm(actual_typeform)) => {
                let variance = TypeVarVariance::Covariant.compose(polarity);
                return self.infer_map_impl(
                    formal_typeform.type_argument(db),
                    actual_typeform.type_argument(db),
                    variance,
                    visitor,
                );
            }

            (
                Type::TypeForm(formal_typeform),
                actual @ (Type::ClassLiteral(_) | Type::GenericAlias(_) | Type::SubclassOf(_)),
            ) => {
                let variance = TypeVarVariance::Covariant.compose(polarity);
                if let Some(actual_instance) = actual.to_instance_approximation(db, self.env) {
                    return self.infer_map_impl(
                        formal_typeform.type_argument(db),
                        actual_instance,
                        variance,
                        visitor,
                    );
                }
            }

            (Type::TypeForm(formal_typeform), Type::KnownInstance(actual_instance))
                if let Some(actual_argument) = actual_instance.type_form_argument(db, self.env) =>
            {
                let variance = TypeVarVariance::Covariant.compose(polarity);
                return self.infer_map_impl(
                    formal_typeform.type_argument(db),
                    actual_argument,
                    variance,
                    visitor,
                );
            }

            (Type::TypeForm(formal_typeform), Type::SpecialForm(actual_form)) => {
                let variance = TypeVarVariance::Covariant.compose(polarity);
                if let Some(actual_argument) = actual_form.type_form_argument(db, self.env) {
                    return self.infer_map_impl(
                        formal_typeform.type_argument(db),
                        actual_argument,
                        variance,
                        visitor,
                    );
                }
            }

            // Compatibility inference for TypeVarTuple, recursive aliases, and gradual union evidence.
            // Other unions use the complete relation above, before either disjointness filter.
            // TODO: Remove these heuristics once the solver handles the remaining inference cases.
            (Type::Union(formal_union), Type::Union(actual_union)) => {
                // First, if both formal and actual are unions, and precisely one formal union
                // element contains type variables, infer through that element after removing
                // actual elements already accepted without specializing the generic element.
                //
                // In particular, this handles cases like
                //
                // ```py
                // def f[T](t: T | None) -> T: ...
                // def g[T](t: T | int | None) -> T | int: ...
                //
                // def _(x: str | None):
                //     reveal_type(f(x))  # revealed: str
                //
                // def _(y: str | int | None):
                //     reveal_type(g(x))  # revealed: str | int
                // ```
                // The generic element can be composite, such as `Sequence[T]` in
                // `Sequence[T] | None`. Multiple generic elements still need a choice of which
                // one to match: `T | list[T]` against `int | list[int]` should infer `T = int`.
                let types_have_typevars = formal_union
                    .elements(db)
                    .iter()
                    .filter(|ty| ty.has_typevar(db, self.env));
                let Ok(generic_element) = types_have_typevars.exactly_one() else {
                    return Ok(());
                };
                // Composite members can infer ordinary type variables, but re-inferring `Self`
                // can widen the receiver's specialization, and variadic inference must preserve
                // the caller's parameter pack instead of widening it through another union arm.
                if !generic_element.is_type_var()
                    && any_over_type(db, self.env, *generic_element, false, |ty| {
                        ty.as_typevar().is_some_and(|typevar| {
                            typevar.typevar(db).is_self(db)
                                || typevar.is_paramspec(db)
                                || typevar.is_typevartuple(db)
                        })
                    })
                {
                    return Ok(());
                }
                if actual_union.elements(db).iter().any(|ty| ty.is_type_var()) {
                    return Ok(());
                }
                let remaining_actual =
                    actual_union.filter(db, |ty| !ty.is_subtype_of(db, self.env, formal));
                if remaining_actual.is_never() {
                    return Ok(());
                }
                // Recursive inference preserves the element's variance and type variable bounds.
                return self.infer_map_impl(*generic_element, remaining_actual, polarity, visitor);
            }
            (Type::Union(union_formal), _) => {
                if let Type::TypeVar(actual_typevar) = actual
                    && actual_typevar.is_inferable(db, self.inferable)
                {
                    let has_variadic = self
                        .inferable
                        .iter(db)
                        .any(|typevar| typevar.is_typevartuple(db));
                    if has_variadic {
                        // TODO:
                        // Variadic contexts still solve from legacy mappings. Projecting the relation
                        // here can choose a narrow TypeVar constraint before later arguments supply
                        // evidence for another, such as `str | None` instead of `Any`. Preserve the
                        // legacy union heuristics, including the whole-union mapping for invariance.
                        if matches!(polarity, TypeVarVariance::Invariant) {
                            self.add_type_mapping(actual_typevar, formal, polarity);
                            return Ok(());
                        }
                    } else {
                        return self.infer_relation(formal, actual, relation_polarity);
                    }
                }

                // Second, if the formal is a union, and the actual type is assignable to precisely
                // one union element, then we don't add any type mapping. This handles a case like
                //
                // ```py
                // def f[T](t: T | None) -> T: ...
                //
                // reveal_type(f(None))  # revealed: Unknown
                // ```
                //
                // without specializing `T` to `None`.
                if !actual.is_never() {
                    let assignable_elements = union_formal.elements(db).iter().filter(|ty| {
                        actual
                            .when_subtype_of(db, self.env, **ty, exact, self.inferable)
                            .is_always_satisfied(db, self.env, self.inferable)
                    });
                    if assignable_elements.exactly_one().is_ok() {
                        return Ok(());
                    }
                }

                let mut bound_typevars = union_formal
                    .elements(db)
                    .iter()
                    .filter_map(|ty| ty.as_typevar());

                // TODO:
                // Handling more than one bare typevar is something that we can't handle yet.
                if bound_typevars.nth(1).is_some() {
                    return Ok(());
                }

                // Finally, if there are no bare typevars, we try to infer type mappings by
                // checking against each union element. This handles cases like
                // ```py
                // def f[T](t: P[T] | Q[T]) -> T: ...
                //
                // reveal_type(f(P[str]()))  # revealed: str
                // reveal_type(f(Q[int]()))  # revealed: int
                // ```
                let mut elements: SmallVec<[_; 2]> = union_formal
                    .elements(db)
                    .iter()
                    .map(|formal_element| {
                        let matches = !actual
                            .when_assignable_to_owned(db, self.env, *formal_element, self.inferable)
                            .query(|_, when| when.is_never_satisfied(db, self.env, self.inferable));

                        (formal_element, matches)
                    })
                    .collect();

                // When assigning to a union, we only preserve matching union members. If there
                // are no members to which the source type is assignable, we preserve the entire
                // union for diagnostics.
                //
                // In the reverse direction, all union members must be assignable to the target type.
                if matches!(relation_polarity, TypeVarVariance::Covariant)
                    && elements.iter().any(|(_, matches)| *matches)
                {
                    elements.retain(|(_, matches)| *matches);
                }

                let mut first_error = None;
                let mut found_matching_element = false;
                for (formal_element, matches) in elements {
                    let result = self.infer_map_impl(*formal_element, actual, polarity, visitor);
                    if let Err(err) = result {
                        first_error.get_or_insert(err);
                    } else {
                        // The recursive call to `infer_map_impl` may succeed even if the actual type is
                        // not assignable to the formal element.
                        found_matching_element |= matches;
                    }
                }

                if !found_matching_element && let Some(error) = first_error {
                    return Err(error);
                }
            }

            (Type::TypeVar(bound_typevar), ty) | (ty, Type::TypeVar(bound_typevar))
                if bound_typevar.is_inferable(db, self.inferable) =>
            {
                match bound_typevar.typevar(db).bound_or_constraints(db, self.env) {
                    Some(TypeVarBoundOrConstraints::UpperBound(bound)) => {
                        if polarity.is_contravariant() {
                            // In a contravariant position, the formal type variable is a subtype of
                            // the actual type (`T <: ty`). Since we also have the upper bound
                            // constraint `T <: bound`, we just need to ensure that the intersection
                            // of `ty` and `bound` is non-empty. Since `Never` is always a valid
                            // intersection if the types are disjoint, we don't need to perform any
                            // check here.
                            self.add_type_mapping(
                                bound_typevar,
                                IntersectionType::from_two_elements(db, self.env, bound, ty),
                                polarity,
                            );
                            return Ok(());
                        }
                        if !ty
                            .when_assignable_to(db, self.env, bound, exact, self.inferable)
                            .is_always_satisfied(db, self.env, self.inferable)
                        {
                            return Err(SpecializationError::MismatchedBound {
                                bound_typevar,
                                argument: ty,
                            });
                        }
                        self.add_type_mapping(bound_typevar, ty, polarity);
                    }
                    Some(TypeVarBoundOrConstraints::Constraints(typevar_constraints)) => {
                        // Prefer an exact match first.
                        for constraint in typevar_constraints.elements(db) {
                            if ty == *constraint {
                                self.add_type_mapping(bound_typevar, ty, polarity);
                                return Ok(());
                            }
                        }

                        // If `ty` is itself a constrained TypeVar, check whether each
                        // of its constraints is equivalent to at least one constraint of
                        // the formal TypeVar. This handles the case where two TypeVars
                        // with identical constraint sets are used across function
                        // boundaries.
                        //
                        // We require equivalence rather than assignability to maintain
                        // soundness: constrained TypeVars allow narrowing via
                        // `isinstance` checks inside the function body, so a constraint
                        // that is a strict subtype (e.g. `bool` vs `int`) would allow
                        // the callee to return a widened type that violates the caller's
                        // constraint.
                        if let Type::TypeVar(actual_typevar) = ty.resolve_type_alias(db)
                            && let Some(TypeVarBoundOrConstraints::Constraints(actual_constraints)) =
                                actual_typevar
                                    .typevar(db)
                                    .bound_or_constraints(db, self.env)
                            && actual_constraints.is_subset_of(db, self.env, typevar_constraints)
                        {
                            self.add_type_mapping(bound_typevar, ty, polarity);
                            return Ok(());
                        }

                        for constraint in typevar_constraints.elements(db) {
                            let is_satisfied = if polarity.is_contravariant() {
                                constraint
                                    .when_assignable_to(db, self.env, ty, exact, self.inferable)
                                    .is_always_satisfied(db, self.env, self.inferable)
                            } else {
                                ty.when_assignable_to(
                                    db,
                                    self.env,
                                    *constraint,
                                    exact,
                                    self.inferable,
                                )
                                .is_always_satisfied(
                                    db,
                                    self.env,
                                    self.inferable,
                                )
                            };

                            if is_satisfied {
                                // For the old solver, we use the constraint itself as the mapped
                                // type, since the old solver's hash map stores solutions. For the
                                // new solver's pending constraint set, we store the type that
                                // matched against the constraint. This is especially important
                                // when the matched type is gradual, since it might match multiple
                                // constraints, and we need the constraint set to be able to reason
                                // about all of them.
                                self.insert_hash_map_type_mapping(bound_typevar, *constraint);
                                self.insert_pending_type_mapping(bound_typevar, ty, polarity);
                                return Ok(());
                            }
                        }
                        return Err(SpecializationError::MismatchedConstraint {
                            bound_typevar,
                            constraints: typevar_constraints,
                            evidence: if polarity.is_contravariant() {
                                ConstraintFailureEvidence::Upper(Box::new([ty]))
                            } else {
                                ConstraintFailureEvidence::Lower(ty)
                            },
                        });
                    }
                    _ => self.add_type_mapping(bound_typevar, ty, polarity),
                }
            }

            (Type::NominalInstance(_), Type::TypeVar(actual_typevar))
                if polarity.is_covariant()
                    && let Some(bound) = actual_typevar.typevar(db).upper_bound(db, self.env) =>
            {
                return self.infer_relation(formal, bound, relation_polarity);
            }

            (Type::Intersection(formal_intersection), _) => {
                // The actual type must be assignable to every (positive) element of the
                // formal intersection, so we must infer type mappings for each of them. (The
                // actual type must also be disjoint from every negative element of the
                // intersection, but that doesn't help us infer any type mappings.)
                for positive in formal_intersection.iter_positive(db) {
                    self.infer_map_impl(positive, actual, polarity, visitor)?;
                }
            }
            (_, Type::Intersection(actual_intersection))
                if polarity.is_covariant()
                    && let Ok(positive) = actual_intersection.iter_positive(db).exactly_one() =>
            {
                // Dropping negative elements upcasts the argument. In particular, truthiness
                // narrowing must not send a callable with a ParamSpec or TypeVarTuple through
                // the new solver, which does not support those variables yet.
                return self.infer_map_impl(formal, positive, polarity, visitor);
            }
            (_, Type::Intersection(actual_intersection)) => {
                // Use correlated constraints to keep alternative specializations separate. This
                // follows the TypeVar arm so a bare variable still receives the entire intersection.
                let Some(when) = self.constraint_for_relation(formal, actual, relation_polarity)
                else {
                    return Ok(());
                };
                let analysis = self.analyze_constraint_set(when);
                let is_gradual = |ty: Type<'db>| {
                    // `Type::is_fully_static` can miss `Any` in original function signatures. It also
                    // treats `Top[list[Any]]` as gradual, although its materializations are equal.
                    ty.bottom_materialization(db, self.env) != ty.top_materialization(db, self.env)
                };
                let use_legacy_inference = polarity.is_covariant()
                    && match &analysis {
                        // An unconditional relation may already have discarded gradual evidence.
                        ConstraintSetAnalysis::Unconstrained => true,
                        ConstraintSetAnalysis::Constrained(SolutionPaths::Complete(paths)) => paths
                            .iter()
                            .flat_map(|solution| &solution.solved_typevars)
                            .any(|binding| is_gradual(binding.solution)),
                        ConstraintSetAnalysis::Unsatisfiable(failures) => {
                            failures.iter().any(|failure| match &failure.error {
                                SpecializationError::MismatchedBound { argument, .. }
                                | SpecializationError::MismatchedConstraint {
                                    evidence: ConstraintFailureEvidence::Lower(argument),
                                    ..
                                } => is_gradual(*argument),
                                SpecializationError::MismatchedConstraint {
                                    evidence: ConstraintFailureEvidence::Upper(bounds),
                                    ..
                                } => bounds.iter().copied().any(is_gradual),
                                SpecializationError::MismatchedConstraint {
                                    evidence: ConstraintFailureEvidence::UpperUnknown,
                                    ..
                                } => false,
                            })
                        }
                        // Do not bypass exhausted budgets by retrying recursive inference.
                        ConstraintSetAnalysis::Constrained(SolutionPaths::BudgetExceeded(_))
                        | ConstraintSetAnalysis::BudgetExceeded => false,
                    };
                if use_legacy_inference {
                    // TODO: Remove this compatibility path once gradual materialization evidence
                    // is preserved (https://github.com/astral-sh/ruff/pull/28307). For example,
                    // `Any & Source[str] <= Source[T]` becomes unconditionally true, losing the
                    // `str` contribution. Inferring each positive separately retains that evidence.
                    // Inspecting inferred types also catches gradual specializations inherited
                    // through an MRO, which may not appear directly in the argument type.
                    let mut first_error = None;
                    let mut found_matching_element = false;
                    // One matching positive makes errors from other positives irrelevant;
                    // successful recursive inference alone does not establish assignability.
                    for positive in actual_intersection.iter_positive(db) {
                        if let Err(error) = self.infer_map_impl(formal, positive, polarity, visitor)
                        {
                            // TODO: Failed inference can modify both `self.types` and `self.pending`.
                            // Isolate alternatives before mutating shared state.
                            first_error.get_or_insert(error);
                        } else if !positive
                            .when_assignable_to(db, self.env, formal, exact, self.inferable)
                            .is_never_satisfied(db, self.env, self.inferable)
                        {
                            found_matching_element = true;
                        }
                    }
                    if !found_matching_element && let Some(error) = first_error {
                        return Err(error);
                    }
                } else {
                    self.record_constraint_set(when);
                    if let Some(error) = analysis.specialization_error(db, self.env) {
                        return Err(error);
                    }
                    self.project_for_legacy_fallback(&analysis);
                }
                return Ok(());
            }

            (
                Type::SubclassOf(formal_subclass),
                actual @ (Type::ClassLiteral(_)
                | Type::GenericAlias(_)
                | Type::SubclassOf(_)
                | Type::Union(_)),
            ) if let SubclassOfInner::Protocol(protocol) = formal_subclass.subclass_of() => {
                let formal_protocol = Type::ProtocolInstance(protocol);
                if let Type::Union(union) = actual {
                    for element in union.elements(db) {
                        self.infer_map_impl(
                            formal_protocol,
                            element.instance_type_for_meta_protocol(db, self.env),
                            polarity,
                            visitor,
                        )?;
                    }
                    return Ok(());
                }
                return self.infer_map_impl(
                    formal_protocol,
                    actual.instance_type_for_meta_protocol(db, self.env),
                    polarity,
                    visitor,
                );
            }

            (
                formal @ (Type::SubclassOf(_) | Type::GenericAlias(_)),
                Type::ClassLiteral(_)
                | Type::GenericAlias(_)
                | Type::SubclassOf(_)
                | Type::Union(_),
            ) if formal.is_generic_alias()
                || matches!(formal, Type::SubclassOf(subclass)
                    if matches!(subclass.subclass_of(), SubclassOfInner::Class(_))) =>
            {
                return self.infer_relation(formal, actual, relation_polarity);
            }

            (Type::SubclassOf(subclass_of), ty) | (ty, Type::SubclassOf(subclass_of))
                if let Some(type_var) = subclass_of.into_type_var()
                    && let Some(actual_instance) = ty.to_instance_approximation(db, self.env) =>
            {
                return self.infer_map_impl(
                    Type::TypeVar(type_var),
                    actual_instance,
                    polarity,
                    visitor,
                );
            }

            (
                formal @ (Type::NominalInstance(_) | Type::ProtocolInstance(_)),
                Type::LiteralValue(literal),
            ) => {
                // Retry specialization with the literal's fallback instance so literals can
                // contribute to generic inference for nominal and protocol formals.
                let actual_instance = literal.fallback_instance(db, self.env);
                return self.infer_map_impl(formal, actual_instance, polarity, visitor);
            }

            (
                formal @ (Type::NominalInstance(_) | Type::ProtocolInstance(_)),
                Type::KnownInstance(known_instance @ KnownInstanceType::Range { .. }),
            ) => {
                // `range(...)` is a known instance only to preserve its truthiness; use the
                // ordinary `range` instance when inferring through generic nominal/protocol types.
                return self.infer_map_impl(
                    formal,
                    known_instance.instance_fallback(db, self.env),
                    polarity,
                    visitor,
                );
            }

            (
                Type::NominalInstance(formal_instance),
                Type::KnownInstance(KnownInstanceType::MethodWrapper(wrapper)),
            ) if formal_instance
                .class(db, self.env)
                .is_known(db, wrapper.class(db)) =>
            {
                // The descriptor relation compares its wrapped callable with the nominal
                // annotation's `__func__`, retaining parameter and return type constraints.
                return self.infer_relation(formal, actual, relation_polarity);
            }

            (formal, Type::ProtocolInstance(actual_protocol)) => {
                if let Type::ProtocolInstance(formal_protocol) = formal
                    && let Some(actual_origin) = actual_protocol.materialized_origin(db)
                    && let Some(formal_origin) = formal_protocol.class_origin(db)
                {
                    // Materialized protocols cannot be replaced by their nominal origin: doing
                    // so would recover the original `Any` requirements. Infer from the complete
                    // interface when doing so is cycle-safe; otherwise use its nonrecursive
                    // requirements and leave full recursive compatibility to argument checking.
                    let Some(when) = self.build_constraints(|builder, constraints| {
                        let mut combined = ConstraintSet::always(constraints.builder);
                        for ((source, source_origin), (target, target_origin)) in
                            relation_directions(
                                (formal_protocol, formal_origin),
                                (actual_protocol, actual_origin),
                                relation_polarity,
                            )
                        {
                            let next = if source_origin
                                .is_subtype_of_class_literal(db, target_origin.class_literal(db))
                                || target.interface(db).has_only_finite_members(db)
                            {
                                builder.load_relation(
                                    Type::ProtocolInstance(source),
                                    Type::ProtocolInstance(target),
                                    ConstraintProvenance::INFERRED,
                                    constraints,
                                )
                            } else {
                                let Some(owned) = source
                                    .when_non_recursive_members_assignable_to_owned(
                                        db,
                                        target,
                                        builder.inferable,
                                    )?
                                else {
                                    return Ok(None);
                                };
                                constraints.load(db, builder.env, owned)
                            };
                            combined.intersect(db, constraints, next).check_budget()?;
                            if combined.is_trivially_never_satisfied() {
                                break;
                            }
                        }
                        Ok(Some(combined))
                    }) else {
                        return Ok(());
                    };
                    if let Some(when) = when {
                        return self.infer_from_constraint_set(when);
                    }
                }

                // Converting the actual protocol to its nominal origin makes the reversed
                // comparison impossible: a protocol cannot be assignable to a nominal class.
                if matches!(formal, Type::ProtocolInstance(_)) && !relation_polarity.is_covariant()
                {
                    return self.infer_relation(formal, actual, relation_polarity);
                }

                // TODO: This will only handle protocol classes that explicit inherit
                // from other generic protocol classes by listing it as a base class.
                // To handle classes that implicitly implement a generic protocol, we
                // will need to check the types of the protocol members to be able to
                // infer the specialization of the protocol that the class implements.
                if let Some(actual_nominal) = actual_protocol.nominal_origin_instance(db) {
                    return self.infer_map_impl(
                        formal,
                        Type::NominalInstance(actual_nominal),
                        polarity,
                        visitor,
                    );
                }
            }

            // Each alternative in a tuple union contributes constraints. The element-wise
            // tuple path below only accepts a single actual tuple, while the constraint solver
            // handles the entire union. Variadic type parameters still require legacy inference.
            (formal @ Type::NominalInstance(formal_instance), actual @ Type::Union(_))
                if formal_instance.tuple_spec(db, self.env).is_some()
                    && !self
                        .inferable
                        .iter(db)
                        .any(|typevar| typevar.is_typevartuple(db)) =>
            {
                return self.infer_relation(formal, actual, relation_polarity);
            }

            // Special case: `formal` and `actual` are both tuples.
            (Type::NominalInstance(formal), Type::NominalInstance(actual))
                if let Some(formal_tuple) = formal.tuple_spec(db, self.env)
                    && let Some(actual_tuple) = actual.tuple_spec(db, self.env) =>
            {
                if let TupleSpec::Variable(formal_variable) = &*formal_tuple
                    && let VariableSegment::TypeVarTuple(typevartuple) = formal_variable.variable()
                {
                    let formal_prefix_len = formal_variable.prefix_elements().len();
                    let formal_suffix_len = formal_variable.suffix_elements().len();
                    let (actual_prefix, packed, actual_suffix) = match &*actual_tuple {
                        TupleSpec::Fixed(actual) => {
                            let Some(middle_end) = actual.len().checked_sub(formal_suffix_len)
                            else {
                                return Ok(());
                            };
                            if middle_end < formal_prefix_len {
                                return Ok(());
                            }

                            let elements = actual.elements_slice();
                            (
                                &elements[..formal_prefix_len],
                                Type::heterogeneous_tuple(
                                    db,
                                    self.env,
                                    elements[formal_prefix_len..middle_end].iter().copied(),
                                ),
                                &elements[middle_end..],
                            )
                        }
                        TupleSpec::Variable(actual) => {
                            let actual_prefix_elements = actual.prefix_elements();
                            let actual_suffix_elements = actual.suffix_elements();
                            if actual_prefix_elements.len() < formal_prefix_len
                                || actual_suffix_elements.len() < formal_suffix_len
                            {
                                return Ok(());
                            }

                            let suffix_start = actual_suffix_elements.len() - formal_suffix_len;
                            (
                                &actual_prefix_elements[..formal_prefix_len],
                                Type::tuple(TupleType::mixed_with_segment(
                                    db,
                                    self.env,
                                    actual_prefix_elements[formal_prefix_len..].iter().copied(),
                                    actual.variable(),
                                    actual_suffix_elements[..suffix_start].iter().copied(),
                                )),
                                &actual_suffix_elements[suffix_start..],
                            )
                        }
                    };
                    let variance = TypeVarVariance::Covariant.compose(polarity);
                    for (formal_element, actual_element) in
                        formal_variable.prefix_elements().iter().zip(actual_prefix)
                    {
                        self.infer_map_impl(*formal_element, *actual_element, variance, visitor)?;
                    }
                    for (formal_element, actual_element) in
                        formal_variable.suffix_elements().iter().zip(actual_suffix)
                    {
                        self.infer_map_impl(*formal_element, *actual_element, variance, visitor)?;
                    }
                    self.add_type_mapping(typevartuple, packed, variance);
                    return Ok(());
                }

                let Some(most_precise_length) = formal_tuple.len().most_precise(actual_tuple.len())
                else {
                    return Ok(());
                };
                let Ok(formal_tuple) = formal_tuple.resize(db, self.env, most_precise_length)
                else {
                    return Ok(());
                };
                let Ok(actual_tuple) = actual_tuple.resize(db, self.env, most_precise_length)
                else {
                    return Ok(());
                };
                for (formal_element, actual_element) in formal_tuple
                    .iter_element_types(db)
                    .zip(actual_tuple.iter_element_types(db))
                {
                    let variance = TypeVarVariance::Covariant.compose(polarity);
                    self.infer_map_impl(formal_element, actual_element, variance, visitor)?;
                }
                return Ok(());
            }

            (Type::NominalInstance(formal_nominal), Type::NominalInstance(actual_nominal)) => {
                if let Some(formal_alias) = formal_nominal.class(db, self.env).into_generic_alias()
                {
                    let formal_origin = formal_alias.origin(db);
                    for base in actual_nominal.class(db, self.env).iter_mro(db) {
                        let ClassBase::Class(ClassType::Generic(base_alias)) = base else {
                            continue;
                        };
                        if formal_origin != base_alias.origin(db) {
                            continue;
                        }
                        let generic_context = formal_alias
                            .specialization(db)
                            .generic_context(db)
                            .variables(db);
                        let formal_specialization = formal_alias.specialization(db).types(db);
                        let base_specialization = base_alias.specialization(db).types(db);
                        for (typevar, formal_ty, base_ty) in itertools::izip!(
                            generic_context,
                            formal_specialization,
                            base_specialization
                        ) {
                            let variance =
                                polarity.compose_thunk(|| specialization_variance(db, typevar));
                            self.infer_map_impl(*formal_ty, *base_ty, variance, visitor)?;
                        }
                        return Ok(());
                    }
                }
            }

            (formal @ Type::ProtocolInstance(_), actual) => {
                // Common TypedDict constraints prove only `actual <= formal`. Contravariance
                // reverses that relation, while invariance additionally requires the reverse.
                if let Type::Union(actual_union) = actual
                    && matches!(relation_polarity, TypeVarVariance::Covariant)
                    && let Some(common) =
                        self.common_typed_dict_protocol_constraints(formal, actual_union)
                {
                    return self.infer_from_constraint_set(common);
                }
                return self.infer_relation(formal, actual, relation_polarity);
            }

            (formal @ Type::TypedDict(_), actual) => {
                return self.infer_relation(formal, actual, relation_polarity);
            }

            (Type::Callable(formal_callable), _) => {
                let Some(actual_callables) = actual.try_upcast_to_callable(db, self.env) else {
                    return Ok(());
                };
                self.infer_from_callable_signature(
                    formal_callable,
                    actual_callables,
                    relation_polarity,
                )?;
            }

            // Expand type aliases in the actual type.
            //
            // This is placed at the end of the match block to avoid expanding the type alias
            // when it can be matched directly against a type variable in the formal type,
            // e.g., `reveal_type(alias)` should reveal the type alias, not its value type.
            (formal, Type::TypeAlias(alias)) => {
                return self.infer_map_impl(formal, alias.value_type(db), polarity, visitor);
            }
            (formal, Type::Recursive(recursive)) => {
                return self.infer_map_impl(
                    formal,
                    recursive.unfold(db, self.env).into_type(),
                    polarity,
                    visitor,
                );
            }

            // TODO: Add more forms that we can structurally induct into: type[C], callables
            _ => {}
        }

        Ok(())
    }
}

#[derive(Clone, Debug, Eq, PartialEq, get_size2::GetSize, salsa::SalsaValue)]
pub(crate) enum SpecializationError<'db> {
    MismatchedBound {
        bound_typevar: BoundTypeVarInstance<'db>,
        argument: Type<'db>,
    },
    MismatchedConstraint {
        bound_typevar: BoundTypeVarInstance<'db>,
        constraints: TypeVarConstraints<'db>,
        evidence: ConstraintFailureEvidence<'db>,
    },
}

impl<'db> SpecializationError<'db> {
    pub(crate) fn bound_typevar(&self) -> BoundTypeVarInstance<'db> {
        match self {
            Self::MismatchedBound { bound_typevar, .. } => *bound_typevar,
            Self::MismatchedConstraint { bound_typevar, .. } => *bound_typevar,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    use crate::types::constraints::resolution::SolutionType::{Resolved, Unresolved};

    use ruff_db::files::system_path_to_file;
    use ruff_db::system::DbWithWritableSystem;
    use ruff_python_ast::name::Name;
    use ty_python_core::ProgramFile;

    use crate::db::tests::{TestDb, setup_db};
    use crate::place::global_symbol;

    fn create_typevars<'db, const N: usize>(
        db: &'db TestDb,
        names: [&'static str; N],
    ) -> [BoundTypeVarInstance<'db>; N] {
        let env = db.program_environment();
        names.map(|name| {
            BoundTypeVarInstance::synthetic(
                db,
                &env,
                Name::new_static(name),
                TypeVarVariance::Invariant,
            )
        })
    }

    fn exact_alternatives<'db, 'c, const N: usize>(
        db: &'db TestDb,
        constraints: &'c ConstraintSetBuilder<'db>,
        typevars: [BoundTypeVarInstance<'db>; N],
        alternatives: impl IntoIterator<Item = [Type<'db>; N]>,
    ) -> ConstraintSet<'db, 'c> {
        let env = db.program_environment();
        let constraints = constraints.unlimited();
        alternatives.into_iter().when_any(db, constraints, |types| {
            typevars
                .into_iter()
                .zip(types)
                .when_all(db, constraints, |(typevar, ty)| {
                    ConstraintSet::constrain_typevar_equivalence_bound(
                        db,
                        &env,
                        constraints,
                        ConstraintProvenance::INFERRED,
                        TypeVarSet::All,
                        typevar,
                        ty,
                    )
                })
        })
    }

    #[test]
    fn recursive_specialization_uses_concrete_peers_before_cycle_recovery() {
        let db = setup_db();
        let db = &db;
        let env = db.program_environment();
        let [a, b, c] = create_typevars(db, ["A", "B", "C"]);
        // C = object forces A = ~B | C and B = A to both be object.
        let a_value = UnionType::from_two_elements(
            db,
            &env,
            Type::TypeVar(b).negate(db, &env),
            Type::TypeVar(c),
        );
        let bindings = [(a, a_value), (b, Type::TypeVar(a)), (c, Type::object())];
        for order in bindings.into_iter().permutations(3) {
            let vars = order.iter().map(|(var, _)| *var);
            let context = GenericContext::from_typevar_instances(db, &env, vars);
            let result = context.specialize_recursive(db, order.iter().map(|(_, ty)| Some(*ty)));
            assert_eq!(result.types(db), [Type::object(); 3]);
        }
    }

    #[test]
    fn recursive_specialization_preserves_bounds_on_indirect_aliases() {
        let db = setup_db();
        let db = &db;
        let env = db.program_environment();
        let [a, b, c, d] = create_typevars(db, ["A", "B", "C", "D"]);
        let int = KnownClass::Int.to_instance(db, &env);
        let d =
            d.map_bound_or_constraints(db, |_| Some(TypeVarBoundOrConstraints::UpperBound(int)));
        // A and B form a cycle. The only bound comes from D, through C.
        let bindings = [(a, b), (b, a), (c, b), (d, c)];
        for order in bindings.into_iter().permutations(4) {
            let vars = order.iter().map(|(var, _)| *var);
            let context = GenericContext::from_typevar_instances(db, &env, vars);
            let result = context
                .specialize_recursive(db, order.iter().map(|(_, ty)| Some(Type::TypeVar(*ty))));
            assert_eq!(result.types(db), [Type::TypeVar(d); 4]);
        }
    }

    #[test]
    fn recursive_specialization_preserves_independent_bindings_on_a_cycle() {
        let db = setup_db();
        let db = &db;
        let env = db.program_environment();
        let variables @ [a, b, independent] = create_typevars(db, ["A", "B", "C"]);
        let context = GenericContext::from_typevar_instances(db, &env, variables);
        let int = KnownClass::Int.to_instance(db, &env);
        // A = ~B and B = A have no fixed point.
        let types = [Type::TypeVar(b).negate(db, &env), Type::TypeVar(a), int];
        let specialization = context.specialize_recursive(db, types.map(Some));
        assert_eq!(specialization.get(db, b), Some(Type::unknown()));
        assert_eq!(specialization.get(db, independent), Some(int));
    }

    #[test]
    fn inference_preserves_correlated_alternatives() -> anyhow::Result<()> {
        let db = setup_db();
        let db = &db;
        let env = db.program_environment();
        let typevars = create_typevars(db, ["T", "U"]);
        let context = GenericContext::from_typevar_instances(db, &env, typevars);
        let int = KnownClass::Int.to_instance(db, &env);
        let str = KnownClass::Str.to_instance(db, &env);
        let union = UnionType::from_two_elements(db, &env, int, str);

        for alternatives in [[[int, str], [str, int]], [[str, int], [int, str]]] {
            let constraints = ConstraintSetBuilder::new();
            let mut builder = SpecializationBuilder::new(db, &env, &constraints, context);
            builder.record_constraint_set(exact_alternatives(
                db,
                &constraints,
                typevars,
                alternatives,
            ));

            let inference = builder
                .build_inference_with(ReportDiagnostics::Yes, |_, _| None)
                .map_err(|_| anyhow::anyhow!("expected satisfiable alternatives"))?;
            let TypeVarInferenceSolutions::Alternatives(paths) = inference.solutions(db) else {
                anyhow::bail!(
                    "expected complete alternatives, got {:?}",
                    inference.solutions(db)
                );
            };
            assert_eq!(
                paths.iter().map(AsRef::as_ref).collect::<FxHashSet<_>>(),
                FxHashSet::from_iter([
                    [Some(Resolved(int)), Some(Resolved(str))].as_slice(),
                    [Some(Resolved(str)), Some(Resolved(int))].as_slice(),
                ])
            );

            // Only the explicit merged projection admits the crossed pairings.
            for ty in inference.merged_specialization(db).types(db) {
                assert!(ty.is_equivalent_to(db, &env, union));
            }
        }
        Ok(())
    }

    #[test]
    fn incomplete_inference_preserves_complete_siblings() -> anyhow::Result<()> {
        let db = setup_db();
        let db = &db;
        let env = db.program_environment();
        let typevars @ [t, _] = create_typevars(db, ["T", "U"]);
        let context = GenericContext::from_typevar_instances(db, &env, typevars);
        let int = KnownClass::Int.to_instance(db, &env);
        let str = KnownClass::Str.to_instance(db, &env);
        let union = UnionType::from_two_elements(db, &env, int, str);

        for alternatives in [[[int, str], [str, int]], [[str, int], [int, str]]] {
            for fallback in [Some(str), None] {
                let constraints = ConstraintSetBuilder::new();
                let mut builder = SpecializationBuilder::new(db, &env, &constraints, context);
                builder.record_constraint_set(exact_alternatives(
                    db,
                    &constraints,
                    typevars,
                    alternatives,
                ));

                let inference = builder
                    .build_inference_with(ReportDiagnostics::Yes, |typevar, bounds| {
                        let lower = bounds.as_ref().and_then(|bounds| bounds.inference_lower());
                        (typevar == t && lower == Some(str))
                            .then_some(PathBoundSolution::BudgetExceeded { fallback })
                    })
                    .map_err(|_| anyhow::anyhow!("incomplete alternatives remain satisfiable"))?;
                let TypeVarInferenceSolutions::Incomplete(paths) = inference.solutions(db) else {
                    anyhow::bail!(
                        "expected incomplete alternatives, got {:?}",
                        inference.solutions(db)
                    );
                };
                assert_eq!(
                    paths.iter().map(AsRef::as_ref).collect::<FxHashSet<_>>(),
                    FxHashSet::from_iter([
                        [Some(Resolved(int)), Some(Resolved(str))].as_slice(),
                        [fallback.map(Resolved), Some(Resolved(int))].as_slice(),
                    ])
                );

                let expected = [if fallback.is_some() { union } else { int }, union];
                for (ty, expected) in inference
                    .merged_specialization(db)
                    .types(db)
                    .iter()
                    .zip(expected)
                {
                    assert!(ty.is_equivalent_to(db, &env, expected));
                }
            }
        }
        Ok(())
    }

    #[test]
    fn single_inference_defers_unsolved_defaults() -> anyhow::Result<()> {
        let db = setup_db();
        let db = &db;
        let env = db.program_environment();
        let typevars @ [t, u] = create_typevars(db, ["T", "U"]);
        let context = GenericContext::from_typevar_instances(db, &env, typevars);
        let constraints = ConstraintSetBuilder::new();
        let mut builder = SpecializationBuilder::new(db, &env, &constraints, context);
        let int = KnownClass::Int.to_instance(db, &env);
        let str = KnownClass::Str.to_instance(db, &env);
        builder.record_constraint_set(ConstraintSet::constrain_typevar_equivalence_bound(
            db,
            &env,
            constraints.unlimited(),
            ConstraintProvenance::INFERRED,
            TypeVarSet::All,
            t,
            int,
        ));

        // A single solution whose present bindings are already resolved reuses the merged
        // array, so its unsolved slots do not require any additional storage budget.
        let inference = builder
            .solve_pending_with(
                SolutionBudget {
                    type_terms: 1,
                    ..SolutionBudget::default()
                },
                ReportDiagnostics::Yes,
                &mut |_, _| None,
            )
            .map_err(|_| anyhow::anyhow!("expected a single solution"))?;
        assert_eq!(inference.solutions(db), &TypeVarInferenceSolutions::Single);
        assert_eq!(inference.merged_types(db), [Some(int), None]);
        assert_eq!(
            inference.merged_specialization(db).types(db),
            [int, Type::unknown()]
        );

        let specialization = inference.merged_specialization_with(db, |typevar, inferred| {
            (typevar == u && inferred.is_none()).then_some(str)
        });
        assert_eq!(specialization.types(db), [int, str]);
        Ok(())
    }

    #[test]
    fn recovery_inference_is_not_a_complete_solution() -> anyhow::Result<()> {
        let db = setup_db();
        let db = &db;
        let env = db.program_environment();
        let [t] = create_typevars(db, ["T"]);
        let context = GenericContext::from_typevar_instances(db, &env, [t]);
        let constraints = ConstraintSetBuilder::new();
        let mut builder = SpecializationBuilder::new(db, &env, &constraints, context);
        let int = KnownClass::Int.to_instance(db, &env);
        let str = KnownClass::Str.to_instance(db, &env);

        let unconstrained = builder
            .build_inference_with(ReportDiagnostics::Yes, |_, _| None)
            .map_err(|_| anyhow::anyhow!("unconstrained inference should recover"))?;
        assert_eq!(
            unconstrained.solutions(db),
            &TypeVarInferenceSolutions::Unavailable(TypeVarInferenceFallback::Unconstrained)
        );
        assert_eq!(unconstrained.merged_types(db), [None]);

        let build = constraints.unlimited();
        for ty in [int, str] {
            builder.record_constraint_set(ConstraintSet::constrain_typevar_equivalence_bound(
                db,
                &env,
                build,
                ConstraintProvenance::INFERRED,
                TypeVarSet::All,
                t,
                ty,
            ));
        }
        assert!(
            builder
                .build_inference_with(ReportDiagnostics::Yes, |_, _| None)
                .is_err()
        );

        let diagnostic = builder.build_diagnostic_inference_with(
            [(Type::TypeVar(t), int), (Type::TypeVar(t), str)],
            |_, _| None,
        );
        assert_eq!(
            diagnostic.solutions(db),
            &TypeVarInferenceSolutions::Unavailable(TypeVarInferenceFallback::Unsatisfiable)
        );
        assert_eq!(
            diagnostic.merged_types(db),
            [Some(UnionType::from_two_elements(db, &env, int, str))]
        );
        Ok(())
    }

    #[test]
    fn exhausted_union_inference_discards_earlier_evidence() {
        let db = setup_db();
        let db = &db;
        let env = db.program_environment();
        let [t] = create_typevars(db, ["T"]);
        let context = GenericContext::from_typevar_instances(db, &env, [t]);
        let sequence = KnownClass::Sequence.to_specialized_instance(db, &env, &[Type::TypeVar(t)]);
        let formal = UnionType::from_two_elements(db, &env, Type::TypeVar(t), sequence);
        let letters = "abcdefghijklmnop";
        let mut words = vec![Type::string_literal(db, letters)];
        words.extend(
            letters
                .chars()
                .map(|c| Type::string_literal(db, format!("{c}{c}").as_str())),
        );

        let tuple = |ty| Type::heterogeneous_tuple(db, &env, [ty]);
        let callback = |ty| {
            Type::Callable(CallableType::single(
                db,
                crate::types::signatures::Signature::new(Parameters::empty(), ty),
            ))
        };
        let actual = UnionType::from_elements(db, &env, words.iter().copied());
        let optional_tuple =
            UnionType::from_two_elements(db, &env, tuple(formal), Type::none(db, &env));
        let chunks = words
            .chunks(4)
            .map(|chunk| UnionType::from_elements(db, &env, chunk.iter().copied()))
            .collect();

        // Return-type guidance can exhaust either construction (long string first)
        // or path collection (long string last). Neither should supply partial hints.
        let reversed = UnionType::from_elements(db, &env, words.iter().rev().copied());
        for words in [actual, reversed] {
            assert_eq!(
                callback(words).assignable_solutions_for_argument_context(
                    db,
                    &env,
                    callback(formal),
                    context.inferable_typevars(db),
                ),
                &CandidateSolutions::Unconstrained
            );
        }

        // The conjunction can grow inside a nested comparison or across arguments.
        // Exhaustion in any of these cases must discard the earlier `int` bound.
        for (formal, arguments) in [
            (formal, vec![actual]),
            (optional_tuple, vec![tuple(actual)]),
            (callback(formal), vec![callback(actual)]),
            (formal, chunks),
        ] {
            let constraints = ConstraintSetBuilder::new();
            let mut builder = SpecializationBuilder::new(db, &env, &constraints, context);
            builder.add_type_mapping(
                t,
                KnownClass::Int.to_instance(db, &env),
                TypeVarVariance::Covariant,
            );
            for argument in arguments {
                let before = constraints.allocated_nodes();
                builder.infer(formal, argument).unwrap();
                // Some atom orders only exhaust the budget when solving. Construction should
                // never allocate a node for every subset of letters for a single argument.
                let nodes = constraints.allocated_nodes() - before;
                assert!(nodes < 1 << letters.len(), "allocated {nodes} nodes");
            }
            if builder.pending.is_budget_exceeded() {
                assert!(matches!(builder.types, LegacyTypeMappings::BudgetExceeded));
            }
            let inference = builder
                .build_inference_with(ReportDiagnostics::Yes, |_, _| None)
                .unwrap();
            assert_eq!(inference.merged_types(db), [Some(Type::unknown())]);
            assert_eq!(
                inference.solutions(db),
                &TypeVarInferenceSolutions::Unavailable(TypeVarInferenceFallback::BudgetExceeded)
            );
        }
    }

    #[test]
    fn inference_budget_exhaustion_discards_partial_mappings() -> anyhow::Result<()> {
        let db = setup_db();
        let db = &db;
        let env = db.program_environment();
        let [t] = create_typevars(db, ["T"]);
        let context = GenericContext::from_typevar_instances(db, &env, [t]);
        let constraints = ConstraintSetBuilder::new();
        let int = KnownClass::Int.to_instance(db, &env);
        let str = KnownClass::Str.to_instance(db, &env);
        let relation = exact_alternatives(db, &constraints, [t], [[int], [str]]);

        for (budget, expected_choices) in [
            (
                SolutionBudget {
                    paths: 1,
                    ..SolutionBudget::default()
                },
                0,
            ),
            (
                SolutionBudget {
                    visits: 0,
                    ..SolutionBudget::default()
                },
                0,
            ),
            (
                SolutionBudget {
                    type_terms: 1,
                    ..SolutionBudget::default()
                },
                2,
            ),
        ] {
            let mut builder = SpecializationBuilder::new(db, &env, &constraints, context);
            builder.record_constraint_set(relation);
            let mut choices = 0;
            let inference = builder
                .solve_pending_with(budget, ReportDiagnostics::Yes, &mut |_, _| {
                    choices += 1;
                    None
                })
                .map_err(|_| anyhow::anyhow!("budget exhaustion should recover"))?;

            assert_eq!(choices, expected_choices);
            assert_eq!(
                inference.solutions(db),
                &TypeVarInferenceSolutions::Unavailable(TypeVarInferenceFallback::BudgetExceeded)
            );
            assert_eq!(inference.merged_types(db), [Some(Type::unknown())]);
        }
        Ok(())
    }

    #[test]
    fn alternative_storage_budget_preserves_merged_inference() -> anyhow::Result<()> {
        let db = setup_db();
        let db = &db;
        let env = db.program_environment();
        let [t, unused] = create_typevars(db, ["T", "Unused"]);
        // The context order differs from the variable creation order, and the first slot
        // remains unsolved on both alternatives.
        let context = GenericContext::from_typevar_instances(db, &env, [unused, t]);
        let constraints = ConstraintSetBuilder::new();
        let int = KnownClass::Int.to_instance(db, &env);
        let str = KnownClass::Str.to_instance(db, &env);
        let relation = exact_alternatives(db, &constraints, [t], [[int], [str]]);

        // Both budgets allow solving the two present bindings, but storing the complete
        // alternatives requires four slots, including the unsolved ones.
        for type_terms in [2, 4] {
            let mut builder = SpecializationBuilder::new(db, &env, &constraints, context);
            builder.record_constraint_set(relation);
            let inference = builder
                .solve_pending_with(
                    SolutionBudget {
                        type_terms,
                        ..SolutionBudget::default()
                    },
                    ReportDiagnostics::Yes,
                    &mut |_, _| None,
                )
                .map_err(|_| anyhow::anyhow!("alternative storage exhaustion should recover"))?;

            assert_eq!(
                inference.merged_types(db),
                [None, Some(UnionType::from_two_elements(db, &env, int, str))]
            );
            if type_terms == 2 {
                assert_eq!(
                    inference.solutions(db),
                    &TypeVarInferenceSolutions::Unavailable(
                        TypeVarInferenceFallback::BudgetExceeded
                    )
                );
            } else {
                let TypeVarInferenceSolutions::Alternatives(paths) = inference.solutions(db) else {
                    anyhow::bail!("expected alternatives within the storage budget");
                };
                assert_eq!(
                    paths.iter().map(AsRef::as_ref).collect::<FxHashSet<_>>(),
                    FxHashSet::from_iter([
                        [None, Some(Resolved(int))].as_slice(),
                        [None, Some(Resolved(str))].as_slice(),
                    ])
                );
            }
        }
        Ok(())
    }

    #[test]
    fn inference_cleans_merged_types_independently_of_alternatives() -> anyhow::Result<()> {
        let mut db = setup_db();
        db.write_dedented("/src/a.py", "def f[T, U](): ...")?;
        let db = &db;
        let env = db.program_environment();
        let file = system_path_to_file(db, "/src/a.py")?;
        let file = ProgramFile::new(db, file, env.program(db));
        let context = global_symbol(db, file, "f")
            .place
            .expect_type()
            .as_function_literal()
            .and_then(|function| function.signature(db).overloads.first()?.generic_context)
            .ok_or_else(|| anyhow::anyhow!("expected a generic function"))?;
        let (t, u) = context
            .variables(db)
            .collect_tuple()
            .ok_or_else(|| anyhow::anyhow!("expected two type variables"))?;
        let constraints = ConstraintSetBuilder::new();
        let mut builder = SpecializationBuilder::new(db, &env, &constraints, context);
        let int = KnownClass::Int.to_instance(db, &env);
        let str = KnownClass::Str.to_instance(db, &env);
        builder.record_constraint_set(exact_alternatives(db, &constraints, [t], [[str], [int]]));

        let inference = builder
            .build_inference_with(ReportDiagnostics::Yes, |typevar, bounds| {
                let lower = bounds.as_ref().and_then(|bounds| bounds.inference_lower());
                (typevar == t && lower == Some(str))
                    .then_some(PathBoundSolution::Solved(Type::TypeVar(u)))
            })
            .map_err(|_| anyhow::anyhow!("expected satisfiable alternatives"))?;
        let TypeVarInferenceSolutions::Alternatives(paths) = inference.solutions(db) else {
            anyhow::bail!(
                "expected complete alternatives, got {:?}",
                inference.solutions(db)
            );
        };

        // A bare U is preserved in its own alternative, but removed from the merged U | int.
        assert_eq!(
            paths.iter().map(AsRef::as_ref).collect::<FxHashSet<_>>(),
            FxHashSet::from_iter([
                [Some(Unresolved(Type::TypeVar(u))), None].as_slice(),
                [Some(Resolved(int)), None].as_slice(),
            ])
        );
        assert_eq!(inference.merged_types(db), [Some(int), None]);
        Ok(())
    }

    #[test]
    fn inference_preserves_expanding_cycles_hidden_by_merging() -> anyhow::Result<()> {
        let db = setup_db();
        let db = &db;
        let env = db.program_environment();
        let typevars @ [t, u] = create_typevars(db, ["T", "U"]);
        let context = GenericContext::from_typevar_instances(db, &env, typevars);
        let constraints = ConstraintSetBuilder::new();
        let mut builder = SpecializationBuilder::new(db, &env, &constraints, context);
        let int = KnownClass::Int.to_instance(db, &env);
        let str = KnownClass::Str.to_instance(db, &env);
        let list_of_u = KnownClass::List.to_specialized_instance(db, &env, &[Type::TypeVar(u)]);
        builder.record_constraint_set(exact_alternatives(
            db,
            &constraints,
            typevars,
            [[int, str], [str, int]],
        ));

        // Select T = list[U], U = T on one path and T = U = object on the other. Only the
        // individual path still contains the cycle after merging with object.
        let inference = builder
            .build_inference_with(ReportDiagnostics::Yes, |typevar, bounds| {
                let lower = bounds?.inference_lower();
                let ty = match (typevar, lower) {
                    (typevar, Some(lower)) if typevar == t && lower == int => list_of_u,
                    (typevar, Some(lower)) if typevar == u && lower == str => Type::TypeVar(t),
                    _ => Type::object(),
                };
                Some(PathBoundSolution::Solved(ty))
            })
            .map_err(|_| anyhow::anyhow!("an expanding cycle should recover"))?;
        let TypeVarInferenceSolutions::Alternatives(paths) = inference.solutions(db) else {
            anyhow::bail!("expected complete alternatives with an unresolved cycle");
        };
        assert_eq!(
            paths.iter().map(AsRef::as_ref).collect::<FxHashSet<_>>(),
            FxHashSet::from_iter([
                [
                    Some(Unresolved(list_of_u)),
                    Some(Unresolved(Type::TypeVar(t)))
                ]
                .as_slice(),
                [
                    Some(Resolved(Type::object())),
                    Some(Resolved(Type::object()))
                ]
                .as_slice(),
            ])
        );
        assert_eq!(
            inference.merged_types(db),
            [Some(Type::object()), Some(Type::object())]
        );
        Ok(())
    }

    fn function_context<'db>(db: &'db TestDb, name: &str) -> anyhow::Result<GenericContext<'db>> {
        let env = db.program_environment();
        let file = system_path_to_file(db, "/src/a.py")?;
        let file = ProgramFile::new(db, file, env.program(db));
        global_symbol(db, file, name)
            .place
            .expect_type()
            .as_function_literal()
            .and_then(|function| function.signature(db).overloads.first()?.generic_context)
            .ok_or_else(|| anyhow::anyhow!("expected generic function {name}"))
    }

    #[test]
    fn resolved_single_path_preserves_merged_projection() -> anyhow::Result<()> {
        let db = setup_db();
        let db = &db;
        let env = db.program_environment();
        let typevars @ [t, u] = create_typevars(db, ["T", "U"]);
        let context = GenericContext::from_typevar_instances(db, &env, typevars);
        let constraints = ConstraintSetBuilder::new();
        let int = KnownClass::Int.to_instance(db, &env);
        let mut builder = SpecializationBuilder::new(db, &env, &constraints, context);
        builder.record_constraint_set(exact_alternatives(db, &constraints, typevars, [[int, int]]));

        let inference = builder
            .build_inference_with(ReportDiagnostics::Yes, |typevar, _| {
                (typevar == t).then_some(PathBoundSolution::Solved(Type::TypeVar(u)))
            })
            .map_err(|_| anyhow::anyhow!("expected a satisfiable dependency chain"))?;
        let TypeVarInferenceSolutions::Alternatives(paths) = inference.solutions(db) else {
            anyhow::bail!("resolved bindings differ from the merged projection");
        };
        assert_eq!(paths.len(), 1);
        assert_eq!(&*paths[0], [Some(Resolved(int)); 2]);
        assert_eq!(
            inference.merged_types(db),
            [Some(Type::TypeVar(u)), Some(int)]
        );
        assert_eq!(inference.merged_specialization(db).types(db), [int, int]);
        Ok(())
    }

    #[test]
    fn missing_dependency_does_not_use_declared_default() -> anyhow::Result<()> {
        let mut db = setup_db();
        db.write_dedented("/src/a.py", "def f[T, U = int](): ...")?;
        let db = &db;
        let env = db.program_environment();
        let context = function_context(db, "f")?;
        let (t, u) = context
            .variables(db)
            .collect_tuple()
            .ok_or_else(|| anyhow::anyhow!("expected two type variables"))?;
        let constraints = ConstraintSetBuilder::new();
        let int = KnownClass::Int.to_instance(db, &env);
        let mut builder = SpecializationBuilder::new(db, &env, &constraints, context);
        builder.record_constraint_set(ConstraintSet::constrain_typevar(
            db,
            &env,
            constraints.unlimited(),
            ConstraintProvenance::INFERRED,
            TypeVarSet::All,
            t,
            int,
            int,
        ));

        let inference = builder
            .build_inference_with(ReportDiagnostics::Yes, |typevar, _| {
                (typevar == t).then_some(PathBoundSolution::Solved(Type::TypeVar(u)))
            })
            .map_err(|_| anyhow::anyhow!("a missing dependency remains satisfiable"))?;
        let TypeVarInferenceSolutions::Alternatives(paths) = inference.solutions(db) else {
            anyhow::bail!("expected a retained unresolved dependency");
        };
        assert_eq!(u.default_type(db), Some(int));
        assert_eq!(paths.len(), 1);
        assert_eq!(&*paths[0], [Some(Unresolved(Type::TypeVar(u))), None]);
        assert_eq!(inference.merged_types(db), [Some(Type::TypeVar(u)), None]);
        Ok(())
    }

    #[test]
    fn unanchored_dependency_cycle_remains_unresolved() -> anyhow::Result<()> {
        let db = setup_db();
        let db = &db;
        let env = db.program_environment();
        let typevars @ [t, u] = create_typevars(db, ["T", "U"]);
        let context = GenericContext::from_typevar_instances(db, &env, typevars);
        let constraints = ConstraintSetBuilder::new();
        let int = KnownClass::Int.to_instance(db, &env);
        let mut builder = SpecializationBuilder::new(db, &env, &constraints, context);
        builder.record_constraint_set(exact_alternatives(db, &constraints, typevars, [[int, int]]));

        let inference = builder
            .build_inference_with(ReportDiagnostics::Yes, |typevar, _| {
                Some(PathBoundSolution::Solved(Type::TypeVar(if typevar == t {
                    u
                } else {
                    t
                })))
            })
            .map_err(|_| anyhow::anyhow!("an unanchored cycle remains satisfiable"))?;
        let TypeVarInferenceSolutions::Alternatives(paths) = inference.solutions(db) else {
            anyhow::bail!("expected a retained unresolved cycle");
        };
        assert_eq!(paths.len(), 1);
        assert_eq!(
            &*paths[0],
            [
                Some(Unresolved(Type::TypeVar(u))),
                Some(Unresolved(Type::TypeVar(t))),
            ]
        );
        assert_eq!(
            inference.merged_types(db),
            [Some(Type::TypeVar(u)), Some(Type::TypeVar(t))]
        );
        Ok(())
    }

    #[test]
    fn merged_cycle_recovery_preserves_unresolved_alternative() -> anyhow::Result<()> {
        let db = setup_db();
        let db = &db;
        let env = db.program_environment();
        let typevars @ [t, u, v] = create_typevars(db, ["T", "U", "V"]);
        let context = GenericContext::from_typevar_instances(db, &env, typevars);
        let constraints = ConstraintSetBuilder::new();
        let int = KnownClass::Int.to_instance(db, &env);
        let list_of_u = KnownClass::List.to_specialized_instance(db, &env, &[Type::TypeVar(u)]);
        let mut builder = SpecializationBuilder::new(db, &env, &constraints, context);
        builder.record_constraint_set(exact_alternatives(db, &constraints, typevars, [[int; 3]]));

        // The merged specialization needs recovery for T = list[U], U = T. That does not
        // discard the original alternative or the independent, resolved binding V = int.
        let inference = builder
            .build_inference_with(ReportDiagnostics::Yes, |variable, _| {
                if variable == t {
                    Some(PathBoundSolution::Solved(list_of_u))
                } else if variable == u {
                    Some(PathBoundSolution::Solved(Type::TypeVar(t)))
                } else {
                    None
                }
            })
            .map_err(|_| anyhow::anyhow!("a cyclic alternative remains satisfiable"))?;
        assert_eq!(inference.merged_specialization(db).get(db, v), Some(int));
        let TypeVarInferenceSolutions::Alternatives(paths) = inference.solutions(db) else {
            anyhow::bail!("expected a retained cyclic alternative");
        };
        assert_eq!(paths.len(), 1);
        assert_eq!(
            &*paths[0],
            [
                Some(Unresolved(list_of_u)),
                Some(Unresolved(Type::TypeVar(t))),
                Some(Resolved(int))
            ]
        );
        Ok(())
    }

    #[test]
    fn outer_typevar_with_same_name_remains_resolved() -> anyhow::Result<()> {
        let mut db = setup_db();
        db.write_dedented(
            "/src/a.py",
            r#"
            def inner[T, U](): ...
            def outer[T = str](): ...
            "#,
        )?;
        let db = &db;
        let env = db.program_environment();
        let context = function_context(db, "inner")?;
        let (t, u) = context
            .variables(db)
            .collect_tuple()
            .ok_or_else(|| anyhow::anyhow!("expected two type variables"))?;
        let outer = function_context(db, "outer")?
            .variables(db)
            .next()
            .ok_or_else(|| anyhow::anyhow!("expected an outer type variable"))?;
        let constraints = ConstraintSetBuilder::new();
        let int = KnownClass::Int.to_instance(db, &env);
        let str = KnownClass::Str.to_instance(db, &env);
        let mut builder = SpecializationBuilder::new(db, &env, &constraints, context);
        builder.record_constraint_set(exact_alternatives(
            db,
            &constraints,
            [t, u],
            [[int, str], [str, int]],
        ));

        let inference = builder
            .build_inference_with(ReportDiagnostics::Yes, |typevar, _| {
                (typevar == t).then_some(PathBoundSolution::Solved(Type::TypeVar(outer)))
            })
            .map_err(|_| anyhow::anyhow!("an outer dependency remains satisfiable"))?;
        let TypeVarInferenceSolutions::Alternatives(paths) = inference.solutions(db) else {
            anyhow::bail!("expected resolved alternatives containing the outer type variable");
        };
        assert_ne!(t.identity(db), outer.identity(db));
        assert_eq!(outer.default_type(db), Some(str));
        assert_eq!(
            paths.iter().map(AsRef::as_ref).collect::<FxHashSet<_>>(),
            FxHashSet::from_iter([
                [Some(Resolved(Type::TypeVar(outer))), Some(Resolved(int)),].as_slice(),
                [Some(Resolved(Type::TypeVar(outer))), Some(Resolved(str)),].as_slice(),
            ])
        );
        Ok(())
    }

    #[test]
    fn recording_constraints_does_not_project_legacy_mappings() {
        let db = setup_db();
        let db = &db;
        let env = db.program_environment();
        let typevar = BoundTypeVarInstance::synthetic(
            db,
            &env,
            Name::new_static("T"),
            TypeVarVariance::Invariant,
        );
        let context = GenericContext::from_typevar_instances(db, &env, [typevar]);
        let constraints = ConstraintSetBuilder::new();
        let mut builder = SpecializationBuilder::new(db, &env, &constraints, context);
        let int = KnownClass::Int.to_instance(db, &env);
        let set = ConstraintSet::constrain_typevar_equivalence_bound(
            db,
            &env,
            constraints.unlimited(),
            ConstraintProvenance::INFERRED,
            TypeVarSet::All,
            typevar,
            int,
        );

        let analysis = builder.analyze_constraint_set(set);
        assert!(matches!(&builder.types, LegacyTypeMappings::Available(types) if types.is_empty()));
        assert!(
            builder
                .pending
                .is_always_satisfied(db, &env, builder.inferable)
        );

        builder.record_constraint_set(set);
        assert!(matches!(&builder.types, LegacyTypeMappings::Available(types) if types.is_empty()));
        assert!(
            !builder
                .pending
                .is_always_satisfied(db, &env, builder.inferable)
        );

        builder.project_for_legacy_fallback(&analysis);
        assert!(builder.inferred_type_is_assignable_to(typevar.identity(db), int));
    }

    #[test]
    fn exhausted_projection_keeps_legacy_mapping_unavailable() {
        let db = setup_db();
        let db = &db;
        let env = db.program_environment();
        let typevar = BoundTypeVarInstance::synthetic(
            db,
            &env,
            Name::new_static("T"),
            TypeVarVariance::Invariant,
        );
        let context = GenericContext::from_typevar_instances(db, &env, [typevar]);
        let constraints = ConstraintSetBuilder::new();
        let mut builder = SpecializationBuilder::new(db, &env, &constraints, context);
        let str = KnownClass::Str.to_instance(db, &env);

        builder.add_type_mapping(typevar, str, TypeVarVariance::Covariant);
        let ty = UnionType::from_two_elements(db, &env, str, Type::int_literal(0));
        let relation = ConstraintSet::constrain_typevar_equivalence_bound(
            db,
            &env,
            constraints.unlimited(),
            ConstraintProvenance::INFERRED,
            TypeVarSet::All,
            typevar,
            ty,
        );
        builder.record_constraint_set(relation);
        builder.project_for_legacy_fallback(&ConstraintSetAnalysis::BudgetExceeded);
        builder.add_type_mapping(typevar, str, TypeVarVariance::Covariant);
        assert!(matches!(builder.types, LegacyTypeMappings::BudgetExceeded));
        assert!(
            !builder
                .pending
                .is_never_satisfied(db, &env, builder.inferable)
        );

        let mut choices = 0;
        let types = builder.solve_hash_map_with(context, &mut |_, _| {
            choices += 1;
            Some(str)
        });
        assert_eq!(choices, 0);
        assert_eq!(
            types,
            FxHashMap::from_iter([(typevar.identity(db), Type::unknown())])
        );
    }

    #[test]
    fn satisfiable_constraint_analysis_discards_rejected_paths() {
        let db = setup_db();
        let db = &db;
        let env = db.program_environment();
        let int = KnownClass::Int.to_instance(db, &env);
        let str = KnownClass::Str.to_instance(db, &env);
        let typevar = BoundTypeVarInstance::synthetic(
            db,
            &env,
            Name::new_static("T"),
            TypeVarVariance::Invariant,
        )
        .map_bound_or_constraints(db, |_| Some(TypeVarBoundOrConstraints::UpperBound(int)));
        let context = GenericContext::from_typevar_instances(db, &env, [typevar]);
        let constraints = ConstraintSetBuilder::new();
        let mut builder = SpecializationBuilder::new(db, &env, &constraints, context);
        let build = constraints.unlimited();
        let lower_only = ConstraintSet::constrain_typevar_lower_bound(
            db,
            &env,
            build,
            ConstraintProvenance::INFERRED,
            TypeVarSet::All,
            typevar,
            str,
        );
        let rejected = ConstraintSet::constrain_typevar_equivalence_bound(
            db,
            &env,
            build,
            ConstraintProvenance::INFERRED,
            TypeVarSet::All,
            typevar,
            str,
        );
        let accepted = ConstraintSet::constrain_typevar_equivalence_bound(
            db,
            &env,
            build,
            ConstraintProvenance::INFERRED,
            TypeVarSet::All,
            typevar,
            int,
        );

        for (set, variance) in [
            (lower_only, TypeVarVariance::Contravariant),
            (rejected, TypeVarVariance::Invariant),
        ] {
            assert!(matches!(
                builder.analyze_constraint_set(set),
                ConstraintSetAnalysis::Unsatisfiable(failures)
                    if matches!(failures.as_slice(), [failure] if failure.variance == variance)
            ));
        }

        let analysis = builder.analyze_constraint_set(rejected.or(db, build, || accepted));
        assert!(analysis.specialization_error(db, &env).is_none());

        builder.project_for_legacy_fallback(&analysis);
        assert!(builder.inferred_type_is_assignable_to(typevar.identity(db), int));
        assert!(!builder.inferred_type_is_assignable_to(typevar.identity(db), str));
    }

    #[test]
    fn constraint_failure_diagnostics_preserve_variance() {
        let db = setup_db();
        let db = &db;
        let env = db.program_environment();
        let typevar = BoundTypeVarInstance::synthetic(
            db,
            &env,
            Name::new_static("T"),
            TypeVarVariance::Invariant,
        );
        let int = KnownClass::Int.to_instance(db, &env);
        let bool = KnownClass::Bool.to_instance(db, &env);
        let analysis = |variance, first, second| {
            ConstraintSetAnalysis::Unsatisfiable(
                [first, second]
                    .into_iter()
                    .map(|argument| ConstraintFailure {
                        error: SpecializationError::MismatchedBound {
                            bound_typevar: typevar,
                            argument,
                        },
                        variance,
                    })
                    .collect(),
            )
        };

        let contravariant =
            analysis(TypeVarVariance::Contravariant, int, bool).specialization_error(db, &env);
        assert_eq!(
            contravariant,
            Some(SpecializationError::MismatchedBound {
                bound_typevar: typevar,
                argument: bool,
            })
        );

        let invariant =
            analysis(TypeVarVariance::Invariant, int, bool).specialization_error(db, &env);
        assert_eq!(
            invariant,
            Some(SpecializationError::MismatchedBound {
                bound_typevar: typevar,
                argument: int,
            })
        );
    }

    #[test]
    fn constraint_failure_diagnostics_keep_upper_bounds_on_the_same_path() {
        let db = setup_db();
        let db = &db;
        let env = db.program_environment();
        let typevar = BoundTypeVarInstance::synthetic(
            db,
            &env,
            Name::new_static("T"),
            TypeVarVariance::Invariant,
        );
        let int = KnownClass::Int.to_instance(db, &env);
        let str = KnownClass::Str.to_instance(db, &env);
        let bytes = KnownClass::Bytes.to_instance(db, &env);
        let constraints = TypeVarConstraints::new(db, [int, str].as_slice());
        let first = SpecializationError::MismatchedConstraint {
            bound_typevar: typevar,
            constraints,
            evidence: ConstraintFailureEvidence::Upper(Box::new([str, bytes])),
        };
        let second = SpecializationError::MismatchedConstraint {
            bound_typevar: typevar,
            constraints,
            evidence: ConstraintFailureEvidence::Upper(Box::new([int])),
        };
        let analysis = ConstraintSetAnalysis::Unsatisfiable(
            [first.clone(), second]
                .into_iter()
                .map(|error| ConstraintFailure {
                    error,
                    variance: TypeVarVariance::Covariant,
                })
                .collect(),
        );

        assert_eq!(analysis.specialization_error(db, &env), Some(first));
    }
}
