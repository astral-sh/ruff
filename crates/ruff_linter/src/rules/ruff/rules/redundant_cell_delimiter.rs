use ruff_macros::{ViolationMetadata, derive_message_formats};
use ruff_python_index::Indexer;
use ruff_python_trivia::is_python_whitespace;
use ruff_source_file::LineRanges;
use ruff_text_size::{TextLen, TextRange};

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
/// Empty cells with a title, like `# %% Results`, aren't flagged since they can serve as section
/// headings. Neither are delimiters in files without another delimiter, since tools like Jupytext
/// only read files with a delimiter as notebooks in the percent format.
///
/// This rule only treats comments in the first column that start with `#`, optional whitespace, and
/// `%%` as cell delimiters. It skips comments that continue a line ending in a backslash and
/// comments with a non-whitespace character right after `%%`, like the `# %%time` that Jupytext
/// writes for commented-out cell magics. A comment after the `%%`, like a suppression comment, isn't
/// a title.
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
pub(crate) struct RedundantCellDelimiter;

impl AlwaysFixableViolation for RedundantCellDelimiter {
    #[derive_message_formats]
    fn message(&self) -> String {
        "Cell delimiter starts an empty cell".to_string()
    }

    fn fix_title(&self) -> String {
        "Remove empty cell".to_string()
    }
}

/// `redundant-cell-delimiter`
pub(crate) fn redundant_cell_delimiter(context: &LintContext, source: &str, indexer: &Indexer) {
    let delimiters: Vec<_> = indexer
        .comment_ranges()
        .iter()
        .filter_map(|&range| CellDelimiter::parse(source, indexer, range))
        .collect();

    let empty_cells: Vec<_> = delimiters
        .iter()
        .enumerate()
        .filter_map(|(index, delimiter)| {
            let cell_end = delimiters
                .get(index + 1)
                .map_or(source.text_len(), |next| next.range.start());
            let cell = TextRange::new(delimiter.range.end(), cell_end);
            (!delimiter.has_title && source[cell].trim().is_empty())
                .then_some((delimiter.range, cell_end))
        })
        .collect();
    // Removing every delimiter would turn the file into a plain script.
    if empty_cells.len() == delimiters.len() {
        return;
    }

    for (range, cell_end) in empty_cells {
        if let Some(mut diagnostic) =
            context.report_diagnostic_if_enabled(RedundantCellDelimiter, range)
        {
            // Remove the delimiter and the blank lines of its cell, keeping the blank lines before it.
            diagnostic.set_fix(Fix::safe_edit(Edit::deletion(range.start(), cell_end)));
        }
    }
}

struct CellDelimiter {
    /// The comment's range, without trailing whitespace.
    range: TextRange,
    has_title: bool,
}

impl CellDelimiter {
    fn parse(source: &str, indexer: &Indexer, range: TextRange) -> Option<Self> {
        let start = range.start();
        if source.line_start(start) != start
            // A comment after a line continuation belongs to the continued line.
            || indexer.preceded_by_continuations(start, source).is_some()
        {
            return None;
        }
        let text = source[range].trim_end_matches(is_python_whitespace);
        let after_marker = text
            .strip_prefix('#')?
            .trim_start_matches(is_python_whitespace)
            .strip_prefix("%%")?;
        // Jupytext comments out cell magics like `%%time` as `# %%time`.
        if after_marker.starts_with(|char: char| !is_python_whitespace(char)) {
            return None;
        }
        let title = after_marker.trim_start_matches(is_python_whitespace);
        Some(Self {
            range: TextRange::at(start, text.text_len()),
            has_title: !title.is_empty() && !title.starts_with('#'),
        })
    }
}
