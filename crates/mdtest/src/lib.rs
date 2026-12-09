use std::backtrace::BacktraceStatus;
use std::collections::{BTreeMap, btree_map::Entry};
use std::fmt::{Display, Write};

use camino::Utf8Path;
use colored::Colorize;
use path_slash::PathExt;
use similar::{ChangeTag, TextDiff};

use ruff_db::Db;
use ruff_db::diagnostic::{Diagnostic, DisplayDiagnosticConfig};
use ruff_db::files::File;
use ruff_db::panic::{PanicError, catch_unwind};
use ruff_db::source::line_index;
use ruff_db::system::{SystemPath, SystemPathBuf};
use ruff_diagnostics::Applicability;
use ruff_python_ast::PythonVersion;
use ruff_source_file::{LineIndex, OneIndexed};
use ruff_text_size::{Ranged, TextRange, TextSize};

use crate::matcher::Failure;
use crate::parser::{BacktickOffsets, EmbeddedFileSourceMap, MarkdownTest};

/// Filter which tests to run in mdtest.
///
/// Only tests whose names contain this filter string will be executed.
const MDTEST_TEST_FILTER: &str = "MDTEST_TEST_FILTER";

/// If set to a value other than "0", updates the content of inline snapshots.
const MDTEST_UPDATE_SNAPSHOTS: &str = "MDTEST_UPDATE_SNAPSHOTS";

/// Add GitHub Actions annotations to mdtest failure output.
///
/// If set (to any value), mdtest also emits errors as GitHub Actions workflow commands.
const MDTEST_GITHUB_ANNOTATIONS_FORMAT: &str = "MDTEST_GITHUB_ANNOTATIONS_FORMAT";

mod assertion;
mod diagnostic;
pub mod matcher;
pub mod parser;

/// Options that customize how an mdtest suite is run.
#[derive(Debug, Clone, Copy, Default)]
pub struct RunOptions {
    /// The rule expected by an otherwise unqualified `# error` assertion.
    pub default_error_rule: Option<&'static str>,
    /// Name used to qualify assertions for this run.
    pub qualifier: Option<&'static str>,
    /// Names of all runs when the section is checked more than once.
    pub qualifiers: Option<&'static [&'static str]>,
}

/// Run `path` as a markdown test suite with given `title`.
///
/// Panic on test failure, and print failure details.
pub fn run<C>(
    absolute_fixture_path: &Utf8Path,
    relative_fixture_path: &Utf8Path,
    source: &str,
    test_name: &str,
    crate_name: &str,
    suite: &parser::MarkdownTestSuite<'_, C>,
    mut run_test: impl FnMut(
        &parser::MarkdownTest<'_, '_, C>,
        &mut String,
        OutputFormat,
    ) -> Result<(TestOutcome, MarkdownEdits), Failures>,
) -> anyhow::Result<()> {
    let output_format = output_format();

    let mut markdown_edits = MarkdownEdits::default();

    let filter = std::env::var(MDTEST_TEST_FILTER).ok();
    let mut any_failures = false;
    let mut assertion = String::new();
    for test in suite.tests() {
        if filter
            .as_ref()
            .is_some_and(|f| !(test.uncontracted_name().contains(f) || test.name() == *f))
        {
            continue;
        }

        // Buffer any immediate output from the test to emit after the header has been printed.
        let mut test_assertion = String::new();
        let result = run_test(&test, &mut test_assertion, output_format);

        let this_test_failed = result.is_err();
        any_failures = any_failures || this_test_failed;

        if this_test_failed {
            let _ = writeln!(assertion, "\n\n{}\n", test.name().bold().underline());
        }

        match result {
            Ok((_, edits)) => markdown_edits.extend(edits),
            Err(Failures::Markdown { offset, failure }) => {
                output_format.write_error(
                    &mut assertion,
                    relative_fixture_path.as_str(),
                    LineIndex::from_source_text(source).line_index(offset),
                    None,
                    &failure,
                );
            }
            Err(Failures::Files(failures)) => {
                let md_index = LineIndex::from_source_text(source);

                for test_failures in failures {
                    let source_map =
                        EmbeddedFileSourceMap::new(&md_index, test_failures.backtick_offsets);

                    for (relative_line_number, failures) in test_failures.by_line.iter() {
                        let file = relative_fixture_path.as_str();

                        let absolute_line_number =
                            match source_map.to_absolute_line_number(relative_line_number) {
                                Ok(line_number) => line_number,
                                Err(last_line_number) => {
                                    output_format.write_error(
                                        &mut assertion,
                                        file,
                                        last_line_number,
                                        test_failures.qualifier,
                                        &Failure::new(
                                            "Found a trailing assertion comment \
                                            (e.g., `# revealed:` or `# error:`) \
                                            not followed by any statement.",
                                        ),
                                    );

                                    continue;
                                }
                            };

                        for failure in failures {
                            output_format.write_error(
                                &mut assertion,
                                file,
                                absolute_line_number,
                                test_failures.qualifier,
                                failure,
                            );
                        }
                    }
                }
            }
        }

        if this_test_failed {
            assertion.push_str(&test_assertion);

            let escaped_test_name = test.name().replace('\'', "\\'");
            let _ = writeln!(
                assertion,
                "\nTo rerun this specific test, \
                set the environment variable: {MDTEST_TEST_FILTER}='{escaped_test_name}'",
            );
            let _ = writeln!(
                assertion,
                "{MDTEST_TEST_FILTER}='{escaped_test_name}' cargo test -p {crate_name} \
                --test mdtest -- {test_name}",
            );

            let _ = writeln!(assertion, "\n{}", "-".repeat(50));
        }
    }

    markdown_edits.apply(absolute_fixture_path, source);

    assert!(!any_failures, "{}", &assertion);

    Ok(())
}

/// Determine the output format from the `MDTEST_GITHUB_ANNOTATIONS_FORMAT` environment variable.
fn output_format() -> OutputFormat {
    if std::env::var(MDTEST_GITHUB_ANNOTATIONS_FORMAT).is_ok() {
        OutputFormat::GitHub
    } else {
        OutputFormat::Cli
    }
}

/// Defines the format in which mdtest should print an error to the terminal
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OutputFormat {
    /// The format `cargo test` should use by default.
    Cli,
    /// CLI failure details with GitHub Actions annotations.
    /// See <https://docs.github.com/en/actions/writing-workflows/choosing-what-your-workflow-does/workflow-commands-for-github-actions#setting-an-error-message>
    GitHub,
}

impl OutputFormat {
    /// Write a test error in the appropriate format.
    ///
    /// Errors are appended to `assertion_buf` so they appear in the panic message.
    /// GitHub annotations are also printed on separate lines so the runner can
    /// recognize them when the test runner displays captured output.
    #[expect(clippy::print_stdout)]
    fn write_error(
        self,
        assertion_buf: &mut String,
        file: &str,
        line: OneIndexed,
        qualifier: Option<&str>,
        failure: &Failure,
    ) {
        let prefix = qualifier
            .map(|name| format!("[{name}] "))
            .unwrap_or_default();
        let _ = writeln!(
            assertion_buf,
            "{file_line} {prefix}{message}",
            file_line = format!("{file}:{line}").cyan(),
            message = Indented(failure.message()),
        );
        if let Some((expected, actual)) = failure.diff() {
            let _ = render_diff(assertion_buf, actual, expected);
        }
        if matches!(self, Self::GitHub) {
            println!(
                "::error file={file},line={line}::{prefix}{message}",
                message = failure.message()
            );
        }
    }

    /// Write a module-resolution inconsistency in the appropriate format.
    ///
    /// Include CLI details in the panic message and emit a GitHub annotation
    /// when requested.
    #[expect(clippy::print_stdout)]
    pub fn write_inconsistency(
        self,
        assertion_buf: &mut String,
        fixture_path: &Utf8Path,
        inconsistency: &impl Display,
    ) {
        let info = fixture_path.to_string().cyan();
        let _ = writeln!(assertion_buf, "  {info} {inconsistency}");
        if matches!(self, Self::GitHub) {
            println!("::error file={fixture_path}::{inconsistency}");
        }
    }
}

/// Indents every line except the first when formatting `T` by four spaces.
///
/// ## Examples
/// Wrapping the message part indents the `error[...]` diagnostic frame by four spaces:
///
/// ```text
/// crates/ty_python_semantic/resources/mdtest/mro.md:465 Fixing the diagnostics caused a fatal error:
///        error[internal-error]: Applying fixes introduced a syntax error. Reverting changes.
///        --> src/mdtest_snippet.py:1:1
///        info: This indicates a bug in ty.
/// ```
struct Indented<T>(T);

impl<T> std::fmt::Display for Indented<T>
where
    T: std::fmt::Display,
{
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let mut w = IndentingWriter {
            f,
            at_line_start: false,
        };
        write!(&mut w, "{}", self.0)
    }
}

struct IndentingWriter<'a, 'b> {
    f: &'a mut std::fmt::Formatter<'b>,
    at_line_start: bool,
}

impl Write for IndentingWriter<'_, '_> {
    fn write_str(&mut self, s: &str) -> std::fmt::Result {
        for part in s.split_inclusive('\n') {
            if self.at_line_start {
                self.f.write_str("    ")?;
            }
            self.f.write_str(part)?;
            self.at_line_start = part.ends_with('\n');
        }

        Ok(())
    }
}

pub enum Failures {
    /// A failure at an offset in the Markdown fixture itself.
    Markdown { offset: TextSize, failure: Failure },
    /// Failures reported while checking the section's embedded files.
    Files(Vec<FileFailures>),
}

/// The failures for a single file in a test by line number.
pub struct FileFailures {
    /// Qualifier of the run that produced these failures.
    qualifier: Option<&'static str>,

    /// Positional information about the code block(s) to reconstruct absolute line numbers.
    backtick_offsets: Vec<BacktickOffsets>,

    /// The failures by lines in the file.
    by_line: matcher::FailuresByLine,
}

/// File in a test.
pub struct TestFile<'a> {
    pub file: ruff_db::files::File,

    /// Information about the checkable code block(s) that compose this file.
    pub code_blocks: Vec<parser::CodeBlock<'a>>,
}

impl TestFile<'_> {
    /// Check the file's diagnostic assertions and collect any inline snapshot updates.
    #[expect(clippy::too_many_arguments)]
    pub fn check_diagnostics(
        &self,
        db: &dyn Db,
        tool_name: &'static str,
        python_version: PythonVersion,
        diagnostics: &[Diagnostic],
        options: RunOptions,
        edits: &mut MarkdownEdits,
        snapshot_filter: impl Fn(&str) -> String,
    ) -> Result<(), FileFailures> {
        matcher::match_file(db, self.file, python_version, diagnostics, options)
            .and_then(|inline| {
                validate_inline_snapshot(db, tool_name, self, &inline, edits, snapshot_filter)
            })
            .map_err(|by_line| self.failures(by_line, options.qualifier))
    }

    /// Associate failures in this run with the file's code blocks for reporting in Markdown.
    pub fn failures(
        &self,
        by_line: matcher::FailuresByLine,
        qualifier: Option<&'static str>,
    ) -> FileFailures {
        FileFailures {
            qualifier,
            backtick_offsets: self
                .code_blocks
                .iter()
                .map(parser::CodeBlock::backtick_offsets)
                .collect(),
            by_line,
        }
    }
}

/// Replace `<path-to-site-packages>` with the platform-specific path in a Python environment.
pub fn expand_site_packages_placeholder(
    path: &SystemPath,
    python_version: PythonVersion,
) -> Option<SystemPathBuf> {
    let component_index = path
        .components()
        .position(|component| component.as_str() == "<path-to-site-packages>")?;

    let mut components = path.components();
    let mut expanded: SystemPathBuf = components.by_ref().take(component_index).collect();
    if cfg!(target_os = "windows") {
        expanded.extend(["Lib", "site-packages"]);
    } else {
        expanded.push("lib");
        expanded.push(format!("python{python_version}"));
        expanded.push("site-packages");
    }
    expanded.extend(components.skip(1));

    Some(expanded)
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

pub fn render_diagnostic(db: &dyn Db, tool_name: &'static str, diagnostic: &Diagnostic) -> String {
    diagnostic
        .display(&db, &diagnostic_display_config(tool_name))
        .to_string()
}

fn render_diagnostics(db: &dyn Db, tool_name: &'static str, diagnostics: &[Diagnostic]) -> String {
    let mut rendered = String::new();
    for diag in diagnostics {
        writeln!(rendered, "{}", render_diagnostic(db, tool_name, diag)).unwrap();
    }

    rendered.trim_end_matches('\n').to_string()
}

fn is_update_inline_snapshots_enabled() -> bool {
    let is_enabled: std::sync::LazyLock<_> = std::sync::LazyLock::new(|| {
        std::env::var_os(MDTEST_UPDATE_SNAPSHOTS).is_some_and(|v| v != "0")
    });
    *is_enabled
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

fn validate_inline_snapshot(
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
                    replacement: format!("\n\n```snapshot\n{actual}\n```"),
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
                replacement: format!("```snapshot\n{actual}\n```"),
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

fn render_diff(f: &mut dyn std::fmt::Write, expected: &str, actual: &str) -> std::fmt::Result {
    let diff = TextDiff::from_lines(expected, actual);

    writeln!(f, "{}", "--- expected".red())?;
    writeln!(f, "{}", "+++ actual".green())?;

    let mut unified = diff.unified_diff();
    let unified = unified.header("expected", "actual");

    for hunk in unified.iter_hunks() {
        writeln!(f, "{}", hunk.header())?;

        for change in hunk.iter_changes() {
            let value = change.value();
            match change.tag() {
                ChangeTag::Equal => write!(f, " {value}")?,
                ChangeTag::Delete => {
                    write!(f, "{}{}", "-".red(), value.red())?;
                }
                ChangeTag::Insert => {
                    write!(f, "{}{}", "+".green(), value.green()).unwrap();
                }
            }

            if !diff.newline_terminated() || change.missing_newline() {
                writeln!(f)?;
            }
        }
    }

    Ok(())
}

/// Proposed inline snapshot updates, ordered by their position in the Markdown fixture.
#[derive(Debug, Default)]
pub struct MarkdownEdits {
    by_start: BTreeMap<TextSize, MarkdownEdit>,
}

impl MarkdownEdits {
    fn propose(
        &mut self,
        edit: MarkdownEdit,
        failures: &mut matcher::FailuresByLine,
        failure_line: OneIndexed,
    ) {
        match self.by_start.entry(edit.range.start()) {
            Entry::Vacant(entry) => {
                entry.insert(edit);
            }
            Entry::Occupied(entry) if entry.get() != &edit => failures.push(
                failure_line,
                vec![Failure::new(
                    "Test runs proposed different updates for this snapshot. \
                     Configure this section to run in a single mode.",
                )],
            ),
            Entry::Occupied(_) => {}
        }
    }

    /// Collect the edits from a passing section, whose ranges are disjoint from other sections.
    fn extend(&mut self, section: Self) {
        self.by_start.extend(section.by_start);
    }

    fn apply(self, absolute_fixture_path: &Utf8Path, source: &str) {
        if self.by_start.is_empty() {
            return;
        }

        let mut updated = None;
        for edit in self.by_start.into_values().rev() {
            if !edit.needs_update {
                continue;
            }
            updated
                .get_or_insert_with(|| source.to_string())
                .replace_range(
                    edit.range.start().to_usize()..edit.range.end().to_usize(),
                    &edit.replacement,
                );
        }

        if let Some(updated) = updated
            && let Err(err) = std::fs::write(absolute_fixture_path, updated)
        {
            tracing::error!("Failed to write updated inline snapshots in: {err}");
        }
    }
}

#[derive(Debug, PartialEq, Eq)]
struct MarkdownEdit {
    range: TextRange,
    replacement: String,
    /// Whether the rendered snapshot differs from the existing snapshot content.
    needs_update: bool,
}

fn create_diagnostic_snapshot<'d, C>(
    db: &dyn Db,
    tool_name: &'static str,
    relative_fixture_path: &Utf8Path,
    test: &parser::MarkdownTest<'_, '_, C>,
    diagnostics: impl IntoIterator<Item = &'d Diagnostic>,
) -> String {
    let mut snapshot = String::new();
    writeln!(snapshot).unwrap();
    writeln!(snapshot, "---").unwrap();
    writeln!(snapshot, "mdtest name: {}", test.uncontracted_name()).unwrap();
    writeln!(
        snapshot,
        "mdtest path: {}",
        relative_fixture_path.as_std_path().to_slash_lossy()
    )
    .unwrap();
    writeln!(snapshot, "---").unwrap();
    writeln!(snapshot).unwrap();

    let source_heading = if test
        .files()
        .all(|file| matches!(file.lang, "py" | "python" | "pyi" | "ipynb"))
    {
        "Python source files"
    } else {
        "Source files"
    };
    writeln!(snapshot, "# {source_heading}").unwrap();
    writeln!(snapshot).unwrap();
    for file in test.files() {
        writeln!(snapshot, "## {}", file.relative_path().replace('\\', "/")).unwrap();
        writeln!(snapshot).unwrap();
        // Note that we don't use ```py here because the line numbering
        // we add makes it invalid Python. This sacrifices syntax
        // highlighting when you look at the snapshot on GitHub,
        // but the line numbers are extremely useful for analyzing
        // snapshots. So we keep them.
        writeln!(snapshot, "```").unwrap();

        let line_number_width = file.code.lines().count().to_string().len();
        for (i, line) in file.code.lines().enumerate() {
            let line_number = i + 1;
            writeln!(snapshot, "{line_number:>line_number_width$} | {line}").unwrap();
        }
        writeln!(snapshot, "```").unwrap();
        writeln!(snapshot).unwrap();
    }

    writeln!(snapshot, "# Diagnostics").unwrap();
    writeln!(snapshot).unwrap();
    for (index, diagnostic) in diagnostics.into_iter().enumerate() {
        if index > 0 {
            writeln!(snapshot).unwrap();
        }
        writeln!(snapshot, "```").unwrap();
        write!(snapshot, "{}", render_diagnostic(db, tool_name, diagnostic)).unwrap();
        writeln!(snapshot, "```").unwrap();
    }
    snapshot
}

/// Run a function over an embedded test file, catching any panics that occur in the process.
///
/// If no panic occurs, the result of the function is returned as an `Ok()` variant.
///
/// If a panic occurs, a nicely formatted [`FileFailures`] is returned as an `Err()` variant to
/// be formatted into a diagnostic message by callers.
pub fn attempt_test<'a, T, F>(
    test_fn: F,
    test_file: &'a TestFile<'a>,
) -> Result<T, AttemptTestError<'a>>
where
    F: FnOnce(File) -> T + std::panic::UnwindSafe,
{
    catch_unwind(|| test_fn(test_file.file)).map_err(|info| AttemptTestError { info, test_file })
}

pub struct AttemptTestError<'a> {
    pub info: PanicError,
    test_file: &'a TestFile<'a>,
}

impl AttemptTestError<'_> {
    pub fn into_file_failures(
        self,
        db: &dyn Db,
        action: &str,
        clarification: Option<&str>,
        qualifier: Option<&'static str>,
    ) -> FileFailures {
        let info = self.info;

        let mut by_line = matcher::FailuresByLine::default();
        let mut messages = vec![];
        match info.location {
            Some(location) => messages.push(Failure::new(format_args!(
                "Attempting to {action} caused a panic at {location}"
            ))),
            None => messages.push(Failure::new(format_args!(
                "Attempting to {action} caused a panic at an unknown location",
            ))),
        }
        if let Some(clarification) = clarification {
            messages.push(Failure::new(clarification));
        }
        messages.push(Failure::new(""));
        messages.push(Failure::new(info.payload));
        messages.push(Failure::new(""));

        if let Some(backtrace) = info.backtrace {
            match backtrace.status() {
                BacktraceStatus::Disabled => {
                    let msg = "run with `RUST_BACKTRACE=1` environment variable to \
                         a backtrace";
                    messages.push(Failure::new(msg));
                }
                BacktraceStatus::Captured => {
                    messages.extend(backtrace.to_string().split('\n').map(Failure::new));
                }
                _ => {}
            }
        }

        if let Some(backtrace) = info.salsa_backtrace {
            salsa::attach(db, || {
                messages.extend(format!("{backtrace:#}").split('\n').map(Failure::new));
            });
        }

        by_line.push(OneIndexed::from_zero_indexed(0), messages);

        self.test_file.failures(by_line, qualifier)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TestOutcome {
    Success,
    Skipped,
}

pub fn check_panic<C>(test: &MarkdownTest<'_, '_, C>, panic_info: Option<PanicError>) {
    match panic_info {
        Some(panic_info) => {
            let expected_message = test
                .should_expect_panic()
                .expect("panic_info is only set when `should_expect_panic` is `Ok`");

            if let Some(expected_message) = expected_message {
                let message = panic_info.payload.to_string();
                assert!(
                    message.contains(expected_message),
                    "Test `{}` is expected to panic with `{expected_message}`, \
                    but panicked with `{message}` instead.",
                    test.name(),
                );
            }
        }
        None => {
            if let Ok(message) = test.should_expect_panic() {
                if let Some(message) = message {
                    panic!(
                        "Test `{}` is expected to panic with `{message}`, but it didn't.",
                        test.name()
                    );
                }
                panic!("Test `{}` is expected to panic but it didn't.", test.name());
            }
        }
    }
}

pub fn snapshot_diagnostics<C>(
    test: &MarkdownTest<'_, '_, C>,
    db: &dyn Db,
    tool_name: &'static str,
    relative_fixture_path: &Utf8Path,
    snapshot_path: &Utf8Path,
    diagnostics: &[Diagnostic],
    mut snapshot_filter: impl FnMut(&Diagnostic) -> bool,
) {
    if test.snapshot_diagnostics_offset().is_some() {
        assert!(
            !diagnostics.is_empty(),
            "Test `{}` requested snapshotting diagnostics but it didn't produce any.",
            test.name()
        );

        let snapshot = crate::create_diagnostic_snapshot(
            db,
            tool_name,
            relative_fixture_path,
            test,
            diagnostics
                .iter()
                .filter(|diagnostic| snapshot_filter(diagnostic)),
        );
        let snapshot = apply_snapshot_filters(&snapshot);

        let name = test.name().replace(' ', "_").replace(':', "__");
        insta::with_settings!(
            {
                snapshot_path => snapshot_path,
                input_file => name.clone(),
                prepend_module_to_snapshot => false,
            },
            { insta::assert_snapshot!(name, snapshot) }
        );
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::{apply_snapshot_filters, normalize_windows_snapshot_paths};
    use ruff_db::Db;
    use ruff_db::files::Files;
    use ruff_db::system::{DbWithTestSystem, System, TestSystem};
    use ruff_db::vendored::VendoredFileSystem;
    use ruff_python_trivia::textwrap::dedent;

    /// Database that can be used for testing.
    ///
    /// Uses an in-memory filesystem and an empty vendored filesystem. Since the
    /// parser only needs source text and line info, no typeshed stubs are required.
    #[salsa::db]
    #[derive(Default, Clone)]
    pub(crate) struct TestDb {
        storage: salsa::Storage<Self>,
        files: Files,
        system: TestSystem,
        vendored: VendoredFileSystem,
    }

    impl TestDb {
        pub(crate) fn setup() -> Self {
            Self::default()
        }
    }

    #[salsa::db]
    impl Db for TestDb {
        fn vendored(&self) -> &VendoredFileSystem {
            &self.vendored
        }

        fn system(&self) -> &dyn System {
            &self.system
        }

        fn files(&self) -> &Files {
            &self.files
        }
    }

    impl DbWithTestSystem for TestDb {
        fn test_system(&self) -> &TestSystem {
            &self.system
        }

        fn test_system_mut(&mut self) -> &mut TestSystem {
            &mut self.system
        }
    }

    #[salsa::db]
    impl salsa::Database for TestDb {}

    #[test]
    fn preserves_site_packages_paths_in_inline_snapshots() {
        let rendered = " ::: .venv/lib/python3.10/site-packages/dependency.py:1:5";

        assert_eq!(apply_snapshot_filters(rendered), rendered);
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
}
