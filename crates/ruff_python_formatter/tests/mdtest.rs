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
    PyFormatOptions, QuoteStyle, format_module_source, format_range,
};
use ruff_source_file::OneIndexed;
use ruff_text_size::{TextLen, TextRange, TextSize};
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
    let result = if output.text == input {
        snapshot.assert_absent()
    } else if output.has_diagnostics {
        snapshot.assert_matches(&output.text)
    } else {
        snapshot.with_language("py").assert_matches(&output.text)
    };
    result.map_err(|error| match error {
        SnapshotError::Missing(missing) => missing.diff_from(input),
        SnapshotError::Unexpected(unexpected) => unexpected.diff_to(input),
        other => other.into(),
    })
}

/// The formatted text for one or more cases, including any diagnostics shown below the code.
#[derive(PartialEq, Eq, Hash)]
struct FormattedOutput {
    text: String,
    has_diagnostics: bool,
}

fn format_cases(
    path: &Utf8Path,
    input: &str,
    cases: &[ResolvedCase<'_>],
) -> Result<FormattedOutput, Failure> {
    let mut outputs = IndexMap::<FormattedOutput, Vec<Cow<'_, str>>>::new();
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

    // All cases share a single fence, even if only one includes diagnostics.
    let has_diagnostics = outputs.keys().any(|output| output.has_diagnostics);
    let text = outputs
        .into_iter()
        .filter(|(output, _)| output.text != input)
        .map(|(output, names)| format!("# --- {}\n{}", names.join(", "), output.text))
        .join("\n");
    Ok(FormattedOutput {
        text,
        has_diagnostics,
    })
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
) -> Result<FormattedOutput, Failure> {
    let (mut output, errors) = catch_unwind(|| format_file(source, options, path))
        .map_err(|panic| anyhow::anyhow!("{panic}"))
        .flatten()
        .map_err(|error| {
            let label = mode_label(name, options.preview());
            Failure::new(format_args!("Case `{label}`: {error}"))
        })?;
    let has_diagnostics = !errors.is_empty();
    if has_diagnostics {
        output.push_str("\nNew unsupported syntax errors\n");
        output.push_str(&render_errors(&errors));
    }
    Ok(FormattedOutput {
        text: output,
        has_diagnostics,
    })
}

fn format_file(
    source: &str,
    options: &PyFormatOptions,
    input_path: &Utf8Path,
) -> anyhow::Result<(String, Vec<Diagnostic>)> {
    let (unformatted, formatted_code) = if source.contains("<RANGE_START>") {
        let (input, ranges) = extract_ranges(source)?;
        let output = format_ranges(&input, &ranges, options)?;
        (Cow::Owned(input), output)
    } else {
        let formatted_code = format_module_source(source, options.clone())?.into_code();
        ensure_stability_when_formatting_twice(&formatted_code, options, input_path);
        (Cow::Borrowed(source), formatted_code)
    };

    let unsupported_syntax_errors =
        ensure_unchanged_ast(&unformatted, &formatted_code, options, input_path);

    Ok((formatted_code, unsupported_syntax_errors))
}

/// Removes the markers and records each selection's offsets in the resulting Python source.
fn extract_ranges(mut source: &str) -> anyhow::Result<(String, Vec<TextRange>)> {
    let mut input = String::with_capacity(source.len());
    let mut ranges = Vec::new();
    while let Some((before, rest)) = source.split_once("<RANGE_START>") {
        let (selection, after) = rest
            .split_once("<RANGE_END>")
            .context("Missing <RANGE_END> after <RANGE_START>")?;
        anyhow::ensure!(
            !selection.contains("<RANGE_START>"),
            "Selections cannot be nested"
        );
        input.push_str(before);
        ranges.push(TextRange::at(input.text_len(), selection.text_len()));
        input.push_str(selection);
        source = after;
    }
    input.push_str(source);
    Ok((input, ranges))
}

fn format_ranges(
    source: &str,
    ranges: &[TextRange],
    options: &PyFormatOptions,
) -> anyhow::Result<String> {
    // All edits refer to the same marker-free source, even if an earlier edit changes its length.
    let mut edits = Vec::new();
    for &range in ranges {
        let edit = format_range(source, range, options.clone())?;
        if !edit.source_range().is_empty() || !edit.as_code().is_empty() {
            edits.push(edit);
        }
    }

    // Selections in the same statement can expand to exactly the same edit.
    edits.dedup();
    let mut output = String::with_capacity(source.len());
    let mut offset = TextSize::ZERO;
    for edit in edits {
        let range = edit.source_range();
        anyhow::ensure!(
            range.start() >= offset,
            "Selections expand to overlapping edits. Put them in separate code blocks."
        );
        output.push_str(&source[TextRange::new(offset, range.start())]);
        output.push_str(edit.as_code());
        offset = range.end();
    }
    output.push_str(&source[offset.to_usize()..]);
    Ok(output)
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
    multiline_trailing_commas: Option<bool>,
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
        if let Some(multiline_trailing_commas) = self.multiline_trailing_commas {
            options = options.with_multiline_trailing_commas(multiline_trailing_commas);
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
