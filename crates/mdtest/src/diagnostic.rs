//! Group diagnostics by line for assertion matching and by code block for inline snapshots.
//!
//! We don't assume that we will get the diagnostics in source order.

use std::fmt::Write;
use std::ops::{Deref, Range};

use ruff_db::Db;
use ruff_db::diagnostic::{Diagnostic, DisplayDiagnosticConfig};
use ruff_db::source::line_index;
use ruff_diagnostics::Applicability;
use ruff_source_file::OneIndexed;
use ruff_text_size::{Ranged, TextRange, TextSize};

use crate::matcher::{self, Failure};
use crate::{
    MDTEST_UPDATE_SNAPSHOTS, MarkdownEdit, MarkdownEdits, TestFile,
    is_update_inline_snapshots_enabled, render_inline_snapshot,
};

pub fn validate_inline_snapshot(
    db: &dyn Db,
    tool_name: &'static str,
    test_file: &TestFile<'_>,
    snapshots: &matcher::InlineSnapshots,
    markdown_edits: &mut MarkdownEdits,
    snapshot_filter: impl Fn(&str) -> String,
) -> Result<(), matcher::FailuresByLine> {
    let update_snapshots = is_update_inline_snapshots_enabled();
    let line_index = line_index(db, test_file.file);
    let mut failures = matcher::FailuresByLine::default();
    let mut inline_diagnostics = snapshots.diagnostics.as_slice();

    // Group the inline diagnostics by code block. We do this by using the code blocks
    // start offsets. All diagnostics between the current's and next code blocks offset belong to the current code block.
    for (index, code_block) in test_file.code_blocks.iter().enumerate() {
        let next_block_start_offset = test_file
            .code_blocks
            .get(index + 1)
            .map_or(TextSize::new(u32::MAX), |next_code_block| {
                next_code_block.embedded_start_offset()
            });

        // Find the offset of the first diagnostic that belongs to the next code block.
        let diagnostics_end = inline_diagnostics
            .iter()
            .position(|diagnostic| {
                diagnostic
                    .primary_span()
                    .and_then(|span| span.range())
                    .map(TextRange::start)
                    .is_some_and(|offset| offset >= next_block_start_offset)
            })
            .unwrap_or(inline_diagnostics.len());

        let (block_diagnostics, remaining_diagnostics) =
            inline_diagnostics.split_at(diagnostics_end);
        inline_diagnostics = remaining_diagnostics;

        let failure_line = line_index.line_index(code_block.embedded_start_offset());

        let Some(first_diagnostic) = block_diagnostics.first() else {
            // If the code block has a diagnostics section but no usages of `# snapshot`,
            // mark the section as unnecessary or remove it.
            if let Some(snapshot_code_block) = code_block.inline_snapshot_block() {
                // A block with only `# snapshot(preview)` assertions has no diagnostics to
                // snapshot in stable mode. The preview run checks its diagnostics section.
                let block = code_block.embedded_start_offset()..next_block_start_offset;
                if snapshots.inactive.range(block).next().is_some() {
                    continue;
                }

                if update_snapshots {
                    let edit = MarkdownEdit {
                        range: snapshot_code_block.range(),
                        replacement: String::new(),
                        needs_update: true,
                    };
                    markdown_edits.propose(edit, &mut failures, failure_line);
                } else {
                    failures.push(
                        failure_line,
                        vec![Failure::new(
                            "This code block has a `snapshot` code block but no `# snapshot` \
                            assertions. Remove the `snapshot` code block or add a `# snapshot:` \
                            assertion.",
                        )],
                    );
                }
            }

            continue;
        };

        let rendered = render_diagnostics(db, tool_name, block_diagnostics);
        let actual = snapshot_filter(&apply_snapshot_filters(&rendered));

        let Some(snapshot_code_block) = code_block.inline_snapshot_block() else {
            if update_snapshots {
                let edit = MarkdownEdit {
                    range: TextRange::empty(code_block.backtick_offsets().end()),
                    replacement: render_inline_snapshot("\n\n", &actual),
                    needs_update: true,
                };
                markdown_edits.propose(edit, &mut failures, failure_line);
            } else {
                let first_range = first_diagnostic.primary_span().unwrap().range().unwrap();
                let line = line_index.line_index(first_range.start());
                failures.push(
                    line,
                    vec![Failure::new(format!(
                        "Add a `snapshot` block for this `# snapshot` assertion, \
                        or set `{MDTEST_UPDATE_SNAPSHOTS}=1` to insert one automatically",
                    ))],
                );
            }
            continue;
        };

        if update_snapshots {
            // Record matching renderings too: another run may render this shared
            // snapshot differently and must not be allowed to overwrite it.
            let edit = MarkdownEdit {
                range: snapshot_code_block.range(),
                replacement: render_inline_snapshot("", &actual),
                needs_update: snapshot_code_block.expected != actual,
            };
            markdown_edits.propose(edit, &mut failures, failure_line);
        } else if snapshot_code_block.expected != actual {
            failures.push(
                failure_line,
                vec![
                    Failure::new(format_args!(
                        "inline diagnostics snapshot are out of date; \
                        set `{MDTEST_UPDATE_SNAPSHOTS}=1` to update the `snapshot` block",
                    ))
                    .with_diff(snapshot_code_block.expected.to_string(), actual),
                ],
            );
        }
    }

    failures.is_empty().ok_or(failures)
}

fn render_diagnostics(db: &dyn Db, tool_name: &'static str, diagnostics: &[Diagnostic]) -> String {
    let mut rendered = String::new();
    for diag in diagnostics {
        writeln!(rendered, "{}", render_diagnostic(db, tool_name, diag)).unwrap();
    }

    rendered.trim_end_matches('\n').to_string()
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
    pub(crate) diagnostics: &'a [&'a Diagnostic],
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
