use std::assert_matches;

use ruff_formatter::{FormatRuleWithOptions, format_args, write};
use ruff_python_ast::token::{Token, TokenKind};
use ruff_python_ast::{AnyNodeRef, Parameters};
use ruff_python_trivia::{CommentLinePosition, SimpleToken, SimpleTokenKind, SimpleTokenizer};
use ruff_text_size::{Ranged, TextRange, TextSize};

use crate::comments::{
    SourceComment, dangling_comments, dangling_open_parenthesis_comments, leading_comments,
    leading_node_comments, trailing_comments,
};
use crate::context::{NodeLevel, WithNodeLevel};
use crate::expression::parentheses::empty_parenthesized;
use crate::prelude::*;

#[derive(Debug, Copy, Clone, Eq, PartialEq, Default)]
pub enum ParametersParentheses {
    /// By default, parameters will always preserve their surrounding parentheses.
    #[default]
    Preserve,

    /// Handle special cases where parentheses should never be used.
    ///
    /// An example where parentheses are never used for parameters would be with lambda
    /// expressions. The following is invalid syntax:
    /// ```python
    /// lambda (x, y, z): ...
    /// ```
    /// Instead the lambda here should be:
    /// ```python
    /// lambda x, y, z: ...
    /// ```
    Never,
}

#[derive(Default)]
pub struct FormatParameters {
    parentheses: ParametersParentheses,
}

impl FormatRuleWithOptions<Parameters, PyFormatContext<'_>> for FormatParameters {
    type Options = ParametersParentheses;

    fn with_options(mut self, options: Self::Options) -> Self {
        self.parentheses = options;
        self
    }
}

impl FormatNodeRule<Parameters> for FormatParameters {
    fn fmt_fields(&self, item: &Parameters, f: &mut PyFormatter) -> FormatResult<()> {
        let parsed_tokens = f.context().tokens();
        let source = f.context().source();
        let comments = f.context().comments().clone();
        let dangling = comments.dangling(item);

        // First dangling comment: trailing the opening parenthesis, e.g.:
        // ```python
        // def f(  # comment
        //     x,
        //     y,
        //     z,
        // ): ...
        // TODO(charlie): We already identified this comment as such in placement.rs. Consider
        // labeling it as such. See: https://github.com/astral-sh/ruff/issues/5247.
        let parenthesis_comments_end = usize::from(dangling.first().is_some_and(|comment| {
            if comment.line_position().is_end_of_line() {
                // Ensure that there are no tokens between the open bracket and the comment.
                let mut lexer =
                    SimpleTokenizer::new(source, TextRange::new(item.start(), comment.start()))
                        .skip_trivia()
                        .skip_while(|t| {
                            matches!(
                                t.kind(),
                                SimpleTokenKind::LParen
                                    | SimpleTokenKind::LBrace
                                    | SimpleTokenKind::LBracket
                            )
                        });
                if lexer.next().is_none() {
                    return true;
                }
            }
            false
        }));

        // Separate into (dangling comments on the open parenthesis) and (dangling comments on the
        // argument separators, e.g., `*` or `/`).
        let (parenthesis_dangling, parameters_dangling) =
            dangling.split_at(parenthesis_comments_end);

        let format_inner = format_with(|f: &mut PyFormatter| {
            let separator = format_with(|f: &mut PyFormatter| {
                token(",").fmt(f)?;

                if f.context().node_level().is_parenthesized() {
                    soft_line_break_or_space().fmt(f)
                } else {
                    space().fmt(f)
                }
            });
            let mut joiner = f.join_with(separator);
            let mut last_node: Option<AnyNodeRef> = None;

            for parameter_with_default in item.iter_positional_only() {
                joiner.entry(&parameter_with_default.format());

                last_node = Some(parameter_with_default.into());
            }

            // Split comments on `/` from those on a bare `*`. Both can occur
            // between the same two parameters.
            // ```python
            // def f(
            //     x,
            //     /,  # trailing slash comment
            //     # leading star comment
            //     *,
            //     y,
            // ): ...
            // ```
            let slash_comments_end = if let Some(last) = item.iter_positional_only().next_back() {
                let end = if !parameters_dangling.is_empty()
                    && item.vararg().is_none()
                    && let Some(first_keyword) = item.iter_keyword_only().next()
                {
                    let next = item
                        .iter_positional_or_keyword()
                        .next()
                        .unwrap_or(first_keyword);
                    let range = TextRange::new(last.end(), next.start());
                    let tokens = parsed_tokens.in_range(range);
                    let (slash, _) = find_parameter_separators(tokens, range);
                    parameters_dangling.partition_point(|comment| {
                        slash.as_ref().is_some_and(|slash| {
                            slash.matches_comment(comment.start(), comment.line_position())
                        })
                    })
                } else {
                    parameters_dangling.len()
                };
                joiner.entry(&CommentsAroundText {
                    text: "/",
                    comments: &parameters_dangling[..end],
                });
                end
            } else {
                0
            };

            for parameter_with_default in item.iter_positional_or_keyword() {
                joiner.entry(&parameter_with_default.format());

                last_node = Some(parameter_with_default.into());
            }

            // kw only args need either a `*args` ahead of them capturing all var args or a `*`
            // pseudo-argument capturing all fields. We can also have `*args` without any kwargs
            // afterwards.
            if let Some(vararg) = item.vararg() {
                joiner.entry(&format_args![
                    leading_node_comments(vararg),
                    token("*"),
                    vararg.format()
                ]);
                last_node = Some(vararg.into());
            } else if item.iter_keyword_only().next().is_some() {
                // Even if a comment after the comma belongs to the slash, keep
                // the remaining comments together so their order stays stable.
                // ```python
                // def f42(
                //     a,
                //     / # 1
                //     # 2
                //     , # 3
                //     # 4
                //     * # 5
                //     , # 6
                //     c,
                // ):
                //     pass
                // ```
                joiner.entry(&CommentsAroundText {
                    text: "*",
                    comments: &parameters_dangling[slash_comments_end..],
                });
            }

            for parameter_with_default in item.iter_keyword_only() {
                joiner.entry(&parameter_with_default.format());

                last_node = Some(parameter_with_default.into());
            }

            if let Some(kwarg) = item.kwarg() {
                joiner.entry(&format_args![
                    leading_node_comments(kwarg),
                    token("**"),
                    kwarg.format()
                ]);
                last_node = Some(kwarg.into());
            }

            joiner.finish()?;

            // Functions use the regular magic trailing comma logic, lambdas may or may not have
            // a trailing comma but it's just preserved without any magic.
            // ```python
            // # Add magic trailing comma if its expands
            // def f(a): pass
            // # Expands if magic trailing comma setting is respect, otherwise remove the comma
            // def g(a,): pass
            // # Never expands
            // x1 = lambda y: 1
            // # Never expands, the comma is always preserved
            // x2 = lambda y,: 1
            // ```
            if self.parentheses == ParametersParentheses::Never {
                // For lambdas (no parentheses), preserve the trailing comma. It doesn't
                // behave like a magic trailing comma, it's just preserved
                if has_trailing_comma(item, last_node, source) {
                    write!(f, [token(",")])?;
                }
            } else {
                write!(f, [if_group_breaks(&token(","))])?;

                if f.options().magic_trailing_comma().is_respect()
                    && has_trailing_comma(item, last_node, source)
                {
                    // Make the magic trailing comma expand the group
                    write!(f, [hard_line_break()])?;
                }
            }

            Ok(())
        });

        let num_parameters = item.len();

        if self.parentheses == ParametersParentheses::Never {
            write!(f, [group(&format_inner), dangling_comments(dangling)])
        } else if num_parameters == 0 {
            let mut f = WithNodeLevel::new(NodeLevel::ParenthesizedExpression, f);
            // No parameters, format any dangling comments between `()`
            write!(f, [empty_parenthesized("(", dangling, ")")])
        } else if num_parameters == 1
            && item.iter_positional_only().next().is_none()
            && item.iter_keyword_only().next().is_none()
        {
            // If we have a single argument, avoid the inner group, to ensure that we insert a
            // trailing comma if the outer group breaks.
            let mut f = WithNodeLevel::new(NodeLevel::ParenthesizedExpression, f);
            write!(
                f,
                [
                    token("("),
                    dangling_open_parenthesis_comments(parenthesis_dangling),
                    soft_block_indent(&format_inner),
                    token(")")
                ]
            )
        } else {
            // Intentionally avoid `parenthesized`, which groups the entire formatted contents.
            // We want parameters to be grouped alongside return types, one level up, so we
            // format them "inline" here.
            let mut f = WithNodeLevel::new(NodeLevel::ParenthesizedExpression, f);
            write!(
                f,
                [
                    token("("),
                    dangling_open_parenthesis_comments(parenthesis_dangling),
                    soft_block_indent(&group(&format_inner)),
                    token(")")
                ]
            )
        }
    }
}

struct CommentsAroundText<'a> {
    text: &'static str,
    comments: &'a [SourceComment],
}

impl Format<PyFormatContext<'_>> for CommentsAroundText<'_> {
    fn fmt(&self, f: &mut PyFormatter) -> FormatResult<()> {
        if self.comments.is_empty() {
            token(self.text).fmt(f)
        } else {
            // There might be own line comments in trailing, but those are weird and we can kinda
            // ignore them
            // ```python
            // def f42(
            //     a,
            //     # leading comment (own line)
            //     / # first trailing comment (end-of-line)
            //     # trailing own line comment
            //     ,
            //     c,
            // ):
            // ```
            let (leading, trailing) = self.comments.split_at(
                self.comments
                    .partition_point(|comment| comment.line_position().is_own_line()),
            );
            write!(
                f,
                [
                    leading_comments(leading),
                    token(self.text),
                    trailing_comments(trailing)
                ]
            )
        }
    }
}

/// `/` and `*` in a function signature
///
/// ```text
/// def f(arg_a, /, arg_b, *, arg_c): pass
///            ^ ^  ^    ^ ^  ^ slash preceding end
///              ^  ^    ^ ^  ^ slash (a separator)
///                 ^    ^ ^  ^ slash following start
///                      ^ ^  ^ star preceding end
///                        ^  ^ star (a separator)
///                           ^ star following start
/// ```
#[derive(Debug)]
pub(crate) struct ParameterSeparator {
    /// The end of the last node or separator before this separator
    preceding_end: TextSize,
    /// The range of the separator itself
    separator: TextRange,
    /// The start of the first node or separator following this separator
    following_start: TextSize,
}

impl ParameterSeparator {
    /// Returns whether a comment belongs to this separator.
    ///
    /// Own-line comments precede the separator and end-of-line comments follow it.
    /// When both separators fall between the same two parameters, each one
    /// bounds the comments that can belong to the other.
    ///
    /// ```python
    /// def f(
    ///     a,
    ///     # before slash
    ///     /,  # after slash
    ///     # before star
    ///     *,  # after star
    ///     b,
    /// ): ...
    /// ```
    pub(crate) fn matches_comment(&self, start: TextSize, position: CommentLinePosition) -> bool {
        match position {
            CommentLinePosition::OwnLine => {
                self.preceding_end < start && start < self.separator.start()
            }
            CommentLinePosition::EndOfLine => {
                self.separator.end() < start && start < self.following_start
            }
        }
    }
}

/// Finds the bare `/` and `*` between two adjacent parameters or at the edge of the list.
///
/// In `def f(a, /, b, *, c): ...` and `lambda a, /, b, *, c: 1`, the range
/// between `a` and `b` contains the slash, and the range between `b` and `c`
/// contains the star. A parameter ends after its default, if any.
///
/// ```text
/// def f(a1=1, a2=2, /, a3=3, a4=4): pass
///                 ^^^^^ between a2 and a3
/// def f(a1, a2, /, a3, a4): pass
///             ^^^^^ between a2 and a3
/// ```
///
/// Both separators can occur in the same range. In `def f(a, /, *, b): ...`,
/// the star ends the range for comments trailing the slash, and the slash
/// starts the range for comments leading the star.
///
/// ```text
/// def f(a, /, *, b): pass
///        ^^^^^^^^ between a and b
/// def f(*, b): pass
///      ^^^^ before the first parameter
/// def f(a, /): pass
///        ^^^^ after the last parameter
/// ```
///
/// Exclude the parameters themselves. In `def f(a, /, *args): ...` and
/// `def f(a, /, **kwargs): ...`, the stars belong to the following parameter,
/// so the range contains only the slash and commas.
/// When the vararg is present the comments attach there and we don't need to do manual
/// formatting.
pub(crate) fn find_parameter_separators(
    tokens: &[Token],
    range: TextRange,
) -> (Option<ParameterSeparator>, Option<ParameterSeparator>) {
    let mut slash = None;
    let mut star = None;
    for token in tokens {
        match token.kind() {
            TokenKind::Slash => slash = Some(token.range()),
            TokenKind::Star => star = Some(token.range()),
            _ => {}
        }
    }
    let slash_separator = slash.map(|separator| ParameterSeparator {
        preceding_end: range.start(),
        separator,
        following_start: star.map_or(range.end(), TextRange::start),
    });
    let star_separator = star.map(|separator| ParameterSeparator {
        preceding_end: slash.map_or(range.start(), TextRange::end),
        separator,
        following_start: range.end(),
    });
    (slash_separator, star_separator)
}

fn has_trailing_comma(
    parameters: &Parameters,
    last_node: Option<AnyNodeRef>,
    source: &str,
) -> bool {
    // No nodes, no trailing comma
    let Some(last_node) = last_node else {
        return false;
    };

    let ends_with_pos_only_argument_separator = parameters.iter_positional_only().next().is_some()
        && parameters.iter_positional_or_keyword().next().is_none()
        && parameters.vararg().is_none()
        && parameters.iter_keyword_only().next().is_none()
        && parameters.kwarg().is_none();

    let mut tokens = SimpleTokenizer::starts_at(last_node.end(), source).skip_trivia();
    // `def a(b, c, /): ... `
    // The slash lacks its own node
    if ends_with_pos_only_argument_separator {
        let comma = tokens.next();
        assert_matches!(
            comma,
            Some(SimpleToken {
                kind: SimpleTokenKind::Comma,
                ..
            }),
            "The last positional only argument must be separated by a `,` from the positional only parameters separator `/`."
        );

        let slash = tokens.next();
        assert_matches!(
            slash,
            Some(SimpleToken {
                kind: SimpleTokenKind::Slash,
                ..
            }),
            "The positional argument separator must be present for a function that has positional only parameters."
        );
    }

    tokens
        .next()
        .expect("There must be a token after the argument list")
        .kind()
        == SimpleTokenKind::Comma
}
