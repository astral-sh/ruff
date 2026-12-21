use ruff_formatter::{Buffer, FormatResult, format_args, write};
use ruff_python_ast::token::parentheses_iterator;
use ruff_python_ast::{Comprehension, Expr, StringLike};
use ruff_text_size::Ranged;

use crate::builders::{parenthesize_if_expands, parenthesize_if_fits_on_own_line};
use crate::comments::{leading_comments, leading_node_comments, trailing_comments};
use crate::expression::expr_tuple::TupleParentheses;
use crate::expression::parentheses::{NeedsParentheses, OptionalParentheses, Parentheses};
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
                format_with(|f: &mut PyFormatter| {
                    // Keep an end-of-line comment attached to `in` when the
                    // iterable acquires its own parentheses.
                    if !trailing_in_comments.is_empty()
                        && is_wrap_comprehension_in_enabled(f.context())
                    {
                        hard_line_break().fmt(f)
                    } else {
                        Spacer {
                            expression: iter,
                            preserve_parentheses: true,
                        }
                        .fmt(f)
                    }
                }),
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
        let iter = &self.0.iter;
        let context = f.context();

        // The grammar after `in` requires a disjunction. In particular, dropping the
        // parentheses in `[x for x in (lambda: items) if x]` would change how `if` parses.
        if !is_wrap_comprehension_in_enabled(context)
            || matches!(iter, Expr::If(_) | Expr::Lambda(_) | Expr::Named(_))
        {
            return iter.format().fmt(f);
        }

        let bare = iter.format().with_options(Parentheses::Never);
        match iter.needs_parentheses(self.0.into(), context) {
            OptionalParentheses::Always | OptionalParentheses::Never => iter.format().fmt(f),
            // Keep explicit grouping around operators even when the iterable fits.
            OptionalParentheses::Multiline
                if context.is_expression_parenthesized(iter.into())
                    && StringLike::try_from(iter).is_err() =>
            {
                iter.format().fmt(f)
            }
            _ if context.comments().has_leading(iter) || context.comments().has_trailing(iter) => {
                if let Some(range) =
                    parentheses_iterator(iter.into(), None, context.tokens()).last()
                    && context
                        .comments()
                        .leading_trailing(iter)
                        .any(|comment| range.contains_range(comment.range()))
                {
                    iter.format().fmt(f)
                } else {
                    bare.fmt(f)
                }
            }
            // An implicit concatenation may format as one literal. Apply the
            // same wrapping rules that will apply to that literal.
            OptionalParentheses::BestFit if StringLike::try_from(iter).is_ok() => {
                parenthesize_if_expands(&bare).fmt(f)
            }
            OptionalParentheses::Multiline => parenthesize_if_expands(&bare).fmt(f),
            // Don't split after `in` if the iterable is still too wide on its own.
            OptionalParentheses::BestFit => parenthesize_if_fits_on_own_line(&bare).fmt(f),
        }
    }
}

struct ExprTupleWithoutParentheses<'a>(&'a Expr);

impl Format<PyFormatContext<'_>> for ExprTupleWithoutParentheses<'_> {
    fn fmt(&self, f: &mut PyFormatter) -> FormatResult<()> {
        match self.0 {
            Expr::Tuple(tuple)
                if tuple.parenthesized
                    && is_wrap_comprehension_in_enabled(f.context())
                    && (f.context().comments().has_leading(tuple)
                        || f.context().comments().has_trailing(tuple)) =>
            {
                self.0.format().fmt(f)
            }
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
