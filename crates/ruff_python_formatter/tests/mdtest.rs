use std::borrow::Cow;

use anyhow::Context;
use datatest_stable::Utf8Path;
use indexmap::IndexMap;
use itertools::Itertools;
use mdtest::parser;
use mdtest::{Failure, Fixture, SnapshotEntry, SnapshotError};
use ruff_db::diagnostic::render::{FullRenderer, Renderer};
use ruff_db::diagnostic::{Diagnostic, DisplayDiagnosticConfig, DummyFileResolver};
use ruff_db::panic::catch_unwind;
use ruff_formatter::printer::{LineEnding, SourceMapGeneration};
use ruff_formatter::{IndentStyle, IndentWidth, LineWidth};
use ruff_python_ast::{PySourceType, PythonVersion};
use ruff_python_formatter::{
    DocstringCode, DocstringCodeLineWidth, MagicTrailingComma, NestedStringQuoteStyle, PreviewMode,
    PyFormatOptions, QuoteStyle,
};
use ruff_source_file::OneIndexed;
use rustc_hash::FxHashSet;
use serde::de::Error as _;
use serde::{Deserialize, Deserializer};
use similar::TextDiff;

use crate::shared::format_file;

mod shared;

#[expect(clippy::needless_pass_by_value)]
fn mdtest(path: &Utf8Path, source: String) -> datatest_stable::Result<()> {
    let title = path.file_name().context("Missing fixture name")?;
    let suite = parser::parse_standalone::<TestConfig>(title, &source)?;
    let relative_path = Utf8Path::new("crates/ruff_python_formatter").join(path);
    let fixture = Fixture {
        path,
        relative_path: &relative_path,
        test_name: path.strip_prefix("resources/mdtest")?.as_str(),
        crate_name: env!("CARGO_PKG_NAME"),
    };
    suite.run(&fixture, |test, cx| {
        for file in test.files() {
            let source_type = match file.lang {
                "py" | "python" => None,
                "pyi" => Some(PySourceType::Stub),
                lang => {
                    cx.fail_at(
                        file,
                        OneIndexed::MIN,
                        None,
                        &Failure::new(format_args!(
                            "Expected a Python or stub example, found `{lang}`"
                        )),
                    );
                    continue;
                }
            };

            let options = test.configuration().resolve(source_type);
            for (block, input) in file.blocks() {
                let snapshot = cx.snapshot(block);
                if let Err(failure) = check_example(path, input, &options, snapshot) {
                    cx.fail_block(block, &failure);
                }
            }
        }
        Ok(())
    })?;
    Ok(())
}

fn check_example(
    path: &Utf8Path,
    input: &str,
    options: &ResolvedTestConfig<'_>,
    snapshot: SnapshotEntry<'_>,
) -> Result<(), Failure> {
    let output = match options {
        ResolvedTestConfig::Single(options) => {
            catch_unwind(|| format_example(path, input, options)).map_err(Failure::new)?
        }
        ResolvedTestConfig::Cases(cases) => format_cases(path, input, cases)?,
    };
    let result = if output == input {
        snapshot.assert_absent()
    } else {
        snapshot.assert_matches(&output)
    };
    result.map_err(|error| match error {
        SnapshotError::Missing(missing) => missing.diff_from(input),
        SnapshotError::Unexpected(unexpected) => unexpected.diff_to(input),
        other => other.into(),
    })
}

fn format_cases(
    path: &Utf8Path,
    input: &str,
    cases: &[(&str, ResolvedOptions)],
) -> Result<String, Failure> {
    let mut outputs = IndexMap::<String, Vec<&str>>::new();
    for (name, options) in cases {
        let output = catch_unwind(|| format_example(path, input, options))
            .map_err(|error| Failure::new(format_args!("Case `{name}` {error}")))?;
        outputs.entry(output).or_default().push(name);
    }

    // When all cases agree, use the same snapshot as a single run.
    if outputs.len() == 1
        && let Some((output, _)) = outputs.pop()
    {
        return Ok(output);
    }

    outputs.shift_remove(input);
    Ok(outputs
        .into_iter()
        .map(|(output, names)| {
            let labels = names.into_iter().map(case_label).join(", ");
            format!("--- {labels}\n{output}")
        })
        .join("\n\n"))
}

// Keep a case named "single, preserve" distinct from two cases named "single" and "preserve".
fn case_label(name: &str) -> Cow<'_, str> {
    if name.contains([',', '"']) || name.contains(char::is_control) || name.trim() != name {
        Cow::Owned(format!("{name:?}"))
    } else {
        Cow::Borrowed(name)
    }
}

fn format_example(path: &Utf8Path, input: &str, options: &ResolvedOptions) -> String {
    // mdtest strips exactly one newline before each closing fence.
    let source = format!("{input}\n");
    let (mut snapshot, errors) = format_file(&source, &options.format, path);
    let mut diagnostics = render_errors(&errors);

    if options.compare_preview {
        let preview_options = options.format.clone().with_preview(PreviewMode::Enabled);
        let (preview, preview_errors) = format_file(&source, &preview_options, path);
        if snapshot != preview {
            let diff = TextDiff::from_lines(&snapshot, &preview)
                .unified_diff()
                .header("Stable", "Preview")
                .to_string();
            snapshot.push('\n');
            snapshot.push_str(&diff);
            let preview_diagnostics = render_errors(&preview_errors);
            if !preview_diagnostics.is_empty() && diagnostics != preview_diagnostics {
                diagnostics.push_str("\nPreview\n");
                diagnostics.push_str(&preview_diagnostics);
            }
        }
    }
    if !diagnostics.is_empty() {
        snapshot.push_str("\nNew unsupported syntax errors\n");
        snapshot.push_str(&diagnostics);
    }
    if snapshot.ends_with('\n') {
        snapshot.pop();
    }
    snapshot
}

fn render_errors(errors: &[Diagnostic]) -> String {
    if errors.is_empty() {
        return String::new();
    }
    FullRenderer::new(&DummyFileResolver, &DisplayDiagnosticConfig::new("ruff"))
        .display(errors)
        .to_string()
}

/// Shared formatter settings and the named cases declared in a section.
#[derive(Clone, Default, Deserialize)]
#[serde(deny_unknown_fields)]
struct TestConfig {
    #[serde(flatten)]
    options: FormatOptions,
    #[serde(default, rename = "case", deserialize_with = "deserialize_cases")]
    cases: Vec<Case>,
}

impl TestConfig {
    /// Resolves each case's options, giving a `pyi` fence precedence over any source type in TOML.
    fn resolve(&self, source_type: Option<PySourceType>) -> ResolvedTestConfig<'_> {
        if self.cases.is_empty() {
            return ResolvedTestConfig::Single(self.options.resolve(source_type));
        }

        let mut cases = Vec::with_capacity(self.cases.len());
        for case in &self.cases {
            let shared = self
                .options
                .resolve(source_type.or(case.options.source_type));
            cases.push((case.name.as_str(), case.options.apply_to(shared)));
        }
        ResolvedTestConfig::Cases(cases)
    }
}

enum ResolvedTestConfig<'a> {
    Single(ResolvedOptions),
    Cases(Vec<(&'a str, ResolvedOptions)>),
}

#[derive(Clone, Deserialize)]
#[serde(deny_unknown_fields)]
struct Case {
    name: String,
    #[serde(flatten)]
    options: FormatOptions,
}

fn deserialize_cases<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Vec<Case>, D::Error> {
    let cases = Vec::<Case>::deserialize(deserializer)?;
    if cases.is_empty() {
        return Err(D::Error::custom("Expected at least one `[[case]]`"));
    }
    let mut names = FxHashSet::default();
    for case in &cases {
        if case.name.trim().is_empty() {
            return Err(D::Error::custom("Expected a non-empty case name"));
        }
        if !names.insert(&case.name) {
            return Err(D::Error::custom(format_args!(
                "Duplicate case name `{}`",
                case.name
            )));
        }
    }
    Ok(cases)
}

/// The formatter options for one example and whether to compare its output with preview.
struct ResolvedOptions {
    format: PyFormatOptions,
    compare_preview: bool,
}

/// Formatter settings explicitly specified in a Markdown test.
#[derive(Clone, Copy, Default, Deserialize)]
#[serde(rename_all = "kebab-case", deny_unknown_fields)]
struct FormatOptions {
    source_type: Option<PySourceType>,
    target_version: Option<PythonVersion>,
    indent_style: Option<IndentStyle>,
    indent_width: Option<IndentWidth>,
    line_width: Option<LineWidth>,
    line_ending: Option<LineEnding>,
    quote_style: Option<QuoteStyle>,
    nested_string_quote_style: Option<NestedStringQuoteStyle>,
    magic_trailing_comma: Option<MagicTrailingComma>,
    source_map_generation: Option<SourceMapGeneration>,
    docstring_code: Option<DocstringCode>,
    docstring_code_line_width: Option<DocstringCodeLineWidth>,
    preview: Option<PreviewMode>,
}

impl FormatOptions {
    fn resolve(self, source_type: Option<PySourceType>) -> ResolvedOptions {
        let source_type = source_type.or(self.source_type).unwrap_or_default();
        self.apply_to(ResolvedOptions {
            format: PyFormatOptions::from_source_type(source_type),
            compare_preview: true,
        })
    }

    /// Applies explicit settings after the source type has been resolved.
    fn apply_to(self, base: ResolvedOptions) -> ResolvedOptions {
        let mut options = base.format;
        if let Some(target_version) = self.target_version {
            options = options.with_target_version(target_version);
        }
        if let Some(indent_style) = self.indent_style {
            options = options.with_indent_style(indent_style);
        }
        if let Some(indent_width) = self.indent_width {
            options = options.with_indent_width(indent_width);
        }
        if let Some(line_width) = self.line_width {
            options = options.with_line_width(line_width);
        }
        if let Some(line_ending) = self.line_ending {
            options = options.with_line_ending(line_ending);
        }
        if let Some(quote_style) = self.quote_style {
            options = options.with_quote_style(quote_style);
        }
        if let Some(nested_string_quote_style) = self.nested_string_quote_style {
            options = options.with_nested_string_quote_style(nested_string_quote_style);
        }
        if let Some(magic_trailing_comma) = self.magic_trailing_comma {
            options = options.with_magic_trailing_comma(magic_trailing_comma);
        }
        if let Some(source_map_generation) = self.source_map_generation {
            options = options.with_source_map_generation(source_map_generation);
        }
        if let Some(docstring_code) = self.docstring_code {
            options = options.with_docstring_code(docstring_code);
        }
        if let Some(docstring_code_line_width) = self.docstring_code_line_width {
            options = options.with_docstring_code_line_width(docstring_code_line_width);
        }
        if let Some(preview) = self.preview {
            options = options.with_preview(preview);
        }
        ResolvedOptions {
            format: options,
            compare_preview: base.compare_preview && self.preview.is_none(),
        }
    }
}

datatest_stable::harness! {
    { test = mdtest, root = "resources/mdtest", pattern = r"\.md$" },
}
