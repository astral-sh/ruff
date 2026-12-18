use std::backtrace::BacktraceStatus;
use std::collections::{BTreeMap, btree_map::Entry};
use std::fmt::{Display, Write};

use camino::Utf8Path;
use colored::Colorize;
use similar::{ChangeTag, TextDiff};

use ruff_db::Db;
use ruff_db::files::File;
use ruff_db::panic::{PanicError, catch_unwind};
use ruff_source_file::{LineIndex, OneIndexed, UniversalNewlines};
use ruff_text_size::{TextRange, TextSize};

pub use crate::diagnostic::{render_diagnostic, validate_inline_snapshot};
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

/// Runs the selected Markdown sections and reports assertion failures and
/// snapshot write errors together.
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
    ) -> Result<(TestOutcome, MarkdownEdits), Vec<FileFailures>>,
) -> anyhow::Result<()> {
    let output_format = output_format();

    let mut markdown_edits = MarkdownEdits::default();

    let filter = std::env::var(MDTEST_TEST_FILTER).ok();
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
        if this_test_failed {
            let _ = writeln!(assertion, "\n\n{}\n", test.name().bold().underline());
        }

        match result {
            Ok((_, edits)) => markdown_edits.extend(edits),
            Err(failures) => {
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

    if let Err(error) = markdown_edits.apply(absolute_fixture_path, source) {
        output_format.write_failure(
            &mut assertion,
            relative_fixture_path,
            format_args!("Failed to write updated inline snapshots: {error}"),
        );
    }

    anyhow::ensure!(assertion.is_empty(), "{assertion}");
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
    /// Errors are appended to `assertion_buf` so they appear in the failure report.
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
            let _ = render_diff(assertion_buf, expected, actual);
        }
        if matches!(self, Self::GitHub) {
            println!(
                "::error file={file},line={line}::{prefix}{message}",
                message = failure.message()
            );
        }
    }

    /// Adds a section or fixture failure to the report and emits a GitHub
    /// annotation when requested.
    #[expect(clippy::print_stdout)]
    pub fn write_failure(
        self,
        assertion_buf: &mut String,
        fixture_path: &Utf8Path,
        message: impl Display,
    ) {
        let info = fixture_path.to_string().cyan();
        let _ = writeln!(assertion_buf, "  {info} {message}");
        if matches!(self, Self::GitHub) {
            println!("::error file={fixture_path}::{message}");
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

fn is_update_inline_snapshots_enabled() -> bool {
    let is_enabled: std::sync::LazyLock<_> = std::sync::LazyLock::new(|| {
        std::env::var_os(MDTEST_UPDATE_SNAPSHOTS).is_some_and(|v| v != "0")
    });
    *is_enabled
}

fn render_inline_snapshot(prefix: &str, content: &str) -> String {
    // A snapshot can itself contain Markdown, for example in a docstring.
    let longest = content
        .universal_newlines()
        .map(|line| parser::closing_fence_len(&line))
        .max()
        .unwrap_or(0);
    let fence = "`".repeat(3.max(longest + 1));
    format!("{prefix}{fence}snapshot\n{content}\n{fence}")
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

    fn apply(self, absolute_fixture_path: &Utf8Path, source: &str) -> std::io::Result<()> {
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

        if let Some(updated) = updated {
            std::fs::write(absolute_fixture_path, updated)?;
        }
        Ok(())
    }
}

#[derive(Debug, PartialEq, Eq)]
struct MarkdownEdit {
    range: TextRange,
    replacement: String,
    /// Whether the rendered snapshot differs from the existing snapshot content.
    needs_update: bool,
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

#[cfg(test)]
pub(crate) mod tests {
    use std::sync::Arc;

    use ruff_db::Db;
    use ruff_db::files::Files;
    use ruff_db::system::{DbWithTestSystem, System, TestSystem};
    use ruff_db::vendored::VendoredFileSystem;
    use ruff_source_file::OneIndexed;

    #[test]
    fn snapshot_diff_removes_expected_and_adds_actual() {
        let failure = super::Failure::new("snapshot mismatch")
            .with_diff("saved output".to_owned(), "current output".to_owned());
        let mut report = String::new();
        super::OutputFormat::Cli.write_error(
            &mut report,
            "test.md",
            OneIndexed::MIN,
            None,
            &failure,
        );

        let mut changes = report.lines().filter(|line| line.contains("output"));
        assert!(
            changes
                .next()
                .is_some_and(|line| line.contains('-') && line.contains("saved output"))
        );
        assert!(
            changes
                .next()
                .is_some_and(|line| line.contains('+') && line.contains("current output"))
        );
    }

    /// Database that can be used for testing.
    ///
    /// Uses an in-memory filesystem and an empty vendored filesystem. Since the
    /// parser only needs source text and line info, no typeshed stubs are required.
    #[salsa::db]
    #[derive(Default, Clone)]
    pub(crate) struct TestDb {
        storage: salsa::Storage<Self>,
        files: Arc<Files>,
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
}
