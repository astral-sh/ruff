//! Group diagnostics by line for assertion matching and by code block for inline snapshots.
//!
//! We don't assume that we will get the diagnostics in source order.

use std::fmt::Write;
use std::ops::{Deref, Range};

use ruff_db::Db;
use ruff_db::diagnostic::{Diagnostic, DisplayDiagnosticConfig};
use ruff_db::source::line_index;
use ruff_diagnostics::Applicability;
use ruff_python_ast::PythonVersion;
use ruff_source_file::OneIndexed;
use ruff_text_size::TextRange;

use crate::matcher::{self, DiagnosticSnapshot};
use crate::{RunOptions, SnapshotError, TestContext, TestFile};

/// The diagnostic assertions for one run of a Markdown section.
///
/// Files are checked as a whole so earlier blocks can provide context for
/// later ones. Each block has its own inline snapshot.
pub struct DiagnosticAssertions<'db> {
    db: &'db dyn Db,
    tool_name: &'static str,
    options: RunOptions,
    snapshot_filter: Option<fn(&str, PythonVersion) -> String>,
}

impl<'db> DiagnosticAssertions<'db> {
    /// Configures assertion matching and the tool name used in rendered diagnostics.
    pub fn new(db: &'db dyn Db, tool_name: &'static str, options: RunOptions) -> Self {
        Self {
            db,
            tool_name,
            options,
            snapshot_filter: None,
        }
    }

    /// Applies a tool-specific filter after normalizing platform-dependent paths.
    #[must_use]
    pub fn with_snapshot_filter(mut self, filter: fn(&str, PythonVersion) -> String) -> Self {
        self.snapshot_filter = Some(filter);
        self
    }

    /// Checks inline assertions and snapshots, reporting all failures on `cx`.
    /// A failed match prevents snapshot updates for this file.
    pub fn check_file(
        &self,
        cx: &mut TestContext<'_>,
        test_file: &TestFile<'_>,
        python_version: PythonVersion,
        diagnostics: &[Diagnostic],
    ) {
        let actual_snapshots = match matcher::match_file(
            self.db,
            test_file,
            python_version,
            diagnostics,
            self.options,
        ) {
            Ok(actual_snapshots) => actual_snapshots,
            Err(failures) => {
                for (line, messages) in failures.iter() {
                    cx.failures_at(test_file.source, line, self.options.qualifier, messages);
                }
                return;
            }
        };

        let blocks = &test_file.source.code_blocks;
        let line_index = line_index(self.db, test_file.file);
        for (block, actual_snapshot) in blocks.iter().zip(actual_snapshots) {
            let expected_snapshot = cx.snapshot(block);
            let mut line = line_index.line_index(block.embedded_start_offset());
            let result = match actual_snapshot {
                DiagnosticSnapshot::Inactive => continue,
                DiagnosticSnapshot::Absent => expected_snapshot.assert_absent(),
                DiagnosticSnapshot::Diagnostics {
                    first_line,
                    diagnostics,
                } => {
                    let result = expected_snapshot
                        .assert_matches(&self.render(&diagnostics, python_version));
                    // Point a missing snapshot at the first assertion that needs it.
                    if matches!(result, Err(SnapshotError::Missing(_))) {
                        line = first_line;
                    }
                    result
                }
            };
            if let Err(error) = result {
                cx.fail_at(
                    test_file.source,
                    line,
                    self.options.qualifier,
                    &error.into(),
                );
            }
        }
    }

    fn render(&self, diagnostics: &[Diagnostic], python_version: PythonVersion) -> String {
        let rendered = render_diagnostics(self.db, self.tool_name, diagnostics);
        let normalized = apply_snapshot_filters(&rendered);
        match self.snapshot_filter {
            Some(filter) => filter(&normalized, python_version),
            None => normalized.into_owned(),
        }
    }
}

fn render_diagnostics(db: &dyn Db, tool_name: &'static str, diagnostics: &[Diagnostic]) -> String {
    let mut rendered = String::new();
    for diag in diagnostics {
        writeln!(rendered, "{}", render_diagnostic(db, tool_name, diag)).unwrap();
    }

    // Keep one newline before the closing snapshot fence.
    rendered.truncate(rendered.trim_end_matches('\n').len() + 1);
    rendered
}

pub fn render_diagnostic(db: &dyn Db, tool_name: &'static str, diagnostic: &Diagnostic) -> String {
    diagnostic
        .display(&db, &diagnostic_display_config(tool_name))
        .to_string()
}

fn diagnostic_display_config(tool_name: &'static str) -> DisplayDiagnosticConfig {
    DisplayDiagnosticConfig::new(tool_name)
        .color(false)
        .with_fix_applicability(Applicability::DisplayOnly)
        // Surrounding context in source annotations can be confusing in mdtests,
        // since you may get to see context from the *subsequent* code block (all
        // code blocks are merged into a single file). It also leads to a lot of
        // duplication in general. So we just set it to zero here for concise
        // and clear snapshots.
        .context(0)
}

fn apply_snapshot_filters(rendered: &str) -> std::borrow::Cow<'_, str> {
    #[cfg(windows)]
    {
        normalize_windows_snapshot_paths(rendered)
    }

    #[cfg(not(windows))]
    {
        std::borrow::Cow::Borrowed(rendered)
    }
}

#[cfg(any(windows, test))]
fn normalize_windows_snapshot_paths(rendered: &str) -> std::borrow::Cow<'_, str> {
    // Capture the path in primary (`--> path:line:column`) and secondary
    // (`::: path:line:column`) diagnostic locations; the column is optional.
    static LOCATION_PATH: std::sync::LazyLock<regex::Regex> = std::sync::LazyLock::new(|| {
        regex::Regex::new(r"(?m)^[ \t]*(?:-->|:::)[ \t]+(.+?):\d+(?::\d+)?$").unwrap()
    });
    // Match displayed source (`1 | ...`) and fix lines (`  - ...`, `1 + ...`),
    // whose contents must retain their original backslashes.
    static SOURCE_OR_FIX_LINE: std::sync::LazyLock<regex::Regex> = std::sync::LazyLock::new(|| {
        regex::Regex::new(r"^[ \t]*(?:\d+[ \t]*[|+-]|[+-][ \t])").unwrap()
    });

    // Normalize displayed file paths across platforms, but preserve backslashes in Python
    // source, diagnostic messages, and fixes so snapshots assert their exact spelling.
    if !rendered.contains('\\') {
        return std::borrow::Cow::Borrowed(rendered);
    }

    let paths: Vec<_> = LOCATION_PATH
        .captures_iter(rendered)
        .filter_map(|captures| captures.get(1))
        .map(|capture| capture.as_str())
        .filter(|path| path.contains('\\'))
        .map(|path| (path, path.replace('\\', "/")))
        .collect();

    let mut result = String::with_capacity(rendered.len());
    for line in rendered.split_inclusive('\n') {
        if SOURCE_OR_FIX_LINE.is_match(line) {
            result.push_str(line);
            continue;
        }

        let mut normalized = matcher::normalize_paths(line).into_owned();
        for (path, replacement) in &paths {
            normalized = normalized.replace(path, replacement);
        }
        result.push_str(&normalized);
    }

    if result == rendered {
        std::borrow::Cow::Borrowed(rendered)
    } else {
        std::borrow::Cow::Owned(result)
    }
}

/// All diagnostics for one embedded Python file, sorted and grouped by start line number.
///
/// The diagnostics are kept in a flat vector, sorted by line number. A separate vector of
/// [`LineDiagnosticRange`] has one entry for each contiguous slice of the diagnostics vector
/// containing diagnostics which all start on the same line.
#[derive(Debug)]
pub(crate) struct SortedDiagnostics<'a> {
    diagnostics: Vec<&'a Diagnostic>,
    line_ranges: Vec<LineDiagnosticRange>,
}

impl<'a> SortedDiagnostics<'a> {
    pub(crate) fn new(
        diagnostics: impl IntoIterator<Item = &'a Diagnostic>,
        line_start: &dyn Fn(TextRange) -> OneIndexed,
    ) -> Self {
        let mut diagnostics: Vec<_> = diagnostics
            .into_iter()
            .map(|diagnostic| DiagnosticWithLine {
                line_number: diagnostic
                    .primary_span()
                    .and_then(|span| span.range())
                    .map_or_default(line_start),
                diagnostic,
            })
            .collect();
        diagnostics.sort_unstable_by_key(|diagnostic_with_line| diagnostic_with_line.line_number);

        let mut diags = Self {
            diagnostics: Vec::with_capacity(diagnostics.len()),
            line_ranges: vec![],
        };

        let mut current_line_number = None;
        let mut start = 0;
        for DiagnosticWithLine {
            line_number,
            diagnostic,
        } in diagnostics
        {
            match current_line_number {
                None => {
                    current_line_number = Some(line_number);
                }
                Some(current) => {
                    if line_number != current {
                        let end = diags.diagnostics.len();
                        diags.line_ranges.push(LineDiagnosticRange {
                            line_number: current,
                            diagnostic_index_range: start..end,
                        });
                        start = end;
                        current_line_number = Some(line_number);
                    }
                }
            }
            diags.diagnostics.push(diagnostic);
        }
        if let Some(line_number) = current_line_number {
            diags.line_ranges.push(LineDiagnosticRange {
                line_number,
                diagnostic_index_range: start..diags.diagnostics.len(),
            });
        }

        diags
    }

    pub(crate) fn iter_lines(&self) -> LineDiagnosticsIterator<'_> {
        LineDiagnosticsIterator {
            diagnostics: self.diagnostics.as_slice(),
            inner: self.line_ranges.iter(),
        }
    }
}

/// Range delineating diagnostics in [`SortedDiagnostics`] that begin on a single line.
#[derive(Debug)]
struct LineDiagnosticRange {
    line_number: OneIndexed,
    diagnostic_index_range: Range<usize>,
}

/// Iterator to group sorted diagnostics by line.
pub(crate) struct LineDiagnosticsIterator<'a> {
    diagnostics: &'a [&'a Diagnostic],
    inner: std::slice::Iter<'a, LineDiagnosticRange>,
}

impl<'a> Iterator for LineDiagnosticsIterator<'a> {
    type Item = LineDiagnostics<'a>;

    fn next(&mut self) -> Option<Self::Item> {
        let LineDiagnosticRange {
            line_number,
            diagnostic_index_range,
        } = self.inner.next()?;
        Some(LineDiagnostics {
            line_number: *line_number,
            diagnostics: &self.diagnostics[diagnostic_index_range.clone()],
        })
    }
}

impl std::iter::FusedIterator for LineDiagnosticsIterator<'_> {}

/// All diagnostics that start on a single line of source code in one embedded Python file.
#[derive(Debug)]
pub(crate) struct LineDiagnostics<'a> {
    /// Line number on which these diagnostics start.
    pub(crate) line_number: OneIndexed,

    /// Diagnostics starting on this line.
    diagnostics: &'a [&'a Diagnostic],
}

impl<'a> Deref for LineDiagnostics<'a> {
    type Target = [&'a Diagnostic];

    fn deref(&self) -> &Self::Target {
        self.diagnostics
    }
}

#[derive(Debug)]
struct DiagnosticWithLine<'a> {
    line_number: OneIndexed,
    diagnostic: &'a Diagnostic,
}

#[cfg(test)]
mod tests {
    use ruff_db::diagnostic::{Annotation, Diagnostic, DiagnosticId, LintName, Severity, Span};
    use ruff_db::files::system_path_to_file;
    use ruff_db::source::line_index;
    use ruff_db::system::DbWithWritableSystem as _;
    use ruff_python_trivia::textwrap::dedent;
    use ruff_source_file::OneIndexed;
    use ruff_text_size::{TextRange, TextSize};

    use super::{apply_snapshot_filters, normalize_windows_snapshot_paths};
    use crate::tests::TestDb;

    #[test]
    fn sort_and_group() {
        let mut db = TestDb::setup();
        db.write_file("/src/test.py", "one\ntwo\n").unwrap();
        let file = system_path_to_file(&db, "/src/test.py").unwrap();
        let lines = line_index(&db, file);

        let ranges = [
            TextRange::new(TextSize::new(0), TextSize::new(1)),
            TextRange::new(TextSize::new(5), TextSize::new(10)),
            TextRange::new(TextSize::new(1), TextSize::new(7)),
        ];

        let diagnostics: Vec<_> = ranges
            .into_iter()
            .map(|range| {
                let mut diag = Diagnostic::new(
                    DiagnosticId::Lint(LintName::of("dummy")),
                    Severity::Error,
                    "dummy",
                );
                let span = Span::from(file).with_range(range);
                diag.annotate(Annotation::primary(span));
                diag
            })
            .collect();

        let sorted = super::SortedDiagnostics::new(diagnostics.iter(), &|diagnostic_range| {
            lines.line_index(diagnostic_range.start())
        });
        let grouped = sorted.iter_lines().collect::<Vec<_>>();

        let [line1, line2] = &grouped[..] else {
            panic!("expected two lines");
        };

        assert_eq!(line1.line_number, OneIndexed::from_zero_indexed(0));
        assert_eq!(line1.diagnostics.len(), 2);
        assert_eq!(line2.line_number, OneIndexed::from_zero_indexed(1));
        assert_eq!(line2.diagnostics.len(), 1);
    }

    #[test]
    fn preserves_site_packages_paths_in_inline_snapshots() {
        let rendered = " ::: .venv/lib/python3.10/site-packages/dependency.py:1:5";

        assert_eq!(apply_snapshot_filters(rendered), rendered);
    }

    #[test]
    fn normalizes_paths_without_changing_python_escapes() {
        assert_normalized_windows_snapshot_paths(
            r#"
                error: invalid escape `\x41`
                  --> src\example.py:1:1
                 ::: src\other.py:2:1
                1 | value = b"\x41"
                  - value = b"\033"
                1 + value = b"\a"
                help: See src\other.py
                "#,
            r#"
                error: invalid escape `\x41`
                  --> src/example.py:1:1
                 ::: src/other.py:2:1
                1 | value = b"\x41"
                  - value = b"\033"
                1 + value = b"\a"
                help: See src/other.py
                "#,
        );
    }

    #[test]
    fn normalizes_paths_in_diagnostic_titles() {
        assert_normalized_windows_snapshot_paths(
            r#"
                error: Widget @ src\pkg.with.dot\widget.py:1:1
                 --> src\main.py:2:1
                "#,
            r#"
                error: Widget @ src/pkg.with.dot/widget.py:1:1
                 --> src/main.py:2:1
                "#,
        );
    }

    #[test]
    fn normalizes_drive_and_unc_paths() {
        assert_normalized_windows_snapshot_paths(
            r#"
                error: escaped path
                 --> C:\src\example.py:1:1
                 ::: \\server\share\other.py:2:1
                1 | value = "C:\src\example.py"
                "#,
            r#"
                error: escaped path
                 --> C:/src/example.py:1:1
                 ::: //server/share/other.py:2:1
                1 | value = "C:\src\example.py"
                "#,
        );
    }

    fn assert_normalized_windows_snapshot_paths(rendered: &str, expected: &str) {
        let rendered = dedent(rendered);
        let rendered = rendered.trim_matches('\n');
        let expected = dedent(expected);
        let expected = expected.trim_matches('\n');

        assert_eq!(normalize_windows_snapshot_paths(rendered), expected);
        if cfg!(windows) {
            assert_eq!(apply_snapshot_filters(rendered), expected);
        } else {
            assert_eq!(apply_snapshot_filters(rendered), rendered);
        }
    }
}
