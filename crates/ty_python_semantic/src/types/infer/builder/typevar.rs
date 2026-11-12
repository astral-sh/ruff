use crate::types::{
    BindingContext, KnownClass, KnownInstanceType, LintDiagnosticGuard, Type,
    TypeVarBoundOrConstraints, TypeVarKind,
    diagnostic::{
        INVALID_LEGACY_TYPE_VARIABLE, INVALID_PARAMSPEC, INVALID_TYPE_VARIABLE_BOUND,
        INVALID_TYPE_VARIABLE_CONSTRAINTS, INVALID_TYPE_VARIABLE_DEFAULT,
    },
    infer::{
        InferenceFlags, TypeExpressionFlags, TypeInferenceBuilder,
        builder::{DeclaredAndInferredType, DeferredExpressionState},
    },
    typevar::{
        TypeVarBoundOrConstraintsEvaluation, TypeVarConstraints, TypeVarDefaultEvaluation,
        TypeVarIdentity, TypeVarInstance,
    },
    visitor::find_over_type,
};
use ruff_db::{
    diagnostic::{Annotation, Span},
    parsed::parsed_module,
};
use ruff_python_ast as ast;
use ruff_text_size::{Ranged, TextRange};
use ty_python_core::{definition::Definition, scope::NodeWithScopeKind};

impl<'db, 'ast> TypeInferenceBuilder<'db, 'ast> {
    pub(super) fn infer_typevar_definition(
        &mut self,
        node: &ast::TypeParamTypeVar,
        definition: Definition<'db>,
    ) {
        let ast::TypeParamTypeVar {
            range: _,
            node_index: _,
            name,
            bound,
            default,
        } = node;

        let db = self.db();

        let bound_or_constraint = match bound.as_deref() {
            Some(expr @ ast::Expr::Tuple(ast::ExprTuple { elts, .. })) => {
                if elts.len() < 2 {
                    if let Some(builder) = self
                        .context
                        .report_lint(&INVALID_TYPE_VARIABLE_CONSTRAINTS, expr)
                    {
                        builder.into_diagnostic("TypeVar must have at least two constrained types");
                    }
                    None
                } else {
                    Some(TypeVarBoundOrConstraintsEvaluation::LazyConstraints)
                }
            }
            Some(_) => Some(TypeVarBoundOrConstraintsEvaluation::LazyUpperBound),
            None => None,
        };
        if bound_or_constraint.is_some() || default.is_some() {
            self.deferred.insert(definition);
        }
        let identity =
            TypeVarIdentity::new(db, &name.id, Some(definition), TypeVarKind::Pep695TypeVar);
        let ty = Type::KnownInstance(KnownInstanceType::TypeVar(TypeVarInstance::new(
            db,
            identity,
            bound_or_constraint,
            None, // explicit_variance
            default.as_deref().map(|_| TypeVarDefaultEvaluation::Lazy),
        )));
        self.add_declaration_with_binding(
            node.into(),
            definition,
            &DeclaredAndInferredType::are_the_same_type(ty),
        );
    }

    pub(super) fn infer_typevar_deferred(&mut self, node: &'ast ast::TypeParamTypeVar) {
        let env = self.program_environment();
        let ast::TypeParamTypeVar {
            range: _,
            node_index: _,
            name,
            bound,
            default,
        } = node;

        let db = self.db();

        let previous_deferred_state =
            self.replace_deferred_state(DeferredExpressionState::Deferred);
        let bound_node = bound.as_deref();
        let bound_or_constraints = match bound_node {
            Some(expr @ ast::Expr::Tuple(ast::ExprTuple { elts, .. })) => {
                // Here, we interpret `bound` as a heterogeneous tuple and convert it to `TypeVarConstraints`
                // in `TypeVarInstance::lazy_constraints`.
                let constraint_tys: Box<[Type<'_>]> = elts
                    .iter()
                    .map(|expr| {
                        let constraint = self.infer_type_expression(expr);
                        if constraint.has_typevar_or_typevar_instance(db, env)
                            && let Some(builder) = self
                                .context
                                .report_lint(&INVALID_TYPE_VARIABLE_CONSTRAINTS, expr)
                        {
                            builder.into_diagnostic("TypeVar constraint cannot be generic");
                        }
                        constraint
                    })
                    .collect();

                let tuple_ty = Type::heterogeneous_tuple(db, env, constraint_tys.clone());
                self.store_expression_type(expr, tuple_ty);
                // Mirror the `< 2` guard from `infer_typevar_definition` to avoid
                // a cascading `invalid-type-variable-default` diagnostic for tuples
                // that have already been flagged as invalid constraints.
                if elts.len() < 2 {
                    None
                } else {
                    Some(TypeVarBoundOrConstraints::Constraints(
                        TypeVarConstraints::new(db, constraint_tys),
                    ))
                }
            }
            Some(expr) => {
                let bound_ty = self.infer_type_expression(expr);
                if bound_ty.has_typevar_or_typevar_instance(db, env)
                    && let Some(builder) =
                        self.context.report_lint(&INVALID_TYPE_VARIABLE_BOUND, expr)
                {
                    builder.into_diagnostic("TypeVar upper bound cannot be generic");
                }

                Some(TypeVarBoundOrConstraints::UpperBound(bound_ty))
            }
            None => None,
        };
        if let Some(default_expr) = default.as_deref() {
            let default_ty = self.infer_type_expression(default_expr);
            if !self.check_default_for_outer_scope_typevars(default_ty, default_expr, &name.id) {
                let bound_node = bound_node.and_then(|node| match node {
                    ast::Expr::Tuple(tuple) => {
                        let [first, .., last] = tuple.elts.as_slice() else {
                            return None;
                        };
                        Some(BoundOrConstraintsNodes::Constraints(TextRange::new(
                            first.start(),
                            last.end(),
                        )))
                    }
                    _ => Some(BoundOrConstraintsNodes::Bound(node)),
                });
                self.validate_typevar_default(
                    Some(&name.id),
                    bound_or_constraints,
                    default_ty,
                    default_expr,
                    bound_node,
                );
            }
        }
        self.deferred_state = previous_deferred_state;
    }

    /// Validate that a `TypeVar`'s default is compatible with its bound or constraints.
    pub(super) fn validate_typevar_default(
        &mut self,
        name: Option<&str>,
        bound_or_constraints: Option<TypeVarBoundOrConstraints<'db>>,
        default_ty: Type<'db>,
        default_node: &ast::Expr,
        bound_or_constraints_nodes: Option<BoundOrConstraintsNodes<'ast>>,
    ) {
        let env = self.program_environment();
        let Some(bound_or_constraints) = bound_or_constraints else {
            return;
        };

        let db = self.db();

        // Normalize both typevar representations into a `TypeVarInstance` so they
        // follow the same compatibility rules:
        // - `Type::KnownInstance(TypeVar(..))` for legacy `typing.TypeVar(...)` values
        // - `Type::TypeVar(..)` for bound in-scope type parameters (for example, PEP 695)
        let default_typevar = match default_ty {
            Type::KnownInstance(KnownInstanceType::TypeVar(typevar)) => Some(typevar),
            Type::TypeVar(bound_typevar) => Some(bound_typevar.typevar(db)),
            _ => None,
        };

        let not_assignable_message =
            "TypeVar default is not assignable to the TypeVar's upper bound";

        let not_assignable_to_upper_bound = || {
            self.context
                .report_lint(&INVALID_TYPE_VARIABLE_DEFAULT, default_node)
                .map(|builder| {
                    let mut diagnostic = builder.into_diagnostic(not_assignable_message);
                    if let Some(BoundOrConstraintsNodes::Bound(bound)) = bound_or_constraints_nodes
                    {
                        let secondary = self.context.secondary(bound);
                        let secondary = if let Some(name) = name {
                            secondary.message(format_args!("Upper bound of `{name}`"))
                        } else {
                            secondary.message("Upper bound of outer TypeVar")
                        };
                        diagnostic.annotate(secondary);
                    }
                    diagnostic
                })
        };

        let inconsistent_with_constraints = || {
            self.context
                .report_lint(&INVALID_TYPE_VARIABLE_DEFAULT, default_node)
                .map(|builder| {
                    let mut diagnostic = builder.into_diagnostic(
                        "TypeVar default is inconsistent \
                                    with the TypeVar's constraints",
                    );
                    if let Some(BoundOrConstraintsNodes::Constraints(range)) =
                        bound_or_constraints_nodes
                    {
                        let secondary = self.context.secondary(range);
                        let secondary = if let Some(name) = name {
                            secondary.message(format_args!("Constraints of `{name}`"))
                        } else {
                            secondary.message("Constraints of outer TypeVar")
                        };
                        diagnostic.annotate(secondary);
                    }
                    diagnostic
                })
        };

        if let Some(default_typevar) = default_typevar {
            let default_name = default_typevar.name(db);

            // Annotate the diagnostic with the definition span of the default TypeVar.
            let annotate_default_definition = |diagnostic: &mut LintDiagnosticGuard<'_, '_>| {
                if let Some(definition) = default_typevar.definition(db) {
                    diagnostic.annotate(
                        Annotation::secondary(Span::from(definition.full_range(
                            db,
                            &parsed_module(db, definition.python_file(db)).load(db),
                        )))
                        .message(format_args!("`{default_name}` defined here")),
                    );
                }
            };

            match bound_or_constraints {
                TypeVarBoundOrConstraints::UpperBound(outer_bound) => {
                    // Default TypeVar's upper bound must be assignable to outer's bound.
                    // If the default has constraints, all constraints must be assignable
                    // to the outer bound.
                    if let Some(default_constraints) = default_typevar.constraints(db, env) {
                        for constraint in default_constraints {
                            if !constraint.is_assignable_to(db, env, outer_bound) {
                                if let Some(mut diagnostic) = not_assignable_to_upper_bound() {
                                    annotate_default_definition(&mut diagnostic);
                                    if let Some(name) = name {
                                        diagnostic.set_primary_annotation_message(format_args!(
                                            "Constraint `{constraint}` of default \
                                            `{default_name}` is not assignable to upper \
                                            bound of `{name}`",
                                            constraint = constraint.display(db, env),
                                        ));
                                        diagnostic.set_concise_message(format_args!(
                                            "Default `{default_name}` of TypeVar `{name}` \
                                            is not assignable to upper bound `{bound}` \
                                            of `{name}` because constraint `{constraint}` \
                                            of `{default_name}` is not assignable to \
                                            `{bound}`",
                                            bound = outer_bound.display(db, env),
                                            constraint = constraint.display(db, env),
                                        ));
                                    } else {
                                        diagnostic.set_primary_annotation_message(format_args!(
                                            "Constraint `{constraint}` of `{default_name}` is \
                                            not assignable to upper bound `{bound}` of \
                                            outer TypeVar",
                                            constraint = constraint.display(db, env),
                                            bound = outer_bound.display(db, env),
                                        ));
                                        diagnostic.set_concise_message(format_args!(
                                            "Default of TypeVar is not assignable its upper \
                                            bound `{bound}` because constraint `{constraint}` \
                                            of `{default_name}` is not assignable to `{bound}`",
                                            bound = outer_bound.display(db, env),
                                            constraint = constraint.display(db, env),
                                        ));
                                    }
                                }
                                break;
                            }
                        }
                    } else {
                        let default_bound = default_typevar
                            .upper_bound(db, env)
                            .unwrap_or_else(Type::object);
                        if !default_bound.is_assignable_to(db, env, outer_bound) {
                            if let Some(mut diagnostic) = not_assignable_to_upper_bound() {
                                annotate_default_definition(&mut diagnostic);
                                if let Some(name) = name {
                                    diagnostic.set_primary_annotation_message(format_args!(
                                        "Upper bound `{default_bound}` of default \
                                            `{default_name}` is not assignable to upper \
                                            bound of `{name}`",
                                        default_bound = default_bound.display(db, env),
                                    ));
                                    diagnostic.set_concise_message(format_args!(
                                        "Default `{default_name}` of TypeVar `{name}` \
                                            is not assignable to upper bound `{bound}` \
                                            of `{name}` because its upper bound \
                                            `{default_bound}` is not assignable to \
                                            `{bound}`",
                                        bound = outer_bound.display(db, env),
                                        default_bound = default_bound.display(db, env),
                                    ));
                                } else {
                                    diagnostic.set_primary_annotation_message(format_args!(
                                        "Upper bound `{default_bound}` of default \
                                            `{default_name}` is not assignable to upper \
                                            bound of outer TypeVar",
                                        default_bound = default_bound.display(db, env),
                                    ));
                                    diagnostic.set_concise_message(format_args!(
                                        "TypeVar default `{default_name}` is not \
                                            assignable to upper bound `{bound}` \
                                            because upper bound of `{default_name}`
                                            (`{default_bound}`) is not assignable
                                            to `{bound}`",
                                        bound = outer_bound.display(db, env),
                                        default_bound = default_bound.display(db, env),
                                    ));
                                }
                            }
                        }
                    }
                }
                TypeVarBoundOrConstraints::Constraints(outer_constraints) => {
                    // TypeVar default with constrained outer.
                    let outer = outer_constraints.elements(db);
                    if let Some(default_constraints) = default_typevar.constraints(db, env) {
                        // Default has constraints: outer constraints must be a superset.
                        for default_constraint in default_constraints {
                            if !outer
                                .iter()
                                .any(|o| default_constraint.is_equivalent_to(db, env, *o))
                            {
                                if let Some(mut diagnostic) = inconsistent_with_constraints() {
                                    annotate_default_definition(&mut diagnostic);
                                    if let Some(name) = name {
                                        diagnostic.set_primary_annotation_message(format_args!(
                                            "Constraint `{constraint}` of default \
                                                `{default_name}` is not one of the constraints \
                                                of `{name}`",
                                            constraint = default_constraint.display(db, env),
                                        ));
                                        diagnostic.set_concise_message(format_args!(
                                            "Default `{default_name}` of TypeVar `{name}` \
                                                is inconsistent with its constraints \
                                                `{name}` because constraint `{constraint}` of \
                                                `{default_name}` is not one of the constraints \
                                                of `{name}`",
                                            constraint = default_constraint.display(db, env),
                                        ));
                                    } else {
                                        diagnostic.set_primary_annotation_message(format_args!(
                                            "Constraint `{constraint}` of outer TypeVar default \
                                                `{default_name}` is not one of the constraints \
                                                of the outer TypeVar",
                                            constraint = default_constraint.display(db, env),
                                        ));
                                        diagnostic.set_concise_message(format_args!(
                                            "Default `{default_name}` of outer TypeVar is \
                                            inconsistent with the constraints of the outer \
                                            TypeVar because constraint `{constraint}` of \
                                            default `{default_name}` is not one of the \
                                            constraints of the outer TypeVar",
                                            constraint = default_constraint.display(db, env),
                                        ));
                                    }
                                }
                                break;
                            }
                        }
                    } else {
                        // A non-constrained default TypeVar (bounded or unbounded) is
                        // incompatible with a constrained outer TypeVar per the typing spec.
                        if let Some(mut diagnostic) = inconsistent_with_constraints() {
                            annotate_default_definition(&mut diagnostic);
                            if let Some(default_bound) = default_typevar.upper_bound(db, env) {
                                diagnostic.set_primary_annotation_message(
                                    "Bounded TypeVar cannot be used as the default \
                                    for a constrained TypeVar",
                                );
                                diagnostic.info(format_args!(
                                    "`{default_name}` has bound `{default_bound}` but is not constrained",
                                    default_bound = default_bound.display(db, env),
                                ));
                            } else {
                                diagnostic.set_primary_annotation_message(
                                    "Unbounded TypeVar cannot be used as the default \
                                    for a constrained TypeVar",
                                );
                                diagnostic.info(format_args!(
                                    "`{default_name}` has no bound or constraints",
                                ));
                            }
                        }
                    }
                }
            }
            return;
        }

        // Concrete default type checks.
        match bound_or_constraints {
            TypeVarBoundOrConstraints::UpperBound(bound) => {
                if !default_ty.is_assignable_to(db, env, bound) {
                    if let Some(mut diagnostic) = not_assignable_to_upper_bound() {
                        if let Some(name) = name {
                            diagnostic.set_primary_annotation_message(format_args!(
                                "Default of `{name}`"
                            ));
                        } else {
                            diagnostic.set_primary_annotation_message("TypeVar default");
                        }
                        diagnostic.set_concise_message(not_assignable_message);
                    }
                }
            }
            TypeVarBoundOrConstraints::Constraints(constraints) => {
                if default_ty != Type::any()
                    && !constraints
                        .elements(db)
                        .iter()
                        .any(|c| default_ty.is_equivalent_to(db, env, *c))
                {
                    if let Some(mut diagnostic) = inconsistent_with_constraints() {
                        if let Some(name) = name {
                            diagnostic.set_primary_annotation_message(format_args!(
                                "`{default}` is not one of the constraints of `{name}`",
                                default = default_ty.display(db, env),
                            ));
                        } else {
                            diagnostic.set_primary_annotation_message(format_args!(
                                "`{default}` is not one of the constraints",
                                default = default_ty.display(db, env),
                            ));
                        }
                    }
                }
            }
        }
    }

    /// Check if a PEP 695 type parameter's default references type variables from an outer scope.
    ///
    /// Returns `true` if such a reference was found and a diagnostic was emitted,
    /// indicating that further default validation should be skipped.
    ///
    /// Note: this only handles PEP 695 type parameters in function and type alias scopes.
    /// Class type parameter scopes are skipped here because out-of-scope references
    /// are validated at the class level via `report_invalid_typevar_default_reference`.
    /// Legacy `TypeVar`s are validated by `check_legacy_typevar_defaults`.
    fn check_default_for_outer_scope_typevars(
        &self,
        default_ty: Type<'db>,
        default_node: &ast::Expr,
        typevar_name: &str,
    ) -> bool {
        let db = self.db();

        // Determine the expected binding context from the current type parameter scope.
        // Only check function and type alias scopes; class scopes are handled separately
        // when processing the class definition.
        let expected_binding_def = match self.scope().node(db) {
            NodeWithScopeKind::FunctionTypeParameters(function) => {
                self.index.expect_single_definition(db, function)
            }
            NodeWithScopeKind::TypeAliasTypeParameters(type_alias) => {
                self.index.expect_single_definition(db, type_alias)
            }
            _ => return false,
        };
        let expected_binding = BindingContext::Definition(expected_binding_def);

        let outer_tv = find_over_type(db, self.program_environment(), default_ty, false, |ty| {
            if let Type::TypeVar(bound_tv) = ty
                && bound_tv.binding_context(db) != expected_binding
            {
                Some(bound_tv)
            } else {
                None
            }
        });

        let Some(outer_tv) = outer_tv else {
            return false;
        };
        let outer_typevar = outer_tv.typevar(db);
        let outer_name = outer_typevar.name(db);
        let Some(builder) = self
            .context
            .report_lint(&INVALID_TYPE_VARIABLE_DEFAULT, default_node)
        else {
            return false;
        };
        let mut diagnostic = builder.into_diagnostic(format_args!(
            "Invalid default for type parameter `{typevar_name}`"
        ));
        diagnostic.set_primary_annotation_message(format_args!(
            "`{outer_name}` is a type parameter bound in an outer scope"
        ));
        diagnostic.set_concise_message(format_args!(
            "Type parameter `{typevar_name}` cannot use \
                outer-scope type parameter `{outer_name}` as its default"
        ));
        if let Some(definition) = outer_typevar.definition(db) {
            diagnostic.annotate(
                Annotation::secondary(Span::from(
                    definition
                        .full_range(db, &parsed_module(db, definition.python_file(db)).load(db)),
                ))
                .message(format_args!("`{outer_name}` defined here")),
            );
        }
        diagnostic.info("See https://typing.python.org/en/latest/spec/generics.html#scoping-rules");

        true
    }

    pub(super) fn infer_paramspec_definition(
        &mut self,
        node: &ast::TypeParamParamSpec,
        definition: Definition<'db>,
    ) {
        let ast::TypeParamParamSpec {
            range: _,
            node_index: _,
            name,
            default,
        } = node;

        let db = self.db();

        if default.is_some() {
            self.deferred.insert(definition);
        }
        let identity =
            TypeVarIdentity::new(db, &name.id, Some(definition), TypeVarKind::Pep695ParamSpec);
        let ty = Type::KnownInstance(KnownInstanceType::TypeVar(TypeVarInstance::new(
            db,
            identity,
            None, // ParamSpec, when declared using PEP 695 syntax, has no bounds or constraints
            None, // explicit_variance
            default.as_deref().map(|_| TypeVarDefaultEvaluation::Lazy),
        )));
        self.add_declaration_with_binding(
            node.into(),
            definition,
            &DeclaredAndInferredType::are_the_same_type(ty),
        );
    }

    pub(super) fn infer_paramspec_deferred(&mut self, node: &ast::TypeParamParamSpec) {
        let ast::TypeParamParamSpec {
            range: _,
            node_index: _,
            name,
            default: Some(default),
        } = node
        else {
            return;
        };
        let previous_deferred_state =
            self.replace_deferred_state(DeferredExpressionState::Deferred);
        self.infer_paramspec_default(default, Some(&name.id));
        self.deferred_state = previous_deferred_state;
    }

    pub(super) fn infer_paramspec_default(
        &mut self,
        default_expr: &ast::Expr,
        paramspec_name: Option<&str>,
    ) {
        let previously_allowed_paramspec = self
            .context
            .inference_flags
            .replace(InferenceFlags::ALLOW_PARAMSPEC_TYPE_EXPR, true);
        self.infer_paramspec_default_impl(default_expr, paramspec_name);
        self.context.inference_flags.set(
            InferenceFlags::ALLOW_PARAMSPEC_TYPE_EXPR,
            previously_allowed_paramspec,
        );
    }

    fn infer_paramspec_default_impl(
        &mut self,
        default_expr: &ast::Expr,
        paramspec_name: Option<&str>,
    ) {
        let db = self.db();

        match default_expr {
            ast::Expr::EllipsisLiteral(ellipsis) => {
                let ty = self.infer_ellipsis_literal_expression(ellipsis);
                self.store_expression_type(default_expr, ty);
                return;
            }
            ast::Expr::List(ast::ExprList { elts, .. }) => {
                let previously_allowed_paramspec = self
                    .context
                    .inference_flags
                    .replace(InferenceFlags::ALLOW_PARAMSPEC_TYPE_EXPR, false);
                let types = elts
                    .iter()
                    .map(|elt| self.infer_type_expression(elt))
                    .collect::<Vec<_>>();
                self.context.inference_flags.set(
                    InferenceFlags::ALLOW_PARAMSPEC_TYPE_EXPR,
                    previously_allowed_paramspec,
                );
                // N.B. We cannot represent a heterogeneous list of types in our type system, so we
                // use a heterogeneous tuple type to represent the list of types instead.
                let ty = Type::heterogeneous_tuple(db, self.program_environment(), types);
                self.store_expression_type(default_expr, ty);
                return;
            }
            ast::Expr::Name(_) => {
                let ty = self.infer_type_expression(default_expr);
                if let Some(name) = paramspec_name
                    && self.check_default_for_outer_scope_typevars(ty, default_expr, name)
                {
                    return;
                }
                let is_paramspec = match ty {
                    Type::TypeVar(typevar) => typevar.is_paramspec(db),
                    Type::KnownInstance(known_instance) => {
                        known_instance.class(db) == KnownClass::ParamSpec
                    }
                    _ => false,
                };
                if is_paramspec {
                    return;
                }
            }
            _ => {}
        }
        if let Some(builder) = self.context.report_lint(&INVALID_PARAMSPEC, default_expr) {
            builder.into_diagnostic(
                "The default value to `ParamSpec` must be either \
                    a list of types, `ParamSpec`, or `...`",
            );
        }
    }

    pub(super) fn infer_typevartuple_definition(
        &mut self,
        node: &ast::TypeParamTypeVarTuple,
        definition: Definition<'db>,
    ) {
        let ast::TypeParamTypeVarTuple {
            range: _,
            node_index: _,
            name,
            default,
        } = node;

        let db = self.db();

        if default.is_some() {
            self.deferred.insert(definition);
        }
        let identity = TypeVarIdentity::new(
            db,
            &name.id,
            Some(definition),
            TypeVarKind::Pep695TypeVarTuple,
        );
        let ty = Type::KnownInstance(KnownInstanceType::TypeVar(TypeVarInstance::new(
            db,
            identity,
            None,
            None, // explicit_variance
            default.as_deref().map(|_| TypeVarDefaultEvaluation::Lazy),
        )));
        self.add_declaration_with_binding(
            node.into(),
            definition,
            &DeclaredAndInferredType::are_the_same_type(ty),
        );
    }

    pub(super) fn infer_typevartuple_deferred(&mut self, node: &ast::TypeParamTypeVarTuple) {
        let ast::TypeParamTypeVarTuple {
            range: _,
            node_index: _,
            name,
            default: Some(default),
        } = node
        else {
            return;
        };
        let previous_deferred_state =
            self.replace_deferred_state(DeferredExpressionState::Deferred);
        self.infer_typevartuple_default(default, Some(&name.id));
        self.deferred_state = previous_deferred_state;
    }

    pub(super) fn infer_typevartuple_default(
        &mut self,
        default_expr: &ast::Expr,
        typevartuple_name: Option<&str>,
    ) {
        let previously_in_valid_unpack_context = self
            .context
            .inference_flags
            .replace(InferenceFlags::IN_VALID_UNPACK_CONTEXT, true);
        let default_ty = self.infer_type_expression(default_expr);
        self.context.inference_flags.set(
            InferenceFlags::IN_VALID_UNPACK_CONTEXT,
            previously_in_valid_unpack_context,
        );

        if let Some(name) = typevartuple_name
            && self.check_default_for_outer_scope_typevars(default_ty, default_expr, name)
        {
            return;
        }

        if !self
            .type_expression_flags(default_expr)
            .contains(TypeExpressionFlags::UNPACK)
            && !matches!(
                default_ty,
                Type::TypeVar(typevar) if typevar.is_typevartuple(self.db())
            )
            && let Some(builder) = self
                .context
                .report_lint(&INVALID_LEGACY_TYPE_VARIABLE, default_expr)
        {
            builder.into_diagnostic(
                "The default value for `TypeVarTuple` must be an unpacked tuple type \
                    or another TypeVarTuple",
            );
        }
    }
}

#[derive(Copy, Clone, Debug)]
pub(super) enum BoundOrConstraintsNodes<'ast> {
    Bound(&'ast ast::Expr),
    Constraints(TextRange),
}
