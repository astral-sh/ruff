use ruff_formatter::{Buffer, FormatResult, format_args, write};
use ruff_python_ast::helpers::is_dotted_name;
use ruff_python_ast::token::{TokenKind, parentheses_iterator};
use ruff_python_ast::{Comprehension, Expr};
use ruff_text_size::Ranged;

use crate::comments::{leading_comments, leading_node_comments, trailing_comments};
use crate::expression::expr_tuple::TupleParentheses;
use crate::expression::parentheses::Parentheses;
use crate::prelude::*;
use crate::preview::{
    is_keep_commented_expressions_together_enabled, is_wrap_comprehension_in_enabled,
};

#[derive(Default)]
pub struct FormatComprehension;

impl FormatNodeRule<Comprehension> for FormatComprehension {
    fn fmt_fields(&self, item: &Comprehension, f: &mut PyFormatter) -> FormatResult<()> {
        struct Spacer<'a> {
            expression: &'a Expr,
            preserve_parentheses: bool,
        }

        impl Format<PyFormatContext<'_>> for Spacer<'_> {
            fn fmt(&self, f: &mut PyFormatter) -> FormatResult<()> {
                let Some(first) = f.context().comments().leading(self.expression).first() else {
                    return space().fmt(f);
                };

                // Break before a leading comment unless it will be rendered inside
                // the parentheses. In that case, keep the `(` next to the keyword:
                // ```python
                // [
                //     x for x in (
                //         # comment
                //         items
                //     )
                // ]
                // ```
                let inside_parentheses = self.preserve_parentheses
                    && parentheses_iterator(self.expression.into(), None, f.context().tokens())
                        .last()
                        .is_some_and(|range| range.start() < first.start());

                if inside_parentheses {
                    space().fmt(f)
                } else {
                    soft_line_break_or_space().fmt(f)
                }
            }
        }

        let Comprehension {
            range: _,
            node_index: _,
            target,
            iter,
            ifs,
            is_async,
        } = item;

        if *is_async {
            write!(f, [token("async"), space()])?;
        }

        let comments = f.context().comments().clone();
        let dangling_item_comments = comments.dangling(item);
        let (before_target_comments, dangling_comments) = dangling_item_comments.split_at(
            dangling_item_comments.partition_point(|comment| comment.end() < target.start()),
        );

        let (in_comments, dangling_if_comments) = dangling_comments
            .split_at(dangling_comments.partition_point(|comment| comment.start() < iter.start()));
        // `handle_comprehension_comment` leaves own-line comments before `in` and
        // end-of-line comments after it. Other comments belong to the operands.
        let (before_in_comments, trailing_in_comments) = in_comments
            .split_at(in_comments.partition_point(|comment| comment.line_position().is_own_line()));

        let in_spacer = format_with(|f| {
            if before_in_comments.is_empty() {
                space().fmt(f)
            } else {
                soft_line_break_or_space().fmt(f)
            }
        });

        write!(
            f,
            [
                token("for"),
                trailing_comments(before_target_comments),
                Spacer {
                    expression: target,
                    preserve_parentheses: !target.is_tuple_expr()
                },
                ExprTupleWithoutParentheses(target),
                in_spacer,
                leading_comments(before_in_comments),
                token("in"),
                trailing_comments(trailing_in_comments),
                Spacer {
                    expression: iter,
                    preserve_parentheses: true
                },
                FormatIterable(item),
            ]
        )?;

        if !ifs.is_empty() {
            let joined = format_with(|f| {
                let mut joiner = f.join_with(soft_line_break_or_space());
                let mut dangling_if_comments = dangling_if_comments;

                for if_case in ifs {
                    let (if_comments, rest) = dangling_if_comments.split_at(
                        dangling_if_comments
                            .partition_point(|comment| comment.start() < if_case.start()),
                    );

                    let (own_line_if_comments, end_of_line_if_comments) = if_comments.split_at(
                        if_comments
                            .partition_point(|comment| comment.line_position().is_own_line()),
                    );

                    joiner.entry(&format_args!(
                        leading_comments(own_line_if_comments),
                        token("if"),
                        trailing_comments(end_of_line_if_comments),
                        Spacer {
                            expression: if_case,
                            preserve_parentheses: true
                        },
                        if_case.format(),
                    ));

                    dangling_if_comments = rest;
                }

                debug_assert!(dangling_if_comments.is_empty());

                joiner.finish()
            });

            write!(f, [soft_line_break_or_space(), joined])?;
        }
        Ok(())
    }
}

struct FormatIterable<'a>(&'a Comprehension);

impl Format<PyFormatContext<'_>> for FormatIterable<'_> {
    fn fmt(&self, f: &mut PyFormatter) -> FormatResult<()> {
        let item = self.0;
        let iter = &item.iter;
        let context = f.context();

        // A dotted name can't break before the opening bracket of a call or subscript.
        // Leave more complex expressions, such as fluent chains, to their own layout.
        let name = match iter {
            Expr::Call(call) => call.func.as_ref(),
            Expr::Subscript(subscript) => subscript.value.as_ref(),
            _ => iter,
        };
        if !is_wrap_comprehension_in_enabled(context) || !is_dotted_name(name) {
            return iter.format().fmt(f);
        }

        let comments = context.trivia().comments();
        if !comments.is_empty() {
            // A target comment can move to the end of the clause, and a trailing
            // comma can move before a comment after the generator's closing parenthesis.
            // Check both positions so the next pass makes the same choice.
            let has_trailing_comment = context
                .tokens()
                .after(item.end())
                .iter()
                .find(|token| {
                    !matches!(
                        token.kind(),
                        TokenKind::Rpar | TokenKind::Comma | TokenKind::NonLogicalNewline
                    )
                })
                .is_some_and(|token| token.kind().is_comment());
            if comments.intersects(item.range()) || has_trailing_comment {
                return iter.format().fmt(f);
            }
        }

        // Reconsider even existing parentheses so that enclosing expressions measure
        // the same way before and after a nested iterable acquires parentheses.
        let iterable = iter.format().with_options(Parentheses::Never);

        // `best_fit_parenthesize` can introduce hard line breaks in a replacement field.
        if context
            .interpolated_string_state()
            .can_contain_line_breaks()
            == Some(false)
        {
            return iterable.fmt(f);
        }

        // A name has no internal breakpoints.
        if iter.is_name_expr() {
            return best_fit_parenthesize(&iterable).fmt(f);
        }

        let iterable = iterable.memoized();
        if iterable.inspect(f)?.will_break() {
            // A magic trailing comma must still expand the enclosing comprehension.
            expand_parent().fmt(f)?;
        }

        // Try the whole comprehension flat first. If it breaks, the forced group
        // lets us measure up to the first break inside the iterable. This way
        // `for x in f(...)` splits inside the call whenever `for x in f(` fits.
        best_fitting![
            iterable,
            best_fit_parenthesize(&group(&iterable).should_expand(true))
        ]
        .fmt(f)
    }
}

struct ExprTupleWithoutParentheses<'a>(&'a Expr);

impl Format<PyFormatContext<'_>> for ExprTupleWithoutParentheses<'_> {
    fn fmt(&self, f: &mut PyFormatter) -> FormatResult<()> {
        match self.0 {
            Expr::Tuple(expr_tuple) => expr_tuple
                .format()
                .with_options(TupleParentheses::Never)
                .fmt(f),
            other => other.format().fmt(f),
        }
    }
}

/// Groups the comprehension body separately from any comments before its first expression.
/// For a dictionary unpacking, the body starts with `**` and has no leading expression.
pub(crate) fn group_comprehension<'ast, T>(
    first: Option<&Expr>,
    content: &T,
) -> impl Format<PyFormatContext<'ast>>
where
    T: Format<PyFormatContext<'ast>>,
{
    format_with(move |f: &mut PyFormatter| {
        if let Some(first) = first
            && is_keep_commented_expressions_together_enabled(f.context())
            && f.context().comments().has_leading(first)
            && !f.context().is_expression_parenthesized(first.into())
        {
            leading_node_comments(first).fmt(f)?;
        }
        group(content).fmt(f)
    })
}
