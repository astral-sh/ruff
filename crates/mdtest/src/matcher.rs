//! Match [`Diagnostic`]s against assertions and produce test failure
//! messages for any mismatches.

use std::borrow::Cow;
use std::cmp::Ordering;
use std::sync::LazyLock;

use colored::Colorize;
use ruff_db::Db;
use ruff_db::PythonFile;
use ruff_db::diagnostic::{Diagnostic, DiagnosticId};
use ruff_db::parsed::parsed_module;
use ruff_db::source::{line_index, source_text};
use ruff_python_ast::PythonVersion;
use ruff_source_file::{LineIndex, OneIndexed};
use smallvec::SmallVec;

use crate::assertion::{
    AssertionSource, InlineFileAssertions, LineAssertions, ParsedAssertion, UnparsedAssertion,
};
use crate::diagnostic::SortedDiagnostics;
use crate::parser::CodeBlock;
use crate::{Failure, RunOptions, TestFile};

pub(super) fn match_file(
    db: &dyn Db,
    test_file: &TestFile<'_>,
    python_version: PythonVersion,
    diagnostics: &[Diagnostic],
    options: RunOptions,
) -> Result<Vec<DiagnosticSnapshot>, FailuresByLine> {
    let file = test_file.file;
    // Parse assertions from comments in the file, and get diagnostics from the file; both
    // ordered by line number.
    let source = source_text(db, file);
    let line_index = line_index(db, file);
    let (mut assertions, diagnostics) = if file.path(db).extension() == Some("toml") {
        let assertions =
            InlineFileAssertions::from_file(source.as_str(), AssertionSource::Toml, &line_index);
        let diagnostics = SortedDiagnostics::new(diagnostics, &|diagnostic_range| {
            line_index.line_index(diagnostic_range.start())
        });
        (assertions, diagnostics)
    } else {
        let parsed = parsed_module(db, PythonFile::new(db, file, python_version)).load(db);
        let tokens = parsed.tokens(db);
        let assertions = InlineFileAssertions::from_file(
            source.as_str(),
            AssertionSource::Python(tokens),
            &line_index,
        );

        // Sort diagnostics according to the line number of the starting offset of the token in
        // which the diagnostic appears. This can differ from the line containing the start of the
        // diagnostic range, for example for syntax errors inside stringized annotations.
        let diagnostics = SortedDiagnostics::new(diagnostics, &|diagnostic_range| {
            let token_start = tokens.token_range(diagnostic_range.start()).start();
            line_index.line_index(token_start)
        });
        (assertions, diagnostics)
    };

    let mut matcher = Matcher::new(&source, &line_index, &test_file.source.code_blocks, options);
    let mut failures = FailuresByLine::default();

    // Group stacked comments before filtering so a `# error(stable)` above
    // `# snapshot(preview)` still targets the statement below both comments.
    let qualifiers = options.qualifiers.unwrap_or(options.qualifier.as_slice());
    assertions.retain(|line_number, assertion| {
        let (UnparsedAssertion::Error(_, Some(qualifier))
        | UnparsedAssertion::Snapshot(_, Some(qualifier))) = assertion
        else {
            return true;
        };
        if Some(*qualifier) == options.qualifier {
            return true;
        }
        if options.qualifier.is_none() {
            return false;
        }
        if !qualifiers.contains(qualifier) {
            let message = format!(
                "No run matches `({qualifier})`. Available qualifiers: {}.",
                qualifiers.join(", ")
            );
            failures.push(line_number, vec![Failure::new(message)]);
        } else if matches!(assertion, UnparsedAssertion::Snapshot(..)) {
            matcher.mark_snapshot_inactive(line_number);
        }
        false
    });

    let mut line_diagnostics = diagnostics.iter_lines();

    // Get iterators over assertions and diagnostics grouped by line, in ascending line order.
    let mut line_assertions = assertions.into_iter();
    let mut current_assertions = line_assertions.next();
    let mut current_diagnostics = line_diagnostics.next();

    loop {
        match (&current_assertions, &current_diagnostics) {
            (Some(assertions), Some(diagnostics)) => {
                match assertions.line_number.cmp(&diagnostics.line_number) {
                    Ordering::Equal => {
                        // We have assertions and diagnostics on the same line; check for
                        // matches and error on any that don't match, then advance both
                        // iterators.
                        if let Err(messages) = matcher.match_line(diagnostics, assertions) {
                            failures.push(assertions.line_number, messages);
                        }

                        current_assertions = line_assertions.next();
                        current_diagnostics = line_diagnostics.next();
                    }
                    Ordering::Less => {
                        // We have assertions on an earlier line than diagnostics; report these
                        // assertions as all unmatched, and advance the assertions iterator.
                        failures.push(assertions.line_number, unmatched(&assertions.assertions));
                        current_assertions = line_assertions.next();
                    }
                    Ordering::Greater => {
                        // We have diagnostics on an earlier line than assertions; report these
                        // diagnostics as all unmatched, and advance the diagnostics iterator.
                        failures.push(diagnostics.line_number, unmatched(diagnostics));
                        current_diagnostics = line_diagnostics.next();
                    }
                }
            }
            (Some(assertions), None) => {
                let line = assertions.line_number;
                if line_index.line_start(line, &source).to_usize() == source.len() {
                    // Own-line assertions target the line after the last comment in the stack.
                    // At the end of the file, point to that comment instead.
                    let trailing = Failure::new(
                        "Found a trailing assertion comment \
                         (e.g., `# revealed:` or `# error:`) \
                         not followed by any statement.",
                    );
                    failures.push(line.saturating_sub(1), vec![trailing]);
                } else {
                    failures.push(line, unmatched(&assertions.assertions));
                }
                current_assertions = line_assertions.next();
            }
            (None, Some(diagnostics)) => {
                // We've exhausted assertions but still have diagnostics; report these
                // diagnostics as unmatched and advance the diagnostics iterator.
                failures.push(diagnostics.line_number, unmatched(diagnostics));
                current_diagnostics = line_diagnostics.next();
            }
            // When we've exhausted both diagnostics and assertions, break.
            (None, None) => break,
        }
    }

    if !failures.is_empty() {
        return Err(failures);
    }

    Ok(matcher.into_snapshots(db))
}

/// The snapshot expected for one block after matching the entire embedded file.
#[derive(Debug)]
pub(super) enum DiagnosticSnapshot {
    /// Only another run has snapshot assertions for this block.
    Inactive,
    /// A snapshot here would be redundant.
    Absent,
    /// Diagnostics selected by active assertions, in rendering order.
    Diagnostics {
        first_line: OneIndexed,
        diagnostics: Vec<Diagnostic>,
    },
}

/// Failures for one embedded file, grouped by source line.
#[derive(Debug, Default)]
pub(super) struct FailuresByLine(Vec<LineFailures>);

impl FailuresByLine {
    fn push(&mut self, line_number: OneIndexed, messages: Vec<Failure>) {
        self.0.push(LineFailures {
            line_number,
            messages,
        });
    }

    fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// Yields each group of failures in the order it was recorded.
    pub(super) fn iter(&self) -> impl Iterator<Item = (OneIndexed, &[Failure])> {
        self.0
            .iter()
            .map(|line| (line.line_number, line.messages.as_slice()))
    }
}

/// Failures that refer to the same line in the embedded file.
#[derive(Debug)]
struct LineFailures {
    line_number: OneIndexed,
    messages: Vec<Failure>,
}

trait Unmatched {
    fn unmatched(&self) -> Failure;
}

fn unmatched<'a, T: Unmatched + 'a>(unmatched: &'a [T]) -> Vec<Failure> {
    unmatched.iter().map(Unmatched::unmatched).collect()
}

trait UnmatchedWithColumn {
    fn unmatched_with_column(&self, column: OneIndexed) -> Failure;
}

// This is necessary since we only parse assertions lazily,
// and sometimes we know before parsing any assertions that an assertion will be unmatched,
// e.g. if we've exhausted all diagnostics but there are still assertions left.
//
// TODO: the lazy parsing means that we sometimes won't report malformed assertions as
// being invalid if we detect that they'll be unmatched before parsing them.
// That's perhaps not the best user experience.
impl Unmatched for UnparsedAssertion<'_> {
    fn unmatched(&self) -> Failure {
        Failure::new(format_args!("{} {self}", "unmatched assertion:".red()))
    }
}

impl Unmatched for ParsedAssertion<'_> {
    fn unmatched(&self) -> Failure {
        Failure::new(format_args!("{} {self}", "unmatched assertion:".red()))
    }
}

fn maybe_add_undefined_reveal_clarification(
    diagnostic: &Diagnostic,
    original: std::fmt::Arguments,
) -> Failure {
    if diagnostic.id().is_lint_named("undefined-reveal") {
        Failure::new(format_args!(
            "{} add a `# revealed` assertion on this line (original diagnostic: {original})",
            "used built-in `reveal_type`:".yellow()
        ))
    } else {
        Failure::new(format_args!("{} {original}", "unexpected error:".red()))
    }
}

impl Unmatched for &Diagnostic {
    fn unmatched(&self) -> Failure {
        maybe_add_undefined_reveal_clarification(
            self,
            format_args!(
                r#"[{id}] "{message}""#,
                id = self.id(),
                message = self.concise_message()
            ),
        )
    }
}

impl UnmatchedWithColumn for &Diagnostic {
    fn unmatched_with_column(&self, column: OneIndexed) -> Failure {
        maybe_add_undefined_reveal_clarification(
            self,
            format_args!(
                r#"{column} [{id}] "{message}""#,
                id = self.id(),
                message = self.concise_message()
            ),
        )
    }
}

/// Discard `@Todo`-type metadata from expected types, which is not available
/// when running in release mode.
fn discard_todo_metadata(ty: &str) -> Cow<'_, str> {
    #[cfg(not(debug_assertions))]
    {
        static TODO_METADATA_REGEX: LazyLock<regex::Regex> =
            LazyLock::new(|| regex::Regex::new(r"@Todo\([^)]*\)").unwrap());

        TODO_METADATA_REGEX.replace_all(ty, "@Todo")
    }

    #[cfg(debug_assertions)]
    Cow::Borrowed(ty)
}

/// Normalize paths in diagnostics to Unix paths before comparing them against
/// the expected type. Doing otherwise means that it's hard to write cross-platform
/// tests, since in some edge cases the display of a type can include a path to the
/// file in which the type was defined (e.g. `foo.bar.A @ src/foo/bar.py:10:5` on Unix,
/// but `foo.bar.A @ src\foo\bar.py:10:5` on Windows).
pub(crate) fn normalize_paths(ty: &str) -> Cow<'_, str> {
    static PATH_IN_CLASS_DISPLAY_REGEX: LazyLock<regex::Regex> =
        LazyLock::new(|| regex::Regex::new(r"( @ )(.+?)(\.pyi?:\d)").unwrap());

    fn normalize_path_captures(path_captures: &regex::Captures) -> String {
        let normalized_path = path_captures[2].replace('\\', "/");

        format!(
            "{}{}{}",
            &path_captures[1], normalized_path, &path_captures[3]
        )
    }

    PATH_IN_CLASS_DISPLAY_REGEX.replace_all(ty, normalize_path_captures)
}

/// The assertion matcher for one embedded file, with one snapshot per Markdown block.
struct Matcher<'a> {
    source: &'a str,
    line_index: &'a LineIndex,
    blocks: &'a [CodeBlock<'a>],
    options: RunOptions,
    snapshots: Vec<DiagnosticSnapshot>,
}

impl<'a> Matcher<'a> {
    fn new(
        source: &'a str,
        line_index: &'a LineIndex,
        blocks: &'a [CodeBlock<'a>],
        options: RunOptions,
    ) -> Self {
        Self {
            source,
            line_index,
            blocks,
            options,
            snapshots: blocks.iter().map(|_| DiagnosticSnapshot::Absent).collect(),
        }
    }

    /// Marks a snapshot as belonging to another run before matching this run's assertions.
    fn mark_snapshot_inactive(&mut self, line: OneIndexed) {
        *self.snapshot_for_line(line) = DiagnosticSnapshot::Inactive;
    }

    /// Matches the assertions on one line and records any diagnostics selected for its snapshot.
    fn match_line(
        &mut self,
        diagnostics: &[&Diagnostic],
        assertions: &LineAssertions,
    ) -> Result<(), Vec<Failure>> {
        let mut failures = vec![];
        let mut unmatched = diagnostics.to_vec();
        let mut snapshot_diagnostics: SmallVec<[Diagnostic; 2]> = SmallVec::new();
        for assertion in &assertions.assertions {
            match assertion.parse(self.options) {
                Ok(assertion) => match self.matches(&assertion, &mut unmatched) {
                    Some(diagnostic) => {
                        if matches!(assertion, ParsedAssertion::Snapshot(_)) {
                            snapshot_diagnostics.push(diagnostic);
                        }
                    }
                    None => {
                        failures.push(assertion.unmatched());
                    }
                },
                Err(error) => {
                    failures.push(Failure::new(format_args!(
                        "{} {}",
                        "invalid assertion:".red(),
                        error
                    )));
                }
            }
        }

        for diagnostic in unmatched {
            failures.push(diagnostic.unmatched_with_column(self.column(diagnostic)));
        }

        if !failures.is_empty() {
            return Err(failures);
        }
        if !snapshot_diagnostics.is_empty() {
            self.record_snapshot(assertions.line_number, snapshot_diagnostics);
        }
        Ok(())
    }

    fn record_snapshot(&mut self, line: OneIndexed, matched: SmallVec<[Diagnostic; 2]>) {
        let snapshot = self.snapshot_for_line(line);
        match snapshot {
            DiagnosticSnapshot::Diagnostics { diagnostics, .. } => diagnostics.extend(matched),
            // An active assertion takes precedence over inactive ones in the same block.
            DiagnosticSnapshot::Absent | DiagnosticSnapshot::Inactive => {
                *snapshot = DiagnosticSnapshot::Diagnostics {
                    first_line: line,
                    diagnostics: matched.into_vec(),
                };
            }
        }
    }

    /// Finds the block containing the assertion's target line. A stack of
    /// assertion comments can end in the block before the statement it targets.
    fn snapshot_for_line(&mut self, line: OneIndexed) -> &mut DiagnosticSnapshot {
        let start = self.line_index.line_start(line, self.source);
        let index = self
            .blocks
            .partition_point(|block| block.embedded_start_offset() <= start)
            .saturating_sub(1);
        &mut self.snapshots[index]
    }

    /// Returns one snapshot per block in source order, with diagnostics in rendering order.
    fn into_snapshots(mut self, db: &dyn Db) -> Vec<DiagnosticSnapshot> {
        // Matching uses swap_remove, which can change the order within a line.
        for snapshot in &mut self.snapshots {
            if let DiagnosticSnapshot::Diagnostics { diagnostics, .. } = snapshot {
                diagnostics.sort_unstable_by(|a, b| {
                    a.rendering_sort_key(&db).cmp(&b.rendering_sort_key(&db))
                });
            }
        }
        self.snapshots
    }

    fn column(&self, diagnostic: &Diagnostic) -> OneIndexed {
        diagnostic
            .primary_span()
            .and_then(|span| span.range())
            .map(|range| {
                self.line_index
                    .line_column(range.start(), self.source)
                    .column
            })
            .unwrap_or(OneIndexed::from_zero_indexed(0))
    }

    /// Check if `assertion` matches any [`Diagnostic`]s in `unmatched`.
    ///
    /// If so, return `Some` and remove the matched diagnostics from `unmatched`. Otherwise, return
    /// `None`. If  the assertion is a `snapshot` assertion, return the diagnostic.
    ///
    /// An `Error` assertion can only match one diagnostic; even if it could match more than one,
    /// we short-circuit after the first match.
    ///
    /// A `Revealed` assertion must match a revealed-type diagnostic, and may also match an
    /// undefined-reveal diagnostic, if present.
    fn matches(
        &self,
        assertion: &ParsedAssertion,
        unmatched: &mut Vec<&Diagnostic>,
    ) -> Option<Diagnostic> {
        match assertion {
            ParsedAssertion::Error(error) => {
                let position = unmatched.iter().position(|diagnostic| {
                    let lint_name_matches = !error.rule.is_some_and(|rule| {
                        !(diagnostic.id().is_lint_named(rule) || diagnostic.id().as_str() == rule)
                    });
                    let column_matches = error
                        .column
                        .is_none_or(|col| col == self.column(diagnostic));
                    let message_matches = error.message_contains.is_none_or(|needle| {
                        normalize_paths(&diagnostic.concise_message().to_str()).contains(needle)
                    });
                    lint_name_matches && column_matches && message_matches
                });
                position.map(|position| unmatched.swap_remove(position).clone())
            }
            ParsedAssertion::Snapshot(rule) => {
                let Some(rule) = rule else {
                    // Similar to `error:` with the same diagnostic code. Match the first diagnostic even if this
                    // is ambiguous (and somewhat problematic because we use swap_remove in many places).
                    if !unmatched.is_empty() {
                        return Some(unmatched.swap_remove(0).clone());
                    }

                    return None;
                };

                if *rule == DiagnosticId::RevealedType.as_str() {
                    match_reveal_type_diagnostic(None, None, unmatched)
                } else {
                    unmatched
                        .iter()
                        .position(|diagnostic| {
                            diagnostic.id().is_lint_named(rule) || diagnostic.id().as_str() == *rule
                        })
                        .map(|position| unmatched.swap_remove(position).clone())
                }
            }
            ParsedAssertion::Revealed(expected_type) => {
                let expected_type = discard_todo_metadata(expected_type);
                let expected_reveal_type_message = format!("`{expected_type}`");

                match_reveal_type_diagnostic(
                    Some(&expected_type),
                    Some(&expected_reveal_type_message),
                    unmatched,
                )
            }
        }
    }
}

fn match_reveal_type_diagnostic(
    expected_reveal_type: Option<&str>,
    expected_reveal_type_message: Option<&str>,
    unmatched: &mut Vec<&Diagnostic>,
) -> Option<Diagnostic> {
    let diagnostic_matches_reveal = |diagnostic: &Diagnostic| {
        if diagnostic.id() != DiagnosticId::RevealedType {
            return false;
        }

        let headline_message = diagnostic.headline_message();
        let Some(primary_annotation) =
            (diagnostic.primary_annotation()).and_then(|a| a.get_message())
        else {
            return false;
        };

        let primary_annotation = normalize_paths(primary_annotation);

        // reveal_type, reveal_protocol_interface
        if matches!(
            headline_message,
            "Revealed type" | "Revealed protocol interface"
        ) && expected_reveal_type_message.is_none_or(|expected_reveal_type_message| {
            primary_annotation == expected_reveal_type_message
        }) {
            return true;
        }

        // reveal_when_assignable_to, reveal_when_subtype_of, reveal_mro
        if matches!(
            headline_message,
            "Assignability holds" | "Subtyping holds" | "Revealed MRO"
        ) && expected_reveal_type
            .is_none_or(|expected_reveal_type| primary_annotation == expected_reveal_type)
        {
            return true;
        }

        false
    };

    // Try to match against any reveal-type diagnostic.
    // If the `undefined-reveal` diagnostic is present, we also match against it.
    let mut matched_revealed_type = None;
    let mut matched_undefined_reveal = false;
    let mut i = 0;

    while i < unmatched.len() {
        let diagnostic = &unmatched[i];

        if matched_revealed_type.is_none() && diagnostic_matches_reveal(diagnostic) {
            matched_revealed_type = Some(unmatched.swap_remove(i).clone());
        } else if !matched_undefined_reveal && diagnostic.id().is_lint_named("undefined-reveal") {
            unmatched.swap_remove(i);
            matched_undefined_reveal = true;
        } else {
            i += 1;
        }

        if matched_revealed_type.is_some() && matched_undefined_reveal {
            break;
        }
    }

    matched_revealed_type
}

#[cfg(test)]
mod tests {
    use crate::{RunOptions, TestFile, parser, tests::TestDb};

    use super::{DiagnosticSnapshot, FailuresByLine};
    use anyhow::Context;
    use ruff_db::diagnostic::{Annotation, Diagnostic, DiagnosticId, Severity, Span};
    use ruff_db::files::{File, system_path_to_file};
    use ruff_db::system::DbWithWritableSystem as _;
    use ruff_python_ast::PythonVersion;
    use ruff_python_trivia::textwrap::dedent;
    use ruff_source_file::OneIndexed;
    use ruff_text_size::TextRange;

    struct ExpectedDiagnostic {
        id: DiagnosticId,
        message: &'static str,
        range: TextRange,
    }

    impl ExpectedDiagnostic {
        fn new(id: DiagnosticId, message: &'static str, offset: usize) -> Self {
            let offset: u32 = offset.try_into().unwrap();
            Self {
                id,
                message,
                range: TextRange::new(offset.into(), (offset + 1).into()),
            }
        }

        fn into_diagnostic(self, file: File) -> Diagnostic {
            let mut diag = if self.id == DiagnosticId::RevealedType {
                Diagnostic::new(self.id, Severity::Error, "Revealed type")
            } else {
                Diagnostic::new(self.id, Severity::Error, self.message)
            };
            let span = Span::from(file).with_range(self.range);
            let mut annotation = Annotation::primary(span);

            if self.id == DiagnosticId::RevealedType {
                annotation = annotation.message(self.message);
            }

            diag.annotate(annotation);
            diag
        }
    }

    fn get_result(
        source: &str,
        expected_diagnostics: Vec<ExpectedDiagnostic>,
    ) -> Result<Vec<DiagnosticSnapshot>, FailuresByLine> {
        get_result_with_options(source, expected_diagnostics, RunOptions::default())
    }

    fn get_result_with_options(
        source: &str,
        expected_diagnostics: Vec<ExpectedDiagnostic>,
        options: RunOptions,
    ) -> Result<Vec<DiagnosticSnapshot>, FailuresByLine> {
        let markdown = ["# Test", "", "```py", source, "```", ""].join("\n");
        let suite = parser::parse::<()>("test.md", &markdown, |()| Ok(())).unwrap();
        let test = suite.tests().next().unwrap();
        let embedded = test.files().next().unwrap();
        match_blocks(embedded, expected_diagnostics, options)
    }

    fn match_blocks(
        embedded: &parser::EmbeddedFile<'_>,
        expected_diagnostics: Vec<ExpectedDiagnostic>,
        options: RunOptions,
    ) -> Result<Vec<DiagnosticSnapshot>, FailuresByLine> {
        colored::control::set_override(false);
        let mut db = TestDb::setup();
        db.write_file("/src/test.py", &embedded.code).unwrap();
        let file = system_path_to_file(&db, "/src/test.py").unwrap();

        let diagnostics: Vec<Diagnostic> = expected_diagnostics
            .into_iter()
            .map(|diagnostic| diagnostic.into_diagnostic(file))
            .collect();
        let test_file = TestFile {
            file,
            source: embedded,
        };
        super::match_file(
            &db,
            &test_file,
            PythonVersion::latest_ty(),
            &diagnostics,
            options,
        )
    }

    fn assert_fail(
        result: Result<Vec<DiagnosticSnapshot>, FailuresByLine>,
        messages: &[(usize, &[&str])],
    ) {
        let Err(failures) = result else {
            panic!("expected a failure");
        };

        let expected: Vec<(OneIndexed, Vec<String>)> = messages
            .iter()
            .map(|(idx, msgs)| {
                (
                    OneIndexed::from_zero_indexed(*idx),
                    msgs.iter().map(ToString::to_string).collect(),
                )
            })
            .collect();
        let failures: Vec<(OneIndexed, Vec<String>)> = failures
            .iter()
            .map(|(idx, msgs)| {
                (
                    idx,
                    msgs.iter()
                        .map(|failure| failure.message().to_string())
                        .collect(),
                )
            })
            .collect();

        assert_eq!(failures, expected);
    }

    fn assert_ok(result: &Result<Vec<DiagnosticSnapshot>, FailuresByLine>) {
        assert!(result.is_ok(), "{result:?}");
    }

    #[test]
    fn snapshot_expectations_are_local_to_each_block() -> anyhow::Result<()> {
        let options = RunOptions {
            qualifier: Some("stable"),
            qualifiers: Some(&["stable", "preview"]),
            ..RunOptions::default()
        };
        // The stacked assertions in the second block target `z` in the third block.
        let markdown = dedent(
            "
            # Test

            ```py
            x  # snapshot(preview): example-rule
            ```

            ```py
            y
            # snapshot: example-rule
            # snapshot(preview): example-rule
            ```

            ```py
            z
            ```
            ",
        );
        let suite = parser::parse::<()>("test.md", &markdown, |()| Ok(()))?;
        let test = suite.tests().next().context("missing test")?;
        let embedded = test.files().next().context("missing file")?;
        let offset = embedded.code.find('z').context("missing target")?;
        let diagnostic =
            ExpectedDiagnostic::new(DiagnosticId::lint("example-rule"), "Example", offset);
        let snapshots = match_blocks(embedded, vec![diagnostic], options)
            .map_err(|failures| anyhow::anyhow!("{failures:?}"))?;
        assert!(matches!(
            snapshots.as_slice(),
            [
                DiagnosticSnapshot::Inactive,
                DiagnosticSnapshot::Absent,
                DiagnosticSnapshot::Diagnostics { first_line, diagnostics },
            ] if first_line.get() == 5 && diagnostics.len() == 1
        ));
        Ok(())
    }

    #[test]
    fn revealed_match() {
        let result = get_result(
            "x # revealed: Foo",
            vec![ExpectedDiagnostic::new(
                DiagnosticId::RevealedType,
                "`Foo`",
                0,
            )],
        );

        assert_ok(&result);
    }

    #[test]
    fn default_error_rule() {
        let diagnostic = |offset| {
            ExpectedDiagnostic::new(DiagnosticId::lint("example-rule"), "Example error", offset)
        };
        let options = RunOptions {
            default_error_rule: Some("example-rule"),
            ..RunOptions::default()
        };

        assert_ok(&get_result_with_options(
            "value  # error",
            vec![diagnostic(0)],
            options,
        ));

        let source = "# error: \"Example\"\nvalue";
        assert_ok(&get_result_with_options(
            source,
            vec![diagnostic(source.find("value").unwrap())],
            options,
        ));
    }

    #[test]
    fn revealed_wrong_rule() {
        let result = get_result(
            "x # revealed: Foo",
            vec![ExpectedDiagnostic::new(
                DiagnosticId::lint("not-revealed-type"),
                "`Foo`",
                0,
            )],
        );

        assert_fail(
            result,
            &[(
                0,
                &[
                    "unmatched assertion: revealed: Foo",
                    r#"unexpected error: 1 [not-revealed-type] "`Foo`""#,
                ],
            )],
        );
    }

    #[test]
    fn revealed_wrong_message() {
        let result = get_result(
            "x # revealed: Foo",
            vec![ExpectedDiagnostic::new(
                DiagnosticId::RevealedType,
                "Something else",
                0,
            )],
        );

        assert_fail(
            result,
            &[(
                0,
                &[
                    "unmatched assertion: revealed: Foo",
                    r#"unexpected error: 1 [revealed-type] "Revealed type: Something else""#,
                ],
            )],
        );
    }

    #[test]
    fn revealed_unmatched() {
        let result = get_result("x # revealed: Foo", vec![]);

        assert_fail(result, &[(0, &["unmatched assertion: revealed: Foo"])]);
    }

    #[test]
    fn revealed_match_with_undefined() {
        let result = get_result(
            "x # revealed: Foo",
            vec![
                ExpectedDiagnostic::new(DiagnosticId::RevealedType, "`Foo`", 0),
                ExpectedDiagnostic::new(
                    DiagnosticId::lint("undefined-reveal"),
                    "Doesn't matter",
                    0,
                ),
            ],
        );

        assert_ok(&result);
    }

    #[test]
    fn revealed_match_with_only_undefined() {
        let result = get_result(
            "x # revealed: Foo",
            vec![ExpectedDiagnostic::new(
                DiagnosticId::lint("undefined-reveal"),
                "Doesn't matter",
                0,
            )],
        );

        assert_fail(result, &[(0, &["unmatched assertion: revealed: Foo"])]);
    }

    #[test]
    fn revealed_mismatch_with_undefined() {
        let result = get_result(
            "x # revealed: Foo",
            vec![
                ExpectedDiagnostic::new(DiagnosticId::RevealedType, "`Bar`", 0),
                ExpectedDiagnostic::new(
                    DiagnosticId::lint("undefined-reveal"),
                    "Doesn't matter",
                    0,
                ),
            ],
        );

        assert_fail(
            result,
            &[(
                0,
                &[
                    "unmatched assertion: revealed: Foo",
                    r#"unexpected error: 1 [revealed-type] "Revealed type: `Bar`""#,
                ],
            )],
        );
    }

    #[test]
    fn undefined_reveal_type_unmatched() {
        let result = get_result(
            "reveal_type(1)",
            vec![
                ExpectedDiagnostic::new(
                    DiagnosticId::lint("undefined-reveal"),
                    "undefined reveal message",
                    0,
                ),
                ExpectedDiagnostic::new(DiagnosticId::RevealedType, "`Literal[1]`", 12),
            ],
        );

        assert_fail(
            result,
            &[(
                0,
                &[
                    "used built-in `reveal_type`: add a `# revealed` assertion on this line (\
                    original diagnostic: [undefined-reveal] \"undefined reveal message\")",
                    r#"unexpected error: [revealed-type] "Revealed type: `Literal[1]`""#,
                ],
            )],
        );
    }

    #[test]
    fn undefined_reveal_type_mismatched() {
        let result = get_result(
            "reveal_type(1) # error: [something-else]",
            vec![
                ExpectedDiagnostic::new(
                    DiagnosticId::lint("undefined-reveal"),
                    "undefined reveal message",
                    0,
                ),
                ExpectedDiagnostic::new(DiagnosticId::RevealedType, "`Literal[1]`", 12),
            ],
        );

        assert_fail(
            result,
            &[(
                0,
                &[
                    "unmatched assertion: error: [something-else]",
                    "used built-in `reveal_type`: add a `# revealed` assertion on this line (\
                    original diagnostic: 1 [undefined-reveal] \"undefined reveal message\")",
                    r#"unexpected error: 13 [revealed-type] "Revealed type: `Literal[1]`""#,
                ],
            )],
        );
    }

    #[test]
    fn error_unmatched() {
        let result = get_result("x # error: [rule]", vec![]);

        assert_fail(result, &[(0, &["unmatched assertion: error: [rule]"])]);
    }

    #[test]
    fn trailing_assertions_point_to_the_last_comment() -> anyhow::Result<()> {
        let source = dedent(
            "
            # error: [first]
            # error: [second]
            ",
        );
        // `get_result` adds the final newline before the closing fence.
        let failures = get_result(source.trim(), vec![])
            .err()
            .context("expected a trailing assertion failure")?;

        let mut lines = failures.iter();
        let (line, messages) = lines.next().context("missing failure")?;
        assert_eq!(line.get(), 2);
        assert_eq!(messages.len(), 1);
        assert!(messages[0].message().contains("trailing assertion"));
        assert!(lines.next().is_none());
        Ok(())
    }

    #[test]
    fn error_match_rule() {
        let result = get_result(
            "x # error: [some-rule]",
            vec![ExpectedDiagnostic::new(
                DiagnosticId::lint("some-rule"),
                "Any message",
                0,
            )],
        );

        assert_ok(&result);
    }

    #[test]
    fn error_match_rule_no_whitespace() {
        let result = get_result(
            "x #error:[some-rule]",
            vec![ExpectedDiagnostic::new(
                DiagnosticId::lint("some-rule"),
                "Any message",
                0,
            )],
        );

        assert_ok(&result);
    }

    #[test]
    fn error_match_rule_lots_of_whitespace() {
        let result = get_result(
            "x   #  error  :  [ some-rule ]",
            vec![ExpectedDiagnostic::new(
                DiagnosticId::lint("some-rule"),
                "Any message",
                0,
            )],
        );

        assert_ok(&result);
    }

    #[test]
    fn error_wrong_rule() {
        let result = get_result(
            "x # error: [some-rule]",
            vec![ExpectedDiagnostic::new(
                DiagnosticId::lint("anything"),
                "Any message",
                0,
            )],
        );

        assert_fail(
            result,
            &[(
                0,
                &[
                    "unmatched assertion: error: [some-rule]",
                    r#"unexpected error: 1 [anything] "Any message""#,
                ],
            )],
        );
    }

    #[test]
    fn error_match_message() {
        let result = get_result(
            r#"x # error: "contains this""#,
            vec![ExpectedDiagnostic::new(
                DiagnosticId::lint("anything"),
                "message contains this",
                0,
            )],
        );

        assert_ok(&result);
    }

    #[test]
    fn error_wrong_message() {
        let result = get_result(
            r#"x # error: "contains this""#,
            vec![ExpectedDiagnostic::new(
                DiagnosticId::lint("anything"),
                "Any message",
                0,
            )],
        );

        assert_fail(
            result,
            &[(
                0,
                &[
                    r#"unmatched assertion: error: "contains this""#,
                    r#"unexpected error: 1 [anything] "Any message""#,
                ],
            )],
        );
    }

    #[test]
    fn error_match_column_and_rule() {
        let result = get_result(
            "x # error: 1 [some-rule]",
            vec![ExpectedDiagnostic::new(
                DiagnosticId::lint("some-rule"),
                "Any message",
                0,
            )],
        );

        assert_ok(&result);
    }

    #[test]
    fn error_match_column_and_rule_and_message() {
        let result = get_result(
            r#"x # error: 5 [some-rule] "Some message""#,
            vec![ExpectedDiagnostic::new(
                DiagnosticId::lint("some-rule"),
                "Some message",
                4,
            )],
        );

        assert_ok(&result);
    }

    #[test]
    fn error_wrong_column() {
        let result = get_result(
            "x # error: 2 [rule]",
            vec![ExpectedDiagnostic::new(
                DiagnosticId::lint("rule"),
                "Any message",
                0,
            )],
        );

        assert_fail(
            result,
            &[(
                0,
                &[
                    "unmatched assertion: error: 2 [rule]",
                    r#"unexpected error: 1 [rule] "Any message""#,
                ],
            )],
        );
    }

    #[test]
    fn error_match_column_and_message() {
        let result = get_result(
            r#"x # error: 1 "contains this""#,
            vec![ExpectedDiagnostic::new(
                DiagnosticId::lint("anything"),
                "message contains this",
                0,
            )],
        );

        assert_ok(&result);
    }

    #[test]
    fn error_match_rule_and_message() {
        let result = get_result(
            r#"x # error: [a-rule] "contains this""#,
            vec![ExpectedDiagnostic::new(
                DiagnosticId::lint("a-rule"),
                "message contains this",
                0,
            )],
        );

        assert_ok(&result);
    }

    #[test]
    fn error_match_all() {
        let result = get_result(
            r#"x # error: 1 [a-rule] "contains this""#,
            vec![ExpectedDiagnostic::new(
                DiagnosticId::lint("a-rule"),
                "message contains this",
                0,
            )],
        );

        assert_ok(&result);
    }

    #[test]
    fn error_match_all_wrong_column() {
        let result = get_result(
            r#"x # error: 2 [some-rule] "contains this""#,
            vec![ExpectedDiagnostic::new(
                DiagnosticId::lint("some-rule"),
                "message contains this",
                0,
            )],
        );

        assert_fail(
            result,
            &[(
                0,
                &[
                    r#"unmatched assertion: error: 2 [some-rule] "contains this""#,
                    r#"unexpected error: 1 [some-rule] "message contains this""#,
                ],
            )],
        );
    }

    #[test]
    fn error_match_all_wrong_rule() {
        let result = get_result(
            r#"x # error: 1 [some-rule] "contains this""#,
            vec![ExpectedDiagnostic::new(
                DiagnosticId::lint("other-rule"),
                "message contains this",
                0,
            )],
        );

        assert_fail(
            result,
            &[(
                0,
                &[
                    r#"unmatched assertion: error: 1 [some-rule] "contains this""#,
                    r#"unexpected error: 1 [other-rule] "message contains this""#,
                ],
            )],
        );
    }

    #[test]
    fn error_match_all_wrong_message() {
        let result = get_result(
            r#"x # error: 1 [some-rule] "contains this""#,
            vec![ExpectedDiagnostic::new(
                DiagnosticId::lint("some-rule"),
                "Any message",
                0,
            )],
        );

        assert_fail(
            result,
            &[(
                0,
                &[
                    r#"unmatched assertion: error: 1 [some-rule] "contains this""#,
                    r#"unexpected error: 1 [some-rule] "Any message""#,
                ],
            )],
        );
    }

    #[test]
    fn interspersed_matches_and_mismatches() {
        let source = dedent(
            r#"
            1 # error: [line-one]
            2
            3 # error: [line-three]
            4 # error: [line-four]
            5
            6: # error: [line-six]
            "#,
        );
        let two = source.find('2').unwrap();
        let three = source.find('3').unwrap();
        let five = source.find('5').unwrap();
        let result = get_result(
            &source,
            vec![
                ExpectedDiagnostic::new(DiagnosticId::lint("line-two"), "msg", two),
                ExpectedDiagnostic::new(DiagnosticId::lint("line-three"), "msg", three),
                ExpectedDiagnostic::new(DiagnosticId::lint("line-five"), "msg", five),
            ],
        );

        assert_fail(
            result,
            &[
                (1, &["unmatched assertion: error: [line-one]"]),
                (2, &[r#"unexpected error: [line-two] "msg""#]),
                (4, &["unmatched assertion: error: [line-four]"]),
                (5, &[r#"unexpected error: [line-five] "msg""#]),
                (6, &["unmatched assertion: error: [line-six]"]),
            ],
        );
    }

    #[test]
    fn more_diagnostics_than_assertions() {
        let source = dedent(
            r#"
            1 # error: [line-one]
            2
            "#,
        );
        let one = source.find('1').unwrap();
        let two = source.find('2').unwrap();
        let result = get_result(
            &source,
            vec![
                ExpectedDiagnostic::new(DiagnosticId::lint("line-one"), "msg", one),
                ExpectedDiagnostic::new(DiagnosticId::lint("line-two"), "msg", two),
            ],
        );

        assert_fail(result, &[(2, &[r#"unexpected error: [line-two] "msg""#])]);
    }

    #[test]
    fn multiple_assertions_and_diagnostics_same_line() {
        let source = dedent(
            "
            # error: [one-rule]
            # error: [other-rule]
            x
            ",
        );
        let x = source.find('x').unwrap();
        let result = get_result(
            &source,
            vec![
                ExpectedDiagnostic::new(DiagnosticId::lint("one-rule"), "msg", x),
                ExpectedDiagnostic::new(DiagnosticId::lint("other-rule"), "msg", x),
            ],
        );

        assert_ok(&result);
    }

    #[test]
    fn multiple_assertions_and_diagnostics_same_line_all_same() {
        let source = dedent(
            "
            # error: [one-rule]
            # error: [one-rule]
            x
            ",
        );
        let x = source.find('x').unwrap();
        let result = get_result(
            &source,
            vec![
                ExpectedDiagnostic::new(DiagnosticId::lint("one-rule"), "msg", x),
                ExpectedDiagnostic::new(DiagnosticId::lint("one-rule"), "msg", x),
            ],
        );

        assert_ok(&result);
    }

    #[test]
    fn multiple_assertions_and_diagnostics_same_line_mismatch() {
        let source = dedent(
            "
            # error: [one-rule]
            # error: [other-rule]
            x
            ",
        );
        let x = source.find('x').unwrap();
        let result = get_result(
            &source,
            vec![
                ExpectedDiagnostic::new(DiagnosticId::lint("one-rule"), "msg", x),
                ExpectedDiagnostic::new(DiagnosticId::lint("other-rule"), "msg", x),
                ExpectedDiagnostic::new(DiagnosticId::lint("third-rule"), "msg", x),
            ],
        );

        assert_fail(
            result,
            &[(3, &[r#"unexpected error: 1 [third-rule] "msg""#])],
        );
    }

    #[test]
    fn parenthesized_expression() {
        let source = dedent(
            "
            a = b + (
                error: [undefined-reveal]
                reveal_type(5)  # revealed: Literal[5]
            )
            ",
        );
        let reveal = source.find("reveal_type").unwrap();
        let result = get_result(
            &source,
            vec![
                ExpectedDiagnostic::new(DiagnosticId::lint("undefined-reveal"), "msg", reveal),
                ExpectedDiagnostic::new(DiagnosticId::RevealedType, "`Literal[5]`", reveal),
            ],
        );

        assert_ok(&result);
    }

    #[test]
    fn bare_error_assertion_not_allowed() {
        let source = "x  # error:";
        let x = source.find('x').unwrap();
        let result = get_result(
            source,
            vec![ExpectedDiagnostic::new(
                DiagnosticId::lint("some-rule"),
                "some message",
                x,
            )],
        );

        assert_fail(
            result,
            &[(
                0,
                &[
                    "invalid assertion: no rule or message text",
                    r#"unexpected error: 1 [some-rule] "some message""#,
                ],
            )],
        );
    }

    #[test]
    fn bare_reveal_assertion_not_allowed() {
        let source = "x  # revealed: ";
        let result = get_result(
            source,
            vec![ExpectedDiagnostic::new(
                DiagnosticId::lint("some-rule"),
                "some message",
                0,
            )],
        );

        assert_fail(
            result,
            &[(
                0,
                &[
                    "invalid assertion: Must specify which type should be revealed",
                    r#"unexpected error: 1 [some-rule] "some message""#,
                ],
            )],
        );
    }

    #[test]
    fn column_only_error_assertion_not_allowed() {
        let source = "x  # error: 1";
        let x = source.find('x').unwrap();
        let result = get_result(
            source,
            vec![ExpectedDiagnostic::new(
                DiagnosticId::lint("some-rule"),
                "some message",
                x,
            )],
        );

        assert_fail(
            result,
            &[(
                0,
                &[
                    "invalid assertion: no rule or message text",
                    r#"unexpected error: 1 [some-rule] "some message""#,
                ],
            )],
        );
    }

    #[test]
    fn unclosed_rule_not_allowed() {
        let source = r#"x  # error: 42 [some-rule "Some message""#;
        let result = get_result(
            source,
            vec![ExpectedDiagnostic::new(
                DiagnosticId::lint("some-rule"),
                "some message",
                0,
            )],
        );

        assert_fail(
            result,
            &[(
                0,
                &[
                    "invalid assertion: expected ']' to close rule code",
                    r#"unexpected error: 1 [some-rule] "some message""#,
                ],
            )],
        );
    }

    #[test]
    fn bad_column_number_not_allowed() {
        let source = r#"x  # error: 3.14 [some-rule] "Some message""#;
        let result = get_result(
            source,
            vec![ExpectedDiagnostic::new(
                DiagnosticId::lint("some-rule"),
                "some message",
                0,
            )],
        );

        assert_fail(
            result,
            &[(
                0,
                &[
                    "invalid assertion: bad column number `3.14`",
                    r#"unexpected error: 1 [some-rule] "some message""#,
                ],
            )],
        );
    }

    #[test]
    fn multiple_column_numbers_not_allowed() {
        let source = r#"x  # error: 3 14 [some-rule] "Some message""#;
        let result = get_result(
            source,
            vec![ExpectedDiagnostic::new(
                DiagnosticId::lint("some-rule"),
                "some message",
                0,
            )],
        );

        assert_fail(
            result,
            &[(
                0,
                &[
                    "invalid assertion: multiple column numbers in one assertion",
                    r#"unexpected error: 1 [some-rule] "some message""#,
                ],
            )],
        );
    }

    #[test]
    fn multiple_column_numbers_not_allowed_even_if_interspersed() {
        let source = r#"x  # error: 3 [some-rule] 14 "Some message""#;
        let result = get_result(
            source,
            vec![ExpectedDiagnostic::new(
                DiagnosticId::lint("some-rule"),
                "some message",
                0,
            )],
        );

        assert_fail(
            result,
            &[(
                0,
                &[
                    "invalid assertion: multiple column numbers in one assertion",
                    r#"unexpected error: 1 [some-rule] "some message""#,
                ],
            )],
        );
    }

    #[test]
    fn two_rule_codes_not_allowed() {
        let source = r#"x  # error: [rule1] [rule2] "Some message""#;
        let result = get_result(
            source,
            vec![
                ExpectedDiagnostic::new(DiagnosticId::lint("rule1"), "Some message", 0),
                ExpectedDiagnostic::new(DiagnosticId::lint("rule2"), "Some message", 0),
            ],
        );

        assert_fail(
            result,
            &[(
                0,
                &[
                    "invalid assertion: cannot use multiple rule codes in one assertion",
                    r#"unexpected error: 1 [rule1] "Some message""#,
                    r#"unexpected error: 1 [rule2] "Some message""#,
                ],
            )],
        );
    }

    #[test]
    fn column_number_not_allowed_after_rule_code() {
        let source = r#"x  # error: [rule1] 4 "Some message""#;
        let result = get_result(
            source,
            vec![ExpectedDiagnostic::new(
                DiagnosticId::lint("rule1"),
                "Some message",
                0,
            )],
        );

        assert_fail(
            result,
            &[(
                0,
                &[
                    "invalid assertion: column number must precede the rule code",
                    r#"unexpected error: 1 [rule1] "Some message""#,
                ],
            )],
        );
    }

    #[test]
    fn column_number_not_allowed_after_message() {
        let source = r#"x  # error: "Some message" 0"#;
        let result = get_result(
            source,
            vec![ExpectedDiagnostic::new(
                DiagnosticId::lint("rule1"),
                "Some message",
                0,
            )],
        );

        assert_fail(
            result,
            &[(
                0,
                &[
                    "invalid assertion: expected '\"' to be the final character in an assertion with an error message",
                    r#"unexpected error: 1 [rule1] "Some message""#,
                ],
            )],
        );
    }

    #[test]
    fn unclosed_message_not_allowed() {
        let source = "x  # error: \"Some message";
        let result = get_result(
            source,
            vec![ExpectedDiagnostic::new(
                DiagnosticId::lint("some-rule"),
                "some message",
                0,
            )],
        );

        assert_fail(
            result,
            &[(
                0,
                &[
                    "invalid assertion: expected '\"' to be the final character in an assertion with an error message",
                    r#"unexpected error: 1 [some-rule] "some message""#,
                ],
            )],
        );
    }

    #[test]
    fn unclosed_message_not_allowed_even_after_rule_code() {
        let source = "x  # error: [some-rule] \"Some message";
        let result = get_result(
            source,
            vec![ExpectedDiagnostic::new(
                DiagnosticId::lint("some-rule"),
                "some message",
                0,
            )],
        );

        assert_fail(
            result,
            &[(
                0,
                &[
                    "invalid assertion: expected '\"' to be the final character in an assertion with an error message",
                    r#"unexpected error: 1 [some-rule] "some message""#,
                ],
            )],
        );
    }

    #[test]
    fn trailing_quote_without_message_not_allowed() {
        let source = "x  # error: [some-rule]\"";
        let result = get_result(
            source,
            vec![ExpectedDiagnostic::new(
                DiagnosticId::lint("some-rule"),
                "some message",
                0,
            )],
        );

        assert_fail(
            result,
            &[(
                0,
                &[
                    "invalid assertion: expected message text and closing '\"' after opening '\"'",
                    r#"unexpected error: 1 [some-rule] "some message""#,
                ],
            )],
        );
    }
}
