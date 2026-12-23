use ruff_formatter::write;
use ruff_python_ast::{TypeParam, TypeParamKind};

use crate::prelude::*;

#[derive(Default)]
pub struct FormatTypeParam;

impl FormatNodeRule<TypeParam> for FormatTypeParam {
    fn fmt_fields(&self, item: &TypeParam, f: &mut PyFormatter) -> FormatResult<()> {
        let TypeParam {
            range: _,
            node_index: _,
            kind,
            name,
            bound,
            default,
        } = item;

        match kind {
            TypeParamKind::TypeVar => {}
            TypeParamKind::TypeVarTuple => token("*").fmt(f)?,
            TypeParamKind::ParamSpec => token("**").fmt(f)?,
        }
        name.format().fmt(f)?;
        if let Some(bound) = bound {
            write!(f, [token(":"), space(), bound.format()])?;
        }
        if let Some(default) = default {
            write!(f, [space(), token("="), space(), default.format()])?;
        }
        Ok(())
    }
}
