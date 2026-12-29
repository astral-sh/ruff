use ruff_formatter::{Argument, Arguments, GroupId, format_args, write};
use ruff_text_size::{Ranged, TextRange, TextSize};

use crate::context::{NodeLevel, WithNodeLevel};
use crate::other::commas::has_magic_trailing_comma;
use crate::prelude::*;

/// Adds parentheses and indents `content` if it doesn't fit on a line.
pub(crate) fn parenthesize_if_expands<'ast, T>(content: &T) -> ParenthesizeIfExpands<'_, 'ast>
where
    T: Format<PyFormatContext<'ast>>,
{
    ParenthesizeIfExpands {
        inner: Argument::new(content),
        indent: true,
        group_id: None,
    }
}

pub(crate) struct ParenthesizeIfExpands<'a, 'ast> {
    inner: Argument<'a, PyFormatContext<'ast>>,
    indent: bool,
    group_id: Option<GroupId>,
}

impl ParenthesizeIfExpands<'_, '_> {
    pub(crate) fn with_indent(mut self, indent: bool) -> Self {
        self.indent = indent;
        self
    }

    pub(crate) fn with_group_id(mut self, group_id: Option<GroupId>) -> Self {
        self.group_id = group_id;
        self
    }
}

impl<'ast> Format<PyFormatContext<'ast>> for ParenthesizeIfExpands<'_, 'ast> {
    fn fmt(&self, f: &mut Formatter<PyFormatContext<'ast>>) -> FormatResult<()> {
        {
            let mut f = WithNodeLevel::new(NodeLevel::ParenthesizedExpression, f);

            if self.indent {
                let parens_id = self
                    .group_id
                    .unwrap_or_else(|| f.group_id("indented_parenthesize_if_expands"));
                group(&format_args![
                    token_if_breaks("("),
                    indent_if_group_breaks(
                        &format_args![soft_line_break(), &Arguments::from(&self.inner)],
                        parens_id
                    ),
                    soft_line_break(),
                    token_if_breaks(")")
                ])
                .with_id(Some(parens_id))
                .fmt(&mut f)
            } else {
                group(&format_args![
                    token_if_breaks("("),
                    Arguments::from(&self.inner),
                    token_if_breaks(")"),
                ])
                .with_id(self.group_id)
                .fmt(&mut f)
            }
        }
    }
}

/// Provides Python specific extensions to [`Formatter`].
pub(crate) trait PyFormatterExtensions<'ast, 'buf, 'state> {
    /// Joins entries with a comma and a [`soft_line_break_or_space`].
    /// By default, an expanded group gets a trailing comma for multiple entries or when
    /// multiline trailing commas are enabled. A magic trailing comma forces expansion.
    fn join_comma_separated<'fmt>(
        &'fmt mut self,
        sequence_end: TextSize,
    ) -> JoinCommaSeparatedBuilder<'fmt, 'ast, 'buf, 'state>;
}

impl<'buf, 'ast, 'state> PyFormatterExtensions<'ast, 'buf, 'state>
    for PyFormatter<'ast, 'buf, 'state>
{
    fn join_comma_separated<'fmt>(
        &'fmt mut self,
        sequence_end: TextSize,
    ) -> JoinCommaSeparatedBuilder<'fmt, 'ast, 'buf, 'state> {
        JoinCommaSeparatedBuilder::new(self, sequence_end)
    }
}

/// Groups a nonempty sequence so the entries can share a line when the delimiters break.
/// With `outer_comma`, the enclosing group must control the break before the closing delimiter.
pub(crate) fn grouped_comma_separated<'ast>(
    sequence_end: TextSize,
    outer_comma: bool,
    entries: impl Fn(&mut JoinCommaSeparatedBuilder<'_, 'ast, '_, '_>),
) -> impl Format<PyFormatContext<'ast>> {
    let items = format_with(move |f: &mut PyFormatter| {
        // Hugged arguments and bare generators must not gain a comma when the inner group breaks.
        let mut joiner = f
            .join_comma_separated(sequence_end)
            .with_trailing_comma(TrailingComma::MoreThanOne);
        entries(&mut joiner);
        debug_assert!(joiner.entries.is_one_or_more());
        if outer_comma {
            debug_assert!(joiner.fmt.context().multiline_trailing_commas());
            joiner.result
        } else {
            joiner.finish()
        }
    });

    // Count the comma when measuring the inner group, but print it when the outer group breaks.
    format_with(move |f| {
        write!(
            f,
            [group(&items), outer_comma.then_some(token_if_breaks(","))]
        )
    })
}

#[derive(Copy, Clone, Debug)]
enum Entries {
    /// No previous entry
    None,
    /// One previous ending at the given position.
    One(TextSize),
    /// More than one entry, the last one ending at the specific position.
    MoreThanOne(TextSize),
}

impl Entries {
    fn position(self) -> Option<TextSize> {
        match self {
            Entries::None => None,
            Entries::One(position) | Entries::MoreThanOne(position) => Some(position),
        }
    }

    const fn is_one_or_more(self) -> bool {
        !matches!(self, Entries::None)
    }

    const fn is_more_than_one(self) -> bool {
        matches!(self, Entries::MoreThanOne(_))
    }

    const fn next(self, end_position: TextSize) -> Self {
        match self {
            Entries::None => Entries::One(end_position),
            Entries::One(_) | Entries::MoreThanOne(_) => Entries::MoreThanOne(end_position),
        }
    }
}

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub(crate) enum TrailingComma {
    /// Add a trailing comma if the group breaks and there's more than one element (or if the last
    /// element has a trailing comma and the magical trailing comma option is enabled).
    MoreThanOne,
    /// Add a trailing comma if the group breaks (or if the last element has a trailing comma and
    /// the magical trailing comma option is enabled).
    OneOrMore,
}

pub(crate) struct JoinCommaSeparatedBuilder<'fmt, 'ast, 'buf, 'state> {
    result: FormatResult<()>,
    fmt: &'fmt mut PyFormatter<'ast, 'buf, 'state>,
    entries: Entries,
    sequence_end: TextSize,
    trailing_comma: TrailingComma,
}

impl<'fmt, 'ast, 'buf, 'state> JoinCommaSeparatedBuilder<'fmt, 'ast, 'buf, 'state> {
    fn new(f: &'fmt mut PyFormatter<'ast, 'buf, 'state>, sequence_end: TextSize) -> Self {
        let trailing_comma = if f.context().multiline_trailing_commas() {
            TrailingComma::OneOrMore
        } else {
            TrailingComma::MoreThanOne
        };
        Self {
            fmt: f,
            result: Ok(()),
            entries: Entries::None,
            sequence_end,
            trailing_comma,
        }
    }

    /// Set the trailing comma behavior for the builder. Trailing commas will only be inserted if
    /// the group breaks, and will _always_ be inserted if the last element has a trailing comma
    /// (and the magical trailing comma option is enabled). However, this setting dictates whether
    /// trailing commas are inserted for single element groups.
    pub(crate) fn with_trailing_comma(mut self, trailing_comma: TrailingComma) -> Self {
        self.trailing_comma = trailing_comma;
        self
    }

    pub(crate) fn entry<T>(
        &mut self,
        node: &T,
        content: &dyn Format<PyFormatContext<'ast>>,
    ) -> &mut Self
    where
        T: Ranged,
    {
        self.entry_with_line_separator(node, content, soft_line_break_or_space())
    }

    pub(crate) fn entry_with_line_separator<N, Separator>(
        &mut self,
        node: &N,
        content: &dyn Format<PyFormatContext<'ast>>,
        separator: Separator,
    ) -> &mut Self
    where
        N: Ranged,
        Separator: Format<PyFormatContext<'ast>>,
    {
        self.result = self.result.and_then(|()| {
            if self.entries.is_one_or_more() {
                write!(self.fmt, [token(","), separator])?;
            }

            self.entries = self.entries.next(node.end());

            content.fmt(self.fmt)
        });

        self
    }

    pub(crate) fn entries<T, I, F>(&mut self, entries: I) -> &mut Self
    where
        T: Ranged,
        F: Format<PyFormatContext<'ast>>,
        I: IntoIterator<Item = (T, F)>,
    {
        for (node, content) in entries {
            self.entry(&node, &content);
        }

        self
    }

    pub(crate) fn nodes<'a, T, I>(&mut self, entries: I) -> &mut Self
    where
        T: Ranged + AsFormat<PyFormatContext<'ast>> + 'a,
        I: IntoIterator<Item = &'a T>,
    {
        for node in entries {
            self.entry(node, &node.format());
        }

        self
    }

    pub(crate) fn finish(&mut self) -> FormatResult<()> {
        self.result.and_then(|()| {
            // Don't add a magic trailing comma when formatting an f-string or t-string expression
            // that always must be flat because the `expand_parent` forces enclosing
            // groups to expand, e.g. `print(f"{(a,)} ")` would format the f-string in
            // flat mode but the `print` call gets expanded because of the `expand_parent`.
            if self
                .fmt
                .context()
                .interpolated_string_state()
                .can_contain_line_breaks()
                == Some(false)
            {
                return Ok(());
            }

            if let Some(last_end) = self.entries.position() {
                let magic_trailing_comma = has_magic_trailing_comma(
                    TextRange::new(last_end, self.sequence_end),
                    self.fmt.context(),
                );

                // If there is a single entry, only keep the magic trailing comma, don't add it if
                // it wasn't there -- unless the trailing comma behavior is set to one-or-more.
                if magic_trailing_comma
                    || self.trailing_comma == TrailingComma::OneOrMore
                    || self.entries.is_more_than_one()
                {
                    token_if_breaks(",").fmt(self.fmt)?;
                }

                if magic_trailing_comma {
                    expand_parent().fmt(self.fmt)?;
                }
            }

            Ok(())
        })
    }
}
