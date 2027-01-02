use ruff_formatter::write;
use ruff_python_ast::AnyNodeRef;
use ruff_python_ast::ExprDictComp;
use ruff_text_size::Ranged;

use crate::comments::dangling_comments;
use crate::expression::parentheses::{NeedsParentheses, OptionalParentheses, parenthesized};
use crate::other::comprehension::group_comprehension;
use crate::prelude::*;

#[derive(Default)]
pub struct FormatExprDictComp;

impl FormatNodeRule<ExprDictComp> for FormatExprDictComp {
    fn fmt_fields(&self, item: &ExprDictComp, f: &mut PyFormatter) -> FormatResult<()> {
        let ExprDictComp {
            range: _,
            node_index: _,
            key,
            value,
            generators,
        } = item;

        let comments = f.context().comments().clone();
        let dangling = comments.dangling(item);

        // Dangling comments can either appear after the open bracket, or around the key-value
        // pairs:
        // ```python
        // {  # open_parenthesis_comments
        //     x:  # key_value_comments
        //     y
        //     for (x, y) in z
        // }
        // ```
        let first_expression = key.as_deref().unwrap_or(value);
        let (open_parenthesis_comments, key_value_comments) = dangling
            .split_at(dangling.partition_point(|comment| comment.end() < first_expression.start()));

        write!(
            f,
            [parenthesized(
                "{",
                &group_comprehension(
                    key.as_deref(),
                    &format_with(|f| {
                        if let Some(key) = key {
                            write!(f, [group(&key.format()), token(":")])?;

                            if key_value_comments.is_empty() {
                                space().fmt(f)?;
                            } else {
                                dangling_comments(key_value_comments).fmt(f)?;
                            }
                        } else {
                            write!(f, [token("**")])?;
                            if let Some(first) = comments.leading(value.as_ref()).first() {
                                if first.line_position().is_own_line() {
                                    hard_line_break().fmt(f)?;
                                } else {
                                    write!(f, [space(), space()])?;
                                }
                            }
                        }

                        write!(f, [value.format(), soft_line_break_or_space()])?;

                        f.join_with(soft_line_break_or_space())
                            .entries(generators.iter().formatted())
                            .finish()
                    })
                ),
                "}"
            )
            .with_dangling_comments(open_parenthesis_comments)]
        )
    }
}

impl NeedsParentheses for ExprDictComp {
    fn needs_parentheses(
        &self,
        _parent: AnyNodeRef,
        _context: &PyFormatContext,
    ) -> OptionalParentheses {
        OptionalParentheses::Never
    }
}
