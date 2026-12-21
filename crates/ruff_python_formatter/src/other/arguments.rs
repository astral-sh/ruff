use ruff_formatter::{FormatContext, FormatRuleWithOptions, write};
use ruff_python_ast::{ArgOrKeyword, Arguments, Expr, StringFlags, StringLike};
use ruff_python_trivia::{PythonWhitespace, SimpleTokenKind, SimpleTokenizer};
use ruff_text_size::{Ranged, TextLen, TextRange, TextSize};

use crate::comments::leading_node_comments;
use crate::expression::expr_generator::GeneratorExpParentheses;
use crate::expression::is_expression_huggable;
use crate::expression::parentheses::{Parentheses, empty_parenthesized, parenthesized};
use crate::other::commas;
use crate::other::comprehension::group_comprehension;
use crate::prelude::*;
use crate::preview::{
    is_end_fmt_off_at_closing_bracket_enabled, is_keep_commented_expressions_together_enabled,
    is_remove_redundant_generator_parentheses_enabled,
};
use crate::string::StringLikeExtensions;

#[derive(Default)]
pub struct FormatArguments {
    parent: ArgumentsParent,
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub enum ArgumentsParent {
    #[default]
    Class,
    Call,
}

impl FormatRuleWithOptions<Arguments, PyFormatContext<'_>> for FormatArguments {
    type Options = ArgumentsParent;

    fn with_options(mut self, parent: Self::Options) -> Self {
        self.parent = parent;
        self
    }
}

impl FormatNodeRule<Arguments> for FormatArguments {
    fn fmt_fields(&self, item: &Arguments, f: &mut PyFormatter) -> FormatResult<()> {
        let Arguments {
            range,
            args,
            keywords,
            node_index: _,
        } = item;
        // We have a case with `f()` without any argument, which is a special case because we can
        // have a comment with no node attachment inside:
        // ```python
        // f(
        //      # This call has a dangling comment.
        // )
        // ```
        if args.is_empty() && keywords.is_empty() {
            let comments = f.context().comments().clone();
            let dangling = comments.dangling(item);
            return write!(f, [empty_parenthesized("(", dangling, ")")]);
        }

        // Only a call can use an unparenthesized generator. A class base list
        // uses the same arguments node, but requires the inner parentheses.
        if self.parent == ArgumentsParent::Call
            && let [Expr::Generator(generator)] = args.as_ref()
            && keywords.is_empty()
        {
            let comments = f.context().comments().clone();
            let outer = comments.dangling(item);
            let inner = comments.dangling(generator);

            // A trailing comma requires the generator's own parentheses. Flat
            // f-string expressions always drop that comma (see `JoinCommaSeparatedBuilder`).
            let keep_comma = f
                .context()
                .interpolated_string_state()
                .can_contain_line_breaks()
                != Some(false)
                && commas::has_magic_trailing_comma(
                    TextRange::new(generator.end(), range.end()),
                    f.context(),
                );
            // A verbatim generator owns its parentheses and all the comments
            // inside them, including those on its first element.
            let suppressed = is_end_fmt_off_at_closing_bracket_enabled(f.context())
                && crate::verbatim::is_suppressed_bracketed_node(generator.into(), f.context());
            // Otherwise the comment moves to the generator, which can make the
            // element's parentheses redundant on the next pass.
            let keep_element_comment = comments.has_leading(generator.elt.as_ref())
                && f.context()
                    .is_expression_parenthesized(generator.elt.as_ref().into());
            if !generator.parenthesized
                || (is_remove_redundant_generator_parentheses_enabled(f.context())
                    && !keep_comma
                    && !suppressed
                    && !keep_element_comment
                    && (inner.is_empty() || (outer.is_empty() && !comments.has_leading(generator))))
            {
                let content = generator
                    .format()
                    .with_options(GeneratorExpParentheses::Omit);
                return parenthesized(
                    "(",
                    &format_with(|f: &mut PyFormatter| {
                        // Once the inner parentheses are gone, the same comment
                        // attaches to the generator instead of its first element.
                        if is_keep_commented_expressions_together_enabled(f.context()) {
                            leading_node_comments(generator).fmt(f)?;
                        }
                        group_comprehension(Some(&generator.elt), &content).fmt(f)
                    }),
                    ")",
                )
                .with_dangling_comments(if inner.is_empty() { outer } else { inner })
                .fmt(f);
            }
        }

        let all_arguments = format_with(|f: &mut PyFormatter| {
            let source = f.context().source();
            let mut joiner = f.join_comma_separated(range.end());
            match args.as_ref() {
                [arg] if keywords.is_empty() => {
                    match arg {
                        Expr::Generator(generator) => joiner.entry(generator, &generator.format()),
                        other => {
                            let parentheses =
                                if is_single_argument_parenthesized(arg, range.end(), source) {
                                    Parentheses::Preserve
                                } else {
                                    // Note: no need to handle opening-parenthesis comments, since
                                    // an opening-parenthesis comment implies that the argument is
                                    // parenthesized.
                                    Parentheses::Never
                                };
                            joiner.entry(other, &other.format().with_options(parentheses))
                        }
                    };
                }
                _ => {
                    for arg_or_keyword in item.iter_source_order() {
                        match arg_or_keyword {
                            ArgOrKeyword::Arg(arg) => {
                                joiner.entry(arg, &arg.format());
                            }
                            ArgOrKeyword::Keyword(keyword) => {
                                joiner.entry(keyword, &keyword.format());
                            }
                        }
                    }
                }
            }

            joiner.finish()
        });

        // If the arguments are non-empty, then a dangling comment indicates a comment on the
        // same line as the opening parenthesis, e.g.:
        // ```python
        // f(  # This call has a dangling comment.
        //     a,
        //     b,
        //     c,
        // )
        let comments = f.context().comments().clone();
        let dangling_comments = comments.dangling(item);

        write!(
            f,
            [
                // The outer group is for things like:
                // ```python
                // get_collection(
                //     hey_this_is_a_very_long_call,
                //     it_has_funny_attributes_asdf_asdf,
                //     too_long_for_the_line,
                //     really=True,
                // )
                // ```
                // The inner group is for things like:
                // ```python
                // get_collection(
                //     hey_this_is_a_very_long_call, it_has_funny_attributes_asdf_asdf, really=True
                // )
                // ```
                parenthesized("(", &group(&all_arguments), ")")
                    .with_hugging(is_arguments_huggable(item, f.context()))
                    .with_dangling_comments(dangling_comments)
            ]
        )
    }
}

fn is_single_argument_parenthesized(argument: &Expr, call_end: TextSize, source: &str) -> bool {
    let mut has_seen_r_paren = false;

    for token in
        SimpleTokenizer::new(source, TextRange::new(argument.end(), call_end)).skip_trivia()
    {
        match token.kind() {
            SimpleTokenKind::RParen => {
                if has_seen_r_paren {
                    return true;
                }
                has_seen_r_paren = true;
            }
            // Skip over any trailing comma
            SimpleTokenKind::Comma => continue,
            _ => {
                // Passed the arguments
                break;
            }
        }
    }

    false
}

/// Returns `true` if the arguments can hug directly to the enclosing parentheses in the call, as
/// in Black's `hug_parens_with_braces_and_square_brackets` preview style behavior.
///
/// For example, in preview style, given:
/// ```python
/// func([1, 2, 3,])
/// ```
///
/// We want to format it as:
/// ```python
/// func([
///     1,
///     2,
///     3,
/// ])
/// ```
///
/// As opposed to:
/// ```python
/// func(
///     [
///         1,
///         2,
///         3,
///     ]
/// )
/// ```
///
/// Hugging should only be applied to single-argument collections, like lists, or starred versions
/// of those collections.
fn is_arguments_huggable(arguments: &Arguments, context: &PyFormatContext) -> bool {
    // Find the lone argument or `**kwargs` keyword.
    let arg = match (arguments.args.as_ref(), arguments.keywords.as_ref()) {
        ([arg], []) => arg,
        ([], [keyword]) if keyword.arg.is_none() && !context.comments().has(keyword) => {
            &keyword.value
        }
        _ => return false,
    };

    // If the expression itself isn't huggable, then we can't hug it.
    if !(is_expression_huggable(arg, context)
        || StringLike::try_from(arg)
            .is_ok_and(|string| is_huggable_string_argument(string, arguments, context)))
    {
        return false;
    }

    // If the expression has leading or trailing comments, then we can't hug it.
    let comments = context.comments().leading_dangling_trailing(arg);
    if comments.has_leading() || comments.has_trailing() {
        return false;
    }

    let options = context.options();

    // If the expression has a trailing comma, then we can't hug it.
    !(options.magic_trailing_comma().is_respect()
        && commas::has_magic_trailing_comma(TextRange::new(arg.end(), arguments.end()), context))
}

/// Returns `true` if `string` is a multiline string that is not implicitly concatenated and there's no
/// newline between the opening parentheses of arguments and the quotes of the string:
///
/// ```python
/// # Hug this string
/// call("""test
/// multiline""")
///
/// # Don't hug because there's a newline between the opening parentheses and the quotes:
/// call(
///     """"
///     test
///     """"
/// )
/// ```
fn is_huggable_string_argument(
    string: StringLike,
    arguments: &Arguments,
    context: &PyFormatContext,
) -> bool {
    if string.is_implicit_concatenated()
        || !string.is_multiline(context)
        || !string
            .parts()
            .next()
            .is_some_and(|part| part.flags().is_triple_quoted())
    {
        return false;
    }

    let between_parens_range = TextRange::new(arguments.start() + '('.text_len(), string.start());
    let between_parens = &context.source()[between_parens_range];
    !between_parens.trim_whitespace_end().ends_with(['\n', '\r'])
}
