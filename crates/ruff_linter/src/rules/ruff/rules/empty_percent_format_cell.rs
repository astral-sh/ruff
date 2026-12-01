use itertools::Itertools;
use ruff_macros::{ViolationMetadata, derive_message_formats};
use ruff_python_index::Indexer;
use ruff_python_trivia::{is_pragma_comment, is_python_whitespace};
use ruff_text_size::{TextLen, TextRange, TextSize};

use crate::checkers::ast::LintContext;
use crate::codes::Category;
use crate::{AlwaysFixableViolation, Edit, Fix};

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
/// notebooks in the percent format. Neither are empty cells with a title, like `# %% Results` or
/// `# %% # Results`, since they can serve as section headings. A pragma comment after the `%%`,
/// like `# %%  # noqa`, isn't a title.
///
/// Editors disagree on which other comments are cell delimiters, so this rule only treats the
/// spellings they all accept as delimiters: `# %%` and `#%%` at the start of a line, followed by
/// whitespace or the end of the line. It treats other comments as cell content, like an indented
/// `# %%`, `#   %%`, or the `# %%time` that Jupytext writes for a commented-out cell magic.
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
#[violation_metadata(preview_since = "NEXT_RUFF_VERSION", category = Category::Suspicious)]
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

    // The last delimiter is never flagged, so every fix keeps a delimiter after the removed one.
    for (delimiter, next) in delimiters.tuple_windows() {
        let cell = TextRange::new(delimiter.range.end(), next.range.start());
        if delimiter.has_title || !source[cell].trim().is_empty() {
            continue;
        }
        if let Some(mut diagnostic) =
            context.report_diagnostic_if_enabled(EmptyPercentFormatCell, delimiter.range)
        {
            // Remove the delimiter and the blank lines of its cell, keeping the blank lines before it.
            diagnostic.set_fix(Fix::safe_edit(Edit::deletion(
                delimiter.range.start(),
                next.range.start(),
            )));
        }
    }
}

#[derive(Clone)]
struct CellDelimiter {
    /// The comment's range, without trailing whitespace.
    range: TextRange,
    has_title: bool,
}

impl CellDelimiter {
    fn parse(source: &str, indexer: &Indexer, range: TextRange) -> Option<Self> {
        let text = source[range].trim_end_matches(is_python_whitespace);
        let after_marker = text
            .strip_prefix("# %%")
            .or_else(|| text.strip_prefix("#%%"))?;
        let start = range.start();
        // Editors disagree on `%%` followed by text, like Jupytext's `# %%time` for cell magics.
        if after_marker.starts_with(|char: char| !is_python_whitespace(char))
            // Jupytext doesn't strip a byte order mark before the first line.
            || start > TextSize::default() && !source[TextRange::up_to(start)].ends_with(['\n', '\r'])
            // A comment after a line continuation belongs to the continued line.
            || indexer.preceded_by_continuations(start, source).is_some()
            // Jupytext doesn't split cells inside f-strings.
            || indexer.interpolated_string_ranges().innermost(start).is_some()
        {
            return None;
        }
        let title = after_marker.trim_start_matches(is_python_whitespace);
        Some(Self {
            range: TextRange::at(start, text.text_len()),
            has_title: !title.is_empty() && !is_pragma_comment(title),
        })
    }
}
