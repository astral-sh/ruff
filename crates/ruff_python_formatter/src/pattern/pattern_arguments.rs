use ruff_python_ast::{PatternArguments, PatternOrKeyword};
use ruff_text_size::Ranged;

use crate::builders::grouped_comma_separated;
use crate::expression::parentheses::{Parentheses, empty_parenthesized, parenthesized};
use crate::prelude::*;

#[derive(Default)]
pub struct FormatPatternArguments;

impl FormatNodeRule<PatternArguments> for FormatPatternArguments {
    fn fmt_fields(&self, arguments: &PatternArguments, f: &mut PyFormatter) -> FormatResult<()> {
        let comments = f.context().comments().clone();
        let dangling_comments = comments.dangling(arguments);

        // If there are no arguments, all comments are dangling:
        // ```python
        // case Point2D(  # dangling
        //     # dangling
        // )
        // ```
        if arguments.items.is_empty() {
            return empty_parenthesized("(", dangling_comments, ")").fmt(f);
        }

        let source = f.context().source();
        let outer_comma = f.context().multiline_trailing_commas();
        let all_arguments = grouped_comma_separated(arguments.end(), outer_comma, |joiner| {
            match arguments.items.as_ref() {
                [PatternOrKeyword::Pattern(pattern)] => {
                    let parentheses =
                        Parentheses::for_single_argument(pattern, arguments.end(), source);
                    joiner.entry(pattern, &pattern.format().with_options(parentheses));
                }
                items => {
                    for item in items {
                        match item {
                            PatternOrKeyword::Pattern(pattern) => {
                                joiner.entry(
                                    pattern,
                                    &pattern.format().with_options(Parentheses::Preserve),
                                );
                            }
                            PatternOrKeyword::Keyword(keyword) => {
                                joiner.entry(keyword, &keyword.format());
                            }
                        }
                    }
                }
            }
        });

        // If the arguments are non-empty, then a dangling comment indicates a comment on the
        // same line as the opening parenthesis, e.g.:
        // ```python
        // case Point2D(  # dangling
        //     ...
        // )
        // ```
        parenthesized("(", &all_arguments, ")")
            .with_dangling_comments(dangling_comments)
            .fmt(f)
    }
}
