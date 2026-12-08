#![warn(
    clippy::disallowed_methods,
    reason = "Prefer System trait methods over std methods in ty crates"
)]
mod all_symbols;
mod annotation_expression;
mod call_hierarchy;
mod code_action;
mod completion;
mod doc_highlights;
mod docstring;
mod document_symbols;
mod find_references;
mod folding_range;
mod goto;
mod goto_declaration;
mod goto_definition;
mod goto_implementation;
mod goto_type_definition;
mod hints;
mod hover;
#[cfg(test)]
mod importer;
mod inlay_hints;
mod markup;
#[cfg(test)]
mod pytest_test_discovery;
mod references;
mod rename;
mod selection_range;
mod semantic_tokens;
mod signature_help;
mod stub_mapping;
mod symbols;
mod type_hierarchy;
mod will_rename;
mod workspace_symbols;

pub use all_symbols::{AllSymbolInfo, all_symbols};
pub use call_hierarchy::incoming_calls::{IncomingCall, incoming_calls};
pub use call_hierarchy::outgoing_calls::{OutgoingCall, outgoing_calls};
pub use call_hierarchy::{CallHierarchyItem, prepare_call_hierarchy};
pub use code_action::{QuickFix, code_actions};
pub use completion::{
    Completion, CompletionCapabilities, CompletionCommand, CompletionInsertTextFormat,
    CompletionKind, CompletionSettings, completion,
};
pub use doc_highlights::document_highlights;
pub use document_symbols::document_symbols;
pub use find_references::find_references;
pub use folding_range::{FoldingRange, FoldingRangeKind, folding_ranges};
pub use goto::{goto_declaration, goto_definition, goto_type_definition};
pub use goto_implementation::goto_implementation;
pub use hints::{Hint, HintKind, hints};
pub use hover::hover;
pub use inlay_hints::{
    InlayHintKind, InlayHintLabel, InlayHintSettings, InlayHintTextEdit, inlay_hints,
};
pub use markup::MarkupKind;
pub use references::ReferencesMode;
pub use rename::{can_rename, rename};
pub use selection_range::selection_range;
pub use semantic_tokens::{
    SemanticToken, SemanticTokenModifier, SemanticTokenType, SemanticTokens, semantic_tokens,
};
pub use signature_help::{ParameterDetails, SignatureDetails, SignatureHelpInfo, signature_help};
pub use symbols::{FlatSymbols, HierarchicalSymbols, SymbolId, SymbolInfo, SymbolKind};
pub use type_hierarchy::{
    TypeHierarchyItem, prepare_type_hierarchy, type_hierarchy_subtypes, type_hierarchy_supertypes,
};
pub use will_rename::{FileRename, FileRenameEdit, will_rename_files};
pub use workspace_symbols::{WorkspaceSymbolInfo, workspace_symbols};

use ruff_db::{
    files::{File, FileRange},
    system::{SystemPath, SystemPathBuf},
    vendored::VendoredPath,
};
use ruff_text_size::{Ranged, TextRange};
use rustc_hash::{FxBuildHasher, FxHashSet};
use std::ops::{Deref, DerefMut};
use ty_project::Db;
use ty_python_semantic::ProgramEnvironment;
use ty_python_semantic::types::{Type, TypeDefinition};

type FxIndexMap<K, V> = indexmap::IndexMap<K, V, FxBuildHasher>;

/// Information associated with a text range.
#[derive(Debug, Copy, Clone, Eq, PartialEq, Hash)]
pub struct RangedValue<T> {
    pub range: FileRange,
    pub value: T,
}

impl<T> RangedValue<T> {
    pub fn file_range(&self) -> FileRange {
        self.range
    }
}

impl<T> Deref for RangedValue<T> {
    type Target = T;

    fn deref(&self) -> &Self::Target {
        &self.value
    }
}

impl<T> DerefMut for RangedValue<T> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.value
    }
}

impl<T> IntoIterator for RangedValue<T>
where
    T: IntoIterator,
{
    type Item = T::Item;
    type IntoIter = T::IntoIter;

    fn into_iter(self) -> Self::IntoIter {
        self.value.into_iter()
    }
}

/// Target to which the editor can navigate to.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct NavigationTarget {
    file: File,

    /// The range that should be focused when navigating to the target.
    ///
    /// This is typically not the full range of the node. For example, it's the range of the class's name in a class definition.
    ///
    /// The `focus_range` must be fully covered by `full_range`.
    focus_range: TextRange,

    /// The range covering the entire target.
    full_range: TextRange,
}

impl NavigationTarget {
    /// Creates a new `NavigationTarget` where the focus and full range are identical.
    fn new(file: File, range: TextRange) -> Self {
        Self {
            file,
            focus_range: range,
            full_range: range,
        }
    }

    pub fn file(&self) -> File {
        self.file
    }

    pub fn focus_range(&self) -> TextRange {
        self.focus_range
    }

    pub fn full_range(&self) -> TextRange {
        self.full_range
    }

    pub fn full_file_range(&self) -> FileRange {
        FileRange::new(self.file, self.full_range)
    }
}

impl From<FileRange> for NavigationTarget {
    fn from(value: FileRange) -> Self {
        Self {
            file: value.file(),
            focus_range: value.range(),
            full_range: value.range(),
        }
    }
}

/// Specifies the kind of reference operation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ReferenceKind {
    /// A read reference to a symbol (e.g., using a variable's value)
    Read,
    /// A write reference to a symbol (e.g., assigning to a variable)
    Write,
    /// Neither a read or a write (e.g., a function or class declaration)
    Other,
}

/// Target of a reference with information about the kind of operation.
/// Unlike `NavigationTarget`, this type is specifically designed for references
/// and contains only a single range (not separate focus/full ranges) and
/// includes information about whether the reference is a read or write operation.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ReferenceTarget {
    file_range: FileRange,
    kind: ReferenceKind,
}

impl ReferenceTarget {
    /// Creates a new `ReferenceTarget`.
    fn new(file: File, range: TextRange, kind: ReferenceKind) -> Self {
        Self {
            file_range: FileRange::new(file, range),
            kind,
        }
    }

    pub fn file(&self) -> File {
        self.file_range.file()
    }

    pub fn range(&self) -> TextRange {
        self.file_range.range()
    }

    pub fn file_range(&self) -> FileRange {
        self.file_range
    }

    pub fn kind(&self) -> ReferenceKind {
        self.kind
    }
}

#[derive(Debug, Clone)]
pub struct NavigationTargets(smallvec::SmallVec<[NavigationTarget; 1]>);

impl NavigationTargets {
    fn single(target: NavigationTarget) -> Self {
        Self(smallvec::smallvec_inline![target])
    }

    fn empty() -> Self {
        Self(smallvec::SmallVec::new_const())
    }

    fn unique(targets: impl IntoIterator<Item = NavigationTarget>) -> Self {
        let unique: FxHashSet<_> = targets.into_iter().collect();
        if unique.is_empty() {
            Self::empty()
        } else {
            let mut targets = unique.into_iter().collect::<Vec<_>>();
            targets.sort_by_key(|target| (target.file, target.focus_range.start()));
            Self(targets.into())
        }
    }

    fn iter(&self) -> std::slice::Iter<'_, NavigationTarget> {
        self.0.iter()
    }

    #[cfg(test)]
    fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    #[cfg(test)]
    fn len(&self) -> usize {
        self.0.len()
    }
}

impl IntoIterator for NavigationTargets {
    type Item = NavigationTarget;
    type IntoIter = smallvec::IntoIter<[NavigationTarget; 1]>;

    fn into_iter(self) -> Self::IntoIter {
        self.0.into_iter()
    }
}

impl<'a> IntoIterator for &'a NavigationTargets {
    type Item = &'a NavigationTarget;
    type IntoIter = std::slice::Iter<'a, NavigationTarget>;

    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}

impl FromIterator<NavigationTarget> for NavigationTargets {
    fn from_iter<T: IntoIterator<Item = NavigationTarget>>(iter: T) -> Self {
        Self::unique(iter)
    }
}

pub trait HasNavigationTargets {
    fn navigation_targets(&self, db: &dyn Db, env: &ProgramEnvironment<'_>) -> NavigationTargets;
}

impl HasNavigationTargets for Type<'_> {
    fn navigation_targets(&self, db: &dyn Db, env: &ProgramEnvironment<'_>) -> NavigationTargets {
        match self {
            Type::Union(union) => union
                .elements(db)
                .iter()
                .flat_map(|target| target.navigation_targets(db, env))
                .collect(),

            Type::Intersection(intersection) => {
                if let Some(alternatives) = intersection.finite_alternatives(db, env) {
                    return alternatives
                        .iter()
                        .flat_map(|alternative| alternative.navigation_targets(db, env))
                        .collect();
                }

                // Only consider the positive elements because the negative elements are mainly from narrowing constraints.
                let mut targets = intersection.iter_positive(db).filter(|ty| !ty.is_unknown());

                let Some(first) = targets.next() else {
                    return NavigationTargets::empty();
                };

                match targets.next() {
                    Some(_) => {
                        // If there are multiple types in the intersection, we can't navigate to a single one
                        // because the type is the intersection of all those types.
                        NavigationTargets::empty()
                    }
                    None => first.navigation_targets(db, env),
                }
            }

            Type::EnumComplement(complement) => complement
                .remaining_literal_types(db, env)
                .iter()
                .flat_map(|alternative| alternative.navigation_targets(db, env))
                .collect(),

            ty => ty
                .definition(db, env)
                .map(|definition| definition.navigation_targets(db, env))
                .unwrap_or_else(NavigationTargets::empty),
        }
    }
}

impl HasNavigationTargets for TypeDefinition<'_> {
    fn navigation_targets(&self, db: &dyn Db, _: &ProgramEnvironment<'_>) -> NavigationTargets {
        let Some(full_range) = self.full_range(db) else {
            return NavigationTargets::empty();
        };

        NavigationTargets::single(NavigationTarget {
            file: full_range.file(),
            focus_range: self.focus_range(db).unwrap_or(full_range).range(),
            full_range: full_range.range(),
        })
    }
}

/// Get the cache-relative path where vendored paths should be written to.
fn relative_cached_vendored_root() -> SystemPathBuf {
    // The vendored files are uniquely identified by the source commit.
    SystemPathBuf::from(format!("vendored/typeshed/{}", ty_vendored::SOURCE_COMMIT))
}

/// Get the cached version of a vendored path in the cache, ensuring the file is written to disk.
pub fn cached_vendored_path(
    db: &dyn ty_python_semantic::Db,
    path: &VendoredPath,
) -> Option<SystemPathBuf> {
    let writable = db.system().as_writable()?;
    let mut relative_path = relative_cached_vendored_root();
    relative_path.push(path.as_str());

    // Extract the vendored file onto the system.
    writable
        .get_or_cache(&relative_path, &|| db.vendored().read_to_string(path))
        .ok()
        .flatten()
}

/// Get the absolute root path of all cached vendored paths.
///
/// This does not ensure that this path exists (this is only used for mapping cached paths
/// back to vendored ones, so this only matters if we've already been handed a path inside here).
pub fn cached_vendored_root(db: &dyn ty_python_semantic::Db) -> Option<SystemPathBuf> {
    let writable = db.system().as_writable()?;
    let relative_root = relative_cached_vendored_root();
    Some(writable.cache_dir()?.join(relative_root))
}

/// Maps an absolute system path to a vendored path.
///
/// This is useful for normalizing file paths received from the LSP. Namely,
/// the LSP might include a *system* file path to a vendored typeshed file.
/// But the ty LSP really wants to represent that as a `VendoredPath` and not
/// a `SystemPath`. Otherwise we end up with different `File` values in memory
/// for the same file on disk.
///
/// Callers should provide [`cached_vendored_root`]. Whenever the system path
/// begins with the vendored root, this routine will return a vendored file
/// path.
pub fn map_system_to_vendored<'a>(
    cached_vendored_root: &SystemPath,
    absolute_path: &'a SystemPath,
) -> Option<&'a VendoredPath> {
    let rel_path = absolute_path.strip_prefix(cached_vendored_root).ok()?;
    Some(VendoredPath::new(rel_path.as_str()))
}

#[cfg(test)]
mod tests {
    use camino::Utf8Component;
    use insta::internals::SettingsBindDropGuard;

    use ruff_db::Db;
    use ruff_db::diagnostic::{Annotation, Diagnostic, DisplayDiagnosticConfig, UnifiedFile};
    use ruff_db::files::{File, FileRootKind, system_path_to_file};
    use ruff_db::parsed::{ParsedModuleRef, parsed_module};
    use ruff_db::source::{SourceText, source_text};
    use ruff_db::system::{DbWithTestSystem, DbWithWritableSystem, SystemPath, SystemPathBuf};
    use ruff_python_ast::PythonVersion;
    use ruff_python_trivia::textwrap::dedent;
    use ruff_text_size::TextSize;
    use ty_module_resolver::SearchPathSettings;
    use ty_project::{Db as _, ProjectMetadata, SemanticDb as _};
    use ty_python_core::ProgramFile;
    use ty_python_core::program::FallibleStrategy;

    /// A way to create a simple single-file (named `main.py`) cursor test.
    ///
    /// Use cases that require multiple files with a `<CURSOR>` marker
    /// in a file other than `main.py` can use `CursorTest::builder()`.
    pub(super) fn cursor_test(source: &str) -> CursorTest {
        CursorTest::builder().source("main.py", source).build()
    }

    pub(super) struct CursorTest {
        pub(super) db: ty_project::TestDb,
        pub(super) cursor: Cursor,
        _insta_settings_guard: SettingsBindDropGuard,
    }

    impl CursorTest {
        pub(super) fn builder() -> CursorTestBuilder {
            CursorTestBuilder::default()
        }

        pub(super) fn program_file(&self, file: File) -> ProgramFile<'_> {
            self.db.program_file(file)
        }

        pub(super) fn write_file(
            &mut self,
            path: impl AsRef<SystemPath>,
            content: &str,
        ) -> std::io::Result<()> {
            self.db.write_file(path, content)
        }

        pub(super) fn render_diagnostics<I, D>(&self, diagnostics: I) -> String
        where
            I: IntoIterator<Item = D>,
            D: IntoDiagnostic,
        {
            use std::fmt::Write;

            let mut buf = String::new();

            let config = DisplayDiagnosticConfig::new("ty").color(false).context(0);
            for diagnostic in diagnostics {
                let diag = diagnostic.into_diagnostic();
                let config = config
                    .clone()
                    .anonymized_line_numbers(diagnostic_touches_vendored_file(&self.db, &diag));
                write!(buf, "{}", diag.display(&self.db, &config)).unwrap();
            }

            buf
        }
    }

    pub(super) fn diagnostic_touches_vendored_file(db: &dyn Db, diagnostic: &Diagnostic) -> bool {
        fn annotation_is_vendored(db: &dyn Db, annotation: &Annotation) -> bool {
            matches!(
                annotation.get_span().file(),
                UnifiedFile::Ty(file) if file.path(db).is_vendored_path()
            )
        }

        diagnostic
            .primary_annotation()
            .into_iter()
            .chain(diagnostic.secondary_annotations())
            .chain(diagnostic.sub_diagnostics().iter().flat_map(|sub| {
                sub.primary_annotation()
                    .into_iter()
                    .chain(sub.secondary_annotations())
            }))
            .any(|annotation| annotation_is_vendored(db, annotation))
    }

    /// The file and offset into that file where a `<CURSOR>` marker
    /// is located.
    ///
    /// (Along with other information about that file, such as the
    /// parsed AST.)
    pub(super) struct Cursor {
        pub(super) file: File,
        pub(super) offset: TextSize,
        pub(super) parsed: ParsedModuleRef,
        pub(super) source: SourceText,
    }

    #[derive(Default)]
    pub(super) struct CursorTestBuilder {
        /// A list of source files, corresponding to the
        /// file's path and its contents.
        sources: Vec<Source>,
        snapshot_filters: Vec<(String, String)>,
        /// The python version to use.
        python_version: Option<PythonVersion>,
    }

    impl CursorTestBuilder {
        pub(super) fn build(&self) -> CursorTest {
            let mut db =
                ty_project::TestDb::new(ProjectMetadata::new("test", SystemPathBuf::from("/")));

            if let Some(python_version) = self.python_version {
                db.set_python_version(python_version);
            }

            let mut cursor: Option<Cursor> = None;
            for &Source {
                ref path,
                ref contents,
                cursor_offset,
            } in &self.sources
            {
                db.write_file(path, contents)
                    .expect("write to memory file system to be successful");

                // Add a root for the top-most component.
                let top = path.components().find_map(|c| match c {
                    Utf8Component::Normal(c) => Some(c),
                    _ => None,
                });
                if let Some(top) = top {
                    let top = SystemPath::new(top);
                    if db.system().is_directory(top) {
                        db.files().try_add_root(&db, top, FileRootKind::SearchPath);
                    }
                }

                let file = system_path_to_file(&db, path).expect("newly written file to existing");

                if let Some(offset) = cursor_offset {
                    // This assert should generally never trip, since
                    // we have an assert on `CursorTestBuilder::source`
                    // to ensure we never have more than one marker.
                    assert!(
                        cursor.is_none(),
                        "found more than one source that contains `<CURSOR>`"
                    );

                    // The cursor file is open in the editor; expected types for
                    // string-literal completions are only collected for open files.
                    db.project().open_file(&mut db, file);

                    let source = source_text(&db, file);
                    let parsed =
                        parsed_module(&db, db.program_file(file).python_file(&db)).load(&db);
                    cursor = Some(Cursor {
                        file,
                        offset,
                        parsed,
                        source,
                    });
                }
            }

            let mut insta_settings = insta::Settings::clone_current();
            insta_settings.add_filter(r#"\\(\w\w|\.|")"#, "/$1");
            // Filter out TODO types because they are different between debug and release builds.
            insta_settings.add_filter(r"@Todo\(.+\)", "@Todo");
            for (pattern, replacement) in &self.snapshot_filters {
                insta_settings.add_filter(pattern, replacement);
            }

            let insta_settings_guard = insta_settings.bind_to_scope();

            CursorTest {
                db,
                cursor: cursor.expect("at least one source to contain `<CURSOR>`"),
                _insta_settings_guard: insta_settings_guard,
            }
        }

        pub(super) fn source(
            &mut self,
            path: impl Into<SystemPathBuf>,
            contents: impl AsRef<str>,
        ) -> &mut CursorTestBuilder {
            add_source(&mut self.sources, path, contents);
            self
        }

        pub(super) fn snapshot_filter(
            &mut self,
            pattern: impl Into<String>,
            replacement: impl Into<String>,
        ) -> &mut CursorTestBuilder {
            self.snapshot_filters
                .push((pattern.into(), replacement.into()));
            self
        }

        pub(super) fn python_version(&mut self, version: PythonVersion) -> &mut CursorTestBuilder {
            self.python_version = Some(version);
            self
        }

        /// Convert to a builder that supports site-packages (third-party dependencies).
        pub(super) fn with_site_packages(self) -> SitePackagesCursorTestBuilder {
            SitePackagesCursorTestBuilder {
                sources: self.sources,
                site_packages_sources: Vec::new(),
                import_roots: vec![SystemPathBuf::from(".")],
            }
        }
    }

    /// A cursor test builder that supports site-packages (third-party
    /// dependencies).
    ///
    /// Use `CursorTestBuilder::builder().with_site_packages()` to
    /// create one.
    ///
    /// Unlike `CursorTest`, first party source files go in `/src` and
    /// third party sources go in `/site-packages`.
    ///
    /// TODO: Ideally this would be rolled into `CursorTestBuilder`
    /// so that we don't have two of these somewhat similar helpers.
    pub(super) struct SitePackagesCursorTestBuilder {
        sources: Vec<Source>,
        site_packages_sources: Vec<Source>,
        import_roots: Vec<SystemPathBuf>,
    }

    impl SitePackagesCursorTestBuilder {
        pub(super) fn build(&self) -> CursorTest {
            let project_root = SystemPathBuf::from("/src");
            let site_packages_path = SystemPathBuf::from("/site-packages");

            let mut db =
                ty_project::TestDb::new(ProjectMetadata::new("test", project_root.clone()));

            let import_roots: Vec<_> = self
                .import_roots
                .iter()
                .map(|path| SystemPath::absolute(path, &project_root))
                .collect();
            for import_root in &import_roots {
                db.memory_file_system()
                    .create_directory_all(import_root)
                    .expect("create the import root");
            }

            // Write site-packages files first.
            for Source {
                path,
                contents,
                cursor_offset: _,
            } in &self.site_packages_sources
            {
                let full_path = site_packages_path.join(path);
                db.write_file(&full_path, contents)
                    .expect("write to memory file system to be successful");
            }

            // Configure search paths with site-packages
            let search_paths = SearchPathSettings {
                src_roots: import_roots,
                site_packages_paths: vec![site_packages_path],
                ..SearchPathSettings::empty()
            }
            .to_search_paths(db.system(), db.vendored(), &FallibleStrategy)
            .expect("valid search paths");

            let project = db.project();
            let mut settings = project.program_settings(&db).clone();
            settings.search_paths = search_paths;
            project.update_program(&mut db, settings);

            let mut cursor: Option<Cursor> = None;
            for &Source {
                ref path,
                ref contents,
                cursor_offset,
            } in &self.sources
            {
                let path = project_root.join(path);

                db.write_file(&path, contents)
                    .expect("write to memory file system to be successful");

                let file = system_path_to_file(&db, &path).expect("newly written file to existing");

                if let Some(offset) = cursor_offset {
                    assert!(
                        cursor.is_none(),
                        "found more than one source that contains `<CURSOR>`"
                    );

                    // The cursor file is open in the editor; expected types for
                    // string-literal completions are only collected for open files.
                    db.project().open_file(&mut db, file);

                    let source = source_text(&db, file);
                    let parsed =
                        parsed_module(&db, db.program_file(file).python_file(&db)).load(&db);
                    cursor = Some(Cursor {
                        file,
                        offset,
                        parsed,
                        source,
                    });
                }
            }

            let mut insta_settings = insta::Settings::clone_current();
            insta_settings.add_filter(r#"\\(\w\w|\.|")"#, "/$1");
            insta_settings.add_filter(r"@Todo\(.+\)", "@Todo");

            let insta_settings_guard = insta_settings.bind_to_scope();

            CursorTest {
                db,
                cursor: cursor.expect("at least one source to contain `<CURSOR>`"),
                _insta_settings_guard: insta_settings_guard,
            }
        }

        pub(super) fn source(
            &mut self,
            path: impl Into<SystemPathBuf>,
            contents: impl AsRef<str>,
        ) -> &mut SitePackagesCursorTestBuilder {
            add_source(&mut self.sources, path, contents);
            self
        }

        /// Set the import roots relative to the project root, in search order.
        pub(super) fn import_roots(&mut self, paths: &[&str]) -> &mut Self {
            self.import_roots = paths.iter().copied().map(SystemPathBuf::from).collect();
            self
        }

        /// Add a file to site-packages (simulating a third-party dependency).
        /// The path should be relative to site-packages root (e.g., "numpy/__init__.py").
        pub(super) fn site_packages(
            &mut self,
            path: impl Into<SystemPathBuf>,
            contents: impl AsRef<str>,
        ) -> &mut SitePackagesCursorTestBuilder {
            let path = path.into();
            let contents = dedent(contents.as_ref()).into_owned();
            self.site_packages_sources.push(Source {
                path,
                contents,
                cursor_offset: None,
            });
            self
        }
    }

    fn add_source(
        sources: &mut Vec<Source>,
        path: impl Into<SystemPathBuf>,
        contents: impl AsRef<str>,
    ) {
        const MARKER: &str = "<CURSOR>";

        let path = path.into();
        let contents = dedent(contents.as_ref()).into_owned();
        let Some(cursor_offset) = contents.find(MARKER) else {
            sources.push(Source {
                path,
                contents,
                cursor_offset: None,
            });
            return;
        };

        if let Some(source) = sources.iter().find(|src| src.cursor_offset.is_some()) {
            panic!(
                "cursor tests must contain exactly one file \
                 with a `<CURSOR>` marker, but found a marker \
                 in both `{path1}` and `{path2}`",
                path1 = source.path,
                path2 = path,
            );
        }

        let mut without_cursor_marker = contents[..cursor_offset].to_string();
        without_cursor_marker.push_str(&contents[cursor_offset + MARKER.len()..]);
        let cursor_offset =
            TextSize::try_from(cursor_offset).expect("source to be smaller than 4GB");
        sources.push(Source {
            path,
            contents: without_cursor_marker,
            cursor_offset: Some(cursor_offset),
        });
    }

    struct Source {
        path: SystemPathBuf,
        contents: String,
        cursor_offset: Option<TextSize>,
    }

    pub(super) trait IntoDiagnostic {
        fn into_diagnostic(self) -> Diagnostic;
    }

    pub(super) fn pytest_cursor_test_builder() -> SitePackagesCursorTestBuilder {
        let mut builder = CursorTest::builder().with_site_packages();
        builder
            .site_packages(
                "_pytest/__init__.py",
                r#"
                "#,
            )
            .site_packages(
                "_pytest/__init__.pyi",
                r#"
                "#,
            )
            .site_packages(
                "_pytest/config/__init__.py",
                r#"
                default_plugins = ("tmpdir",)
                "#,
            )
            .site_packages(
                "_pytest/mark/__init__.pyi",
                r#"
                "#,
            )
            .site_packages(
                "_pytest/mark/structures.pyi",
                r#"
                class MarkDecorator:
                    def __call__(self, *args: object, **kwargs: object) -> object: ...

                class _ParametrizeMarkDecorator(MarkDecorator): ...

                class MarkGenerator:
                    parametrize: _ParametrizeMarkDecorator
                "#,
            )
            .site_packages(
                "_pytest/fixtures.pyi",
                r#"
                from typing import Any, Callable

                def fixture(
                    function: Callable[..., Any] | None = ...,
                    *,
                    name: str | None = ...,
                ) -> Any: ...
                "#,
            )
            .site_packages(
                "_pytest/tmpdir.py",
                r#"
                from _pytest.fixtures import fixture

                @fixture
                def tmp_path(): ...
                "#,
            )
            .site_packages(
                "pytest/__init__.pyi",
                r#"
                from _pytest.fixtures import fixture as fixture
                from _pytest.mark.structures import MarkGenerator

                mark: MarkGenerator
                "#,
            );
        builder
    }
}
