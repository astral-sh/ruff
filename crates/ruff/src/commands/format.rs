use std::fmt::{Display, Formatter};
use std::fs::File;
use std::io;
use std::io::{BufWriter, Write, stderr, stdout};
use std::path::{Path, PathBuf};
use std::time::Instant;

use anyhow::{Result, bail};
use colored::Colorize;
use itertools::Itertools;
use log::{error, warn};
use rayon::iter::Either::{Left, Right};
use rayon::iter::{IntoParallelRefIterator, ParallelIterator};
use ruff_db::diagnostic::{Annotation, Diagnostic, DiagnosticId, Severity, Span};
use ruff_linter::message::{
    RenderContext, create_panic_diagnostic, diagnostic_display_config, render_diagnostics,
};
use ruff_linter::settings::types::{OutputFormat, PreviewMode};
use ruff_markdown::{MarkdownResult, format_code_blocks};
use ruff_notebook::NotebookIndex;
use ruff_python_parser::ParseError;
use rustc_hash::{FxHashMap, FxHashSet};
use thiserror::Error;
use tracing::debug;

use ruff_db::panic::{PanicError, catch_unwind};
use ruff_diagnostics::{Edit, Fix, SourceMap};
use ruff_linter::fs;
use ruff_linter::logging::{DisplayParseError, LogLevel};
use ruff_linter::package::PackageRoot;
use ruff_linter::registry::Rule;
use ruff_linter::rules::flake8_quotes::settings::Quote;
use ruff_linter::source_kind::{SourceError, SourceKind};
use ruff_linter::{warn_user_once, warn_user_once_by_message};
use ruff_python_ast::script::ScriptTag;
use ruff_python_ast::{PySourceType, SourceType};
use ruff_python_formatter::{
    FormatModuleError, PyFormatOptions, QuoteStyle, format_module_source, format_range,
};
use ruff_source_file::{LineIndex, LineRanges, OneIndexed, SourceFile, SourceFileBuilder};
use ruff_text_size::{TextLen, TextRange, TextSize};
use ruff_workspace::resolver::{
    Project, ResolvedFile, RootProject, match_exclusion, project_changed_files_in_path,
    project_files_in_path,
};
use ruff_workspace::script::{ScriptSettingsError, script};
use ruff_workspace::{FormatterSettings, Settings};

use crate::args::{ConfigArguments, FormatArguments, FormatRange};
use crate::cache::{Cache, FileCacheKey, PackageCacheMap, PackageCaches, ScriptCacheMode};
use crate::commands::git::{changed_line_ranges, git_toplevel};
use crate::{ExitStatus, resolve_default_files};

#[derive(Debug, Copy, Clone, is_macro::Is)]
pub(crate) enum FormatMode {
    /// Write the formatted contents back to the file.
    Write,
    /// Check if the file is formatted, but do not write the formatted contents back.
    Check,
    /// Check if the file is formatted, show a diff if not.
    Diff,
}

impl FormatMode {
    pub(crate) fn from_cli(cli: &FormatArguments) -> Self {
        Self::from_flags(cli.check, cli.diff)
    }

    pub(crate) fn from_flags(check: bool, diff: bool) -> Self {
        if diff {
            FormatMode::Diff
        } else if check {
            FormatMode::Check
        } else {
            FormatMode::Write
        }
    }
}

/// A range of 1-based, inclusive line numbers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct LineRange {
    start: OneIndexed,
    end: OneIndexed,
}

impl LineRange {
    pub(crate) fn new(start: OneIndexed, end: OneIndexed) -> Self {
        debug_assert!(start <= end);
        Self { start, end }
    }

    fn to_text_range(self, source: &str, line_index: &LineIndex) -> TextRange {
        let line_count = line_index.line_count();
        let start = OneIndexed::new(self.start.get().min(line_count)).unwrap_or(OneIndexed::MIN);
        let end = OneIndexed::new(self.end.get().min(line_count)).unwrap_or(OneIndexed::MIN);

        TextRange::new(
            line_index.line_range(start, source).start(),
            line_index.line_range(end, source).end(),
        )
    }
}

#[derive(Debug, Clone, Copy)]
pub(crate) enum FormatRanges<'a> {
    None,
    Single(FormatRange),
    Lines(&'a [LineRange]),
}

impl FormatRanges<'_> {
    const fn is_none(self) -> bool {
        matches!(self, Self::None)
    }
}

impl From<Option<FormatRange>> for FormatRanges<'_> {
    fn from(range: Option<FormatRange>) -> Self {
        match range {
            Some(range) => Self::Single(range),
            None => Self::None,
        }
    }
}

/// Format a set of files, and return the exit status.
pub(crate) fn format(
    cli: FormatArguments,
    config_arguments: &ConfigArguments,
    root_project: &RootProject,
) -> Result<ExitStatus> {
    let mode = FormatMode::from_cli(&cli);

    if cli.changed.is_some() && !cli.files.is_empty() {
        bail!("The `--changed` option cannot be used with file paths.");
    }

    let (repository_root, changed_ranges) = if let Some(revision) = cli.changed.as_deref() {
        let git_executable = cli
            .git_executable
            .as_deref()
            .unwrap_or_else(|| Path::new("git"));
        let root = git_toplevel(git_executable)?;
        let ranges = changed_line_ranges(&root, git_executable, revision)?;
        (Some(root), Some(ranges))
    } else {
        (None, None)
    };

    if changed_ranges.as_ref().is_some_and(FxHashMap::is_empty) {
        return Ok(ExitStatus::Success);
    }

    let (paths, resolver) =
        if let (Some(root), Some(ranges)) = (repository_root.as_deref(), changed_ranges.as_ref()) {
            let files: Vec<PathBuf> = ranges.keys().cloned().collect();
            project_changed_files_in_path(root, &files, root_project, config_arguments)?
        } else {
            let files = resolve_default_files(cli.files, false);
            project_files_in_path(&files, root_project, config_arguments)?
        };

    let output_format = root_project.project.settings.output_format;

    if paths.is_empty() {
        if changed_ranges.is_none() {
            warn_user_once!("No Python files found under the given path(s)");
        }
        return Ok(ExitStatus::Success);
    }

    if cli.range.is_some() && paths.len() > 1 {
        return Err(anyhow::anyhow!(
            "The `--range` option is only supported when formatting a single file but the specified paths resolve to {} files.",
            paths.len()
        ));
    }

    warn_incompatible_formatter_settings(resolver.settings());

    // Discover the package root for each Python file.
    let package_roots = resolver.package_roots(
        &paths
            .iter()
            .flatten()
            .map(ResolvedFile::path)
            .collect::<Vec<_>>(),
    );

    let caches = if cli.no_cache || changed_ranges.is_some() {
        None
    } else {
        // `--no-cache` doesn't respect code changes, and so is often confusing during
        // development.
        #[cfg(debug_assertions)]
        crate::warn_user!("Detected debug build without --no-cache.");

        Some(PackageCacheMap::init(&package_roots, &resolver))
    };

    let start = Instant::now();
    let (results, errors): (Vec<_>, Vec<_>) = paths
        .par_iter()
        .filter_map(|entry| {
            match entry {
                Ok(resolved_file) => {
                    let path = resolved_file.path();
                    let project = resolver.resolve_with_path(path);
                    let settings = &project.settings;

                    let source_type = settings.formatter.extension.get_source_type(path);
                    if changed_ranges.is_some() {
                        let SourceType::Python(py_source_type) = source_type else {
                            return None;
                        };
                        if !py_source_type.is_py_file_or_stub() {
                            return None;
                        }
                    } else if source_type.is_toml() {
                        // Ignore TOML files.
                        return None;
                    }

                    // Ignore files that are excluded from formatting
                    if (settings.file_resolver.force_exclude || !resolved_file.is_root())
                        && match_exclusion(
                            path,
                            resolved_file.file_name(),
                            &settings.formatter.exclude,
                        )
                    {
                        return None;
                    }

                    let package = path
                        .parent()
                        .and_then(|parent| package_roots.get(parent).copied())
                        .flatten();
                    let cache_root = package
                        .map(PackageRoot::path)
                        .unwrap_or_else(|| path.parent().unwrap_or(path));
                    let cache = caches.get(cache_root);

                    let ranges = match &changed_ranges {
                        Some(changed) => match changed.get(&fs::normalize_path(path)) {
                            Some(ranges) => FormatRanges::Lines(ranges),
                            None => return None,
                        },
                        None => FormatRanges::from(cli.range),
                    };

                    Some(
                        match catch_unwind(|| {
                            format_path(
                                path,
                                project,
                                config_arguments,
                                source_type,
                                mode,
                                ranges,
                                cache,
                            )
                        }) {
                            Ok(inner) => inner.map(|result| FormatPathResult {
                                path: resolved_file.path().to_path_buf(),
                                result,
                            }),
                            Err(error) => Err(FormatCommandError::Panic(
                                Some(resolved_file.path().to_path_buf()),
                                Box::new(error),
                            )),
                        },
                    )
                }
                Err(err) => Some(Err(FormatCommandError::Ignore(err.clone()))),
            }
        })
        .partition_map(|result| match result {
            Ok(diagnostic) => Left(diagnostic),
            Err(err) => Right(err),
        });
    let duration = start.elapsed();

    debug!(
        "Formatted {} files in {:.2?}",
        results.len() + errors.len(),
        duration
    );

    // Store the caches.
    caches.persist()?;

    finish_format(
        &results,
        errors,
        mode,
        output_format,
        root_project.project.settings.formatter.preview.is_enabled(),
        config_arguments.log_level,
        cli.exit_non_zero_on_format,
    )
}

pub(crate) fn finish_format(
    results: &[FormatPathResult],
    mut errors: Vec<FormatCommandError>,
    mode: FormatMode,
    output_format: OutputFormat,
    preview: bool,
    log_level: LogLevel,
    exit_non_zero_on_format: bool,
) -> Result<ExitStatus> {
    // Report on any errors.
    //
    // We only convert errors to `Diagnostic`s in `Check` mode, otherwise we fall back on printing
    // simple messages.
    if !mode.is_check() {
        errors.sort_unstable_by(|a, b| a.path().cmp(&b.path()));

        for error in &errors {
            error!("{error}");
        }
    }

    let results = FormatResults::new(results, mode);
    if log_level > LogLevel::Silent && !mode.is_write() {
        let mut writer = BufWriter::new(stdout().lock());
        if mode.is_check() {
            results.write_changed(&mut writer, output_format, preview.into(), &errors)?;
        } else {
            results.write_diff(&mut writer)?;
        }
        writer.flush()?;
    }

    // Report on the formatting changes.
    if log_level >= LogLevel::Default {
        if mode.is_diff() {
            // Allow piping the diff to e.g. a file by writing the summary to stderr
            results.write_summary(&mut stderr().lock())?;
        } else if output_format.is_human_readable() {
            results.write_summary(&mut stdout().lock())?;
        }
    }

    match mode {
        FormatMode::Write => {
            if errors.is_empty() {
                if exit_non_zero_on_format && results.any_formatted() {
                    Ok(ExitStatus::Failure)
                } else {
                    Ok(ExitStatus::Success)
                }
            } else {
                Ok(ExitStatus::Error)
            }
        }
        FormatMode::Check | FormatMode::Diff => {
            if errors.is_empty() {
                if results.any_formatted() {
                    Ok(ExitStatus::Failure)
                } else {
                    Ok(ExitStatus::Success)
                }
            } else {
                Ok(ExitStatus::Error)
            }
        }
    }
}

/// Format the file at the given [`Path`].
#[tracing::instrument(level = "debug", skip_all, fields(path = %path.display()))]
pub(crate) fn format_path(
    path: &Path,
    project: &Project,
    overrides: &ConfigArguments,
    source_type: SourceType,
    mode: FormatMode,
    ranges: FormatRanges<'_>,
    cache: Option<&Cache>,
) -> Result<FormatResult, FormatCommandError> {
    let script_mode = ScriptCacheMode::new(project.settings.preview, source_type, overrides);
    if let Some(cache) = cache {
        let relative_path = cache
            .relative_path(path)
            .expect("wrong package cache for file");

        if let Ok(cache_key) = FileCacheKey::from_path(path, script_mode) {
            if cache.is_formatted(relative_path, &cache_key) {
                return Ok(FormatResult::Unchanged);
            }
        }
    }

    // Extract the sources from the file.
    let unformatted = match SourceKind::from_path(path, source_type) {
        Ok(Some(source_kind)) => source_kind,
        // Non-Python Jupyter notebook.
        Ok(None) => return Ok(FormatResult::Skipped),
        Err(err) => {
            return Err(FormatCommandError::Read(Some(path.to_path_buf()), err));
        }
    };

    let script = script(
        project,
        overrides,
        overrides.script_configuration(),
        Some(path),
        source_type,
        unformatted.source_code(),
    )
    .map_err(|error| FormatCommandError::Configuration(path.to_owned(), error))?;
    if let Some(script) = &script {
        warn_incompatible_formatter_settings(std::iter::once(script.settings(&project.settings)));
    }
    let settings = match &script {
        Some(script) => &script.settings(&project.settings).formatter,
        None => &project.settings.formatter,
    };

    // Don't write back to the cache if formatting a range.
    let cache = cache.filter(|_| ranges.is_none());

    // Format the source.
    let format_result = match format_source_impl(&unformatted, Some(path), settings, ranges)? {
        FormattedSource::Formatted(formatted) => match mode {
            FormatMode::Write => {
                let mut writer = File::create(path).map_err(|err| {
                    FormatCommandError::Write(Some(path.to_path_buf()), err.into())
                })?;
                formatted
                    .write(&mut writer)
                    .map_err(|err| FormatCommandError::Write(Some(path.to_path_buf()), err))?;

                // Formatting can change script metadata or turn `#/// script` into a valid
                // opening marker. The rewritten file may now use different settings.
                let cache = cache.filter(|_| {
                    matches!(script_mode, ScriptCacheMode::MetadataDisabled)
                        || (script.is_none() && ScriptTag::parse(formatted.source_code()).is_none())
                });
                if let Some(cache) = cache {
                    if let Ok(cache_key) = FileCacheKey::from_path(path, script_mode) {
                        let relative_path = cache
                            .relative_path(path)
                            .expect("wrong package cache for file");
                        cache.set_formatted(relative_path.to_path_buf(), &cache_key);
                    }
                }

                FormatResult::Formatted
            }
            FormatMode::Check | FormatMode::Diff => FormatResult::Diff {
                unformatted,
                formatted,
            },
        },
        FormattedSource::Unchanged => {
            let cache = cache.filter(|_| script_mode.allows(script.as_ref()));
            if let Some(cache) = cache {
                if let Ok(cache_key) = FileCacheKey::from_path(path, script_mode) {
                    let relative_path = cache
                        .relative_path(path)
                        .expect("wrong package cache for file");
                    cache.set_formatted(relative_path.to_path_buf(), &cache_key);
                }
            }

            FormatResult::Unchanged
        }
    };

    Ok(format_result)
}

#[derive(Debug)]
pub(crate) enum FormattedSource {
    /// The source was formatted, and the [`SourceKind`] contains the transformed source code.
    Formatted(SourceKind),
    /// The source was unchanged.
    Unchanged,
}

impl From<FormattedSource> for FormatResult {
    fn from(value: FormattedSource) -> Self {
        match value {
            FormattedSource::Formatted { .. } => FormatResult::Formatted,
            FormattedSource::Unchanged => FormatResult::Unchanged,
        }
    }
}

/// Format a [`SourceKind`], returning the transformed [`SourceKind`], or `None` if the source was
/// unchanged.
pub(crate) fn format_source(
    source_kind: &SourceKind,
    path: Option<&Path>,
    settings: &FormatterSettings,
    range: Option<FormatRange>,
) -> Result<FormattedSource, FormatCommandError> {
    format_source_impl(source_kind, path, settings, FormatRanges::from(range))
}

fn format_source_impl(
    source_kind: &SourceKind,
    path: Option<&Path>,
    settings: &FormatterSettings,
    ranges: FormatRanges<'_>,
) -> Result<FormattedSource, FormatCommandError> {
    match &source_kind {
        SourceKind::Python {
            code: unformatted,
            is_stub,
        } => {
            let py_source_type = source_kind.py_source_type();
            let options = settings.to_format_options(py_source_type, unformatted, path);

            let formatted = match ranges {
                FormatRanges::None => {
                    // Using `Printed::into_code` requires adding `ruff_formatter` as a direct dependency, and I suspect that Rust can optimize the closure away regardless.
                    #[expect(clippy::redundant_closure_for_method_calls)]
                    format_module_source(unformatted, options)
                        .map(|formatted| formatted.into_code())
                }
                FormatRanges::Single(range) => {
                    let line_index = LineIndex::from_source_text(unformatted);
                    let byte_range = range.to_text_range(unformatted, &line_index);
                    format_ranges(unformatted, &[byte_range], &options)
                }
                FormatRanges::Lines(line_ranges) => {
                    let line_index = LineIndex::from_source_text(unformatted);
                    let byte_ranges: Vec<TextRange> = line_ranges
                        .iter()
                        .map(|range| range.to_text_range(unformatted, &line_index))
                        .filter(|range| !range.is_empty())
                        .collect();
                    if byte_ranges.is_empty() {
                        Ok(unformatted.clone())
                    } else {
                        format_ranges(unformatted, &byte_ranges, &options)
                    }
                }
            };

            let formatted = formatted.map_err(|err| {
                if let FormatModuleError::ParseError(err) = err {
                    FormatCommandError::parse(err, path, source_kind)
                } else {
                    FormatCommandError::Format(path.map(Path::to_path_buf), err)
                }
            })?;

            if formatted.len() == unformatted.len() && formatted == *unformatted {
                Ok(FormattedSource::Unchanged)
            } else {
                Ok(FormattedSource::Formatted(SourceKind::Python {
                    code: formatted,
                    is_stub: *is_stub,
                }))
            }
        }
        SourceKind::IpyNotebook(notebook) => {
            if !notebook.is_python_notebook() {
                return Ok(FormattedSource::Unchanged);
            }

            if !ranges.is_none() {
                return Err(FormatCommandError::RangeFormatNotSupported(
                    path.map(Path::to_path_buf),
                ));
            }

            let options =
                settings.to_format_options(PySourceType::Ipynb, notebook.source_code(), path);

            let mut output: Option<String> = None;
            let mut last: Option<TextSize> = None;
            let mut source_map = SourceMap::default();

            // Format each cell individually.
            for (start, end) in notebook.cell_offsets().iter().tuple_windows::<(_, _)>() {
                let range = TextRange::new(*start, *end);
                let unformatted = &notebook.source_code()[range];

                // Format the cell.
                let formatted =
                    format_module_source(unformatted, options.clone()).map_err(|err| {
                        if let FormatModuleError::ParseError(err) = err {
                            // Offset the error by the start of the cell
                            FormatCommandError::parse(
                                ParseError {
                                    error: err.error,
                                    location: err.location.checked_add(*start).unwrap(),
                                },
                                path,
                                source_kind,
                            )
                        } else {
                            FormatCommandError::Format(path.map(Path::to_path_buf), err)
                        }
                    })?;

                // If the cell is unchanged, skip it.
                let formatted = formatted.as_code();
                if formatted.len() == unformatted.len() && formatted == unformatted {
                    continue;
                }

                // If this is the first newly-formatted cell, initialize the output.
                let output = output
                    .get_or_insert_with(|| String::with_capacity(notebook.source_code().len()));

                // Add all contents from `last` to the current cell.
                let slice = &notebook.source_code()
                    [TextRange::new(last.unwrap_or_default(), range.start())];
                output.push_str(slice);

                // Add the start source marker for the cell.
                source_map.push_marker(*start, output.text_len());

                // Add the cell itself.
                output.push_str(formatted);

                // Add the end source marker for the added cell.
                source_map.push_marker(*end, output.text_len());

                // Track that the cell was formatted.
                last = Some(*end);
            }

            // If the file was unchanged, return `None`.
            let (Some(mut output), Some(last)) = (output, last) else {
                return Ok(FormattedSource::Unchanged);
            };

            // Add the remaining content.
            let slice = &notebook.source_code()[usize::from(last)..];
            output.push_str(slice);

            // Update the notebook.
            let mut formatted = notebook.clone();
            formatted.update(&source_map, output);

            Ok(FormattedSource::Formatted(SourceKind::IpyNotebook(
                formatted,
            )))
        }
        SourceKind::Markdown(unformatted_document) => {
            if !ranges.is_none() {
                return Err(FormatCommandError::RangeFormatNotSupported(
                    path.map(Path::to_path_buf),
                ));
            }

            match format_code_blocks(unformatted_document, path, settings) {
                MarkdownResult::Formatted(formatted) => {
                    Ok(FormattedSource::Formatted(SourceKind::Markdown(formatted)))
                }
                MarkdownResult::Unchanged => Ok(FormattedSource::Unchanged),
            }
        }
    }
}

/// Format one or more byte ranges in `source`, merging ranges whose formatting expands
/// into overlapping regions.
fn format_ranges(
    source: &str,
    byte_ranges: &[TextRange],
    options: &PyFormatOptions,
) -> Result<String, FormatModuleError> {
    let mut requested: Vec<TextRange> = byte_ranges.to_vec();

    let printed = loop {
        requested.sort_unstable_by_key(|range| range.start());
        let mut merged_requested: Vec<TextRange> = Vec::with_capacity(requested.len());
        for range in requested {
            if let Some(last) = merged_requested.last_mut() {
                if range.start() <= last.end() {
                    *last = TextRange::new(last.start(), last.end().max(range.end()));
                    continue;
                }
            }
            merged_requested.push(range);
        }

        let printed = merged_requested
            .iter()
            .map(|&range| format_range(source, range, options.clone()))
            .collect::<Result<Vec<_>, _>>()?;

        #[expect(clippy::redundant_closure_for_method_calls)]
        let mut pairs: Vec<(TextRange, TextRange)> = merged_requested
            .into_iter()
            .zip(printed.iter().map(|printed| printed.source_range()))
            .collect();
        pairs.sort_unstable_by_key(|(_, source_range)| source_range.start());

        let mut merged_any = false;
        let mut next_requested: Vec<TextRange> = Vec::with_capacity(pairs.len());
        let mut pending_requested = pairs[0].0;
        let mut pending_source_end = pairs[0].1.end();
        for (range, source_range) in pairs.into_iter().skip(1) {
            if source_range.start() < pending_source_end {
                pending_requested = TextRange::new(
                    pending_requested.start().min(range.start()),
                    pending_requested.end().max(range.end()),
                );
                pending_source_end = pending_source_end.max(source_range.end());
                merged_any = true;
            } else {
                next_requested.push(pending_requested);
                pending_requested = range;
                pending_source_end = source_range.end();
            }
        }
        next_requested.push(pending_requested);

        if !merged_any {
            break printed;
        }
        requested = next_requested;
    };

    let mut edits: Vec<(TextRange, String)> = printed
        .into_iter()
        .filter_map(|printed| {
            let source_range = printed.source_range();
            let code = printed.into_code();
            if code == source[source_range] {
                None
            } else {
                Some((source_range, code))
            }
        })
        .collect();

    if edits.is_empty() {
        return Ok(source.to_string());
    }

    edits.sort_unstable_by_key(|(range, _)| range.start());
    let mut formatted = source.to_owned();
    for (range, code) in edits.into_iter().rev() {
        formatted.replace_range(std::ops::Range::<usize>::from(range), &code);
    }
    Ok(formatted)
}

/// The result of an individual formatting operation.
#[derive(Debug, Clone, is_macro::Is)]
pub(crate) enum FormatResult {
    /// The file was formatted and written back to disk.
    Formatted,

    /// The file needs to be formatted, as the `formatted` and `unformatted` contents differ.
    Diff {
        unformatted: SourceKind,
        formatted: SourceKind,
    },

    /// The file was unchanged, as the formatted contents matched the existing contents.
    Unchanged,

    /// Skipped formatting because its an unsupported file format
    Skipped,
}

/// The coupling of a [`FormatResult`] with the path of the file that was analyzed.
#[derive(Debug)]
pub(crate) struct FormatPathResult {
    path: PathBuf,
    result: FormatResult,
}

/// The results of formatting a set of files
#[derive(Debug)]
struct FormatResults<'a> {
    /// The individual formatting results.
    results: &'a [FormatPathResult],
    /// The format mode that was used.
    mode: FormatMode,
}

impl<'a> FormatResults<'a> {
    fn new(results: &'a [FormatPathResult], mode: FormatMode) -> Self {
        Self { results, mode }
    }

    /// Returns `true` if any of the files require formatting.
    fn any_formatted(&self) -> bool {
        self.results.iter().any(|result| match result.result {
            FormatResult::Formatted | FormatResult::Diff { .. } => true,
            FormatResult::Unchanged | FormatResult::Skipped => false,
        })
    }

    /// Write a diff of the formatting changes to the given writer.
    fn write_diff(&self, f: &mut impl Write) -> io::Result<()> {
        for (path, unformatted, formatted) in self
            .results
            .iter()
            .filter_map(|result| {
                if let FormatResult::Diff {
                    unformatted,
                    formatted,
                } = &result.result
                {
                    Some((result.path.as_path(), unformatted, formatted))
                } else {
                    None
                }
            })
            .sorted_unstable_by_key(|(path, _, _)| *path)
        {
            write!(f, "{}", unformatted.diff(formatted, Some(path)).unwrap())?;
        }

        Ok(())
    }

    /// Write a list of the files that would be changed and any errors to the given writer.
    fn write_changed(
        &self,
        f: &mut impl Write,
        output_format: OutputFormat,
        preview: PreviewMode,
        errors: &[FormatCommandError],
    ) -> io::Result<()> {
        let mut notebook_index = errors
            .iter()
            .filter_map(|error| {
                if let FormatCommandError::Parse {
                    source_file,
                    notebook_index: Some(notebook_index),
                    ..
                } = error
                {
                    Some((source_file.name().to_string(), notebook_index.clone()))
                } else {
                    None
                }
            })
            .collect();
        let mut diagnostics: Vec<_> = errors
            .iter()
            .map(Diagnostic::from)
            .chain(self.to_diagnostics(&mut notebook_index))
            .collect();

        let context = RenderContext::new(&notebook_index);
        diagnostics.sort_unstable_by(|a, b| {
            a.rendering_sort_key(&context)
                .cmp(&b.rendering_sort_key(&context))
        });
        let config = diagnostic_display_config(preview)
            .color(!cfg!(test) && colored::control::SHOULD_COLORIZE.should_colorize());

        render_diagnostics(f, output_format, &config, &context, &diagnostics)
    }

    /// Write a summary of the formatting results to the given writer.
    fn write_summary(&self, f: &mut impl Write) -> io::Result<()> {
        // Compute the number of changed and unchanged files.
        let mut changed = 0u32;
        let mut unchanged = 0u32;
        for result in self.results {
            match &result.result {
                FormatResult::Formatted => {
                    changed += 1;
                }
                FormatResult::Unchanged => unchanged += 1,
                FormatResult::Diff { .. } => {
                    changed += 1;
                }
                FormatResult::Skipped => {}
            }
        }

        // Write out a summary of the formatting results.
        if changed > 0 && unchanged > 0 {
            writeln!(
                f,
                "{} file{} {}, {} file{} {}",
                changed,
                if changed == 1 { "" } else { "s" },
                match self.mode {
                    FormatMode::Write => "reformatted",
                    FormatMode::Check | FormatMode::Diff => "would be reformatted",
                },
                unchanged,
                if unchanged == 1 { "" } else { "s" },
                match self.mode {
                    FormatMode::Write => "left unchanged",
                    FormatMode::Check | FormatMode::Diff => "already formatted",
                },
            )
        } else if changed > 0 {
            writeln!(
                f,
                "{} file{} {}",
                changed,
                if changed == 1 { "" } else { "s" },
                match self.mode {
                    FormatMode::Write => "reformatted",
                    FormatMode::Check | FormatMode::Diff => "would be reformatted",
                }
            )
        } else if unchanged > 0 {
            writeln!(
                f,
                "{} file{} {}",
                unchanged,
                if unchanged == 1 { "" } else { "s" },
                match self.mode {
                    FormatMode::Write => "left unchanged",
                    FormatMode::Check | FormatMode::Diff => "already formatted",
                },
            )
        } else {
            Ok(())
        }
    }

    /// Convert formatted files into [`Diagnostic`]s.
    fn to_diagnostics(
        &self,
        notebook_index: &mut FxHashMap<String, NotebookIndex>,
    ) -> impl Iterator<Item = Diagnostic> {
        /// The number of unmodified context lines rendered in diffs.
        ///
        /// Note that this should be kept in sync with the argument to `TextDiff::grouped_ops` in
        /// the diff rendering in `ruff_db` (currently 3). The `similar` crate uses two times that
        /// argument as a cutoff for rendering unmodified lines.
        const CONTEXT_LINES: u32 = 6;

        self.results.iter().filter_map(|result| {
            let (unformatted, formatted) = match &result.result {
                FormatResult::Skipped | FormatResult::Unchanged => return None,
                FormatResult::Diff {
                    unformatted,
                    formatted,
                } => (unformatted, formatted),
                FormatResult::Formatted => {
                    debug_assert!(
                        false,
                        "Expected `FormatResult::Diff` for changed files in check mode"
                    );
                    return None;
                }
            };

            let mut diagnostic = Diagnostic::new(
                DiagnosticId::Unformatted,
                Severity::Error,
                "File would be reformatted",
            );

            // Locate the first and last characters that differ to use as the diagnostic
            // range and to narrow the `Edit` range.
            let modified_range = ModifiedRange::new(unformatted, formatted);

            let path = result.path.to_string_lossy();
            // For scripts, this is a single `Edit` using the `ModifiedRange` above, but notebook
            // edits must be split by cell in order to render them as diffs.
            //
            // We also attempt to estimate the line number width for aligning the
            // annotate-snippets header. This is only an estimate because we don't actually know
            // if the maximum line number present in the document will be rendered as part of
            // the diff, either as a changed line or as an unchanged context line. For
            // notebooks, we refine our estimate by checking the number of lines in each cell
            // individually, otherwise we could use `formatted.source_code().count_lines(...)`
            // in both cases.
            let (fix, line_count) = if let SourceKind::IpyNotebook(formatted) = formatted
                && let SourceKind::IpyNotebook(unformatted) = unformatted
            {
                notebook_index.insert(path.to_string(), unformatted.index().clone());

                let mut edits = formatted
                    .cell_offsets()
                    .ranges()
                    .zip(unformatted.cell_offsets().ranges())
                    .filter_map(|(formatted_range, unformatted_range)| {
                        // Filter out cells that weren't modified. We use `intersect` instead of
                        // `contains_range` because the full modified range might start or end in
                        // the middle of a cell:
                        //
                        // ```
                        // | cell 1 | cell 2 | cell 3 |
                        //     |----------------| modified range
                        // ```
                        //
                        // The intersection will be `Some` for all three cells in this case.
                        if modified_range
                            .unformatted
                            .intersect(unformatted_range)
                            .is_some()
                        {
                            let formatted = &formatted.source_code()[formatted_range];
                            let edit = if formatted.is_empty() {
                                Edit::range_deletion(unformatted_range)
                            } else {
                                Edit::range_replacement(formatted.to_string(), unformatted_range)
                            };
                            Some(edit)
                        } else {
                            None
                        }
                    });

                let fix = Fix::safe_edits(
                    edits
                        .next()
                        .expect("Formatted files must have at least one edit"),
                    edits,
                );
                let source = formatted.source_code();
                let line_count = formatted
                    .cell_offsets()
                    .ranges()
                    .filter_map(|range| {
                        if modified_range.formatted.contains_range(range) {
                            Some(source.count_lines(range))
                        } else {
                            None
                        }
                    })
                    .max()
                    .unwrap_or_default();
                (fix, line_count)
            } else {
                let formatted_code = &formatted.source_code()[modified_range.formatted];
                let edit = if formatted_code.is_empty() {
                    Edit::range_deletion(modified_range.unformatted)
                } else {
                    Edit::range_replacement(formatted_code.to_string(), modified_range.unformatted)
                };
                let fix = Fix::safe_edit(edit);
                let line_count = formatted
                    .source_code()
                    .count_lines(TextRange::up_to(modified_range.formatted.end()));
                (fix, line_count)
            };

            let source_file = SourceFileBuilder::new(path, unformatted.source_code()).finish();
            let span = Span::from(source_file).with_range(modified_range.unformatted);
            let mut annotation = Annotation::primary(span);
            annotation.hide_snippet(true);
            diagnostic.annotate(annotation);
            diagnostic.set_fix(fix);

            // TODO(brent) this offset is a hack to get the header of the diagnostic message, which
            // is rendered by our fork of `annotate-snippets`, to align with our manually-rendered
            // diff. `annotate-snippets` computes the alignment of the arrow in the header based on
            // the maximum line number width in its rendered snippet. However, we don't have a
            // reasonable range to underline in an annotation, so we don't send `annotate-snippets`
            // a snippet to measure. If we commit to staying on our fork, a more robust way of
            // handling this would be to move the diff rendering in
            // `ruff_db::diagnostic::render::full` into `annotate-snippets`, likely as another
            // `DisplayLine` variant and update the `lineno_width` calculation in
            // `DisplayList::fmt`. That would handle this offset "automatically."
            let line_count = (line_count + CONTEXT_LINES).min(
                formatted
                    .source_code()
                    .count_lines(TextRange::up_to(formatted.source_code().text_len())),
            );
            let lines = OneIndexed::new(line_count as usize).unwrap_or_default();
            diagnostic.set_header_offset(lines.digits().get());

            Some(diagnostic)
        })
    }
}

/// An error that can occur while formatting a set of files.
#[derive(Error, Debug)]
pub(crate) enum FormatCommandError {
    Ignore(#[from] ignore::Error),
    Configuration(PathBuf, ScriptSettingsError),
    Parse {
        error: DisplayParseError,
        source_file: SourceFile,
        notebook_index: Option<NotebookIndex>,
    },
    Panic(Option<PathBuf>, Box<PanicError>),
    Read(Option<PathBuf>, SourceError),
    Format(Option<PathBuf>, FormatModuleError),
    Write(Option<PathBuf>, SourceError),
    RangeFormatNotSupported(Option<PathBuf>),
}

impl FormatCommandError {
    fn parse(error: ParseError, path: Option<&Path>, source_kind: &SourceKind) -> Self {
        let name = path.map_or_else(|| "-".into(), Path::to_string_lossy);
        let source_file = SourceFileBuilder::new(name, source_kind.source_code()).finish();
        let notebook_index = source_kind
            .as_ipy_notebook()
            .map(|notebook| notebook.index().clone());

        Self::Parse {
            error: DisplayParseError::from_source_kind(
                error,
                path.map(Path::to_path_buf),
                source_kind,
            ),
            source_file,
            notebook_index,
        }
    }

    fn path(&self) -> Option<&Path> {
        match self {
            Self::Ignore(err) => {
                if let ignore::Error::WithPath { path, .. } = err {
                    Some(path.as_path())
                } else {
                    None
                }
            }
            Self::Configuration(path, _) => Some(path),
            Self::Parse { error, .. } => error.path(),
            Self::Panic(path, _)
            | Self::Read(path, _)
            | Self::Format(path, _)
            | Self::Write(path, _)
            | Self::RangeFormatNotSupported(path) => path.as_deref(),
        }
    }
}

impl From<&FormatCommandError> for Diagnostic {
    fn from(error: &FormatCommandError) -> Self {
        let annotation = error.path().map(|path| {
            let file = SourceFileBuilder::new(path.to_string_lossy(), "").finish();
            let span = Span::from(file);
            let mut annotation = Annotation::primary(span);
            annotation.hide_snippet(true);
            annotation
        });

        let mut diagnostic = match error {
            FormatCommandError::Configuration(_, error) => return error.diagnostic.clone(),
            FormatCommandError::Ignore(error) => {
                Diagnostic::new(DiagnosticId::Io, Severity::Error, error)
            }
            FormatCommandError::Parse {
                error, source_file, ..
            } => {
                return Diagnostic::invalid_syntax(
                    source_file.clone(),
                    &error.error().error,
                    error.error(),
                );
            }
            FormatCommandError::Panic(path, panic_error) => {
                return create_panic_diagnostic(panic_error, path.as_deref());
            }
            FormatCommandError::Read(_, source_error)
            | FormatCommandError::Write(_, source_error) => {
                Diagnostic::new(DiagnosticId::Io, Severity::Error, source_error)
            }
            FormatCommandError::Format(_, format_module_error) => format_module_error.into(),
            FormatCommandError::RangeFormatNotSupported(_) => Diagnostic::new(
                DiagnosticId::InvalidCliOption,
                Severity::Error,
                "Range formatting is only supported for Python files.",
            ),
        };

        if let Some(annotation) = annotation {
            diagnostic.annotate(annotation);
        }

        diagnostic
    }
}

impl Display for FormatCommandError {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Ignore(err) => {
                if let ignore::Error::WithPath { path, .. } = err {
                    write!(
                        f,
                        "{}{}{} {}",
                        "Failed to format ".bold(),
                        fs::relativize_path(path).bold(),
                        ":".bold(),
                        err.io_error()
                            .map_or_else(|| err.to_string(), std::string::ToString::to_string)
                    )
                } else {
                    write!(
                        f,
                        "{header} {error}",
                        header = "Encountered error:".bold(),
                        error = err
                            .io_error()
                            .map_or_else(|| err.to_string(), std::string::ToString::to_string)
                    )
                }
            }
            Self::Configuration(path, error) => {
                write!(
                    f,
                    "{}{}",
                    "Failed to parse script metadata in ".bold(),
                    fs::relativize_path(path).bold()
                )?;
                if let Some(span) = error
                    .diagnostic
                    .primary_annotation()
                    .map(Annotation::get_span)
                    && let Some(range) = span.range()
                    && let Some(file) = span.as_ruff_file()
                {
                    write!(f, ":{}", file.to_source_code().line_column(range.start()))?;
                }
                write!(f, ": {}", error.diagnostic.headline_message())
            }
            Self::Parse { error, .. } => {
                write!(f, "{error}")
            }
            Self::Read(path, err) => {
                if let Some(path) = path {
                    write!(
                        f,
                        "{}{}{} {err}",
                        "Failed to read ".bold(),
                        fs::relativize_path(path).bold(),
                        ":".bold()
                    )
                } else {
                    write!(f, "{header} {err}", header = "Failed to read:".bold())
                }
            }
            Self::Write(path, err) => {
                if let Some(path) = path {
                    write!(
                        f,
                        "{}{}{} {err}",
                        "Failed to write ".bold(),
                        fs::relativize_path(path).bold(),
                        ":".bold()
                    )
                } else {
                    write!(f, "{header} {err}", header = "Failed to write:".bold())
                }
            }
            Self::Format(path, err) => {
                if let Some(path) = path {
                    write!(
                        f,
                        "{}{}{} {err}",
                        "Failed to format ".bold(),
                        fs::relativize_path(path).bold(),
                        ":".bold()
                    )
                } else {
                    write!(f, "{header} {err}", header = "Failed to format:".bold())
                }
            }
            Self::RangeFormatNotSupported(path) => {
                if let Some(path) = path {
                    write!(
                        f,
                        "{header}{path}{colon} Range formatting is only supported for Python files.",
                        header = "Failed to format ".bold(),
                        path = fs::relativize_path(path).bold(),
                        colon = ":".bold()
                    )
                } else {
                    write!(
                        f,
                        "{header} Range formatting is only supported for Python files",
                        header = "Failed to format:".bold()
                    )
                }
            }
            Self::Panic(path, err) => {
                let message = r"This indicates a bug in Ruff. If you could open an issue at:

    https://github.com/astral-sh/ruff/issues/new?title=%5BFormatter%20panic%5D

...with the relevant file contents, the `pyproject.toml` settings, and the following stack trace, we'd be very appreciative!
";
                if let Some(path) = path {
                    write!(
                        f,
                        "{}{}{} {message}\n{err}",
                        "Panicked while formatting ".bold(),
                        fs::relativize_path(path).bold(),
                        ":".bold()
                    )
                } else {
                    write!(
                        f,
                        "{} {message}\n{err}",
                        "Panicked while formatting.".bold()
                    )
                }
            }
        }
    }
}

#[derive(Debug)]
struct ModifiedRange {
    unformatted: TextRange,
    formatted: TextRange,
}

impl ModifiedRange {
    /// Determine the range that differs between `unformatted` and `formatted`.
    ///
    /// If the two inputs are equal, the returned ranges will be empty.
    fn new(unformatted: &SourceKind, formatted: &SourceKind) -> Self {
        let unformatted = unformatted.source_code();
        let formatted = formatted.source_code();

        let mut prefix_length = TextSize::ZERO;
        for (unformatted, formatted) in unformatted.chars().zip(formatted.chars()) {
            if unformatted != formatted {
                break;
            }
            prefix_length += unformatted.text_len();
        }

        // For the ends of the ranges, track the length of the common suffix and then subtract that
        // from each total text length. Unlike for `start`, the character offsets are very unlikely
        // to be equal, so they need to be treated separately.
        let mut suffix_length = TextSize::ZERO;
        for (old, new) in unformatted[prefix_length.to_usize()..]
            .chars()
            .rev()
            .zip(formatted[prefix_length.to_usize()..].chars().rev())
        {
            if old != new {
                break;
            }
            suffix_length += old.text_len();
        }

        let unformatted_range =
            TextRange::new(prefix_length, unformatted.text_len() - suffix_length);
        let formatted_range = TextRange::new(prefix_length, formatted.text_len() - suffix_length);

        Self {
            unformatted: unformatted_range,
            formatted: formatted_range,
        }
    }
}

pub(super) fn warn_incompatible_formatter_settings<'a>(
    settings: impl Iterator<Item = &'a Settings> + Clone,
) {
    // First, collect all rules that are incompatible regardless of the linter-specific settings.
    let mut incompatible_rules = FxHashSet::default();
    for setting in settings.clone() {
        for rule in [
            // Flags missing trailing commas when all arguments are on its own line:
            // ```python
            // def args(
            //     aaaaaaaa, bbbbbbbbb, cccccccccc, ddddddddd, eeeeeeee, ffffff, gggggggggggg, hhhh
            // ):
            //     pass
            // ```
            Rule::MissingTrailingComma,
            // The formatter always removes blank lines before the docstring.
            Rule::IncorrectBlankLineBeforeClassDocstring,
        ] {
            if setting.linter.rules.enabled(rule) {
                incompatible_rules.insert(rule);
            }
        }
    }

    if !incompatible_rules.is_empty() {
        let mut rule_names: Vec<_> = incompatible_rules
            .into_iter()
            .map(|rule| format!("{:#}", rule.name_and_code()))
            .collect();
        rule_names.sort();
        if let [rule] = rule_names.as_slice() {
            warn_user_once_by_message!(
                "The following rule may cause conflicts when used with the formatter: {rule}. To avoid unexpected behavior, we recommend disabling this rule, either by removing it from the `lint.select` or `lint.extend-select` configuration, or adding it to the `lint.ignore` configuration."
            );
        } else {
            warn_user_once_by_message!(
                "The following rules may cause conflicts when used with the formatter: {}. To avoid unexpected behavior, we recommend disabling these rules, either by removing them from the `lint.select` or `lint.extend-select` configuration, or adding them to the `lint.ignore` configuration.",
                rule_names.join(", ")
            );
        }
    }

    // Next, validate settings-specific incompatibilities.
    for setting in settings {
        // Validate all rules that rely on tab styles.
        if setting.linter.rules.enabled(Rule::TabIndentation)
            && setting.formatter.indent_style.is_tab()
        {
            warn_user_once!(
                "The `format.indent-style=\"tab\"` option is incompatible with {tab_indent:#}, which lints against all uses of tabs. We recommend disabling these rules when using the formatter, which enforces a consistent indentation style. Alternatively, set the `format.indent-style` option to `\"space\"`.",
                tab_indent = Rule::TabIndentation.name_and_code()
            );
        }

        if !setting
            .linter
            .rules
            .enabled(Rule::SingleLineImplicitStringConcatenation)
            && setting
                .linter
                .rules
                .enabled(Rule::MultiLineImplicitStringConcatenation)
            && !setting.linter.flake8_implicit_str_concat.allow_multiline
        {
            warn_user_once!(
                "The `lint.flake8-implicit-str-concat.allow-multiline = false` option is incompatible with the formatter unless {implicit_string_concat:#} is enabled. We recommend enabling {implicit_string_concat:#} or setting `allow-multiline=true`.",
                implicit_string_concat =
                    Rule::SingleLineImplicitStringConcatenation.name_and_code()
            );
        }

        // Validate all rules that rely on tab styles.
        if setting.linter.rules.enabled(Rule::DocstringTabIndentation)
            && setting.formatter.indent_style.is_tab()
        {
            warn_user_once!(
                "The `format.indent-style=\"tab\"` option is incompatible with {docstring_tab_indent:#}, with requires space-based indentation. We recommend disabling these rules when using the formatter, which enforces a consistent indentation style. Alternatively, set the `format.indent-style` option to `\"space\"`.",
                docstring_tab_indent = Rule::DocstringTabIndentation.name_and_code()
            );
        }

        // Validate all rules that rely on quote styles.
        if setting
            .linter
            .rules
            .any_enabled(&[Rule::BadQuotesInlineString, Rule::AvoidableEscapedQuote])
        {
            match (
                setting.linter.flake8_quotes.inline_quotes,
                setting.formatter.quote_style,
            ) {
                (Quote::Double, QuoteStyle::Single) => {
                    warn_user_once!(
                        "The `flake8-quotes.inline-quotes=\"double\"` option is incompatible with the formatter's `format.quote-style=\"single\"`. We recommend disabling {bad_quotes_inline:#} and {avoidable_escaped_quote:#} when using the formatter, which enforces a consistent quote style. Alternatively, set both options to either `\"single\"` or `\"double\"`.",
                        bad_quotes_inline = Rule::BadQuotesInlineString.name_and_code(),
                        avoidable_escaped_quote = Rule::AvoidableEscapedQuote.name_and_code()
                    );
                }
                (Quote::Single, QuoteStyle::Double) => {
                    warn_user_once!(
                        "The `flake8-quotes.inline-quotes=\"single\"` option is incompatible with the formatter's `format.quote-style=\"double\"`. We recommend disabling {bad_quotes_inline:#} and {avoidable_escaped_quote:#} when using the formatter, which enforces a consistent quote style. Alternatively, set both options to either `\"single\"` or `\"double\"`.",
                        bad_quotes_inline = Rule::BadQuotesInlineString.name_and_code(),
                        avoidable_escaped_quote = Rule::AvoidableEscapedQuote.name_and_code()
                    );
                }
                _ => {}
            }
        }

        if setting.linter.rules.enabled(Rule::BadQuotesMultilineString)
            && setting.linter.flake8_quotes.multiline_quotes == Quote::Single
            && matches!(
                setting.formatter.quote_style,
                QuoteStyle::Single | QuoteStyle::Double
            )
        {
            warn_user_once!(
                "The `flake8-quotes.multiline-quotes=\"single\"` option is incompatible with the formatter. We recommend disabling {bad_quotes_multiline:#} when using the formatter, which enforces double quotes for multiline strings. Alternatively, set the `flake8-quotes.multiline-quotes` option to `\"double\"`.`",
                bad_quotes_multiline = Rule::BadQuotesMultilineString.name_and_code()
            );
        }

        if setting.linter.rules.enabled(Rule::BadQuotesDocstring)
            && setting.linter.flake8_quotes.docstring_quotes == Quote::Single
            && matches!(
                setting.formatter.quote_style,
                QuoteStyle::Single | QuoteStyle::Double
            )
        {
            warn_user_once!(
                "The `flake8-quotes.docstring-quotes=\"single\"` option is incompatible with the formatter. We recommend disabling {bad_quotes_docstring:#} when using the formatter, which enforces double quotes for docstrings. Alternatively, set the `flake8-quotes.docstring-quotes` option to `\"double\"`.`",
                bad_quotes_docstring = Rule::BadQuotesDocstring.name_and_code()
            );
        }

        // Validate all isort settings.
        if setting.linter.rules.enabled(Rule::UnsortedImports) {
            // The formatter removes empty lines if the value is larger than 2 but always inserts a empty line after imports.
            // Two empty lines are okay because `isort` only uses this setting for top-level imports (not in nested blocks).
            if !matches!(setting.linter.isort.lines_after_imports, 1 | 2 | -1) {
                warn_user_once!(
                    "The isort option `isort.lines-after-imports` with a value other than `-1`, `1` or `2` is incompatible with the formatter. To avoid unexpected behavior, we recommend setting the option to one of: `2`, `1`, or `-1` (default)."
                );
            }

            // Values larger than two get reduced to one line by the formatter if the import is in a nested block.
            if setting.linter.isort.lines_between_types > 1 {
                warn_user_once!(
                    "The isort option `isort.lines-between-types` with a value greater than 1 is incompatible with the formatter. To avoid unexpected behavior, we recommend setting the option to one of: `1` or `0` (default)."
                );
            }

            // isort inserts a trailing comma which the formatter preserves, but only if `skip-magic-trailing-comma` isn't false.
            // This isn't relevant when using `force-single-line`, since isort will never include a trailing comma in that case.
            if setting.formatter.magic_trailing_comma.is_ignore()
                && !setting.linter.isort.force_single_line
            {
                if setting.linter.isort.force_wrap_aliases {
                    warn_user_once!(
                        "The isort option `isort.force-wrap-aliases` is incompatible with the formatter `format.skip-magic-trailing-comma=true` option. To avoid unexpected behavior, we recommend either setting `isort.force-wrap-aliases=false` or `format.skip-magic-trailing-comma=false`."
                    );
                }

                if setting.linter.isort.split_on_trailing_comma {
                    warn_user_once!(
                        "The isort option `isort.split-on-trailing-comma` is incompatible with the formatter `format.skip-magic-trailing-comma=true` option. To avoid unexpected behavior, we recommend either setting `isort.split-on-trailing-comma=false` or `format.skip-magic-trailing-comma=false`."
                    );
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use std::io;
    use std::ops::Range;
    use std::path::PathBuf;

    use ignore::Error;
    use insta::assert_snapshot;

    use ruff_db::panic::catch_unwind;
    use ruff_linter::settings::types::{OutputFormat, PreviewMode};
    use ruff_linter::source_kind::{SourceError, SourceKind};
    use ruff_python_formatter::FormatModuleError;
    use ruff_python_parser::{ParseError, ParseErrorType};
    use ruff_text_size::{TextRange, TextSize};
    use test_case::test_case;

    use crate::commands::format::{FormatCommandError, FormatMode, FormatResults, ModifiedRange};

    #[test]
    fn error_diagnostics() -> anyhow::Result<()> {
        let path = PathBuf::from("test.py");
        let source_kind = SourceKind::Python {
            code: "1".to_string(),
            is_stub: false,
        };

        let panic_error = catch_unwind(|| {
            panic!("Test panic for FormatCommandError");
        })
        .unwrap_err();

        let errors = [
            FormatCommandError::Ignore(Error::WithPath {
                path: path.clone(),
                err: Box::new(Error::Io(io::Error::new(
                    io::ErrorKind::PermissionDenied,
                    "Permission denied",
                ))),
            }),
            FormatCommandError::parse(
                ParseError {
                    error: ParseErrorType::UnexpectedIndentation,
                    location: TextRange::default(),
                },
                Some(&path),
                &source_kind,
            ),
            FormatCommandError::Panic(Some(path.clone()), Box::new(panic_error)),
            FormatCommandError::Read(
                Some(path.clone()),
                SourceError::Io(io::Error::new(io::ErrorKind::NotFound, "File not found")),
            ),
            FormatCommandError::Format(
                Some(path.clone()),
                FormatModuleError::ParseError(ParseError {
                    error: ParseErrorType::EmptySlice,
                    location: TextRange::default(),
                }),
            ),
            FormatCommandError::Write(
                Some(path.clone()),
                SourceError::Io(io::Error::new(
                    io::ErrorKind::PermissionDenied,
                    "Cannot write to file",
                )),
            ),
            FormatCommandError::RangeFormatNotSupported(Some(path)),
        ];

        let results = FormatResults::new(&[], FormatMode::Check);
        let mut buf = Vec::new();
        results.write_changed(&mut buf, OutputFormat::Full, PreviewMode::Disabled, &errors)?;

        let mut settings = insta::Settings::clone_current();
        settings.add_filter(r"(Panicked at) [^:]+:\d+:\d+", "$1 <location>");
        let _s = settings.bind_to_scope();

        assert_snapshot!(str::from_utf8(&buf)?, @"
        panic: Panicked at <location> when checking `test.py`: `Test panic for FormatCommandError`
        --> test.py:1:1
        info: This indicates a bug in Ruff.
        info: If you could open an issue at https://github.com/astral-sh/ruff/issues/new?title=%5Bpanic%5D, we'd be very appreciative!
        info: run with `RUST_BACKTRACE=1` environment variable to show the full backtrace information

        io: Cannot write to file
        --> test.py:1:1

        io: File not found
        --> test.py:1:1

        io: test.py: Permission denied
        --> test.py:1:1

        invalid-syntax: Unexpected indentation
         --> test.py:1:1
          |
        1 | 1
          | ^

        invalid-cli-option: Range formatting is only supported for Python files.
        --> test.py:1:1

        internal-error: Expected index or slice expression
        --> test.py:1:1
        ");

        Ok(())
    }

    #[test_case("abcdef", "abcXYdef", 3..3, 3..5; "insertion")]
    #[test_case("abcXYdef", "abcdef", 3..5, 3..3; "deletion")]
    #[test_case("abcXdef", "abcYdef", 3..4, 3..4; "modification")]
    #[test_case("abc", "abcX", 3..3, 3..4; "strict_prefix")]
    #[test_case("", "", 0..0, 0..0; "empty")]
    #[test_case("abc", "abc", 3..3, 3..3; "equal")]
    fn modified_range(
        unformatted: &str,
        formatted: &str,
        expect_unformatted: Range<u32>,
        expect_formatted: Range<u32>,
    ) {
        let mr = ModifiedRange::new(
            &SourceKind::Python {
                code: unformatted.to_string(),
                is_stub: false,
            },
            &SourceKind::Python {
                code: formatted.to_string(),
                is_stub: false,
            },
        );
        assert_eq!(
            mr.unformatted,
            TextRange::new(
                TextSize::new(expect_unformatted.start),
                TextSize::new(expect_unformatted.end)
            )
        );
        assert_eq!(
            mr.formatted,
            TextRange::new(
                TextSize::new(expect_formatted.start),
                TextSize::new(expect_formatted.end)
            )
        );
    }
}
