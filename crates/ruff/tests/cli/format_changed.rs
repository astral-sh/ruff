use std::path::Path;
use std::process::Command;

use anyhow::{Context, Result};
use insta_cmd::get_cargo_bin;

use super::{BIN_NAME, CliTest};

fn git(root: &Path, args: &[&str]) -> Result<()> {
    let output = Command::new("git")
        .current_dir(root)
        .args(args)
        .output()
        .context("Failed to run git")?;
    anyhow::ensure!(
        output.status.success(),
        "git {args:?} failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    Ok(())
}

fn init_repo(root: &Path) -> Result<()> {
    git(root, &["init", "-q"])
}

fn commit(root: &Path, message: &str) -> Result<()> {
    git(root, &["add", "-A"])?;
    git(
        root,
        &[
            "-c",
            "user.name=Ruff Test",
            "-c",
            "user.email=ruff@example.com",
            "-c",
            "commit.gpgsign=false",
            "commit",
            "-q",
            "-m",
            message,
        ],
    )
}

fn ruff_format(test: &CliTest, args: &[&str]) -> Result<std::process::Output> {
    Ok(Command::new(get_cargo_bin(BIN_NAME))
        .current_dir(test.root())
        .arg("--isolated")
        .arg("format")
        .args(args)
        .output()?)
}

fn ruff_format_project(test: &CliTest, args: &[&str]) -> Result<std::process::Output> {
    Ok(Command::new(get_cargo_bin(BIN_NAME))
        .current_dir(test.root())
        .arg("format")
        .args(args)
        .output()?)
}

#[test]
fn formats_only_changed_lines() -> Result<()> {
    let test = CliTest::new()?;
    test.write_file("test.py", "untouched=[1,2]\nchanged = 1\n")?;
    init_repo(test.root())?;
    commit(test.root(), "initial")?;

    test.write_file("test.py", "untouched=[1,2]\nchanged=2\n")?;

    let output = ruff_format(&test, &["--changed"])?;
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(test.read_file("test.py")?, "untouched=[1,2]\nchanged = 2\n");
    Ok(())
}

#[test]
fn formats_multiple_hunks_in_one_file() -> Result<()> {
    let test = CliTest::new()?;
    test.write_file("test.py", "a = 1\nb = 2\nc=[3,4]\nd = 4\ne = 5\n")?;
    init_repo(test.root())?;
    commit(test.root(), "initial")?;

    test.write_file("test.py", "a=1\nb = 2\nc=[3,4]\nd = 4\ne=5\n")?;

    let output = ruff_format(&test, &["--changed"])?;
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(
        test.read_file("test.py")?,
        "a = 1\nb = 2\nc=[3,4]\nd = 4\ne = 5\n"
    );
    Ok(())
}

#[test]
fn check_and_diff_do_not_write() -> Result<()> {
    let test = CliTest::new()?;
    test.write_file("test.py", "untouched=[1,2]\nchanged = 1\n")?;
    init_repo(test.root())?;
    commit(test.root(), "initial")?;

    test.write_file("test.py", "untouched=[1,2]\nchanged=2\n")?;

    let check = ruff_format(&test, &["--changed", "--check"])?;
    assert_eq!(check.status.code(), Some(1));
    assert_eq!(test.read_file("test.py")?, "untouched=[1,2]\nchanged=2\n");

    let diff = ruff_format(&test, &["--changed", "--diff"])?;
    assert_eq!(diff.status.code(), Some(1));
    let stdout = String::from_utf8_lossy(&diff.stdout);
    assert!(stdout.contains("-changed=2"), "{stdout}");
    assert!(stdout.contains("+changed = 2"), "{stdout}");
    assert!(!stdout.contains("-untouched"), "{stdout}");
    assert!(!stdout.contains("+untouched"), "{stdout}");
    assert_eq!(test.read_file("test.py")?, "untouched=[1,2]\nchanged=2\n");
    Ok(())
}

#[test]
fn deletion_only_change_is_ignored() -> Result<()> {
    let test = CliTest::new()?;
    test.write_file("test.py", "untouched=[1,2]\nremoved = 1\nkept = 2\n")?;
    init_repo(test.root())?;
    commit(test.root(), "initial")?;

    test.write_file("test.py", "untouched=[1,2]\nkept = 2\n")?;

    let output = ruff_format(&test, &["--changed"])?;
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(test.read_file("test.py")?, "untouched=[1,2]\nkept = 2\n");
    Ok(())
}

#[test]
fn formats_changed_file_with_space_in_name() -> Result<()> {
    let test = CliTest::new()?;
    test.write_file("my file.py", "unchanged=[1,2]\n")?;
    init_repo(test.root())?;
    commit(test.root(), "initial")?;

    test.write_file("my file.py", "unchanged=[1,2]\nchanged=2\n")?;

    let output = ruff_format(&test, &["--changed"])?;
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(
        test.read_file("my file.py")?,
        "unchanged=[1,2]\nchanged = 2\n"
    );
    Ok(())
}

#[test]
fn formats_changed_lines_relative_to_revision() -> Result<()> {
    let test = CliTest::new()?;
    test.write_file("test.py", "untouched=[1,2]\nchanged = 1\n")?;
    init_repo(test.root())?;
    commit(test.root(), "initial")?;

    test.write_file("test.py", "untouched=[1,2]\nchanged=2\n")?;
    commit(test.root(), "second")?;

    let output = ruff_format(&test, &["--changed", "HEAD~1"])?;
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(test.read_file("test.py")?, "untouched=[1,2]\nchanged = 2\n");
    Ok(())
}

#[test]
fn respects_file_discovery_settings() -> Result<()> {
    let test = CliTest::new()?;
    test.write_file(".gitignore", "ignored.py\n")?;
    test.write_file("ruff.toml", "[format]\nexclude = [\"excluded.py\"]\n")?;
    test.write_file("ok.py", "x = [1, 2]\n")?;
    test.write_file("excluded.py", "x = [1, 2]\n")?;
    test.write_file("ignored.py", "x = [1, 2]\n")?;
    test.write_file("note.txt", "x = [1, 2]\n")?;
    init_repo(test.root())?;
    git(test.root(), &["add", "-f", "ignored.py"])?;
    commit(test.root(), "initial")?;

    for file in ["ok.py", "excluded.py", "ignored.py", "note.txt"] {
        test.write_file(file, "x=[1, 3]\n")?;
    }

    let output = ruff_format_project(&test, &["--changed", "--check"])?;
    assert_eq!(output.status.code(), Some(1));
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("ok.py"), "{stdout}");
    for path in ["excluded.py", "ignored.py", "note.txt"] {
        assert!(!stdout.contains(path), "{stdout}");
    }

    let output = ruff_format_project(&test, &["--changed", "--check", "--no-respect-gitignore"])?;
    assert_eq!(output.status.code(), Some(1));
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("ignored.py"), "{stdout}");
    assert!(!stdout.contains("excluded.py"), "{stdout}");
    assert!(!stdout.contains("note.txt"), "{stdout}");
    Ok(())
}

#[test]
fn extension_mapping_applies_to_changed_files() -> Result<()> {
    let test = CliTest::new()?;
    test.write_file("script.ipy", "x = [1, 2]\n")?;
    init_repo(test.root())?;
    commit(test.root(), "initial")?;

    test.write_file("script.ipy", "x=[1, 3]\n")?;

    let output = ruff_format(&test, &["--changed", "--check"])?;
    assert_eq!(output.status.code(), Some(0));

    let output = ruff_format(
        &test,
        &["--changed", "--check", "--extension", "ipy:python"],
    )?;
    assert_eq!(output.status.code(), Some(1));
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("script.ipy"), "{stdout}");
    Ok(())
}

#[test]
fn rejects_range_and_stdin() -> Result<()> {
    let test = CliTest::new()?;

    let output = ruff_format(&test, &["--changed", "--range=1"])?;
    assert!(!output.status.success());
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("cannot be used with"), "{stderr}");

    let output = ruff_format(&test, &["--changed", "--stdin-filename", "test.py"])?;
    assert!(!output.status.success());
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("standard input"), "{stderr}");
    Ok(())
}

#[test]
fn fails_with_file_paths() -> Result<()> {
    let test = CliTest::new()?;
    test.write_file("test.py", "x=1\n")?;
    init_repo(test.root())?;
    commit(test.root(), "initial")?;

    let output = ruff_format(&test, &["--changed", "--", "test.py"])?;
    assert!(!output.status.success());
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("file paths"), "{stderr}");
    Ok(())
}

#[test]
fn fails_outside_git_repository() -> Result<()> {
    let test = CliTest::new()?;
    test.write_file("test.py", "x=1\n")?;

    let output = ruff_format(&test, &["--changed"])?;
    assert!(!output.status.success());
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("Git"), "{stderr}");
    Ok(())
}

#[test]
fn fails_if_git_executable_is_missing() -> Result<()> {
    let test = CliTest::new()?;
    test.write_file("test.py", "untouched=[1,2]\nchanged = 1\n")?;
    init_repo(test.root())?;
    commit(test.root(), "initial")?;

    test.write_file("test.py", "untouched=[1,2]\nchanged=2\n")?;

    let binary = test
        .root()
        .join("missing-git")
        .to_string_lossy()
        .into_owned();
    let output = ruff_format(&test, &["--changed", "--git-executable", &binary])?;
    assert!(!output.status.success());
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("missing-git"), "{stderr}");
    assert_eq!(test.read_file("test.py")?, "untouched=[1,2]\nchanged=2\n");
    Ok(())
}

#[test]
fn help_mentions_trusted_workspace() -> Result<()> {
    let test = CliTest::new()?;

    let output = ruff_format(&test, &["--help"])?;
    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    let help = stdout.split_whitespace().collect::<Vec<_>>().join(" ");
    assert!(
        help.contains(
            "Like running `git` directly, it should only be used in workspaces and on code that you trust"
        ),
        "{stdout}"
    );
    Ok(())
}
