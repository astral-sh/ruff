use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Instant;

use anyhow::{Context, Result, bail};
use log::debug;
use rayon::iter::Either::{Left, Right};
use rayon::iter::{IntoParallelRefIterator, ParallelIterator};
use rustc_hash::FxHashMap;

use ruff_db::panic::catch_unwind;
use ruff_linter::fs;
use ruff_python_ast::SourceType;
use ruff_source_file::OneIndexed;
use ruff_workspace::resolver::{RootProject, match_exclusion, project_files_in_path};

use crate::ExitStatus;
use crate::args::{ConfigArguments, GitFormatArguments};
use crate::commands::format::{
    FormatCommandError, FormatMode, FormatPathResult, FormatRanges, LineRange, finish_format,
    format_path, warn_incompatible_formatter_settings,
};

/// Format only the lines changed in the working tree relative to a Git revision.
pub(crate) fn git_format(
    cli: &GitFormatArguments,
    config_arguments: &ConfigArguments,
    root_project: &RootProject,
) -> Result<ExitStatus> {
    let mode = FormatMode::from_flags(cli.check, cli.diff);
    if cli.untrusted_workspace {
        bail!("`ruff git-format` cannot run in an untrusted workspace because it invokes Git");
    }

    let root = git_toplevel(&cli.binary)?;
    let file_ranges = changed_line_ranges(&root, &cli.binary, &cli.revision)?;

    if file_ranges.is_empty() {
        return Ok(ExitStatus::Success);
    }

    let files: Vec<PathBuf> = file_ranges.keys().cloned().collect();
    let (paths, resolver) = project_files_in_path(&files, root_project, config_arguments)?;
    warn_incompatible_formatter_settings(resolver.settings());

    let output_format = root_project.project.settings.output_format;
    let start = Instant::now();
    let (results, errors): (Vec<_>, Vec<_>) = paths
        .par_iter()
        .filter_map(|entry| match entry {
            Ok(resolved_file) => {
                let path = resolved_file.path();
                let project = resolver.resolve_with_path(path);
                let settings = &project.settings;

                let source_type = settings.formatter.extension.get_source_type(path);
                let SourceType::Python(py_source_type) = source_type else {
                    return None;
                };
                if !py_source_type.is_py_file_or_stub() {
                    return None;
                }

                if (settings.file_resolver.force_exclude || !resolved_file.is_root())
                    && match_exclusion(path, resolved_file.file_name(), &settings.formatter.exclude)
                {
                    return None;
                }

                let ranges = file_ranges.get(&fs::normalize_path(path))?;

                Some(
                    match catch_unwind(|| {
                        format_path(
                            path,
                            project,
                            config_arguments,
                            source_type,
                            mode,
                            FormatRanges::Lines(ranges),
                            None,
                        )
                    }) {
                        Ok(inner) => {
                            inner.map(|result| FormatPathResult::new(path.to_path_buf(), result))
                        }
                        Err(error) => Err(FormatCommandError::Panic(
                            Some(path.to_path_buf()),
                            Box::new(error),
                        )),
                    },
                )
            }
            Err(err) => Some(Err(FormatCommandError::Ignore(err.clone()))),
        })
        .partition_map(|result| match result {
            Ok(result) => Left(result),
            Err(error) => Right(error),
        });

    debug!(
        "Formatted {} files in {:.2?}",
        results.len() + errors.len(),
        start.elapsed()
    );

    finish_format(
        &results,
        errors,
        mode,
        output_format,
        root_project.project.settings.formatter.preview.is_enabled(),
        config_arguments.log_level,
        false,
    )
}

fn git_toplevel(binary: &Path) -> Result<PathBuf> {
    let mut command = git_command(binary, None);
    command.args(["rev-parse", "--show-toplevel"]);
    let stdout = run_git(&mut command).context("Failed to find the Git repository root")?;
    let stdout =
        std::str::from_utf8(&stdout).context("Git returned a non-UTF-8 repository path")?;
    let path = stdout.trim_end_matches('\n').trim_end_matches('\r');
    Ok(PathBuf::from(path))
}

fn changed_line_ranges(
    root: &Path,
    binary: &Path,
    revision: &str,
) -> Result<FxHashMap<PathBuf, Vec<LineRange>>> {
    let mut command = git_command(binary, Some(root));
    command.args([
        "diff",
        "--name-only",
        "-z",
        "--diff-filter=ACMRT",
        revision,
        "--",
    ]);
    let stdout = run_git(&mut command)
        .with_context(|| format!("Failed to list files changed since `{revision}`"))?;

    let mut ranges = FxHashMap::default();
    for relative in stdout
        .split(|&byte| byte == 0)
        .filter(|name| !name.is_empty())
    {
        let relative =
            std::str::from_utf8(relative).context("Git returned a non-UTF-8 file path")?;
        let relative_path = Path::new(relative);

        let mut command = git_command(binary, Some(root));
        command
            .args(["diff", "--no-color", "--no-ext-diff", "-U0", revision, "--"])
            .arg(relative_path);
        let diff = run_git(&mut command)
            .with_context(|| format!("Failed to diff `{relative}` since `{revision}`"))?;

        let file_ranges = parse_diff_ranges(&diff);
        if !file_ranges.is_empty() {
            ranges.insert(fs::normalize_path(root.join(relative_path)), file_ranges);
        }
    }
    Ok(ranges)
}

fn git_command(binary: &Path, root: Option<&Path>) -> Command {
    let mut command = Command::new(binary);
    if let Some(root) = root {
        command.arg("-C").arg(root);
    }
    command
}

fn run_git(command: &mut Command) -> Result<Vec<u8>> {
    let program = command.get_program().to_string_lossy().into_owned();
    let args: Vec<_> = command
        .get_args()
        .map(|arg| arg.to_string_lossy().into_owned())
        .collect();
    let output = command
        .output()
        .with_context(|| format!("Failed to run `{program}` with arguments {args:?}"))?;
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        bail!(
            "Git command `{program}` with arguments {args:?} failed with {}: {}",
            output.status,
            stderr.trim()
        );
    }
    Ok(output.stdout)
}

fn parse_diff_ranges(diff: &[u8]) -> Vec<LineRange> {
    diff.split(|&byte| byte == b'\n')
        .filter_map(parse_hunk_header)
        .collect()
}

fn parse_hunk_header(line: &[u8]) -> Option<LineRange> {
    let rest = line.strip_prefix(b"@@ -")?;
    let plus = rest.windows(2).position(|window| window == b" +")?;
    let new_side = &rest[plus + 2..];
    let end = new_side
        .iter()
        .position(|&byte| byte == b' ' || byte == b'\r')
        .unwrap_or(new_side.len());
    let spec = std::str::from_utf8(&new_side[..end]).ok()?;
    let (start, count) = spec.split_once(',').unwrap_or((spec, "1"));
    let start: usize = start.parse().ok()?;
    let count: usize = count.parse().ok()?;
    if count == 0 {
        return None;
    }
    let start = OneIndexed::new(start)?;
    Some(LineRange::new(start, start.saturating_add(count - 1)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_changed_line_ranges() {
        let diff = b"diff --git a/foo.py b/foo.py\n\
--- a/foo.py\n\
+++ b/foo.py\n\
@@ -1,2 +1,3 @@\n\
@@ -10 +11,2 @@ def foo():\n\
@@ -20,2 +20,0 @@\n\
@@ -30,2 +31 @@\n\
\\ No newline at end of file\n";

        let line = |value| OneIndexed::new(value).unwrap();
        assert_eq!(
            parse_diff_ranges(diff),
            vec![
                LineRange::new(line(1), line(3)),
                LineRange::new(line(11), line(12)),
                LineRange::new(line(31), line(31)),
            ]
        );
    }

    #[test]
    fn parses_hunk_header_with_crlf() {
        assert_eq!(
            parse_hunk_header(b"@@ -1 +2,2 @@\r"),
            Some(LineRange::new(
                OneIndexed::new(2).unwrap(),
                OneIndexed::new(3).unwrap()
            ))
        );
    }
}
