use bitvec::prelude::{BitBox, BitVec};
use get_size2::GetSize;
use globset::{Glob, GlobBuilder, GlobSet, GlobSetBuilder};
use regex_automata::dfa;
use regex_automata::dfa::Automaton;
use regex_automata::util::pool::Pool;
use ruff_db::system::SystemPath;
use std::fmt::Formatter;
use std::path::{MAIN_SEPARATOR, MAIN_SEPARATOR_STR};
use std::sync::Arc;
use tracing::warn;

use crate::glob::portable::AbsolutePortableGlobPattern;

/// Chosen at a whim -Konsti
const DFA_SIZE_LIMIT: usize = 1_000_000;

/// Path filter based on a set of include globs.
///
/// The patterns are similar to gitignore, but reversed:
///
/// * `/src`: matches a file or directory with its content named `src`
/// * `/src/`: matches a directory with its content named `src`
/// * `/src/**` or `/src/*`: matches the content of `src`, but not a file named `src`
///
/// Negated patterns are not supported.
///
/// Internally, the globs are converted to a regex and then to a DFA, which unlike the globs and the
/// regex allows to check for prefix matches.
///
/// ## Equality
/// Equality is based on the original absolute globs.
///
/// Because of that, two filters that include the exact same files but were
/// constructed from different patterns (or even just order) compare unequal.
#[derive(Clone, get_size2::GetSize)]
pub(crate) struct IncludeFilter {
    #[get_size(ignore)]
    glob_set: Option<GlobSet>,
    /// The original absolute globs, before adding patterns for descendants.
    original_patterns: Box<[Box<str>]>,
    #[get_size(size_fn = bit_box_size)]
    literal_pattern_indices: BitBox,
    #[get_size(size_fn = dfa_memory_usage)]
    dfa: Option<dfa::dense::DFA<Vec<u32>>>,
    #[get_size(ignore)]
    matches: Arc<Pool<Vec<usize>>>,
}

fn bit_box_size(bits: &BitBox) -> usize {
    bits.as_raw_slice().get_heap_size()
}

#[expect(clippy::ref_option)]
fn dfa_memory_usage(dfa: &Option<dfa::dense::DFA<Vec<u32>>>) -> usize {
    dfa.as_ref().map(dfa::dense::DFA::memory_usage).unwrap_or(0)
}

impl IncludeFilter {
    /// Whether the file matches any of the globs.
    pub(crate) fn match_file(&self, path: impl AsRef<SystemPath>) -> MatchFile {
        let Some(glob_set) = &self.glob_set else {
            return MatchFile::Pattern;
        };
        let path = path.as_ref();

        if self.literal_pattern_indices.is_empty() {
            return if glob_set.is_match(path) {
                MatchFile::Pattern
            } else {
                MatchFile::No
            };
        }

        let mut matches = self.matches.get();
        glob_set.matches_into(path, &mut matches);

        if matches.is_empty() {
            MatchFile::No
        } else {
            for match_index in matches.iter() {
                if self
                    .literal_pattern_indices
                    .get(*match_index)
                    .is_some_and(|bit| *bit)
                {
                    return MatchFile::Literal;
                }
            }
            MatchFile::Pattern
        }
    }

    /// Check whether a directory or any of its children can be matched by any of the globs.
    ///
    /// This never returns `false` if any child matches, but it may return `true` even if we
    /// don't end up including any child.
    pub(crate) fn match_directory(&self, path: impl AsRef<SystemPath>) -> bool {
        self.match_directory_impl(path.as_ref())
    }

    fn match_directory_impl(&self, path: &SystemPath) -> bool {
        let Some(dfa) = &self.dfa else {
            return true;
        };

        // Allow the root path
        if path == SystemPath::new("") {
            return true;
        }

        let config_anchored =
            regex_automata::util::start::Config::new().anchored(regex_automata::Anchored::Yes);
        let mut state = dfa.start_state(&config_anchored).unwrap();

        let byte_path = path
            .as_str()
            .strip_suffix('/')
            .unwrap_or(path.as_str())
            .as_bytes();
        for b in byte_path {
            state = dfa.next_state(state, *b);
        }
        // Say we're looking at a directory `foo/bar`. We want to continue if either `foo/bar` is
        // a match, e.g., from `foo/*`, or a path below it can match, e.g., from `foo/bar/*`.
        let eoi_state = dfa.next_eoi_state(state);
        // We must not call `next_eoi_state` on the slash state, we want to only check if more
        // characters (path components) are allowed, not if we're matching the `$` anchor at the
        // end.
        let slash_state = dfa.next_state(state, u8::try_from(MAIN_SEPARATOR).unwrap());

        debug_assert!(
            !dfa.is_quit_state(eoi_state) && !dfa.is_quit_state(slash_state),
            "matcher is in quit state"
        );

        dfa.is_match_state(eoi_state) || !dfa.is_dead_state(slash_state)
    }
}

impl std::fmt::Debug for IncludeFilter {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("IncludeFilter")
            .field(&self.original_patterns)
            .finish_non_exhaustive()
    }
}

impl std::fmt::Display for IncludeFilter {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        f.debug_list().entries(&self.original_patterns).finish()
    }
}

impl PartialEq for IncludeFilter {
    fn eq(&self, other: &Self) -> bool {
        self.original_patterns == other.original_patterns
    }
}

impl Eq for IncludeFilter {}

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub(crate) enum MatchFile {
    No,
    /// The file path matches the glob literally exactly. This is only the case for globs
    /// that don't use any wildcards.
    Literal,

    /// The file path matches the glob pattern.
    Pattern,
}

impl MatchFile {}

#[derive(Debug)]
pub(crate) struct IncludeFilterBuilder {
    set: GlobSetBuilder,
    set_len: usize,
    original_patterns: Vec<Box<str>>,
    regexes: Option<Vec<String>>,
    /// Indices of literal patterns (contain no meta characters).
    literal_pattern_indices: BitVec,
}

impl IncludeFilterBuilder {
    pub(crate) fn new() -> Self {
        Self {
            literal_pattern_indices: BitVec::new(),
            set: GlobSetBuilder::new(),
            set_len: 0,
            original_patterns: Vec::new(),
            regexes: Some(Vec::new()),
        }
    }

    /// Skip the directory matcher for filters applied to already discovered files.
    /// Without a DFA, [`IncludeFilter::match_directory`] always returns `true`.
    pub(crate) fn files_only() -> Self {
        Self {
            regexes: None,
            ..Self::new()
        }
    }

    /// Adds an include pattern to the filter.
    pub(crate) fn add(
        &mut self,
        input: &AbsolutePortableGlobPattern,
    ) -> Result<&mut Self, globset::Error> {
        let mut glob_pattern = input.absolute();

        let mut only_directory = false;

        // A pattern ending with a `/` should only match directories. E.g. `src/` only matches directories
        // whereas `src` matches both files and directories.
        // We need to remove the `/` to ensure that a path missing the trailing `/` matches.
        if let Some(after) = glob_pattern.strip_suffix('/') {
            // Escaped `/` or `\` aren't allowed. `portable_glob::parse` will error
            only_directory = true;
            glob_pattern = after;
        }

        // If regex ends with `/**`, only push that one glob and regex
        // Otherwise, push two regex, one for `/**` and one for without
        let glob = GlobBuilder::new(glob_pattern)
            .literal_separator(true)
            // No need to support Windows-style paths, so the backslash can be used a escape.
            .backslash_escape(true)
            .build()?;

        self.original_patterns.push(input.absolute().into());

        // `lib` is the same as `lib/**`
        // Add a glob that matches `lib` exactly, change the glob to `lib/**`.
        if glob_pattern.ends_with("**") {
            self.push_prefix_regex(&glob);
            self.add_glob(glob);
        } else {
            let prefix_glob = GlobBuilder::new(&format!("{glob_pattern}/**"))
                .literal_separator(true)
                // No need to support Windows-style paths, so the backslash can be used a escape.
                .backslash_escape(true)
                .build()?;

            self.push_prefix_regex(&prefix_glob);
            self.add_glob(prefix_glob);

            // The reason we add the exact glob, e.g. `src` when the original pattern was `src/` is
            // so that `match_file` returns true when matching against a file. However, we don't
            // need to do this if this is a pattern that should only match a directory (specifically, its contents).
            if !only_directory {
                // The anchored glob may contain escaped characters from the directory.
                let is_literal_pattern = globset::escape(input.relative()) == input.relative();

                if is_literal_pattern {
                    self.literal_pattern_indices.resize(self.set_len, false);
                    self.literal_pattern_indices.push(true);
                }

                self.add_glob(glob);
            }
        }

        Ok(self)
    }

    fn add_glob(&mut self, glob: Glob) {
        self.set.add(glob);
        self.set_len += 1;
    }

    fn push_prefix_regex(&mut self, glob: &Glob) {
        let Some(regexes) = &mut self.regexes else {
            return;
        };
        let main_separator = regex::escape(MAIN_SEPARATOR_STR);

        let regex = glob
            .regex()
            // We are using a custom DFA builder
            .strip_prefix("(?-u)")
            .expect("a glob is a non-unicode byte regex")
            // Match windows paths if applicable
            .replace('/', &main_separator);

        regexes.push(regex);
    }

    /// The filter matches if any of the globs matches.
    ///
    /// See <https://github.com/BurntSushi/ripgrep/discussions/2927> for the error returned.
    pub(crate) fn build(self) -> Result<IncludeFilter, globset::Error> {
        // The default unanchored `**` matches every file and cannot be a literal match.
        let glob_set = match self.original_patterns.as_slice() {
            [pattern] if pattern.as_ref() == "**" => None,
            _ => Some(self.set.build()?),
        };

        Ok(IncludeFilter {
            glob_set,
            dfa: self.regexes.as_deref().and_then(Self::build_directory_dfa),
            literal_pattern_indices: self.literal_pattern_indices.into_boxed_bitslice(),
            original_patterns: self.original_patterns.into(),
            matches: Arc::new(Pool::new(Vec::new)),
        })
    }

    fn build_directory_dfa(regexes: &[String]) -> Option<dfa::dense::DFA<Vec<u32>>> {
        let dfa_builder = dfa::dense::Builder::new()
            .syntax(
                // The glob regex is a byte matcher
                regex_automata::util::syntax::Config::new()
                    .unicode(false)
                    .utf8(false),
            )
            .configure(
                dfa::dense::Config::new()
                    .start_kind(dfa::StartKind::Anchored)
                    // DFA can grow exponentially, in which case we bail out
                    .dfa_size_limit(Some(DFA_SIZE_LIMIT))
                    .determinize_size_limit(Some(DFA_SIZE_LIMIT)),
            )
            .build_many(regexes);
        if let Ok(dfa) = dfa_builder {
            Some(dfa)
        } else {
            // TODO(konsti): `regex_automata::dfa::dense::BuildError` should allow asking whether
            // is a size error
            warn!(
                "Glob expressions regex is larger than {DFA_SIZE_LIMIT} bytes, \
                    falling back to full directory traversal!"
            );
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use std::path::{MAIN_SEPARATOR, MAIN_SEPARATOR_STR};

    use crate::glob::include::{IncludeFilter, IncludeFilterBuilder, MatchFile};
    use crate::glob::{PortableGlobKind, PortableGlobPattern};
    use ruff_db::system::{MemoryFileSystem, walk_directory::WalkState};

    fn create_filter(patterns: impl IntoIterator<Item = &'static str>) -> IncludeFilter {
        let mut builder = IncludeFilterBuilder::new();
        for pattern in patterns {
            builder
                .add(
                    &PortableGlobPattern::parse(pattern, PortableGlobKind::Include)
                        .unwrap()
                        .into_absolute(""),
                )
                .unwrap();
        }

        builder.build().unwrap()
    }

    fn setup_files(files: impl IntoIterator<Item = &'static str>) -> MemoryFileSystem {
        let fs = MemoryFileSystem::new();

        fs.write_files_all(files.into_iter().map(|name| (name, "")))
            .unwrap();
        fs
    }

    #[track_caller]
    fn assert_match_directory(filter: &IncludeFilter, path: &str) {
        assert!(filter.match_directory(path.replace('/', MAIN_SEPARATOR_STR)));
    }

    #[track_caller]
    fn assert_not_match_directory(filter: &IncludeFilter, path: &str) {
        assert!(!filter.match_directory(path.replace('/', MAIN_SEPARATOR_STR)));
    }

    #[test]
    fn equality_accounts_for_pattern_root() -> anyhow::Result<()> {
        let build = |root| -> anyhow::Result<IncludeFilter> {
            let mut builder = IncludeFilterBuilder::new();
            builder.add(
                &PortableGlobPattern::parse("src", PortableGlobKind::Include)?.into_absolute(root),
            )?;
            Ok(builder.build()?)
        };
        let member = build("/workspace/project")?;
        let workspace = build("/workspace")?;

        assert_eq!(member.match_file("/workspace/src/main.py"), MatchFile::No);
        assert_eq!(
            workspace.match_file("/workspace/src/main.py"),
            MatchFile::Pattern
        );
        assert_ne!(member, workspace);
        assert_eq!(workspace, build("/workspace")?);
        Ok(())
    }

    #[test]
    fn match_directory() {
        // `lib` is the same as `src/**`. It includes a file or directory (including its contents)
        // `src/*`: The same as `src/**`
        let filter = create_filter(["lib", "src/*", "tests/**", "a/test-*/b", "files/*.py"]);

        assert_match_directory(&filter, "lib");
        assert_match_directory(&filter, "lib/more/test");

        assert_match_directory(&filter, "src");
        assert_match_directory(&filter, "src/more/test");

        assert_match_directory(&filter, "tests");
        assert_match_directory(&filter, "tests/more/test");

        assert_match_directory(&filter, "a");
        assert_match_directory(&filter, "a/test-b");

        assert_not_match_directory(&filter, "a/test-b/x");
        assert_not_match_directory(&filter, "a/test");

        assert_match_directory(&filter, "files/a.py");
        assert_match_directory(&filter, "files/a.py/bcd");

        assert_not_match_directory(&filter, "not_included");
        assert_not_match_directory(&filter, "files/a.pi");
    }

    #[test]
    fn match_file() {
        // `lib` is the same as `src/**`. It includes a file or directory (including its contents)
        // `src/*`: The same as `src/**`
        let filter = create_filter([
            "lib",
            "src/*",
            "directory/",
            "tests/**",
            "a/test-*/b",
            "files/*.py",
        ]);

        assert_eq!(filter.match_file("lib"), MatchFile::Literal);
        assert_eq!(filter.match_file("lib/more/test"), MatchFile::Pattern);

        // Unlike `directory`, `directory/` only includes a directory with the given name and its contents
        assert_eq!(filter.match_file("directory"), MatchFile::No);
        assert_eq!(filter.match_file("directory/more/test"), MatchFile::Pattern);

        // Unlike `src`, `src/*` only includes a directory with the given name.
        assert_eq!(filter.match_file("src"), MatchFile::No);
        assert_eq!(filter.match_file("src/more/test"), MatchFile::Pattern);

        // Unlike `tests`, `tests/**` only includes files under `tests`, but not a file named tests
        assert_eq!(filter.match_file("tests"), MatchFile::No);
        assert_eq!(filter.match_file("tests/more/test"), MatchFile::Pattern);

        // Unlike `match_directory`, prefixes should not be included.
        assert_eq!(filter.match_file("a"), MatchFile::No);
        assert_eq!(filter.match_file("a/test-b"), MatchFile::No);

        assert_eq!(filter.match_file("a/test-b/x"), MatchFile::No);
        assert_eq!(filter.match_file("a/test"), MatchFile::No);

        assert_eq!(filter.match_file("files/a.py"), MatchFile::Pattern);
        assert_eq!(filter.match_file("files/a.py/bcd"), MatchFile::Pattern);

        assert_eq!(filter.match_file("not_included"), MatchFile::No);
        assert_eq!(filter.match_file("files/a.pi"), MatchFile::No);
    }

    #[test]
    fn match_file_with_metacharacters_in_cwd() {
        let mut builder = IncludeFilterBuilder::new();
        builder
            .add(
                &PortableGlobPattern::parse("file", PortableGlobKind::Include)
                    .unwrap()
                    .into_absolute("/root/dir[1]"),
            )
            .unwrap();
        let filter = builder.build().unwrap();

        assert_eq!(filter.match_file("/root/dir[1]/file"), MatchFile::Literal);
        assert_eq!(filter.match_file("/root/dir1/file"), MatchFile::No);
    }

    /// Check that we skip directories that can never match.
    #[test]
    fn prefilter() {
        let filter = create_filter(["/a/b/test-*/d", "/a/b/c/e", "/b/c"]);
        let fs = setup_files([
            // Should visit
            "/a/b/test-a/d",
            "/a/b/c/e",
            "/b/c",
            // Can skip
            "/d/e",
            "/a/b/x/f",
        ]);

        let visited = std::sync::Mutex::new(Vec::new());

        // Test the prefix filtering
        fs.walk_directory("/").run(|| {
            Box::new(|entry| {
                let entry = entry.unwrap();

                if entry.file_type().is_directory() {
                    if !filter.match_directory(entry.path()) {
                        return WalkState::Skip;
                    }
                }

                visited
                    .lock()
                    .unwrap()
                    .push(entry.path().as_str().replace(MAIN_SEPARATOR, "/"));

                WalkState::Continue
            })
        });

        let mut visited = visited.into_inner().unwrap();
        visited.sort();

        // Assert that it didn't traverse into `/d` or `/a/b/x`
        assert_eq!(
            visited,
            [
                "/",
                "/a",
                "/a/b",
                "/a/b/c",
                "/a/b/c/e",
                "/a/b/test-a",
                "/a/b/test-a/d",
                "/b",
                "/b/c"
            ]
        );
    }
}
