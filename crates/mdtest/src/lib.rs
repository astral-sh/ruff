use std::backtrace::BacktraceStatus;
use std::collections::{BTreeMap, btree_map::Entry};
use std::fmt::Write;
use std::sync::LazyLock;

use camino::Utf8Path;
use colored::Colorize;

use ruff_db::Db;
use ruff_db::files::File;
use ruff_db::panic::{PanicError, catch_unwind};
use ruff_source_file::{LineIndex, OneIndexed, UniversalNewlines};
use ruff_text_size::{Ranged, TextRange, TextSize};

pub use crate::diagnostic::{render_diagnostic, validate_inline_snapshot};
pub use crate::failure::{Failure, OutputFormat};
use crate::parser::{
    BacktickOffsets, CodeBlock, EmbeddedFile, EmbeddedFileSourceMap, MarkdownTest,
};

/// Filter which tests to run in mdtest.
///
/// Only tests whose names contain this filter string will be executed.
const MDTEST_TEST_FILTER: &str = "MDTEST_TEST_FILTER";

/// If set to a value other than "0", updates the content of inline snapshots.
const MDTEST_UPDATE_SNAPSHOTS: &str = "MDTEST_UPDATE_SNAPSHOTS";

static UPDATE_SNAPSHOTS: LazyLock<bool> =
    LazyLock::new(|| std::env::var_os(MDTEST_UPDATE_SNAPSHOTS).is_some_and(|v| v != "0"));

/// Add GitHub Actions annotations to mdtest failure output.
///
/// If set (to any value), mdtest also emits errors as GitHub Actions workflow commands.
const MDTEST_GITHUB_ANNOTATIONS_FORMAT: &str = "MDTEST_GITHUB_ANNOTATIONS_FORMAT";

mod assertion;
mod diagnostic;
mod failure;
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

/// The failures for a single file in a test by line number.
pub struct FileFailures {
    /// Qualifier of the run that produced these failures.
    qualifier: Option<&'static str>,

    /// Positional information about the code block(s) to reconstruct absolute line numbers.
    backtick_offsets: Vec<BacktickOffsets>,

    /// The failures by lines in the file.
    by_line: matcher::FailuresByLine,
}

/// An embedded file paired with its handle in the runner's database.
pub struct TestFile<'a> {
    pub file: File,
    pub source: &'a EmbeddedFile<'a>,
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
                .source
                .code_blocks
                .iter()
                .map(parser::CodeBlock::backtick_offsets)
                .collect(),
            by_line,
        }
    }
}

/// The inline snapshot associated with one code block, which may be absent.
#[must_use = "call assert_matches or assert_absent to check the snapshot"]
struct SnapshotEntry<'a> {
    edits: Option<&'a mut MarkdownEdits>,
    block: &'a CodeBlock<'a>,
}

impl SnapshotEntry<'_> {
    /// Requires a snapshot containing exactly `actual`, inserting or replacing it in update mode.
    fn assert_matches(self, actual: &str) -> Result<(), SnapshotError> {
        if let Some(edits) = self.edits {
            return edits.update(self.block, Some(actual));
        }

        let Some(snapshot) = self.block.inline_snapshot_block() else {
            return Err(SnapshotError::Missing);
        };
        if snapshot.expected != actual {
            return Err(SnapshotError::Mismatch {
                expected: snapshot.expected.to_owned(),
                actual: actual.to_owned(),
            });
        }
        Ok(())
    }

    /// Requires the block to have no snapshot, removing an existing one in update mode.
    fn assert_absent(self) -> Result<(), SnapshotError> {
        if let Some(edits) = self.edits {
            return edits.update(self.block, None);
        }
        if self.block.inline_snapshot_block().is_some() {
            return Err(SnapshotError::Unexpected);
        }
        Ok(())
    }
}

/// A failed inline snapshot assertion. Convert it to a [`Failure`] for the default report.
#[derive(Debug, thiserror::Error)]
enum SnapshotError {
    #[error(
        "Add a `snapshot` block after this code block or set \
         `{MDTEST_UPDATE_SNAPSHOTS}=1` to insert one automatically."
    )]
    Missing,
    #[error("Unexpected output. Set `{MDTEST_UPDATE_SNAPSHOTS}=1` to update the snapshot.")]
    Mismatch { expected: String, actual: String },
    #[error("Unexpected `snapshot` block. Set `{MDTEST_UPDATE_SNAPSHOTS}=1` to remove it.")]
    Unexpected,
    #[error(
        "Test runs proposed different updates for this snapshot. \
         Configure this section to run in a single mode."
    )]
    ConflictingUpdates,
}

impl From<SnapshotError> for Failure {
    fn from(error: SnapshotError) -> Self {
        let failure = Self::new(&error);
        if let SnapshotError::Mismatch { expected, actual } = error {
            failure.with_diff(expected, actual)
        } else {
            failure
        }
    }
}

/// Proposed inline snapshot updates, ordered by their position in the Markdown fixture.
#[derive(Debug, Default)]
pub struct MarkdownEdits {
    by_start: BTreeMap<TextSize, MarkdownEdit>,
}

impl MarkdownEdits {
    /// Records the requested snapshot for this block, rejecting conflicting updates.
    fn update(&mut self, block: &CodeBlock<'_>, actual: Option<&str>) -> Result<(), SnapshotError> {
        let snapshot = block.inline_snapshot_block();
        let range = snapshot.map_or_else(
            || TextRange::empty(block.backtick_offsets().end()),
            Ranged::range,
        );

        // Record matching expectations too, including an absent snapshot. Another
        // run of the same block might request a different update.
        let needs_update = snapshot.map(|snapshot| snapshot.expected) != actual;
        let replacement = match actual {
            Some(content) if needs_update => {
                let prefix = if snapshot.is_some() { "" } else { "\n\n" };
                // A snapshot can itself contain Markdown, for example in a docstring.
                let longest = content
                    .universal_newlines()
                    .map(|line| parser::closing_fence_len(&line))
                    .max()
                    .unwrap_or(0);
                let fence = "`".repeat(3.max(longest + 1));
                format!("{prefix}{fence}snapshot\n{content}\n{fence}")
            }
            _ => String::new(),
        };
        let edit = MarkdownEdit {
            range,
            replacement,
            needs_update,
        };

        match self.by_start.entry(edit.range.start()) {
            Entry::Vacant(entry) => {
                entry.insert(edit);
            }
            Entry::Occupied(entry) if entry.get() != &edit => {
                return Err(SnapshotError::ConflictingUpdates);
            }
            Entry::Occupied(_) => {}
        }
        Ok(())
    }

    /// Collect the edits from a passing section, whose ranges are disjoint from other sections.
    fn extend(&mut self, section: Self) {
        self.by_start.extend(section.by_start);
    }

    fn apply(self, path: &Utf8Path, source: &str) -> std::io::Result<()> {
        if let Some(updated) = self.updated_source(source) {
            std::fs::write(path, updated)?;
        }
        Ok(())
    }

    fn updated_source(self, source: &str) -> Option<String> {
        let mut updated = None;
        for edit in self.by_start.into_values().rev() {
            if !edit.needs_update {
                continue;
            }
            let mut start = edit.range.start().to_usize();
            // Remove the blank line inserted along with a snapshot that is no longer needed.
            if edit.replacement.is_empty() && source[..start].ends_with("\n\n") {
                start -= 2;
            }
            updated
                .get_or_insert_with(|| source.to_string())
                .replace_range(start..edit.range.end().to_usize(), &edit.replacement);
        }
        updated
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

    use anyhow::Context;

    use super::{Failure, MarkdownEdits, OutputFormat, SnapshotEntry, SnapshotError, parser};
    use ruff_db::Db;
    use ruff_db::files::Files;
    use ruff_db::system::{DbWithTestSystem, System, TestSystem};
    use ruff_db::vendored::VendoredFileSystem;
    use ruff_python_trivia::textwrap::dedent;
    use ruff_source_file::OneIndexed;

    #[test]
    fn snapshot_diff_removes_expected_and_adds_actual() {
        let failure = Failure::from(SnapshotError::Mismatch {
            expected: "saved output".to_owned(),
            actual: "current output".to_owned(),
        });
        let mut report = String::new();
        OutputFormat::Cli.write_error(&mut report, "test.md", OneIndexed::MIN, None, &failure);

        assert!(
            report
                .lines()
                .any(|line| line.contains('-') && line.contains("saved output")),
            "{report}"
        );
        assert!(
            report
                .lines()
                .any(|line| line.contains('+') && line.contains("current output")),
            "{report}"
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

    #[test]
    fn snapshot_absence_is_an_explicit_expectation() -> anyhow::Result<()> {
        let source = dedent(
            "
            # Example

            ```py
            x = 1
            ```
            ",
        );
        let block = first_block(&source)?;

        snapshot(&block, None).assert_absent()?;
        assert!(matches!(
            snapshot(&block, None).assert_matches(""),
            Err(SnapshotError::Missing)
        ));

        // An earlier run that checked for absence must prevent a later run
        // from inserting a snapshot for the same block.
        let mut edits = MarkdownEdits::default();
        snapshot(&block, Some(&mut edits)).assert_absent()?;
        assert!(matches!(
            snapshot(&block, Some(&mut edits)).assert_matches("output"),
            Err(SnapshotError::ConflictingUpdates)
        ));
        assert!(edits.updated_source(&source).is_none());
        Ok(())
    }

    #[test]
    fn snapshot_updates_preserve_prose_and_neighboring_blocks() -> anyhow::Result<()> {
        let source = dedent(
            "
            # Example

            ```py
            x=1
            ```

            More prose.

            ```py
            y = 2
            ```
            ",
        );

        let updated = write_snapshot(&source, "x = 1")?;
        let mut edits = MarkdownEdits::default();
        snapshot(&first_block(&updated)?, Some(&mut edits)).assert_absent()?;
        assert_eq!(
            edits.updated_source(&updated).as_deref(),
            Some(source.as_ref())
        );
        Ok(())
    }

    fn write_snapshot(markdown: &str, output: &str) -> anyhow::Result<String> {
        let mut edits = MarkdownEdits::default();
        let block = first_block(markdown)?;
        snapshot(&block, Some(&mut edits)).assert_matches(output)?;
        edits
            .updated_source(markdown)
            .context("missing snapshot update")
    }

    fn snapshot<'a>(
        block: &'a parser::CodeBlock<'_>,
        edits: Option<&'a mut MarkdownEdits>,
    ) -> SnapshotEntry<'a> {
        SnapshotEntry { edits, block }
    }

    fn first_block(markdown: &str) -> anyhow::Result<parser::CodeBlock<'_>> {
        let suite = parser::parse::<()>("test.md", markdown, |()| Ok(()))?;
        let test = suite.tests().next().context("missing test")?;
        let file = test.files().next().context("missing file")?;
        file.code_blocks.first().cloned().context("missing block")
    }
}
