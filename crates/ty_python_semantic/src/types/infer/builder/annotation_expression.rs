use ruff_python_ast as ast;
use ruff_python_ast::helpers::is_dotted_name;
use ruff_text_size::TextRange;
use ty_python_core::definition::Definition;

use super::{DeferredExpressionState, TypeInferenceBuilder};
use crate::place::TypeOrigin;
use crate::types::diagnostic::{INVALID_TYPE_FORM, REDUNDANT_FINAL_CLASSVAR};
use crate::types::infer::builder::InferenceFlags;
use crate::types::infer::{AnnotationQualifiers, nearest_enclosing_class};
use crate::types::string_annotation::parse_string_annotation;
use crate::types::{
    DeclaredType, SpecialFormType, Type, TypeContext, TypeQualifier, TypeQualifiers, todo_type,
};

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
enum AnnotationContext {
    /// Only the outermost expression can be a PEP 613 type alias declaration.
    Assignment,
    NestedInAssignment,
    Other,
}

impl AnnotationContext {
    fn nested(self) -> Self {
        match self {
            Self::Assignment | Self::NestedInAssignment => Self::NestedInAssignment,
            Self::Other => Self::Other,
        }
    }
}

/// The semantic result of inferring an annotation and the type stored for its expression node.
struct AnnotationExpressionInference<'db> {
    /// The type and qualifiers that the annotation contributes to the declaration.
    annotation_ty: DeclaredType<'db>,
    /// The type exposed for the annotation expression itself, including to IDE features.
    expression_ty: Type<'db>,
}

impl<'db> AnnotationExpressionInference<'db> {
    fn new(annotation_ty: DeclaredType<'db>) -> Self {
        Self {
            expression_ty: annotation_ty.inner_type_or_unknown(),
            annotation_ty,
        }
    }

    fn with_expression_type(annotation_ty: DeclaredType<'db>, expression_ty: Type<'db>) -> Self {
        Self {
            annotation_ty,
            expression_ty,
        }
    }
}

/// Annotation expressions.
impl<'db> TypeInferenceBuilder<'db, '_> {
    /// Infer the type of an annotation expression with the given [`DeferredExpressionState`].
    pub(super) fn infer_annotation_expression(
        &mut self,
        annotation: &ast::Expr,
        deferred_state: DeferredExpressionState,
    ) -> DeclaredType<'db> {
        self.infer_annotation_expression_inner(annotation, deferred_state, AnnotationContext::Other)
    }

    /// Infer the type of an annotation expression with the given [`DeferredExpressionState`],
    /// allowing a PEP 613 `typing.TypeAlias` annotation.
    pub(super) fn infer_assignment_annotation(
        &mut self,
        annotation: &ast::Expr,
        deferred_state: DeferredExpressionState,
    ) -> DeclaredType<'db> {
        self.infer_annotation_expression_inner(
            annotation,
            deferred_state,
            AnnotationContext::Assignment,
        )
    }

    fn infer_annotation_expression_inner(
        &mut self,
        annotation: &ast::Expr,
        deferred_state: DeferredExpressionState,
        context: AnnotationContext,
    ) -> DeclaredType<'db> {
        // `DeferredExpressionState::InStringAnnotation` takes precedence over other deferred states.
        // However, if it's not a stringified annotation, we must still ensure that annotation expressions
        // are always deferred in stub files.
        let state = if deferred_state.in_string_annotation() {
            deferred_state
        } else if self.in_stub() {
            DeferredExpressionState::Deferred
        } else {
            deferred_state
        };

        let previous_deferred_state = self.replace_deferred_state(state);
        let previous_check_unbound_typevars = self
            .context
            .inference_flags
            .replace(InferenceFlags::CHECK_UNBOUND_TYPEVARS, true);
        let annotation_ty = self.infer_annotation_expression_impl(annotation, context);
        self.context.inference_flags.set(
            InferenceFlags::CHECK_UNBOUND_TYPEVARS,
            previous_check_unbound_typevars,
        );
        self.deferred_state = previous_deferred_state;
        annotation_ty
    }

    /// Implementation of [`infer_annotation_expression`].
    ///
    /// [`infer_annotation_expression`]: TypeInferenceBuilder::infer_annotation_expression
    fn infer_annotation_expression_impl(
        &mut self,
        annotation: &ast::Expr,
        context: AnnotationContext,
    ) -> DeclaredType<'db> {
        fn infer_name_or_attribute<'db>(
            reference: (Type<'db>, Option<Definition<'db>>),
            annotation: &ast::Expr,
            builder: &mut TypeInferenceBuilder<'db, '_>,
            context: AnnotationContext,
        ) -> AnnotationExpressionInference<'db> {
            let (ty, definition) = reference;
            let special_case = match ty {
                Type::SpecialForm(special_form) => match special_form {
                    SpecialFormType::TypeQualifier(qualifier) => {
                        let inner = match qualifier {
                            TypeQualifier::InitVar
                            | TypeQualifier::ReadOnly
                            | TypeQualifier::NotRequired
                            | TypeQualifier::Required => {
                                if let Some(builder) =
                                    builder.context.report_lint(&INVALID_TYPE_FORM, annotation)
                                {
                                    builder.into_diagnostic(format_args!(
                                        "`{}` may not be used without a type argument",
                                        qualifier.name(),
                                    ));
                                }
                                Some(Type::unknown())
                            }
                            TypeQualifier::ClassVar | TypeQualifier::Final => None,
                        };

                        Some(DeclaredType::new(
                            inner,
                            TypeOrigin::Declared,
                            TypeQualifiers::from(qualifier),
                        ))
                    }
                    SpecialFormType::TypeAlias if context == AnnotationContext::Assignment => {
                        Some(DeclaredType::from_type(ty))
                    }
                    _ => None,
                },
                // Conditional import of `typing.TypeAlias` or `typing_extensions.TypeAlias` on a
                // Python version where the former doesn't exist.
                Type::Union(union)
                    if context == AnnotationContext::Assignment
                        && union.elements(builder.db()).iter().all(|ty| {
                            matches!(
                                ty,
                                Type::SpecialForm(SpecialFormType::TypeAlias) | Type::Dynamic(_)
                            )
                        }) =>
                {
                    Some(DeclaredType::from_type(Type::SpecialForm(
                        SpecialFormType::TypeAlias,
                    )))
                }
                _ => None,
            };

            let annotation_ty = special_case.unwrap_or_else(|| {
                DeclaredType::from_type(
                    builder.infer_name_or_attribute_type_expression(ty, definition, annotation),
                )
            });

            if matches!(
                ty,
                Type::SpecialForm(SpecialFormType::TypeQualifier(TypeQualifier::Final))
            ) {
                AnnotationExpressionInference::with_expression_type(annotation_ty, ty)
            } else {
                AnnotationExpressionInference::new(annotation_ty)
            }
        }

        let mut class_var_range = None;
        // https://typing.python.org/en/latest/spec/annotations.html#grammar-token-expression-grammar-annotation_expression
        let inferred = match annotation {
            // String annotations: https://typing.python.org/en/latest/spec/annotations.html#string-annotations
            ast::Expr::StringLiteral(string) => AnnotationExpressionInference::new(
                self.infer_string_annotation_expression(string, context.nested()),
            ),

            ast::Expr::Attribute(attribute) => {
                if !is_dotted_name(annotation) {
                    return DeclaredType::from_type(self.infer_type_expression(annotation));
                }
                match attribute.ctx {
                    ast::ExprContext::Load => infer_name_or_attribute(
                        self.infer_type_expression_reference(annotation),
                        annotation,
                        self,
                        context,
                    ),
                    ast::ExprContext::Invalid => {
                        AnnotationExpressionInference::new(DeclaredType::from_type(Type::unknown()))
                    }
                    ast::ExprContext::Store | ast::ExprContext::Del => {
                        AnnotationExpressionInference::new(DeclaredType::from_type(todo_type!(
                            "Attribute expression annotation in Store/Del context"
                        )))
                    }
                }
            }

            ast::Expr::Name(name) => match name.ctx {
                ast::ExprContext::Load => infer_name_or_attribute(
                    self.infer_type_expression_reference(annotation),
                    annotation,
                    self,
                    context,
                ),
                ast::ExprContext::Invalid => {
                    AnnotationExpressionInference::new(DeclaredType::from_type(Type::unknown()))
                }
                ast::ExprContext::Store | ast::ExprContext::Del => {
                    AnnotationExpressionInference::new(DeclaredType::from_type(todo_type!(
                        "Name expression annotation in Store/Del context"
                    )))
                }
            },

            ast::Expr::Subscript(subscript @ ast::ExprSubscript { value, slice, .. }) => {
                if !is_dotted_name(value) {
                    return DeclaredType::from_type(self.infer_type_expression(annotation));
                }

                let slice = &**slice;
                let (value_ty, definition) = self.infer_type_expression_reference(value);
                let value_ty = self.finish_expression_type(value, value_ty, TypeContext::default());

                let annotation_ty = match value_ty {
                    Type::SpecialForm(special_form) => match special_form {
                        SpecialFormType::Annotated => self
                            .parse_subscription_of_annotated_special_form(
                                subscript,
                                |builder, argument| {
                                    builder.infer_annotation_expression_impl(
                                        argument,
                                        context.nested(),
                                    )
                                },
                            )
                            .unwrap_or_else(|| DeclaredType::from_type(Type::unknown())),
                        SpecialFormType::TypeQualifier(qualifier) => {
                            let arguments = if let ast::Expr::Tuple(tuple) = slice {
                                &*tuple.elts
                            } else {
                                std::slice::from_ref(slice)
                            };
                            let type_and_qualifiers = if let [argument] = arguments {
                                let type_and_qualifiers = self
                                    .infer_annotation_expression_impl(argument, context.nested());

                                // Emit a diagnostic if ClassVar and Final are combined in a class where
                                // Final already implies the semantics of ClassVar. Dataclasses and
                                // protocols treat an unqualified Final declaration as an instance
                                // attribute, so the combination is meaningful in those classes.
                                let classvar_and_final = match qualifier {
                                    TypeQualifier::Final => type_and_qualifiers
                                        .qualifiers
                                        .contains(TypeQualifiers::CLASS_VAR),
                                    TypeQualifier::ClassVar => type_and_qualifiers
                                        .qualifiers
                                        .contains(TypeQualifiers::FINAL),
                                    _ => false,
                                };
                                if classvar_and_final
                                    && nearest_enclosing_class(self.db(), self.index, self.scope())
                                        .is_none_or(|class| {
                                            !class.is_dataclass_like(self.db())
                                                && !class.is_protocol(self.db())
                                        })
                                    && let Some(builder) = self
                                        .context
                                        .report_lint(&REDUNDANT_FINAL_CLASSVAR, subscript)
                                {
                                    builder.into_diagnostic(format_args!(
                                        "`Combining `ClassVar` and `Final` is redundant"
                                    ));
                                }

                                if qualifier == TypeQualifier::ClassVar
                                    && let Some(ty) = type_and_qualifiers.inner_type()
                                {
                                    if context == AnnotationContext::Other {
                                        self.check_class_var_type(ty, subscript.range);
                                    } else {
                                        // Inspecting a protocol can request the declaration we
                                        // are inferring, e.g. `min: ClassVar[Date]` on `Date`.
                                        class_var_range = Some(subscript.range);
                                    }
                                }

                                // Reject nested `Required`/`NotRequired`, e.g.
                                // `Required[Required[int]]` or `Required[NotRequired[int]]`.
                                if matches!(
                                    qualifier,
                                    TypeQualifier::Required | TypeQualifier::NotRequired
                                ) && type_and_qualifiers.qualifiers.intersects(
                                    TypeQualifiers::REQUIRED | TypeQualifiers::NOT_REQUIRED,
                                ) && let Some(builder) =
                                    self.context.report_lint(&INVALID_TYPE_FORM, subscript)
                                {
                                    builder.into_diagnostic(format_args!(
                                        "`{qualifier}` cannot be nested inside \
                                        `Required` or `NotRequired`",
                                    ));
                                }

                                type_and_qualifiers.with_qualifier(TypeQualifiers::from(qualifier))
                            } else {
                                for element in arguments {
                                    self.infer_annotation_expression_impl(
                                        element,
                                        context.nested(),
                                    );
                                }
                                if let Some(builder) =
                                    self.context.report_lint(&INVALID_TYPE_FORM, subscript)
                                {
                                    let num_arguments = arguments.len();
                                    builder.into_diagnostic(format_args!(
                                        "Type qualifier `{qualifier}` expected exactly 1 \
                                        argument, got {num_arguments}",
                                    ));
                                }
                                DeclaredType::from_type(Type::unknown())
                            };
                            if slice.is_tuple_expr() {
                                self.store_expression_type(
                                    slice,
                                    type_and_qualifiers.inner_type_or_unknown(),
                                );
                            }
                            type_and_qualifiers
                        }
                        _ => {
                            DeclaredType::from_type(self.infer_subscript_type_expression_no_store(
                                subscript, slice, value_ty, definition,
                            ))
                        }
                    },
                    _ => DeclaredType::from_type(self.infer_subscript_type_expression_no_store(
                        subscript, slice, value_ty, definition,
                    )),
                };

                AnnotationExpressionInference::new(annotation_ty)
            }

            // Fallback to `infer_type_expression_no_store` for everything else
            type_expr => AnnotationExpressionInference::new(DeclaredType::from_type(
                self.infer_type_expression_no_store(type_expr),
            )),
        };

        let AnnotationExpressionInference {
            annotation_ty,
            expression_ty,
        } = inferred;
        self.store_expression_type(annotation, expression_ty);
        let flags = annotation_ty.qualifiers();
        if !flags.is_empty() {
            self.qualifiers.insert(
                annotation.into(),
                AnnotationQualifiers {
                    flags,
                    class_var_range,
                },
            );
        }

        annotation_ty
    }

    pub(super) fn check_class_var_type(&self, ty: Type<'db>, range: TextRange) {
        if ty.has_non_self_typevar(self.db(), self.program_environment())
            && let Some(builder) = self.context.report_lint(&INVALID_TYPE_FORM, range)
        {
            builder.into_diagnostic("`ClassVar` cannot contain type variables");
        }
    }

    /// Infer the type of a string annotation expression.
    fn infer_string_annotation_expression(
        &mut self,
        string: &ast::ExprStringLiteral,
        context: AnnotationContext,
    ) -> DeclaredType<'db> {
        match parse_string_annotation(&self.context, self.inference_flags(), string) {
            Some(parsed) => {
                self.string_annotations
                    .insert(ruff_python_ast::ExprRef::StringLiteral(string).into());
                // String annotations are always evaluated in the deferred context.
                self.infer_annotation_expression_inner(
                    parsed.expr(),
                    DeferredExpressionState::InStringAnnotation(
                        self.enclosing_node_key(string.into()),
                    ),
                    context,
                )
            }
            None => DeclaredType::from_type(Type::unknown()),
        }
    }
}
