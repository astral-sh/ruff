use ruff_python_ast::{ArgOrKeyword, Arguments, Expr, StringFlags, StringLike};
use ruff_python_trivia::{PythonWhitespace, SimpleTokenKind, SimpleTokenizer};
use ruff_text_size::{Ranged, TextLen, TextRange, TextSize};

use crate::builders::grouped_comma_separated;
use crate::expression::expr_generator::GeneratorExpParentheses;
use crate::expression::is_expression_huggable;
use crate::expression::parentheses::{Parentheses, empty_parenthesized, parenthesized};
use crate::other::commas;
use crate::prelude::*;
use crate::string::StringLikeExtensions;

#[derive(Default)]
pub struct FormatArguments;

impl FormatNodeRule<Arguments> for FormatArguments {
    fn fmt_fields(&self, item: &Arguments, f: &mut PyFormatter) -> FormatResult<()> {
        let Arguments {
            range,
            args,
            keywords,
            node_index: _,
        } = item;
        let comments = f.context().comments().clone();
        let dangling_comments = comments.dangling(item);

        // We have a case with `f()` without any argument, which is a special case because we can
        // have a comment with no node attachment inside:
        // ```python
        // f(
        //      # This call has a dangling comment.
        // )
        // ```
        if item.is_empty() {
            return empty_parenthesized("(", dangling_comments, ")").fmt(f);
        }

        // If the arguments are non-empty, then a dangling comment indicates a comment on the
        // same line as the opening parenthesis, which prevents hugging:
        // ```python
        // f(  # This call has a dangling comment.
        //     a,
        //     b,
        //     c,
        // )
        // ```
        let hug = dangling_comments.is_empty() && is_arguments_huggable(item, f.context());
        // A bare generator must be the only argument and cannot take a trailing comma.
        let outer_comma = f.context().multiline_trailing_commas()
            && !hug
            && !matches!(args.as_ref(), [Expr::Generator(generator)] if !generator.parenthesized);
        let source = f.context().source();
        let all_arguments = grouped_comma_separated(range.end(), outer_comma, |joiner| {
            match (args.as_ref(), keywords.as_ref()) {
                ([Expr::Generator(generator)], []) => {
                    joiner.entry(
                        generator,
                        &generator
                            .format()
                            .with_options(GeneratorExpParentheses::Preserve),
                    );
                }
                ([arg], []) => {
                    let parentheses = if is_single_argument_parenthesized(arg, range.end(), source)
                    {
                        Parentheses::Always
                    } else {
                        // A comment on the opening parenthesis implies a parenthesized argument.
                        Parentheses::Never
                    };
                    joiner.entry(arg, &arg.format().with_options(parentheses));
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
        });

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
        parenthesized("(", &all_arguments, ")")
            .with_hugging(hug)
            .with_dangling_comments(dangling_comments)
            .fmt(f)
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

    // If the expression has a magic trailing comma, then we can't hug it.
    !commas::has_magic_trailing_comma(TextRange::new(arg.end(), arguments.end()), context)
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
