use itertools::Itertools;
use ruff_macros::{ViolationMetadata, derive_message_formats};
use ruff_python_index::Indexer;
use ruff_python_trivia::PragmaComment;
use ruff_source_file::UniversalNewlines;
use ruff_text_size::{TextLen, TextRange, TextSize};

use crate::checkers::ast::LintContext;
use crate::codes::Category;
use crate::rules::pyupgrade::rules::declared_encoding;
use crate::{AlwaysFixableViolation, Applicability, Edit, Fix};

/// ## What it does
/// Checks for `# %%` cell delimiters without a title that start an empty cell.
///
/// ## Why is this bad?
/// Editors like VS Code, PyCharm, and Spyder, as well as tools like Jupytext, treat `# %%` comments
/// in Python files as notebook cell delimiters (the "percent format"). A delimiter followed by
/// nothing but blank lines adds an empty cell to the notebook without separating any code. It's
/// usually left over from moving or deleting the cell's code.
///
/// The last delimiter in a file isn't flagged, since VS Code adds an empty cell at the end of the
/// file when running the last cell, and tools like Jupytext only read files with a delimiter as
/// notebooks in the percent format. Empty cells with a title, like `# %% Results` or
/// `# %% # Results`, aren't flagged either, since they can serve as section headings. A
/// suppression comment after the `%%`, like `# %%  # noqa` or
/// `# %%  # ruff: ignore[empty-percent-format-cell]`, isn't a title.
///
/// Editors disagree on which other comments are cell delimiters, so this rule only treats the
/// spellings they all accept as delimiters: `# %%` and `#%%` at the start of a line, followed by
/// whitespace or the end of the line. It treats other comments as cell content, like an indented
/// `# %%`, `#   %%`, or the `# %%time` that Jupytext writes for a commented-out cell magic.
///
/// ## Known problems
/// The rule can't tell whether a `# %%` comment is meant as a cell delimiter. Other languages use
/// `%%` in comments too, like the comment markers in a Mermaid diagram embedded in a comment block,
/// and the rule treats those lines as delimiters as well. This is why the rule is `pedantic`.
///
/// ## Fix safety
/// The fix is unsafe if the removed delimiter is followed by a suppression comment, like
/// `# %%  # ruff: noqa: F401`, since removing it can change which diagnostics are reported. The fix
/// is also unsafe if it moves a comment that looks like an encoding declaration, like
/// `# %% Encoding: categorical variables`, into the first two lines of the file, where Python
/// reads it as the file's encoding.
///
/// ## Example
/// ```python
/// data = load()
///
///
/// # %%
///
///
/// # %% Plot
/// plot(data)
/// ```
///
/// Use instead:
/// ```python
/// data = load()
///
///
/// # %% Plot
/// plot(data)
/// ```
///
/// ## References
/// - [VS Code: Jupyter code cells](https://code.visualstudio.com/docs/python/jupyter-support-py#_jupyter-code-cells)
/// - [Jupytext: The percent format](https://jupytext.org/formats/scripts/#the-percent-format)
#[derive(ViolationMetadata)]
#[violation_metadata(preview_since = "NEXT_RUFF_VERSION", category = Category::Pedantic)]
pub(crate) struct EmptyPercentFormatCell;

impl AlwaysFixableViolation for EmptyPercentFormatCell {
    #[derive_message_formats]
    fn message(&self) -> String {
        "Cell delimiter starts an empty cell".to_string()
    }

    fn fix_title(&self) -> String {
        "Remove empty cell".to_string()
    }
}

/// `empty-percent-format-cell`
pub(crate) fn empty_percent_format_cell(context: &LintContext, source: &str, indexer: &Indexer) {
    let delimiters = indexer
        .comment_ranges()
        .iter()
        .filter_map(|&range| CellDelimiter::parse(source, indexer, range));

    // Fixes that don't overlap are applied in the same pass, so only the lines that earlier
    // deletions keep count toward the first two lines, where Python reads an encoding declaration.
    let mut kept_lines = 0;
    let mut kept_start = TextSize::default();
    // The last delimiter is never flagged, so every fix keeps a delimiter after the removed one.
    for (delimiter, next) in delimiters.tuple_windows() {
        let cell = TextRange::new(delimiter.range.end(), next.range.start());
        if delimiter.has_title || !source[cell].trim().is_empty() {
            continue;
        }
        // Remove the delimiter and the blank lines of its cell, keeping the blank lines before it.
        let deletion = TextRange::new(delimiter.range.start(), next.range.start());
        kept_lines = (kept_lines
            + source[TextRange::new(kept_start, deletion.start())]
                .universal_newlines()
                .take(2)
                .count())
        .min(2);
        kept_start = deletion.end();
        // Moving a line that looks like a PEP 263 encoding declaration into the first two lines
        // changes how Python decodes the file.
        let moves_encoding_declaration = source[deletion.end().to_usize()..]
            .universal_newlines()
            .take(2 - kept_lines)
            .any(|line| declared_encoding(&line).is_some());
        let applicability = if delimiter.has_suppression || moves_encoding_declaration {
            Applicability::Unsafe
        } else {
            Applicability::Safe
        };
        context
            .report_diagnostic(EmptyPercentFormatCell, delimiter.range)
            .set_fix(Fix::applicable_edit(
                Edit::range_deletion(deletion),
                applicability,
            ));
    }
}

#[derive(Clone)]
struct CellDelimiter {
    /// The comment's range, without trailing whitespace.
    range: TextRange,
    has_title: bool,
    /// Whether a suppression comment follows the `%%`, like `# %%  # noqa`.
    has_suppression: bool,
}

impl CellDelimiter {
    fn parse(source: &str, indexer: &Indexer, range: TextRange) -> Option<Self> {
        let text = source[range].trim_end();
        let after_marker = text
            .strip_prefix("# %%")
            .or_else(|| text.strip_prefix("#%%"))?;
        // Editors disagree on `%%` followed by text, like Jupytext's `# %%time` for cell magics.
        if after_marker.starts_with(|c: char| !c.is_whitespace()) {
            return None;
        }

        let start = range.start();
        if !is_cell_delimiter_position(source, indexer, start) {
            return None;
        }

        let title = after_marker.trim_start();
        // A suppression comment isn't a title, but other pragmas can start words, like `nosec` in
        // `# nosecone geometry`.
        let has_suppression = matches!(
            PragmaComment::from_comment(title),
            Some(PragmaComment::Noqa | PragmaComment::Ruff | PragmaComment::Flake8)
        );
        Some(Self {
            range: TextRange::at(start, text.text_len()),
            has_title: !title.is_empty() && !has_suppression,
            has_suppression,
        })
    }
}

/// Returns `true` if a comment at `start` can be a cell delimiter.
pub(super) fn is_cell_delimiter_position(source: &str, indexer: &Indexer, start: TextSize) -> bool {
    // Only comments at the start of a line are delimiters. Jupytext doesn't strip a byte order
    // mark before the first line.
    (start == TextSize::default() || source[TextRange::up_to(start)].ends_with(['\n', '\r']))
        // A comment after a line continuation belongs to the continued line.
        && indexer.preceded_by_continuations(start, source).is_none()
        // Jupytext doesn't split cells inside f-strings.
        && indexer.interpolated_string_ranges().innermost(start).is_none()
}
