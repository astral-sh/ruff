use anyhow::Result;
use indoc::{formatdoc, indoc};
use insta_cmd::assert_cmd_snapshot;
use ruff_notebook::Notebook;
use serde_json::json;
use test_case::test_case;

use crate::CliTest;

const CONFIG: &str = indoc! {r#"
    preview = true
    format.skip-magic-trailing-comma = true
    lint.select = ["missing-trailing-comma"]
"#};

fn run(test: &CliTest, args: &[&str]) -> Result<String> {
    let output = test.command().args(args).output()?;
    assert!(output.status.success(), "{args:?}: {output:?}");
    Ok(String::from_utf8(output.stderr)?)
}

fn format_with_settings(config: &str, source: &str, expected: &str) -> Result<String> {
    let test = CliTest::with_files([("ruff.toml", config), ("example.py", source)])?;
    let warnings = run(&test, &["format", "--no-cache", "example.py"])?;
    assert_eq!(test.read_file("example.py")?, expected);
    Ok(warnings)
}

fn assert_converges(width: u16, source: &str, expected: &str) -> Result<()> {
    let test = CliTest::with_files([
        ("example.py", source),
        ("ruff.toml", &format!("line-length = {width}\n{CONFIG}")),
    ])?;

    for args in [
        &["format", "--no-cache"][..],
        &["check", "--no-cache", "--fix", "--exit-non-zero-on-fix"],
        &["format", "--no-cache"],
        &["check", "--no-cache"],
    ] {
        run(&test, args)?;
        assert_eq!(test.read_file("example.py")?, expected, "after {args:?}");
    }
    Ok(())
}

#[test]
fn wrapped_argument() -> Result<()> {
    let source = indoc! {"
        response = await client.fetch_document(
            request.document_metadata.original_document_identifier
        )
    "};
    let expected = indoc! {"
        response = await client.fetch_document(
            request.document_metadata.original_document_identifier,
        )
    "};
    assert_converges(88, source, expected)
}

#[test]
fn interpolated_string_argument() -> Result<()> {
    assert_converges(
        88,
        indoc! {r#"
            response = await client.get(f"/workspaces/{workspace_id}/projects/{project_id}/documents/{doc_id}")
        "#},
        indoc! {r#"
            response = await client.get(
                f"/workspaces/{workspace_id}/projects/{project_id}/documents/{doc_id}",
            )
        "#},
    )
}

const FLAT: &str = indoc! {"
    result = some_long_function_name(first_argument, second_argument, third_argument, fourth_argument)
"};
const COMPACT: &str = indoc! {"
    result = some_long_function_name(
        first_argument, second_argument, third_argument, fourth_argument,
    )
"};
const WITHOUT_COMMA: &str = indoc! {"
    result = some_long_function_name(
        first_argument, second_argument, third_argument, fourth_argument
    )
"};
const EXPANDED: &str = indoc! {"
    result = some_long_function_name(
        first_argument,
        second_argument,
        third_argument,
        fourth_argument,
    )
"};

#[test_case(88, COMPACT; "default width")]
#[test_case(68, EXPANDED; "only the comma overflows")]
fn argument_layout(width: u16, expected: &str) -> Result<()> {
    assert_converges(width, FLAT, expected)
}

#[test]
fn format_preserves_linter_fix() -> Result<()> {
    let test = CliTest::with_files([("ruff.toml", CONFIG), ("example.py", WITHOUT_COMMA)])?;
    run(&test, &["check", "--fix", "--no-cache", "example.py"])?;
    assert_eq!(test.read_file("example.py")?, COMPACT);
    run(&test, &["format", "--no-cache", "example.py"])?;
    assert_eq!(test.read_file("example.py")?, COMPACT);
    Ok(())
}

#[test]
fn optional_and_required_commas() -> Result<()> {
    assert_converges(
        44,
        indoc! {"
            from my_package import (
                could_fit_one_line,
            )
            from my_package import document_metadata_provider
            from my_package import *
            send(key,)
            only = (key,)
            element = values[key,]
        "},
        indoc! {"
            from my_package import could_fit_one_line
            from my_package import (
                document_metadata_provider,
            )
            from my_package import *

            send(key)
            only = (key,)
            element = values[key,]
        "},
    )
}

#[test]
fn nested_trailing_commas() -> Result<()> {
    assert_converges(
        26,
        indoc! {"
            def get_pixels(image, region):
                match region:
                    case Coordinate(x, y):
                        return [image[y, x]]
        "},
        indoc! {"
            def get_pixels(
                image, region,
            ):
                match region:
                    case Coordinate(
                        x, y,
                    ):
                        return [
                            image[
                                y, x,
                            ],
                        ]
        "},
    )
}

#[test]
fn parenthesized_yield() -> Result<()> {
    assert_converges(
        20,
        "def f():\n    return (yield a, b)\n",
        indoc! {"
            def f():
                return (
                    yield a, b,
                )
        "},
    )
}

#[test]
fn decorated_class() -> Result<()> {
    let formatted = indoc! {r#"
        @register(
            "image", cached=True,
        )
        class ImageHandler[
            Pixel,
        ](
            Handler[Pixel],
            Serializable,
        ):
            def send(self):
                publish(**{
                    "id": self.id,
                })
    "#};
    assert_converges(25, formatted, formatted)
}

#[test]
fn range_from_stdin() -> Result<()> {
    let test = CliTest::with_file("ruff.toml", CONFIG)?;
    assert_cmd_snapshot!(test.format_command()
        .args(["--stdin-filename", "example.py", "--range", "1-2", "-"])
        .pass_stdin(format!("{FLAT}untouched=1\n")), @"
    success: true
    exit_code: 0
    ----- stdout -----
    result = some_long_function_name(
        first_argument, second_argument, third_argument, fourth_argument,
    )
    untouched=1

    ----- stderr -----
    ");
    Ok(())
}

#[test]
fn notebook_cell() -> Result<()> {
    let test = CliTest::with_file("ruff.toml", CONFIG)?;
    let notebook = json!({
        "nbformat": 4,
        "nbformat_minor": 4,
        "metadata": {},
        "cells": [{
            "cell_type": "code",
            "metadata": {},
            "execution_count": null,
            "outputs": [],
            "source": [FLAT.trim_end()],
        }],
    });
    test.write_file("example.ipynb", &notebook.to_string())?;
    run(&test, &["format", "--no-cache", "example.ipynb"])?;
    let formatted = Notebook::from_path(&test.root().join("example.ipynb"))?;
    assert_eq!(formatted.source_code(), COMPACT);
    Ok(())
}

#[test]
fn inline_script_rule_selection() -> Result<()> {
    let header = indoc! {"
        # /// script
        # [tool.ruff]
        # preview = true
        # format.skip-magic-trailing-comma = true
        # lint.select = ['COM812']
        # ///
    "};
    let config = "preview = true\nformat.skip-magic-trailing-comma = true\nlint.select = []";
    let warnings = format_with_settings(
        config,
        &format!("{header}{FLAT}"),
        &format!("{header}{COMPACT}"),
    )?;
    assert!(!warnings.contains("COM812"), "{warnings}");
    Ok(())
}

#[test_case("select = ['ALL']", COMPACT; "all")]
#[test_case("select = ['ALL']\nignore = ['COM812']", WITHOUT_COMMA; "ignored")]
#[test_case("select = ['COM']", COMPACT; "prefix")]
#[test_case("extend-select = ['COM812']", COMPACT; "extended")]
#[test_case("select = ['COM812']\nunfixable = ['COM812']", COMPACT; "unfixable")]
#[test_case("select = []", WITHOUT_COMMA; "disabled")]
fn rule_selection(lint: &str, expected: &str) -> Result<()> {
    let config =
        format!("format.preview = true\nformat.skip-magic-trailing-comma = true\n[lint]\n{lint}");
    let warnings = format_with_settings(&config, FLAT, expected)?;
    assert!(!warnings.contains("COM812"), "{warnings}");
    Ok(())
}

#[test_case("lint.per-file-ignores = {'example.py' = ['COM812']}"; "per file ignore")]
#[test_case("lint.exclude = ['example.py']"; "excluded from linting")]
fn lint_suppression_preserves_project_style(suppression: &str) -> Result<()> {
    format_with_settings(&format!("{CONFIG}{suppression}"), WITHOUT_COMMA, COMPACT)?;
    Ok(())
}

#[test]
fn noqa_preserves_project_style() -> Result<()> {
    assert_converges(
        88,
        "send(\n    request  # noqa: COM812\n)\n",
        "send(\n    request,  # noqa: COM812\n)\n",
    )
}

#[test]
fn formatting_disabled() -> Result<()> {
    let region = format!("# fmt: off\n{WITHOUT_COMMA}# fmt: on\n");
    let statement = format!("{}  # fmt: skip\n", FLAT.trim_end());
    format_with_settings(
        CONFIG,
        &format!("{region}x=1\n{statement}"),
        &format!("{region}x = 1\n{statement}"),
    )?;
    Ok(())
}

const SKIP_MAGIC: &str = "format.skip-magic-trailing-comma = true";

#[test_case(&["preview = true"], EXPANDED; "respect magic commas")]
#[test_case(&[SKIP_MAGIC], WITHOUT_COMMA; "stable")]
#[test_case(&[SKIP_MAGIC, "lint.preview = true"], WITHOUT_COMMA; "lint preview only")]
#[test_case(&[SKIP_MAGIC, "preview = true", "format.preview = false"], WITHOUT_COMMA; "opt out")]
fn incompatible_settings(settings: &[&str], expected: &str) -> Result<()> {
    let config = format!("lint.select = ['COM812']\n{}", settings.join("\n"));
    let warnings = format_with_settings(
        &config,
        &format!("{FLAT}{COMPACT}"),
        &format!("{WITHOUT_COMMA}{expected}"),
    )?;
    assert!(warnings.contains("COM812"), "{warnings}");
    Ok(())
}

#[test_case(true, COMPACT; "both projects ignore magic commas")]
#[test_case(false, WITHOUT_COMMA; "nested project respects magic commas")]
fn nested_settings_and_warnings(skip_magic: bool, nested: &str) -> Result<()> {
    let nested_config = formatdoc! {"
        extend = '../ruff.toml'
        format.skip-magic-trailing-comma = {skip_magic}
        lint.extend-select = ['D203', 'I001']
        lint.isort.split-on-trailing-comma = true
    "};
    let test = CliTest::with_files([
        ("ruff.toml", CONFIG),
        ("example.py", FLAT),
        ("sub/ruff.toml", &nested_config),
        ("sub/example.py", FLAT),
    ])?;

    let warnings = run(&test, &["format", "--no-cache", "."])?;
    assert!(warnings.contains("D203"), "{warnings}");
    assert_eq!(
        warnings.contains("isort.split-on-trailing-comma"),
        skip_magic,
        "{warnings}"
    );
    assert_eq!(warnings.contains("COM812"), !skip_magic, "{warnings}");
    assert_eq!(test.read_file("example.py")?, COMPACT);
    assert_eq!(test.read_file("sub/example.py")?, nested);
    Ok(())
}

#[test]
fn cache_after_enabling_rule() -> Result<()> {
    let test = CliTest::with_file("example.py", WITHOUT_COMMA)?;
    let ignored = format!("{CONFIG}lint.ignore = ['COM812']");

    for (config, expected) in [(ignored.as_str(), WITHOUT_COMMA), (CONFIG, COMPACT)] {
        test.write_file("ruff.toml", config)?;
        run(&test, &["format", "."])?;
        assert_eq!(test.read_file("example.py")?, expected);
    }
    Ok(())
}
