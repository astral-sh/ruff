use std::fmt::Formatter;
use std::sync::Arc;

use arc_swap::ArcSwapOption;
use get_size2::GetSize;
use ruff_python_ast::{
    AnyRootNodeRef, HasNodeIndex, ModExpression, ModModule, NodeIndex, NodeIndexError,
    PythonVersion, StringLiteral,
};
use ruff_python_parser::{
    ParseError, ParseErrorType, ParseOptions, Parsed, parse_cells_unchecked,
    parse_string_annotation, parse_unchecked,
};

use crate::files::File;
use crate::source::{read_source_text, source_text};
use crate::{Db, PythonFile};

/// Returns the parsed AST of `file`, including its token stream.
///
/// The query uses Ruff's error-resilient parser. That means that the parser always succeeds to produce an
/// AST even if the file contains syntax errors. The parse errors
/// are then accessible through [`Parsed::errors`].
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

    let parsed = parsed_module_impl(db, source_file, python_version);

    ParsedModule::new(source_file, python_version, parsed)
}

pub(super) fn disable_eviction(db: &mut dyn Db) {
    parsed_module::set_eviction_capacity(db, 0);
}

fn parsed_module_impl(db: &dyn Db, file: File, target_version: PythonVersion) -> Parsed<ModModule> {
    // A bundled stub's AST is often enough for type inference. Only cache its decompressed
    // source if a caller asks for the text itself.
    let source = if file.path(db).is_vendored_path() {
        read_source_text(db, file)
    } else {
        source_text(db, file)
    };
    let ty = file.source_type(db);

    let options = ParseOptions::from(ty).with_target_version(target_version);

    // Notebooks parse each cell as an independent module so a syntax error confined to one cell is
    // surfaced instead of being masked by a later cell's content. Regular files take the existing
    // single-parse path.
    if let Some(notebook) = source.as_notebook() {
        parse_cells_unchecked(&source, notebook.cell_offsets().content_ranges(), &options)
    } else {
        parse_unchecked(&source, options)
            .try_into_module()
            .expect("PySourceType always parses into a module")
    }
}

pub fn parsed_string_annotation(
    source: &str,
    string: &StringLiteral,
) -> Result<Parsed<ModExpression>, ParseError> {
    let expr = parse_string_annotation(source, string)?;

    // We need the sub-ast of the string annotation to be indexed
    indexed::ensure_indexed(&expr, string.node_index().load()).map_err(|err| {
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
            location: string.range,
        }
    })?;

    Ok(expr)
}

/// A wrapper around a parsed module.
///
/// This type manages instances of the module AST. A particular instance of the AST
/// is represented with the [`ParsedModuleRef`] type.
#[derive(Clone, get_size2::GetSize)]
pub struct ParsedModule {
    file: File,
    python_version: PythonVersion,
    #[get_size(size_fn = arc_swap_size)]
    inner: Arc<ArcSwapOption<indexed::IndexedModule>>,
}

impl ParsedModule {
    fn new(file: File, python_version: PythonVersion, parsed: Parsed<ModModule>) -> Self {
        Self {
            file,
            python_version,
            inner: Arc::new(ArcSwapOption::new(Some(indexed::IndexedModule::new(
                parsed,
            )))),
        }
    }
    /// Loads a reference to the parsed module.
    ///
    /// Note that holding on to the reference will prevent garbage collection
    /// of the AST. This method will reparse the module if it has been collected.
    pub fn load(&self, db: &dyn Db) -> ParsedModuleRef {
        let parsed = match self.inner.load_full() {
            Some(parsed) => parsed,
            None => {
                // Re-parse the file.
                let parsed = indexed::IndexedModule::new(parsed_module_impl(
                    db,
                    self.file,
                    self.python_version,
                ));
                tracing::debug!(
                    "File `{}` was reparsed after being collected in the current Salsa revision",
                    self.file.path(db)
                );

                self.inner.store(Some(parsed.clone()));
                parsed
            }
        };

        ParsedModuleRef {
            module: self.clone(),
            indexed: parsed,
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
            clear_on_drop: !db.system().is_file_open(self.file.path(db)),
        }
    }

    /// Clear the parsed module, dropping the AST once all references to it are dropped.
    pub fn clear(&self) {
        self.inner.store(None);
    }

    /// Returns the file to which this module belongs.
    pub fn file(&self) -> File {
        self.file
    }

    /// Returns the Python version used to parse this module.
    pub fn python_version(&self) -> PythonVersion {
        self.python_version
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

/// Cheap cloneable wrapper around an instance of a module AST.
#[derive(Clone)]
pub struct ParsedModuleRef {
    module: ParsedModule,
    indexed: Arc<indexed::IndexedModule>,
}

impl ParsedModuleRef {
    /// Returns a reference to the [`ParsedModule`] that this instance was loaded from.
    pub fn module(&self) -> &ParsedModule {
        &self.module
    }

    /// Number of indexed nodes in the root AST.
    pub fn node_count(&self) -> usize {
        self.indexed.node_count()
    }

    /// Returns a reference to the AST node at the given index.
    pub fn get_by_index<'ast>(&'ast self, index: NodeIndex) -> AnyRootNodeRef<'ast> {
        self.indexed.get_by_index(index)
    }
}

impl std::ops::Deref for ParsedModuleRef {
    type Target = Parsed<ModModule>;

    fn deref(&self) -> &Self::Target {
        &self.indexed.parsed
    }
}

/// A parsed module reference that clears the cached AST on drop if the file was closed when loaded.
pub struct ParsedModuleGuard {
    module: ParsedModuleRef,
    clear_on_drop: bool,
}

impl std::ops::Deref for ParsedModuleGuard {
    type Target = ParsedModuleRef;

    fn deref(&self) -> &Self::Target {
        &self.module
    }
}

impl Drop for ParsedModuleGuard {
    fn drop(&mut self) {
        if self.clear_on_drop {
            self.module.module().clear();
        }
    }
}

/// Returns the heap-size of the currently stored `T` in the `ArcSwap`.
fn arc_swap_size<T>(arc_swap: &Arc<ArcSwapOption<T>>) -> usize
where
    T: GetSize,
{
    if let Some(value) = &*arc_swap.load() {
        T::get_heap_size(value)
    } else {
        0
    }
}

mod indexed {
    use std::marker::PhantomData;
    use std::sync::Arc;

    use ruff_python_ast::visitor::source_order::*;
    use ruff_python_ast::*;
    use ruff_python_parser::Parsed;

    /// A wrapper around the AST that allows access to AST nodes by index.
    #[derive(Debug, get_size2::GetSize)]
    pub struct IndexedModule {
        index: IndexedNodes,
        pub parsed: Parsed<ModModule>,
    }

    /// Compact storage for the address and [`RootNodeKind`] of every indexed AST node.
    ///
    /// This stores the information needed to reconstruct an [`AnyRootNodeRef`] without retaining
    /// a fat pointer per node. Entries are divided into fixed-size chunks so that unrelated AST
    /// allocations do not force every node into a wider representation. Each chunk starts on a
    /// word boundary in `words`.
    ///
    /// # Safety invariant
    ///
    /// Every entry preserves the exact exposed address and [`RootNodeKind`] obtained from the same
    /// [`AnyRootNodeRef`]. Relative entries use lossless address arithmetic and wide entries store
    /// the full address. The parsed AST is placed in its final [`Arc`] before those addresses are
    /// collected. Installing the completed index does not move or mutate the parsed AST, and no
    /// API moves, replaces, or mutably exposes it while the index exists. Lookups pair each stored
    /// address with `NonNull::with_exposed_provenance` and its original kind.
    ///
    /// # Memory reporting
    ///
    /// The actual number of words used by the index depends on the relative addresses of the AST
    /// nodes. Allocator placement can vary between processes, which makes exact accounting noisy
    /// in CI memory comparisons even when the indexed AST is unchanged. Memory reports normalize
    /// the payload to a fixed 32 bits per entry. This conservatively covers 99% of entries in the
    /// measured Ruff corpus while preserving the size reduction over storing a full
    /// [`AnyRootNodeRef`] per node. The actual encoding is often narrower than 32 bits. This only
    /// affects memory reporting; the index itself continues to use the narrowest lossless
    /// representation for each chunk.
    #[derive(Debug, Default)]
    struct IndexedNodes {
        chunks: Box<[IndexChunk]>,
        words: Box<[u64]>,
    }

    /// Describes the entries for one consecutive group of node indices.
    #[derive(Debug, get_size2::GetSize)]
    struct IndexChunk {
        /// Minimum node address in a relative chunk; unused for a wide chunk.
        base: usize,
        /// Index of this chunk's first word in [`IndexedNodes::words`].
        word_start: u32,
        /// Number of bits per packed entry.
        entry_bits: u8,
        /// Number of entries, which is only less than [`IndexedNodes::CHUNK_LEN`] in the last
        /// chunk.
        entry_count: u8,
        layout: IndexChunkLayout,
    }

    impl get_size2::GetSize for IndexedNodes {
        fn get_heap_size_with_tracker<T: get_size2::GetSizeTracker>(
            &self,
            tracker: T,
        ) -> (usize, T) {
            let (chunks_size, tracker) =
                get_size2::GetSize::get_heap_size_with_tracker(&self.chunks, tracker);
            let words = self
                .chunks
                .iter()
                .map(|chunk| {
                    (usize::from(chunk.entry_count) * Self::REPORTED_ENTRY_BITS)
                        .div_ceil(u64::BITS as usize)
                })
                .sum::<usize>();

            (chunks_size + words * size_of::<u64>(), tracker)
        }
    }

    #[derive(Copy, Clone, Debug, get_size2::GetSize)]
    #[repr(u8)]
    enum IndexChunkLayout {
        /// Packs each scaled address offset together with its root-node kind:
        ///
        /// ```text
        /// | address offset | root-node kind |
        ///   entry_bits - 5       5 bits
        /// ```
        ///
        /// The original address is `base + address_offset * ALIGNMENT`. Entries may cross `u64`
        /// boundaries and the unused bits at the end of the chunk are padding.
        Relative,
        /// Stores full addresses followed by a packed stream of root-node kinds:
        ///
        /// ```text
        /// | address 0 | ... | address n - 1 | kind 0 | ... | kind n - 1 |
        ///     64 bits           64 bits        5 bits          5 bits
        /// ```
        Wide,
    }

    /// Stages one chunk of exposed addresses and their corresponding kinds in source order.
    /// Only the first `len` entries of each column belong to the current chunk.
    struct IndexedNodesBuilder<'ast> {
        chunks: Vec<IndexChunk>,
        words: Vec<u64>,
        addresses: [usize; IndexedNodes::CHUNK_LEN],
        kinds: [RootNodeKind; IndexedNodes::CHUNK_LEN],
        len: usize,
        base: usize,
        max: usize,
        aligned: bool,
        // Keep the borrow of the AST even though we split each reference on insertion.
        marker: PhantomData<AnyRootNodeRef<'ast>>,
        #[cfg(test)]
        all_nodes: Vec<AnyRootNodeRef<'ast>>,
    }

    impl<'ast> IndexedNodesBuilder<'ast> {
        fn new() -> Self {
            Self {
                chunks: Vec::new(),
                words: Vec::new(),
                addresses: [0; IndexedNodes::CHUNK_LEN],
                kinds: [RootNodeKind::Mod; IndexedNodes::CHUNK_LEN],
                len: 0,
                base: usize::MAX,
                max: 0,
                aligned: true,
                marker: PhantomData,
                #[cfg(test)]
                all_nodes: Vec::new(),
            }
        }

        fn push(&mut self, node: AnyRootNodeRef<'ast>) {
            #[cfg(test)]
            self.all_nodes.push(node);

            let (kind, pointer) = node.into_raw_parts();
            let address = pointer.as_ptr().expose_provenance();
            self.addresses[self.len] = address;
            self.kinds[self.len] = kind;
            self.base = self.base.min(address);
            self.max = self.max.max(address);
            self.aligned &= address.is_multiple_of(IndexedNodes::ALIGNMENT);
            self.len += 1;

            if self.len == IndexedNodes::CHUNK_LEN {
                self.flush();
            }
        }

        fn finish(mut self) -> IndexedNodes {
            if self.len != 0 {
                self.flush();
            }

            IndexedNodes {
                chunks: self.chunks.into_boxed_slice(),
                words: self.words.into_boxed_slice(),
            }
        }

        /// Packs a nonempty chunk at the width determined by the addresses seen so far.
        fn flush(&mut self) {
            let addresses = &self.addresses[..self.len];
            let kinds = &self.kinds[..self.len];
            let offset_bits = ((self.max - self.base) / IndexedNodes::ALIGNMENT).bit_width();
            let relative_bits = u8::try_from(offset_bits)
                .expect("an address offset cannot require more than u8::MAX bits")
                + IndexedNodes::KIND_BITS;
            let word_start = u32::try_from(self.words.len())
                .expect("indexed AST bitstream should fit in u32 words");
            let entry_count =
                u8::try_from(self.len).expect("an index chunk contains at most 64 entries");

            if self.aligned && relative_bits <= 64 {
                self.chunks.push(IndexChunk {
                    base: self.base,
                    word_start,
                    entry_bits: relative_bits,
                    entry_count,
                    layout: IndexChunkLayout::Relative,
                });
                let chunk_words = (self.len * usize::from(relative_bits)).div_ceil(64);
                self.words.resize(self.words.len() + chunk_words, 0);
                for (entry, (&address, &kind)) in addresses.iter().zip(kinds).enumerate() {
                    let offset = (address - self.base) / IndexedNodes::ALIGNMENT;
                    let offset = u64::try_from(offset)
                        .expect("relative address offset was checked to fit in 64 bits");
                    IndexedNodes::write_bits(
                        &mut self.words,
                        word_start as usize * 64 + entry * usize::from(relative_bits),
                        (offset << IndexedNodes::KIND_BITS) | u64::from(kind as u8),
                        relative_bits,
                    );
                }
            } else {
                // Wide chunks store one address word per entry followed by packed node kinds.
                self.chunks.push(IndexChunk {
                    base: 0,
                    word_start,
                    entry_bits: IndexedNodes::KIND_BITS,
                    entry_count,
                    layout: IndexChunkLayout::Wide,
                });
                self.words.extend(addresses.iter().map(|&address| {
                    u64::try_from(address)
                        .expect("AST node addresses should fit in a bitstream word")
                }));
                let kind_words = (self.len * usize::from(IndexedNodes::KIND_BITS)).div_ceil(64);
                self.words.resize(self.words.len() + kind_words, 0);
                for (entry, &kind) in kinds.iter().enumerate() {
                    IndexedNodes::write_bits(
                        &mut self.words,
                        (word_start as usize + self.len) * 64
                            + entry * usize::from(IndexedNodes::KIND_BITS),
                        u64::from(kind as u8),
                        IndexedNodes::KIND_BITS,
                    );
                }
            }

            self.len = 0;
            self.base = usize::MAX;
            self.max = 0;
            self.aligned = true;
        }
    }

    impl IndexedNodes {
        const ALIGNMENT: usize = std::mem::align_of::<AtomicNodeIndex>();
        const CHUNK_LEN: usize = 64;
        const KIND_BITS: u8 = 5;
        const KIND_MASK: u64 = (1 << Self::KIND_BITS) - 1;
        const REPORTED_ENTRY_BITS: usize = 32;

        fn write_bits(words: &mut [u64], bit: usize, value: u64, bits: u8) {
            debug_assert!((1..=64).contains(&bits));
            let word = bit / 64;
            let shift = bit % 64;
            let end = bit + usize::from(bits);
            words[word] |= value << shift;
            if end > (word + 1) * 64 {
                words[word + 1] |= value >> (64 - shift);
            }
        }

        fn read_bits(words: &[u64], bit: usize, bits: u8) -> u64 {
            debug_assert!((1..=64).contains(&bits));
            let word = bit / 64;
            let shift = bit % 64;
            let low = words[word] >> shift;
            let value = if shift + usize::from(bits) <= 64 {
                low
            } else {
                low | (words[word + 1] << (64 - shift))
            };
            if bits == 64 {
                value
            } else {
                value & ((1 << bits) - 1)
            }
        }

        fn len(&self) -> usize {
            self.chunks.split_last().map_or(0, |(last, full)| {
                full.len() * Self::CHUNK_LEN + usize::from(last.entry_count)
            })
        }

        fn get(&self, index: usize) -> (usize, RootNodeKind) {
            let chunk_index = index / Self::CHUNK_LEN;
            let entry_index = index % Self::CHUNK_LEN;
            let chunk = &self.chunks[chunk_index];

            // A partial chunk's trailing bits are padding, not indexed nodes.
            assert!(
                entry_index < usize::from(chunk.entry_count),
                "index out of bounds: the len is {} but the index is {index}",
                chunk_index * Self::CHUNK_LEN + usize::from(chunk.entry_count),
            );

            let words = &self.words[chunk.word_start as usize..];

            match chunk.layout {
                IndexChunkLayout::Relative => {
                    let entry = Self::read_bits(
                        words,
                        entry_index * usize::from(chunk.entry_bits),
                        chunk.entry_bits,
                    );
                    let offset = (entry >> Self::KIND_BITS) as usize;
                    let kind = RootNodeKind::from_u8((entry & Self::KIND_MASK) as u8)
                        .expect("packed node kind should be valid");
                    (chunk.base + offset * Self::ALIGNMENT, kind)
                }
                IndexChunkLayout::Wide => {
                    let address = usize::try_from(words[entry_index])
                        .expect("stored AST node address should fit in usize");
                    let kind_bit = usize::from(chunk.entry_count) * 64
                        + entry_index * usize::from(Self::KIND_BITS);
                    let kind =
                        RootNodeKind::from_u8(
                            Self::read_bits(words, kind_bit, Self::KIND_BITS) as u8
                        )
                        .expect("packed node kind should be valid");
                    (address, kind)
                }
            }
        }
    }

    const _: () = assert!(RootNodeKind::ALL.len() <= 1 << IndexedNodes::KIND_BITS);

    /// Ensure the following sub-AST is indexed, using the parent node's index
    /// as a basis for unambiguous AST node indices.
    pub fn ensure_indexed(
        parsed: &Parsed<ModExpression>,
        parent_node_index: NodeIndex,
    ) -> Result<(), NodeIndexError> {
        let parent_index = parent_node_index.as_u32().ok_or(NodeIndexError::NoParent)?;
        let (index, max_index) = sub_indices(parent_index)?;
        let mut visitor = Visitor {
            overflowed: false,
            nodes: None,
            index,
            max_index,
        };

        AnyNodeRef::from(parsed.syntax()).visit_source_order(&mut visitor);

        if visitor.overflowed {
            let level = sub_ast_level(parent_index);
            if level == 0 {
                return Err(NodeIndexError::ExhaustedSubIndices);
            } else {
                return Err(NodeIndexError::ExhaustedSubSubIndices);
            }
        }

        Ok(())
    }

    impl IndexedModule {
        /// Create a new [`IndexedModule`] from the given AST.
        pub fn new(parsed: Parsed<ModModule>) -> Arc<Self> {
            let mut visitor = Visitor {
                nodes: Some(IndexedNodesBuilder::new()),
                index: 0,
                max_index: MAX_REAL_INDEX,
                overflowed: false,
            };

            let mut inner = Arc::new(IndexedModule {
                parsed,
                index: IndexedNodes::default(),
            });

            AnyNodeRef::from(inner.parsed.syntax()).visit_source_order(&mut visitor);

            let index = visitor
                .nodes
                .expect("top-level AST visitor should collect indexed nodes")
                .finish();
            Arc::get_mut(&mut inner)
                .expect("newly created indexed module should have a unique Arc")
                .index = index;

            inner
        }

        pub(super) fn node_count(&self) -> usize {
            self.index.len()
        }

        /// Returns the node at the given index.
        pub fn get_by_index<'ast>(&'ast self, index: NodeIndex) -> AnyRootNodeRef<'ast> {
            let index = index
                .as_u32()
                .expect("attempted to access uninitialized `NodeIndex`");

            let index = index as usize;
            let (address, kind) = self.index.get(index);

            // SAFETY: By the `IndexedNodes` safety invariant, this is the exact exposed address and
            // root-node kind recorded from the same node after `parsed` reached its stable address.
            // `self` keeps the AST alive and immutable for the returned reference's lifetime.
            unsafe {
                AnyRootNodeRef::from_raw_parts(
                    kind,
                    std::ptr::NonNull::with_exposed_provenance(
                        std::num::NonZeroUsize::new(address)
                            .expect("recorded AST node address should be non-null"),
                    ),
                )
            }
        }
    }

    /// A visitor that indexes nodes in source order.
    struct Visitor<'ast> {
        index: u32,
        max_index: u32,
        nodes: Option<IndexedNodesBuilder<'ast>>,
        overflowed: bool,
    }

    impl<'ast> Visitor<'ast> {
        fn visit_node<T>(&mut self, node: &'ast T)
        where
            T: HasNodeIndex,
            AnyRootNodeRef<'ast>: From<&'ast T>,
        {
            self.record(node, node.node_index());
        }

        /// Assign the index on the concrete AST node and keep its enclosing root for lookup.
        fn record<T>(&mut self, node: &'ast T, index: &AtomicNodeIndex)
        where
            AnyRootNodeRef<'ast>: From<&'ast T>,
        {
            // Only check on write (the maximum is orders of magnitude less than u32::MAX)
            if self.index > self.max_index {
                self.overflowed = true;
            } else {
                index.set(NodeIndex::from(self.index));
            }

            if let Some(nodes) = &mut self.nodes {
                nodes.push(AnyRootNodeRef::from(node));
            }
            self.index += 1;
        }
    }

    impl<'a> SourceOrderVisitor<'a> for Visitor<'a> {
        #[inline]
        fn visit_stmt(&mut self, stmt: &'a Stmt) {
            stmt.visit_indexed_source_order(self, Self::record);
        }

        #[inline]
        fn visit_annotation(&mut self, expr: &'a Expr) {
            // `walk_annotation` delegates to `visit_expr`, which indexes the expression once.
            walk_annotation(self, expr);
        }

        #[inline]
        fn visit_expr(&mut self, expr: &'a Expr) {
            expr.visit_indexed_source_order(self, Self::record);
        }

        #[inline]
        fn visit_decorator(&mut self, decorator: &'a Decorator) {
            self.visit_node(decorator);
            walk_decorator(self, decorator);
        }

        #[inline]
        fn visit_comprehension(&mut self, comprehension: &'a Comprehension) {
            self.visit_node(comprehension);
            walk_comprehension(self, comprehension);
        }

        #[inline]
        fn visit_except_handler(&mut self, except_handler: &'a ExceptHandler) {
            self.visit_node(except_handler);
            walk_except_handler(self, except_handler);
        }

        #[inline]
        fn visit_arguments(&mut self, arguments: &'a Arguments) {
            self.visit_node(arguments);
            walk_arguments(self, arguments);
        }

        #[inline]
        fn visit_parameters(&mut self, parameters: &'a Parameters) {
            self.visit_node(parameters);
            walk_parameters(self, parameters);
        }

        #[inline]
        fn visit_parameter(&mut self, arg: &'a Parameter) {
            self.visit_node(arg);
            walk_parameter(self, arg);
        }

        fn visit_parameter_with_default(
            &mut self,
            parameter_with_default: &'a ParameterWithDefault,
        ) {
            self.visit_node(parameter_with_default);
            walk_parameter_with_default(self, parameter_with_default);
        }

        #[inline]
        fn visit_keyword(&mut self, keyword: &'a Keyword) {
            self.visit_node(keyword);
            walk_keyword(self, keyword);
        }

        #[inline]
        fn visit_alias(&mut self, alias: &'a Alias) {
            self.visit_node(alias);
            walk_alias(self, alias);
        }

        #[inline]
        fn visit_with_item(&mut self, with_item: &'a WithItem) {
            self.visit_node(with_item);
            walk_with_item(self, with_item);
        }

        #[inline]
        fn visit_type_params(&mut self, type_params: &'a TypeParams) {
            self.visit_node(type_params);
            walk_type_params(self, type_params);
        }

        #[inline]
        fn visit_type_param(&mut self, type_param: &'a TypeParam) {
            self.visit_node(type_param);
            walk_type_param(self, type_param);
        }

        #[inline]
        fn visit_match_case(&mut self, match_case: &'a MatchCase) {
            self.visit_node(match_case);
            walk_match_case(self, match_case);
        }

        #[inline]
        fn visit_pattern(&mut self, pattern: &'a Pattern) {
            self.visit_node(pattern);
            walk_pattern(self, pattern);
        }

        #[inline]
        fn visit_pattern_arguments(&mut self, pattern_arguments: &'a PatternArguments) {
            self.visit_node(pattern_arguments);
            walk_pattern_arguments(self, pattern_arguments);
        }

        #[inline]
        fn visit_pattern_keyword(&mut self, pattern_keyword: &'a PatternKeyword) {
            self.visit_node(pattern_keyword);
            walk_pattern_keyword(self, pattern_keyword);
        }

        #[inline]
        fn visit_elif_else_clause(&mut self, elif_else_clause: &'a ElifElseClause) {
            self.visit_node(elif_else_clause);
            walk_elif_else_clause(self, elif_else_clause);
        }

        #[inline]
        fn visit_f_string(&mut self, f_string: &'a FString) {
            self.visit_node(f_string);
            walk_f_string(self, f_string);
        }

        #[inline]
        fn visit_interpolated_string_element(
            &mut self,
            interpolated_string_element: &'a InterpolatedStringElement,
        ) {
            self.visit_node(interpolated_string_element);
            walk_interpolated_string_element(self, interpolated_string_element);
        }

        #[inline]
        fn visit_t_string(&mut self, t_string: &'a TString) {
            self.visit_node(t_string);
            walk_t_string(self, t_string);
        }

        #[inline]
        fn visit_string_literal(&mut self, string_literal: &'a StringLiteral) {
            self.visit_node(string_literal);
            walk_string_literal(self, string_literal);
        }

        #[inline]
        fn visit_bytes_literal(&mut self, bytes_literal: &'a BytesLiteral) {
            self.visit_node(bytes_literal);
            walk_bytes_literal(self, bytes_literal);
        }

        #[inline]
        fn visit_identifier(&mut self, identifier: &'a Identifier) {
            self.visit_node(identifier);
            walk_identifier(self, identifier);
        }
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        #[should_panic(expected = "index out of bounds: the len is 1 but the index is 1")]
        fn indexed_nodes_relative_tail_bounds() {
            let index = IndexedNodes {
                chunks: vec![IndexChunk {
                    base: 0x1000,
                    word_start: 0,
                    entry_bits: IndexedNodes::KIND_BITS,
                    entry_count: 1,
                    layout: IndexChunkLayout::Relative,
                }]
                .into_boxed_slice(),
                words: vec![u64::from(RootNodeKind::Stmt as u8)].into_boxed_slice(),
            };

            assert_eq!(index.get(0), (0x1000, RootNodeKind::Stmt));
            index.get(1);
        }

        #[test]
        #[should_panic(expected = "index out of bounds: the len is 1 but the index is 1")]
        fn indexed_nodes_wide_tail_bounds() {
            let index = IndexedNodes {
                chunks: vec![IndexChunk {
                    base: 0,
                    word_start: 0,
                    entry_bits: IndexedNodes::KIND_BITS,
                    entry_count: 1,
                    layout: IndexChunkLayout::Wide,
                }]
                .into_boxed_slice(),
                words: vec![0x1000, u64::from(RootNodeKind::Stmt as u8)].into_boxed_slice(),
            };

            assert_eq!(index.get(0), (0x1000, RootNodeKind::Stmt));
            index.get(1);
        }

        #[test]
        #[should_panic(expected = "index out of bounds: the len is 65 but the index is 65")]
        fn indexed_nodes_chunk_boundary() {
            let parsed = ruff_python_parser::parse_module(&"pass\n".repeat(65)).unwrap();
            let indexed = IndexedModule::new(parsed);

            assert_eq!(indexed.index.len(), 65);
            assert_eq!(indexed.index.get(63).1, RootNodeKind::Stmt);
            assert_eq!(indexed.index.get(64).1, RootNodeKind::Stmt);
            indexed.index.get(65);
        }

        #[test]
        fn indexed_nodes_wide_then_relative() {
            let source = "name\n".repeat(32) + "pass\n";
            let indexed = IndexedModule::new(ruff_python_parser::parse_module(&source).unwrap());
            let mut builder = IndexedNodesBuilder::new();
            // Force the wide fallback without relying on allocator placement.
            builder.aligned = false;
            for i in 0..65 {
                builder.push(indexed.get_by_index(NodeIndex::from(i)));
            }
            let index = builder.finish();

            assert!(matches!(index.chunks[0].layout, IndexChunkLayout::Wide));
            let tail = &index.chunks[1];
            assert!(matches!(tail.layout, IndexChunkLayout::Relative));
            assert_eq!(tail.entry_bits, IndexedNodes::KIND_BITS);
            for i in 0..65 {
                assert_eq!(index.get(i), indexed.index.get(i));
            }
        }

        #[test]
        fn indexed_nodes_round_trip() {
            let parsed = ruff_python_parser::parse_module(
                r#"
import os as imported_os

@decorator
class C[T](Base, metaclass=Meta):
    def method(self, value: int = 1, *args, keyword=2, **kwargs):
        try:
            with context() as items:
                return [item for item in items if item]
        except Error as error:
            match error:
                case Error(code=code):
                    if code:
                        return f"{code!r}"
                    elif code is None:
                        return t"{code}"
                    else:
                        return "string"
                case _:
                    return b"bytes"
"#,
            )
            .expect("test source should parse");
            let indexed = IndexedModule::new(parsed);
            let mut visitor = Visitor {
                nodes: Some(IndexedNodesBuilder::new()),
                index: 0,
                max_index: MAX_REAL_INDEX,
                overflowed: false,
            };
            AnyNodeRef::from(indexed.parsed.syntax()).visit_source_order(&mut visitor);
            let nodes = visitor
                .nodes
                .expect("test visitor should collect indexed nodes")
                .all_nodes;

            assert_eq!(indexed.index.len(), nodes.len());
            let mut seen_kinds = [false; 1 << IndexedNodes::KIND_BITS];

            for (raw_index, expected_node) in nodes.into_iter().enumerate() {
                let (kind, pointer) = expected_node.into_raw_parts();
                let address = pointer.as_ptr().expose_provenance();
                let index = NodeIndex::from(
                    u32::try_from(raw_index).expect("node index should fit in u32"),
                );
                seen_kinds[usize::from(kind as u8)] = true;
                assert_eq!(indexed.index.get(raw_index), (address, kind));

                let node = indexed.get_by_index(index);
                let (actual_kind, actual_pointer) = node.into_raw_parts();
                assert_eq!(actual_kind, kind);
                assert_eq!(actual_pointer.as_ptr().expose_provenance(), address);
                assert_eq!(node.node_index().load(), index);
            }
            for kind in RootNodeKind::ALL {
                let is_indexed = !matches!(
                    kind,
                    RootNodeKind::Mod | RootNodeKind::InterpolatedStringFormatSpec
                );
                assert_eq!(seen_kinds[usize::from(*kind as u8)], is_indexed);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::Db;
    use crate::PythonFile;
    use crate::files::{system_path_to_file, vendored_path_to_file};
    use crate::parsed::{parsed_module, parsed_string_annotation};
    use crate::source::source_text;
    use crate::system::{
        DbWithTestSystem, DbWithWritableSystem as _, SystemPath, SystemVirtualPath,
    };
    use crate::tests::TestDb;
    use crate::vendored::{VendoredFileSystemBuilder, VendoredPath};
    use ruff_python_ast::{HasNodeIndex, NodeIndex, PythonVersion, sub_indices};
    use ruff_text_size::Ranged;
    use salsa::EventKind;
    use zip::CompressionMethod;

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
    fn indexed_nodes_after_reparse() -> crate::system::Result<()> {
        let mut db = TestDb::new();
        let source = "pass\n".repeat(63) + "x: 'list[int]'\n";
        db.write_file("test.py", &source)?;
        let file = system_path_to_file(&db, "test.py").unwrap();
        let file = PythonFile::new(&db, file, PythonVersion::latest_ty());
        let module = parsed_module(&db, file);
        let original = module.load(&db);
        module.clear();
        let reparsed = module.load(&db);

        assert_eq!(original.node_count(), reparsed.node_count());
        for i in 0..u32::try_from(original.node_count()).unwrap() {
            let index = NodeIndex::from(i);
            let old = original.get_by_index(index);
            let new = reparsed.get_by_index(index);
            assert_eq!(old.node_index().load(), index);
            assert_eq!(new.node_index().load(), index);
            assert_eq!(old.range(), new.range());
            let (old_kind, old_pointer) = old.into_raw_parts();
            let (new_kind, new_pointer) = new.into_raw_parts();
            assert_eq!(old_kind, new_kind);
            assert_ne!(old_pointer, new_pointer);
        }

        let last = u32::try_from(reparsed.node_count() - 1).unwrap();
        let string = reparsed
            .get_by_index(NodeIndex::from(last))
            .try_into()
            .expect("last node should be the quoted annotation");
        let annotation = parsed_string_annotation(&source, string).unwrap();
        let body = &annotation.syntax().body;
        assert_eq!(
            body.node_index().load(),
            NodeIndex::from(sub_indices(last).unwrap().0)
        );
        assert_eq!(&source[body.range()], "list[int]");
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
