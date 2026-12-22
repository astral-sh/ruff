use ruff_formatter::FormatContext;
use ruff_python_ast as ast;
use ruff_python_ast::{Expr, Operator, StmtExpr};
use ruff_text_size::Ranged;

use crate::builders::parenthesize_if_expands;
use crate::context::NodeLevel;
use crate::expression::maybe_parenthesize_expression;
use crate::expression::parentheses::{Parentheses, Parenthesize};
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

        if is_remove_redundant_top_level_parentheses_enabled(context)
            && context.is_expression_parenthesized(value.into())
            && can_remove_parentheses(item, context)
        {
            let inner = value.format().with_options(Parentheses::Never);
            match value {
                // Collections and generators can split inside their own delimiters.
                Expr::Tuple(_)
                | Expr::Generator(_)
                | Expr::List(_)
                | Expr::ListComp(_)
                | Expr::Set(_)
                | Expr::SetComp(_)
                | Expr::Dict(_)
                | Expr::DictComp(_) => inner.fmt(f),
                // A yielded tuple adds its own parentheses when it splits.
                Expr::Yield(expr) if expr.value.as_deref().is_some_and(Expr::is_tuple_expr) => {
                    inner.fmt(f)
                }
                // Keep the outer pair whenever the expression expands. If we base this
                // decision on parentheses around an operand, it can change on the second
                // pass, e.g. after we format `-x**y` as `-(x**y)`.
                _ => parenthesize_if_expands(&inner).fmt(f),
            }?;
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

fn can_remove_parentheses(statement: &StmtExpr, context: &PyFormatContext) -> bool {
    // A standalone assignment expression requires parentheses.
    if statement.value.is_named_expr() {
        return false;
    }

    // IPython can interpret a bare name as a command. For example, `(exit)` displays
    // the object, but `exit` calls it.
    if context.options().source_type().is_ipynb()
        && matches!(context.node_level(), NodeLevel::TopLevel(_))
    {
        return false;
    }

    // Check the whole statement so we catch comments just inside the parentheses.
    // For example, dropping the parentheses here would turn `value` into a separate statement.
    //
    // ```py
    // (
    //     yield  # comment
    //     value
    // )
    // ```
    context
        .trivia()
        .comments()
        .comments_in_range(statement.range())
        .is_empty()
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
