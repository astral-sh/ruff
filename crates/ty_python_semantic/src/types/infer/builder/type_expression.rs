use std::cell::LazyCell;

use itertools::{Either, Itertools};
use ruff_db::diagnostic::{Annotation, Diagnostic, Span, SubDiagnostic, SubDiagnosticSeverity};
use ruff_db::parsed::{parsed_module, parsed_string_annotation};
use ruff_db::source::source_text;
use ruff_diagnostics::{Edit, Fix};
use ruff_python_ast::find_node::covering_node;
use ruff_python_ast::helpers::{any_over_expr, is_dotted_name};
use ruff_python_ast::name::{Name, UnqualifiedName};
use ruff_python_ast::token::parenthesized_range;
use ruff_python_ast::visitor::transformer::Transformer;
use ruff_python_ast::{self as ast, PythonVersion};
use ruff_python_edits::{QuoteRewriter, quoted_type_expression};
use ruff_source_file::LineRanges;
use ruff_text_size::{Ranged, TextRange};
use ty_module_resolver::KnownModule;

use super::{DeferredExpressionState, InferenceRegion, TypeInferenceBuilder};
use crate::types::call::CallArguments;
use crate::types::diagnostic::{
    self, CYCLIC_TYPE_ALIAS_DEFINITION, EXPERIMENTAL_SYNTAX, INVALID_INIT_TYPE_VARIABLE,
    INVALID_TYPE_FORM, NOT_SUBSCRIPTABLE, UNBOUND_TYPE_VARIABLE, UNSUPPORTED_OPERATOR,
    report_invalid_argument_number_to_special_form, report_invalid_arguments_to_callable,
    report_invalid_concatenate_last_arg, report_missing_type_arguments,
    report_unsupported_binary_operation,
};
use crate::types::infer::legacy_type_alias::{
    TypeExpressionAssignment, non_alias_assignment, type_expression_assignment,
};
use crate::types::infer::{
    CyclicTypeAliasError, InferenceFlags, LegacyTypeAliasInference, TypeExpressionFlags,
    infer_legacy_type_alias, legacy_type_alias_parameters, non_alias_type_expression_diagnostics,
};
use crate::types::signatures::{ConcatenateTail, Signature};
use crate::types::special_form::{AliasSpec, LegacyStdlibAlias};
use crate::types::string_annotation::parse_string_annotation;
use crate::types::tuple::{TupleSpec, TupleSpecBuilder, TupleType};
use ty_python_core::definition::{Definition, DefinitionKind};
use ty_python_core::scope::ScopeKind;

use crate::types::{
    BindingContext, CallableType, DynamicType, GenericContext, IntersectionBuilder,
    IntersectionType, InvalidTypeExpression, KnownClass, KnownInstanceType, LintDiagnosticGuard,
    Parameter, Parameters, SpecialFormType, SubclassOfType, Type, TypeCheckDiagnostics,
    TypeContext, TypeFormType, TypeGuardType, TypeIsType, TypeMapping, TypeVarKind, UnionBuilder,
    UnionType, any_over_type, binding_type, todo_type,
};
use crate::{
    Db, FxOrderSet, ProgramEnvironment, SemanticModel,
    add_inferred_python_version_hint_to_diagnostic, stylist,
};

/// The type an annotation denotes and, when valid in the enclosing `|`'s context, its runtime value.
/// For example, `bool | int` denotes `int` but evaluates to a union object.
struct InferredUnionOperand<'db> {
    annotation: Type<'db>,
    runtime_value: Option<Type<'db>>,
    /// The original legacy alias definition, following imports and assignments like `B = A`.
    alias_definition: Option<Definition<'db>>,
}

/// Whether to infer the union's runtime value for an enclosing `|` to reuse.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum UnionInference {
    AnnotationOnly,
    AnnotationAndRuntimeValue,
}

/// An unsupported `|` operation, with each operand's runtime type and alias definition, if any.
#[derive(Debug)]
struct UnsupportedUnionOperation<'db, 'expr> {
    binary: &'expr ast::ExprBinOp,
    left: (Type<'db>, Option<Definition<'db>>),
    right: (Type<'db>, Option<Definition<'db>>),
}

enum LegacyTypeAliasReference<'db> {
    Alias(Type<'db>, Option<GenericContext<'db>>),
    /// The definition is invalid as a type alias, and its use has been rejected.
    Invalid,
    /// Use ordinary value-to-type conversion, including recovery for invalid type arguments.
    ValueFallback,
}

/// Type expressions
impl<'db> TypeInferenceBuilder<'db, '_> {
    fn legacy_type_alias_reference(
        &mut self,
        value_ty: Type<'db>,
        assignment: Option<TypeExpressionAssignment<'db>>,
        reference: &ast::Expr,
    ) -> LegacyTypeAliasReference<'db> {
        let db = self.db();
        let Some(alias_definition) = assignment.and_then(|assignment| assignment.alias) else {
            return LegacyTypeAliasReference::ValueFallback;
        };
        let definition = alias_definition.definition;
        let parameters = legacy_type_alias_parameters(db, definition);
        let inference = infer_legacy_type_alias(db, definition, parameters);
        // Preserve cycle errors even when recovery removes every recursive reference. Both
        // runtime-value inference and enclosing aliases need the fallback type to converge.
        let ty = inference.ty.unwrap_or_else(|error| error.fallback_type);

        // An ordinary assignment whose value is not a valid type expression remains a
        // variable. Keep recursive recovery types, which can preserve useful structure even
        // when part of an alias is invalid, and validate PEP 613 aliases at their definitions.
        if alias_definition.is_implicit
            && inference.ty.is_ok()
            && inference.context.has_invalid_type_form
            && !any_over_type(db, self.program_environment(), ty, false, |ty| {
                matches!(ty, Type::Recursive(_))
            })
        {
            // Reject an invalid definition before converting its runtime value to a type.
            // For example, `Number = 1 + 2` is invalid because of its right-hand side,
            // independently of the resulting `Literal[3]` value. Generic subscriptions with
            // invalid arguments, such as `list[1]`, can still recover as `list[Unknown]`.
            return if self.reject_non_alias_reference(value_ty, Some(definition), reference) {
                LegacyTypeAliasReference::Invalid
            } else {
                LegacyTypeAliasReference::ValueFallback
            };
        }
        if inference.context.has_invalid_type_form {
            self.context.mark_invalid_type_form();
        }

        // Diagnostics and suppression usage belong to the file defining the alias.
        if definition.program_file(db) == self.program_file()
            && self.context.should_collect_diagnostics()
        {
            self.legacy_aliases.insert(definition);
        }
        LegacyTypeAliasReference::Alias(ty, parameters)
    }

    /// Infer the value type and optional source definition for an assignment such as
    /// `Forwarded = Items` or `Forwarded = module.Items`. The caller uses the definition to
    /// preserve the referenced alias's type parameters.
    ///
    /// `legacy_type_alias_definition` first tries `forwarding_alias_definition`. For a simple name,
    /// that lookup follows bindings without inferring their values, avoiding recursive alias
    /// cycles. When it cannot identify an alias, this method uses normal expression inference
    /// to account for conditional bindings, fallback scopes, and locally narrowed attributes.
    ///
    /// The returned type describes the referenced value, without conversion to the type it denotes
    /// or default specialization. Diagnostics are reported by ordinary assignment checking.
    pub(in crate::types::infer) fn finish_implicit_alias_reference(
        mut self,
        definition: Definition<'db>,
        value: &ast::Expr,
    ) -> (Type<'db>, Option<Definition<'db>>) {
        self.typevar_binding_context = Some(definition);
        self.context.inference_flags |=
            InferenceFlags::IN_TYPE_ALIAS | InferenceFlags::IN_TYPE_EXPRESSION;
        self.context.suppress_diagnostics();
        if self.in_stub() {
            self.replace_deferred_state(DeferredExpressionState::Deferred);
        }
        let reference = self.infer_type_expression_reference(value);
        self.context.defuse();
        reference
    }

    /// Infer an ordinary assignment's right-hand side as a type expression to explain
    /// why its value cannot be used as a type.
    ///
    /// For example, `Number = type(1)` is valid at runtime, but using `Number` as a type
    /// is invalid because the right-hand side is a call. The caller attaches the returned
    /// `invalid-type-form` diagnostics as subdiagnostics at that reference. Collect them
    /// even when the defining file is unchecked or suppresses diagnostics.
    pub(in crate::types::infer) fn finish_non_alias_type_expression_diagnostics(
        mut self,
        definition: Definition<'db>,
        value: &ast::Expr,
    ) -> TypeCheckDiagnostics {
        self.context.collect_type_expression_diagnostics();
        self.finish_legacy_type_alias(definition, value)
            .context
            .diagnostics
    }

    pub(in crate::types::infer) fn finish_legacy_type_alias(
        mut self,
        definition: Definition<'db>,
        value: &ast::Expr,
    ) -> LegacyTypeAliasInference<'db> {
        self.typevar_binding_context = Some(definition);
        self.context.inference_flags |= InferenceFlags::IN_TYPE_ALIAS;
        let ty = self.infer_type_expression(value);
        let db = self.db();
        let ty = if ty.has_unguarded_alias_cycle(db) {
            let target = match definition.kind(db) {
                DefinitionKind::Assignment(assignment) => Some(assignment.target(self.module())),
                DefinitionKind::AnnotatedAssignment(assignment) => {
                    Some(assignment.target(self.module()))
                }
                _ => None,
            };
            if let Some(name) = target.and_then(ast::Expr::as_name_expr)
                && let Some(diagnostic) = self
                    .context
                    .report_lint(&CYCLIC_TYPE_ALIAS_DEFINITION, value)
            {
                diagnostic.into_diagnostic(format_args!(
                    "Type alias `{}` has a circular definition",
                    name.id
                ));
            }
            Err(CyclicTypeAliasError { fallback_type: ty })
        } else {
            Ok(ty)
        };
        LegacyTypeAliasInference {
            ty,
            context: self.context.finish(),
            legacy_aliases: self.legacy_aliases.into_iter().collect(),
        }
    }

    const fn type_expression_context(&self) -> &'static str {
        self.inference_flags().type_expression_context()
    }

    /// Infer the type of a type expression.
    pub(super) fn infer_type_expression(&mut self, expression: &ast::Expr) -> Type<'db> {
        let ty = self.with_type_expression_context(|builder| {
            builder.infer_type_expression_no_store(expression)
        });
        self.store_expression_type(expression, ty);
        ty
    }

    fn with_type_expression_context<R>(&mut self, infer: impl FnOnce(&mut Self) -> R) -> R {
        let previous_deferred_state = self.deferred_state;
        let was_in_type_expression = self
            .inference_flags()
            .contains(InferenceFlags::IN_TYPE_EXPRESSION);
        let was_in_nested_type_expression = self
            .inference_flags()
            .contains(InferenceFlags::IN_NESTED_TYPE_EXPRESSION);
        let previously_in_nested_type_expression = self.context.inference_flags.replace(
            InferenceFlags::IN_NESTED_TYPE_EXPRESSION,
            was_in_type_expression || was_in_nested_type_expression,
        );
        let previously_in_type_expression = self
            .context
            .inference_flags
            .replace(InferenceFlags::IN_TYPE_EXPRESSION, true);

        // Annotation expressions are always deferred in stub files.
        if self.in_stub() {
            self.replace_deferred_state(DeferredExpressionState::Deferred);
        }

        let result = infer(self);
        self.deferred_state = previous_deferred_state;
        self.context.inference_flags.set(
            InferenceFlags::IN_NESTED_TYPE_EXPRESSION,
            previously_in_nested_type_expression,
        );
        self.context.inference_flags.set(
            InferenceFlags::IN_TYPE_EXPRESSION,
            previously_in_type_expression,
        );
        result
    }

    /// Similar to [`infer_type_expression`], but accepts a [`DeferredExpressionState`].
    ///
    /// [`infer_type_expression`]: TypeInferenceBuilder::infer_type_expression
    pub(super) fn infer_type_expression_with_state(
        &mut self,
        expression: &ast::Expr,
        deferred_state: DeferredExpressionState,
    ) -> Type<'db> {
        let previous_deferred_state = self.replace_deferred_state(deferred_state);
        let annotation_ty = self.infer_type_expression(expression);
        self.deferred_state = previous_deferred_state;
        annotation_ty
    }

    fn report_invalid_type_expression(
        &self,
        expression: impl Ranged,
        message: impl std::fmt::Display,
    ) -> Option<LintDiagnosticGuard<'_, '_>> {
        self.context
            .report_lint(&INVALID_TYPE_FORM, expression)
            .map(|builder| {
                diagnostic::add_type_expression_reference_link(builder.into_diagnostic(message))
            })
    }

    /// Resolve a type-expression reference once, retaining its source definition.
    pub(super) fn infer_type_expression_reference(
        &mut self,
        expression: &ast::Expr,
    ) -> (Type<'db>, Option<Definition<'db>>) {
        match expression {
            ast::Expr::Name(name) if name.ctx.is_load() => {
                self.infer_name_load_with_definition(name)
            }
            ast::Expr::Attribute(attribute) if attribute.ctx.is_load() => {
                let resolved = self.infer_attribute_load(attribute).unwrap_or_else(|ty| ty);
                (resolved.inner_type(), resolved.provenance().definition())
            }
            _ => (
                self.infer_expression(expression, TypeContext::default()),
                None,
            ),
        }
    }

    pub(super) fn infer_name_or_attribute_type_expression(
        &mut self,
        ty: Type<'db>,
        definition: Option<Definition<'db>>,
        annotation: &ast::Expr,
    ) -> Type<'db> {
        let assignment =
            definition.and_then(|definition| type_expression_assignment(self.db(), definition));
        self.infer_reference_type(ty, assignment, annotation)
    }

    /// Interpret a name or attribute as a type using its runtime value and the assignment
    /// resolved by the caller, if any.
    fn infer_reference_type(
        &mut self,
        ty: Type<'db>,
        assignment: Option<TypeExpressionAssignment<'db>>,
        annotation: &ast::Expr,
    ) -> Type<'db> {
        let db = self.db();
        let env = self.program_environment();
        match self.legacy_type_alias_reference(ty, assignment, annotation) {
            LegacyTypeAliasReference::Alias(alias, parameters) => {
                let specialization =
                    parameters.map(|params| params.default_specialization(db, None));
                let ty = alias.apply_optional_specialization(db, specialization);
                return self.check_type_variable_scope(annotation, ty);
            }
            LegacyTypeAliasReference::Invalid => return Type::unknown(),
            LegacyTypeAliasReference::ValueFallback => {}
        }
        if annotation.is_attribute_expr()
            && let Type::TypeVar(tvar) = ty
            && tvar.paramspec_attr(self.db()).is_some()
        {
            return ty;
        }
        let result = ty.default_specialize(db, env).in_type_expression(
            db,
            self.scope(),
            self.typevar_binding_context,
            self.inference_flags(),
        );
        let definition = assignment.map(|assignment| assignment.definition);
        // Do not add alias diagnostics when value-to-type conversion is still incomplete.
        if result.as_ref().is_ok_and(|result| !result.is_todo())
            && self.reject_non_alias_reference(ty, definition, annotation)
        {
            return Type::unknown();
        }
        report_missing_type_arguments(&self.context, ty, annotation);
        let result_ty = result.unwrap_or_else(|error| {
            let causes = self.find_non_alias_diagnostics(ty, definition);
            for invalid in error.invalid_expressions {
                if matches!(invalid, InvalidTypeExpression::InvalidBareTypeVarTuple(_)) {
                    self.store_type_expression_flags(
                        annotation,
                        TypeExpressionFlags::INVALID_BARE_TYPE_VAR_TUPLE,
                    );
                }
                let Some(builder) = self.context.report_lint(&INVALID_TYPE_FORM, annotation) else {
                    continue;
                };
                let reason = invalid.reason(db, env, self.inference_flags());
                let diagnostic = if let Some(causes) = causes {
                    let mut diagnostic = builder
                        .with_message_override(
                            Self::invalid_variable_type_expression_message(annotation),
                            &Self::invalid_type_alias_message(annotation),
                        )
                        .into_diagnostic(reason);
                    Self::add_non_alias_diagnostics(&mut diagnostic, causes);
                    diagnostic::add_type_expression_reference_link(diagnostic)
                } else {
                    builder.into_diagnostic(reason)
                };
                invalid.add_subdiagnostics(db, env, diagnostic, annotation);
            }
            error.fallback_type
        });
        self.check_type_variable_scope(annotation, result_ty)
    }

    fn reject_non_alias_reference(
        &mut self,
        ty: Type<'db>,
        definition: Option<Definition<'db>>,
        reference: &ast::Expr,
    ) -> bool {
        // Unknown and provisional cycle types may come from incomplete inference or an error.
        if !ty.is_unknown()
            && !ty.is_divergent()
            && definition
                .is_some_and(|definition| non_alias_assignment(self.db(), definition, ty).is_some())
        {
            if let Some(builder) = self.context.report_lint(&INVALID_TYPE_FORM, reference) {
                let causes = self.find_non_alias_diagnostics(ty, definition);
                let mut diagnostic = builder
                    .into_diagnostic(Self::invalid_variable_type_expression_message(reference));
                if let Some(causes) = causes {
                    diagnostic.info(Self::invalid_type_alias_message(reference));
                    Self::add_non_alias_diagnostics(&mut diagnostic, causes);
                }
                diagnostic::add_type_expression_reference_link(diagnostic);
            }
            return true;
        }
        false
    }

    fn invalid_variable_type_expression_message(reference: &ast::Expr) -> String {
        UnqualifiedName::from_expr(reference).map_or_else(
            || "Variable cannot be used as a type".to_owned(),
            |name| format!("Variable `{name}` cannot be used as a type"),
        )
    }

    fn invalid_type_alias_message(reference: &ast::Expr) -> String {
        UnqualifiedName::from_expr(reference).map_or_else(
            || "This variable is not a valid type alias".to_owned(),
            |name| format!("`{name}` is not a valid type alias"),
        )
    }

    /// Find diagnostics explaining why the referenced assignment is not a valid type alias.
    fn find_non_alias_diagnostics(
        &self,
        ty: Type<'db>,
        definition: Option<Definition<'db>>,
    ) -> Option<&'db TypeCheckDiagnostics> {
        // Explain the original definition once, without recursively expanding errors from
        // other variables mentioned in its right-hand side.
        if self.context.is_type_expression_explanation()
            || !self.context.is_lint_enabled(&INVALID_TYPE_FORM)
        {
            return None;
        }
        let definition = non_alias_assignment(self.db(), definition?, ty)?;
        let causes = non_alias_type_expression_diagnostics(self.db(), definition);
        (!causes.is_empty()).then_some(causes)
    }

    /// Attach the errors from the invalid definition as notes at the use site.
    fn add_non_alias_diagnostics(diagnostic: &mut Diagnostic, causes: &TypeCheckDiagnostics) {
        for cause in causes {
            let mut sub = SubDiagnostic::new(SubDiagnosticSeverity::Info, cause.headline_message());
            for annotation in cause.annotations() {
                sub.annotate(annotation.clone());
            }
            diagnostic.sub(sub);
        }
    }

    fn should_check_runtime_errors(&self, expression: impl Ranged) -> bool {
        !self.deferred_state.is_deferred()
            && !self.in_stub()
            && !self.is_in_type_checking_block(self.scope(), expression)
    }

    /// Infer the type of a type expression without storing the result.
    pub(super) fn infer_type_expression_no_store(&mut self, expression: &ast::Expr) -> Type<'db> {
        let db = self.db();
        let env = self.program_environment();
        let ignore_experimental_runtime_errors = |builder: &Self| {
            !builder.should_check_runtime_errors(expression)
                || matches!(builder.scope.scope(db).kind(), ScopeKind::TypeAlias)
        };

        // https://typing.python.org/en/latest/spec/annotations.html#grammar-token-expression-grammar-type_expression
        match expression {
            ast::Expr::Name(name) => match name.ctx {
                ast::ExprContext::Load => {
                    let (ty, definition) = self.infer_type_expression_reference(expression);
                    self.infer_name_or_attribute_type_expression(ty, definition, expression)
                }
                ast::ExprContext::Invalid => Type::unknown(),
                ast::ExprContext::Store | ast::ExprContext::Del => {
                    todo_type!("Name expression annotation in Store/Del context")
                }
            },

            ast::Expr::Attribute(attribute_expression) => {
                if is_dotted_name(expression) {
                    match attribute_expression.ctx {
                        ast::ExprContext::Load => {
                            let (ty, definition) = self.infer_type_expression_reference(expression);
                            self.infer_name_or_attribute_type_expression(ty, definition, expression)
                        }
                        ast::ExprContext::Invalid => Type::unknown(),
                        ast::ExprContext::Store | ast::ExprContext::Del => {
                            todo_type!("Attribute expression annotation in Store/Del context")
                        }
                    }
                } else {
                    if !self.in_string_annotation() {
                        self.infer_attribute_expression(attribute_expression);
                    }
                    self.report_invalid_type_expression(
                        expression,
                        format_args!(
                            "Only simple names, dotted names and subscripts \
                            can be used in {}s",
                            self.type_expression_context()
                        ),
                    );
                    Type::unknown()
                }
            }

            ast::Expr::NoneLiteral(_literal) => Type::none(db, env),

            // https://typing.python.org/en/latest/spec/annotations.html#string-annotations
            ast::Expr::StringLiteral(string) => self.infer_string_type_expression(string),

            ast::Expr::Subscript(subscript) => {
                let ast::ExprSubscript {
                    value,
                    slice,
                    ctx: _,
                    range: _,
                    node_index: _,
                } = subscript;

                if is_dotted_name(value) {
                    let (value_ty, definition) = self.infer_type_expression_reference(value);
                    let value_ty =
                        self.finish_expression_type(value, value_ty, TypeContext::default());
                    // Preserve the flag for another `Unpack` so that nested unpacking emits a
                    // diagnostic. Other subscripts are no longer the direct unpack operand.
                    let previously_in_unpack_type_argument =
                        if value_ty == Type::SpecialForm(SpecialFormType::Unpack) {
                            None
                        } else {
                            Some(
                                self.context
                                    .inference_flags
                                    .replace(InferenceFlags::IN_UNPACK_TYPE_ARGUMENT, false),
                            )
                        };
                    let ty = self.infer_subscript_type_expression_no_store(
                        subscript, slice, value_ty, definition,
                    );
                    if let Some(previously_in_unpack_type_argument) =
                        previously_in_unpack_type_argument
                    {
                        self.context.inference_flags.set(
                            InferenceFlags::IN_UNPACK_TYPE_ARGUMENT,
                            previously_in_unpack_type_argument,
                        );
                    }
                    ty
                } else {
                    if !self.in_string_annotation() {
                        self.infer_expression(value, TypeContext::default());
                        self.infer_expression(slice, TypeContext::default());
                    }
                    self.report_invalid_type_expression(
                        expression,
                        format_args!(
                            "Only simple names and dotted names can be subscripted in {}s",
                            self.type_expression_context()
                        ),
                    );
                    Type::unknown()
                }
            }

            ast::Expr::BinOp(binary) => {
                match binary.op {
                    // PEP-604 unions are okay, e.g., `int | str`
                    ast::Operator::BitOr if self.should_check_runtime_errors(binary) => {
                        // A fix for an inner `|` quotes the whole chain. Wait until we've
                        // inferred every operand so we know which strings in later
                        // operands are forward references too.
                        let mut errors = Vec::new();
                        let union = self.infer_eager_union_type_expression(
                            binary,
                            UnionInference::AnnotationOnly,
                            &mut errors,
                        );
                        if !errors.is_empty() {
                            self.report_unsupported_union_operations(binary, &errors);
                        }
                        union.annotation
                    }
                    ast::Operator::BitOr => {
                        let left = self.infer_type_expression(&binary.left);
                        let right = self.infer_type_expression(&binary.right);
                        UnionType::from_two_elements_leave_aliases(db, env, left, right)
                    }
                    ast::Operator::BitAnd => {
                        if let Some(builder) =
                            self.context.report_lint(&EXPERIMENTAL_SYNTAX, binary)
                        {
                            builder.into_diagnostic("Intersection type syntax is experimental");
                        }

                        let left_ty = self.infer_type_expression(&binary.left);
                        let right_ty = self.infer_type_expression(&binary.right);

                        if !ignore_experimental_runtime_errors(self) {
                            // Infer the operands as values to report the types used by the runtime
                            // operation rather than their interpretation as type expressions.
                            let mut speculative_builder = self.speculate_without_diagnostics();
                            let left_value = speculative_builder
                                .infer_expression(&binary.left, TypeContext::default());
                            let right_value = speculative_builder
                                .infer_expression(&binary.right, TypeContext::default());
                            if Type::try_call_bin_op(
                                db,
                                env,
                                left_value,
                                ast::Operator::BitAnd,
                                right_value,
                            )
                            .is_err()
                            {
                                report_unsupported_binary_operation(
                                    &self.context,
                                    binary,
                                    left_value,
                                    right_value,
                                    ast::Operator::BitAnd,
                                );
                            }
                        }

                        IntersectionType::from_two_elements(db, env, left_ty, right_ty)
                    }
                    // anything else is an invalid annotation:
                    op => {
                        // Avoid inferring the types of invalid binary expressions that have been
                        // parsed from a string annotation, as they are not present in the semantic
                        // index.
                        if !self.in_string_annotation() {
                            self.infer_binary_expression(binary, TypeContext::default());
                        }
                        self.report_invalid_type_expression(
                            expression,
                            format_args!(
                                "Invalid binary operator `{}` in a {}",
                                op.as_str(),
                                self.type_expression_context()
                            ),
                        );
                        Type::unknown()
                    }
                }
            }

            // =====================================================================================
            // Forms which are invalid in the context of annotation expressions: we infer their
            // nested expressions as normal expressions, but the type of the top-level expression is
            // always `Type::unknown` in these cases.
            // =====================================================================================
            ast::Expr::BytesLiteral(bytes) => {
                if let Some(mut diagnostic) = self.report_invalid_type_expression(
                    expression,
                    format_args!(
                        "Bytes literals are not allowed in this context in a {}",
                        self.type_expression_context()
                    ),
                ) {
                    if let Some(single_element) = bytes.as_single_part_bytestring()
                        && let Ok(valid_string) = String::from_utf8(single_element.value.to_vec())
                    {
                        diagnostic.set_primary_annotation_message(format_args!(
                            "Did you mean `typing.Literal[b\"{valid_string}\"]`?"
                        ));
                        diagnostic::autofix_with_literal(
                            &self.context,
                            &mut diagnostic,
                            expression,
                        );
                    }
                }
                Type::unknown()
            }

            ast::Expr::NumberLiteral(ast::ExprNumberLiteral {
                value: ast::Number::Int(int),
                ..
            }) => {
                if let Some(mut diagnostic) = self.report_invalid_type_expression(
                    expression,
                    format_args!(
                        "Int literals are not allowed in this context in a {}",
                        self.type_expression_context()
                    ),
                ) {
                    if let Some(int) = int.as_i64() {
                        diagnostic.set_primary_annotation_message(format_args!(
                            "Did you mean `typing.Literal[{int}]`?"
                        ));
                        diagnostic::autofix_with_literal(
                            &self.context,
                            &mut diagnostic,
                            expression,
                        );
                    }
                }

                Type::unknown()
            }

            ast::Expr::NumberLiteral(ast::ExprNumberLiteral {
                value: ast::Number::Float(_),
                ..
            }) => {
                self.report_invalid_type_expression(
                    expression,
                    format_args!(
                        "Float literals are not allowed in {}s",
                        self.type_expression_context()
                    ),
                );
                Type::unknown()
            }

            ast::Expr::NumberLiteral(ast::ExprNumberLiteral {
                value: ast::Number::Complex { .. },
                ..
            }) => {
                self.report_invalid_type_expression(
                    expression,
                    format_args!(
                        "Complex literals are not allowed in {}s",
                        self.type_expression_context()
                    ),
                );
                Type::unknown()
            }

            ast::Expr::BooleanLiteral(bool_value) => {
                if let Some(mut diagnostic) = self.report_invalid_type_expression(
                    expression,
                    format_args!(
                        "Boolean literals are not allowed in this context in a {}",
                        self.type_expression_context()
                    ),
                ) {
                    diagnostic.set_primary_annotation_message(format_args!(
                        "Did you mean `typing.Literal[{}]`?",
                        if bool_value.value { "True" } else { "False" }
                    ));
                    diagnostic::autofix_with_literal(&self.context, &mut diagnostic, expression);
                }
                Type::unknown()
            }

            ast::Expr::List(list) => {
                if !self.in_string_annotation() {
                    self.infer_list_expression(list, TypeContext::default());
                }

                if let Some(mut diagnostic) = self.report_invalid_type_expression(
                    expression,
                    format_args!(
                        "List literals are not allowed in this context in a {}",
                        self.type_expression_context()
                    ),
                ) && let [single_element] = &*list.elts
                {
                    let mut speculative_builder = self.speculate_without_diagnostics();
                    let inner_type = speculative_builder.infer_type_expression(single_element);

                    if inner_type.is_hintable(self.db()) {
                        let hinted_type =
                            KnownClass::List.to_specialized_instance(db, env, &[inner_type]);

                        diagnostic.set_primary_annotation_message(format_args!(
                            "Did you mean `{}`?",
                            hinted_type.display(db, env),
                        ));
                    }

                    if !self.in_string_annotation()
                        && env.python_version(db) >= PythonVersion::PY39
                        && !single_element.is_starred_expr()
                        && !source_text(db, self.file()).contains_line_break(list.range())
                        && SemanticModel::new(db, self.program_file())
                            .definitely_has_builtin_binding("list", expression.into())
                    {
                        diagnostic.help("Replace with `list[...]`");
                        diagnostic.set_fix(Fix::unsafe_edit(Edit::insertion(
                            "list".to_string(),
                            expression.start(),
                        )));
                    }
                }
                Type::unknown()
            }

            ast::Expr::Tuple(tuple) => {
                if tuple.parenthesized {
                    if !self.in_string_annotation() {
                        for element in tuple {
                            self.infer_expression(element, TypeContext::default());
                        }
                    }

                    if let Some(mut diagnostic) = self.report_invalid_type_expression(
                        expression,
                        format_args!(
                            "Tuple literals are not allowed in this context in a {}",
                            self.type_expression_context()
                        ),
                    ) {
                        let mut speculative = self.speculate_without_diagnostics();
                        let inner_types: Vec<Type<'db>> = tuple
                            .elts
                            .iter()
                            .map(|element| speculative.infer_type_expression(element))
                            .collect();

                        if inner_types.iter().all(|ty| ty.is_hintable(self.db())) {
                            let hinted_type = Type::heterogeneous_tuple(db, env, inner_types);
                            diagnostic.set_primary_annotation_message(format_args!(
                                "Did you mean `{}`?",
                                hinted_type.display(db, env),
                            ));
                        }

                        if !self.in_string_annotation()
                            && !source_text(db, self.file()).contains_line_break(tuple.range())
                            && env.python_version(db) >= PythonVersion::PY39
                            && !tuple.elts.iter().any(ast::Expr::is_starred_expr)
                            && SemanticModel::new(db, self.program_file())
                                .definitely_has_builtin_binding("tuple", tuple.into())
                        {
                            diagnostic.help("Replace with `tuple[...]`");
                            if let (Some(first_elt), Some(last_elt)) =
                                (tuple.elts.first(), tuple.elts.last())
                            {
                                let first_range = parenthesized_range(
                                    first_elt.into(),
                                    tuple.into(),
                                    self.module().tokens(),
                                )
                                .unwrap_or(first_elt.range());
                                let last_range = parenthesized_range(
                                    last_elt.into(),
                                    tuple.into(),
                                    self.module().tokens(),
                                )
                                .unwrap_or(last_elt.range());
                                diagnostic.set_fix(Fix::unsafe_edits(
                                    Edit::range_replacement(
                                        "tuple[".to_string(),
                                        TextRange::new(tuple.start(), first_range.start()),
                                    ),
                                    [Edit::range_replacement(
                                        "]".to_string(),
                                        TextRange::new(last_range.end(), tuple.end()),
                                    )],
                                ));
                            } else {
                                diagnostic.set_fix(Fix::unsafe_edit(Edit::range_replacement(
                                    "tuple[()]".to_string(),
                                    tuple.range(),
                                )));
                            }
                        }
                    }
                } else {
                    for element in tuple {
                        self.infer_type_expression(element);
                    }
                }

                Type::unknown()
            }

            ast::Expr::BoolOp(bool_op) => {
                if !self.in_string_annotation() {
                    self.infer_boolean_expression(bool_op, TypeContext::default());
                }
                self.report_invalid_type_expression(
                    expression,
                    format_args!(
                        "Boolean operations are not allowed in {}s",
                        self.type_expression_context()
                    ),
                );
                Type::unknown()
            }

            ast::Expr::Named(named) => {
                if !self.in_string_annotation() {
                    self.infer_named_expression(named);
                }
                self.report_invalid_type_expression(
                    expression,
                    format_args!(
                        "Named expressions are not allowed in {}s",
                        self.type_expression_context()
                    ),
                );
                Type::unknown()
            }

            ast::Expr::UnaryOp(
                unary @ ast::ExprUnaryOp {
                    op: ast::UnaryOp::Invert,
                    operand,
                    ..
                },
            ) => {
                if let Some(builder) = self.context.report_lint(&EXPERIMENTAL_SYNTAX, unary) {
                    builder.into_diagnostic("Negation type syntax is experimental");
                }

                let operand_ty = self.infer_type_expression(operand);

                if !ignore_experimental_runtime_errors(self) {
                    let operand_value = self
                        .speculate_without_diagnostics()
                        .infer_expression(operand, TypeContext::default());
                    if let Err(error) = operand_value.try_call_dunder(
                        db,
                        env,
                        "__invert__",
                        CallArguments::none(),
                        TypeContext::default(),
                    ) {
                        self.report_unsupported_unary_operator(
                            unary,
                            ast::UnaryOp::Invert,
                            operand_value,
                            "__invert__",
                            Some(&error),
                        );
                    }
                }

                operand_ty.negate(db, env)
            }

            ast::Expr::UnaryOp(unary) => {
                if !self.in_string_annotation() {
                    self.infer_unary_expression(unary);
                }
                self.report_invalid_type_expression(
                    expression,
                    format_args!(
                        "Unary operations are not allowed in {}s",
                        self.type_expression_context()
                    ),
                );
                Type::unknown()
            }

            ast::Expr::Lambda(lambda_expression) => {
                if !self.in_string_annotation() {
                    self.infer_lambda_expression(lambda_expression, TypeContext::default());
                }
                self.report_invalid_type_expression(
                    expression,
                    format_args!(
                        "`lambda` expressions are not allowed in {}s",
                        self.type_expression_context()
                    ),
                );
                Type::unknown()
            }

            ast::Expr::If(if_expression) => {
                if !self.in_string_annotation() {
                    self.infer_if_expression(if_expression, TypeContext::default());
                }
                self.report_invalid_type_expression(
                    expression,
                    format_args!(
                        "`if` expressions are not allowed in {}s",
                        self.type_expression_context()
                    ),
                );
                Type::unknown()
            }

            ast::Expr::Dict(dict) => {
                if !self.in_string_annotation() {
                    self.infer_dict_expression(dict, TypeContext::default());
                }
                if let Some(mut diagnostic) = self.report_invalid_type_expression(
                    expression,
                    format_args!(
                        "Dict literals are not allowed in {}s",
                        self.type_expression_context()
                    ),
                ) && let [
                    ast::DictItem {
                        key: Some(key),
                        value,
                    },
                ] = &*dict.items
                {
                    let mut speculative = self.speculate_without_diagnostics();
                    let key_type = speculative.infer_type_expression(key);
                    let value_type = speculative.infer_type_expression(value);
                    if key_type.is_hintable(self.db()) && value_type.is_hintable(self.db()) {
                        let hinted_type = KnownClass::Dict.to_specialized_instance(
                            db,
                            env,
                            &[key_type, value_type],
                        );
                        diagnostic.set_primary_annotation_message(format_args!(
                            "Did you mean `{}`?",
                            hinted_type.display(db, env),
                        ));
                    }
                    if !self.in_string_annotation()
                        && env.python_version(db) >= PythonVersion::PY39
                        && !source_text(db, self.file()).contains_line_break(dict.range())
                        && SemanticModel::new(db, self.program_file())
                            .definitely_has_builtin_binding("dict", dict.into())
                    {
                        let key_range =
                            parenthesized_range(key.into(), dict.into(), self.module().tokens())
                                .unwrap_or(key.range());
                        let value_range =
                            parenthesized_range(value.into(), dict.into(), self.module().tokens())
                                .unwrap_or(value.range());
                        diagnostic.help("Replace with `dict[...]`");
                        diagnostic.set_fix(Fix::unsafe_edits(
                            Edit::range_replacement(
                                "dict[".to_string(),
                                TextRange::new(dict.start(), key_range.start()),
                            ),
                            [
                                Edit::range_replacement(
                                    ", ".to_string(),
                                    TextRange::new(key_range.end(), value_range.start()),
                                ),
                                Edit::range_replacement(
                                    "]".to_string(),
                                    TextRange::new(value_range.end(), dict.end()),
                                ),
                            ],
                        ));
                    }
                }
                Type::unknown()
            }

            ast::Expr::Set(set) => {
                if !self.in_string_annotation() {
                    self.infer_set_expression(set, TypeContext::default());
                }
                if let Some(mut diagnostic) = self.report_invalid_type_expression(
                    expression,
                    format_args!(
                        "Set literals are not allowed in {}s",
                        self.type_expression_context()
                    ),
                ) && let [single_element] = &*set.elts
                {
                    let mut speculative_builder = self.speculate_without_diagnostics();
                    let inner_type = speculative_builder.infer_type_expression(single_element);

                    if inner_type.is_hintable(self.db()) {
                        let hinted_type =
                            KnownClass::Set.to_specialized_instance(db, env, &[inner_type]);

                        diagnostic.set_primary_annotation_message(format_args!(
                            "Did you mean `{}`?",
                            hinted_type.display(db, env),
                        ));
                    }

                    if !self.in_string_annotation()
                        && env.python_version(db) >= PythonVersion::PY39
                        && !single_element.is_starred_expr()
                        && !source_text(db, self.file()).contains_line_break(set.range())
                        && SemanticModel::new(db, self.program_file())
                            .definitely_has_builtin_binding("set", set.into())
                    {
                        let element_range = parenthesized_range(
                            single_element.into(),
                            set.into(),
                            self.module().tokens(),
                        )
                        .unwrap_or(single_element.range());
                        diagnostic.help("Replace with `set[...]`");
                        diagnostic.set_fix(Fix::unsafe_edits(
                            Edit::range_replacement(
                                "set[".to_string(),
                                TextRange::new(set.start(), element_range.start()),
                            ),
                            [Edit::range_replacement(
                                "]".to_string(),
                                TextRange::new(element_range.end(), set.end()),
                            )],
                        ));
                    }
                }
                Type::unknown()
            }

            ast::Expr::DictComp(dictcomp) => {
                if !self.in_string_annotation() {
                    self.infer_dict_comprehension_expression(dictcomp, TypeContext::default());
                }
                self.report_invalid_type_expression(
                    expression,
                    format_args!(
                        "Dict comprehensions are not allowed in {}s",
                        self.type_expression_context()
                    ),
                );
                Type::unknown()
            }

            ast::Expr::ListComp(listcomp) => {
                if !self.in_string_annotation() {
                    self.infer_list_comprehension_expression(listcomp, TypeContext::default());
                }
                self.report_invalid_type_expression(
                    expression,
                    format_args!(
                        "List comprehensions are not allowed in {}s",
                        self.type_expression_context()
                    ),
                );
                Type::unknown()
            }

            ast::Expr::SetComp(setcomp) => {
                if !self.in_string_annotation() {
                    self.infer_set_comprehension_expression(setcomp, TypeContext::default());
                }
                self.report_invalid_type_expression(
                    expression,
                    format_args!(
                        "Set comprehensions are not allowed in {}s",
                        self.type_expression_context()
                    ),
                );
                Type::unknown()
            }

            ast::Expr::Generator(generator) => {
                if !self.in_string_annotation() {
                    self.infer_generator_expression(generator, TypeContext::default());
                }
                self.report_invalid_type_expression(
                    expression,
                    format_args!(
                        "Generator expressions are not allowed in {}s",
                        self.type_expression_context()
                    ),
                );
                Type::unknown()
            }

            ast::Expr::Await(await_expression) => {
                if !self.in_string_annotation() {
                    self.infer_await_expression(await_expression, TypeContext::default());
                }
                self.report_invalid_type_expression(
                    expression,
                    format_args!(
                        "`await` expressions are not allowed in {}s",
                        self.type_expression_context()
                    ),
                );
                Type::unknown()
            }

            ast::Expr::Yield(yield_expression) => {
                if !self.in_string_annotation() {
                    self.infer_yield_expression(yield_expression);
                }
                self.report_invalid_type_expression(
                    expression,
                    format_args!(
                        "`yield` expressions are not allowed in {}s",
                        self.type_expression_context()
                    ),
                );
                Type::unknown()
            }

            ast::Expr::YieldFrom(yield_from) => {
                if !self.in_string_annotation() {
                    self.infer_yield_from_expression(yield_from);
                }
                self.report_invalid_type_expression(
                    expression,
                    format_args!(
                        "`yield from` expressions are not allowed in {}s",
                        self.type_expression_context()
                    ),
                );
                Type::unknown()
            }

            ast::Expr::Compare(compare) => {
                if !self.in_string_annotation() {
                    self.infer_compare_expression(compare);
                }
                self.report_invalid_type_expression(
                    expression,
                    format_args!(
                        "Comparison expressions are not allowed in {}s",
                        self.type_expression_context()
                    ),
                );
                Type::unknown()
            }

            ast::Expr::Call(call_expr) => {
                if !self.in_string_annotation() {
                    self.infer_call_expression(call_expr, TypeContext::default());
                }
                self.report_invalid_type_expression(
                    expression,
                    format_args!(
                        "Function calls are not allowed in {}s",
                        self.type_expression_context()
                    ),
                );
                Type::unknown()
            }

            ast::Expr::FString(fstring) => {
                if !self.in_string_annotation() {
                    self.infer_fstring_expression(fstring);
                }
                self.report_invalid_type_expression(
                    expression,
                    format_args!(
                        "F-strings are not allowed in {}s",
                        self.type_expression_context(),
                    ),
                );
                Type::unknown()
            }

            ast::Expr::TString(tstring) => {
                if !self.in_string_annotation() {
                    self.infer_tstring_expression(tstring);
                }
                self.report_invalid_type_expression(
                    expression,
                    format_args!(
                        "T-strings are not allowed in {}s",
                        self.type_expression_context()
                    ),
                );
                Type::unknown()
            }

            ast::Expr::Slice(slice) => {
                if !self.in_string_annotation() {
                    self.infer_slice_expression(slice);
                }
                self.report_invalid_type_expression(
                    expression,
                    format_args!(
                        "Slices are not allowed in {}s",
                        self.type_expression_context()
                    ),
                );
                Type::unknown()
            }

            ast::Expr::IpyEscapeCommand(_) => {
                self.report_invalid_type_expression(
                    expression,
                    format_args!(
                        "IPython escape commands are not allowed in {}s",
                        self.type_expression_context()
                    ),
                );
                Type::unknown()
            }

            ast::Expr::EllipsisLiteral(_) => {
                self.report_invalid_type_expression(
                    expression,
                    format_args!(
                        "`...` is not allowed in this context in a {}",
                        self.type_expression_context(),
                    ),
                );
                Type::unknown()
            }

            ast::Expr::Starred(starred) => self.infer_starred_type_expression(starred),
        }
    }

    fn infer_eager_union_operand<'expr>(
        &mut self,
        expr: &'expr ast::Expr,
        errors: &mut Vec<UnsupportedUnionOperation<'db, 'expr>>,
    ) -> InferredUnionOperand<'db> {
        // Overload resolution can share expression inference that also needs diagnostics.
        // With a shared cache or during cycle recovery, let the enclosing union infer
        // the runtime value separately.
        let can_reuse_value = self.expression_cache.is_none() && self.cycle_recovery.is_none();

        let parent_flags = self.inference_flags();
        let operand = self.with_type_expression_context(|builder| match expr {
            ast::Expr::BinOp(binary) if binary.op == ast::Operator::BitOr => {
                // Entering a nested type expression can change how type arguments are interpreted.
                let mode = if can_reuse_value && builder.inference_flags() == parent_flags {
                    UnionInference::AnnotationAndRuntimeValue
                } else {
                    UnionInference::AnnotationOnly
                };
                builder.infer_eager_union_type_expression(binary, mode, errors)
            }
            ast::Expr::Name(ast::ExprName { ctx, .. })
            | ast::Expr::Attribute(ast::ExprAttribute { ctx, .. })
                if ctx.is_load() && is_dotted_name(expr) =>
            {
                let (value, definition) = builder.infer_type_expression_reference(expr);
                let assignment = definition
                    .and_then(|definition| type_expression_assignment(builder.db(), definition));
                InferredUnionOperand {
                    annotation: builder.infer_reference_type(value, assignment, expr),
                    // A bare name has the same runtime value under either set of flags.
                    runtime_value: (can_reuse_value && expr.is_name_expr()).then_some(value),
                    alias_definition: assignment
                        .and_then(|assignment| assignment.alias)
                        .map(|alias| alias.definition),
                }
            }
            _ => {
                let annotation = builder.infer_type_expression_no_store(expr);
                InferredUnionOperand {
                    annotation,
                    runtime_value: (can_reuse_value && expr.is_none_literal_expr())
                        .then_some(annotation),
                    alias_definition: None,
                }
            }
        });
        self.store_expression_type(expr, operand.annotation);
        operand
    }

    fn infer_eager_union_type_expression<'expr>(
        &mut self,
        binary: &'expr ast::ExprBinOp,
        mode: UnionInference,
        errors: &mut Vec<UnsupportedUnionOperation<'db, 'expr>>,
    ) -> InferredUnionOperand<'db> {
        let db = self.db();
        let env = self.program_environment();
        let left = self.infer_eager_union_operand(&binary.left, errors);
        let right = self.infer_eager_union_operand(&binary.right, errors);
        let mut speculative = self.speculate_without_diagnostics();
        let mut operand_value = |expr: &ast::Expr, value: Option<Type<'db>>| {
            value
                .filter(|_| speculative.cycle_recovery.is_none())
                .unwrap_or_else(|| speculative.infer_expression(expr, TypeContext::default()))
        };
        let left_value = operand_value(&binary.left, left.runtime_value);
        let right_value = operand_value(&binary.right, right.runtime_value);
        if self.is_unsupported_union_operation(left_value, right_value) {
            errors.push(UnsupportedUnionOperation {
                binary,
                left: (left_value, left.alias_definition),
                right: (right_value, right.alias_definition),
            });
        }

        // Ordinary value inference can use the TypedDict on one side of `|` to infer
        // a dictionary literal on the other, even when the annotation is invalid.
        let runtime_value = if mode == UnionInference::AnnotationAndRuntimeValue
            && speculative.cycle_recovery.is_none()
            && !binary.left.is_dict_expr()
            && !binary.right.is_dict_expr()
        {
            let value =
                speculative.infer_binary_expression_from_types(binary, left_value, right_value);
            speculative.cycle_recovery.is_none().then_some(value)
        } else {
            None
        };
        InferredUnionOperand {
            annotation: UnionType::from_two_elements_leave_aliases(
                db,
                env,
                left.annotation,
                right.annotation,
            ),
            runtime_value,
            alias_definition: None,
        }
    }

    fn is_unsupported_union_operation(
        &self,
        left_type_value: Type<'db>,
        right_type_value: Type<'db>,
    ) -> bool {
        /// Typeshed annotates `__or__` and `__ror__` on `type` and `types.GenericAlias` as
        /// accepting `Any`, so dunder lookup can miss invalid unions with non-enum literals,
        /// including strings bound to PEP 613 aliases.
        fn rejects_literal<'db>(
            db: &'db dyn Db,
            env: &ProgramEnvironment<'db>,
            ty: Type<'db>,
        ) -> bool {
            match ty {
                // `typing._GenericAlias`es are actually more lenient than `types.GenericAlias`es.
                // We don't generally try to distinguish between the two, but we do happen to know
                // that everything in these specific modules is implemented in C, so it'll be a
                // `types.GenericAlias` when parametrized rather than a `typing._GenericAlias`.
                Type::GenericAlias(alias) => alias.origin(db).known(db).is_some_and(|class| {
                    matches!(
                        class.canonical_module(env.python_version(db)),
                        KnownModule::Builtins | KnownModule::Types
                    )
                }),

                // `typing.Type[]` is actually more lenient than `type[]` here:
                // the first can be unioned with strings using `|`, while the
                // second cannot. But `typing.Type[]` is deprecated since 3.9,
                // so we don't try to account for that here.
                Type::KnownInstance(KnownInstanceType::TypeGenericAlias(_)) => true,

                Type::KnownInstance(KnownInstanceType::TypeAliasType(_)) => true,

                Type::KnownInstance(KnownInstanceType::UnionType(instance)) => {
                    // if `rejects_literal` returns `false` for any element, it probably means
                    // that the element is a `TypeVar` or similar. If that's the case, the union
                    // will be a `typing.py` union rather than a `types.UnionType` union, and
                    // `typing.py` unions can be `|`'d with a string literal even on Python <3.14
                    env.python_version(db) < PythonVersion::PY314
                        && instance
                            .value_expression_types(db, env)
                            .all(|element| rejects_literal(db, env, element))
                }

                Type::ClassLiteral(class) => matches!(
                    class
                        .inferred_metaclass(db)
                        .for_inheritance(db, env)
                        .to_class_type(db)
                        .and_then(|metaclass| metaclass.known(db)),
                    Some(
                        KnownClass::Type
                            | KnownClass::ABCMeta
                            | KnownClass::ProtocolMeta
                            | KnownClass::EnumType
                    )
                ),
                _ => false,
            }
        }

        let db = self.db();
        let env = self.program_environment();
        let dunder_fails = Type::try_call_bin_op(
            db,
            env,
            left_type_value,
            ast::Operator::BitOr,
            right_type_value,
        )
        .is_err();

        dunder_fails
            || match (left_type_value, right_type_value) {
                (Type::LiteralValue(literal), other) | (other, Type::LiteralValue(literal)) => {
                    // arbitrary enum members can overload `__(r)or__`, so we don't know that they definitely
                    // cannot be combined with other literal types using `|` (and `dunder_fails` will probably
                    // already be `false` in the earlier check if their custom `__(r)or__` rejects strings)
                    !literal.is_enum() && rejects_literal(db, env, other)
                }
                (Type::KnownInstance(KnownInstanceType::LiteralStringAlias(_)), other)
                | (other, Type::KnownInstance(KnownInstanceType::LiteralStringAlias(_))) => {
                    rejects_literal(db, env, other)
                }
                _ => false,
            }
    }

    fn report_unsupported_union_operations(
        &self,
        union: &ast::ExprBinOp,
        errors: &[UnsupportedUnionOperation<'db, '_>],
    ) {
        let db = self.db();
        let env = self.program_environment();
        let mut fix = LazyCell::new(|| self.quote_union(union));
        for (index, error) in errors.iter().enumerate() {
            let UnsupportedUnionOperation {
                binary,
                left,
                right,
            } = *error;
            let (left_type_value, _) = left;
            let (right_type_value, _) = right;
            let Some(builder) = self.context.report_lint(&UNSUPPORTED_OPERATOR, binary) else {
                continue;
            };
            let mut diagnostic = builder.into_diagnostic("Unsupported `|` operation");

            if left_type_value.is_equivalent_to(db, env, right_type_value) {
                diagnostic.set_primary_annotation_message(format_args!(
                    "Both operands have type `{}`",
                    left_type_value.display(db, env)
                ));
                diagnostic.set_concise_message(format_args!(
                    "Operator `|` is unsupported between \
                    two objects of type `{}`",
                    left_type_value.display(db, env)
                ));
            } else {
                for (operand, ty) in [
                    (&*binary.left, left_type_value),
                    (&*binary.right, right_type_value),
                ] {
                    diagnostic.annotate(
                        self.context
                            .secondary(operand)
                            .message(format_args!("Has type `{}`", ty.display(db, env))),
                    );
                }
                diagnostic.set_concise_message(format_args!(
                    "Operator `|` is unsupported between \
                    objects of type `{}` and `{}`",
                    left_type_value.display(db, env),
                    right_type_value.display(db, env)
                ));
            }

            let is_stringized_alias = |ty| {
                matches!(
                    ty,
                    Type::KnownInstance(KnownInstanceType::LiteralStringAlias(_))
                )
            };
            let stringized_aliases = [left, right]
                .into_iter()
                .filter(|(ty, _)| is_stringized_alias(*ty))
                .filter_map(|(_, definition)| definition)
                .dedup();
            for definition in stringized_aliases {
                let module = parsed_module(db, definition.python_file(db)).load(db);
                let focus = definition.focus_range(db, &module);
                let name = &source_text(db, focus.file())[focus.range()];
                diagnostic.annotate(
                    Annotation::secondary(Span::from(focus))
                        .message(format_args!("Definition of `{name}`")),
                );
            }

            match self.scope.scope(self.db()).kind() {
                ScopeKind::TypeAlias => diagnostic.info(
                    "A type alias scope is lazy but will be \
                    executed at runtime if the `__value__` property is \
                    accessed",
                ),
                ScopeKind::TypeParams => diagnostic.info(
                    "Type parameter scopes are lazy but may be \
                    executed at runtime if the `__bound__`, `__value__`
                    or `__constraints__` property of a type parameter is \
                    accessed",
                ),
                _ => {
                    if env.python_version(db) < PythonVersion::PY314 {
                        diagnostic.info(format_args!(
                            "All {}s are evaluated at \
                            runtime by default on Python <3.14",
                            self.type_expression_context()
                        ));
                        add_inferred_python_version_hint_to_diagnostic(
                            db,
                            self.file(),
                            &mut diagnostic,
                            "inferring types",
                        );
                    }
                    let is_likely_stringized_annotation = |expr: &ast::Expr, ty: Type<'db>| {
                        expr.is_string_literal_expr() || is_stringized_alias(ty)
                    };
                    if is_likely_stringized_annotation(&binary.left, left_type_value)
                        || is_likely_stringized_annotation(&binary.right, right_type_value)
                    {
                        diagnostic.help(
                            "Put quotes around the whole union \
                                rather than just certain elements",
                        );
                        diagnostic.set_optional_fix(if index + 1 == errors.len() {
                            fix.take()
                        } else {
                            fix.clone()
                        });
                    }
                }
            }
        }
    }

    /// Build an unsafe fix that quotes the entire chain of `|` operations, even if only
    /// an inner operation failed.
    fn quote_union(&self, union: &ast::ExprBinOp) -> Option<Fix> {
        let module = self.module();
        // Before Python 3.12, quoting the union with the file's preferred delimiter
        // could terminate an enclosing f-string.
        if covering_node(module.syntax().into(), union.range())
            .ancestors()
            .any(|node| matches!(node, ast::AnyNodeRef::ExprFString(_)))
        {
            return None;
        }

        // Regenerating the union from the AST would discard any comments inside it.
        if module
            .tokens()
            .in_range(union.range())
            .iter()
            .any(|token| token.kind().is_comment())
        {
            return None;
        }

        let db = self.db();
        let stylist = stylist(db, self.program_file().python_file(db));
        let mut expr = ast::Expr::BinOp(union.clone());
        self.expand_union_forward_references(&mut expr, &source_text(db, self.file()))?;
        // Rewriting quotes inside an f-string could reuse its delimiter, which is
        // invalid before Python 3.12. Check after expanding forward references
        // so we also catch f-strings inside quoted operands.
        if any_over_expr(&expr, ast::Expr::is_f_string_expr) {
            return None;
        }
        QuoteRewriter::new(stylist).visit_expr(&mut expr);
        let replacement = quoted_type_expression(
            &expr,
            stylist,
            ast::StringLiteralFlags::empty().with_quote_style(stylist.quote()),
        );
        // ty rejects escape characters in string annotations.
        if replacement.contains('\\') {
            return None;
        }
        Some(Fix::unsafe_edit(Edit::range_replacement(
            replacement,
            union.range(),
        )))
    }

    /// Expand strings inferred as type expressions, unless a subscript is ambiguous.
    fn expand_union_forward_references(&self, expr: &mut ast::Expr, source: &str) -> Option<()> {
        match expr {
            ast::Expr::StringLiteral(string)
                if self
                    .string_annotations
                    .contains(&ast::ExprRef::StringLiteral(string).into()) =>
            {
                // Recreate the node indices used during inference to look up nested
                // forward references and the types of subscripted expressions.
                *expr = parsed_string_annotation(source, string.as_single_part_string()?)
                    .ok()?
                    .into_expr();
                self.expand_union_forward_references(expr, source)?;
            }
            ast::Expr::Subscript(subscript) => {
                let args = match self.expression_type(&subscript.value) {
                    // In `Form["int"]`, the string is a forward reference if `Form` is
                    // `list` and a value if it's `Literal`. For a union of bindings,
                    // `string_annotations` reflects only the first binding. A dynamic
                    // binding leaves the same uncertainty.
                    Type::Dynamic(_) | Type::Union(_) => return None,
                    Type::SpecialForm(SpecialFormType::Annotated) => {
                        // Even metadata can contain forward references, e.g. `list["bytes"]`.
                        // Expanding them would change the metadata value.
                        let ast::Expr::Tuple(args) = subscript.slice.as_mut() else {
                            return None;
                        };
                        args.elts.first_mut()?
                    }
                    _ => subscript.slice.as_mut(),
                };
                self.expand_union_forward_references(args, source)?;
            }
            ast::Expr::BinOp(binary) => {
                self.expand_union_forward_references(&mut binary.left, source)?;
                self.expand_union_forward_references(&mut binary.right, source)?;
            }
            ast::Expr::List(ast::ExprList { elts, .. })
            | ast::Expr::Tuple(ast::ExprTuple { elts, .. }) => {
                for elt in elts {
                    self.expand_union_forward_references(elt, source)?;
                }
            }
            ast::Expr::Starred(starred) => {
                self.expand_union_forward_references(&mut starred.value, source)?;
            }
            _ => {}
        }
        Some(())
    }

    fn infer_starred_type_expression(&mut self, starred: &ast::ExprStarred) -> Type<'db> {
        let db = self.db();
        let ast::ExprStarred {
            range: _,
            node_index: _,
            value,
            ctx: _,
        } = starred;

        self.store_type_expression_flags(ast::ExprRef::from(starred), TypeExpressionFlags::UNPACK);

        let previously_in_unpack_type_argument = self
            .context
            .inference_flags
            .replace(InferenceFlags::IN_UNPACK_TYPE_ARGUMENT, true);
        let starred_type = self.infer_type_expression(value).resolve_type_alias(db);
        self.context.inference_flags.set(
            InferenceFlags::IN_UNPACK_TYPE_ARGUMENT,
            previously_in_unpack_type_argument,
        );

        if starred_type.exact_tuple_instance_spec(self.db()).is_some()
            || matches!(
                starred_type,
                Type::TypeVar(typevar) if typevar.is_typevartuple(self.db())
            )
        {
            starred_type
        } else {
            self.store_type_expression_flags(
                ast::ExprRef::from(starred),
                TypeExpressionFlags::INVALID_UNPACK,
            );
            if !starred_type.is_unknown()
                && let Some(builder) = self.context.report_lint(&INVALID_TYPE_FORM, starred)
            {
                diagnostic::add_type_expression_reference_link(
                    builder.into_diagnostic("`*` can only unpack a tuple type or `TypeVarTuple`"),
                );
            }
            Type::homogeneous_tuple(db, self.program_environment(), Type::unknown())
        }
    }

    pub(super) fn infer_subscript_type_expression_no_store(
        &mut self,
        subscript: &ast::ExprSubscript,
        slice: &ast::Expr,
        value_ty: Type<'db>,
        definition: Option<Definition<'db>>,
    ) -> Type<'db> {
        let db = self.db();
        let assignment =
            definition.and_then(|definition| type_expression_assignment(db, definition));
        let alias_reference =
            self.legacy_type_alias_reference(value_ty, assignment, &subscript.value);
        if let LegacyTypeAliasReference::Alias(alias, parameters) = alias_reference
            && (parameters.is_some() || !alias.is_dynamic())
        {
            return self.infer_explicit_callable_specialization(
                subscript,
                alias,
                parameters,
                &|arguments| {
                    let specialization = parameters
                        .map(|params| params.specialize_partial(db, arguments.iter().copied()));
                    alias.apply_optional_specialization(db, specialization)
                },
            );
        }
        let definition = assignment.map(|assignment| assignment.definition);
        if matches!(alias_reference, LegacyTypeAliasReference::Invalid)
            || self.reject_non_alias_reference(value_ty, definition, &subscript.value)
        {
            if !self.in_string_annotation() {
                self.infer_expression(slice, TypeContext::default());
            }
            return Type::unknown();
        }
        // In annotations, the builtin classes `type` and `tuple` share their subscript
        // handlers with `typing.Type` and `typing.Tuple`. Use the special forms as
        // dispatch keys so each equivalent pair of bindings is checked once.
        let annotation_operand =
            |ty: Type<'db>| match ty.as_class_literal().and_then(|class| class.known(db)) {
                Some(KnownClass::Type) => Type::SpecialForm(SpecialFormType::Type),
                Some(KnownClass::Tuple) => Type::SpecialForm(SpecialFormType::Tuple),
                _ => ty,
            };
        match value_ty {
            Type::Union(union) => {
                // Deduplicate by dispatch key. Rebuilding the union could discard a valid
                // operand based on the runtime type of its special form.
                let operands = union
                    .elements(db)
                    .iter()
                    .copied()
                    .map(annotation_operand)
                    .unique();
                self.infer_union_subscript_type_expression(subscript, union, operands)
            }
            _ => self.infer_subscript_type_expression(subscript, annotation_operand(value_ty)),
        }
    }

    /// Infer the type of a string type expression.
    pub(super) fn infer_string_type_expression(
        &mut self,
        string: &ast::ExprStringLiteral,
    ) -> Type<'db> {
        match parse_string_annotation(&self.context, self.inference_flags(), string) {
            Some(parsed) => {
                self.string_annotations
                    .insert(ruff_python_ast::ExprRef::StringLiteral(string).into());
                // String annotations are always evaluated in the deferred context.
                let parsed_expr = parsed.expr();
                let string_was_nested = self
                    .inference_flags()
                    .contains(InferenceFlags::IN_NESTED_TYPE_EXPRESSION);
                let previously_in_type_expression = self
                    .context
                    .inference_flags
                    .replace(InferenceFlags::IN_TYPE_EXPRESSION, false);
                let previously_in_nested_type_expression = self
                    .context
                    .inference_flags
                    .replace(InferenceFlags::IN_NESTED_TYPE_EXPRESSION, string_was_nested);
                let ty = self.infer_type_expression_with_state(
                    parsed_expr,
                    DeferredExpressionState::InStringAnnotation(
                        self.enclosing_node_key(string.into()),
                    ),
                );
                self.context.inference_flags.set(
                    InferenceFlags::IN_NESTED_TYPE_EXPRESSION,
                    previously_in_nested_type_expression,
                );
                self.context.inference_flags.set(
                    InferenceFlags::IN_TYPE_EXPRESSION,
                    previously_in_type_expression,
                );
                let parsed_flags = self.type_expression_flags(parsed_expr);
                if !parsed_flags.is_empty() {
                    self.store_type_expression_flags(
                        ruff_python_ast::ExprRef::StringLiteral(string),
                        parsed_flags,
                    );
                }
                ty
            }
            None => Type::unknown(),
        }
    }

    /// Return the type represented by a `tuple[]` expression in a type annotation.
    ///
    /// This method assumes that a type has already been inferred and stored for the `value`
    /// of the subscript passed in.
    ///
    /// Recovers a bare `TypeVarTuple` as `*tuple[Unknown, ...]`, preserving surrounding elements.
    /// An enclosing `tuple[tuple[Ts]]` still has exactly one element.
    pub(super) fn infer_tuple_type_expression(
        &mut self,
        tuple: &ast::ExprSubscript,
    ) -> TupleType<'db> {
        let db = self.db();
        let env = self.program_environment();
        match &*tuple.slice {
            ast::Expr::Tuple(elements) => {
                if let [element, ellipsis @ ast::Expr::EllipsisLiteral(_)] = &*elements.elts {
                    self.infer_expression(ellipsis, TypeContext::default());
                    let previously_in_valid_unpack_context = self
                        .context
                        .inference_flags
                        .replace(InferenceFlags::IN_VALID_UNPACK_CONTEXT, true);
                    let element_ty = self.infer_type_expression(element);
                    self.context.inference_flags.set(
                        InferenceFlags::IN_VALID_UNPACK_CONTEXT,
                        previously_in_valid_unpack_context,
                    );
                    if self
                        .type_expression_flags(element)
                        .contains(TypeExpressionFlags::UNPACK)
                        && let Some(builder) =
                            self.context.report_lint(&INVALID_TYPE_FORM, ellipsis)
                    {
                        let mut diagnostic =
                            builder.into_diagnostic("Invalid `tuple` specialization");
                        diagnostic.set_primary_annotation_message(
                            "`...` cannot be used after an unpacked element",
                        );
                    }
                    let result = TupleType::homogeneous(db, env, element_ty);
                    self.store_expression_type(&tuple.slice, Type::tuple(result));
                    return result;
                }

                let mut element_types = TupleSpecBuilder::with_capacity(elements.len());

                let mut first_unpacked_variadic_tuple = None;

                for element in elements {
                    if element.is_ellipsis_literal_expr() {
                        if let Some(builder) = self.context.report_lint(&INVALID_TYPE_FORM, element)
                        {
                            let mut diagnostic =
                                builder.into_diagnostic("Invalid `tuple` specialization");
                            diagnostic.set_primary_annotation_message(
                                "`...` can only be used as the second element \
                                in a two-element `tuple` specialization",
                            );
                        }
                        self.store_expression_type(element, Type::unknown());
                        element_types.push(Type::unknown());
                        continue;
                    }
                    let previously_in_valid_unpack_context = self
                        .context
                        .inference_flags
                        .replace(InferenceFlags::IN_VALID_UNPACK_CONTEXT, true);
                    let element_ty = self.infer_type_expression(element);
                    self.context.inference_flags.set(
                        InferenceFlags::IN_VALID_UNPACK_CONTEXT,
                        previously_in_valid_unpack_context,
                    );
                    // Determine if this element unpacks a tuple: either `*expr` or `Unpack[expr]`
                    let is_unpack = matches!(element, ast::Expr::Starred(_))
                        || matches!(
                            element,
                            ast::Expr::Subscript(ast::ExprSubscript { value, .. })
                                if self.expression_type(value)
                                    == Type::SpecialForm(SpecialFormType::Unpack)
                        );

                    if is_unpack {
                        let mut report_too_many_unpacked_tuples = || {
                            if let Some(first_unpacked_variadic_tuple) =
                                first_unpacked_variadic_tuple
                            {
                                if let Some(builder) =
                                    self.context.report_lint(&INVALID_TYPE_FORM, tuple)
                                {
                                    let mut diagnostic = builder.into_diagnostic(
                                        "Multiple unpacked variadic tuples \
                                            are not allowed in a `tuple` specialization",
                                    );
                                    diagnostic.annotate(
                                        self.context
                                            .secondary(first_unpacked_variadic_tuple)
                                            .message("First unpacked variadic tuple"),
                                    );
                                    diagnostic.annotate(
                                        self.context
                                            .secondary(element)
                                            .message("Later unpacked variadic tuple"),
                                    );
                                }
                            } else {
                                first_unpacked_variadic_tuple = Some(element);
                            }
                        };

                        if let Some(inner_tuple) = element_ty.exact_tuple_instance_spec(self.db()) {
                            element_types = element_types.concat(db, env, &inner_tuple);

                            if inner_tuple.is_variadic() {
                                report_too_many_unpacked_tuples();
                            }
                        } else if let Type::TypeVar(typevar) = element_ty
                            && typevar.is_typevartuple(self.db())
                        {
                            report_too_many_unpacked_tuples();
                            element_types = element_types.concat_variadic_typevar(db, env, typevar);
                        } else {
                            // TODO: emit a diagnostic
                        }
                    } else if self
                        .type_expression_flags(element)
                        .contains(TypeExpressionFlags::INVALID_BARE_TYPE_VAR_TUPLE)
                    {
                        // Do not count recovery as another explicit unpack.
                        element_types =
                            element_types.concat(db, env, &TupleSpec::homogeneous(Type::unknown()));
                    } else {
                        element_types.push(element_ty);
                    }
                }

                let ty = TupleType::new(db, env, &element_types.build());

                // Here, we store the type for the inner `int, str` tuple-expression,
                // while the type for the outer `tuple[int, str]` slice-expression is
                // stored in the surrounding `infer_type_expression` call:
                self.store_expression_type(&tuple.slice, Type::tuple(ty));

                ty
            }
            single_element => {
                if single_element.is_ellipsis_literal_expr() {
                    if let Some(builder) =
                        self.context.report_lint(&INVALID_TYPE_FORM, single_element)
                    {
                        let mut diagnostic =
                            builder.into_diagnostic("Invalid `tuple` specialization");
                        diagnostic.set_primary_annotation_message(
                            "`...` can only be used as the second element \
                                in a two-element `tuple` specialization",
                        );
                    }
                    self.store_expression_type(single_element, Type::unknown());
                    return TupleType::heterogeneous(db, env, [Type::unknown()]);
                }
                let previously_in_valid_unpack_context = self
                    .context
                    .inference_flags
                    .replace(InferenceFlags::IN_VALID_UNPACK_CONTEXT, true);
                let single_element_ty = self.infer_type_expression(single_element);
                self.context.inference_flags.set(
                    InferenceFlags::IN_VALID_UNPACK_CONTEXT,
                    previously_in_valid_unpack_context,
                );
                if self
                    .type_expression_flags(single_element)
                    .contains(TypeExpressionFlags::INVALID_BARE_TYPE_VAR_TUPLE)
                {
                    return TupleType::homogeneous(db, env, Type::unknown());
                }
                let single_element_is_unpack = matches!(single_element, ast::Expr::Starred(_))
                    || matches!(
                        single_element,
                        ast::Expr::Subscript(ast::ExprSubscript { value, .. })
                            if self.expression_type(value)
                                == Type::SpecialForm(SpecialFormType::Unpack)
                    );
                if single_element_is_unpack {
                    if let Some(inner_tuple) =
                        single_element_ty.exact_tuple_instance_spec(self.db())
                    {
                        return TupleType::new(db, env, &inner_tuple);
                    } else if let Type::TypeVar(typevar) = single_element_ty
                        && typevar.is_typevartuple(self.db())
                    {
                        return TupleType::unpacked_typevartuple(db, env, typevar);
                    }
                }
                TupleType::heterogeneous(db, env, [single_element_ty])
            }
        }
    }

    /// Given the slice of a `type[]` annotation, return the type that the annotation represents
    fn infer_subclass_of_type_expression(&mut self, slice: &ast::Expr) -> Type<'db> {
        let db = self.db();
        let env = self.program_environment();
        let invalid_type_argument = |builder: &Self, slice: &ast::Expr| {
            builder.report_invalid_type_expression(
                slice,
                "The argument to `type[]` must be a class object type",
            );
            SubclassOfType::subclass_of_unknown()
        };

        let subclass_of_type_argument = |builder: &Self, slice: &ast::Expr, slice_ty: Type<'db>| {
            let slice_ty = slice_ty.resolve_type_alias(db);
            let slice_ty = match slice_ty {
                Type::Union(union) if union.has_aliases(builder.db()) => {
                    union.expand_aliases(db, env)
                }
                _ => slice_ty,
            };
            SubclassOfType::try_from_instance(db, env, slice_ty).unwrap_or_else(|unsupported| {
                match unsupported {
                    Type::Callable(_) => invalid_type_argument(builder, slice),
                    _ => todo_type!("unsupported type[X] special form"),
                }
            })
        };

        let infer_type_argument = |builder: &mut Self, slice: &ast::Expr| {
            let slice_ty = builder.infer_type_expression(slice);
            subclass_of_type_argument(builder, slice, slice_ty)
        };

        match slice {
            ast::Expr::Name(_) | ast::Expr::Attribute(_) | ast::Expr::StringLiteral(_) => {
                infer_type_argument(self, slice)
            }
            ast::Expr::BinOp(binary)
                if matches!(binary.op, ast::Operator::BitOr | ast::Operator::BitAnd) =>
            {
                infer_type_argument(self, slice)
            }
            ast::Expr::Tuple(_) => {
                if !self.in_string_annotation() {
                    self.infer_expression(slice, TypeContext::default());
                }
                if let Some(builder) = self.context.report_lint(&INVALID_TYPE_FORM, slice) {
                    builder.into_diagnostic("type[...] must have exactly one type argument");
                }
                Type::unknown()
            }
            ast::Expr::NoneLiteral(_) => {
                self.infer_expression(slice, TypeContext::default());
                KnownClass::NoneType.to_subclass_of(db, env)
            }
            ast::Expr::Subscript(ast::ExprSubscript { value, .. }) if !is_dotted_name(value) => {
                infer_type_argument(self, slice)
            }
            ast::Expr::Subscript(
                subscript @ ast::ExprSubscript {
                    value,
                    slice: parameters,
                    ..
                },
            ) => {
                let parameters_ty = match self.infer_expression(value, TypeContext::default()) {
                    Type::SpecialForm(SpecialFormType::Union) => match &**parameters {
                        ast::Expr::Tuple(tuple) => {
                            let ty = UnionType::from_elements_leave_aliases(
                                db,
                                env,
                                tuple
                                    .iter()
                                    .map(|element| self.infer_subclass_of_type_expression(element)),
                            );
                            self.store_expression_type(parameters, ty);
                            ty
                        }
                        _ => self.infer_subclass_of_type_expression(parameters),
                    },
                    value_ty @ Type::ClassLiteral(class_literal) => {
                        if class_literal.is_tuple(self.db()) {
                            let class_type = self
                                .infer_tuple_type_expression(subscript)
                                .to_class_type(self.db());
                            SubclassOfType::from(db, env, class_type)
                        } else {
                            match class_literal.generic_context(db) {
                                Some(generic_context) => {
                                    let specialize = &|types: &[Option<Type<'db>>]| {
                                        let class = class_literal.apply_specialization(db, |_| {
                                            generic_context
                                                .specialize_partial(db, types.iter().copied())
                                        });
                                        if class_literal.is_protocol(db) {
                                            match Type::instance(db, env, class) {
                                                Type::ProtocolInstance(protocol) => {
                                                    SubclassOfType::from_protocol(protocol)
                                                }
                                                _ => SubclassOfType::from(db, env, class),
                                            }
                                        } else {
                                            SubclassOfType::from(db, env, class)
                                        }
                                    };
                                    self.infer_explicit_callable_specialization(
                                        subscript,
                                        value_ty,
                                        Some(generic_context),
                                        specialize,
                                    )
                                }
                                None => {
                                    if !self.in_string_annotation() {
                                        self.infer_expression(parameters, TypeContext::default());
                                    }
                                    self.report_invalid_type_expression(
                                        subscript,
                                        format_args!(
                                            "Non-generic class `{}` cannot be specialized in a type expression",
                                            class_literal.name(db)
                                        ),
                                    );
                                    Type::unknown()
                                }
                            }
                        }
                    }
                    Type::SpecialForm(
                        special_form @ (SpecialFormType::TypingCallable
                        | SpecialFormType::CollectionsAbcCallable),
                    ) => {
                        self.infer_parameterized_special_form_type_expression(
                            subscript,
                            special_form,
                        );
                        invalid_type_argument(self, slice)
                    }
                    value_ty @ (Type::SpecialForm(
                        SpecialFormType::Top
                        | SpecialFormType::Bottom
                        | SpecialFormType::Annotated
                        | SpecialFormType::Intersection,
                    )
                    | Type::KnownInstance(_)
                    | Type::GenericAlias(_)
                    | Type::Callable(_)) => {
                        let slice_ty = self.infer_subscript_type_expression(subscript, value_ty);
                        subclass_of_type_argument(self, slice, slice_ty)
                    }
                    _ => {
                        self.infer_type_expression(parameters);
                        todo_type!("unsupported nested subscript in type[X]")
                    }
                };
                self.store_expression_type(slice, parameters_ty);
                parameters_ty
            }
            _ => {
                self.infer_type_expression(slice);
                todo_type!("unsupported type[X] special form")
            }
        }
    }

    /// Infer the type of an explicitly specialized generic legacy type alias.
    pub(crate) fn infer_explicit_type_alias_specialization(
        &mut self,
        subscript: &ast::ExprSubscript,
        mut value_ty: Type<'db>,
        in_type_expression: bool,
    ) -> Type<'db> {
        let env = self.program_environment();
        let db = self.db();

        if let Type::KnownInstance(KnownInstanceType::TypeVar(typevar)) = value_ty
            && let Some(definition) = typevar.definition(db)
        {
            value_ty = value_ty.apply_type_mapping(
                db,
                env,
                &TypeMapping::BindLegacyTypevars(BindingContext::Definition(definition)),
                TypeContext::default(),
            );
        }

        let mut variables = FxOrderSet::default();
        value_ty.find_legacy_typevars(db, env, None, &mut variables);
        let generic_context = GenericContext::try_from_typevar_instances(db, env, variables);

        let scope_id = self.scope();
        let current_typevar_binding_context = self.typevar_binding_context;
        let current_inference_flags = self.inference_flags();

        let specialize = &|types: &[Option<Type<'db>>]| {
            let specialized = generic_context.map_or(value_ty, |context| {
                value_ty
                    .apply_specialization(db, context.specialize_partial(db, types.iter().copied()))
            });

            if in_type_expression {
                specialized
                    .in_type_expression(
                        db,
                        scope_id,
                        current_typevar_binding_context,
                        current_inference_flags,
                    )
                    .unwrap_or_else(|_| Type::unknown())
            } else {
                specialized
            }
        };

        self.infer_explicit_callable_specialization(
            subscript,
            value_ty,
            generic_context,
            specialize,
        )
    }

    fn infer_subscript_type_expression(
        &mut self,
        subscript: &ast::ExprSubscript,
        value_ty: Type<'db>,
    ) -> Type<'db> {
        let db = self.db();
        let env = self.program_environment();
        let ast::ExprSubscript {
            range: _,
            node_index: _,
            value: _,
            slice,
            ctx: _,
        } = subscript;

        match value_ty {
            Type::Never => {
                // This case can be entered when we use a type annotation like `Literal[1]`
                // in unreachable code, since we infer `Never` for `Literal`.  We call
                // `infer_expression` (instead of `infer_type_expression`) here to avoid
                // false-positive `invalid-type-form` diagnostics (`1` is not a valid type
                // expression).
                if !self.in_string_annotation() {
                    self.infer_expression(slice, TypeContext::default());
                }
                Type::unknown()
            }
            Type::SpecialForm(special_form) => {
                self.infer_parameterized_special_form_type_expression(subscript, special_form)
            }
            Type::KnownInstance(known_instance) => match known_instance {
                KnownInstanceType::SubscriptedProtocol(_) => {
                    if !self.in_string_annotation() {
                        self.infer_expression(slice, TypeContext::default());
                    }
                    if let Some(builder) = self.context.report_lint(&INVALID_TYPE_FORM, subscript) {
                        builder.into_diagnostic(format_args!(
                            "`typing.Protocol` is not allowed in {}s",
                            self.type_expression_context(),
                        ));
                    }
                    Type::unknown()
                }
                KnownInstanceType::SubscriptedGeneric(_) => {
                    if !self.in_string_annotation() {
                        self.infer_expression(slice, TypeContext::default());
                    }
                    if let Some(builder) = self.context.report_lint(&INVALID_TYPE_FORM, subscript) {
                        builder.into_diagnostic(format_args!(
                            "`typing.Generic` is not allowed in {}s",
                            self.type_expression_context(),
                        ));
                    }
                    Type::unknown()
                }
                KnownInstanceType::Deprecated(_) => {
                    if !self.in_string_annotation() {
                        self.infer_expression(slice, TypeContext::default());
                    }
                    if let Some(builder) = self.context.report_lint(&INVALID_TYPE_FORM, subscript) {
                        builder.into_diagnostic(format_args!(
                            "`warnings.deprecated` is not allowed in {}s",
                            self.type_expression_context(),
                        ));
                    }
                    Type::unknown()
                }
                KnownInstanceType::Field(_) => {
                    if !self.in_string_annotation() {
                        self.infer_expression(slice, TypeContext::default());
                    }
                    if let Some(builder) = self.context.report_lint(&INVALID_TYPE_FORM, subscript) {
                        builder.into_diagnostic(format_args!(
                            "`dataclasses.Field` is not allowed in {}s",
                            self.type_expression_context(),
                        ));
                    }
                    Type::unknown()
                }
                KnownInstanceType::ConstraintSet(_) => {
                    if !self.in_string_annotation() {
                        self.infer_expression(slice, TypeContext::default());
                    }
                    if let Some(builder) = self.context.report_lint(&INVALID_TYPE_FORM, subscript) {
                        builder.into_diagnostic(format_args!(
                            "`ty_extensions._internal.ConstraintSet` is not allowed in {}s",
                            self.type_expression_context(),
                        ));
                    }
                    Type::unknown()
                }
                KnownInstanceType::ConstraintSetSolution(_) => {
                    if !self.in_string_annotation() {
                        self.infer_expression(slice, TypeContext::default());
                    }
                    if let Some(builder) = self.context.report_lint(&INVALID_TYPE_FORM, subscript) {
                        builder.into_diagnostic(format_args!(
                            "`ty_extensions._internal.ConstraintSetSolution` is not allowed in {}s",
                            self.type_expression_context(),
                        ));
                    }
                    Type::unknown()
                }
                KnownInstanceType::GenericContext(_) => {
                    if !self.in_string_annotation() {
                        self.infer_expression(slice, TypeContext::default());
                    }
                    if let Some(builder) = self.context.report_lint(&INVALID_TYPE_FORM, subscript) {
                        builder.into_diagnostic(format_args!(
                            "`ty_extensions._internal.GenericContext` is not allowed in {}s",
                            self.type_expression_context(),
                        ));
                    }
                    Type::unknown()
                }
                KnownInstanceType::Specialization(_) => {
                    if !self.in_string_annotation() {
                        self.infer_expression(slice, TypeContext::default());
                    }
                    if let Some(builder) = self.context.report_lint(&INVALID_TYPE_FORM, subscript) {
                        builder.into_diagnostic(format_args!(
                            "`ty_extensions._internal.Specialization` is not allowed in {}s",
                            self.type_expression_context(),
                        ));
                    }
                    Type::unknown()
                }
                KnownInstanceType::TypeAliasType(type_alias) => {
                    match type_alias.generic_context(self.db()) {
                        Some(generic_context) => self
                            .infer_explicit_type_alias_type_specialization(
                                subscript,
                                value_ty,
                                type_alias,
                                generic_context,
                                Type::TypeAlias,
                            ),
                        None => {
                            if !self.in_string_annotation() {
                                self.infer_expression(slice, TypeContext::default());
                            }
                            if let Some(builder) =
                                self.context.report_lint(&NOT_SUBSCRIPTABLE, subscript)
                            {
                                let mut diagnostic = builder.into_diagnostic(format_args!(
                                    "Cannot specialize non-generic type alias `{}`",
                                    type_alias.name(self.db())
                                ));
                                let secondary = self.context.secondary(&*subscript.value);
                                let value_type = type_alias.raw_value_type(self.db());
                                if value_type.is_specialized_generic(self.db()) {
                                    diagnostic.annotate(secondary.message(format_args!(
                                        "Alias to `{}`, which is already specialized",
                                        value_type.display(db, env)
                                    )));
                                } else {
                                    diagnostic.annotate(secondary.message(format_args!(
                                        "Alias to `{}`, which is not generic",
                                        value_type.display(db, env)
                                    )));
                                }
                            }

                            Type::unknown()
                        }
                    }
                }
                KnownInstanceType::Literal(ty) => {
                    if !self.in_string_annotation() {
                        self.infer_expression(slice, TypeContext::default());
                    }
                    if let Some(builder) = self.context.report_lint(&INVALID_TYPE_FORM, subscript) {
                        builder.into_diagnostic(format_args!(
                            "`{ty}` is not a generic class",
                            ty = ty.inner(self.db()).display(db, env)
                        ));
                    }
                    Type::unknown()
                }
                KnownInstanceType::TypeVar(typevar) => {
                    // The type variable designated as a generic type alias by `typing.TypeAlias` can be explicitly specialized.
                    // ```py
                    // from typing import TypeVar, TypeAlias
                    // T = TypeVar('T')
                    // Annotated: TypeAlias = T
                    // _: Annotated[int] = 1  # valid
                    // ```
                    if typevar.identity(self.db()).kind(self.db()) == TypeVarKind::Pep613Alias {
                        self.infer_explicit_type_alias_specialization(subscript, value_ty, false)
                    } else {
                        if !self.in_string_annotation() {
                            self.infer_expression(slice, TypeContext::default());
                        }
                        if let Some(builder) =
                            self.context.report_lint(&INVALID_TYPE_FORM, subscript)
                        {
                            builder.into_diagnostic(format_args!(
                                "A type variable itself cannot be specialized",
                            ));
                        }
                        Type::unknown()
                    }
                }
                KnownInstanceType::LiteralStringAlias(_)
                | KnownInstanceType::UnionType(_)
                | KnownInstanceType::Callable(_)
                | KnownInstanceType::Annotated(_)
                | KnownInstanceType::TypeGenericAlias(_) => {
                    self.infer_explicit_type_alias_specialization(subscript, value_ty, true)
                }
                KnownInstanceType::NewType(newtype) => {
                    if !self.in_string_annotation() {
                        self.infer_expression(&subscript.slice, TypeContext::default());
                    }
                    if let Some(builder) = self.context.report_lint(&INVALID_TYPE_FORM, subscript) {
                        builder.into_diagnostic(format_args!(
                            "`{}` is a `NewType` and cannot be specialized",
                            newtype.name(self.db())
                        ));
                    }
                    Type::unknown()
                }
                KnownInstanceType::Sentinel(sentinel) => {
                    if !self.in_string_annotation() {
                        self.infer_expression(&subscript.slice, TypeContext::default());
                    }
                    if let Some(builder) = self.context.report_lint(&INVALID_TYPE_FORM, subscript) {
                        builder.into_diagnostic(format_args!(
                            "`{}` is a sentinel and cannot be specialized",
                            sentinel.name(self.db())
                        ));
                    }
                    Type::unknown()
                }
                KnownInstanceType::NamedTupleSpec(_) => {
                    if !self.in_string_annotation() {
                        self.infer_expression(&subscript.slice, TypeContext::default());
                    }
                    if let Some(builder) = self.context.report_lint(&INVALID_TYPE_FORM, subscript) {
                        builder.into_diagnostic(format_args!(
                            "`NamedTuple` specs cannot be specialized",
                        ));
                    }
                    Type::unknown()
                }
                KnownInstanceType::FunctoolsPartial(_)
                | KnownInstanceType::FunctoolsPartialCall(_) => {
                    self.infer_type_expression(&subscript.slice);
                    if let Some(builder) = self.context.report_lint(&INVALID_TYPE_FORM, subscript) {
                        builder.into_diagnostic(format_args!(
                            "`functools.partial` instances cannot be specialized",
                        ));
                    }
                    Type::unknown()
                }
                KnownInstanceType::MethodWrapper(wrapper) => {
                    if !self.in_string_annotation() {
                        self.infer_expression(&subscript.slice, TypeContext::default());
                    }
                    if let Some(builder) = self.context.report_lint(&INVALID_TYPE_FORM, subscript) {
                        builder.into_diagnostic(format_args!(
                            "`{}` instances cannot be specialized",
                            wrapper.class(db).name(env.python_version(db)),
                        ));
                    }
                    Type::unknown()
                }
                KnownInstanceType::Range { .. } => {
                    if !self.in_string_annotation() {
                        self.infer_expression(&subscript.slice, TypeContext::default());
                    }
                    if let Some(builder) = self.context.report_lint(&INVALID_TYPE_FORM, subscript) {
                        builder.into_diagnostic(format_args!(
                            "`range` instances cannot be specialized"
                        ));
                    }
                    Type::unknown()
                }
            },
            Type::Dynamic(DynamicType::UnknownGeneric(_)) => {
                self.infer_explicit_type_alias_specialization(subscript, value_ty, true)
            }
            Type::Dynamic(_) | Type::Divergent(_) => {
                // Infer slice as a value expression to avoid false-positive
                // `invalid-type-form` diagnostics, when we have e.g.
                // `MyCallable[[int, str], None]` but `MyCallable` is dynamic.
                if !self.in_string_annotation() {
                    self.infer_expression(slice, TypeContext::default());
                }
                value_ty
            }
            Type::ClassLiteral(class) => {
                match (class.generic_context(self.db()), class.as_static()) {
                    (Some(generic_context), Some(static_class)) => self
                        .infer_explicit_class_specialization(
                            subscript,
                            value_ty,
                            static_class,
                            generic_context,
                            |class| Type::instance(db, env, class),
                        ),
                    _ => {
                        if !self.in_string_annotation() {
                            self.infer_expression(slice, TypeContext::default());
                        }
                        self.report_invalid_type_expression(
                            subscript,
                            format_args!(
                                "Non-generic class `{}` cannot be specialized in a type expression",
                                class.name(db)
                            ),
                        );
                        Type::unknown()
                    }
                }
            }
            Type::GenericAlias(_) => {
                self.infer_explicit_type_alias_specialization(subscript, value_ty, true)
            }
            Type::LiteralValue(literal) if literal.is_string() => {
                self.infer_expression(slice, TypeContext::default());
                // For stringified TypeAlias; remove once properly supported
                todo_type!("string literal subscripted in type expression")
            }
            Type::Union(union) => self.infer_union_subscript_type_expression(
                subscript,
                union,
                union.elements(db).iter().copied(),
            ),
            _ => {
                if !self.in_string_annotation() {
                    self.infer_expression(slice, TypeContext::default());
                }
                if let Some(builder) = self.context.report_lint(&INVALID_TYPE_FORM, subscript) {
                    builder.into_diagnostic(format_args!(
                        "Invalid subscript of object of type `{}` in a {}",
                        value_ty.display(db, env),
                        self.type_expression_context()
                    ));
                }
                Type::unknown()
            }
        }
    }

    fn infer_union_subscript_type_expression(
        &mut self,
        subscript: &ast::ExprSubscript,
        union: UnionType<'db>,
        operands: impl Iterator<Item = Type<'db>>,
    ) -> Type<'db> {
        let db = self.db();
        let mut union_builder = UnionBuilder::new(db, self.program_environment())
            .or_recursively_defined(union.recursively_defined(db));

        for (index, operand) in operands.enumerate() {
            let mut speculative_builder = self.speculate();
            let subscript_ty =
                speculative_builder.infer_subscript_type_expression(subscript, operand);
            if index == 0 {
                self.extend(speculative_builder);
            } else {
                self.context.extend(&speculative_builder.context.finish());
            }
            union_builder = union_builder.add(subscript_ty);
        }

        union_builder.build()
    }

    fn infer_parameterized_legacy_typing_alias(
        &mut self,
        subscript_node: &ast::ExprSubscript,
        alias: LegacyStdlibAlias,
    ) -> Type<'db> {
        let db = self.db();
        let arguments = &*subscript_node.slice;
        let args = if let ast::Expr::Tuple(t) = arguments {
            &*t.elts
        } else {
            std::slice::from_ref(arguments)
        };

        let AliasSpec {
            class,
            expected_argument_number,
        } = alias.alias_spec();

        if args.len() != expected_argument_number {
            if let Some(builder) = self.context.report_lint(&INVALID_TYPE_FORM, subscript_node) {
                let noun = if expected_argument_number == 1 {
                    "argument"
                } else {
                    "arguments"
                };
                builder.into_diagnostic(format_args!(
                    "Legacy alias `{alias}` expected exactly {expected_argument_number} {noun}, \
                    got {}",
                    args.len()
                ));
            }
        }
        let ty = class.to_specialized_instance(
            db,
            self.program_environment(),
            args.iter()
                .map(|node| self.infer_type_expression(node))
                .collect::<Vec<_>>(),
        );
        if arguments.is_tuple_expr() {
            self.store_expression_type(arguments, ty);
        }
        ty
    }

    /// Infer the type of a `Callable[...]` type expression.
    pub(crate) fn infer_callable_type(&mut self, subscript: &ast::ExprSubscript) -> Type<'db> {
        fn inner<'db>(
            builder: &mut TypeInferenceBuilder<'db, '_>,
            subscript: &ast::ExprSubscript,
        ) -> Type<'db> {
            let db = builder.db();

            let arguments_slice = &*subscript.slice;

            let mut arguments = match arguments_slice {
                ast::Expr::Tuple(tuple) => Either::Left(tuple.iter()),
                _ => {
                    builder.infer_callable_parameter_types(arguments_slice);
                    Either::Right(std::iter::empty::<&ast::Expr>())
                }
            };

            let first_argument = arguments.next();

            let previously_allowed_concatenate = builder
                .context
                .inference_flags
                .replace(InferenceFlags::IN_VALID_CONCATENATE_CONTEXT, true);
            let parameters =
                first_argument.and_then(|arg| builder.infer_callable_parameter_types(arg));
            builder.context.inference_flags.set(
                InferenceFlags::IN_VALID_CONCATENATE_CONTEXT,
                previously_allowed_concatenate,
            );

            let return_type = arguments
                .next()
                .map(|arg| builder.infer_type_expression(arg));

            let callable_type = if parameters.is_none()
                && let Some(first_argument) = first_argument
                && let ast::Expr::List(list) = first_argument
                && let [single_param] = &list.elts[..]
                && single_param.is_ellipsis_literal_expr()
            {
                builder.store_expression_type(single_param, Type::unknown());
                if let Some(mut diagnostic) = builder.report_invalid_type_expression(
                    first_argument,
                    "`[...]` is not a valid parameter list for `Callable`",
                ) {
                    if let Some(returns) = return_type {
                        diagnostic.set_primary_annotation_message(format_args!(
                            "Did you mean `Callable[..., {}]`?",
                            returns.display(db, builder.program_environment())
                        ));
                        if !builder.in_string_annotation()
                            && !source_text(db, builder.file())
                                .contains_line_break(first_argument.range())
                        {
                            diagnostic.help("Replace `[...]` with `...`");
                            diagnostic.set_fix(Fix::unsafe_edit(Edit::range_replacement(
                                "...".to_string(),
                                first_argument.range(),
                            )));
                        }
                    }
                }
                Type::single_callable(
                    db,
                    Signature::new(
                        Parameters::unknown(),
                        return_type.unwrap_or_else(Type::unknown),
                    ),
                )
            } else {
                let correct_argument_number = if let Some(third_argument) = arguments.next() {
                    builder.infer_type_expression(third_argument);
                    for argument in arguments {
                        builder.infer_type_expression(argument);
                    }
                    false
                } else {
                    return_type.is_some()
                };

                if !correct_argument_number {
                    report_invalid_arguments_to_callable(&builder.context, subscript);
                }

                if correct_argument_number
                    && let (Some(parameters), Some(return_type)) = (parameters, return_type)
                {
                    Type::single_callable(db, Signature::new(parameters, return_type))
                } else {
                    Type::Callable(CallableType::unknown(db))
                }
            };

            // `Signature` / `Parameters` are not a `Type` variant, so we're storing
            // the outer callable type on these expressions instead.
            builder.store_expression_type(arguments_slice, callable_type);
            if let Some(first_argument) = first_argument {
                builder.store_expression_type(first_argument, callable_type);
            }

            callable_type
        }

        // There is disagreement among type checkers about whether `Callable` annotations
        // in the global scope or similar should be considered to create an implicit generic context.
        // For now, we do not report unbound type variables in any `Callable` contexts, but we may
        // decide to revisit this in the future.
        let previous_check_unbound_typevars = self
            .context
            .inference_flags
            .replace(InferenceFlags::CHECK_UNBOUND_TYPEVARS, false);
        let result = inner(self, subscript);
        self.context.inference_flags.set(
            InferenceFlags::CHECK_UNBOUND_TYPEVARS,
            previous_check_unbound_typevars,
        );
        result
    }

    fn infer_parameterized_special_form_type_expression(
        &mut self,
        subscript: &ast::ExprSubscript,
        special_form: SpecialFormType,
    ) -> Type<'db> {
        let env = self.program_environment();
        let db = self.db();
        let arguments_slice = &*subscript.slice;
        match special_form {
            SpecialFormType::Annotated => self
                .parse_subscription_of_annotated_special_form(
                    subscript,
                    Self::infer_type_expression,
                )
                .unwrap_or_else(Type::unknown),
            SpecialFormType::Literal => match self.infer_literal_parameter_type(arguments_slice) {
                Ok(ty) => ty,
                Err(nodes) => {
                    for node in nodes {
                        let Some(builder) = self.context.report_lint(&INVALID_TYPE_FORM, node)
                        else {
                            continue;
                        };
                        builder.into_diagnostic(
                            "Type arguments for `Literal` must be `None`, \
                            a literal value (int, bool, str, or bytes), or an enum member",
                        );
                    }
                    Type::unknown()
                }
            },
            SpecialFormType::Optional => {
                let param_type = self.infer_type_expression(arguments_slice);
                UnionType::from_two_elements_leave_aliases(db, env, param_type, Type::none(db, env))
            }
            SpecialFormType::Union => {
                // TODO: Support the union of a `TypeVarTuple`'s elements. Until then, reject
                // `Union[*Ts]` and recover to `object` rather than treating `Ts` as one member.
                let arguments = if let ast::Expr::Tuple(tuple) = arguments_slice {
                    &*tuple.elts
                } else {
                    std::slice::from_ref(arguments_slice)
                };
                let mut has_unpacked_typevartuple = false;
                let union_ty = UnionType::from_elements_leave_aliases(
                    db,
                    env,
                    arguments.iter().map(|argument| {
                        let ty = self.infer_type_expression(argument);
                        if self
                            .type_expression_flags(argument)
                            .contains(TypeExpressionFlags::UNPACK)
                        {
                            let is_typevartuple =
                                matches!(
                                    ty,
                                    Type::TypeVar(typevar) if typevar.is_typevartuple(db)
                                ) || if let ast::Expr::Subscript(subscript) = argument {
                                    matches!(
                                        self.expression_type(&subscript.slice),
                                        Type::TypeVar(typevar) if typevar.is_typevartuple(db)
                                    )
                                } else {
                                    false
                                };

                            if is_typevartuple {
                                has_unpacked_typevartuple = true;
                                if !ty.is_unknown()
                                    && let Some(builder) =
                                        self.context.report_lint(&INVALID_TYPE_FORM, argument)
                                {
                                    diagnostic::add_type_expression_reference_link(
                                        builder.into_diagnostic(
                                            "Unpacking a `TypeVarTuple` in `Union` \
                                            is not supported",
                                        ),
                                    );
                                }
                            }
                        }
                        ty
                    }),
                );
                let ty = if has_unpacked_typevartuple {
                    Type::object()
                } else {
                    union_ty
                };
                if arguments_slice.is_tuple_expr() {
                    self.store_expression_type(arguments_slice, ty);
                }
                ty
            }
            SpecialFormType::TypingCallable | SpecialFormType::CollectionsAbcCallable => {
                self.infer_callable_type(subscript)
            }

            // `ty_extensions` special forms
            SpecialFormType::Not => {
                let arguments = if let ast::Expr::Tuple(tuple) = arguments_slice {
                    &*tuple.elts
                } else {
                    std::slice::from_ref(arguments_slice)
                };
                let num_arguments = arguments.len();
                let negated_type = if num_arguments == 1 {
                    self.infer_type_expression(&arguments[0]).negate(db, env)
                } else {
                    if !self.in_string_annotation() {
                        for argument in arguments {
                            self.infer_expression(argument, TypeContext::default());
                        }
                    }
                    report_invalid_argument_number_to_special_form(
                        &self.context,
                        subscript,
                        special_form,
                        num_arguments,
                        1,
                    );
                    Type::unknown()
                };
                if arguments_slice.is_tuple_expr() {
                    self.store_expression_type(arguments_slice, negated_type);
                }
                negated_type
            }
            SpecialFormType::Intersection => {
                let elements = match arguments_slice {
                    ast::Expr::Tuple(tuple) => Either::Left(tuple.iter()),
                    element => Either::Right(std::iter::once(element)),
                };

                let ty = elements
                    .fold(IntersectionBuilder::new(db, env), |builder, element| {
                        builder.add_positive(self.infer_type_expression(element))
                    })
                    .build();

                if matches!(arguments_slice, ast::Expr::Tuple(_)) {
                    self.store_expression_type(arguments_slice, ty);
                }
                ty
            }
            SpecialFormType::Top => {
                let arguments = if let ast::Expr::Tuple(tuple) = arguments_slice {
                    &*tuple.elts
                } else {
                    std::slice::from_ref(arguments_slice)
                };
                let num_arguments = arguments.len();
                let arg = if num_arguments == 1 {
                    self.infer_type_expression(&arguments[0])
                } else {
                    if !self.in_string_annotation() {
                        for argument in arguments {
                            self.infer_expression(argument, TypeContext::default());
                        }
                    }
                    report_invalid_argument_number_to_special_form(
                        &self.context,
                        subscript,
                        special_form,
                        num_arguments,
                        1,
                    );
                    Type::unknown()
                };
                arg.top_materialization(db, env)
            }
            SpecialFormType::Bottom => {
                let arguments = if let ast::Expr::Tuple(tuple) = arguments_slice {
                    &*tuple.elts
                } else {
                    std::slice::from_ref(arguments_slice)
                };
                let num_arguments = arguments.len();
                let arg = if num_arguments == 1 {
                    self.infer_type_expression(&arguments[0])
                } else {
                    if !self.in_string_annotation() {
                        for argument in arguments {
                            self.infer_expression(argument, TypeContext::default());
                        }
                    }
                    report_invalid_argument_number_to_special_form(
                        &self.context,
                        subscript,
                        special_form,
                        num_arguments,
                        1,
                    );
                    Type::unknown()
                };
                arg.bottom_materialization(db, env)
            }
            SpecialFormType::TypeOf => {
                let arguments = if let ast::Expr::Tuple(tuple) = arguments_slice {
                    &*tuple.elts
                } else {
                    std::slice::from_ref(arguments_slice)
                };
                let num_arguments = arguments.len();
                let type_of_type = if num_arguments == 1 {
                    // N.B. This uses `infer_expression` rather than `infer_type_expression`
                    self.infer_expression(&arguments[0], TypeContext::default())
                } else {
                    if !self.in_string_annotation() {
                        for argument in arguments {
                            self.infer_expression(argument, TypeContext::default());
                        }
                    }
                    report_invalid_argument_number_to_special_form(
                        &self.context,
                        subscript,
                        special_form,
                        num_arguments,
                        1,
                    );
                    Type::unknown()
                };
                if arguments_slice.is_tuple_expr() {
                    self.store_expression_type(arguments_slice, type_of_type);
                }
                type_of_type
            }
            SpecialFormType::TypeForm => {
                let arguments = if let ast::Expr::Tuple(tuple) = arguments_slice {
                    &*tuple.elts
                } else {
                    std::slice::from_ref(arguments_slice)
                };
                let type_argument = if let [argument] = arguments {
                    self.infer_type_expression(argument)
                } else {
                    let num_arguments = arguments.len();

                    if !self.in_string_annotation() {
                        for argument in arguments {
                            self.infer_expression(argument, TypeContext::default());
                        }
                    }
                    report_invalid_argument_number_to_special_form(
                        &self.context,
                        subscript,
                        special_form,
                        num_arguments,
                        1,
                    );

                    Type::unknown()
                };
                if arguments_slice.is_tuple_expr() {
                    self.store_expression_type(arguments_slice, type_argument);
                }
                TypeFormType::from_type_expression(db, type_argument)
            }

            SpecialFormType::CallableTypeOf | SpecialFormType::RegularCallableTypeOf => {
                let arguments = if let ast::Expr::Tuple(tuple) = arguments_slice {
                    &*tuple.elts
                } else {
                    std::slice::from_ref(arguments_slice)
                };
                let num_arguments = arguments.len();

                if num_arguments != 1 {
                    if !self.in_string_annotation() {
                        for argument in arguments {
                            self.infer_expression(argument, TypeContext::default());
                        }
                    }
                    report_invalid_argument_number_to_special_form(
                        &self.context,
                        subscript,
                        special_form,
                        num_arguments,
                        1,
                    );
                    if arguments_slice.is_tuple_expr() {
                        self.store_expression_type(arguments_slice, Type::unknown());
                    }
                    return Type::unknown();
                }

                let argument_type = self.infer_expression(&arguments[0], TypeContext::default());
                let Some(callable_type) = argument_type
                    .try_upcast_to_callable_with_recursive_fallback(
                        db,
                        env,
                        self.recursive_type_expression_definition(),
                    )
                    .map(|callables| {
                        if special_form == SpecialFormType::RegularCallableTypeOf {
                            callables
                                .map(|callable| callable.into_regular(db))
                                .to_type(db, env)
                        } else {
                            callables.to_type(db, env)
                        }
                    })
                else {
                    if let Some(builder) = self
                        .context
                        .report_lint(&INVALID_TYPE_FORM, arguments_slice)
                    {
                        builder.into_diagnostic(format_args!(
                            "Expected the first argument to `{special_form}` \
                                 to be a callable object, \
                                 but got an object of type `{actual_type}`",
                            actual_type = argument_type.display(db, env)
                        ));
                    }
                    if arguments_slice.is_tuple_expr() {
                        self.store_expression_type(arguments_slice, Type::unknown());
                    }
                    return Type::unknown();
                };

                if arguments_slice.is_tuple_expr() {
                    self.store_expression_type(arguments_slice, callable_type);
                }
                callable_type
            }
            SpecialFormType::LegacyStdlibAlias(alias) => {
                self.infer_parameterized_legacy_typing_alias(subscript, alias)
            }
            SpecialFormType::TypeQualifier(qualifier) => {
                if self.inference_flags().intersects(
                    InferenceFlags::IN_PARAMETER_ANNOTATION
                        | InferenceFlags::IN_RETURN_TYPE
                        | InferenceFlags::IN_TYPE_ALIAS,
                ) {
                    self.report_invalid_type_expression(
                        subscript,
                        format_args!(
                            "Type qualifier `{qualifier}` is not allowed in {}s",
                            self.inference_flags().type_expression_context(),
                        ),
                    );
                } else {
                    self.report_invalid_type_expression(
                        subscript,
                        format_args!(
                            "Type qualifier `{qualifier}` is not allowed in type expressions \
                            (only in annotation expressions)",
                        ),
                    );
                }
                self.infer_type_expression(arguments_slice)
            }
            SpecialFormType::TypeIs => match arguments_slice {
                ast::Expr::Tuple(_) => {
                    if !self.in_string_annotation() {
                        self.infer_expression(arguments_slice, TypeContext::default());
                    }

                    if let Some(builder) = self.context.report_lint(&INVALID_TYPE_FORM, subscript) {
                        let diag = builder.into_diagnostic(
                            "Special form `typing.TypeIs` expected exactly one type parameter",
                        );
                        diagnostic::add_type_expression_reference_link(diag);
                    }

                    Type::unknown()
                }
                _ => {
                    let narrowed = self.infer_type_expression(arguments_slice);
                    let expanded = narrowed.expand_eagerly(db, env);

                    if expanded.is_divergent() {
                        expanded
                    } else {
                        TypeIsType::from_type_expression(self.db(), narrowed)
                    }
                }
            },
            SpecialFormType::TypeGuard => match arguments_slice {
                ast::Expr::Tuple(_) => {
                    if !self.in_string_annotation() {
                        self.infer_expression(arguments_slice, TypeContext::default());
                    }

                    if let Some(builder) = self.context.report_lint(&INVALID_TYPE_FORM, subscript) {
                        let diag = builder.into_diagnostic(
                            "Special form `typing.TypeGuard` expected exactly one type parameter",
                        );
                        diagnostic::add_type_expression_reference_link(diag);
                    }

                    Type::unknown()
                }
                _ => TypeGuardType::unbound(self.db(), self.infer_type_expression(arguments_slice)),
            },
            SpecialFormType::Concatenate => {
                if let Some(builder) = self.context.report_lint(&INVALID_TYPE_FORM, subscript) {
                    let mut diag = builder.into_diagnostic(format_args!(
                        "`typing.Concatenate` is not allowed in this context in a {}",
                        self.type_expression_context()
                    ));
                    diag.info("`typing.Concatenate` is only valid:");
                    diag.info(" - as the first argument to `Callable`");
                    diag.info(" - as a type argument for a `ParamSpec` parameter");
                }

                let arguments = if let ast::Expr::Tuple(tuple) = arguments_slice {
                    &*tuple.elts
                } else {
                    std::slice::from_ref(arguments_slice)
                };

                for (i, argument) in arguments.iter().enumerate() {
                    if argument.is_ellipsis_literal_expr() {
                        // The trailing `...` in `Concatenate[int, str, ...]` is valid;
                        // store without going through type-expression inference.
                        self.store_expression_type(argument, Type::unknown());
                    } else if i < arguments.len() - 1 {
                        let previously_allowed_paramspec = self
                            .context
                            .inference_flags
                            .replace(InferenceFlags::ALLOW_PARAMSPEC_TYPE_EXPR, false);
                        self.infer_type_expression(argument);
                        self.context.inference_flags.set(
                            InferenceFlags::ALLOW_PARAMSPEC_TYPE_EXPR,
                            previously_allowed_paramspec,
                        );
                    } else {
                        let previously_allowed_paramspec = self
                            .context
                            .inference_flags
                            .replace(InferenceFlags::ALLOW_PARAMSPEC_TYPE_EXPR, true);
                        self.infer_type_expression(argument);
                        self.context.inference_flags.set(
                            InferenceFlags::ALLOW_PARAMSPEC_TYPE_EXPR,
                            previously_allowed_paramspec,
                        );
                    }
                }

                if arguments_slice.is_tuple_expr() {
                    self.store_expression_type(arguments_slice, Type::unknown());
                }

                Type::Dynamic(DynamicType::InvalidConcatenateUnknown)
            }
            SpecialFormType::Unpack => {
                self.store_type_expression_flags(
                    ast::ExprRef::from(subscript),
                    TypeExpressionFlags::UNPACK,
                );

                let inference_flags = self.inference_flags();
                let is_nested_unpack =
                    inference_flags.contains(InferenceFlags::IN_UNPACK_TYPE_ARGUMENT);
                let is_nested_kwargs = inference_flags
                    .contains(InferenceFlags::IN_KWARG_ANNOTATION)
                    && inference_flags.contains(InferenceFlags::IN_NESTED_TYPE_EXPRESSION);
                let is_invalid_context = !inference_flags.intersects(
                    InferenceFlags::IN_VARARG_ANNOTATION
                        | InferenceFlags::IN_KWARG_ANNOTATION
                        | InferenceFlags::IN_VALID_UNPACK_CONTEXT,
                );

                let previously_in_unpack_type_argument = self
                    .context
                    .inference_flags
                    .replace(InferenceFlags::IN_UNPACK_TYPE_ARGUMENT, true);
                let inner_ty = if self.in_string_annotation()
                    && (is_nested_unpack || is_nested_kwargs || is_invalid_context)
                {
                    // Invalid string annotations never execute, so their operands must not
                    // produce runtime errors even though their inferred types are still needed.
                    let mut speculative = self.speculate_without_diagnostics();
                    let inner_ty = speculative.infer_type_expression(arguments_slice);
                    self.extend(speculative);
                    inner_ty
                } else {
                    self.infer_type_expression(arguments_slice)
                };
                self.context.inference_flags.set(
                    InferenceFlags::IN_UNPACK_TYPE_ARGUMENT,
                    previously_in_unpack_type_argument,
                );

                if is_nested_unpack {
                    if let Some(builder) = self.context.report_lint(&INVALID_TYPE_FORM, subscript) {
                        diagnostic::add_type_expression_reference_link(
                            builder.into_diagnostic("`Unpack` cannot be nested"),
                        );
                    }
                    return Type::unknown();
                }

                if is_nested_kwargs {
                    if let Some(builder) = self.context.report_lint(&INVALID_TYPE_FORM, subscript) {
                        diagnostic::add_type_expression_reference_link(builder.into_diagnostic(
                            "`Unpack` is only valid as the top-level `**kwargs` annotation form",
                        ));
                    }
                    return Type::unknown();
                }

                if is_invalid_context {
                    if let Some(builder) = self.context.report_lint(&INVALID_TYPE_FORM, subscript) {
                        diagnostic::add_type_expression_reference_link(builder.into_diagnostic(
                            format_args!(
                                "`Unpack` is not allowed in {}s",
                                self.type_expression_context()
                            ),
                        ));
                    }
                    return Type::unknown();
                }

                if self
                    .inference_flags()
                    .contains(InferenceFlags::IN_KWARG_ANNOTATION)
                {
                    return inner_ty;
                }

                let inner_ty = inner_ty.resolve_type_alias(db);

                // Preserve valid unpack targets so that `Unpack[...]` follows the same
                // argument-binding path as an equivalent starred annotation.
                if inner_ty.exact_tuple_instance_spec(db).is_some()
                    || inner_ty.is_typevartuple_or_instance(db)
                {
                    inner_ty
                } else {
                    self.store_type_expression_flags(
                        ast::ExprRef::from(subscript),
                        TypeExpressionFlags::INVALID_UNPACK,
                    );
                    if !inner_ty.is_unknown()
                        && let Some(builder) =
                            self.context.report_lint(&INVALID_TYPE_FORM, subscript)
                    {
                        diagnostic::add_type_expression_reference_link(builder.into_diagnostic(
                            "`Unpack` can only unpack a tuple type or `TypeVarTuple`",
                        ));
                    }
                    Type::homogeneous_tuple(db, env, Type::unknown())
                }
            }
            SpecialFormType::NoReturn
            | SpecialFormType::Never
            | SpecialFormType::AlwaysTruthy
            | SpecialFormType::AlwaysFalsy => {
                if !self.in_string_annotation() {
                    self.infer_expression(arguments_slice, TypeContext::default());
                }

                if let Some(builder) = self.context.report_lint(&INVALID_TYPE_FORM, subscript) {
                    builder.into_diagnostic(format_args!(
                        "Type `{special_form}` expected no type parameter",
                    ));
                }
                Type::unknown()
            }
            SpecialFormType::TypingSelf
            | SpecialFormType::TypeAlias
            | SpecialFormType::TypedDict(_)
            | SpecialFormType::Unknown
            | SpecialFormType::Divergent
            | SpecialFormType::Todo
            | SpecialFormType::Any
            | SpecialFormType::NamedTuple => {
                if !self.in_string_annotation() {
                    self.infer_expression(arguments_slice, TypeContext::default());
                }

                if let Some(builder) = self.context.report_lint(&INVALID_TYPE_FORM, subscript) {
                    builder.into_diagnostic(format_args!(
                        "Special form `{special_form}` expected no type parameter",
                    ));
                }
                Type::unknown()
            }
            SpecialFormType::LiteralString => {
                self.infer_expression(arguments_slice, TypeContext::default());
                if let Some(builder) = self.context.report_lint(&INVALID_TYPE_FORM, subscript) {
                    let mut diag =
                        builder.into_diagnostic("`LiteralString` expects no type parameter");

                    if self
                        .speculate_without_diagnostics()
                        .infer_literal_parameter_type(arguments_slice)
                        .is_ok()
                    {
                        diag.annotate(
                            self.context
                                .secondary(&*subscript.value)
                                .message("Did you mean `Literal`?"),
                        );
                        diag.set_concise_message(
                            "`LiteralString` expects no type parameter - did you mean `Literal`?",
                        );
                        if let Some(action) = diagnostic::import_literal_for_fix(
                            &self.context,
                            subscript.value.start(),
                        ) {
                            diag.help("Replace `LiteralString` with `Literal`");
                            diag.set_fix(Fix::unsafe_edits(
                                Edit::range_replacement(
                                    action.symbol_text().to_string(),
                                    subscript.value.range(),
                                ),
                                action.import().cloned(),
                            ));
                        }
                    }
                }
                Type::unknown()
            }
            SpecialFormType::Type => self.infer_subclass_of_type_expression(arguments_slice),
            SpecialFormType::Tuple => Type::tuple(self.infer_tuple_type_expression(subscript)),
            SpecialFormType::Generic | SpecialFormType::Protocol => {
                if !self.in_string_annotation() {
                    self.infer_expression(arguments_slice, TypeContext::default());
                }
                if let Some(builder) = self.context.report_lint(&INVALID_TYPE_FORM, subscript) {
                    builder.into_diagnostic(format_args!(
                        "`{special_form}` is not allowed in {}s",
                        self.type_expression_context(),
                    ));
                }
                Type::unknown()
            }
        }
    }

    pub(crate) fn infer_literal_parameter_type<'param>(
        &mut self,
        parameters: &'param ast::Expr,
    ) -> Result<Type<'db>, Vec<&'param ast::Expr>> {
        let db = self.db();
        let env = self.program_environment();
        let ty = match parameters {
            ast::Expr::Subscript(ast::ExprSubscript { value, slice, .. }) => {
                let value_ty = self.infer_expression(value, TypeContext::default());
                if matches!(value_ty, Type::SpecialForm(SpecialFormType::Literal)) {
                    let ty = self.infer_literal_parameter_type(slice)?;

                    // This branch deals with annotations such as `Literal[Literal[1]]`.
                    // Here, we store the type for the inner `Literal[1]` expression:
                    self.store_expression_type(parameters, ty);
                    ty
                } else {
                    self.infer_expression(slice, TypeContext::default());
                    self.store_expression_type(parameters, Type::unknown());

                    return Err(vec![parameters]);
                }
            }
            ast::Expr::Tuple(tuple) if !tuple.parenthesized => {
                let mut errors = vec![];
                let mut builder = UnionBuilder::new(db, env);
                for elt in tuple {
                    match self.infer_literal_parameter_type(elt) {
                        Ok(ty) => {
                            builder = builder.add(ty);
                        }
                        Err(nodes) => {
                            errors.extend(nodes);
                        }
                    }
                }
                if errors.is_empty() {
                    let union_type = builder.build();

                    // This branch deals with annotations such as `Literal[1, 2]`. Here, we
                    // store the type for the inner `1, 2` tuple-expression:
                    self.store_expression_type(parameters, union_type);

                    union_type
                } else {
                    self.store_expression_type(parameters, Type::unknown());

                    return Err(errors);
                }
            }

            literal @ (ast::Expr::StringLiteral(_)
            | ast::Expr::BytesLiteral(_)
            | ast::Expr::BooleanLiteral(_)
            | ast::Expr::NoneLiteral(_)) => self.infer_expression(literal, TypeContext::default()),
            literal @ ast::Expr::NumberLiteral(number) if number.value.is_int() => {
                self.infer_expression(literal, TypeContext::default())
            }

            // for negative and positive numbers
            ast::Expr::UnaryOp(unary @ ast::ExprUnaryOp { op, operand, .. })
                if matches!(op, ast::UnaryOp::USub | ast::UnaryOp::UAdd)
                    && matches!(
                        &**operand,
                        ast::Expr::NumberLiteral(ast::ExprNumberLiteral {
                            value: ast::Number::Int(_),
                            ..
                        })
                    ) =>
            {
                let ty = self.infer_unary_expression(unary);
                self.store_expression_type(parameters, ty);
                ty
            }
            // enum members and aliases to literal types
            ast::Expr::Name(_) | ast::Expr::Attribute(_) => {
                let subscript_ty = self.infer_expression(parameters, TypeContext::default());
                match subscript_ty {
                    // type aliases to literal types
                    Type::KnownInstance(KnownInstanceType::TypeAliasType(type_alias)) => {
                        let value_ty = type_alias.value_type(db);
                        if value_ty.is_literal_or_union_of_literals(db, env) {
                            return Ok(value_ty);
                        }
                    }
                    Type::KnownInstance(KnownInstanceType::Literal(ty)) => {
                        return Ok(ty.inner(self.db()));
                    }
                    // `Literal[SomeEnum.Member]`
                    Type::LiteralValue(literal) if literal.is_enum() => {
                        // Avoid promoting values originating from an explicitly annotated literal type.
                        return Ok(Type::LiteralValue(literal.to_unpromotable()));
                    }
                    // `Literal[SingletonEnum.Member]`, where `SingletonEnum.Member` simplifies to
                    // just `SingletonEnum`.
                    Type::NominalInstance(_) if subscript_ty.is_enum(db, env) => {
                        return Ok(subscript_ty);
                    }
                    // suppress false positives for e.g. members of functional-syntax enums
                    Type::Dynamic(DynamicType::Todo(_)) => {
                        return Ok(subscript_ty);
                    }
                    _ => {}
                }
                return Err(vec![parameters]);
            }
            _ => {
                if !self.in_string_annotation() {
                    self.infer_expression(parameters, TypeContext::default());
                }
                return Err(vec![parameters]);
            }
        };

        Ok(if let Type::LiteralValue(literal) = ty {
            // Avoid promoting values originating from an explicitly annotated literal type.
            Type::LiteralValue(literal.to_unpromotable())
        } else {
            ty
        })
    }

    /// Infer the first argument to a `typing.Callable` type expression and returns the
    /// corresponding [`Parameters`].
    ///
    /// It returns `None` if the argument is invalid i.e., not a list of types, parameter
    /// specification, `typing.Concatenate`, or `...`.
    fn infer_callable_parameter_types(
        &mut self,
        parameters: &ast::Expr,
    ) -> Option<Parameters<'db>> {
        let db = self.db();
        match parameters {
            ast::Expr::EllipsisLiteral(ast::ExprEllipsisLiteral { .. }) => {
                return Some(Parameters::gradual_form());
            }
            ast::Expr::List(ast::ExprList { elts: params, .. }) => {
                if let [ast::Expr::EllipsisLiteral(_)] = &params[..] {
                    // Return `None` here so that we emit a specific diagnostic at the callsite.
                    return None;
                }

                let mut parameters = Vec::with_capacity(params.len());

                let previously_in_valid_unpack_context = self
                    .context
                    .inference_flags
                    .replace(InferenceFlags::IN_VALID_UNPACK_CONTEXT, true);
                for param in params {
                    let param_type = self.infer_type_expression(param);
                    let is_unpack = self
                        .type_expression_flags(param)
                        .contains(TypeExpressionFlags::UNPACK);

                    if is_unpack {
                        if let Type::TypeVar(typevar) = param_type
                            && typevar.is_typevartuple(self.db())
                        {
                            parameters.push(
                                Parameter::variadic(Name::new_static("args"))
                                    .with_annotated_type(Type::TypeVar(typevar))
                                    .with_starred_annotation(),
                            );
                            continue;
                        }

                        if param_type.exact_tuple_instance_spec(self.db()).is_some() {
                            parameters.push(
                                Parameter::variadic(Name::new_static("args"))
                                    .with_annotated_type(param_type)
                                    .with_starred_annotation(),
                            );
                            continue;
                        }
                    }

                    parameters
                        .push(Parameter::positional_only(None).with_annotated_type(param_type));
                }
                self.context.inference_flags.set(
                    InferenceFlags::IN_VALID_UNPACK_CONTEXT,
                    previously_in_valid_unpack_context,
                );

                return Some(Parameters::from_annotation(db, parameters));
            }
            ast::Expr::Subscript(subscript) => {
                let value_ty = self.infer_expression(&subscript.value, TypeContext::default());

                if matches!(value_ty, Type::SpecialForm(SpecialFormType::Concatenate)) {
                    return Some(self.infer_concatenate_special_form(subscript));
                }

                self.infer_subscript_type_expression(subscript, value_ty);

                // Non-Concatenate subscript (e.g. Unpack): fall back to todo
                return Some(Parameters::todo());
            }
            ast::Expr::Name(_) | ast::Expr::Attribute(_) => {
                if parameters
                    .as_name_expr()
                    .is_some_and(ast::ExprName::is_invalid)
                {
                    // This is a special case to avoid raising the error suggesting what the first
                    // argument should be. This only happens when there's already a syntax error like
                    // `Callable[]`.
                    return None;
                }
                let previously_allowed_paramspec = self
                    .context
                    .inference_flags
                    .replace(InferenceFlags::ALLOW_PARAMSPEC_TYPE_EXPR, true);
                let parameters_type = self.infer_type_expression_no_store(parameters);
                self.context.inference_flags.set(
                    InferenceFlags::ALLOW_PARAMSPEC_TYPE_EXPR,
                    previously_allowed_paramspec,
                );
                if let Type::TypeVar(tvar) = parameters_type
                    && tvar.is_paramspec(self.db())
                {
                    return Some(Parameters::paramspec(db, tvar));
                }
                if parameters_type == Type::Dynamic(DynamicType::InvalidConcatenateUnknown) {
                    // Avoid emitting a confusing error here saying that the first argument to
                    // `Callable` must be "Concatenate, `...`, a parameter list or a ParamSpec"
                    // if the first argument *was* in fact `Concatenate` -- it was just used
                    // incorrectly. We'll have emitted an error elsewhere about the invalid use.
                    return Some(Parameters::unknown());
                }
            }
            ast::Expr::StringLiteral(string) => {
                if let Some(parsed) =
                    parse_string_annotation(&self.context, self.inference_flags(), string)
                {
                    self.string_annotations
                        .insert(ruff_python_ast::ExprRef::StringLiteral(string).into());
                    let node_key = self.enclosing_node_key(string.into());

                    let previous_deferred_state = self.replace_deferred_state(
                        DeferredExpressionState::InStringAnnotation(node_key),
                    );
                    let result = matches!(
                        parsed.expr(),
                        ast::Expr::Name(_) | ast::Expr::Attribute(_) | ast::Expr::Subscript(_)
                    )
                    .then(|| self.infer_callable_parameter_types(parsed.expr()));
                    self.deferred_state = previous_deferred_state;

                    if let Some(result) = result {
                        return result;
                    }
                }
            }
            _ => {}
        }
        if let Some(builder) = self.context.report_lint(&INVALID_TYPE_FORM, parameters) {
            let diag = builder.into_diagnostic(format_args!(
                "The first argument to `Callable` must be either a list of types, \
                ParamSpec, Concatenate, or `...`",
            ));
            diagnostic::add_type_expression_reference_link(diag);
        }
        None
    }

    /// Infer the parameter types represented by a `typing.Concatenate` special form.
    pub(super) fn infer_concatenate_special_form(
        &mut self,
        subscript: &ast::ExprSubscript,
    ) -> Parameters<'db> {
        let db = self.db();
        let previous_concatenate_context = self
            .context
            .inference_flags
            .replace(InferenceFlags::IN_VALID_CONCATENATE_CONTEXT, false);

        let arguments_slice = &*subscript.slice;
        let arguments = if let ast::Expr::Tuple(tuple) = arguments_slice {
            &*tuple.elts
        } else {
            std::slice::from_ref(arguments_slice)
        };

        let (last_arg, prefix_args) = match arguments.split_last() {
            Some((last_arg, prefix_args)) if !prefix_args.is_empty() => (last_arg, prefix_args),
            _ => {
                if !self.in_string_annotation() {
                    for argument in arguments {
                        self.infer_expression(argument, TypeContext::default());
                    }
                }
                if let Some(builder) = self.context.report_lint(&INVALID_TYPE_FORM, subscript) {
                    builder.into_diagnostic(format_args!(
                        "`typing.Concatenate` requires at least 2 arguments when used in a \
                        type expression (got {})",
                        arguments.len()
                    ));
                }
                if arguments_slice.is_tuple_expr() {
                    self.store_expression_type(arguments_slice, Type::unknown());
                }
                return Parameters::gradual_form();
            }
        };

        let previously_allowed_paramspec = self
            .context
            .inference_flags
            .replace(InferenceFlags::ALLOW_PARAMSPEC_TYPE_EXPR, false);
        let prefix_params = prefix_args
            .iter()
            .map(|arg| {
                Parameter::positional_only(None)
                    .with_annotated_type(self.infer_type_expression(arg))
            })
            .collect();
        self.context.inference_flags.set(
            InferenceFlags::ALLOW_PARAMSPEC_TYPE_EXPR,
            previously_allowed_paramspec,
        );

        let parameters = self
            .infer_concatenate_tail(last_arg)
            .map(|tail| Parameters::concatenate(db, prefix_params, tail));

        if arguments_slice.is_tuple_expr() {
            // TODO: What type to store for the argument slice in `Concatenate` because
            // `Parameters` is not a `Type` variant?
            self.store_expression_type(arguments_slice, Type::unknown());
        }

        let result = parameters.unwrap_or_else(Parameters::unknown);

        self.context.inference_flags.set(
            InferenceFlags::IN_VALID_CONCATENATE_CONTEXT,
            previous_concatenate_context,
        );
        result
    }

    /// Infer the last argument to a `typing.Concatenate` special form, which can be either `...`
    /// (for gradual typing), a `ParamSpec` type variable, or a string annotation that evaluates to
    /// a `ParamSpec` type variable.
    fn infer_concatenate_tail(&mut self, expr: &ast::Expr) -> Option<ConcatenateTail<'db>> {
        match expr {
            ast::Expr::EllipsisLiteral(_) => Some(ConcatenateTail::Gradual),
            ast::Expr::Name(_) | ast::Expr::Attribute(_) => {
                if expr.as_name_expr().is_some_and(ast::ExprName::is_invalid) {
                    return None;
                }
                let previously_allowed_paramspec = self
                    .context
                    .inference_flags
                    .replace(InferenceFlags::ALLOW_PARAMSPEC_TYPE_EXPR, true);
                let expr_type = self.infer_type_expression_no_store(expr);
                self.context.inference_flags.set(
                    InferenceFlags::ALLOW_PARAMSPEC_TYPE_EXPR,
                    previously_allowed_paramspec,
                );
                let Type::TypeVar(typevar) = expr_type else {
                    // `Concatenate` *is* allowed inside `Concatenate`, so avoid emitting here a diagnostic
                    // saying that the argument is invalid if the inner type is an invalid use of the
                    // `Concatenate` special form (we'll already have complained about the invalid use
                    // elsewhere)
                    if expr_type != Type::Dynamic(DynamicType::InvalidConcatenateUnknown) {
                        report_invalid_concatenate_last_arg(&self.context, expr, expr_type);
                    }
                    return None;
                };
                if !typevar.is_paramspec(self.db()) {
                    report_invalid_concatenate_last_arg(&self.context, expr, expr_type);
                    return None;
                }
                Some(ConcatenateTail::ParamSpec(typevar))
            }
            ast::Expr::StringLiteral(string) => {
                let Some(parsed) =
                    parse_string_annotation(&self.context, self.inference_flags(), string)
                else {
                    report_invalid_concatenate_last_arg(&self.context, expr, Type::unknown());
                    return None;
                };

                self.string_annotations
                    .insert(ruff_python_ast::ExprRef::StringLiteral(string).into());
                let node_key = self.enclosing_node_key(string.into());

                if !matches!(
                    parsed.expr(),
                    ast::Expr::Name(_) | ast::Expr::Attribute(_) | ast::Expr::Subscript(_)
                ) {
                    report_invalid_concatenate_last_arg(&self.context, expr, Type::unknown());
                    return None;
                }

                let previous_deferred_state = self
                    .replace_deferred_state(DeferredExpressionState::InStringAnnotation(node_key));
                let result = self.infer_concatenate_tail(parsed.expr());
                self.deferred_state = previous_deferred_state;

                result
            }
            _ => {
                let ty = self.infer_type_expression(expr);
                if ty != Type::Dynamic(DynamicType::InvalidConcatenateUnknown) {
                    report_invalid_concatenate_last_arg(&self.context, expr, ty);
                }
                None
            }
        }
    }

    /// Check whether a type variable can be used in the current type expression.
    ///
    /// Unbound variables fall back to `Unknown`. Bound variables retain their type so that an
    /// invalid scope does not also make `Callable[P, R]` or `tuple[*Ts]` appear malformed.
    fn check_type_variable_scope(&self, expression: &ast::Expr, ty: Type<'db>) -> Type<'db> {
        let db = self.db();
        if let Type::TypeVar(typevar) = ty
            && !typevar.typevar(db).is_self(db)
            && self
                .inference_flags()
                .contains(InferenceFlags::IN_INIT_RECEIVER_ANNOTATION)
            && let Some(owner) = typevar.binding_context(db).definition()
            && Some(owner) != self.typevar_binding_context
            && let Some(builder) = self
                .context
                .report_lint(&INVALID_INIT_TYPE_VARIABLE, expression)
        {
            let mut diagnostic = builder.into_diagnostic(format_args!(
                "First parameter of `__init__` cannot use type variable `{}` from an outer scope",
                typevar.name(db)
            ));
            diagnostic.set_concise_message(format_args!(
                "First parameter of `__init__` cannot use type variable `{}` from an outer scope",
                typevar.name(db)
            ));
            diagnostic.set_primary_annotation_message(format_args!(
                "`{}` used in the first parameter's annotation here",
                typevar.name(db)
            ));
            let owner_span = match binding_type(db, owner) {
                Type::ClassLiteral(class) => Some(class.header_span(db)),
                Type::FunctionLiteral(function) => Some(function.spans(db).signature),
                _ => None,
            };
            if let Some(owner_span) = owner_span {
                diagnostic.annotate(Annotation::secondary(owner_span).message(format_args!(
                    "`{}` is bound to this enclosing scope",
                    typevar.name(db)
                )));
            }
            diagnostic.info(
                "Using type variables from an outer scope can make the constructed type ambiguous",
            );
            diagnostic.help(
                "Use a type variable scoped to `__init__`, or omit the first parameter's annotation",
            );
            diagnostic
                .info("See https://typing.python.org/en/latest/spec/constructors.html#init-method");
        }

        // Legacy aliases introduce independent type parameters. PEP 695 aliases can instead
        // capture their enclosing class's parameters.
        if let Type::TypeVar(typevar) = ty
            && self
                .inference_flags()
                .contains(InferenceFlags::IN_TYPE_ALIAS)
            && self.typevar_binding_context.is_some_and(|definition| {
                matches!(definition.kind(db), DefinitionKind::AnnotatedAssignment(_))
            })
            && let Some(owner) = typevar.binding_context(db).definition()
            && matches!(owner.kind(db), DefinitionKind::Class(_))
        {
            self.report_invalid_type_expression(
                expression,
                format_args!(
                    "Type alias cannot capture class-scoped type variable `{}`",
                    typevar.name(db)
                ),
            );
            return ty;
        }

        let Type::KnownInstance(KnownInstanceType::TypeVar(typevar)) = ty else {
            return ty;
        };
        // In a PEP 695 pack default, an earlier parameter of the same generic can still
        // appear as its declaration object. A parameter declared elsewhere is out of scope.
        let unbound_in_pack_default = match self.region {
            InferenceRegion::Deferred(default)
                if matches!(default.kind(db), DefinitionKind::TypeVarTuple(_)) =>
            {
                typevar
                    .definition(db)
                    .is_some_and(|definition| definition.scope(db) != self.scope())
            }
            _ => false,
        };
        if !unbound_in_pack_default
            && !self
                .inference_flags()
                .contains(InferenceFlags::CHECK_UNBOUND_TYPEVARS)
        {
            return ty;
        }
        if let Some(builder) = self.context.report_lint(&UNBOUND_TYPE_VARIABLE, expression) {
            builder.into_diagnostic(format_args!(
                "Type variable `{name}` is not bound to any outer generic context",
                name = typevar.name(db)
            ));
        }
        Type::unknown()
    }
}
