use std::cell::LazyCell;

use itertools::Itertools;
use ruff_python_ast::{self as ast, HasNodeIndex, NodeIndex};
use rustc_hash::FxHashMap;
use smallvec::SmallVec;
use ty_python_core::definition::DefinitionNodeKey;
use ty_python_core::scope::ScopeId;

use super::{ArgExpr, TypeInferenceBuilder, typed_dict};
use crate::Db;
use crate::types::constraints::{
    CandidateSolutions, CandidateTypeVarSolution, ConstraintSet, ConstraintSetBuilder,
    ConstructionBudget, IteratorConstraintsExtension, ReportDiagnostics,
};
use crate::types::diagnostic::INVALID_ARGUMENT_TYPE;
use crate::types::generics::{GenericContext, SpecializationBuilder, SpecializationError};
use crate::types::infer::{InferenceRegion, TypeContextKind, infer_statement_types};
use crate::types::tuple::promotion::{
    allows_tuple_size_promotion, repeated_bound_allows_tuple_size_promotion,
};
use crate::types::{
    KnownClass, ProgramEnvironment, StaticClassLiteral, Type, TypeContext, UnionType,
    infer_scope_types,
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

        let constraints = ConstraintSetBuilder::new();
        let mut inference = CollectionInferenceBuilder {
            builder: self,
            collection_class,
            class,
            generic_context,
            tcx,
            elts,
            infer_elt_expression,
            constraints: &constraints,
            identity_instance: None,
            specialization_builder: None,
            element_hints: [None; N],
            context_bounds: None,
        };

        inference.infer_element_context();
        inference.infer(collection_expr)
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

    /// A cached instance of the collection type with an identity specialization.
    identity_instance: Option<Type<'db>>,

    /// The builder for any constraints constructed during collection inference.
    constraints: &'a ConstraintSetBuilder<'db>,

    /// The specialization builder for the collection being inferred.
    specialization_builder: Option<SpecializationBuilder<'db, 'a>>,

    /// Context for inferring element expressions, indexed by collection type parameter.
    element_hints: [Option<Type<'db>>; N],

    /// Bounds imposed on the type parameters by the expected collection type.
    context_bounds: Option<&'db CandidateSolutions<'db>>,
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

        // Remove any union elements that are unrelated to the collection type.
        //
        // For example, we only want the `list[int]` from `annotation: list[int] | None` if
        // `collection_ty` is `list`.
        self.tcx = self.tcx.map(|annotation| {
            let collection_ty = collection_class.to_instance(db, env);
            annotation
                .discard_disjoint_union_elements(db, env, collection_ty, *inferable)
                .or_never()
        });

        self.context_bounds = self.tcx.expected_type().map(|expected| {
            self.identity_instance()
                .assignable_solutions_for_argument_context(db, env, expected, *inferable)
        });
        if let Some(bounds) = self.context_bounds {
            let hints = bounds.solve_for_argument_context(db, env);
            for (hint, typevar) in self
                .element_hints
                .iter_mut()
                .zip(generic_context.variables(db))
            {
                *hint = hints.get(&typevar.identity(db)).copied();
            }
        }
    }

    fn infer_elements(&mut self) -> [ElementEvidence<'db>; N] {
        let db = self.builder.db();
        let env = self.builder.program_environment();
        let tcx = self.tcx;
        let mut elements = self.element_hints.map(|hint| ElementEvidence {
            types: SmallVec::new(),
            allow_tuple_size_promotion: hint.is_none_or(|ty| ty.is_dynamic()),
        });
        let mut previous = [None; N];
        let mut record_element = |index: usize, ty: Type<'db>, expression: Option<&ast::Expr>| {
            let evidence = &mut elements[index];
            let literal_class = match ty {
                Type::LiteralValue(literal)
                    if tcx.expected_type().is_none() && literal.is_promotable() =>
                {
                    literal.kind().known_class()
                }
                _ => None,
            };
            // Without context, promotable literals of the same class contribute the same bound.
            let last = previous[index];
            if literal_class.is_some() && last.is_some_and(|(_, _, class)| class == literal_class) {
                return;
            }

            let promoted = match last {
                Some((input, promoted, _)) if input == ty => promoted,
                _ if evidence.allow_tuple_size_promotion || tcx.expected_type().is_none() => {
                    ty.promote(db, env)
                }
                _ => ty,
            };
            previous[index] = Some((ty, promoted, literal_class));

            if evidence.allow_tuple_size_promotion {
                evidence.allow_tuple_size_promotion =
                    if last.is_some_and(|(_, bound, _)| bound == promoted) {
                        repeated_bound_allows_tuple_size_promotion(expression, promoted)
                    } else {
                        allows_tuple_size_promotion(db, env, expression, promoted)
                    };
            }

            let bound = if tcx.expected_type().is_none() {
                promoted
            } else {
                ty
            };
            if evidence.types.last() != Some(&bound) && !bound.has_unspecialized_type_var(db, env) {
                evidence.types.push(bound);
            }
        };

        for elts in self.elts {
            // An unpacking expression for a dictionary.
            if let &[None, Some(value_expr)] = elts.as_slice() {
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

                record_element(0, unpacked_key_ty, None);
                record_element(1, unpacked_value_ty, None);

                continue;
            }

            // The inferred type of each element acts as an additional constraint on `T`.
            for (i, elt) in elts.iter().enumerate() {
                let Some(elt) = elt else { continue };

                // Starred expressions are stored as tuples; provide a hint for their elements.
                let elt_tcx = self.element_hints[i].map(|ty| {
                    if elt.is_starred_expr() {
                        Type::homogeneous_tuple(db, env, ty)
                    } else {
                        ty
                    }
                });
                let inferred_elt_ty =
                    self.infer_element_expression(i, elt, tcx.with_expected_type(elt_tcx));

                let inferred_type_for_typevar = if elt.is_starred_expr() {
                    inferred_elt_ty
                        .iterate(db, env)
                        .homogeneous_element_type(db, env)
                } else {
                    inferred_elt_ty
                };

                record_element(i, inferred_type_for_typevar, Some(elt));
            }
        }

        elements
    }

    fn infer(&mut self, collection_expr: Option<ast::ExprRef<'_>>) -> Option<Type<'db>> {
        const MAX_SHARED_BOUNDS: usize = 8;

        let db = self.builder.db();
        let env = self.builder.program_environment();
        let has_constraining_uses = if self.tcx.expected_type().is_none()
            && let Some(expr) = collection_expr
        {
            self.infer_collection_full_scope(expr).ok()?
        } else {
            false
        };

        let elements = self.infer_elements();

        // Share the solve across literals with the same bounds, but always infer
        // the expressions above so their types and diagnostics stay local.
        if self.tcx.expected_type().is_none()
            && !has_constraining_uses
            && elements.iter().map(|elt| elt.types.len()).sum::<usize>() <= MAX_SHARED_BOUNDS
        {
            let key =
                CollectionEvidence::new(db, self.class, self.generic_context, elements.as_slice());
            if let Some(ty) = solve_collection_evidence(db, key) {
                return Some(ty);
            }
        }

        let inferred = element_constraints(
            db,
            env,
            self.constraints,
            self.generic_context,
            &elements,
            self.context_bounds,
        );
        if let Some(ty) = self.solve_with_context(inferred, &elements) {
            return Some(ty);
        }

        // Preserve the element types a peer requires the fresh collection to accept.
        // A covariant peer supplies only an upper bound, not another element type.
        if self.tcx.kind() == TypeContextKind::CollectionPeer
            && let Some(paths) = self.context_bounds
        {
            for typevar in self.generic_context.variables(db) {
                for bounds in paths.bounds_for(db, typevar) {
                    if let Some(lower) = bounds.inference_lower() {
                        self.specialization_builder()
                            .infer(Type::TypeVar(typevar), lower)
                            .ok()?;
                    }
                }
            }
        }

        solve_collection(
            db,
            env,
            self.class,
            &elements,
            inferred,
            self.tcx.expected_type().is_none(),
            self.specialization_builder(),
        )
    }

    fn solve_with_context(
        &mut self,
        inferred: ConstraintSet<'db, 'a>,
        elements: &[ElementEvidence<'db>],
    ) -> Option<Type<'db>> {
        let tcx = self.tcx;
        let expected = tcx.expected_type()?;
        let db = self.builder.db();
        let env = self.builder.program_environment();
        let constraints = self.constraints;
        let generic_context = self.generic_context;
        let identity_instance = self.identity_instance();

        let mut builder = SpecializationBuilder::new(db, env, constraints, generic_context);
        builder.record_return_context(identity_instance, expected, tcx.kind());
        builder.record_constraint_set(inferred);

        let inference = builder
            .build_inference_with(ReportDiagnostics::No, |typevar, bounds| {
                let bounds = bounds?;
                let i = generic_context.variable_index(db, typevar.identity(db))?;
                let allow_tuple_size_promotion = elements.get(i)?.allow_tuple_size_promotion;
                let solution = CandidateSolutions::solve_with_preference(
                    db,
                    env,
                    constraints,
                    bounds,
                    tcx.should_prefer_expected_type(),
                );

                if !allow_tuple_size_promotion {
                    return Some(solution);
                }

                Some(solution.map(|ty| {
                    let promoted = ty.promote_tuple_size_in_union(db, env);
                    if promoted != ty && !bounds.accepts_candidate(db, env, constraints, promoted) {
                        ty
                    } else {
                        promoted
                    }
                }))
            })
            .ok()?;

        let specialization = inference.merged_specialization(db);
        let ty = identity_instance.apply_specialization(db, specialization);
        (ty.is_assignable_to(db, env, expected)
            && elements
                .iter()
                .zip(specialization.types(db))
                .all(|(evidence, &target)| {
                    evidence
                        .types
                        .iter()
                        .all(|elt| elt.is_assignable_to(db, env, target))
                }))
        .then_some(ty)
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

/// The element bounds and promotion policy for one collection type parameter.
#[derive(Clone, Debug, Eq, Hash, PartialEq, get_size2::GetSize, salsa::SalsaValue)]
struct ElementEvidence<'db> {
    types: SmallVec<[Type<'db>; 2]>,
    allow_tuple_size_promotion: bool,
}

/// A cache key for specializing a collection with no expected type or mutation
/// constraints. Each type parameter contributes its ordered element bounds and
/// whether tuple size promotion is allowed.
#[salsa::interned(debug, heap_size=ruff_memory_usage::heap_size)]
struct CollectionEvidence<'db> {
    #[returns(copy)]
    class: crate::types::class::StaticClassLiteral<'db>,
    #[returns(copy)]
    context: GenericContext<'db>,
    #[returns(deref)]
    bounds: Box<[ElementEvidence<'db>]>,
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
    let elements = key.bounds(db);
    let inferred = element_constraints(db, env, &constraints, context, elements, None);
    solve_collection(
        db,
        env,
        key.class(db),
        elements,
        inferred,
        true,
        &mut builder,
    )
}

fn element_constraints<'db, 'c>(
    db: &'db dyn Db,
    env: &ProgramEnvironment<'db>,
    constraints: &'c ConstraintSetBuilder<'db>,
    generic_context: GenericContext<'db>,
    elements: &[ElementEvidence<'db>],
    context_bounds: Option<&'db CandidateSolutions<'db>>,
) -> ConstraintSet<'db, 'c> {
    let inferable = generic_context.inferable_typevars(db);
    // Each element contributes a lower bound, regardless of the variance of the
    // expected collection. Combine the elements first to avoid a constraint per item.
    let budget = ConstructionBudget::default();
    let build = constraints.with_budget(&budget);
    generic_context
        .variables(db)
        .zip(elements.iter().map(|evidence| &evidence.types))
        .filter(|(_, elements)| !elements.is_empty())
        .when_all(db, build, |(typevar, elements)| {
            // Promote before unioning so distinct literal tuples can collapse and an
            // annotated literal doesn't mask a promotable occurrence of the same value.
            let ty = if let Some(paths) = context_bounds {
                // Until we select a path, promotion must respect every path's upper bounds.
                let uppers = paths
                    .bounds_for(db, typevar)
                    .flat_map(CandidateTypeVarSolution::upper_bounds);
                let promoted = elements.iter().map(|elt| {
                    elt.promote_collection_element_type(db, env, Some(uppers.clone()), false, false)
                });
                UnionType::from_elements(db, env, promoted)
            } else {
                UnionType::from_elements(db, env, elements.iter().copied())
            };
            ty.when_constraint_set_assignable_to(db, env, Type::TypeVar(typevar), build, inferable)
        })
}

fn solve_collection<'db, 'c>(
    db: &'db dyn Db,
    env: &ProgramEnvironment<'db>,
    class: StaticClassLiteral<'db>,
    elements: &[ElementEvidence<'db>],
    inferred: ConstraintSet<'db, 'c>,
    uncontextualized: bool,
    builder: &mut SpecializationBuilder<'db, 'c>,
) -> Option<Type<'db>> {
    builder.add_constraint_set(inferred).ok()?;

    // Later writes contribute element types but do not narrow the initial elements.
    let specialized = class.apply_specialization(db, |context| {
        builder.build_merged_with(|typevar, bounds| {
            let i = context.variable_index(db, typevar.identity(db))?;
            Some(
                bounds?.inference_lower()?.promote_collection_element_type(
                    db,
                    env,
                    None::<std::iter::Empty<_>>,
                    elements
                        .get(i)
                        .is_some_and(|elt| elt.allow_tuple_size_promotion),
                    uncontextualized,
                ),
            )
        })
    });
    Some(Type::instance(db, env, specialized))
}
