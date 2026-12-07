use ruff_macros::{ViolationMetadata, derive_message_formats};
use ruff_python_index::Indexer;

use crate::checkers::ast::LintContext;
use crate::codes::Category;
use crate::rules::ruff::helpers::{CellDelimiterParts, parse_cell_delimiter};
use crate::{AlwaysFixableViolation, Applicability, Edit, Fix};

/// ## What it does
/// Checks for `# %%` cell delimiters with whitespace other than a single space between the `#` and
/// the `%%`, or between the `%%` and the cell's title.
///
/// ## Why is this bad?
/// Editors like VS Code, PyCharm, and Spyder, as well as tools like Jupytext, treat `# %%` comments
/// in Python files as notebook cell delimiters (the "percent format"), but they disagree on the
/// whitespace they accept. VS Code accepts any whitespace between the `#` and the `%%`, while
/// PyCharm and Spyder only recognize `# %%` and `#%%`, so a comment like `#   %% Plot` starts a
/// new cell in VS Code but is a regular comment in PyCharm and Spyder. Writing every delimiter as
/// `# %%`, followed by a single space before a title, makes them work in every editor and easy to
/// search for.
///
/// A missing space in `#%%` on its own isn't flagged, since the formatter and
/// [`no-space-after-block-comment`][E265] (`E265`) already add it.
///
/// Like [`empty-percent-format-cell`][RUF-empty], this rule only checks comments at the start of
/// a line in which `%%` is followed by whitespace or the end of the line. It ignores Jupytext's
/// `# %%time` for a commented-out cell magic.
///
/// ## Known problems
/// The rule can't tell whether a `# %%` comment is meant as a cell delimiter. Other languages use
/// `%%` in comments too, like the comment markers in a Mermaid diagram embedded in a comment block,
/// and the rule treats those lines as delimiters as well. This is why the rule is `pedantic`.
///
/// ## Fix safety
/// The fix is unsafe if it changes the whitespace between the `#` and the `%%`, other than adding
/// the missing space in `#%%`. PyCharm and Spyder don't treat such comments as cell delimiters, so
/// the fix adds a cell boundary in these editors. The fix is also unsafe if it removes a character after the `%%` that Python's
/// `str.splitlines` treats as a line break, like a form feed, since Jupytext reads the title after
/// it as a line of code.
///
/// ## Example
/// ```python
/// # %%   Load
/// data = load()
///
///
/// #   %% Plot
/// plot(data)
/// ```
///
/// Use instead:
/// ```python
/// # %% Load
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
///
/// [E265]: https://docs.astral.sh/ruff/rules/no-space-after-block-comment/
/// [RUF-empty]: https://docs.astral.sh/ruff/rules/empty-percent-format-cell/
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
        let Some(CellDelimiterParts {
            range,
            space_before_marker,
            after_marker,
        }) = parse_cell_delimiter(source, indexer, range)
        else {
            continue;
        };
        let title = after_marker.trim_start();
        let space_before_title = &after_marker[..after_marker.len() - title.len()];
        let changes_space_before_marker = !matches!(space_before_marker, "" | " ");
        if !changes_space_before_marker && (title.is_empty() || space_before_title == " ") {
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
        context
            .report_diagnostic(MisformattedPercentFormatDelimiter, range)
            .set_fix(Fix::applicable_edit(
                Edit::range_replacement(formatted, range),
                applicability,
            ));
    }
}
