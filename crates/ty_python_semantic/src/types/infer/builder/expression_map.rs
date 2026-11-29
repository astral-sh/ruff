use std::sync::Arc;

use rustc_hash::FxHashMap;
use ty_python_core::ExpressionNodeKey;
use ty_python_core::frozen::{FrozenMap, FrozenValueMap};

use crate::types::Type;

/// Expression types collected while inferring a region.
///
/// Inference usually visits nodes close to their AST order. Keeping those entries sorted
/// lets us append whole child regions and freeze the result without sorting it again.
#[derive(Default, Debug)]
pub(super) struct LocalExpressions<'db> {
    sorted: Vec<(ExpressionNodeKey, Type<'db>)>,
    /// When present, holds all entries and leaves `sorted` empty. Boxing it keeps
    /// the builder small when the vector alone suffices.
    spill: Option<Box<Spill<'db>>>,
    /// Total number of entries shifted by out-of-order insertions.
    moved: usize,
}

#[derive(Debug)]
struct Spill<'db> {
    entries: FxHashMap<ExpressionNodeKey, Type<'db>>,
    first: ExpressionNodeKey,
    last: ExpressionNodeKey,
}

impl<'db> LocalExpressions<'db> {
    /// Record a type and return any previous type for the same node.
    ///
    /// If inserting into the sorted vector would exceed the cumulative shift budget,
    /// switch to a hash map to avoid quadratic work on widely reordered nodes.
    #[inline]
    pub(super) fn insert(&mut self, key: ExpressionNodeKey, value: Type<'db>) -> Option<Type<'db>> {
        // In a list like `[1, -2]`, we record `2` before `-2`. Checking the last
        // two keys lets us insert `-2` between `1` and `2` without a binary search.
        const TAIL_SEARCH: usize = 2;
        const SHIFTS_PER_ENTRY: usize = 32;

        if let Some(map) = &mut self.spill {
            map.first = map.first.min(key);
            map.last = map.last.max(key);
            return map.entries.insert(key, value);
        }
        if self.sorted.last().is_none_or(|&(last, _)| last < key) {
            self.sorted.push((key, value));
            return None;
        }

        let mut pos = self.sorted.len();
        let position = loop {
            if pos == 0 {
                break Err(0);
            }
            if self.sorted.len() - pos == TAIL_SEARCH {
                break self.sorted[..pos].binary_search_by_key(&key, |&(k, _)| k);
            }
            match self.sorted[pos - 1].0.cmp(&key) {
                std::cmp::Ordering::Equal => break Ok(pos - 1),
                std::cmp::Ordering::Less => break Err(pos),
                std::cmp::Ordering::Greater => pos -= 1,
            }
        };
        match position {
            Ok(i) => Some(std::mem::replace(&mut self.sorted[i].1, value)),
            Err(i) => {
                self.moved += self.sorted.len() - i;
                if self.moved > SHIFTS_PER_ENTRY * self.sorted.len() {
                    let first = self.sorted[0].0.min(key);
                    let last = self.sorted[self.sorted.len() - 1].0.max(key);
                    let mut entries: FxHashMap<_, _> =
                        std::mem::take(&mut self.sorted).into_iter().collect();
                    entries.insert(key, value);
                    self.spill = Some(Box::new(Spill {
                        entries,
                        first,
                        last,
                    }));
                } else {
                    self.sorted.insert(i, (key, value));
                }
                None
            }
        }
    }

    pub(super) fn get(&self, key: ExpressionNodeKey) -> Option<&Type<'db>> {
        if let Some(map) = &self.spill {
            return map.entries.get(&key);
        }
        self.sorted
            .binary_search_by_key(&key, |&(k, _)| k)
            .ok()
            .map(|i| &self.sorted[i].1)
    }

    fn intersects(&self, first: ExpressionNodeKey, last: ExpressionNodeKey) -> bool {
        if let Some(map) = &self.spill {
            if last < map.first || map.last < first {
                return false;
            }
            return map.entries.keys().any(|key| (first..=last).contains(key));
        }
        if self.sorted.last().is_none_or(|&(key, _)| key < first) {
            return false;
        }
        let index = self.sorted.partition_point(|(key, _)| *key < first);
        self.sorted.get(index).is_some_and(|(key, _)| *key <= last)
    }

    pub(super) fn extend(
        &mut self,
        values: impl IntoIterator<Item = (ExpressionNodeKey, Type<'db>)>,
    ) {
        for (key, value) in values {
            self.insert(key, value);
        }
    }

    /// Merge entries with unique keys in ascending order, appending them directly
    /// when they follow all existing keys in the sorted vector.
    pub(super) fn extend_sorted(&mut self, entries: &[(ExpressionNodeKey, Type<'db>)]) {
        let Some(&(first, _)) = entries.first() else {
            return;
        };
        if self.spill.is_none() && self.sorted.last().is_none_or(|&(last, _)| last < first) {
            self.sorted.extend_from_slice(entries);
        } else {
            self.extend(entries.iter().copied());
        }
    }

    /// Return entries in node order, sorting only if we switched to a hash map.
    pub(super) fn into_sorted(self) -> Vec<(ExpressionNodeKey, Type<'db>)> {
        if let Some(map) = self.spill {
            let mut entries: Vec<_> = map.entries.into_iter().collect();
            entries.sort_unstable_by_key(|(key, _)| *key);
            entries
        } else {
            self.sorted
        }
    }
}

type Entry<'db> = (ExpressionNodeKey, Type<'db>);

/// Keep small frozen slices directly in the result to avoid reference counting tiny regions.
const SHARE_FROM: usize = 8;

/// A query publishes only an immutable view of the expression results it owns or imports.
/// Its Salsa key still distinguishes the file, region and inference context. No mutable result
/// can escape to a sibling, a discarded speculative builder, or a previous cycle iteration.
#[derive(Debug, get_size2::GetSize, salsa::SalsaValue)]
pub(in crate::types::infer) enum FrozenExpressions<'db> {
    Small(FrozenMap<ExpressionNodeKey, Type<'db>>),
    Shared(Arc<Region<'db>>),
}

#[cfg(test)]
impl<'db> FromIterator<Entry<'db>> for FrozenExpressions<'db> {
    fn from_iter<T: IntoIterator<Item = Entry<'db>>>(iter: T) -> Self {
        let mut expressions = ExpressionMap::default();
        expressions.extend(iter);
        expressions.freeze()
    }
}

impl Default for FrozenExpressions<'_> {
    fn default() -> Self {
        Self::Small(FrozenMap::default())
    }
}

/// Each child covers a disjoint, ordered range. A range may have holes (e.g. nested scopes).
#[derive(Debug, get_size2::GetSize, salsa::SalsaValue)]
pub(in crate::types::infer) struct Region<'db> {
    first: ExpressionNodeKey,
    last: ExpressionNodeKey,
    len: usize,
    depth: u8,
    entries: Entries<'db>,
}

#[derive(Debug, get_size2::GetSize, salsa::SalsaValue)]
enum Entries<'db> {
    Direct(FrozenMap<ExpressionNodeKey, Type<'db>>),
    Packed(FrozenValueMap<ExpressionNodeKey, Type<'db>>),
    Children(Box<[Arc<Region<'db>>]>),
}

impl<'db> Region<'db> {
    fn leaf(entries: Vec<Entry<'db>>, packed: bool) -> Arc<Self> {
        Arc::new(Self {
            first: entries[0].0,
            last: entries[entries.len() - 1].0,
            len: entries.len(),
            depth: 0,
            entries: if packed {
                Entries::Packed(FrozenValueMap::from_sorted(entries))
            } else {
                Entries::Direct(FrozenMap::from_sorted(entries))
            },
        })
    }

    fn get(&self, key: &ExpressionNodeKey) -> Option<&Type<'db>> {
        match &self.entries {
            Entries::Direct(entries) => entries.get(key),
            Entries::Packed(entries) => entries.get(key),
            Entries::Children(children) => {
                let index = children.partition_point(|child| child.last < *key);
                let child = children.get(index)?;
                if *key < child.first {
                    return None;
                }
                child.get(key)
            }
        }
    }

    fn visit(&self, f: &mut impl FnMut(Entry<'db>)) {
        match &self.entries {
            Entries::Direct(entries) => entries.iter().copied().for_each(f),
            Entries::Packed(entries) => entries.iter().for_each(f),
            Entries::Children(children) => {
                for child in children {
                    child.visit(f);
                }
            }
        }
    }
}

impl<'db> FrozenExpressions<'db> {
    fn from_sorted(entries: Vec<Entry<'db>>, packed: bool) -> Self {
        if entries.len() < SHARE_FROM {
            Self::Small(FrozenMap::from_sorted(entries))
        } else {
            Self::Shared(Region::leaf(entries, packed))
        }
    }

    pub(in crate::types::infer) fn get(&self, key: &ExpressionNodeKey) -> Option<&Type<'db>> {
        match self {
            Self::Small(entries) => entries.get(key),
            Self::Shared(region) => region.get(key),
        }
    }

    pub(super) fn len(&self) -> usize {
        match self {
            Self::Small(entries) => entries.iter().len(),
            Self::Shared(region) => region.len,
        }
    }

    fn visit(&self, mut f: impl FnMut(Entry<'db>)) {
        match self {
            Self::Small(entries) => entries.iter().copied().for_each(f),
            Self::Shared(region) => region.visit(&mut f),
        }
    }

    #[cfg(test)]
    fn to_sorted(&self) -> Vec<Entry<'db>> {
        let mut entries = Vec::with_capacity(self.len());
        self.visit(|entry| entries.push(entry));
        entries
    }

    /// A cycle may widen even two nodes that originally shared a type in different ways.
    /// Normalize a private copy, leaving every other query's view unchanged.
    pub(in crate::types::infer) fn map_values(
        &mut self,
        packed: bool,
        mut map: impl FnMut(ExpressionNodeKey, Type<'db>) -> Type<'db>,
    ) {
        let mut entries = Vec::with_capacity(self.len());
        self.visit(|(key, value)| entries.push((key, map(key, value))));
        *self = Self::from_sorted(entries, packed);
    }
}

// Salsa compares values across revisions and cycle iterations. The same logical map can have
// different boundaries after a different sequence of speculative merges or normalization.
impl PartialEq for FrozenExpressions<'_> {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::Small(a), Self::Small(b)) => return a == b,
            (Self::Shared(a), Self::Shared(b)) => {
                if Arc::ptr_eq(a, b) {
                    return true;
                }
                match (&a.entries, &b.entries) {
                    (Entries::Direct(a), Entries::Direct(b)) => return a == b,
                    (Entries::Packed(a), Entries::Packed(b)) => return a == b,
                    _ => {}
                }
            }
            _ => {}
        }
        if self.len() != other.len() {
            return false;
        }
        let mut equal = true;
        self.visit(|(key, ty)| equal = equal && other.get(&key) == Some(&ty));
        equal
    }
}

impl Eq for FrozenExpressions<'_> {}

/// Locally written entries and ordered immutable results from nested inference. The ranges
/// of shared regions never contain local keys. This lets both views answer lookups directly.
#[derive(Debug, Default)]
pub(super) struct ExpressionMap<'db> {
    local: LocalExpressions<'db>,
    shared: Vec<Arc<Region<'db>>>,
}

impl<'db> ExpressionMap<'db> {
    fn position(&self, key: ExpressionNodeKey) -> usize {
        if self.shared.last().is_none_or(|last| last.last < key) {
            self.shared.len()
        } else {
            self.shared.partition_point(|child| child.last < key)
        }
    }

    #[inline]
    pub(super) fn insert(&mut self, key: ExpressionNodeKey, ty: Type<'db>) -> Option<Type<'db>> {
        if !self.shared.is_empty() {
            let pos = self.position(key);
            if let Some(child) = self.shared.get(pos)
                && child.first <= key
            {
                if child.get(&key) == Some(&ty) {
                    return Some(ty);
                }
                // A rewrite inside a child, including a write into a gap in its range, must
                // remain private. Only detach the affected leaf; its siblings stay shared.
                let child = self.shared.remove(pos);
                match &child.entries {
                    Entries::Children(children) => {
                        self.shared.splice(pos..pos, children.iter().cloned());
                        return self.insert(key, ty);
                    }
                    _ => child.visit(&mut |(key, value)| {
                        self.local.insert(key, value);
                    }),
                }
            }
        }
        self.local.insert(key, ty)
    }

    pub(super) fn get(&self, key: ExpressionNodeKey) -> Option<&Type<'db>> {
        if !self.shared.is_empty()
            && let Some(child) = self.shared.get(self.position(key))
            && child.first <= key
        {
            return child.get(&key);
        }
        self.local.get(key)
    }

    pub(super) fn extend(&mut self, entries: impl IntoIterator<Item = Entry<'db>>) {
        for (key, ty) in entries {
            self.insert(key, ty);
        }
    }

    pub(super) fn extend_region(&mut self, region: &FrozenExpressions<'db>) {
        match region {
            FrozenExpressions::Small(entries) => {
                if self.shared.is_empty() {
                    self.local.extend_sorted(entries.iter().as_slice());
                } else {
                    self.extend(entries.iter().copied());
                }
            }
            FrozenExpressions::Shared(region) => self.attach(region),
        }
    }

    fn attach(&mut self, region: &Arc<Region<'db>>) {
        let pos = self.position(region.first);
        if let Some(child) = self.shared.get(pos)
            && Arc::ptr_eq(child, region)
        {
            return;
        }
        if self
            .shared
            .get(pos)
            .is_none_or(|next| region.last < next.first)
            && !self.local.intersects(region.first, region.last)
        {
            self.shared.insert(pos, Arc::clone(region));
            return;
        }
        // Descend only when ranges overlap. A shared RHS can be published by several targets;
        // pointer identity above avoids revisiting the same results in subsequent targets.
        match &region.entries {
            Entries::Children(children) => {
                for child in children {
                    self.attach(child);
                }
            }
            _ => region.visit(&mut |(key, ty)| {
                self.insert(key, ty);
            }),
        }
    }

    pub(super) fn freeze(self) -> FrozenExpressions<'db> {
        self.freeze_inner(false)
    }

    pub(super) fn freeze_scope(self) -> FrozenExpressions<'db> {
        self.freeze_inner(true)
    }

    fn freeze_inner(mut self, packed: bool) -> FrozenExpressions<'db> {
        let entries = self.local.into_sorted();
        if self.shared.is_empty() {
            return FrozenExpressions::from_sorted(entries, packed);
        }
        if entries.is_empty() && self.shared.len() == 1 {
            return FrozenExpressions::Shared(self.shared.remove(0));
        }
        let mut children = Vec::with_capacity(self.shared.len() + 1);
        let mut entries = entries.into_iter();
        for child in self.shared {
            let count = entries
                .as_slice()
                .partition_point(|(key, _)| *key < child.first);
            if count != 0 {
                children.push(Region::leaf(entries.by_ref().take(count).collect(), packed));
            }
            children.push(child);
        }
        if !entries.as_slice().is_empty() {
            children.push(Region::leaf(entries.collect(), packed));
        }
        debug_assert!(children.windows(2).all(|w| w[0].last < w[1].first));
        let len = children.iter().map(|child| child.len).sum();
        let depth = 1 + children.iter().map(|child| child.depth).max().unwrap_or(0);
        // Bound recursion and lookup chains even for artificially deep input.
        if depth > 32 {
            let mut entries = Vec::with_capacity(len);
            for child in children {
                child.visit(&mut |entry| entries.push(entry));
            }
            return FrozenExpressions::from_sorted(entries, packed);
        }
        FrozenExpressions::Shared(Arc::new(Region {
            first: children[0].first,
            last: children[children.len() - 1].last,
            len,
            depth,
            entries: Entries::Children(children.into_boxed_slice()),
        }))
    }
}

#[cfg(test)]
mod tests {
    use ruff_db::files::system_path_to_file;
    use ruff_db::parsed::parsed_module;
    use ruff_db::system::DbWithWritableSystem as _;
    use ruff_python_ast as ast;
    use ruff_text_size::TextRange;
    use ty_python_core::frozen::FrozenValueMap;
    use ty_python_core::{
        ExpressionNodeKey, ProgramFile, Truthiness, global_scope, semantic_index,
    };

    use std::collections::BTreeMap;
    use std::sync::Arc;

    use super::{Entries, ExpressionMap, FrozenExpressions};
    use crate::db::tests::setup_db;
    use crate::types::infer::{InferenceRegion, TypeInferenceBuilder};
    use crate::types::{Type, TypeContext};

    fn key(index: u32) -> ExpressionNodeKey {
        let name = ast::Identifier::new("x", TextRange::default());
        name.node_index.set(index.into());
        (&name).into()
    }

    #[test]
    fn replacements_in_the_tail_and_prefix() {
        let mut map = ExpressionMap::default();
        map.extend((1..9).map(|i| (key(i), Type::Never)));
        assert_eq!(map.insert(key(0), Type::Never), None);
        for index in [8, 0] {
            assert_eq!(map.insert(key(index), Type::unknown()), Some(Type::Never));
            assert_eq!(map.get(key(index)), Some(&Type::unknown()));
        }
        assert!(map.local.spill.is_none());
        assert!(
            map.freeze()
                .to_sorted()
                .iter()
                .map(|(k, _)| *k)
                .eq((0..9).map(key))
        );
    }

    #[test]
    fn reversed_keys_switch_to_hashing() {
        let mut map = ExpressionMap::default();
        map.extend((0..128).rev().map(|i| (key(i), Type::Never)));
        assert!(map.local.spill.is_some());
        assert_eq!(map.insert(key(100), Type::unknown()), Some(Type::Never));
        assert_eq!(map.get(key(100)), Some(&Type::unknown()));

        let frozen = map.freeze();
        assert!(
            frozen
                .to_sorted()
                .iter()
                .map(|(k, _)| *k)
                .eq((0..128).map(key))
        );
        assert_eq!(frozen.get(&key(100)), Some(&Type::unknown()));
    }

    #[test]
    fn scope_value_indices_are_independent_of_insertion_order() {
        let entries = (0..128).map(|i| (key(i), Type::int_literal(i64::from(i % 3))));
        let mut sorted = ExpressionMap::default();
        sorted.extend(entries.clone());
        let mut reversed = ExpressionMap::default();
        reversed.extend(entries.rev());
        assert!(reversed.local.spill.is_some());

        assert_eq!(
            FrozenValueMap::from_sorted(sorted.freeze().to_sorted()),
            FrozenValueMap::from_sorted(reversed.freeze().to_sorted())
        );
    }

    #[test]
    fn merging_sorted_regions_replaces_types_and_clears_stale_truthiness() -> anyhow::Result<()> {
        let mut db = setup_db();
        db.write_file("/src/main.py", "")?;
        let file = system_path_to_file(&db, "/src/main.py")?;
        let env = db.program_environment();
        let program_file = ProgramFile::new(&db, file, env.program(&db));
        let region =
            InferenceRegion::Scope(global_scope(&db, program_file), TypeContext::default());
        let module = parsed_module(&db, program_file.python_file(&db)).load(&db);
        let mut builder = TypeInferenceBuilder::new(
            &db,
            &env,
            region,
            file,
            program_file,
            semantic_index(&db, program_file),
            &module,
        );

        fn merge<'db>(
            builder: &mut TypeInferenceBuilder<'db, '_>,
            entries: &[(ExpressionNodeKey, Type<'db>)],
        ) {
            let mut map = ExpressionMap::default();
            map.extend(entries.iter().copied());
            builder.extend_expressions(&map.freeze());
        }
        merge(&mut builder, &[]);
        merge(&mut builder, &[(key(0), Type::Never)]);
        merge(
            &mut builder,
            &[(key(2), Type::Never), (key(3), Type::Never)],
        );
        merge(
            &mut builder,
            &[(key(1), Type::Never), (key(2), Type::unknown())],
        );
        builder
            .comparison_truthiness
            .insert(key(2), Truthiness::AlwaysTrue);
        builder
            .comparison_truthiness
            .insert(key(3), Truthiness::AlwaysFalse);
        merge(&mut builder, &[(key(3), Type::unknown())]);

        let mut shared = ExpressionMap::default();
        shared.extend((10..26).step_by(2).map(|i| (key(i), Type::Never)));
        let shared = shared.freeze();
        builder.extend_expressions(&shared);
        builder
            .comparison_truthiness
            .insert(key(12), Truthiness::AlwaysTrue);
        builder
            .comparison_truthiness
            .insert(key(13), Truthiness::AlwaysFalse);
        builder.extend_expressions(&shared);

        let _ = builder.context.finish();
        assert!(!builder.comparison_truthiness.contains_key(&key(12)));
        assert!(builder.comparison_truthiness.contains_key(&key(13)));
        assert!(builder.comparison_truthiness.contains_key(&key(2)));
        assert!(!builder.comparison_truthiness.contains_key(&key(3)));
        assert_eq!(
            &builder.expressions.freeze().to_sorted()[..4],
            &[
                (key(0), Type::Never),
                (key(1), Type::Never),
                (key(2), Type::unknown()),
                (key(3), Type::unknown()),
            ]
        );
        Ok(())
    }

    #[test]
    fn nested_results_share_the_original_leaf_and_isolate_overwrites() {
        let mut child = ExpressionMap::default();
        child.extend((10..26).step_by(2).map(|i| (key(i), Type::Never)));
        let original = child.freeze();
        let FrozenExpressions::Shared(leaf) = &original else {
            panic!("expected shared leaf");
        };
        let mut parent = ExpressionMap::default();
        parent.insert(key(0), Type::unknown());
        parent.extend_region(&original);
        parent.insert(key(27), Type::unknown());
        let parent = parent.freeze_scope();
        let FrozenExpressions::Shared(branch) = &parent else {
            panic!("expected branch");
        };
        let Entries::Children(parts) = &branch.entries else {
            panic!("expected children");
        };
        assert!(Arc::ptr_eq(leaf, &parts[1]));
        let mut outer = ExpressionMap::default();
        outer.extend_region(&parent);
        outer.extend_region(&parent);
        assert_eq!(outer.insert(key(11), Type::unknown()), None);
        assert_eq!(outer.insert(key(12), Type::unknown()), Some(Type::Never));
        assert_eq!(parent.get(&key(11)), None);
        assert_eq!(original.get(&key(12)), Some(&Type::Never));
        let mut normalized = outer.freeze();
        normalized.map_values(false, |_, _| Type::unknown());
        assert_eq!(normalized.get(&key(14)), Some(&Type::unknown()));
        assert_eq!(parent.get(&key(14)), Some(&Type::Never));
    }

    #[test]
    fn arbitrary_merges_match_last_write_wins_and_content_equality() {
        let mut seed = 42_u32;
        let mut next = || {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            seed >> 16
        };
        let mut expected = BTreeMap::new();
        let mut previous = FrozenExpressions::default();
        for round in 0..90 {
            let mut actual = ExpressionMap::default();
            actual.extend_region(&previous);
            for _ in 0..12 {
                let start = next() % 300;
                let step = 1 + next() % 4;
                let count = next() % 24;
                let mut child = ExpressionMap::default();
                for offset in 0..count {
                    let key = key(start + step * offset);
                    let ty = Type::int_literal(i64::from(next() % 5));
                    child.insert(key, ty);
                    expected.insert(key, ty);
                }
                let child = if next() % 2 == 0 {
                    child.freeze()
                } else {
                    child.freeze_scope()
                };
                actual.extend_region(&child);
                let k = key(next() % 390);
                assert_eq!(
                    actual.insert(k, Type::Never),
                    expected.insert(k, Type::Never)
                );
            }
            previous = if round % 2 == 0 {
                actual.freeze()
            } else {
                actual.freeze_scope()
            };
            let flat = expected.iter().map(|(&k, &v)| (k, v)).collect::<Vec<_>>();
            assert_eq!(previous.to_sorted(), flat);
            assert_eq!(previous, FrozenExpressions::from_sorted(flat, false));
        }
    }

    #[test]
    fn deep_nesting_bounds_lookup_depth_without_losing_entries() {
        let mut initial = ExpressionMap::default();
        initial.extend((0..8).map(|i| (key(i), Type::Never)));
        let mut result = initial.freeze();
        for i in 8..110 {
            let mut parent = ExpressionMap::default();
            parent.extend_region(&result);
            parent.insert(key(i), Type::unknown());
            result = parent.freeze();
        }
        assert_eq!(result.len(), 110);
        assert_eq!(result.get(&key(0)), Some(&Type::Never));
        assert_eq!(result.get(&key(109)), Some(&Type::unknown()));
        let FrozenExpressions::Shared(region) = result else {
            panic!("expected shared region");
        };
        assert!(region.depth <= 32);
    }
}
