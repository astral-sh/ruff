use std::fmt::Debug;
use std::fs;
use std::hash::Hasher;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, SystemTime};

use anyhow::{Context, Result};
use itertools::Itertools;
use log::error;
use rayon::iter::ParallelIterator;
use rayon::iter::{IntoParallelIterator, ParallelBridge};
use rustc_hash::FxHashMap;
use tempfile::NamedTempFile;

use ruff_cache::{CacheKey, CacheKeyHasher};
use ruff_linter::package::PackageRoot;
use ruff_linter::settings::types::PreviewMode;
use ruff_linter::{VERSION, warn_user};
use ruff_macros::CacheKey;
use ruff_python_ast::SourceType;
use ruff_workspace::Settings;
use ruff_workspace::resolver::Resolver;
use ruff_workspace::script::{Script, should_read_script_metadata};

use crate::args::ConfigArguments;

/// [`Path`] that is relative to the package root in [`PackageCache`].
pub(crate) type RelativePath = Path;
/// [`PathBuf`] that is relative to the package root in [`PackageCache`].
pub(crate) type RelativePathBuf = PathBuf;

/// Part of the file key because an explicit Python target can override a script's
/// requirement while leaving the project's target and package cache key unchanged.
#[derive(Clone, Copy, CacheKey)]
pub(crate) enum ScriptCacheMode {
    /// Script metadata is disabled for this file.
    MetadataDisabled,
    /// Cache only scripts with no Ruff settings or Python requirement.
    ProjectOnly,
    /// A Python requirement is cacheable because it changes with the source.
    AllowRequirements,
}

impl ScriptCacheMode {
    pub(crate) fn new(
        preview: PreviewMode,
        source_type: SourceType,
        overrides: &ConfigArguments,
    ) -> Self {
        if !should_read_script_metadata(preview, source_type) {
            Self::MetadataDisabled
        } else if overrides.overrides_script_target() {
            Self::ProjectOnly
        } else {
            Self::AllowRequirements
        }
    }

    pub(crate) fn allows(self, script: Option<&Script>) -> bool {
        match (self, script) {
            (Self::MetadataDisabled, _) | (_, None) => true,
            (Self::ProjectOnly, Some(script)) => !script.declares_settings(),
            (Self::AllowRequirements, Some(script)) => !script.has_ruff_table(),
        }
    }
}

#[derive(CacheKey)]
pub(crate) struct FileCacheKey {
    /// Timestamp when the file was last modified before the (cached) check.
    file_last_modified: SystemTime,
    /// Permissions of the file before the (cached) check.
    file_permissions_mode: u32,
    /// Runs with different script cache modes can share a package cache.
    script_mode: ScriptCacheMode,
}

impl FileCacheKey {
    pub(crate) fn from_path(path: &Path, script_mode: ScriptCacheMode) -> io::Result<FileCacheKey> {
        // Construct a cache key for the file
        let metadata = path.metadata()?;

        #[cfg(unix)]
        let permissions = {
            use std::os::unix::fs::PermissionsExt;
            metadata.permissions().mode()
        };
        #[cfg(windows)]
        let permissions: u32 = metadata.permissions().readonly().into();

        Ok(FileCacheKey {
            file_last_modified: metadata.modified()?,
            file_permissions_mode: permissions,
            script_mode,
        })
    }
}

/// Cache.
///
/// `Cache` holds everything required to display the diagnostics for a single
/// package. The on-disk representation is represented in [`PackageCache`] (and
/// related) types.
///
/// This type manages the cache file, reading it from disk and writing it back
/// to disk (if required).
#[derive(Debug)]
pub(crate) struct Cache {
    /// Location of the cache.
    path: PathBuf,
    /// Package cache read from disk.
    package: PackageCache,
    /// Changes made compared to the (current) `package`.
    ///
    /// Files that are linted, but are not in `package.files` or are in
    /// `package.files` but are outdated. This gets merged with `package.files`
    /// when the cache is written back to disk in [`Cache::store`].
    changes: Mutex<Vec<Change>>,
    /// The "current" timestamp used as cache for the updates of
    /// [`FileCache::last_seen`]
    #[expect(clippy::struct_field_names)]
    last_seen_cache: u64,
}

impl Cache {
    /// Open or create a new cache.
    ///
    /// `package_root` is the path to root of the package that is contained
    /// within this cache and must be canonicalized (to avoid considering `./`
    /// and `../project` being different).
    ///
    /// Finally `settings` is used to ensure we don't open a cache for different
    /// settings. It also defines the directory where to store the cache.
    fn open(package_root: PathBuf, settings: &Settings) -> Self {
        debug_assert!(package_root.is_absolute(), "package root not canonicalized");

        let key = format!("{}", cache_key(&package_root, settings));
        let path = PathBuf::from_iter([&settings.cache_dir, Path::new(VERSION), Path::new(&key)]);

        let serialized = match fs::read(&path) {
            Ok(serialized) => serialized,
            Err(err) if err.kind() == io::ErrorKind::NotFound => {
                // No cache exist yet, return an empty cache.
                return Cache::empty(path, package_root);
            }
            Err(err) => {
                warn_user!("Failed to open cache file `{}`: {err}", path.display());
                return Cache::empty(path, package_root);
            }
        };

        let mut package =
            match rkyv::access::<ArchivedPackageCache, rkyv::rancor::Error>(&serialized)
                .and_then(rkyv::deserialize::<PackageCache, rkyv::rancor::Error>)
            {
                Ok(package) => package,
                Err(err) => {
                    warn_user!("Failed parse cache file `{}`: {err}", path.display());
                    return Cache::empty(path, package_root);
                }
            };

        // Sanity check.
        if package.package_root != package_root {
            warn_user!(
                "Different package root in cache: expected `{}`, got `{}`",
                package_root.display(),
                package.package_root.display(),
            );
            package.files.clear();
        }
        Cache::new(path, package)
    }

    /// Create an empty `Cache`.
    fn empty(path: PathBuf, package_root: PathBuf) -> Self {
        let package = PackageCache {
            package_root,
            files: FxHashMap::default(),
        };
        Cache::new(path, package)
    }

    #[expect(clippy::cast_possible_truncation)]
    fn new(path: PathBuf, package: PackageCache) -> Self {
        Cache {
            path,
            package,
            changes: Mutex::new(Vec::new()),
            // SAFETY: this will be truncated to the year ~2554 (so don't use
            // this code after that!).
            last_seen_cache: SystemTime::UNIX_EPOCH.elapsed().unwrap().as_millis() as u64,
        }
    }

    /// Applies the pending changes and persists the cache to disk, if it has been changed.
    fn persist(mut self) -> Result<()> {
        if !self.save() {
            // No changes made, no need to write the same cache file back to
            // disk.
            return Ok(());
        }

        // Write the cache to a temporary file first and then rename it for an "atomic" write.
        // Protects against data loss if the process is killed during the write and races between different ruff
        // processes, resulting in a corrupted cache file. https://github.com/astral-sh/ruff/issues/8147#issuecomment-1943345964
        let mut temp_file = tempfile_in(self.path.parent().expect("Write path must have a parent"))
            .context("Failed to create temporary file")?;

        // Serialize to in-memory buffer because hyperfine benchmark showed that it's faster than
        // using a `BufWriter` and our cache files are small enough that streaming isn't necessary.
        let serialized = rkyv::to_bytes::<rkyv::rancor::Error>(&self.package)
            .context("Failed to serialize cache data")?;
        temp_file
            .write_all(&serialized)
            .context("Failed to write serialized cache to temporary file.")?;

        if let Err(err) = temp_file.persist(&self.path) {
            // On Windows, writing to the cache file can fail if the file is still open (e.g., if
            // the user is running Ruff from multiple processes over the same directory).
            if cfg!(windows) && err.error.kind() == io::ErrorKind::PermissionDenied {
                warn_user!(
                    "Failed to write cache file `{}`: {}",
                    self.path.display(),
                    err.error
                );
            } else {
                return Err(err).with_context(|| {
                    format!(
                        "Failed to rename temporary cache file to {}",
                        self.path.display()
                    )
                });
            }
        }

        Ok(())
    }

    /// Applies the pending changes without storing the cache to disk.
    #[expect(clippy::cast_possible_truncation)]
    fn save(&mut self) -> bool {
        /// Maximum duration for which we keep a file in cache that hasn't been seen.
        const MAX_LAST_SEEN: Duration = Duration::from_hours(720); // 30 days.

        let changes = std::mem::take(self.changes.get_mut().unwrap());
        if changes.is_empty() {
            return false;
        }

        // Remove cached files that we haven't seen in a while.
        let now = self.last_seen_cache;
        self.package.files.retain(|_, file| {
            // SAFETY: this will be truncated to the year ~2554.
            (now - *file.last_seen.get_mut()) <= MAX_LAST_SEEN.as_millis() as u64
        });

        // Apply any changes made and keep track of when we last saw files.
        for change in changes {
            let entry = self
                .package
                .files
                .entry(change.path)
                .and_modify(|existing| {
                    if existing.key != change.new_key {
                        // Reset the data if the key change.
                        existing.data = FileCacheData::default();
                    }

                    existing.key = change.new_key;
                    existing
                        .last_seen
                        .store(self.last_seen_cache, Ordering::Relaxed);
                })
                .or_insert_with(|| FileCache {
                    key: change.new_key,
                    last_seen: AtomicU64::new(self.last_seen_cache),
                    data: FileCacheData::default(),
                });

            change.new_data.apply(&mut entry.data);
        }

        true
    }

    /// Returns the relative path based on `path` and the package root.
    ///
    /// Returns `None` if `path` is not within the package.
    pub(crate) fn relative_path<'a>(&self, path: &'a Path) -> Option<&'a RelativePath> {
        path.strip_prefix(&self.package.package_root).ok()
    }

    /// Get the cached results for a single file at relative `path`. This
    /// uses `key` to determine if the results are still accurate.
    /// (i.e. if the file hasn't been modified since the cached run).
    ///
    /// This returns `None` if `key` differs from the cached key or if the
    /// cache doesn't contain results for the file.
    pub(crate) fn get(&self, path: &RelativePath, key: &FileCacheKey) -> Option<&FileCache> {
        let file = self.package.files.get(path)?;

        let mut hasher = CacheKeyHasher::new();
        key.cache_key(&mut hasher);

        // Make sure the file hasn't changed since the cached run.
        if file.key != hasher.finish() {
            return None;
        }

        file.last_seen.store(self.last_seen_cache, Ordering::SeqCst);

        Some(file)
    }

    pub(crate) fn is_formatted(&self, path: &RelativePath, key: &FileCacheKey) -> bool {
        self.get(path, key)
            .is_some_and(|entry| entry.data.formatted)
    }

    /// Add or update a file cache at `path` relative to the package root.
    fn update(&self, path: RelativePathBuf, key: &FileCacheKey, data: ChangeData) {
        let mut hasher = CacheKeyHasher::new();
        key.cache_key(&mut hasher);

        self.changes.lock().unwrap().push(Change {
            path,
            new_key: hasher.finish(),
            new_data: data,
        });
    }

    pub(crate) fn set_linted(&self, path: RelativePathBuf, key: &FileCacheKey, yes: bool) {
        self.update(path, key, ChangeData::Linted(yes));
    }

    pub(crate) fn set_formatted(&self, path: RelativePathBuf, key: &FileCacheKey) {
        self.update(path, key, ChangeData::Formatted);
    }
}

/// Return a [`NamedTempFile`] in the specified directory.
///
/// Sets the permissions of the temporary file to `0o666`, to match the non-temporary file
/// default. ([`NamedTempFile`] defaults to `0o600`.)
#[cfg(unix)]
fn tempfile_in(path: &Path) -> io::Result<NamedTempFile> {
    use std::os::unix::fs::PermissionsExt;

    tempfile::Builder::new()
        .permissions(fs::Permissions::from_mode(0o666))
        .tempfile_in(path)
}

/// Return a [`NamedTempFile`] in the specified directory.
#[cfg(not(unix))]
fn tempfile_in(path: &Path) -> io::Result<NamedTempFile> {
    tempfile::Builder::new().tempfile_in(path)
}

/// On disk representation of a cache of a package.
#[derive(rkyv::Archive, Debug, rkyv::Deserialize, rkyv::Serialize)]
struct PackageCache {
    /// Path to the root of the package.
    ///
    /// Usually this is a directory, but it can also be a single file in case of
    /// single file "packages", e.g. scripts.
    #[rkyv(with = rkyv::with::AsString)]
    package_root: PathBuf,
    /// Mapping of source file path to it's cached data.
    #[rkyv(with = rkyv::with::MapKV<rkyv::with::AsString, rkyv::with::Identity>)]
    files: FxHashMap<RelativePathBuf, FileCache>,
}

/// On disk representation of the cache per source file.
#[derive(rkyv::Deserialize, rkyv::Serialize, Debug, rkyv::Archive)]
pub(crate) struct FileCache {
    /// Key that determines if the cached item is still valid.
    key: u64,
    /// Timestamp when we last linted this file.
    ///
    /// Represented as the number of milliseconds since Unix epoch. This will
    /// break in 1970 + ~584 years (~2554).
    #[rkyv(with = rkyv::with::AtomicLoad<rkyv::with::Relaxed>)]
    last_seen: AtomicU64,

    data: FileCacheData,
}

impl FileCache {
    /// Return whether or not the file in the cache was linted and found to have no diagnostics.
    pub(crate) fn linted(&self) -> bool {
        self.data.linted
    }
}

#[derive(Debug, Default, rkyv::Deserialize, rkyv::Serialize, rkyv::Archive)]
struct FileCacheData {
    linted: bool,
    formatted: bool,
}

/// Returns a hash key based on the `package_root`, `settings` and the crate
/// version.
fn cache_key(package_root: &Path, settings: &Settings) -> u64 {
    let mut hasher = CacheKeyHasher::new();
    package_root.cache_key(&mut hasher);
    settings.cache_key(&mut hasher);

    hasher.finish()
}

/// Initialize the cache at the specified `Path`.
fn init(path: &Path) -> Result<()> {
    // Create the cache directories.
    fs::create_dir_all(path.join(VERSION))?;

    // Add the CACHEDIR.TAG.
    cachedir::ensure_tag(path)?;

    // Add the .gitignore.
    match fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(path.join(".gitignore"))
    {
        Ok(mut file) => file.write_all(b"# Automatically created by ruff.\n*\n")?,
        Err(err) if err.kind() == io::ErrorKind::AlreadyExists => (),
        Err(err) => return Err(err.into()),
    }

    Ok(())
}

#[derive(Default)]
pub(crate) struct PackageCacheMap<'a>(FxHashMap<(&'a Path, &'a Path), Cache>);

impl<'a> PackageCacheMap<'a> {
    pub(crate) fn init(
        package_roots: &FxHashMap<&'a Path, Option<PackageRoot<'a>>>,
        resolver: &'a Resolver,
    ) -> Self {
        for settings in resolver.settings() {
            let path = &settings.cache_dir;
            if let Err(e) = init(path) {
                error!("Failed to initialize cache at {}: {e:?}", path.display());
            }
        }

        Self(
            package_roots
                .iter()
                .map(|(&directory, &package_root)| {
                    let settings = resolver.resolve(directory);
                    let key = Self::cache_roots(directory, package_root, settings);
                    (key, settings)
                })
                .unique_by(|&(key, _)| key)
                .par_bridge()
                .map(|(key, settings)| {
                    let (cache_root, _) = key;
                    (key, Cache::open(cache_root.to_path_buf(), settings))
                })
                .collect(),
        )
    }

    pub(crate) fn package_and_cache(
        &self,
        path: &'a Path,
        settings: &'a Settings,
        package_roots: &FxHashMap<&Path, Option<PackageRoot<'a>>>,
    ) -> (Option<PackageRoot<'a>>, Option<&Cache>) {
        let directory = path.parent().unwrap_or(path);
        let package = package_roots.get(directory).copied().flatten();
        let key = Self::cache_roots(directory, package, settings);
        (package, self.0.get(&key))
    }

    pub(crate) fn persist(self) -> Result<()> {
        self.0
            .into_par_iter()
            .try_for_each(|(_, cache)| cache.persist())
    }

    fn cache_roots(
        directory: &'a Path,
        package_root: Option<PackageRoot<'a>>,
        settings: &'a Settings,
    ) -> (&'a Path, &'a Path) {
        let cache_root = package_root.map_or(directory, PackageRoot::path);
        (cache_root, &settings.file_resolver.project_root)
    }
}

#[derive(Debug)]
struct Change {
    path: PathBuf,
    new_key: u64,
    new_data: ChangeData,
}

#[derive(Debug)]
enum ChangeData {
    Linted(bool),
    Formatted,
}

impl ChangeData {
    fn apply(self, data: &mut FileCacheData) {
        match self {
            ChangeData::Linted(yes) => {
                data.linted = yes;
            }
            ChangeData::Formatted => {
                data.formatted = true;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use std::env::temp_dir;
    use std::fs;
    use std::io;
    use std::io::Write;
    use std::path::{Path, PathBuf};
    use std::sync::atomic::AtomicU64;
    use std::time::Duration;

    use anyhow::Result;
    use indoc::indoc;
    use itertools::Itertools;
    use ruff_python_ast::SourceType;
    use rustc_hash::FxHashMap;
    use test_case::test_case;

    use ruff_cache::CACHE_DIR_NAME;
    use ruff_linter::UnresolvedRuleSelector;
    use ruff_linter::package::PackageRoot;
    use ruff_linter::settings::flags;
    use ruff_linter::settings::types::{PreviewMode, UnsafeFixes};
    use ruff_python_ast::PySourceType;
    use ruff_python_ast::PythonVersion;
    use ruff_workspace::configuration::{Configuration, RuleSelection};
    use ruff_workspace::resolver::{Project, project_files_in_path};

    use crate::args::ConfigArguments;

    use crate::cache::{self, ChangeData, FileCache, FileCacheData, FileCacheKey};
    use crate::cache::{Cache, PackageCacheMap, RelativePathBuf, ScriptCacheMode};
    use crate::commands::format::{FormatCommandError, FormatMode, FormatResult, format_path};
    use crate::diagnostics::{Diagnostics, lint_path};
    use crate::resolve;

    fn test_project(root: &Path, cache_dir: PathBuf, rule: &str) -> Project {
        let mut configuration = Configuration {
            cache_dir: Some(cache_dir),
            target_version: Some(PythonVersion::latest()),
            ..Configuration::default()
        };
        configuration.lint.rule_selections.push(RuleSelection {
            select: Some(vec![UnresolvedRuleSelector::cli(rule)]),
            ..RuleSelection::default()
        });
        Project::resolve(configuration, root, &ConfigArguments::default()).unwrap()
    }

    #[test_case("../ruff_linter/resources/test/fixtures", "ruff_tests/cache_same_results_ruff_linter"; "ruff_linter_fixtures")]
    #[test_case("../ruff_notebook/resources/test/fixtures", "ruff_tests/cache_same_results_ruff_notebook"; "ruff_notebook_fixtures")]
    fn same_results(package_root: &str, cache_dir_path: &str) {
        let mut cache_dir = temp_dir();
        cache_dir.push(cache_dir_path);
        let _ = fs::remove_dir_all(&cache_dir);
        cache::init(&cache_dir).unwrap();

        let overrides = ConfigArguments::default();
        let package_root = fs::canonicalize(package_root).unwrap();
        let project = test_project(&package_root, cache_dir, "F841");
        let cache = Cache::open(package_root.clone(), &project.settings);
        assert_eq!(cache.changes.lock().unwrap().len(), 0);

        let mut paths = Vec::new();
        let mut paths_with_diagnostics = Vec::new();
        let mut expected_diagnostics = Diagnostics::default();
        for entry in fs::read_dir(&package_root).unwrap() {
            let entry = entry.unwrap();
            if !entry.file_type().unwrap().is_dir() {
                continue;
            }

            let dir_path = entry.path();
            if dir_path.ends_with(CACHE_DIR_NAME) {
                continue;
            }

            for entry in fs::read_dir(dir_path).unwrap() {
                let entry = entry.unwrap();
                if !entry.file_type().unwrap().is_file() {
                    continue;
                }

                let path = entry.path();
                if path.ends_with("pyproject.toml") || path.ends_with("R.ipynb") {
                    continue;
                }

                let mut diagnostics = lint_path(
                    &path,
                    Some(PackageRoot::root(&package_root)),
                    &FxHashMap::default(),
                    &project,
                    &overrides,
                    Some(&cache),
                    flags::Noqa::Enabled,
                    flags::FixMode::Generate,
                    UnsafeFixes::Enabled,
                )
                .unwrap();
                if diagnostics.inner.is_empty() {
                    // We won't load a notebook index from the cache for files without diagnostics,
                    // so remove them from `expected_diagnostics` too. This allows us to keep the
                    // full equality assertion below.
                    diagnostics
                        .notebook_indexes
                        .remove(&path.to_string_lossy().to_string());
                } else {
                    paths_with_diagnostics.push(path.clone());
                }
                paths.push(path);
                expected_diagnostics += diagnostics;
            }
        }
        assert_ne!(paths, &[] as &[std::path::PathBuf], "no files checked");

        cache.persist().unwrap();

        let cache = Cache::open(package_root.clone(), &project.settings);
        assert_ne!(cache.package.files.len(), 0);

        paths_with_diagnostics.sort();

        for path in &paths {
            if paths_with_diagnostics.binary_search(path).is_ok() {
                continue; // We don't cache files with diagnostics.
            }

            let relative_path = cache.relative_path(path).unwrap();

            assert!(
                cache.package.files.contains_key(relative_path),
                "missing file from cache: `{}`",
                relative_path.display()
            );
        }

        let mut got_diagnostics = Diagnostics::default();
        for path in paths {
            got_diagnostics += lint_path(
                &path,
                Some(PackageRoot::root(&package_root)),
                &FxHashMap::default(),
                &project,
                &overrides,
                Some(&cache),
                flags::Noqa::Enabled,
                flags::FixMode::Generate,
                UnsafeFixes::Enabled,
            )
            .unwrap();
        }

        assert_eq!(
            expected_diagnostics, got_diagnostics,
            "left == {expected_diagnostics:#?}, right == {got_diagnostics:#?}",
        );
    }

    #[test]
    fn cache_skips_only_scripts_with_ruff_tables() -> Result<()> {
        let mut test = TestCache::new("cache_skips_only_scripts_with_ruff_tables");
        test.project.settings.preview = PreviewMode::Enabled;
        let cache = test.open();
        let check = |name: &str, source: &str| -> Result<()> {
            test.write_source_file(name, source.as_bytes());
            assert!(test.lint_file_with_cache(name, &cache)?.inner.is_empty());
            test.format_file_with_cache(name, &cache).unwrap();
            Ok(())
        };
        check(
            "version.py",
            indoc! {r#"
                # /// script
                # requires-python = ">=3.12"
                # ///
                x = 1
            "#},
        )?;
        check(
            "inline.py",
            indoc! {r#"
                # /// script
                # [tool.ruff]
                # ///
                x = 1
            "#},
        )?;
        check(
            "dependencies.py",
            indoc! {r#"
                # /// script
                # dependencies = []
                # ///
                x = 1
            "#},
        )?;
        check("ordinary.py", "")?;

        cache.persist()?;
        let files = test.open().package.files;
        assert!(files[Path::new("version.py")].linted());
        assert!(files[Path::new("version.py")].data.formatted);
        assert!(!files.contains_key(Path::new("inline.py")));
        assert!(files[Path::new("dependencies.py")].linted());
        assert!(files[Path::new("dependencies.py")].data.formatted);
        assert!(files[Path::new("ordinary.py")].linted());
        assert!(files[Path::new("ordinary.py")].data.formatted);
        Ok(())
    }

    #[test]
    fn cache_adds_file_on_lint() {
        let source: &[u8] = b"a = 1\n\n__all__ = list([\"a\"])\n";

        let test_cache = TestCache::new("cache_adds_file_on_lint");
        let cache = test_cache.open();
        test_cache.write_source_file("source.py", source);
        assert_eq!(cache.changes.lock().unwrap().len(), 0);

        cache.persist().unwrap();
        let cache = test_cache.open();

        test_cache
            .lint_file_with_cache("source.py", &cache)
            .expect("Failed to lint test file");
        assert_eq!(
            cache.changes.lock().unwrap().len(),
            1,
            "A single new file should be added to the cache"
        );

        cache.persist().unwrap();
    }

    #[test]
    fn cache_adds_files_on_lint() {
        let source: &[u8] = b"a = 1\n\n__all__ = list([\"a\"])\n";

        let test_cache = TestCache::new("cache_adds_files_on_lint");
        let cache = test_cache.open();
        test_cache.write_source_file("source_1.py", source);
        test_cache.write_source_file("source_2.py", source);
        assert_eq!(cache.changes.lock().unwrap().len(), 0);

        cache.persist().unwrap();
        let cache = test_cache.open();

        test_cache
            .lint_file_with_cache("source_1.py", &cache)
            .expect("Failed to lint test file");
        test_cache
            .lint_file_with_cache("source_2.py", &cache)
            .expect("Failed to lint test file");
        assert_eq!(
            cache.changes.lock().unwrap().len(),
            2,
            "Both files should be added to the cache"
        );
        cache.persist().unwrap();
    }

    #[test]
    fn cache_does_not_add_file_on_lint_with_diagnostic() {
        let source: &[u8] = b"a = 1\n\n__all__ = list([\"a\", \"b\"])\n";

        let test_cache = TestCache::new("cache_does_not_add_file_on_lint_with_diagnostic");
        let cache = test_cache.open();
        test_cache.write_source_file("source.py", source);
        assert_eq!(cache.changes.lock().unwrap().len(), 0);

        cache.persist().unwrap();
        let cache = test_cache.open();

        let results = test_cache
            .lint_file_with_cache("source.py", &cache)
            .expect("Failed to lint test file");
        assert_eq!(results.inner.len(), 1, "Expected one F822 diagnostic");
        assert_eq!(
            cache.changes.lock().unwrap().len(),
            1,
            "Files with diagnostics still trigger change events"
        );
        assert!(
            cache
                .changes
                .lock()
                .unwrap()
                .last()
                .is_some_and(|change| matches!(change.new_data, ChangeData::Linted(false))),
            "Files with diagnostics are marked as unlinted"
        );

        cache.persist().unwrap();
    }

    #[test]
    fn cache_adds_files_on_format() {
        let source: &[u8] = b"a = 1\n\n__all__ = list([\"a\", \"b\"])\n";

        let test_cache = TestCache::new("cache_adds_files_on_format");
        let cache = test_cache.open();
        test_cache.write_source_file("source_1.py", source);
        test_cache.write_source_file("source_2.py", source);
        assert_eq!(cache.changes.lock().unwrap().len(), 0);

        cache.persist().unwrap();
        let cache = test_cache.open();

        test_cache
            .format_file_with_cache("source_1.py", &cache)
            .expect("Failed to format test file");
        test_cache
            .format_file_with_cache("source_2.py", &cache)
            .expect("Failed to format test file");
        assert_eq!(
            cache.changes.lock().unwrap().len(),
            2,
            "Both files should be added to the cache"
        );

        cache.persist().unwrap();
    }

    #[test]
    fn nested_project_reuses_format_cache() {
        let test = TestCache::new("nested_project_reuses_format_cache");
        test.write_source_file("__init__.py", b"");
        test.write_source_file("ruff.toml", b"");
        fs::create_dir(test.package_root.join("sub")).unwrap();
        test.write_source_file("sub/ruff.toml", b"format.quote-style = 'single'");
        let path = test.write_source_file("sub/__init__.py", b"value = 'example'\n");

        let overrides = ConfigArguments::default();
        let root_project = resolve::resolve(&overrides, Some(&test.package_root)).unwrap();
        let (_, resolver) =
            project_files_in_path(std::slice::from_ref(&path), &root_project, &overrides).unwrap();
        let package_roots = resolver.package_roots(&[&path]);
        let project = resolver.resolve_with_path(&path);

        for expected_changes in [1, 0] {
            let caches = PackageCacheMap::init(&package_roots, &resolver);
            let (_, cache) = caches.package_and_cache(&path, &project.settings, &package_roots);
            let cache = cache.expect("Missing cache for nested project");
            let result = format_path(
                &path,
                project,
                &overrides,
                SourceType::from(&path),
                FormatMode::Write,
                None,
                Some(cache),
            )
            .unwrap();
            assert!(result.is_unchanged());
            assert_eq!(cache.changes.lock().unwrap().len(), expected_changes);
            caches.persist().unwrap();
        }
    }

    fn advance_mtime(path: &Path) -> io::Result<()> {
        let file = fs::File::options().write(true).open(path)?;
        file.set_modified(file.metadata()?.modified()? + Duration::from_secs(1))
    }

    #[test]
    fn cache_invalidated_on_file_modified_time() {
        let source: &[u8] = b"a = 1\n\n__all__ = list([\"a\"])\n";

        let test_cache = TestCache::new("cache_invalidated_on_file_modified_time");
        let cache = test_cache.open();
        let source_path = test_cache.write_source_file("source.py", source);
        assert_eq!(cache.changes.lock().unwrap().len(), 0);

        let expected_diagnostics = test_cache
            .lint_file_with_cache("source.py", &cache)
            .expect("Failed to lint test file");

        cache.persist().unwrap();
        let cache = test_cache.open();

        advance_mtime(&source_path).unwrap();

        let got_diagnostics = test_cache
            .lint_file_with_cache("source.py", &cache)
            .expect("Failed to lint test file");

        assert_eq!(
            cache.changes.lock().unwrap().len(),
            1,
            "Cache should not be used, the file should be treated as new and added to the cache"
        );

        assert_eq!(
            expected_diagnostics, got_diagnostics,
            "The diagnostics should not change"
        );
    }

    #[test]
    fn cache_invalidated_on_permission_change() {
        // Regression test for issue #3086.

        #[cfg(unix)]
        fn flip_execute_permission_bit(path: &Path) -> io::Result<()> {
            use std::os::unix::fs::PermissionsExt;
            let file = fs::OpenOptions::new().write(true).open(path)?;
            let perms = file.metadata()?.permissions();
            file.set_permissions(PermissionsExt::from_mode(perms.mode() ^ 0o111))
        }

        #[cfg(windows)]
        fn flip_read_only_permission(path: &Path) -> io::Result<()> {
            let file = fs::OpenOptions::new().write(true).open(path)?;
            let mut perms = file.metadata()?.permissions();
            perms.set_readonly(!perms.readonly());
            file.set_permissions(perms)
        }

        let source: &[u8] = b"a = 1\n\n__all__ = list([\"a\"])\n";

        let test_cache = TestCache::new("cache_invalidated_on_permission_change");
        let cache = test_cache.open();
        let path = test_cache.write_source_file("source.py", source);
        assert_eq!(cache.changes.lock().unwrap().len(), 0);

        let expected_diagnostics = test_cache
            .lint_file_with_cache("source.py", &cache)
            .unwrap();

        cache.persist().unwrap();
        let cache = test_cache.open();

        // Flip the permissions on the file
        #[cfg(unix)]
        flip_execute_permission_bit(&path).unwrap();
        #[cfg(windows)]
        flip_read_only_permission(&path).unwrap();

        let got_diagnostics = test_cache
            .lint_file_with_cache("source.py", &cache)
            .unwrap();

        assert_eq!(
            cache.changes.lock().unwrap().len(),
            1,
            "Cache should not be used, the file should be treated as new and added to the cache"
        );

        assert_eq!(
            expected_diagnostics, got_diagnostics,
            "The diagnostics should not change"
        );
    }

    #[test]
    fn cache_removes_stale_files_on_persist() {
        let test_cache = TestCache::new("cache_removes_stale_files_on_persist");
        let mut cache = test_cache.open();

        // Add a file to the cache that hasn't been linted or seen since the '70s!
        let old_path_key = RelativePathBuf::from("old.py");
        cache.package.files.insert(
            old_path_key,
            FileCache {
                key: 123,
                last_seen: AtomicU64::new(123),
                data: FileCacheData::default(),
            },
        );

        // Now actually lint a file.
        let source: &[u8] = b"a = 1\n\n__all__ = list([\"a\"])\n";
        test_cache.write_source_file("new.py", source);
        let new_path_key = RelativePathBuf::from("new.py");
        assert_eq!(cache.changes.lock().unwrap().len(), 0);

        test_cache
            .lint_file_with_cache("new.py", &cache)
            .expect("Failed to lint test file");

        // Storing the cache should remove the old (`old.py`) file.
        cache.persist().unwrap();
        // So we when we open the cache again it shouldn't contain `old.py`.
        let cache = test_cache.open();

        assert_eq!(
            cache.package.files.keys().collect_vec(),
            vec![&new_path_key],
            "Only the new file should be present"
        );
    }

    #[cfg(unix)]
    #[test]
    fn cache_file_permissions_match_default_file_permissions() {
        use std::os::unix::fs::{OpenOptionsExt, PermissionsExt};

        let source: &[u8] = b"a = 1\n\n__all__ = list([\"a\"])\n";

        let test_cache = TestCache::new("cache_file_permissions_match_default_file_permissions");
        let cache = test_cache.open();
        let cache_path = cache.path.clone();
        test_cache.write_source_file("source.py", source);

        test_cache
            .lint_file_with_cache("source.py", &cache)
            .expect("Failed to lint test file");
        cache.persist().unwrap();

        let control_path = cache_path.with_extension("control");
        fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .mode(0o666)
            .open(&control_path)
            .unwrap();

        let cache_mode = fs::metadata(&cache_path).unwrap().permissions().mode() & 0o777;
        let control_mode = fs::metadata(&control_path).unwrap().permissions().mode() & 0o777;

        assert_eq!(
            cache_mode, control_mode,
            "Cache files should respect the same default permissions as regular files"
        );
    }

    #[test]
    fn format_updates_cache_entry() {
        let source: &[u8] = b"a = 1\n\n__all__ = list([\"a\"])\n";

        let test_cache = TestCache::new("format_updates_cache_entry");
        let cache = test_cache.open();
        test_cache.write_source_file("source.py", source);
        assert_eq!(cache.changes.lock().unwrap().len(), 0);

        cache.persist().unwrap();
        let cache = test_cache.open();

        // Cache the lint results
        test_cache
            .lint_file_with_cache("source.py", &cache)
            .expect("Failed to lint test file");
        cache.persist().unwrap();

        let mut cache = test_cache.open();

        // Now lint the file
        test_cache
            .format_file_with_cache("source.py", &cache)
            .expect("Failed to format test file");

        cache.save();

        assert_eq!(cache.package.files.len(), 1);

        let Some(file_cache) = cache.get(
            Path::new("source.py"),
            &FileCacheKey::from_path(
                &test_cache.package_root.join("source.py"),
                ScriptCacheMode::MetadataDisabled,
            )
            .unwrap(),
        ) else {
            panic!("Cache entry for `source.py` is missing.");
        };

        assert!(file_cache.data.linted);
        assert!(file_cache.data.formatted);
    }

    #[test]
    fn file_changes_invalidate_file_cache() {
        let source: &[u8] = b"a = 1\n\n__all__ = list([\"a\", \"b\"])\n";

        let test_cache = TestCache::new("file_changes_invalidate_file_cache");
        let cache = test_cache.open();
        let source_path = test_cache.write_source_file("source.py", source);
        assert_eq!(cache.changes.lock().unwrap().len(), 0);

        cache.persist().unwrap();
        let cache = test_cache.open();

        // Cache the format and lint results
        test_cache
            .lint_file_with_cache("source.py", &cache)
            .expect("Failed to lint test file");
        test_cache
            .format_file_with_cache("source.py", &cache)
            .expect("Failed to format test file");

        cache.persist().unwrap();

        let mut cache = test_cache.open();
        assert_eq!(cache.package.files.len(), 1);

        advance_mtime(&source_path).unwrap();

        test_cache
            .format_file_with_cache("source.py", &cache)
            .expect("Failed to format test file");

        cache.save();

        assert_eq!(cache.package.files.len(), 1);

        let Some(file_cache) = cache.get(
            Path::new("source.py"),
            &FileCacheKey::from_path(&source_path, ScriptCacheMode::MetadataDisabled).unwrap(),
        ) else {
            panic!("Cache entry for `source.py` is missing.");
        };

        assert!(!file_cache.data.linted);
        assert!(file_cache.data.formatted);
    }

    struct TestCache {
        package_root: PathBuf,
        project: Project,
    }

    impl TestCache {
        fn new(test_case: &str) -> Self {
            // Build a new cache directory and clear it
            let mut test_dir = temp_dir();
            test_dir.push("ruff_tests/cache");
            test_dir.push(test_case);

            let _ = fs::remove_dir_all(&test_dir);

            // Create separate directories for the cache and the test package
            let cache_dir = test_dir.join("cache");
            let package_root = test_dir.join("package");

            cache::init(&cache_dir).unwrap();
            fs::create_dir(package_root.clone()).unwrap();

            let project = test_project(&package_root, cache_dir, "F822");
            Self {
                package_root,
                project,
            }
        }

        fn write_source_file(&self, path: &str, contents: &[u8]) -> PathBuf {
            let path = self.package_root.join(path);
            let mut file = fs::OpenOptions::new()
                .write(true)
                .create(true)
                .truncate(true)
                .open(&*path)
                .unwrap();
            file.write_all(contents).unwrap();
            file.sync_data().unwrap();
            path
        }

        fn open(&self) -> Cache {
            Cache::open(self.package_root.clone(), &self.project.settings)
        }

        fn lint_file_with_cache(
            &self,
            path: &str,
            cache: &Cache,
        ) -> Result<Diagnostics, anyhow::Error> {
            lint_path(
                &self.package_root.join(path),
                Some(PackageRoot::root(&self.package_root)),
                &FxHashMap::default(),
                &self.project,
                &ConfigArguments::default(),
                Some(cache),
                flags::Noqa::Enabled,
                flags::FixMode::Generate,
                UnsafeFixes::Enabled,
            )
        }

        fn format_file_with_cache(
            &self,
            path: &str,
            cache: &Cache,
        ) -> Result<FormatResult, FormatCommandError> {
            let file_path = self.package_root.join(path);
            format_path(
                &file_path,
                &self.project,
                &ConfigArguments::default(),
                SourceType::Python(PySourceType::Python),
                FormatMode::Write,
                None,
                Some(cache),
            )
        }
    }

    impl Drop for TestCache {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.project.settings.cache_dir);
        }
    }
}
