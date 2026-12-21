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
        let value = item.value.as_ref();
        let context = f.context();

        // In preview, try removing unnecessary parentheses around expression statements without
        // nested comments. A comment between `yield` and its value, for example, could turn the
        // value into a separate statement without parentheses:
        //
        // ```py
        // (
        // yield  # comment
        // value
        // )
        // ```
        //
        // Also preserve parentheses for unary expressions, which can be surprisingly tricky to
        // remove. For example, with a line width of 14, formatting:
        //
        // ```py
        // (-first ** second)
        // ```
        //
        // Could first produce:
        //
        // ```py
        // (
        //     -(
        //         first
        //         **second
        //     )
        // )
        // ```
        //
        // By the time we add parentheses around `first ** second`, we've already
        // decided to keep the outer parentheses. On the second pass, we'd see that
        // the operand is already parenthesized and remove the outer pair.
        //
        // Named expressions, `yield`, and `await` also need special handling but are more
        // straightforward and fit into their `needs_parentheses` implementations.
        if is_remove_redundant_top_level_parentheses_enabled(context)
            && !value.is_unary_op_expr()
            && context.is_expression_parenthesized(value.into())
            && !context.comments().contains_comments(value.into())
        {
            maybe_parenthesize_expression(value, item, Parenthesize::IfBreaks).fmt(f)?;
        } else if is_arithmetic_like(value)
            || (value.is_bool_op_expr() && is_split_standalone_boolean_expressions_enabled(context))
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
