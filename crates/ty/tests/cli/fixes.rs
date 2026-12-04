use std::fs;

use insta::assert_snapshot;
use insta_cmd::assert_cmd_snapshot;
use ruff_python_trivia::textwrap::dedent;
use serde_json::{Value, json};

use crate::CliTest;

#[test]
fn notebook_edits_preserve_outputs_and_attachments() -> anyhow::Result<()> {
    let notebook = json!({
        "cells": [
            {"cell_type":"markdown", "source":"heading", "metadata":{},
             "attachments":{"pic":{"image/png":"QUJD"}}},
            {"cell_type":"code", "source":["x = missing"], "metadata":{},
             "outputs":[{"output_type":"stream","name":"stdout","text":["saved output"]}]}
        ],
        "metadata":{}, "nbformat":4, "nbformat_minor":4
    });
    let case = CliTest::with_file("example.ipynb", &notebook.to_string())?;
    let path = case.root().join("example.ipynb");
    let check = case.command().output()?;
    assert_eq!(check.status.code(), Some(1));
    assert!(String::from_utf8(check.stdout)?.contains("unresolved-reference"));
    assert_eq!(fs::read_to_string(&path)?, notebook.to_string());

    let fix = case.command().arg("--add-ignore").output()?;
    assert!(fix.status.success(), "{fix:?}");
    let written: Value = serde_json::from_slice(&fs::read(&path)?)?;
    assert_eq!(
        written["cells"][0]["attachments"],
        notebook["cells"][0]["attachments"]
    );
    assert_eq!(
        written["cells"][1]["outputs"],
        notebook["cells"][1]["outputs"]
    );
    assert!(
        written["cells"][1]["source"]
            .to_string()
            .contains("ty: ignore")
    );
    assert!(case.command().output()?.status.success());
    Ok(())
}

#[test]
fn add_ignore() -> anyhow::Result<()> {
    let case = CliTest::with_file(
        "different_violations.py",
        r#"
            import sys

            x = 1 + a

            if sys.does_not_exist:
                ...

            def test(a, b): ...

            test(x = 10, b = 12)
            "#,
    )?;

    assert_cmd_snapshot!(case.command().arg("--add-ignore"), @"
    success: true
    exit_code: 0
    ----- stdout -----
    All checks passed!
    Added 4 ignore comments

    ----- stderr -----
    ");

    // There should be no diagnostics when running ty again
    assert_cmd_snapshot!(case.command(), @"
    success: true
    exit_code: 0
    ----- stdout -----
    All checks passed!

    ----- stderr -----
    ");

    Ok(())
}

#[test]
fn add_ignore_keeps_nested_blanket_suppression_used() -> anyhow::Result<()> {
    let case = CliTest::with_file(
        "nested.py",
        r#"
            def f(value: int) -> int:
                return value

            seen_code = True
            # ty: ignore[]
            values = [
                # ty: ignore[blanket-ignore-comment]
                # ty: ignore
                f("bad"),
                # ty: ignore
                missing,
            ]
            "#,
    )?;

    assert_cmd_snapshot!(
        case.command()
            .arg("--add-ignore")
            .arg("--warn")
            .arg("blanket-ignore-comment"),
        @"
    success: true
    exit_code: 0
    ----- stdout -----
    All checks passed!
    Added 1 ignore comment

    ----- stderr -----
    "
    );

    assert_snapshot!(fs::read_to_string(case.root().join("nested.py"))?, @r#"

    def f(value: int) -> int:
        return value

    seen_code = True
    # ty: ignore[blanket-ignore-comment]
    values = [
        # ty: ignore[blanket-ignore-comment]
        # ty: ignore
        f("bad"),
        # ty: ignore
        missing,
    ]
    "#);

    Ok(())
}

#[test]
fn add_ignore_unfixable() -> anyhow::Result<()> {
    let case = CliTest::with_files([
        ("has_syntax_error.py", r"print(x  # [unresolved-reference]"),
        (
            "different_violations.py",
            r#"
            import sys

            x = 1 + a

            reveal_type(x)

            if sys.does_not_exist:
                ...
            "#,
        ),
        (
            "repeated_violations.py",
            r#"
            x = (
                1 +
                a * b
            )

            y = y  # ty: ignore[unresolved-reference]
            "#,
        ),
    ])?;

    assert_cmd_snapshot!(case.command().arg("--add-ignore").env("RUST_BACKTRACE", "1"), @"
    success: false
    exit_code: 1
    ----- stdout -----
    info[revealed-type]: Revealed type
     --> different_violations.py:6:13
      |
    6 | reveal_type(x)  # ty: ignore[undefined-reveal]
      |             ^ `Unknown`

    error[unresolved-reference]: Name `x` used when not defined
     --> has_syntax_error.py:1:7
      |
    1 | print(x  # [unresolved-reference]
      |       ^

    error[invalid-syntax]: unexpected EOF while parsing
     --> has_syntax_error.py:1:34
      |
    1 | print(x  # [unresolved-reference]
      |                                  ^

    Found 3 diagnostics
    Added 5 ignore comments

    ----- stderr -----
    WARN Skipping file `has_syntax_error.py` with syntax errors
    ");

    Ok(())
}

#[test]
fn fix() -> anyhow::Result<()> {
    let case = CliTest::with_file(
        "unused_ignore.py",
        r#"
            x = 1  # ty: ignore[unresolved-reference]
            values = [
                # ty: ignore[]
                1,
            ]
            "#,
    )?;

    assert_cmd_snapshot!(
        case.command().arg("--fix").arg("--warn").arg("unused-ignore-comment"),
        @"
    success: true
    exit_code: 0
    ----- stdout -----
    Found 2 diagnostics (2 fixed, 0 remaining).

    ----- stderr -----
    "
    );

    assert_snapshot!(
        fs::read_to_string(case.root().join("unused_ignore.py"))?,
        @"

    x = 1
    values = [
        1,
    ]
    "
    );

    Ok(())
}

#[test]
fn fix_refreshes_annotations_in_unchanged_callers() -> anyhow::Result<()> {
    let case = CliTest::with_files([
        (
            "a.py",
            r"
            # ty: ignore
            def f(x: int): ...
            ",
        ),
        (
            "b.py",
            r#"
            from a import f
            f("")
            "#,
        ),
    ])?;

    assert_cmd_snapshot!(case.command().arg("--fix"), @r#"
    success: false
    exit_code: 1
    ----- stdout -----
    error[invalid-argument-type]: Argument to function `f` is incorrect
     --> b.py:3:3
      |
    3 | f("")
      |   ^^ Expected `int`, found `Literal[""]`
    info: Function defined here
     --> a.py:2:5
      |
    2 | def f(x: int): ...
      |     ^ ------ Parameter declared here

    Found 2 diagnostics (1 fixed, 1 remaining).

    ----- stderr -----
    "#);

    Ok(())
}

#[test]
fn fix_unused_ignore_after_line_continuation() -> anyhow::Result<()> {
    let case = CliTest::with_file(
        "example.py",
        r"
            x = 1 \
                # ty: ignore[invalid-assignment]
            +2
            # This backslash is part of the comment \
            # type: ignore
            y = 2
            ",
    )?;

    assert_cmd_snapshot!(case.command().arg("--fix"), @"
    success: true
    exit_code: 0
    ----- stdout -----
    Found 2 diagnostics (2 fixed, 0 remaining).

    ----- stderr -----
    ");

    assert_eq!(
        fs::read_to_string(case.root().join("example.py"))?,
        dedent(
            r"
            x = 1
            +2
            # This backslash is part of the comment \
            y = 2
            "
        )
    );

    Ok(())
}

#[test]
fn fix_unfixable() -> anyhow::Result<()> {
    // Only the Python file with a syntax error should trigger a warning about skipped fixes.
    // The renamed rule in `pyproject.toml` should still be reported.
    let case = CliTest::with_files([
        (
            "has_syntax_error.py",
            "
            x = 1  # ty: ignore[unresolved-reference]
            x = (
            ",
        ),
        (
            "pyproject.toml",
            "
            [tool.ty.rules]
            unsound-return-statement = 'ignore'
            ",
        ),
        (
            "unused_ignore.py",
            r#"
            x = 1  # ty: ignore[unresolved-reference]
            "#,
        ),
    ])?;

    assert_cmd_snapshot!(
        case.command().arg("--fix").arg("--warn").arg("unused-ignore-comment"),
        @"
    success: false
    exit_code: 1
    ----- stdout -----
    warning[unused-ignore-comment]: Unused `ty: ignore` directive
     --> has_syntax_error.py:2:8
      |
    2 | x = 1  # ty: ignore[unresolved-reference]
      |        ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
    help: Remove the unused suppression comment
      |
    1 |
      - x = 1  # ty: ignore[unresolved-reference]
    2 + x = 1
    3 | x = (
      |

    error[invalid-syntax]: unexpected EOF while parsing
     --> has_syntax_error.py:4:1
      |
    4 |
      | ^

    warning[renamed-rule]: Rule `unsound-return-statement` has been renamed to `unsound-return`
     --> pyproject.toml:3:1
      |
    3 | unsound-return-statement = 'ignore'
      | ^^^^^^^^^^^^^^^^^^^^^^^^

    Found 4 diagnostics (1 fixed, 3 remaining).

    ----- stderr -----
    WARN Skipping file `has_syntax_error.py` with syntax errors
    "
    );

    assert_snapshot!(
        fs::read_to_string(case.root().join("unused_ignore.py"))?,
        @r"
    x = 1
    "
    );

    Ok(())
}

#[test]
fn unsafe_fix() -> anyhow::Result<()> {
    let case = CliTest::with_file("unsafe_fix.py", "raise NotImplemented")?;

    assert_cmd_snapshot!(case.command(), @"
    success: false
    exit_code: 1
    ----- stdout -----
    error[invalid-raise]: Cannot raise `NotImplemented`
     --> unsafe_fix.py:1:7
      |
    1 | raise NotImplemented
      |       ^^^^^^^^^^^^^^ Did you mean `NotImplementedError`?
    info: Can only raise an instance or subclass of `BaseException`
    help: Use `NotImplementedError` instead
      |
      - raise NotImplemented
    1 + raise NotImplementedError
      |
    note: This is an unsafe fix and may change runtime behavior

    Found 1 diagnostic

    ----- stderr -----
    ");

    Ok(())
}

#[test]
fn display_only_fix() -> anyhow::Result<()> {
    let case = CliTest::with_file("display_only_fix.py", "if (x for x in range(3)): pass")?;

    assert_cmd_snapshot!(case.command(), @"
    success: false
    exit_code: 1
    ----- stdout -----
    warning[redundant-condition]: A generator is always truthy
     --> display_only_fix.py:1:4
      |
    1 | if (x for x in range(3)): pass
      |    ^^^^^^^^^^^^^^^^^^^^^ Inferred type `GeneratorType[int, None, None]` is always truthy
    help: Did you mean to use `any()`?
      |
      - if (x for x in range(3)): pass
    1 + if any((x for x in range(3))): pass
      |
    note: This suggestion may be incorrect or produce invalid syntax. It requires manual review and cannot be applied automatically

    Found 1 diagnostic

    ----- stderr -----
    ");

    Ok(())
}

#[test]
fn fix_clean_file() -> anyhow::Result<()> {
    let case = CliTest::with_file(
        "clean.py",
        r#"
            x = 1
            "#,
    )?;

    assert_cmd_snapshot!(case.command().arg("--fix"), @"
    success: true
    exit_code: 0
    ----- stdout -----
    All checks passed!

    ----- stderr -----
    ");

    Ok(())
}

/// `--fix` respects the baseline so users can fix new diagnostics without also modifying code
/// for existing ones. Users can apply all available fixes by running without a baseline.
#[test]
fn fix_skips_baselined_diagnostics() -> anyhow::Result<()> {
    let case = CliTest::with_files([
        (
            "pyproject.toml",
            r"
            [tool.ty]
            baseline = 'baseline.json'
            ",
        ),
        (
            "unused_ignore.py",
            r"
            x = 1  # ty: ignore[unresolved-reference]
            ",
        ),
    ])?;
    assert_cmd_snapshot!(case.command().args(["--warn", "unused-ignore-comment", "--update-baseline"]), @"
    success: true
    exit_code: 0
    ----- stdout -----
    Updated baseline `<temp_dir>/baseline.json` with 1 diagnostic.

    ----- stderr -----
    ");

    case.write_file(
        "unused_ignore.py",
        r"
        x = 1  # ty: ignore[unresolved-reference]
        y = 2  # ty: ignore[unresolved-reference]
        ",
    )?;
    assert_cmd_snapshot!(case.command().args(["--warn", "unused-ignore-comment", "--fix"]), @"
    success: true
    exit_code: 0
    ----- stdout -----
    Found 1 diagnostic (1 fixed, 0 remaining).

    ----- stderr -----
    ");
    assert_snapshot!(fs::read_to_string(case.root().join("unused_ignore.py"))?, @"
    x = 1  # ty: ignore[unresolved-reference]
    y = 2
    ");
    Ok(())
}

#[test]
fn add_ignore_skips_baselined_diagnostics() -> anyhow::Result<()> {
    let case = CliTest::with_files([
        (
            "pyproject.toml",
            r"
            [tool.ty]
            baseline = 'baseline.json'
            ",
        ),
        (
            "errors.py",
            r"
            x: int = 'wrong'
            ",
        ),
    ])?;
    assert_cmd_snapshot!(case.command().arg("--update-baseline"), @"
    success: true
    exit_code: 0
    ----- stdout -----
    Updated baseline `<temp_dir>/baseline.json` with 1 diagnostic.

    ----- stderr -----
    ");

    case.write_file(
        "errors.py",
        r"
        x: int = 'wrong'
        print(missing)
        ",
    )?;
    assert_cmd_snapshot!(case.command().arg("--add-ignore"), @"
    success: true
    exit_code: 0
    ----- stdout -----
    All checks passed!
    Added 1 ignore comment

    ----- stderr -----
    ");
    assert_snapshot!(fs::read_to_string(case.root().join("errors.py"))?, @r#"
    x: int = 'wrong'
    print(missing)  # ty: ignore[unresolved-reference]
    "#);
    Ok(())
}
