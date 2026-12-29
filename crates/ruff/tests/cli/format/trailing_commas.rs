use anyhow::Result;
use indoc::{formatdoc, indoc};
use insta_cmd::{Spawn, SpawnExt};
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

#[test_case(98, FLAT; "call fits exactly without comma")]
#[test_case(97, COMPACT; "call just wraps")]
#[test_case(88, COMPACT; "default width")]
#[test_case(69, COMPACT; "indented arguments fit exactly with comma")]
#[test_case(68, EXPANDED; "only the comma overflows")]
#[test_case(67, EXPANDED; "arguments already overflow")]
fn argument_layout(width: u16, expected: &str) -> Result<()> {
    assert_converges(width, &format!("{FLAT}{EXPANDED}"), &expected.repeat(2))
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
fn keyword_and_unpacked_arguments() -> Result<()> {
    assert_converges(
        25,
        indoc! {"
            client.send(body=req.data)
            client.send(*req.payloads)
            client.send(**req.headers)
            client.send(url, *args, **kwargs)
        "},
        indoc! {"
            client.send(
                body=req.data,
            )
            client.send(
                *req.payloads,
            )
            client.send(
                **req.headers,
            )
            client.send(
                url, *args, **kwargs,
            )
        "},
    )
}

#[test]
fn decorators_bases_and_parameters() -> Result<()> {
    assert_converges(
        32,
        indoc! {r#"
            @register("invoice", cached=True)
            class Handler(Base, metaclass=Meta):
                def read(self, /, *, raw=False) -> bytes:
                    pass

                def info(self, /) -> Metadata:
                    pass
        "#},
        indoc! {r#"
            @register(
                "invoice", cached=True,
            )
            class Handler(
                Base, metaclass=Meta,
            ):
                def read(
                    self, /, *, raw=False,
                ) -> bytes:
                    pass

                def info(
                    self, /,
                ) -> Metadata:
                    pass
        "#},
    )
}

#[test]
fn single_parameter() -> Result<()> {
    assert_converges(
        20,
        "def fetch(key) -> str:\n    pass\n",
        "def fetch(\n    key,\n) -> str:\n    pass\n",
    )
}

#[test_case(26, "    self, /, *, raw=False,"; "comma fits exactly")]
#[test_case(25, "    self,\n    /,\n    *,\n    raw=False,"; "only the comma overflows")]
fn parameter_layout(width: u16, parameters: &str) -> Result<()> {
    assert_converges(
        width,
        "def fetch_document(self, /, *, raw=False) -> Response:\n    pass\n",
        &format!("def fetch_document(\n{parameters}\n) -> Response:\n    pass\n"),
    )
}

#[test]
fn wrapped_return_annotation() -> Result<()> {
    assert_converges(
        20,
        indoc! {"
            def lookup(key, index) -> dict[Key, Value]:
                pass
        "},
        indoc! {"
            def lookup(
                key, index,
            ) -> dict[
                Key, Value,
            ]:
                pass
        "},
    )
}

#[test]
fn singleton_collections_and_type_parameters() -> Result<()> {
    assert_converges(
        20,
        indoc! {r#"
            names = [user.username]
            send([user.full_name])
            emails = {user.email}
            data = {"id": user.id}
            type Table[Column] = list[Column]
        "#},
        indoc! {r#"
            names = [
                user.username,
            ]
            send([
                user.full_name,
            ])
            emails = {
                user.email,
            }
            data = {
                "id": user.id,
            }
            type Table[
                Column,
            ] = list[Column]
        "#},
    )
}

#[test]
fn patterns() -> Result<()> {
    assert_converges(
        21,
        indoc! {r#"
            match value:
                case Point(x, y=y):
                    pass
                case Point(x_coord):
                    pass
                case [coordinate]:
                    pass
                case {"x": x_coord}:
                    pass
                case (only,):
                    pass
        "#},
        indoc! {r#"
            match value:
                case Point(
                    x, y=y,
                ):
                    pass
                case Point(
                    x_coord,
                ):
                    pass
                case [
                    coordinate,
                ]:
                    pass
                case {
                    "x": x_coord,
                }:
                    pass
                case (only,):
                    pass
        "#},
    )
}

#[test_case(33, "    row_index:stop, column_index,"; "comma fits exactly")]
#[test_case(32, "    row_index:stop,\n    column_index,"; "only the comma overflows")]
fn subscript_items(width: u16, items: &str) -> Result<()> {
    assert_converges(
        width,
        "current = documents[row_index:stop, column_index]\n",
        &format!("current = documents[\n{items}\n]\n"),
    )
}

#[test]
fn subscript_keys_preserve_their_shape() -> Result<()> {
    let source = indoc! {"
        item = rows[
            column_id
        ]
        item = rows[
            column_id,
        ]
        item = rows[
            *columns
        ]
        item = rows[
            column:stop
        ]
        item = rows[
            (row, col)
        ]
    "};
    assert_converges(20, source, source)
}

#[test]
fn parenthesized_generator_argument() -> Result<()> {
    assert_converges(
        24,
        "total = sum((n for n in nums))\n",
        "total = sum(\n    (n for n in nums),\n)\n",
    )
}

#[test]
fn bare_generator_and_comprehensions() -> Result<()> {
    let source = indoc! {"
        total = sum(
            n for n in nums
        )
        items = [
            row
            for row in rows
            if row.active
        ]
        ids = {
            row.id
            for row in rows
            if row.active
        }
        by_id = {
            row.id: row
            for row in rows
            if row.active
        }
    "};
    assert_converges(24, source, source)
}

#[test]
fn nested_calls_break_independently() -> Result<()> {
    assert_converges(
        24,
        indoc! {"
            send(fetch(user_id, key))
            send(client.fetch(user_id, key))
        "},
        indoc! {"
            send(
                fetch(user_id, key),
            )
            send(
                client.fetch(
                    user_id, key,
                ),
            )
        "},
    )
}

#[test]
fn nested_calls_with_adjacent_closing_delimiters() -> Result<()> {
    let source = indoc! {r#"
        outer(
            send([
                first,
                second,
                third,
            ]),
            other,
        )
        outer(
            send("""first
        second"""),
            other,
        )
    "#};
    assert_converges(20, source, source)
}

#[test]
fn comments_separate_the_closing_delimiters() -> Result<()> {
    assert_converges(
        20,
        indoc! {"
            send(  # Batch
                [first, second, third]
            )
            send(
                data  # Raw
            )
        "},
        indoc! {"
            send(  # Batch
                [
                    first,
                    second,
                    third,
                ],
            )
            send(
                data,  # Raw
            )
        "},
    )
}

#[test]
fn comment_between_callable_and_arguments() -> Result<()> {
    assert_converges(
        20,
        indoc! {"
            status = (
                send
                # Raw bytes
                (payload).status_code
            )
        "},
        indoc! {"
            status = (
                send
                # Raw bytes
                (
                    payload,
                ).status_code
            )
        "},
    )
}

#[test]
fn other_parenthesized_expressions() -> Result<()> {
    let source = indoc! {"
        send(
            # No arguments.
        )
        with (  # Only one manager.
            file_manager as file
        ):
            pass
        del (  # Only one target.
            something
        )
        transform = lambda x,: x
    "};
    assert_converges(40, source, source)
}

#[test]
fn indivisible_argument_at_the_limit() -> Result<()> {
    assert_converges(
        40,
        "wrapped = fetch(very_long_identifier_that_fills_line)\n",
        "wrapped = fetch(\n    very_long_identifier_that_fills_line,\n)\n",
    )
}

#[test]
fn interpolated_string_expressions() -> Result<()> {
    let source = indoc! {r#"
        message = f"{
            get_document(  # Inside
                document_id
            )
        }"
        template = t"{
            get_document(  # Inside
                document_id
            )
        }"
    "#};
    assert_converges(40, source, source)
}

#[test]
fn scalar_subscript_after_number() -> Result<()> {
    // COM812 mistakes this subscript for a list. A comma would turn the index into a tuple.
    let source = "item = 1234[\n    column_id\n]\n";
    format_with_settings(&format!("{CONFIG}line-length = 20"), source, source)?;
    Ok(())
}

#[test]
fn range_from_stdin() -> Result<()> {
    let test = CliTest::with_file("ruff.toml", CONFIG)?;
    let (_, output) = test
        .format_command()
        .args(["--stdin-filename", "example.py", "--range", "1-2", "-"])
        .pass_stdin(format!("{FLAT}untouched=1\n"))
        .spawn_with_info(None);
    assert!(output.status.success(), "{output:?}");
    assert_eq!(
        String::from_utf8(output.stdout)?,
        format!("{COMPACT}untouched=1\n")
    );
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
    format_with_settings(&config, FLAT, WITHOUT_COMMA)?;
    let warnings = format_with_settings(&config, COMPACT, expected)?;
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
