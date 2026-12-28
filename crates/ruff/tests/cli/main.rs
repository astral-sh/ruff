//! Test fixture utilities for ruff CLI tests
//!
//! The core concept is borrowed from ty/tests/cli/main.rs and can be extended
//! with more functionality from there in the future if needed.

#![cfg(not(target_family = "wasm"))]

use anyhow::{Context as _, Result};
use insta::internals::SettingsBindDropGuard;
use insta_cmd::get_cargo_bin;
#[cfg(unix)]
use std::os::unix::fs::PermissionsExt;
use std::{
    fs,
    path::{Path, PathBuf},
    process::Command,
};
use tempfile::TempDir;

mod analyze_graph;
mod format;
mod lint;
mod show_settings;
mod version;

const BIN_NAME: &str = "ruff";

/// Creates a regex filter for replacing temporary directory paths in snapshots
pub(crate) fn tempdir_filter(path: impl AsRef<str>) -> String {
    format!(r"{}[\\/]?", regex::escape(path.as_ref()))
}

fn output_format_settings(_: &Path, mut settings: insta::Settings) -> insta::Settings {
    // JSON double escapes backslashes.
    settings.add_filter(r#""[^"]+\\?/?input.py"#, r#""[TMP]/input.py"#);
    // CI annotations can contain an escaped directory prefix.
    settings.add_filter(r",file=[^,\n]+[\\/]", ",file=[TMP]/");
    settings.add_filter(r";sourcepath=[^;\n]+[\\/]", ";sourcepath=[TMP]/");
    settings
}

/// A test fixture for running ruff CLI tests with temporary directories and files.
///
/// This fixture provides:
/// - Temporary directory management
/// - File creation utilities
/// - Proper snapshot filtering for cross-platform compatibility
/// - Pre-configured ruff command creation
///
/// # Example
///
/// ```rust,no_run
/// use crate::common::RuffTestFixture;
///
/// let fixture = RuffTestFixture::with_file("ruff.toml", "select = ['E']")?;
/// let output = fixture.command().args(["check", "."]).output()?;
/// ```
pub(crate) struct CliTest {
    _temp_dir: TempDir,
    _settings_scope: SettingsBindDropGuard,
    project_dir: PathBuf,
}

impl CliTest {
    /// Creates a new test fixture with an empty temporary directory.
    ///
    /// This sets up:
    /// - A temporary directory that's automatically cleaned up
    /// - Insta snapshot filters for cross-platform path compatibility
    /// - Environment isolation for consistent test behavior
    pub(crate) fn new() -> Result<Self> {
        Self::with_settings(|_, settings| settings)
    }

    pub(crate) fn with_files<'a>(
        files: impl IntoIterator<Item = (&'a str, &'a str)>,
    ) -> anyhow::Result<Self> {
        let case = Self::new()?;
        case.write_files(files)?;
        Ok(case)
    }

    pub(crate) fn with_settings(
        setup_settings: impl FnOnce(&Path, insta::Settings) -> insta::Settings,
    ) -> Result<Self> {
        let temp_dir = TempDir::new()?;

        // Canonicalize the tempdir path because macOS uses symlinks for tempdirs
        // and that doesn't play well with our snapshot filtering.
        // Simplify with dunce because otherwise we get UNC paths on Windows.
        let project_dir = dunce::simplified(
            &temp_dir
                .path()
                .canonicalize()
                .context("Failed to canonicalize project path")?,
        )
        .to_path_buf();

        let mut settings = setup_settings(&project_dir, insta::Settings::clone_current());

        settings.add_filter(&tempdir_filter(project_dir.to_str().unwrap()), "[TMP]/");
        settings.add_filter(
            &tempdir_filter(Self::crate_root().to_str().unwrap()),
            "CRATE_ROOT/",
        );
        settings.add_filter(r#"\\([\w&&[^nr"]]\w|\s|\.)"#, "/$1");
        settings.add_filter(r"(Panicked at) [^:]+:\d+:\d+", "$1 <location>");
        settings.add_filter(ruff_linter::VERSION, "[VERSION]");
        settings.add_filter(
            r#"The system cannot find the file specified."#,
            "No such file or directory",
        );

        let settings_scope = settings.bind_to_scope();

        Ok(Self {
            project_dir,
            _temp_dir: temp_dir,
            _settings_scope: settings_scope,
        })
    }

    /// Creates a test fixture with a single file.
    ///
    /// # Arguments
    ///
    /// * `path` - The relative path for the file
    /// * `content` - The content to write to the file
    ///
    /// # Example
    ///
    /// ```rust,no_run
    /// let fixture = RuffTestFixture::with_file("ruff.toml", "select = ['E']")?;
    /// ```
    pub(crate) fn with_file(path: impl AsRef<Path>, content: &str) -> Result<Self> {
        let fixture = Self::new()?;
        fixture.write_file(path, content)?;
        Ok(fixture)
    }

    /// Ensures that the parent directory of a path exists.
    fn ensure_parent_directory(path: &Path) -> Result<()> {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)
                .with_context(|| format!("Failed to create directory `{}`", parent.display()))?;
        }
        Ok(())
    }

    /// Writes a file to the test directory.
    ///
    /// Parent directories are created automatically if they don't exist.
    /// Content is dedented to remove common leading whitespace for cleaner test code.
    ///
    /// # Arguments
    ///
    /// * `path` - The relative path for the file
    /// * `content` - The content to write to the file
    pub(crate) fn write_file(&self, path: impl AsRef<Path>, content: &str) -> Result<()> {
        let path = path.as_ref();
        let file_path = self.project_dir.join(path);

        Self::ensure_parent_directory(&file_path)?;

        let content = ruff_python_trivia::textwrap::dedent(content);
        fs::write(&file_path, content.as_ref())
            .with_context(|| format!("Failed to write file `{}`", file_path.display()))?;

        Ok(())
    }

    /// Reads a file from the test directory.
    pub(crate) fn read_file(&self, path: impl AsRef<Path>) -> Result<String> {
        let file_path = self.project_dir.join(path);
        fs::read_to_string(&file_path)
            .with_context(|| format!("Failed to read file `{}`", file_path.display()))
    }

    pub(crate) fn write_files<'a>(
        &self,
        files: impl IntoIterator<Item = (&'a str, &'a str)>,
    ) -> Result<()> {
        for file in files {
            self.write_file(file.0, file.1)?;
        }
        Ok(())
    }

    /// Returns the path to the test directory root.
    pub(crate) fn root(&self) -> &Path {
        &self.project_dir
    }

    /// Returns the path to the crate root.
    pub(crate) fn crate_root() -> &'static Path {
        Path::new(env!("CARGO_MANIFEST_DIR"))
    }

    /// Returns the path to a fixture file inside the crate root.
    #[expect(clippy::unused_self)]
    pub(crate) fn fixture_path(&self, filename: &str) -> PathBuf {
        Self::crate_root()
            .join("resources")
            .join("test")
            .join("fixtures")
            .join(filename)
    }

    /// Creates a pre-configured ruff command for testing.
    ///
    /// The command is set up with:
    /// - The correct ruff binary path
    /// - Working directory set to the test directory
    /// - Clean environment variables for consistent behavior
    ///
    /// You can chain additional arguments and options as needed.
    ///
    /// # Example
    ///
    /// ```rust,no_run
    /// let output = fixture
    ///     .command()
    ///     .args(["check", "--select", "E"])
    ///     .arg(".")
    ///     .output()?;
    /// ```
    pub(crate) fn command(&self) -> Command {
        let mut command = Command::new(get_cargo_bin(BIN_NAME));
        command.current_dir(&self.project_dir);

        // Unset all environment variables because they can affect test behavior.
        command.env_clear();

        command
    }

    pub(crate) fn format_command(&self) -> Command {
        let mut command = self.command();
        command.args(["format", "--no-cache"]);
        command
    }
}

#[cfg(unix)]
#[test_case::test_case(&["check", "--cache-dir", ".ruff_cache/"], "F401")]
#[test_case::test_case(&["format", "--check"], "messy.py")]
fn unwritable_cache_dir(args: &[&str], diagnostic: &str) -> Result<()> {
    let access_warning = "warning: Failed to access cache";
    for (subdir, mode, warning) in [
        ("", 0o555, "warning: Failed to initialize cache"),
        (ruff_linter::VERSION, 0o555, access_warning),
        (ruff_linter::VERSION, 0o000, access_warning),
    ] {
        let test = CliTest::with_files([
            ("unused.py", "import os\n"),
            ("messy.py", "x=1\n"),
            ("pkg/clean.py", "x = 1\n"),
        ])?;
        let cache_dir = ruff_cache::cache_dir(test.root()).join(subdir);
        fs::create_dir_all(&cache_dir)?;
        fs::set_permissions(&cache_dir, fs::Permissions::from_mode(mode))?;

        let output = test.command().args(args).arg("--isolated").output()?;
        fs::set_permissions(cache_dir, fs::Permissions::from_mode(0o700))?;

        assert_eq!(output.status.code(), Some(1), "{output:?}");
        assert!(
            str::from_utf8(&output.stdout)?.contains(diagnostic),
            "{output:?}"
        );
        let stderr = str::from_utf8(&output.stderr)?;
        assert!(stderr.contains(warning), "{stderr}");
        assert_eq!(stderr.matches("warning: Failed to").count(), 1, "{stderr}");
    }
    Ok(())
}

#[cfg(unix)]
#[test]
fn unwritable_cache_metadata() -> Result<()> {
    let test = CliTest::with_file("clean.py", "x = 1\n")?;
    let cache_dir = ruff_cache::cache_dir(test.root());
    let version_dir = cache_dir.join(ruff_linter::VERSION);
    fs::create_dir_all(&version_dir)?;
    fs::set_permissions(&cache_dir, fs::Permissions::from_mode(0o555))?;

    let output = test.command().args(["check", "--isolated"]).output()?;
    fs::set_permissions(cache_dir, fs::Permissions::from_mode(0o700))?;

    assert!(output.status.success(), "{output:?}");
    let stderr = str::from_utf8(&output.stderr)?;
    assert!(
        stderr.contains("warning: Failed to access cache"),
        "{stderr}"
    );
    assert_eq!(fs::read_dir(version_dir)?.count(), 1);
    Ok(())
}

#[test]
fn unwritable_nested_cache_dir() -> Result<()> {
    let test = CliTest::with_files([
        ("ruff.toml", ""),
        ("clean.py", "x = 1\n"),
        ("nested/ruff.toml", ""),
        ("nested/clean.py", "x = 1\n"),
        ("nested/.ruff_cache", ""),
    ])?;

    let output = test.command().arg("check").output()?;
    assert!(output.status.success(), "{output:?}");
    let stderr = str::from_utf8(&output.stderr)?;
    assert!(
        stderr.contains("warning: Failed to initialize cache"),
        "{stderr}"
    );
    let version_dir = ruff_cache::cache_dir(test.root()).join(ruff_linter::VERSION);
    assert_eq!(fs::read_dir(version_dir)?.count(), 1);
    Ok(())
}
