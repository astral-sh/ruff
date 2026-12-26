use ruff_formatter::write;
use ruff_python_ast::{Pattern, PatternArguments, PatternOrKeyword};
use ruff_python_trivia::{SimpleTokenKind, SimpleTokenizer};
use ruff_text_size::{Ranged, TextRange, TextSize};

use crate::expression::parentheses::{Parentheses, empty_parenthesized, parenthesized};
use crate::prelude::*;

#[derive(Default)]
pub struct FormatPatternArguments;

impl FormatNodeRule<ruff_python_ast::kind::PatternArguments> for FormatPatternArguments {
    fn fmt_fields(&self, arguments: PatternArguments<'_>, f: &mut PyFormatter) -> FormatResult<()> {
        // If there are no arguments, all comments are dangling:
        // ```python
        // case Point2D(  # dangling
        //     # dangling
        // )
        // ```
        if arguments.items().is_empty() {
            let comments = f.context().comments().clone();
            let dangling = comments.dangling(arguments);
            return write!(f, [empty_parenthesized("(", dangling, ")")]);
        }

        let all_arguments = format_with(|f: &mut PyFormatter| {
            let source = f.context().source();
            let mut joiner = f.join_comma_separated(arguments.end());
            match arguments.items().as_array() {
                Some([PatternOrKeyword::Pattern(pattern)]) => {
                    let parentheses =
                        if is_single_argument_parenthesized(pattern, arguments.end(), source) {
                            Parentheses::Always
                        } else {
                            // Note: no need to handle opening-parenthesis comments, since
                            // an opening-parenthesis comment implies that the argument is
                            // parenthesized.
                            Parentheses::Never
                        };
                    joiner.entry(&pattern, &pattern.format().with_options(parentheses));
                }
                _ => {
                    for argument in arguments.items() {
                        match argument {
                            PatternOrKeyword::Pattern(pattern) => {
                                joiner.entry(
                                    &pattern,
                                    &pattern.format().with_options(Parentheses::Preserve),
                                );
                            }
                            PatternOrKeyword::Keyword(keyword) => {
                                joiner.entry(&keyword, &keyword.format());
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
        // case Point2D(  # dangling
        //     ...
        // )
        // ```
        let comments = f.context().comments().clone();
        let dangling_comments = comments.dangling(arguments);

        write!(
            f,
            [parenthesized("(", &group(&all_arguments), ")")
                .with_dangling_comments(dangling_comments)]
        )
    }
}

/// Returns `true` if the pattern (which is the only argument to a
/// [`PatternMatchClass`](ruff_python_ast::PatternMatchClass)) is parenthesized.
/// Used to avoid falsely assuming that `x` is parenthesized in cases like:
/// ```python
/// case Point2D(x): ...
/// ```
fn is_single_argument_parenthesized(
    pattern: Pattern<'_>,
    call_end: TextSize,
    source: &str,
) -> bool {
    let mut has_seen_r_paren = false;
    for token in SimpleTokenizer::new(source, TextRange::new(pattern.end(), call_end)).skip_trivia()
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
