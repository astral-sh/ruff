//! Contains representations of function literals. There are several complicating factors:
//!
//! - Functions can be generic, and can have specializations applied to them. These are not the
//!   same thing! For instance, a method of a generic class might not itself be generic, but it can
//!   still have the class's specialization applied to it.
//!
//! - Functions can be overloaded, and each overload can be independently generic or not, with
//!   different sets of typevars for different generic overloads. In some cases we need to consider
//!   each overload separately; in others we need to consider all of the overloads (and any
//!   implementation) as a single collective entity.
//!
//! - Certain “known” functions need special treatment — for instance, inferring a special return
//!   type, or raising custom diagnostics.
//!
//! - TODO: Some functions don't correspond to a function definition in the AST, and are instead
//!   synthesized as we mimic the behavior of the Python interpreter. Even though they are
//!   synthesized, and are “implemented” as Rust code, they are still functions from the POV of the
//!   rest of the type system.
//!
//! Given these constraints, we have the following representation: a function is a list of one or
//! more overloads, with zero or more specializations (more specifically, “type mappings”) applied
//! to it. [`FunctionType`] is the outermost type, which is what [`Type::FunctionLiteral`] wraps.
//! It contains the list of type mappings to apply. It wraps a [`FunctionLiteral`], which collects
//! together all of the overloads (and implementation) of an overloaded function. An
//! [`OverloadLiteral`] represents an individual function definition in the AST — that is, each
//! overload (and implementation) of an overloaded function, or the single definition of a
//! non-overloaded function.
//!
//! Technically, each `FunctionLiteral` wraps a particular overload and all _previous_ overloads.
//! So it's only true that it wraps _all_ overloads if you are looking at the last definition. For
//! instance, in
//!
//! ```py
//! @overload
//! def f(x: int) -> None: ...
//! # <-- 1
//!
//! @overload
//! def f(x: str) -> None: ...
//! # <-- 2
//!
//! def f(x): pass
//! # <-- 3
//! ```
//!
//! resolving `f` at each of the three numbered positions will give you a `FunctionType`, which
//! wraps a `FunctionLiteral`, which contain `OverloadLiteral`s only for the definitions that
//! appear before that position. We rely on the fact that later definitions shadow earlier ones, so
//! the public type of `f` is resolved at position 3, correctly giving you all of the overloads
//! (and the implementation).

use std::{borrow::Cow, str::FromStr};

use bitflags::bitflags;
use itertools::Either;
use ruff_db::PythonFile;
use ruff_db::diagnostic::{Annotation, DiagnosticId, Severity, Span};
use ruff_db::files::{File, FileRange};
use ruff_db::parsed::{ParsedModuleRef, parsed_module};
use ruff_python_ast::{self as ast, ParameterWithDefault};
use ruff_text_size::Ranged;
use salsa::plumbing::AsId;
use ty_module_resolver::{KnownModule, file_to_module};

use crate::place::{DefinedPlace, Definedness, Place, place_from_bindings};
use crate::reachability::is_range_reachable;
use crate::types::callable::CallableTypeKind;
use crate::types::constraints::ConstraintSet;
use crate::types::context::InferContext;
use crate::types::cyclic::ActiveRecursionDetector;

use crate::types::dedicated::attrs;
use crate::types::generics::{
    GenericContext, Specialization, typing_self, walk_specialization_types,
};
use crate::types::infer::{
    infer_complete_scope_types, infer_definition_types, nearest_enclosing_class,
    original_class_type,
};
use crate::types::known_instance::DeprecatedInstance;
use crate::types::narrow::ClassInfoConstraintFunction;
use crate::types::relation::TypeRelationChecker;
use crate::types::signatures::{CallableSignature, ReturnCallableTypeVarScope, Signature};
use crate::types::variance::{VarianceInferable, VarianceOrigin, VarianceTerm};
use crate::types::{
    ApplyTypeMappingVisitor, BoundMethodType, BoundTypeVarIdentity, BoundTypeVarInstance,
    CallableType, ClassType, DataclassFlags, DataclassParams, FindLegacyTypeVarsVisitor,
    KnownClass, MemberLookupPolicy, RecursiveTypeNormalizer, SubclassOfInner, SubclassOfType, Type,
    TypeContext, TypeMapping, UnionType, binding_type, definition_expression_type,
};
use crate::{Db, FxOrderSet, ProgramEnvironment};
use ty_python_core::ast_ids::HasScopedUseId;
use ty_python_core::ast_node_ref::AstNodeRef;
use ty_python_core::definition::Definition;
use ty_python_core::scope::ScopeId;
use ty_python_core::{FileScopeId, ProgramFile, SemanticIndex, semantic_index};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct RecursiveTypeNormalizationKey {
    function_literal: salsa::Id,
    nested: bool,
}

// Keep this detector thread-local rather than threading it through every recursive
// normalization helper. Passing an explicit visitor would model the recursion state more
// directly, but it would touch a wide slice of the type-normalization plumbing for no current
// behavioral benefit. This works because recursive normalization currently stays on a single
// thread/query stack; if that ever changes, revisit this and prefer explicit visitor propagation.
std::thread_local! {
    static ACTIVE_RECURSIVE_TYPE_NORMALIZATIONS: ActiveRecursionDetector<RecursiveTypeNormalizationKey> =
        ActiveRecursionDetector::default();
}

/// Runs recursive type normalization under a scoped guard keyed by function literal identity.
///
/// `TypeOf` can make a function signature refer back to the same function through many different
/// type components. Keeping this guard scoped here lets those components keep their ordinary
/// `recursive_type_normalized_impl(db, div, nested)` signatures.
fn visit_recursive_type_normalization<R>(
    function_literal: FunctionLiteral<'_>,
    nested: bool,
    on_cycle: impl FnOnce() -> R,
    func: impl FnOnce() -> R,
) -> R {
    ACTIVE_RECURSIVE_TYPE_NORMALIZATIONS.with(|detector| {
        detector.visit(
            &RecursiveTypeNormalizationKey {
                function_literal: function_literal.last_definition.as_id(),
                nested,
            },
            on_cycle,
            func,
        )
    })
}

/// A collection of useful spans for annotating functions.
///
/// This can be retrieved via `FunctionType::spans` or
/// `Type::function_spans`.
pub(crate) struct FunctionSpans {
    /// The span of the entire function "signature." This includes
    /// the name, parameter list and return type (if present).
    pub(crate) signature: Span,
    /// The span of the function name. i.e., `foo` in `def foo(): ...`.
    pub(crate) name: Span,
    /// The span of the parameter list, including the opening and
    /// closing parentheses.
    pub(crate) parameters: Span,
    /// The span of the annotated return type, if present.
    pub(crate) return_type: Option<Span>,
    /// A span that starts at the beginning of the first decorator (if any),
    /// and ends at the end of the function signature (either the last parameter,
    /// or the return type if present).
    pub(crate) decorators_and_header: Span,
}

bitflags! {
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Default, Hash)]
    pub struct FunctionDecorators: u8 {
        /// `@classmethod`
        const CLASSMETHOD = 1 << 0;
        /// `@typing.no_type_check`
        const NO_TYPE_CHECK = 1 << 1;
        /// `@typing.overload`
        const OVERLOAD = 1 << 2;
        /// `@abc.abstractmethod`
        const ABSTRACT_METHOD = 1 << 3;
        /// `@typing.final`
        const FINAL = 1 << 4;
        /// `@staticmethod`
        const STATICMETHOD = 1 << 5;
        /// `@typing.override`
        const OVERRIDE = 1 << 6;
        /// `@typing.type_check_only`
        const TYPE_CHECK_ONLY = 1 << 7;
    }
}

impl get_size2::GetSize for FunctionDecorators {}

impl FunctionDecorators {
    pub(super) fn from_decorator_type(db: &dyn Db, decorator_type: Type) -> Self {
        match decorator_type {
            Type::FunctionLiteral(function) => match function.known(db) {
                Some(KnownFunction::NoTypeCheck) => FunctionDecorators::NO_TYPE_CHECK,
                Some(KnownFunction::Overload) => FunctionDecorators::OVERLOAD,
                Some(KnownFunction::AbstractMethod) => FunctionDecorators::ABSTRACT_METHOD,
                Some(KnownFunction::Final) => FunctionDecorators::FINAL,
                Some(KnownFunction::Override) => FunctionDecorators::OVERRIDE,
                Some(KnownFunction::TypeCheckOnly) => FunctionDecorators::TYPE_CHECK_ONLY,
                _ => FunctionDecorators::empty(),
            },
            Type::ClassLiteral(class) => match class.known(db) {
                Some(KnownClass::Classmethod) => FunctionDecorators::CLASSMETHOD,
                Some(KnownClass::Staticmethod) => FunctionDecorators::STATICMETHOD,
                _ => FunctionDecorators::empty(),
            },
            _ => FunctionDecorators::empty(),
        }
    }
}

bitflags! {
    /// Used for the return type of `dataclass_transform(…)` calls. Keeps track of the
    /// arguments that were passed in. For the precise meaning of the fields, see [1].
    ///
    /// [1]: https://docs.python.org/3/library/typing.html#typing.dataclass_transform
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
    pub struct DataclassTransformerFlags: u8 {
        const EQ_DEFAULT = 1 << 0;
        const ORDER_DEFAULT = 1 << 1;
        const KW_ONLY_DEFAULT = 1 << 2;
        const FROZEN_DEFAULT = 1 << 3;
        const SLOTS_DEFAULT = 1 << 4;
    }
}

impl get_size2::GetSize for DataclassTransformerFlags {}

impl Default for DataclassTransformerFlags {
    fn default() -> Self {
        Self::EQ_DEFAULT
    }
}

/// Metadata for a dataclass-transformer. Stored inside a `Type::DataclassTransformer(…)`
/// instance that we use as the return type for `dataclass_transform(…)` calls.
#[salsa::interned(debug, heap_size=ruff_memory_usage::heap_size)]
pub struct DataclassTransformerParams<'db> {
    #[returns(copy)]
    pub flags: DataclassTransformerFlags,

    #[returns(deref)]
    pub field_specifiers: Box<[Type<'db>]>,
}

impl get_size2::GetSize for DataclassTransformerParams<'_> {}

impl<'db> DataclassTransformerParams<'db> {
    pub(super) fn recursive_type_normalized_impl(
        self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        div: Type<'db>,
        nested: bool,
    ) -> Option<Self> {
        let field_specifiers =
            super::normalize_field_specifiers(db, env, self.field_specifiers(db), div, nested)?;

        Some(Self::new(db, self.flags(db), field_specifiers))
    }
}

/// Whether a function should implicitly be treated as a staticmethod based on its name.
pub(crate) fn is_implicit_staticmethod(function_name: &str) -> bool {
    matches!(function_name, "__new__")
}

/// Whether a function should implicitly be treated as a classmethod based on its name.
pub(crate) fn is_implicit_classmethod(function_name: &str) -> bool {
    matches!(function_name, "__init_subclass__" | "__class_getitem__")
}

/// Look up the function that owns this body scope without querying the semantic index again.
fn function_node_ref<'db>(
    index: &'db SemanticIndex<'db>,
    body: FileScopeId,
) -> &'db AstNodeRef<ast::StmtFunctionDef> {
    index.scope(body).node().expect_function()
}

/// How Python executes a function, determined by `async def` and the presence
/// of `yield` or `yield from` in the function's own scope.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, get_size2::GetSize)]
#[repr(u8)]
pub enum FunctionExecutionKind {
    /// Calling the function runs its body immediately.
    Regular,
    /// Calling the function creates a coroutine.
    Coroutine,
    /// Calling the function creates a synchronous generator.
    Generator,
    /// Calling the function creates an asynchronous generator.
    AsyncGenerator,
}

/// Representation of a function definition in the AST: either a non-generic function, or a generic
/// function that has not been specialized.
///
/// If a function has multiple overloads, each overload is represented by a separate function
/// definition in the AST, and is therefore a separate `OverloadLiteral` instance.
#[salsa::interned(debug, heap_size=ruff_memory_usage::heap_size)]
pub struct OverloadLiteral<'db> {
    /// Name of the function at definition.
    #[returns(ref)]
    pub name: ast::name::Name,

    /// Is this a function that we special-case somehow? If so, which one?
    #[returns(copy)]
    pub(crate) known: Option<KnownFunction>,

    /// The scope that's created by the function, in which the function body is evaluated.
    #[returns(copy)]
    pub(crate) body_scope: ScopeId<'db>,

    /// A set of special decorators that were applied to this function
    #[returns(copy)]
    pub(crate) decorators: FunctionDecorators,

    /// If `Some` then contains the `@warnings.deprecated`
    #[returns(copy)]
    pub(crate) deprecated: Option<DeprecatedInstance<'db>>,

    /// The arguments to `dataclass_transformer`, if this function was annotated
    /// with `@dataclass_transformer(...)`.
    #[returns(copy)]
    pub(crate) dataclass_transformer_params: Option<DataclassTransformerParams<'db>>,

    /// Whether this overload or implementation has an explicit return annotation.
    #[returns(copy)]
    pub(crate) has_explicit_return_annotation: bool,

    /// The kind of the original, undecorated function.
    #[returns(copy)]
    pub(crate) kind: FunctionExecutionKind,
}

// The Salsa heap is tracked separately.
impl get_size2::GetSize for OverloadLiteral<'_> {}

#[salsa::tracked]
impl<'db> OverloadLiteral<'db> {
    pub(super) fn with_deprecated(
        self,
        db: &'db dyn Db,
        deprecated: DeprecatedInstance<'db>,
    ) -> Self {
        Self::new(
            db,
            self.name(db),
            self.known(db),
            self.body_scope(db),
            self.decorators(db),
            Some(deprecated),
            self.dataclass_transformer_params(db),
            self.has_explicit_return_annotation(db),
            self.kind(db),
        )
    }

    fn with_dataclass_transformer_params(
        self,
        db: &'db dyn Db,
        params: DataclassTransformerParams<'db>,
    ) -> Self {
        Self::new(
            db,
            self.name(db),
            self.known(db),
            self.body_scope(db),
            self.decorators(db),
            self.deprecated(db),
            Some(params),
            self.has_explicit_return_annotation(db),
            self.kind(db),
        )
    }

    fn file(self, db: &'db dyn Db) -> File {
        // NOTE: Do not use `self.definition(db).file(db)` here, as that could create a
        // cross-module dependency on the full AST.
        self.body_scope(db).file(db)
    }

    pub(crate) fn python_file(self, db: &'db dyn Db) -> PythonFile<'db> {
        self.body_scope(db).python_file(db)
    }

    fn program_file(self, db: &'db dyn Db) -> ProgramFile<'db> {
        self.body_scope(db).program_file(db)
    }

    pub(crate) fn has_known_decorator(self, db: &dyn Db, decorator: FunctionDecorators) -> bool {
        self.decorators(db).contains(decorator)
    }

    pub(crate) fn is_overload(self, db: &dyn Db) -> bool {
        self.has_known_decorator(db, FunctionDecorators::OVERLOAD)
    }

    /// Returns true if this overload is decorated with `@staticmethod`, or if it is implicitly a
    /// staticmethod.
    fn is_staticmethod(self, db: &dyn Db) -> bool {
        self.has_known_decorator(db, FunctionDecorators::STATICMETHOD)
            || is_implicit_staticmethod(self.name(db))
    }

    /// Returns true if this overload is decorated with `@classmethod`, or if it is implicitly a
    /// classmethod.
    fn is_classmethod(self, db: &dyn Db) -> bool {
        self.has_known_decorator(db, FunctionDecorators::CLASSMETHOD)
            || is_implicit_classmethod(self.name(db))
    }

    /// Constructor methods are exempt from return type inference; see `return_type_inference.md`.
    fn is_exempt_from_return_type_inference(self, db: &'db dyn Db) -> bool {
        matches!(self.name(db).as_str(), "__new__" | "__init__")
            && self.body_scope(db).is_method_scope(db)
    }

    /// Returns true if this overload has an implicit `self` or `cls` receiver parameter.
    pub(crate) fn has_implicit_receiver(self, db: &'db dyn Db) -> bool {
        self.body_scope(db).is_method_scope(db) && !self.is_staticmethod(db)
    }

    pub(crate) fn node<'ast>(
        self,
        db: &dyn Db,
        file: File,
        module: &'ast ParsedModuleRef,
    ) -> &'ast ast::StmtFunctionDef {
        debug_assert_eq!(
            file,
            self.file(db),
            "OverloadLiteral::node() must be called with the same file as the one where \
            the function is defined."
        );

        self.body_scope(db).node(db).expect_function().node(module)
    }

    /// Iterate through the decorators on this function, returning the span of the first one
    /// that matches the given predicate.
    fn find_decorator_span(
        self,
        db: &'db dyn Db,
        predicate: impl Fn(Type<'db>) -> bool,
    ) -> Option<Span> {
        let definition = self.definition(db);
        let file = definition.file(db);
        self.node(
            db,
            file,
            &parsed_module(db, definition.python_file(db)).load(db),
        )
        .decorator_list
        .iter()
        .find(|decorator| {
            predicate(definition_expression_type(
                db,
                definition,
                &decorator.expression,
            ))
        })
        .map(|decorator| Span::from(file).with_range(decorator.range))
    }

    /// Iterate through the decorators on this function, returning the span of the first one
    /// that matches the given [`KnownFunction`].
    pub(super) fn find_known_decorator_span(
        self,
        db: &'db dyn Db,
        needle: KnownFunction,
    ) -> Option<Span> {
        self.find_decorator_span(db, |ty| {
            ty.as_function_literal()
                .is_some_and(|f| f.is_known(db, needle))
        })
    }

    /// Returns the [`FileRange`] of the function's name.
    pub(crate) fn focus_range(self, db: &dyn Db, module: &ParsedModuleRef) -> FileRange {
        FileRange::new(
            self.file(db),
            self.body_scope(db)
                .node(db)
                .expect_function()
                .node(module)
                .name
                .range,
        )
    }

    /// Returns the [`Definition`] of this function.
    ///
    /// ## Warning
    ///
    /// This uses the semantic index to find the definition of the function. This means that if the
    /// calling query is not in the same file as this function is defined in, then this will create
    /// a cross-module dependency directly on the full AST which will lead to cache
    /// over-invalidation.
    fn definition(self, db: &'db dyn Db) -> Definition<'db> {
        let body_scope = self.body_scope(db);
        let index = semantic_index(db, body_scope.program_file(db));
        let node = function_node_ref(index, body_scope.file_scope_id(db));
        index.expect_single_definition(db, node)
    }

    /// Walk the preceding overload declarations, newest first.
    fn previous_overloads(self, db: &'db dyn Db) -> impl Iterator<Item = Self> + 'db {
        std::iter::successors(self.previous_overload_in_chain(db), move |current| {
            current.previous_overload_in_chain(db)
        })
    }

    /// Overload sets ending at different declarations share their earlier links.
    #[salsa::tracked(
        returns(copy),
        cycle_initial=|_, _, _, _| None,
        heap_size=ruff_memory_usage::heap_size,
    )]
    fn previous_overload_in_chain(self, db: &'db dyn Db) -> Option<OverloadLiteral<'db>> {
        let scope = self.body_scope(db);
        let file = scope.program_file(db);
        let module = parsed_module(db, file.python_file(db)).load(db);
        let index = semantic_index(db, file);
        let node = function_node_ref(index, scope.file_scope_id(db)).node(&module);
        self.previous_overload(db, index, node, index.expect_single_definition(db, node))
    }

    /// Find the previous overload using the declaration already available during inference.
    /// Keeping the binding out of the literal's identity lets importers reuse the function
    /// when an edit renumbers places in the enclosing scope.
    fn previous_overload(
        self,
        db: &'db dyn Db,
        index: &SemanticIndex<'db>,
        node: &ast::StmtFunctionDef,
        definition: Definition<'db>,
    ) -> Option<OverloadLiteral<'db>> {
        // The semantic model records a use for each function on the name node. This is used
        // here to get the previous function definition with the same name.
        let scope = definition.scope(db);
        let local_scope = scope.file_scope_id(db);
        // A loop can reach this same def from a previous iteration. An undecorated
        // def cannot be its own overload, and there is no other local binding.
        if node.decorator_list.is_empty()
            && index.scope(local_scope).kind().is_function_like()
            && index
                .place_table(local_scope)
                .symbol_by_name(node.name.as_str())
                .is_some_and(|symbol| symbol.is_local() && !symbol.is_reassigned())
        {
            return None;
        }
        let use_def = index.use_def_map(db, local_scope);
        let use_id = node.name.scoped_use_id(db, scope.program_file(db));

        let env = ProgramEnvironment::from_scope(scope);
        let Place::Defined(DefinedPlace {
            ty: previous_type,
            definedness: Definedness::AlwaysDefined,
            provenance,
            ..
        }) = place_from_bindings(db, &env, use_def.bindings_at_use(use_id)).place
        else {
            return None;
        };

        let previous_literal = match previous_type {
            Type::FunctionLiteral(previous_type) => previous_type.literal(db),
            Type::Callable(_) => {
                let definition = provenance.definition()?;
                infer_definition_types(db, definition)
                    .function_type(definition)?
                    .literal(db)
            }
            _ => return None,
        };
        let previous_overload = previous_literal.last_definition;
        if !previous_overload.is_overload(db) {
            return None;
        }

        // These can both happen in edge cases where a definition created with a `def`
        // statement shadows a non-`def` symbol with the same name.
        if previous_overload.name(db) != self.name(db) {
            return None;
        }
        if previous_overload.definition(db).scope(db) != scope {
            return None;
        }

        Some(previous_overload)
    }

    /// Typed internally-visible signature for this function.
    ///
    /// This represents the annotations on the function itself, unmodified by decorators and
    /// overloads.
    ///
    /// ## Warning
    ///
    /// For definitions without `@overload`, this calls [`Self::raw_signature`] directly. A query
    /// in another module then depends on the full AST of the defining file, so even unrelated
    /// edits to that file can invalidate the query.
    pub(crate) fn signature(self, db: &'db dyn Db) -> Signature<'db> {
        let mut signature = if self.is_overload(db) {
            self.public_overload_signature(db).clone()
        } else {
            self.raw_signature(db, ReturnCallableTypeVarScope::Public)
        };

        if self.kind(db) == FunctionExecutionKind::Coroutine {
            let env = ProgramEnvironment::from_scope(self.body_scope(db));
            signature.return_ty = KnownClass::CoroutineType.to_specialized_instance(
                db,
                &env,
                &[Type::any(), Type::any(), signature.return_ty],
            );
        }

        signature
    }

    /// Returns the initializer's shape if binding can skip its annotations.
    /// Tracking this per definition keeps subclasses that inherit the initializer
    /// from depending directly on the defining module's AST.
    #[salsa::tracked(returns(as_ref), heap_size=ruff_memory_usage::heap_size)]
    fn initializer_shape(self, db: &'db dyn Db) -> Option<CallableSignature<'db>> {
        let module = parsed_module(db, self.python_file(db)).load(db);
        let node = self.node(db, self.file(db), &module);
        Signature::initializer_shape(db, self.definition(db), node).map(CallableSignature::single)
    }

    /// Returns the effective signatures of this overload after applying decorators.
    pub(crate) fn decorated_signatures(
        self,
        db: &'db dyn Db,
    ) -> impl Iterator<Item = Signature<'db>> + Clone + 'db {
        match binding_type(db, self.definition(db)) {
            Type::Callable(callable) => {
                Either::Left(callable.signatures(db).overloads.iter().cloned())
            }
            _ => Either::Right(std::iter::once(self.signature(db))),
        }
    }

    /// An overload's signature is used both to validate its declaration and to
    /// assemble the callable. The individual declaration can also occur in more
    /// than one overload set.
    #[salsa::tracked(
        returns(ref),
        cycle_initial=|_, _, _, _| Signature::bottom(),
        heap_size=ruff_memory_usage::heap_size,
    )]
    pub(super) fn public_overload_signature(self, db: &'db dyn Db) -> Signature<'db> {
        self.raw_signature(db, ReturnCallableTypeVarScope::Public)
    }

    /// Typed internally-visible "raw" signature for this function.
    /// That is, the return types of async functions are not wrapped in `CoroutineType[...]`.
    /// The `return_callable_typevar_scope` controls whether type variables that only appear in a
    /// return-position `Callable` stay bound to the function or move to the returned callable.
    ///
    /// ## Warning
    ///
    /// This uses the semantic index to find the definition of the function. This means that if the
    /// calling query is not in the same file as this function is defined in, then this will create
    /// a cross-module dependency directly on the full AST which will lead to cache
    /// over-invalidation.
    pub(super) fn raw_signature(
        self,
        db: &'db dyn Db,
        return_callable_typevar_scope: ReturnCallableTypeVarScope,
    ) -> Signature<'db> {
        /// `self` or `cls` can be implicitly positional-only if:
        /// - It is a method AND
        /// - No parameters in the method use PEP-570 syntax AND
        /// - It is not a `@staticmethod` AND
        /// - `self`/`cls` is not explicitly positional-only using the PEP-484 convention AND
        /// - Either the next parameter after `self`/`cls` uses the PEP-484 convention,
        ///   or the enclosing class is a `Protocol` class
        fn has_implicitly_positional_only_first_param<'db>(
            db: &'db dyn Db,
            literal: OverloadLiteral<'db>,
            node: &ast::StmtFunctionDef,
            scope: FileScopeId,
            index: &SemanticIndex,
        ) -> bool {
            let parameters = &node.parameters;

            if !parameters.posonlyargs.is_empty() {
                return false;
            }

            let Some(first_param) = parameters.args.first() else {
                return false;
            };

            if first_param.uses_pep_484_positional_only_convention() {
                return false;
            }

            if literal.is_staticmethod(db) && literal.name(db) != "__new__" {
                return false;
            }

            let Some(class_definition) = index.class_definition_of_method(db, scope) else {
                return false;
            };

            // `self` and `cls` are always positional-only if the next parameter uses the
            // PEP-484 convention.
            if parameters
                .args
                .get(1)
                .is_some_and(ParameterWithDefault::uses_pep_484_positional_only_convention)
            {
                return true;
            }

            // If there isn't any parameter other than `self`/`cls`,
            // or there is but it isn't using the PEP-484 convention,
            // then `self`/`cls` are only implicitly positional-only if
            // it is a protocol class.
            original_class_type(db, class_definition)
                .map(|class_literal| class_literal.default_specialization(db))
                .is_some_and(|class| class.is_protocol(db))
        }

        let scope = self.body_scope(db);
        let index = semantic_index(db, scope.program_file(db));
        let env = &ProgramEnvironment::from_program(index.program);
        let module = parsed_module(db, index.python_file).load(db);
        let file_scope_id = scope.file_scope_id(db);
        let function_stmt_node = function_node_ref(index, file_scope_id).node(&module);
        let definition = index.expect_single_definition(db, function_stmt_node);
        let pep695_ctx = function_stmt_node
            .type_params
            .as_ref()
            .and_then(|type_params| {
                GenericContext::from_type_params(db, index, definition, type_params)
            });

        let has_implicitly_positional_first_parameter = has_implicitly_positional_only_first_param(
            db,
            self,
            function_stmt_node,
            file_scope_id,
            index,
        );

        let mut raw_signature = Signature::from_function(
            db,
            pep695_ctx,
            definition,
            function_stmt_node,
            has_implicitly_positional_first_parameter,
            return_callable_typevar_scope,
        );

        let generic_context = raw_signature.generic_context;
        raw_signature.add_implicit_self_annotation(db, env, || {
            let is_staticmethod = self.is_staticmethod(db);
            let is_dunder_new = self.name(db) == "__new__";
            if is_staticmethod && !is_dunder_new {
                return None;
            }

            // We have not yet added an implicit annotation to the `self` parameter, so any
            // typevars that currently appear in the method's generic context come from explicit
            // annotations.
            let method_has_explicit_self = generic_context
                .is_some_and(|context| context.variables(db).any(|v| v.typevar(db).is_self(db)));

            let class_scope_id = definition.scope(db);
            let class_scope = index.scope(class_scope_id.file_scope_id(db));
            let class_node = class_scope.node().as_class()?;
            let class_def = index.expect_single_definition(db, class_node);
            let class_literal = original_class_type(db, class_def)?;
            let class_is_generic = class_literal.generic_context(db).is_some();
            let class_is_fallback = class_literal
                .known(db)
                .is_some_and(KnownClass::is_fallback_class);

            // Normally we implicitly annotate `self` or `cls` with `Self` or `type[Self]`, and
            // create a `Self` typevar that we then have to solve for whenever this method is
            // called. As an optimization, we can skip creating that typevar in certain situations:
            //
            //   - The method cannot use explicit `Self` in any other parameter annotations,
            //     or in its return type. If it does, then we really do need specialization
            //     inference at each call site to see which specific instance type should be
            //     used in those other parameters / return type.
            //
            //   - The class cannot be generic. If it is, then we might need an actual `Self`
            //     typevar to help carry through constraints that relate the instance type to
            //     other typevars in the method signature.
            //
            //   - The class cannot be a "fallback class". A fallback class is used like a mixin,
            //     and so we need specialization inference to determine the "real" class that the
            //     fallback is augmenting. (See KnownClass::is_fallback_class for more details.)
            //
            // We cannot skip creating `Self` if return type inference is active. Otherwise, a function
            // like `def method(self): return self`, that has an inferred return type of `Self`, would
            // not be generic.
            let return_type_inference_is_active = function_stmt_node.returns.is_none()
                && db
                    .analysis_settings(self.file(db))
                    .return_type_inference
                    .is_active()
                && !self.is_exempt_from_return_type_inference(db);

            if method_has_explicit_self
                || class_is_generic
                || class_is_fallback
                || return_type_inference_is_active
            {
                let scope_id = definition.scope(db);
                let typevar_binding_context = Some(definition);
                let index = semantic_index(db, scope_id.program_file(db));
                let class = nearest_enclosing_class(db, index, scope_id).unwrap();

                let typing_self = typing_self(db, scope_id, typevar_binding_context, class.into())
                    .expect(
                        "We should always find the surrounding class \
                     for an implicit self: Self annotation",
                    );

                if self.is_classmethod(db) || is_dunder_new {
                    Some(SubclassOfType::from(
                        db,
                        env,
                        SubclassOfInner::TypeVar(typing_self),
                    ))
                } else {
                    Some(Type::TypeVar(typing_self))
                }
            } else {
                // If skip creating the typevar, we use "instance of class" or "subclass of
                // class" as the implicit annotation instead.
                if self.is_classmethod(db) || is_dunder_new {
                    Some(SubclassOfType::from(
                        db,
                        env,
                        SubclassOfInner::Class(ClassType::NonGeneric(class_literal)),
                    ))
                } else {
                    Some(class_literal.to_non_generic_instance(db, env))
                }
            }
        });

        raw_signature
    }

    pub(crate) fn parameter_span(
        self,
        db: &'db dyn Db,
        parameter_index: Option<usize>,
    ) -> (Span, Span) {
        let file = self.file(db);
        let span = Span::from(file);
        let module = parsed_module(db, self.python_file(db)).load(db);
        let func_def = self.node(db, file, &module);
        let range = parameter_index
            .and_then(|parameter_index| {
                func_def
                    .parameters
                    .iter()
                    .nth(parameter_index)
                    .map(|param| param.range())
            })
            .unwrap_or(func_def.parameters.range);
        let name_span = span.clone().with_range(func_def.name.range);
        let parameter_span = span.with_range(range);
        (name_span, parameter_span)
    }

    pub(crate) fn spans(self, db: &'db dyn Db) -> FunctionSpans {
        let file = self.file(db);
        let span = Span::from(file);
        let module = parsed_module(db, self.python_file(db)).load(db);
        let func_def = self.node(db, file, &module);
        let return_type_range = func_def.returns.as_ref().map(|returns| returns.range());
        let mut signature = func_def.name.range.cover(func_def.parameters.range);
        if let Some(return_type_range) = return_type_range {
            signature = signature.cover(return_type_range);
        }
        FunctionSpans {
            signature: span.clone().with_range(signature),
            name: span.clone().with_range(func_def.name.range),
            parameters: span.clone().with_range(func_def.parameters.range),
            return_type: return_type_range.map(|range| span.clone().with_range(range)),
            decorators_and_header: span.with_range(signature.cover_offset(func_def.start())),
        }
    }
}

/// Representation of a function definition in the AST, along with any previous overloads of the
/// function. Each overload can be separately generic or not, and each generic overload uses
/// distinct typevars.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, get_size2::GetSize, salsa::SalsaValue)]
pub struct FunctionLiteral<'db> {
    pub(crate) last_definition: OverloadLiteral<'db>,
    overloaded: bool,
    last_definition_is_classmethod: bool,
    last_definition_is_staticmethod: bool,
}

impl<'db> FunctionLiteral<'db> {
    pub(super) fn new(
        db: &'db dyn Db,
        last_definition: OverloadLiteral<'db>,
        index: &SemanticIndex<'db>,
        node: &ast::StmtFunctionDef,
        definition: Definition<'db>,
    ) -> Self {
        let decorators = last_definition.decorators(db);
        Self {
            last_definition,
            last_definition_is_classmethod: decorators.contains(FunctionDecorators::CLASSMETHOD)
                || is_implicit_classmethod(&node.name),
            last_definition_is_staticmethod: decorators.contains(FunctionDecorators::STATICMETHOD)
                || is_implicit_staticmethod(&node.name),
            overloaded: decorators.contains(FunctionDecorators::OVERLOAD)
                || last_definition
                    .previous_overload(db, index, node, definition)
                    .is_some(),
        }
    }

    /// Ignore previous overloads when applying decorators to an individual definition.
    pub(super) const fn without_overloads(self) -> Self {
        Self {
            overloaded: false,
            ..self
        }
    }

    /// Preserve the overload set and last-definition identity while updating decorator metadata.
    pub(super) fn with_last_definition_metadata(
        self,
        db: &'db dyn Db,
        decorated: OverloadLiteral<'db>,
    ) -> Self {
        let definition = self.last_definition;
        Self {
            last_definition: OverloadLiteral::new(
                db,
                definition.name(db),
                definition.known(db),
                definition.body_scope(db),
                definition.decorators(db),
                decorated.deprecated(db),
                decorated.dataclass_transformer_params(db),
                definition.has_explicit_return_annotation(db),
                definition.kind(db),
            ),
            ..self
        }
    }

    fn name(self, db: &'db dyn Db) -> &'db ast::name::Name {
        // All of the overloads of a function literal should have the same name.
        self.last_definition.name(db)
    }

    fn known(self, db: &'db dyn Db) -> Option<KnownFunction> {
        // Whether a function is known is based on its name (and its containing module's name), so
        // all overloads should be known (or not) equivalently.
        self.last_definition.known(db)
    }

    fn has_known_decorator(self, db: &'db dyn Db, decorator: FunctionDecorators) -> bool {
        self.iter_overloads_and_implementation(db)
            .any(|overload| overload.decorators(db).contains(decorator))
    }

    /// Whether every definition is explicitly or implicitly a classmethod.
    fn is_classmethod(self, db: &'db dyn Db) -> bool {
        self.last_definition_is_classmethod
            && (!self.overloaded
                || self.all_definitions_match(db, |definition| definition.is_classmethod(db)))
    }

    /// Whether every definition is explicitly or implicitly a staticmethod.
    fn is_staticmethod(self, db: &'db dyn Db) -> bool {
        self.last_definition_is_staticmethod
            && (!self.overloaded
                || self.all_definitions_match(db, |definition| definition.is_staticmethod(db)))
    }

    /// Check all overloads and the implementation. During cycle recovery, overload
    /// discovery can return no definitions, in which case neither decorator applies.
    fn all_definitions_match(
        self,
        db: &'db dyn Db,
        predicate: impl Fn(OverloadLiteral<'db>) -> bool,
    ) -> bool {
        let mut definitions = self.iter_overloads_and_implementation(db);
        definitions.next().is_some_and(&predicate) && definitions.all(predicate)
    }

    /// If the implementation of this function is deprecated, returns the `@warnings.deprecated`.
    ///
    /// Checking if an overload is deprecated requires deeper call analysis.
    fn implementation_deprecated(self, db: &'db dyn Db) -> Option<DeprecatedInstance<'db>> {
        let (_overloads, implementation) = self.overloads_and_implementation(db);
        implementation.and_then(|overload| overload.deprecated(db))
    }

    fn definition(self, db: &'db dyn Db) -> Definition<'db> {
        self.last_definition.definition(db)
    }

    fn parameter_span(self, db: &'db dyn Db, parameter_index: Option<usize>) -> (Span, Span) {
        self.last_definition.parameter_span(db, parameter_index)
    }

    fn spans(self, db: &'db dyn Db) -> FunctionSpans {
        self.last_definition.spans(db)
    }

    pub(super) fn declarations_rev(
        self,
        db: &'db dyn Db,
    ) -> impl Iterator<Item = Definition<'db>> + 'db {
        let previous = self
            .overloaded
            .then_some(self.last_definition)
            .into_iter()
            .flat_map(move |last| last.previous_overloads(db));
        std::iter::once(self.last_definition)
            .chain(previous)
            .map(move |overload| overload.definition(db))
    }

    fn overloads_and_implementation(
        self,
        db: &'db dyn Db,
    ) -> (&'db [OverloadLiteral<'db>], Option<OverloadLiteral<'db>>) {
        #[salsa::tracked(
            returns(ref),
            cycle_initial=|_, _, _, _| (Box::default(), None),
            heap_size=ruff_memory_usage::heap_size,
        )]
        fn overloads_and_implementation_inner<'db>(
            db: &'db dyn Db,
            self_overload: OverloadLiteral<'db>,
        ) -> (Box<[OverloadLiteral<'db>]>, Option<OverloadLiteral<'db>>) {
            let mut overloads: Vec<_> = self_overload.previous_overloads(db).collect();

            // Overloads are inserted in reverse order, from bottom to top.
            overloads.reverse();

            let implementation = if self_overload.is_overload(db) {
                overloads.push(self_overload);
                None
            } else {
                Some(self_overload)
            };

            (overloads.into_boxed_slice(), implementation)
        }

        if !self.overloaded {
            return (&[], Some(self.last_definition));
        }

        let (overloads, implementation) =
            overloads_and_implementation_inner(db, self.last_definition);
        (overloads.as_ref(), *implementation)
    }

    pub(super) fn has_separate_implementation(self, db: &'db dyn Db) -> bool {
        self.overloaded && !self.last_definition.is_overload(db)
    }

    fn iter_overloads_and_implementation(
        self,
        db: &'db dyn Db,
    ) -> impl DoubleEndedIterator<Item = OverloadLiteral<'db>> + 'db {
        let (overloads, implementation) = self.overloads_and_implementation(db);
        overloads.iter().copied().chain(implementation)
    }

    /// Typed externally-visible signature for this function.
    ///
    /// This is the signature as seen by external callers, possibly modified by decorators and/or
    /// overloaded.
    ///
    /// ## Warning
    ///
    /// This uses the semantic index to find the definition of the function. This means that if the
    /// calling query is not in the same file as this function is defined in, then this will create
    /// a cross-module dependency directly on the full AST which will lead to cache
    /// over-invalidation.
    fn signature(self, db: &'db dyn Db) -> CallableSignature<'db> {
        // We only include an implementation (i.e. a definition not decorated with `@overload`) if
        // it's the only definition.
        let (overloads, implementation) = self.overloads_and_implementation(db);
        if let Some(implementation) = implementation
            && overloads.is_empty()
        {
            return CallableSignature::single(implementation.signature(db));
        }

        CallableSignature::from_overloads(overloads.iter().enumerate().flat_map(
            |(source_overload_index, overload)| {
                // The last overload may still be inferred, so querying its binding would create a cycle.
                if *overload == self.last_definition {
                    Either::Left(std::iter::once(
                        overload
                            .signature(db)
                            .with_source_overload_index(Some(source_overload_index)),
                    ))
                } else {
                    Either::Right(overload.decorated_signatures(db).map(move |signature| {
                        signature.with_source_overload_index(Some(source_overload_index))
                    }))
                }
            },
        ))
    }

    /// Typed externally-visible signature of the last overload or implementation of this function.
    ///
    /// ## Warning
    ///
    /// This uses the semantic index to find the definition of the function. This means that if the
    /// calling query is not in the same file as this function is defined in, then this will create
    /// a cross-module dependency directly on the full AST which will lead to cache
    /// over-invalidation.
    fn last_definition_signature(self, db: &'db dyn Db) -> Signature<'db> {
        self.last_definition.signature(db)
    }

    /// Typed externally-visible "raw" signature of the last overload or implementation of this function.
    /// The `return_callable_typevar_scope` controls whether type variables that only appear in a
    /// return-position `Callable` stay bound to the function or move to the returned callable.
    ///
    /// ## Warning
    ///
    /// This uses the semantic index to find the definition of the function. This means that if the
    /// calling query is not in the same file as this function is defined in, then this will create
    /// a cross-module dependency directly on the full AST which will lead to cache
    /// over-invalidation.
    fn last_definition_raw_signature(
        self,
        db: &'db dyn Db,
        return_callable_typevar_scope: ReturnCallableTypeVarScope,
    ) -> Signature<'db> {
        self.last_definition
            .raw_signature(db, return_callable_typevar_scope)
    }

    /// Return `Some()` if this function is an abstract method.
    ///
    /// A method can be abstract if it is explicitly decorated with `@abstractmethod`,
    /// or if it is an overloaded `Protocol` method without an implementation,
    /// or if it is a `Protocol` method with a body that solely consists of `pass`/`...`
    /// statements, or if it is a `Protocol` method that only has a docstring,
    /// or if it is a `Protocol` method whose body only consists of a single
    /// `raise NotImplementedError` statement.
    fn as_abstract_method(
        self,
        db: &'db dyn Db,
        enclosing_class: ClassType<'db>,
    ) -> Option<AbstractMethodKind> {
        if self.has_known_decorator(db, FunctionDecorators::ABSTRACT_METHOD) {
            return Some(AbstractMethodKind::Explicit);
        }
        if self.last_definition.file(db).is_stub(db) {
            return None;
        }
        if !enclosing_class.is_protocol(db) {
            return None;
        }
        match self.body_kind(db) {
            FunctionBodyKind::Stub => Some(AbstractMethodKind::ImplicitDueToStubBody),
            FunctionBodyKind::AlwaysRaisesNotImplementedError => {
                Some(AbstractMethodKind::ImplicitDueToAlwaysRaising)
            }
            FunctionBodyKind::Regular => None,
        }
    }

    /// Returns the [`FunctionBodyKind`] of this function.
    ///
    /// For functions without an implementation (e.g., overloaded functions),
    /// returns [`FunctionBodyKind::Stub`].
    pub(super) fn body_kind(self, db: &'db dyn Db) -> FunctionBodyKind {
        #[salsa::tracked(returns(copy))]
        fn implementation_body_kind<'db>(
            db: &'db dyn Db,
            implementation: OverloadLiteral<'db>,
        ) -> FunctionBodyKind {
            let definition = implementation.definition(db);
            let program_file = definition.program_file(db);
            let python_file = program_file.python_file(db);
            let env = ProgramEnvironment::from_file(program_file);
            let file = python_file.file(db);
            let module = parsed_module(db, python_file).load(db);
            let node = implementation.node(db, file, &module);
            function_body_kind(db, &env, node, |expr| {
                definition_expression_type(db, definition, expr)
            })
        }

        let (_, implementation) = self.overloads_and_implementation(db);
        let Some(implementation) = implementation else {
            return FunctionBodyKind::Stub;
        };
        implementation_body_kind(db, implementation)
    }

    /// Returns `true` if this function has a trivial body.
    ///
    /// A trivial body is one that consists only of `...`, `pass`, or
    /// `raise NotImplementedError`.
    ///
    /// Methods defined in stub files are never considered to have trivial bodies,
    /// since stubs use `...` as a placeholder regardless of the runtime implementation.
    fn has_trivial_body(self, db: &'db dyn Db) -> bool {
        !self.last_definition.file(db).is_stub(db)
            && matches!(
                self.body_kind(db),
                FunctionBodyKind::Stub | FunctionBodyKind::AlwaysRaisesNotImplementedError
            )
    }
}

/// ## Warning
///
/// This uses the semantic index to find the definition of the function. This means that if the
/// calling query is not in the same file as this function is defined in, then this will create
/// a cross-module dependency directly on the full AST which will lead to cache
/// over-invalidation. Cross-module callers should use the tracked
/// [`FunctionType::last_definition_raw_signature`] query instead.
pub(super) fn same_module_uncached_raw_signature<'db>(
    db: &'db dyn Db,
    function: FunctionType<'db>,
    return_callable_typevar_scope: ReturnCallableTypeVarScope,
) -> Signature<'db> {
    function
        .literal(db)
        .last_definition_raw_signature(db, return_callable_typevar_scope)
}

/// Indicates whether a method is explicitly or implicitly abstract.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, get_size2::GetSize)]
pub(super) enum AbstractMethodKind {
    /// The method is explicitly marked as abstract using `@abstractmethod`.
    Explicit,
    /// The method is implicitly abstract due to being in a `Protocol` class without an
    /// implementation.
    ImplicitDueToStubBody,
    /// The method is implicitly abstract due to being in a `Protocol` class with a body that
    /// solely consists of `raise NotImplementedError` statements.
    ImplicitDueToAlwaysRaising,
}

impl AbstractMethodKind {
    pub(super) const fn is_explicit(self) -> bool {
        matches!(self, AbstractMethodKind::Explicit)
    }

    pub(super) const fn is_implicit_due_to_stub_body(self) -> bool {
        matches!(self, AbstractMethodKind::ImplicitDueToStubBody)
    }
}

/// Contains potentially modified signatures for a function literal.
///
/// This uncommon payload is boxed to keep ordinary function types small.
#[derive(Clone, Debug, PartialEq, Eq, Hash, get_size2::GetSize, salsa::SalsaValue)]
pub struct UpdatedFunctionSignatures<'db> {
    /// Contains a potentially modified signature for this function literal, in case certain
    /// operations (like type mappings) have been applied to it.
    ///
    /// See also: [`FunctionLiteral::signature`].
    signature: Option<CallableSignature<'db>>,

    /// Contains the potentially modified callables for the implementation of an overloaded
    /// function, in case decorators or type mappings have been applied to it. Each callable can
    /// itself be overloaded.
    ///
    /// See also: [`FunctionLiteral::last_definition_signature`].
    implementation_callables: Option<Box<[CallableType<'db>]>>,

    /// Retains the owner's type arguments for return types inferred after member lookup.
    /// Static methods have no receiver from which these arguments could be recovered.
    class_specialization: Option<Specialization<'db>>,
}

impl<'db> UpdatedFunctionSignatures<'db> {
    fn new(
        signature: Option<CallableSignature<'db>>,
        implementation_callables: Option<Box<[CallableType<'db>]>>,
        class_specialization: Option<Specialization<'db>>,
    ) -> Option<Box<Self>> {
        (signature.is_some()
            || implementation_callables.is_some()
            || class_specialization.is_some())
        .then(|| {
            Box::new(Self {
                signature,
                implementation_callables,
                class_specialization,
            })
        })
    }
}

/// Represents a function type, which might be a non-generic function, or a specialization of a
/// generic function.
#[salsa::interned(debug, constructor=new_internal, heap_size=ruff_memory_usage::heap_size)]
pub struct FunctionType<'db> {
    #[returns(copy)]
    pub(crate) literal: FunctionLiteral<'db>,

    #[returns(ref)]
    updated_signatures: Option<Box<UpdatedFunctionSignatures<'db>>>,

    /// This field is used to override the descriptor kind inferred from the function's declaration.
    /// When it is set to `None`, the kind is inferred from the decorators on the function definition
    /// (e.g. `@classmethod`). This field is set to `Some(..)` to override that kind after applying
    /// decorators or descriptor access; for example, extracting a classmethod's `__func__` sets it
    /// to `Some(CallableTypeKind::FunctionLike)`.
    #[returns(copy)]
    descriptor_kind: Option<CallableTypeKind>,
}

// The Salsa heap is tracked separately.
impl get_size2::GetSize for FunctionType<'_> {}

pub(super) fn walk_function_type<'db, V: super::visitor::TypeVisitor<'db> + ?Sized>(
    db: &'db dyn Db,
    function: FunctionType<'db>,
    visitor: &V,
) {
    if let Some(callable_signature) = function.updated_signature(db) {
        for signature in &callable_signature.overloads {
            visitor.visit_signature(db, signature);
        }
    }
    if let Some(callables) = function.updated_implementation_callables(db) {
        for callable in callables {
            visitor.visit_callable_type(db, *callable);
        }
    }
    if let Some(specialization) = function.class_specialization(db) {
        walk_specialization_types(db, specialization, visitor);
    }
}

/// The result of return type inference for a function.
///
/// For a recursive generator `f(n)` with a base case of `return 0` and a recursive case of
/// `return (yield from f(n - 1))`, we initially infer `Literal[0] | Divergent`. We let cycle
/// recovery work directly on this union instead of eagerly wrapping it in `GeneratorType`,
/// which would require unwrapping and rewrapping it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, get_size2::GetSize, salsa::SalsaValue)]
enum InferredReturnType<'db> {
    /// The full type of the call, which needs no further wrapping.
    ///
    /// For an ordinary function, this is the type of the value it returns.
    /// For a generator or async generator that inherits a return annotation,
    /// this is the inherited type, such as `Iterator[int]` or `AsyncIterator[int]`.
    Plain(Type<'db>),
    /// The type of `await f()` for an async function `f`. Calling `f` returns
    /// a coroutine with this type as its third type argument.
    Coroutine { return_ty: Type<'db> },
    /// The types of values yielded by `f()` and of the result of `yield from f()`.
    Generator {
        yield_ty: Type<'db>,
        return_ty: Type<'db>,
        overridable: bool,
    },
    /// The type of values yielded by an async generator. Python only allows
    /// a bare `return` in an async generator, so there is no return type to store.
    AsyncGenerator {
        yield_ty: Type<'db>,
        overridable: bool,
    },
}

impl<'db> InferredReturnType<'db> {
    fn into_type(self, db: &'db dyn Db, env: &ProgramEnvironment<'db>) -> Type<'db> {
        let (generator, overridable) = match self {
            Self::Plain(ty) => return ty,
            Self::Coroutine { return_ty } => {
                return KnownClass::CoroutineType.to_specialized_instance(
                    db,
                    env,
                    &[Type::any(), Type::any(), return_ty],
                );
            }
            Self::Generator {
                yield_ty,
                return_ty,
                overridable,
            } => {
                let generator = KnownClass::GeneratorType.to_specialized_instance(
                    db,
                    env,
                    &[yield_ty, Type::any(), return_ty],
                );
                (generator, overridable)
            }
            Self::AsyncGenerator {
                yield_ty,
                overridable,
            } => {
                let generator = KnownClass::AsyncGeneratorType.to_specialized_instance(
                    db,
                    env,
                    &[yield_ty, Type::any()],
                );
                (generator, overridable)
            }
        };
        // An override can return a different kind of iterator, not just a generator
        // with a different return type.
        if overridable {
            UnionType::from_two_elements(db, env, generator, Type::unknown())
        } else {
            generator
        }
    }

    fn cycle_normalized(
        self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        previous: Self,
        cycle: &salsa::Cycle,
    ) -> Self {
        let (previous_yield, previous_return) = match previous {
            // The initial cycle value is `Plain(Divergent)` for every function kind.
            Self::Plain(ty) if ty.is_divergent() => (Some(ty), Some(ty)),
            Self::Plain(ty) | Self::Coroutine { return_ty: ty } => (None, Some(ty)),
            Self::Generator {
                yield_ty,
                return_ty,
                ..
            } => (Some(yield_ty), Some(return_ty)),
            Self::AsyncGenerator { yield_ty, .. } => (Some(yield_ty), None),
        };
        let normalize = |ty: Type<'db>, previous: Option<Type<'db>>| {
            previous.map_or(ty, |prev| ty.cycle_normalized(db, env, prev, cycle))
        };
        match self {
            Self::Plain(ty) => Self::Plain(normalize(ty, previous_return)),
            Self::Coroutine { return_ty } => Self::Coroutine {
                return_ty: normalize(return_ty, previous_return),
            },
            Self::Generator {
                yield_ty,
                return_ty,
                overridable,
            } => Self::Generator {
                overridable,
                yield_ty: normalize(yield_ty, previous_yield),
                return_ty: normalize(return_ty, previous_return),
            },
            Self::AsyncGenerator {
                yield_ty,
                overridable,
            } => Self::AsyncGenerator {
                overridable,
                yield_ty: normalize(yield_ty, previous_yield),
            },
        }
    }
}

#[salsa::tracked]
impl<'db> FunctionType<'db> {
    pub(crate) fn new(
        db: &'db dyn Db,
        literal: FunctionLiteral<'db>,
        updated_signatures: Option<Box<UpdatedFunctionSignatures<'db>>>,
    ) -> Self {
        Self::new_internal(db, literal, updated_signatures, None)
    }

    pub(super) fn underlying_function(self, db: &'db dyn Db) -> Self {
        if self.is_classmethod(db) || self.is_staticmethod(db) {
            self.with_descriptor_kind(db, CallableTypeKind::FunctionLike)
        } else {
            self
        }
    }

    pub(super) fn with_descriptor_kind(self, db: &'db dyn Db, kind: CallableTypeKind) -> Self {
        // Keep the original representation when wrapping and unwrapping returns to
        // the declaration's kind, so the same function retains a single identity.
        let declared = Self::new_internal(db, self.literal(db), self.updated_signatures(db), None);
        if declared.callable_type_kind(db) == kind {
            return declared;
        }
        Self::new_internal(
            db,
            self.literal(db),
            self.updated_signatures(db),
            Some(kind),
        )
    }

    pub(super) fn without_updated_signatures(self, db: &'db dyn Db) -> Self {
        Self::new_internal(db, self.literal(db), None, self.descriptor_kind(db))
    }

    pub(super) fn updated_signature(self, db: &'db dyn Db) -> Option<&'db CallableSignature<'db>> {
        self.updated_signatures(db)
            .as_deref()
            .and_then(|updated| updated.signature.as_ref())
    }

    fn updated_implementation_signature(self, db: &'db dyn Db) -> Option<&'db Signature<'db>> {
        let [callable] = self.updated_implementation_callables(db)? else {
            return None;
        };
        let [signature] = callable.signatures(db).overloads.as_slice() else {
            return None;
        };
        Some(signature)
    }

    fn class_specialization(self, db: &'db dyn Db) -> Option<Specialization<'db>> {
        self.updated_signatures(db)
            .as_deref()
            .and_then(|updated| updated.class_specialization)
    }

    fn updated_implementation_callables(self, db: &'db dyn Db) -> Option<&'db [CallableType<'db>]> {
        self.updated_signatures(db)
            .as_deref()
            .and_then(|updated| updated.implementation_callables.as_deref())
    }

    /// Return all effective implementation callables, falling back to the raw implementation.
    pub(super) fn implementation_callables(self, db: &'db dyn Db) -> Cow<'db, [CallableType<'db>]> {
        self.updated_implementation_callables(db).map_or_else(
            || {
                Cow::Owned(vec![CallableType::single(
                    db,
                    self.last_definition_signature(db).clone(),
                )])
            },
            Cow::Borrowed,
        )
    }

    /// Retain decorated implementation callables without changing the caller-visible overloads.
    pub(super) fn with_implementation_callables(
        self,
        db: &'db dyn Db,
        implementation_callables: Box<[CallableType<'db>]>,
    ) -> Self {
        Self::new_internal(
            db,
            self.literal(db),
            UpdatedFunctionSignatures::new(
                self.updated_signature(db).cloned(),
                Some(implementation_callables),
                self.class_specialization(db),
            ),
            self.descriptor_kind(db),
        )
    }

    pub(crate) fn with_inherited_generic_context(
        self,
        db: &'db dyn Db,
        inherited_generic_context: GenericContext<'db>,
    ) -> Self {
        self.map_signatures(db, |signature| {
            signature.with_inherited_generic_context(db, inherited_generic_context)
        })
    }

    /// Transforms the public overloads and any separate implementation signatures.
    pub(super) fn map_signatures(
        self,
        db: &'db dyn Db,
        mut map: impl FnMut(&CallableSignature<'db>) -> CallableSignature<'db>,
    ) -> Self {
        let signature = self.signature(db);
        let updated_signature = map(signature);
        let mut changed = updated_signature != *signature;
        let literal = self.literal(db);
        let updated_implementation_callables = literal.has_separate_implementation(db).then(|| {
            self.implementation_callables(db)
                .iter()
                .map(|callable| {
                    let mapped = callable.with_signatures(db, map(callable.signatures(db)));
                    changed |= mapped != *callable;
                    mapped
                })
                .collect()
        });
        if !changed {
            return self;
        }
        Self::new_internal(
            db,
            literal,
            UpdatedFunctionSignatures::new(
                Some(updated_signature),
                updated_implementation_callables,
                self.class_specialization(db),
            ),
            self.descriptor_kind(db),
        )
    }

    pub(crate) fn apply_type_mapping_impl<'a>(
        self,
        db: &'db dyn Db,
        type_mapping: &TypeMapping<'a, 'db>,
        tcx: TypeContext<'db>,
        visitor: &ApplyTypeMappingVisitor<'_, 'db>,
    ) -> Self {
        // Returned-callable rescoping and type-alias specialization should not rebuild signatures from the
        // function literal; doing so can re-enter recursive `TypeOf` evaluation.
        let literal = self.literal(db);
        let (updated_signature, updated_implementation_callables) = if type_mapping.is_structural()
            || matches!(
                type_mapping,
                TypeMapping::ApplySpecialization(specialization)
                    | TypeMapping::ApplySpecializationWithMaterialization { specialization, .. }
                    if specialization.preserves_lazy_signatures()
            ) {
            (
                self.updated_signature(db).map(|signature| {
                    signature.apply_type_mapping_impl(db, type_mapping, tcx, visitor)
                }),
                self.updated_implementation_callables(db).map(|callables| {
                    callables
                        .iter()
                        .map(|callable| {
                            callable.apply_type_mapping_impl(db, type_mapping, tcx, visitor)
                        })
                        .collect()
                }),
            )
        } else {
            (
                Some(
                    self.signature(db)
                        .apply_type_mapping_impl(db, type_mapping, tcx, visitor),
                ),
                literal.has_separate_implementation(db).then(|| {
                    self.implementation_callables(db)
                        .iter()
                        .map(|callable| {
                            callable.apply_type_mapping_impl(db, type_mapping, tcx, visitor)
                        })
                        .collect()
                }),
            )
        };

        let class_specialization = match self.class_specialization(db) {
            Some(specialization) => {
                Some(specialization.apply_type_mapping_impl(db, type_mapping, &[], visitor))
            }
            None => match type_mapping {
                TypeMapping::ApplySpecialization(specialization)
                | TypeMapping::ApplySpecializationWithMaterialization { specialization, .. }
                    if specialization.specialize_self_domain()
                        && db
                            .analysis_settings(self.file(db))
                            .return_type_inference
                            .is_active()
                        && !self.file(db).is_stub(db)
                        && !self.has_explicit_return_annotation(db) =>
                {
                    // When we call an unannotated method on a type like `Box[int]`, where `Box[T]`
                    // is a generic type, we might later need to specialize the inferred return type
                    // of `method`, which might refer to the class-scoped type variable `T`. For
                    // example:
                    //
                    //     class Box[T]:
                    //         value: T
                    //         def get(self): return self.value
                    //
                    // When calling `Box[int]().get()`, the inferred return type (naively inferred as `T`)
                    // should be specialized to `int`. We therefore retain the specialization here, as it
                    // cannot be recovered from the specialized signature in all cases (e.g. static methods).
                    specialization.as_specialization(db)
                }
                _ => None,
            },
        };

        if updated_signature.is_none()
            && updated_implementation_callables.is_none()
            && class_specialization.is_none()
        {
            self
        } else {
            Self::new_internal(
                db,
                literal,
                UpdatedFunctionSignatures::new(
                    updated_signature,
                    updated_implementation_callables,
                    class_specialization,
                ),
                self.descriptor_kind(db),
            )
        }
    }

    /// Default dataclass parameters when this function is used as a decorator or decorator factory.
    pub(super) fn dataclass_params(self, db: &'db dyn Db) -> Option<DataclassParams<'db>> {
        // Ideally, either the implementation, or exactly one of the overloads
        // of the function can have the dataclass_transform decorator applied.
        // However, we do not yet enforce this, and in the case of multiple
        // applications of the decorator, we will only consider the last one.
        let params = self
            .iter_overloads_and_implementation(db)
            .rev()
            .find_map(|overload| overload.dataclass_transformer_params(db))?;
        let mut flags = DataclassFlags::from(params.flags(db));
        flags.set(DataclassFlags::ATTRS, attrs::is_known_decorator(db, self));
        Some(DataclassParams::new(db, flags, params.field_specifiers(db)))
    }

    pub(crate) fn with_dataclass_transformer_params(
        self,
        db: &'db dyn Db,
        params: DataclassTransformerParams<'db>,
    ) -> Self {
        // A decorator only applies to the specific overload that it is attached to, not to all
        // previous overloads.
        let literal = self.literal(db);
        let literal = FunctionLiteral {
            last_definition: literal
                .last_definition
                .with_dataclass_transformer_params(db, params),
            ..literal
        };
        Self::new_internal(
            db,
            literal,
            UpdatedFunctionSignatures::new(None, None, self.class_specialization(db)),
            self.descriptor_kind(db),
        )
    }

    pub(crate) fn with_deprecated(
        self,
        db: &'db dyn Db,
        deprecated: DeprecatedInstance<'db>,
    ) -> Self {
        // A decorator only applies to the specific overload that it is attached to, not to all
        // previous overloads.
        let literal = self.literal(db);
        let literal = FunctionLiteral {
            last_definition: literal.last_definition.with_deprecated(db, deprecated),
            ..literal
        };
        Self::new_internal(
            db,
            literal,
            self.updated_signatures(db),
            self.descriptor_kind(db),
        )
    }

    /// Returns the [`File`] in which this function is defined.
    pub(crate) fn file(self, db: &'db dyn Db) -> File {
        self.literal(db).last_definition.file(db)
    }

    pub(crate) fn python_file(self, db: &'db dyn Db) -> PythonFile<'db> {
        self.literal(db).last_definition.python_file(db)
    }

    pub(crate) fn program_file(self, db: &'db dyn Db) -> ProgramFile<'db> {
        self.literal(db).last_definition.program_file(db)
    }

    /// Returns the AST node for this function.
    pub(super) fn node<'ast>(
        self,
        db: &dyn Db,
        file: File,
        module: &'ast ParsedModuleRef,
    ) -> &'ast ast::StmtFunctionDef {
        self.literal(db).last_definition.node(db, file, module)
    }

    pub(crate) fn name(self, db: &'db dyn Db) -> &'db ast::name::Name {
        self.literal(db).name(db)
    }

    pub(crate) fn known(self, db: &'db dyn Db) -> Option<KnownFunction> {
        self.literal(db).known(db)
    }

    pub(crate) fn is_known(self, db: &'db dyn Db, known_function: KnownFunction) -> bool {
        self.known(db) == Some(known_function)
    }

    /// Returns if any of the overloads of this function have a particular decorator.
    ///
    /// Some decorators are expected to appear on every overload; others are expected to appear
    /// only the implementation or first overload. This method does not check either of those
    /// conditions.
    pub(crate) fn has_known_decorator(
        self,
        db: &'db dyn Db,
        decorator: FunctionDecorators,
    ) -> bool {
        self.literal(db).has_known_decorator(db, decorator)
    }

    /// Whether this function acts as a classmethod after any descriptor override.
    pub(crate) fn is_classmethod(self, db: &'db dyn Db) -> bool {
        self.descriptor_kind(db).map_or_else(
            || self.literal(db).is_classmethod(db),
            |kind| kind == CallableTypeKind::ClassMethodLike,
        )
    }

    /// Whether this function acts as a staticmethod after any descriptor override.
    pub(crate) fn is_staticmethod(self, db: &'db dyn Db) -> bool {
        self.descriptor_kind(db).map_or_else(
            || self.has_staticmethod_declaration(db),
            |kind| kind == CallableTypeKind::StaticMethodLike,
        )
    }

    /// Whether this function was declared as a staticmethod, even if descriptor access has
    /// already exposed the ordinary function. Diagnostics can still use its declaration kind.
    pub(super) fn has_staticmethod_declaration(self, db: &'db dyn Db) -> bool {
        self.literal(db).is_staticmethod(db)
    }

    /// Returns true if this function has an implicit `self` or `cls` receiver parameter.
    pub(crate) fn has_implicit_receiver(self, db: &'db dyn Db) -> bool {
        self.literal(db).last_definition.has_implicit_receiver(db)
    }

    /// If the implementation of this function is deprecated, returns the `@warnings.deprecated`.
    ///
    /// Checking if an overload is deprecated requires deeper call analysis.
    pub(crate) fn implementation_deprecated(
        self,
        db: &'db dyn Db,
    ) -> Option<DeprecatedInstance<'db>> {
        self.literal(db).implementation_deprecated(db)
    }

    /// Returns the [`Definition`] of the implementation or last overload of this function.
    ///
    /// ## Warning
    ///
    /// This uses the semantic index to find the definition of the function. This means that if the
    /// calling query is not in the same file as this function is defined in, then this will create
    /// a cross-module dependency directly on the full AST which will lead to cache
    /// over-invalidation.
    pub(crate) fn definition(self, db: &'db dyn Db) -> Definition<'db> {
        self.literal(db).definition(db)
    }

    /// Returns `true` if this function's last definition uses the same place as `other`.
    pub(crate) fn has_same_place_as(self, db: &'db dyn Db, other: FunctionType<'db>) -> bool {
        self.last_definition(db).place(db) == other.last_definition(db).place(db)
    }

    /// Returns the [`Definition`] for the last overload or implementation in this function.
    pub(crate) fn last_definition(self, db: &'db dyn Db) -> Definition<'db> {
        self.literal(db).last_definition.definition(db)
    }

    /// Returns `true` if this function includes `definition` as one of its overload signatures or
    /// implementation.
    pub(crate) fn contains_definition(self, db: &'db dyn Db, definition: Definition<'db>) -> bool {
        self.iter_overloads_and_implementation(db)
            .any(|overload| overload.definition(db) == definition)
    }

    /// Returns a tuple of two spans. The first is
    /// the span for the identifier of the function
    /// definition for `self`. The second is
    /// the span for the parameter in the function
    /// definition for `self`.
    ///
    /// If there are no meaningful spans, then this
    /// returns `None`. For example, when this type
    /// isn't callable.
    ///
    /// When `parameter_index` is `None`, then the
    /// second span returned covers the entire parameter
    /// list.
    ///
    /// # Performance
    ///
    /// Note that this may introduce cross-module
    /// dependencies. This can have an impact on
    /// the effectiveness of incremental caching
    /// and should therefore be used judiciously.
    ///
    /// An example of a good use case is to improve
    /// a diagnostic.
    pub(crate) fn parameter_span(
        self,
        db: &'db dyn Db,
        parameter_index: Option<usize>,
    ) -> (Span, Span) {
        self.literal(db).parameter_span(db, parameter_index)
    }

    /// Returns a collection of useful spans for a
    /// function signature. These are useful for
    /// creating annotations on diagnostics.
    ///
    /// # Performance
    ///
    /// Note that this may introduce cross-module
    /// dependencies. This can have an impact on
    /// the effectiveness of incremental caching
    /// and should therefore be used judiciously.
    ///
    /// An example of a good use case is to improve
    /// a diagnostic.
    pub(crate) fn spans(self, db: &'db dyn Db) -> FunctionSpans {
        self.literal(db).spans(db)
    }

    /// Returns `true` if this function has a trivial body.
    pub(crate) fn has_trivial_body(self, db: &'db dyn Db) -> bool {
        self.literal(db).has_trivial_body(db)
    }

    /// Returns `true` if any overload or implementation has an explicit return annotation.
    ///
    /// This distinguishes untyped decorators that infer an unknown return from decorators that
    /// explicitly promise a replacement type:
    /// ```python
    /// def identity(cls):
    ///     return cls
    ///
    /// def replace(cls) -> object:
    ///     return object()
    /// ```
    pub(crate) fn has_explicit_return_annotation(self, db: &'db dyn Db) -> bool {
        self.iter_overloads_and_implementation(db)
            .any(|overload| overload.has_explicit_return_annotation(db))
    }

    /// Returns all of the overload signatures and the implementation definition, if any, of this
    /// function. The overload signatures will be in source order.
    pub(crate) fn overloads_and_implementation(
        self,
        db: &'db dyn Db,
    ) -> (&'db [OverloadLiteral<'db>], Option<OverloadLiteral<'db>>) {
        self.literal(db).overloads_and_implementation(db)
    }

    /// Returns an iterator of all of the definitions of this function, including both overload
    /// signatures and any implementation, all in source order.
    pub(crate) fn iter_overloads_and_implementation(
        self,
        db: &'db dyn Db,
    ) -> impl DoubleEndedIterator<Item = OverloadLiteral<'db>> + 'db {
        self.literal(db).iter_overloads_and_implementation(db)
    }

    pub(crate) fn first_overload_or_implementation(self, db: &'db dyn Db) -> OverloadLiteral<'db> {
        self.iter_overloads_and_implementation(db)
            .next()
            .expect("A function must have at least one overload/implementation")
    }

    /// Typed externally-visible signature for this function.
    ///
    /// This is the signature as seen by external callers, possibly modified by decorators and/or
    /// overloaded.
    pub(crate) fn signature(self, db: &'db dyn Db) -> &'db CallableSignature<'db> {
        self.updated_signature(db)
            .unwrap_or_else(|| self.literal_signature(db))
    }

    /// Returns the single definition that supplies the callable's signature, if any.
    fn unmodified_implementation(self, db: &'db dyn Db) -> Option<OverloadLiteral<'db>> {
        if self.updated_signature(db).is_none()
            && let ([], implementation) = self.overloads_and_implementation(db)
        {
            implementation
        } else {
            None
        }
    }

    /// Returns the initializer signature for a constructor. For `Callable[..., R]`,
    /// we only need the annotations that can affect receiver binding or inference.
    pub(super) fn initializer_signature(
        self,
        db: &'db dyn Db,
        gradual_parameters: bool,
    ) -> &'db CallableSignature<'db> {
        if gradual_parameters
            && let Some(init) = self.unmodified_implementation(db)
            && let Some(signature) = init.initializer_shape(db)
        {
            return signature;
        }
        self.signature(db)
    }

    /// Returns the callable signature for this definition if the function has no overloads
    /// and no decorator has modified its signature.
    pub(super) fn unmodified_signature_for_definition(
        self,
        db: &'db dyn Db,
        definition: Definition<'db>,
    ) -> Option<&'db Signature<'db>> {
        if self.unmodified_implementation(db).is_some()
            && let [signature] = self.signature(db).overloads.as_slice()
            && signature.definition == Some(definition)
        {
            Some(signature)
        } else {
            None
        }
    }

    /// The signature of this function, with the return type possibly inferred from the body.
    ///
    /// TODO: We should rename this function to `signature` and use it almost everywhere where
    /// `signature` (above) is currently used. The function above should instead be renamed to
    /// `signature_without_inferred_return_type` or `external_signature`, and only be used in
    /// places where this is explicitly needed. This will make signatures more consistent with
    /// the type inferred for calls to these functions (see also corresponding TODOs in
    /// `return_type_inference.md`).
    pub(super) fn signature_with_inferred_return_type(
        self,
        db: &'db dyn Db,
    ) -> Cow<'db, CallableSignature<'db>> {
        let signature = self.signature(db);
        // Never infer return types for functions with multiple overloads.
        let [overload] = signature.overloads.as_slice() else {
            return Cow::Borrowed(signature);
        };

        // Decorators and signature transformations can supply a return type without an annotation.
        // For an async function, the missing annotation appears inside the coroutine.
        let coroutine_result = overload.return_ty.coroutine_return_type(db);
        if !coroutine_result.unwrap_or(overload.return_ty).is_unknown()
            || !db.analysis_settings(self.file(db)).return_type_inference.is_active()
            || self.has_explicit_return_annotation(db)
            // We never infer return types in stubs
            || self.file(db).is_stub(db)
            // An (invalid) function with a single `@overload` could still fall through the filter above.
            // We should not replace the `@overload`'s return type with the inferred type from the implementation.
            || !self.overloads_and_implementation(db).0.is_empty()
        {
            return Cow::Borrowed(signature);
        }
        let mut overload = overload.clone();
        // The body refers to the declaration's method typevars. Rename them to this
        // signature's binders before substituting class arguments, which may themselves
        // refer to the original occurrences.
        let method_renaming = overload.generic_context.and_then(|context| {
            let definition = self.definition(db);
            let fresh = context.variables(db).filter(|var| {
                var.is_fresh(db) && var.binding_context(db).definition() == Some(definition)
            });
            let env = ProgramEnvironment::from_definition(definition);
            let declared = GenericContext::try_from_typevar_instances(
                db,
                &env,
                fresh
                    .clone()
                    .map(|var| var.typevar(db).with_binding_context(db, definition)),
            )?;
            Some(declared.specialize(db, fresh.map(Type::TypeVar).collect::<Vec<_>>()))
        });
        let env = ProgramEnvironment::from_file(self.program_file(db));
        overload.return_ty = self
            .inferred_return_type(db)
            .into_type(db, &env)
            .apply_optional_specialization(db, method_renaming)
            .apply_optional_specialization(db, self.class_specialization(db));
        Cow::Owned(CallableSignature::single(overload))
    }

    #[salsa::tracked(
        returns(copy),
        cycle_initial=|_, id, _, _| InferredReturnType::Plain(Type::divergent(id)),
        cycle_fn=|db, cycle, previous: &InferredReturnType<'db>, result: InferredReturnType<'db>, function: FunctionType<'db>| {
            let env = ProgramEnvironment::from_scope(function.literal(db).last_definition.body_scope(db));
            result.cycle_normalized(db, &env, *previous, cycle)
        },
        heap_size=ruff_memory_usage::heap_size,
    )]
    fn inferred_return_type(self, db: &'db dyn Db) -> InferredReturnType<'db> {
        enum FunctionKind {
            FreeFunction,
            FinalMethod,
            OverridableMethod,
        }

        let scope = self.literal(db).last_definition.body_scope(db);
        let env = ProgramEnvironment::from_scope(scope);
        let index = semantic_index(db, scope.program_file(db));
        let module = parsed_module(db, self.python_file(db)).load(db);
        let function = scope.node(db).expect_function().node(&module);
        let scope_id = scope.file_scope_id(db);
        let yields = index.yield_expressions(scope_id);
        let is_generator = !yields.is_empty();
        let is_coroutine = function.is_async && !is_generator;
        let wrap_if_coroutine = |return_ty| {
            if is_coroutine {
                InferredReturnType::Coroutine { return_ty }
            } else {
                InferredReturnType::Plain(return_ty)
            }
        };

        // Do not perform return type inference for functions in `if TYPE_CHECKING` blocks.
        if index.is_in_type_checking_block(scope_id, function.range()) {
            return wrap_if_coroutine(Type::unknown());
        }

        // Abstract methods often have a no-op body, and even if they contain an implementation,
        // we treat their return type as unknown, based on the assumption that these default
        // implementations are often not a reliable indicator of the actual contract that subclass
        // methods are expected to fulfill.
        if self.has_known_decorator(db, FunctionDecorators::ABSTRACT_METHOD) {
            return wrap_if_coroutine(Type::unknown());
        }

        let generalize_local_types = |ty: Type<'db>| {
            ty.apply_type_mapping(
                db,
                &env,
                &TypeMapping::GeneralizeLocalTypes(scope),
                TypeContext::default(),
            )
        };

        let infer_from_body = |kind: FunctionKind| {
            let inference = infer_complete_scope_types(db, scope);
            let overridable = matches!(kind, FunctionKind::OverridableMethod);
            if !is_generator {
                let mut ty = inference.return_type();
                if overridable {
                    // Include `Unknown` to allow subclasses to widen the return type.
                    ty = UnionType::from_two_elements(db, &env, ty, Type::unknown());
                }
                return wrap_if_coroutine(generalize_local_types(ty));
            }

            let yielded = yields.iter().filter_map(|node| {
                let expr = node.node(&module);
                if !is_range_reachable(db, index, scope_id, expr.range()) {
                    return None;
                }
                match expr {
                    ast::Expr::Yield(ast::ExprYield { value: None, .. }) => {
                        Some(Type::none(db, &env))
                    }
                    ast::Expr::Yield(ast::ExprYield {
                        value: Some(value), ..
                    }) => Some(inference.expression_type(value)),
                    ast::Expr::YieldFrom(delegate) => Some(
                        inference
                            .expression_type(delegate.value.as_ref())
                            .iterate(db, &env)
                            .homogeneous_element_type(db, &env),
                    ),
                    _ => None,
                }
            });
            let yield_ty = generalize_local_types(UnionType::from_elements(db, &env, yielded));
            if function.is_async {
                InferredReturnType::AsyncGenerator {
                    yield_ty,
                    overridable,
                }
            } else {
                InferredReturnType::Generator {
                    yield_ty,
                    return_ty: generalize_local_types(inference.return_type()),
                    overridable,
                }
            }
        };

        let Some(class_definition) = index.class_definition_of_method(db, scope_id) else {
            return infer_from_body(FunctionKind::FreeFunction);
        };
        if self
            .literal(db)
            .last_definition
            .is_exempt_from_return_type_inference(db)
        {
            return wrap_if_coroutine(Type::unknown());
        }
        let class = original_class_type(db, class_definition);

        // Protocol methods follow the same logic as abstract methods (see reasoning above).
        if class.is_some_and(|class| class.is_protocol(db)) {
            return wrap_if_coroutine(Type::unknown());
        }

        // We currently skip return type inference for the `__call__` method of metaclasses.
        if self.name(db) == "__call__"
            && class.is_some_and(|class| {
                class.iter_mro(db).any(|base| {
                    base.into_class()
                        .is_some_and(|base| base.class_literal(db).is_known(db, KnownClass::Type))
                })
            })
        {
            return wrap_if_coroutine(Type::unknown());
        }

        if let Some(inherited) = self.inherited_return_annotation(db) {
            let return_type = if is_coroutine {
                // An async method can override a synchronous method like
                // `def future(self) -> Awaitable[int]`. Use `try_await` to recover
                // `int` even when the inherited return type isn't a `CoroutineType`.
                inherited
                    .try_await(db, &env)
                    .unwrap_or_else(|_| Type::unknown())
            } else {
                inherited
            };
            // An inherited generator annotation already describes the entire generator.
            return wrap_if_coroutine(generalize_local_types(return_type));
        }

        let kind = if self.has_known_decorator(db, FunctionDecorators::FINAL)
            || class.is_some_and(|class| class.is_final(db))
        {
            FunctionKind::FinalMethod
        } else {
            FunctionKind::OverridableMethod
        };
        infer_from_body(kind)
    }

    #[salsa::tracked(
        returns(copy),
        cycle_initial=|_, _, _, _| None,
        heap_size=ruff_memory_usage::heap_size,
    )]
    fn inherited_return_annotation(self, db: &'db dyn Db) -> Option<Type<'db>> {
        let scope = self.literal(db).last_definition.body_scope(db);
        let env = ProgramEnvironment::from_scope(scope);
        let index = semantic_index(db, scope.program_file(db));
        let class = original_class_type(
            db,
            index.class_definition_of_method(db, scope.file_scope_id(db))?,
        )?;

        for base_class in class.iter_mro(db).skip(1) {
            let member = class.class_member_from_mro(
                db,
                &env,
                self.name(db),
                MemberLookupPolicy::default(),
                std::iter::once(base_class),
            );
            let Some(member) = member.place.ignore_possibly_undefined() else {
                continue;
            };
            let base = member.as_function_literal()?;
            if !base.has_explicit_return_annotation(db) {
                continue;
            }
            let [signature] = base.signature(db).overloads.as_slice() else {
                return None;
            };

            return Some(
                // TODO: specialization here is important for a case like
                //
                // class Base:
                //     def method[T](self, x: T) -> list[T]: ...
                // class Derived(Base):
                //     def method(self, x): ...
                //
                // The inherited return type `list[T]` cannot be used as the return type of
                // `Derived.method`, which is not generic itself. We currently use the default
                // specialization of the base class's return type, but we should investigate
                // this more carefully. Maybe we should instead return `None` for such cases.
                signature.return_ty.apply_optional_specialization(
                    db,
                    signature
                        .generic_context
                        .map(|context| context.default_specialization(db, None)),
                ),
            );
        }
        None
    }

    /// This query isolates the function's AST dependency, so callers only invalidate when the
    /// computed signature changes. Updated signatures are already stored on the interned function.
    #[salsa::tracked(
        returns(ref),
        cycle_initial=|db, id, _, function: FunctionType<'db>| {
            let env = ProgramEnvironment::from_scope(
                function.literal(db).last_definition.body_scope(db),
            );
            CallableSignature::cycle_initial(db, &env, id)
        },
        cycle_fn=|db, cycle, previous, value: CallableSignature<'db>, function: FunctionType<'db>| {
            let env = ProgramEnvironment::from_scope(
                function.literal(db).last_definition.body_scope(db),
            );
            value.cycle_normalized(db, &env, previous, cycle)
        },
        heap_size=ruff_memory_usage::heap_size,
    )]
    fn literal_signature(self, db: &'db dyn Db) -> CallableSignature<'db> {
        self.literal(db).signature(db)
    }

    /// Refer to this signature's equation, including recursive `TypeOf` references to itself.
    pub(crate) fn variance_of(
        self,
        db: &'db dyn Db,
        typevar: BoundTypeVarIdentity<'db>,
    ) -> VarianceTerm<'db> {
        VarianceTerm::variable(db, VarianceOrigin::Function(self), typevar)
    }

    /// Build the signature's equation in the function's defining environment, independent of
    /// the caller's environment. Recursive `TypeOf` annotations remain named references.
    #[salsa::tracked(
        returns(copy),
        cycle_initial=|_, _, _, _, _| VarianceTerm::BIVARIANT,
        heap_size=ruff_memory_usage::heap_size,
    )]
    pub(in crate::types) fn variance_equation(
        self,
        db: &'db dyn Db,
        typevar: BoundTypeVarIdentity<'db>,
    ) -> VarianceTerm<'db> {
        let env = ProgramEnvironment::from_scope(self.literal(db).last_definition.body_scope(db));
        self.signature(db).variance_of(db, &env, typevar)
    }

    /// Typed externally-visible signature of the last overload or implementation of this function.
    ///
    /// ## Why is this a salsa query?
    ///
    /// This is a salsa query to short-circuit the invalidation
    /// when the function's AST node changes.
    ///
    /// Were this not a salsa query, then the calling query
    /// would depend on the function's AST and rerun for every change in that file.
    #[salsa::tracked(
        returns(ref),
        cycle_initial=|_, _, _, _|Signature::bottom(),
        heap_size=ruff_memory_usage::heap_size,
    )]
    pub(crate) fn last_definition_signature(self, db: &'db dyn Db) -> Signature<'db> {
        let literal = self.literal(db);
        if literal.has_separate_implementation(db) {
            self.updated_implementation_signature(db)
                .cloned()
                .unwrap_or_else(|| literal.last_definition_signature(db))
        } else {
            self.updated_signature(db)
                .and_then(|signature| signature.overloads.last().cloned())
                .unwrap_or_else(|| literal.last_definition_signature(db))
        }
    }

    /// Typed externally-visible "raw" signature of the last overload or implementation of this function.
    /// The `return_callable_typevar_scope` controls whether type variables that only appear in a
    /// return-position `Callable` stay bound to the function or move to the returned callable.
    #[salsa::tracked(
        returns(ref),
        cycle_initial=|_, _, _, _, _|Signature::bottom(),
        heap_size=ruff_memory_usage::heap_size,
    )]
    pub(super) fn last_definition_raw_signature(
        self,
        db: &'db dyn Db,
        return_callable_typevar_scope: ReturnCallableTypeVarScope,
    ) -> Signature<'db> {
        self.literal(db)
            .last_definition_raw_signature(db, return_callable_typevar_scope)
    }

    /// Return the kind for this function when it is converted into a [`CallableType`].
    pub(crate) fn callable_type_kind(self, db: &'db dyn Db) -> CallableTypeKind {
        if let Some(kind) = self.descriptor_kind(db) {
            return kind;
        }
        let literal = self.literal(db);
        if literal.is_classmethod(db) {
            CallableTypeKind::ClassMethodLike
        } else if literal.is_staticmethod(db) {
            CallableTypeKind::StaticMethodLike
        } else {
            CallableTypeKind::FunctionLike
        }
    }

    pub(super) fn runtime_class(self, db: &'db dyn Db) -> KnownClass {
        match self.callable_type_kind(db) {
            CallableTypeKind::ClassMethodLike => KnownClass::Classmethod,
            CallableTypeKind::StaticMethodLike => KnownClass::Staticmethod,
            _ => KnownClass::FunctionType,
        }
    }

    /// Convert the `FunctionType` into a [`CallableType`].
    pub(crate) fn into_callable_type(self, db: &'db dyn Db) -> CallableType<'db> {
        CallableType::new(db, self.signature(db), self.callable_type_kind(db))
    }

    pub(crate) fn into_bound_method_type(
        self,
        db: &'db dyn Db,
        self_instance: Type<'db>,
    ) -> BoundMethodType<'db> {
        BoundMethodType::new(db, self, self_instance)
    }

    pub(crate) fn find_legacy_typevars_impl(
        self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        binding_context: Option<Definition<'db>>,
        typevars: &mut FxOrderSet<BoundTypeVarInstance<'db>>,
        visitor: &FindLegacyTypeVarsVisitor<'db>,
    ) {
        let signatures = self.signature(db);
        for signature in &signatures.overloads {
            signature.find_legacy_typevars_impl(db, env, binding_context, typevars, visitor);
        }
    }

    pub(super) fn normalize_recursive(
        self,
        db: &'db dyn Db,
        normalizer: &mut RecursiveTypeNormalizer<'_, 'db>,
        nested: bool,
    ) -> Option<Self> {
        let env = normalizer.env;
        visit_recursive_type_normalization(
            self.literal(db),
            nested,
            || None,
            || {
                let mut literal = self.literal(db);
                // A field specifier may refer back to this function or its result.
                if let Some(params) = literal.last_definition.dataclass_transformer_params(db) {
                    let params = params.recursive_type_normalized_impl(
                        db,
                        env,
                        normalizer.marker(),
                        nested,
                    )?;
                    literal.last_definition = literal
                        .last_definition
                        .with_dataclass_transformer_params(db, params);
                }
                let updated_signature = match self.updated_signature(db) {
                    Some(signature) => Some(signature.recursive_type_normalized_impl(
                        db,
                        env,
                        normalizer.marker(),
                        nested,
                    )?),
                    None => None,
                };
                let updated_implementation_callables =
                    match self.updated_implementation_callables(db) {
                        Some(callables) => Some(
                            callables
                                .iter()
                                .map(|callable| {
                                    callable.recursive_type_normalized_impl(
                                        db,
                                        env,
                                        normalizer.marker(),
                                        nested,
                                    )
                                })
                                .collect::<Option<Box<_>>>()?,
                        ),
                        None => None,
                    };
                Some(Self::new_internal(
                    db,
                    literal,
                    UpdatedFunctionSignatures::new(
                        updated_signature,
                        updated_implementation_callables,
                        match self.class_specialization(db) {
                            Some(specialization) => {
                                Some(specialization.recursive_type_normalized_impl(
                                    db,
                                    env,
                                    normalizer.marker(),
                                    nested,
                                )?)
                            }
                            None => None,
                        },
                    ),
                    self.descriptor_kind(db),
                ))
            },
        )
    }

    pub(super) fn as_abstract_method(
        self,
        db: &'db dyn Db,
        enclosing_class: ClassType<'db>,
    ) -> Option<AbstractMethodKind> {
        self.literal(db).as_abstract_method(db, enclosing_class)
    }
}

impl<'c, 'db> TypeRelationChecker<'_, 'c, 'db> {
    pub(super) fn check_function_pair(
        &self,
        db: &'db dyn Db,
        source: FunctionType<'db>,
        target: FunctionType<'db>,
    ) -> ConstraintSet<'db, 'c> {
        if source.literal(db) != target.literal(db)
            || source.descriptor_kind(db) != target.descriptor_kind(db)
        {
            return self.never();
        }
        self.check_callable_signature_pair(db, source.signature(db), target.signature(db))
    }
}

/// Returns `true` if the function body is stub-like, ignoring a leading docstring.
pub(crate) fn function_has_stub_body(node: &ast::StmtFunctionDef) -> bool {
    let suite = ast::helpers::body_without_leading_docstring(&node.body);

    suite.iter().all(|stmt| match stmt {
        ast::Stmt::Pass(_) => true,
        ast::Stmt::Expr(ast::StmtExpr { value, .. }) => value.is_ellipsis_literal_expr(),
        _ => false,
    })
}

/// Classify the body of this function:
/// - [`FunctionBodyKind::Stub`] if it is a stub function (i.e., only contains `pass` or `...`
/// - [`FunctionBodyKind::AlwaysRaisesNotImplementedError`] if it consists of a single
///   `raise NotImplementedError` statement
/// - [`FunctionBodyKind::Regular`] otherwise
///
/// In all cases, we allow a docstring as the first statement in the function body;
/// the analysis is only done on the remaining statements if the first is a docstring.
pub(super) fn function_body_kind<'db>(
    db: &'db dyn Db,
    env: &ProgramEnvironment<'db>,
    node: &ast::StmtFunctionDef,
    infer_type: impl Fn(&ast::Expr) -> Type<'db>,
) -> FunctionBodyKind {
    // Allow docstrings, but only as the first statement.
    let suite = ast::helpers::body_without_leading_docstring(&node.body);

    if function_has_stub_body(node) {
        return FunctionBodyKind::Stub;
    }

    if let [ast::Stmt::Raise(raise)] = suite
        && let ast::StmtRaise {
            exc: Some(exc),
            cause: None,
            node_index: _,
            range: _,
        } = raise
    {
        let exception = infer_type(exc);

        // `Never` is a subtype of every exception. An operand of this type
        // cannot produce an exception for `raise` to raise.
        if exception.is_equivalent_to(db, env, Type::Never) {
            return FunctionBodyKind::Regular;
        }

        if exception.is_subtype_of(
            db,
            env,
            UnionType::from_two_elements(
                db,
                env,
                KnownClass::NotImplementedError.to_class_literal(db, env),
                KnownClass::NotImplementedError.to_instance(db, env),
            ),
        ) {
            return FunctionBodyKind::AlwaysRaisesNotImplementedError;
        }
    }

    FunctionBodyKind::Regular
}

/// Classification of function body kinds.
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub(super) enum FunctionBodyKind {
    /// The function body only consists of `...`, `pass`, and/or a docstring.
    Stub,
    /// The function body consists of a single `raise NotImplementedError` statement,
    /// possibly preceded by a docstring.
    AlwaysRaisesNotImplementedError,
    /// Any function body that is not a stub and does not consist of a single
    /// `raise NotImplementedError` statement.
    Regular,
}

/// Non-exhaustive enumeration of known functions (e.g. `builtins.reveal_type`, ...) that might
/// have special behavior.
#[derive(
    Debug,
    Copy,
    Clone,
    PartialEq,
    Eq,
    Hash,
    strum_macros::EnumString,
    strum_macros::IntoStaticStr,
    get_size2::GetSize,
)]
#[strum(serialize_all = "snake_case")]
#[cfg_attr(test, derive(strum_macros::EnumIter))]
pub enum KnownFunction {
    /// `builtins.isinstance`
    #[strum(serialize = "isinstance")]
    IsInstance,
    /// `builtins.issubclass`
    #[strum(serialize = "issubclass")]
    IsSubclass,
    /// `builtins.hasattr`
    #[strum(serialize = "hasattr")]
    HasAttr,
    /// `builtins.reveal_type`, `typing.reveal_type` or `typing_extensions.reveal_type`
    RevealType,
    /// `builtins.len`
    Len,
    /// `builtins.repr`
    Repr,
    /// `builtins.__import__`, which returns the top-level module.
    #[strum(serialize = "__import__")]
    DunderImport,
    /// `collections.namedtuple`
    #[strum(serialize = "namedtuple")]
    NamedTuple,
    /// `importlib.import_module`, which returns the submodule.
    ImportModule,
    /// `typing(_extensions).final`
    Final,
    /// `typing(_extensions).disjoint_base`
    DisjointBase,
    /// [`typing(_extensions).no_type_check`](https://typing.python.org/en/latest/spec/directives.html#no-type-check)
    NoTypeCheck,
    /// `typing(_extensions).type_check_only`
    TypeCheckOnly,

    /// `typing(_extensions).assert_type`
    AssertType,
    /// `typing(_extensions).assert_never`
    AssertNever,
    /// `typing(_extensions).cast`
    Cast,
    /// `typing(_extensions).overload`
    Overload,
    /// `typing(_extensions).override`
    Override,
    /// `typing(_extensions).is_protocol`
    IsProtocol,
    /// `typing(_extensions).get_protocol_members`
    GetProtocolMembers,
    /// `typing(_extensions).runtime_checkable`
    RuntimeCheckable,
    /// `typing(_extensions).dataclass_transform`
    DataclassTransform,

    /// `abc.abstractmethod`
    #[strum(serialize = "abstractmethod")]
    AbstractMethod,

    /// `dataclasses.dataclass`
    Dataclass,
    /// `dataclasses.field`
    Field,

    /// `attr.attrs`, also exported as `attr.s`, `attr.attributes`, and `attr.dataclass`.
    #[strum(serialize = "attrs")]
    AttrAttrs,
    /// `attr.attrib`, also exported as `attr.ib` and `attr.attr`.
    #[strum(serialize = "attrib")]
    AttrAttrib,
    /// `attrs.field`
    AttrsField,
    /// `attrs.define`, also exported as `attrs.mutable`.
    #[strum(serialize = "define")]
    AttrsDefine,
    /// `attrs.frozen`
    #[strum(serialize = "frozen")]
    AttrsFrozen,

    /// `pydantic.fields.Field`
    #[strum(serialize = "Field")]
    PydanticField,
    /// `pydantic.functional_validators.field_validator`
    #[strum(serialize = "field_validator")]
    PydanticFieldValidator,

    /// `_pytest.fixtures.fixture` and `pytest_asyncio.plugin.fixture`
    #[strum(serialize = "fixture")]
    PytestFixture,
    /// `_pytest.outcomes.importorskip`, re-exported as `pytest.importorskip`.
    #[strum(serialize = "importorskip")]
    PytestImportOrSkip,
    /// `_pytest.fixtures.yield_fixture`
    #[strum(serialize = "yield_fixture")]
    PytestYieldFixture,

    /// `functools.total_ordering`
    TotalOrdering,

    /// `inspect.getattr_static`
    GetattrStatic,

    /// `ty_extensions.static_assert`
    StaticAssert,
    /// `ty_extensions._internal.is_equivalent_to`
    IsEquivalentTo,
    /// `ty_extensions._internal.is_subtype_of`
    IsSubtypeOf,
    /// `ty_extensions._internal.is_constraint_set_subtype_of`
    IsConstraintSetSubtypeOf,
    /// `ty_extensions._internal.is_assignable_to`
    IsAssignableTo,
    /// `ty_extensions._internal.is_constraint_set_assignable_to`
    IsConstraintSetAssignableTo,
    /// `ty_extensions._internal.is_disjoint_from`
    IsDisjointFrom,
    /// `ty_extensions._internal.is_singleton`
    IsSingleton,
    /// `ty_extensions._internal.generic_context`
    GenericContext,
    /// `ty_extensions._internal.into_callable`
    IntoCallable,
    /// `ty_extensions._internal.into_regular_callable`
    IntoRegularCallable,
    /// `ty_extensions._internal.dunder_all_names`
    DunderAllNames,
    /// `ty_extensions._internal.enum_members`
    EnumMembers,
    /// `ty_extensions._internal.all_members`
    AllMembers,
    /// `ty_extensions._internal.has_member`
    HasMember,
    /// `ty_extensions._internal.reveal_protocol_interface`
    RevealProtocolInterface,
    /// `ty_extensions._internal.reveal_mro`
    RevealMro,
    /// `struct.unpack`
    Unpack,
    /// `struct.unpack_from`
    UnpackFrom,
    /// `types.new_class`
    NewClass,
}

impl KnownFunction {
    pub fn into_classinfo_constraint_function(self) -> Option<ClassInfoConstraintFunction> {
        match self {
            Self::IsInstance => Some(ClassInfoConstraintFunction::IsInstance),
            Self::IsSubclass => Some(ClassInfoConstraintFunction::IsSubclass),
            _ => None,
        }
    }

    pub(crate) fn try_from_definition_and_name<'db>(
        db: &'db dyn Db,
        definition: Definition<'db>,
        name: &str,
    ) -> Option<Self> {
        // Special case: `__dataclass_transform__` is recognized as `DataclassTransform`
        // regardless of module, for backwards compatibility with earlier versions of the
        // `dataclass_transform` specification. This matches pyright's behavior:
        // https://github.com/microsoft/pyright/blob/1.1.396/packages/pyright-internal/src/analyzer/dataClasses.ts#L1024-L1033
        if name == "__dataclass_transform__" {
            return Some(Self::DataclassTransform);
        }

        let candidates: &[Self] = match name {
            "field" => &[Self::Field, Self::AttrsField],
            _ => &[Self::from_str(name).ok()?],
        };

        let file = definition.program_file(db).resolver_file(db);
        let module = file_to_module(db, file)?.known(db)?;

        candidates
            .iter()
            .copied()
            .find(|candidate| candidate.check_module(module))
    }

    /// Return `true` if `self` is defined in `module`
    const fn check_module(self, module: KnownModule) -> bool {
        match self {
            Self::IsInstance
            | Self::IsSubclass
            | Self::HasAttr
            | Self::Len
            | Self::Repr
            | Self::DunderImport => module.is_builtins(),
            Self::AssertType
            | Self::AssertNever
            | Self::Cast
            | Self::Overload
            | Self::Override
            | Self::RevealType
            | Self::Final
            | Self::IsProtocol
            | Self::GetProtocolMembers
            | Self::RuntimeCheckable
            | Self::DataclassTransform
            | Self::DisjointBase
            | Self::NoTypeCheck => {
                matches!(module, KnownModule::Typing | KnownModule::TypingExtensions)
            }
            Self::AbstractMethod => {
                matches!(module, KnownModule::Abc)
            }
            Self::Dataclass | Self::Field => {
                matches!(module, KnownModule::Dataclasses)
            }
            Self::AttrAttrs | Self::AttrAttrib => matches!(module, KnownModule::Attr),
            // Older attrs stubs define the modern API in `attr`.
            Self::AttrsDefine | Self::AttrsFrozen | Self::AttrsField => {
                matches!(module, KnownModule::Attr | KnownModule::Attrs)
            }
            Self::PydanticField => matches!(module, KnownModule::PydanticFields),
            Self::PydanticFieldValidator => {
                matches!(module, KnownModule::PydanticFunctionalValidators)
            }
            Self::PytestFixture => {
                matches!(
                    module,
                    KnownModule::PytestFixtures | KnownModule::PytestAsyncioPlugin
                )
            }
            Self::PytestImportOrSkip => matches!(module, KnownModule::PytestOutcomes),
            Self::PytestYieldFixture => matches!(module, KnownModule::PytestFixtures),
            Self::TotalOrdering => module.is_functools(),
            Self::GetattrStatic => module.is_inspect(),
            Self::StaticAssert => module.is_ty_extensions(),
            Self::IsAssignableTo
            | Self::IsConstraintSetAssignableTo
            | Self::IsConstraintSetSubtypeOf
            | Self::IsDisjointFrom
            | Self::IsEquivalentTo
            | Self::IsSingleton
            | Self::IsSubtypeOf
            | Self::GenericContext
            | Self::IntoCallable
            | Self::IntoRegularCallable
            | Self::DunderAllNames
            | Self::EnumMembers
            | Self::HasMember
            | Self::RevealProtocolInterface
            | Self::RevealMro
            | Self::AllMembers => module.is_ty_extensions_internal(),
            Self::ImportModule => module.is_importlib(),
            Self::Unpack | Self::UnpackFrom => {
                matches!(module, KnownModule::Struct)
            }
            Self::NewClass => {
                matches!(module, KnownModule::Types)
            }

            Self::TypeCheckOnly => matches!(module, KnownModule::Typing),
            Self::NamedTuple => matches!(module, KnownModule::Collections),
        }
    }

    pub(crate) fn name(self) -> &'static str {
        match self {
            Self::Field | Self::AttrsField => "field",
            _ => self.into(),
        }
    }
}

/// Emit a `revealed-type` diagnostic for a `reveal_type(...)` call.
pub(super) fn report_revealed_type<'db>(
    context: &InferContext<'db, '_>,
    revealed_type: Type<'db>,
    argument_node: impl Ranged,
) {
    let db = context.db();
    if let Some(builder) = context.report_diagnostic(DiagnosticId::RevealedType, Severity::Info) {
        let env = context.program_environment();
        let mut diag = builder.into_diagnostic("Revealed type");
        diag.annotate(
            Annotation::primary(context.span(argument_node)).message(format_args!(
                "`{}`",
                revealed_type.display(db, env).preserve_long_unions()
            )),
        );
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use strum::IntoEnumIterator;

    use super::*;
    use crate::db::tests::setup_db;
    use crate::place::known_module_symbol;

    #[test]
    fn known_function_roundtrip_from_str() {
        let db = setup_db();

        for function in KnownFunction::iter() {
            let function_name = function.name();

            let module = match function {
                KnownFunction::Len
                | KnownFunction::Repr
                | KnownFunction::IsInstance
                | KnownFunction::HasAttr
                | KnownFunction::IsSubclass
                | KnownFunction::DunderImport => KnownModule::Builtins,

                KnownFunction::AbstractMethod => KnownModule::Abc,

                KnownFunction::Dataclass | KnownFunction::Field => KnownModule::Dataclasses,

                KnownFunction::AttrAttrs | KnownFunction::AttrAttrib => KnownModule::Attr,
                KnownFunction::AttrsDefine
                | KnownFunction::AttrsFrozen
                | KnownFunction::AttrsField => KnownModule::Attrs,
                KnownFunction::PydanticField => KnownModule::PydanticFields,
                KnownFunction::PydanticFieldValidator => KnownModule::PydanticFunctionalValidators,
                KnownFunction::PytestFixture | KnownFunction::PytestYieldFixture => {
                    KnownModule::PytestFixtures
                }
                KnownFunction::PytestImportOrSkip => KnownModule::PytestOutcomes,

                KnownFunction::GetattrStatic => KnownModule::Inspect,

                KnownFunction::Cast
                | KnownFunction::Final
                | KnownFunction::Overload
                | KnownFunction::Override
                | KnownFunction::RevealType
                | KnownFunction::AssertType
                | KnownFunction::AssertNever
                | KnownFunction::IsProtocol
                | KnownFunction::GetProtocolMembers
                | KnownFunction::RuntimeCheckable
                | KnownFunction::DataclassTransform
                | KnownFunction::DisjointBase
                | KnownFunction::NoTypeCheck => KnownModule::TypingExtensions,

                KnownFunction::TypeCheckOnly => KnownModule::Typing,

                KnownFunction::StaticAssert => KnownModule::TyExtensions,

                KnownFunction::IsSingleton
                | KnownFunction::IsSubtypeOf
                | KnownFunction::IsConstraintSetSubtypeOf
                | KnownFunction::GenericContext
                | KnownFunction::IntoCallable
                | KnownFunction::IntoRegularCallable
                | KnownFunction::DunderAllNames
                | KnownFunction::EnumMembers
                | KnownFunction::IsDisjointFrom
                | KnownFunction::IsAssignableTo
                | KnownFunction::IsConstraintSetAssignableTo
                | KnownFunction::IsEquivalentTo
                | KnownFunction::HasMember
                | KnownFunction::RevealProtocolInterface
                | KnownFunction::RevealMro
                | KnownFunction::AllMembers => KnownModule::TyExtensionsInternal,

                KnownFunction::ImportModule => KnownModule::ImportLib,
                KnownFunction::NamedTuple => KnownModule::Collections,
                KnownFunction::TotalOrdering => KnownModule::Functools,
                KnownFunction::Unpack | KnownFunction::UnpackFrom => KnownModule::Struct,
                KnownFunction::NewClass => KnownModule::Types,
            };

            if module.is_third_party() {
                continue;
            }

            let function_definition =
                known_module_symbol(&db, &db.program_environment(), module, function_name)
                    .place
                    .expect_type()
                    .expect_function_literal()
                    .definition(&db);

            assert_eq!(
                KnownFunction::try_from_definition_and_name(
                    &db,
                    function_definition,
                    function_name
                ),
                Some(function),
                "The strum `EnumString` implementation appears to be incorrect for `{function_name}`"
            );
        }
    }
}
