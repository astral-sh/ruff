//! Placement of new branches in fixes for `match` and `if` statements.

use std::borrow::Cow;
use std::fmt::{Display, Write};

use ruff_db::source::source_text;
use ruff_diagnostics::Edit;
use ruff_python_ast::token::{TokenKind, Tokens};
use ruff_python_trivia::leading_indentation;
use ruff_source_file::{LineRanges, UniversalNewlineIterator, find_newline};
use ruff_text_size::{Ranged, TextRange, TextSize};

use crate::types::context::InferContext;

/// Return an edit to add branches after the last `case` or `elif` and its trailing body comments.
///
/// Supply headers without colons and a single statement to use as the body of each branch.
/// Return `None` if we can't determine the indentation of the last branch.
pub(in crate::types) fn append_branches(
    context: &InferContext,
    last_branch: impl Ranged,
    headers: impl IntoIterator<Item = impl Display>,
    statement: impl Display,
) -> Option<Edit> {
    let db = context.db();
    let source = source_text(db, context.file());
    let tokens = context.module().tokens(db);
    let previous = tokens
        .before(last_branch.start())
        .iter()
        .rev()
        .find(|token| !matches!(token.kind(), TokenKind::Indent | TokenKind::Dedent))?;
    if !previous.kind().is_any_newline() {
        return None;
    }
    let indentation =
        logical_indentation(&source[TextRange::new(previous.end(), last_branch.start())]);

    // A body on the same logical line as its header has no indent token, even if
    // a backslash moves its first statement onto another physical line. With no indent
    // token to copy, use the file's indentation style to indent one level past the header.
    let body_indentation = tokens
        .in_range(last_branch.range())
        .iter()
        .find(|token| token.kind() == TokenKind::Indent)
        .map(|token| Cow::Borrowed(logical_indentation(&source[token.range()])))
        .unwrap_or_else(|| {
            Cow::Owned(format!("{indentation}{}", context.importer().indentation()))
        });

    let line_ending = find_newline(&source)
        .map_or_default(|(_, ending)| ending)
        .as_str();
    let mut end = logical_line_end(&source, tokens, last_branch.end());

    // Keep trailing body comments with the branch, including those after a nested statement.
    for line in UniversalNewlineIterator::with_offset(&source[usize::from(end)..], end) {
        if line.trim().is_empty() {
            continue;
        }
        if line.starts_with(&*body_indentation) && line.trim_start().starts_with('#') {
            end = line.full_end();
        } else {
            break;
        }
    }

    let mut insertion = String::new();
    if source.line_start(end) != end {
        insertion.push_str(line_ending);
    }
    for header in headers {
        write!(
            insertion,
            "{indentation}{header}:{line_ending}{body_indentation}{statement}{line_ending}"
        )
        .ok()?;
    }
    Some(Edit::insertion(insertion, end))
}

/// Return the indentation of a logical line given the text before its first token.
/// Skip continuations at column zero, since the next physical line then determines the indentation.
fn logical_indentation(prefix: &str) -> &str {
    leading_indentation(prefix.trim_start_matches(['\\', '\r', '\n']))
}

/// Return the end of the logical line containing `offset`, including its newline if present.
/// A trailing backslash can extend the line beyond its last AST node's physical line.
///
/// # Panics
///
/// Panics if `offset` lies inside a token.
pub(in crate::types) fn logical_line_end(
    source: &str,
    tokens: &Tokens,
    offset: TextSize,
) -> TextSize {
    tokens
        .after(offset)
        .iter()
        .find(|token| token.kind() == TokenKind::Newline)
        .map_or_else(|| source.full_line_end(offset), Ranged::end)
}
