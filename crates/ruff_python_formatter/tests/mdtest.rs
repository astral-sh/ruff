use std::borrow::Cow;
use std::ops::Range;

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
    PyFormatOptions, QuoteStyle, format_module_source, format_range,
};
use ruff_source_file::OneIndexed;
use ruff_text_size::{TextRange, TextSize};
use rustc_hash::FxHashSet;
use serde::de::Error as _;
use serde::{Deserialize, Deserializer};
use smallvec::{SmallVec, smallvec};

use crate::shared::{ensure_stability_when_formatting_twice, ensure_unchanged_ast};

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

            let cases = test.configuration().resolve(source_type);
            for (block, input) in file.blocks() {
                let snapshot = cx.snapshot(block);
                if let Err(failure) = check_example(path, input, &cases, snapshot) {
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
    cases: &[ResolvedCase<'_>],
    snapshot: SnapshotEntry<'_>,
) -> Result<(), Failure> {
    let output = format_cases(path, input, cases)?;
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
    cases: &[ResolvedCase<'_>],
) -> Result<String, Failure> {
    let mut outputs = IndexMap::<String, Vec<Cow<'_, str>>>::new();
    for case in cases {
        let output = format_example(path, input, &case.options, case.name)?;
        if case.compare_preview {
            let options = case.options.clone().with_preview(PreviewMode::Enabled);
            let preview = format_example(path, input, &options, case.name)?;
            if output != preview {
                outputs
                    .entry(output)
                    .or_default()
                    .push(mode_label(case.name, PreviewMode::Disabled));
                outputs
                    .entry(preview)
                    .or_default()
                    .push(mode_label(case.name, PreviewMode::Enabled));
                continue;
            }
        }

        // The implicit case is the only one when there are no `[[case]]` tables.
        let Some(name) = case.name else {
            return Ok(output);
        };
        outputs.entry(output).or_default().push(case_label(name));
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
        .map(|(output, names)| format!("--- {}\n{output}", names.join(", ")))
        .join("\n"))
}

fn mode_label(name: Option<&str>, mode: PreviewMode) -> Cow<'static, str> {
    let mode = match mode {
        PreviewMode::Disabled => "stable",
        PreviewMode::Enabled => "preview",
    };
    match name {
        Some(name) => Cow::Owned(format!("{} ({mode})", case_label(name))),
        None => Cow::Borrowed(mode),
    }
}

// Keep literal names distinct from grouped and mode-qualified labels.
fn case_label(name: &str) -> Cow<'_, str> {
    if name.contains([',', '"'])
        || name.contains(char::is_control)
        || name.trim() != name
        || name.ends_with(" (stable)")
        || name.ends_with(" (preview)")
    {
        Cow::Owned(format!("{name:?}"))
    } else {
        Cow::Borrowed(name)
    }
}

fn format_example(
    path: &Utf8Path,
    source: &str,
    options: &PyFormatOptions,
    name: Option<&str>,
) -> Result<String, Failure> {
    let (mut output, errors) =
        catch_unwind(|| format_file(source, options, path)).map_err(|error| {
            let label = mode_label(name, options.preview());
            Failure::new(format_args!("Case `{label}` {error}"))
        })?;
    if !errors.is_empty() {
        output.push_str("\nNew unsupported syntax errors\n");
        output.push_str(&render_errors(&errors));
    }
    Ok(output)
}

fn format_file(
    source: &str,
    options: &PyFormatOptions,
    input_path: &Utf8Path,
) -> (String, Vec<Diagnostic>) {
    let (unformatted, formatted_code) = if source.contains("<RANGE_START>") {
        let mut content = source.to_string();
        let without_markers = content
            .replace("<RANGE_START>", "")
            .replace("<RANGE_END>", "");

        while let Some(range_start_marker) = content.find("<RANGE_START>") {
            // Remove the start marker
            content.replace_range(
                range_start_marker..range_start_marker + "<RANGE_START>".len(),
                "",
            );

            let range_end_marker = content[range_start_marker..]
                .find("<RANGE_END>")
                .expect("Matching <RANGE_END> marker for <RANGE_START> to exist")
                + range_start_marker;

            content.replace_range(range_end_marker..range_end_marker + "<RANGE_END>".len(), "");

            // Replace all other markers to get a valid Python input
            let format_input = content
                .replace("<RANGE_START>", "")
                .replace("<RANGE_END>", "");

            let range = TextRange::new(
                TextSize::try_from(range_start_marker).unwrap(),
                TextSize::try_from(range_end_marker).unwrap(),
            );

            let formatted =
                format_range(&format_input, range, options.clone()).unwrap_or_else(|err| {
                    panic!(
                        "Range-formatting of {input_path} to succeed but encountered error {err}",
                    )
                });

            content.replace_range(
                Range::<usize>::from(formatted.source_range()),
                formatted.as_code(),
            );
        }

        (Cow::Owned(without_markers), content)
    } else {
        let printed = format_module_source(source, options.clone()).unwrap_or_else(|err| {
            panic!("Formatting `{input_path} was expected to succeed but it failed: {err}")
        });
        let formatted_code = printed.into_code();

        ensure_stability_when_formatting_twice(&formatted_code, options, input_path);

        (Cow::Borrowed(source), formatted_code)
    };

    let unsupported_syntax_errors =
        ensure_unchanged_ast(&unformatted, &formatted_code, options, input_path);

    (formatted_code, unsupported_syntax_errors)
}

fn render_errors(errors: &[Diagnostic]) -> String {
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
    fn resolve(&self, source_type: Option<PySourceType>) -> SmallVec<[ResolvedCase<'_>; 1]> {
        if self.cases.is_empty() {
            return smallvec![ResolvedCase {
                name: None,
                options: self.options.resolve(source_type),
                compare_preview: self.options.preview.is_none(),
            }];
        }

        let mut cases = SmallVec::with_capacity(self.cases.len());
        for case in &self.cases {
            let shared = self
                .options
                .resolve(source_type.or(case.options.source_type));
            cases.push(ResolvedCase {
                name: Some(&case.name),
                options: case.options.apply_to(shared),
                compare_preview: self.options.preview.is_none() && case.options.preview.is_none(),
            });
        }
        cases
    }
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

/// A named case or the section's single implicit case, with shared settings applied.
struct ResolvedCase<'a> {
    name: Option<&'a str>,
    options: PyFormatOptions,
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
    fn resolve(self, source_type: Option<PySourceType>) -> PyFormatOptions {
        let source_type = source_type.or(self.source_type).unwrap_or_default();
        self.apply_to(PyFormatOptions::from_source_type(source_type))
    }

    /// Applies explicit settings after the source type has been resolved.
    fn apply_to(self, mut options: PyFormatOptions) -> PyFormatOptions {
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
        options
    }
}

datatest_stable::harness! {
    { test = mdtest, root = "resources/mdtest", pattern = r"\.md$" },
}
