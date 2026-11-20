use ruff_python_ast::AstNode as _;
use std::fmt::Formatter;
use std::sync::{Arc, OnceLock};

use arc_swap::ArcSwapOption;
use get_size2::{GetSize, GetSizeTracker};
use ruff_python_ast::token::Tokens;
use ruff_python_ast::{NodeIndex, NodeIndexError, PythonVersion, StringLiteral};
use ruff_python_parser::{
    Mode, ParseError, ParseErrorType, ParseOptions, Parsed, ParsedSyntax, parse_cells_unchecked,
    parse_string_annotation, parse_unchecked,
};
use ruff_text_size::Ranged;

use crate::files::{File, FilePath, FileRootKind};
use crate::source::{read_source_text, source_text};
use crate::{Db, PythonFile};

/// Returns the parsed module for `file`.
/// Accessing [its tokens](ParsedModuleRef::tokens) may require reparsing the file.
///
/// The query uses Ruff's error-resilient parser. That means that the parser always succeeds to produce an
/// AST even if the file contains syntax errors. The parse errors
/// are then accessible through [`ParsedSyntax::errors`].
///
/// The query is only cached when the [`source_text()`] hasn't changed. This is because
/// comparing two ASTs is a non-trivial operation and every offset change is directly
/// reflected in the changed AST offsets.
/// The other reason is that Ruff's AST doesn't implement `Eq` which Salsa requires
/// for determining if a query result is unchanged.
///
/// The eviction capacity of 200 was picked without any empirical evidence that it's optimal,
/// instead it's a wild guess that it should be unlikely that incremental changes involve
/// more than 200 modules. Parsed ASTs within the same revision are never evicted by Salsa.
#[salsa::tracked(returns(ref), no_eq, heap_size=ruff_memory_usage::heap_size, eviction(policy = sieve, capacity = 200))]
pub fn parsed_module(db: &dyn Db, file: PythonFile<'_>) -> ParsedModule {
    let source_file = file.file(db);
    let python_version = file.python_version(db);
    let _span = tracing::trace_span!("parsed_module", ?source_file, %python_version).entered();

    let retention = TokenRetention::for_file(db, source_file);
    let indexed = parse_and_index(db, source_file, python_version, retention);
    ParsedModule {
        file: source_file,
        python_version,
        inner: Arc::new(ArcSwapOption::new(Some(indexed))),
    }
}

pub(super) fn disable_eviction(db: &mut dyn Db) {
    parsed_module::set_eviction_capacity(db, 0);
}

enum TokenRetention {
    Keep,
    Defer,
}

impl TokenRetention {
    /// A root's kind can become stale when search paths change. A wrong guess only
    /// affects the cost of loading tokens.
    fn for_file(db: &dyn Db, file: File) -> Self {
        match file.path(db) {
            FilePath::Vendored(_) => Self::Defer,
            FilePath::SystemVirtual(_) => Self::Keep,
            FilePath::System(path) => {
                let root = db.files().root(db, path);
                if root.is_some_and(|root| {
                    root.kind_at_time_of_creation(db) == FileRootKind::SitePackages
                }) {
                    Self::Defer
                } else {
                    Self::Keep
                }
            }
        }
    }
}

fn parse_options(db: &dyn Db, file: File, target_version: PythonVersion) -> ParseOptions {
    ParseOptions::from(file.source_type(db)).with_target_version(target_version)
}

fn parse_and_index(
    db: &dyn Db,
    file: File,
    target_version: PythonVersion,
    retention: TokenRetention,
) -> Arc<IndexedModule> {
    // A bundled stub's AST is often enough for type inference. Only cache its decompressed
    // source if a caller asks for the text itself.
    let source = if file.path(db).is_vendored_path() {
        read_source_text(db, file)
    } else {
        source_text(db, file)
    };

    if let Some(notebook) = source.as_notebook() {
        // Parse each cell independently so an error in one cell can't mask errors in another.
        // Keep the tokens because reparsing the concatenated source would lose cell boundaries.
        let options = ParseOptions::from(Mode::Ipython).with_target_version(target_version);
        let parsed =
            parse_cells_unchecked(&source, notebook.cell_offsets().content_ranges(), &options);
        return IndexedModule::new(parsed, TokenRetention::Keep);
    }

    let parsed = parse_unchecked(&source, parse_options(db, file, target_version))
        .try_into_module()
        .expect("PySourceType always parses into a module");
    IndexedModule::new(parsed, retention)
}

pub fn parsed_string_annotation(
    source: &str,
    string: StringLiteral<'_>,
) -> Result<Parsed<ruff_python_ast::kind::ModExpression>, ParseError> {
    let mut expr = parse_string_annotation(source, string)?;

    expr.index_string_annotation(string.node_index()).map_err(|err| {
        let message = match err {
            NodeIndexError::NoParent => {
                "Internal error: string annotation's parent had no NodeIndex"
            }
            NodeIndexError::TooNested => {
                "Too many levels of nested string annotations; \
                remove the redundant nested quotes"
            }
            NodeIndexError::OverflowedIndices => {
                "File too long for string annotations; either break up the file \
                or don't use string annotations"
            }
            NodeIndexError::OverflowedSubIndices => {
                "File too long for nested string annotations; remove the redundant nested quotes"
            }
            NodeIndexError::ExhaustedSubIndices => {
                "String annotation is too long; consider introducing type aliases to simplify"
            }
            NodeIndexError::ExhaustedSubSubIndices => {
                "Nested string annotation is too long; remove the redundant nested quotes"
            }
        };

        ParseError {
            error: ParseErrorType::StringAnnotationError(message),
            location: string.range(),
        }
    })?;

    Ok(expr)
}

/// A wrapper around a parsed module.
///
/// This type manages instances of the module AST. A particular instance of the AST
/// is represented with the [`ParsedModuleRef`] type.
#[derive(Clone)]
pub struct ParsedModule {
    file: File,
    python_version: PythonVersion,
    inner: Arc<ArcSwapOption<IndexedModule>>,
}

impl ParsedModule {
    /// Loads a reference to the parsed module.
    ///
    /// Note that holding on to the reference will prevent garbage collection
    /// of the AST. This method will reparse the module if it has been collected.
    pub fn load(&self, db: &dyn Db) -> ParsedModuleRef {
        let parsed = match self.inner.load_full() {
            Some(parsed) => parsed,
            None => {
                // Keep the tokens on reload so a call to `tokens` doesn't parse the file again.
                let parsed =
                    parse_and_index(db, self.file, self.python_version, TokenRetention::Keep);
                tracing::debug!(
                    "File `{}` was reparsed after being collected in the current Salsa revision",
                    self.file.path(db)
                );

                self.inner.store(Some(parsed.clone()));
                parsed
            }
        };

        ParsedModuleRef {
            indexed: parsed,
            file: self.file,
            python_version: self.python_version,
        }
    }

    /// Loads the parsed module and simultaneously notes whether the underlying
    /// file is closed. If so, we proactively clear its AST from the Salsa cache
    /// when the returned guard is dropped.
    ///
    /// This is intended for use in language server operations that scan all of
    /// the files in a workspace, often exceeding the cache capacity for parsed
    /// modules. Clearing ASTs proactively helps mitigate unpredictable pauses
    /// that would otherwise occur on the next database update, but it can also
    /// reduce the efficiency of our cache, so we should replace this with a more
    /// robust solution eventually: <https://github.com/astral-sh/ty/issues/3909>.
    pub fn load_then_clear_on_drop(&self, db: &dyn Db) -> ParsedModuleGuard {
        ParsedModuleGuard {
            module: self.load(db),
            clear_on_drop: self.is_file_closed(db).then(|| self.clone()),
        }
    }

    fn is_file_closed(&self, db: &dyn Db) -> bool {
        !db.system().is_file_open(self.file.path(db))
    }

    /// Clears the cached AST if the file is closed. This never loads the AST.
    pub fn clear_if_closed(&self, db: &dyn Db) {
        if self.is_file_closed(db) {
            self.clear();
        }
    }

    /// Clear the parsed module, dropping the AST once all references to it are dropped.
    pub fn clear(&self) {
        self.inner.store(None);
    }
}

impl std::fmt::Debug for ParsedModule {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("ParsedModule").field(&self.inner).finish()
    }
}

impl PartialEq for ParsedModule {
    fn eq(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.inner, &other.inner)
    }
}

impl Eq for ParsedModule {}

impl GetSize for ParsedModule {
    fn get_heap_size_with_tracker<T: GetSizeTracker>(&self, mut tracker: T) -> (usize, T) {
        if !tracker.track(Arc::as_ptr(&self.inner)) {
            return (0, tracker);
        }

        // The cache slot stays allocated even after the AST is cleared.
        let slot_size = size_of_val(&*self.inner);
        let (ast_size, tracker) = self.inner.load().get_heap_size_with_tracker(tracker);
        (slot_size + ast_size, tracker)
    }
}

/// Cheap cloneable wrapper around an instance of a module AST.
#[derive(Clone)]
pub struct ParsedModuleRef {
    indexed: Arc<IndexedModule>,
    file: File,
    python_version: PythonVersion,
}

impl ParsedModuleRef {
    /// Returns the file associated with this AST.
    #[cfg(debug_assertions)]
    pub fn file(&self) -> File {
        self.file
    }

    /// Returns the Python version used to parse this AST.
    #[cfg(debug_assertions)]
    pub fn python_version(&self) -> PythonVersion {
        self.python_version
    }

    /// Returns the tokens for this module.
    ///
    /// For installed packages and bundled stubs, the first call may reparse the
    /// file. Subsequent calls reuse the tokens for the lifetime of this AST.
    /// Use the same database revision that produced the module.
    pub fn tokens(&self, db: &dyn Db) -> &Tokens {
        self.indexed.tokens.get_or_init(|| {
            tracing::debug!("Reparsing `{}` for its tokens", self.file.path(db));
            // Parser error recovery can change the token stream, so lexing alone
            // would not reproduce the tokens that correspond to this AST.
            let source = source_text(db, self.file);
            let options = parse_options(db, self.file, self.python_version);
            let (_, mut tokens) = parse_unchecked(&source, options).into_parts();
            tokens.shrink_to_fit();
            tokens
        })
    }

    /// Number of indexed nodes in the root AST.
    pub fn node_count(&self) -> usize {
        self.ast().len()
    }

    /// Looks up a module row by its key.
    pub fn get_by_index(&self, index: NodeIndex) -> ruff_python_ast::SyntaxNode<'_> {
        index
            .as_u32()
            .and_then(|row| self.ast().row(row))
            .expect("row belongs to the module")
    }
}

impl std::ops::Deref for ParsedModuleRef {
    type Target = ParsedSyntax<ruff_python_ast::kind::ModModule>;

    fn deref(&self) -> &Self::Target {
        &self.indexed.parsed
    }
}

/// A parsed module reference that clears the cached AST on drop if the file was closed when loaded.
pub struct ParsedModuleGuard {
    module: ParsedModuleRef,
    clear_on_drop: Option<ParsedModule>,
}

impl std::ops::Deref for ParsedModuleGuard {
    type Target = ParsedModuleRef;

    fn deref(&self) -> &Self::Target {
        &self.module
    }
}

impl Drop for ParsedModuleGuard {
    fn drop(&mut self) {
        if let Some(module) = &self.clear_on_drop {
            module.clear();
        }
    }
}

#[derive(Debug, GetSize)]
struct IndexedModule {
    parsed: ParsedSyntax<ruff_python_ast::kind::ModModule>,
    tokens: OnceLock<Tokens>,
}

impl IndexedModule {
    fn new(
        mut parsed: Parsed<ruff_python_ast::kind::ModModule>,
        retention: TokenRetention,
    ) -> Arc<Self> {
        parsed.index_module();
        parsed.shrink_to_fit();
        let (parsed, mut tokens) = parsed.into_parts();
        let tokens = match retention {
            TokenRetention::Keep => {
                tokens.shrink_to_fit();
                OnceLock::from(tokens)
            }
            TokenRetention::Defer => OnceLock::new(),
        };
        Arc::new(Self { parsed, tokens })
    }
}

#[cfg(test)]
mod tests {
    use crate::Db;
    use crate::PythonFile;
    use crate::files::{system_path_to_file, vendored_path_to_file};
    use crate::parsed::parsed_module;
    use crate::source::source_text;
    use crate::system::{
        DbWithTestSystem, DbWithWritableSystem as _, SystemPath, SystemVirtualPath,
    };
    use crate::tests::TestDb;
    use crate::vendored::{VendoredFileSystemBuilder, VendoredPath};
    use ruff_python_ast::AstNode as _;
    use ruff_python_ast::{NodeIndex, NodeIndexError, PythonVersion, sub_indices};
    use ruff_python_parser::parse_expression;
    use salsa::EventKind;
    use zip::CompressionMethod;

    #[test]
    fn nested_annotation_at_key_limit() {
        let (parent, _) = sub_indices(0).unwrap();
        let (first, last) = sub_indices(parent).unwrap();
        let mut annotation = parse_expression(r#"f"{x:0}{y:0}""#).unwrap();
        annotation
            .index_string_annotation(NodeIndex::from(parent))
            .unwrap();
        let mut keys: Vec<_> = annotation
            .root()
            .descendants()
            .skip(1)
            .map(|node| node.node_index().as_u32().unwrap())
            .collect();
        keys.sort_unstable();
        assert_eq!(keys, (first..=last).collect::<Vec<_>>());

        let mut over_limit = parse_expression(r#"not f"{x:0}{y:0}""#).unwrap();
        assert!(matches!(
            over_limit.index_string_annotation(NodeIndex::from(parent)),
            Err(NodeIndexError::ExhaustedSubSubIndices)
        ));
    }

    #[test]
    fn python_file() -> crate::system::Result<()> {
        let mut db = TestDb::new();
        let path = "test.py";

        db.write_file(path, "x = 10")?;

        let file = system_path_to_file(&db, path).unwrap();

        let file = PythonFile::new(&db, file, PythonVersion::latest_ty());
        let parsed = parsed_module(&db, file).load(&db);

        assert!(parsed.has_valid_syntax());

        Ok(())
    }

    #[test]
    fn python_ipynb_file() -> crate::system::Result<()> {
        let mut db = TestDb::new();
        let path = SystemPath::new("test.ipynb");

        db.write_file(path, "%timeit a = b")?;

        let file = system_path_to_file(&db, path).unwrap();

        let file = PythonFile::new(&db, file, PythonVersion::latest_ty());
        let parsed = parsed_module(&db, file).load(&db);

        assert!(parsed.has_valid_syntax());

        Ok(())
    }

    #[test]
    fn virtual_python_file() -> crate::system::Result<()> {
        let mut db = TestDb::new();
        let path = SystemVirtualPath::new("untitled:Untitled-1");

        db.write_virtual_file(path, "x = 10");

        let virtual_file = db.files().virtual_file(&db, path);

        let file = PythonFile::new(&db, virtual_file.file(), PythonVersion::latest_ty());
        let parsed = parsed_module(&db, file).load(&db);

        assert!(parsed.has_valid_syntax());

        Ok(())
    }

    #[test]
    fn virtual_ipynb_file() -> crate::system::Result<()> {
        let mut db = TestDb::new();
        let path = SystemVirtualPath::new("untitled:Untitled-1.ipynb");

        db.write_virtual_file(path, "%timeit a = b");

        let virtual_file = db.files().virtual_file(&db, path);

        let file = PythonFile::new(&db, virtual_file.file(), PythonVersion::latest_ty());
        let parsed = parsed_module(&db, file).load(&db);

        assert!(parsed.has_valid_syntax());

        Ok(())
    }

    #[test]
    fn vendored_file() {
        let mut db = TestDb::new();

        let mut vendored_builder = VendoredFileSystemBuilder::new(CompressionMethod::Stored);
        vendored_builder
            .add_file(
                "path.pyi",
                r#"
import sys

if sys.platform == "win32":
    from ntpath import *
    from ntpath import __all__ as __all__
else:
    from posixpath import *
    from posixpath import __all__ as __all__"#,
            )
            .unwrap();
        let vendored = vendored_builder.finish().unwrap();
        db.with_vendored(vendored);

        let file = vendored_path_to_file(&db, VendoredPath::new("path.pyi")).unwrap();

        let python_file = PythonFile::new(&db, file, PythonVersion::latest_ty());
        let parsed = parsed_module(&db, python_file).load(&db);

        assert!(parsed.has_valid_syntax());

        // Parsing alone leaves the source-text query unevaluated.
        db.clear_salsa_events();
        let _ = source_text(&db, file);
        assert!(
            db.take_salsa_events()
                .iter()
                .any(|event| matches!(event.kind, EventKind::WillExecute { .. }))
        );
    }

    #[test]
    fn same_file_at_different_python_versions() -> crate::system::Result<()> {
        let mut db = TestDb::new();
        db.write_file("test.py", "type Alias = int")?;
        let file = system_path_to_file(&db, "test.py").unwrap();

        let py311 = PythonFile::new(&db, file, PythonVersion::PY311);
        let py312 = PythonFile::new(&db, file, PythonVersion::PY312);
        let parsed_py311 = parsed_module(&db, py311);
        let parsed_py312 = parsed_module(&db, py312);

        for _ in 0..2 {
            assert!(
                !parsed_py311
                    .load(&db)
                    .unsupported_syntax_errors()
                    .is_empty()
            );
            assert!(
                parsed_py312
                    .load(&db)
                    .unsupported_syntax_errors()
                    .is_empty()
            );

            parsed_py311.clear();
            parsed_py312.clear();
        }

        Ok(())
    }
}
