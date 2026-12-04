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
use ruff_linter::message::{create_panic_diagnostic, render_context};
use ruff_python_ast::{SourceType, TomlSourceType};
use rustc_hash::FxHashMap;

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
use crate::db::CheckDatabase;
use crate::diagnostics::Diagnostics;

/// Run the linter over a collection of files.
#[expect(clippy::too_many_arguments)]
pub(crate) fn check(
    db: &CheckDatabase,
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
    let check_file = |db: &mut CheckDatabase, resolved_file: &Result<ResolvedFile, Error>| {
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
                    db,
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
    };

    // Aggregate the diagnostics of all checked files and count the checked files.
    // This can't be a regular for loop because we use `par_iter`.
    let (mut all_diagnostics, checked_files) = paths
        .par_iter()
        .map_with(db.clone(), check_file)
        .flatten_iter()
        .fold(
            || (Diagnostics::default(), 0u64),
            |(all_diagnostics, checked_files), file_diagnostics| {
                (all_diagnostics + file_diagnostics, checked_files + 1)
            },
        )
        .reduce(
            || (Diagnostics::default(), 0u64),
            |a, b| (a.0 + b.0, a.1 + b.1),
        );

    let context = render_context(&all_diagnostics.notebook_indexes).with_db(db);
    all_diagnostics.inner.sort_by(|a, b| {
        a.rendering_sort_key(context)
            .cmp(&b.rendering_sort_key(context))
    });

    // Store the caches.
    caches.persist()?;

    let duration = start.elapsed();
    debug!("Checked {checked_files:?} files in: {duration:?}");

    Ok(all_diagnostics)
}

/// Wraps [`lint_path`](crate::diagnostics::lint_path) in a [`catch_unwind`](std::panic::catch_unwind) and emits
/// a diagnostic if the linting the file panics.
#[expect(clippy::too_many_arguments)]
fn lint_path(
    db: &CheckDatabase,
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
            db,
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
    use tempfile::TempDir;

    use ruff_db::diagnostic::DisplayDiagnosticConfig;
    use ruff_db::diagnostic::render::{ConciseRenderer, Renderer};
    use ruff_linter::UnresolvedRuleSelector;
    use ruff_linter::registry::Rule;
    use ruff_linter::settings::flags;
    use ruff_linter::settings::types::UnsafeFixes;
    use ruff_workspace::configuration::{Configuration, RuleSelection};
    use ruff_workspace::resolver::{Project, PyprojectDiscoveryStrategy, RootProject};

    use crate::args::ConfigArguments;

    use super::{CheckDatabase, check};
    use ruff_db::files::system_path_to_file;
    use ruff_db::system::SystemPath;

    #[test]
    fn watch_pass_reuses_file_identity_and_refreshes_contents() -> Result<()> {
        let dir = TempDir::new()?;
        let module = dir.path().join("a.py");
        let stub = dir.path().join("b.pyi");
        fs::write(&module, "first_missing_name()\n")?;
        fs::write(&stub, "x: MissingType\n")?;

        let overrides = ConfigArguments::default();
        let root = RootProject {
            strategy: PyprojectDiscoveryStrategy::Fixed,
            project: Project::resolve(Configuration::default(), dir.path(), &overrides)?,
        };
        let run = |db: &CheckDatabase| {
            check(
                db,
                &[dir.path().to_owned()],
                &root,
                &overrides,
                flags::Cache::Disabled,
                flags::Noqa::Enabled,
                flags::FixMode::Generate,
                UnsafeFixes::Disabled,
            )
        };

        let mut db = CheckDatabase::new();
        let initial = run(&db)?;
        let module_file = system_path_to_file(&db, SystemPath::from_std_path(&module).unwrap())?;
        let stub_file = system_path_to_file(&db, SystemPath::from_std_path(&stub).unwrap())?;
        assert_eq!(initial.inner.len(), 2);
        assert_eq!(
            initial.inner[0].expect_primary_span().expect_ty_file(),
            module_file
        );
        assert_eq!(
            initial.inner[1].expect_primary_span().expect_ty_file(),
            stub_file
        );

        // Simulate a watch event for a save that preserves the timestamp.
        let modified = fs::metadata(&module)?.modified()?;
        fs::write(&module, "\nsecond_missing_name()\n")?;
        fs::File::options()
            .write(true)
            .open(&module)?
            .set_modified(modified)?;
        fs::remove_file(stub)?;
        db.refresh();

        let next = run(&db)?;
        assert_eq!(next.inner.len(), 1);
        assert_eq!(
            next.inner[0].expect_primary_span().expect_ty_file(),
            module_file
        );
        assert!(!stub_file.exists(&db));
        let config = DisplayDiagnosticConfig::new("ruff");
        let rendered = ConciseRenderer::new(&db, &config)
            .display(&next.inner)
            .to_string();
        assert!(rendered.contains("a.py:2:1"), "{rendered}");
        assert!(rendered.contains("second_missing_name"), "{rendered}");
        Ok(())
    }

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
        let db = CheckDatabase::new();
        let diagnostics = check(
            &db,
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
        let messages = ConciseRenderer::new(&db, &config)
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
