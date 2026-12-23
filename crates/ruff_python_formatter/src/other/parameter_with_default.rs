use ruff_formatter::write;
use ruff_python_ast::ParameterWithDefault;

use crate::comments::trailing_comments;
use crate::prelude::*;

#[derive(Default)]
pub struct FormatParameterWithDefault;

impl FormatNodeRule<ParameterWithDefault> for FormatParameterWithDefault {
    fn fmt_fields(&self, item: &ParameterWithDefault, f: &mut PyFormatter) -> FormatResult<()> {
        let ParameterWithDefault {
            range: _,
            node_index: _,
            parameter,
            default,
        } = item;

        write!(f, [parameter.format()])?;

        if let Some(default) = default {
            let space = parameter.annotation.is_some().then_some(space());
            let comments = f.context().comments().clone();
            if comments.has_trailing(parameter) {
                hard_line_break().fmt(f)?;
            } else {
                space.fmt(f)?;
            }
            token("=").fmt(f)?;
            let dangling = comments.dangling(item);
            if dangling.is_empty() {
                space.fmt(f)?;
            } else {
                write!(f, [trailing_comments(dangling), hard_line_break()])?;
            }
            default.format().fmt(f)?;
        }

        Ok(())
    }
}
