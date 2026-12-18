use std::cmp::Reverse;

use ruff_python_ast::helpers::{map_callable, map_subscript};
use ruff_python_ast::name::QualifiedName;
use ruff_python_ast::str::Quote;
use ruff_python_ast::token::parenthesized_range;
use ruff_python_ast::visitor::transformer::{Transformer, walk_expr};
use ruff_python_ast::{
    self as ast, Decorator, Expr, ExprContext, Operator, PythonVersion, StringLiteralFlags,
};
use ruff_python_codegen::{Generator, Stylist};
use ruff_python_parser::typing::parse_type_annotation;
use ruff_python_semantic::{
    Binding, BindingKind, Modules, NodeId, ScopeKind, SemanticModel, analyze,
};
use ruff_text_size::{Ranged, TextRange};

use crate::Edit;
use crate::Locator;
use crate::checkers::ast::Checker;
use crate::rules::flake8_type_checking::settings::RuntimeSemantics;
use crate::settings::LinterSettings;

/// Represents the kind of an existing or potential typing-only annotation.
///
/// Note that the order of variants is important here. `Runtime` has the highest precedence when
/// calling [`TypingReference::combine`] on two references, followed by `Future`, `Quote`, and
/// `TypingOnly` with the lowest precedence.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum TypingReference {
    /// The reference is in a runtime-evaluated context.
    Runtime,
    /// The reference is in a runtime-ambiguous context.
    RuntimeAmbiguous,
    /// The reference is in a runtime-evaluated context, but the
    /// `lint.future-annotations` setting is enabled.
    ///
    /// This takes precedence if both quoting and future imports are enabled.
    Future,
    /// The reference is in a runtime-evaluated context, but the
    /// `lint.flake8-type-checking.quote-annotations` setting is enabled.
    Quote,
    /// The reference is in a typing-only context.
    TypingOnly,
}

impl TypingReference {
    /// Determine the kind of [`TypingReference`] for all references to a binding.
    pub(crate) fn from_references(
        binding: &Binding,
        semantic: &SemanticModel,
        settings: &LinterSettings,
    ) -> Self {
        let references = binding
            .references()
            .map(|reference_id| semantic.reference(reference_id));
        let mut kind = Self::TypingOnly;
        for reference in references {
            if reference.in_type_checking_block() {
                kind = kind.combine(Self::TypingOnly);
                continue;
            }

            // if we're not in a type checking block, we necessarily need to be within a
            // type definition to be considered a typing reference
            if !reference.in_type_definition() {
                return Self::Runtime;
            }

            if reference.in_runtime_ambiguous_annotation() {
                kind = kind.combine(Self::RuntimeAmbiguous);
                continue;
            }

            if reference.in_typing_only_annotation() || reference.in_string_type_definition() {
                kind = kind.combine(Self::TypingOnly);
                continue;
            }

            // prefer `from __future__ import annotations` to quoting
            if settings.future_annotations
                && !reference.in_typing_only_annotation()
                && reference.in_runtime_evaluated_annotation()
            {
                kind = kind.combine(Self::Future);
                continue;
            }

            if settings.flake8_type_checking.quote_annotations
                && reference.in_runtime_evaluated_annotation()
            {
                kind = kind.combine(Self::Quote);
                continue;
            }

            return Self::Runtime;
        }

        kind
    }

    /// Logically combine two `TypingReference`s into one.
    ///
    /// `TypingReference::Runtime` has the highest precedence, followed by
    /// `TypingReference::Future`, `TypingReference::Quote`, and then `TypingReference::TypingOnly`.
    fn combine(self, other: TypingReference) -> TypingReference {
        self.min(other)
    }

    fn is_runtime(self) -> bool {
        matches!(self, Self::Runtime)
    }
}

/// Returns `true` if the [`Binding`] represents a runtime-required import.
pub(crate) fn is_valid_runtime_import(
    binding: &Binding,
    semantic: &SemanticModel,
    settings: &LinterSettings,
) -> bool {
    if matches!(
        binding.kind,
        BindingKind::Import(..) | BindingKind::FromImport(..) | BindingKind::SubmoduleImport(..)
    ) {
        binding.context.is_runtime()
            && TypingReference::from_references(binding, semantic, settings).is_runtime()
    } else {
        false
    }
}

/// Returns the desired `RuntimeSemantics` for a function's annotations
pub(crate) fn function_annotation_runtime_semantics(
    function_def: &ast::StmtFunctionDef,
    semantic: &SemanticModel,
    settings: &LinterSettings,
) -> RuntimeSemantics {
    decorator_runtime_semantics(&function_def.decorator_list, semantic, settings)
}

/// Returns the desired `RuntimeSemantics` for a class's annotations
pub(crate) fn class_annotation_runtime_semantics(
    class_def: &ast::StmtClassDef,
    semantic: &SemanticModel,
    settings: &LinterSettings,
) -> RuntimeSemantics {
    let semantics = base_class_runtime_semantics(class_def, semantic, settings);
    if matches!(semantics, RuntimeSemantics::Required) {
        return semantics;
    }
    semantics.combine(decorator_runtime_semantics(
        &class_def.decorator_list,
        semantic,
        settings,
    ))
}

/// Returns `RuntimeSemantics` based on a class's base class.
fn base_class_runtime_semantics(
    class_def: &ast::StmtClassDef,
    semantic: &SemanticModel,
    settings: &LinterSettings,
) -> RuntimeSemantics {
    let base_classes = &settings.flake8_type_checking.runtime_evaluated_base_classes;
    if base_classes.is_empty() {
        return RuntimeSemantics::Default;
    }
    let mut result = RuntimeSemantics::Default;
    analyze::class::any_qualified_base_class(class_def, semantic, |qualified_name| {
        match base_classes
            .iter()
            .find(|(base_class, ..)| QualifiedName::from_dotted_name(base_class) == qualified_name)
        {
            Some((_, RuntimeSemantics::Required)) => {
                // Once we encounter a runtime required name we can stop looking
                // at the rest of the names by returning `true`
                result = RuntimeSemantics::Required;
                true
            }
            Some((_, semantics)) => {
                result = semantics.combine(result);
                false
            }
            _ => false,
        }
    });
    result
}

fn decorator_runtime_semantics(
    decorator_list: &[Decorator],
    semantic: &SemanticModel,
    settings: &LinterSettings,
) -> RuntimeSemantics {
    let decorators = &settings.flake8_type_checking.runtime_evaluated_decorators;
    if decorators.is_empty() {
        return RuntimeSemantics::Default;
    }
    let mut result = RuntimeSemantics::Default;
    for decorator in decorator_list {
        let expression = map_callable(&decorator.expression);
        match semantic
            // First try to resolve the qualified name normally for cases like:
            // ```python
            // from mymodule import app
            //
            // @app.get(...)
            // def test(): ...
            //  ```
            .resolve_qualified_name(expression)
            // If we can't resolve the name, then try resolving the assignment
            // in order to support cases like:
            // ```python
            // from fastapi import FastAPI
            //
            // app = FastAPI()
            //
            // @app.get(...)
            // def test(): ...
            // ```
            .or_else(|| analyze::typing::resolve_assignment(expression, semantic))
            .and_then(|qualified_name| {
                decorators.iter().find(|(decorator, ..)| {
                    QualifiedName::from_dotted_name(decorator) == qualified_name
                })
            }) {
            Some((_, RuntimeSemantics::Required)) => {
                return RuntimeSemantics::Required;
            }
            Some((_, semantics)) => {
                result = semantics.combine(result);
            }
            _ => {}
        }
    }
    result
}

/// Returns `true` if an annotation will be inspected at runtime by the `dataclasses` module.
///
/// Specifically, detects whether an annotation is to either `dataclasses.InitVar` or
/// `typing.ClassVar` within a `@dataclass` class definition.
///
/// See: <https://docs.python.org/3/library/dataclasses.html#init-only-variables>
pub(crate) fn is_dataclass_meta_annotation(annotation: &Expr, semantic: &SemanticModel) -> bool {
    if !semantic.seen_module(Modules::DATACLASSES) {
        return false;
    }

    // Determine whether the assignment is in a `@dataclass` class definition.
    if let ScopeKind::Class(class_def) = semantic.current_scope().kind {
        if class_def.decorator_list.iter().any(|decorator| {
            semantic.matches_qualified_name(
                map_callable(&decorator.expression),
                &["dataclasses", "dataclass"],
            )
        }) {
            // Determine whether the annotation is `typing.ClassVar`, `dataclasses.InitVar`, or `dataclasses.KW_ONLY`.
            return semantic
                .resolve_qualified_name(map_subscript(annotation))
                .is_some_and(|qualified_name| {
                    matches!(
                        qualified_name.segments(),
                        ["dataclasses", "InitVar" | "KW_ONLY"]
                    ) || semantic.match_typing_qualified_name(&qualified_name, "ClassVar")
                });
        }
    }

    false
}

/// Returns `true` if a function is registered as a `singledispatch` or `singledispatchmethod` interface.
///
/// For example, `fun` below is a `singledispatch` interface:
/// ```python
/// from functools import singledispatch
///
///
/// @singledispatch
/// def fun(arg, verbose=False):
///     ...
/// ```
fn is_singledispatch_interface(
    function_def: &ast::StmtFunctionDef,
    semantic: &SemanticModel,
) -> bool {
    function_def.decorator_list.iter().any(|decorator| {
        semantic
            .resolve_qualified_name(&decorator.expression)
            .is_some_and(|qualified_name| {
                matches!(
                    qualified_name.segments(),
                    ["functools", "singledispatch" | "singledispatchmethod"]
                )
            })
    })
}

/// Returns `true` if a function is registered as a `singledispatch` or `singledispatchmethod` implementation.
///
/// For example, `_` below is a `singledispatch` implementation:
/// ```python
/// from functools import singledispatch
///
///
/// @singledispatch
/// def fun(arg, verbose=False):
///     ...
///
/// @fun.register
/// def _(arg: int, verbose=False):
///     ...
/// ```
pub(crate) fn is_singledispatch_implementation(
    function_def: &ast::StmtFunctionDef,
    semantic: &SemanticModel,
) -> bool {
    function_def.decorator_list.iter().any(|decorator| {
        let Expr::Attribute(attribute) = &decorator.expression else {
            return false;
        };

        if attribute.attr.as_str() != "register" {
            return false;
        }

        let Some(id) = semantic.lookup_attribute(attribute.value.as_ref()) else {
            return false;
        };

        let binding = semantic.binding(id);
        let Some(function_def) = binding
            .kind
            .as_function_definition()
            .map(|id| &semantic.scopes[*id])
            .and_then(|scope| scope.kind.as_function())
        else {
            return false;
        };

        is_singledispatch_interface(function_def, semantic)
    })
}

/// Wrap a type annotation in quotes.
///
/// This requires more than just wrapping the reference itself in quotes. For example:
/// - When quoting `Series` in `Series[pd.Timestamp]`, we want `"Series[pd.Timestamp]"`.
/// - When quoting `kubernetes` in `kubernetes.SecurityContext`, we want `"kubernetes.SecurityContext"`.
/// - When quoting `Series` in `Series["pd.Timestamp"]`, we want `"Series[pd.Timestamp]"`.
/// - When quoting `Series` in `Series[Literal["pd.Timestamp"]]`, we want `"Series[Literal['pd.Timestamp']]"`.
///
/// In general, when expanding a component of a call chain, we want to quote the entire call chain.
pub(crate) fn quote_annotation(
    node_id: NodeId,
    semantic: &SemanticModel,
    stylist: &Stylist,
    locator: &Locator,
    flags: StringLiteralFlags,
) -> Edit {
    let expr = semantic.expression(node_id).expect("Expression not found");
    if let Some(parent_id) = semantic.parent_expression_id(node_id) {
        match semantic.expression(parent_id) {
            Some(Expr::Subscript(parent)) if expr == parent.value.as_ref() => {
                // If we're quoting the value of a subscript, we need to quote the entire
                // expression. For example, when quoting `DataFrame` in `DataFrame[int]`, we
                // should generate `"DataFrame[int]"`.
                return quote_annotation(parent_id, semantic, stylist, locator, flags);
            }
            Some(Expr::Attribute(parent)) if expr == parent.value.as_ref() => {
                // If we're quoting the value of an attribute, we need to quote the entire
                // expression. For example, when quoting `DataFrame` in `pd.DataFrame`, we
                // should generate `"pd.DataFrame"`.
                return quote_annotation(parent_id, semantic, stylist, locator, flags);
            }
            Some(Expr::Call(parent)) if expr == parent.func.as_ref() => {
                // If we're quoting the function of a call, we need to quote the entire
                // expression. For example, when quoting `DataFrame` in `DataFrame()`, we
                // should generate `"DataFrame()"`.
                return quote_annotation(parent_id, semantic, stylist, locator, flags);
            }
            Some(Expr::BinOp(parent)) if parent.op.is_bit_or() => {
                // If we're quoting the left or right side of a binary operation, we need to
                // quote the entire expression. For example, when quoting `DataFrame` in
                // `DataFrame | Series`, we should generate `"DataFrame | Series"`.
                return quote_annotation(parent_id, semantic, stylist, locator, flags);
            }
            _ => {}
        }
    }

    quote_type_expression(expr, semantic, stylist, locator, flags)
}

/// Wrap a type expression in quotes.
///
/// This function assumes that the callee already expanded expression components
/// to the minimum acceptable range for quoting, i.e. the parent node may not be
/// a [`Expr::Subscript`], [`Expr::Attribute`], `[Expr::Call]` or `[Expr::BinOp]`.
///
/// In most cases you want to call [`quote_annotation`] instead, which provides
/// that guarantee by expanding the expression before calling into this function.
pub(crate) fn quote_type_expression(
    expr: &Expr,
    semantic: &SemanticModel,
    stylist: &Stylist,
    locator: &Locator,
    flags: StringLiteralFlags,
) -> Edit {
    // Quote the entire expression.
    let quote_annotator = QuoteAnnotator::new(semantic, stylist, locator, flags);

    Edit::range_replacement(quote_annotator.into_annotation(expr), expr.range())
}

/// Safely remove quotes from a type expression.
///
/// This function handles edge cases like multiline strings correctly
/// by checking for and potentially adding missing parentheses.
pub(crate) fn unquote_annotation_string(
    expr: &Expr,
    annotation_expr: &ast::ExprStringLiteral,
    checker: &Checker,
) -> Edit {
    let fix_string = annotation_expr.value.to_string();

    let fix_string = if (fix_string.contains('\n') || fix_string.contains('\r'))
        && parenthesized_range(
            // Check for parentheses outside the string ("""...""")
            annotation_expr.into(),
            checker.semantic().current_statement().into(),
            checker.source_tokens(),
        )
        .is_none()
        && parenthesized_range(
            // Check for parentheses inside the string """(...)"""
            expr.into(),
            annotation_expr.into(),
            checker.tokens(),
        )
        .is_none()
    {
        format!("({fix_string})")
    } else {
        fix_string
    };
    Edit::range_replacement(fix_string, annotation_expr.range())
}

/// Filter out any [`Edit`]s that are completely contained by any other [`Edit`].
pub(crate) fn filter_contained(edits: Vec<Edit>) -> Vec<Edit> {
    let mut edits = edits;

    // Sort such that the largest edits are prioritized.
    edits.sort_unstable_by_key(|edit| (edit.start(), Reverse(edit.end())));

    // Remove any edits that are completely contained by another edit.
    let mut filtered: Vec<Edit> = Vec::with_capacity(edits.len());
    for edit in edits {
        if !filtered
            .iter()
            .any(|filtered_edit| filtered_edit.range().contains_range(edit.range()))
        {
            filtered.push(edit);
        }
    }
    filtered
}

pub(crate) struct QuoteAnnotator<'a> {
    semantic: &'a SemanticModel<'a>,
    stylist: &'a Stylist<'a>,
    locator: &'a Locator<'a>,
    flags: StringLiteralFlags,
}

impl<'a> QuoteAnnotator<'a> {
    fn new(
        semantic: &'a SemanticModel<'a>,
        stylist: &'a Stylist<'a>,
        locator: &'a Locator<'a>,
        flags: StringLiteralFlags,
    ) -> Self {
        Self {
            semantic,
            stylist,
            locator,
            flags,
        }
    }

    fn into_annotation(self, expr: &Expr) -> String {
        let mut expr_without_forward_references = expr.clone();
        self.visit_expr(&mut expr_without_forward_references);
        let generator = Generator::from(self.stylist);
        // we first generate the annotation with the inverse quote, so we can
        // generate the string literal with the preferred quote
        let subgenerator = Generator::new(self.stylist.indentation(), self.stylist.line_ending());
        let annotation = subgenerator.expr(&expr_without_forward_references);
        generator.expr(&Expr::from(ast::StringLiteral {
            range: TextRange::default(),
            node_index: ruff_python_ast::AtomicNodeIndex::NONE,
            value: annotation.into_boxed_str(),
            flags: self.flags,
        }))
    }

    fn visit_annotated_slice(&self, slice: &mut Expr) {
        // we only want to walk the first tuple element if it exists,
        // anything else should not be transformed
        if let Expr::Tuple(ast::ExprTuple { elts, .. }) = slice {
            if !elts.is_empty() {
                self.visit_expr(&mut elts[0]);
                // The outer annotation will use the preferred quote.
                // As such, any quotes found in metadata elements inside an `Annotated` slice
                // should use the opposite quote to the preferred quote.
                for elt in elts.iter_mut().skip(1) {
                    QuoteRewriter::new(self.stylist).visit_expr(elt);
                }
            }
        }
    }
}

impl Transformer for QuoteAnnotator<'_> {
    fn visit_expr(&self, expr: &mut Expr) {
        match expr {
            Expr::Subscript(ast::ExprSubscript { value, slice, .. }) => {
                if let Some(qualified_name) = self.semantic.resolve_qualified_name(value) {
                    if self
                        .semantic
                        .match_typing_qualified_name(&qualified_name, "Literal")
                    {
                        // The outer annotation will use the preferred quote.
                        // As such, any quotes found inside a `Literal` slice
                        // should use the opposite quote to the preferred quote.
                        QuoteRewriter::new(self.stylist).visit_expr(slice);
                    } else if self
                        .semantic
                        .match_typing_qualified_name(&qualified_name, "Annotated")
                    {
                        self.visit_annotated_slice(slice);
                    } else {
                        self.visit_expr(slice);
                    }
                }
            }
            Expr::StringLiteral(literal) => {
                // try to parse the forward reference and replace the string
                // literal node with the parsed expression, if we fail to
                // parse the forward reference, we just keep treating this
                // like a regular string literal
                if let Ok(annotation) = parse_type_annotation(literal, self.locator.contents()) {
                    *expr = annotation.expression().clone();
                    // we need to visit the parsed expression too
                    // since it may contain forward references itself
                    self.visit_expr(expr);
                }
            }
            _ => {
                walk_expr(self, expr);
            }
        }
    }
}

/// A [`Transformer`] struct that rewrites all strings in an expression
/// to use a specified quotation style
#[derive(Debug)]
struct QuoteRewriter {
    preferred_inner_quote: Quote,
}

impl QuoteRewriter {
    fn new(stylist: &Stylist) -> Self {
        Self {
            preferred_inner_quote: stylist.quote().opposite(),
        }
    }
}

impl Transformer for QuoteRewriter {
    fn visit_string_literal(&self, literal: &mut ast::StringLiteral) {
        literal.flags = literal.flags.with_quote_style(self.preferred_inner_quote);
    }
}

/// Traverses the type expression and checks if the expression can safely
/// be unquoted
pub(crate) fn quotes_are_unremovable(
    semantic: &SemanticModel,
    expr: &Expr,
    target_version: PythonVersion,
) -> bool {
    match expr {
        Expr::BinOp(ast::ExprBinOp {
            left, right, op, ..
        }) => {
            match op {
                Operator::BitOr => {
                    if target_version < PythonVersion::PY310 {
                        return true;
                    }
                    quotes_are_unremovable(semantic, left, target_version)
                        || quotes_are_unremovable(semantic, right, target_version)
                }
                // for now we'll treat uses of other operators as unremovable quotes
                // since that would make it an invalid type expression anyways. We skip
                // walking the nested non-type expressions from `typing.Annotated`, so
                // we don't produce false negatives in this branch.
                _ => true,
            }
        }
        Expr::Starred(ast::ExprStarred {
            value,
            ctx: ExprContext::Load,
            ..
        }) => quotes_are_unremovable(semantic, value, target_version),
        Expr::Subscript(ast::ExprSubscript { value, slice, .. }) => {
            // for subscripts we don't know whether it's safe to do at runtime
            // since the operation may only be available at type checking time.
            // E.g. stubs only generics.
            if !semantic.in_type_checking_block() {
                return true;
            }
            if quotes_are_unremovable(semantic, value, target_version) {
                return true;
            }
            // for `typing.Annotated`, only analyze the first argument, since the rest may
            // contain arbitrary expressions.
            if let Some(qualified_name) = semantic.resolve_qualified_name(value) {
                if semantic.match_typing_qualified_name(&qualified_name, "Annotated") {
                    if let Expr::Tuple(ast::ExprTuple { elts, .. }) = slice.as_ref() {
                        return !elts.is_empty()
                            && quotes_are_unremovable(semantic, &elts[0], target_version);
                    }
                    return false;
                }
            }
            quotes_are_unremovable(semantic, slice, target_version)
        }
        Expr::Attribute(ast::ExprAttribute { value, .. }) => {
            // for attributes we also don't know whether it's safe
            if !semantic.in_type_checking_block() {
                return true;
            }
            quotes_are_unremovable(semantic, value, target_version)
        }
        Expr::List(ast::ExprList { elts, .. }) | Expr::Tuple(ast::ExprTuple { elts, .. }) => {
            for elt in elts {
                if quotes_are_unremovable(semantic, elt, target_version) {
                    return true;
                }
            }
            false
        }
        Expr::Name(name) => {
            semantic.resolve_name(name).is_some() && !is_available_at_runtime(semantic, name)
        }
        _ => false,
    }
}

/// Returns `true` if `name` is guaranteed to be bound at runtime at the current statement.
fn is_available_at_runtime(semantic: &SemanticModel, name: &ast::ExprName) -> bool {
    let allow_typing_only = semantic.in_type_checking_block();
    let Some(binding_id) = semantic.simulate_runtime_load(name, allow_typing_only.into()) else {
        return false;
    };
    let Some(current_statement) = semantic.current_statement_id() else {
        return true;
    };
    let scope = &semantic.scopes[semantic.binding(binding_id).scope];
    for shadowed_id in scope.shadowed_bindings(binding_id) {
        let binding = semantic.binding(shadowed_id);
        if !allow_typing_only && binding.context.is_typing() {
            continue;
        }
        match binding.kind {
            BindingKind::Annotation => continue,
            BindingKind::Deletion | BindingKind::UnboundException(..) => return false,
            _ => {}
        }
        let Some(binding_source) = binding.source else {
            return true;
        };
        let dominator = effective_dominator(semantic, binding_source, allow_typing_only);
        if semantic.dominates(dominator, current_statement) {
            return true;
        }
    }
    false
}

/// Returns the effective dominance anchor for `node_id`, unwrapping `if TYPE_CHECKING:` blocks
/// whose branches execute unconditionally in the corresponding evaluation context.
fn effective_dominator(
    semantic: &SemanticModel,
    mut node_id: NodeId,
    in_type_checking_block: bool,
) -> NodeId {
    while let Some(parent_id) = semantic.parent_statement_id(node_id) {
        if let ast::Stmt::If(stmt_if) = semantic.statement(parent_id)
            && analyze::typing::is_type_checking_block(stmt_if, semantic)
        {
            let stmt_range = semantic.statement(node_id).range();
            let in_unconditional_else = !in_type_checking_block
                && matches!(
                    stmt_if.elif_else_clauses.as_slice(),
                    [else_clause]
                        if else_clause.test.is_none()
                            && else_clause.range().contains_range(stmt_range)
                );
            let in_tc_body =
                in_type_checking_block
                    && stmt_if.body.first().zip(stmt_if.body.last()).is_some_and(
                        |(first, last)| {
                            TextRange::new(first.start(), last.end()).contains_range(stmt_range)
                        },
                    );
            if in_unconditional_else || in_tc_body {
                node_id = parent_id;
                continue;
            }
        }
        break;
    }
    node_id
}
