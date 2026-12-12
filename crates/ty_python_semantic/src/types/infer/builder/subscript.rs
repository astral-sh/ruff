use std::cell::OnceCell;

use itertools::{Either, EitherOrBoth, Itertools};
use ruff_db::diagnostic::{Annotation, Diagnostic, Span};
use ruff_db::parsed::parsed_module;
use ruff_python_ast::helpers::is_dotted_name;
use ruff_python_ast::{self as ast, ArgOrKeyword, ExprContext};
use ruff_text_size::Ranged;
use ty_module_resolver::file_to_module;

use super::TypeInferenceBuilder;
use super::post_inference::type_param_validation::check_no_default_after_typevar_tuple;
use crate::place::{DefinedPlace, Definedness, Place};
use crate::place_load::ConstraintKeys;
use crate::types::call::CallErrorKind;
use crate::types::call::bind::CallableDescription;
use crate::types::constraints::{ConstraintSetBuilder, IteratorConstraintsExtension};
use crate::types::diagnostic::{
    INVALID_ARGUMENT_TYPE, INVALID_ASSIGNMENT, INVALID_TYPE_ARGUMENTS, INVALID_TYPE_FORM,
    INVALID_TYPED_DICT_KEY, NOT_CALLABLE, NOT_SUBSCRIPTABLE, POSSIBLY_MISSING_IMPLICIT_CALL,
    TypedDictDeleteErrorKind, report_cannot_delete_typed_dict_key,
    report_invalid_arguments_to_annotated, report_not_subscriptable, typed_dict_subscript_key_lint,
};
use crate::types::dict::dict_literal_key_value_types;
use crate::types::generics::{GenericContext, bind_typevar};
use crate::types::infer::builder::{ArgExpr, ArgumentsIter, MultiInferenceGuard};
use crate::types::infer::{InferenceFlags, TypeExpressionFlags};
use crate::types::special_form::AliasSpec;
use crate::types::subscript::{LegacyGenericOrigin, SubscriptError, SubscriptErrorKind};
use crate::types::tuple::{Tuple, TupleSpecBuilder, TupleType, VariableSegment};
use crate::types::typed_dict::{
    TypedDictAssignmentKind, TypedDictExtraItems, TypedDictField, TypedDictKeyAssignment,
};
use crate::types::typevar::{BindingContext, TypeVarKind, TypeVarSet};
use crate::types::visitor::any_over_type;
use crate::types::{
    BoundTypeVarInstance, CallArguments, CallDunderError, CallableBinding, ClassType,
    CycleDetector, DisplaySettings, DynamicType, InternedType, KnownClass, KnownInstanceType,
    LintDiagnosticGuard, MemberLookupPolicy, Parameter, Parameters, SpecialFormType,
    StaticClassLiteral, Type, TypeAliasType, TypeContext, TypeMapping, TypeVarBoundOrConstraints,
    UnionType, UnionTypeInstance,
};
use crate::{Db, FxOrderSet, ProgramEnvironment};
use ty_python_core::definition::Definition;
use ty_python_core::scope::FileScopeId;
use ty_python_core::{SemanticIndex, place_table};

/// Given a string literal or a union of string literals, return an iterator over the contained
/// strings, or `None` if the type is neither.
fn string_literal_values<'db>(
    db: &'db dyn Db,
    ty: Type<'db>,
) -> Option<impl Iterator<Item = &'db str> + 'db> {
    if let Some(literal) = ty.as_string_literal() {
        Some(Either::Left(std::iter::once(literal.value(db))))
    } else {
        let elements = ty.as_union()?.elements(db);
        elements
            .iter()
            .all(|ty| ty.as_string_literal().is_some())
            .then(|| {
                Either::Right(
                    elements
                        .iter()
                        .filter_map(|ty| ty.as_string_literal().map(|lit| lit.value(db))),
                )
            })
    }
}

/// The original receiver type when checking a subscript assignment or deletion
/// against individual members of a union or intersection.
struct SubscriptedType<'db> {
    ty: Type<'db>,
    note: OnceCell<String>,
}

impl<'db> SubscriptedType<'db> {
    fn new(ty: Type<'db>) -> Self {
        Self {
            ty,
            note: OnceCell::new(),
        }
    }

    /// Format the full type on the first error and reuse the note for other failing members.
    fn note(&self, db: &'db dyn Db, env: &ProgramEnvironment<'db>) -> &str {
        self.note.get_or_init(|| {
            format!(
                "The full type of the subscripted object is `{}`",
                self.ty.display(db, env)
            )
        })
    }
}

impl<'db, 'ast> TypeInferenceBuilder<'db, 'ast> {
    pub(super) fn typed_dict_key_expected_type(&self, ty: Type<'db>) -> Option<Type<'db>> {
        struct TypedDictKeyExpectedType;
        type TypedDictKeyExpectedTypeVisitor<'db> =
            CycleDetector<'db, TypedDictKeyExpectedType, Type<'db>, Option<Type<'db>>, 3>;

        fn imp<'db>(
            db: &'db dyn Db,
            env: &ProgramEnvironment<'db>,
            ty: Type<'db>,
            visitor: &TypedDictKeyExpectedTypeVisitor<'db>,
        ) -> Option<Type<'db>> {
            match ty {
                Type::TypedDict(typed_dict) => {
                    if typed_dict.explicit_extra_items(db).is_some() {
                        return Some(KnownClass::Str.to_instance(db, env));
                    }
                    let keys = typed_dict
                        .items(db)
                        .keys()
                        .map(|key| Type::string_literal(db, key))
                        .collect_vec();
                    (!keys.is_empty()).then(|| UnionType::from_elements(db, env, keys))
                }
                Type::Union(union) => {
                    let keys = union
                        .elements(db)
                        .iter()
                        .filter_map(|element| imp(db, env, *element, visitor))
                        .collect_vec();
                    (!keys.is_empty()).then(|| UnionType::from_elements(db, env, keys))
                }
                Type::Intersection(intersection) => {
                    let keys = intersection
                        .positive(db)
                        .iter()
                        .filter_map(|element| imp(db, env, *element, visitor))
                        .collect_vec();
                    (!keys.is_empty()).then(|| UnionType::from_elements(db, env, keys))
                }
                Type::TypeAlias(_) | Type::Recursive(_) => {
                    visitor.visit(db, ty, || imp(db, env, ty.resolve_type_alias(db), visitor))
                }
                _ => None,
            }
        }
        let db = self.db();

        imp(
            db,
            self.program_environment(),
            ty,
            &TypedDictKeyExpectedTypeVisitor::default(),
        )
    }

    fn store_typed_dict_key_expected_type(&mut self, slice: &ast::Expr, value_ty: Type<'db>) {
        if let Some(expected_key_ty) = self.typed_dict_key_expected_type(value_ty) {
            self.store_expected_type(slice, expected_key_ty);
        }
    }

    pub(super) fn infer_subscript_expression(
        &mut self,
        subscript: &ast::ExprSubscript,
    ) -> Type<'db> {
        let ast::ExprSubscript {
            value,
            slice,
            range: _,
            node_index: _,
            ctx,
        } = subscript;

        match ctx {
            ExprContext::Load => self
                .infer_subscript_load(subscript)
                .unwrap_or_else(|recovery_ty| recovery_ty),
            ExprContext::Store => {
                let value_ty = self.infer_expression(value, TypeContext::default());
                self.store_typed_dict_key_expected_type(slice, value_ty);
                let slice_ty = self.infer_expression(slice, TypeContext::default());
                let _ = self.infer_subscript_expression_types(subscript, value_ty, slice_ty, *ctx);
                Type::Never
            }
            ExprContext::Del => {
                let value_ty = self.infer_expression(value, TypeContext::default());
                self.store_typed_dict_key_expected_type(slice, value_ty);
                let slice_ty = self.infer_expression(slice, TypeContext::default());
                self.validate_subscript_deletion(subscript, value_ty, slice_ty);
                Type::Never
            }
            ExprContext::Invalid => {
                let value_ty = self.infer_expression(value, TypeContext::default());
                let slice_ty = self.infer_expression(slice, TypeContext::default());
                let _ = self.infer_subscript_expression_types(subscript, value_ty, slice_ty, *ctx);
                Type::unknown()
            }
        }
    }

    /// Infer a subscript load, returning its inferred type when the subscription succeeds.
    ///
    /// If the subscription fails, report the error and return the type that should be used to
    /// continue inference. This recovery type may be `Unknown` or, for example, the return type of
    /// `__getitem__` when its arguments are invalid. Keeping it separate from a successful result
    /// lets augmented assignments check their right-hand side without attempting a failed store.
    pub(super) fn infer_subscript_load(
        &mut self,
        subscript: &ast::ExprSubscript,
    ) -> Result<Type<'db>, Type<'db>> {
        let value_ty = self.infer_expression(&subscript.value, TypeContext::default());

        // If we have an implicit type alias like `MyList = list[T]`, and if `MyList` is being
        // used in another implicit type alias like `Numbers = MyList[int]`, then we infer the
        // right hand side as a value expression, and need to handle the specialization here.
        if value_ty.is_generic_alias() {
            return Ok(self.infer_explicit_type_alias_specialization(subscript, value_ty, false));
        }

        let result = self.infer_subscript_load_impl(value_ty, subscript)?;
        if let ast::Expr::Dict(dict) = subscript.value.as_ref()
            && let Some((_, values)) =
                dict_literal_key_value_types(self.db(), self.program_environment(), dict, |expr| {
                    self.expression_type(expr)
                })
        {
            return Ok(values);
        }
        Ok(result)
    }

    fn infer_subscript_load_impl(
        &mut self,
        value_ty: Type<'db>,
        subscript: &ast::ExprSubscript,
    ) -> Result<Type<'db>, Type<'db>> {
        let env = self.program_environment();
        let db = self.db();

        let ast::ExprSubscript {
            range: _,
            node_index: _,
            value: _,
            slice,
            ctx: _,
        } = subscript;

        self.store_typed_dict_key_expected_type(slice, value_ty);

        let mut constraint_keys = ConstraintKeys::default();

        // If `value` is a valid reference, we attempt type narrowing by assignment.
        let source_place = (!value_ty.is_unknown())
            .then(|| self.source_place(ast::ExprRef::Subscript(subscript)))
            .flatten();
        {
            if let Some(expr) = &source_place {
                let (place, keys) = self.infer_place_load(expr, ast::ExprRef::Subscript(subscript));
                constraint_keys = keys;
                if let Place::Defined(DefinedPlace {
                    ty,
                    definedness: Definedness::AlwaysDefined,
                    ..
                }) = place.place
                {
                    // Even if we can obtain the subscript type based on the assignments, we still perform default type inference
                    // (to store the expression type and to report errors).
                    let slice_ty = self.infer_expression(slice, TypeContext::default());
                    return self
                        .infer_subscript_expression_types(
                            subscript,
                            value_ty,
                            slice_ty,
                            ExprContext::Load,
                        )
                        .map(|_| ty)
                        .map_err(|_| ty);
                }
            }
        }

        let tuple_generic_alias = |tuple: TupleType<'db>| Type::from(tuple.to_class_type(db));

        match value_ty {
            Type::ClassLiteral(class) => {
                // HACK ALERT: If we are subscripting a generic class, short-circuit the rest of the
                // subscript inference logic and treat this as an explicit specialization.
                // TODO: Move this logic into a custom callable, and update `find_name_in_mro` to return
                // this callable as the `__class_getitem__` method on `type`. That probably requires
                // updating all of the subscript logic below to use custom callables for all of the _other_
                // special cases, too.
                if class.is_tuple(db) {
                    return Ok(tuple_generic_alias(
                        self.infer_tuple_type_expression(subscript),
                    ));
                } else if class.is_known(db, KnownClass::Type) {
                    let argument_ty = self.infer_type_expression(slice);
                    return Ok(Type::KnownInstance(KnownInstanceType::TypeGenericAlias(
                        InternedType::new(db, argument_ty),
                    )));
                }

                if let Some(generic_context) = class.generic_context(db)
                    && let Some(class) = class.as_static()
                {
                    return Ok(self.infer_explicit_class_specialization(
                        subscript,
                        value_ty,
                        class,
                        generic_context,
                        Type::from,
                    ));
                }
            }
            Type::KnownInstance(KnownInstanceType::TypeAliasType(type_alias)) => {
                if let Some(generic_context) = type_alias.generic_context(db) {
                    return Ok(self.infer_explicit_type_alias_type_specialization(
                        subscript,
                        value_ty,
                        type_alias,
                        generic_context,
                        |alias| Type::KnownInstance(KnownInstanceType::TypeAliasType(alias)),
                    ));
                }
            }
            Type::SpecialForm(special_form) => match special_form {
                SpecialFormType::Tuple => {
                    return Ok(tuple_generic_alias(
                        self.infer_tuple_type_expression(subscript),
                    ));
                }
                SpecialFormType::Literal => match self.infer_literal_parameter_type(slice) {
                    Ok(result) => {
                        return Ok(Type::KnownInstance(KnownInstanceType::Literal(
                            InternedType::new(db, result),
                        )));
                    }
                    Err(nodes) => {
                        for node in nodes {
                            let Some(builder) = self.context.report_lint(&INVALID_TYPE_FORM, node)
                            else {
                                continue;
                            };
                            builder.into_diagnostic(
                                "Type arguments for `Literal` must be `None`, \
                                a literal value (int, bool, str, or bytes), \
                                or an enum member",
                            );
                        }
                        return Ok(Type::unknown());
                    }
                },
                SpecialFormType::Annotated => {
                    return Ok(self
                        .parse_subscription_of_annotated_special_form(
                            subscript,
                            Self::infer_type_expression,
                        )
                        .map_or(Type::unknown(), |ty| {
                            Type::KnownInstance(KnownInstanceType::Annotated(InternedType::new(
                                db, ty,
                            )))
                        }));
                }
                SpecialFormType::Optional => {
                    if matches!(**slice, ast::Expr::Tuple(_))
                        && let Some(builder) =
                            self.context.report_lint(&INVALID_TYPE_FORM, subscript)
                    {
                        builder.into_diagnostic(format_args!(
                            "`typing.Optional` requires exactly one argument"
                        ));
                    }

                    let ty = self.infer_type_expression(slice);

                    // `Optional[None]` is equivalent to `None`:
                    if ty.is_none(db) {
                        return Ok(ty);
                    }
                    return Ok(Type::KnownInstance(KnownInstanceType::UnionType(
                        UnionTypeInstance::from_type_expression(
                            db,
                            UnionType::from_two_elements(db, env, ty, Type::none(db, env)),
                        ),
                    )));
                }
                SpecialFormType::Union => match **slice {
                    ast::Expr::Tuple(ref tuple) => {
                        let elements = tuple.iter().map(|elt| self.infer_type_expression(elt));

                        let union_type = Type::KnownInstance(KnownInstanceType::UnionType(
                            UnionTypeInstance::from_type_expression(
                                db,
                                UnionType::from_elements(db, env, elements),
                            ),
                        ));

                        if tuple.is_empty()
                            && let Some(builder) =
                                self.context.report_lint(&INVALID_TYPE_FORM, subscript)
                        {
                            builder.into_diagnostic(
                                "`typing.Union` requires at least one type argument",
                            );
                        }

                        return Ok(union_type);
                    }
                    _ => {
                        return Ok(self.infer_expression(slice, TypeContext::default()));
                    }
                },
                SpecialFormType::Type => {
                    // Similar to the branch above that handles `type[…]`, handle `typing.Type[…]`
                    let argument_ty = self.infer_type_expression(slice);
                    return Ok(Type::KnownInstance(KnownInstanceType::TypeGenericAlias(
                        InternedType::new(db, argument_ty),
                    )));
                }
                SpecialFormType::TypingCallable | SpecialFormType::CollectionsAbcCallable => {
                    let callable = self
                        .infer_callable_type(subscript)
                        .as_callable()
                        .expect("always returns Type::Callable");

                    return Ok(Type::KnownInstance(KnownInstanceType::Callable(callable)));
                }
                SpecialFormType::Unpack => {
                    self.store_type_expression_flags(
                        ast::ExprRef::from(subscript),
                        TypeExpressionFlags::UNPACK,
                    );

                    let previously_in_unpack_type_argument = self
                        .context
                        .inference_flags
                        .replace(InferenceFlags::IN_UNPACK_TYPE_ARGUMENT, true);
                    let inner_ty = self.infer_type_expression(slice);
                    self.context.inference_flags.set(
                        InferenceFlags::IN_UNPACK_TYPE_ARGUMENT,
                        previously_in_unpack_type_argument,
                    );

                    return Ok(
                        if inner_ty.is_typevartuple_or_instance(db)
                            || inner_ty.exact_tuple_instance_spec(db).is_some()
                        {
                            inner_ty
                        } else {
                            self.store_type_expression_flags(
                                ast::ExprRef::from(subscript),
                                TypeExpressionFlags::INVALID_UNPACK,
                            );
                            Type::unknown()
                        },
                    );
                }
                SpecialFormType::LegacyStdlibAlias(alias) => {
                    let AliasSpec {
                        class,
                        expected_argument_number,
                    } = alias.alias_spec();

                    let args = if let ast::Expr::Tuple(t) = &**slice {
                        &*t.elts
                    } else {
                        std::slice::from_ref(&**slice)
                    };

                    if args.len() != expected_argument_number
                        && let Some(builder) =
                            self.context.report_lint(&INVALID_TYPE_FORM, subscript)
                    {
                        let noun = if expected_argument_number == 1 {
                            "argument"
                        } else {
                            "arguments"
                        };
                        builder.into_diagnostic(format_args!(
                            "`typing.{name}` requires exactly \
                                {expected_argument_number} {noun}, got {got}",
                            name = special_form.name(),
                            got = args.len()
                        ));
                    }

                    let arg_types: Vec<_> = args
                        .iter()
                        .map(|arg| self.infer_type_expression(arg))
                        .collect();

                    return Ok(class
                        .to_specialized_class_type(db, env, arg_types)
                        .map(Type::from)
                        .unwrap_or_else(Type::unknown));
                }
                _ => {}
            },

            Type::KnownInstance(
                KnownInstanceType::UnionType(_)
                | KnownInstanceType::Annotated(_)
                | KnownInstanceType::Callable(_)
                | KnownInstanceType::TypeGenericAlias(_),
            ) => {
                return Ok(
                    self.infer_explicit_type_alias_specialization(subscript, value_ty, false)
                );
            }
            Type::Dynamic(DynamicType::Unknown) => {
                let slice_ty = self.infer_expression(slice, TypeContext::default());
                let mut variables = FxOrderSet::default();
                slice_ty.bind_and_find_all_legacy_typevars(
                    db,
                    env,
                    self.typevar_binding_context,
                    &mut variables,
                );
                return Ok(
                    GenericContext::try_from_typevar_instances(db, env, variables)
                        .map_or(Type::unknown(), |context| {
                            Type::Dynamic(DynamicType::UnknownGeneric(context))
                        }),
                );
            }
            _ => {}
        }

        let slice_ty = self.infer_expression(slice, TypeContext::default());
        self.infer_subscript_expression_types(subscript, value_ty, slice_ty, ExprContext::Load)
            .map(|ty| self.narrow_source_place(source_place.as_ref(), ty, &constraint_keys))
            .map_err(|recovery_ty| {
                self.narrow_source_place(source_place.as_ref(), recovery_ty, &constraint_keys)
            })
    }

    pub(super) fn infer_explicit_class_specialization(
        &mut self,
        subscript: &ast::ExprSubscript,
        value_ty: Type<'db>,
        generic_class: StaticClassLiteral<'db>,
        generic_context: GenericContext<'db>,
        make_type: impl Fn(ClassType<'db>) -> Type<'db>,
    ) -> Type<'db> {
        let env = self.program_environment();
        let db = self.db();
        let specialize = &|types: &[Option<Type<'db>>]| {
            make_type(generic_class.apply_specialization(db, |_| {
                generic_context.specialize_partial(db, types.iter().copied())
            }))
        };

        // Avoid constructing an identity specialization and a full protocol interface for the
        // many generic protocols that do not directly declare `__class__`.
        let disable_int_float_special_case = generic_class.is_protocol(db)
            && place_table(db, generic_class.body_scope(db))
                .symbol_id("__class__")
                .is_some()
            && generic_class
                .identity_specialization(db)
                .into_protocol_class(db)
                .is_some_and(|protocol| {
                    protocol
                        .interface(db)
                        .includes_generic_writable_instance_member(
                            db,
                            env,
                            "__class__",
                            generic_context,
                        )
                });
        let previously_disabled_int_float_special_case =
            disable_int_float_special_case.then(|| {
                self.context
                    .inference_flags
                    .replace(InferenceFlags::DISABLE_INT_FLOAT_SPECIAL_CASE, true)
            });

        let result = self.infer_explicit_callable_specialization(
            subscript,
            value_ty,
            Some(generic_context),
            specialize,
        );

        if let Some(previously_disabled_int_float_special_case) =
            previously_disabled_int_float_special_case
        {
            self.context.inference_flags.set(
                InferenceFlags::DISABLE_INT_FLOAT_SPECIAL_CASE,
                previously_disabled_int_float_special_case,
            );
        }

        result
    }

    pub(super) fn infer_explicit_type_alias_type_specialization(
        &mut self,
        subscript: &ast::ExprSubscript,
        value_ty: Type<'db>,
        generic_type_alias: TypeAliasType<'db>,
        generic_context: GenericContext<'db>,
        make_type: impl Fn(TypeAliasType<'db>) -> Type<'db>,
    ) -> Type<'db> {
        let db = self.db();
        if generic_type_alias.specialization(db).is_some() {
            if !self.in_string_annotation() {
                self.infer_expression(&subscript.slice, TypeContext::default());
            }
            if let Some(builder) = self.context.report_lint(&NOT_SUBSCRIPTABLE, subscript) {
                let mut diagnostic =
                    builder.into_diagnostic("Cannot specialize non-generic type alias");
                diagnostic.set_primary_annotation_message("Double specialization is not allowed");
            }
            return Type::unknown();
        }

        let specialize = &|types: &[Option<Type<'db>>]| {
            let type_alias = generic_type_alias.apply_specialization(db, |_| {
                generic_context.specialize_partial(db, types.iter().copied())
            });

            make_type(type_alias)
        };

        self.infer_explicit_callable_specialization(
            subscript,
            value_ty,
            Some(generic_context),
            specialize,
        )
    }

    pub(super) fn infer_explicit_callable_specialization(
        &mut self,
        subscript: &ast::ExprSubscript,
        value_ty: Type<'db>,
        generic_context: Option<GenericContext<'db>>,
        specialize: &dyn Fn(&[Option<Type<'db>>]) -> Type<'db>,
    ) -> Type<'db> {
        let previously_allowed_paramspec = self
            .context
            .inference_flags
            .replace(InferenceFlags::ALLOW_PARAMSPEC_TYPE_EXPR, true);
        let result = self.infer_explicit_callable_specialization_impl(
            subscript,
            value_ty,
            generic_context,
            specialize,
        );
        self.context.inference_flags.set(
            InferenceFlags::ALLOW_PARAMSPEC_TYPE_EXPR,
            previously_allowed_paramspec,
        );
        result
    }

    fn infer_explicit_callable_specialization_impl(
        &mut self,
        subscript: &ast::ExprSubscript,
        value_ty: Type<'db>,
        generic_context: Option<GenericContext<'db>>,
        specialize: &dyn Fn(&[Option<Type<'db>>]) -> Type<'db>,
    ) -> Type<'db> {
        enum ExplicitSpecializationError {
            InvalidParamSpec,
            ParamSpecForTypeVar,
            UnsatisfiedBound,
            UnsatisfiedConstraints,
            /// These two errors override the errors above, causing all specializations to be `Unknown`.
            MissingTypeVars,
            TooManyArguments,
            /// This error overrides the errors above, causing the type itself to be `Unknown`.
            NonGeneric,
        }

        fn add_typevar_definition<'db>(
            db: &'db dyn Db,
            diagnostic: &mut Diagnostic,
            typevar: BoundTypeVarInstance<'db>,
        ) {
            let Some(definition) = typevar.typevar(db).definition(db) else {
                return;
            };
            let file = definition.file(db);
            let module = parsed_module(db, definition.python_file(db)).load(db);
            let range = definition.focus_range(db, &module).range();
            diagnostic.annotate(
                Annotation::secondary(Span::from(file).with_range(range))
                    .message("Type variable defined here"),
            );
        }

        /// A type argument after expanding any allowed `Unpack[tuple[...]]` syntax.
        #[derive(Clone, Copy)]
        struct TypeArgument<'ast, 'db> {
            /// The source expression used for diagnostics and deferred inference.
            node: &'ast ast::Expr,
            /// The already-inferred type, if this argument did not need deferred inference.
            ty: Option<Type<'db>>,
            /// Whether this argument still needs unpacking after fixed tuples have been expanded.
            is_unpack: bool,
            /// The index of the original source argument before any `Unpack` expansion.
            source_index: usize,
        }

        let env = self.program_environment();
        let db = self.db();
        let constraints = ConstraintSetBuilder::new();
        let build = constraints.unlimited();
        let slice_node = subscript.slice.as_ref();

        let exactly_one_paramspec =
            generic_context.is_some_and(|context| context.exactly_one_paramspec(db));
        let (type_arguments, store_inferred_type_arguments) = match slice_node {
            ast::Expr::Tuple(tuple) => {
                if exactly_one_paramspec && !tuple.elts.is_empty() {
                    (std::slice::from_ref(slice_node), false)
                } else {
                    (tuple.elts.as_slice(), true)
                }
            }
            _ => (std::slice::from_ref(slice_node), false),
        };
        let mut inferred_type_arguments = vec![None; type_arguments.len()];

        let typevars: Vec<_> =
            generic_context.map_or_default(|context| context.variables(db).collect());
        let typevars_len = typevars.len();
        let typevartuple_index = typevars
            .iter()
            .position(|typevar| typevar.is_typevartuple(db));

        let pack_before_paramspec = typevartuple_index
            .filter(|&index| typevars[index + 1..].iter().any(|var| var.is_paramspec(db)));

        // G[int, [str], Any] binds int to the pack, then [str] and Any to successive ParamSpecs.
        let suffix_len = |pack_index: usize, arguments: &[TypeArgument]| {
            let available = arguments.len().saturating_sub(pack_index);
            if !typevars
                .last()
                .is_some_and(|last| last.is_paramspec(db) && last.default_type(db).is_some())
            {
                return (typevars_len - pack_index - 1).min(available);
            }

            let paramspec_count = typevars
                .iter()
                .rev()
                .take_while(|var| var.is_paramspec(db))
                .count();
            let paramspec_start = typevars_len - paramspec_count;
            let fixed_suffix = paramspec_start - pack_index - 1;
            let paramspec_slots = available.saturating_sub(fixed_suffix).min(paramspec_count);
            let suffix = &arguments[arguments.len() - paramspec_slots..];
            let explicit = suffix
                .iter()
                .position(|arg| arg.ty.is_none())
                .map_or(0, |index| suffix.len() - index);
            let required = typevars[paramspec_start..]
                .iter()
                .take_while(|var| var.default_type(db).is_none())
                .count();
            (fixed_suffix + required.max(explicit)).min(available)
        };
        let mut expanded_type_arguments = Vec::with_capacity(type_arguments.len());

        for (source_index, expr) in type_arguments.iter().enumerate() {
            let index = expanded_type_arguments.len();
            // A later unpack can shift a parameter list into or out of a ParamSpec slot.
            // Infer it only after we know how many arguments each unpack contributes.
            let fixed_paramspec = typevars.get(index).is_some_and(|var| var.is_paramspec(db));
            let defer = if pack_before_paramspec.is_some_and(|pack| index >= pack) {
                self.is_explicit_paramspec_argument(expr)
            } else if fixed_paramspec && typevartuple_index.is_some() {
                // Even a leading ParamSpec can shift when its apparent argument is an unpack.
                match expr {
                    ast::Expr::Starred(_) | ast::Expr::StringLiteral(_) => false,
                    ast::Expr::Subscript(subscript) if is_dotted_name(&subscript.value) => {
                        self.speculate()
                            .infer_type_expression_reference(&subscript.value)
                            .0
                            != Type::SpecialForm(SpecialFormType::Unpack)
                    }
                    _ => true,
                }
            } else {
                exactly_one_paramspec || fixed_paramspec
            };
            if defer {
                expanded_type_arguments.push(TypeArgument {
                    node: expr,
                    ty: None,
                    is_unpack: false,
                    source_index,
                });
                continue;
            }

            let provided_type = if typevars_len == 0 {
                // If there are no typevars at all, this is not a generic type,
                // so we should not infer excess arguments as type expressions.
                // For example, `list[int][0]` — the `0` is not a type expression.
                self.infer_expression(expr, TypeContext::default())
            } else {
                let previously_in_valid_unpack_context = self
                    .context
                    .inference_flags
                    .replace(InferenceFlags::IN_VALID_UNPACK_CONTEXT, true);
                let provided_type = self.infer_type_expression(expr);
                self.context.inference_flags.set(
                    InferenceFlags::IN_VALID_UNPACK_CONTEXT,
                    previously_in_valid_unpack_context,
                );
                provided_type
            };

            inferred_type_arguments[source_index] = Some(provided_type);

            let type_expression_flags = self.type_expression_flags(expr);
            let is_unpack = type_expression_flags.contains(TypeExpressionFlags::UNPACK);

            if is_unpack
                && let Some(tuple) = provided_type.exact_tuple_instance_spec(db)
                && let Tuple::Fixed(tuple) = tuple.as_ref()
                && (typevartuple_index.is_some()
                    || (index <= typevars_len
                        && (index..index + tuple.len())
                            .all(|i| !typevars.get(i).is_some_and(|var| var.is_paramspec(db)))))
            {
                // Expand `Foo[Unpack[tuple[int, str]]]` to `Foo[int, str]`.
                expanded_type_arguments.extend(tuple.iter_all_elements().map(|ty| TypeArgument {
                    node: expr,
                    ty: Some(ty),
                    is_unpack: false,
                    source_index,
                }));
            } else {
                if is_unpack
                    && !self
                        .inference_flags()
                        .contains(InferenceFlags::IN_KWARG_ANNOTATION)
                    && typevartuple_index.is_none()
                    && !type_expression_flags.contains(TypeExpressionFlags::INVALID_UNPACK)
                    && let Some(builder) = self.context.report_lint(&INVALID_TYPE_FORM, expr)
                {
                    builder.into_diagnostic(
                        "`Unpack` can only be used with a fixed tuple type in this context",
                    );
                }

                expanded_type_arguments.push(TypeArgument {
                    node: expr,
                    ty: Some(provided_type),
                    is_unpack,
                    source_index,
                });
            }
        }

        let expanded_type_arguments = if let Some(typevartuple_index) = typevartuple_index {
            let suffix_len = suffix_len(typevartuple_index, &expanded_type_arguments);
            let typevartuple_end = expanded_type_arguments
                .len()
                .saturating_sub(suffix_len)
                .max(typevartuple_index);
            let mut packed = Vec::with_capacity(typevars_len);

            let mut tuple_builder = TupleSpecBuilder::with_capacity(
                typevartuple_end.saturating_sub(typevartuple_index),
            );
            for type_argument in
                &expanded_type_arguments[..expanded_type_arguments.len().min(typevartuple_index)]
            {
                let provided_type = type_argument.ty.unwrap_or_else(Type::unknown);
                if type_argument.is_unpack
                    && let Some(tuple) = provided_type.exact_tuple_instance_spec(db)
                    && let Tuple::Variable(variable) = tuple.as_ref()
                    && variable.prefix_elements().is_empty()
                    && variable.suffix_elements().is_empty()
                    && let Some(variable_type) = variable.variable().homogeneous_type()
                {
                    tuple_builder = tuple_builder.concat(db, env, &tuple);
                    packed.push(TypeArgument {
                        ty: Some(variable_type),
                        ..*type_argument
                    });
                } else if type_argument.is_unpack
                    && (matches!(
                        provided_type,
                        Type::TypeVar(typevar) if typevar.is_typevartuple(db)
                    ) || matches!(
                        provided_type.exact_tuple_instance_spec(db).as_deref(),
                        Some(Tuple::Variable(variable))
                            if variable.variable().typevartuple().is_some()
                    ))
                {
                    if let Some(builder) = self
                        .context
                        .report_lint(&INVALID_TYPE_FORM, type_argument.node)
                    {
                        builder.into_diagnostic(
                            "A TypeVarTuple cannot be split to provide a fixed type argument",
                        );
                    }
                    packed.push(TypeArgument {
                        ty: Some(Type::unknown()),
                        ..*type_argument
                    });
                } else {
                    packed.push(*type_argument);
                }
            }

            let typevartuple_start = expanded_type_arguments.len().min(typevartuple_index);
            for type_argument in &expanded_type_arguments
                [typevartuple_start..expanded_type_arguments.len().min(typevartuple_end)]
            {
                let provided_type = type_argument.ty.unwrap_or_else(|| {
                    let previously_in_valid_unpack_context = self
                        .context
                        .inference_flags
                        .replace(InferenceFlags::IN_VALID_UNPACK_CONTEXT, true);
                    let provided_type = self.infer_type_expression(type_argument.node);
                    self.context.inference_flags.set(
                        InferenceFlags::IN_VALID_UNPACK_CONTEXT,
                        previously_in_valid_unpack_context,
                    );
                    inferred_type_arguments[type_argument.source_index] = Some(provided_type);
                    provided_type
                });
                if type_argument.is_unpack
                    && let Some(tuple) = provided_type.exact_tuple_instance_spec(db)
                {
                    tuple_builder = tuple_builder.concat(db, env, &tuple);
                } else if type_argument.is_unpack
                    && let Type::TypeVar(typevar) = provided_type
                    && typevar.is_typevartuple(db)
                {
                    tuple_builder = tuple_builder.concat_variadic_typevar(db, env, typevar);
                } else if let Type::TypeVar(typevar) = provided_type
                    && typevar.is_paramspec(db)
                {
                    if let Some(builder) = self
                        .context
                        .report_lint(&INVALID_TYPE_ARGUMENTS, type_argument.node)
                    {
                        builder.into_diagnostic(format_args!(
                            "`{}` cannot be used as a TypeVarTuple element",
                            provided_type.display(db, env)
                        ));
                    }
                    tuple_builder.push(Type::unknown());
                } else {
                    tuple_builder.push(provided_type);
                }
            }

            let mut packed_suffix = Vec::with_capacity(suffix_len);
            for type_argument in
                &expanded_type_arguments[expanded_type_arguments.len() - suffix_len..]
            {
                let provided_type = type_argument.ty.unwrap_or_else(Type::unknown);
                if type_argument.is_unpack
                    && let Some(tuple) = provided_type.exact_tuple_instance_spec(db)
                    && let Tuple::Variable(variable) = tuple.as_ref()
                    && variable.prefix_elements().is_empty()
                    && variable.suffix_elements().is_empty()
                    && let Some(variable_type) = variable.variable().homogeneous_type()
                {
                    tuple_builder = tuple_builder.concat(db, env, &tuple);
                    packed_suffix.push(TypeArgument {
                        ty: Some(variable_type),
                        ..*type_argument
                    });
                } else if type_argument.is_unpack
                    && (matches!(
                        provided_type,
                        Type::TypeVar(typevar) if typevar.is_typevartuple(db)
                    ) || matches!(
                        provided_type.exact_tuple_instance_spec(db).as_deref(),
                        Some(Tuple::Variable(variable))
                            if variable.variable().typevartuple().is_some()
                    ))
                {
                    if let Some(builder) = self
                        .context
                        .report_lint(&INVALID_TYPE_FORM, type_argument.node)
                    {
                        builder.into_diagnostic(
                            "A TypeVarTuple cannot be split to provide a fixed type argument",
                        );
                    }
                    packed_suffix.push(TypeArgument {
                        ty: Some(Type::unknown()),
                        ..*type_argument
                    });
                } else {
                    packed_suffix.push(*type_argument);
                }
            }

            if expanded_type_arguments.len() >= typevartuple_index {
                packed.push(TypeArgument {
                    node: expanded_type_arguments
                        .get(typevartuple_index)
                        .map_or(slice_node, |argument| argument.node),
                    ty: Some(Type::tuple(TupleType::new(db, env, &tuple_builder.build()))),
                    is_unpack: false,
                    source_index: expanded_type_arguments
                        .get(typevartuple_index)
                        .map_or(0, |argument| argument.source_index),
                });
            }
            packed.extend(packed_suffix);

            packed
        } else {
            expanded_type_arguments
        };

        let mut specialization_types = Vec::with_capacity(typevars_len);
        let mut typevar_with_defaults = 0;
        let mut missing_typevars = vec![];
        let mut first_excess_type_argument_index = None;

        let mut error: Option<ExplicitSpecializationError> = None;

        for (index, item) in typevars
            .iter()
            .copied()
            .zip_longest(expanded_type_arguments.iter())
            .enumerate()
        {
            match item {
                EitherOrBoth::Both(typevar, type_argument) => {
                    if typevar.default_type(db).is_some() {
                        typevar_with_defaults += 1;
                    }

                    let provided_type = if typevar.is_paramspec(db) {
                        let provided_type = self
                            .infer_paramspec_explicit_specialization_value(
                                type_argument.node,
                                type_argument.ty,
                                exactly_one_paramspec,
                            )
                            .unwrap_or_else(|()| {
                                error = Some(ExplicitSpecializationError::InvalidParamSpec);
                                Type::paramspec_value_callable(db, Parameters::unknown())
                            });
                        if type_argument.ty.is_none() {
                            inferred_type_arguments[type_argument.source_index] =
                                Some(provided_type);
                        }
                        provided_type
                    } else {
                        type_argument.ty.unwrap_or_else(|| {
                            let previously_in_valid_unpack_context = self
                                .context
                                .inference_flags
                                .replace(InferenceFlags::IN_VALID_UNPACK_CONTEXT, true);
                            let provided_type = self.infer_type_expression(type_argument.node);
                            self.context.inference_flags.set(
                                InferenceFlags::IN_VALID_UNPACK_CONTEXT,
                                previously_in_valid_unpack_context,
                            );
                            inferred_type_arguments[type_argument.source_index] =
                                Some(provided_type);
                            provided_type
                        })
                    };

                    // A ParamSpec cannot be used to specialize a regular TypeVar.
                    if !typevar.is_paramspec(db)
                        && let Type::TypeVar(tv) = provided_type
                        && tv.is_paramspec(db)
                    {
                        if let Some(builder) = self
                            .context
                            .report_lint(&INVALID_TYPE_ARGUMENTS, type_argument.node)
                        {
                            let mut diagnostic = builder.into_diagnostic(format_args!(
                                "ParamSpec `{}` cannot be used to specialize \
                                    type variable `{}`",
                                tv.typevar(db).name(db),
                                typevar.name(db),
                            ));
                            for (kind, var) in [("ParamSpec", tv), ("Type variable", typevar)] {
                                let Some(definition) = var.typevar(db).definition(db) else {
                                    continue;
                                };
                                let file = definition.file(db);
                                let module = parsed_module(db, definition.python_file(db)).load(db);
                                let range = definition.focus_range(db, &module).range();
                                diagnostic.annotate(
                                    Annotation::secondary(Span::from(file).with_range(range))
                                        .message(format_args!(
                                            "{kind} `{}` defined here",
                                            var.name(db)
                                        )),
                                );
                            }
                        }
                        error = Some(ExplicitSpecializationError::ParamSpecForTypeVar);
                        specialization_types.push(Some(Type::unknown()));
                        continue;
                    }

                    // TODO consider just accepting the given specialization without checking
                    // against bounds/constraints, but recording the expression for deferred
                    // checking at end of scope. This would avoid a lot of cycles caused by eagerly
                    // doing assignment checks here.
                    let bound_or_constraints = typevar.typevar(db).bound_or_constraints(db, env);
                    let type_to_check = if bound_or_constraints.is_some() {
                        // Defaults such as `Box[T]` may be inferred before `T` has a binding context.
                        // Bind only the copy used for validation, so the original default can later
                        // be bound to each generic that uses it.
                        provided_type.apply_type_mapping(
                            db,
                            env,
                            &TypeMapping::BindLegacyTypevars(BindingContext::Synthetic(
                                env.program(db),
                            )),
                            TypeContext::default(),
                        )
                    } else {
                        provided_type
                    };
                    match bound_or_constraints {
                        Some(TypeVarBoundOrConstraints::UpperBound(bound)) => {
                            if type_to_check
                                .when_assignable_to(db, env, bound, build, TypeVarSet::None)
                                .is_never_satisfied(db, env, TypeVarSet::None)
                            {
                                if let Some(builder) = self
                                    .context
                                    .report_lint(&INVALID_TYPE_ARGUMENTS, type_argument.node)
                                {
                                    let mut diagnostic = builder.into_diagnostic(format_args!(
                                        "Type `{}` is not assignable to upper bound `{}` \
                                            of type variable `{}`",
                                        type_to_check.display(db, env),
                                        bound.display(db, env),
                                        typevar.identity(db).display(db),
                                    ));
                                    add_typevar_definition(db, &mut diagnostic, typevar);
                                    type_to_check
                                        .assignability_error_context(db, env, bound)
                                        .attach_to(db, env, &mut diagnostic);
                                }
                                error = Some(ExplicitSpecializationError::UnsatisfiedBound);
                                specialization_types.push(Some(Type::unknown()));
                            } else {
                                specialization_types.push(Some(provided_type));
                            }
                        }
                        Some(TypeVarBoundOrConstraints::Constraints(typevar_constraints)) => {
                            // A constrained type variable must be specialized to exactly one of
                            // its constraints: for `T: (int, str)`, neither `bool` nor `int | str`
                            // is valid. We check assignability in both directions rather than
                            // equivalence, so that gradual types such as `Any` are still accepted.
                            let is_one_of_the_constraints = |ty: Type<'db>| {
                                let constraints = typevar_constraints.elements(db).iter();
                                let when = constraints.when_any(db, build, |&constraint| {
                                    let forward = ty.when_assignable_to(
                                        db,
                                        env,
                                        constraint,
                                        build,
                                        TypeVarSet::None,
                                    );
                                    forward.and(db, build, || {
                                        constraint.when_assignable_to(
                                            db,
                                            env,
                                            ty,
                                            build,
                                            TypeVarSet::None,
                                        )
                                    })
                                });
                                !when.is_never_satisfied(db, env, TypeVarSet::None)
                            };
                            // A type variable constrained to `(int, str)` is a valid argument,
                            // since each of the types it can be specialized to is valid.
                            // Look through a transparent alias such as `type Identity[X] = X`,
                            // so that `Identity[U]` is checked like `U`.
                            let argument_to_check = type_to_check.resolve_type_alias(db);
                            let unsatisfied = if let Type::TypeVar(argument) = argument_to_check
                                && let Some(argument_constraints) =
                                    argument.typevar(db).constraints(db, env)
                            {
                                !argument_constraints
                                    .iter()
                                    .all(|constraint| is_one_of_the_constraints(*constraint))
                            } else if let Type::TypeVar(argument) = argument_to_check
                                && argument.typevar(db).is_self(db)
                                && let Some(bound @ Type::NominalInstance(instance)) =
                                    argument.typevar(db).upper_bound(db, env)
                                && instance.class(db, env).is_final(db)
                            {
                                // In a `@final` class, `Self` can only be the class itself.
                                !is_one_of_the_constraints(bound)
                            } else if !matches!(argument_to_check, Type::TypeVar(_))
                                && (any_over_type(db, env, argument_to_check, false, |ty| {
                                    matches!(
                                        ty,
                                        Type::TypeVar(_)
                                            | Type::TypeAlias(_)
                                            | Type::Recursive(_)
                                            | Type::RecursiveVar(_)
                                    )
                                }) || argument_to_check.free_typevars(db, env).1)
                            {
                                // A type variable can hide inside the argument, either directly
                                // (`int | U`), behind an alias (`int | Identity[U]`, or an alias
                                // that captures `U` from an enclosing scope), or in the members
                                // of a protocol or `TypedDict` class. We don't expand aliases or
                                // members to find out, since that can be exponential when
                                // aliases are shared: `free_typevars` reports whether it skipped
                                // them.
                                //
                                // TODO: `tuple[U, U]` is not a valid specialization of
                                // `T: (int, tuple[object, ...])` either, but for now we only check
                                // that such an argument is assignable to the union of the
                                // constraints.
                                type_to_check
                                    .when_assignable_to(
                                        db,
                                        env,
                                        typevar_constraints.as_type(db, env),
                                        build,
                                        TypeVarSet::None,
                                    )
                                    .is_never_satisfied(db, env, TypeVarSet::None)
                            } else {
                                !is_one_of_the_constraints(type_to_check)
                            };
                            if unsatisfied {
                                if let Some(builder) = self
                                    .context
                                    .report_lint(&INVALID_TYPE_ARGUMENTS, type_argument.node)
                                {
                                    let mut diagnostic = builder.into_diagnostic(format_args!(
                                        "Type `{}` does not satisfy constraints `{}` \
                                            of type variable `{}`",
                                        type_to_check.display(db, env),
                                        typevar_constraints
                                            .elements(db)
                                            .iter()
                                            .map(|c| c.display(db, env))
                                            .format("`, `"),
                                        typevar.identity(db).display(db),
                                    ));
                                    add_typevar_definition(db, &mut diagnostic, typevar);
                                    if type_to_check.is_assignable_to(
                                        db,
                                        env,
                                        typevar_constraints.as_type(db, env),
                                    ) {
                                        diagnostic.info(
                                            "A constrained type variable must be specialized \
                                                to exactly one of its constraints, not to a \
                                                subtype or a union of them",
                                        );
                                    }
                                }
                                error = Some(ExplicitSpecializationError::UnsatisfiedConstraints);
                                specialization_types.push(Some(Type::unknown()));
                            } else {
                                specialization_types.push(Some(provided_type));
                            }
                        }
                        None => {
                            specialization_types.push(Some(provided_type));
                        }
                    }
                }
                EitherOrBoth::Left(typevar) => {
                    if typevar.default_type(db).is_none() {
                        // This is an error case, so no need to push into the specialization types.
                        missing_typevars.push(typevar);
                    } else {
                        typevar_with_defaults += 1;
                        specialization_types.push(None);
                    }
                }
                EitherOrBoth::Right(_) => {
                    first_excess_type_argument_index.get_or_insert(index);
                }
            }
        }

        if !missing_typevars.is_empty() {
            if let Some(builder) = self.context.report_lint(&INVALID_TYPE_ARGUMENTS, subscript) {
                let description = CallableDescription::new(db, value_ty);
                let s = if missing_typevars.len() > 1 { "s" } else { "" };
                builder.into_diagnostic(format_args!(
                    "No type argument{s} provided for required type variable{s} `{}`{}",
                    missing_typevars
                        .iter()
                        .map(|tv| tv.typevar(db).name(db))
                        .format("`, `"),
                    description.map_or_default(|description| format!(" of {description}"))
                ));
            }
            error = Some(ExplicitSpecializationError::MissingTypeVars);
        }

        if let Some(first_excess_type_argument_index) = first_excess_type_argument_index {
            if typevars_len == 0 {
                // Type parameter list cannot be empty, so if we reach here, `value_ty` is not a generic type.
                if let Some(builder) = self.context.report_lint(&NOT_SUBSCRIPTABLE, subscript) {
                    let mut diagnostic = builder.into_diagnostic(format_args!(
                        "Cannot subscript non-generic type `{}`",
                        value_ty.display(db, env)
                    ));
                    let already_specialized = match value_ty {
                        Type::GenericAlias(_) => true,
                        Type::KnownInstance(KnownInstanceType::UnionType(union)) => union
                            .value_expression_types(db, env)
                            .any(|ty| ty.is_generic_alias()),
                        _ => value_ty.is_specialized_generic(db),
                    };
                    if already_specialized {
                        diagnostic.annotate(
                            self.context
                                .secondary(&*subscript.value)
                                .message("Type is already specialized"),
                        );
                    }
                }
                error = Some(ExplicitSpecializationError::NonGeneric);
            } else {
                let node = expanded_type_arguments[first_excess_type_argument_index].node;
                if let Some(builder) = self.context.report_lint(&INVALID_TYPE_ARGUMENTS, node) {
                    let description = CallableDescription::new(db, value_ty);
                    builder.into_diagnostic(format_args!(
                        "Too many type arguments{}: expected {}, got {}",
                        description.map_or_default(|description| format!(" to {description}")),
                        if typevar_with_defaults == 0 {
                            format!("{typevars_len}")
                        } else {
                            format!(
                                "between {} and {}",
                                typevars_len - typevar_with_defaults,
                                typevars_len
                            )
                        },
                        expanded_type_arguments.len(),
                    ));
                }
                error = Some(ExplicitSpecializationError::TooManyArguments);
            }
        }

        if store_inferred_type_arguments {
            self.store_expression_type(
                slice_node,
                Type::heterogeneous_tuple(
                    db,
                    env,
                    inferred_type_arguments
                        .into_iter()
                        .map(|ty| ty.unwrap_or(Type::unknown())),
                ),
            );
        }

        match error {
            Some(ExplicitSpecializationError::NonGeneric) => Type::unknown(),
            Some(
                ExplicitSpecializationError::MissingTypeVars
                | ExplicitSpecializationError::TooManyArguments,
            ) => {
                let unknowns = typevars
                    .iter()
                    .map(|typevar| {
                        Some(if typevar.is_paramspec(db) {
                            Type::paramspec_value_callable(db, Parameters::unknown())
                        } else if typevar.is_typevartuple(db) {
                            Type::homogeneous_tuple(db, env, Type::unknown())
                        } else {
                            Type::unknown()
                        })
                    })
                    .collect::<Vec<_>>();
                specialize(&unknowns)
            }
            Some(
                ExplicitSpecializationError::UnsatisfiedBound
                | ExplicitSpecializationError::UnsatisfiedConstraints
                | ExplicitSpecializationError::InvalidParamSpec
                | ExplicitSpecializationError::ParamSpecForTypeVar,
            )
            | None => specialize(&specialization_types),
        }
    }

    fn is_explicit_paramspec_argument(&self, expr: &ast::Expr) -> bool {
        let target = match expr {
            ast::Expr::List(_) | ast::Expr::EllipsisLiteral(_) => return true,
            ast::Expr::Subscript(subscript) => &subscript.value,
            _ => expr,
        };
        if !is_dotted_name(target) {
            return false;
        }
        // The argument will be inferred in its own context once we know which parameter it fills.
        let ty = self
            .speculate_without_diagnostics()
            .infer_expression(target, TypeContext::default());
        if expr.is_subscript_expr() {
            return ty == Type::SpecialForm(SpecialFormType::Concatenate);
        }
        match ty {
            Type::KnownInstance(KnownInstanceType::TypeVar(typevar)) => {
                typevar.is_paramspec(self.db())
            }
            Type::TypeVar(typevar) => {
                typevar.is_paramspec(self.db()) && typevar.paramspec_attr(self.db()).is_none()
            }
            _ => false,
        }
    }

    /// Infer the type of the expression that represents an explicit specialization of a
    /// `ParamSpec` type variable.
    fn infer_paramspec_explicit_specialization_value(
        &mut self,
        expr: &ast::Expr,
        inferred_type: Option<Type<'db>>,
        exactly_one_paramspec: bool,
    ) -> Result<Type<'db>, ()> {
        let db = self.db();

        match expr {
            ast::Expr::EllipsisLiteral(_) => {
                return Ok(Type::paramspec_value_callable(
                    db,
                    Parameters::gradual_form(),
                ));
            }

            ast::Expr::Tuple(_) if !exactly_one_paramspec => {
                // Tuple expression is only allowed when the generic context contains only one
                // `ParamSpec` type variable and no other type variables.
            }

            ast::Expr::Tuple(ast::ExprTuple { elts, .. })
            | ast::Expr::List(ast::ExprList { elts, .. }) => {
                let mut parameter_types = Vec::with_capacity(elts.len());

                // Whether to infer `Todo` for the parameters
                let mut return_todo = false;

                let previously_allowed_paramspec = self
                    .context
                    .inference_flags
                    .replace(InferenceFlags::ALLOW_PARAMSPEC_TYPE_EXPR, false);
                for param in elts {
                    let param_type = self.infer_type_expression(param);
                    // This is similar to what we currently do for inferring tuple type expression.
                    // We currently infer `Todo` for the parameters to avoid invalid diagnostics
                    // when trying to check for assignability or any other relation. For example,
                    // `*tuple[int, str]`, `Unpack[]`, etc. are not yet supported.
                    return_todo |= param_type.is_todo()
                        && matches!(param, ast::Expr::Starred(_) | ast::Expr::Subscript(_));
                    parameter_types.push(param_type);
                }
                self.context.inference_flags.set(
                    InferenceFlags::ALLOW_PARAMSPEC_TYPE_EXPR,
                    previously_allowed_paramspec,
                );

                let parameters = if return_todo {
                    // TODO: `Unpack`
                    Parameters::todo()
                } else {
                    Parameters::from_annotation(
                        db,
                        parameter_types.iter().map(|param_type| {
                            Parameter::positional_only(None).with_annotated_type(*param_type)
                        }),
                    )
                };

                return Ok(Type::paramspec_value_callable(db, parameters));
            }

            ast::Expr::Subscript(subscript) if inferred_type.is_none() => {
                let value_ty = self.infer_expression(&subscript.value, TypeContext::default());

                if matches!(value_ty, Type::SpecialForm(SpecialFormType::Concatenate)) {
                    return Ok(Type::paramspec_value_callable(
                        db,
                        self.infer_concatenate_special_form(subscript),
                    ));
                }

                // Non-Concatenate subscript: fall back to todo
                return Ok(Type::paramspec_value_callable(db, Parameters::todo()));
            }

            ast::Expr::Name(name) if name.is_invalid() => return Err(()),
            _ if matches!(expr, ast::Expr::Name(_) | ast::Expr::Attribute(_))
                || inferred_type.is_some()
                    && (expr.is_subscript_expr()
                        || self
                            .type_expression_flags(expr)
                            .contains(TypeExpressionFlags::UNPACK)) =>
            {
                let previous_concatenate_context = self
                    .context
                    .inference_flags
                    .replace(InferenceFlags::IN_VALID_CONCATENATE_CONTEXT, true);
                let param_type = inferred_type.map_or_else(
                    || self.infer_type_expression(expr),
                    |ty| ty.resolve_type_alias(db),
                );
                self.context.inference_flags.set(
                    InferenceFlags::IN_VALID_CONCATENATE_CONTEXT,
                    previous_concatenate_context,
                );

                match param_type {
                    Type::TypeVar(typevar) if typevar.is_paramspec(db) => {
                        if typevar.paramspec_attr(db).is_none() {
                            return Ok(param_type);
                        }
                    }

                    Type::KnownInstance(KnownInstanceType::TypeVar(typevar))
                        if typevar.is_paramspec(db) =>
                    {
                        if let Some(diagnostic_builder) =
                            self.context.report_lint(&INVALID_TYPE_ARGUMENTS, expr)
                        {
                            diagnostic_builder.into_diagnostic(format_args!(
                                "ParamSpec `{}` is unbound",
                                typevar.name(db)
                            ));
                        }
                        return Err(());
                    }

                    // This is to handle the following case:
                    //
                    // ```python
                    // from typing import ParamSpec
                    //
                    // class Foo[**P]: ...
                    //
                    // Foo[ParamSpec]  # P: (ParamSpec, /)
                    // ```
                    Type::NominalInstance(nominal)
                        if nominal.has_known_class(db, KnownClass::ParamSpec) =>
                    {
                        return Ok(Type::paramspec_value_callable(
                            db,
                            Parameters::from_annotation(
                                db,
                                [
                                    Parameter::positional_only(None)
                                        .with_annotated_type(param_type),
                                ],
                            ),
                        ));
                    }

                    _ if exactly_one_paramspec => {
                        // Square brackets are optional when `ParamSpec` is the only type variable
                        // being specialized. This means that a single name expression represents a
                        // parameter list with a single parameter. For example,
                        //
                        // ```python
                        // class OnlyParamSpec[**P]: ...
                        //
                        // OnlyParamSpec[int]  # P: (int, /)
                        // ```
                        let parameters = if param_type.is_todo() {
                            Parameters::todo()
                        } else if param_type.is_non_divergent_dynamic() && param_type != Type::any()
                        {
                            // If we ended up with an `Unknown` type here, it almost certainly means
                            // that we already emitted an error elsewhere. Fallback to the more lenient
                            // type.
                            Parameters::unknown()
                        } else {
                            // Preserve cycle placeholders so recursive specializations can
                            // be normalized instead of growing another parameter type.
                            Parameters::from_annotation(
                                db,
                                [
                                    Parameter::positional_only(None)
                                        .with_annotated_type(param_type),
                                ],
                            )
                        };
                        return Ok(Type::paramspec_value_callable(db, parameters));
                    }

                    // This is specifically to handle a case where there are more than one type
                    // variables and at least one of them is a `ParamSpec` which is specialized
                    // using `typing.Any`. This isn't explicitly allowed in the spec, but both mypy
                    // and Pyright allows this and the ecosystem report suggested there are usages
                    // of this in the wild e.g., `staticmethod[Any, Any]`. For example,
                    //
                    // ```python
                    // class Foo[**P, T]: ...
                    //
                    // Foo[Any, int]  # P: (Any, /), T: int
                    // ```
                    Type::Dynamic(DynamicType::Any) => {
                        return Ok(Type::paramspec_value_callable(
                            db,
                            Parameters::gradual_form(),
                        ));
                    }

                    // If we ended up with an `Unknown` type here, it almost certainly means
                    // that we already emitted an error elsewhere
                    Type::Dynamic(_) => {
                        return Ok(Type::paramspec_value_callable(db, Parameters::unknown()));
                    }

                    _ => {}
                }
            }

            _ => {}
        }

        if let Some(builder) = self.context.report_lint(&INVALID_TYPE_ARGUMENTS, expr) {
            builder.into_diagnostic(
                "Type argument for `ParamSpec` must be either \
                    a list of types, `ParamSpec`, `Concatenate`, or `...`",
            );
        }

        Err(())
    }

    /// Infer a subscription and report failures while preserving their recovery types.
    pub(super) fn infer_subscript_expression_types(
        &self,
        subscript: &ast::ExprSubscript,
        value_ty: Type<'db>,
        slice_ty: Type<'db>,
        expr_context: ExprContext,
    ) -> Result<Type<'db>, Type<'db>> {
        let env = self.program_environment();
        let db = self.db();

        if let Some(origin) = match value_ty {
            Type::SpecialForm(SpecialFormType::Generic) => Some(LegacyGenericOrigin::Generic),
            Type::SpecialForm(SpecialFormType::Protocol) => Some(LegacyGenericOrigin::Protocol),
            _ => None,
        } {
            let arguments = if let ast::Expr::Tuple(tuple) = subscript.slice.as_ref() {
                &*tuple.elts
            } else {
                std::slice::from_ref(subscript.slice.as_ref())
            };
            let has_invalid_unpack_argument = arguments.iter().any(|argument| {
                self.type_expression_flags(argument)
                    .contains(TypeExpressionFlags::INVALID_UNPACK)
            });
            let is_unpacked_typevartuple = |argument: &ast::Expr| {
                let operand = match argument {
                    ast::Expr::Starred(starred) => &*starred.value,
                    ast::Expr::Subscript(subscript)
                        if self.expression_type(&subscript.value)
                            == Type::SpecialForm(SpecialFormType::Unpack) =>
                    {
                        &*subscript.slice
                    }
                    _ => return false,
                };
                let argument_ty = self.expression_type(argument);
                let operand_ty = self.expression_type(operand);
                matches!(
                    argument_ty,
                    Type::TypeVar(typevar) if typevar.is_typevartuple(db)
                ) || matches!(
                    argument_ty.exact_tuple_instance_spec(db).as_deref(),
                    Some(Tuple::Variable(variable))
                        if variable.variable().typevartuple().is_some()
                ) || matches!(
                    operand_ty,
                    Type::NominalInstance(instance)
                        if matches!(
                            instance.known_class(db),
                            Some(KnownClass::TypeVarTuple | KnownClass::ExtensionsTypeVarTuple)
                        )
                )
            };
            // A tuple type can preserve only one variable segment, so count unpacked
            // `TypeVarTuple`s before the argument tuple is lowered to its type.
            let has_multiple_typevartuple_arguments = arguments
                .iter()
                .filter(|argument| is_unpacked_typevartuple(argument))
                .nth(1)
                .is_some();
            if has_multiple_typevartuple_arguments {
                let error = SubscriptError::new(
                    Type::unknown(),
                    SubscriptErrorKind::MultipleTypeVarTuples { origin },
                );
                error.report_diagnostics(&self.context, subscript);
                return Err(error.result_type());
            }
            if has_invalid_unpack_argument {
                let error = SubscriptError::new(
                    Type::unknown(),
                    SubscriptErrorKind::InvalidLegacyGenericArgument {
                        origin,
                        argument_ty: Type::SpecialForm(SpecialFormType::Unpack),
                    },
                );
                error.report_diagnostics(&self.context, subscript);
                return Err(error.result_type());
            }
        }

        // Special typing forms for which subscriptions are context-dependent are parsed here,
        // outside of `Type::subscript`, which is a pure function that doesn't depend on the
        // semantic index or any context-dependent state.
        let subscript_result = match value_ty {
            Type::SpecialForm(SpecialFormType::Generic) => infer_legacy_generic_subscript(
                db,
                env,
                self.index,
                self.scope().file_scope_id(db),
                self.typevar_binding_context,
                slice_ty,
                LegacyGenericOrigin::Generic,
                KnownInstanceType::SubscriptedGeneric,
            ),
            Type::SpecialForm(SpecialFormType::Protocol) => infer_legacy_generic_subscript(
                db,
                env,
                self.index,
                self.scope().file_scope_id(db),
                self.typevar_binding_context,
                slice_ty,
                LegacyGenericOrigin::Protocol,
                KnownInstanceType::SubscriptedProtocol,
            ),
            Type::SpecialForm(SpecialFormType::Concatenate) => {
                // TODO: Add proper support for `Concatenate`
                let mut variables = FxOrderSet::default();
                slice_ty.bind_and_find_all_legacy_typevars(
                    db,
                    env,
                    self.typevar_binding_context,
                    &mut variables,
                );
                Ok(
                    GenericContext::try_from_typevar_instances(db, env, variables)
                        .map_or(Type::unknown(), |context| {
                            Type::Dynamic(DynamicType::UnknownGeneric(context))
                        }),
                )
            }
            _ => value_ty.subscript(db, env, slice_ty, expr_context),
        };

        if let Ok(Type::KnownInstance(
            KnownInstanceType::SubscriptedGeneric(Some(context))
            | KnownInstanceType::SubscriptedProtocol(Some(context)),
        )) = subscript_result
            && let Some(arguments) = subscript.slice.as_tuple_expr()
        {
            check_no_default_after_typevar_tuple(
                &self.context,
                context.variables(db).zip(&arguments.elts),
                |(param, arg)| {
                    param
                        .is_typevartuple(db)
                        .then(|| (param.name(db), arg.range()))
                },
                |(param, arg)| {
                    (param.kind(db) == TypeVarKind::LegacyTypeVar
                        && param.typevar(db).default_type(db, env).is_some())
                    .then(|| (param.name(db), arg.range()))
                },
            );
        }

        subscript_result.map_err(|error| {
            error.report_diagnostics(&self.context, subscript);
            error.result_type()
        })
    }

    pub(super) fn infer_slice_expression(&mut self, slice: &ast::ExprSlice) -> Type<'db> {
        let db = self.db();
        let env = self.program_environment();
        let ast::ExprSlice {
            range: _,
            node_index: _,
            lower,
            upper,
            step,
        } = slice;

        let ty_lower = self.infer_optional_expression(lower.as_deref(), TypeContext::default());
        let ty_upper = self.infer_optional_expression(upper.as_deref(), TypeContext::default());
        let ty_step = self.infer_optional_expression(step.as_deref(), TypeContext::default());

        KnownClass::Slice.to_specialized_instance(
            db,
            env,
            &[
                ty_lower.unwrap_or_else(|| Type::none(db, env)),
                ty_upper.unwrap_or_else(|| Type::none(db, env)),
                ty_step.unwrap_or_else(|| Type::none(db, env)),
            ],
        )
    }

    /// Validate a subscript assignment of the form `object[key] = rhs_value`.
    pub(super) fn validate_subscript_assignment(
        &mut self,
        target: &ast::ExprSubscript,
        rhs_value: &ast::Expr,
        object_ty: Type<'db>,
        infer_slice_ty: &mut dyn FnMut(&mut Self, TypeContext<'db>) -> Type<'db>,
        infer_rhs_value: &mut dyn FnMut(&mut Self, TypeContext<'db>) -> Type<'db>,
    ) -> bool {
        let env = self.program_environment();
        let ast::ExprSubscript {
            range: _,
            node_index: _,
            value: object,
            slice,
            ctx: _,
        } = target;

        let db = self.db();

        self.store_typed_dict_key_expected_type(slice, object_ty);

        let is_valid_assignment = self.validate_subscript_assignment_impl(
            target,
            None,
            object_ty,
            infer_slice_ty,
            rhs_value,
            infer_rhs_value,
            true,
        );

        // Record the constraints for the object of the subscript assignment, if the object is an
        // unannotated collection initializer.
        if is_valid_assignment
            && let Some(collection_def) = self.index.unannotated_collection_initializer(object)
            && let Some((class_literal, _)) = object_ty.class_specialization(db, env)
        {
            let identity_instance =
                Type::instance(db, env, class_literal.identity_specialization(db));
            let collection_generic_context = class_literal.generic_context(db);

            let ast_arguments = [
                ArgOrKeyword::Arg(&target.slice),
                ArgOrKeyword::Arg(rhs_value),
            ];

            let mut call_arguments = CallArguments::positional([Type::unknown(), Type::unknown()]);

            if let Place::Defined(DefinedPlace {
                ty: dunder_callable,
                definedness: boundness,
                ..
            }) = identity_instance
                .member_lookup_with_policy(
                    db,
                    env,
                    "__setitem__",
                    MemberLookupPolicy::NO_INSTANCE_FALLBACK,
                )
                .place
            {
                let identity_bindings = dunder_callable
                    .bindings(db, env)
                    .match_parameters(db, env, &call_arguments)
                    // Perform inference against the type variables on the receiver's generic context.
                    .with_generic_context(db, collection_generic_context);

                let call_result = self
                    .speculate_without_diagnostics()
                    .infer_and_check_argument_types(
                        ArgumentsIter::synthesized(&ast_arguments),
                        &mut call_arguments,
                        &mut |builder, (_, expr, tcx)| {
                            // TODO: The argument types have already been inferred and stored in `call_arguments`.
                            // However, `object` would have been inferred to a be a collection with `Divergent`
                            // element types, meaning the type context for a given argument, by which the inferred
                            // type is keyed, may not be the same as the type context we get here. It is not immediately
                            // clear how to retrieve those types, and so we just re-infer the argument expressions
                            // for simplicity.
                            builder.infer_maybe_standalone_expression(expr, tcx)
                        },
                        identity_bindings,
                        TypeContext::default(),
                    );

                if let Ok(inferred) = call_result
                    && boundness == Definedness::AlwaysDefined
                {
                    let identity_bindings = inferred.into_bindings();
                    for call_specialization in identity_bindings
                        .iter_flat()
                        .flat_map(CallableBinding::matching_overloads)
                        .filter_map(|(_, identity_overload)| {
                            identity_overload.merged_specialization(db)
                        })
                    {
                        // Record the constraints on the receiver's generic context formed by
                        // the arguments to this dunder call.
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

        is_valid_assignment
    }

    #[expect(clippy::too_many_arguments)]
    fn validate_subscript_assignment_impl(
        &mut self,
        target: &ast::ExprSubscript,
        full_object_ty: Option<&SubscriptedType<'db>>,
        object_ty: Type<'db>,
        infer_slice_ty: &mut dyn FnMut(&mut Self, TypeContext<'db>) -> Type<'db>,
        rhs_value_node: &ast::Expr,
        infer_rhs_value: &mut dyn FnMut(&mut Self, TypeContext<'db>) -> Type<'db>,
        emit_diagnostic: bool,
    ) -> bool {
        let env = self.program_environment();
        let db = self.db();

        let receiver = SubscriptedType::new(object_ty);
        let attach_original_type_info = |diagnostic: &mut LintDiagnosticGuard| {
            if let Some(full_object_ty) = full_object_ty {
                diagnostic.info(full_object_ty.note(db, env));
            }
        };

        // Aliases must use the same union and TypedDict checks as their underlying types.
        match object_ty.resolve_type_alias(db) {
            Type::Union(union) => {
                let mut infer_slice_ty = MultiInferenceGuard::new(infer_slice_ty);
                let mut infer_rhs_value = MultiInferenceGuard::new(infer_rhs_value);

                // Perform loud inference without type context, as there may be multiple
                // equally applicable type contexts for each union member.
                infer_slice_ty.infer_loud(self, TypeContext::default());
                infer_rhs_value.infer_loud(self, TypeContext::default());

                // Note that we use a loop here instead of .all(…) to avoid short-circuiting.
                // We need to keep iterating to emit all diagnostics.
                let mut valid = true;
                for element_ty in union.elements(db) {
                    valid &= self.validate_subscript_assignment_impl(
                        target,
                        full_object_ty.or(Some(&receiver)),
                        *element_ty,
                        &mut |builder, tcx| infer_slice_ty.infer_silent(builder, tcx),
                        rhs_value_node,
                        &mut |builder, tcx| infer_rhs_value.infer_silent(builder, tcx),
                        emit_diagnostic,
                    );
                }

                valid
            }

            Type::Intersection(intersection) => {
                let mut infer_slice_ty = MultiInferenceGuard::new(infer_slice_ty);
                let mut infer_rhs_value = MultiInferenceGuard::new(infer_rhs_value);

                let mut check_positive_elements = |emit_diagnostic_and_short_circuit| {
                    let mut valid = false;
                    for element_ty in intersection.positive_elements_or_object(db) {
                        valid |= self.validate_subscript_assignment_impl(
                            target,
                            full_object_ty.or(Some(&receiver)),
                            element_ty,
                            &mut |builder, tcx| infer_slice_ty.infer_silent(builder, tcx),
                            rhs_value_node,
                            &mut |builder, tcx| infer_rhs_value.infer_silent(builder, tcx),
                            emit_diagnostic_and_short_circuit,
                        );

                        if valid || emit_diagnostic_and_short_circuit {
                            // Otherwise, perform loud inference with the narrowed type context, or the
                            // type context of the first failing element.
                            infer_slice_ty.infer_loud(self, infer_slice_ty.last_tcx());
                            infer_rhs_value.infer_loud(self, infer_rhs_value.last_tcx());
                            break;
                        }
                    }

                    valid
                };

                // Perform an initial check of all elements. If the assignment is valid
                // for at least one element, we do not emit any diagnostics. Otherwise,
                // we re-run the check and emit a diagnostic on the first failing element.
                let valid = check_positive_elements(false);
                if !valid {
                    check_positive_elements(true);
                }

                valid
            }

            Type::EnumComplement(complement) => self.validate_subscript_assignment_impl(
                target,
                full_object_ty,
                complement.remaining_literal_union(db, env),
                infer_slice_ty,
                rhs_value_node,
                infer_rhs_value,
                emit_diagnostic,
            ),

            Type::TypedDict(typed_dict) => {
                // As an optimization, prevent calling `__setitem__` on (unions of) large `TypedDict`s, and
                // validate the assignment ourselves. This also allows us to emit better diagnostics.

                let mut valid = true;
                let slice_ty = infer_slice_ty(self, TypeContext::default());
                let Some(keys) = string_literal_values(db, slice_ty) else {
                    // Check if the key has a valid type. We only allow string literals, a union of string literals,
                    // or a dynamic type like `Any`. We can do this by checking assignability to `LiteralString`,
                    // but we need to exclude `LiteralString` itself. This check would technically allow weird key
                    // types like `LiteralString & Any` to pass, but it does not need to be perfect. We would just
                    // fail to provide the "can only be subscripted with a string literal key" hint in that case.

                    if slice_ty.is_dynamic() {
                        return true;
                    }

                    if slice_ty.is_assignable_to(db, env, KnownClass::Str.to_instance(db, env))
                        && let Some(expected_ty) = typed_dict.arbitrary_key_mutation_type(db, env)
                    {
                        let rhs_value_ty =
                            infer_rhs_value(self, TypeContext::preference(Some(expected_ty)));
                        if rhs_value_ty.is_assignable_to(db, env, expected_ty) {
                            return true;
                        }

                        if emit_diagnostic
                            && let Some(builder) = self
                                .context
                                .report_lint(&INVALID_ASSIGNMENT, rhs_value_node)
                        {
                            let mut diagnostic = builder.into_diagnostic(format_args!(
                                "Cannot assign value of type `{}` to key of type `{}` \
                                on TypedDict `{}`",
                                rhs_value_ty.display(db, env),
                                slice_ty.display(db, env),
                                object_ty.display(db, env),
                            ));
                            diagnostic.set_primary_annotation_message(format_args!(
                                "Expected value assignable to `{}`",
                                expected_ty.display(db, env)
                            ));
                            attach_original_type_info(&mut diagnostic);
                        }
                        return false;
                    }

                    let rhs_value_ty = infer_rhs_value(self, TypeContext::default());
                    let assigned_d = rhs_value_ty.display(db, env);
                    let value_d = object_ty.display(db, env);

                    if slice_ty.is_assignable_to(db, env, Type::literal_string())
                        && !slice_ty.is_equivalent_to(db, env, Type::literal_string())
                    {
                        if let Some(builder) = self
                            .context
                            .report_lint(&INVALID_ASSIGNMENT, target.slice.as_ref())
                        {
                            let mut diagnostic = builder.into_diagnostic(format_args!(
                                "Cannot assign value of type `{assigned_d}` to key of type `{}` \
                                on TypedDict `{value_d}`",
                                slice_ty.display(db, env)
                            ));
                            attach_original_type_info(&mut diagnostic);
                        }
                    } else {
                        // With explicit extra items, a string key reaches this branch if it might
                        // overwrite a read-only item. Keep that error under `invalid-typed-dict-key`.
                        // A closed TypedDict with no writable fields also has no valid destination.
                        let openness = typed_dict.openness(db);
                        let lint = if openness.explicit_extra_items().is_some()
                            || (openness.is_closed()
                                && typed_dict
                                    .items(db)
                                    .values()
                                    .all(TypedDictField::is_read_only))
                        {
                            &INVALID_TYPED_DICT_KEY
                        } else {
                            typed_dict_subscript_key_lint(&self.context, slice_ty)
                        };
                        if let Some(builder) = self.context.report_lint(lint, &*target.slice) {
                            let mut diagnostic = builder.into_diagnostic(format_args!(
                                "TypedDict `{value_d}` can only be subscripted \
                                with a string literal key, got key of type `{}`.",
                                slice_ty.display(db, env)
                            ));
                            attach_original_type_info(&mut diagnostic);
                        }
                    }

                    return false;
                };

                // We may need to infer the value multiple times for distinct keys.
                let mut key_count = 0;
                let mut infer_rhs_value = MultiInferenceGuard::new(infer_rhs_value);

                for key in keys {
                    // Infer the value with type context.
                    let item = typed_dict.item(db, key);
                    let value_ty = infer_rhs_value.infer_silent(
                        self,
                        TypeContext::preference(item.as_ref().map(|item| item.declared_ty)),
                    );

                    if item.is_some() {
                        key_count += 1;
                    }
                    valid &= TypedDictKeyAssignment {
                        context: &self.context,
                        typed_dict,
                        full_object_ty: full_object_ty.map(|receiver| receiver.ty),
                        key,
                        value_ty,
                        typed_dict_node: target.value.as_ref().into(),
                        key_node: target.slice.as_ref().into(),
                        value_node: rhs_value_node.into(),
                        assignment_kind: TypedDictAssignmentKind::Subscript,
                        emit_diagnostic,
                    }
                    .validate();
                }

                // Perform loud inference with type context if there is a single key.
                if key_count == 1 {
                    infer_rhs_value.infer_loud(self, infer_rhs_value.last_tcx());
                } else {
                    infer_rhs_value.infer_loud(self, TypeContext::default());
                }

                valid
            }

            _ => {
                let ast_arguments = [
                    ArgOrKeyword::Arg(&target.slice),
                    ArgOrKeyword::Arg(rhs_value_node),
                ];

                let mut call_arguments =
                    CallArguments::positional([Type::unknown(), Type::unknown()]);

                let mut infer_argument_ty =
                    |builder: &mut Self, (argument_index, _, tcx): ArgExpr<'db, '_>| {
                        match argument_index {
                            0 => infer_slice_ty(builder, tcx),
                            1 => infer_rhs_value(builder, tcx),
                            _ => unreachable!(),
                        }
                    };

                let Err(call_dunder_err) = self.infer_and_try_call_dunder(
                    object_ty,
                    "__setitem__",
                    MemberLookupPolicy::NO_INSTANCE_FALLBACK,
                    ArgumentsIter::synthesized(&ast_arguments),
                    &mut call_arguments,
                    &mut infer_argument_ty,
                    TypeContext::default(),
                ) else {
                    return true;
                };

                match call_dunder_err {
                    CallDunderError::PossiblyUnbound { .. } => {
                        if emit_diagnostic
                            && let Some(builder) = self
                                .context
                                .report_lint(&POSSIBLY_MISSING_IMPLICIT_CALL, target)
                        {
                            let mut diagnostic = builder.into_diagnostic(format_args!(
                                "Method `__setitem__` of type `{}` may be missing",
                                object_ty.display(db, env),
                            ));
                            attach_original_type_info(&mut diagnostic);
                        }
                        false
                    }
                    CallDunderError::CallError(call_error_kind, bindings, _) => {
                        let slice_ty = bindings.type_for_argument(&call_arguments, 0);
                        let rhs_value_ty = bindings.type_for_argument(&call_arguments, 1);

                        match call_error_kind {
                            CallErrorKind::NotCallable => {
                                if emit_diagnostic
                                    && let Some(builder) =
                                        self.context.report_lint(&NOT_CALLABLE, target)
                                {
                                    let mut diagnostic = builder.into_diagnostic(format_args!(
                                        "Method `__setitem__` of type `{}` is not callable \
                                             on object of type `{}`",
                                        bindings.callable_type().display(db, env),
                                        object_ty.display(db, env),
                                    ));
                                    attach_original_type_info(&mut diagnostic);
                                }
                            }
                            CallErrorKind::BindingError => {
                                if let Some(typed_dict) = object_ty.as_typed_dict() {
                                    if let Some(key) = slice_ty.as_string_literal() {
                                        let key = key.value(db);
                                        TypedDictKeyAssignment {
                                            context: &self.context,
                                            typed_dict,
                                            full_object_ty: full_object_ty
                                                .map(|receiver| receiver.ty),
                                            key,
                                            value_ty: rhs_value_ty,
                                            typed_dict_node: target.value.as_ref().into(),
                                            key_node: target.slice.as_ref().into(),
                                            value_node: rhs_value_node.into(),
                                            assignment_kind: TypedDictAssignmentKind::Subscript,
                                            emit_diagnostic: true,
                                        }
                                        .validate();
                                    }
                                } else {
                                    if emit_diagnostic
                                        && let Some(builder) = self.context.report_lint(
                                            &INVALID_ASSIGNMENT,
                                            target.range.cover(rhs_value_node.range()),
                                        )
                                    {
                                        let settings =
                                            DisplaySettings::from_possibly_ambiguous_types(
                                                db,
                                                env,
                                                [rhs_value_ty, object_ty, slice_ty],
                                            );
                                        let assigned_d =
                                            rhs_value_ty.display_with(db, env, settings.clone());
                                        let object_d =
                                            object_ty.display_with(db, env, settings.clone());

                                        let mut diagnostic = builder.into_diagnostic(format_args!(
                                            "Invalid subscript assignment with key of type `{}` \
                                            and value of type `{assigned_d}` \
                                            on object of type `{object_d}`",
                                            slice_ty.display_with(db, env, settings),
                                        ));

                                        // Special diagnostic for dictionaries
                                        if let Some([expected_key_ty, expected_value_ty]) =
                                            object_ty
                                                .known_specialization(db, env, KnownClass::Dict)
                                                .map(|s| s.types(db))
                                        {
                                            if !slice_ty.is_assignable_to(db, env, *expected_key_ty)
                                            {
                                                diagnostic.annotate(
                                                    self.context
                                                        .secondary(target.slice.as_ref())
                                                        .message(format_args!(
                                                            "Expected key of type `{}`, got `{}`",
                                                            expected_key_ty.display(db, env),
                                                            slice_ty.display(db, env),
                                                        )),
                                                );
                                            }

                                            if !rhs_value_ty.is_assignable_to(
                                                db,
                                                env,
                                                *expected_value_ty,
                                            ) {
                                                diagnostic.annotate(
                                                    self.context.secondary(rhs_value_node).message(
                                                        format_args!(
                                                            "Expected value of type `{}`, got `{}`",
                                                            expected_value_ty.display(db, env),
                                                            rhs_value_ty.display(db, env),
                                                        ),
                                                    ),
                                                );
                                            }
                                        }

                                        attach_original_type_info(&mut diagnostic);
                                    }
                                }
                            }
                            CallErrorKind::PossiblyNotCallable => {
                                if emit_diagnostic
                                    && let Some(builder) =
                                        self.context.report_lint(&NOT_CALLABLE, target)
                                {
                                    let mut diagnostic = builder.into_diagnostic(format_args!(
                                        "Method `__setitem__` of type `{}` may not be callable \
                                        on object of type `{}`",
                                        bindings.callable_type().display(db, env),
                                        object_ty.display(db, env),
                                    ));
                                    attach_original_type_info(&mut diagnostic);
                                }
                            }
                        }
                        false
                    }
                    CallDunderError::MethodNotAvailable => {
                        if emit_diagnostic
                            && let Some(builder) =
                                self.context.report_lint(&INVALID_ASSIGNMENT, target)
                        {
                            let mut diagnostic = builder.into_diagnostic(format_args!(
                                "Cannot assign to a subscript on an object of type `{}`",
                                object_ty.display(db, env),
                            ));
                            attach_original_type_info(&mut diagnostic);

                            // If it's a user-defined class, suggest adding a `__setitem__` method.
                            if object_ty
                                .as_nominal_instance()
                                .and_then(|instance| {
                                    instance.class(db, env).static_class_literal(db)
                                })
                                .and_then(|class_literal| {
                                    let file = class_literal.program_file(db);
                                    file_to_module(db, file.resolver_file(db))
                                })
                                .and_then(|module| module.search_path(db))
                                .is_some_and(ty_module_resolver::SearchPath::is_first_party)
                            {
                                diagnostic.help(format_args!(
                                    "Consider adding a `__setitem__` method to `{}`.",
                                    object_ty.display(db, env),
                                ));
                            } else {
                                diagnostic.info(format_args!(
                                    "`{}` does not have a `__setitem__` method.",
                                    object_ty.display(db, env),
                                ));
                            }
                        }
                        false
                    }
                }
            }
        }
    }

    /// Validate a subscript deletion of the form `del object[key]`.
    fn validate_subscript_deletion(
        &self,
        target: &ast::ExprSubscript,
        object_ty: Type<'db>,
        slice_ty: Type<'db>,
    ) {
        self.validate_subscript_deletion_impl(target, None, object_ty, slice_ty);
    }

    fn validate_subscript_deletion_impl(
        &self,
        target: &'ast ast::ExprSubscript,
        full_object_ty: Option<&SubscriptedType<'db>>,
        object_ty: Type<'db>,
        slice_ty: Type<'db>,
    ) {
        let env = self.program_environment();
        let db = self.db();

        let receiver = SubscriptedType::new(object_ty);
        let attach_original_type_info = |diagnostic: &mut LintDiagnosticGuard| {
            if let Some(full_object_ty) = full_object_ty {
                diagnostic.info(full_object_ty.note(db, env));
            }
        };

        match object_ty {
            Type::Union(union) => {
                for element_ty in union.elements(db) {
                    self.validate_subscript_deletion_impl(
                        target,
                        full_object_ty.or(Some(&receiver)),
                        *element_ty,
                        slice_ty,
                    );
                }
            }

            Type::Intersection(intersection) => {
                // Check if any positive element supports deletion
                let positive = intersection.positive(db);
                let mut any_valid = false;
                for element_ty in positive {
                    if self.can_delete_subscript(*element_ty, slice_ty) {
                        any_valid = true;
                        break;
                    }
                }

                // If none are valid, emit a diagnostic for the first failing element
                if !any_valid && let Some(element_ty) = positive.first() {
                    self.validate_subscript_deletion_impl(
                        target,
                        full_object_ty.or(Some(&receiver)),
                        *element_ty,
                        slice_ty,
                    );
                }
            }

            Type::EnumComplement(complement) => self.validate_subscript_deletion_impl(
                target,
                full_object_ty,
                complement.remaining_literal_union(db, env),
                slice_ty,
            ),

            _ => {
                if let Type::TypedDict(typed_dict) = object_ty {
                    // Known undeclared keys can only refer to explicit extra items, so they can be
                    // deleted whenever those items are mutable. An arbitrary string key could
                    // instead refer to any declared field, so deletion is only safe when all
                    // possible fields are optional and mutable.
                    let can_delete_extra_literals = typed_dict
                        .explicit_extra_items(db)
                        .is_some_and(|extra_items| !extra_items.is_read_only())
                        && string_literal_values(db, slice_ty).is_some_and(|mut literals| {
                            literals.all(|literal| !typed_dict.items(db).contains_key(literal))
                        });
                    let can_delete_arbitrary_key =
                        slice_ty.is_assignable_to(db, env, KnownClass::Str.to_instance(db, env))
                            && typed_dict.supports_arbitrary_key_deletion(db);
                    if can_delete_extra_literals || can_delete_arbitrary_key {
                        return;
                    }
                }

                let Err(err) = object_ty.try_call_dunder(
                    db,
                    env,
                    "__delitem__",
                    CallArguments::positional([slice_ty]),
                    TypeContext::default(),
                ) else {
                    return;
                };

                match err {
                    CallDunderError::PossiblyUnbound { .. } => {
                        if let Some(builder) = self
                            .context
                            .report_lint(&POSSIBLY_MISSING_IMPLICIT_CALL, target)
                        {
                            let mut diagnostic = builder.into_diagnostic(format_args!(
                                "Method `__delitem__` of type `{}` may be missing",
                                object_ty.display(db, env),
                            ));
                            attach_original_type_info(&mut diagnostic);
                        }
                    }
                    CallDunderError::CallError(call_error_kind, bindings, _) => {
                        match call_error_kind {
                            CallErrorKind::NotCallable => {
                                if let Some(builder) =
                                    self.context.report_lint(&NOT_CALLABLE, target)
                                {
                                    let mut diagnostic = builder.into_diagnostic(format_args!(
                                        "Method `__delitem__` of type `{}` \
                                        is not callable on object of type `{}`",
                                        bindings.callable_type().display(db, env),
                                        object_ty.display(db, env),
                                    ));
                                    attach_original_type_info(&mut diagnostic);
                                }
                            }
                            CallErrorKind::BindingError => {
                                // For deletions of string literal keys on `TypedDict`, provide
                                // a more detailed diagnostic.
                                if let Some(typed_dict) = object_ty.as_typed_dict() {
                                    if let Some(string_literal) = slice_ty.as_string_literal() {
                                        let key = string_literal.value(db);
                                        let items = typed_dict.items(db);

                                        if let Some(field) = items.get(key) {
                                            // Key exists but is read-only or required (i.e.,
                                            // can't be deleted).
                                            report_cannot_delete_typed_dict_key(
                                                &self.context,
                                                (&*target.slice).into(),
                                                typed_dict,
                                                key,
                                                Some(field),
                                                if field.is_read_only() {
                                                    TypedDictDeleteErrorKind::ReadOnlyKey
                                                } else {
                                                    TypedDictDeleteErrorKind::RequiredKey
                                                },
                                            );
                                        } else if typed_dict
                                            .explicit_extra_items(db)
                                            .is_some_and(TypedDictExtraItems::is_read_only)
                                        {
                                            report_cannot_delete_typed_dict_key(
                                                &self.context,
                                                (&*target.slice).into(),
                                                typed_dict,
                                                key,
                                                None,
                                                TypedDictDeleteErrorKind::ReadOnlyExtraItem,
                                            );
                                        } else {
                                            // Key doesn't exist.
                                            report_cannot_delete_typed_dict_key(
                                                &self.context,
                                                (&*target.slice).into(),
                                                typed_dict,
                                                key,
                                                None,
                                                TypedDictDeleteErrorKind::UnknownKey,
                                            );
                                        }
                                    } else {
                                        // Non-string-literal key on `TypedDict`.
                                        if let Some(builder) =
                                            self.context.report_lint(&INVALID_ARGUMENT_TYPE, target)
                                        {
                                            let mut diagnostic =
                                                builder.into_diagnostic(format_args!(
                                                    "Method `__delitem__` of type `{}` \
                                                    cannot be called with key of type \
                                                    `{}` on object of type `{}`",
                                                    bindings.callable_type().display(db, env),
                                                    slice_ty.display(db, env),
                                                    object_ty.display(db, env),
                                                ));
                                            attach_original_type_info(&mut diagnostic);
                                        }
                                    }
                                } else {
                                    // Non-`TypedDict` object
                                    if let Some(builder) =
                                        self.context.report_lint(&INVALID_ARGUMENT_TYPE, target)
                                    {
                                        let mut diagnostic = builder.into_diagnostic(format_args!(
                                            "Method `__delitem__` of type `{}` cannot \
                                            be called with key of type `{}` on \
                                            object of type `{}`",
                                            bindings.callable_type().display(db, env),
                                            slice_ty.display(db, env),
                                            object_ty.display(db, env),
                                        ));
                                        attach_original_type_info(&mut diagnostic);
                                    }
                                }
                            }
                            CallErrorKind::PossiblyNotCallable => {
                                if let Some(builder) =
                                    self.context.report_lint(&NOT_CALLABLE, target)
                                {
                                    let mut diagnostic = builder.into_diagnostic(format_args!(
                                        "Method `__delitem__` of type `{}` may not be \
                                        callable on object of type `{}`",
                                        bindings.callable_type().display(db, env),
                                        object_ty.display(db, env),
                                    ));
                                    attach_original_type_info(&mut diagnostic);
                                }
                            }
                        }
                    }
                    CallDunderError::MethodNotAvailable => {
                        report_not_subscriptable(&self.context, target, object_ty, "__delitem__");
                    }
                }
            }
        }
    }

    /// Check if a type supports subscript deletion (has `__delitem__`).
    fn can_delete_subscript(&self, object_ty: Type<'db>, slice_ty: Type<'db>) -> bool {
        let db = self.db();
        object_ty
            .try_call_dunder(
                db,
                self.program_environment(),
                "__delitem__",
                CallArguments::positional([slice_ty]),
                TypeContext::default(),
            )
            .is_ok()
    }

    /// Infer the contents of `Annotated[T, metadata, ...]` for value, type, and annotation
    /// expressions. The first argument supplies the type and any annotation qualifiers;
    /// metadata is checked as ordinary expressions and does not affect the returned type.
    ///
    /// Type and annotation callers use this result directly. The value-expression caller
    /// wraps it in an `Annotated` object type.
    ///
    /// Return `None` if there is no first argument, so value inference can distinguish a
    /// missing type from a type that infers to `Unknown`.
    pub(super) fn parse_subscription_of_annotated_special_form<T>(
        &mut self,
        subscript: &ast::ExprSubscript,
        infer_first_argument: impl FnOnce(&mut Self, &ast::Expr) -> T,
    ) -> Option<T> {
        let slice = &*subscript.slice;
        let arguments = match slice {
            ast::Expr::Tuple(tuple) => tuple.elts.as_slice(),
            argument => std::slice::from_ref(argument),
        };

        if arguments.len() < 2 {
            report_invalid_arguments_to_annotated(&self.context, subscript);
        }

        let Some((first_argument, metadata)) = arguments.split_first() else {
            self.infer_expression(slice, TypeContext::default());
            return None;
        };

        let previous_in_type_alias = self
            .context
            .inference_flags
            .replace(InferenceFlags::IN_TYPE_ALIAS, false);
        for metadata_element in metadata {
            self.infer_expression(metadata_element, TypeContext::default());
        }
        self.context
            .inference_flags
            .set(InferenceFlags::IN_TYPE_ALIAS, previous_in_type_alias);

        Some(infer_first_argument(self, first_argument))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum LegacyGenericContextError<'db> {
    /// It's invalid to subscript `Generic` or `Protocol` with this type.
    InvalidArgument(Type<'db>),
    /// It's invalid to subscript `Generic` or `Protocol` with a variadic tuple type.
    /// We should emit a diagnostic for this, but we don't yet.
    VariadicTupleArguments,
    /// A duplicate typevar was provided.
    DuplicateTypevar(&'db str),
    /// A `TypeVarTuple` was provided but not unpacked.
    ///
    /// The generic context is available when the argument is a bound `TypeVarTuple` and is used
    /// to avoid cascading errors during recovery.
    TypeVarTupleMustBeUnpacked(Option<GenericContext<'db>>),
}

/// Validate the type arguments to `Generic[...]` or `Protocol[...]`, returning
/// either the resulting [`GenericContext`] or a [`SubscriptError`].
#[expect(clippy::too_many_arguments)]
fn infer_legacy_generic_subscript<'db>(
    db: &'db dyn Db,
    env: &ProgramEnvironment<'db>,
    index: &'db SemanticIndex<'db>,
    file_scope_id: FileScopeId,
    typevar_binding_context: Option<Definition<'db>>,
    slice_ty: Type<'db>,
    origin: LegacyGenericOrigin,
    wrap_ok: impl FnOnce(Option<GenericContext<'db>>) -> KnownInstanceType<'db>,
) -> Result<Type<'db>, SubscriptError<'db>> {
    match legacy_generic_class_context(
        db,
        env,
        index,
        file_scope_id,
        typevar_binding_context,
        slice_ty,
    ) {
        Ok(context) => Ok(Type::KnownInstance(wrap_ok(context))),
        Err(LegacyGenericContextError::InvalidArgument(argument_ty)) => Err(SubscriptError::new(
            Type::unknown(),
            SubscriptErrorKind::InvalidLegacyGenericArgument {
                origin,
                argument_ty,
            },
        )),
        Err(LegacyGenericContextError::DuplicateTypevar(typevar_name)) => Err(SubscriptError::new(
            Type::unknown(),
            SubscriptErrorKind::DuplicateTypevar {
                origin,
                typevar_name,
            },
        )),
        Err(LegacyGenericContextError::TypeVarTupleMustBeUnpacked(generic_context)) => {
            Err(SubscriptError::new(
                generic_context.map_or(Type::unknown(), |generic_context| {
                    Type::KnownInstance(wrap_ok(Some(generic_context)))
                }),
                SubscriptErrorKind::TypeVarTupleNotUnpacked { origin },
            ))
        }
        Err(LegacyGenericContextError::VariadicTupleArguments) => Ok(Type::unknown()),
    }
}

/// Parse the type arguments to `Generic[...]` or `Protocol[...]` and validate
/// that each argument is a type variable.
fn legacy_generic_class_context<'db>(
    db: &'db dyn Db,
    env: &ProgramEnvironment<'db>,
    index: &'db SemanticIndex<'db>,
    file_scope_id: FileScopeId,
    typevar_binding_context: Option<Definition<'db>>,
    typevars: Type<'db>,
) -> Result<Option<GenericContext<'db>>, LegacyGenericContextError<'db>> {
    let typevars_class_tuple_spec = typevars.exact_tuple_instance_spec(db);

    let unpacked_typevars;
    let typevars = if let Some(tuple_spec) = typevars_class_tuple_spec.as_deref() {
        match tuple_spec {
            Tuple::Fixed(typevars) => typevars.elements_slice(),
            Tuple::Variable(variable) => {
                if let VariableSegment::TypeVarTuple(typevartuple) = variable.variable() {
                    unpacked_typevars = variable
                        .iter_prefix_elements()
                        .chain(std::iter::once(Type::TypeVar(typevartuple)))
                        .chain(variable.iter_suffix_elements())
                        .collect::<Vec<_>>();
                    &unpacked_typevars
                } else {
                    return Err(LegacyGenericContextError::VariadicTupleArguments);
                }
            }
        }
    } else {
        std::slice::from_ref(&typevars)
    };

    let mut validated_typevars = FxOrderSet::default();
    for ty in typevars {
        let argument_ty = *ty;
        if let Type::KnownInstance(KnownInstanceType::TypeVar(typevar)) = argument_ty {
            let bound = bind_typevar(db, index, file_scope_id, typevar_binding_context, typevar)
                .ok_or(LegacyGenericContextError::InvalidArgument(argument_ty))?;
            if bound.is_typevartuple(db) {
                validated_typevars.insert(bound);
                return Err(LegacyGenericContextError::TypeVarTupleMustBeUnpacked(Some(
                    GenericContext::from_typevar_instances(db, env, validated_typevars),
                )));
            }
            if !validated_typevars.insert(bound) {
                return Err(LegacyGenericContextError::DuplicateTypevar(
                    typevar.name(db),
                ));
            }
        } else if let Type::TypeVar(bound) = argument_ty
            && bound.is_typevartuple(db)
        {
            if !validated_typevars.insert(bound) {
                return Err(LegacyGenericContextError::DuplicateTypevar(bound.name(db)));
            }
        } else if let Type::NominalInstance(instance) = argument_ty
            && matches!(
                instance.known_class(db),
                Some(KnownClass::TypeVarTuple | KnownClass::ExtensionsTypeVarTuple)
            )
        {
            return Err(LegacyGenericContextError::TypeVarTupleMustBeUnpacked(None));
        } else {
            return Err(LegacyGenericContextError::InvalidArgument(argument_ty));
        }
    }
    Ok(GenericContext::try_from_typevar_instances(
        db,
        env,
        validated_typevars,
    ))
}
