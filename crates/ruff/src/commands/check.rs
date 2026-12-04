use std::fmt::Write;
use std::io;
use std::path::{Path, PathBuf};
use std::time::Instant;

use anyhow::Result;
use colored::Colorize;
use ignore::Error;
use log::{debug, warn};
#[cfg(not(target_family = "wasm"))]
use rayon::prelude::*;
use ruff_linter::message::{RenderContext, create_panic_diagnostic};
use ruff_python_ast::{SourceType, TomlSourceType};
use rustc_hash::FxHashMap;

use ruff_db::diagnostic::Diagnostic;
use ruff_db::panic::catch_unwind;
use ruff_linter::package::PackageRoot;
use ruff_linter::registry::Rule;
use ruff_linter::settings::flags;
use ruff_linter::settings::types::UnsafeFixes;
use ruff_linter::{IOError, Violation, fs, warn_user_once};
use ruff_source_file::SourceFileBuilder;
use ruff_text_size::TextRange;
use ruff_workspace::resolver::{
    Project, ResolvedFile, RootProject, match_exclusion, project_files_in_path,
};

use crate::args::ConfigArguments;
use crate::cache::{Cache, PackageCacheMap, PackageCaches};
use crate::diagnostics::Diagnostics;

/// Run the linter over a collection of files.
pub(crate) fn check(
    files: &[PathBuf],
    root_project: &RootProject,
    config_arguments: &ConfigArguments,
    cache: flags::Cache,
    noqa: flags::Noqa,
    fix_mode: flags::FixMode,
    unsafe_fixes: UnsafeFixes,
) -> Result<Diagnostics> {
    // Collect all the Python files to check.
    let start = Instant::now();
    let (mut paths, resolver) = project_files_in_path(files, root_project, config_arguments)?;
    debug!("Identified files to lint in: {:?}", start.elapsed());

    // Filter out paths for file types not supported for linting
    paths.retain(|path| {
        if let Ok(ResolvedFile::Root(path) | ResolvedFile::Nested(path)) = path {
            matches!(
                SourceType::from(path),
                SourceType::Python(_)
                    | SourceType::Toml(TomlSourceType::Pyproject | TomlSourceType::Ruff)
            )
        } else {
            true
        }
    });

    if paths.is_empty() {
        warn_user_once!("No Python files found under the given path(s)");
        return Ok(Diagnostics::default());
    }

    // Discover the package root for each Python file.
    let package_roots = resolver.package_roots(
        &paths
            .iter()
            .flatten()
            .map(ResolvedFile::path)
            .collect::<Vec<_>>(),
    );

    // Load the caches.
    let caches = if cache.is_enabled() {
        Some(PackageCacheMap::init(&package_roots, &resolver))
    } else {
        None
    };

    let start = Instant::now();
    let diagnostics_per_file = paths.par_iter().filter_map(|resolved_file| {
        let result = match resolved_file {
            Ok(resolved_file) => {
                let path = resolved_file.path();
                let package = path
                    .parent()
                    .and_then(|parent| package_roots.get(parent))
                    .and_then(|package| *package);

                let project = resolver.resolve_with_path(path);
                let settings = &project.settings;

                if (settings.file_resolver.force_exclude || !resolved_file.is_root())
                    && match_exclusion(
                        resolved_file.path(),
                        resolved_file.file_name(),
                        &settings.linter.exclude,
                    )
                {
                    return None;
                }

                let cache_root = package
                    .map(PackageRoot::path)
                    .unwrap_or_else(|| path.parent().unwrap_or(path));
                let cache = caches.get(cache_root);

                lint_path(
                    path,
                    package,
                    &package_roots,
                    project,
                    config_arguments,
                    cache,
                    noqa,
                    fix_mode,
                    unsafe_fixes,
                )
                .map_err(|e| {
                    (Some(path.to_path_buf()), {
                        let mut error = e.to_string();
                        for cause in e.chain() {
                            write!(&mut error, "\n  Cause: {cause}").unwrap();
                        }
                        error
                    })
                })
            }
            Err(e) => Err((
                if let Error::WithPath { path, .. } = e {
                    Some(path.clone())
                } else {
                    None
                },
                e.io_error()
                    .map_or_else(|| e.to_string(), io::Error::to_string),
            )),
        };

        Some(result.unwrap_or_else(|(path, message)| {
            if let Some(path) = &path {
                let settings = resolver.resolve(path);
                if settings.linter.rules.enabled(Rule::IOError) {
                    let dummy =
                        SourceFileBuilder::new(path.to_string_lossy().as_ref(), "").finish();

                    Diagnostics::new(
                        vec![IOError { message }.into_diagnostic(TextRange::default(), &dummy)],
                        FxHashMap::default(),
                    )
                } else {
                    warn!(
                        "{}{}{} {message}",
                        "Failed to lint ".bold(),
                        fs::relativize_path(path).bold(),
                        ":".bold()
                    );
                    Diagnostics::default()
                }
            } else {
                warn!("{} {message}", "Encountered error:".bold());
                Diagnostics::default()
            }
        }))
    });

    let results = diagnostics_per_file
        .fold(CheckResults::default, CheckResults::add_file)
        .reduce(CheckResults::default, CheckResults::combine);
    let checked_files = results.checked_files;
    let all_diagnostics = results.finish();

    // Store the caches.
    caches.persist()?;

    let duration = start.elapsed();
    debug!("Checked {checked_files:?} files in: {duration:?}");

    Ok(all_diagnostics)
}

#[derive(Default)]
struct CheckResults {
    checked_files: usize,
    /// Fix counts and notebook indexes accumulated in discovery order.
    combined: Diagnostics,
    /// Non-empty diagnostic lists, each sorted by rendering order on its worker.
    batches: Vec<Vec<Diagnostic>>,
}

impl CheckResults {
    fn add_file(mut self, mut file: Diagnostics) -> Self {
        self.checked_files += 1;
        if !file.inner.is_empty() {
            file.sort();
            self.batches.push(std::mem::take(&mut file.inner));
        }
        self.combined += file;
        self
    }

    fn combine(mut self, other: Self) -> Self {
        self.checked_files += other.checked_files;
        self.combined += other.combined;
        self.batches.extend(other.batches);
        self
    }

    fn finish(self) -> Diagnostics {
        // Rendering groups diagnostics by path, so each file usually occupies a
        // disjoint range. Order these batches by their first diagnostic.
        let Self {
            mut combined,
            mut batches,
            ..
        } = self;
        let context = RenderContext::new(&combined.notebook_indexes);
        let mut ordered: Vec<_> = batches.iter_mut().collect();
        ordered.sort_by(|left, right| {
            left[0]
                .rendering_sort_key(&context)
                .cmp(&right[0].rendering_sort_key(&context))
        });

        combined
            .inner
            .reserve(ordered.iter().map(|batch| batch.len()).sum());
        if ordered.is_sorted_by(|left, right| {
            left[left.len() - 1].rendering_sort_key(&context)
                < right[0].rendering_sort_key(&context)
        }) {
            for batch in ordered {
                combined.inner.append(batch);
            }
        } else {
            // Distinct paths can have the same lossy display name. Start from discovery
            // order so the stable sort preserves ties across overlapping batches.
            combined.inner.extend(batches.into_iter().flatten());
            combined.sort();
        }
        combined
    }
}

/// Wraps [`lint_path`](crate::diagnostics::lint_path) in a [`catch_unwind`](std::panic::catch_unwind) and emits
/// a diagnostic if the linting the file panics.
#[expect(clippy::too_many_arguments)]
fn lint_path(
    path: &Path,
    package: Option<PackageRoot<'_>>,
    package_roots: &FxHashMap<&Path, Option<PackageRoot<'_>>>,
    project: &Project,
    overrides: &ConfigArguments,
    cache: Option<&Cache>,
    noqa: flags::Noqa,
    fix_mode: flags::FixMode,
    unsafe_fixes: UnsafeFixes,
) -> Result<Diagnostics> {
    let result = catch_unwind(|| {
        crate::diagnostics::lint_path(
            path,
            package,
            package_roots,
            project,
            overrides,
            cache,
            noqa,
            fix_mode,
            unsafe_fixes,
        )
    });

    match result {
        Ok(inner) => inner,
        Err(error) => {
            let diagnostic = create_panic_diagnostic(&error, Some(path));
            Ok(Diagnostics::new(vec![diagnostic], FxHashMap::default()))
        }
    }
}

#[cfg(test)]
#[cfg(unix)]
mod test {
    use std::fs;
    use std::os::unix::fs::OpenOptionsExt;

    use anyhow::Result;
    use rustc_hash::FxHashMap;
    use tempfile::TempDir;

    use ruff_db::diagnostic::DisplayDiagnosticConfig;
    use ruff_db::diagnostic::render::{ConciseRenderer, Renderer};
    use ruff_linter::UnresolvedRuleSelector;
    use ruff_linter::message::RenderContext;
    use ruff_linter::registry::Rule;
    use ruff_linter::settings::flags;
    use ruff_linter::settings::types::UnsafeFixes;
    use ruff_workspace::configuration::{Configuration, RuleSelection};
    use ruff_workspace::resolver::{Project, PyprojectDiscoveryStrategy, RootProject};

    use crate::args::ConfigArguments;

    use super::check;

    /// We check that regular python files, pyproject.toml and jupyter notebooks all handle io
    /// errors gracefully
    #[test]
    fn unreadable_files() -> Result<()> {
        let path = "E902.py";
        let rule_code = Rule::IOError;

        // Create inaccessible files
        let tempdir = TempDir::new()?;
        let pyproject_toml = tempdir.path().join("pyproject.toml");
        let python_file = tempdir.path().join("code.py");
        let notebook = tempdir.path().join("notebook.ipynb");
        for file in [&pyproject_toml, &python_file, &notebook] {
            fs::OpenOptions::new()
                .create(true)
                .truncate(true)
                .write(true)
                .mode(0o000)
                .open(file)?;
        }

        // Configure
        let snapshot = format!("{}_{}", rule_code.name(), path);
        // invalid pyproject.toml is not active by default
        let mut configuration = Configuration::default();
        configuration.lint.rule_selections.push(RuleSelection {
            select: Some(vec![
                UnresolvedRuleSelector::cli("E902"),
                UnresolvedRuleSelector::cli("RUF200"),
            ]),
            ..RuleSelection::default()
        });
        let overrides = ConfigArguments::default();
        let root_project = RootProject {
            strategy: PyprojectDiscoveryStrategy::Fixed,
            project: Project::resolve(configuration, tempdir.path(), &overrides)?,
        };

        // Run
        let diagnostics = check(
            &[tempdir.path().to_path_buf()],
            &root_project,
            &overrides,
            flags::Cache::Disabled,
            flags::Noqa::Disabled,
            flags::FixMode::Generate,
            UnsafeFixes::Enabled,
        )
        .unwrap();

        let config = DisplayDiagnosticConfig::new("ruff").hide_severity(true);
        let messages = ConciseRenderer::new(&RenderContext::new(&FxHashMap::default()), &config)
            .display(&diagnostics.inner)
            .to_string();

        insta::with_settings!({
            omit_expression => true,
            filters => vec![
                // The tempdir is always different (and platform dependent)
                (tempdir.path().to_str().unwrap(), "/home/ferris/project"),
            ]
        }, {
            insta::assert_snapshot!(snapshot, messages);
        });
        Ok(())
    }
}

#[cfg(test)]
mod ordering_tests {
    use super::{CheckResults, Diagnostics};
    use ruff_db::diagnostic::Diagnostic;
    use ruff_source_file::SourceFileBuilder;
    use ruff_text_size::TextRange;
    use rustc_hash::FxHashMap;

    #[test]
    fn merge_preserves_ties_between_overlapping_batches() {
        let file = SourceFileBuilder::new("a.py", "abc").finish();
        let diagnostic = |start: u32, end: u32| {
            Diagnostic::invalid_syntax(
                file.clone(),
                "error",
                TextRange::new(start.into(), end.into()),
            )
        };
        // Rendering order compares the start offset and ignores the end offset.
        let first = diagnostic(1, 2);
        let tied = diagnostic(1, 3);
        let earlier = diagnostic(0, 1);
        let merged = [
            Diagnostics::new(vec![first.clone()], FxHashMap::default()),
            Diagnostics::new(vec![earlier.clone(), tied.clone()], FxHashMap::default()),
        ]
        .into_iter()
        .fold(CheckResults::default(), CheckResults::add_file)
        .finish();
        assert_eq!(merged.inner, [earlier, first, tied]);
    }
}
