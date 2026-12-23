use ruff_db::parsed::parsed_module;
use ruff_db::source::source_text;
use ruff_diagnostics::{Edit, Fix};
use ruff_python_ast::token::Tokens;
use ruff_python_trivia::indentation_at_offset;
use ruff_source_file::LineRanges;
use ruff_text_size::{Ranged, TextLen, TextRange, TextSize};
use std::fmt::Write as _;

use crate::lint::LintId;
use crate::suppression::{
    Suppression, SuppressionContext, SuppressionKind, SuppressionTarget, UNUSED_IGNORE_COMMENT,
    UNUSED_TYPE_IGNORE_COMMENT, select_preferred_suppression,
};

/// Report unused `ty: ignore` and `type: ignore` comments after all other
/// lints have recorded their suppressions.
///
/// Skip this check if both [`UNUSED_IGNORE_COMMENT`] and
/// [`UNUSED_TYPE_IGNORE_COMMENT`] are disabled.
pub(super) fn check_unused_suppressions(context: &SuppressionContext<'_, '_>) {
    let lints = context.lints;
    if lints.is_lint_disabled(&UNUSED_IGNORE_COMMENT)
        && lints.is_lint_disabled(&UNUSED_TYPE_IGNORE_COMMENT)
    {
        return;
    }

    let used = lints.used_suppressions();

    let all = context.suppressions;
    let mut unused = Vec::with_capacity(
        all.file
            .len()
            .saturating_add(all.inline.len())
            .saturating_sub(used.len()),
    );

    // Collect all suppressions that are unused after type-checking.
    for suppression in all.iter() {
        if used.contains(suppression.id()) {
            continue;
        }

        // `unused-ignore-comment` diagnostics can only be suppressed by specifying a
        // code. This is necessary because every `type: ignore` would implicitly also
        // suppress its own unused-ignore-comment diagnostic.
        // An `unused-ignore-comment` suppression can't ignore itself. It can only ignore other
        // suppressions, so exclude the suppression whose diagnostic we're checking.
        if let Some(unused_suppression) = select_preferred_suppression(
            all.lint_suppressions(suppression.range, LintId::of(&UNUSED_IGNORE_COMMENT))
                .filter(|candidate| {
                    candidate.target.is_lint() && candidate.id() != suppression.id()
                }),
            suppression.range,
        ) {
            used.mark_used(unused_suppression.id());
            continue;
        }

        unused.push(suppression);
    }

    let mut unused_iter = unused
        .iter()
        .filter(|suppression| {
            // This looks silly but it's necessary to check again if a `unused-ignore-comment` is indeed unused
            // in case the "unused" directive comes after it:
            // ```py
            // a = 10 / 2  # ty: ignore[unused-ignore-comment, division-by-zero]
            // ```
            !used.contains(suppression.id())
        })
        .peekable();

    if unused_iter.peek().is_none() {
        return;
    }

    let source = source_text(lints.db, lints.file);
    let parsed = parsed_module(lints.db, lints.python_file()).load(lints.db);

    while let Some(suppression) = unused_iter.next() {
        let unused_lint = match suppression.kind {
            SuppressionKind::Ty => &UNUSED_IGNORE_COMMENT,
            SuppressionKind::TypeIgnore => &UNUSED_TYPE_IGNORE_COMMENT,
        };

        let mut diag = match suppression.target {
            SuppressionTarget::All => {
                let Some(diag) =
                    context.report_lint_skip_suppression(unused_lint, suppression.range)
                else {
                    continue;
                };

                diag.into_diagnostic(format_args!(
                    "Unused blanket `{}` directive",
                    suppression.kind
                ))
            }
            SuppressionTarget::Lint(_) => {
                // A single code in a `ty: ignore[<code1>, <code2>, ...]` directive

                // Is this the first code directly after the `[`?
                let includes_first_code = source[..suppression.range.start().to_usize()]
                    .trim_end()
                    .ends_with('[');

                let mut current = suppression;
                let mut unused_codes = Vec::new();

                // Group successive codes together into a single diagnostic,
                // or report the entire directive if all codes are unused.
                while let Some(next) = unused_iter.peek() {
                    if next.target.is_lint()
                        && next.comment_range == current.comment_range
                        && source[TextRange::new(current.range.end(), next.range.start())]
                            .chars()
                            .all(|c| c.is_whitespace() || c == ',')
                    {
                        unused_codes.push(&source[next.range]);
                        current = *next;
                        unused_iter.next();
                    } else {
                        break;
                    }
                }

                // Is the last suppression code the last code before the closing `]`.
                let includes_last_code = source[current.range.end().to_usize()..]
                    .trim_start()
                    .starts_with(']');

                // If only some codes are unused
                if !includes_first_code || !includes_last_code {
                    let mut codes = format!("'{}'", &source[suppression.range]);
                    for code in &unused_codes {
                        let _ = write!(&mut codes, ", '{code}'");
                    }

                    if let Some(diag) = context.report_lint_skip_suppression(
                        unused_lint,
                        TextRange::new(suppression.range.start(), current.range.end()),
                    ) {
                        let mut diag = diag.into_diagnostic(format_args!(
                            "Unused `{kind}` directive: {codes}",
                            kind = suppression.kind
                        ));

                        diag.primary_annotation_mut()
                            .unwrap()
                            .push_tag(ruff_db::diagnostic::DiagnosticTag::Unnecessary);

                        // Delete everything up to the start of the next code.
                        let trailing_len: TextSize = source[current.range.end().to_usize()..]
                            .chars()
                            .take_while(|c: &char| c.is_whitespace() || *c == ',')
                            .map(TextLen::text_len)
                            .sum();

                        // If we delete the last codes before `]`, ensure we delete any trailing comma
                        let leading_len: TextSize = if includes_last_code {
                            source[..suppression.range.start().to_usize()]
                                .chars()
                                .rev()
                                .take_while(|c: &char| c.is_whitespace() || *c == ',')
                                .map(TextLen::text_len)
                                .sum()
                        } else {
                            TextSize::default()
                        };

                        let fix_range = TextRange::new(
                            suppression.range.start() - leading_len,
                            current.range.end() + trailing_len,
                        );
                        diag.set_fix(Fix::safe_edit(Edit::range_deletion(fix_range)));

                        if unused_codes.is_empty() {
                            diag.help("Remove the unused suppression code");
                        } else {
                            diag.help("Remove the unused suppression codes");
                        }
                    }

                    continue;
                }

                // All codes are unused
                let Some(diag) =
                    context.report_lint_skip_suppression(unused_lint, suppression.comment_range)
                else {
                    continue;
                };

                diag.into_diagnostic(format_args!(
                    "Unused `{kind}` directive",
                    kind = suppression.kind
                ))
            }
            SuppressionTarget::Empty => {
                let Some(diag) =
                    context.report_lint_skip_suppression(unused_lint, suppression.range)
                else {
                    continue;
                };
                diag.into_diagnostic(format_args!(
                    "Unused `{kind}` without a code",
                    kind = suppression.kind
                ))
            }
        };

        diag.primary_annotation_mut()
            .unwrap()
            .push_tag(ruff_db::diagnostic::DiagnosticTag::Unnecessary);
        diag.set_fix(remove_comment_fix(
            suppression,
            &source,
            parsed.tokens(lints.db),
        ));
        diag.help("Remove the unused suppression comment");
    }
}

fn remove_comment_fix(suppression: &Suppression, source: &str, tokens: &Tokens) -> Fix {
    let comment_end = suppression.comment_range.end();
    let comment_start = suppression.comment_range.start();
    let after_comment = &source[comment_end.to_usize()..];

    if !after_comment.starts_with(['\n', '\r']) && !after_comment.is_empty() {
        // For example: `# ty: ignore # fmt: off`
        // Don't remove the trailing whitespace up to the `ty: ignore` comment
        let edit = Edit::range_deletion(suppression.comment_range);

        if indentation_at_offset(comment_start, source).is_some() {
            // Removing `# ty: ignore` from `# ty: ignore # fmt: off` would promote
            // `# fmt: off` to the primary own-line comment.
            return Fix::unsafe_edit(edit);
        }

        return Fix::safe_edit(edit);
    }

    if indentation_at_offset(comment_start, source).is_some() {
        let line = source.full_line_range(comment_start);
        let previous_end = tokens
            .before(comment_start)
            .last()
            .map_or_else(|| source.bom_start_offset(), Ranged::end);

        // Deleting the whole comment line here would change the value of `x` to 3.
        //
        //     x = 1 \
        //         # ty: ignore[invalid-assignment]
        //     +2
        //
        // The lexer skips the backslash and its newline, so the token before the
        // comment is `1`. Delete from the end of `1` and keep the newline before `+2`.
        if previous_end < line.start() {
            return Fix::safe_edit(Edit::deletion(previous_end, comment_end));
        }

        return Fix::safe_edit(Edit::range_deletion(line));
    }

    // Remove any leading whitespace before the comment
    // to avoid unnecessary trailing whitespace once the comment is removed
    let before_comment = &source[..comment_start.to_usize()];

    let mut leading_len = TextSize::default();

    for c in before_comment.chars().rev() {
        match c {
            '\n' | '\r' => break,
            c if c.is_whitespace() => leading_len += c.text_len(),
            _ => break,
        }
    }

    Fix::safe_edit(Edit::range_deletion(TextRange::new(
        comment_start - leading_len,
        comment_end,
    )))
}
