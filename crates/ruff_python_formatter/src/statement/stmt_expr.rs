use ruff_python_ast as ast;
use ruff_python_ast::{Expr, Operator, StmtExpr};

use crate::expression::maybe_parenthesize_expression;
use crate::expression::parentheses::Parenthesize;
use crate::prelude::*;
use crate::preview::{
    is_remove_redundant_top_level_parentheses_enabled,
    is_split_standalone_boolean_expressions_enabled,
};
use crate::statement::trailing_semicolon;

#[derive(Default)]
pub struct FormatStmtExpr;

impl FormatNodeRule<StmtExpr> for FormatStmtExpr {
    fn fmt_fields(&self, item: &StmtExpr, f: &mut PyFormatter) -> FormatResult<()> {
        let StmtExpr { value, .. } = item;

        // A named expression always needs parentheses as a statement.
        if is_remove_redundant_top_level_parentheses_enabled(f.context())
            && !value.is_named_expr()
            && f.context()
                .is_expression_parenthesized(value.as_ref().into())
            // A comment between `yield` and `(value)` would turn the value into a
            // separate statement if we dropped the surrounding parentheses.
            && !f.context().comments().contains_comments(value.as_ref().into())
        {
            // `await` can wrap its operand, and unary operators always wrap
            // powers. Let the operand split the same way as it would without
            // the outer parentheses, including on subsequent formatting passes.
            let parenthesize = if value.is_await_expr() || value.is_unary_op_expr() {
                Parenthesize::IfRequired
            } else {
                Parenthesize::IfBreaks
            };
            maybe_parenthesize_expression(value, item, parenthesize).fmt(f)?;
        } else if is_arithmetic_like(value)
            || (value.is_bool_op_expr()
                && is_split_standalone_boolean_expressions_enabled(f.context()))
        {
            maybe_parenthesize_expression(value, item, Parenthesize::Optional).fmt(f)?;
        } else {
            value.format().fmt(f)?;
        }

        if f.options().source_type().is_ipynb()
            && f.context().node_level().is_last_top_level_statement()
            && trailing_semicolon(item.into(), f.context().source()).is_some()
        {
            token(";").fmt(f)?;
        }

        Ok(())
    }
}

const fn is_arithmetic_like(expression: &Expr) -> bool {
    matches!(
        expression,
        Expr::BinOp(ast::ExprBinOp {
            op: Operator::BitOr
                | Operator::BitXor
                | Operator::LShift
                | Operator::RShift
                | Operator::Add
                | Operator::Sub,
            ..
        })
    )
}
