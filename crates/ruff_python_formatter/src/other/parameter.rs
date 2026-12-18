use ruff_formatter::write;
use ruff_python_ast::{Parameter, ParameterKind};

use crate::comments::{leading_comments, trailing_comments};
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
            write!(f, [spacing, token("=")])?;

            // Comments on the parameter require a line break after `=`. Comments
            // inside the default's parentheses are formatted with the expression.
            // ```python
            // def f(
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
                spacing.fmt(f)?;
            } else {
                // Keep end-of-line comments next to `=`. Once a comment starts
                // its own line, format it and all following comments above the default.
                let (trailing, leading) = dangling.split_at(
                    dangling
                        .iter()
                        .position(|comment| comment.line_position().is_own_line())
                        .unwrap_or(dangling.len()),
                );
                write!(
                    f,
                    [
                        trailing_comments(trailing),
                        hard_line_break(),
                        leading_comments(leading)
                    ]
                )?;
            }

            default.format().fmt(f)?;
        }

        Ok(())
    }
}
