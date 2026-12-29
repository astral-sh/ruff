use ruff_formatter::{FormatError, write};
use ruff_python_ast::token::TokenKind;
use ruff_python_ast::{Parameter, ParameterKind};
use ruff_text_size::{Ranged, TextRange};

use crate::comments::trailing_comments;
use crate::prelude::*;

#[derive(Default)]
pub struct FormatParameter;

impl FormatNodeRule<Parameter> for FormatParameter {
    fn fmt_fields(&self, item: &Parameter, f: &mut PyFormatter) -> FormatResult<()> {
        let Parameter {
            range: _,
            node_index: _,
            kind,
            name,
            annotation,
            default,
        } = item;

        match kind {
            ParameterKind::Vararg => token("*").fmt(f)?,
            ParameterKind::Kwarg => token("**").fmt(f)?,
            ParameterKind::PositionalOnly
            | ParameterKind::PositionalOrKeyword
            | ParameterKind::KeywordOnly => {}
        }

        name.format().fmt(f)?;

        if let Some(annotation) = annotation.as_deref() {
            token(":").fmt(f)?;

            if f.context().comments().has_leading(annotation)
                && !f.context().is_expression_parenthesized(annotation.into())
            {
                hard_line_break().fmt(f)?;
            } else {
                space().fmt(f)?;
            }

            annotation.format().fmt(f)?;
        }

        if let Some(default) = default {
            let spacing = annotation.is_some().then_some(space());

            // Keep parameter comments on their original side of `=`. Comments
            // inside the default's parentheses are formatted with the expression.
            // ```python
            // def f(
            //     x
            //     # before the equals sign
            //     =1,
            //     a =  # end-of-line comment
            //     1,
            //     b =
            //     # own-line comment
            //     2,
            //     c = (  # end-of-line comment inside parentheses
            //         3
            //     ),
            //     d = (
            //         # own-line comment inside parentheses
            //         4
            //     ),
            // ): ...
            // ```
            let comments = f.context().comments().clone();
            let dangling = comments.dangling(item);
            if dangling.is_empty() {
                write!(f, [spacing, token("="), spacing])?;
            } else {
                // Both sides of `=` belong to the same parameter. Split at the token
                // so that an `=` inside a comment cannot change the comment order.
                let start = item.annotation().map_or(name.end(), Ranged::end);
                let equal = f
                    .context()
                    .tokens()
                    .in_range(TextRange::new(start, default.start()))
                    .iter()
                    .find(|token| token.kind() == TokenKind::Equal)
                    .ok_or(FormatError::syntax_error(
                        "Expected `=` before the parameter default",
                    ))?;
                let (before, after) = dangling
                    .split_at(dangling.partition_point(|comment| comment.end() <= equal.start()));

                if before.is_empty() {
                    spacing.fmt(f)?;
                } else {
                    write!(f, [trailing_comments(before), hard_line_break()])?;
                }
                token("=").fmt(f)?;
                if after.is_empty() {
                    spacing.fmt(f)?;
                } else {
                    write!(f, [trailing_comments(after), hard_line_break()])?;
                }
            }

            default.format().fmt(f)?;
        }

        Ok(())
    }
}
