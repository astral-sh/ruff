use std::fmt::{Display, Write};

use camino::Utf8Path;
use colored::Colorize;
use similar::{ChangeTag, TextDiff};

use ruff_source_file::OneIndexed;

/// An assertion failure with an optional diff between expected and actual output.
#[derive(Debug, Clone)]
pub struct Failure {
    message: String,
    /// Optional diff that is shown alongside the error message.
    /// The tuple represents the (expected, actual) values for the diff.
    diff: Option<(String, String)>,
    /// Guidance shown after the diff.
    help: Option<String>,
}

impl Failure {
    /// Creates a failure with the given message.
    pub fn new(message: impl std::fmt::Display) -> Self {
        Self {
            message: message.to_string(),
            diff: None,
            help: None,
        }
    }

    pub(super) fn message(&self) -> &str {
        &self.message
    }

    pub(super) fn diff(&self) -> Option<(&str, &str)> {
        self.diff
            .as_ref()
            .map(|(expected, actual)| (expected.as_str(), actual.as_str()))
    }

    pub(super) fn with_diff(mut self, expected: String, actual: String) -> Self {
        self.diff = Some((expected, actual));
        self
    }

    pub(super) fn with_help(mut self, help: String) -> Self {
        self.help = Some(help);
        self
    }
}

/// Defines the format in which mdtest should print an error to the terminal
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum OutputFormat {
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
    pub(super) fn write_error(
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
        if let Some(help) = &failure.help {
            let _ = writeln!(assertion_buf, "{help}");
        }
        if matches!(self, Self::GitHub) {
            let message = failure.message();
            if let Some(help) = &failure.help {
                println!("::error file={file},line={line}::{prefix}{message} {help}");
            } else {
                println!("::error file={file},line={line}::{prefix}{message}");
            }
        }
    }

    /// Adds a section or fixture failure to the report and emits a GitHub
    /// annotation when requested.
    #[expect(clippy::print_stdout)]
    pub(super) fn write_failure(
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
