use std::backtrace::BacktraceStatus;
use std::cell::OnceCell;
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

pub use crate::diagnostic::{DiagnosticAssertions, render_diagnostic};
pub use crate::failure::Failure;
use crate::failure::OutputFormat;
use crate::parser::{CodeBlock, EmbeddedFile, MarkdownTest, MarkdownTestSuite};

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
mod failure;
mod matcher;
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

/// The location of a Markdown fixture and the names needed to rerun it.
pub struct Fixture<'a> {
    /// Path used when writing updated snapshots.
    pub path: &'a Utf8Path,
    /// Path relative to the workspace root for failure reports and GitHub annotations.
    pub relative_path: &'a Utf8Path,
    /// Test filter to pass to the mdtest binary when rerunning the fixture.
    pub test_name: &'a str,
    /// Cargo package that owns the mdtest binary.
    pub crate_name: &'a str,
}

impl<C> MarkdownTestSuite<'_, C> {
    /// Runs each selected section with its own assertion context.
    ///
    /// Returning an error fails the section. Failures recorded on the context
    /// count even if the runner returns `Ok(())`. Only passing sections
    /// contribute snapshot updates. If writing those updates fails, the suite
    /// reports the write error alongside any section failures.
    pub fn run(
        &self,
        fixture: &Fixture<'_>,
        run_test: impl FnMut(&MarkdownTest<'_, '_, C>, &mut TestContext<'_>) -> anyhow::Result<()>,
    ) -> anyhow::Result<()> {
        let filter = std::env::var(MDTEST_TEST_FILTER).ok();
        self.run_filtered(fixture, filter.as_deref(), run_test)
    }

    fn run_filtered(
        &self,
        fixture: &Fixture<'_>,
        filter: Option<&str>,
        mut run_test: impl FnMut(&MarkdownTest<'_, '_, C>, &mut TestContext<'_>) -> anyhow::Result<()>,
    ) -> anyhow::Result<()> {
        let output_format = output_format();
        let mut markdown_edits = MarkdownEdits::default();
        let mut assertion = String::new();
        let line_index = OnceCell::new();

        for test in self.tests() {
            if filter.is_some_and(|f| !(test.uncontracted_name().contains(f) || test.name() == f)) {
                continue;
            }

            let mut cx = TestContext {
                name: test.name(),
                path: fixture.relative_path,
                source: self.source,
                line_index: &line_index,
                output_format,
                failures: String::new(),
                edits: MarkdownEdits::default(),
            };
            if let Err(error) = run_test(&test, &mut cx) {
                cx.fail(format_args!("{error:#}"));
            }
            if cx.failures.is_empty() {
                markdown_edits.extend(cx.edits);
                continue;
            }

            let _ = writeln!(assertion, "\n\n{}\n", cx.name.bold().underline());
            assertion.push_str(&cx.failures);
            let escaped_test_name = cx.name.replace('\'', "\\'");
            let _ = writeln!(
                assertion,
                "\nTo rerun this specific test, \
                set the environment variable: {MDTEST_TEST_FILTER}='{escaped_test_name}'",
            );
            let _ = writeln!(
                assertion,
                "{MDTEST_TEST_FILTER}='{escaped_test_name}' cargo test -p {} \
                --test mdtest -- {}",
                fixture.crate_name, fixture.test_name,
            );
            let _ = writeln!(assertion, "\n{}", "-".repeat(50));
        }

        if let Some(offset) = self.markdown_crlf {
            // Saving the whole document with CRLF can change every example's input.
            // Report section failures, but don't update snapshots from those inputs.
            let line = line_index
                .get_or_init(|| LineIndex::from_source_text(self.source))
                .line_index(offset);
            output_format.write_error(
                &mut assertion,
                fixture.relative_path.as_str(),
                line,
                None,
                &Failure::new("Found CRLF in Markdown. Use LF outside code blocks."),
            );
        } else if let Err(error) = markdown_edits.apply(fixture.path, self.source) {
            output_format.write_failure(
                &mut assertion,
                fixture.relative_path,
                format_args!("Failed to write updated inline snapshots: {error}"),
            );
        }
        anyhow::ensure!(assertion.is_empty(), "{assertion}");
        Ok(())
    }
}

/// The failures and pending snapshot updates for one Markdown section.
///
/// Share the context across all runs of a section so conflicting snapshot
/// assertions are reported together.
pub struct TestContext<'a> {
    name: String,
    path: &'a Utf8Path,
    source: &'a str,
    line_index: &'a OnceCell<LineIndex>,
    output_format: OutputFormat,
    failures: String,
    edits: MarkdownEdits,
}

impl TestContext<'_> {
    /// Reports a failure on the first line of a code block.
    pub fn fail_block(&mut self, block: &CodeBlock<'_>, failure: &Failure) {
        self.write_error(self.block_line(block), None, failure);
    }

    fn fail_snapshot(
        &mut self,
        block: &CodeBlock<'_>,
        qualifier: Option<&str>,
        error: SnapshotError,
    ) {
        // An empty block shares its embedded offset with the next block. Use the
        // Markdown fences directly so the report points to the snapshot to remove.
        let line = match &error {
            SnapshotError::Unexpected(_) if let Some(snapshot) = block.inline_snapshot_block() => {
                self.line_index().line_index(snapshot.start())
            }
            _ => self.block_line(block),
        };
        self.write_error(line, qualifier, &error.into());
    }

    /// Reports a failure on a line in the concatenated source of `file`.
    /// The optional qualifier identifies the run that failed.
    pub fn fail_at(
        &mut self,
        file: &EmbeddedFile<'_>,
        line: OneIndexed,
        qualifier: Option<&str>,
        failure: &Failure,
    ) {
        self.failures_at(file, line, qualifier, std::slice::from_ref(failure));
    }

    /// Reports a failure that applies to the whole section.
    pub fn fail(&mut self, message: impl std::fmt::Display) {
        self.output_format
            .write_failure(&mut self.failures, self.path, message);
    }

    /// Logs why this section is skipped. Use `return cx.skip(reason)` before
    /// running any checks.
    pub fn skip(&self, reason: &str) -> anyhow::Result<()> {
        tracing::debug!(test = %self.name, reason, "Skipping mdtest section");
        Ok(())
    }

    /// Maps the source line to Markdown once and reports each failure separately.
    fn failures_at(
        &mut self,
        file: &EmbeddedFile<'_>,
        line: OneIndexed,
        qualifier: Option<&str>,
        failures: &[Failure],
    ) {
        let line = file.markdown_line(self.line_index(), line);
        for failure in failures {
            self.write_error(line, qualifier, failure);
        }
    }

    /// Returns the snapshot entry for a block. Leave it untouched when another
    /// run is responsible for the snapshot.
    pub fn snapshot<'a>(&'a mut self, block: &'a CodeBlock<'_>) -> SnapshotEntry<'a> {
        static UPDATE_SNAPSHOTS: LazyLock<bool> =
            LazyLock::new(|| std::env::var_os(MDTEST_UPDATE_SNAPSHOTS).is_some_and(|v| v != "0"));

        SnapshotEntry {
            edits: UPDATE_SNAPSHOTS.then_some(&mut self.edits),
            block,
            language: None,
        }
    }

    fn block_line(&self, block: &CodeBlock<'_>) -> OneIndexed {
        self.line_index()
            .line_index(block.backtick_offsets().start())
            .saturating_add(1)
    }

    fn line_index(&self) -> &LineIndex {
        self.line_index
            .get_or_init(|| LineIndex::from_source_text(self.source))
    }

    fn write_error(&mut self, line: OneIndexed, qualifier: Option<&str>, failure: &Failure) {
        self.output_format.write_error(
            &mut self.failures,
            self.path.as_str(),
            line,
            qualifier,
            failure,
        );
    }
}

/// Determine the output format from the `MDTEST_GITHUB_ANNOTATIONS_FORMAT` environment variable.
fn output_format() -> OutputFormat {
    if std::env::var(MDTEST_GITHUB_ANNOTATIONS_FORMAT).is_ok() {
        OutputFormat::GitHub
    } else {
        OutputFormat::Cli
    }
}

/// An embedded file paired with its handle in the runner's database.
pub struct TestFile<'a> {
    pub file: File,
    pub source: &'a EmbeddedFile<'a>,
}

/// The inline snapshot associated with one code block, which may be absent.
#[must_use = "call assert_matches or assert_absent to check the snapshot"]
pub struct SnapshotEntry<'a> {
    edits: Option<&'a mut MarkdownEdits>,
    block: &'a CodeBlock<'a>,
    language: Option<&'static str>,
}

impl SnapshotEntry<'_> {
    /// Sets the language for syntax highlighting when writing the snapshot.
    /// Assertions compare only the contents, regardless of the fence spelling.
    pub fn with_language(mut self, language: &'static str) -> Self {
        self.language = Some(language);
        self
    }

    /// Requires a snapshot containing exactly `actual`, inserting or replacing it in update mode.
    pub fn assert_matches(self, actual: &str) -> Result<(), SnapshotError> {
        if let Some(edits) = self.edits {
            return edits.update(self.block, Some(actual), self.language);
        }

        let Some(snapshot) = self.block.inline_snapshot_block() else {
            return Err(SnapshotError::Missing(MissingSnapshot {
                actual: actual.to_owned(),
            }));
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
    pub fn assert_absent(self) -> Result<(), SnapshotError> {
        if let Some(edits) = self.edits {
            return edits.update(self.block, None, self.language);
        }
        if let Some(snapshot) = self.block.inline_snapshot_block() {
            return Err(SnapshotError::Unexpected(UnexpectedSnapshot {
                expected: snapshot.expected.to_owned(),
            }));
        }
        Ok(())
    }
}

/// A failed inline snapshot assertion. Convert it to a [`Failure`] for the default report.
#[derive(Debug, thiserror::Error)]
pub enum SnapshotError {
    #[error(transparent)]
    Missing(MissingSnapshot),
    #[error("Unexpected output. Set `{MDTEST_UPDATE_SNAPSHOTS}=1` to update the snapshot.")]
    Mismatch { expected: String, actual: String },
    #[error(transparent)]
    Unexpected(UnexpectedSnapshot),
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

/// A required snapshot that is missing from the Markdown source.
#[derive(Debug, thiserror::Error)]
#[error(
    "Add a `snapshot` block after this code block or set \
     `{MDTEST_UPDATE_SNAPSHOTS}=1` to insert one automatically."
)]
pub struct MissingSnapshot {
    actual: String,
}

impl MissingSnapshot {
    /// Reports the missing snapshot with a diff from `input` to the actual output.
    #[must_use]
    pub fn diff_from(self, input: &str) -> Failure {
        Failure::new(&self).with_diff(input.to_owned(), self.actual)
    }
}

/// A saved snapshot for a block that should have none.
#[derive(Debug, thiserror::Error)]
#[error("Unexpected `snapshot` block. Set `{MDTEST_UPDATE_SNAPSHOTS}=1` to remove it.")]
pub struct UnexpectedSnapshot {
    expected: String,
}

impl UnexpectedSnapshot {
    /// Compares the saved snapshot with `actual` before suggesting removal.
    /// A redundant snapshot only needs the removal message.
    #[must_use]
    pub fn diff_to(self, actual: &str) -> Failure {
        if self.expected == actual {
            return Failure::new(self);
        }
        Failure::new("Unexpected `snapshot` block.")
            .with_diff(self.expected, actual.to_owned())
            .with_help(format!(
                "If this change is intentional, set `{MDTEST_UPDATE_SNAPSHOTS}=1` to remove the snapshot."
            ))
    }
}

/// Proposed inline snapshot updates, ordered by their position in the Markdown fixture.
#[derive(Debug, Default)]
struct MarkdownEdits {
    by_start: BTreeMap<TextSize, MarkdownEdit>,
}

impl MarkdownEdits {
    /// Records the requested snapshot for this block, rejecting conflicting updates.
    fn update(
        &mut self,
        block: &CodeBlock<'_>,
        actual: Option<&str>,
        language: Option<&'static str>,
    ) -> Result<(), SnapshotError> {
        let snapshot = block.inline_snapshot_block();
        let range = snapshot.map_or_else(
            || TextRange::empty(block.backtick_offsets().end()),
            Ranged::range,
        );

        // Record matching expectations too, including an absent snapshot. Another
        // run of the same block might request a different update.
        let edit = if snapshot.map(|snapshot| snapshot.expected) == actual
            && snapshot.is_none_or(|snapshot| snapshot.language == language)
        {
            MarkdownEdit::Unchanged
        } else if let Some(content) = actual {
            MarkdownEdit::Write {
                range,
                content: content.to_owned(),
                language,
            }
        } else {
            MarkdownEdit::Remove(range)
        };

        match self.by_start.entry(range.start()) {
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
        if self
            .by_start
            .values()
            .all(|edit| matches!(edit, MarkdownEdit::Unchanged))
        {
            return None;
        }

        let mut updated = String::with_capacity(source.len());
        let mut cursor = 0;
        for edit in self.by_start.into_values() {
            match edit {
                MarkdownEdit::Unchanged => {}
                MarkdownEdit::Write {
                    range,
                    content,
                    language,
                } => {
                    updated.push_str(&source[cursor..range.start().to_usize()]);
                    if range.is_empty() {
                        updated.push_str("\n\n");
                    }
                    render_snapshot(&mut updated, &content, language);
                    cursor = range.end().to_usize();
                }
                MarkdownEdit::Remove(range) => {
                    // Remove the blank line inserted along with the snapshot.
                    let before = &source[cursor..range.start().to_usize()];
                    updated.push_str(before.strip_suffix("\n\n").unwrap_or(before));
                    cursor = range.end().to_usize();
                }
            }
        }
        updated.push_str(&source[cursor..]);
        Some(updated)
    }
}

#[derive(Debug, PartialEq, Eq)]
enum MarkdownEdit {
    Unchanged,
    Write {
        range: TextRange,
        content: String,
        language: Option<&'static str>,
    },
    Remove(TextRange),
}

fn render_snapshot(output: &mut String, content: &str, language: Option<&str>) {
    // A snapshot can itself contain Markdown, for example in a docstring.
    let longest = content
        .universal_newlines()
        .map(|line| parser::closing_fence_len(&line))
        .max()
        .unwrap_or(0);
    let fence = "`".repeat(3.max(longest + 1));
    let needs_newline = !content.is_empty() && !content.ends_with(['\n', '\r']);

    output.push_str(&fence);
    output.push_str(language.unwrap_or("snapshot"));
    if language.is_some() || needs_newline {
        output.push_str(" {");
        if language.is_some() {
            output.push_str(r#"data-mdtest="snapshot""#);
            if needs_newline {
                output.push(' ');
            }
        }
        if needs_newline {
            let _ = write!(output, r#"{}="false""#, parser::TRAILING_NEWLINE);
        }
        output.push('}');
    }
    output.push('\n');

    output.push_str(content);
    if needs_newline {
        // The closing fence must start on its own line.
        output.push('\n');
    }
    output.push_str(&fence);
}

/// Run a function over an embedded test file, catching any panics that occur in the process.
///
/// If no panic occurs, the result of the function is returned as an `Ok()` variant.
///
/// Call [`AttemptTestError::report`] to report an unexpected panic.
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
    /// Reports the panic at the start of the embedded file.
    pub fn report(
        self,
        db: &dyn Db,
        cx: &mut TestContext<'_>,
        action: &str,
        clarification: Option<&str>,
        qualifier: Option<&str>,
    ) {
        let info = self.info;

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

        for message in messages {
            cx.fail_at(self.test_file.source, OneIndexed::MIN, qualifier, &message);
        }
    }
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
    use camino::Utf8Path;
    use insta::assert_snapshot;

    use super::{
        Failure, Fixture, MarkdownEdits, OutputFormat, SnapshotEntry, SnapshotError, parser,
    };
    use ruff_db::Db;
    use ruff_db::files::Files;
    use ruff_db::system::{DbWithTestSystem, System, TestSystem};
    use ruff_db::vendored::VendoredFileSystem;
    use ruff_python_trivia::textwrap::dedent;
    use ruff_source_file::OneIndexed;

    #[test]
    fn snapshot_diff_missing_newline_in_expected() {
        assert_snapshot!(render_mismatch("saved output", "current output\n"), @r"
        test.md:1 Unexpected output. Set `MDTEST_UPDATE_SNAPSHOTS=1` to update the snapshot.
        --- expected
        +++ actual
        @@ -1 +1 @@
        -saved output
        \ No newline at end of file
        +current output
        ");
    }

    #[test]
    fn snapshot_diff_missing_newline_in_actual() {
        assert_snapshot!(render_mismatch("x = 1\n", "x = 1"), @r"
        test.md:1 Unexpected output. Set `MDTEST_UPDATE_SNAPSHOTS=1` to update the snapshot.
        --- expected
        +++ actual
        @@ -1 +1 @@
        -x = 1
        +x = 1
        \ No newline at end of file
        ");
    }

    fn render_mismatch(expected: &str, actual: &str) -> String {
        colored::control::set_override(false);
        let failure = Failure::from(SnapshotError::Mismatch {
            expected: expected.to_owned(),
            actual: actual.to_owned(),
        });
        let mut report = String::new();
        OutputFormat::Cli.write_error(&mut report, "test.md", OneIndexed::MIN, None, &failure);
        report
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

    fn fixture() -> Fixture<'static> {
        Fixture {
            path: Utf8Path::new("test.md"),
            relative_path: Utf8Path::new("fixtures/test.md"),
            test_name: "test.md",
            crate_name: "mdtest",
        }
    }

    #[test]
    fn crlf_is_only_allowed_inside_code_blocks() -> anyhow::Result<()> {
        let source = dedent(
            "
            ```py
            x=1\r
            ```

            ```snapshot
            x = 1\r
            ```
            ",
        );
        let suite = parser::parse::<()>("test.md", &source, |()| Ok(()))?;
        suite.run_filtered(&fixture(), None, |_, _| Ok(()))?;

        let source = format!("{source}\nMore prose.\r\n");
        let suite = parser::parse::<()>("test.md", &source, |()| Ok(()))?;
        let report = suite
            .run_filtered(&fixture(), None, |_, _| anyhow::bail!("section failed"))
            .err()
            .context("expected a failure for CRLF in prose")?
            .to_string();
        assert!(report.contains("section failed"));
        assert!(report.contains("fixtures/test.md:10"));
        assert!(report.contains("Use LF outside code blocks."));
        Ok(())
    }

    #[test]
    fn runner_collects_failures_across_blocks_and_sections() -> anyhow::Result<()> {
        let source = dedent(
            "
            # First

            ```py
            x
            ```

            ```py
            ```

            ```snapshot
            ```

            ```py
            y
            ```

            # Second

            ```py
            z
            ```
            ",
        );
        let suite = parser::parse::<()>("test.md", &source, |()| Ok(()))?;
        let result = suite.run_filtered(&fixture(), None, |test, cx| {
            let file = test.files().next().context("missing file")?;
            if file.code == "z\n" {
                anyhow::bail!("setup failed");
            }
            let [x, empty, y] = file.code_blocks.as_slice() else {
                anyhow::bail!("expected three blocks in the first section");
            };
            cx.fail_block(x, &Failure::new("unexpected x"));
            let error = snapshot(empty, None)
                .assert_absent()
                .err()
                .context("expected a stale snapshot on the empty block")?;
            cx.fail_snapshot(empty, Some("stable"), error);
            cx.fail_block(y, &Failure::new("unexpected y"));
            Ok(())
        });
        let report = result
            .err()
            .context("expected an assertion report")?
            .to_string();
        assert!(report.contains("fixtures/test.md:5"));
        assert!(report.contains("unexpected x"));
        assert!(report.contains("fixtures/test.md:11"));
        assert!(report.contains("[stable] Unexpected `snapshot` block"));
        assert!(report.contains("fixtures/test.md:15"));
        assert!(report.contains("unexpected y"));
        assert!(report.contains("setup failed"));
        Ok(())
    }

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
        let Err(SnapshotError::Missing(missing)) = snapshot(&block, None).assert_matches("") else {
            anyhow::bail!("an empty snapshot still requires a snapshot block");
        };
        assert_eq!(missing.diff_from("x = 1").diff(), Some(("x = 1", "")));
        let updated = write_snapshot(&source, "")?;
        snapshot(&first_block(&updated)?, None).assert_matches("")?;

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
    fn unexpected_snapshot_shows_a_diff_for_changed_output() -> anyhow::Result<()> {
        let failure = unexpected_snapshot()?.diff_to("x=1");
        assert_eq!(failure.diff(), Some(("x = 1", "x=1")));
        Ok(())
    }

    #[test]
    fn unexpected_snapshot_omits_the_diff_for_identical_output() -> anyhow::Result<()> {
        let failure = unexpected_snapshot()?.diff_to("x = 1");
        assert!(failure.diff().is_none());
        Ok(())
    }

    #[test]
    fn snapshot_language_only_affects_the_fence() -> anyhow::Result<()> {
        let source = dedent(
            "
            ```py
            x=1
            ```
            ",
        );
        let plain = write_snapshot(&source, "x = 1")?;
        let block = first_block(&plain)?;
        snapshot(&block, None)
            .with_language("py")
            .assert_matches("x = 1")?;

        let mut edits = MarkdownEdits::default();
        snapshot(&block, Some(&mut edits))
            .with_language("py")
            .assert_matches("x = 1")?;
        let highlighted = edits
            .updated_source(&plain)
            .context("expected a new fence")?;
        assert!(
            highlighted
                .contains(r#"```py {data-mdtest="snapshot" data-mdtest-trailing-newline="false"}"#)
        );
        snapshot(&first_block(&highlighted)?, None).assert_matches("x = 1")?;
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
        snapshot(&first_block(&updated)?, None).assert_matches("x = 1")?;

        let updated = write_snapshot(&updated, "x = 1\r\n")?;
        assert!(updated.contains("\n\n```snapshot\nx = 1\r\n```"));
        snapshot(&first_block(&updated)?, None).assert_matches("x = 1\r\n")?;

        let mut edits = MarkdownEdits::default();
        snapshot(&first_block(&updated)?, Some(&mut edits)).assert_absent()?;
        assert_eq!(
            edits.updated_source(&updated).as_deref(),
            Some(source.as_ref())
        );
        Ok(())
    }

    fn unexpected_snapshot() -> anyhow::Result<super::UnexpectedSnapshot> {
        let source = dedent(
            "
            # Example

            ```py
            x=1
            ```
            ",
        );
        let markdown = write_snapshot(&source, "x = 1")?;
        let block = first_block(&markdown)?;
        let Err(SnapshotError::Unexpected(saved)) = snapshot(&block, None).assert_absent() else {
            anyhow::bail!("assert_absent should reject the saved snapshot");
        };
        Ok(saved)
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
        SnapshotEntry {
            edits,
            block,
            language: None,
        }
    }

    fn first_block(markdown: &str) -> anyhow::Result<parser::CodeBlock<'_>> {
        let suite = parser::parse::<()>("test.md", markdown, |()| Ok(()))?;
        let test = suite.tests().next().context("missing test")?;
        let file = test.files().next().context("missing file")?;
        file.code_blocks.first().cloned().context("missing block")
    }
}
