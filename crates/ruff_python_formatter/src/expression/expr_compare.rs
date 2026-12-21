use ruff_formatter::{FormatOwnedWithRule, FormatRefWithRule};
use ruff_python_ast::{AnyNodeRef, CmpOp, Expr, ExprCompare, ExprUnaryOp, StringLike, UnaryOp};

use crate::expression::binary_like::BinaryLike;
use crate::expression::parentheses::{NeedsParentheses, OptionalParentheses};
use crate::expression::{OwnParentheses, has_own_parentheses, has_parentheses};
use crate::prelude::*;
use crate::preview::is_remove_redundant_comparison_parentheses_enabled;
use crate::string::StringLikeExtensions;

#[derive(Default)]
pub struct FormatExprCompare;

impl FormatNodeRule<ExprCompare> for FormatExprCompare {
    #[inline]
    fn fmt_fields(&self, item: &ExprCompare, f: &mut PyFormatter) -> FormatResult<()> {
        BinaryLike::Compare(item).fmt(f)
    }
}

impl NeedsParentheses for ExprCompare {
    fn needs_parentheses(
        &self,
        parent: AnyNodeRef,
        context: &PyFormatContext,
    ) -> OptionalParentheses {
        if parent.is_expr_await() {
            OptionalParentheses::Always
        } else if let Ok(string) = StringLike::try_from(self.first_operand()) {
            // Multiline strings are guaranteed to never fit, avoid adding unnecessary parentheses
            if !string.is_implicit_concatenated()
                && string.is_multiline(context)
                && !context.comments().has(string)
                && comparison_operand_parentheses(self.second_operand(), context).is_some()
                && !context.comments().has(self.second_operand())
            {
                OptionalParentheses::Never
            } else {
                OptionalParentheses::Multiline
            }
        } else {
            OptionalParentheses::Multiline
        }
    }
}

/// Whether to strip the outer parentheses around a direct comparison operand.
pub(super) fn strip_comparison_parentheses(operand: &Expr, context: &PyFormatContext) -> bool {
    if !is_remove_redundant_comparison_parentheses_enabled(context)
        || !context.is_expression_parenthesized(operand.into())
        || context.comments().has_leading(operand)
        || context.comments().has_trailing(operand)
    {
        return false;
    }

    // Keep binary operators grouped even where precedence alone would make
    // the parentheses optional. Nested comparisons must never turn into chains.
    !matches!(
        operand,
        Expr::BinOp(_)
            | Expr::BoolOp(_)
            | Expr::Compare(_)
            | Expr::If(_)
            | Expr::Named(_)
            | Expr::Lambda(_)
            | Expr::Yield(_)
            | Expr::YieldFrom(_)
            | Expr::UnaryOp(ExprUnaryOp {
                op: UnaryOp::Not,
                ..
            })
    ) && !StringLike::try_from(operand).is_ok_and(|string| {
        string.is_implicit_concatenated() && context.comments().contains_comments(operand.into())
    })
}

/// Returns the parentheses that will remain after formatting the comparison.
pub(super) fn comparison_operand_parentheses(
    operand: &Expr,
    context: &PyFormatContext,
) -> Option<OwnParentheses> {
    if strip_comparison_parentheses(operand, context) {
        has_own_parentheses(operand, context)
    } else {
        has_parentheses(operand, context)
    }
}

#[derive(Copy, Clone)]
pub struct FormatCmpOp;

impl<'ast> AsFormat<PyFormatContext<'ast>> for CmpOp {
    type Format<'a> = FormatRefWithRule<'a, CmpOp, FormatCmpOp, PyFormatContext<'ast>>;

    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(self, FormatCmpOp)
    }
}

impl<'ast> IntoFormat<PyFormatContext<'ast>> for CmpOp {
    type Format = FormatOwnedWithRule<CmpOp, FormatCmpOp, PyFormatContext<'ast>>;

    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(self, FormatCmpOp)
    }
}

impl FormatRule<CmpOp, PyFormatContext<'_>> for FormatCmpOp {
    fn fmt(&self, item: &CmpOp, f: &mut PyFormatter) -> FormatResult<()> {
        let operator = match item {
            CmpOp::Eq => "==",
            CmpOp::NotEq => "!=",
            CmpOp::Lt => "<",
            CmpOp::LtE => "<=",
            CmpOp::Gt => ">",
            CmpOp::GtE => ">=",
            CmpOp::Is => "is",
            CmpOp::IsNot => "is not",
            CmpOp::In => "in",
            CmpOp::NotIn => "not in",
        };

        token(operator).fmt(f)
    }
}
