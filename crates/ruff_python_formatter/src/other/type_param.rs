use ruff_formatter::write;
use ruff_python_ast::{TypeParam, TypeParamKind};

use crate::prelude::*;

#[derive(Default)]
pub struct FormatTypeParam;

impl FormatNodeRule<ruff_python_ast::kind::TypeParam> for FormatTypeParam {
    fn fmt_fields(&self, item: TypeParam<'_>, f: &mut PyFormatter) -> FormatResult<()> {
        let ruff_python_ast::TypeParamFields {
            kind,
            name,
            bound,
            default,
            node: _,
        } = item.fields();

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
