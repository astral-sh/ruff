use anyhow::Context;
use datatest_stable::Utf8Path;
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
use serde::Deserialize;

use crate::shared::format_file;

mod shared;

#[expect(clippy::needless_pass_by_value)]
fn mdtest(path: &Utf8Path, source: String) -> datatest_stable::Result<()> {
    let title = path.file_name().context("Missing fixture name")?;
    let suite = parser::parse_standalone::<FormatOptions>(title, &source)?;
    let relative_path = Utf8Path::new("crates/ruff_python_formatter").join(path);
    let fixture = Fixture {
        path,
        relative_path: &relative_path,
        test_name: path.strip_prefix("resources/mdtest")?.as_str(),
        crate_name: env!("CARGO_PKG_NAME"),
    };
    suite.run(&fixture, |test, cx| {
        for file in test.files() {
            let mut options = *test.configuration();
            match file.lang {
                "py" | "python" => {}
                "pyi" => options.source_type = Some(PySourceType::Stub),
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
            }

            let options = options.to_py_format_options();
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
    options: &PyFormatOptions,
    snapshot: SnapshotEntry<'_>,
) -> Result<(), Failure> {
    let output = catch_unwind(|| format_example(path, input, options)).map_err(Failure::new)?;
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

fn format_example(path: &Utf8Path, input: &str, options: &PyFormatOptions) -> String {
    // mdtest strips exactly one newline before each closing fence.
    let source = format!("{input}\n");
    let (mut snapshot, errors) = format_file(&source, options, path);
    let diagnostics = render_errors(&errors);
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
    fn to_py_format_options(self) -> PyFormatOptions {
        let mut options = PyFormatOptions::from_source_type(self.source_type.unwrap_or_default());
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
