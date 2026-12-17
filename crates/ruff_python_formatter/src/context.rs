use std::fmt::{Debug, Formatter};
use std::ops::{Deref, DerefMut};

use ruff_formatter::{Buffer, FormatContext, GroupId, IndentWidth, SourceCode};
use ruff_python_ast::str::{Quote, TripleQuotes};
use ruff_python_ast::token::Tokens;
use ruff_python_ast::{AnyStringFlags, ExprRef, StringFlags};
use ruff_python_trivia::TriviaRanges;
use ruff_text_size::Ranged;

use crate::PyFormatOptions;
use crate::comments::Comments;
use crate::other::interpolated_string::InterpolatedStringContext;

pub struct PyFormatContext<'a> {
    options: PyFormatOptions,
    contents: &'a str,
    comments: Comments<'a>,
    trivia: &'a TriviaRanges,
    tokens: &'a Tokens,
    node_level: NodeLevel,
    indent_level: IndentLevel,
    /// Set to a non-None value when the formatter is running on a code
    /// snippet within a docstring. The value should be the quote character of the
    /// docstring containing the code snippet.
    ///
    /// Various parts of the formatter may inspect this state to change how it
    /// works. For example, multi-line strings will always be written with a
    /// quote style that is inverted from the one here in order to ensure that
    /// the formatted Python code will be valid.
    docstring: Option<Quote>,
    /// The state of the formatter with respect to f-strings and t-strings.
    interpolated_string_state: InterpolatedStringState,
}

impl<'a> PyFormatContext<'a> {
    pub(crate) fn new(
        options: PyFormatOptions,
        contents: &'a str,
        comments: Comments<'a>,
        trivia: &'a TriviaRanges,
        tokens: &'a Tokens,
    ) -> Self {
        Self {
            options,
            contents,
            comments,
            trivia,
            tokens,
            node_level: NodeLevel::TopLevel(TopLevelStatementPosition::Other),
            indent_level: IndentLevel::new(0),
            docstring: None,
            interpolated_string_state: InterpolatedStringState::Outside,
        }
    }

    pub(crate) fn source(&self) -> &'a str {
        self.contents
    }

    pub(crate) fn set_node_level(&mut self, level: NodeLevel) {
        self.node_level = level;
    }

    pub(crate) fn node_level(&self) -> NodeLevel {
        self.node_level
    }

    pub(crate) fn set_indent_level(&mut self, level: IndentLevel) {
        self.indent_level = level;
    }

    pub(crate) fn indent_level(&self) -> IndentLevel {
        self.indent_level
    }

    pub(crate) fn comments(&self) -> &Comments<'a> {
        &self.comments
    }

    pub(crate) fn trivia(&self) -> &'a TriviaRanges {
        self.trivia
    }

    pub(crate) fn tokens(&self) -> &'a Tokens {
        self.tokens
    }

    pub(crate) fn is_expression_parenthesized(&self, expression: ExprRef) -> bool {
        self.trivia.parenthesized().contains(expression.range())
    }

    /// Returns a non-None value only if the formatter is running on a code
    /// snippet within a docstring.
    ///
    /// The quote character returned corresponds to the quoting used for the
    /// docstring containing the code snippet currently being formatted.
    pub(crate) fn docstring(&self) -> Option<Quote> {
        self.docstring
    }

    /// Return a new context suitable for formatting code snippets within a
    /// docstring.
    ///
    /// The quote character given should correspond to the quote character used
    /// for the docstring containing the code snippets.
    pub(crate) fn in_docstring(self, quote: Quote) -> PyFormatContext<'a> {
        PyFormatContext {
            docstring: Some(quote),
            ..self
        }
    }

    pub(crate) fn interpolated_string_state(&self) -> InterpolatedStringState {
        self.interpolated_string_state
    }

    fn set_interpolated_string_state(
        &mut self,
        interpolated_string_state: InterpolatedStringState,
    ) {
        self.interpolated_string_state = interpolated_string_state;
    }

    /// Returns `true` if preview mode is enabled.
    pub(crate) const fn is_preview(&self) -> bool {
        self.options.preview().is_enabled()
    }
}

impl FormatContext for PyFormatContext<'_> {
    type Options = PyFormatOptions;

    fn options(&self) -> &Self::Options {
        &self.options
    }

    fn source_code(&self) -> SourceCode<'_> {
        SourceCode::new(self.contents)
    }
}

impl Debug for PyFormatContext<'_> {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PyFormatContext")
            .field("options", &self.options)
            .field("comments", &self.comments.debug(self.source_code()))
            .field("node_level", &self.node_level)
            .field("source", &self.contents)
            .finish()
    }
}

/// Tracks the strictest quote flags of enclosing interpolated strings for single (`'` / `'''`)
/// and double (`"` / `"""`) quote styles.
///
/// Before PEP 701 (Python < 3.12), an f-string cannot contain its own closing quote delimiter
/// inside any interpolation expression. Because a non-triple quote (`'` or `"`) is a substring of
/// the corresponding triple quote (`'''` or `"""`), storing the strictest enclosing flags for each
/// quote character retains all constraints across arbitrary nesting depths.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct EnclosingQuotes {
    single: Option<AnyStringFlags>,
    double: Option<AnyStringFlags>,
}

impl EnclosingQuotes {
    pub(crate) fn enter(mut self, flags: AnyStringFlags) -> Self {
        let slot = match flags.quote_style() {
            Quote::Single => &mut self.single,
            Quote::Double => &mut self.double,
        };

        // Non-triple quotes (`'` / `"`) are strictly more restrictive than triple quotes
        // (`'''` / `"""`) before PEP 701, so only update the slot if it is empty or currently
        // triple-quoted.
        if slot.is_none_or(StringFlags::is_triple_quoted) {
            *slot = Some(flags);
        }

        self
    }

    /// Returns `true` if a string using `quote` and `triple_quotes` can validly appear inside all
    /// enclosing interpolated strings before PEP 701 (Python < 3.12).
    pub(crate) fn allows(self, quote: Quote, triple_quotes: TripleQuotes) -> bool {
        let enclosing = match quote {
            Quote::Single => self.single,
            Quote::Double => self.double,
        };

        match enclosing {
            None => true,
            Some(flags) => flags.is_triple_quoted() && triple_quotes.is_no(),
        }
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub(crate) enum InterpolatedStringState {
    /// The formatter is inside the elements of one or more f-strings or t-strings, including
    /// literal text and interpolations. In `f"foo {x}"`, this state is active
    /// while formatting both `foo ` and `{x}`.
    Inside {
        /// The context of the immediate enclosing f-string or t-string.
        current: InterpolatedStringContext,
        /// The strictest enclosing quote flags across all enclosing f/t-strings (including `current`).
        enclosing_quotes: EnclosingQuotes,
        /// `true` if the formatter is inside more than one nested interpolated string, e.g.
        /// `nested` in `f"{f'''{'nested'} inner'''} outer"`.
        nested: bool,
    },
    /// The formatter is outside an f-string or t-string.
    #[default]
    Outside,
}

impl InterpolatedStringState {
    /// Entering another interpolated string updates the immediate context and records its quote
    /// flags in [`EnclosingQuotes`].
    pub(crate) fn enter_string(self, context: InterpolatedStringContext) -> Self {
        let enclosing_quotes = match self {
            Self::Outside => EnclosingQuotes::default(),
            Self::Inside {
                enclosing_quotes, ..
            } => enclosing_quotes,
        };

        Self::Inside {
            current: context,
            enclosing_quotes: enclosing_quotes.enter(context.flags()),
            nested: matches!(self, Self::Inside { .. }),
        }
    }

    /// Updates the immediate [`InterpolatedStringContext`] (e.g. its layout) without entering
    /// another nested interpolated string.
    pub(crate) fn with_context(self, context: InterpolatedStringContext) -> Self {
        match self {
            Self::Outside => self.enter_string(context),
            Self::Inside {
                enclosing_quotes,
                nested,
                ..
            } => Self::Inside {
                current: context,
                enclosing_quotes,
                nested,
            },
        }
    }

    /// Returns `true` if the formatter is inside more than one nested interpolated string.
    pub(crate) fn is_nested(self) -> bool {
        matches!(self, Self::Inside { nested: true, .. })
    }

    pub(crate) fn can_contain_line_breaks(self) -> Option<bool> {
        match self {
            Self::Inside { current, .. } => Some(current.is_multiline()),
            Self::Outside => None,
        }
    }
}

/// The position of a top-level statement in the module.
#[derive(Copy, Clone, Debug, Eq, PartialEq, Default)]
pub(crate) enum TopLevelStatementPosition {
    /// This is the last top-level statement in the module.
    Last,
    /// Any other top-level statement.
    #[default]
    Other,
}

/// What's the enclosing level of the outer node.
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub(crate) enum NodeLevel {
    /// Formatting statements on the module level.
    TopLevel(TopLevelStatementPosition),

    /// Formatting the body statements of a [compound statement](https://docs.python.org/3/reference/compound_stmts.html#compound-statements)
    /// (`if`, `while`, `match`, etc.).
    CompoundStatement,

    /// The root or any sub-expression.
    Expression(Option<GroupId>),

    /// Formatting nodes that are enclosed by a parenthesized (any `[]`, `{}` or `()`) expression.
    ParenthesizedExpression,
}

impl Default for NodeLevel {
    fn default() -> Self {
        Self::TopLevel(TopLevelStatementPosition::Other)
    }
}

impl NodeLevel {
    /// Returns `true` if the expression is in a parenthesized context.
    pub(crate) const fn is_parenthesized(self) -> bool {
        matches!(
            self,
            NodeLevel::Expression(Some(_)) | NodeLevel::ParenthesizedExpression
        )
    }

    /// Returns `true` if this is the last top-level statement in the module.
    pub(crate) const fn is_last_top_level_statement(self) -> bool {
        matches!(self, NodeLevel::TopLevel(TopLevelStatementPosition::Last))
    }
}

/// Change the [`NodeLevel`] of the formatter for the lifetime of this struct
pub(crate) struct WithNodeLevel<'ast, 'buf, B>
where
    B: Buffer<Context = PyFormatContext<'ast>>,
{
    buffer: &'buf mut B,
    saved_level: NodeLevel,
}

impl<'ast, 'buf, B> WithNodeLevel<'ast, 'buf, B>
where
    B: Buffer<Context = PyFormatContext<'ast>>,
{
    pub(crate) fn new(level: NodeLevel, buffer: &'buf mut B) -> Self {
        let context = buffer.state_mut().context_mut();
        let saved_level = context.node_level();

        context.set_node_level(level);

        Self {
            buffer,
            saved_level,
        }
    }
}

impl<'ast, B> Deref for WithNodeLevel<'ast, '_, B>
where
    B: Buffer<Context = PyFormatContext<'ast>>,
{
    type Target = B;

    fn deref(&self) -> &Self::Target {
        self.buffer
    }
}

impl<'ast, B> DerefMut for WithNodeLevel<'ast, '_, B>
where
    B: Buffer<Context = PyFormatContext<'ast>>,
{
    fn deref_mut(&mut self) -> &mut Self::Target {
        self.buffer
    }
}

impl<'ast, B> Drop for WithNodeLevel<'ast, '_, B>
where
    B: Buffer<Context = PyFormatContext<'ast>>,
{
    fn drop(&mut self) {
        self.buffer
            .state_mut()
            .context_mut()
            .set_node_level(self.saved_level);
    }
}

/// The current indent level of the formatter.
///
/// One can determine the width of the indent itself (in number of ASCII
/// space characters) by multiplying the indent level by the configured indent
/// width.
///
/// This is specifically used inside the docstring code formatter for
/// implementing its "dynamic" line width mode. Namely, in the nested call to
/// the formatter, when "dynamic" mode is enabled, the line width is set to
/// `min(1, line_width - indent_level * indent_width)`, where `line_width` in
/// this context is the global line width setting.
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub(crate) struct IndentLevel {
    /// The numeric level. It is incremented for every whole indent in Python
    /// source code.
    ///
    /// Note that the first indentation level is actually 1, since this starts
    /// at 0 and is incremented when the first top-level statement is seen. So
    /// even though the first top-level statement in Python source will have no
    /// indentation, its indentation level is 1.
    level: u16,
}

impl IndentLevel {
    /// Returns a new indent level for the given value.
    pub(crate) fn new(level: u16) -> IndentLevel {
        IndentLevel { level }
    }

    /// Returns the next indent level.
    pub(crate) fn increment(self) -> IndentLevel {
        IndentLevel {
            level: self.level.saturating_add(1),
        }
    }

    /// Convert this indent level into a specific number of ASCII whitespace
    /// characters based on the given indent width.
    pub(crate) fn to_ascii_spaces(self, width: IndentWidth) -> u16 {
        let width = u16::try_from(width.value()).unwrap_or(u16::MAX);
        // Why the subtraction? IndentLevel starts at 0 and asks for the "next"
        // indent level before seeing the first top-level statement. So it's
        // always 1 more than what we expect it to be.
        let level = self.level.saturating_sub(1);
        width.saturating_mul(level)
    }
}

/// Change the [`IndentLevel`] of the formatter for the lifetime of this
/// struct.
pub(crate) struct WithIndentLevel<'a, B, D>
where
    D: DerefMut<Target = B>,
    B: Buffer<Context = PyFormatContext<'a>>,
{
    buffer: D,
    saved_level: IndentLevel,
}

impl<'a, B, D> WithIndentLevel<'a, B, D>
where
    D: DerefMut<Target = B>,
    B: Buffer<Context = PyFormatContext<'a>>,
{
    pub(crate) fn new(level: IndentLevel, mut buffer: D) -> Self {
        let context = buffer.state_mut().context_mut();
        let saved_level = context.indent_level();

        context.set_indent_level(level);

        Self {
            buffer,
            saved_level,
        }
    }
}

impl<'a, B, D> Deref for WithIndentLevel<'a, B, D>
where
    D: DerefMut<Target = B>,
    B: Buffer<Context = PyFormatContext<'a>>,
{
    type Target = B;

    fn deref(&self) -> &Self::Target {
        &self.buffer
    }
}

impl<'a, B, D> DerefMut for WithIndentLevel<'a, B, D>
where
    D: DerefMut<Target = B>,
    B: Buffer<Context = PyFormatContext<'a>>,
{
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.buffer
    }
}

impl<'a, B, D> Drop for WithIndentLevel<'a, B, D>
where
    D: DerefMut<Target = B>,
    B: Buffer<Context = PyFormatContext<'a>>,
{
    fn drop(&mut self) {
        self.buffer
            .state_mut()
            .context_mut()
            .set_indent_level(self.saved_level);
    }
}

pub(crate) struct WithInterpolatedStringState<'a, B, D>
where
    D: DerefMut<Target = B>,
    B: Buffer<Context = PyFormatContext<'a>>,
{
    buffer: D,
    saved_location: InterpolatedStringState,
}

impl<'a, B, D> WithInterpolatedStringState<'a, B, D>
where
    D: DerefMut<Target = B>,
    B: Buffer<Context = PyFormatContext<'a>>,
{
    pub(crate) fn new(expr_location: InterpolatedStringState, mut buffer: D) -> Self {
        let context = buffer.state_mut().context_mut();
        let saved_location = context.interpolated_string_state();

        context.set_interpolated_string_state(expr_location);

        Self {
            buffer,
            saved_location,
        }
    }
}

impl<'a, B, D> Deref for WithInterpolatedStringState<'a, B, D>
where
    D: DerefMut<Target = B>,
    B: Buffer<Context = PyFormatContext<'a>>,
{
    type Target = B;

    fn deref(&self) -> &Self::Target {
        &self.buffer
    }
}

impl<'a, B, D> DerefMut for WithInterpolatedStringState<'a, B, D>
where
    D: DerefMut<Target = B>,
    B: Buffer<Context = PyFormatContext<'a>>,
{
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.buffer
    }
}

impl<'a, B, D> Drop for WithInterpolatedStringState<'a, B, D>
where
    D: DerefMut<Target = B>,
    B: Buffer<Context = PyFormatContext<'a>>,
{
    fn drop(&mut self) {
        self.buffer
            .state_mut()
            .context_mut()
            .set_interpolated_string_state(self.saved_location);
    }
}
