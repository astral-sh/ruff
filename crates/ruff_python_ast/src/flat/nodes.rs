use crate::StringFlags;
use crate::token::{TokenKind, Tokens};
use ruff_text_size::{Ranged, TextRange};
use std::fmt;
use std::hash::{Hash, Hasher};
use std::iter::FusedIterator;
use std::ops::Deref;

use super::{Ast, AstNode, AstNodeId, ExprKind, List, build};
use crate::{CmpOp, Expr, ExprCompare, Identifier, NodeKind, Parameter, ParameterKind, Pattern};

impl<'a> Identifier<'a> {
    #[inline]
    pub fn as_str(self) -> &'a str {
        self.id().as_str()
    }

    pub fn is_valid(self) -> bool {
        !self.as_str().is_empty()
    }
}

impl Deref for Identifier<'_> {
    type Target = str;

    #[inline]
    fn deref(&self) -> &Self::Target {
        self.as_str()
    }
}

impl fmt::Display for Identifier<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl PartialEq<str> for Identifier<'_> {
    #[inline]
    fn eq(&self, other: &str) -> bool {
        self.as_str() == other
    }
}

impl PartialEq<&str> for Identifier<'_> {
    #[inline]
    fn eq(&self, other: &&str) -> bool {
        self.as_str() == *other
    }
}

/// A literal expression and its borrowed value in a parsed tree.
#[derive(Debug, Copy, Clone)]
pub enum LiteralExpression<'a> {
    StringLiteral(crate::ExprStringLiteral<'a>),
    BytesLiteral(crate::ExprBytesLiteral<'a>),
    NumberLiteral(crate::ExprNumberLiteral<'a>),
    BooleanLiteral(crate::ExprBooleanLiteral<'a>),
    NoneLiteral(crate::ExprNoneLiteral<'a>),
    EllipsisLiteral(crate::ExprEllipsisLiteral<'a>),
}

impl<'a> LiteralExpression<'a> {
    pub fn view(self) -> Expr<'a> {
        match self {
            Self::StringLiteral(node) => node.into(),
            Self::BytesLiteral(node) => node.into(),
            Self::NumberLiteral(node) => node.into(),
            Self::BooleanLiteral(node) => node.into(),
            Self::NoneLiteral(node) => node.into(),
            Self::EllipsisLiteral(node) => node.into(),
        }
    }
    pub fn is_implicit_concatenated(self) -> bool {
        match self {
            Self::StringLiteral(node) => node.value().is_implicit_concatenated(),
            Self::BytesLiteral(node) => node.value().is_implicit_concatenated(),
            _ => false,
        }
    }
}

impl<'a> ExprKind<'a> {
    /// Returns the elements of a list or tuple expression.
    pub fn as_list_or_tuple_elements(self) -> Option<super::NodeList<'a, crate::kind::Expr>> {
        match self {
            ExprKind::List(list) => Some(list.elts()),
            ExprKind::Tuple(tuple) => Some(tuple.elts()),
            _ => None,
        }
    }
}

impl<'a> Expr<'a> {
    /// Returns the elements of a list or tuple expression.
    pub fn as_list_or_tuple_elements(self) -> Option<super::NodeList<'a, crate::kind::Expr>> {
        self.classify().as_list_or_tuple_elements()
    }

    /// Returns the value of an integer literal.
    #[inline]
    pub fn as_int_literal(self) -> Option<crate::Int<&'a str>> {
        self.as_number_literal_expr()?.int_value()
    }

    pub fn as_literal_expr(self) -> Option<LiteralExpression<'a>> {
        Some(match self.classify() {
            ExprKind::StringLiteral(node) => LiteralExpression::StringLiteral(node),
            ExprKind::BytesLiteral(node) => LiteralExpression::BytesLiteral(node),
            ExprKind::NumberLiteral(node) => LiteralExpression::NumberLiteral(node),
            ExprKind::BooleanLiteral(node) => LiteralExpression::BooleanLiteral(node),
            ExprKind::NoneLiteral(node) => LiteralExpression::NoneLiteral(node),
            ExprKind::EllipsisLiteral(node) => LiteralExpression::EllipsisLiteral(node),
            _ => return None,
        })
    }
}

impl Expr<'_> {
    pub fn is_literal_expr(self) -> bool {
        matches!(
            self.node_kind(),
            NodeKind::ExprStringLiteral
                | NodeKind::ExprBytesLiteral
                | NodeKind::ExprNumberLiteral
                | NodeKind::ExprBooleanLiteral
                | NodeKind::ExprNoneLiteral
                | NodeKind::ExprEllipsisLiteral
        )
    }

    #[must_use]
    pub fn expression_value(mut self) -> Self {
        while let ExprKind::Named(named) = self.classify() {
            self = named.value();
        }
        self
    }
}

impl<'a> ExprCompare<'a> {
    pub fn first_operand(self) -> Expr<'a> {
        self.operands().at(0)
    }

    pub fn second_operand(self) -> Expr<'a> {
        self.operands().at(1)
    }

    pub fn first_operator(self) -> CmpOp {
        self.ops().at(0)
    }

    pub fn comparators(self) -> List<'a, AstNodeId<crate::kind::Expr>> {
        self.operands().slice(1..)
    }

    /// Yields each comparison operator and the operand to its right, in source order.
    #[inline]
    pub fn operators_and_comparators(
        self,
    ) -> impl DoubleEndedIterator<Item = (CmpOp, Expr<'a>)>
    + ExactSizeIterator
    + std::iter::FusedIterator
    + Clone {
        self.ops().iter().zip(self.comparators())
    }

    pub fn iter(
        self,
    ) -> impl DoubleEndedIterator<Item = (Expr<'a>, CmpOp, Expr<'a>)>
    + ExactSizeIterator
    + std::iter::FusedIterator
    + Clone {
        let operands = self.operands();
        operands
            .iter()
            .zip(self.ops())
            .zip(operands.slice(1..))
            .map(|((left, op), right)| (left, op, right))
    }
}

/// The original spelling of a self-documenting interpolation such as `f"{ x = }"`.
///
/// Its four boundaries in the shared text buffer delimit the leading text, the expression
/// and the trailing text. Parentheses and comments can occur around the expression, so
/// trimming whitespace from the full text would lose the split.
#[derive(Clone, Copy)]
pub struct DebugText<'a> {
    ast: &'a Ast,
    slot: u32,
}

impl<'a> DebugText<'a> {
    // Defer reading the boundaries and text until needed. Rules that only test whether
    // the interpolation has debug text can answer that from the row alone.
    pub(super) fn new(ast: &'a Ast, slot: u32) -> Self {
        Self { ast, slot }
    }

    fn slice(self, start: usize, end: usize) -> &'a str {
        let bounds = &self.ast.extra[self.slot as usize..];
        &self.ast.text[bounds[start] as usize..bounds[end] as usize]
    }

    /// The full text between the opening brace and the conversion, format spec or closing brace.
    pub(crate) fn as_str(self) -> &'a str {
        self.slice(0, 3)
    }

    /// The text between the opening brace and the expression.
    pub fn leading(self) -> &'a str {
        self.slice(0, 1)
    }

    /// The expression as written, e.g. `0x0` in `f"{0x0=}"`.
    pub fn expression(self) -> &'a str {
        self.slice(1, 2)
    }

    /// The text following the expression, including the equals sign.
    pub fn trailing(self) -> &'a str {
        self.slice(2, 3)
    }

    pub(super) fn parts(self) -> build::DebugText<'a> {
        build::DebugText {
            leading: self.leading(),
            expression: self.expression(),
            trailing: self.trailing(),
        }
    }
}

impl fmt::Debug for DebugText<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Debug::fmt(&self.parts(), f)
    }
}

impl PartialEq for DebugText<'_> {
    fn eq(&self, other: &Self) -> bool {
        self.parts() == other.parts()
    }
}

impl Eq for DebugText<'_> {}

impl Hash for DebugText<'_> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.parts().hash(state);
    }
}

/// The decoded string and the individual tokens of an implicitly concatenated literal.
#[derive(Clone, Copy)]
pub struct StringValue<'a> {
    parts: List<'a, AstNodeId<crate::kind::StringLiteral>>,
    text: u64,
}

impl<'a> StringValue<'a> {
    pub fn as_slice(self) -> List<'a, AstNodeId<crate::kind::StringLiteral>> {
        self.parts
    }
    pub(super) fn new(parts: List<'a, AstNodeId<crate::kind::StringLiteral>>, text: u64) -> Self {
        Self { parts, text }
    }

    #[inline]
    fn text_range(self) -> u64 {
        let [start, len] = super::split_words(self.text);
        if len == u32::from(u16::MAX) {
            self.parts.ast().extra_word::<true>(start as usize)
        } else {
            self.text
        }
    }
    #[inline]
    pub fn to_str(self) -> &'a str {
        self.parts.ast().string(self.text_range())
    }
    pub fn len(self) -> usize {
        super::split_words(self.text_range())[1] as usize
    }
    pub fn is_empty(self) -> bool {
        // The out-of-line marker is only used when the text is too long to fit inline.
        super::split_words(self.text)[1] == 0
    }
    pub fn chars(self) -> std::str::Chars<'a> {
        self.to_str().chars()
    }
    pub fn is_implicit_concatenated(self) -> bool {
        self.parts.len() > 1
    }
    pub fn first_literal_flags(self) -> crate::StringLiteralFlags {
        self.parts.at(0).flags()
    }
    pub fn is_unicode(self) -> bool {
        self.parts
            .first()
            .is_some_and(|part| part.flags().prefix().is_unicode())
    }
}

impl PartialEq for StringValue<'_> {
    fn eq(&self, other: &Self) -> bool {
        self.parts == other.parts
    }
}

impl<'a> Deref for StringValue<'a> {
    type Target = List<'a, AstNodeId<crate::kind::StringLiteral>>;
    fn deref(&self) -> &Self::Target {
        &self.parts
    }
}

impl<'a> IntoIterator for StringValue<'a> {
    type Item = crate::StringLiteral<'a>;
    type IntoIter = <List<'a, AstNodeId<crate::kind::StringLiteral>> as IntoIterator>::IntoIter;
    #[inline]
    fn into_iter(self) -> Self::IntoIter {
        self.parts.into_iter()
    }
}

impl<'a> crate::Arguments<'a> {
    /// Returns the index of this keyword in the written argument list.
    pub fn keyword_position(self, keyword: crate::Keyword<'a>) -> Option<usize> {
        self.items().position_of_node(keyword.syntax_node())
    }

    pub fn len(self) -> usize {
        self.items().len()
    }
    pub fn is_empty(self) -> bool {
        self.items().is_empty()
    }
}

impl Parameter<'_> {
    /// Returns whether the parameter has an annotation expression.
    pub fn has_annotation(self) -> bool {
        self.annotation().is_some()
    }

    /// Returns whether the parameter has a [default expression](Self::default).
    pub fn has_default(self) -> bool {
        self.default().is_some()
    }

    /// Returns whether the parameter precedes `/` and can only be passed by position.
    pub fn is_positional_only(self) -> bool {
        matches!(self.kind(), ParameterKind::PositionalOnly)
    }

    /// Returns whether the parameter can be passed either by position or by keyword.
    pub fn is_positional_or_keyword(self) -> bool {
        matches!(self.kind(), ParameterKind::PositionalOrKeyword)
    }

    /// Returns whether this is the `*args` parameter that collects extra positional arguments.
    pub fn is_vararg(self) -> bool {
        matches!(self.kind(), ParameterKind::Vararg)
    }

    /// Returns whether this parameter must be passed by keyword, like `x` in `def f(*, x): ...`.
    pub fn is_keyword_only(self) -> bool {
        matches!(self.kind(), ParameterKind::KeywordOnly)
    }

    /// Returns whether this is the `**kwargs` parameter that collects extra keyword arguments.
    pub fn is_kwarg(self) -> bool {
        matches!(self.kind(), ParameterKind::Kwarg)
    }

    /// Returns whether this is a variadic parameter, like both `*args` and `**kwargs` below.
    ///
    /// ```python
    /// def foo(*args, **kwargs): pass
    /// ```
    pub fn is_variadic(self) -> bool {
        self.kind().is_variadic()
    }

    /// Returns whether the parameter accepts a positional argument, excluding `*args`.
    pub fn is_positional(self) -> bool {
        self.is_positional_only() || self.is_positional_or_keyword()
    }

    /// Returns whether the parameter accepts a keyword argument, excluding `**kwargs`.
    pub fn is_keyword(self) -> bool {
        self.is_positional_or_keyword() || self.is_keyword_only()
    }

    /// Returns the range through the name or annotation, excluding the default value and its `=`.
    pub fn range_without_default(self, tokens: &Tokens) -> TextRange {
        let range = self.range();
        let mut end = self
            .annotation()
            .map_or_else(|| self.name().end(), |expr| expr.end());
        if end == range.end() {
            return range;
        }

        // The annotation range omits surrounding parentheses, so include the closing
        // `)` in `x: (int)`. For incomplete parameters, keep the `:` in `x:` but
        // exclude the `=` in `x=`.
        for token in tokens.after(end) {
            if token.start() >= range.end() || token.kind() == TokenKind::Equal {
                break;
            }
            if !token.kind().is_trivia() {
                end = token.end();
            }
        }
        TextRange::new(range.start(), end)
    }

    /// Return `true` if the parameter name uses the pre-PEP-570 convention
    /// (specified in PEP 484) to indicate to a type checker that it should be treated
    /// as positional-only.
    pub fn uses_pep_484_positional_only_convention(self) -> bool {
        let name = self.name();
        name.starts_with("__") && !name.ends_with("__")
    }
}

impl<'a> crate::Parameters<'a> {
    /// Iterates all parameters in source order, including repeated `*args` and `**kwargs`.
    ///
    /// For valid signatures, source order matches binding order.
    ///
    /// In `def f(**kwargs, x): ...`, the parser reports that `x` cannot follow
    /// `**kwargs` but keeps both parameters. This iterator yields `kwargs` then `x`,
    /// while [`Self::iter_in_binding_order`] yields `x` then `kwargs`.
    pub fn iter(self) -> super::list::Iter<'a, AstNodeId<crate::kind::Parameter>> {
        self.items().iter()
    }

    /// Iterates all default expressions in source order, including invalid defaults on variadics.
    pub fn iter_defaults(self) -> impl DoubleEndedIterator<Item = Expr<'a>> + Clone {
        self.iter().filter_map(Parameter::default)
    }

    /// Iterates all parameter annotations in source order.
    pub fn iter_annotations(self) -> impl DoubleEndedIterator<Item = Expr<'a>> + Clone {
        self.iter().filter_map(Parameter::annotation)
    }

    /// Returns whether any written parameter has a default expression.
    pub fn any_defaults(self) -> bool {
        self.iter().any(Parameter::has_default)
    }

    /// Returns whether any parameters are positional-only because they precede a `/`.
    ///
    /// For valid signatures, this checks only the first parameter. In the invalid
    /// signature `def f(**kwargs, x, /): ...`, the parser still marks `x` as
    /// positional-only. This method skips leading `**kwargs` parameters, so it can
    /// scan the whole list if every parameter starts with `**`.
    pub fn any_positional_only(self) -> bool {
        // The parser marks all positional parameters before the first `/` as positional-only.
        self.first_positional()
            .is_some_and(Parameter::is_positional_only)
    }

    /// Iterates parameters that accept either positional or keyword arguments.
    pub fn iter_positional_or_keyword(
        self,
    ) -> impl DoubleEndedIterator<Item = Parameter<'a>> + Clone {
        self.iter().filter(|p| p.is_positional_or_keyword())
    }

    /// Iterates parameters that accept only keyword arguments.
    pub fn iter_keyword_only(self) -> impl DoubleEndedIterator<Item = Parameter<'a>> + Clone {
        self.iter().filter(|p| p.is_keyword_only())
    }

    /// Returns the first `*args` parameter.
    ///
    /// In `def f(*a, *b): ...`, the parser reports an error and keeps both
    /// parameters. This method returns `*a`.
    pub fn first_vararg(self) -> Option<Parameter<'a>> {
        self.iter().find(|p| p.is_vararg())
    }

    /// Searches backward for the last `**kwargs` parameter, even if other parameters follow it.
    ///
    /// In `def f(**a, **b, x): ...`, the parser reports errors but keeps all
    /// three parameters. This method returns `**b`.
    pub fn last_kwarg(self) -> Option<Parameter<'a>> {
        self.iter().rfind(|p| p.is_kwarg())
    }

    /// Returns the first `*args` and last `**kwargs` in a single pass.
    ///
    /// Use [`Self::split_variadic`] to also visit the non-variadic parameters.
    pub fn variadics(self) -> (Option<Parameter<'a>>, Option<Parameter<'a>>) {
        self.split_variadic().into_variadics()
    }

    /// Returns the first positional-only or positional-or-keyword parameter, excluding `*args`.
    pub fn first_positional(self) -> Option<Parameter<'a>> {
        // Skip misplaced `**kwargs` parameters, as in `def f(**kwargs, x): ...`.
        // After a bare `*` or `*args`, all remaining non-variadic parameters are keyword-only.
        self.iter()
            .find(|p| !p.is_kwarg())
            .filter(|p| p.is_positional())
    }

    /// Iterates parameters that can receive positional arguments, excluding `*args`.
    pub fn iter_positionals(self) -> impl DoubleEndedIterator<Item = Parameter<'a>> + Clone {
        self.iter().filter(|p| p.is_positional())
    }

    /// Splits off up to `limit` leading positional parameters.
    ///
    /// Stops at the first variadic or keyword-only parameter. For example, splitting
    /// `def f(a, /, b, *args, c): ...` with a limit of three returns `a, b` and `*args, c`.
    pub fn split_first_positionals(
        self,
        limit: usize,
    ) -> (
        super::NodeList<'a, crate::kind::Parameter>,
        super::NodeList<'a, crate::kind::Parameter>,
    ) {
        let items = self.items();
        let count = items
            .iter()
            .take(limit)
            .take_while(|p| p.is_positional())
            .count();
        items.split_at(count)
    }

    /// Iterates parameters that can receive keyword arguments, excluding `**kwargs`.
    pub fn iter_keywords(self) -> impl DoubleEndedIterator<Item = Parameter<'a>> + Clone {
        self.iter().filter(|p| p.is_keyword())
    }

    /// Iterates all parameters except `*args` and `**kwargs`.
    ///
    /// In this example, the iterator yields `a`, `b`, and `c` in that order.
    ///
    /// ```python
    /// def bar(a, /, b=2, *args, c, **kwargs): pass
    /// ```
    pub fn iter_non_variadic(self) -> impl DoubleEndedIterator<Item = Parameter<'a>> {
        self.iter().filter(|p| !p.is_variadic())
    }

    /// Returns the first non-variadic parameter, which may be keyword-only.
    pub fn first_non_variadic(self) -> Option<Parameter<'a>> {
        self.iter_non_variadic().next()
    }

    /// Iterates non-variadic parameters in source order, saving the variadics for later.
    ///
    /// For `def f(x, *args, y, **kwargs): ...`, the iterator yields `x` and `y`.
    /// Call [`SplitVariadic::into_variadics`] to retrieve `args` and `kwargs`.
    pub fn split_variadic(self) -> SplitVariadic<'a> {
        SplitVariadic {
            remaining: self.iter(),
            vararg: None,
            kwarg: None,
        }
    }

    /// Returns the parameter that contains the given source range, if any.
    pub fn parameter_containing(self, range: TextRange) -> Option<Parameter<'a>> {
        // Parameters are in source order and never overlap. A range between
        // parameters can still end before the next parameter, so check its start too.
        let items = self.items();
        let item = if items.len() <= 8 {
            items.iter().find(|item| item.end() >= range.end())?
        } else {
            items.get(items.partition_point(|item| item.end() < range.end()))?
        };
        item.range().contains_range(range).then_some(item)
    }

    /// Returns the first parameter with this name in source order, including `*args` and `**kwargs`.
    ///
    /// Use the name without the stars. For example, `find("args")` finds `*args`.
    pub fn find(self, name: &str) -> Option<Parameter<'a>> {
        self.iter().find(|parameter| parameter.name() == name)
    }

    /// Returns the first parameter with this name, excluding `*args` and `**kwargs`.
    ///
    /// This includes positional-only parameters. In `def f(x, /, *args): ...`,
    /// `find_non_variadic("x")` finds `x` and `find_non_variadic("args")` returns `None`.
    pub fn find_non_variadic(self, name: &str) -> Option<Parameter<'a>> {
        self.iter_non_variadic()
            .find(|parameter| parameter.name() == name)
    }

    /// Returns the first parameter in [binding order](Self::iter_in_binding_order).
    pub fn first_in_binding_order(self) -> Option<Parameter<'a>> {
        let first = self.items().first()?;
        if first.is_positional() || first.is_vararg() {
            Some(first)
        } else {
            self.iter_in_binding_order().next()
        }
    }

    /// Iterates parameters in argument-binding order.
    ///
    /// This yields positional-only parameters, regular parameters, `*args`,
    /// keyword-only parameters, and `**kwargs`, in that order.
    ///
    /// If the signature repeats variadic parameters, this iterator yields only
    /// the first `*args` and the last `**kwargs`. For `def f(*a, *b, **c, **d): ...`,
    /// it yields `a` and `d`. Use [`Self::iter`] to visit all four parameters.
    pub fn iter_in_binding_order(
        self,
    ) -> impl DoubleEndedIterator<Item = Parameter<'a>> + ExactSizeIterator + FusedIterator {
        self.iter_in_binding_order_with_indices()
            .map(|(_, parameter)| parameter)
    }

    /// Iterates parameters in [binding order](Self::iter_in_binding_order) with their
    /// zero-based indices in source order.
    ///
    /// For `def f(**kwargs, x): ...`, this yields `(1, x)` and then `(0, kwargs)`.
    pub fn iter_in_binding_order_with_indices(
        self,
    ) -> impl DoubleEndedIterator<Item = (usize, Parameter<'a>)> + ExactSizeIterator + FusedIterator
    {
        // Valid signatures are already in binding order and need no allocation.
        if self.iter().is_sorted_by(|left, right| match left.kind() {
            ParameterKind::PositionalOnly => true,
            ParameterKind::PositionalOrKeyword => !right.is_positional_only(),
            ParameterKind::Vararg | ParameterKind::KeywordOnly => {
                right.is_keyword_only() || right.is_kwarg()
            }
            ParameterKind::Kwarg => false,
        }) {
            return itertools::Either::Left(self.iter().enumerate());
        }

        // Returning a chain of all five groups would make `Either` carry space for
        // the entire chain even when we only iterate the original slice.
        let mut recovered = Vec::with_capacity(self.len());
        recovered.extend(
            self.iter()
                .enumerate()
                .filter(|(_, p)| p.is_positional_only()),
        );
        recovered.extend(
            self.iter()
                .enumerate()
                .filter(|(_, p)| p.is_positional_or_keyword()),
        );
        recovered.extend(self.iter().enumerate().find(|(_, p)| p.is_vararg()));
        recovered.extend(self.iter().enumerate().filter(|(_, p)| p.is_keyword_only()));
        recovered.extend(self.iter().enumerate().rfind(|(_, p)| p.is_kwarg()));
        itertools::Either::Right(recovered.into_iter())
    }

    /// Returns the number of written parameters, including repeated variadic parameters.
    pub fn len(self) -> usize {
        self.items().len()
    }

    /// Returns whether the function or lambda has no parameters.
    pub fn is_empty(self) -> bool {
        self.items().is_empty()
    }
}

impl<'a> IntoIterator for crate::Parameters<'a> {
    type Item = Parameter<'a>;
    type IntoIter = super::list::Iter<'a, AstNodeId<crate::kind::Parameter>>;

    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}

/// The iterator returned by [`crate::Parameters::split_variadic`].
#[derive(Clone)]
pub struct SplitVariadic<'a> {
    remaining: super::list::Iter<'a, AstNodeId<crate::kind::Parameter>>,
    vararg: Option<Parameter<'a>>,
    kwarg: Option<Parameter<'a>>,
}

impl<'a> SplitVariadic<'a> {
    /// Returns the first `*args` and last `**kwargs`, even if iteration stopped early.
    pub fn into_variadics(mut self) -> (Option<Parameter<'a>>, Option<Parameter<'a>>) {
        // Finish scanning for variadic parameters if iteration stopped early.
        self.by_ref().for_each(drop);
        (self.vararg, self.kwarg)
    }
}

impl<'a> Iterator for SplitVariadic<'a> {
    type Item = Parameter<'a>;

    fn next(&mut self) -> Option<Self::Item> {
        for parameter in self.remaining.by_ref() {
            match parameter.kind() {
                ParameterKind::Vararg => {
                    self.vararg.get_or_insert(parameter);
                }
                ParameterKind::Kwarg => self.kwarg = Some(parameter),
                ParameterKind::PositionalOnly
                | ParameterKind::PositionalOrKeyword
                | ParameterKind::KeywordOnly => return Some(parameter),
            }
        }
        None
    }
}

impl FusedIterator for SplitVariadic<'_> {}

impl<'a> crate::TypeParams<'a> {
    #[inline]
    pub fn iter(self) -> super::list::Iter<'a, AstNodeId<crate::kind::TypeParam>> {
        self.type_params().iter()
    }
}

impl<'a> super::PatternKind<'a> {
    /// The name bound by this pattern itself, excluding nested patterns.
    pub fn capture_name(self) -> Option<Identifier<'a>> {
        match self {
            super::PatternKind::MatchAs(node) => node.name(),
            super::PatternKind::MatchStar(node) => node.name(),
            super::PatternKind::MatchMapping(node) => node.find_rest(),
            _ => None,
        }
    }
}

impl crate::Pattern<'_> {
    pub fn is_irrefutable(self) -> bool {
        match self.classify() {
            super::PatternKind::MatchAs(node) => node
                .pattern()
                .is_none_or(super::super::generated::Pattern::is_irrefutable),
            super::PatternKind::MatchOr(node) => node
                .patterns()
                .iter()
                .any(super::super::generated::Pattern::is_irrefutable),
            _ => false,
        }
    }

    pub fn irrefutable_pattern(self) -> Option<crate::IrrefutablePattern> {
        match self.classify() {
            super::PatternKind::MatchAs(node) => {
                if let Some(pattern) = node.pattern() {
                    return pattern.irrefutable_pattern();
                }
                let kind = node
                    .name()
                    .map_or(crate::IrrefutablePatternKind::Wildcard, |name| {
                        crate::IrrefutablePatternKind::Name(name.id().clone())
                    });
                Some(crate::IrrefutablePattern {
                    kind,
                    range: node.range(),
                    node_index: node.node_index(),
                })
            }
            super::PatternKind::MatchOr(node) => node
                .patterns()
                .iter()
                .find_map(super::super::generated::Pattern::irrefutable_pattern),
            _ => None,
        }
    }
}

impl<'a> crate::PatternMatchMapping<'a> {
    /// Iterates over key-pattern pairs in source order, skipping `**name` captures.
    pub fn key_pattern_pairs(self) -> impl DoubleEndedIterator<Item = (Expr<'a>, Pattern<'a>)> {
        self.items().into_iter().filter_map(|item| match item {
            crate::MappingPatternItem::KeyPatternPair { key, pattern } => Some((key, pattern)),
            crate::MappingPatternItem::Rest(_) => None,
        })
    }

    /// Returns the `**name` capture if it is the final item.
    pub fn rest(self) -> Option<Identifier<'a>> {
        match self.items().into_iter().next_back()? {
            crate::MappingPatternItem::Rest(name) => Some(name),
            crate::MappingPatternItem::KeyPatternPair { .. } => None,
        }
    }

    /// Searches backward for the last `**name` capture, even if other items follow it.
    pub fn find_rest(self) -> Option<Identifier<'a>> {
        // The reverse iterator skips the key of each pair without reading its kind.
        self.items().into_iter().rev().find_map(|item| match item {
            crate::MappingPatternItem::Rest(name) => Some(name),
            crate::MappingPatternItem::KeyPatternPair { .. } => None,
        })
    }
}

impl<'a> crate::PatternOrKeyword<Pattern<'a>, crate::PatternKeyword<'a>> {
    pub fn pattern(self) -> Pattern<'a> {
        match self {
            Self::Pattern(pattern) => pattern,
            Self::Keyword(keyword) => keyword.pattern(),
        }
    }
}

impl<'a> crate::PatternArguments<'a> {
    /// Iterates over positional patterns, including any that follow a keyword during error recovery.
    pub fn iter_positionals(self) -> impl DoubleEndedIterator<Item = Pattern<'a>> {
        super::FilteredNodes::<crate::kind::Pattern>::new(self.items()).iter()
    }
}

impl<'a> crate::Arguments<'a> {
    #[inline]
    pub fn find_keyword(self, name: &str) -> Option<crate::Keyword<'a>> {
        self.keywords()
            .iter()
            .find(|kw| kw.arg().is_some_and(|arg| arg == name))
    }

    /// Look up the first explicit keyword for each requested name.
    pub fn find_keywords<const N: usize>(
        self,
        names: [&str; N],
    ) -> [Option<crate::Keyword<'a>>; N] {
        let mut values = [None; N];
        if N == 0 {
            return values;
        }
        let mut remaining = N;
        for keyword in self.keywords() {
            let Some(name) = keyword.arg() else {
                continue;
            };
            let name = name.as_str();
            for (requested, slot) in names.iter().zip(&mut values) {
                if slot.is_none() && *requested == name {
                    *slot = Some(keyword);
                    remaining -= 1;
                    if remaining == 0 {
                        return values;
                    }
                }
            }
        }
        values
    }

    pub fn find_positional(self, position: usize) -> Option<Expr<'a>> {
        self.args()
            .iter()
            .take_while(|arg| !arg.is_starred_expr())
            .nth(position)
    }

    pub fn find_argument_value(self, name: &str, position: usize) -> Option<Expr<'a>> {
        self.find_argument(name, position).map(ArgOrKeyword::value)
    }
}

macro_rules! literal_value {
    ($name:ident, $element:ty) => {
        #[derive(Clone, Copy, PartialEq)]
        pub struct $name<'a>(List<'a, $element>);

        impl<'a> $name<'a> {
            pub(super) fn new(parts: List<'a, $element>) -> Self {
                Self(parts)
            }
            pub fn as_slice(self) -> List<'a, $element> {
                self.0
            }
            pub fn is_implicit_concatenated(self) -> bool {
                self.0.len() > 1
            }
        }

        impl<'a> Deref for $name<'a> {
            type Target = List<'a, $element>;
            fn deref(&self) -> &Self::Target {
                &self.0
            }
        }

        impl<'a> IntoIterator for $name<'a> {
            type Item = <List<'a, $element> as IntoIterator>::Item;
            type IntoIter = <List<'a, $element> as IntoIterator>::IntoIter;
            #[inline]
            fn into_iter(self) -> Self::IntoIter {
                self.0.into_iter()
            }
        }
    };
}

literal_value!(BytesValue, AstNodeId<crate::kind::BytesLiteral>);
literal_value!(FStringValue, crate::FStringPart);
literal_value!(TStringValue, AstNodeId<crate::kind::TString>);

impl BytesValue<'_> {
    pub fn is_empty(self) -> bool {
        self.iter()
            .all(|part| part.byte_range().indices().is_empty())
    }
    pub fn len(self) -> usize {
        self.iter()
            .map(|part| part.byte_range().indices().len())
            .sum()
    }
}

impl<'a> From<BytesValue<'a>> for std::borrow::Cow<'a, [u8]> {
    fn from(value: BytesValue<'a>) -> Self {
        let mut parts = value.iter();
        let Some(first) = parts.next() else {
            return Self::Borrowed(&[]);
        };
        if parts.len() == 0 {
            return Self::Borrowed(first.value());
        }

        // Parsed parts are consecutive in the byte buffer. A builder can reuse parts
        // from anywhere in that buffer or put them in a different order.
        let mut range = first.byte_range().indices();
        for part in parts {
            let next = part.byte_range().indices();
            if range.end != next.start {
                let mut joined = Vec::with_capacity(value.len());
                for part in value {
                    joined.extend_from_slice(part.value());
                }
                return Self::Owned(joined);
            }
            range.end = next.end;
        }
        Self::Borrowed(&value.0.ast().bytes[range])
    }
}

impl<'a> FStringValue<'a> {
    pub fn f_strings(self) -> impl Iterator<Item = crate::FString<'a>> {
        self.iter().filter_map(|part| match part {
            super::FStringPartView::FString(part) => Some(part),
            super::FStringPartView::Literal(_) => None,
        })
    }
    pub fn literals(self) -> impl Iterator<Item = crate::StringLiteral<'a>> {
        self.iter().filter_map(|part| match part {
            super::FStringPartView::Literal(part) => Some(part),
            super::FStringPartView::FString(_) => None,
        })
    }
    pub fn elements(self) -> impl Iterator<Item = crate::InterpolatedStringElement<'a>> {
        self.f_strings().flat_map(crate::FString::elements)
    }
}
impl<'a> TStringValue<'a> {
    pub fn elements(self) -> impl Iterator<Item = crate::InterpolatedStringElement<'a>> {
        self.iter().flat_map(crate::TString::elements)
    }
}

impl crate::Pattern<'_> {
    pub fn is_wildcard(self) -> bool {
        match self.classify() {
            super::PatternKind::MatchAs(node) => node
                .pattern()
                .is_none_or(super::super::generated::Pattern::is_wildcard),
            super::PatternKind::MatchOr(node) => node
                .patterns()
                .iter()
                .all(super::super::generated::Pattern::is_wildcard),
            _ => false,
        }
    }
}

impl crate::StmtImportFrom<'_> {
    /// Returns `true` if this import statement is a `__future__` import for the given Python version.
    ///
    /// In Python < 3.13, relative imports from `.__future__` are treated as future imports.
    /// In Python >= 3.13, only absolute imports (`level == 0`) from `__future__` are treated as
    /// future imports.
    pub fn is_future_import(self, target_version: crate::PythonVersion) -> bool {
        self.module().map(Identifier::as_str) == Some("__future__")
            && (self.level() == 0 || target_version < crate::PythonVersion::PY313)
    }
}

impl<'a> crate::StmtClassDef<'a> {
    pub fn bases(self) -> super::FilteredNodes<'a, crate::kind::Expr> {
        self.arguments()
            .map_or_else(Default::default, crate::Arguments::args)
    }
    pub fn keywords(self) -> super::FilteredNodes<'a, crate::kind::Keyword> {
        self.arguments()
            .map_or_else(Default::default, crate::Arguments::keywords)
    }
}
impl<'a> crate::ExprStringLiteral<'a> {
    pub fn as_single_part_string(self) -> Option<crate::StringLiteral<'a>> {
        self.value().as_array().map(|[part]| part)
    }
}

impl<'a> crate::ExprBytesLiteral<'a> {
    pub fn as_single_part_bytestring(self) -> Option<crate::BytesLiteral<'a>> {
        self.value().as_array().map(|[part]| part)
    }
}
impl<'a> crate::ExprTString<'a> {
    pub fn as_single_part_tstring(self) -> Option<crate::TString<'a>> {
        self.value().as_array().map(|[part]| part)
    }
}
impl<'a> crate::ExprFString<'a> {
    pub fn as_single_part_fstring(self) -> Option<crate::FString<'a>> {
        match self.value().as_array()? {
            [super::FStringPartView::FString(part)] => Some(part),
            [super::FStringPartView::Literal(_)] => None,
        }
    }
}

impl<'a> crate::ExprTuple<'a> {
    #[inline]
    pub fn iter(self) -> super::list::Iter<'a, AstNodeId<crate::kind::Expr>> {
        self.elts().iter()
    }
}
impl crate::Keyword<'_> {
    /// Return whether this keyword is a mapping unpacking (`**expression`).
    pub fn is_variadic(self) -> bool {
        self.syntax_node().row.keyword_arg() == 0
    }
}

#[derive(Clone, Copy, PartialEq)]
pub enum ArgOrKeyword<'a> {
    Arg(Expr<'a>),
    Keyword(crate::Keyword<'a>),
}
impl std::fmt::Debug for ArgOrKeyword<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Arg(expr) => f.debug_tuple("Positional").field(expr).finish(),
            Self::Keyword(kw) => f.debug_tuple("Keyword").field(kw).finish(),
        }
    }
}

impl<'a> ArgOrKeyword<'a> {
    pub fn value(self) -> Expr<'a> {
        match self {
            Self::Arg(expr) => expr,
            Self::Keyword(keyword) => keyword.value(),
        }
    }
    pub fn is_variadic(self) -> bool {
        match self {
            Self::Arg(expr) => expr.is_starred_expr(),
            Self::Keyword(keyword) => keyword.is_variadic(),
        }
    }
    pub fn as_variadic(self) -> Option<crate::Keyword<'a>> {
        self.as_keyword().filter(|keyword| keyword.is_variadic())
    }
    pub fn as_keyword(self) -> Option<crate::Keyword<'a>> {
        match self {
            Self::Arg(_) => None,
            Self::Keyword(keyword) => Some(keyword),
        }
    }
}
impl Ranged for ArgOrKeyword<'_> {
    fn range(&self) -> TextRange {
        match self {
            Self::Arg(expr) => expr.range(),
            Self::Keyword(keyword) => keyword.range(),
        }
    }
}
impl<'a> crate::Arguments<'a> {
    /// Visits positional arguments (including starred arguments) before keywords.
    pub fn for_each_in_evaluation_order(self, mut visit: impl FnMut(ArgOrKeyword<'a>)) {
        let mut items = self.iter_source_order();
        // In f(a, key=b, *c), only the suffix after key=b can contain positional
        // arguments that must move ahead of it.
        let first_keyword = loop {
            match items.next() {
                Some(arg @ ArgOrKeyword::Arg(_)) => visit(arg),
                Some(keyword @ ArgOrKeyword::Keyword(_)) => break keyword,
                None => return,
            }
        };
        for arg in items
            .clone()
            .filter(|item| matches!(item, ArgOrKeyword::Arg(_)))
        {
            visit(arg);
        }
        visit(first_keyword);
        for keyword in items.filter(|item| matches!(item, ArgOrKeyword::Keyword(_))) {
            visit(keyword);
        }
    }

    #[inline]
    pub fn iter_source_order(self) -> ArgumentsSourceOrder<'a> {
        self.items().iter()
    }

    /// Return the `N` positional arguments if the call has exactly that shape.
    /// A starred argument counts as positional.
    pub fn as_positional_array<const N: usize>(self) -> Option<[Expr<'a>; N]> {
        let items = self.items();
        if items.len() != N {
            return None;
        }
        itertools::Itertools::collect_array(items.iter().map_while(|item| match item {
            ArgOrKeyword::Arg(arg) => Some(arg),
            ArgOrKeyword::Keyword(_) => None,
        }))
    }

    /// Return the argument if the call contains exactly one positional argument and no keywords.
    pub fn as_single_positional(self) -> Option<Expr<'a>> {
        let [ArgOrKeyword::Arg(arg)] = self.items().as_array()? else {
            return None;
        };
        Some(arg)
    }

    pub fn args(self) -> super::FilteredNodes<'a, crate::kind::Expr> {
        super::FilteredNodes::new(self.items())
    }

    pub fn keywords(self) -> super::FilteredNodes<'a, crate::kind::Keyword> {
        super::FilteredNodes::new(self.items())
    }
    /// Look up the first `N` parameters by position or keyword. An explicit
    /// keyword takes precedence over a positional value, just like `find_argument`.
    pub fn find_argument_values<const N: usize>(self, names: [&str; N]) -> [Option<Expr<'a>>; N] {
        let mut values = [None; N];
        let mut from_keyword = [false; N];
        let mut position = 0;
        for item in self.iter_source_order() {
            match item {
                ArgOrKeyword::Arg(arg) if position < N => {
                    if arg.is_starred_expr() {
                        position = N;
                    } else {
                        if !from_keyword[position] {
                            values[position] = Some(arg);
                        }
                        position += 1;
                    }
                }
                ArgOrKeyword::Keyword(keyword) if let Some(name) = keyword.arg() => {
                    for (index, &requested) in names.iter().enumerate() {
                        if !from_keyword[index] && name.as_str() == requested {
                            values[index] = Some(keyword.value());
                            from_keyword[index] = true;
                        }
                    }
                }
                _ => {}
            }
        }
        values
    }

    pub fn find_argument(self, name: &str, position: usize) -> Option<ArgOrKeyword<'a>> {
        let mut position = Some(position);
        let mut positional = None;
        for item in self.iter_source_order() {
            match item {
                ArgOrKeyword::Keyword(keyword) if keyword.arg().is_some_and(|arg| arg == name) => {
                    // An explicit keyword takes precedence over a positional argument.
                    return Some(ArgOrKeyword::Keyword(keyword));
                }
                ArgOrKeyword::Arg(arg) if let Some(index) = position => {
                    if arg.is_starred_expr() {
                        position = None;
                    } else if index == 0 {
                        positional = Some(arg);
                        position = None;
                    } else {
                        position = Some(index - 1);
                    }
                }
                _ => {}
            }
        }
        positional.map(ArgOrKeyword::Arg)
    }
}

impl<'a> IntoIterator for crate::ExprTuple<'a> {
    type Item = Expr<'a>;
    type IntoIter = super::list::Iter<'a, AstNodeId<crate::kind::Expr>>;
    #[inline]
    fn into_iter(self) -> Self::IntoIter {
        self.elts().iter()
    }
}
impl<'a> IntoIterator for crate::TypeParams<'a> {
    type Item = crate::TypeParam<'a>;
    type IntoIter = super::list::Iter<'a, AstNodeId<crate::kind::TypeParam>>;
    #[inline]
    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}

impl crate::StringLiteral<'_> {
    pub fn content_range(self) -> TextRange {
        self.range()
            .add_start(self.flags().opener_len())
            .sub_end(self.flags().closer_len())
    }
}

impl fmt::Debug for StringValue<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let inner = fmt::from_fn(|f| match self.parts.as_array() {
            Some([part]) => f.debug_tuple("Single").field(&part).finish(),
            None => f
                .debug_tuple("Concatenated")
                .field(&fmt::from_fn(|f| {
                    f.debug_struct("ConcatenatedStringLiteral")
                        .field("strings", &self.parts)
                        .field("value", &self.to_str())
                        .finish()
                }))
                .finish(),
        });
        f.debug_struct("StringLiteralValue")
            .field("inner", &inner)
            .finish()
    }
}

impl fmt::Debug for FStringValue<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let inner = fmt::from_fn(|f| match self.0.as_array() {
            Some([super::FStringPartView::FString(part)]) => {
                f.debug_tuple("Single").field(&part).finish()
            }
            _ => f.debug_tuple("Concatenated").field(&self.0).finish(),
        });
        f.debug_struct("FStringValue")
            .field("inner", &inner)
            .finish()
    }
}

impl fmt::Debug for TStringValue<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let inner = fmt::from_fn(|f| match self.0.as_array() {
            Some([part]) => f.debug_tuple("Single").field(&part).finish(),
            _ => f.debug_tuple("Concatenated").field(&self.0).finish(),
        });
        f.debug_struct("TStringValue")
            .field("inner", &inner)
            .finish()
    }
}

impl fmt::Debug for BytesValue<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let inner = fmt::from_fn(|f| match self.0.as_array() {
            Some([part]) => f.debug_tuple("Single").field(&part).finish(),
            _ => f.debug_tuple("Concatenated").field(&self.0).finish(),
        });
        f.debug_struct("BytesLiteralValue")
            .field("inner", &inner)
            .finish()
    }
}

/// Call arguments in their order in the source.
pub type ArgumentsSourceOrder<'a> = super::ListIter<'a, super::ArgumentId>;

impl crate::ExprName<'_> {
    pub fn is_invalid(self) -> bool {
        self.ctx() == crate::ExprContext::Invalid
    }
}

impl<'a> crate::StringLiteral<'a> {
    pub fn as_str(self) -> &'a str {
        self.value()
    }
}

impl fmt::Display for StringValue<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.to_str())
    }
}

impl crate::DictItem<'_> {
    /// Whether this item unpacks a mapping (`**mapping`).
    pub fn is_unpacking(self) -> bool {
        self.syntax_node().row.dict_item_key() == 0
    }
}

impl<'a> IntoIterator for crate::ExprDict<'a> {
    type Item = crate::DictItem<'a>;
    type IntoIter = super::list::Iter<'a, crate::AstNodeId<crate::kind::DictItem>>;
    #[inline]
    fn into_iter(self) -> Self::IntoIter {
        self.items().iter()
    }
}

impl<'a> crate::ExprDict<'a> {
    #[inline]
    pub fn iter_keys(
        self,
    ) -> impl DoubleEndedIterator<Item = Option<Expr<'a>>> + ExactSizeIterator {
        self.items().iter().map(crate::DictItem::key)
    }

    #[inline]
    pub fn iter_values(self) -> impl DoubleEndedIterator<Item = Expr<'a>> + ExactSizeIterator {
        self.items().iter().map(crate::DictItem::value)
    }
}

impl crate::SyntaxNode<'_> {
    /// The last child of the last branch of a compound statement or clause.
    pub fn last_child_in_body(self) -> Option<Self> {
        match self.classify() {
            super::AnyNode::StmtFunctionDef(node) => node.body().last().map(AstNode::syntax_node),
            super::AnyNode::StmtClassDef(node) => node.body().last().map(AstNode::syntax_node),
            super::AnyNode::StmtWith(node) => node.body().last().map(AstNode::syntax_node),
            super::AnyNode::MatchCase(node) => node.body().last().map(AstNode::syntax_node),
            super::AnyNode::ExceptHandler(node) => node.body().last().map(AstNode::syntax_node),
            super::AnyNode::ElifElseClause(node) => node.body().last().map(AstNode::syntax_node),
            super::AnyNode::StmtIf(node) => node
                .elif_else_clauses()
                .last()
                .map_or_else(|| node.body(), crate::ElifElseClause::body)
                .last()
                .map(AstNode::syntax_node),
            super::AnyNode::StmtFor(node) => node
                .orelse()
                .last()
                .or_else(|| node.body().last())
                .map(AstNode::syntax_node),
            super::AnyNode::StmtWhile(node) => node
                .orelse()
                .last()
                .or_else(|| node.body().last())
                .map(AstNode::syntax_node),
            super::AnyNode::StmtMatch(node) => node.cases().last().map(AstNode::syntax_node),
            super::AnyNode::StmtTry(node) => node
                .finalbody()
                .last()
                .map(AstNode::syntax_node)
                .or_else(|| node.orelse().last().map(AstNode::syntax_node))
                .or_else(|| node.handlers().last().map(AstNode::syntax_node))
                .or_else(|| node.body().last().map(AstNode::syntax_node)),
            _ => None,
        }
    }
}

impl<'a, N: AstNode<'a>> From<&N> for crate::SyntaxNode<'a> {
    fn from(value: &N) -> Self {
        value.syntax_node()
    }
}

impl crate::Expr<'_> {
    pub fn precedence(self) -> crate::OperatorPrecedence {
        self.into()
    }
}

impl crate::SyntaxNode<'_> {
    pub fn is_alternative_branch_with_node(self) -> bool {
        matches!(
            self.node_kind(),
            NodeKind::ExceptHandler | NodeKind::ElifElseClause
        )
    }

    pub fn is_first_statement_in_body(self, body: Self) -> bool {
        match body.classify() {
            super::AnyNode::StmtFor(node) => {
                node.body().starts_with_node(self) || node.orelse().starts_with_node(self)
            }
            super::AnyNode::StmtWhile(node) => {
                node.body().starts_with_node(self) || node.orelse().starts_with_node(self)
            }
            super::AnyNode::StmtTry(node) => {
                node.body().starts_with_node(self)
                    || node.orelse().starts_with_node(self)
                    || node.finalbody().starts_with_node(self)
            }
            super::AnyNode::StmtIf(node) => node.body().starts_with_node(self),
            super::AnyNode::ElifElseClause(node) => node.body().starts_with_node(self),
            super::AnyNode::StmtWith(node) => node.body().starts_with_node(self),
            super::AnyNode::ExceptHandler(node) => node.body().starts_with_node(self),
            super::AnyNode::MatchCase(node) => node.body().starts_with_node(self),
            super::AnyNode::StmtFunctionDef(node) => node.body().starts_with_node(self),
            super::AnyNode::StmtClassDef(node) => node.body().starts_with_node(self),
            super::AnyNode::StmtMatch(node) => node.cases().starts_with_node(self),
            _ => false,
        }
    }

    /// Returns `true` if this node is first in an alternate body (for example, the `else` of a loop).
    pub fn is_first_statement_in_alternate_body(self, body: Self) -> bool {
        match body.classify() {
            super::AnyNode::StmtFor(node) => node.orelse().starts_with_node(self),
            super::AnyNode::StmtWhile(node) => node.orelse().starts_with_node(self),
            super::AnyNode::StmtTry(node) => {
                node.handlers().starts_with_node(self)
                    || node.orelse().starts_with_node(self)
                    || node.finalbody().starts_with_node(self)
            }
            super::AnyNode::StmtIf(node) => node.elif_else_clauses().starts_with_node(self),
            _ => false,
        }
    }
}

impl<'a> List<'a, AstNodeId<crate::kind::InterpolatedStringElement>> {
    pub fn literals(
        self,
    ) -> impl DoubleEndedIterator<Item = crate::InterpolatedStringLiteralElement<'a>> {
        self.iter()
            .filter_map(super::super::generated::InterpolatedStringElement::as_literal)
    }

    pub fn interpolations(self) -> impl DoubleEndedIterator<Item = crate::InterpolatedElement<'a>> {
        self.iter()
            .filter_map(super::super::generated::InterpolatedStringElement::as_interpolation)
    }
}

impl crate::BytesLiteral<'_> {
    pub fn content_range(self) -> TextRange {
        self.range()
            .add_start(self.flags().opener_len())
            .sub_end(self.flags().closer_len())
    }
}

impl PartialEq<str> for StringValue<'_> {
    fn eq(&self, rhs: &str) -> bool {
        self.to_str() == rhs
    }
}
impl PartialEq<&str> for StringValue<'_> {
    fn eq(&self, rhs: &&str) -> bool {
        self.to_str() == *rhs
    }
}

impl super::FStringPartView<'_> {
    pub fn quote_style(self) -> crate::str::Quote {
        match self {
            Self::Literal(node) => node.flags().quote_style(),
            Self::FString(node) => node.flags().quote_style(),
        }
    }
}

impl Ranged for super::FStringPartView<'_> {
    fn range(&self) -> TextRange {
        match self {
            Self::Literal(node) => node.range(),
            Self::FString(node) => node.range(),
        }
    }
}

impl crate::TString<'_> {
    pub fn quote_style(self) -> crate::str::Quote {
        self.flags().quote_style()
    }
}

impl TStringValue<'_> {
    pub fn is_empty_iterable(self) -> bool {
        self.iter().all(|node| node.elements().is_empty())
    }
}

impl Deref for crate::StringLiteral<'_> {
    type Target = str;
    fn deref(&self) -> &str {
        self.value()
    }
}

impl Deref for crate::InterpolatedStringLiteralElement<'_> {
    type Target = str;
    fn deref(&self) -> &str {
        self.value()
    }
}

impl crate::Arguments<'_> {
    pub fn l_paren_range(self) -> TextRange {
        TextRange::at(self.start(), 1.into())
    }
    pub fn r_paren_range(self) -> TextRange {
        TextRange::at(self.end() - ruff_text_size::TextSize::new(1), 1.into())
    }
}
