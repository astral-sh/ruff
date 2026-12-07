use ruff_macros::{ViolationMetadata, derive_message_formats};
use ruff_python_index::Indexer;
use ruff_text_size::{TextLen, TextRange};

use crate::checkers::ast::LintContext;
use crate::codes::Category;
use crate::rules::ruff::rules::empty_percent_format_cell::is_cell_delimiter_position;
use crate::{AlwaysFixableViolation, Applicability, Edit, Fix};

/// ## What it does
/// Checks for `# %%` cell delimiters with whitespace other than a single space between the `#` and
/// the `%%`, or between the `%%` and the cell's title.
///
/// ## Why is this bad?
/// Editors disagree on the whitespace they accept in cell delimiters: VS Code treats `#   %% Plot`
/// as a cell delimiter, but PyCharm and Spyder only recognize `# %%` and `#%%`. Writing every
/// delimiter as `# %%`, with a single space before a title, works in every editor.
///
/// `#%%` on its own isn't flagged, since the formatter and `E265` already add the space.
///
/// ## Known problems
/// Like `empty-percent-format-cell`, the rule can't tell whether a `# %%` comment is meant as a
/// cell delimiter, like a Mermaid `%%` comment inside a comment block.
///
/// ## Fix safety
/// The fix is unsafe if it changes the whitespace between the `#` and the `%%`, other than adding
/// the space to `#%%`, since it adds a cell boundary in PyCharm and Spyder. It's also unsafe if it
/// removes a character after the `%%` that Python's `str.splitlines` treats as a line break, like a
/// form feed, since Jupytext reads the title after it as code.
///
/// ## Example
/// ```python
/// #   %%   Plot
/// plot(data)
/// ```
///
/// Use instead:
/// ```python
/// # %% Plot
/// plot(data)
/// ```
///
/// ## References
/// - [VS Code: Jupyter code cells](https://code.visualstudio.com/docs/python/jupyter-support-py#_jupyter-code-cells)
/// - [Jupytext: The percent format](https://jupytext.org/formats/scripts/#the-percent-format)
#[derive(ViolationMetadata)]
#[violation_metadata(preview_since = "NEXT_RUFF_VERSION", category = Category::Pedantic)]
pub(crate) struct MisformattedPercentFormatDelimiter;

impl AlwaysFixableViolation for MisformattedPercentFormatDelimiter {
    #[derive_message_formats]
    fn message(&self) -> String {
        "Cell delimiter has non-standard whitespace".to_string()
    }

    fn fix_title(&self) -> String {
        "Write as `# %%`, with a single space before the title".to_string()
    }
}

/// `misformatted-percent-format-delimiter`
pub(crate) fn misformatted_percent_format_delimiter(
    context: &LintContext,
    source: &str,
    indexer: &Indexer,
) {
    for range in indexer.comment_ranges() {
        let text = source[range].trim_end();
        let Some(after_hash) = text.strip_prefix('#') else {
            continue;
        };
        let marker = after_hash.trim_start();
        let Some(after_marker) = marker.strip_prefix("%%") else {
            continue;
        };
        let title = after_marker.trim_start();
        let space_before_title = &after_marker[..after_marker.len() - title.len()];
        let changes_space_before_marker =
            !matches!(&after_hash[..after_hash.len() - marker.len()], "" | " ");
        // Skip `%%` followed by text, like Jupytext's `# %%time` for a cell magic, delimiters that
        // are already formatted, and comments that can't be delimiters.
        if (space_before_title.is_empty() && !title.is_empty())
            || (!changes_space_before_marker && (title.is_empty() || space_before_title == " "))
            || !is_cell_delimiter_position(source, indexer, range.start())
        {
            continue;
        }

        let formatted = if title.is_empty() {
            "# %%".to_string()
        } else {
            format!("# %% {title}")
        };
        let removes_line_break =
            space_before_title.contains(['\x0b', '\x0c', '\u{85}', '\u{2028}', '\u{2029}']);
        let applicability = if changes_space_before_marker || removes_line_break {
            Applicability::Unsafe
        } else {
            Applicability::Safe
        };
        let delimiter = TextRange::at(range.start(), text.text_len());
        context
            .report_diagnostic(MisformattedPercentFormatDelimiter, delimiter)
            .set_fix(Fix::applicable_edit(
                Edit::range_replacement(formatted, delimiter),
                applicability,
            ));
    }
}
