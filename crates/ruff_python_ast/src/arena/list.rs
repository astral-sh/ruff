use std::marker::PhantomData;
use std::ops::Bound;
use std::ops::Range;
use std::slice;

use super::{
    Any, Ast, AstNode, AstNodeId, BuildId, Builder, NodeList, NodeType, SyntaxNode, offset,
    split_words,
};
use crate::{CmpOp, Expr, FString, Identifier, MappingPatternItem, Pattern, StringLiteral};

#[derive(Clone, Copy, Debug)]
#[repr(C)]
pub(super) struct Interval {
    start: u32,
    len: u32,
}

impl Interval {
    /// A one-word list stores its element in place of the offset into `extra`.
    /// Text and byte intervals always store offsets, even at length one.
    #[inline]
    pub(super) fn singleton(word: u32) -> Self {
        Self {
            start: word,
            len: 1,
        }
    }

    #[inline]
    pub(super) fn new(start: usize, len: usize) -> Self {
        Self {
            start: offset(start),
            len: offset(len),
        }
    }

    pub(super) fn encode(self) -> u64 {
        u64::from(self.start) | (u64::from(self.len) << 32)
    }

    pub(super) fn decode(word: u64) -> Self {
        let [start, len] = split_words(word);
        Self { start, len }
    }

    pub(super) fn indices(self) -> Range<usize> {
        let start = self.start as usize;
        start..start + self.len as usize
    }

    #[inline]
    pub(super) fn list_words(self, extra: &[u32]) -> ListWords<'_> {
        if self.len == 1 {
            ListWords::Inline(self.start)
        } else {
            ListWords::Slice(
                extra
                    .get(self.indices())
                    .unwrap_or_else(|| super::invalid_child()),
            )
        }
    }
}

const _: () = assert!(size_of::<Interval>() == 8);

/// A list cursor owns its inline word or borrows a slice of the arena.
#[derive(Clone, Copy)]
pub(super) enum ListWords<'a> {
    Inline(u32),
    Slice(&'a [u32]),
}

const _: () = assert!(size_of::<ListWords<'_>>() == size_of::<&[u32]>());

impl Default for ListWords<'_> {
    fn default() -> Self {
        Self::Slice(&[])
    }
}

impl ListWords<'_> {
    #[inline]
    pub(super) fn as_slice(&self) -> &[u32] {
        match self {
            Self::Inline(word) => slice::from_ref(word),
            Self::Slice(words) => words,
        }
    }

    #[inline]
    pub(super) fn pop_front(&mut self) -> Option<u32> {
        match self {
            Self::Inline(word) => {
                let value = *word;
                *self = Self::default();
                Some(value)
            }
            Self::Slice(words) => words.split_off_first().copied(),
        }
    }

    #[inline]
    fn pop_back(&mut self) -> Option<u32> {
        match self {
            Self::Inline(_) => self.pop_front(),
            Self::Slice(words) => words.split_off_last().copied(),
        }
    }
}

/// Items stored in an AST list. The field schema determines how each word is read.
pub trait Element: Sized {
    const IS_NODE: bool = true;
    const ALLOWS_ABSENT: bool = false;
    type Item<'a>: Copy;

    fn read(word: ListWord<'_, Self>) -> Self::Item<'_>;
}

/// A word and the arena of the list it came from. For node elements the word
/// is an in-bounds slot in this arena. A missing dictionary key uses slot zero.
/// Keeping them together prevents element decoders from pairing a validated
/// slot with a different AST.
pub struct ListWord<'a, E> {
    ast: &'a Ast,
    // Safety invariant: for node elements, `value` indexes a row in `ast`.
    // Zero is permitted only when `E::ALLOWS_ABSENT`.
    value: u32,
    element: PhantomData<fn() -> E>,
}

impl<'a, E: Element> ListWord<'a, E> {
    #[inline]
    fn node(self) -> SyntaxNode<'a> {
        const { assert!(E::IS_NODE) };
        if E::ALLOWS_ABSENT && self.value == 0 {
            super::invalid_child();
        }
        // SAFETY: The word was checked in this arena, either individually by
        // Builder::list_item or as part of a validated List. The check above
        // excludes absent keys. The shared borrow keeps the slot valid.
        #[expect(unsafe_code)]
        unsafe {
            SyntaxNode::from_slot_unchecked(self.ast, self.value)
        }
    }
}

/// A list descriptor that can be stored in a node under construction.
pub struct ListId<E> {
    range: Interval,
    marker: PhantomData<fn() -> E>,
}

impl<E> Copy for ListId<E> {}
impl<E> Clone for ListId<E> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<E> std::fmt::Debug for ListId<E> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.range.fmt(f)
    }
}

impl<E> Default for ListId<E> {
    fn default() -> Self {
        Self::new(Interval { start: 0, len: 0 })
    }
}

impl<E> ListId<E> {
    pub(super) fn new(range: Interval) -> Self {
        Self {
            range,
            marker: PhantomData,
        }
    }

    pub(super) fn word(self) -> u64 {
        self.range.encode()
    }

    pub fn len(self) -> usize {
        self.range.len as usize
    }

    pub fn is_empty(self) -> bool {
        self.range.len == 0
    }
}

impl Builder {
    /// Reads one list element, checking just its slot. Use this when building
    /// new nodes between reads, since each write ends the previous list borrow.
    pub fn list_item<E: Element>(&self, list: ListId<E>, index: usize) -> E::Item<'_> {
        let value = list.range.list_words(&self.ast.extra).as_slice()[index];
        if E::IS_NODE
            && (value as usize >= self.ast.nodes.len() || (!E::ALLOWS_ABSENT && value == 0))
        {
            super::invalid_child();
        }
        E::read(ListWord {
            ast: &self.ast,
            value,
            element: PhantomData,
        })
    }
}

pub trait ListItem {
    type Element: Element;

    #[doc(hidden)]
    fn word(self) -> u32;
}

impl<T: NodeType + 'static> ListItem for AstNodeId<T> {
    type Element = Self;

    fn word(self) -> u32 {
        self.slot.get()
    }
}

impl<T: NodeType + 'static> ListItem for BuildId<T> {
    type Element = AstNodeId<T>;

    fn word(self) -> u32 {
        self.slot
    }
}

impl ListItem for CmpOp {
    type Element = Self;

    fn word(self) -> u32 {
        split_words(super::scalar::Word::encode(self))[0]
    }
}

/// The two kinds of children that can occupy a position in a call's argument list.
#[derive(Clone, Copy, Debug)]
pub enum ArgumentId {
    Positional(BuildId<crate::kind::Expr>),
    Keyword(BuildId<crate::kind::Keyword>),
}

impl From<ListId<AstNodeId<crate::kind::Expr>>> for ListId<ArgumentId> {
    fn from(positional: ListId<AstNodeId<crate::kind::Expr>>) -> Self {
        Self::new(positional.range)
    }
}

impl ListItem for ArgumentId {
    type Element = Self;

    fn word(self) -> u32 {
        match self {
            Self::Positional(expr) => expr.slot,
            Self::Keyword(keyword) => keyword.slot,
        }
    }
}

impl Element for ArgumentId {
    type Item<'a> = super::ArgOrKeyword<'a>;

    #[inline]
    fn read(word: ListWord<'_, Self>) -> Self::Item<'_> {
        let node = word.node();
        if let Some(keyword) = node.cast::<crate::Keyword>() {
            super::ArgOrKeyword::Keyword(keyword)
        } else {
            super::ArgOrKeyword::Arg(node.retype())
        }
    }
}

/// The node handles that can occupy a position in a class pattern's argument list.
pub type PatternArgumentId =
    crate::PatternOrKeyword<BuildId<crate::kind::Pattern>, BuildId<crate::kind::PatternKeyword>>;

impl ListItem for PatternArgumentId {
    type Element = Self;

    fn word(self) -> u32 {
        match self {
            Self::Pattern(pattern) => pattern.slot,
            Self::Keyword(keyword) => keyword.slot,
        }
    }
}

impl Element for PatternArgumentId {
    type Item<'a> = crate::PatternOrKeyword<crate::Pattern<'a>, crate::PatternKeyword<'a>>;

    #[inline]
    fn read(word: ListWord<'_, Self>) -> Self::Item<'_> {
        let node = word.node();
        if let Some(keyword) = node.cast::<crate::PatternKeyword>() {
            crate::PatternOrKeyword::Keyword(keyword)
        } else {
            crate::PatternOrKeyword::Pattern(node.retype())
        }
    }
}

/// The children of one type in a heterogeneous, source-ordered AST list.
pub struct FilteredNodes<'a, T> {
    nodes: NodeList<'a, Any>,
    marker: PhantomData<fn() -> T>,
}

impl<'a, T: NodeType> std::fmt::Debug for FilteredNodes<'a, T>
where
    T::Borrowed<'a>: std::fmt::Debug,
{
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_list().entries(*self).finish()
    }
}

impl<T> Copy for FilteredNodes<'_, T> {}
impl<T> Clone for FilteredNodes<'_, T> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<'a, T: NodeType> FilteredNodes<'a, T> {
    pub(super) fn new<E: Element>(items: List<'a, E>) -> Self {
        // Reinterpreting dictionary slots as nodes would expose absent keys.
        const { assert!(E::IS_NODE && !E::ALLOWS_ABSENT) };
        Self {
            nodes: List {
                ast: items.ast,
                range: items.range,
                element: PhantomData,
            },
            marker: PhantomData,
        }
    }

    #[inline]
    pub fn iter(self) -> FilteredNodeIter<'a, T> {
        FilteredNodeIter {
            nodes: self.nodes.iter(),
            marker: PhantomData,
        }
    }
    pub fn is_empty(self) -> bool {
        self.first().is_none()
    }
    pub fn len(self) -> usize {
        self.iter().count()
    }
    pub fn get(self, index: usize) -> Option<T::Borrowed<'a>> {
        self.iter().nth(index)
    }

    pub fn split_first(self) -> Option<(T::Borrowed<'a>, Self)> {
        let mut iter = self.iter();
        let first = iter.next()?;
        Some((first, Self::new(iter.nodes.as_slice())))
    }

    #[must_use]
    pub fn skip_front(self, n: usize) -> Self {
        let mut iter = self.iter();
        if n > 0 {
            iter.nth(n - 1);
        }
        Self::new(iter.nodes.as_slice())
    }

    pub fn first(self) -> Option<T::Borrowed<'a>> {
        self.iter().next()
    }
    pub fn last(self) -> Option<T::Borrowed<'a>> {
        self.iter().next_back()
    }

    pub fn as_array<const N: usize>(self) -> Option<[T::Borrowed<'a>; N]> {
        if self.nodes.len() < N {
            return None;
        }
        itertools::Itertools::collect_array(self.iter())
    }
}

impl<'a, T: NodeType> IntoIterator for FilteredNodes<'a, T> {
    type Item = T::Borrowed<'a>;
    type IntoIter = FilteredNodeIter<'a, T>;
    #[inline]
    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}

pub struct FilteredNodeIter<'a, T> {
    nodes: Iter<'a, AstNodeId<Any>>,
    marker: PhantomData<fn() -> T>,
}

impl<T> Clone for FilteredNodeIter<'_, T> {
    fn clone(&self) -> Self {
        Self {
            nodes: self.nodes.clone(),
            marker: PhantomData,
        }
    }
}

impl<'a, T: NodeType> Iterator for FilteredNodeIter<'a, T> {
    type Item = T::Borrowed<'a>;
    fn size_hint(&self) -> (usize, Option<usize>) {
        (0, Some(self.nodes.len()))
    }
    fn last(mut self) -> Option<Self::Item> {
        self.next_back()
    }
    fn next(&mut self) -> Option<Self::Item> {
        self.nodes.find_map(AstNode::cast::<T::Borrowed<'a>>)
    }
}

impl<'a, T: NodeType> From<NodeList<'a, T>> for FilteredNodes<'a, T> {
    fn from(nodes: NodeList<'a, T>) -> Self {
        Self::new(nodes)
    }
}

impl<'a, T: NodeType> DoubleEndedIterator for FilteredNodeIter<'a, T> {
    fn next_back(&mut self) -> Option<T::Borrowed<'a>> {
        self.nodes
            .by_ref()
            .rev()
            .find_map(AstNode::cast::<T::Borrowed<'a>>)
    }
}

impl<T: NodeType> std::iter::FusedIterator for FilteredNodeIter<'_, T> {}

impl<'a, T: NodeType> Default for FilteredNodes<'a, T> {
    fn default() -> Self {
        Self::new(NodeList::<'a, T>::default())
    }
}

pub enum FStringPartId {
    Literal(BuildId<crate::kind::StringLiteral>),
    FString(BuildId<crate::kind::FString>),
}

impl ListItem for FStringPartId {
    type Element = crate::FStringPart;

    fn word(self) -> u32 {
        match self {
            Self::Literal(value) => value.slot,
            Self::FString(value) => value.slot,
        }
    }
}

impl<T: NodeType + 'static> Element for AstNodeId<T> {
    type Item<'a> = T::Borrowed<'a>;

    #[inline]
    fn read(word: ListWord<'_, Self>) -> Self::Item<'_> {
        word.node().retype()
    }
}

impl Element for CmpOp {
    const IS_NODE: bool = false;
    type Item<'a> = Self;

    fn read(word: ListWord<'_, Self>) -> Self {
        super::scalar::Word::decode(u64::from(word.value))
    }
}

/// One entry of a dictionary display. The key is absent for `**mapping`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DictItem<'a> {
    pub key: Option<Expr<'a>>,
    pub value: Expr<'a>,
}

impl ruff_text_size::Ranged for DictItem<'_> {
    fn range(&self) -> ruff_text_size::TextRange {
        ruff_text_size::TextRange::new(self.key.unwrap_or(self.value).start(), self.value.end())
    }
}

type DictSlot = Option<AstNodeId<crate::kind::Expr>>;

impl Element for DictSlot {
    const ALLOWS_ABSENT: bool = true;
    type Item<'a> = Option<Expr<'a>>;

    #[inline]
    fn read(word: ListWord<'_, Self>) -> Self::Item<'_> {
        (word.value != 0).then(|| word.node().retype())
    }
}

/// Consecutive key and value slots. A zero key denotes an unpacking.
#[derive(Clone, Copy, PartialEq)]
pub struct DictItems<'a>(pub(super) List<'a, DictSlot>);

impl std::fmt::Debug for DictItems<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_list().entries(*self).finish()
    }
}

impl<'a> DictItems<'a> {
    pub fn len(self) -> usize {
        self.0.len() / 2
    }

    pub fn is_empty(self) -> bool {
        self.0.is_empty()
    }

    pub fn first(self) -> Option<DictItem<'a>> {
        self.iter().next()
    }

    pub fn last(self) -> Option<DictItem<'a>> {
        self.iter().next_back()
    }

    pub fn get(self, index: usize) -> Option<DictItem<'a>> {
        self.iter().nth(index)
    }

    pub fn as_array<const N: usize>(self) -> Option<[DictItem<'a>; N]> {
        if self.len() != N {
            return None;
        }
        itertools::Itertools::collect_array(self.iter())
    }

    #[inline]
    pub fn iter(self) -> DictItemIter<'a> {
        DictItemIter(self.0.iter())
    }

    pub(super) fn copy_to<R: super::Rewriter + ?Sized>(
        self,
        builder: &mut Builder,
        rewriter: &mut R,
    ) -> DictItemsId {
        DictItemsId(builder.collect(self.0, |builder, child| {
            child.map_or(0, |expr| builder.copy_with(expr, rewriter).slot)
        }))
    }
}

impl<'a> IntoIterator for DictItems<'a> {
    type Item = DictItem<'a>;
    type IntoIter = DictItemIter<'a>;

    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}

/// The entries of a dictionary display in source order.
#[derive(Clone)]
pub struct DictItemIter<'a>(Iter<'a, DictSlot>);

impl<'a> Iterator for DictItemIter<'a> {
    type Item = DictItem<'a>;

    #[inline]
    fn next(&mut self) -> Option<Self::Item> {
        let key = self.0.next()?;
        let value = self.0.next()??;
        Some(DictItem { key, value })
    }

    fn nth(&mut self, index: usize) -> Option<Self::Item> {
        let key = self.0.nth(index.saturating_mul(2))?;
        let value = self.0.next()??;
        Some(DictItem { key, value })
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        let len = self.0.len() / 2;
        (len, Some(len))
    }
}

impl DoubleEndedIterator for DictItemIter<'_> {
    fn next_back(&mut self) -> Option<Self::Item> {
        let value = self.0.next_back()??;
        let key = self.0.next_back()?;
        Some(DictItem { key, value })
    }
}

impl ExactSizeIterator for DictItemIter<'_> {}
impl std::iter::FusedIterator for DictItemIter<'_> {}

/// The dictionary entries written by a builder.
#[derive(Debug, Copy, Clone, Default)]
pub struct DictItemsId(ListId<DictSlot>);

impl DictItemsId {
    pub(super) fn word(self) -> u64 {
        self.0.word()
    }
}

impl Builder {
    pub fn dict_items(
        &mut self,
        items: impl IntoIterator<Item = super::build::DictItem>,
    ) -> DictItemsId {
        let start = self.ast.extra.len();
        let pairs = items
            .into_iter()
            .flat_map(|item| [item.key.map_or(0, |key| key.slot), item.value.slot]);
        self.ast.extra.extend(pairs);
        DictItemsId(ListId::new(Interval::new(
            start,
            self.ast.extra.len() - start,
        )))
    }
}

pub type MappingPatternItemId = MappingPatternItem<
    BuildId<crate::kind::Expr>,
    BuildId<crate::kind::Pattern>,
    BuildId<crate::kind::Identifier>,
>;
type MappingPatternItemView<'a> = MappingPatternItem<Expr<'a>, Pattern<'a>, Identifier<'a>>;

/// Source-ordered handles for a mapping pattern. Each key is immediately followed by its
/// pattern. A `**name` contributes its identifier alone, including in recovered syntax.
#[derive(Clone, Copy, PartialEq)]
pub struct MappingPatternItems<'a>(pub(super) NodeList<'a, crate::kind::Any>);

impl MappingPatternItems<'_> {
    /// Each entry has two children and each `**name` has one.
    pub fn child_count(self) -> usize {
        self.0.len()
    }

    pub fn is_empty(self) -> bool {
        self.0.is_empty()
    }

    pub(super) fn copy_to<R: super::Rewriter + ?Sized>(
        self,
        builder: &mut Builder,
        rewriter: &mut R,
    ) -> MappingPatternItemsId {
        MappingPatternItemsId(
            builder.map_list(self.0, |builder, child| builder.copy_with(child, rewriter)),
        )
    }
}

impl std::fmt::Debug for MappingPatternItems<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_list().entries(*self).finish()
    }
}

impl<'a> IntoIterator for MappingPatternItems<'a> {
    type Item = MappingPatternItemView<'a>;
    type IntoIter = MappingPatternIter<'a>;

    #[inline]
    fn into_iter(self) -> Self::IntoIter {
        MappingPatternIter(self.0.into_iter())
    }
}

/// The entries and `**name` captures of a mapping pattern in source order.
pub struct MappingPatternIter<'a>(Iter<'a, AstNodeId<crate::kind::Any>>);

impl<'a> Iterator for MappingPatternIter<'a> {
    type Item = MappingPatternItemView<'a>;

    fn next(&mut self) -> Option<Self::Item> {
        let first = self.0.next()?;
        Some(if let Some(rest) = first.cast::<Identifier>() {
            MappingPatternItem::Rest(rest)
        } else {
            MappingPatternItem::KeyPatternPair {
                key: first.retype(),
                pattern: self.0.next()?.retype(),
            }
        })
    }
}

impl DoubleEndedIterator for MappingPatternIter<'_> {
    fn next_back(&mut self) -> Option<Self::Item> {
        let last = self.0.next_back()?;
        Some(if let Some(rest) = last.cast::<Identifier>() {
            MappingPatternItem::Rest(rest)
        } else {
            MappingPatternItem::KeyPatternPair {
                key: self.0.next_back()?.retype(),
                pattern: last.retype(),
            }
        })
    }
}

/// A list of mapping entries and captures written by the same builder.
#[derive(Clone, Copy, Debug, Default)]
pub struct MappingPatternItemsId(ListId<AstNodeId<crate::kind::Any>>);

impl MappingPatternItemsId {
    pub(super) fn word(self) -> u64 {
        self.0.word()
    }
}

impl Builder {
    pub fn mapping_pattern_items(
        &mut self,
        items: impl IntoIterator<Item = MappingPatternItemId>,
    ) -> MappingPatternItemsId {
        let children = items.into_iter().flat_map(|item| {
            let (first, second) = match item {
                MappingPatternItem::KeyPatternPair { key, pattern } => {
                    (key.cast::<Any>(), Some(pattern.cast()))
                }
                MappingPatternItem::Rest(identifier) => (identifier.cast(), None),
            };
            std::iter::once(first).chain(second)
        });
        MappingPatternItemsId(self.list(children))
    }
}

#[derive(Debug, Copy, Clone, PartialEq)]
pub enum FStringPartView<'a> {
    Literal(StringLiteral<'a>),
    FString(FString<'a>),
}

impl Element for crate::FStringPart {
    type Item<'a> = FStringPartView<'a>;

    fn read(word: ListWord<'_, Self>) -> Self::Item<'_> {
        let node = word.node();
        if let Some(fstring) = node.cast::<FString>() {
            FStringPartView::FString(fstring)
        } else {
            FStringPartView::Literal(node.retype())
        }
    }
}

/// A borrowed list whose eight-byte descriptor stores an offset or inline word and a length.
pub struct List<'a, E> {
    ast: &'a Ast,
    // Safety invariant: for node elements, every word satisfies the ListWord
    // invariant for `E`. Out-of-line intervals are within `ast.extra`.
    range: Interval,
    element: PhantomData<fn() -> E>,
}

impl<E> Copy for List<'_, E> {}
impl<E> Clone for List<'_, E> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<E: Element> Default for List<'_, E> {
    fn default() -> Self {
        static EMPTY: Ast = Ast::empty();
        Self::new(&EMPTY, 0)
    }
}
impl<'a, E: Element> std::fmt::Debug for List<'a, E>
where
    E::Item<'a>: std::fmt::Debug,
{
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_list().entries(*self).finish()
    }
}

impl<'a, E: Element> List<'a, E> {
    pub(super) fn ast(self) -> &'a Ast {
        self.ast
    }

    pub(super) fn new(ast: &'a Ast, word: u64) -> Self {
        if E::IS_NODE {
            ast.validate_list(word);
        }
        // SAFETY: validate_list checked the descriptor and all node slots against
        // this AST. Scalar lists use checked indexing in words().
        #[expect(unsafe_code)]
        unsafe {
            Self::from_validated(ast, word)
        }
    }

    /// # Safety
    ///
    /// If `E::IS_NODE`, the caller must ensure every out-of-line interval is in
    /// bounds for `ast.extra` and each word is an in-bounds slot in `ast.nodes`. Zero
    /// requires `E::ALLOWS_ABSENT` and denotes an absent dictionary key.
    #[expect(unsafe_code)]
    pub(super) unsafe fn from_validated(ast: &'a Ast, word: u64) -> Self {
        Self {
            ast,
            range: Interval::decode(word),
            element: PhantomData,
        }
    }

    pub fn len(self) -> usize {
        self.range.len as usize
    }

    pub fn id(self) -> ListId<E> {
        ListId::new(self.range)
    }

    pub fn is_empty(self) -> bool {
        self.range.len == 0
    }

    #[must_use]
    pub fn slice(self, range: impl std::ops::RangeBounds<usize>) -> Self {
        self.get_range(range).expect("list slice out of bounds")
    }

    pub fn get_range(self, range: impl std::ops::RangeBounds<usize>) -> Option<Self> {
        let start = match range.start_bound() {
            Bound::Included(&index) => index,
            Bound::Excluded(&index) => index.checked_add(1)?,
            Bound::Unbounded => 0,
        };
        let end = match range.end_bound() {
            Bound::Included(&index) => index.checked_add(1)?,
            Bound::Excluded(&index) => index,
            Bound::Unbounded => self.len(),
        };
        if start > end || end > self.len() {
            return None;
        }
        let range = match end - start {
            0 => Interval::new(0, 0),
            1 => Interval::singleton(self.words().as_slice()[start]),
            len => Interval::new(self.range.start as usize + start, len),
        };
        Some(Self { range, ..self })
    }

    pub fn get(self, index: usize) -> Option<E::Item<'a>> {
        (index < self.len()).then(|| self.at(index))
    }

    #[inline]
    pub fn at(self, index: usize) -> E::Item<'a> {
        assert!(index < self.len(), "list index out of bounds");
        E::read(ListWord {
            ast: self.ast,
            value: self.words().as_slice()[index],
            element: PhantomData,
        })
    }

    pub fn as_array<const N: usize>(self) -> Option<[E::Item<'a>; N]> {
        (self.len() == N).then(|| std::array::from_fn(|i| self.at(i)))
    }

    pub fn split_at(self, index: usize) -> (Self, Self) {
        (self.slice(..index), self.slice(index..))
    }

    #[inline]
    pub(super) fn words(self) -> ListWords<'a> {
        if !E::IS_NODE {
            return self.range.list_words(&self.ast.extra);
        }
        if self.len() == 1 {
            return ListWords::Inline(self.range.start);
        }
        // SAFETY: The out-of-line interval belongs to this AST by from_validated's
        // contract. Slicing and iterator cursors only select valid subranges.
        #[expect(unsafe_code)]
        ListWords::Slice(unsafe { self.ast.extra.get_unchecked(self.range.indices()) })
    }

    pub fn split_first(self) -> Option<(E::Item<'a>, Self)> {
        Some((self.first()?, self.slice(1..self.len())))
    }

    pub fn split_first_chunk<const N: usize>(self) -> Option<([E::Item<'a>; N], Self)> {
        let rest = self.get_range(N..)?;
        Some((std::array::from_fn(|i| self.at(i)), rest))
    }

    pub fn split_last_chunk<const N: usize>(self) -> Option<(Self, [E::Item<'a>; N])> {
        let start = self.len().checked_sub(N)?;
        Some((
            self.slice(..start),
            std::array::from_fn(|i| self.at(start + i)),
        ))
    }

    pub fn split_last(self) -> Option<(E::Item<'a>, Self)> {
        Some((self.last()?, self.slice(0..self.len() - 1)))
    }

    pub fn first(self) -> Option<E::Item<'a>> {
        self.get(0)
    }

    pub fn last(self) -> Option<E::Item<'a>> {
        self.get(self.len().checked_sub(1)?)
    }

    pub fn partition_point(self, mut predicate: impl FnMut(E::Item<'a>) -> bool) -> usize {
        let mut start = 0;
        let mut end = self.len();
        while start < end {
            let middle = start + (end - start) / 2;
            if predicate(self.at(middle)) {
                start = middle + 1;
            } else {
                end = middle;
            }
        }
        start
    }

    // This is only for lists whose stored words are node IDs.
    pub(super) fn position_of_node(self, node: super::SyntaxNode<'a>) -> Option<usize> {
        if !std::ptr::eq(self.ast, node.ast()) {
            return None;
        }
        let slot = node.node_id().slot.get();
        self.words()
            .as_slice()
            .iter()
            .position(|&word| word == slot)
    }

    #[inline]
    pub fn iter(self) -> Iter<'a, E> {
        self.into_iter()
    }
}

pub struct Iter<'a, E> {
    ast: &'a Ast,
    // Safety invariant: the remaining words belong to the validated list in `ast`.
    words: ListWords<'a>,
    marker: PhantomData<E>,
}

impl<E> Clone for Iter<'_, E> {
    fn clone(&self) -> Self {
        Self { ..*self }
    }
}

impl<'a, E: Element> Iter<'a, E> {
    pub fn next_if(&mut self, predicate: impl FnOnce(E::Item<'a>) -> bool) -> Option<E::Item<'a>> {
        let mut probe = self.clone();
        let item = probe.next()?;
        if predicate(item) {
            *self = probe;
            Some(item)
        } else {
            None
        }
    }

    pub fn as_slice(&self) -> List<'a, E> {
        let range = match self.words.as_slice() {
            [] => Interval::new(0, 0),
            &[word] => Interval::singleton(word),
            words => {
                let range = self
                    .ast
                    .extra
                    .subslice_range(words)
                    .unwrap_or_else(|| super::invalid_child());
                Interval::new(range.start, words.len())
            }
        };
        List {
            ast: self.ast,
            range,
            element: PhantomData,
        }
    }
}

impl<'a, E: Element> IntoIterator for List<'a, E> {
    type Item = E::Item<'a>;
    type IntoIter = Iter<'a, E>;

    #[inline]
    fn into_iter(self) -> Self::IntoIter {
        let words = self.words();
        Iter {
            ast: self.ast,
            words,
            marker: PhantomData,
        }
    }
}

impl<'a, E: Element> Iterator for Iter<'a, E> {
    type Item = E::Item<'a>;

    #[inline]
    fn next(&mut self) -> Option<Self::Item> {
        Some(E::read(ListWord {
            ast: self.ast,
            value: self.words.pop_front()?,
            element: PhantomData,
        }))
    }

    fn nth(&mut self, n: usize) -> Option<Self::Item> {
        // Skip encoded words before decoding the selected item.
        if n != 0 {
            self.words = match self.words {
                ListWords::Inline(_) => ListWords::default(),
                ListWords::Slice(words) => ListWords::Slice(&words[n.min(words.len())..]),
            };
        }
        self.next()
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        let count = self.words.as_slice().len();
        (count, Some(count))
    }
}

impl<E: Element> DoubleEndedIterator for Iter<'_, E> {
    #[inline]
    fn next_back(&mut self) -> Option<Self::Item> {
        Some(E::read(ListWord {
            ast: self.ast,
            value: self.words.pop_back()?,
            element: PhantomData,
        }))
    }
}

impl<E: Element> ExactSizeIterator for Iter<'_, E> {}
impl<E: Element> std::iter::FusedIterator for Iter<'_, E> {}

impl<'a, T: NodeType + 'static> NodeList<'a, T> {
    /// Finds the first occurrence of this node by its stored arena ID.
    pub fn position_of(self, node: impl AstNode<'a>) -> Option<usize> {
        self.position_of_node(node.syntax_node())
    }

    pub(super) fn starts_with_node(self, node: super::SyntaxNode<'a>) -> bool {
        self.first().is_some_and(|first| first.is_same_node(node))
    }
}

impl<'a> List<'a, AstNodeId<crate::kind::BytesLiteral>> {
    pub fn bytes(self) -> impl DoubleEndedIterator<Item = u8> + 'a {
        self.iter().flat_map(|part| part.value().iter().copied())
    }
}

impl<'a, E: Element> PartialEq for List<'a, E>
where
    E::Item<'a>: PartialEq,
{
    fn eq(&self, other: &Self) -> bool {
        self.len() == other.len() && self.iter().eq(other.iter())
    }
}

#[cfg(test)]
mod tests {
    use ruff_text_size::TextRange;

    use crate::{AstNode, Builder, CmpOp, Emit, ExprContext, build, kind};

    #[test]
    fn singleton_lists_store_the_child_inline() {
        let range = TextRange::default();
        let mut builder = Builder::default();
        let value = builder.add(build::ExprNoneLiteral { range }).into();
        let id = builder.intern_name("x");
        let target: crate::BuildId<kind::Expr> = builder
            .add(build::ExprName {
                range,
                ctx: ExprContext::Store,
                id,
            })
            .into();
        let targets = builder.list([target]);
        assert_eq!(targets.range.start, target.slot);
        assert!(
            builder
                .list_item(targets, 0)
                .is_same_node(builder.get(target))
        );
        let assign = builder.add(build::StmtAssign {
            range,
            targets,
            value,
        });
        let body = builder.map_list([assign], |_, stmt| crate::BuildId::<kind::Stmt>::from(stmt));
        let root = builder.add(build::ModModule { range, body });
        assert!(builder.ast.extra.is_empty());

        let module = builder.get(root);
        let assign = builder.get(assign);
        let target = builder.get(target);
        let value = builder.get(value);
        assert_eq!(assign.targets().slice(..).as_array(), Some([target]));
        assert!(assign.targets().slice(1..).is_empty());
        assert!(assign.targets().slice(..0).is_empty());
        let mut iter = assign.targets().iter();
        assert_eq!(iter.as_slice().first(), Some(target));
        assert_eq!(iter.next_back(), Some(target));
        assert!(iter.as_slice().is_empty());
        assert!(iter.next().is_none());
        assert!(
            assign
                .children()
                .eq([target.syntax_node(), value.syntax_node()])
        );
        assert!(module.descendants().eq([
            module.syntax_node(),
            assign.syntax_node(),
            target.syntax_node(),
            value.syntax_node(),
        ]));
    }

    #[test]
    fn singleton_comparison_can_store_zero() {
        let mut builder = Builder::default();
        let ops = builder.list([CmpOp::Eq]);
        assert!(builder.ast.extra.is_empty());
        assert_eq!(builder.get_list(ops).as_array(), Some([CmpOp::Eq]));
    }

    #[test]
    fn builder_checks_the_selected_list_item() {
        let range = TextRange::default();
        let mut builder = Builder::default();
        let first = builder.add(build::StmtPass { range });
        let checkpoint = builder.checkpoint();
        let stale = builder.add(build::StmtPass { range });
        builder.rewind(checkpoint);
        let list = builder.list([first, stale]);
        assert!(builder.list_item(list, 0).is_same_node(builder.get(first)));
        assert!(std::panic::catch_unwind(|| builder.list_item(list, 1)).is_err());
    }

    #[test]
    fn node_positions_use_ids_from_the_same_tree() {
        let range = TextRange::default();
        let mut builder = Builder::default();
        let a = build::StmtPass { range }.emit(&mut builder);
        let b = build::StmtPass { range }.emit(&mut builder);
        let ids = builder.list([a, b, a]);
        let list = builder.get_list(ids);
        assert_eq!(list.position_of(builder.get(a)), Some(0));
        assert_eq!(list.position_of(builder.get(b)), Some(1));

        let mut other = Builder::default();
        let a = build::StmtPass { range }.emit(&mut other);
        assert_eq!(list.position_of(other.get(a)), None);
    }

    #[test]
    fn filtered_nodes_track_mixed_argument_positions() {
        let range = TextRange::default();
        let mut builder = Builder::default();
        let a = build::ExprNoneLiteral { range }.emit(&mut builder);
        let b = build::ExprNoneLiteral { range }.emit(&mut builder);
        let a: crate::BuildId<kind::Expr> = a.into();
        let b: crate::BuildId<kind::Expr> = b.into();
        let keyword_a = build::Keyword {
            range,
            arg: None,
            value: a,
        }
        .emit(&mut builder);
        let keyword_b = build::Keyword {
            range,
            arg: None,
            value: b,
        }
        .emit(&mut builder);
        let ids = builder.list([
            super::ArgumentId::Positional(a),
            super::ArgumentId::Keyword(keyword_a),
            super::ArgumentId::Positional(b),
            super::ArgumentId::Keyword(keyword_b),
        ]);
        let list = builder.get_list(ids);
        let args = super::FilteredNodes::<kind::Expr>::new(list);
        let keywords = super::FilteredNodes::<kind::Keyword>::new(list);

        assert_eq!(
            args.skip_front(0).as_array(),
            Some([builder.get(a), builder.get(b)])
        );
        assert_eq!(
            args.split_first()
                .map(|(first, rest)| (first, rest.as_array())),
            Some((builder.get(a), Some([builder.get(b)]))),
        );
        assert_eq!(args.skip_front(1).first(), Some(builder.get(b)));
        assert!(args.skip_front(2).is_empty());
        assert!(args.skip_front(usize::MAX).is_empty());
        assert_eq!(args.as_array::<2>(), Some([builder.get(a), builder.get(b)]));
        assert!(args.as_array::<3>().is_none());
        assert!(args.as_array::<5>().is_none());
        assert_eq!(
            keywords.as_array(),
            Some([builder.get(keyword_a), builder.get(keyword_b)])
        );
        assert_eq!(
            keywords
                .split_first()
                .map(|(first, rest)| (first, rest.as_array())),
            Some((builder.get(keyword_a), Some([builder.get(keyword_b)]))),
        );
        assert!(keywords.skip_front(1).skip_front(1).is_empty());
        let empty = super::FilteredNodes::<kind::Keyword>::new(list.slice(..1));
        assert_eq!(empty.as_array::<0>(), Some([]));
    }

    #[test]
    fn iterator_slice_tracks_front_and_back() {
        let range = TextRange::default();
        let mut builder = Builder::default();
        let a = build::StmtPass { range }.emit(&mut builder);
        let b = build::StmtPass { range }.emit(&mut builder);
        let c = build::StmtPass { range }.emit(&mut builder);
        let ids = builder.list([a, b, c]);
        let list = builder.get_list(ids);
        let mut iter = list.iter();
        assert_eq!(iter.len(), 3);
        assert_eq!(iter.as_slice(), list);
        assert_eq!(iter.next(), list.get(0));
        assert_eq!(iter.next_back(), list.get(2));
        assert_eq!(iter.as_slice(), list.slice(1..2));
        assert_eq!(iter.as_slice().range.start, b.slot);
        assert_eq!(iter.as_slice().range.len, 1);
        let clone = iter.clone();
        assert_eq!(clone.as_slice(), list.slice(1..2));
        assert!(iter.next_if(|_| false).is_none());
        assert_eq!(iter.as_slice(), list.slice(1..2));
        assert_eq!(iter.next_if(|_| true), list.get(1));
        assert!(iter.as_slice().is_empty());
        assert!(iter.next().is_none());
        assert!(iter.next_back().is_none());
        let mut exhausted = list.iter();
        assert!(exhausted.nth(usize::MAX).is_none());
        assert_eq!(exhausted.as_slice(), list.slice(3..3));
        assert_eq!(exhausted.as_slice().range.len, 0);
        assert!(list.slice(0..0).iter().as_slice().is_empty());
    }

    #[test]
    fn empty_iterator_without_an_arena_allocation() {
        let list = crate::NodeList::<kind::Stmt>::default();
        let mut iter = list.iter();
        assert!(iter.next_back().is_none());
        assert!(iter.as_slice().iter().next().is_none());
    }
}
