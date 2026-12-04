use ruff_diagnostics::Applicability;
use ruff_python_ast::{self as ast, PythonVersion};
use ruff_text_size::Ranged;
use ty_python_core::definition::{Definition, DefinitionKind};

use super::TypeInferenceBuilder;
use super::typevar::BoundOrConstraintsNodes;
use crate::lint::LintMetadata;
use crate::reachability::is_reachable;
use crate::types::context::InferContext;
use crate::types::diagnostic::{
    INVALID_LEGACY_TYPE_VARIABLE, INVALID_PARAMSPEC, INVALID_TYPE_VARIABLE_BOUND,
    INVALID_TYPE_VARIABLE_CONSTRAINTS, MISMATCHED_PARAMSPEC_NAME, MISMATCHED_TYPEVAR_NAME,
    MISMATCHED_TYPEVARTUPLE_NAME, report_mismatched_type_name,
};
use crate::types::typevar::{
    TypeVarBoundOrConstraintsEvaluation, TypeVarConstraints, TypeVarDefaultEvaluation,
    TypeVarIdentity, TypeVarInstance,
};
use crate::types::{
    KnownClass, KnownInstanceType, Truthiness, Type, TypeContext, TypeVarBoundOrConstraints,
    TypeVarKind, TypeVarVariance, TypingModule,
};

#[derive(Clone, Copy)]
pub(super) enum LegacyTypeVarKind {
    /// `T = TypeVar("T")`
    TypeVar,
    /// `P = ParamSpec("P")`
    ParamSpec,
    /// `Ts = TypeVarTuple("Ts")`
    TypeVarTuple,
}

/// A legacy type variable constructor and its defining module.
#[derive(Clone, Copy)]
pub(super) struct LegacyTypeVarConstructor {
    pub(super) kind: LegacyTypeVarKind,
    module: TypingModule,
}

impl LegacyTypeVarConstructor {
    pub(super) fn from_known_class(class: KnownClass) -> Option<Self> {
        let (kind, module) = match class {
            KnownClass::TypeVar => (LegacyTypeVarKind::TypeVar, TypingModule::Typing),
            KnownClass::ExtensionsTypeVar => {
                (LegacyTypeVarKind::TypeVar, TypingModule::TypingExtensions)
            }
            KnownClass::ParamSpec => (LegacyTypeVarKind::ParamSpec, TypingModule::Typing),
            KnownClass::ExtensionsParamSpec => {
                (LegacyTypeVarKind::ParamSpec, TypingModule::TypingExtensions)
            }
            KnownClass::TypeVarTuple => (LegacyTypeVarKind::TypeVarTuple, TypingModule::Typing),
            KnownClass::ExtensionsTypeVarTuple => (
                LegacyTypeVarKind::TypeVarTuple,
                TypingModule::TypingExtensions,
            ),
            _ => return None,
        };
        Some(Self { kind, module })
    }
}

impl LegacyTypeVarKind {
    fn name(self) -> &'static str {
        match self {
            Self::TypeVar => "TypeVar",
            Self::ParamSpec => "ParamSpec",
            Self::TypeVarTuple => "TypeVarTuple",
        }
    }

    fn keyword_added_in(self, keyword: &str) -> Option<PythonVersion> {
        match (self, keyword) {
            (_, "default") => Some(PythonVersion::PY313),
            (Self::TypeVarTuple, "bound" | "covariant" | "contravariant" | "infer_variance") => {
                Some(PythonVersion::PY315)
            }
            (_, "infer_variance") => Some(PythonVersion::PY312),
            _ => None,
        }
    }

    fn invalid_lint(self) -> &'static LintMetadata {
        match self {
            Self::ParamSpec => &INVALID_PARAMSPEC,
            Self::TypeVar | Self::TypeVarTuple => &INVALID_LEGACY_TYPE_VARIABLE,
        }
    }

    pub(super) fn report_invalid_assignment(
        self,
        context: &InferContext<'_, '_>,
        node: impl Ranged,
    ) {
        if let Some(builder) = context.report_lint(self.invalid_lint(), node) {
            builder.into_diagnostic(format_args!(
                "A `{}` definition must be a simple variable assignment",
                self.name()
            ));
        }
    }

    // Even for typing_extensions, recover with an ordinary instance of the typing class.
    fn fallback<'db>(self, context: &InferContext<'db, '_>) -> Type<'db> {
        let class = match self {
            Self::TypeVar => KnownClass::TypeVar,
            Self::ParamSpec => KnownClass::ParamSpec,
            Self::TypeVarTuple => KnownClass::TypeVarTuple,
        };
        class.to_instance(context.db(), context.program_environment())
    }

    fn error<'db>(
        self,
        context: &InferContext<'db, '_>,
        message: impl std::fmt::Display,
        node: impl Ranged,
    ) -> Type<'db> {
        if let Some(builder) = context.report_lint(self.invalid_lint(), node) {
            builder.into_diagnostic(message);
        }
        self.fallback(context)
    }
}

impl<'db, 'ast> TypeInferenceBuilder<'db, 'ast> {
    pub(super) fn infer_legacy_typevar(
        &mut self,
        target: &ast::Expr,
        call_expr: &ast::ExprCall,
        definition: Definition<'db>,
        constructor: LegacyTypeVarConstructor,
    ) -> Type<'db> {
        let env = self.program_environment();
        let db = self.db();
        let arguments = &call_expr.arguments;
        let LegacyTypeVarConstructor { kind, module } = constructor;
        let assume_all_features = self.in_stub() || module == TypingModule::TypingExtensions;
        let name = kind.name();
        let is_typevar = matches!(kind, LegacyTypeVarKind::TypeVar);

        let mut has_bound = false;
        let mut default = None;
        let mut covariant = false;
        let mut contravariant = false;
        let mut infer_variance = false;
        let mut name_argument = None;

        if !is_typevar && arguments.args.len() > 1 {
            return kind.error(
                &self.context,
                format_args!("`{name}` can only have one positional argument"),
                call_expr,
            );
        }

        if let Some(starred) = arguments.args.iter().find(|arg| arg.is_starred_expr()) {
            return kind.error(
                &self.context,
                format_args!("Starred arguments are not supported in `{name}` creation"),
                starred,
            );
        }

        for kwarg in &arguments.keywords {
            let Some(identifier) = kwarg.arg.as_ref() else {
                return kind.error(
                    &self.context,
                    format_args!("Starred arguments are not supported in `{name}` creation"),
                    kwarg,
                );
            };
            let keyword = identifier.id().as_str();
            if !assume_all_features
                && let Some(version) = kind.keyword_added_in(keyword)
                && env.python_version(db) < version
            {
                let fallback = kind.error(
                    &self.context,
                    format_args!(
                        "The `{keyword}` parameter of `typing.{name}` was added in Python {version}"
                    ),
                    kwarg,
                );
                // For variance and defaults, the call will fail at runtime, but the user's
                // intent is plain, so we may as well respect it and continue inference.
                // We don't support `TypeVarTuple` bounds even on newer targets, so in that
                // case we return here to report only the version error.
                if keyword == "bound" {
                    return fallback;
                }
            }

            let variance_flag = match keyword {
                "covariant" => &mut covariant,
                "contravariant" => &mut contravariant,
                "infer_variance" => &mut infer_variance,
                "name" => {
                    // A duplicate keyword argument is a syntax error, so we don't have to
                    // check `name_argument.is_some()` here.
                    if !arguments.args.is_empty() {
                        let message = match kind {
                            LegacyTypeVarKind::TypeVar => {
                                "The `name` parameter of `TypeVar` can only be provided once."
                            }
                            LegacyTypeVarKind::ParamSpec => {
                                "The `name` parameter of `ParamSpec` can only be provided once"
                            }
                            LegacyTypeVarKind::TypeVarTuple => {
                                "The `name` parameter of `TypeVarTuple` can only be provided once"
                            }
                        };
                        return kind.error(&self.context, message, kwarg);
                    }
                    let ty = self.infer_expression(&kwarg.value, TypeContext::default());
                    name_argument = Some((&kwarg.value, ty));
                    continue;
                }
                "bound" => {
                    if !is_typevar {
                        return kind.error(
                            &self.context,
                            format_args!("The `bound` argument for `{name}` is not supported"),
                            call_expr,
                        );
                    }
                    has_bound = true;
                    continue;
                }
                "default" => {
                    default = Some(TypeVarDefaultEvaluation::Lazy);
                    continue;
                }
                _ => {
                    // Keep inferring the type variable to avoid cascading errors.
                    kind.error(
                        &self.context,
                        format_args!("Unknown keyword argument `{keyword}` in `{name}` creation"),
                        kwarg,
                    );
                    self.infer_expression(&kwarg.value, TypeContext::default());
                    continue;
                }
            };

            match self
                .infer_expression(&kwarg.value, TypeContext::default())
                .bool(db, env)
            {
                Truthiness::AlwaysTrue => *variance_flag = true,
                Truthiness::AlwaysFalse => {}
                Truthiness::Uninhabited => return Type::Never,
                Truthiness::Ambiguous => {
                    return kind.error(
                        &self.context,
                        format_args!("The `{keyword}` parameter of `{name}` cannot have an ambiguous truthiness"),
                        &kwarg.value,
                    );
                }
            }
        }

        let variance = match (covariant, contravariant, infer_variance) {
            (true, true, _) => {
                return kind.error(
                    &self.context,
                    format_args!("A `{name}` cannot be both covariant and contravariant"),
                    call_expr,
                );
            }
            (true, false, true) | (false, true, true) => {
                return kind.error(
                    &self.context,
                    format_args!("A `{name}` cannot specify variance when `infer_variance=True`"),
                    call_expr,
                );
            }
            (true, false, false) => Some(TypeVarVariance::Covariant),
            (false, true, false) => Some(TypeVarVariance::Contravariant),
            (false, false, false) => Some(TypeVarVariance::Invariant),
            (false, false, true) => None,
        };

        let Some((name_arg, name_param_ty)) = name_argument.or_else(|| {
            arguments
                .find_positional(0)
                .map(|arg| (arg, self.infer_expression(arg, TypeContext::default())))
        }) else {
            return kind.error(
                &self.context,
                format_args!("The `name` parameter of `{name}` is required."),
                call_expr,
            );
        };

        let name_param = name_param_ty
            .resolve_string_literal(db)
            .map(|name| name.value(db));
        if name_param.is_none()
            && !name_param_ty.is_assignable_to(db, env, KnownClass::Str.to_instance(db, env))
        {
            return kind.error(
                &self.context,
                format_args!("The first argument to `{name}` must be a string"),
                call_expr,
            );
        }

        let ast::Expr::Name(target_name) = target else {
            kind.report_invalid_assignment(&self.context, target);
            return kind.fallback(&self.context);
        };

        let (typevar_kind, mismatch_lint) = match kind {
            LegacyTypeVarKind::TypeVar => (TypeVarKind::LegacyTypeVar, &MISMATCHED_TYPEVAR_NAME),
            LegacyTypeVarKind::ParamSpec => {
                (TypeVarKind::LegacyParamSpec, &MISMATCHED_PARAMSPEC_NAME)
            }
            LegacyTypeVarKind::TypeVarTuple => (
                TypeVarKind::LegacyTypeVarTuple,
                &MISMATCHED_TYPEVARTUPLE_NAME,
            ),
        };
        if name_param != Some(target_name.id.as_str()) {
            report_mismatched_type_name(
                &self.context,
                mismatch_lint,
                name_arg,
                name,
                &target_name.id,
                name_param.ok_or(name_param_ty),
                Some(Applicability::Safe),
            );
        }

        // Defer inference of bounds, constraints, and defaults to avoid cycles.
        let bound_or_constraints = if is_typevar {
            self.check_typevar_redefinition(target_name, definition);
            let constraints = arguments.args.get(1..).unwrap_or_default();

            match (has_bound, constraints) {
                (false, []) => None,
                (true, []) => Some(TypeVarBoundOrConstraintsEvaluation::LazyUpperBound),
                (true, _) => {
                    return kind.error(
                        &self.context,
                        "A `TypeVar` cannot have both a bound and constraints",
                        call_expr,
                    );
                }
                (false, [constraint]) => {
                    if let Some(builder) = self
                        .context
                        .report_lint(&INVALID_TYPE_VARIABLE_CONSTRAINTS, constraint)
                    {
                        builder.into_diagnostic("A `TypeVar` cannot have exactly one constraint");
                    }
                    return kind.fallback(&self.context);
                }
                (false, _) => Some(TypeVarBoundOrConstraintsEvaluation::LazyConstraints),
            }
        } else {
            None
        };

        if bound_or_constraints.is_some() || default.is_some() {
            self.deferred.insert(definition);
        }

        let identity = TypeVarIdentity::new(db, &target_name.id, Some(definition), typevar_kind);
        Type::KnownInstance(KnownInstanceType::TypeVar(TypeVarInstance::new(
            db,
            identity,
            bound_or_constraints,
            variance,
            default,
        )))
    }

    pub(super) fn infer_legacy_typevar_deferred(
        &mut self,
        target: &ast::Expr,
        arguments: &'ast ast::Arguments,
        kind: LegacyTypeVarKind,
    ) {
        let db = self.db();
        let env = self.program_environment();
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

        let Some(default) = arguments.find_keyword("default") else {
            return;
        };
        match kind {
            LegacyTypeVarKind::TypeVarTuple => {
                self.infer_typevartuple_default(&default.value, None);
            }
            LegacyTypeVarKind::ParamSpec => {
                // The outer-scope check in `infer_paramspec_default` only applies to PEP 695
                // type parameter scopes. Legacy defaults are checked by `check_legacy_typevar_defaults`
                // (for functions) and `report_invalid_typevar_default_reference` (for classes).
                self.infer_paramspec_default(&default.value, None);
            }
            LegacyTypeVarKind::TypeVar => {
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

    fn check_typevar_redefinition(&self, target: &ast::ExprName, definition: Definition<'db>) {
        let db = self.db();
        let previous_definition_in = |scope, place, before| {
            let use_def = self.index.use_def_map(db, scope);
            use_def
                .reachable_bindings(place)
                .map(|binding| {
                    (
                        binding.binding_order,
                        binding.binding,
                        binding.reachability_constraint,
                    )
                })
                .chain(use_def.reachable_declarations(place).map(|declaration| {
                    (
                        declaration.declaration_order,
                        declaration.declaration,
                        declaration.reachability_constraint,
                    )
                }))
                .filter(|(order, _, _)| *order < before)
                .filter(|(_, _, reachability)| is_reachable(db, use_def, *reachability))
                .filter_map(|(order, definition, _)| {
                    definition
                        .definition()
                        .map(|definition| (order, definition))
                })
                .filter(|(_, definition)| definition.kind(db).is_user_visible())
                .max_by_key(|(order, _)| *order)
                .map(|(_, definition)| definition)
        };

        let scope = definition.file_scope(db);
        let place = definition.place(db);
        let use_def = self.index.use_def_map(db, scope);
        let definition_order = use_def.reachable_bindings(place).find_map(|binding| {
            (binding.binding.definition() == Some(definition)).then_some(binding.binding_order)
        });
        debug_assert!(definition_order.is_some());

        let previous_definition = definition_order
            .and_then(|before| previous_definition_in(scope, place, before))
            .or_else(|| {
                self.forwarded_assignment_owner(scope, place.expect_symbol())
                    .and_then(|(owner_scope, owner_place)| {
                        let owner_use_def = self.index.use_def_map(db, owner_scope);
                        let before = owner_use_def
                            .reachable_bindings(owner_place.into())
                            .find_map(|binding| {
                                let definition = binding.binding.definition()?;
                                let DefinitionKind::NestedBindings(nested) = definition.kind(db)
                                else {
                                    return None;
                                };
                                nested
                                    .nested_declarations
                                    .iter()
                                    .any(|declaration| declaration.file_scope_id == scope)
                                    .then_some(binding.binding_order)
                            })?;
                        previous_definition_in(owner_scope, owner_place.into(), before)
                    })
            });
        if let Some(previous_definition) = previous_definition
            && let Some(builder) = self
                .context
                .report_lint(&INVALID_LEGACY_TYPE_VARIABLE, target)
        {
            let mut diagnostic = builder.into_diagnostic(format_args!(
                "Cannot redefine `{}` as a type variable",
                target.id
            ));
            diagnostic.annotate(
                self.context
                    .secondary(previous_definition.focus_range(db, self.module()))
                    .message("Previously defined here"),
            );
        }
    }
}
