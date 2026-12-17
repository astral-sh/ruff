use std::cell::LazyCell;

use itertools::Itertools;
use ruff_python_ast::{self as ast, HasNodeIndex, NodeIndex};
use rustc_hash::FxHashMap;
use smallvec::SmallVec;
use ty_python_core::definition::DefinitionNodeKey;
use ty_python_core::scope::ScopeId;

use super::{ArgExpr, TypeInferenceBuilder, typed_dict};
use crate::Db;
use crate::types::constraints::{CandidateSolutions, ConstraintSetBuilder, Solutions};
use crate::types::diagnostic::INVALID_ARGUMENT_TYPE;
use crate::types::generics::{GenericContext, SpecializationBuilder, SpecializationError};
use crate::types::infer::{InferenceRegion, TypeContextKind, infer_statement_types};
use crate::types::tuple::promotion::TupleSizePromotionConstraints;
use crate::types::typevar::BoundTypeVarIdentity;
use crate::types::{
    BoundTypeVarInstance, ClassType, KnownClass, ProgramEnvironment, StaticClassLiteral, Type,
    TypeContext, TypeVarVariance, UnionAccumulator, UnionType, infer_scope_types,
};

impl<'db> TypeInferenceBuilder<'db, '_> {
    /// Infer the type of a list literal expression.
    pub(super) fn infer_list_expression(
        &mut self,
        list: &ast::ExprList,
        tcx: TypeContext<'db>,
    ) -> Type<'db> {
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

    /// Infer the type of a set literal expression.
    pub(super) fn infer_set_expression(
        &mut self,
        set: &ast::ExprSet,
        tcx: TypeContext<'db>,
    ) -> Type<'db> {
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

    /// Infer the type of a dictionary literal expression.
    pub(super) fn infer_dict_expression(
        &mut self,
        dict: &ast::ExprDict,
        tcx: TypeContext<'db>,
    ) -> Type<'db> {
        let db = self.db();
        let env = self.program_environment();
        let ast::ExprDict {
            range: _,
            node_index: _,
            items,
        } = dict;

        let mut item_types = FxHashMap::default();

        // Validate `TypedDict` dictionary literal assignments.
        if let Some(ty) = self.try_infer_typed_dict_literal(dict, tcx, &mut item_types) {
            return ty;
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

    /// Attempt to infer a dictionary literal expression as a `TypedDict`.
    ///
    /// If validation fails against a declared type consisting of a single `TypedDict`, the
    /// item types inferred against the declared `TypedDict` fields remain in the `item_types`
    /// map in order to provide better diagnostics for the failing assignment. If there are
    /// multiple candidates, the map is cleared before this method returns, and the items
    /// should be inferred from scratch by the caller.
    fn try_infer_typed_dict_literal(
        &mut self,
        dict: &ast::ExprDict,
        tcx: TypeContext<'db>,
        item_types: &mut FxHashMap<NodeIndex, Type<'db>>,
    ) -> Option<Type<'db>> {
        let db = self.db();
        let env = self.program_environment();
        let annotation = tcx.expected_type()?.expand_top_level_aliases(db, env);
        let mut unpacked_cache = FxHashMap::default();

        if let Some(typed_dict) = annotation.as_typed_dict() {
            // If there is a single typed dict annotation, infer against it directly. Expanding
            // first means a union whose arms all alias the same `TypedDict` reaches this
            // branch rather than neither.
            return self.infer_typed_dict_expression(
                dict,
                typed_dict,
                tcx,
                item_types,
                &mut unpacked_cache,
            );
        }

        let Type::Union(union) = annotation else {
            return None;
        };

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
            return self.infer_typed_dict_expression(
                dict,
                *typed_dict,
                tcx,
                item_types,
                &mut unpacked_cache,
            );
        }

        if typed_dicts.is_empty() {
            return None;
        }

        let mut narrowed = Vec::new();
        // Reuse nested expressions that receive the same field context across candidates.
        let teardown_expression_cache = self.setup_expression_cache();
        for typed_dict in typed_dict::literal_candidates(db, dict, typed_dicts) {
            let mut builder = self.speculate();
            builder.infer_typed_dict_items(dict, typed_dict, tcx, item_types);

            // Keep diagnostics from the keys and values (such as an unresolved name).
            // Literal validation only reports errors for invalid candidates, whose
            // results we discard.
            builder.context.suppress_diagnostics();
            if let Some(inferred_ty) =
                builder.validate_typed_dict_items(dict, typed_dict, item_types, &mut unpacked_cache)
            {
                narrowed.push((inferred_ty, builder));
            }

            item_types.clear();
        }

        let result = if narrowed.len() > 1 {
            // If there are multiple applicable type contexts, infer the elements without
            // type context as the default inference.
            for item in &dict.items {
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

        result
    }

    /// Infer the type of a literal expression for the provided builtin collection type.
    pub(super) fn infer_collection_literal<'expr, const N: usize>(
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

    /// Infer the type of a comprehension literal expression for the provided builtin collection type.
    pub(super) fn infer_comprehension_specialization<const N: usize>(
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

    /// Infer a collection literal expression against its declared type.
    ///
    /// If the declared type is a union, an inference attempt will be performed against
    /// each element of the declared union type, inferring the union of all successful
    /// inferred types.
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

        // Dictionary unpacking always contributes constraints on the inferred key and value types,
        // even when the unpacked mapping is assignable to the context. Keep it on the general path
        // so gradual types such as `Any` are preserved.
        let has_dict_unpack = collection_class == KnownClass::Dict
            && elts
                .iter()
                .any(|elts| matches!(elts.as_slice(), [None, Some(_)]));

        let constraints = ConstraintSetBuilder::new();
        let mut inference = CollectionInferenceBuilder {
            builder: self,
            collection_class,
            class,
            generic_context,
            tcx,
            elts,
            infer_elt_expression,
            has_dict_unpack,
            constraints: &constraints,
            identity_instance: None,
            specialization_builder: None,
            elt_tcx_constraints: FxHashMap::default(),
            elt_tcx_variance: FxHashMap::default(),
            pre_inferred_elt_tys: None,
        };

        inference.infer_element_context();
        if let Some(class_type) = inference.try_infer_collection_literal_fast() {
            return Type::from(class_type).to_instance_approximation(db, env);
        }

        inference.infer_collection_literal_slow(collection_expr)
    }
}

/// Builder to infer a collection literal.
struct CollectionInferenceBuilder<'db, 'ast, 'expr, 'a, const N: usize> {
    /// The outer type inference builder.
    builder: &'a mut TypeInferenceBuilder<'db, 'ast>,

    /// The builtin collection type being inferred.
    collection_class: KnownClass,

    /// The definition of the collection type.
    class: StaticClassLiteral<'db>,

    /// The generic context of the collection type.
    generic_context: GenericContext<'db>,

    /// The declared type of the collection literal.
    tcx: TypeContext<'db>,

    /// The AST expression nodes that make up the collection literal.
    elts: &'a [[Option<&'expr ast::Expr>; N]],

    /// A callback to retrieve the inferred type of a given element expression.
    infer_elt_expression:
        &'a mut dyn FnMut(&mut TypeInferenceBuilder<'db, 'ast>, ArgExpr<'db, 'expr>) -> Type<'db>,

    /// Whether or not the collection literal contains a dictionary unpacking expression.
    has_dict_unpack: bool,

    /// A cached instance of the collection type with an identity specialization.
    identity_instance: Option<Type<'db>>,

    /// The builder for any constraints constructed during collection inference.
    constraints: &'a ConstraintSetBuilder<'db>,

    /// The specialization builder for the collection being inferred.
    specialization_builder: Option<SpecializationBuilder<'db, 'a>>,

    /// Constraints on the collection's element types imposed by the declared type context.
    elt_tcx_constraints: FxHashMap<BoundTypeVarIdentity<'db>, Type<'db>>,

    /// The variance of the declared constraints on a given element type, relative to the
    /// outer declared type.
    elt_tcx_variance: FxHashMap<BoundTypeVarIdentity<'db>, TypeVarVariance>,

    /// A cache of pre-inferred types for elements of the collection literal expression.
    pre_inferred_elt_tys: Option<Vec<[Option<Type<'db>>; N]>>,
}

impl<'db, 'expr, 'a, const N: usize> CollectionInferenceBuilder<'db, '_, 'expr, 'a, N> {
    fn identity_instance(&mut self) -> Type<'db> {
        let db = self.builder.db();
        let env = self.builder.program_environment();
        *self
            .identity_instance
            .get_or_insert_with(|| Type::instance(db, env, self.class.identity_specialization(db)))
    }

    fn specialization_builder(&mut self) -> &mut SpecializationBuilder<'db, 'a> {
        self.specialization_builder.get_or_insert_with(|| {
            SpecializationBuilder::new(
                self.builder.db(),
                self.builder.program_environment(),
                self.constraints,
                self.generic_context,
            )
        })
    }

    fn infer_element_expression(
        &mut self,
        index: usize,
        elt: &'expr ast::Expr,
        tcx: TypeContext<'db>,
    ) -> Type<'db> {
        (self.infer_elt_expression)(self.builder, (index, elt, tcx))
    }

    fn infer_element_context(&mut self) {
        let db = self.builder.db();
        let env = self.builder.program_environment();
        let generic_context = self.generic_context;
        let collection_class = self.collection_class;
        let inferable = LazyCell::new(|| generic_context.inferable_typevars(db));

        // Remove any union elements of that are unrelated to the collection type.
        //
        // For example, we only want the `list[int]` from `annotation: list[int] | None` if
        // `collection_ty` is `list`.
        let tcx = self.tcx.map(|annotation| {
            let collection_ty = collection_class.to_instance(db, env);
            annotation
                .discard_disjoint_union_elements(db, env, collection_ty, *inferable)
                .or_never()
        });

        // Collect type constraints from the declared element types.
        //
        // We use a forward assignability check (`identity_instance ≤ tcx`) to infer what each
        // typevar maps to in the type context. For example, if the type context is `list[int]` and
        // `collection_instance` is `list[T]`, the check produces `T = int`.
        let mut elt_tcx_constraints: FxHashMap<BoundTypeVarIdentity<'db>, UnionAccumulator<'db>> =
            FxHashMap::default();
        let mut elt_tcx_variance: FxHashMap<BoundTypeVarIdentity<'_>, TypeVarVariance> =
            FxHashMap::default();

        if let Some(tcx) = tcx.expected_type().map(|tcx| tcx.resolve_type_alias(db))
            && matches!(tcx, Type::NominalInstance(_))
            && let Some(specialization) = tcx.known_specialization(db, env, collection_class)
            && specialization.generic_context(db) == generic_context
            && generic_context.variables(db).all(|typevar| {
                !typevar.is_paramspec(db)
                    && typevar.typevar(db).bound_or_constraints(db, env).is_none()
            })
        {
            // For an instance of the collection class itself, the identity specialization
            // maps directly to the contextual specialization. Avoid constructing and solving
            // a general assignability constraint set for this common case.
            for (typevar, inferred_ty) in
                generic_context.variables(db).zip(specialization.types(db))
            {
                let inferred_ty = inferred_ty
                    .filter_union(db, env, |ty| {
                        !ty.as_typevar()
                            .is_some_and(|tv| tv.is_inferable(db, *inferable))
                    })
                    .filter_union(db, env, |ty| !ty.has_unspecialized_type_var(db, env));
                if inferred_ty.has_unspecialized_type_var(db, env) {
                    continue;
                }

                let identity = typevar.identity(db);
                elt_tcx_constraints.insert(identity, UnionAccumulator::new(inferred_ty));
                elt_tcx_variance.insert(identity, typevar.variance(db));
            }
        } else if let Some(tcx) = tcx.expected_type()
            && tcx.class_specialization(db, env).is_some()
        {
            let path_bounds = self
                .identity_instance()
                .assignable_solutions_with_inferable(db, env, tcx, *inferable);
            let preliminary_solver = CandidateSolutions::preliminary_solver(db, env);
            let solutions = path_bounds.solve_with(|variance, path_bound| {
                let identity = path_bound.bound_typevar.identity(db);
                elt_tcx_variance
                    .entry(identity)
                    .and_modify(|current| *current = current.join(variance))
                    .or_insert(variance);
                preliminary_solver(path_bound)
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
                            let inferred_ty = self
                                .specialization_builder()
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

        self.tcx = tcx;
        self.elt_tcx_variance = elt_tcx_variance;
        self.elt_tcx_constraints = elt_tcx_constraints
            .into_iter()
            .map(|(identity, accumulator)| (identity, accumulator.into_type(db, env)))
            .collect();
    }

    fn try_infer_collection_literal_fast(&mut self) -> Option<ClassType<'db>> {
        let db = self.builder.db();
        let env = self.builder.program_environment();
        let tcx = self.tcx;

        // Avoid projecting and solving a constraint set when contextual inference has already
        // provided the complete specialization and every literal element is compatible with it.
        if !self.has_dict_unpack
            && tcx.expected_type().is_some()
            && let Some(specialization) = self
                .generic_context
                .variables(db)
                .map(|typevar| {
                    let identity = typevar.identity(db);
                    // Keep this parallel with the slow path below: a covariant context provides
                    // only an upper bound, which does not determine the specialization for an empty
                    // literal. A contravariant context provides a lower bound, for which inference
                    // selects the narrowest valid solution.
                    if self
                        .elt_tcx_variance
                        .get(&identity)
                        .is_some_and(|variance| variance.is_covariant())
                    {
                        return None;
                    }
                    self.elt_tcx_constraints.get(&identity).copied()
                })
                .collect::<Option<Vec<_>>>()
        {
            // The slow path below adds the contextual specialization as an invariant mapping,
            // then discards every element constraint that is already assignable to its context.
            // Infer the elements once here and retain their types so that a failed fast-path check
            // does not recursively re-infer nested collection literals on the slow path.
            let mut inferred_elts = Vec::with_capacity(self.elts.len());
            let mut compatible = true;

            for elts in self.elts {
                let mut inferred_elt_tys = [None; N];
                for (i, elt, elt_tcx) in itertools::izip!(0.., elts, specialization.iter().copied())
                {
                    let Some(elt) = elt else { continue };
                    let elt_tcx =
                        if elt.is_starred_expr() && self.collection_class != KnownClass::Dict {
                            Type::homogeneous_tuple(db, env, elt_tcx)
                        } else {
                            elt_tcx
                        };
                    let inferred_elt_ty = self.infer_element_expression(
                        i,
                        elt,
                        tcx.with_expected_type(Some(elt_tcx)),
                    );
                    inferred_elt_tys[i] = Some(inferred_elt_ty);

                    if !inferred_elt_ty.is_assignable_to(db, env, elt_tcx) {
                        compatible = false;
                    }
                }
                inferred_elts.push(inferred_elt_tys);
            }

            if compatible {
                let class_type = self.class.apply_specialization(db, |generic_context| {
                    generic_context.specialize_recursive(db, specialization.into_iter().map(Some))
                });
                return Some(class_type);
            }

            self.pre_inferred_elt_tys = Some(inferred_elts);
        }

        None
    }

    fn infer_collection_literal_slow(
        &mut self,
        collection_expr: Option<ast::ExprRef<'_>>,
    ) -> Option<Type<'db>> {
        // For simple collection literals, we cache the solver's result by class, generic
        // context, and sequence of bounds. We cap the number of bounds per key to limit
        // both temporary and retained storage. For example, `[1, 2, 3]` contributes just
        // one bound (`int`).
        const MAX_SHARED_BOUNDS: usize = 8;

        let db = self.builder.db();
        let env = self.builder.program_environment();
        let tcx = self.tcx;
        let generic_context = self.generic_context;
        let elt_tys = generic_context.variables(db);

        // Create a set of constraints to infer a precise type for `T`.
        let mut tuple_size_promotion_constraints = TupleSizePromotionConstraints::default();
        let mut has_element_context = false;

        if !self.elt_tcx_constraints.is_empty() {
            for elt_ty in elt_tys.clone() {
                let elt_ty_identity = elt_ty.identity(db);
                let elt_tcx = self
                    .elt_tcx_constraints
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
                if self
                    .elt_tcx_variance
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
                    self.specialization_builder().add_type_mapping(
                        elt_ty,
                        elt_tcx,
                        TypeVarVariance::Invariant,
                    );
                    has_element_context = true;
                }
            }
        }

        let mut evidence = (tcx.expected_type().is_none()
            && !self.has_dict_unpack
            && !has_element_context
            && accepts_unconstrained_evidence(db, generic_context))
        .then(SmallVec::<[_; 4]>::new);

        if tcx.expected_type().is_none()
            && let Some(collection_expr) = collection_expr
        {
            let has_constraining_uses = self.infer_collection_full_scope(collection_expr).ok()?;

            if has_constraining_uses {
                evidence = None;
            }
        }

        // Keep the element bounds for a retry if the collection doesn't fit its target.
        // In `xs or [None]`, the fresh list can hold both elements of `xs` and `None`
        // even if the resulting list type isn't assignable to the type of `xs`.
        let retry_target = tcx
            .expected_type()
            .filter(|_| has_element_context && tcx.kind() != TypeContextKind::CollectionPeer);
        let mut element_bounds = [const { Vec::new() }; N];

        // Each slot uses the same type variable throughout the collection, even across
        // dictionary unpackings. Look up its identity only when we first use the slot.
        let mut identities = [None; N];

        // Consecutive elements often contribute the same lower bound after literal promotion.
        // Track keys and values separately for dictionaries.
        let mut previous_evidence = [None; N];
        let mut previous_literal = [None; N];
        let mut previous_input = [None; N];
        for (elts_index, elts) in self.elts.iter().enumerate() {
            // An unpacking expression for a dictionary.
            if let &[None, Some(value_expr)] = elts.as_slice() {
                previous_evidence = [None; N];
                previous_literal = [None; N];
                previous_input = [None; N];
                let unpack_ty = self.infer_element_expression(1, value_expr, tcx);

                let Some((unpacked_key_ty, unpacked_value_ty)) =
                    unpack_ty.unpack_keys_and_items(db, env)
                else {
                    if let Some(builder) = self
                        .builder
                        .context
                        .report_lint(&INVALID_ARGUMENT_TYPE, value_expr)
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
                        *identities[0].get_or_insert_with(|| key_ty.identity(db)),
                        unpacked_key_ty.promote(db, env),
                    );
                    tuple_size_promotion_constraints.record_unpromotable_type(
                        db,
                        env,
                        *identities[1].get_or_insert_with(|| value_ty.identity(db)),
                        unpacked_value_ty.promote(db, env),
                    );

                    if retry_target.is_some() {
                        element_bounds[0].push(unpacked_key_ty);
                        element_bounds[1].push(unpacked_value_ty);
                    }

                    self.specialization_builder()
                        .infer(Type::TypeVar(key_ty), unpacked_key_ty)
                        .ok()?;

                    self.specialization_builder()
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
                let elt_ty_identity = *identities[i].get_or_insert_with(|| elt_ty.identity(db));

                // If the element is a starred expression, we want to apply the type context to each element
                // in the unpacked expression (which we will store as a tuple when inferring it). We
                // therefore wrap the type context in an `tuple[T, ...]` specialization.
                let elt_tcx = self
                    .elt_tcx_constraints
                    .get(&elt_ty_identity)
                    .copied()
                    .map(|tcx| {
                        if elt.is_starred_expr() && self.collection_class != KnownClass::Dict {
                            Type::homogeneous_tuple(db, env, tcx)
                        } else {
                            tcx
                        }
                    });

                let inferred_elt_ty = self
                    .pre_inferred_elt_tys
                    .as_ref()
                    .and_then(|inferred_elts| inferred_elts[elts_index][i])
                    .unwrap_or_else(|| {
                        self.infer_element_expression(i, elt, tcx.with_expected_type(elt_tcx))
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

                // For other elements, the same inferred type gives us the same bound
                // if we have neither an element context nor an unpacking.
                let input =
                    (literal_class.is_none() && elt_tcx.is_none() && !elt.is_starred_expr())
                        .then_some(inferred_elt_ty);
                if input.is_some()
                    && previous_input[i] == input
                    && let Some(bound) = previous_evidence[i]
                {
                    tuple_size_promotion_constraints.record_repeated_bound(
                        elt_ty_identity,
                        elt,
                        bound,
                    );
                    continue;
                }
                previous_input[i] = input;

                // Simplify the inference based on a non-covariant declared type.
                let covered_by_context = elt_tcx.is_some_and(|elt_tcx| {
                    !self.elt_tcx_variance[&elt_ty_identity].is_covariant()
                        && inferred_elt_ty.is_assignable_to(db, env, elt_tcx)
                });

                // A covariant context is an upper bound, so promotion must not widen an otherwise
                // compatible element beyond that bound. In particular, promoting an exact float
                // introduces `int`, which is not assignable to an exact-float context.
                let promoted_elt_ty = inferred_elt_ty.promote(db, env);
                let inferred_elt_ty = if let Some(elt_tcx) = elt_tcx
                    && self.elt_tcx_variance[&elt_ty_identity].is_covariant()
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

                // Different types can still agree after promotion.
                let repeated = previous_evidence[i] == Some(inferred_type_for_typevar);
                if repeated {
                    tuple_size_promotion_constraints.record_repeated_bound(
                        elt_ty_identity,
                        elt,
                        inferred_type_for_typevar,
                    );
                } else {
                    tuple_size_promotion_constraints.record_inferred_expression_type(
                        db,
                        env,
                        elt_ty_identity,
                        elt,
                        inferred_type_for_typevar,
                    );
                }

                if !covered_by_context && !repeated {
                    if let Some(bounds) = &mut evidence {
                        bounds.push((elt_ty, inferred_type_for_typevar));
                        if bounds.len() > MAX_SHARED_BOUNDS {
                            for (var, bound) in bounds.drain(..) {
                                self.specialization_builder()
                                    .infer(Type::TypeVar(var), bound)
                                    .ok()?;
                            }
                            evidence = None;
                        }
                    } else {
                        self.specialization_builder()
                            .infer(Type::TypeVar(elt_ty), inferred_type_for_typevar)
                            .ok()?;
                    }
                    previous_evidence[i] = Some(inferred_type_for_typevar);
                }
            }
        }

        let class = self.class;
        let solve = |builder: &mut SpecializationBuilder<'db, '_>| {
            solve_collection(
                db,
                env,
                class,
                builder,
                &tuple_size_promotion_constraints,
                tcx.expected_type().is_none(),
            )
        };
        if let Some(evidence) = evidence {
            if tuple_size_promotion_constraints.all_allowed() {
                let key = CollectionEvidence::new(db, class, generic_context, evidence.as_slice());
                if let Some(result) = solve_collection_evidence(db, key) {
                    return Some(result);
                }
            }
            for (var, bound) in evidence {
                self.specialization_builder()
                    .infer(Type::TypeVar(var), bound)
                    .ok()?;
            }
        }
        let collection_ty = solve(self.specialization_builder())?;

        // If the result collection type is incompatible with the type context, re-solve without
        // type context for more precise diagnostics.
        if let Some(expected) = retry_target
            && !collection_ty.is_assignable_to(db, env, expected)
        {
            let mut builder =
                SpecializationBuilder::new(db, env, self.constraints, generic_context);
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

    fn infer_collection_full_scope(
        &mut self,
        collection_expr: ast::ExprRef<'_>,
    ) -> Result<bool, SpecializationError<'db>> {
        let db = self.builder.db();
        let env = self.builder.program_environment();
        let mut has_constraining_uses = false;
        if let InferenceRegion::Expression(current_expr, _) = self.builder.region
            && current_expr.node_ref(db).index() == *collection_expr.node_index()
            && let Some(assignment) = current_expr.assigned_to(db)
            && let Ok(collection_def) =
                DefinitionNodeKey::from_assignment(assignment.node(self.builder.module()))
                    .exactly_one()
            && let Some(collection_def) = self.builder.index.try_definition(db, collection_def)
        {
            // For unannotated collection literals, collect any constraints created by later uses
            // of this definition in the scope.
            for (statement, use_expression) in self
                .builder
                .index
                .constraining_collection_uses(collection_def)
            {
                has_constraining_uses = true;
                let statement_use_types = infer_statement_types(db, statement);

                if let Some(divergent) = statement_use_types
                    .expression_type(use_expression)
                    .as_divergent()
                {
                    // Infer `collection[Divergent]` for the initial cycle result.
                    let divergent_instance =
                        self.class.apply_specialization(db, |generic_context| {
                            generic_context.repeat_specialization(db, Type::Divergent(divergent))
                        });

                    let identity_instance = self.identity_instance();
                    self.specialization_builder().infer(
                        identity_instance,
                        Type::instance(db, env, divergent_instance),
                    )?;
                } else if let Some(constraints) =
                    statement_use_types.collection_use_constraints(collection_def)
                {
                    for constraint in constraints {
                        if constraint.has_unspecialized_type_var(db, env) {
                            continue;
                        }

                        let identity_instance = self.identity_instance();
                        self.specialization_builder()
                            .infer(identity_instance, *constraint)?;
                    }
                }
            }
        }

        Ok(has_constraining_uses)
    }
}

/// Can every element be inferred before checking its type variable? For an ordinary
/// unconstrained variable, collecting a lower bound cannot reject an element.
/// In particular, custom stubs may put a bound on a collection parameter.
#[salsa::tracked(returns(copy), cycle_result=|_,_,_| false, heap_size=ruff_memory_usage::heap_size)]
fn accepts_unconstrained_evidence<'db>(db: &'db dyn Db, context: GenericContext<'db>) -> bool {
    let env = &ProgramEnvironment::from_program(context.program(db));
    context.variables(db).all(|var| {
        !var.is_paramspec(db)
            && !var.is_typevartuple(db)
            && var.typevar(db).bound_or_constraints(db, env).is_none()
    })
}

/// A location-independent request to specialize a collection. Without an expected
/// type, mutation constraints or blocked tuple promotion, only the ordered element
/// bounds remain. Inferring every expression in the caller keeps diagnostics local.
#[salsa::interned(debug, heap_size=ruff_memory_usage::heap_size)]
struct CollectionEvidence<'db> {
    #[returns(copy)]
    class: crate::types::class::StaticClassLiteral<'db>,
    #[returns(copy)]
    context: GenericContext<'db>,
    #[returns(deref)]
    bounds: Box<[(BoundTypeVarInstance<'db>, Type<'db>)]>,
}

#[salsa::tracked(returns(copy), cycle_result=|_,_,_| None, heap_size=ruff_memory_usage::heap_size)]
fn solve_collection_evidence<'db>(
    db: &'db dyn Db,
    key: CollectionEvidence<'db>,
) -> Option<Type<'db>> {
    let context = key.context(db);
    let env = &ProgramEnvironment::from_program(context.program(db));
    let constraints = ConstraintSetBuilder::new();
    let mut builder = SpecializationBuilder::new(db, env, &constraints, context);
    for &(var, bound) in key.bounds(db) {
        builder.infer(Type::TypeVar(var), bound).ok()?;
    }
    solve_collection(
        db,
        env,
        key.class(db),
        &mut builder,
        &TupleSizePromotionConstraints::default(),
        true,
    )
}

fn solve_collection<'db>(
    db: &'db dyn Db,
    env: &ProgramEnvironment<'db>,
    class: crate::types::class::StaticClassLiteral<'db>,
    builder: &mut SpecializationBuilder<'db, '_>,
    tuple_size_promotion_constraints: &TupleSizePromotionConstraints<'db>,
    uncontextualized: bool,
) -> Option<Type<'db>> {
    let class_type = class.apply_specialization(db, |_| {
        builder.build_merged_with(|current_typevar, bounds| {
            let lower = bounds?.inference_lower()?;

            let lower = lower.promote_collection_element_type(
                db,
                env,
                tuple_size_promotion_constraints.allow(current_typevar.identity(db)),
                uncontextualized,
            );

            Some(lower)
        })
    });

    Type::from(class_type).to_instance_approximation(db, env)
}
