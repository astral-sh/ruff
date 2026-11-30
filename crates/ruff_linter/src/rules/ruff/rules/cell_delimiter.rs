use ruff_macros::{ViolationMetadata, derive_message_formats};
use ruff_python_ast::helpers::is_docstring_stmt;
use ruff_python_ast::{Stmt, Suite};
use ruff_python_trivia::{is_python_whitespace, lines_before};
use ruff_source_file::LineRanges;
use ruff_text_size::{Ranged, TextLen, TextRange, TextSize};

use crate::checkers::ast::Checker;
use crate::codes::Category;
use crate::{AlwaysFixableViolation, Edit, Fix};

/// ## What it does
/// Checks for `# %%` cell delimiters that are not written as `# %%` with a single space before the
/// cell title.
///
/// ## Why is this bad?
/// Editors like VS Code, PyCharm, and Spyder, as well as tools like Jupytext, treat `# %%` comments
/// in Python files as notebook cell delimiters (the "percent format"). Writing them consistently
/// makes cell boundaries easy to spot and to search for.
///
/// Only comments that start in the first column, outside of any statement, are cell delimiters.
/// Comments like `# %%time`, which Jupytext uses for commented-out cell magics, are not.
///
/// ## Example
/// ```python
/// #%%   Load data
/// data = load()
/// ```
///
/// Use instead:
/// ```python
/// # %% Load data
/// data = load()
/// ```
///
/// ## References
/// - [VS Code: Jupyter code cells](https://code.visualstudio.com/docs/python/jupyter-support-py#_jupyter-code-cells)
/// - [Jupytext: The percent format](https://jupytext.org/formats/scripts/#the-percent-format)
#[derive(ViolationMetadata)]
#[violation_metadata(preview_since = "NEXT_RUFF_VERSION", category = Category::Formatting)]
pub(crate) struct MisformattedCellDelimiter;

impl AlwaysFixableViolation for MisformattedCellDelimiter {
    #[derive_message_formats]
    fn message(&self) -> String {
        "Cell delimiter should be written as `# %%`, with a single space before any title"
            .to_string()
    }

    fn fix_title(&self) -> String {
        "Format cell delimiter".to_string()
    }
}

/// ## What it does
/// Checks for `# %%` cell delimiters that are not preceded by two blank lines.
///
/// ## Why is this bad?
/// Editors like VS Code, PyCharm, and Spyder, as well as tools like Jupytext, treat `# %%` comments
/// in Python files as notebook cell delimiters (the "percent format"). Separating cells by two blank
/// lines, the same way as top-level functions and classes, makes cell boundaries easy to spot when
/// reading the file as a script.
///
/// To agree with the formatter, a cell delimiter directly after the module docstring is expected to
/// be preceded by one blank line, or by two if a function or class definition follows. Directly
/// after imports, the number of blank lines follows the [`lint.isort.lines-after-imports`] setting,
/// and within an import block, one blank line is expected, like isort.
///
/// Cell delimiters before the first statement are not checked, since they may follow a header, like
/// a license notice or Jupytext's metadata.
///
/// Only comments that start in the first column, outside of any statement, are cell delimiters.
///
/// ## Known problems
/// Jupytext separates cells by a single blank line, so files written by Jupytext are flagged.
///
/// ## Example
/// ```python
/// data = load()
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
/// ## Options
/// - `lint.isort.lines-after-imports`
///
/// ## References
/// - [VS Code: Jupyter code cells](https://code.visualstudio.com/docs/python/jupyter-support-py#_jupyter-code-cells)
/// - [Jupytext: The percent format](https://jupytext.org/formats/scripts/#the-percent-format)
#[derive(ViolationMetadata)]
#[violation_metadata(preview_since = "NEXT_RUFF_VERSION", category = Category::Formatting)]
pub(crate) struct IncorrectBlankLinesBeforeCellDelimiter {
    expected: u32,
    actual: u32,
}

impl AlwaysFixableViolation for IncorrectBlankLinesBeforeCellDelimiter {
    #[derive_message_formats]
    fn message(&self) -> String {
        let Self { expected, actual } = self;
        let plural = if *expected == 1 { "" } else { "s" };
        format!("Expected {expected} blank line{plural} before cell delimiter, found {actual}")
    }

    fn fix_title(&self) -> String {
        if self.actual < self.expected {
            "Add missing blank line(s)".to_string()
        } else {
            "Remove extraneous blank line(s)".to_string()
        }
    }
}

/// ## What it does
/// Checks for `# %%` cell delimiters without a title that start an empty cell.
///
/// ## Why is this bad?
/// Editors like VS Code, PyCharm, and Spyder, as well as tools like Jupytext, treat `# %%` comments
/// in Python files as notebook cell delimiters (the "percent format"). A delimiter that starts an
/// empty cell adds an empty cell to the notebook without separating any code.
///
/// Empty cells with a title are not flagged, since they can serve as section headings.
///
/// Only comments that start in the first column, outside of any statement, are cell delimiters.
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
#[violation_metadata(preview_since = "NEXT_RUFF_VERSION", category = Category::Formatting)]
pub(crate) struct RedundantCellDelimiter;

impl AlwaysFixableViolation for RedundantCellDelimiter {
    #[derive_message_formats]
    fn message(&self) -> String {
        "Redundant cell delimiter".to_string()
    }

    fn fix_title(&self) -> String {
        "Remove cell delimiter".to_string()
    }
}

/// `incorrect-blank-lines-before-cell-delimiter`, `misformatted-cell-delimiter`,
/// `redundant-cell-delimiter`
pub(crate) fn cell_delimiters(checker: &Checker, suite: &Suite) {
    let source = checker.source();
    if !checker.source_type.is_py_file() || !source.contains("%%") {
        return;
    }
    let delimiters: Vec<_> = checker
        .comment_ranges()
        .iter()
        .filter_map(|&range| CellDelimiter::parse(checker, range, suite))
        .collect();

    let mut previous_deletion_end = None;
    for (index, delimiter) in delimiters.iter().enumerate() {
        if let Some(deletion) = redundant_delimiter_deletion(source, &delimiters, index)
            && let Some(mut diagnostic) =
                checker.report_diagnostic_if_enabled(RedundantCellDelimiter, delimiter.range)
        {
            diagnostic.set_fix(Fix::safe_edit(Edit::range_deletion(deletion)));
            previous_deletion_end = Some(deletion.end());
            // The fix removes the delimiter, so its formatting doesn't matter.
            continue;
        }

        let formatted = delimiter.formatted();
        if delimiter.text != formatted
            && let Some(mut diagnostic) =
                checker.report_diagnostic_if_enabled(MisformattedCellDelimiter, delimiter.range)
        {
            diagnostic.set_fix(Fix::safe_edit(Edit::range_replacement(
                formatted,
                delimiter.range,
            )));
        }

        let line_start = delimiter.range.start();
        // Skip delimiters before the first statement, which may follow a header, and those whose
        // preceding blank lines change once the redundant delimiter before them is removed.
        if (index == 0 && delimiter.next_statement == 0)
            || previous_deletion_end == Some(line_start)
        {
            continue;
        }
        let Some(content_end) = content_end_before(source, line_start) else {
            continue;
        };
        let expected = expected_blank_lines(checker, suite, delimiter.next_statement, content_end);
        let actual = lines_before(line_start, source).saturating_sub(1);
        if actual != expected
            && let Some(mut diagnostic) = checker.report_diagnostic_if_enabled(
                IncorrectBlankLinesBeforeCellDelimiter { expected, actual },
                delimiter.range,
            )
        {
            let blank_lines = TextRange::new(source.full_line_end(content_end), line_start);
            let line_ending = checker.stylist().line_ending().as_str();
            diagnostic.set_fix(Fix::safe_edit(if expected == 0 {
                Edit::range_deletion(blank_lines)
            } else {
                Edit::range_replacement(line_ending.repeat(expected as usize), blank_lines)
            }));
        }
    }
}

/// A `# %%` comment that starts in the first column, outside of any statement.
struct CellDelimiter<'a> {
    /// The comment's range, without trailing whitespace.
    range: TextRange,
    /// The comment's text, without trailing whitespace.
    text: &'a str,
    /// The cell title, empty if the delimiter has none.
    title: &'a str,
    /// The index of the first top-level statement after the delimiter.
    next_statement: usize,
}

impl<'a> CellDelimiter<'a> {
    fn parse(checker: &Checker<'a>, range: TextRange, suite: &Suite) -> Option<Self> {
        let source = checker.source();
        if source.line_start(range.start()) != range.start()
            // A comment after a line continuation is part of the continued statement.
            || checker
                .indexer()
                .preceded_by_continuations(range.start(), source)
                .is_some()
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
        let next_statement = suite.partition_point(|stmt| stmt.end() <= range.start());
        // Comments inside a statement, e.g., in a function body or between a decorator and the
        // function, aren't cell delimiters.
        if suite
            .get(next_statement)
            .is_some_and(|stmt| stmt.start() < range.start())
        {
            return None;
        }
        Some(Self {
            range: TextRange::at(range.start(), text.text_len()),
            text,
            title: after_marker.trim_start_matches(is_python_whitespace),
            next_statement,
        })
    }

    fn formatted(&self) -> String {
        if self.title.is_empty() {
            "# %%".to_string()
        } else {
            format!("# %% {}", self.title)
        }
    }
}

/// The number of blank lines the formatter and isort expect before a cell delimiter that follows
/// non-whitespace content ending at `content_end` and precedes the statement at `next_statement`.
fn expected_blank_lines(
    checker: &Checker,
    suite: &Suite,
    next_statement: usize,
    content_end: TextSize,
) -> u32 {
    let (Some(previous), Some(next)) = (
        next_statement
            .checked_sub(1)
            .map(|previous| &suite[previous]),
        suite.get(next_statement),
    ) else {
        return 2;
    };
    let is_import = |stmt: &Stmt| matches!(stmt, Stmt::Import(_) | Stmt::ImportFrom(_));
    let default = if matches!(next, Stmt::FunctionDef(_) | Stmt::ClassDef(_)) {
        2
    } else {
        1
    };
    let source = checker.source();
    if next_statement == 1 && is_docstring_stmt(previous) {
        default
    } else if is_import(previous) && source.line_end(previous.end()) == source.line_end(content_end)
    {
        if is_import(next) {
            1
        } else {
            // A negative `lines-after-imports` means that isort determines the blank lines.
            u32::try_from(checker.settings().isort.lines_after_imports).unwrap_or(default)
        }
    } else {
        2
    }
}

/// The range to delete if the delimiter at `index` has no title and starts an empty cell.
fn redundant_delimiter_deletion(
    source: &str,
    delimiters: &[CellDelimiter],
    index: usize,
) -> Option<TextRange> {
    let delimiter = &delimiters[index];
    let line_start = delimiter.range.start();
    let next = delimiters.get(index + 1).map(|next| next.range.start());
    let cell = TextRange::new(
        source.full_line_end(line_start),
        next.unwrap_or(source.text_len()),
    );
    if !delimiter.title.is_empty() || !source[cell].chars().all(is_blank_char) {
        return None;
    }
    Some(match next {
        // Remove the delimiter and its cell, keeping the blank lines before it.
        Some(next) => TextRange::new(line_start, next),
        // At the end of the file, remove the blank lines before the delimiter as well.
        None => TextRange::new(
            content_end_before(source, line_start)
                .map_or(source.bom_start_offset(), |end| source.full_line_end(end)),
            source.text_len(),
        ),
    })
}

/// The end of the last non-whitespace character before `offset`, ignoring a byte order mark.
fn content_end_before(source: &str, offset: TextSize) -> Option<TextSize> {
    let end = source[..offset.to_usize()]
        .trim_end_matches(is_blank_char)
        .text_len();
    (end > source.bom_start_offset()).then_some(end)
}

const fn is_blank_char(char: char) -> bool {
    is_python_whitespace(char) || matches!(char, '\n' | '\r')
}
