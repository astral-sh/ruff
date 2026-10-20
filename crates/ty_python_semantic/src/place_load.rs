//! This module exposes a [`PlaceLoadResolver`] abstraction for resolving the value read from a place.
//!
//! Specifically, [`PlaceLoadResolver::resolve`] determines the type and boundness of a place at a
//! given use. It evaluates sources such as local bindings, enclosing bindings, and builtins in the
//! order defined by Python's name resolution rules. It also exposes a visitor callback that callers
//! can use to collect definitions or narrow a source's type with [`ResolvedPlaceLoadSource::set_narrowed_type`]
//! before the resolver merges it into the result.
//!
//! See [`PlaceLoadResolutionProcedure`] for the underlying name-resolution
//! process that [`PlaceLoadResolver`] coordinates.

use ruff_python_ast::{self as ast, name::Name};
use smallvec::SmallVec;
use ty_python_core::ast_ids::{HasScopedUseId, PlaceUse, ScopedUseId};
use ty_python_core::definition::Definition;
use ty_python_core::narrowing_constraints::ConstraintKey;
use ty_python_core::place::{PlaceExpr, PlaceExprRef, ScopedPlaceId};
use ty_python_core::scope::{NodeWithScopeKind, ScopeId, ScopeKind};
use ty_python_core::symbol::{ScopedSymbolId, Symbol};
use ty_python_core::{
    AncestorScope, BindingWithConstraintsIterator, BindingsSnapshotId, EnclosingSnapshotResult,
    FileScopeId, ProgramFile, SemanticIndex, use_def_map,
};

use crate::Db;
use crate::place::{
    ConsideredDefinitions, Definedness, Place, PlaceAndQualifiers, RequiresExplicitReExport,
    builtins_module_scope, class_body_implicit_symbol, explicit_global_symbol, has_bound_prefix,
    implicit_builtins_symbol, module_type_implicit_global_symbol, place_by_id,
    place_by_id_with_context, place_from_bindings_with_context, typing_extensions_symbol,
};
use crate::reachability::ReachabilityEvaluationCache;
use crate::types::{ProgramEnvironment, Type, binding_type, original_class_type};

/// Evaluates the possible sources of a place load's value.
///
/// The value may come from bindings in the load's own scope, an enclosing scope,
/// or an implicit value such as a builtin.
pub(crate) struct PlaceLoadResolver<'db, 'a> {
    procedure: PlaceLoadResolutionProcedure<'db, 'a>,
    env: &'a ProgramEnvironment<'db>,
    reachability_cache: Option<&'a ReachabilityEvaluationCache<'db>>,
    inference_context: Option<PlaceLoadInferenceContext<'db, 'a>>,
}

impl<'db, 'a> PlaceLoadResolver<'db, 'a> {
    /// Starts resolution using the given mode.
    pub(crate) fn new(
        db: &'db dyn Db,
        env: &'a ProgramEnvironment<'db>,
        index: &'db SemanticIndex<'db>,
        scope: ScopeId<'db>,
        place_expr: &'a PlaceExpr,
        mode: PlaceLoadMode<'a>,
        reachability_cache: Option<&'a ReachabilityEvaluationCache<'db>>,
    ) -> Self {
        Self {
            procedure: PlaceLoadResolutionProcedure::new(db, index, scope, place_expr, mode),
            env,
            reachability_cache,
            inference_context: None,
        }
    }

    /// Starts resolution using the lexical place and use IDs when they are available.
    #[expect(clippy::too_many_arguments)]
    pub(crate) fn from_source(
        db: &'db dyn Db,
        env: &'a ProgramEnvironment<'db>,
        index: &'db SemanticIndex<'db>,
        file: ProgramFile<'db>,
        scope: ScopeId<'db>,
        place_expr: PlaceExprRef<'a>,
        mode: PlaceLoadMode<'a>,
        local_operand: Option<PlaceUse>,
        reachability_cache: Option<&'a ReachabilityEvaluationCache<'db>>,
    ) -> Self {
        Self {
            procedure: PlaceLoadResolutionProcedure::from_source(
                db,
                index,
                file,
                scope,
                place_expr,
                mode,
                local_operand,
            ),
            env,
            reachability_cache,
            inference_context: None,
        }
    }

    /// Uses the enclosing inference region's binding types for contextual lambda inputs.
    ///
    /// Owning-scope lookups retain their tracked query unless that scope has contextual inputs.
    pub(crate) fn with_inference_context(
        mut self,
        binding_type: &'a dyn Fn(Definition<'db>) -> Type<'db>,
        has_scope_context: &'a dyn Fn(ScopeId<'db>) -> bool,
    ) -> Self {
        self.inference_context = Some(PlaceLoadInferenceContext {
            binding_type,
            has_scope_context,
        });
        self
    }

    /// Resolves the loaded value, calling `visit` once per source as it is evaluated.
    ///
    /// The visitor can inspect or narrow the source before the resolver merges it into the
    /// result. A definitely bound result ends the traversal.
    pub(crate) fn resolve(
        mut self,
        mut visit: impl FnMut(&mut ResolvedPlaceLoadSource<'_, 'db>),
    ) -> ResolvedPlaceLoad<'db> {
        let db = self.procedure.context.db;
        // The first source can only be local bindings. It has no entry constraints
        // or earlier sources to merge with, and already provides the raw binding type.
        let mut place = if let Some(bindings) = self.procedure.select_local_bindings() {
            let mut source = ResolvedPlaceLoadSource {
                place: self.resolve_bindings(bindings.clone()).into(),
                kind: PlaceLoadSourceKind::Bindings(bindings),
                constraint_keys: &[],
            };
            visit(&mut source);
            source.place
        } else {
            Place::Undefined.into()
        };
        let mut deprecation_target = None;

        while !place.place.is_definitely_bound()
            && let Some(step) = self.procedure.next()
        {
            let source = match step {
                PlaceLoadResolutionStep::Source(source) => source,
                PlaceLoadResolutionStep::MemberResolutionCondition(prefix_loads) => {
                    let has_bound_prefix = if let Some(context) = &self.inference_context {
                        prefix_loads.has_bound_prefix_with_context(
                            db,
                            self.env,
                            self.reachability_cache,
                            context.binding_type,
                        )
                    } else {
                        prefix_loads.has_bound_prefix(db, self.env, self.reachability_cache)
                    };
                    if has_bound_prefix {
                        break;
                    }
                    continue;
                }
                // Only a failed name search can use ty's convenience `reveal_type` fallback.
                PlaceLoadResolutionStep::Exhausted(PlaceLoadFailure::NotFound)
                    if self
                        .procedure
                        .loaded_symbol_name()
                        .is_some_and(|name| name == "reveal_type") =>
                {
                    ConstraintKeys::unnarrowed_source(
                        PlaceLoadSourceKind::Implicit(ImplicitPlaceLoad::UnimportedRevealType),
                        PlaceLoadSourceRole::Ordinary,
                    )
                }
                PlaceLoadResolutionStep::Exhausted(_) => break,
            };

            // Deprecation checks use the lexical result, before implicit globals and builtins.
            if source.is_excluded_from_deprecation() && deprecation_target.is_none() {
                deprecation_target = Some(place);
            }

            let mut resolved_source = ResolvedPlaceLoadSource {
                place: self.resolve_source(&source),
                constraint_keys: self.procedure.narrowing_constraints_for(&source),
                kind: source.kind,
            };
            visit(&mut resolved_source);
            place = place.or_fall_back_to(db, self.env, || resolved_source.place);
        }

        ResolvedPlaceLoad {
            place,
            deprecation_target: deprecation_target.unwrap_or(place),
            crosses_scope_declaration: self.procedure.crosses_scope_declaration,
            constraint_keys: self.procedure.constraints,
        }
    }

    /// Evaluates one source of a place load's value without expression-specific narrowing.
    fn resolve_source(&self, source: &PlaceLoadSource<'db>) -> PlaceAndQualifiers<'db> {
        let db = self.procedure.context.db;
        match &source.kind {
            PlaceLoadSourceKind::Bindings(bindings) => {
                let mut place = self.resolve_bindings(bindings.clone());

                // Compatibility policy: ty historically treats a possibly-bound module snapshot
                // reached through a class-body global fallback as definitely bound. At runtime,
                // an unbound snapshot would continue to builtins or produce a name error.
                if source.is_class_body_global_fallback()
                    && let Place::Defined(defined) = place
                {
                    place = Place::Defined(defined.with_definedness(Definedness::AlwaysDefined));
                }

                place.into()
            }
            PlaceLoadSourceKind::DefinitionsFromOwningScope { scope, id } => {
                if let Some(context) = &self.inference_context
                    && (context.has_scope_context)(*scope)
                {
                    place_by_id_with_context(
                        db,
                        *scope,
                        *id,
                        RequiresExplicitReExport::No,
                        ConsideredDefinitions::AllReachable,
                        context.binding_type,
                    )
                } else {
                    place_by_id(
                        db,
                        *scope,
                        *id,
                        RequiresExplicitReExport::No,
                        ConsideredDefinitions::AllReachable,
                    )
                }
            }
            PlaceLoadSourceKind::Implicit(implicit) => match implicit {
                ImplicitPlaceLoad::DunderClass(definition) => original_class_type(db, *definition)
                    .map_or_else(
                        || Place::Undefined.into(),
                        |class| Place::bound(class).into(),
                    ),
                ImplicitPlaceLoad::ClassBodySymbol(name) => {
                    let implicit = class_body_implicit_symbol(db, self.env, name);
                    if implicit.place.is_definitely_bound() {
                        implicit
                    } else {
                        Place::Undefined.into()
                    }
                }
                ImplicitPlaceLoad::ExplicitGlobalSymbol { name, .. } => {
                    explicit_global_symbol(db, self.procedure.context.index, name)
                }
                ImplicitPlaceLoad::ModuleImplicitGlobal { file, name } => {
                    module_type_implicit_global_symbol(db, *file, name)
                }
                ImplicitPlaceLoad::Builtin(name) => {
                    let context = self.procedure.context;
                    if context.scope.is_global()
                        && Some(context.index.scope_id(context.scope))
                            == builtins_module_scope(db, self.env)
                    {
                        Place::Undefined.into()
                    } else {
                        implicit_builtins_symbol(db, self.env, name)
                    }
                }
                ImplicitPlaceLoad::UnimportedRevealType => {
                    typing_extensions_symbol(db, self.env, "reveal_type")
                }
            },
        }
    }

    fn resolve_bindings(&self, bindings: BindingWithConstraintsIterator<'_, 'db>) -> Place<'db> {
        let db = self.procedure.context.db;
        let resolved = if let Some(context) = &self.inference_context {
            place_from_bindings_with_context(
                db,
                self.env,
                bindings,
                self.reachability_cache,
                context.binding_type,
            )
        } else {
            place_from_bindings_with_context(
                db,
                self.env,
                bindings,
                self.reachability_cache,
                |definition| binding_type(db, definition),
            )
        };
        resolved.place
    }
}

struct PlaceLoadInferenceContext<'db, 'a> {
    binding_type: &'a dyn Fn(Definition<'db>) -> Type<'db>,
    has_scope_context: &'a dyn Fn(ScopeId<'db>) -> bool,
}

/// An evaluated source of a place load's value, available for type narrowing.
pub(crate) struct ResolvedPlaceLoadSource<'a, 'db> {
    kind: PlaceLoadSourceKind<'db>,
    place: PlaceAndQualifiers<'db>,
    constraint_keys: &'a [(FileScopeId, ConstraintKey)],
}

impl<'db> ResolvedPlaceLoadSource<'_, 'db> {
    /// Returns how the place load obtains its value.
    pub(crate) fn kind(&self) -> &PlaceLoadSourceKind<'db> {
        &self.kind
    }

    /// Returns the type, boundness, and qualifiers of the resolved place.
    pub(crate) fn place(&self) -> &PlaceAndQualifiers<'db> {
        &self.place
    }

    /// Returns the keys identifying narrowing constraints applicable to the resolved place.
    pub(crate) fn constraint_keys(&self) -> &[(FileScopeId, ConstraintKey)] {
        self.constraint_keys
    }

    /// Installs inference's narrowing result, preserving boundness and qualifiers.
    pub(crate) fn set_narrowed_type(&mut self, ty: Type<'db>) {
        self.place = self.place.map_type(|_| ty);
    }
}

/// The combined result of resolving a place load.
pub(crate) struct ResolvedPlaceLoad<'db> {
    /// The combined place after resolution.
    pub(crate) place: PlaceAndQualifiers<'db>,
    /// The result checked for deprecation, before adding implicit module globals, builtins,
    /// or the `reveal_type` fallback.
    pub(crate) deprecation_target: PlaceAndQualifiers<'db>,
    /// Constraint keys accumulated for expression-level narrowing.
    pub(crate) constraint_keys: ConstraintKeys,
    /// Whether resolution followed a `global` or `nonlocal` declaration.
    pub(crate) crosses_scope_declaration: bool,
}

/// Selects the binding state used for a place load's own scope.
#[derive(Clone, Copy)]
pub(crate) enum PlaceLoadMode<'ast> {
    /// Resolve bindings live at an expression occurrence.
    ///
    /// For example, a caller resolving `value` in `print(value)` uses this mode so that only
    /// bindings that reach that occurrence are considered.
    AtExpression(ast::ExprRef<'ast>),
    /// Resolve a plain name using bindings and constraints retained at an earlier point in
    /// the same scope. Enclosing-scope resolution still follows the name's lexical scope.
    AtNameSnapshot(BindingsSnapshotId),
    /// Resolve all bindings reachable in the scope.
    ///
    /// A caller uses this mode for an annotation in any of these contexts:
    ///
    /// - A stub file.
    /// - A module containing `from __future__ import annotations`.
    /// - Python 3.14 or later.
    ///
    /// Callers also use this mode for other deferred type expressions, including type-parameter
    /// bounds and defaults and, in stub files, class bases and type alias values.
    ///
    /// For example, `Model` in `item: Model` can resolve to a class defined later in the scope.
    Deferred,
    /// Resolve reachable bindings in a parsed string annotation.
    ///
    /// A caller uses this mode for a name such as `Model` after parsing `item: "Model"`. The
    /// parsed expression is not part of the original semantic index, so it may not have its own
    /// place-table entry.
    StringAnnotation,
}

/// Exposes an iterator over [`PlaceLoadResolutionStep`] that resolve the value for a place load.
///
/// Each [`PlaceLoadResolutionStep`] represents a phase:
///
/// - A source of the loaded value ([`PlaceLoadResolutionStep::Source`]), together with its
///   narrowing constraints.
/// - A condition ([`PlaceLoadResolutionStep::MemberResolutionCondition`]) that determines
///   whether resolution continues for member loads (e.g., `foo.bar.baz` rather than the plain
///   symbol `foo`). This describes the loads of member prefixes (`foo.bar` and `foo`) that
///   must all be unbound before resolution continues.
/// - A marker ([`PlaceLoadResolutionStep::Exhausted`]) which declares that the resolution
///   process ended in failure.
///
/// Consumers evaluate these descriptions and decide when resolution can stop.
/// [`PlaceLoadResolver`] supplies that evaluation.
///
/// ## Example
///
/// ```py
/// from collections.abc import Callable
///
/// def make_counter(start: int, enabled: bool) -> Callable[[], int | None]:
///     if enabled:
///         value = start
///     else:
///         value = None
///
///     def next_value() -> int | None:
///         nonlocal value
///         if value is not None:
///             current = value  # load U
///             value += 1
///             return current
///         return None
///
///     return next_value
/// ```
///
/// [`PlaceLoadResolutionProcedure`] at `U` combines reaching definition analysis with a
/// lexical scope walk:
///
/// 1. Reaching definition analysis from the use-def module supplies the binding
///    state for `value` at `U` in `next_value`. In this case, no value-binding
///    definition reaches U because the `value += 1` assignment occurs after `U`,
///    so the state records `value` as unbound.
/// 2. The use-def model also supplies the narrowing constraint `value is not None`
///    that is associated with the source. That constraint can affect an
///    inferred type but does not affect name resolution.
/// 3. Name resolution encounters the `nonlocal` declaration and continues
///    the lexical scope walk into `make_counter`, where `value` is owned.
/// 4. Once name resolution reaches the scope that owns value, it records
///    `make_counter.value` as an enclosing source of a potential value for `U`.
///
/// Schematically, fully consuming the resulting [`PlaceLoadResolutionProcedure`] yields:
///
/// ```text
/// Source(Bindings(next_value.value at U))  // unbound
/// Source(DefinitionsFromOwningScope(make_counter.value))
/// Exhausted(UnboundFree)
/// ```
///
/// While yielding those steps, the resolution accumulates `value is not None`
/// as a narrowing constraint and records that it crossed the `nonlocal`
/// declaration in `next_value`.
///
/// The enclosing function's binding scope terminates name resolution, even if
/// none of its definitions supply a value at runtime. [`PlaceLoadResolutionProcedure`]
/// therefore yields `Exhausted(UnboundFree)` if both sources are exhausted
/// instead of yielding module globals or builtins as later sources. In this
/// example, type inference establishes that the branches in `make_counter`
/// always define `value`, so the `Exhausted` step is unreachable.
pub(crate) struct PlaceLoadResolutionProcedure<'db, 'ast> {
    /// The place expression whose loaded value is being resolved.
    place_expr: PlaceExprRef<'ast>,
    /// Read-only context shared by every source-selection phase.
    context: PlaceLoadResolutionContext<'db, 'ast>,
    /// The next node to visit in the resolution graph, or `None` after reaching a leaf.
    next_node: Option<PlaceLoadResolutionNode<'db>>,
    /// Narrowing constraints accumulated while resolution advances.
    constraints: ConstraintKeys,
    /// Whether resolution has crossed a `global` or `nonlocal` declaration so far.
    crosses_scope_declaration: bool,
}

impl<'db> Iterator for PlaceLoadResolutionProcedure<'db, '_> {
    type Item = PlaceLoadResolutionStep<'db>;

    /// Lazily yields [`PlaceLoadResolutionStep`] values to describe the resolution process.
    ///
    /// Internally, this traverses a directed, acyclic graph that models the resolution process.
    fn next(&mut self) -> Option<Self::Item> {
        while let Some(current_node) = self.next_node.take() {
            match current_node {
                PlaceLoadResolutionNode::LocalSource => {
                    if let Some(bindings) = self.select_local_bindings() {
                        return Some(PlaceLoadResolutionStep::Source(
                            ConstraintKeys::unnarrowed_source(
                                PlaceLoadSourceKind::Bindings(bindings),
                                PlaceLoadSourceRole::Ordinary,
                            ),
                        ));
                    }
                }
                PlaceLoadResolutionNode::AskConsumerWhetherToContinueForMember => {
                    if matches!(self.place_expr, PlaceExprRef::Member(_))
                        && !self.context.can_resolve_enclosing_member()
                    {
                        return Some(PlaceLoadResolutionStep::Exhausted(
                            PlaceLoadFailure::NotFound,
                        ));
                    }

                    self.next_node = Some(PlaceLoadResolutionNode::DecideResolutionPath);

                    if let Some(prefix_loads) =
                        self.context.place_expr_prefix_loads(self.place_expr())
                    {
                        return Some(PlaceLoadResolutionStep::MemberResolutionCondition(
                            prefix_loads,
                        ));
                    }
                }
                PlaceLoadResolutionNode::DecideResolutionPath => {
                    self.next_node = Some(self.decide_resolution_path());
                }
                PlaceLoadResolutionNode::DunderClassSource(definition) => {
                    self.next_node = Some(PlaceLoadResolutionNode::EnclosingScopeSource);

                    return Some(PlaceLoadResolutionStep::Source(
                        ConstraintKeys::unnarrowed_source(
                            PlaceLoadSourceKind::Implicit(ImplicitPlaceLoad::DunderClass(
                                definition,
                            )),
                            PlaceLoadSourceRole::Ordinary,
                        ),
                    ));
                }
                PlaceLoadResolutionNode::EnclosingScopeSource => {
                    let (next_node, source) = self.resolve_enclosing_scopes();
                    self.next_node = Some(next_node);

                    if let Some(source) = source {
                        return Some(PlaceLoadResolutionStep::Source(source));
                    }
                }
                PlaceLoadResolutionNode::ImplicitClassBodySource(forwarded_global_snapshot) => {
                    self.next_node = Some(forwarded_global_snapshot.map_or(
                        PlaceLoadResolutionNode::ExplicitGlobalSource(
                            PlaceLoadSourceRole::Ordinary,
                        ),
                        PlaceLoadResolutionNode::ForwardedGlobalSnapshotSource,
                    ));

                    if self.context.is_class_body_scope()
                        && let Some(name) = self.loaded_symbol_name()
                    {
                        let source = self.constraints.source(
                            PlaceLoadSourceKind::Implicit(ImplicitPlaceLoad::ClassBodySymbol(
                                name.clone(),
                            )),
                            PlaceLoadSourceRole::Ordinary,
                            None,
                        );
                        return Some(PlaceLoadResolutionStep::Source(source));
                    }
                }
                PlaceLoadResolutionNode::ForwardedGlobalSnapshotSource(snapshot) => {
                    let ForwardedGlobalSnapshot {
                        bindings,
                        enclosing_scope,
                    } = snapshot;
                    let global_place_table = self.context.index.place_table(FileScopeId::global());
                    let has_explicit_global = self
                        .loaded_symbol_name()
                        .and_then(|name| global_place_table.symbol_id(name))
                        .is_some_and(|symbol_id| {
                            let symbol = global_place_table.symbol(symbol_id);
                            symbol.is_bound() || symbol.is_declared()
                        });

                    // Nested global assignments create synthetic module bindings even when the
                    // module never defines the name itself. Do not let those bindings hide an
                    // implicit global or builtin when the forwarded assignment did not run.
                    self.next_node = Some(if has_explicit_global {
                        PlaceLoadResolutionNode::ExplicitGlobalSource(PlaceLoadSourceRole::Ordinary)
                    } else {
                        PlaceLoadResolutionNode::ImplicitGlobalSource
                    });

                    let source = self.constraints.source(
                        PlaceLoadSourceKind::Bindings(bindings),
                        PlaceLoadSourceRole::Ordinary,
                        Some((
                            enclosing_scope,
                            ConstraintKey::NestedScope(self.context.scope),
                        )),
                    );
                    return Some(PlaceLoadResolutionStep::Source(source));
                }
                PlaceLoadResolutionNode::ExplicitGlobalSource(role) => {
                    self.next_node = Some(PlaceLoadResolutionNode::ImplicitGlobalSource);

                    if let Some(source) = self.resolve_global(role) {
                        return Some(PlaceLoadResolutionStep::Source(source));
                    }
                }
                PlaceLoadResolutionNode::ImplicitGlobalSource => {
                    if let Some(name) = self.loaded_symbol_name().cloned() {
                        self.next_node = Some(PlaceLoadResolutionNode::BuiltinSource(name.clone()));

                        let source = self.constraints.source(
                            PlaceLoadSourceKind::Implicit(
                                ImplicitPlaceLoad::ModuleImplicitGlobal {
                                    file: self.context.file,
                                    name,
                                },
                            ),
                            PlaceLoadSourceRole::Ordinary,
                            None,
                        );
                        return Some(PlaceLoadResolutionStep::Source(source));
                    }

                    self.next_node =
                        Some(PlaceLoadResolutionNode::Failure(PlaceLoadFailure::NotFound));
                }
                PlaceLoadResolutionNode::BuiltinSource(name) => {
                    self.next_node =
                        Some(PlaceLoadResolutionNode::Failure(PlaceLoadFailure::NotFound));

                    return Some(PlaceLoadResolutionStep::Source(
                        ConstraintKeys::unnarrowed_source(
                            PlaceLoadSourceKind::Implicit(ImplicitPlaceLoad::Builtin(name)),
                            PlaceLoadSourceRole::Ordinary,
                        ),
                    ));
                }
                PlaceLoadResolutionNode::Failure(failure) => {
                    return Some(PlaceLoadResolutionStep::Exhausted(failure));
                }
            }
        }

        None
    }
}

impl<'db, 'ast> PlaceLoadResolutionProcedure<'db, 'ast> {
    /// Creates the procedure that selects sources for a place load.
    pub(crate) fn new(
        db: &'db dyn Db,
        index: &'db SemanticIndex<'db>,
        scope: ScopeId<'db>,
        place_expr: &'ast PlaceExpr,
        mode: PlaceLoadMode<'ast>,
    ) -> Self {
        Self::from_source(
            db,
            index,
            scope.program_file(db),
            scope,
            place_expr.into(),
            mode,
            None,
        )
    }

    /// Resolves an indexed use in the scope that owns its place and use IDs.
    /// A load resolved from syntax uses `fallback_scope`.
    fn from_source(
        db: &'db dyn Db,
        index: &'db SemanticIndex<'db>,
        file: ProgramFile<'db>,
        fallback_scope: ScopeId<'db>,
        place_expr: PlaceExprRef<'ast>,
        mode: PlaceLoadMode<'ast>,
        local_operand: Option<PlaceUse>,
    ) -> Self {
        let scope =
            local_operand.map_or_else(|| fallback_scope.file_scope_id(db), |operand| operand.scope);
        let context = PlaceLoadResolutionContext {
            db,
            index,
            scope,
            file,
            mode,
            local_operand,
        };
        let crosses_scope_declaration = context.symbol_has_scope_declaration(scope, place_expr);
        Self {
            context,
            place_expr,
            next_node: Some(PlaceLoadResolutionNode::LocalSource),
            constraints: ConstraintKeys::default(),
            crosses_scope_declaration,
        }
    }

    /// Selects the first source and activates its constraints for subsequent sources.
    fn select_local_bindings(&mut self) -> Option<BindingWithConstraintsIterator<'db, 'db>> {
        self.next_node = Some(PlaceLoadResolutionNode::AskConsumerWhetherToContinueForMember);
        let (bindings, exit_constraint) = self.context.local_source(self.place_expr())?;
        if let Some((scope, key)) = exit_constraint {
            self.constraints.push(scope, key);
        }
        Some(bindings)
    }

    fn decide_resolution_path(&mut self) -> PlaceLoadResolutionNode<'db> {
        let file_scope = self.context.scope;
        let place_table = self.context.index.place_table(file_scope);

        let mut symbol_is_local = false;
        let place_expr = self.place_expr;
        if let Some(symbol) = place_expr.as_symbol()
            && let Some(symbol_id) = self.context.local_symbol(symbol.name())
        {
            let indexed_symbol = place_table.symbol(symbol_id);
            symbol_is_local = indexed_symbol.is_local();

            let class_body_global_fallback = self.context.is_class_body_scope() && symbol_is_local;
            if self.context.skips_non_global_scopes(symbol_id) || class_body_global_fallback {
                return PlaceLoadResolutionNode::ExplicitGlobalSource(
                    if class_body_global_fallback {
                        PlaceLoadSourceRole::ClassBodyGlobalFallback
                    } else {
                        PlaceLoadSourceRole::Ordinary
                    },
                );
            }
        }

        if symbol_is_local {
            return if self.context.index.scope(file_scope).kind().is_module() {
                PlaceLoadResolutionNode::ImplicitGlobalSource
            } else {
                PlaceLoadResolutionNode::Failure(PlaceLoadFailure::UnboundLocal)
            };
        }

        if let PlaceExprRef::Symbol(symbol) = place_expr
            && symbol.name() == "__class__"
            && let Some(definition) = self.context.dunder_class_cell_definition()
        {
            PlaceLoadResolutionNode::DunderClassSource(definition)
        } else {
            PlaceLoadResolutionNode::EnclosingScopeSource
        }
    }

    fn resolve_enclosing_scopes(
        &mut self,
    ) -> (PlaceLoadResolutionNode<'db>, Option<PlaceLoadSource<'db>>) {
        let file_scope = self.context.scope;

        for AncestorScope {
            id: enclosing_file_scope,
            scope: enclosing_scope,
            is_lexically_visible,
        } in self
            .context
            .index
            .ancestor_scopes(file_scope)
            .with_lexical_visibility()
            .skip(1)
        {
            if enclosing_file_scope.is_global() {
                break;
            }

            let enclosing_place_table = self.context.index.place_table(enclosing_file_scope);
            let place_expr = self.place_expr;
            let enclosing_place_id = enclosing_place_table.place_id(place_expr);
            let enclosing_place = enclosing_place_id.map(|id| enclosing_place_table.place(id));
            // A `global` declaration forwards the place to the module instead of making this
            // enclosing scope its owner. A possibly-unbound snapshot must still fall through.
            let forwards_to_global = is_lexically_visible
                && enclosing_place
                    .is_some_and(|place| place.as_symbol().is_some_and(Symbol::is_global));
            let forwards_to_nonlocal = is_lexically_visible
                && enclosing_place
                    .is_some_and(|place| place.as_symbol().is_some_and(Symbol::is_nonlocal));
            let has_scope_declaration = (forwards_to_global || forwards_to_nonlocal)
                && self
                    .context
                    .symbol_has_scope_declaration(enclosing_file_scope, place_expr);
            let root_place_was_reassigned = || {
                enclosing_place_table
                    .parents(place_expr)
                    .any(|root| enclosing_place_table.place(root).is_bound())
            };

            let mut eagerly_undefined = false;
            if self.context.uses_enclosing_snapshots() {
                match self.context.index.enclosing_snapshot(
                    self.context.db,
                    enclosing_file_scope,
                    place_expr,
                    file_scope,
                ) {
                    EnclosingSnapshotResult::FoundConstraint(constraint) => {
                        self.constraints.push(
                            enclosing_file_scope,
                            ConstraintKey::NarrowingConstraint(constraint),
                        );
                        if self.context.index.scope(file_scope).is_eager() {
                            eagerly_undefined = true;
                        }
                    }
                    EnclosingSnapshotResult::FoundBindings(bindings) => {
                        if has_scope_declaration {
                            self.crosses_scope_declaration = true;
                        }

                        if forwards_to_global {
                            return (
                                PlaceLoadResolutionNode::ImplicitClassBodySource(Some(
                                    ForwardedGlobalSnapshot {
                                        bindings,
                                        enclosing_scope: enclosing_file_scope,
                                    },
                                )),
                                None,
                            );
                        }

                        return (
                            Self::node_after_enclosing_scope(enclosing_scope.kind()),
                            Some(self.constraints.source(
                                PlaceLoadSourceKind::Bindings(bindings),
                                PlaceLoadSourceRole::Ordinary,
                                Some((
                                    enclosing_file_scope,
                                    ConstraintKey::NestedScope(file_scope),
                                )),
                            )),
                        );
                    }
                    EnclosingSnapshotResult::NotFound => {
                        if root_place_was_reassigned() {
                            return (
                                Self::node_after_enclosing_scope(enclosing_scope.kind()),
                                None,
                            );
                        }
                        continue;
                    }
                    EnclosingSnapshotResult::NoLongerInEagerContext => {
                        if root_place_was_reassigned() {
                            return (
                                Self::node_after_enclosing_scope(enclosing_scope.kind()),
                                None,
                            );
                        }
                    }
                }
            }

            if !is_lexically_visible {
                continue;
            }

            let (Some(enclosing_place_id), Some(enclosing_place)) =
                (enclosing_place_id, enclosing_place)
            else {
                continue;
            };

            if has_scope_declaration {
                self.crosses_scope_declaration = true;
            }

            if forwards_to_global {
                return (PlaceLoadResolutionNode::ImplicitClassBodySource(None), None);
            }
            // Keep walking across `nonlocal` declarations until reaching the owning scope.
            if forwards_to_nonlocal {
                continue;
            }
            if !(enclosing_place.is_bound() || enclosing_place.is_declared()) {
                continue;
            }

            // The first bound or declared place owns the load. Its public value includes nested
            // writes represented by synthetic definitions in this scope.
            return (
                Self::node_after_enclosing_scope(enclosing_scope.kind()),
                (!eagerly_undefined).then(|| {
                    self.constraints.source(
                        PlaceLoadSourceKind::DefinitionsFromOwningScope {
                            scope: self.context.index.scope_id(enclosing_file_scope),
                            id: enclosing_place_id,
                        },
                        PlaceLoadSourceRole::Ordinary,
                        None,
                    )
                }),
            );
        }

        (PlaceLoadResolutionNode::ImplicitClassBodySource(None), None)
    }

    /// Resolves a load that has reached the module's explicit global scope.
    ///
    /// An eager nested scope uses the global snapshot captured when it began, so a class body
    /// cannot see a module binding created only after that body finishes.
    fn resolve_global(&mut self, role: PlaceLoadSourceRole) -> Option<PlaceLoadSource<'db>> {
        let current_scope = self.context.scope;
        if current_scope.is_global() {
            return None;
        }

        if self.context.uses_enclosing_snapshots() {
            match self.context.index.enclosing_snapshot(
                self.context.db,
                FileScopeId::global(),
                self.place_expr,
                current_scope,
            ) {
                EnclosingSnapshotResult::FoundConstraint(constraint) => {
                    self.constraints.push(
                        FileScopeId::global(),
                        ConstraintKey::NarrowingConstraint(constraint),
                    );
                    return None;
                }
                EnclosingSnapshotResult::FoundBindings(bindings) => {
                    return Some(self.constraints.source(
                        PlaceLoadSourceKind::Bindings(bindings),
                        role,
                        Some((
                            FileScopeId::global(),
                            ConstraintKey::NestedScope(current_scope),
                        )),
                    ));
                }
                EnclosingSnapshotResult::NotFound => return None,
                EnclosingSnapshotResult::NoLongerInEagerContext => {}
            }
        }

        let name = self.loaded_symbol_name()?.clone();
        Some(self.constraints.source(
            PlaceLoadSourceKind::Implicit(ImplicitPlaceLoad::ExplicitGlobalSymbol {
                file: self.context.file,
                name,
            }),
            role,
            None,
        ))
    }

    fn node_after_enclosing_scope(kind: ScopeKind) -> PlaceLoadResolutionNode<'db> {
        if kind.is_class() {
            PlaceLoadResolutionNode::ImplicitGlobalSource
        } else {
            PlaceLoadResolutionNode::Failure(PlaceLoadFailure::UnboundFree)
        }
    }

    fn narrowing_constraints_for(
        &self,
        source: &PlaceLoadSource<'_>,
    ) -> &[(FileScopeId, ConstraintKey)] {
        self.constraints.narrowing_constraints_for(source)
    }

    fn place_expr(&self) -> PlaceExprRef<'_> {
        self.place_expr
    }

    /// Returns the loaded symbol's name, or `None` when the loaded place is a member.
    ///
    /// For example, this returns a name for `value`, but not for `value.attr` or `value[0]`.
    fn loaded_symbol_name(&self) -> Option<&Name> {
        self.place_expr().as_symbol().map(Symbol::name)
    }
}

pub(crate) enum PlaceLoadResolutionStep<'db> {
    // A source that can supply the value for a load.
    Source(PlaceLoadSource<'db>),
    // A condition that the caller must evaluate to determine whether resolution should continue
    // for a member load.
    MemberResolutionCondition(PlaceExprPrefixLoads<'db>),
    // A marker that declares that resolution ended in a explicit failure.
    Exhausted(PlaceLoadFailure),
}

/// One source that can supply the value of a place load, along with the
/// type narrowing constraints that apply to it.
///
/// ## How constraint tracking is implemented
///
/// [`PlaceLoadResolutionProcedure`] stores one shared list of constraint keys. Each
/// source maintains an `entry_checkpoint` into that list, which identifies the
/// constraints used to narrow the source.
///
/// When a key identifies the binding state used to construct a source, that key
/// becomes active after the source is requested, but applying it to the same
/// source again would duplicate work.
///
/// ### Example
///
/// ```py
/// from collections.abc import Callable
///
/// def make_counter(start: int, enabled: bool) -> Callable[[], int | None]:
///     if enabled:
///         value = start
///     else:
///         value = None
///
///     def next_value() -> int | None:
///         nonlocal value
///         if value is not None:
///             current = value  # load U
///             value += 1
///             return current
///         return None
///
///     return next_value
/// ```
///
/// For `U` above, the constraint representation after both sources have been
/// requested is schematically:
///
/// ```text
/// PlaceLoadResolutionProcedure {
///     constraint_keys: [
///         (next_value, UseId(U)),
///     ],
/// }
/// PlaceLoadSource {
///     kind: Bindings(next_value at U),
///     entry_checkpoint: 0,
/// }
/// PlaceLoadSource {
///     kind: DefinitionsFromOwningScope(make_counter.value),
///     entry_checkpoint: 1,
/// }
/// ```
///
/// The first source already comes from `bindings_at_use(U)`, so its `UseId` key
/// becomes active when the source is requested but is not applied on entry. If
/// that source is undefined and the consumer requests the next source, the
/// `UseId` key narrows the enclosing `int | None` place to `int`. If both
/// sources are exhausted, the key remains active for expression-level narrowing.
pub(crate) struct PlaceLoadSource<'db> {
    /// How this source supplies the loaded value.
    pub(crate) kind: PlaceLoadSourceKind<'db>,
    /// Selects the constraints used to narrow this source.
    entry_checkpoint: usize,
    /// The role this source plays in the load.
    role: PlaceLoadSourceRole,
}

impl PlaceLoadSource<'_> {
    /// Returns whether this source is the module fallback for a class-local name.
    fn is_class_body_global_fallback(&self) -> bool {
        self.role == PlaceLoadSourceRole::ClassBodyGlobalFallback
    }

    /// Returns whether this source of the loaded value is excluded from deprecation checks.
    fn is_excluded_from_deprecation(&self) -> bool {
        matches!(
            self.kind,
            PlaceLoadSourceKind::Implicit(
                ImplicitPlaceLoad::ModuleImplicitGlobal { .. }
                    | ImplicitPlaceLoad::Builtin(_)
                    | ImplicitPlaceLoad::UnimportedRevealType
            )
        )
    }
}

/// Describes how a source can supply a place's value.
pub(crate) enum PlaceLoadSourceKind<'db> {
    /// Bindings already selected for this load state.
    ///
    /// For an ordinary expression, these are the bindings that reach that point:
    ///
    /// ```py
    /// value = 1
    /// reveal_type(value)  # Only the first binding reaches this load.
    /// value = "later"
    /// ```
    ///
    /// An enclosing eager snapshot is likewise a point-in-time view. A deferred load instead
    /// selects all bindings reachable in its scope.
    Bindings(BindingWithConstraintsIterator<'db, 'db>),
    /// The whole place in the scope that owns it.
    ///
    /// A free-variable load in a lazy nested scope can observe any definition reachable for the
    /// owning place, rather than the state at a single point:
    ///
    /// ```py
    /// def outer():
    ///     value: int | str = 1
    ///
    ///     def inner():
    ///         return value
    ///
    ///     value = "later"
    /// ```
    ///
    /// Keeping the scope and place ID lets inference evaluate both the declaration and all
    /// reachable bindings for `outer.value`; an already-selected binding iterator does not retain
    /// that whole-place information.
    DefinitionsFromOwningScope {
        /// The scope containing the place.
        scope: ScopeId<'db>,
        /// The place within `scope`.
        id: ScopedPlaceId,
    },
    /// A source represented by a specialized query or rule.
    Implicit(ImplicitPlaceLoad<'db>),
}

/// A source that consumers evaluate using a specialized query or rule.
pub(crate) enum ImplicitPlaceLoad<'db> {
    /// The implicit `__class__` cell for a method, lambda, or generator expression defined directly
    /// in a class body, e.g.:
    ///
    /// ```py
    /// class C:
    ///     def method(self):
    ///         return __class__
    /// ```
    DunderClass(Definition<'db>),
    /// An implicit symbol supplied directly in a class body, e.g.:
    ///
    /// ```py
    /// class C:
    ///     defining_module = __module__
    /// ```
    ClassBodySymbol(Name),
    /// A symbol in the module's explicit global namespace, e.g.:
    ///
    /// ```py
    /// answer = 42
    ///
    /// def get_answer():
    ///     return answer
    /// ```
    ExplicitGlobalSymbol { file: ProgramFile<'db>, name: Name },
    /// An implicit attribute supplied by a module, such as `__name__`.
    ModuleImplicitGlobal { file: ProgramFile<'db>, name: Name },
    /// A name supplied by the builtin namespace.
    Builtin(Name),
    /// ty's convenience fallback for `reveal_type` used without an import.
    UnimportedRevealType,
}

/// The role a source plays in a place load.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum PlaceLoadSourceRole {
    /// The source follows ordinary Python name resolution rules.
    Ordinary,
    /// The source follows Python’s class-local-to-module fallback rules.
    ClassBodyGlobalFallback,
}

/// The reason resolution stops if the preceding sources do not supply a value.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum PlaceLoadFailure {
    /// No additional place-load source applies.
    ///
    /// For a symbol load, this means runtime lookup raises `NameError`.
    NotFound,
    /// The current function-like binding scope owns the loaded symbol but
    /// supplies no value.
    ///
    /// Loading the symbol at runtime raises `UnboundLocalError`.
    UnboundLocal,
    /// An enclosing function-like binding scope owns the place, so resolution
    /// cannot continue to module globals or builtins.
    ///
    /// For a symbol load, an empty closure cell raises `NameError` at runtime.
    UnboundFree,
}

/// Compact descriptions of loads for the tracked prefixes of a place expression.
///
/// Resolution continues past the local source only if every tracked prefix is locally undefined.
///
/// For example, the enclosing binding of `obj.value` cannot supply the value read in `inner`:
///
/// ```python
/// class Outer:
///     value: int
///
/// class Inner:
///     value: str
///
/// def outer():
///     obj = Outer()
///     obj.value = 1
///
///     def inner():
///         obj = Inner()
///         reveal_type(obj.value)  # revealed: str
/// ```
///
/// The nested scope binds `obj` to a different object, so normal member lookup on the local
/// `obj` must handle the load instead.
pub(crate) struct PlaceExprPrefixLoads<'db> {
    scope: ScopeId<'db>,
    loads: SmallVec<[PlaceExprPrefixLoad; 2]>,
}

impl<'db> PlaceExprPrefixLoads<'db> {
    /// Creates prefix loads, returning `None` when the iterator is empty.
    fn from_iter(
        scope: ScopeId<'db>,
        loads: impl IntoIterator<Item = PlaceExprPrefixLoad>,
    ) -> Option<Self> {
        let loads = loads.into_iter().collect::<SmallVec<_>>();
        (!loads.is_empty()).then_some(Self { scope, loads })
    }

    /// Returns whether any tracked prefix is at least possibly bound.
    pub(crate) fn has_bound_prefix(
        &self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        reachability_cache: Option<&ReachabilityEvaluationCache<'db>>,
    ) -> bool {
        self.has_bound_prefix_with_context(db, env, reachability_cache, |definition| {
            binding_type(db, definition)
        })
    }

    fn has_bound_prefix_with_context(
        &self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        reachability_cache: Option<&ReachabilityEvaluationCache<'db>>,
        binding_type: impl Fn(Definition<'db>) -> Type<'db>,
    ) -> bool {
        let use_def = use_def_map(db, self.scope);

        self.loads.iter().any(|&prefix| {
            let bindings = match prefix {
                PlaceExprPrefixLoad::AtUse(id) => use_def.bindings_at_use(id),
                PlaceExprPrefixLoad::AllReachable(id) => use_def.reachable_bindings(id),
                PlaceExprPrefixLoad::DefinitelyBound => return true,
            };
            has_bound_prefix(db, env, bindings, reachability_cache, &binding_type)
        })
    }
}

/// Describes how a consumer can evaluate one prefix of a place expression.
#[derive(Clone, Copy)]
enum PlaceExprPrefixLoad {
    /// Use the bindings that reach this expression occurrence.
    AtUse(ScopedUseId),
    /// Use every binding reachable for this place in its scope.
    AllReachable(ScopedPlaceId),
    /// The syntax itself guarantees that the prefix is bound.
    DefinitelyBound,
}

/// Read-only context used to select sources for a place load.
#[derive(Clone, Copy)]
struct PlaceLoadResolutionContext<'db, 'ast> {
    db: &'db dyn Db,
    index: &'db SemanticIndex<'db>,
    scope: FileScopeId,
    file: ProgramFile<'db>,
    mode: PlaceLoadMode<'ast>,
    local_operand: Option<PlaceUse>,
}

impl<'db> PlaceLoadResolutionContext<'db, '_> {
    fn local_symbol(self, name: &str) -> Option<ScopedSymbolId> {
        if let Some(PlaceUse {
            place: ScopedPlaceId::Symbol(id),
            ..
        }) = self.local_operand
        {
            return Some(id);
        }
        self.index.place_table(self.scope).symbol_id(name)
    }

    fn symbol_has_scope_declaration(
        self,
        file_scope: FileScopeId,
        place_expr: PlaceExprRef,
    ) -> bool {
        let Some(symbol) = place_expr.as_symbol() else {
            return false;
        };

        for (id, _) in self.index.ancestor_scopes(file_scope) {
            let table = self.index.place_table(id);
            let symbol_id = if id == self.scope {
                self.local_symbol(symbol.name())
            } else {
                table.symbol_id(symbol.name())
            };
            let Some(symbol_id) = symbol_id else {
                return false;
            };
            let symbol = table.symbol(symbol_id);
            if !symbol.is_global() && !symbol.is_nonlocal() {
                return false;
            }

            if symbol.has_scope_declaration() {
                return true;
            }
        }

        false
    }

    fn is_class_body_scope(self) -> bool {
        self.index.scope(self.scope).kind().is_class()
    }

    fn uses_enclosing_snapshots(self) -> bool {
        matches!(
            self.mode,
            PlaceLoadMode::AtExpression(_) | PlaceLoadMode::AtNameSnapshot(_)
        )
    }

    fn local_source(
        self,
        place_expr: PlaceExprRef,
    ) -> Option<(
        BindingWithConstraintsIterator<'db, 'db>,
        Option<(FileScopeId, ConstraintKey)>,
    )> {
        let scope = self.scope;
        let table = self.index.place_table(scope);
        let use_def = self.index.use_def_map(self.db, scope);

        match self.mode {
            PlaceLoadMode::AtExpression(expr_ref) => {
                if expr_ref
                    .as_name_expr()
                    .is_some_and(|name| name.is_invalid())
                {
                    return None;
                }

                let use_id = self.local_operand.map_or_else(
                    || expr_ref.scoped_use_id(self.db, self.file),
                    |operand| operand.use_id,
                );
                Some((
                    use_def.bindings_at_use(use_id),
                    Some((scope, ConstraintKey::UseId(use_id))),
                ))
            }
            PlaceLoadMode::AtNameSnapshot(snapshot) => Some((
                use_def.bindings_at_snapshot(snapshot),
                Some((scope, ConstraintKey::Snapshot(snapshot))),
            )),
            PlaceLoadMode::Deferred | PlaceLoadMode::StringAnnotation => {
                let source = self
                    .local_operand
                    .map(|op| op.place)
                    .or_else(|| table.place_id(place_expr))
                    .map(|id| use_def.reachable_bindings(id));
                assert!(
                    source.is_some() || matches!(self.mode, PlaceLoadMode::StringAnnotation),
                    "Expected the place table to create a place for every valid PlaceExpr node"
                );
                source.map(|source| (source, None))
            }
        }
    }

    /// Could an enclosing scope supply a binding or narrowing constraint for a member?
    fn can_resolve_enclosing_member(self) -> bool {
        if self.scope.is_global() {
            return false;
        }

        // Eager scopes can capture a snapshot of an outer member. Lazy snapshots and
        // global lookup only handle symbols, so a lazy scope needs a visible non-module
        // ancestor to find another source for an attribute or subscript.
        self.index.scope(self.scope).is_eager()
            || self
                .index
                .visible_ancestor_scopes(self.scope)
                .nth(1)
                .is_some_and(|(id, _)| !id.is_global())
    }

    /// Describes how to evaluate the tracked prefixes of `place_expr` in this scope.
    fn place_expr_prefix_loads(
        self,
        place_expr: PlaceExprRef,
    ) -> Option<PlaceExprPrefixLoads<'db>> {
        let table = self.index.place_table(self.scope);

        PlaceExprPrefixLoads::from_iter(
            self.index.scope_id(self.scope),
            table
                .parents(place_expr)
                .filter_map(|prefix_id| match self.mode {
                    PlaceLoadMode::AtNameSnapshot(_) => None,
                    PlaceLoadMode::Deferred | PlaceLoadMode::StringAnnotation => {
                        Some(PlaceExprPrefixLoad::AllReachable(prefix_id))
                    }
                    PlaceLoadMode::AtExpression(mut prefix_expr_ref) => {
                        let prefix = table.place(prefix_id);
                        for _ in
                            0..(place_expr.num_member_segments() - prefix.num_member_segments())
                        {
                            prefix_expr_ref = match prefix_expr_ref {
                                ast::ExprRef::Attribute(attribute) => {
                                    ast::ExprRef::from(&attribute.value)
                                }
                                ast::ExprRef::Subscript(subscript) => {
                                    ast::ExprRef::from(&subscript.value)
                                }
                                _ => return None,
                            };
                        }

                        if prefix_expr_ref
                            .as_name_expr()
                            .is_some_and(|name| name.is_invalid())
                        {
                            return None;
                        }

                        if let ast::ExprRef::Named(named) = prefix_expr_ref {
                            return named
                                .target
                                .is_name_expr()
                                .then_some(PlaceExprPrefixLoad::DefinitelyBound);
                        }

                        Some(PlaceExprPrefixLoad::AtUse(
                            prefix_expr_ref.scoped_use_id(self.db, self.file),
                        ))
                    }
                }),
        )
    }

    fn skips_non_global_scopes(self, symbol: ScopedSymbolId) -> bool {
        !self.scope.is_global() && self.index.symbol_is_global_in_scope(symbol, self.scope)
    }

    fn dunder_class_cell_definition(self) -> Option<Definition<'db>> {
        let current_scope = self.scope;
        if let Some(definition) = self
            .index
            .class_definition_of_method(self.db, current_scope)
        {
            return Some(definition);
        }

        let scope = self.index.scope(current_scope);
        if !matches!(
            scope.node(),
            NodeWithScopeKind::Lambda(_) | NodeWithScopeKind::GeneratorExpression(_)
        ) {
            return None;
        }
        let class = self.index.parent_scope(current_scope)?.node().as_class()?;
        Some(self.index.expect_single_definition(self.db, class))
    }
}

/// A node in the acyclic graph traversed by a [`PlaceLoadResolutionProcedure`].
///
/// Source-named nodes may yield a [`PlaceLoadResolutionStep::Source`]. The two verb-named nodes
/// either ask the consumer whether traversal should continue or decide which outgoing edge to
/// follow. Every transition advances toward a [`PlaceLoadResolutionNode::Failure`] leaf; no node
/// is revisited.
enum PlaceLoadResolutionNode<'db> {
    /// The source selected from the load's own scope, if one exists.
    LocalSource,
    /// Ask the consumer whether resolution should continue for a member load.
    AskConsumerWhetherToContinueForMember,
    /// Decide whether resolution ends, continues through enclosing scopes, or moves to the module
    /// scope.
    DecideResolutionPath,
    /// The implicit `__class__` source, followed by enclosing scopes.
    DunderClassSource(Definition<'db>),
    /// A source from the remaining enclosing scopes, if one exists.
    EnclosingScopeSource,
    /// The implicit class-body source, followed by the applicable global source.
    ImplicitClassBodySource(Option<ForwardedGlobalSnapshot<'db>>),
    /// Bindings from an enclosing `global` declaration that were visible when the nested eager
    /// scope began.
    ForwardedGlobalSnapshotSource(ForwardedGlobalSnapshot<'db>),
    /// An explicit global source with the given role, if one exists.
    ExplicitGlobalSource(PlaceLoadSourceRole),
    /// An implicit global considered after explicit lookup, if one exists.
    ImplicitGlobalSource,
    /// The builtin with the given name.
    BuiltinSource(Name),
    /// The failure that ends resolution.
    Failure(PlaceLoadFailure),
}

struct ForwardedGlobalSnapshot<'db> {
    bindings: BindingWithConstraintsIterator<'db, 'db>,
    enclosing_scope: FileScopeId,
}

/// Narrowing constraints accumulated while a consumer advances through a place load.
#[derive(Default)]
pub(crate) struct ConstraintKeys {
    /// A read usually needs at most the constraint from its own scope.
    keys: SmallVec<[(FileScopeId, ConstraintKey); 1]>,
}

impl ConstraintKeys {
    /// Creates a source narrowed by the constraints accumulated before it.
    ///
    /// `exit_constraint`, when present, is activated only after the source is requested (that
    /// source was already selected from the binding state identified by the constraint, so it is
    /// deliberately not reapplied to the same source).
    ///
    /// For example, consider the load at `U`:
    ///
    /// ```py
    /// def outer(value: int | None):
    ///     def inner():
    ///         if value is not None:
    ///             return value  # U
    /// ```
    ///
    /// The local source is selected by `bindings_at_use(U)`. Its `UseId(U)` is the exit constraint:
    /// it is not applied again to that source, but becomes active if the source is unbound so that
    /// the enclosing `outer.value` source is narrowed from `int | None` to `int`.
    fn source<'db>(
        &mut self,
        kind: PlaceLoadSourceKind<'db>,
        role: PlaceLoadSourceRole,
        exit_constraint: Option<(FileScopeId, ConstraintKey)>,
    ) -> PlaceLoadSource<'db> {
        let entry_checkpoint = self.keys.len();
        self.keys.extend(exit_constraint);
        PlaceLoadSource {
            kind,
            entry_checkpoint,
            role,
        }
    }

    /// Creates a source without applying accumulated narrowing constraints to it.
    fn unnarrowed_source(
        kind: PlaceLoadSourceKind<'_>,
        role: PlaceLoadSourceRole,
    ) -> PlaceLoadSource<'_> {
        PlaceLoadSource {
            kind,
            entry_checkpoint: 0,
            role,
        }
    }

    /// Extends the list of constraints used by subsequent sources.
    fn push(&mut self, scope: FileScopeId, key: ConstraintKey) {
        self.keys.push((scope, key));
    }

    /// Returns the constraints used to narrow `source`.
    fn narrowing_constraints_for(
        &self,
        source: &PlaceLoadSource<'_>,
    ) -> &[(FileScopeId, ConstraintKey)] {
        &self.keys[..source.entry_checkpoint]
    }

    /// Returns the constraints activated by the sources that were requested.
    pub(crate) fn as_slice(&self) -> &[(FileScopeId, ConstraintKey)] {
        &self.keys
    }
}
