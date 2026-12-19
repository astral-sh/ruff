//! Tests the interaction of the `lint` configuration section

use std::fs;
use std::io;
use std::process::{Command, Stdio};
use std::str;

use anyhow::Result;
use indoc::indoc;

use insta_cmd::{assert_cmd_snapshot, get_cargo_bin};
use ruff_python_trivia::textwrap::dedent;

use crate::CliTest;

const BIN_NAME: &str = "ruff";
const STDIN_BASE_OPTIONS: &[&str] = &["check", "--no-cache", "--output-format", "concise"];

impl CliTest {
    fn check_command(&self) -> Command {
        let mut command = self.command();
        command.args(STDIN_BASE_OPTIONS);
        command
    }
}

#[test]
fn verbose_logging_with_closed_stderr() -> Result<()> {
    let case = CliTest::with_file("test.py", "import os\n")?;
    let (reader, writer) = io::pipe()?;
    drop(reader);

    assert_cmd_snapshot!(case.check_command()
        .args(["--isolated", "--verbose", "test.py"])
        .stderr(writer), @"
    success: false
    exit_code: 1
    ----- stdout -----
    test.py:1:8: F401 [*] `os` imported but unused
    Found 1 error.
    [*] 1 fixable with `--fix`.

    ----- stderr -----
    ");
    Ok(())
}

#[test]
fn top_level_options() -> Result<()> {
    let test = CliTest::new()?;
    test.write_file(
        "ruff.toml",
        r#"
extend-select = ["B", "Q"]

[flake8-quotes]
inline-quotes = "single"
"#,
    )?;

    assert_cmd_snapshot!(test.check_command()
            .arg("--config")
            .arg("ruff.toml")
            .args(["--stdin-filename", "test.py"])
            .arg("-")
            .pass_stdin(r#"a = "abcba".strip("aba")"#), @"
    success: false
    exit_code: 1
    ----- stdout -----
    test.py:1:5: Q000 [*] Double quotes found but single quotes preferred
    test.py:1:5: B005 Using `.strip()` with multi-character strings is misleading
    test.py:1:19: Q000 [*] Double quotes found but single quotes preferred
    test.py:1:19: PLE1310 String `strip` call contains duplicate characters
    Found 4 errors.
    [*] 2 fixable with `--fix`.

    ----- stderr -----
    warning: The top-level linter settings are deprecated in favour of their counterparts in the `lint` section. Please update the following options in `ruff.toml`:
      - 'extend-select' -> 'lint.extend-select'
      - 'flake8-quotes' -> 'lint.flake8-quotes'
    ");

    Ok(())
}

#[test]
fn lint_options() -> Result<()> {
    let case = CliTest::with_file(
        "ruff.toml",
        r#"
[lint]
extend-select = ["B", "Q"]

[lint.flake8-quotes]
inline-quotes = "single"
"#,
    )?;

    assert_cmd_snapshot!(
        case.check_command()
            .arg("--config")
            .arg("ruff.toml")
            .arg("-")
            .pass_stdin(r#"a = "abcba".strip("aba")"#), @"
    success: false
    exit_code: 1
    ----- stdout -----
    -:1:5: Q000 [*] Double quotes found but single quotes preferred
    -:1:5: B005 Using `.strip()` with multi-character strings is misleading
    -:1:19: Q000 [*] Double quotes found but single quotes preferred
    -:1:19: PLE1310 String `strip` call contains duplicate characters
    Found 4 errors.
    [*] 2 fixable with `--fix`.

    ----- stderr -----
    ");

    Ok(())
}

/// Tests that configurations from the top-level and `lint` section are merged together.
#[test]
fn mixed_levels() -> Result<()> {
    let test = CliTest::new()?;
    test.write_file(
        "ruff.toml",
        r#"
extend-select = ["B", "Q"]

[lint.flake8-quotes]
inline-quotes = "single"
"#,
    )?;

    assert_cmd_snapshot!(test.check_command()
        .arg("--config")
        .arg("ruff.toml")
        .arg("-")
        .pass_stdin(r#"a = "abcba".strip("aba")"#), @"
    success: false
    exit_code: 1
    ----- stdout -----
    -:1:5: Q000 [*] Double quotes found but single quotes preferred
    -:1:5: B005 Using `.strip()` with multi-character strings is misleading
    -:1:19: Q000 [*] Double quotes found but single quotes preferred
    -:1:19: PLE1310 String `strip` call contains duplicate characters
    Found 4 errors.
    [*] 2 fixable with `--fix`.

    ----- stderr -----
    warning: The top-level linter settings are deprecated in favour of their counterparts in the `lint` section. Please update the following options in `ruff.toml`:
      - 'extend-select' -> 'lint.extend-select'
    ");

    Ok(())
}

/// Tests that options in the `lint` section have higher precedence than top-level options (because they are more specific).
#[test]
fn precedence() -> Result<()> {
    let test = CliTest::new()?;
    test.write_file(
        "ruff.toml",
        r#"
[lint]
extend-select = ["B", "Q"]

[flake8-quotes]
inline-quotes = "double"

[lint.flake8-quotes]
inline-quotes = "single"
"#,
    )?;

    assert_cmd_snapshot!(test.check_command()
        .arg("--config")
        .arg("ruff.toml")
        .arg("-")
        .pass_stdin(r#"a = "abcba".strip("aba")"#), @"
    success: false
    exit_code: 1
    ----- stdout -----
    -:1:5: Q000 [*] Double quotes found but single quotes preferred
    -:1:5: B005 Using `.strip()` with multi-character strings is misleading
    -:1:19: Q000 [*] Double quotes found but single quotes preferred
    -:1:19: PLE1310 String `strip` call contains duplicate characters
    Found 4 errors.
    [*] 2 fixable with `--fix`.

    ----- stderr -----
    warning: The top-level linter settings are deprecated in favour of their counterparts in the `lint` section. Please update the following options in `ruff.toml`:
      - 'flake8-quotes' -> 'lint.flake8-quotes'
    ");

    Ok(())
}

#[test]
fn exclude() -> Result<()> {
    let case = CliTest::new()?;

    case.write_file(
        "ruff.toml",
        r#"
extend-select = ["B", "Q"]
extend-exclude = ["out"]

[lint]
exclude = ["test.py", "generated.py"]

[lint.flake8-quotes]
inline-quotes = "single"
"#,
    )?;

    case.write_file(
        "main.py",
        r#"from test import say_hy

if __name__ == "__main__":
    say_hy("dear Ruff contributor")
"#,
    )?;

    // Excluded file but passed to the CLI directly, should be linted
    case.write_file(
        "test.py",
        r#"def say_hy(name: str):
        print(f"Hy {name}")"#,
    )?;

    case.write_file(
        "generated.py",
        r#"NUMBERS = [
     0,  1,  2,  3,  4,  5,  6,  7,  8,  9,
    10, 11, 12, 13, 14, 15, 16, 17, 18, 19
]
OTHER = "OTHER"
"#,
    )?;

    case.write_file("out/a.py", r#"a = "a""#)?;

    assert_cmd_snapshot!(
        case.check_command()
            .args(["--config", "ruff.toml"])
            // Explicitly pass test.py, should be linted regardless of it being excluded by lint.exclude
            .arg("test.py")
            // Lint all other files in the directory, should respect the `exclude` and `lint.exclude` options
            .arg("."), @"
    success: false
    exit_code: 1
    ----- stdout -----
    main.py:3:16: Q000 [*] Double quotes found but single quotes preferred
    main.py:4:12: Q000 [*] Double quotes found but single quotes preferred
    test.py:2:15: Q000 [*] Double quotes found but single quotes preferred
    Found 3 errors.
    [*] 3 fixable with `--fix`.

    ----- stderr -----
    warning: The top-level linter settings are deprecated in favour of their counterparts in the `lint` section. Please update the following options in `ruff.toml`:
      - 'extend-select' -> 'lint.extend-select'
    ");

    Ok(())
}

/// Regression test for <https://github.com/astral-sh/ruff/issues/20035>
#[test]
fn deduplicate_directory_and_explicit_file() -> Result<()> {
    let case = CliTest::new()?;

    case.write_file(
        "ruff.toml",
        r#"
[lint]
exclude = ["main.py"]
"#,
    )?;

    case.write_file("main.py", "import os\n")?;

    assert_cmd_snapshot!(
        case.check_command()
            .args(["--config", "ruff.toml"])
            .arg(".")
            // Explicitly pass main.py, should be linted regardless of it being excluded by lint.exclude
            .arg("main.py"),
        @"
    success: false
    exit_code: 1
    ----- stdout -----
    main.py:1:8: F401 [*] `os` imported but unused
    Found 1 error.
    [*] 1 fixable with `--fix`.

    ----- stderr -----
    "
    );

    Ok(())
}

#[test]
fn exclude_stdin() -> Result<()> {
    let case = CliTest::with_file(
        "ruff.toml",
        r#"
extend-select = ["B", "Q"]

[lint]
exclude = ["generated.py"]

[lint.flake8-quotes]
inline-quotes = "single"
"#,
    )?;

    assert_cmd_snapshot!(
        case.check_command()
            .args(["--config", "ruff.toml"])
            .args(["--stdin-filename", "generated.py"])
            .arg("-")
            .pass_stdin(r#"
from test import say_hy

if __name__ == "__main__":
    say_hy("dear Ruff contributor")
"#), @"
    success: false
    exit_code: 1
    ----- stdout -----
    generated.py:4:16: Q000 [*] Double quotes found but single quotes preferred
    generated.py:5:12: Q000 [*] Double quotes found but single quotes preferred
    Found 2 errors.
    [*] 2 fixable with `--fix`.

    ----- stderr -----
    warning: The top-level linter settings are deprecated in favour of their counterparts in the `lint` section. Please update the following options in `ruff.toml`:
      - 'extend-select' -> 'lint.extend-select'
    ");

    Ok(())
}

#[test]
fn line_too_long_width_override() -> Result<()> {
    let test = CliTest::new()?;
    test.write_file(
        "ruff.toml",
        r#"
line-length = 80
select = ["E501"]

[pycodestyle]
max-line-length = 100
"#,
    )?;

    assert_cmd_snapshot!(test.check_command()
        .arg("--config")
        .arg("ruff.toml")
        .args(["--stdin-filename", "test.py"])
        .arg("-")
        .pass_stdin(r#"
# longer than 80, but less than 100
_ = "---------------------------------------------------------------------------亜亜亜亜亜亜"
# longer than 100
_ = "---------------------------------------------------------------------------亜亜亜亜亜亜亜亜亜亜亜亜亜亜"
"#), @"
    success: false
    exit_code: 1
    ----- stdout -----
    test.py:5:91: E501 Line too long (109 > 100)
    Found 1 error.

    ----- stderr -----
    warning: The top-level linter settings are deprecated in favour of their counterparts in the `lint` section. Please update the following options in `ruff.toml`:
      - 'select' -> 'lint.select'
      - 'pycodestyle' -> 'lint.pycodestyle'
    ");

    Ok(())
}

#[test]
fn per_file_ignores_stdin() -> Result<()> {
    let fixture = CliTest::with_file(
        "ruff.toml",
        r#"
extend-select = ["B", "Q"]

[lint.flake8-quotes]
inline-quotes = "single"
"#,
    )?;

    assert_cmd_snapshot!(fixture
        .check_command()
        .args(["--config", "ruff.toml"])
        .args(["--stdin-filename", "generated.py"])
        .args(["--per-file-ignores", "generated.py:Q"])
        .arg("-")
        .pass_stdin(r#"
import os

from test import say_hy

if __name__ == "__main__":
    say_hy("dear Ruff contributor")
"#), @"
    success: false
    exit_code: 1
    ----- stdout -----
    generated.py:2:8: F401 [*] `os` imported but unused
    Found 1 error.
    [*] 1 fixable with `--fix`.

    ----- stderr -----
    warning: The top-level linter settings are deprecated in favour of their counterparts in the `lint` section. Please update the following options in `ruff.toml`:
      - 'extend-select' -> 'lint.extend-select'
    ");

    Ok(())
}

#[test]
fn extend_per_file_ignores_stdin() -> Result<()> {
    let fixture = CliTest::with_file(
        "ruff.toml",
        r#"
extend-select = ["B", "Q"]

[lint.flake8-quotes]
inline-quotes = "single"
"#,
    )?;

    assert_cmd_snapshot!(fixture
        .check_command()
        .args(["--config", "ruff.toml"])
        .args(["--stdin-filename", "generated.py"])
        .args(["--extend-per-file-ignores", "generated.py:Q"])
        .arg("-")
        .pass_stdin(r#"
import os

from test import say_hy

if __name__ == "__main__":
    say_hy("dear Ruff contributor")
"#), @"
    success: false
    exit_code: 1
    ----- stdout -----
    generated.py:2:8: F401 [*] `os` imported but unused
    Found 1 error.
    [*] 1 fixable with `--fix`.

    ----- stderr -----
    warning: The top-level linter settings are deprecated in favour of their counterparts in the `lint` section. Please update the following options in `ruff.toml`:
      - 'extend-select' -> 'lint.extend-select'
    ");

    Ok(())
}

/// Regression test for [#8858](https://github.com/astral-sh/ruff/issues/8858)
#[test]
fn parent_configuration_override() -> Result<()> {
    let fixture = CliTest::new()?;
    fixture.write_file(
        "ruff.toml",
        r#"
[lint]
select = ["ALL"]
"#,
    )?;

    fixture.write_file(
        "subdirectory/ruff.toml",
        r#"
[lint]
ignore = ["D203", "D212"]
"#,
    )?;

    assert_cmd_snapshot!(fixture
        .check_command()
        .current_dir(fixture.root().join("subdirectory"))
        , @"
    success: true
    exit_code: 0
    ----- stdout -----
    All checks passed!

    ----- stderr -----
    ");

    Ok(())
}

#[test]
fn nonexistent_config_file() {
    assert_cmd_snapshot!(Command::new(get_cargo_bin(BIN_NAME))
        .args(STDIN_BASE_OPTIONS)
        .args(["--config", "foo.toml", "."]), @"
    success: false
    exit_code: 2
    ----- stdout -----

    ----- stderr -----
    error: invalid value 'foo.toml' for '--config <CONFIG_OPTION>'

      tip: A `--config` flag must either be a path to a `.toml` configuration file
           or a TOML `<KEY> = <VALUE>` pair overriding a specific configuration
           option

    It looks like you were trying to pass a path to a configuration file.
    The path `foo.toml` does not point to a configuration file

    For more information, try '--help'.
    ");
}

#[test]
fn config_override_rejected_if_invalid_toml() {
    assert_cmd_snapshot!(Command::new(get_cargo_bin(BIN_NAME))
        .args(STDIN_BASE_OPTIONS)
        .args(["--config", "foo = bar", "."]), @"
    success: false
    exit_code: 2
    ----- stdout -----

    ----- stderr -----
    error: invalid value 'foo = bar' for '--config <CONFIG_OPTION>'

      tip: A `--config` flag must either be a path to a `.toml` configuration file
           or a TOML `<KEY> = <VALUE>` pair overriding a specific configuration
           option

    The supplied argument is not valid TOML:

    TOML parse error at line 1, column 7
      |
    1 | foo = bar
      |       ^^^
    string values must be quoted, expected literal string

    For more information, try '--help'.
    ");
}

#[test]
fn too_many_config_files() -> Result<()> {
    let fixture = CliTest::new()?;
    fixture.write_file("ruff.toml", "")?;
    fixture.write_file("ruff2.toml", "")?;

    assert_cmd_snapshot!(fixture
        .check_command()
        .arg("--config")
        .arg("ruff.toml")
        .arg("--config")
        .arg("ruff2.toml")
        .arg("."), @"
    success: false
    exit_code: 2
    ----- stdout -----

    ----- stderr -----
    ruff failed
      Cause: You cannot specify more than one configuration file on the command line.

      tip: remove either `--config=ruff.toml` or `--config=ruff2.toml`.
           For more information, try `--help`.
    ");
    Ok(())
}

#[test]
fn extend_passed_via_config_argument() {
    assert_cmd_snapshot!(Command::new(get_cargo_bin(BIN_NAME))
        .args(STDIN_BASE_OPTIONS)
        .args(["--config", "extend = 'foo.toml'", "."]), @"
    success: false
    exit_code: 2
    ----- stdout -----

    ----- stderr -----
    error: invalid value 'extend = 'foo.toml'' for '--config <CONFIG_OPTION>'

      tip: Cannot include `extend` in a --config flag value

    For more information, try '--help'.
    ");
}

#[test]
fn nonexistent_extend_file() -> Result<()> {
    let fixture = CliTest::new()?;
    fixture.write_file(
        "ruff.toml",
        r#"
extend = "ruff2.toml"
"#,
    )?;

    fixture.write_file(
        "ruff2.toml",
        r#"
extend = "ruff3.toml"
"#,
    )?;

    assert_cmd_snapshot!(fixture
        .check_command(), @"
    success: false
    exit_code: 2
    ----- stdout -----

    ----- stderr -----
    ruff failed
      Cause: Failed to load extended configuration `[TMP]/ruff3.toml` (`[TMP]/ruff.toml` extends `[TMP]/ruff2.toml` extends `[TMP]/ruff3.toml`)
      Cause: Failed to read [TMP]/ruff3.toml
      Cause: No such file or directory (os error 2)
    ");

    Ok(())
}

#[test]
fn extend_banned_api() -> Result<()> {
    let fixture = CliTest::new()?;
    fixture.write_file(
        "ruff.toml",
        r#"
        [lint]
        select = ["TID251"]

        [lint.flake8-tidy-imports.extend-banned-api]
        "typing.TypedDict".msg = "Use typing_extensions.TypedDict instead."
        "cgi".msg = "Use a supported library instead."
        "typing.Any".msg = "Use a precise type instead."
        "#,
    )?;
    fixture.write_file(
        "test.py",
        "
        import cgi
        from typing import TypedDict
        import typing
        x: typing.Any
        ",
    )?;

    assert_cmd_snapshot!(fixture.check_command(), @"
    success: false
    exit_code: 1
    ----- stdout -----
    test.py:2:8: TID251 `cgi` is banned: Use a supported library instead.
    test.py:3:20: TID251 `typing.TypedDict` is banned: Use typing_extensions.TypedDict instead.
    test.py:5:4: TID251 `typing.Any` is banned: Use a precise type instead.
    Found 3 errors.

    ----- stderr -----
    ");
    Ok(())
}

#[test]
fn extend_banned_api_inherited() -> Result<()> {
    let fixture = CliTest::new()?;
    fixture.write_file(
        "ruff.toml",
        r#"
        [lint]
        select = ["TID251"]

        [lint.flake8-tidy-imports.banned-api]
        "cgi".msg = "The cgi module is deprecated."
        "pipes".msg = "Use shlex instead."

        [lint.flake8-tidy-imports.extend-banned-api]
        "typing.Any".msg = "Use a precise type instead."
        "#,
    )?;
    fixture.write_file(
        "child/ruff.toml",
        r#"
        extend = "../ruff.toml"

        [lint.flake8-tidy-imports.extend-banned-api]
        "cgi".msg = "Use a supported library instead."
        "typing.TypedDict".msg = "Use typing_extensions.TypedDict instead."
        "#,
    )?;
    fixture.write_file(
        "child/grandchild/ruff.toml",
        r#"
        extend = "../ruff.toml"
        "#,
    )?;
    fixture.write_file(
        "child/grandchild/test.py",
        "
        import cgi
        import pipes
        from typing import Any, TypedDict
        ",
    )?;

    assert_cmd_snapshot!(fixture.check_command(), @"
    success: false
    exit_code: 1
    ----- stdout -----
    child/grandchild/test.py:2:8: TID251 `cgi` is banned: Use a supported library instead.
    child/grandchild/test.py:3:8: TID251 `pipes` is banned: Use shlex instead.
    child/grandchild/test.py:4:25: TID251 `typing.TypedDict` is banned: Use typing_extensions.TypedDict instead.
    Found 3 errors.

    ----- stderr -----
    ");

    // Clear inherited extensions while preserving the inherited base bans.
    fixture.write_file(
        "child/grandchild/ruff.toml",
        r#"
        extend = "../ruff.toml"
        [lint.flake8-tidy-imports]
        extend-banned-api = {}
        "#,
    )?;
    assert_cmd_snapshot!(fixture.check_command(), @"
    success: false
    exit_code: 1
    ----- stdout -----
    child/grandchild/test.py:2:8: TID251 `cgi` is banned: The cgi module is deprecated.
    child/grandchild/test.py:3:8: TID251 `pipes` is banned: Use shlex instead.
    Found 2 errors.

    ----- stderr -----
    ");

    // Clear inherited base bans while preserving the inherited extensions.
    fixture.write_file(
        "child/grandchild/ruff.toml",
        r#"
        extend = "../ruff.toml"
        [lint.flake8-tidy-imports]
        banned-api = {}
        "#,
    )?;
    assert_cmd_snapshot!(fixture.check_command(), @"
    success: false
    exit_code: 1
    ----- stdout -----
    child/grandchild/test.py:2:8: TID251 `cgi` is banned: Use a supported library instead.
    child/grandchild/test.py:4:25: TID251 `typing.TypedDict` is banned: Use typing_extensions.TypedDict instead.
    Found 2 errors.

    ----- stderr -----
    ");
    Ok(())
}

#[test]
fn circular_extend() -> Result<()> {
    let fixture = CliTest::new()?;
    fixture.write_file(
        "ruff.toml",
        r#"
extend = "ruff2.toml"
"#,
    )?;
    fixture.write_file(
        "ruff2.toml",
        r#"
extend = "ruff3.toml"
"#,
    )?;
    fixture.write_file(
        "ruff3.toml",
        r#"
extend = "ruff.toml"
"#,
    )?;

    assert_cmd_snapshot!(fixture
        .check_command(),
        @"
    success: false
    exit_code: 2
    ----- stdout -----

    ----- stderr -----
    ruff failed
      Cause: Circular configuration detected: `[TMP]/ruff.toml` extends `[TMP]/ruff2.toml` extends `[TMP]/ruff3.toml` extends `[TMP]/ruff.toml`
    ");

    Ok(())
}

#[test]
fn parse_error_extends() -> Result<()> {
    let fixture = CliTest::new()?;
    fixture.write_file(
        "ruff.toml",
        r#"
extend = "ruff2.toml"
"#,
    )?;
    fixture.write_file(
        "ruff2.toml",
        r#"
[lint]
select = [E501]
"#,
    )?;

    assert_cmd_snapshot!(
        fixture.check_command(),
        @"
    success: false
    exit_code: 2
    ----- stdout -----

    ----- stderr -----
    ruff failed
      Cause: Failed to load extended configuration `[TMP]/ruff2.toml` (`[TMP]/ruff.toml` extends `[TMP]/ruff2.toml`)
      Cause: Failed to parse [TMP]/ruff2.toml
      Cause: TOML parse error at line 3, column 11
      |
    3 | select = [E501]
      |           ^^^^
    string values must be quoted, expected literal string
    ");

    Ok(())
}

#[test]
fn config_file_and_isolated() -> Result<()> {
    let fixture = CliTest::new()?;
    fixture.write_file("ruff.toml", "")?;

    assert_cmd_snapshot!(fixture
        .check_command()
        .arg("--config")
        .arg("ruff.toml")
        .arg("--isolated")
        .arg("."), @"
    success: false
    exit_code: 2
    ----- stdout -----

    ----- stderr -----
    ruff failed
      Cause: The argument `--config=ruff.toml` cannot be used with `--isolated`

      tip: You cannot specify a configuration file and also specify `--isolated`,
           as `--isolated` causes ruff to ignore all configuration files.
           For more information, try `--help`.
    ");
    Ok(())
}

#[test]
fn config_override_via_cli() -> Result<()> {
    let fixture = CliTest::with_file(
        "ruff.toml",
        r#"
line-length = 100

[lint]
select = ["I"]

[lint.isort]
combine-as-imports = true
        "#,
    )?;
    let test_code = r#"
from foo import (
    aaaaaaaaaaaaaaaaaaa,
    bbbbbbbbbbb as bbbbbbbbbbbbbbbb,
    cccccccccccccccc,
    ddddddddddd as ddddddddddddd,
    eeeeeeeeeeeeeee,
    ffffffffffff as ffffffffffffff,
    ggggggggggggg,
    hhhhhhh as hhhhhhhhhhh,
    iiiiiiiiiiiiii,
    jjjjjjjjjjjjj as jjjjjj,
)

x = "longer_than_90_charactersssssssssssssssssssssssssssssssssssssssssssssssssssssssssssssssssss"
"#;
    assert_cmd_snapshot!(fixture
        .check_command()
        .arg("--config")
        .arg("ruff.toml")
        .args(["--config", "line-length=90"])
        .args(["--config", "lint.extend-select=['E501', 'F841']"])
        .args(["--config", "lint.isort.combine-as-imports = false"])
        .arg("-")
        .pass_stdin(test_code), @"
    success: false
    exit_code: 1
    ----- stdout -----
    -:2:1: I001 [*] Import block is un-sorted or un-formatted
    -:15:91: E501 Line too long (97 > 90)
    Found 2 errors.
    [*] 1 fixable with `--fix`.

    ----- stderr -----
    ");
    Ok(())
}

fn unknown_rule_selector_test() -> Result<CliTest> {
    CliTest::with_file("test.py", "import os\n")
}

#[test]
fn unknown_rule_selectors_select_f481() -> Result<()> {
    let fixture = unknown_rule_selector_test()?;
    assert_cmd_snapshot!(fixture.check_command().args(["--select", "F481"]), @"
    success: false
    exit_code: 2
    ----- stdout -----

    ----- stderr -----
    ruff failed
      Cause: Unknown rule selector `F481` in `select` from the CLI
    ");
    Ok(())
}

#[test]
fn unknown_rule_selectors_extend_select_f481() -> Result<()> {
    let fixture = unknown_rule_selector_test()?;
    assert_cmd_snapshot!(fixture.check_command().args(["--extend-select", "F481"]), @"
    success: false
    exit_code: 2
    ----- stdout -----

    ----- stderr -----
    ruff failed
      Cause: Unknown rule selector `F481` in `extend-select` from the CLI
    ");
    Ok(())
}

#[test]
fn unknown_rule_selectors_ignore_f481() -> Result<()> {
    let fixture = unknown_rule_selector_test()?;
    assert_cmd_snapshot!(fixture.check_command().args(["--ignore", "F481"]), @"
    success: false
    exit_code: 2
    ----- stdout -----

    ----- stderr -----
    ruff failed
      Cause: Unknown rule selector `F481` in `ignore` from the CLI
    ");
    Ok(())
}

#[test]
fn unknown_rule_selectors_fixable_f481() -> Result<()> {
    let fixture = unknown_rule_selector_test()?;
    assert_cmd_snapshot!(fixture.check_command().args(["--fixable", "F481"]), @"
    success: false
    exit_code: 2
    ----- stdout -----

    ----- stderr -----
    ruff failed
      Cause: Unknown rule selector `F481` in `fixable` from the CLI
    ");
    Ok(())
}

#[test]
fn unknown_rule_selectors_extend_fixable_f481() -> Result<()> {
    let fixture = unknown_rule_selector_test()?;
    assert_cmd_snapshot!(fixture.check_command().args(["--extend-fixable", "F481"]), @"
    success: false
    exit_code: 2
    ----- stdout -----

    ----- stderr -----
    ruff failed
      Cause: Unknown rule selector `F481` in `extend-fixable` from the CLI
    ");
    Ok(())
}

#[test]
fn unknown_rule_selectors_unfixable_f481() -> Result<()> {
    let fixture = unknown_rule_selector_test()?;
    assert_cmd_snapshot!(fixture.check_command().args(["--unfixable", "F481"]), @"
    success: false
    exit_code: 2
    ----- stdout -----

    ----- stderr -----
    ruff failed
      Cause: Unknown rule selector `F481` in `unfixable` from the CLI
    ");
    Ok(())
}

#[test]
fn unknown_rule_selectors_config_ignore_f481() -> Result<()> {
    let fixture = unknown_rule_selector_test()?;
    assert_cmd_snapshot!(fixture.check_command().args(["--config", "lint.ignore=['F481']"]), @"
    success: false
    exit_code: 2
    ----- stdout -----

    ----- stderr -----
    ruff failed
      Cause: Unknown rule selector `F481` in `ignore` from the CLI
    ");
    Ok(())
}

#[test]
fn unknown_rule_selectors_ruff_toml_extend_safe_fixes_f481() -> Result<()> {
    let fixture = unknown_rule_selector_test()?;
    fixture.write_file("ruff.toml", r#"lint = { extend-safe-fixes = ["F481"] }"#)?;
    assert_cmd_snapshot!(fixture.check_command(), @"
    success: false
    exit_code: 2
    ----- stdout -----

    ----- stderr -----
    ruff failed
      Cause: Unknown rule selector `F481` in `extend-safe-fixes` from `[TMP]/ruff.toml`
    ");
    Ok(())
}

#[test]
fn unknown_rule_selectors_ruff_toml_extend_unsafe_fixes_f481() -> Result<()> {
    let fixture = unknown_rule_selector_test()?;
    fixture.write_file("ruff.toml", r#"lint = { extend-unsafe-fixes = ["F481"] }"#)?;
    assert_cmd_snapshot!(fixture.check_command(), @"
    success: false
    exit_code: 2
    ----- stdout -----

    ----- stderr -----
    ruff failed
      Cause: Unknown rule selector `F481` in `extend-unsafe-fixes` from `[TMP]/ruff.toml`
    ");
    Ok(())
}

#[test]
fn unknown_rule_selectors_per_file_ignores_f481() -> Result<()> {
    let fixture = unknown_rule_selector_test()?;
    assert_cmd_snapshot!(fixture.check_command().args(["--per-file-ignores", "test.py:F481"]), @"
    success: false
    exit_code: 2
    ----- stdout -----

    ----- stderr -----
    ruff failed
      Cause: Unknown rule selector `F481` in `per-file-ignores` from the CLI
    ");
    Ok(())
}

#[test]
fn unknown_rule_selectors_extend_per_file_ignores_f481() -> Result<()> {
    let fixture = unknown_rule_selector_test()?;
    assert_cmd_snapshot!(fixture.check_command().args(["--extend-per-file-ignores", "test.py:F481"]), @"
    success: false
    exit_code: 2
    ----- stdout -----

    ----- stderr -----
    ruff failed
      Cause: Unknown rule selector `F481` in `per-file-ignores` from the CLI
    ");
    Ok(())
}

#[test]
fn unknown_rule_selectors_ruff_toml_per_file_ignores_f481() -> Result<()> {
    let fixture = unknown_rule_selector_test()?;
    fixture.write_file(
        "ruff.toml",
        r#"lint = { per-file-ignores = { "test.py" = ["F481"] } }"#,
    )?;
    assert_cmd_snapshot!(fixture.check_command(), @"
    success: false
    exit_code: 2
    ----- stdout -----

    ----- stderr -----
    ruff failed
      Cause: Unknown rule selector `F481` in `per-file-ignores` from `[TMP]/ruff.toml`
    ");
    Ok(())
}

#[test]
fn unknown_rule_selectors_ruff_toml_extend_per_file_ignores_f481() -> Result<()> {
    let fixture = unknown_rule_selector_test()?;
    fixture.write_file(
        "ruff.toml",
        r#"lint = { extend-per-file-ignores = { "test.py" = ["F481"] } }"#,
    )?;
    assert_cmd_snapshot!(fixture.check_command(), @"
    success: false
    exit_code: 2
    ----- stdout -----

    ----- stderr -----
    ruff failed
      Cause: Unknown rule selector `F481` in `per-file-ignores` from `[TMP]/ruff.toml`
    ");
    Ok(())
}

#[test]
fn unknown_rule_selectors_select_f481_preview() -> Result<()> {
    let fixture = unknown_rule_selector_test()?;
    assert_cmd_snapshot!(fixture.check_command().args(["--preview", "--select", "F481"]), @"
    success: true
    exit_code: 0
    ----- stdout -----
    All checks passed!

    ----- stderr -----
    warning: Unknown rule selector `F481` in `select` from the CLI
    ");
    Ok(())
}

#[test]
fn unknown_rule_selectors_extend_select_f481_preview() -> Result<()> {
    let fixture = unknown_rule_selector_test()?;
    assert_cmd_snapshot!(fixture.check_command().args(["--preview", "--extend-select", "F481"]), @"
    success: false
    exit_code: 1
    ----- stdout -----
    test.py:1:8: unused-import: [*] `os` imported but unused
    Found 1 error.
    [*] 1 fixable with `--fix`.

    ----- stderr -----
    warning: Unknown rule selector `F481` in `extend-select` from the CLI
    ");
    Ok(())
}

#[test]
fn unknown_rule_selectors_ignore_f481_preview() -> Result<()> {
    let fixture = unknown_rule_selector_test()?;
    assert_cmd_snapshot!(fixture.check_command().args(["--preview", "--ignore", "F481"]), @"
    success: false
    exit_code: 1
    ----- stdout -----
    test.py:1:8: unused-import: [*] `os` imported but unused
    Found 1 error.
    [*] 1 fixable with `--fix`.

    ----- stderr -----
    warning: Unknown rule selector `F481` in `ignore` from the CLI
    ");
    Ok(())
}

#[test]
fn unknown_rule_selectors_fixable_f481_preview() -> Result<()> {
    let fixture = unknown_rule_selector_test()?;
    assert_cmd_snapshot!(fixture.check_command().args(["--preview", "--fixable", "F481"]), @"
    success: false
    exit_code: 1
    ----- stdout -----
    test.py:1:8: unused-import: `os` imported but unused
    Found 1 error.

    ----- stderr -----
    warning: Unknown rule selector `F481` in `fixable` from the CLI
    ");
    Ok(())
}

#[test]
fn unknown_rule_selectors_extend_fixable_f481_preview() -> Result<()> {
    let fixture = unknown_rule_selector_test()?;
    assert_cmd_snapshot!(fixture.check_command().args(["--preview", "--extend-fixable", "F481"]), @"
    success: false
    exit_code: 1
    ----- stdout -----
    test.py:1:8: unused-import: [*] `os` imported but unused
    Found 1 error.
    [*] 1 fixable with `--fix`.

    ----- stderr -----
    warning: Unknown rule selector `F481` in `extend-fixable` from the CLI
    ");
    Ok(())
}

#[test]
fn unknown_rule_selectors_unfixable_f481_preview() -> Result<()> {
    let fixture = unknown_rule_selector_test()?;
    assert_cmd_snapshot!(fixture.check_command().args(["--preview", "--unfixable", "F481"]), @"
    success: false
    exit_code: 1
    ----- stdout -----
    test.py:1:8: unused-import: [*] `os` imported but unused
    Found 1 error.
    [*] 1 fixable with `--fix`.

    ----- stderr -----
    warning: Unknown rule selector `F481` in `unfixable` from the CLI
    ");
    Ok(())
}

#[test]
fn unknown_rule_selectors_config_ignore_f481_preview() -> Result<()> {
    let fixture = unknown_rule_selector_test()?;
    assert_cmd_snapshot!(fixture.check_command().args(["--preview", "--config", "lint.ignore=['F481']"]), @"
    success: false
    exit_code: 1
    ----- stdout -----
    test.py:1:8: unused-import: [*] `os` imported but unused
    Found 1 error.
    [*] 1 fixable with `--fix`.

    ----- stderr -----
    warning: Unknown rule selector `F481` in `ignore` from the CLI
    ");
    Ok(())
}

#[test]
fn unknown_rule_selectors_ruff_toml_extend_safe_fixes_f481_preview() -> Result<()> {
    let fixture = unknown_rule_selector_test()?;
    fixture.write_file(
        "ruff.toml",
        r#"lint = { preview = true, extend-safe-fixes = ["F481"] }"#,
    )?;
    assert_cmd_snapshot!(fixture.check_command(), @"
    success: false
    exit_code: 1
    ----- stdout -----
    test.py:1:8: unused-import: [*] `os` imported but unused
    Found 1 error.
    [*] 1 fixable with `--fix`.

    ----- stderr -----
    warning: Unknown rule selector `F481` in `extend-safe-fixes` from `[TMP]/ruff.toml`
    ");
    Ok(())
}

#[test]
fn unknown_rule_selectors_ruff_toml_extend_unsafe_fixes_f481_preview() -> Result<()> {
    let fixture = unknown_rule_selector_test()?;
    fixture.write_file(
        "ruff.toml",
        r#"lint = { preview = true, extend-unsafe-fixes = ["F481"] }"#,
    )?;
    assert_cmd_snapshot!(fixture.check_command(), @"
    success: false
    exit_code: 1
    ----- stdout -----
    test.py:1:8: unused-import: [*] `os` imported but unused
    Found 1 error.
    [*] 1 fixable with `--fix`.

    ----- stderr -----
    warning: Unknown rule selector `F481` in `extend-unsafe-fixes` from `[TMP]/ruff.toml`
    ");
    Ok(())
}

#[test]
fn unknown_rule_selectors_per_file_ignores_f481_preview() -> Result<()> {
    let fixture = unknown_rule_selector_test()?;
    assert_cmd_snapshot!(fixture.check_command().args(["--preview", "--per-file-ignores", "test.py:F481"]), @"
    success: false
    exit_code: 1
    ----- stdout -----
    test.py:1:8: unused-import: [*] `os` imported but unused
    Found 1 error.
    [*] 1 fixable with `--fix`.

    ----- stderr -----
    warning: Unknown rule selector `F481` in `per-file-ignores` from the CLI
    ");
    Ok(())
}

#[test]
fn unknown_rule_selectors_extend_per_file_ignores_f481_preview() -> Result<()> {
    let fixture = unknown_rule_selector_test()?;
    assert_cmd_snapshot!(fixture.check_command().args(["--preview", "--extend-per-file-ignores", "test.py:F481"]), @"
    success: false
    exit_code: 1
    ----- stdout -----
    test.py:1:8: unused-import: [*] `os` imported but unused
    Found 1 error.
    [*] 1 fixable with `--fix`.

    ----- stderr -----
    warning: Unknown rule selector `F481` in `per-file-ignores` from the CLI
    ");
    Ok(())
}

#[test]
fn unknown_rule_selectors_ruff_toml_per_file_ignores_f481_preview() -> Result<()> {
    let fixture = unknown_rule_selector_test()?;
    fixture.write_file(
        "ruff.toml",
        r#"lint = { preview = true, per-file-ignores = { "test.py" = ["F481"] } }"#,
    )?;
    assert_cmd_snapshot!(fixture.check_command(), @"
    success: false
    exit_code: 1
    ----- stdout -----
    test.py:1:8: unused-import: [*] `os` imported but unused
    Found 1 error.
    [*] 1 fixable with `--fix`.

    ----- stderr -----
    warning: Unknown rule selector `F481` in `per-file-ignores` from `[TMP]/ruff.toml`
    ");
    Ok(())
}

#[test]
fn unknown_rule_selectors_ruff_toml_extend_per_file_ignores_f481_preview() -> Result<()> {
    let fixture = unknown_rule_selector_test()?;
    fixture.write_file(
        "ruff.toml",
        r#"lint = { preview = true, extend-per-file-ignores = { "test.py" = ["F481"] } }"#,
    )?;
    assert_cmd_snapshot!(fixture.check_command(), @"
    success: false
    exit_code: 1
    ----- stdout -----
    test.py:1:8: unused-import: [*] `os` imported but unused
    Found 1 error.
    [*] 1 fixable with `--fix`.

    ----- stderr -----
    warning: Unknown rule selector `F481` in `per-file-ignores` from `[TMP]/ruff.toml`
    ");
    Ok(())
}

#[test]
fn rule_name_selector_cli_preview_disabled() -> Result<()> {
    let fixture = unknown_rule_selector_test()?;

    assert_cmd_snapshot!(fixture.check_command().args(["--select", "unused-import"]), @"
    success: false
    exit_code: 2
    ----- stdout -----

    ----- stderr -----
    ruff failed
      Cause: Invalid selector `unused-import` in `select` from the CLI. Selecting rules by name requires preview mode
    ");

    Ok(())
}

#[test]
fn rule_name_selector_cli_preview_enabled() -> Result<()> {
    let fixture = unknown_rule_selector_test()?;

    assert_cmd_snapshot!(fixture.check_command().args(["--select", "unused-import", "--preview"]), @"
    success: false
    exit_code: 1
    ----- stdout -----
    test.py:1:8: unused-import: [*] `os` imported but unused
    Found 1 error.
    [*] 1 fixable with `--fix`.

    ----- stderr -----
    ");

    Ok(())
}

#[test]
fn renamed_rule_selector() -> Result<()> {
    let fixture = CliTest::with_file("test.py", "def f(): pass")?;
    let old_name = "missing-return-type-undocumented-public-function";

    assert_cmd_snapshot!(fixture.check_command().args(["--preview", "--select", old_name]), @"
    success: false
    exit_code: 1
    ----- stdout -----
    test.py:1:5: missing-return-annotation-for-public-function: Missing return type annotation for public function `f`
    Found 1 error.
    1 unsafe fix available with `--fix --unsafe-fixes`.

    ----- stderr -----
    warning: `missing-return-type-undocumented-public-function` has been remapped to `missing-return-annotation-for-public-function`.
    ");
    Ok(())
}

#[test]
fn rule_category_selector_cli_preview_disabled() -> Result<()> {
    let fixture = unknown_rule_selector_test()?;

    assert_cmd_snapshot!(fixture.check_command().args(["--select", "restriction"]), @"
    success: false
    exit_code: 2
    ----- stdout -----

    ----- stderr -----
    ruff failed
      Cause: Invalid selector `restriction` in `select` from the CLI. Selecting rules by category requires preview mode
    ");

    Ok(())
}

#[test]
fn rule_category_selector_cli_preview_enabled() -> Result<()> {
    let fixture = CliTest::with_file("test.py", "assert True")?;

    assert_cmd_snapshot!(fixture.check_command().args(["--select", "restriction", "--preview"]), @"
    success: false
    exit_code: 1
    ----- stdout -----
    test.py:1:1: assert: Use of `assert` detected
    test.py:1:1: missing-copyright-notice: Missing copyright notice at top of file
    test.py:1:1: undocumented-public-module: Missing docstring in public module
    Found 3 errors.

    ----- stderr -----
    ");

    Ok(())
}

#[test]
fn rule_name_selector_config_preview_disabled() -> Result<()> {
    let fixture = unknown_rule_selector_test()?;
    fixture.write_file("ruff.toml", r#"lint = { select = ["unused-import"] }"#)?;

    assert_cmd_snapshot!(fixture.check_command(), @"
    success: false
    exit_code: 2
    ----- stdout -----

    ----- stderr -----
    ruff failed
      Cause: Invalid selector `unused-import` in `select` from `[TMP]/ruff.toml`. Selecting rules by name requires preview mode
    ");

    Ok(())
}

#[test]
fn rule_name_selector_config_preview_enabled() -> Result<()> {
    let fixture = unknown_rule_selector_test()?;
    fixture.write_file(
        "ruff.toml",
        r#"lint = { preview = true, select = ["unused-import"] }"#,
    )?;

    assert_cmd_snapshot!(fixture.check_command(), @"
    success: false
    exit_code: 1
    ----- stdout -----
    test.py:1:8: unused-import: [*] `os` imported but unused
    Found 1 error.
    [*] 1 fixable with `--fix`.

    ----- stderr -----
    ");

    Ok(())
}

#[test]
fn valid_toml_but_nonexistent_option_provided_via_config_argument() {
    assert_cmd_snapshot!(Command::new(get_cargo_bin(BIN_NAME))
        .args(STDIN_BASE_OPTIONS)
        .args([".", "--config", "extend-selection=['F401']"]),  // No such option as extend-selection!
        @"
    success: false
    exit_code: 2
    ----- stdout -----

    ----- stderr -----
    error: invalid value 'extend-selection=['F401']' for '--config <CONFIG_OPTION>'

      tip: A `--config` flag must either be a path to a `.toml` configuration file
           or a TOML `<KEY> = <VALUE>` pair overriding a specific configuration
           option

    Could not parse the supplied argument as a `ruff.toml` configuration option:

    unknown field `extend-selection`

    For more information, try '--help'.
    ");
}

#[test]
fn each_toml_option_requires_a_new_flag_1() {
    assert_cmd_snapshot!(Command::new(get_cargo_bin(BIN_NAME))
        .args(STDIN_BASE_OPTIONS)
        // commas can't be used to delimit different config overrides;
        // you need a new --config flag for each override
        .args([".", "--config", "extend-select=['F841'], line-length=90"]),
        @"
    success: false
    exit_code: 2
    ----- stdout -----

    ----- stderr -----
    error: invalid value 'extend-select=['F841'], line-length=90' for '--config <CONFIG_OPTION>'

      tip: A `--config` flag must either be a path to a `.toml` configuration file
           or a TOML `<KEY> = <VALUE>` pair overriding a specific configuration
           option

    The supplied argument is not valid TOML:

    TOML parse error at line 1, column 23
      |
    1 | extend-select=['F841'], line-length=90
      |                       ^
    unexpected key or value, expected newline, `#`

    For more information, try '--help'.
    ");
}

#[test]
fn each_toml_option_requires_a_new_flag_2() {
    assert_cmd_snapshot!(Command::new(get_cargo_bin(BIN_NAME))
        .args(STDIN_BASE_OPTIONS)
        // spaces *also* can't be used to delimit different config overrides;
        // you need a new --config flag for each override
        .args([".", "--config", "extend-select=['F841'] line-length=90"]),
        @"
    success: false
    exit_code: 2
    ----- stdout -----

    ----- stderr -----
    error: invalid value 'extend-select=['F841'] line-length=90' for '--config <CONFIG_OPTION>'

      tip: A `--config` flag must either be a path to a `.toml` configuration file
           or a TOML `<KEY> = <VALUE>` pair overriding a specific configuration
           option

    The supplied argument is not valid TOML:

    TOML parse error at line 1, column 24
      |
    1 | extend-select=['F841'] line-length=90
      |                        ^
    unexpected key or value, expected newline, `#`

    For more information, try '--help'.
    ");
}

#[test]
fn value_given_to_table_key_is_not_inline_table_1() {
    // https://github.com/astral-sh/ruff/issues/13995
    assert_cmd_snapshot!(Command::new(get_cargo_bin(BIN_NAME))
        .args(STDIN_BASE_OPTIONS)
        .args([".", "--config", r#"lint.flake8-pytest-style="csv""#]),
        @r#"
    success: false
    exit_code: 2
    ----- stdout -----

    ----- stderr -----
    error: invalid value 'lint.flake8-pytest-style="csv"' for '--config <CONFIG_OPTION>'

      tip: A `--config` flag must either be a path to a `.toml` configuration file
           or a TOML `<KEY> = <VALUE>` pair overriding a specific configuration
           option

    `lint.flake8-pytest-style` is a table of configuration options.
    Did you want to override one of the table's subkeys?

    Possible choices:

    - `lint.flake8-pytest-style.fixture-parentheses`
    - `lint.flake8-pytest-style.parametrize-names-type`
    - `lint.flake8-pytest-style.parametrize-values-type`
    - `lint.flake8-pytest-style.parametrize-values-row-type`
    - `lint.flake8-pytest-style.raises-require-match-for`
    - `lint.flake8-pytest-style.raises-extend-require-match-for`
    - `lint.flake8-pytest-style.mark-parentheses`
    - `lint.flake8-pytest-style.warns-require-match-for`
    - `lint.flake8-pytest-style.warns-extend-require-match-for`

    For more information, try '--help'.
    "#);
}

#[test]
fn value_given_to_table_key_is_not_inline_table_2() {
    // https://github.com/astral-sh/ruff/issues/13995
    assert_cmd_snapshot!(Command::new(get_cargo_bin(BIN_NAME))
        .args(STDIN_BASE_OPTIONS)
        .args([".", "--config", r#"lint=123"#]),
        @"
    success: false
    exit_code: 2
    ----- stdout -----

    ----- stderr -----
    error: invalid value 'lint=123' for '--config <CONFIG_OPTION>'

      tip: A `--config` flag must either be a path to a `.toml` configuration file
           or a TOML `<KEY> = <VALUE>` pair overriding a specific configuration
           option

    `lint` is a table of configuration options.
    Did you want to override one of the table's subkeys?

    Possible choices:

    - `lint.allowed-confusables`
    - `lint.dummy-variable-rgx`
    - `lint.extend-ignore`
    - `lint.extend-select`
    - `lint.extend-fixable`
    - `lint.external`
    - `lint.fixable`
    - `lint.ignore`
    - `lint.extend-safe-fixes`
    - `lint.extend-unsafe-fixes`
    - `lint.ignore-init-module-imports`
    - `lint.logger-objects`
    - `lint.select`
    - `lint.explicit-preview-rules`
    - `lint.task-tags`
    - `lint.typing-modules`
    - `lint.unfixable`
    - `lint.per-file-ignores`
    - `lint.extend-per-file-ignores`
    - `lint.exclude`
    - `lint.preview`
    - `lint.typing-extensions`
    - `lint.future-annotations`

    For more information, try '--help'.
    ");
}

#[test]
fn config_doubly_overridden_via_cli() -> Result<()> {
    let fixture = CliTest::with_file(
        "ruff.toml",
        r#"
line-length = 100

[lint]
select=["E501"]
"#,
    )?;
    let test_code = "x = 'longer_than_90_charactersssssssssssssssssssssssssssssssssssssssssssssssssssssssssssssssssss'";
    assert_cmd_snapshot!(fixture
        .check_command()
        // The --line-length flag takes priority over both the config file
        // and the `--config="line-length=110"` flag,
        // despite them both being specified after this flag on the command line:
        .args(["--line-length", "90"])
        .arg("--config")
        .arg("ruff.toml")
        .args(["--config", "line-length=110"])
        .arg("-")
        .pass_stdin(test_code), @"
    success: false
    exit_code: 1
    ----- stdout -----
    -:1:91: E501 Line too long (97 > 90)
    Found 1 error.

    ----- stderr -----
    ");
    Ok(())
}

#[test]
fn complex_config_setting_overridden_via_cli() -> Result<()> {
    let fixture = CliTest::with_file("ruff.toml", "lint.select = ['N801']")?;
    let test_code = "class violates_n801: pass";
    assert_cmd_snapshot!(fixture
        .check_command()
        .arg("--config")
        .arg("ruff.toml")
        .args(["--config", "lint.per-file-ignores = {'generated.py' = ['N801']}"])
        .args(["--stdin-filename", "generated.py"])
        .arg("-")
        .pass_stdin(test_code), @"
    success: true
    exit_code: 0
    ----- stdout -----
    All checks passed!

    ----- stderr -----
    ");
    Ok(())
}

#[test]
fn deprecated_config_option_overridden_via_cli() -> Result<()> {
    let test = CliTest::new()?;

    assert_cmd_snapshot!(test.check_command()
        .args(["--config", "select=['N801']", "-"])
        .pass_stdin("class lowercase: ..."),
        @"
    success: false
    exit_code: 1
    ----- stdout -----
    -:1:7: N801 Class name `lowercase` should use CapWords convention
    Found 1 error.

    ----- stderr -----
    warning: The top-level linter settings are deprecated in favour of their counterparts in the `lint` section. Please update the following options in your `--config` CLI arguments:
      - 'select' -> 'lint.select'
    ");

    Ok(())
}

#[test]
fn extension() -> Result<()> {
    let fixture = CliTest::new()?;
    fixture.write_file(
        "ruff.toml",
        r#"
include = ["*.ipy"]
"#,
    )?;

    fixture.write_file(
        "main.ipy",
        r#"
{
 "cells": [
  {
   "cell_type": "code",
   "execution_count": null,
   "id": "ad6f36d9-4b7d-4562-8d00-f15a0f1fbb6d",
   "metadata": {},
   "outputs": [],
   "source": [
    "import os"
   ]
  }
 ],
 "metadata": {
  "kernelspec": {
   "display_name": "Python 3 (ipykernel)",
   "language": "python",
   "name": "python3"
  },
  "language_info": {
   "codemirror_mode": {
    "name": "ipython",
    "version": 3
   },
   "file_extension": ".py",
   "mimetype": "text/x-python",
   "name": "python",
   "nbconvert_exporter": "python",
   "pygments_lexer": "ipython3",
   "version": "3.12.0"
  }
 },
 "nbformat": 4,
 "nbformat_minor": 5
}
"#,
    )?;

    assert_cmd_snapshot!(fixture
        .check_command()
        .args(["--config", "ruff.toml"])
        .args(["--extension", "ipy:ipynb"])
        .arg("."), @"
    success: false
    exit_code: 1
    ----- stdout -----
    main.ipy:cell 1:1:8: F401 [*] `os` imported but unused
    Found 1 error.
    [*] 1 fixable with `--fix`.

    ----- stderr -----
    ");

    Ok(())
}

#[test]
fn required_version_fails_to_parse() -> Result<()> {
    let fixture = CliTest::with_file(
        "ruff.toml",
        r#"
required-version = "pikachu"
"#,
    )?;
    assert_cmd_snapshot!(fixture
        .check_command(), @r#"
    success: false
    exit_code: 2
    ----- stdout -----

    ----- stderr -----
    ruff failed
      Cause: Failed to load configuration `[TMP]/ruff.toml`
      Cause: Failed to parse [TMP]/ruff.toml
      Cause: TOML parse error at line 2, column 20
      |
    2 | required-version = "pikachu"
      |                    ^^^^^^^^^
    Failed to parse version: Unexpected end of version specifier, expected operator:
    pikachu
    ^^^^^^^
    "#);
    Ok(())
}

#[test]
fn required_version_exact_mismatch() -> Result<()> {
    let version = env!("CARGO_PKG_VERSION");

    let fixture = CliTest::with_file(
        "ruff.toml",
        r#"
required-version = "0.1.0"
"#,
    )?;

    let mut settings = insta::Settings::clone_current();
    settings.add_filter(version, "[VERSION]");
    settings.bind(|| {
        assert_cmd_snapshot!(fixture
        .check_command()
        .arg("--config")
        .arg("ruff.toml")
        .arg("-")
        .pass_stdin(r#"
import os
"#), @"
        success: false
        exit_code: 2
        ----- stdout -----

        ----- stderr -----
        ruff failed
          Cause: Failed to load configuration `[TMP]/ruff.toml`
          Cause: Required version `==0.1.0` does not match the running version `[VERSION]`
        ");
    });

    Ok(())
}

#[test]
fn required_version_exact_match() -> Result<()> {
    let version = env!("CARGO_PKG_VERSION");

    let fixture = CliTest::with_file(
        "ruff.toml",
        &format!(
            r#"
required-version = "{version}"
"#
        ),
    )?;

    insta::with_settings!({
        filters => vec![(version, "[VERSION]")]
    }, {
    assert_cmd_snapshot!(fixture
        .check_command()
        .arg("--config")
        .arg("ruff.toml")
        .arg("-")
        .pass_stdin(r#"
import os
"#), @"
    success: false
    exit_code: 1
    ----- stdout -----
    -:2:8: F401 [*] `os` imported but unused
    Found 1 error.
    [*] 1 fixable with `--fix`.

    ----- stderr -----
    ");
    });

    Ok(())
}

#[test]
fn required_version_bound_mismatch() -> Result<()> {
    let version = env!("CARGO_PKG_VERSION");

    let fixture = CliTest::with_file(
        "ruff.toml",
        &format!(
            r#"
required-version = ">{version}"
"#
        ),
    )?;

    let mut settings = insta::Settings::clone_current();
    settings.add_filter(version, "[VERSION]");
    settings.bind(|| {
        assert_cmd_snapshot!(fixture
        .check_command()
        .arg("--config")
        .arg("ruff.toml")
        .arg("-")
        .pass_stdin(r#"
import os
"#), @"
        success: false
        exit_code: 2
        ----- stdout -----

        ----- stderr -----
        ruff failed
          Cause: Failed to load configuration `[TMP]/ruff.toml`
          Cause: Required version `>[VERSION]` does not match the running version `[VERSION]`
        ");
    });

    Ok(())
}

#[test]
fn required_version_precedes_rule_validation() -> Result<()> {
    let version = env!("CARGO_PKG_VERSION");

    let fixture = CliTest::with_file(
        "ruff.toml",
        &format!(
            r#"
required-version = ">{version}"

[lint]
select = ["RUF999"]
"#
        ),
    )?;

    let mut settings = insta::Settings::clone_current();
    settings.add_filter(version, "[VERSION]");
    settings.bind(|| {
        assert_cmd_snapshot!(fixture
        .check_command()
        .arg("--config")
        .arg("ruff.toml")
        .arg("-")
        .pass_stdin(r#"
import os
"#), @"
        success: false
        exit_code: 2
        ----- stdout -----

        ----- stderr -----
        ruff failed
          Cause: Failed to load configuration `[TMP]/ruff.toml`
          Cause: Required version `>[VERSION]` does not match the running version `[VERSION]`
        ");
    });

    Ok(())
}

#[test]
fn required_version_bound_match() -> Result<()> {
    let fixture = CliTest::with_file(
        "ruff.toml",
        r#"
required-version = ">=0.1.0"
"#,
    )?;

    assert_cmd_snapshot!(fixture
        .check_command()
        .arg("--config")
        .arg("ruff.toml")
        .arg("-")
        .pass_stdin(r#"
import os
"#), @"
    success: false
    exit_code: 1
    ----- stdout -----
    -:2:8: F401 [*] `os` imported but unused
    Found 1 error.
    [*] 1 fixable with `--fix`.

    ----- stderr -----
    ");

    Ok(())
}

/// Expand environment variables in `--config` paths provided via the CLI.
#[test]
fn config_expand() -> Result<()> {
    let fixture = CliTest::with_file(
        "ruff.toml",
        r#"
[lint]
select = ["F"]
ignore = ["F841"]
"#,
    )?;

    assert_cmd_snapshot!(fixture
        .check_command()
        .arg("--config")
        .arg("${NAME}.toml")
        .env("NAME", "ruff")
        .arg("-")
        .pass_stdin(r#"
import os

def func():
    x = 1
"#), @"
    success: false
    exit_code: 1
    ----- stdout -----
    -:2:8: F401 [*] `os` imported but unused
    Found 1 error.
    [*] 1 fixable with `--fix`.

    ----- stderr -----
    ");

    Ok(())
}

/// Per-file selects via ! negation in per-file-ignores
#[test]
fn negated_per_file_ignores() -> Result<()> {
    let fixture = CliTest::new()?;
    fixture.write_file(
        "ruff.toml",
        r#"
[lint.per-file-ignores]
"!selected.py" = ["RUF"]
"#,
    )?;
    fixture.write_file("selected.py", "")?;
    fixture.write_file("ignored.py", "")?;

    assert_cmd_snapshot!(fixture
        .check_command()
        .arg("--config")
        .arg("ruff.toml")
        .arg("--select")
        .arg("RUF901")
        , @"
    success: false
    exit_code: 1
    ----- stdout -----
    selected.py:1:1: RUF901 [*] Hey this is a stable test rule with a safe fix.
    Found 1 error.
    [*] 1 fixable with `--fix`.

    ----- stderr -----
    ");
    Ok(())
}

#[test]
fn negated_per_file_ignores_absolute() -> Result<()> {
    let fixture = CliTest::new()?;
    fixture.write_file(
        "ruff.toml",
        r#"
[lint.per-file-ignores]
"!src/**.py" = ["RUF"]
"#,
    )?;
    fixture.write_file("src/selected.py", "")?;
    fixture.write_file("ignored.py", "")?;

    assert_cmd_snapshot!(fixture
        .check_command()
        .arg("--config")
        .arg("ruff.toml")
        .arg("--select")
        .arg("RUF901")
        , @"
    success: false
    exit_code: 1
    ----- stdout -----
    src/selected.py:1:1: RUF901 [*] Hey this is a stable test rule with a safe fix.
    Found 1 error.
    [*] 1 fixable with `--fix`.

    ----- stderr -----
    ");
    Ok(())
}

/// patterns are additive, can't use negative patterns to "un-ignore"
#[test]
fn negated_per_file_ignores_overlap() -> Result<()> {
    let fixture = CliTest::new()?;
    fixture.write_file(
        "ruff.toml",
        r#"
[lint.per-file-ignores]
"*.py" = ["RUF"]
"!foo.py" = ["RUF"]
"#,
    )?;
    fixture.write_file("foo.py", "")?;
    fixture.write_file("bar.py", "")?;

    assert_cmd_snapshot!(fixture
        .check_command()
        .arg("--config")
        .arg("ruff.toml")
        .arg("--select")
        .arg("RUF901")
        , @"
    success: true
    exit_code: 0
    ----- stdout -----
    All checks passed!

    ----- stderr -----
    ");
    Ok(())
}

#[test]
fn unused_interaction() -> Result<()> {
    let fixture = CliTest::with_file(
        "ruff.toml",
        r#"
[lint]
select = ["F"]
"#,
    )?;

    assert_cmd_snapshot!(fixture
        .check_command()
        .arg("--config")
        .arg("ruff.toml")
        .args(["--stdin-filename", "test.py"])
        .arg("--fix")
        .arg("-")
        .pass_stdin(r#"
import os  # F401

def function():
    import os  # F811
    print(os.name)
"#), @"
    success: true
    exit_code: 0
    ----- stdout -----

    import os  # F401

    def function():
        print(os.name)

    ----- stderr -----
    Found 1 error (1 fixed, 0 remaining).
    ");

    Ok(())
}

#[test]
fn ignore_noqa() -> Result<()> {
    let fixture = CliTest::new()?;
    fixture.write_file(
        "ruff.toml",
        r#"
[lint]
select = ["F401"]
"#,
    )?;

    fixture.write_file(
        "noqa.py",
        r#"
import os  # noqa: F401

# ruff: disable[F401]
import sys
"#,
    )?;

    // without --ignore-noqa
    assert_cmd_snapshot!(fixture
        .check_command()
        .args(["--config", "ruff.toml"])
        .arg("noqa.py"),
        @"
    success: true
    exit_code: 0
    ----- stdout -----
    All checks passed!

    ----- stderr -----
    ");

    // with --ignore-noqa
    assert_cmd_snapshot!(fixture
        .check_command()
        .args(["--config", "ruff.toml"])
        .arg("noqa.py")
        .args(["--ignore-noqa"]),
        @"
    success: false
    exit_code: 1
    ----- stdout -----
    noqa.py:2:8: F401 [*] `os` imported but unused
    noqa.py:5:8: F401 [*] `sys` imported but unused
    Found 2 errors.
    [*] 2 fixable with `--fix`.

    ----- stderr -----
    ");

    Ok(())
}

#[test]
fn add_noqa() -> Result<()> {
    let fixture = CliTest::new()?;
    fixture.write_file(
        "ruff.toml",
        r#"
[lint]
select = ["RUF015"]
"#,
    )?;

    fixture.write_file(
        "noqa.py",
        r#"
def first_square():
    return [x * x for x in range(20)][0]
"#,
    )?;

    assert_cmd_snapshot!(fixture
        .check_command()
        .args(["--config", "ruff.toml"])
        .arg("noqa.py")
        .args(["--add-noqa"])
        .arg("-")
        .pass_stdin(r#"

"#), @"
    success: true
    exit_code: 0
    ----- stdout -----

    ----- stderr -----
    Added 1 noqa directive.
    ");

    let test_code =
        fs::read_to_string(fixture.root().join("noqa.py")).expect("should read test file");

    insta::assert_snapshot!(test_code, @"

    def first_square():
        return [x * x for x in range(20)][0]  # noqa: RUF015
    ");

    Ok(())
}

#[test]
fn add_noqa_multiple_codes() -> Result<()> {
    let fixture = CliTest::new()?;
    fixture.write_file(
        "ruff.toml",
        r#"
[lint]
select = ["ANN001", "ANN201", "ARG001", "D103"]
"#,
    )?;

    fixture.write_file(
        "noqa.py",
        r#"
def unused(x):
    pass
"#,
    )?;

    assert_cmd_snapshot!(fixture
        .check_command()
        .args(["--config", "ruff.toml"])
        .arg("noqa.py")
        .arg("--preview")
        .args(["--add-noqa"])
        .arg("-")
        .pass_stdin(r#"

"#), @"
    success: true
    exit_code: 0
    ----- stdout -----

    ----- stderr -----
    Added 1 noqa directive.
    ");

    let test_code =
        fs::read_to_string(fixture.root().join("noqa.py")).expect("should read test file");

    insta::assert_snapshot!(test_code, @"

    def unused(x):  # noqa: ANN001, ANN201, D103
        pass
    ");

    Ok(())
}

#[test]
fn add_noqa_multiline_diagnostic() -> Result<()> {
    let fixture = CliTest::new()?;
    fixture.write_file(
        "ruff.toml",
        r#"
[lint]
select = ["I"]
"#,
    )?;

    fixture.write_file(
        "noqa.py",
        r#"
import z
import c
import a
"#,
    )?;

    assert_cmd_snapshot!(fixture
        .check_command()
        .args(["--config", "ruff.toml"])
        .arg("noqa.py")
        .args(["--add-noqa"])
        .arg("-")
        .pass_stdin(r#"

"#), @"
    success: true
    exit_code: 0
    ----- stdout -----

    ----- stderr -----
    Added 1 noqa directive.
    ");

    let test_code =
        fs::read_to_string(fixture.root().join("noqa.py")).expect("should read test file");

    insta::assert_snapshot!(test_code, @"

    import z  # noqa: I001
    import c
    import a
    ");

    Ok(())
}

#[test]
fn add_noqa_existing_noqa() -> Result<()> {
    let fixture = CliTest::new()?;
    fixture.write_file(
        "ruff.toml",
        r#"
[lint]
select = ["ANN001", "ANN201", "ARG001", "D103"]
"#,
    )?;

    fixture.write_file(
        "noqa.py",
        r#"
def unused(x):  # noqa: ANN001, ARG001, D103
    pass
"#,
    )?;

    assert_cmd_snapshot!(fixture
        .check_command()
        .args(["--config", "ruff.toml"])
        .arg("noqa.py")
        .arg("--preview")
        .args(["--add-noqa"])
        .arg("-")
        .pass_stdin(r#"

"#), @"
    success: true
    exit_code: 0
    ----- stdout -----

    ----- stderr -----
    Added 1 noqa directive.
    ");

    let test_code =
        fs::read_to_string(fixture.root().join("noqa.py")).expect("should read test file");

    insta::assert_snapshot!(test_code, @"

    def unused(x):  # noqa: ANN001, ANN201, ARG001, D103
        pass
    ");

    Ok(())
}

#[test]
fn add_noqa_existing_file_level_noqa() -> Result<()> {
    let fixture = CliTest::new()?;
    fixture.write_file(
        "ruff.toml",
        r#"
[lint]
select = ["F401"]
"#,
    )?;

    fixture.write_file(
        "noqa.py",
        r#"
# ruff: noqa F401
import os
"#,
    )?;

    assert_cmd_snapshot!(fixture
        .check_command()
        .args(["--config", "ruff.toml"])
        .arg("noqa.py")
        .arg("--preview")
        .args(["--add-noqa"])
        .arg("-")
        .pass_stdin(r#"

"#), @"
    success: true
    exit_code: 0
    ----- stdout -----

    ----- stderr -----
    ");

    let test_code =
        fs::read_to_string(fixture.root().join("noqa.py")).expect("should read test file");

    insta::assert_snapshot!(test_code, @"

    # ruff: noqa F401
    import os
    ");

    Ok(())
}

#[test]
fn add_noqa_existing_range_suppression() -> Result<()> {
    let fixture = CliTest::new()?;
    fixture.write_file(
        "ruff.toml",
        r#"
[lint]
select = ["F401"]
"#,
    )?;

    fixture.write_file(
        "noqa.py",
        r#"
# ruff: disable[F401]
import os
"#,
    )?;

    assert_cmd_snapshot!(fixture
        .check_command()
        .args(["--config", "ruff.toml"])
        .arg("noqa.py")
        .arg("--preview")
        .args(["--add-noqa"])
        .arg("-")
        .pass_stdin(r#"

"#), @"
    success: true
    exit_code: 0
    ----- stdout -----

    ----- stderr -----
    ");

    let test_code =
        fs::read_to_string(fixture.root().join("noqa.py")).expect("should read test file");

    insta::assert_snapshot!(test_code, @"

    # ruff: disable[F401]
    import os
    ");

    Ok(())
}

#[test]
fn add_noqa_multiline_comment() -> Result<()> {
    let fixture = CliTest::new()?;
    fixture.write_file(
        "ruff.toml",
        r#"
[lint]
select = ["UP031"]
"#,
    )?;

    fixture.write_file(
        "noqa.py",
        r#"
print(
    """First line
    second line
    third line
      %s"""
    % name
)
"#,
    )?;

    assert_cmd_snapshot!(fixture
        .check_command()
        .args(["--config", "ruff.toml"])
        .arg("noqa.py")
        .arg("--preview")
        .args(["--add-noqa"])
        .arg("-")
        .pass_stdin(r#"

"#), @"
    success: true
    exit_code: 0
    ----- stdout -----

    ----- stderr -----
    Added 1 noqa directive.
    ");

    let test_code =
        fs::read_to_string(fixture.root().join("noqa.py")).expect("should read test file");

    insta::assert_snapshot!(test_code, @r#"

    print(
        """First line
        second line
        third line
          %s"""  # noqa: UP031
        % name
    )
    "#);

    Ok(())
}

#[test]
fn add_noqa_top_of_file() -> Result<()> {
    let fixture = CliTest::new()?;
    fixture.write_file(
        "ruff.toml",
        r#"
[lint]
select = ["D100"]
"#,
    )?;

    fixture.write_file(
        "noqa.py", r"
",
    )?;

    assert_cmd_snapshot!(fixture
        .check_command()
        .args(["--config", "ruff.toml"])
        .arg("noqa.py")
        .arg("--preview")
        .args(["--add-noqa"])
        , @"
    success: true
    exit_code: 0
    ----- stdout -----

    ----- stderr -----
    Added 1 noqa directive.
    ");

    let test_code =
        fs::read_to_string(fixture.root().join("noqa.py")).expect("should read test file");

    insta::assert_snapshot!(test_code, @"# noqa: D100");

    Ok(())
}

#[test]
fn add_noqa_top_of_file_with_shebang() -> Result<()> {
    let fixture = CliTest::new()?;
    fixture.write_file(
        "ruff.toml",
        r#"
[lint]
select = ["D100"]
"#,
    )?;

    fixture.write_file(
        "noqa.py",
        r"#!/usr/bin/env fake command
",
    )?;

    assert_cmd_snapshot!(fixture
        .check_command()
        .args(["--config", "ruff.toml"])
        .arg("noqa.py")
        .arg("--preview")
        .args(["--add-noqa"])
        , @"
    success: true
    exit_code: 0
    ----- stdout -----

    ----- stderr -----
    Added 1 noqa directive.
    ");

    let test_code =
        fs::read_to_string(fixture.root().join("noqa.py")).expect("should read test file");

    insta::assert_snapshot!(test_code, @"
    #!/usr/bin/env fake command
    # noqa: D100
    ");

    Ok(())
}

#[test]
fn add_noqa_skips_script_opening_marker() -> Result<()> {
    let source = dedent(
        r"
            #!/usr/bin/env python3
            # /// script
            # dependencies = []
            # ///
            print(42)
        ",
    );
    let source = source.trim_start();
    let test = CliTest::with_file("script.py", source)?;

    assert_cmd_snapshot!(test.check_command().args(["--select=D100", "--add-noqa", "script.py"]), @"
    success: true
    exit_code: 0
    ----- stdout -----

    ----- stderr -----
    ");
    assert_eq!(test.read_file("script.py")?, source);
    Ok(())
}

#[test]
fn add_noqa_in_multiline_script_metadata() -> Result<()> {
    let test = CliTest::with_file(
        "script.py",
        r#"
            # /// script
            # requires-python = """>=3.11, \
            # <4"""
            # ///
            print(42)
        "#,
    )?;

    assert_cmd_snapshot!(test.check_command().args([
        "--select=E501",
        "--line-length=30",
        "--add-noqa",
        "script.py",
    ]), @"
    success: true
    exit_code: 0
    ----- stdout -----

    ----- stderr -----
    Added 1 noqa directive.
    ");
    // FIXME: Appending a suppression after the continuation backslash invalidates the TOML.
    assert_cmd_snapshot!(test.check_command().args(["--preview", "script.py"]), @"
    success: false
    exit_code: 1
    ----- stdout -----
    script.py:3:35: invalid-script-metadata: invalid multi-line basic string, expected newline
    Found 1 error.

    ----- stderr -----
    ");
    Ok(())
}

#[test]
fn add_ignore_reuses_directive_in_multiline_script_metadata() -> Result<()> {
    let test = CliTest::with_file(
        "script.py",
        r#"
            # /// script
            # tool.example.text = """
            # ruff: ignore[F541]
            # """
            # ///
            print(f"hello")
        "#,
    )?;

    assert_cmd_snapshot!(test.check_command().args(["--select=T201,F541", "--add-ignore", "script.py"]), @"
    success: true
    exit_code: 0
    ----- stdout -----

    ----- stderr -----
    Added 1 ignore comment.
    ");
    // FIXME: The apparent ignore suppresses F541 on the statement. Extending it to
    // suppress T201 changes the TOML string.
    insta::assert_snapshot!(test.read_file("script.py")?, @r#"

    # /// script
    # tool.example.text = """
    # ruff: ignore[F541, T201]
    # """
    # ///
    print(f"hello")
    "#);
    Ok(())
}

#[test]
fn add_ignore_to_script_metadata() -> Result<()> {
    let test = CliTest::with_file(
        "script.py",
        r#"
            # /// script
            # dependencies = ["numpy", "scipy", "matplotlib"]
            # ///
            print(42)
        "#,
    )?;
    let args = ["--select=E501", "--line-length=40", "script.py"];

    assert_cmd_snapshot!(test.check_command().args(args).arg("--add-ignore"), @"
    success: true
    exit_code: 0
    ----- stdout -----

    ----- stderr -----
    Added 1 ignore comment.
    ");
    assert_cmd_snapshot!(test.check_command().args(args), @"
    success: true
    exit_code: 0
    ----- stdout -----
    All checks passed!

    ----- stderr -----
    ");
    Ok(())
}

#[test]
fn add_ignore_skips_script_closing_marker() -> Result<()> {
    let test = CliTest::with_file(
        "script.py",
        r"
            # /// script
            # ///",
    )?;
    let source = test.read_file("script.py")?;

    assert_cmd_snapshot!(test.check_command().args([
        "--preview",
        "--select=W292",
        "--add-ignore",
        "script.py",
    ]), @"
    success: true
    exit_code: 0
    ----- stdout -----

    ----- stderr -----
    ");
    assert_eq!(test.read_file("script.py")?, source);
    Ok(())
}

#[test]
fn add_noqa_exclude() -> Result<()> {
    let fixture = CliTest::new()?;
    fixture.write_file(
        "ruff.toml",
        r#"
[lint]
exclude = ["excluded.py"]
select = ["RUF015"]
"#,
    )?;

    fixture.write_file(
        "noqa.py",
        r#"
def first_square():
    return [x * x for x in range(20)][0]
"#,
    )?;

    fixture.write_file(
        "excluded.py",
        r#"
def first_square():
    return [x * x for x in range(20)][0]
"#,
    )?;

    assert_cmd_snapshot!(fixture
        .check_command()
        .args(["--add-noqa"]), @"
    success: true
    exit_code: 0
    ----- stdout -----

    ----- stderr -----
    Added 1 noqa directive.
    ");

    Ok(())
}

/// Regression test for <https://github.com/astral-sh/ruff/issues/2253>
#[test]
fn add_noqa_parent() -> Result<()> {
    let fixture = CliTest::new()?;
    fixture.write_file(
        "noqa.py",
        r#"
from foo import (  # noqa: F401
		bar
)
		"#,
    )?;

    assert_cmd_snapshot!(fixture
        .check_command()
        .arg("--add-noqa")
        .arg("--select=F401")
        .arg("noqa.py"), @"
    success: true
    exit_code: 0
    ----- stdout -----

    ----- stderr -----
    ");

    Ok(())
}

#[test]
fn add_noqa_with_reason() -> Result<()> {
    let fixture = CliTest::new()?;
    fixture.write_file(
        "test.py",
        r#"import os

def foo():
    x = 1
"#,
    )?;

    assert_cmd_snapshot!(fixture
        .check_command()
        .arg("--add-noqa=TODO: fix")
        .arg("--select=F401,F841")
        .arg("test.py"), @"
    success: true
    exit_code: 0
    ----- stdout -----

    ----- stderr -----
    Added 2 noqa directives.
    ");

    let content = fs::read_to_string(fixture.root().join("test.py"))?;
    insta::assert_snapshot!(content, @"
    import os  # noqa: F401 TODO: fix

    def foo():
        x = 1  # noqa: F841 TODO: fix
    ");

    Ok(())
}

#[test]
fn add_noqa_with_newline_in_reason() -> Result<()> {
    let fixture = CliTest::new()?;
    fixture.write_file("test.py", "import os\n")?;

    assert_cmd_snapshot!(fixture
        .check_command()
        .arg("--add-noqa=line1\nline2")
        .arg("--select=F401")
        .arg("test.py"), @"
    success: false
    exit_code: 2
    ----- stdout -----

    ----- stderr -----
    ruff failed
      Cause: --add-noqa <reason> cannot contain newline characters
    ");

    Ok(())
}

#[test]
fn add_noqa_uses_inline_script_rules() -> Result<()> {
    let test = CliTest::with_file(
        "script.py",
        r#"
            # /// script
            # tool.ruff.lint.select = ['T201']
            # ///
            print(42)
        "#,
    )?;

    assert_cmd_snapshot!(test.check_command().args(["--preview", "--add-noqa", "script.py"]), @"
    success: true
    exit_code: 0
    ----- stdout -----

    ----- stderr -----
    Added 1 noqa directive.
    ");

    insta::assert_snapshot!(test.read_file("script.py")?, @"

    # /// script
    # tool.ruff.lint.select = ['T201']
    # ///
    print(42)  # noqa: T201
    ");

    Ok(())
}

#[test]
fn add_noqa_invalid_script_metadata() -> Result<()> {
    let test = CliTest::with_file(
        "script.py",
        r#"
            # /// script
            # requires-python = 42
            # ///
        "#,
    )?;

    assert_cmd_snapshot!(test.check_command().args(["--preview", "--add-noqa", "script.py"]), @"
    success: false
    exit_code: 2
    ----- stdout -----

    ----- stderr -----
    ruff failed
      Cause: invalid-script-metadata: invalid type: integer `42`, expected a string
     --> script.py:3:21
      |
    2 | # /// script
    3 | # requires-python = 42
      |                     ^^
    4 | # ///
      |
    ");

    Ok(())
}

#[test]
fn add_ignore_invalid_script_metadata() -> Result<()> {
    let test = CliTest::with_file(
        "script.py",
        r#"
            # /// script
            # requires-python = 42
            # ///
        "#,
    )?;

    assert_cmd_snapshot!(test.check_command().args(["--preview", "--add-ignore", "script.py"]), @"
    success: false
    exit_code: 2
    ----- stdout -----

    ----- stderr -----
    ruff failed
      Cause: invalid-script-metadata: invalid type: integer `42`, expected a string
     --> script.py:3:21
      |
    2 | # /// script
    3 | # requires-python = 42
      |                     ^^
    4 | # ///
      |
    ");

    Ok(())
}

#[test]
fn add_ignore() -> Result<()> {
    let fixture = CliTest::new()?;
    fixture.write_file(
        "noqa.py",
        r#"
        def first_square():
            return [x * x for x in range(20)][0]
        "#,
    )?;

    assert_cmd_snapshot!(
        fixture
            .check_command()
            .arg("--select=RUF015")
            .arg("--add-ignore"),
        @"
        success: true
        exit_code: 0
        ----- stdout -----

        ----- stderr -----
        Added 1 ignore comment.
        ",
    );

    let test_code = fixture.read_file("noqa.py")?;

    insta::assert_snapshot!(
        test_code,
        @"

    def first_square():
        return [x * x for x in range(20)][0]  # ruff: ignore[RUF015]
    ",
    );

    Ok(())
}

#[test]
fn add_noqa_existing_ignore() -> Result<()> {
    let fixture = CliTest::new()?;
    fixture.write_file(
        "noqa.py",
        r#"
        def unused(x):  # ruff:ignore[ANN001, ARG001, D103]
            pass
        "#,
    )?;

    assert_cmd_snapshot!(
        fixture
            .check_command()
            .arg("--select=ANN001,ANN201,ARG001,D103")
            .arg("--add-noqa"),
        @"
        success: true
        exit_code: 0
        ----- stdout -----

        ----- stderr -----
        Added 1 noqa directive.
        ",
    );

    let test_code = fixture.read_file("noqa.py")?;

    insta::assert_snapshot!(
        test_code,
        @"

        def unused(x):  # ruff:ignore[ANN001, ARG001, D103]  # noqa: ANN201
            pass
        ",
    );

    Ok(())
}

/// Infer `3.11` from `requires-python` in `pyproject.toml`.
#[test]
fn requires_python() -> Result<()> {
    let fixture = CliTest::with_file(
        "pyproject.toml",
        r#"[project]
requires-python = ">= 3.11"

[tool.ruff.lint]
select = ["UP006"]
"#,
    )?;

    assert_cmd_snapshot!(fixture
        .check_command()
        .arg("--config")
        .arg("pyproject.toml")
        .args(["--stdin-filename", "test.py"])
        .arg("-")
        .pass_stdin(r#"from typing import List; foo: List[int]"#), @"
    success: false
    exit_code: 1
    ----- stdout -----
    test.py:1:31: UP006 [*] Use `list` instead of `List` for type annotation
    Found 1 error.
    [*] 1 fixable with `--fix`.

    ----- stderr -----
    ");

    let fixture2 = CliTest::with_file(
        "pyproject.toml",
        r#"[project]
requires-python = ">= 3.8"

[tool.ruff.lint]
select = ["UP006"]
"#,
    )?;

    assert_cmd_snapshot!(fixture2
        .check_command()
        .arg("--config")
        .arg("pyproject.toml")
        .args(["--stdin-filename", "test.py"])
        .arg("-")
        .pass_stdin(r#"from typing import List; foo: List[int]"#), @"
    success: true
    exit_code: 0
    ----- stdout -----
    All checks passed!

    ----- stderr -----
    ");

    Ok(())
}

/// Infer `3.11` from `requires-python` in `pyproject.toml`.
#[test]
fn requires_python_patch() -> Result<()> {
    let fixture = CliTest::with_file(
        "pyproject.toml",
        r#"[project]
requires-python = ">= 3.11.4"

[tool.ruff.lint]
select = ["UP006"]
"#,
    )?;

    assert_cmd_snapshot!(fixture
        .check_command()
        .arg("--config")
        .arg("pyproject.toml")
        .args(["--stdin-filename", "test.py"])
        .arg("-")
        .pass_stdin(r#"from typing import List; foo: List[int]"#), @"
    success: false
    exit_code: 1
    ----- stdout -----
    test.py:1:31: UP006 [*] Use `list` instead of `List` for type annotation
    Found 1 error.
    [*] 1 fixable with `--fix`.

    ----- stderr -----
    ");

    Ok(())
}

/// Infer `3.11` from `requires-python` in `pyproject.toml`.
#[test]
fn requires_python_equals() -> Result<()> {
    let fixture = CliTest::with_file(
        "pyproject.toml",
        r#"[project]
requires-python = "== 3.11"

[tool.ruff.lint]
select = ["UP006"]
"#,
    )?;

    assert_cmd_snapshot!(fixture
        .check_command()
        .arg("--config")
        .arg("pyproject.toml")
        .args(["--stdin-filename", "test.py"])
        .arg("-")
        .pass_stdin(r#"from typing import List; foo: List[int]"#), @"
    success: false
    exit_code: 1
    ----- stdout -----
    test.py:1:31: UP006 [*] Use `list` instead of `List` for type annotation
    Found 1 error.
    [*] 1 fixable with `--fix`.

    ----- stderr -----
    ");

    Ok(())
}

/// Infer `3.11` from `requires-python` in `pyproject.toml`.
#[test]
fn requires_python_equals_patch() -> Result<()> {
    let fixture = CliTest::with_file(
        "pyproject.toml",
        r#"[project]
requires-python = "== 3.11.4"

[tool.ruff.lint]
select = ["UP006"]
"#,
    )?;

    assert_cmd_snapshot!(fixture
        .check_command()
        .arg("--config")
        .arg("pyproject.toml")
        .args(["--stdin-filename", "test.py"])
        .arg("-")
        .pass_stdin(r#"from typing import List; foo: List[int]"#), @"
    success: false
    exit_code: 1
    ----- stdout -----
    test.py:1:31: UP006 [*] Use `list` instead of `List` for type annotation
    Found 1 error.
    [*] 1 fixable with `--fix`.

    ----- stderr -----
    ");

    Ok(())
}

/// Infer `3.12` from `requires-python` in `pyproject.toml` with several lower bounds. Every
/// specifier must hold, so the highest lower bound wins, and the `>=3` doesn't trigger a warning
/// about Python 3.0 being older than the oldest supported version. `type` statements require
/// Python 3.12.
#[test]
fn requires_python_multiple_lower_bounds() -> Result<()> {
    let fixture = CliTest::with_file(
        "pyproject.toml",
        r#"[project]
requires-python = ">= 3, >= 3.12"
"#,
    )?;

    assert_cmd_snapshot!(fixture
        .check_command()
        .args(["--select", "F"])
        .args(["--stdin-filename", "test.py"])
        .arg("-")
        .pass_stdin("type X = int\n"), @"
    success: true
    exit_code: 0
    ----- stdout -----
    All checks passed!

    ----- stderr -----
    ");

    Ok(())
}

/// Infer `3.8` from `requires-python` in `pyproject.toml` that excludes the Python 3.7 series.
/// Named assignment expressions require Python 3.8.
#[test]
fn requires_python_excluded_series() -> Result<()> {
    let fixture = CliTest::with_file(
        "pyproject.toml",
        r#"[project]
requires-python = ">= 3.7, != 3.7.*"
"#,
    )?;

    assert_cmd_snapshot!(fixture
        .check_command()
        .args(["--select", "F"])
        .args(["--stdin-filename", "test.py"])
        .arg("-")
        .pass_stdin("if (x := 1): ...\n"), @"
    success: true
    exit_code: 0
    ----- stdout -----
    All checks passed!

    ----- stderr -----
    ");

    Ok(())
}

/// A `requires-python` older than the oldest supported version is clamped to that version. UP006
/// requires Python 3.9, so it doesn't apply when targeting Python 3.7. See astral-sh/ruff#29863.
#[test]
fn requires_python_older_than_supported() -> Result<()> {
    let fixture = CliTest::with_file(
        "pyproject.toml",
        r#"[project]
requires-python = ">= 3.4"

[tool.ruff.lint]
select = ["UP006"]
"#,
    )?;

    assert_cmd_snapshot!(fixture
        .check_command()
        .arg("--config")
        .arg("pyproject.toml")
        .args(["--stdin-filename", "test.py"])
        .arg("-")
        .pass_stdin(r#"from typing import List; foo: List[int]"#), @r#"
    success: true
    exit_code: 0
    ----- stdout -----
    All checks passed!

    ----- stderr -----
    warning: The minimum Python version allowed by `requires-python` (3.4) is older than the oldest version supported by Ruff (3.7). Rules that depend on the target version will assume Python 3.7. To silence this warning, set `target-version = "py37"` in the project's Ruff configuration, such as `[tool.ruff]` in `pyproject.toml`.
    "#);

    // Python 2 is clamped the same way.
    let fixture = CliTest::with_file(
        "pyproject.toml",
        r#"[project]
requires-python = ">= 2.7"

[tool.ruff.lint]
select = ["UP006"]
"#,
    )?;

    assert_cmd_snapshot!(fixture
        .check_command()
        .arg("--config")
        .arg("pyproject.toml")
        .args(["--stdin-filename", "test.py"])
        .arg("-")
        .pass_stdin(r#"from typing import List; foo: List[int]"#), @r#"
    success: true
    exit_code: 0
    ----- stdout -----
    All checks passed!

    ----- stderr -----
    warning: The minimum Python version allowed by `requires-python` (2.7) is older than the oldest version supported by Ruff (3.7). Rules that depend on the target version will assume Python 3.7. To silence this warning, set `target-version = "py37"` in the project's Ruff configuration, such as `[tool.ruff]` in `pyproject.toml`.
    "#);

    Ok(())
}

/// An explicit `--target-version` overrides a `requires-python` older than the oldest supported
/// version, without a warning about clamping a version that isn't used.
#[test]
fn requires_python_older_than_supported_target_version_override() -> Result<()> {
    let fixture = CliTest::with_file(
        "pyproject.toml",
        r#"[project]
requires-python = ">= 3.4"

[tool.ruff.lint]
select = ["UP006"]
"#,
    )?;

    assert_cmd_snapshot!(fixture
        .check_command()
        .arg("--config")
        .arg("pyproject.toml")
        .args(["--target-version", "py312"])
        .args(["--stdin-filename", "test.py"])
        .arg("-")
        .pass_stdin(r#"from typing import List; foo: List[int]"#), @"
    success: false
    exit_code: 1
    ----- stdout -----
    test.py:1:31: UP006 [*] Use `list` instead of `List` for type annotation
    Found 1 error.
    [*] 1 fixable with `--fix`.

    ----- stderr -----
    ");

    Ok(())
}

/// A `requires-python` newer than the newest supported version is clamped to that version. UP040
/// requires Python 3.12, so it applies when targeting Python 3.15. See astral-sh/ruff#29863.
///
/// ```
/// tmp
/// ├── pyproject.toml #<--- no `[tool.ruff]`
/// └── test.py
/// ```
#[test]
fn requires_python_newer_than_supported() -> Result<()> {
    let fixture = CliTest::with_file(
        "pyproject.toml",
        r#"[project]
requires-python = ">= 3.99"
"#,
    )?;

    assert_cmd_snapshot!(fixture
        .check_command()
        .args(["--select", "UP040"])
        .args(["--stdin-filename", "test.py"])
        .arg("-")
        .pass_stdin("from typing import TypeAlias\nX: TypeAlias = int\n"), @r#"
    success: false
    exit_code: 1
    ----- stdout -----
    test.py:2:1: UP040 Type alias `X` uses `TypeAlias` annotation instead of the `type` keyword
    Found 1 error.
    1 unsafe fix available with `--fix --unsafe-fixes`.

    ----- stderr -----
    warning: The minimum Python version allowed by `requires-python` (3.99) is newer than the newest version supported by Ruff (3.15). Rules that depend on the target version will assume Python 3.15. To silence this warning, set `target-version = "py315"` in the project's Ruff configuration, such as `[tool.ruff]` in `pyproject.toml`.
    "#);

    Ok(())
}

/// A `requires-python` whose minimum version can't be a Python version is ignored, with a warning,
/// so the default target version applies. UP006 requires Python 3.9, and the default is newer.
#[test]
fn requires_python_invalid_version() -> Result<()> {
    let fixture = CliTest::with_file(
        "pyproject.toml",
        r#"[project]
requires-python = ">= 4"

[tool.ruff.lint]
select = ["UP006"]
"#,
    )?;

    assert_cmd_snapshot!(fixture
        .check_command()
        .arg("--config")
        .arg("pyproject.toml")
        .args(["--stdin-filename", "test.py"])
        .arg("-")
        .pass_stdin(r#"from typing import List; foo: List[int]"#), @r#"
    success: false
    exit_code: 1
    ----- stdout -----
    test.py:1:31: UP006 [*] Use `list` instead of `List` for type annotation
    Found 1 error.
    [*] 1 fixable with `--fix`.

    ----- stderr -----
    warning: Ignoring `requires-python = ">=4"` in `[TMP]/pyproject.toml`: 4.0 is not a valid Python version.
    "#);

    Ok(())
}

/// ```
/// tmp
/// ├── pyproject.toml #<--- no `[tool.ruff]`
/// └── test.py
/// ```
#[test]
fn requires_python_no_tool() -> Result<()> {
    let fixture = CliTest::new()?;
    fixture.write_file(
        "pyproject.toml",
        r#"[project]
requires-python = ">= 3.11"
"#,
    )?;

    fixture.write_file(
        "test.py",
        r#"from typing import Union;foo: Union[int, str] = 1"#,
    )?;

    assert_cmd_snapshot!(
        fixture
            .check_command()
            .arg("--show-settings")
            .args(["--select", "UP007"])
            .arg("test.py")
            .arg("-")
    );

    Ok(())
}

/// ```
/// tmp
/// ├── pyproject.toml #<--- no `[tool.ruff]`
/// └── test.py
/// ```
#[test]
fn requires_python_no_tool_preview_enabled() -> Result<()> {
    let fixture = CliTest::new()?;
    fixture.write_file(
        "pyproject.toml",
        r#"[project]
requires-python = ">= 3.11"
"#,
    )?;

    fixture.write_file(
        "test.py",
        r#"from typing import Union;foo: Union[int, str] = 1"#,
    )?;

    assert_cmd_snapshot!(
        fixture
            .check_command()
            .arg("--preview")
            .arg("--show-settings")
            .args(["--select", "UP007"])
            .arg("test.py")
            .arg("-")
    );

    Ok(())
}

/// ```
/// tmp
/// ├── pyproject.toml #<--- no `[tool.ruff]`
/// └── test.py
/// ```
#[test]
fn requires_python_no_tool_target_version_override() -> Result<()> {
    let fixture = CliTest::with_settings(|_, mut settings| {
        settings.add_filter(r"\[\d{4}-\d{2}-\d{2}\]\[\d{2}:\d{2}:\d{2}\]", "[TIMESTAMP]");
        settings
    })?;
    fixture.write_file(
        "pyproject.toml",
        r#"[project]
requires-python = ">= 3.11"
"#,
    )?;

    fixture.write_file(
        "test.py",
        r#"from typing import Union;foo: Union[int, str] = 1"#,
    )?;

    assert_cmd_snapshot!(
        fixture
            .check_command()
            .arg("--show-settings")
            .args(["--select", "UP007"])
            .args(["--target-version", "py310"])
            .arg("test.py")
            .arg("-")
    );

    assert_cmd_snapshot!(fixture.check_command()
        .args(["--verbose", "--no-respect-gitignore", "--show-settings", "--target-version=py310", "test.py"])
        .stdout(Stdio::null()), @"
    success: true
    exit_code: 0
    ----- stdout -----

    ----- stderr -----
    [TIMESTAMP][ruff::resolve][DEBUG] Using Ruff default settings
    ");

    Ok(())
}

/// ```
/// tmp
/// ├── pyproject.toml #<--- no `[tool.ruff]`
/// └── test.py
/// ```
#[test]
fn requires_python_no_tool_with_check() -> Result<()> {
    let fixture = CliTest::new()?;
    fixture.write_file(
        "pyproject.toml",
        r#"[project]
requires-python = ">= 3.11"
"#,
    )?;

    fixture.write_file(
        "test.py",
        r#"from typing import Union;foo: Union[int, str] = 1"#,
    )?;

    assert_cmd_snapshot!(fixture
        .check_command()
        .args(["--select","UP007"])
        .arg(".")
        , @"
    success: false
    exit_code: 1
    ----- stdout -----
    test.py:1:31: UP007 [*] Use `X | Y` for type annotations
    Found 1 error.
    [*] 1 fixable with `--fix`.

    ----- stderr -----
    ");
    Ok(())
}

/// A `requires-python` older than the oldest supported version is clamped when it's the fallback
/// for a `ruff.toml` without a `target-version`. UP006 requires Python 3.9, so it doesn't apply when
/// targeting Python 3.7. See astral-sh/ruff#29863.
///
/// ```
/// tmp
/// ├── pyproject.toml #<-- no [tool.ruff]
/// ├── ruff.toml #<-- no `target-version`
/// └── test.py
/// ```
#[test]
fn requires_python_older_than_supported_ruff_toml_fallback() -> Result<()> {
    let fixture = CliTest::new()?;
    fixture.write_file(
        "ruff.toml",
        r#"[lint]
select = ["UP006"]
"#,
    )?;

    fixture.write_file(
        "pyproject.toml",
        r#"[project]
requires-python = ">= 3.4"
"#,
    )?;

    fixture.write_file("test.py", "from typing import List; foo: List[int]\n")?;

    assert_cmd_snapshot!(fixture.check_command().arg("test.py"), @r#"
    success: true
    exit_code: 0
    ----- stdout -----
    All checks passed!

    ----- stderr -----
    warning: The minimum Python version allowed by `requires-python` (3.4) is older than the oldest version supported by Ruff (3.7). Rules that depend on the target version will assume Python 3.7. To silence this warning, set `target-version = "py37"` in the project's Ruff configuration, such as `[tool.ruff]` in `pyproject.toml`.
    "#);

    Ok(())
}

/// ```
/// tmp
/// ├── pyproject.toml #<-- no [tool.ruff]
/// ├── ruff.toml #<-- no `target-version`
/// └── test.py
/// ```
#[test]
fn requires_python_ruff_toml_no_target_fallback() -> Result<()> {
    let fixture = CliTest::new()?;
    fixture.write_file(
        "ruff.toml",
        r#"[lint]
select = ["UP007"]
"#,
    )?;

    fixture.write_file(
        "pyproject.toml",
        r#"[project]
requires-python = ">= 3.11"
"#,
    )?;

    fixture.write_file(
        "test.py",
        r#"
from typing import Union;foo: Union[int, str] = 1
"#,
    )?;

    assert_cmd_snapshot!(
        fixture
            .check_command()
            .arg("test.py")
            .arg("--show-settings"),
    );

    Ok(())
}

/// ```
/// tmp
/// ├── pyproject.toml #<-- no [tool.ruff]
/// ├── ruff.toml #<-- no `target-version`
/// └── test.py
/// ```
#[test]
fn requires_python_ruff_toml_no_target_fallback_check() -> Result<()> {
    let fixture = CliTest::new()?;
    fixture.write_file(
        "ruff.toml",
        r#"[lint]
select = ["UP007"]
"#,
    )?;

    fixture.write_file(
        "pyproject.toml",
        r#"[project]
requires-python = ">= 3.11"
"#,
    )?;

    fixture.write_file(
        "test.py",
        r#"
from typing import Union;foo: Union[int, str] = 1"#,
    )?;

    assert_cmd_snapshot!(fixture
        .check_command()
        .arg("test.py")
        , @"
    success: false
    exit_code: 1
    ----- stdout -----
    test.py:2:31: UP007 [*] Use `X | Y` for type annotations
    Found 1 error.
    [*] 1 fixable with `--fix`.

    ----- stderr -----
    ");
    Ok(())
}

/// ```
/// tmp
/// ├── foo
/// │  ├── pyproject.toml #<-- no [tool.ruff], no `requires-python`
/// │  └── test.py
/// └── pyproject.toml #<-- no [tool.ruff], has `requires-python`
/// ```
#[test]
fn requires_python_pyproject_toml_above() -> Result<()> {
    let fixture = CliTest::new()?;
    fixture.write_file(
        "pyproject.toml",
        r#"[project]
requires-python = ">= 3.11"
"#,
    )?;

    fixture.write_file(
        "foo/pyproject.toml",
        r#"[project]
"#,
    )?;

    fixture.write_file(
        "foo/test.py",
        r#"
from typing import Union;foo: Union[int, str] = 1
"#,
    )?;

    assert_cmd_snapshot!(
        fixture
            .check_command()
            .arg("--show-settings")
            .args(["--select", "UP007"])
            .arg("foo/test.py"),
    );

    Ok(())
}

/// ```
/// tmp
/// ├── foo
/// │  ├── pyproject.toml #<-- has [tool.ruff], no `requires-python`
/// │  └── test.py
/// └── pyproject.toml #<-- no [tool.ruff], has `requires-python`
/// ```
#[test]
fn requires_python_pyproject_toml_above_with_tool() -> Result<()> {
    let fixture = CliTest::new()?;
    fixture.write_file(
        "pyproject.toml",
        r#"[project]
requires-python = ">= 3.11"
"#,
    )?;

    fixture.write_file(
        "foo/pyproject.toml",
        r#"
[tool.ruff]
target-version = "py310"
"#,
    )?;

    fixture.write_file(
        "foo/test.py",
        r#"
from typing import Union;foo: Union[int, str] = 1
"#,
    )?;

    assert_cmd_snapshot!(
        fixture
            .check_command()
            .arg("--show-settings")
            .args(["--select", "UP007"])
            .arg("foo/test.py"),
    );
    Ok(())
}

/// ```
/// tmp
/// ├── foo
/// │  ├── pyproject.toml #<-- no [tool.ruff]
/// │  └── test.py
/// └── ruff.toml #<-- no `target-version`
/// ```
#[test]
fn requires_python_ruff_toml_above() -> Result<()> {
    let fixture = CliTest::new()?;
    fixture.write_file(
        "ruff.toml",
        r#"
[lint]
select = ["UP007"]
"#,
    )?;

    fixture.write_file(
        "foo/pyproject.toml",
        r#"[project]
requires-python = ">= 3.11"
"#,
    )?;

    fixture.write_file(
        "foo/test.py",
        r#"
from typing import Union;foo: Union[int, str] = 1
"#,
    )?;

    assert_cmd_snapshot!(
        fixture
            .check_command()
            .arg("--show-settings")
            .arg("foo/test.py"),
    );

    assert_cmd_snapshot!(
        fixture
            .check_command()
            .arg("--show-settings")
            .arg("test.py")
            .current_dir(fixture.root().join("foo")),
    );
    Ok(())
}

/// ```
/// tmp
/// ├── pyproject.toml <-- requires >=3.10
/// ├── ruff.toml <--- extends base
/// ├── shared
/// │   └── base_config.toml <-- targets 3.11
/// └── test.py
/// ```
#[test]
fn requires_python_extend_from_shared_config() -> Result<()> {
    let fixture = CliTest::new()?;
    fixture.write_file(
        "ruff.toml",
        r#"
extend = "./shared/base_config.toml"
[lint]
select = ["UP007"]
"#,
    )?;

    fixture.write_file(
        "pyproject.toml",
        r#"[project]
requires-python = ">= 3.10"
"#,
    )?;

    fixture.write_file(
        "shared/base_config.toml",
        r#"
target-version = "py311"
"#,
    )?;

    fixture.write_file(
        "test.py",
        r#"
from typing import Union;foo: Union[int, str] = 1
"#,
    )?;

    assert_cmd_snapshot!(
        fixture
            .check_command()
            .arg("--show-settings")
            .arg("test.py"),
    );
    Ok(())
}

#[test]
fn checks_notebooks_in_stable() -> anyhow::Result<()> {
    let fixture = CliTest::new()?;
    fixture.write_file(
        "main.ipynb",
        r#"
{
 "cells": [
  {
   "cell_type": "code",
   "execution_count": null,
   "id": "ad6f36d9-4b7d-4562-8d00-f15a0f1fbb6d",
   "metadata": {},
   "outputs": [],
   "source": [
    "import random"
   ]
  }
 ],
 "metadata": {
  "kernelspec": {
   "display_name": "Python 3 (ipykernel)",
   "language": "python",
   "name": "python3"
  },
  "language_info": {
   "codemirror_mode": {
    "name": "ipython",
    "version": 3
   },
   "file_extension": ".py",
   "mimetype": "text/x-python",
   "name": "python",
   "nbconvert_exporter": "python",
   "pygments_lexer": "ipython3",
   "version": "3.12.0"
  }
 },
 "nbformat": 4,
 "nbformat_minor": 5
}
"#,
    )?;

    assert_cmd_snapshot!(fixture
        .check_command()
        .arg("--select")
        .arg("F401")
        , @"
    success: false
    exit_code: 1
    ----- stdout -----
    main.ipynb:cell 1:1:8: F401 [*] `random` imported but unused
    Found 1 error.
    [*] 1 fixable with `--fix`.

    ----- stderr -----
    ");
    Ok(())
}

/// Verify that implicit namespace packages are detected even when they are nested.
///
/// See: <https://github.com/astral-sh/ruff/issues/13519>
#[test]
fn nested_implicit_namespace_package() -> Result<()> {
    let fixture = CliTest::new()?;

    fixture.write_file("foo/__init__.py", "")?;
    fixture.write_file("foo/bar/baz/__init__.py", "")?;
    fixture.write_file("foo/bar/baz/bop.py", "")?;

    assert_cmd_snapshot!(fixture
        .check_command()
        .arg("--select")
        .arg("INP")
        , @"
    success: true
    exit_code: 0
    ----- stdout -----
    All checks passed!

    ----- stderr -----
    ");

    assert_cmd_snapshot!(fixture
        .check_command()
        .arg("--select")
        .arg("INP")
        .arg("--preview")
        , @"
    success: false
    exit_code: 1
    ----- stdout -----
    foo/bar/baz/__init__.py:1:1: implicit-namespace-package: File `foo/bar/baz/__init__.py` declares a package, but is nested under an implicit namespace package. Add an `__init__.py` to `foo/bar`.
    Found 1 error.

    ----- stderr -----
    ");

    Ok(())
}

#[test]
fn flake8_import_convention_invalid_aliases_config_alias_name() -> Result<()> {
    let fixture = CliTest::with_file(
        "ruff.toml",
        r#"
[lint.flake8-import-conventions.aliases]
"module.name" = "invalid.alias"
"#,
    )?;

    assert_cmd_snapshot!(fixture
        .check_command()
        .arg("--config")
        .arg("ruff.toml")
        .arg("-")
        .pass_stdin("")
        , @r#"
    success: false
    exit_code: 2
    ----- stdout -----

    ----- stderr -----
    ruff failed
      Cause: Failed to load configuration `[TMP]/ruff.toml`
      Cause: Failed to parse [TMP]/ruff.toml
      Cause: TOML parse error at line 3, column 17
      |
    3 | "module.name" = "invalid.alias"
      |                 ^^^^^^^^^^^^^^^
    invalid value: string "invalid.alias", expected a Python identifier
    "#);
    Ok(())
}

#[test]
fn flake8_import_convention_invalid_aliases_config_extend_alias_name() -> Result<()> {
    let fixture = CliTest::with_file(
        "ruff.toml",
        r#"
[lint.flake8-import-conventions.extend-aliases]
"module.name" = "__debug__"
"#,
    )?;

    assert_cmd_snapshot!(fixture
        .check_command()
        .arg("--config")
        .arg("ruff.toml")
        .arg("-")
        .pass_stdin("")
        , @r#"
    success: false
    exit_code: 2
    ----- stdout -----

    ----- stderr -----
    ruff failed
      Cause: Failed to load configuration `[TMP]/ruff.toml`
      Cause: Failed to parse [TMP]/ruff.toml
      Cause: TOML parse error at line 3, column 17
      |
    3 | "module.name" = "__debug__"
      |                 ^^^^^^^^^^^
    invalid value: string "__debug__", expected an assignable Python identifier
    "#);
    Ok(())
}

#[test]
fn flake8_import_convention_invalid_aliases_config_module_name() -> Result<()> {
    let fixture = CliTest::with_file(
        "ruff.toml",
        r#"
[lint.flake8-import-conventions.aliases]
"module..invalid" = "alias"
"#,
    )?;

    assert_cmd_snapshot!(fixture
        .check_command()
        .arg("--config")
        .arg("ruff.toml")
        .arg("-")
        .pass_stdin("")
        , @r#"
    success: false
    exit_code: 2
    ----- stdout -----

    ----- stderr -----
    ruff failed
      Cause: Failed to load configuration `[TMP]/ruff.toml`
      Cause: Failed to parse [TMP]/ruff.toml
      Cause: TOML parse error at line 3, column 1
      |
    3 | "module..invalid" = "alias"
      | ^^^^^^^^^^^^^^^^^
    invalid value: string "module..invalid", expected a sequence of Python identifiers delimited by periods
    "#);
    Ok(())
}

#[test]
fn flake8_import_convention_nfkc_normalization() -> Result<()> {
    let fixture = CliTest::with_file(
        "ruff.toml",
        r#"
[lint.flake8-import-conventions.aliases]
"test.module" = "_﹏𝘥𝘦𝘣𝘶𝘨﹏﹏"
"#,
    )?;

    assert_cmd_snapshot!(fixture
        .check_command()
        .arg("--config")
        .arg("ruff.toml")
        .arg("-")
        .pass_stdin("")
        , @"
    success: false
    exit_code: 2
    ----- stdout -----

    ----- stderr -----
    ruff failed
      Cause: Invalid alias for module 'test.module': alias normalizes to '__debug__', which is not allowed.
    ");
    Ok(())
}

#[test]
fn flake8_import_convention_unused_aliased_import() {
    assert_cmd_snapshot!(
        Command::new(get_cargo_bin(BIN_NAME))
            .args(STDIN_BASE_OPTIONS)
            .arg("--config")
            .arg(r#"lint.isort.required-imports = ["import pandas"]"#)
            .args(["--select", "I002,ICN001,F401"])
            .args(["--stdin-filename", "test.py"])
            .arg("--unsafe-fixes")
            .arg("--fix")
            .arg("-")
            .pass_stdin("1")
    );
}

#[test]
fn flake8_import_convention_unused_aliased_import_no_conflict() {
    assert_cmd_snapshot!(
        Command::new(get_cargo_bin(BIN_NAME))
            .args(STDIN_BASE_OPTIONS)
            .arg("--config")
            .arg(r#"lint.isort.required-imports = ["import pandas as pd"]"#)
            .args(["--select", "I002,ICN001,F401"])
            .args(["--stdin-filename", "test.py"])
            .arg("--unsafe-fixes")
            .arg("--fix")
            .arg("-")
            .pass_stdin("1")
    );
}

// https://github.com/astral-sh/ruff/issues/20891
#[test]
fn required_import_set_conflicts_with_pyi025() {
    assert_cmd_snapshot!(
        Command::new(get_cargo_bin(BIN_NAME))
            .args(STDIN_BASE_OPTIONS)
            .arg("--config")
            .arg(r#"lint.isort.required-imports = ["from collections.abc import Set"]"#)
            .args(["--select", "I002,PYI025"])
            .arg("-")
            .pass_stdin("1")
    );
}

// https://github.com/astral-sh/ruff/issues/20891
#[test]
fn required_import_set_aliased_as_abstract_set_no_conflict() -> Result<()> {
    let test = CliTest::new()?;

    assert_cmd_snapshot!(
        test.check_command()
            .arg("--config")
            .arg(r#"lint.isort.required-imports = ["from collections.abc import Set as AbstractSet"]"#)
            .args(["--select", "I002,PYI025"])
            .arg("-")
            .pass_stdin("1")
    );

    Ok(())
}

// https://github.com/astral-sh/ruff/issues/20891
#[test]
fn required_import_set_without_pyi025_no_conflict() -> Result<()> {
    let test = CliTest::new()?;

    assert_cmd_snapshot!(
        test.check_command()
            .arg("--config")
            .arg(r#"lint.isort.required-imports = ["from collections.abc import Set"]"#)
            .args(["--select", "I002"])
            .arg("-")
            .pass_stdin("1")
    );

    Ok(())
}

// https://github.com/astral-sh/ruff/issues/19842
#[test]
fn pyupgrade_up026_respects_isort_required_import_fix() {
    assert_cmd_snapshot!(
        Command::new(get_cargo_bin(BIN_NAME))
            .arg("--isolated")
            .arg("check")
            .arg("-")
            .args(["--select", "I002,UP026"])
            .arg("--config")
            .arg(r#"lint.isort.required-imports=["import mock"]"#)
            .arg("--fix")
            .arg("--no-cache")
            .pass_stdin("1\n"),
        @"
    success: true
    exit_code: 0
    ----- stdout -----
    import mock
    1

    ----- stderr -----
    Found 1 error (1 fixed, 0 remaining).
    "
    );
}

// https://github.com/astral-sh/ruff/issues/19842
#[test]
fn pyupgrade_up026_respects_isort_required_import_from_fix() {
    assert_cmd_snapshot!(
        Command::new(get_cargo_bin(BIN_NAME))
            .arg("--isolated")
            .arg("check")
            .arg("-")
            .args(["--select", "I002,UP026"])
            .arg("--config")
            .arg(r#"lint.isort.required-imports = ["from mock import mock"]"#)
            .arg("--fix")
            .arg("--no-cache")
            .pass_stdin("from mock import mock\n"),
        @"
    success: true
    exit_code: 0
    ----- stdout -----
    from mock import mock

    ----- stderr -----
    All checks passed!
    "
    );
}

// See: https://github.com/astral-sh/ruff/issues/16177
#[test]
fn flake8_pyi_redundant_none_literal() {
    let snippet = r#"
from typing import Literal

# For each of these expressions, Ruff provides a fix for one of the `Literal[None]` elements
# but not both, as if both were autofixed it would result in `None | None`,
# which leads to a `TypeError` at runtime.
a: Literal[None,] | Literal[None,]
b: Literal[None] | Literal[None]
c: Literal[None] | Literal[None,]
d: Literal[None,] | Literal[None]
"#;

    assert_cmd_snapshot!(Command::new(get_cargo_bin(BIN_NAME))
        .args(STDIN_BASE_OPTIONS)
        .args(["--select", "PYI061"])
        .args(["--stdin-filename", "test.py"])
        .arg("--preview")
        .arg("--diff")
        .arg("--unsafe-fixes")
        .arg("-")
        .pass_stdin(snippet), @"
    success: false
    exit_code: 1
    ----- stdout -----
    --- test.py
    +++ test.py
    @@ -4,7 +4,7 @@
     # For each of these expressions, Ruff provides a fix for one of the `Literal[None]` elements
     # but not both, as if both were autofixed it would result in `None | None`,
     # which leads to a `TypeError` at runtime.
    -a: Literal[None,] | Literal[None,]
    -b: Literal[None] | Literal[None]
    -c: Literal[None] | Literal[None,]
    -d: Literal[None,] | Literal[None]
    +a: None | Literal[None,]
    +b: None | Literal[None]
    +c: None | Literal[None,]
    +d: None | Literal[None]


    ----- stderr -----
    Would fix 4 errors.
    ");
}

/// Test that private, old-style `TypeVar` generics
/// 1. Get replaced with PEP 695 type parameters (UP046, UP047)
/// 2. Get renamed to remove leading underscores (UP049)
/// 3. Emit a warning that the standalone type variable is now unused (PYI018)
/// 4. Remove the now-unused `Generic` import
#[test]
fn pep695_generic_rename() {
    assert_cmd_snapshot!(Command::new(get_cargo_bin(BIN_NAME))
        .args(STDIN_BASE_OPTIONS)
        .args(["--select", "F401,PYI018,UP046,UP047,UP049"])
        .args(["--stdin-filename", "test.py"])
        .arg("--unsafe-fixes")
        .arg("--fix")
        .arg("--preview")
        .arg("--target-version=py312")
        .arg("-")
        .pass_stdin(
            r#"
from typing import Generic, TypeVar
_T = TypeVar("_T")

class OldStyle(Generic[_T]):
    var: _T

def func(t: _T) -> _T:
    x: _T
    return x
"#
        ),
        @"
    success: true
    exit_code: 0
    ----- stdout -----


    class OldStyle[T]:
        var: T

    def func[T](t: T) -> T:
        x: T
        return x

    ----- stderr -----
    Found 7 errors (7 fixed, 0 remaining).
    "
    );
}

/// Test that `noqa` comments with rule codes
/// 1. Get replaced with Ruff-specific suppression comments (RUF105)
/// 2. Use human-readable rule names instead of codes (RUF106)
#[test]
fn noqa_comments_to_human_readable_ruff_ignores() -> Result<()> {
    let fixture = CliTest::new()?;
    let source = "# ruff: noqa: F401
import os

def foo():
    value = 1  # noqa: F841
";

    assert_cmd_snapshot!(
        fixture
            .check_command()
            .args([
                "--select=F401,F841,RUF105,RUF106",
                "--stdin-filename=test.py",
                "--fix",
                "--preview",
                "-",
            ])
            .pass_stdin(source),
        @"
    success: true
    exit_code: 0
    ----- stdout -----
    # ruff: file-ignore[unused-import]
    import os

    def foo():
        value = 1  # ruff: ignore[unused-variable]

    ----- stderr -----
    Found 4 errors (4 fixed, 0 remaining).
    ",
    );

    Ok(())
}

/// Test that we do not rename two different type parameters to the same name
/// in one execution of Ruff (autofixing this to `class Foo[T, T]: ...` would
/// introduce invalid syntax)
#[test]
fn type_parameter_rename_isolation() {
    assert_cmd_snapshot!(Command::new(get_cargo_bin(BIN_NAME))
        .args(STDIN_BASE_OPTIONS)
        .args(["--select", "UP049"])
        .args(["--stdin-filename", "test.py"])
        .arg("--unsafe-fixes")
        .arg("--fix")
        .arg("--preview")
        .arg("--target-version=py312")
        .arg("-")
        .pass_stdin(
            r#"
class Foo[_T, __T]:
    pass
"#
        ),
        @"
    success: false
    exit_code: 1
    ----- stdout -----

    class Foo[T, __T]:
        pass

    ----- stderr -----
    test.py:2:14: private-type-parameter: Generic class uses private type parameters
    Found 2 errors (1 fixed, 1 remaining).
    "
    );
}

/// construct a directory tree with this structure:
/// .
/// ├── abc
/// │  └── __init__.py
/// ├── collections
/// │  ├── __init__.py
/// │  ├── abc
/// │  │  └── __init__.py
/// │  └── foobar
/// │      └── __init__.py
/// ├── foobar
/// │  ├── __init__.py
/// │  ├── abc
/// │  │  └── __init__.py
/// │  └── collections
/// │      ├── __init__.py
/// │      ├── abc
/// │      │  └── __init__.py
/// │      └── foobar
/// │          └── __init__.py
/// ├── ruff.toml
/// └── urlparse
///     └── __init__.py
fn create_a005_module_structure(fixture: &CliTest) -> Result<()> {
    // Create module structure
    fixture.write_file("abc/__init__.py", "")?;
    fixture.write_file("collections/__init__.py", "")?;
    fixture.write_file("collections/abc/__init__.py", "")?;
    fixture.write_file("collections/foobar/__init__.py", "")?;
    fixture.write_file("foobar/__init__.py", "")?;
    fixture.write_file("foobar/abc/__init__.py", "")?;
    fixture.write_file("foobar/collections/__init__.py", "")?;
    fixture.write_file("foobar/collections/abc/__init__.py", "")?;
    fixture.write_file("urlparse/__init__.py", "")?;
    // also create a ruff.toml to mark the project root
    fixture.write_file("ruff.toml", "")?;

    Ok(())
}

/// Test A005 with `strict-checking = true`
#[test]
fn a005_module_shadowing_strict() -> Result<()> {
    let fixture = CliTest::new()?;
    create_a005_module_structure(&fixture)?;

    assert_cmd_snapshot!(fixture.check_command()
        .arg("--config")
        .arg(r#"lint.flake8-builtins.strict-checking = true"#)
        .args(["--select", "A005"]),
        @"
    success: false
    exit_code: 1
    ----- stdout -----
    abc/__init__.py:1:1: A005 Module `abc` shadows a Python standard-library module
    collections/__init__.py:1:1: A005 Module `collections` shadows a Python standard-library module
    collections/abc/__init__.py:1:1: A005 Module `abc` shadows a Python standard-library module
    foobar/abc/__init__.py:1:1: A005 Module `abc` shadows a Python standard-library module
    foobar/collections/__init__.py:1:1: A005 Module `collections` shadows a Python standard-library module
    foobar/collections/abc/__init__.py:1:1: A005 Module `abc` shadows a Python standard-library module
    Found 6 errors.

    ----- stderr -----
    ");

    Ok(())
}

/// Test A005 with `strict-checking = false`
#[test]
fn a005_module_shadowing_non_strict() -> Result<()> {
    let fixture = CliTest::new()?;
    create_a005_module_structure(&fixture)?;

    assert_cmd_snapshot!(fixture.check_command()
        .arg("--config")
        .arg(r#"lint.flake8-builtins.strict-checking = false"#)
        .args(["--select", "A005"]),
        @"
    success: false
    exit_code: 1
    ----- stdout -----
    abc/__init__.py:1:1: A005 Module `abc` shadows a Python standard-library module
    collections/__init__.py:1:1: A005 Module `collections` shadows a Python standard-library module
    Found 2 errors.

    ----- stderr -----
    ");

    Ok(())
}

/// Test A005 with `strict-checking` unset
///
/// This should match the non-strict version directly above
/// Test A005 with `strict-checking` default (should be `false`)
#[test]
fn a005_module_shadowing_strict_default() -> Result<()> {
    let fixture = CliTest::new()?;
    create_a005_module_structure(&fixture)?;

    assert_cmd_snapshot!(fixture.check_command()
        .args(["--select", "A005"]),
        @"
    success: false
    exit_code: 1
    ----- stdout -----
    abc/__init__.py:1:1: A005 Module `abc` shadows a Python standard-library module
    collections/__init__.py:1:1: A005 Module `collections` shadows a Python standard-library module
    Found 2 errors.

    ----- stderr -----
    ");

    Ok(())
}

#[test]
fn script_without_tool_ruff_inherits_project_rules() -> Result<()> {
    let test = CliTest::with_files([
        ("ruff.toml", "lint.select = ['T201']"),
        (
            "script.py",
            r"
                # /// script
                # [tool.other]
                # ///
                print(missing)
            ",
        ),
    ])?;
    assert_cmd_snapshot!(test.check_command().args(["--preview", "script.py"]), @"
    success: false
    exit_code: 1
    ----- stdout -----
    script.py:5:1: print: `print` found
    Found 1 error.
    1 unsafe fix available with `--fix --unsafe-fixes`.

    ----- stderr -----
    ");
    Ok(())
}

#[test]
fn script_with_empty_tool_ruff_uses_default_rules() -> Result<()> {
    let test = CliTest::with_files([
        ("config/ruff/ruff.toml", "lint.ignore = ['F821']"),
        ("ruff.toml", "lint.select = ['T201']"),
        (
            "script.py",
            r"
                # /// script
                # [tool.ruff]
                # ///
                print(missing)
            ",
        ),
    ])?;
    assert_cmd_snapshot!(test.check_command()
        .env("HOME", test.root())
        .env("XDG_CONFIG_HOME", test.root().join("config"))
        .args(["--preview", "script.py"]), @"
    success: false
    exit_code: 1
    ----- stdout -----
    script.py:5:7: undefined-name: Undefined name `missing`
    Found 1 error.

    ----- stderr -----
    ");
    Ok(())
}

#[test]
fn script_with_tool_ruff_uses_inline_rules() -> Result<()> {
    let test = CliTest::with_files([
        ("ruff.toml", "lint.select = ['T201']"),
        (
            "script.py",
            r"
                # /// script
                # [tool.ruff.lint]
                # ignore = ['undefined-name']
                # ///
                print(missing)
            ",
        ),
    ])?;
    assert_cmd_snapshot!(test.check_command().args(["--preview", "script.py"]), @"
    success: true
    exit_code: 0
    ----- stdout -----
    All checks passed!

    ----- stderr -----
    ");
    Ok(())
}

#[test]
fn inline_script_namespace_packages() -> Result<()> {
    let test = CliTest::with_file(
        "ruff.toml",
        r#"
            preview = true
            namespace-packages = ['pkg']
            lint.select = ['N999']
        "#,
    )?;
    test.write_file(
        "pkg/Invalid-Name.py",
        r#"
            # /// script
            # tool.ruff.lint.select = ['N999']
            # tool.ruff.namespace-packages = ['.']
            # ///
        "#,
    )?;
    test.write_file(
        "pkg/Other-Name.py",
        r"
            # /// script
            # tool.ruff.lint.select = ['N999']
            # ///
        ",
    )?;
    assert_cmd_snapshot!(test.check_command().arg("pkg"), @"
    success: false
    exit_code: 1
    ----- stdout -----
    pkg/Invalid-Name.py:1:1: invalid-module-name: Invalid module name: 'Invalid-Name'
    Found 1 error.

    ----- stderr -----
    ");
    Ok(())
}

#[test]
fn inline_script_nested_package_root() -> Result<()> {
    let test = CliTest::with_files([
        (
            "ruff.toml",
            r"
                preview = true
                namespace-packages = ['acme']
                lint.select = ['INP001']
            ",
        ),
        ("acme/__init__.py", ""),
        (
            "acme/plugins/pkg/__init__.py",
            r"
                # /// script
                # tool.ruff.lint.select = ['INP001']
                # ///
            ",
        ),
    ])?;
    assert_cmd_snapshot!(test.check_command().args(["--preview", "acme"]), @"
    success: false
    exit_code: 1
    ----- stdout -----
    acme/plugins/pkg/__init__.py:1:1: implicit-namespace-package: File `acme/plugins/pkg/__init__.py` declares a package, but is nested under an implicit namespace package. Add an `__init__.py` to `acme/plugins`.
    Found 1 error.

    ----- stderr -----
    ");
    Ok(())
}

#[test]
fn explicit_config_overrides_script_settings() -> Result<()> {
    let test = CliTest::with_files([
        (
            "explicit.toml",
            r#"
                target-version = 'py310'
                lint.select = ['UP045']
            "#,
        ),
        (
            "script.py",
            r#"
                # /// script
                # requires-python = '>=3.9'
                # tool.ruff.lint.ignore = ['UP045']
                # ///
                from typing import Optional

                x: Optional[int]
            "#,
        ),
    ])?;
    assert_cmd_snapshot!(test.check_command().args(["--preview", "--config", "explicit.toml", "script.py"]), @"
    success: false
    exit_code: 1
    ----- stdout -----
    script.py:8:4: non-pep604-annotation-optional: [*] Use `X | None` for type annotations
    Found 1 error.
    [*] 1 fixable with `--fix`.

    ----- stderr -----
    ");
    Ok(())
}

#[test]
fn invalid_script_python_requirement() -> Result<()> {
    let test = CliTest::with_file(
        "script.py",
        indoc! {r#"
            #!/usr/bin/env python

            # /// script
            # requires-python = 'invalid'
            # ///
        "#},
    )?;
    assert_cmd_snapshot!(test.command().args(["check", "--preview", "--no-cache", "script.py"]), @"
    success: false
    exit_code: 1
    ----- stdout -----
    invalid-script-metadata: Failed to parse version: Unexpected end of version specifier, expected operator:
    invalid
    ^^^^^^^
     --> script.py:4:21
      |
    3 | # /// script
    4 | # requires-python = 'invalid'
      |                     ^^^^^^^^^
    5 | # ///
      |

    Found 1 error.

    ----- stderr -----
    ");
    Ok(())
}

#[test]
fn fix_only_preserves_stdin_on_invalid_script_metadata() -> Result<()> {
    let test = CliTest::new()?;
    let source = indoc! {r#"
        # /// script
        # requires-python = "invalid"
        # ///
        print(42)
    "#};
    assert_cmd_snapshot!(test.check_command()
        .args(["--preview", "--fix-only", "--stdin-filename=input.py", "-"])
        .pass_stdin(source), @r#"
    success: true
    exit_code: 0
    ----- stdout -----
    # /// script
    # requires-python = "invalid"
    # ///
    print(42)

    ----- stderr -----
    "#);
    Ok(())
}

#[test]
fn invalid_inline_script_configuration() -> Result<()> {
    let test = CliTest::with_file(
        "script.py",
        r#"
            # /// script
            # tool.ruff.preview = true
            # tool.ruff.extend = 'missing.toml'
            # ///
        "#,
    )?;
    assert_cmd_snapshot!(test.check_command().args(["--preview", "script.py"]), @"
    success: false
    exit_code: 1
    ----- stdout -----
    script.py: invalid-script-metadata: Failed to load configuration `[TMP]/missing.toml`: Failed to read [TMP]/missing.toml: No such file or directory (os error 2)
    Found 1 error.

    ----- stderr -----
    ");
    Ok(())
}

#[test]
fn script_target_overrides_extended_per_file_targets() -> Result<()> {
    let test = CliTest::with_files([
        (
            "common.toml",
            r#"
                lint.select = ["UP045"]
                per-file-target-version = { "*.py" = "py312" }
            "#,
        ),
        (
            "inferred.py",
            r#"
                # /// script
                # requires-python = ">=3.8"
                # [tool.ruff]
                # extend = "common.toml"
                # ///
                from typing import Optional
                x: Optional[int]
            "#,
        ),
        (
            "explicit.py",
            r#"
                # /// script
                # requires-python = ">=3.8"
                # [tool.ruff]
                # extend = "common.toml"
                # target-version = "py38"
                # ///
                from typing import Optional
                x: Optional[int]
            "#,
        ),
        (
            "own.py",
            r#"
                # /// script
                # requires-python = ">=3.8"
                # [tool.ruff]
                # extend = "common.toml"
                # target-version = "py38"
                # per-file-target-version = { "own.py" = "py310" }
                # ///
                from typing import Optional
                x: Optional[int]
            "#,
        ),
    ])?;
    assert_cmd_snapshot!(test.check_command().args(["--preview", "inferred.py", "explicit.py", "own.py"]), @"
    success: false
    exit_code: 1
    ----- stdout -----
    own.py:10:4: non-pep604-annotation-optional: [*] Use `X | None` for type annotations
    Found 1 error.
    [*] 1 fixable with `--fix`.

    ----- stderr -----
    ");
    Ok(())
}

#[test]
fn script_requires_python() -> Result<()> {
    let test = CliTest::with_files([
        (
            "pyproject.toml",
            r#"
                [project]
                requires-python = ">=3.10"

                [tool.ruff]
                preview = true
                per-file-target-version = { "old_*.py" = "py39" }

                [tool.ruff.lint]
                select = ["UP045"]
            "#,
        ),
        (
            "old_script.py",
            r#"
                # /// script
                # requires-python = '>=3.10'
                # ///
                from typing import Optional
                x: Optional[int]
            "#,
        ),
        (
            "old_fallback.py",
            r#"
                # /// script
                # dependencies = []
                # ///
                from typing import Optional
                x: Optional[int]
            "#,
        ),
    ])?;
    assert_cmd_snapshot!(test.check_command().arg("."), @"
    success: false
    exit_code: 1
    ----- stdout -----
    old_script.py:6:4: non-pep604-annotation-optional: [*] Use `X | None` for type annotations
    Found 1 error.
    [*] 1 fixable with `--fix`.

    ----- stderr -----
    ");
    Ok(())
}

#[test]
fn cli_target_version_overrides_script_requirement() -> Result<()> {
    let test = CliTest::with_file(
        "script.py",
        r"
            # /// script
            # requires-python = '>=3.9'
            # ///
            from typing import Optional
            x: Optional[int]
        ",
    )?;
    test.write_file("ruff.toml", "target-version = 'py310'")?;
    let args = [
        "check",
        "--quiet",
        "--preview",
        "--select=UP045",
        "--output-format=concise",
        "script.py",
    ];
    // Warm the cache. The explicit override changes the script target but not the project target.
    assert_cmd_snapshot!(test.command().args(args), @"
    success: true
    exit_code: 0
    ----- stdout -----

    ----- stderr -----
    ");
    assert_cmd_snapshot!(test.command().args(args).arg("--target-version=py310"), @"
    success: false
    exit_code: 1
    ----- stdout -----
    script.py:6:4: non-pep604-annotation-optional: [*] Use `X | None` for type annotations

    ----- stderr -----
    ");
    Ok(())
}

/// A script's `requires-python` older than the oldest supported version is clamped to that
/// version, and replaces the project's target version. UP006 requires Python 3.9, so it doesn't
/// apply when targeting Python 3.7.
#[test]
fn script_requires_python_older_than_supported() -> Result<()> {
    let test = CliTest::with_file(
        "script.py",
        r"
            # /// script
            # requires-python = '>=3.4'
            # ///
            from typing import List
            x: List[int]
        ",
    )?;
    test.write_file("ruff.toml", "target-version = 'py312'")?;
    let args = ["--preview", "--select=UP006", "script.py"];
    assert_cmd_snapshot!(test.check_command().args(args), @r#"
    success: true
    exit_code: 0
    ----- stdout -----
    All checks passed!

    ----- stderr -----
    warning: The minimum Python version allowed by `requires-python` (3.4) is older than the oldest version supported by Ruff (3.7). Rules that depend on the target version will assume Python 3.7. To silence this warning, set `target-version = "py37"` in the `[tool.ruff]` table of the script metadata in `[TMP]/script.py`.
    "#);

    // An explicit `--target-version` overrides the script's requirement without a warning.
    assert_cmd_snapshot!(test.check_command().args(args).arg("--target-version=py39"), @"
    success: false
    exit_code: 1
    ----- stdout -----
    script.py:6:4: non-pep585-annotation: Use `list` instead of `List` for type annotation
    Found 1 error.
    1 unsafe fix available with `--fix --unsafe-fixes`.

    ----- stderr -----
    ");

    // So does a `target-version` in the script's own `[tool.ruff]` table.
    test.write_file(
        "script.py",
        r"
            # /// script
            # requires-python = '>=3.4'
            # tool.ruff.target-version = 'py37'
            # ///
            from typing import List
            x: List[int]
        ",
    )?;
    assert_cmd_snapshot!(test.check_command().args(args), @"
    success: true
    exit_code: 0
    ----- stdout -----
    All checks passed!

    ----- stderr -----
    ");
    Ok(())
}

#[test]
fn isolated_ignores_script_settings() -> Result<()> {
    let test = CliTest::with_file(
        "script.py",
        r#"
            # /// script
            # requires-python = '>=3.9'
            # tool.ruff.required-version = '>=99'
            # tool.ruff.extend = 'missing.toml'
            # ///
            from typing import Optional
            x: Optional[int]
        "#,
    )?;
    assert_cmd_snapshot!(test.check_command().args(["--preview", "--isolated", "--select", "UP045", "script.py"]), @"
    success: false
    exit_code: 1
    ----- stdout -----
    script.py:8:4: non-pep604-annotation-optional: [*] Use `X | None` for type annotations
    Found 1 error.
    [*] 1 fixable with `--fix`.

    ----- stderr -----
    ");

    test.write_file(
        "script.py",
        r#"
            # /// script
            # invalid TOML
            # ///
        "#,
    )?;
    assert_cmd_snapshot!(test.check_command().args(["--preview", "--isolated", "script.py"]), @"
    success: false
    exit_code: 1
    ----- stdout -----
    script.py:3:11: invalid-script-metadata: key with no value, expected `=`
    Found 1 error.

    ----- stderr -----
    ");

    test.write_file("ruff.toml", "")?;
    assert_cmd_snapshot!(test.check_command().args(["--preview", "--config", "ruff.toml", "script.py"]), @"
    success: false
    exit_code: 1
    ----- stdout -----
    script.py:3:11: invalid-script-metadata: key with no value, expected `=`
    Found 1 error.

    ----- stderr -----
    ");
    Ok(())
}

#[test]
fn script_requires_python_stdin() -> Result<()> {
    let test = CliTest::with_file(
        "ruff.toml",
        r#"
            target-version = 'py39'
            lint.select = ['UP045']
        "#,
    )?;
    assert_cmd_snapshot!(test.check_command().args(["--preview", "--fix", "-"]).pass_stdin(
        indoc! {r#"
            # /// script
            # requires-python = '>=3.10'
            # ///
            from typing import Optional
            x: Optional[int]
        "#}
    ), @"
    success: true
    exit_code: 0
    ----- stdout -----
    # /// script
    # requires-python = '>=3.10'
    # ///
    from typing import Optional
    x: int | None

    ----- stderr -----
    Found 1 error (1 fixed, 0 remaining).
    ");
    Ok(())
}

#[test]
fn script_rule_selectors_from_stdin() -> Result<()> {
    let test = CliTest::new()?;
    assert_cmd_snapshot!(test.check_command().args(["--preview", "-"]).pass_stdin(indoc! {r#"
        # /// script
        # tool.ruff.lint.select = ["RUF999", "blank-line-before-function"]
        # ///
    "#}), @"
    success: true
    exit_code: 0
    ----- stdout -----
    All checks passed!

    ----- stderr -----
    warning: Unknown rule selector `RUF999` in `select` from `-`
    ");
    Ok(())
}

#[test]
fn invalid_script_metadata_stdin() -> Result<()> {
    let test = CliTest::new()?;
    assert_cmd_snapshot!(test.command()
        .args(["check", "--no-cache", "--preview", "--output-format", "full", "--stdin-filename", "script.py", "-"])
        .pass_stdin(indoc! {r#"
            # /// script
            # requires-python = 'invalid'
            # ///
        "#}), @"
    success: false
    exit_code: 1
    ----- stdout -----
    invalid-script-metadata: Failed to parse version: Unexpected end of version specifier, expected operator:
    invalid
    ^^^^^^^
     --> script.py:2:21
      |
    1 | # /// script
    2 | # requires-python = 'invalid'
      |                     ^^^^^^^^^
    3 | # ///
      |

    Found 1 error.

    ----- stderr -----
    ");
    Ok(())
}

/// Test that the linter respects per-file-target-version.
#[test]
fn per_file_target_version_linter() {
    // without per-file-target-version, there should be one UP046 error
    assert_cmd_snapshot!(Command::new(get_cargo_bin(BIN_NAME))
        .args(STDIN_BASE_OPTIONS)
        .args(["--target-version", "py312"])
        .args(["--select", "UP046"]) // only triggers on 3.12+
        .args(["--stdin-filename", "test.py"])
        .arg("--preview")
        .arg("-")
        .pass_stdin(r#"
from typing import Generic, TypeVar

T = TypeVar("T")

class A(Generic[T]):
    var: T
"#),
        @"
    success: false
    exit_code: 1
    ----- stdout -----
    test.py:6:9: non-pep695-generic-class: Generic class `A` uses `Generic` subclass instead of type parameters
    Found 1 error.
    1 unsafe fix available with `--fix --unsafe-fixes`.

    ----- stderr -----
    "
    );

    // with per-file-target-version, there should be no errors because the new generic syntax is
    // unavailable
    assert_cmd_snapshot!(Command::new(get_cargo_bin(BIN_NAME))
        .args(STDIN_BASE_OPTIONS)
        .args(["--target-version", "py312"])
        .args(["--config", r#"per-file-target-version = {"test.py" = "py311"}"#])
        .args(["--select", "UP046"]) // only triggers on 3.12+
        .args(["--stdin-filename", "test.py"])
        .arg("--preview")
        .arg("-")
        .pass_stdin(r#"
from typing import Generic, TypeVar

T = TypeVar("T")

class A(Generic[T]):
    var: T
"#),
        @"
    success: true
    exit_code: 0
    ----- stdout -----
    All checks passed!

    ----- stderr -----
    "
    );
}

#[test]
fn walrus_before_py38() {
    // ok
    assert_cmd_snapshot!(Command::new(get_cargo_bin(BIN_NAME))
        .args(STDIN_BASE_OPTIONS)
        .args(["--stdin-filename", "test.py"])
        .arg("--target-version=py38")
        .arg("-")
        .pass_stdin(r#"if (x := 1): ..."#),
        @"
    success: true
    exit_code: 0
    ----- stdout -----
    All checks passed!

    ----- stderr -----
    "
    );

    // not ok on 3.7 with preview
    assert_cmd_snapshot!(Command::new(get_cargo_bin(BIN_NAME))
        .args(STDIN_BASE_OPTIONS)
        .args(["--stdin-filename", "test.py"])
        .arg("--target-version=py37")
        .arg("-")
        .pass_stdin(r#"if (x := 1): ..."#),
        @"
    success: false
    exit_code: 1
    ----- stdout -----
    test.py:1:5: invalid-syntax: Cannot use named assignment expression (`:=`) on Python 3.7 (syntax was added in Python 3.8)
    Found 1 error.

    ----- stderr -----
    "
    );
}

#[test]
fn match_before_py310() {
    // ok on 3.10
    assert_cmd_snapshot!(Command::new(get_cargo_bin(BIN_NAME))
        .args(STDIN_BASE_OPTIONS)
        .args(["--stdin-filename", "test.py"])
        .arg("--target-version=py310")
        .arg("-")
        .pass_stdin(
            r#"
match 2:
    case 1:
        print("it's one")
"#
        ),
        @"
    success: true
    exit_code: 0
    ----- stdout -----
    All checks passed!

    ----- stderr -----
    "
    );

    // ok on 3.9 without preview
    assert_cmd_snapshot!(Command::new(get_cargo_bin(BIN_NAME))
        .args(STDIN_BASE_OPTIONS)
        .args(["--stdin-filename", "test.py"])
        .arg("--target-version=py39")
        .arg("-")
        .pass_stdin(
            r#"
match 2:
    case 1:
        print("it's one")
"#
        ),
        @"
    success: false
    exit_code: 1
    ----- stdout -----
    test.py:2:1: invalid-syntax: Cannot use `match` statement on Python 3.9 (syntax was added in Python 3.10)
    Found 1 error.

    ----- stderr -----
    "
    );

    // syntax error on 3.9 with preview
    assert_cmd_snapshot!(Command::new(get_cargo_bin(BIN_NAME))
        .args(STDIN_BASE_OPTIONS)
        .args(["--stdin-filename", "test.py"])
        .arg("--target-version=py39")
        .arg("--preview")
        .arg("-")
        .pass_stdin(
            r#"
match 2:
    case 1:
        print("it's one")
"#
        ),
        @"
    success: false
    exit_code: 1
    ----- stdout -----
    test.py:2:1: invalid-syntax: Cannot use `match` statement on Python 3.9 (syntax was added in Python 3.10)
    Found 1 error.

    ----- stderr -----
    "
    );
}

/// Regression test for <https://github.com/astral-sh/ruff/issues/16417>
#[test]
fn cache_syntax_errors() -> Result<()> {
    let fixture = CliTest::with_file("main.py", "match 2:\n    case 1: ...")?;

    let mut cmd = fixture.command();
    // inline STDIN_BASE_OPTIONS to remove --no-cache
    cmd.args(["check", "--output-format", "concise"])
        .arg("--target-version=py39")
        .arg("--preview")
        .arg("--quiet"); // suppress `debug build without --no-cache` warnings

    assert_cmd_snapshot!(
        cmd,
        @"
    success: false
    exit_code: 1
    ----- stdout -----
    main.py:1:1: invalid-syntax: Cannot use `match` statement on Python 3.9 (syntax was added in Python 3.10)

    ----- stderr -----
    "
    );

    // this should *not* be cached, like normal parse errors
    assert_cmd_snapshot!(
        cmd,
        @"
    success: false
    exit_code: 1
    ----- stdout -----
    main.py:1:1: invalid-syntax: Cannot use `match` statement on Python 3.9 (syntax was added in Python 3.10)

    ----- stderr -----
    "
    );

    Ok(())
}

/// Regression test for <https://github.com/astral-sh/ruff/issues/9381> with very helpful
/// reproduction repo here: <https://github.com/lucasfijen/example_ruff_glob_bug>
#[test]
fn cookiecutter_globbing() -> Result<()> {
    // This is a simplified directory structure from the repo linked above. The essence of the
    // problem is this `{{cookiecutter.repo_name}}` directory containing a config file with a glob.
    // The absolute path of the glob contains the glob metacharacters `{{` and `}}` even though the
    // user's glob does not.
    let fixture = CliTest::new()?;

    fixture.write_file(
        "{{cookiecutter.repo_name}}/pyproject.toml",
        r#"tool.ruff.lint.per-file-ignores = { "tests/*" = ["F811"] }"#,
    )?;

    // F811 example from the docs to ensure the glob still works
    fixture.write_file(
        "{{cookiecutter.repo_name}}/tests/maintest.py",
        "import foo\nimport bar\nimport foo",
    )?;

    assert_cmd_snapshot!(fixture
        .check_command()
        .arg("--select=F811"), @"
    success: true
    exit_code: 0
    ----- stdout -----
    All checks passed!

    ----- stderr -----
    ");

    // after removing the config file with the ignore, F811 applies, so the glob worked above
    fs::remove_file(
        fixture
            .root()
            .join("{{cookiecutter.repo_name}}/pyproject.toml"),
    )?;

    assert_cmd_snapshot!(fixture
        .check_command()
        .arg("--select=F811"), @"
    success: false
    exit_code: 1
    ----- stdout -----
    {{cookiecutter.repo_name}}/tests/maintest.py:3:8: F811 [*] Redefinition of unused `foo` from line 1: `foo` redefined here
    Found 1 error.
    [*] 1 fixable with `--fix`.

    ----- stderr -----
    ");

    Ok(())
}

/// Like the test above but exercises the non-absolute path case in `PerFile::new`
#[test]
fn cookiecutter_globbing_no_project_root() -> Result<()> {
    let fixture = CliTest::new()?;

    // Create the nested directory structure
    fs::create_dir(fixture.root().join("{{cookiecutter.repo_name}}"))?;

    assert_cmd_snapshot!(fixture
        .check_command()
        .current_dir(fixture.root().join("{{cookiecutter.repo_name}}"))
        .args(["--extend-per-file-ignores", "generated.py:Q"]), @"
    success: true
    exit_code: 0
    ----- stdout -----
    All checks passed!

    ----- stderr -----
    warning: No Python files found under the given path(s)
    ");

    Ok(())
}

/// Test that semantic syntax errors (1) are emitted, (2) are not cached, (3) don't affect the
/// reporting of normal diagnostics, and (4) are not suppressed by `select = []` (or otherwise
/// disabling all AST-based rules).
#[test]
fn semantic_syntax_errors() -> Result<()> {
    let fixture = CliTest::with_file("main.py", "[(x := 1) for x in foo]")?;
    let contents = "[(x := 1) for x in foo]";

    let mut cmd = fixture.command();
    // inline STDIN_BASE_OPTIONS to remove --no-cache
    cmd.args(["check", "--output-format", "concise"])
        .arg("--preview")
        .arg("--quiet"); // suppress `debug build without --no-cache` warnings

    assert_cmd_snapshot!(
        cmd,
        @"
    success: false
    exit_code: 1
    ----- stdout -----
    main.py:1:3: invalid-syntax: assignment expression cannot rebind comprehension variable
    main.py:1:20: undefined-name: Undefined name `foo`

    ----- stderr -----
    "
    );

    // this should *not* be cached, like normal parse errors
    assert_cmd_snapshot!(
        cmd,
        @"
    success: false
    exit_code: 1
    ----- stdout -----
    main.py:1:3: invalid-syntax: assignment expression cannot rebind comprehension variable
    main.py:1:20: undefined-name: Undefined name `foo`

    ----- stderr -----
    "
    );

    // ensure semantic errors are caught even without AST-based rules selected
    assert_cmd_snapshot!(
        fixture.check_command()
            .args(["--config", "lint.select = []"])
            .arg("--preview")
            .arg("-")
            .pass_stdin(contents),
        @"
    success: false
    exit_code: 1
    ----- stdout -----
    -:1:3: invalid-syntax: assignment expression cannot rebind comprehension variable
    Found 1 error.

    ----- stderr -----
    "
    );

    Ok(())
}

/// Regression test for <https://github.com/astral-sh/ruff/issues/17821>.
///
/// `lint.typing-extensions = false` with Python 3.9 should disable the PYI019 lint because it would
/// try to import `Self` from `typing_extensions`
#[test]
fn combine_typing_extensions_config() {
    let contents = "
from typing import TypeVar
T = TypeVar('T')
class Foo:
    def f(self: T) -> T: ...
";
    assert_cmd_snapshot!(
        Command::new(get_cargo_bin(BIN_NAME))
            .args(STDIN_BASE_OPTIONS)
            .args(["--config", "lint.typing-extensions = false"])
            .arg("--select=PYI019")
            .arg("--target-version=py39")
            .arg("-")
            .pass_stdin(contents),
        @"
    success: true
    exit_code: 0
    ----- stdout -----
    All checks passed!

    ----- stderr -----
    "
    );
}

#[test]
fn prefer_rule_codes_in_output() {
    assert_cmd_snapshot!(
        Command::new(get_cargo_bin(BIN_NAME))
            .args(STDIN_BASE_OPTIONS)
            .args([
                "--preview",
                "--config",
                "output-prefer-rule-codes = true",
                "--select=A001",
                "-",
            ])
            .pass_stdin("print = 1\n"),
        @"
    success: false
    exit_code: 1
    ----- stdout -----
    -:1:1: A001 Variable `print` is shadowing a Python builtin
    Found 1 error.

    ----- stderr -----
    "
    );
}

#[test_case::test_case("concise")]
#[test_case::test_case("full")]
#[test_case::test_case("json")]
#[test_case::test_case("json-lines")]
#[test_case::test_case("junit")]
#[test_case::test_case("grouped")]
#[test_case::test_case("github")]
#[test_case::test_case("gitlab")]
#[test_case::test_case("pylint")]
#[test_case::test_case("rdjson")]
#[test_case::test_case("azure")]
#[test_case::test_case("sarif")]
fn output_format(output_format: &str) -> Result<()> {
    const CONTENT: &str = "\
import os  # F401
x = y      # F821
match 42:  # invalid-syntax
    case _: ...
";

    let fixture = CliTest::with_settings(crate::output_format_settings)?;

    fixture.write_file("input.py", CONTENT)?;

    let snapshot = format!("output_format_{output_format}");

    assert_cmd_snapshot!(
        snapshot,
        fixture.command().args([
            "check",
            "--no-cache",
            "--output-format",
            output_format,
            "--select",
            "F401,F821",
            "--target-version",
            "py39",
            "input.py",
        ])
    );

    Ok(())
}

#[test_case::test_case("concise")]
#[test_case::test_case("full")]
#[test_case::test_case("json")]
#[test_case::test_case("json-lines")]
#[test_case::test_case("junit")]
#[test_case::test_case("grouped")]
#[test_case::test_case("github")]
#[test_case::test_case("gitlab")]
#[test_case::test_case("pylint")]
#[test_case::test_case("rdjson")]
#[test_case::test_case("azure")]
#[test_case::test_case("sarif")]
fn output_format_preview(output_format: &str) -> Result<()> {
    const CONTENT: &str = "\
import os  # F401
x = y      # F821
match 42:  # invalid-syntax
    case _: ...
";

    let fixture = CliTest::with_settings(crate::output_format_settings)?;

    fixture.write_file("input.py", CONTENT)?;

    let snapshot = format!("output_format_preview_{output_format}");

    assert_cmd_snapshot!(
        snapshot,
        fixture.command().args([
            "check",
            "--no-cache",
            "--output-format",
            output_format,
            "--select",
            "F401,F821",
            "--target-version",
            "py39",
            "--preview",
            "input.py",
        ])
    );

    Ok(())
}

#[test_case::test_case("concise"; "concise_show_fixes")]
#[test_case::test_case("full"; "full_show_fixes")]
#[test_case::test_case("grouped"; "grouped_show_fixes")]
fn output_format_show_fixes(output_format: &str) -> Result<()> {
    let fixture = CliTest::with_file("input.py", "import os  # F401")?;
    let snapshot = format!("output_format_show_fixes_{output_format}");

    assert_cmd_snapshot!(
        snapshot,
        fixture.command().args([
            "check",
            "--no-cache",
            "--output-format",
            output_format,
            "--select",
            "F401",
            "--fix",
            "--show-fixes",
            "input.py",
        ])
    );

    Ok(())
}

/// Rule codes in `--statistics` output link to the rule documentation, as they do in the concise
/// and full output formats.
#[test]
fn statistics_hyperlinks() -> Result<()> {
    let fixture = CliTest::with_settings(|_project_dir, mut settings| {
        // Spell out the hyperlink escapes to keep the snapshot readable, filtering them before
        // the fixture rewrites the backslash in their `ESC \` terminators. The colors are absent
        // because test builds enable `colored`'s `no-color` feature; the last filter only keeps
        // stray escapes out of the snapshot if that ever changes.
        settings.add_filter(r"\x1b\]8;;(.+?)\x1b\\", "<link ${1}>");
        settings.add_filter(r"\x1b\]8;;\x1b\\", "</link>");
        settings.add_filter(r"\x1b", "<ESC>");
        settings
    })?;
    fixture.write_file("input.py", "import os as os, math")?;

    assert_cmd_snapshot!(
        fixture
            .command()
            .args([
                "check",
                "--no-cache",
                "--select",
                "F401,PLC0414",
                "--statistics",
                "--color",
                "always",
                "input.py",
            ])
            // Hyperlink support is otherwise detected from the terminal, which varies between
            // local runs and CI.
            .env("FORCE_HYPERLINK", "1"),
        @"
    success: false
    exit_code: 1
    ----- stdout -----
    1	<link https://docs.astral.sh/ruff/rules/unused-import>F401</link>   	[*] unused-import
    1	<link https://docs.astral.sh/ruff/rules/useless-import-alias>PLC0414</link>	[ ] useless-import-alias
    Found 2 errors.
    [*] 1 fixable with `--fix` (1 unsafe fix available with `--fix --unsafe-fixes`).

    ----- stderr -----
    ",
    );

    Ok(())
}

#[test]
fn show_fixes_preview() -> Result<()> {
    let fixture = CliTest::with_file("input.py", "import os  # F401")?;

    assert_cmd_snapshot!(
        fixture.check_command().args([
            "--select",
            "F401",
            "--fix",
            "--show-fixes",
            "--preview",
            "input.py",
        ]),
        @"
    success: true
    exit_code: 0
    ----- stdout -----

    Fixed 1 error:
    - input.py:
        1 × unused-import (F401)

    Found 1 error (1 fixed, 0 remaining).

    ----- stderr -----
    "
    );

    Ok(())
}

#[test]
fn up045_nested_optional_flatten_all() {
    let contents = "\
from typing import Optional
nested_optional: Optional[Optional[Optional[str]]] = None
";

    assert_cmd_snapshot!(
        Command::new(get_cargo_bin(BIN_NAME))
            .args(STDIN_BASE_OPTIONS)
            .args(["--select", "UP045", "--diff", "--target-version", "py312"])
            .arg("-")
            .pass_stdin(contents),
        @"
    success: false
    exit_code: 1
    ----- stdout -----
    @@ -1,2 +1,2 @@
     from typing import Optional
    -nested_optional: Optional[Optional[Optional[str]]] = None
    +nested_optional: str | None = None


    ----- stderr -----
    Would fix 1 error.
    ",
    );
}

#[test]
fn show_fixes_in_full_output_with_preview_enabled() {
    assert_cmd_snapshot!(
        Command::new(get_cargo_bin(BIN_NAME))
            .args(["check", "--no-cache", "--output-format", "full"])
            .args(["--select", "F401"])
            .arg("--preview")
            .arg("-")
            .pass_stdin("import math"),
        @"
    success: false
    exit_code: 1
    ----- stdout -----
    unused-import: [*] `math` imported but unused
     --> -:1:8
      |
    1 | import math
      |        ^^^^
    help: Remove unused import: `math`
      |
      - import math
      |

    Found 1 error.
    [*] 1 fixable with `--fix`.

    ----- stderr -----
    ",
    );
}

#[test]
fn rule_panic_mixed_results_concise() -> Result<()> {
    let fixture = CliTest::new()?;
    fixture.write_file("normal.py", "import os")?;
    fixture.write_file("panic.py", "print('hello, world!')")?;

    assert_cmd_snapshot!(
        fixture.check_command()
            .args(["--select", "RUF9", "--preview"])
            .args(["normal.py", "panic.py"]),
        @"
    success: false
    exit_code: 2
    ----- stdout -----
    normal.py:1:1: preview-test-rule: Hey this is a preview test rule.
    normal.py:1:1: redirected-to-test-rule: Hey this is a test rule that was redirected from another.
    normal.py:1:1: stable-test-rule: Hey this is a stable test rule.
    normal.py:1:1: stable-test-rule-display-only-fix: Hey this is a stable test rule with a display only fix.
    normal.py:1:1: stable-test-rule-safe-fix: [*] Hey this is a stable test rule with a safe fix.
    normal.py:1:1: stable-test-rule-unsafe-fix: Hey this is a stable test rule with an unsafe fix.
    panic.py: panic: Panicked at <location> when checking `[TMP]/panic.py`: `This is a fake panic for testing.`
    Found 7 errors.
    [*] 1 fixable with `--fix` (1 unsafe fix available with `--fix --unsafe-fixes`).

    ----- stderr -----
    error: Panic during linting indicates a bug in Ruff. If you could open an issue at:

    https://github.com/astral-sh/ruff/issues/new?title=%5BLinter%20panic%5D

    ...with the relevant file contents, the `pyproject.toml` settings, and the stack trace above, we'd be very appreciative!
    ");

    Ok(())
}

#[test]
fn rule_panic_mixed_results_full() -> Result<()> {
    let fixture = CliTest::new()?;
    fixture.write_file("normal.py", "import os")?;
    fixture.write_file("panic.py", "print('hello, world!')")?;

    assert_cmd_snapshot!(
        fixture.command()
            .args(["check", "--select", "RUF9", "--preview", "--output-format=full", "--no-cache"])
            .args(["normal.py", "panic.py"]),
        @"
    success: false
    exit_code: 2
    ----- stdout -----
    preview-test-rule: Hey this is a preview test rule.
    --> normal.py:1:1

    redirected-to-test-rule: Hey this is a test rule that was redirected from another.
    --> normal.py:1:1

    stable-test-rule: Hey this is a stable test rule.
    --> normal.py:1:1

    stable-test-rule-display-only-fix: Hey this is a stable test rule with a display only fix.
    --> normal.py:1:1
      |
    1 + # fix from stable-test-rule-display-only-fix
    2 | import os
      |
    note: This suggestion may be incorrect or produce invalid syntax. It requires manual review and cannot be applied automatically

    stable-test-rule-safe-fix: [*] Hey this is a stable test rule with a safe fix.
    --> normal.py:1:1
      |
    1 + # fix from stable-test-rule-safe-fix
    2 | import os
      |

    stable-test-rule-unsafe-fix: Hey this is a stable test rule with an unsafe fix.
    --> normal.py:1:1
      |
    1 + # fix from stable-test-rule-unsafe-fix
    2 | import os
      |
    note: This is an unsafe fix and may change runtime behavior

    panic: Panicked at <location> when checking `[TMP]/panic.py`: `This is a fake panic for testing.`
    --> panic.py:1:1
    info: This indicates a bug in Ruff.
    info: If you could open an issue at https://github.com/astral-sh/ruff/issues/new?title=%5Bpanic%5D, we'd be very appreciative!
    info: run with `RUST_BACKTRACE=1` environment variable to show the full backtrace information

    Found 7 errors.
    [*] 1 fixable with `--fix` (1 unsafe fix available with `--fix --unsafe-fixes`).

    ----- stderr -----
    error: Panic during linting indicates a bug in Ruff. If you could open an issue at:

    https://github.com/astral-sh/ruff/issues/new?title=%5BLinter%20panic%5D

    ...with the relevant file contents, the `pyproject.toml` settings, and the stack trace above, we'd be very appreciative!
    ");

    Ok(())
}

/// Test that the same rule fires across all supported extensions, but not on unsupported files
#[test]
fn supported_file_extensions() -> Result<()> {
    let fixture = CliTest::new()?;

    // Create files of various types
    // text file
    fixture.write_file("src/thing.txt", "hello world\n")?;
    // regular python
    fixture.write_file("src/thing.py", "import os\nprint('hello world')\n")?;
    // python typestub
    fixture.write_file("src/thing.pyi", "import os\nclass foo:\n  ...\n")?;
    // windows gui
    fixture.write_file("src/thing.pyw", "import os\nprint('hello world')\n")?;
    // cython
    fixture.write_file(
        "src/thing.pyx",
        "import os\ncdef int add(int a, int b):\n  return a + b\n",
    )?;
    // notebook
    fixture.write_file(
        "src/thing.ipynb",
        r#"
{
 "cells": [
  {
   "cell_type": "code",
   "execution_count": null,
   "id": "ad6f36d9-4b7d-4562-8d00-f15a0f1fbb6d",
   "metadata": {},
   "outputs": [],
   "source": [
    "import os"
   ]
  }
 ],
 "metadata": {
  "kernelspec": {
   "display_name": "Python 3 (ipykernel)",
   "language": "python",
   "name": "python3"
  },
  "language_info": {
   "codemirror_mode": {
    "name": "ipython",
    "version": 3
   },
   "file_extension": ".py",
   "mimetype": "text/x-python",
   "name": "python",
   "nbconvert_exporter": "python",
   "pygments_lexer": "ipython3",
   "version": "3.12.0"
  }
 },
 "nbformat": 4,
 "nbformat_minor": 5
}
"#,
    )?;

    assert_cmd_snapshot!(
        fixture.check_command()
            .args(["--select", "F401"])
            .arg("src"),
        @"
    success: false
    exit_code: 1
    ----- stdout -----
    src/thing.ipynb:cell 1:1:8: F401 [*] `os` imported but unused
    src/thing.py:1:8: F401 [*] `os` imported but unused
    src/thing.pyi:1:8: F401 [*] `os` imported but unused
    Found 3 errors.
    [*] 3 fixable with `--fix`.

    ----- stderr -----
    ");
    Ok(())
}

/// Test that the same rule fires across all supported extensions, but not on unsupported files
#[test]
fn supported_file_extensions_preview_enabled() -> Result<()> {
    let fixture = CliTest::new()?;

    // Create files of various types
    // text file
    fixture.write_file("src/thing.txt", "hello world\n")?;
    // regular python
    fixture.write_file("src/thing.py", "import os\nprint('hello world')\n")?;
    // python typestub
    fixture.write_file("src/thing.pyi", "import os\nclass foo:\n  ...\n")?;
    // windows gui
    fixture.write_file("src/thing.pyw", "import os\nprint('hello world')\n")?;
    // cython
    fixture.write_file(
        "src/thing.pyx",
        "import os\ncdef int add(int a, int b):\n  return a + b\n",
    )?;
    // notebook
    fixture.write_file(
        "src/thing.ipynb",
        r#"
{
 "cells": [
  {
   "cell_type": "code",
   "execution_count": null,
   "id": "ad6f36d9-4b7d-4562-8d00-f15a0f1fbb6d",
   "metadata": {},
   "outputs": [],
   "source": [
    "import os"
   ]
  }
 ],
 "metadata": {
  "kernelspec": {
   "display_name": "Python 3 (ipykernel)",
   "language": "python",
   "name": "python3"
  },
  "language_info": {
   "codemirror_mode": {
    "name": "ipython",
    "version": 3
   },
   "file_extension": ".py",
   "mimetype": "text/x-python",
   "name": "python",
   "nbconvert_exporter": "python",
   "pygments_lexer": "ipython3",
   "version": "3.12.0"
  }
 },
 "nbformat": 4,
 "nbformat_minor": 5
}
"#,
    )?;

    assert_cmd_snapshot!(
        fixture.check_command()
            .args(["--select", "F401", "--preview"])
            .arg("src"),
        @"
    success: false
    exit_code: 1
    ----- stdout -----
    src/thing.ipynb:cell 1:1:8: unused-import: [*] `os` imported but unused
    src/thing.py:1:8: unused-import: [*] `os` imported but unused
    src/thing.pyi:1:8: unused-import: [*] `os` imported but unused
    src/thing.pyw:1:8: unused-import: [*] `os` imported but unused
    Found 4 errors.
    [*] 4 fixable with `--fix`.

    ----- stderr -----
    ");
    Ok(())
}

#[test]
fn default_rules() -> Result<()> {
    let test = CliTest::with_settings(|_path, mut settings| {
        settings.add_filter(r"(?s).*(linter\.rules\.enabled[^]]+]).*", "$1");
        settings
    })?;

    test.write_file("try.py", "1")?;

    assert_cmd_snapshot!(
        test.check_command().arg("--show-settings"),
        @"
    linter.rules.enabled = [
    	sys-version-slice3 (YTT101),
    	sys-version2 (YTT102),
    	sys-version-cmp-str3 (YTT103),
    	sys-version-info0-eq3 (YTT201),
    	six-py3 (YTT202),
    	sys-version-info1-cmp-int (YTT203),
    	sys-version-info-minor-cmp-int (YTT204),
    	sys-version0 (YTT301),
    	sys-version-cmp-str10 (YTT302),
    	sys-version-slice1 (YTT303),
    	cancel-scope-no-checkpoint (ASYNC100),
    	trio-call-not-awaited (ASYNC105),
    	async-zero-sleep (ASYNC115),
    	long-sleep-not-forever (ASYNC116),
    	blocking-http-call-in-async-function (ASYNC210),
    	create-subprocess-in-async-function (ASYNC220),
    	run-process-in-async-function (ASYNC221),
    	wait-for-process-in-async-function (ASYNC222),
    	blocking-open-call-in-async-function (ASYNC230),
    	blocking-sleep-in-async-function (ASYNC251),
    	exec (S102),
    	try-except-pass (S110),
    	try-except-continue (S112),
    	catch-exception-or-base-exception (BLE001),
    	unary-prefix-increment-decrement (B002),
    	assignment-to-os-environ (B003),
    	unreliable-callable-check (B004),
    	strip-with-duplicate-characters (B005),
    	mutable-parameter-default (B006),
    	function-call-in-parameter-default (B008),
    	getattr-with-constant (B009),
    	setattr-with-constant (B010),
    	jump-statement-in-finally (B012),
    	redundant-tuple-in-exception-handler (B013),
    	duplicate-handler-exception (B014),
    	useless-comparison (B015),
    	raise-literal (B016),
    	assert-raises-exception-or-base-exception (B017),
    	useless-expression (B018),
    	cached-instance-method (B019),
    	loop-variable-overrides-iterator (B020),
    	f-string-docstring (B021),
    	useless-contextlib-suppress (B022),
    	function-uses-loop-variable (B023),
    	duplicate-try-block-exception (B025),
    	star-arg-after-keyword (B026),
    	except-with-empty-tuple (B029),
    	except-with-non-exception-classes (B030),
    	reuse-of-groupby-generator (B031),
    	unintentional-type-annotation (B032),
    	duplicate-value (B033),
    	static-key-dict-comprehension (B035),
    	mutable-contextvar-default (B039),
    	unnecessary-generator-list (C400),
    	unnecessary-generator-set (C401),
    	unnecessary-generator-dict (C402),
    	unnecessary-list-comprehension-set (C403),
    	unnecessary-list-comprehension-dict (C404),
    	unnecessary-literal-set (C405),
    	unnecessary-literal-dict (C406),
    	unnecessary-collection-call (C408),
    	unnecessary-literal-within-tuple-call (C409),
    	unnecessary-literal-within-list-call (C410),
    	unnecessary-list-call (C411),
    	unnecessary-list-call-around-sorted (C413),
    	unnecessary-double-cast-or-process (C414),
    	unnecessary-subscript-reversal (C415),
    	unnecessary-map (C417),
    	unnecessary-literal-within-dict-call (C418),
    	unnecessary-comprehension-in-any-or-all (C419),
    	call-datetime-today (DTZ002),
    	call-datetime-utcnow (DTZ003),
    	call-datetime-utcfromtimestamp (DTZ004),
    	debugger (T100),
    	non-executable-file-with-shebang (EXE001),
    	executable-file-without-shebang (EXE002),
    	shebang-leading-whitespace (EXE004),
    	shebang-not-first-line (EXE005),
    	future-rewritable-type-annotation (FA100),
    	future-required-type-annotation (FA102),
    	f-string-in-gettext-call (INT001),
    	str-format-in-gettext-call (INT002),
    	printf-in-gettext-call (INT003),
    	implicit-string-concatenation-in-collection-literal (ISC004),
    	direct-logger-instantiation (LOG001),
    	file-path-as-logger-name (LOG002),
    	logging-warn-constant (LOG009),
    	logging-exc-info-outside-except-handler (LOG014),
    	root-logger-call (LOG015),
    	logging-warn (G010),
    	logging-extra-attr-clash (G101),
    	logging-error-with-exc-info (G201),
    	logging-redundant-exc-info (G202),
    	unnecessary-placeholder (PIE790),
    	duplicate-class-field-definition (PIE794),
    	non-unique-enums (PIE796),
    	unnecessary-spread (PIE800),
    	unnecessary-dict-kwargs (PIE804),
    	reimplemented-container-builtin (PIE807),
    	unnecessary-range-start (PIE808),
    	multiple-starts-ends-with (PIE810),
    	public-type-var-in-stub (PYI001),
    	complex-if-statement-in-stub (PYI002),
    	unrecognized-version-info-check-in-stub (PYI003),
    	patch-version-comparison-in-stub (PYI004),
    	wrong-tuple-length-version-comparison-in-stub (PYI005),
    	bad-version-info-comparison (PYI006),
    	unrecognized-platform-check-in-stub (PYI007),
    	unrecognized-platform-name-in-stub (PYI008),
    	pass-statement-stub-body (PYI009),
    	non-empty-stub-body (PYI010),
    	pass-in-stub-class-body (PYI012),
    	ellipsis-in-non-empty-class-body (PYI013),
    	assignment-default-in-stub (PYI015),
    	duplicate-union-member (PYI016),
    	complex-assignment-in-stub (PYI017),
    	unused-private-type-var (PYI018),
    	custom-type-var-for-self (PYI019),
    	quoted-annotation-in-stub (PYI020),
    	unaliased-collections-abc-set-import (PYI025),
    	unannotated-type-alias-in-stub (PYI026),
    	str-or-repr-defined-in-stub (PYI029),
    	unnecessary-literal-union (PYI030),
    	any-eq-ne-annotation (PYI032),
    	legacy-type-comment (PYI033),
    	non-self-return-type (PYI034),
    	unassigned-special-variable-in-stub (PYI035),
    	bad-exit-annotation (PYI036),
    	redundant-numeric-union (PYI041),
    	snake-case-type-alias (PYI042),
    	t-suffixed-type-alias (PYI043),
    	future-annotations-in-stub (PYI044),
    	iter-method-return-iterable (PYI045),
    	unused-private-protocol (PYI046),
    	unused-private-type-alias (PYI047),
    	stub-body-multiple-statements (PYI048),
    	unused-private-typed-dict (PYI049),
    	parameter-annotated-with-no-return (PYI050),
    	unannotated-assignment-in-stub (PYI052),
    	unnecessary-type-union (PYI055),
    	deprecated-byte-string-type (PYI057),
    	iter-method-with-generator-return-annotation (PYI058),
    	generic-not-last-base-class (PYI059),
    	redundant-none-literal (PYI061),
    	duplicate-literal-member (PYI062),
    	pep484-style-positional-only-parameter (PYI063),
    	redundant-final-literal (PYI064),
    	bad-version-info-order (PYI066),
    	pytest-raises-without-exception (PT010),
    	pytest-duplicate-parametrize-test-cases (PT014),
    	pytest-deprecated-yield-fixture (PT020),
    	pytest-erroneous-use-fixtures-on-fixture (PT025),
    	pytest-use-fixtures-without-arguments (PT026),
    	pytest-warns-with-multiple-statements (PT031),
    	unnecessary-return-none (RET501),
    	duplicate-isinstance-call (SIM101),
    	collapsible-if (SIM102),
    	needless-bool (SIM103),
    	return-in-try-except-finally (SIM107),
    	manual-loop-counter (SIM113),
    	if-with-identical-branches (SIM114),
    	open-file-without-context-manager (SIM115),
    	multiple-with-statements (SIM117),
    	in-dict-keys (SIM118),
    	negate-equal-op (SIM201),
    	negate-not-equal-op (SIM202),
    	double-negation (SIM208),
    	if-expr-with-true-false (SIM210),
    	if-expr-with-false-true (SIM211),
    	expr-and-not-expr (SIM220),
    	expr-or-not-expr (SIM221),
    	expr-or-true (SIM222),
    	expr-and-false (SIM223),
    	if-else-block-instead-of-dict-get (SIM401),
    	split-static-string (SIM905),
    	zip-dict-keys-and-values (SIM911),
    	runtime-import-in-type-checking-block (TC004),
    	empty-type-checking-block (TC005),
    	unquoted-type-alias (TC007),
    	runtime-string-union (TC010),
    	py-path (PTH124),
    	invalid-pathlib-with-suffix (PTH210),
    	unnecessary-str-join (FLY002),
    	unsorted-imports (I001),
    	invalid-module-name (N999),
    	unnecessary-list-cast (PERF101),
    	incorrect-dict-iterator (PERF102),
    	manual-list-copy (PERF402),
    	bare-except (E722),
    	io-error (E902),
    	invalid-escape-sequence (W605),
    	empty-docstring (D419),
    	unused-import (F401),
    	import-shadowed-by-loop-var (F402),
    	late-future-import (F404),
    	non-module-level-star-import (F406),
    	future-feature-not-defined (F407),
    	percent-format-invalid-syntax (F501),
    	percent-format-expected-mapping (F502),
    	percent-format-expected-sequence (F503),
    	percent-format-unused-named-arguments (F504),
    	percent-format-missing-argument (F505),
    	percent-format-mixed-positional-and-named (F506),
    	percent-format-positional-count-mismatch (F507),
    	percent-format-star-requires-sequence (F508),
    	percent-format-unsupported-format-character (F509),
    	str-format-invalid-syntax (F521),
    	str-format-unused-keyword-arguments (F522),
    	str-format-unused-positional-arguments (F523),
    	str-format-missing-arguments (F524),
    	str-format-mixed-placeholder-numbering (F525),
    	f-string-missing-placeholders (F541),
    	multi-value-repeated-key-literal (F601),
    	multi-value-repeated-key-variable (F602),
    	expressions-in-star-assignment (F621),
    	multiple-starred-expressions (F622),
    	assert-tuple (F631),
    	is-literal (F632),
    	invalid-print-syntax (F633),
    	if-tuple (F634),
    	break-outside-loop (F701),
    	continue-outside-loop (F702),
    	yield-outside-function (F704),
    	return-outside-function (F706),
    	default-except-not-last (F707),
    	redefined-while-unused (F811),
    	undefined-name (F821),
    	undefined-export (F822),
    	undefined-local (F823),
    	unused-variable (F841),
    	unused-annotation (F842),
    	raise-not-implemented (F901),
    	invalid-mock-access (PGH005),
    	type-name-incorrect-variance (PLC0105),
    	type-bivariance (PLC0131),
    	type-param-name-mismatch (PLC0132),
    	single-string-slots (PLC0205),
    	dict-index-missing-items (PLC0206),
    	iteration-over-set (PLC0208),
    	useless-import-alias (PLC0414),
    	unnecessary-direct-lambda-call (PLC3002),
    	yield-in-init (PLE0100),
    	return-in-init (PLE0101),
    	nonlocal-and-global (PLE0115),
    	continue-in-finally (PLE0116),
    	nonlocal-without-binding (PLE0117),
    	load-before-global-declaration (PLE0118),
    	invalid-length-return-type (PLE0303),
    	invalid-bool-return-type (PLE0304),
    	invalid-index-return-type (PLE0305),
    	invalid-str-return-type (PLE0307),
    	invalid-bytes-return-type (PLE0308),
    	invalid-hash-return-type (PLE0309),
    	invalid-all-object (PLE0604),
    	invalid-all-format (PLE0605),
    	potential-index-error (PLE0643),
    	misplaced-bare-raise (PLE0704),
    	repeated-keyword-argument (PLE1132),
    	await-outside-async (PLE1142),
    	logging-too-many-arguments (PLE1205),
    	logging-too-few-arguments (PLE1206),
    	bad-string-format-character (PLE1300),
    	bad-string-format-type (PLE1307),
    	bad-str-strip-call (PLE1310),
    	invalid-getenv-key (PLE1507),
    	singledispatch-method (PLE1519),
    	singledispatchmethod-function (PLE1520),
    	yield-from-in-async-function (PLE1700),
    	bidirectional-unicode (PLE2502),
    	unescaped-backspace-character (PLE2510),
    	unescaped-substitute-character (PLE2512),
    	unescaped-escape-character (PLE2513),
    	unescaped-null-character (PLE2514),
    	unescaped-zero-width-space-character (PLE2515),
    	comparison-with-itself (PLR0124),
    	comparison-of-constant (PLR0133),
    	property-with-parameters (PLR0206),
    	manual-from-import (PLR0402),
    	redefined-parameter-from-local (PLR1704),
    	raise-stop-iteration-in-generator (PLR1708),
    	useless-return (PLR1711),
    	boolean-chained-comparison (PLR1716),
    	sys-exit-alias (PLR1722),
    	if-stmt-min-max (PLR1730),
    	unnecessary-dict-index-lookup (PLR1733),
    	unnecessary-list-index-lookup (PLR1736),
    	empty-comment (PLR2044),
    	useless-else-on-loop (PLW0120),
    	self-assigning-variable (PLW0127),
    	redeclared-assigned-name (PLW0128),
    	assert-string-literal (PLW0129),
    	named-expr-without-context (PLW0131),
    	useless-exception-statement (PLW0133),
    	nan-comparison (PLW0177),
    	bad-staticmethod-parameter (PLW0211),
    	super-without-brackets (PLW0245),
    	import-self (PLW0406),
    	global-variable-not-assigned (PLW0602),
    	global-at-module-level (PLW0604),
    	self-or-cls-assignment (PLW0642),
    	binary-op-exception (PLW0711),
    	bad-open-mode (PLW1501),
    	shallow-copy-environ (PLW1507),
    	invalid-envvar-default (PLW1508),
    	subprocess-popen-preexec-fn (PLW1509),
    	subprocess-run-without-check (PLW1510),
    	useless-with-lock (PLW2101),
    	useless-metaclass-type (UP001),
    	type-of-primitive (UP003),
    	useless-object-inheritance (UP004),
    	deprecated-unittest-alias (UP005),
    	non-pep585-annotation (UP006),
    	non-pep604-annotation-union (UP007),
    	redundant-super-arguments (UP008),
    	utf8-encoding-declaration (UP009),
    	unnecessary-future-import (UP010),
    	lru-cache-call-without-arguments (UP011),
    	unnecessary-encode-utf8 (UP012),
    	functional-named-tuple (UP014),
    	datetime-timezone-utc (UP017),
    	unnecessary-literal-constructor (UP018),
    	typing-text-str-alias (UP019),
    	open-alias (UP020),
    	subprocess-run-with-universal-newlines (UP021),
    	subprocess-run-with-piped-stdout-and-stderr (UP022),
    	deprecated-c-element-tree (UP023),
    	os-error-alias (UP024),
    	unicode-kind-prefix (UP025),
    	deprecated-mock-import (UP026),
    	yield-in-for-loop (UP028),
    	unnecessary-builtin-import (UP029),
    	unnecessary-positional-str-format-indices (UP030),
    	printf-string-formatting (UP031),
    	str-format (UP032),
    	lru-cache-with-maxsize-none (UP033),
    	extraneous-parentheses (UP034),
    	deprecated-import (UP035),
    	outdated-version-block (UP036),
    	quoted-annotation (UP037),
    	unnecessary-class-parentheses (UP039),
    	non-pep695-type-alias (UP040),
    	timeout-error-alias (UP041),
    	unnecessary-default-type-arguments (UP043),
    	non-pep646-unpack (UP044),
    	non-pep604-annotation-optional (UP045),
    	non-pep695-generic-class (UP046),
    	non-pep695-generic-function (UP047),
    	private-type-parameter (UP049),
    	useless-class-metaclass-type (UP050),
    	print-empty-string (FURB105),
    	for-loop-writes (FURB122),
    	readlines-in-for (FURB129),
    	check-and-remove-from-set (FURB132),
    	if-expr-min-max (FURB136),
    	verbose-decimal-constructor (FURB157),
    	bit-count (FURB161),
    	fromisoformat-replace-z (FURB162),
    	redundant-log-base (FURB163),
    	int-on-sliced-str (FURB166),
    	regex-flag-alias (FURB167),
    	isinstance-type-none (FURB168),
    	type-none-comparison (FURB169),
    	implicit-cwd (FURB177),
    	hashlib-digest-hex (FURB181),
    	slice-to-remove-prefix-or-suffix (FURB188),
    	sorted-min-max (FURB192),
    	zip-instead-of-pairwise (RUF007),
    	mutable-dataclass-field-default (RUF008),
    	function-call-in-dataclass-field-default (RUF009),
    	explicit-f-string-type-conversion (RUF010),
    	mutable-class-default (RUF012),
    	implicit-optional (RUF013),
    	unnecessary-iterable-allocation-for-first-element (RUF015),
    	invalid-index-type (RUF016),
    	quadratic-list-summation (RUF017),
    	assignment-in-assert (RUF018),
    	unnecessary-key-check (RUF019),
    	never-union (RUF020),
    	unsorted-dunder-all (RUF022),
    	unsorted-dunder-slots (RUF023),
    	mutable-fromkeys-value (RUF024),
    	default-factory-kwarg (RUF026),
    	invalid-formatter-suppression-comment (RUF028),
    	assert-with-print-message (RUF030),
    	decimal-from-float-literal (RUF032),
    	post-init-default (RUF033),
    	if-expr-with-identical-branches (RUF034),
    	non-string-literal-as-assert-message (RUF040),
    	unnecessary-nested-literal (RUF041),
    	unnecessary-cast-to-int (RUF046),
    	map-int-version-parsing (RUF048),
    	dataclass-enum (RUF049),
    	if-key-in-dict-del (RUF051),
    	class-with-mixed-type-vars (RUF053),
    	unnecessary-round (RUF057),
    	starmap-zip (RUF058),
    	unused-unpacked-variable (RUF059),
    	access-annotations-from-class-dict (RUF063),
    	duplicate-entry-in-dunder-all (RUF068),
    	unused-suppression-comment (RUF100),
    	renamed-rule-in-suppression-comment (RUF101),
    	invalid-pyproject-toml (RUF200),
    	raise-exception-or-base-exception (TRY002),
    	type-check-without-type-error (TRY004),
    	verbose-raise (TRY201),
    	useless-try-except (TRY203),
    	redundant-exception-in-logging-message (TRY401),
    ]
    ",
    );
    Ok(())
}

#[test]
fn ruff_toml_is_linted() -> Result<()> {
    let test = CliTest::with_file("ruff.toml", r#"lint.select = ["F401"]"#)?;

    assert_cmd_snapshot!(
        test.command().args([
            "check",
            "--no-cache",
            "--isolated",
            "--preview",
            "--select",
            "RUF201",
        ]),
        @r#"
    success: false
    exit_code: 1
    ----- stdout -----
    rule-codes-in-selectors: [*] Rule code used instead of name in `lint.select`
     --> ruff.toml:1:17
      |
    1 | lint.select = ["F401"]
      |                 ^^^^
    help: Replace rule code with `unused-import`
      |
      - lint.select = ["F401"]
    1 + lint.select = ["unused-import"]
      |

    Found 1 error.
    [*] 1 fixable with `--fix`.

    ----- stderr -----
    "#,
    );

    Ok(())
}

#[test]
fn fix_redirected_selectors_with_rule_names() -> Result<()> {
    let test = CliTest::with_file("ruff.toml", "lint.select = ['TCH002', 'TCH']\n")?;

    assert_cmd_snapshot!(
        test.check_command()
            .args(["--preview", "--extend-select", "RUF201,RUF202", "--diff", "ruff.toml"]),
        @"
    success: false
    exit_code: 1
    ----- stdout -----
    --- ruff.toml
    +++ ruff.toml
    @@ -1 +1 @@
    -lint.select = ['TCH002', 'TCH']
    +lint.select = ['typing-only-third-party-import', 'TC']

    Would fix 3 errors.

    ----- stderr -----
    "
    );

    Ok(())
}

#[test]
fn script_rule_selectors() -> Result<()> {
    let test = CliTest::with_file(
        "script.py",
        r#"
            # /// script
            # [tool.ruff.lint]
            # extend-select = ["renamed-rule", "rule-codes-in-selectors"]
            # select = ["TCH", "F401"]
            # ///
            print("hello")
        "#,
    )?;

    assert_cmd_snapshot!(
        test.check_command()
            .args(["--preview", "script.py"]),
        @"
    success: false
    exit_code: 1
    ----- stdout -----
    script.py:5:14: renamed-rule: [*] Rule selector `TCH` redirects to `TC` in `lint.select`
    script.py:5:21: rule-codes-in-selectors: [*] Rule code used instead of name in `lint.select`
    Found 2 errors.
    [*] 2 fixable with `--fix`.

    ----- stderr -----
    "
    );

    assert_cmd_snapshot!(
        test.check_command()
            .args(["--preview", "--diff", "script.py"]),
        @r#"
    success: false
    exit_code: 1
    ----- stdout -----
    --- script.py
    +++ script.py
    @@ -2,6 +2,6 @@
     # /// script
     # [tool.ruff.lint]
     # extend-select = ["renamed-rule", "rule-codes-in-selectors"]
    -# select = ["TCH", "F401"]
    +# select = ["TC", "unused-import"]
     # ///
     print("hello")

    Would fix 2 errors.

    ----- stderr -----
    "#
    );

    Ok(())
}
