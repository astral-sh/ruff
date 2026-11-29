use std::hash::{BuildHasher, Hash};

use itertools::Either;
use ruff_index::{FrozenIndexVec, IndexVec, newtype_index};
use rustc_hash::FxBuildHasher;

use crate::ExpressionNodeKey;

/// A slice of 32-bit IDs stored at the narrowest width that fits every entry.
#[derive(Debug, PartialEq, Eq, get_size2::GetSize)]
pub(super) enum PackedIds<T> {
    U8(Box<[u8]>),
    U16(Box<[u16]>),
    Full(Box<[T]>),
}

impl<T: Copy + Into<u32>> From<Vec<T>> for PackedIds<T> {
    fn from(ids: Vec<T>) -> Self {
        #[expect(
            clippy::cast_possible_truncation,
            reason = "the largest ID fits in the selected integer width"
        )]
        match ids.iter().copied().map(Into::into).max().unwrap_or(0) {
            0..=0xff => Self::U8(ids.into_iter().map(|id| id.into() as u8).collect()),
            0x100..=0xffff => Self::U16(ids.into_iter().map(|id| id.into() as u16).collect()),
            _ => Self::Full(ids.into_boxed_slice()),
        }
    }
}

impl<T: Copy + From<u32>> PackedIds<T> {
    pub(super) fn get(&self, index: usize) -> T {
        match self {
            Self::U8(ids) => T::from(u32::from(ids[index])),
            Self::U16(ids) => T::from(u32::from(ids[index])),
            Self::Full(ids) => ids[index],
        }
    }
}

/// Compact immutable key-value entries stored in key order.
///
/// Analysis builds these tables with hash maps, but after construction they only need keyed
/// lookup. A sorted slice avoids retaining hash-table capacity for every indexed file.
#[derive(Debug, Eq, PartialEq, get_size2::GetSize, salsa::SalsaValue)]
pub struct FrozenMap<K, V>(Box<[(K, V)]>);

impl<K, V> FrozenMap<K, V> {
    pub fn iter(&self) -> std::slice::Iter<'_, (K, V)> {
        self.0.iter()
    }

    pub fn iter_mut(
        &mut self,
    ) -> impl DoubleEndedIterator<Item = (&K, &mut V)> + ExactSizeIterator + std::iter::FusedIterator
    {
        self.into_iter()
    }

    pub fn values(&self) -> impl DoubleEndedIterator<Item = &V> + ExactSizeIterator {
        self.0.iter().map(|(_, value)| value)
    }
}

impl<K: Ord, V> FromIterator<(K, V)> for FrozenMap<K, V> {
    fn from_iter<T: IntoIterator<Item = (K, V)>>(iter: T) -> Self {
        let entries = sort_and_deduplicate(iter.into_iter().collect());
        Self(entries.into_boxed_slice())
    }
}

impl<K, V> From<std::collections::BTreeMap<K, V>> for FrozenMap<K, V> {
    fn from(map: std::collections::BTreeMap<K, V>) -> Self {
        Self(map.into_iter().collect())
    }
}

impl<K: Ord, V, S> From<std::collections::HashMap<K, V, S>> for FrozenMap<K, V> {
    fn from(map: std::collections::HashMap<K, V, S>) -> Self {
        // Collecting a small hash table can over-allocate, requiring a second
        // allocation when the entries are boxed.
        let mut entries = Vec::with_capacity(map.len());
        entries.extend(map);
        Self::from_entries(entries)
    }
}

impl<K: Ord, V> FrozenMap<K, V> {
    /// Freeze entries that are already in strictly increasing key order.
    ///
    /// Duplicate or unsorted keys would make lookups by binary search unreliable.
    pub fn from_sorted(entries: Vec<(K, V)>) -> Self {
        debug_assert!(entries.windows(2).all(|w| w[0].0 < w[1].0));
        Self(entries.into_boxed_slice())
    }

    /// Creates a frozen map from entries with unique keys.
    pub(crate) fn from_entries(mut entries: Vec<(K, V)>) -> Self {
        entries.sort_unstable_by(|(left, _), (right, _)| left.cmp(right));
        debug_assert!(
            entries
                .windows(2)
                .all(|entries| entries[0].0 != entries[1].0),
            "frozen map keys must be unique",
        );
        Self(entries.into_boxed_slice())
    }

    pub fn get(&self, key: &K) -> Option<&V> {
        self.0
            .binary_search_by(|(candidate, _)| candidate.cmp(key))
            .ok()
            .map(|index| &self.0[index].1)
    }
}

impl<K, V> Default for FrozenMap<K, V> {
    fn default() -> Self {
        Self(Box::default())
    }
}

impl<K: Ord, V> std::ops::Index<&K> for FrozenMap<K, V> {
    type Output = V;

    #[track_caller]
    fn index(&self, index: &K) -> &Self::Output {
        self.get(index).expect("key not found")
    }
}

impl<K, V> IntoIterator for FrozenMap<K, V> {
    type Item = (K, V);
    type IntoIter = std::vec::IntoIter<(K, V)>;

    fn into_iter(self) -> Self::IntoIter {
        self.0.into_vec().into_iter()
    }
}

impl<'a, K, V> IntoIterator for &'a FrozenMap<K, V> {
    type Item = &'a (K, V);
    type IntoIter = std::slice::Iter<'a, (K, V)>;

    fn into_iter(self) -> Self::IntoIter {
        self.0.iter()
    }
}

impl<'a, K, V> IntoIterator for &'a mut FrozenMap<K, V> {
    type Item = (&'a K, &'a mut V);
    type IntoIter =
        std::iter::Map<std::slice::IterMut<'a, (K, V)>, fn(&'a mut (K, V)) -> (&'a K, &'a mut V)>;

    fn into_iter(self) -> Self::IntoIter {
        self.0.iter_mut().map(|(key, value)| (&*key, value))
    }
}

#[newtype_index]
#[derive(get_size2::GetSize, salsa::SalsaValue)]
struct FrozenValueIndex;

/// Sorts entries by key and removes duplicate keys, retaining the last value for each key.
///
/// Stable sorting preserves the input order of equal-key entries, allowing the deduplication
/// pass to provide last-entry-wins semantics like standard map collection.
fn sort_and_deduplicate<K: Ord, V>(mut entries: Vec<(K, V)>) -> Vec<(K, V)> {
    entries.sort_by(|(left, _), (right, _)| left.cmp(right));
    entries.dedup_by(|(later_key, later_value), (earlier_key, earlier_value)| {
        if later_key == earlier_key {
            // `dedup_by` removes the later entry, so move its value to the retained entry.
            std::mem::swap(later_value, earlier_value);
            true
        } else {
            false
        }
    });

    entries
}

/// The index of a scope's expression types. For nearby node indices, the slot's
/// position gives us the key. Zero means the node has no expression type here,
/// and every other slot holds a one-based index into the scope's value table.
#[derive(Debug, Eq, PartialEq, get_size2::GetSize, salsa::SalsaValue)]
enum ExpressionEntries {
    Sparse(FrozenMap<ExpressionNodeKey, FrozenValueIndex>),
    Dense8 { first: u32, slots: Box<[u8]> },
    Dense16 { first: u32, slots: Box<[u16]> },
}

impl ExpressionEntries {
    fn from_sorted(
        entries: Vec<(ExpressionNodeKey, FrozenValueIndex)>,
        value_count: usize,
    ) -> Self {
        debug_assert!(entries.windows(2).all(|w| w[0].0 < w[1].0));
        // Quoted annotations live in a separate range of node indices. Reject
        // such gaps before allocating, even if the scope has only two entries.
        if let Some(first) = entries.first().and_then(|(k, _)| k.index().as_u32())
            && let Some(last) = entries.last().and_then(|(k, _)| k.index().as_u32())
            && ((last - first) as usize) < entries.len().saturating_mul(2)
        {
            let width = (last - first) as usize + 1;
            if u8::try_from(value_count).is_ok() {
                return Self::Dense8 {
                    first,
                    slots: Self::slots(&entries, first, width),
                };
            }
            if u16::try_from(value_count).is_ok() {
                return Self::Dense16 {
                    first,
                    slots: Self::slots(&entries, first, width),
                };
            }
        }
        Self::Sparse(FrozenMap::from_sorted(entries))
    }

    fn slots<I: Copy + Default + TryFrom<u32>>(
        entries: &[(ExpressionNodeKey, FrozenValueIndex)],
        first: u32,
        width: usize,
    ) -> Box<[I]> {
        let mut slots = vec![I::default(); width];
        for &(key, value) in entries {
            let node = key
                .index()
                .as_u32()
                .expect("only indexed nodes enter a dense scope");
            let Ok(encoded) = I::try_from(value.as_u32() + 1) else {
                unreachable!("the slot width fits every value in the table");
            };
            slots[(node - first) as usize] = encoded;
        }
        slots.into_boxed_slice()
    }

    fn get(&self, key: ExpressionNodeKey) -> Option<FrozenValueIndex> {
        let encoded = match self {
            Self::Sparse(entries) => return entries.get(&key).copied(),
            Self::Dense8 { first, slots } => {
                let offset = key.index().as_u32()?.checked_sub(*first)?;
                u32::from(*slots.get(offset as usize)?)
            }
            Self::Dense16 { first, slots } => {
                let offset = key.index().as_u32()?.checked_sub(*first)?;
                u32::from(*slots.get(offset as usize)?)
            }
        };
        Some(FrozenValueIndex::from_u32(encoded.checked_sub(1)?))
    }

    fn iter(&self) -> impl Iterator<Item = (ExpressionNodeKey, FrozenValueIndex)> + '_ {
        fn dense<I: Copy + Into<u32>>(
            first: u32,
            slots: &[I],
        ) -> impl Iterator<Item = (ExpressionNodeKey, FrozenValueIndex)> + '_ {
            (first..).zip(slots).filter_map(|(node, &slot)| {
                let index = slot.into().checked_sub(1)?;
                Some((
                    ExpressionNodeKey::from_index(node.into()),
                    FrozenValueIndex::from_u32(index),
                ))
            })
        }

        match self {
            Self::Sparse(entries) => Either::Left(entries.iter().copied()),
            Self::Dense8 { first, slots } => Either::Right(Either::Left(dense(*first, slots))),
            Self::Dense16 { first, slots } => Either::Right(Either::Right(dense(*first, slots))),
        }
    }
}

/// Compact immutable expression types that share repeated values within a scope.
#[derive(Debug, Eq, PartialEq, get_size2::GetSize, salsa::SalsaValue)]
pub struct FrozenExpressionMap<V> {
    entries: ExpressionEntries,
    values: FrozenIndexVec<FrozenValueIndex, V>,
}

impl<V> FrozenExpressionMap<V> {
    /// Assign indices in node order so equal maps have the same representation
    /// for Salsa comparisons, including after cycle normalization.
    pub fn from_sorted(entries: impl IntoIterator<Item = (ExpressionNodeKey, V)>) -> Self
    where
        V: Copy + Eq + Hash,
    {
        // Keep only the most recent index per hash bucket. This costs 1 KiB of
        // scratch space and avoids allocating and growing a hash table per scope.
        // A collision can leave extra copies of a value in the finished map.
        let mut recent = [None; 256];
        let entries = entries.into_iter();
        let mut values = IndexVec::with_capacity(entries.size_hint().0.min(16));
        let entries = entries
            .map(|(key, value)| {
                let bucket = FxBuildHasher.hash_one(value).to_le_bytes()[0];
                let slot = &mut recent[usize::from(bucket)];
                let index = match *slot {
                    Some(index) if values[index] == value => index,
                    _ => {
                        let index = values.push(value);
                        *slot = Some(index);
                        index
                    }
                };
                (key, index)
            })
            .collect();
        Self {
            entries: ExpressionEntries::from_sorted(entries, values.len()),
            values: values.into(),
        }
    }

    pub fn get(&self, key: &ExpressionNodeKey) -> Option<&V> {
        self.entries.get(*key).map(|index| &self.values[index])
    }

    pub fn iter(&self) -> impl Iterator<Item = (ExpressionNodeKey, V)> + '_
    where
        V: Copy,
    {
        self.entries
            .iter()
            .map(|(key, index)| (key, self.values[index]))
    }

    pub fn map_values<F>(&mut self, mut map: F)
    where
        V: Copy + Eq + Hash,
        F: FnMut(ExpressionNodeKey, V) -> V,
    {
        *self = Self::from_sorted(self.iter().map(|(key, value)| (key, map(key, value))));
    }
}

impl<V> FromIterator<(ExpressionNodeKey, V)> for FrozenExpressionMap<V>
where
    V: Copy + Eq + Hash,
{
    fn from_iter<T: IntoIterator<Item = (ExpressionNodeKey, V)>>(iter: T) -> Self {
        Self::from_sorted(sort_and_deduplicate(iter.into_iter().collect()))
    }
}

impl<V> Default for FrozenExpressionMap<V> {
    fn default() -> Self {
        Self {
            entries: ExpressionEntries::Sparse(FrozenMap::default()),
            values: IndexVec::new().into(),
        }
    }
}

/// Compact immutable keys stored in ascending order.
///
/// Analysis builds these sets with hash sets, but after construction they only need membership
/// tests and iteration. A sorted slice avoids retaining hash-table capacity.
#[derive(Debug, Eq, PartialEq, get_size2::GetSize)]
pub struct FrozenSet<K>(Box<[K]>);

impl<K: Ord, S> From<std::collections::HashSet<K, S>> for FrozenSet<K> {
    fn from(set: std::collections::HashSet<K, S>) -> Self {
        let mut entries = Vec::with_capacity(set.len());
        entries.extend(set);
        entries.sort_unstable();
        Self(entries.into_boxed_slice())
    }
}

impl<K: Ord> FrozenSet<K> {
    pub fn contains(&self, key: &K) -> bool {
        self.0.binary_search(key).is_ok()
    }
}

impl<K> FrozenSet<K> {
    pub fn iter(&self) -> std::slice::Iter<'_, K> {
        self.0.iter()
    }
}

impl<'a, K> IntoIterator for &'a FrozenSet<K> {
    type Item = &'a K;
    type IntoIter = std::slice::Iter<'a, K>;

    fn into_iter(self) -> Self::IntoIter {
        self.0.iter()
    }
}

impl<K> Default for FrozenSet<K> {
    fn default() -> Self {
        Self(Box::default())
    }
}

#[cfg(test)]
mod tests {
    use std::assert_matches;

    use super::{ExpressionEntries, FrozenExpressionMap, FrozenMap, PackedIds};
    use crate::ExpressionNodeKey;

    #[test]
    fn packed_ids_preserve_values_at_width_boundaries() {
        let pack = |max| {
            let ids = PackedIds::from(vec![max, 0]);
            assert_eq!(ids.get(0), max);
            assert_eq!(ids.get(1), 0);
            ids
        };

        assert_matches!(pack(255), PackedIds::U8(_));
        assert_matches!(pack(256), PackedIds::U16(_));
        assert_matches!(pack(65_535), PackedIds::U16(_));
        assert_matches!(pack(65_536), PackedIds::Full(_));
        assert_matches!(pack(u32::MAX), PackedIds::Full(_));
    }

    #[test]
    fn frozen_map_preserves_last_value_for_duplicate_keys() {
        let map = FrozenMap::from_iter([(2, "two"), (1, "first"), (1, "last")]);

        assert_eq!(
            map.iter().copied().collect::<Vec<_>>(),
            vec![(1, "last"), (2, "two")]
        );
    }

    #[test]
    fn frozen_map_iterates_with_mutable_values() {
        let mut map = FrozenMap::from_iter([(2, 20), (1, 10)]);

        for (key, value) in &mut map {
            *value += *key;
        }

        assert_eq!(
            map.iter().copied().collect::<Vec<_>>(),
            vec![(1, 11), (2, 22)]
        );
    }

    fn node(index: u32) -> ExpressionNodeKey {
        ExpressionNodeKey::from_index(index.into())
    }

    #[test]
    fn dense_scope_preserves_gaps_and_boundaries() {
        let entries = [(node(42), 9u32), (node(43), 5), (node(47), 9)];
        let map = FrozenExpressionMap::from_sorted(entries);
        assert_matches!(map.entries, ExpressionEntries::Dense8 { .. });
        assert_eq!(map.get(&node(41)), None);
        assert_eq!(map.get(&node(42)), Some(&9));
        assert_eq!(map.get(&node(44)), None);
        assert_eq!(map.get(&node(47)), Some(&9));
        assert_eq!(map.get(&node(48)), None);
        assert!(map.iter().eq(entries));
        let empty = FrozenExpressionMap::<u32>::from_sorted([]);
        assert_eq!(empty, FrozenExpressionMap::default());
        assert_eq!(empty.get(&node(42)), None);
    }

    #[test]
    fn sparse_scope_avoids_allocating_for_quoted_annotation_gaps() {
        let annotation_start = 1 << 30;
        let entries = [(node(2), 1), (node(annotation_start + 2), 2)];
        let map = FrozenExpressionMap::from_sorted(entries);
        assert_matches!(map.entries, ExpressionEntries::Sparse(_));
        assert_eq!(map.get(&node(3)), None);
        assert!(map.iter().eq(entries));
        assert_eq!(map.get(&node(annotation_start + 2)), Some(&2));
    }

    #[test]
    fn scope_value_width_and_normalization_follow_the_value_table() {
        let make = |n: u32| FrozenExpressionMap::from_sorted((0..n).map(|i| (node(i), i)));
        let narrow = make(255);
        assert_matches!(narrow.entries, ExpressionEntries::Dense8 { .. });
        assert_eq!(narrow.get(&node(254)), Some(&254));
        let mut wider = make(256);
        assert_matches!(wider.entries, ExpressionEntries::Dense16 { .. });
        assert_eq!(wider.get(&node(255)), Some(&255));
        wider.map_values(|_, _| 0);
        assert_matches!(wider.entries, ExpressionEntries::Dense8 { .. });
        assert!(wider.iter().eq((0..256).map(|i| (node(i), 0))));
        wider.map_values(|key, _| key.index().as_u32().unwrap());
        assert_eq!(wider, make(256));
        let largest = make(65_535);
        assert_matches!(largest.entries, ExpressionEntries::Dense16 { .. });
        assert_eq!(largest.get(&node(65_534)), Some(&65_534));
        let wide = make(65_536);
        assert_matches!(wide.entries, ExpressionEntries::Sparse(_));
        assert_eq!(wide.get(&node(65_535)), Some(&65_535));
    }

    #[test]
    fn frozen_expression_map_deduplicates_values() {
        let map = FrozenExpressionMap::from_iter([
            (node(3), [1; 4]),
            (node(1), [2; 4]),
            (node(2), [1; 4]),
        ]);

        assert_eq!(map.values.len(), 2);
        assert_eq!(map.get(&node(1)), Some(&[2; 4]));
        assert_eq!(map.get(&node(2)), Some(&[1; 4]));
        assert_eq!(
            map.iter().collect::<Vec<_>>(),
            vec![(node(1), [2; 4]), (node(2), [1; 4]), (node(3), [1; 4])]
        );
    }

    #[test]
    fn frozen_expression_map_preserves_values_on_hash_collisions() {
        #[derive(Clone, Copy, Debug, Eq, PartialEq)]
        struct Value(u8);

        impl std::hash::Hash for Value {
            fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
                state.write_u8(0);
            }
        }

        let a = Value(1);
        let b = Value(2);
        let entries = [(node(0), a), (node(1), a), (node(2), b), (node(3), a)];
        let mut map = FrozenExpressionMap::from_sorted(entries);
        assert_eq!(map.values.len(), 3);
        assert!(map.iter().eq(entries));
        for (key, value) in entries {
            assert_eq!(map.get(&key), Some(&value));
        }

        // Cycle normalization can assign different types to nodes that shared a value.
        map.map_values(|key, value| if key == node(1) { b } else { value });
        assert_eq!(
            map,
            FrozenExpressionMap::from_sorted([
                (node(0), a),
                (node(1), b),
                (node(2), b),
                (node(3), a)
            ])
        );
    }

    #[test]
    fn frozen_expression_map_preserves_last_value_for_duplicate_keys() {
        let map = FrozenExpressionMap::from_iter([(node(2), 20), (node(1), 10), (node(1), 11)]);

        assert_eq!(
            map.iter().collect::<Vec<_>>(),
            vec![(node(1), 11), (node(2), 20)]
        );
    }

    #[test]
    fn frozen_expression_map_updates_and_rededuplicates_values() {
        let mut map = FrozenExpressionMap::from_iter([(node(1), 10), (node(2), 20), (node(3), 30)]);

        map.map_values(|_, _| 42);

        assert_eq!(&map.values.raw, &[42]);
        assert_eq!(
            map.iter().collect::<Vec<_>>(),
            vec![(node(1), 42), (node(2), 42), (node(3), 42)]
        );
    }

    #[test]
    fn frozen_expression_map_uses_less_heap_for_repeated_large_values() {
        let entries = [
            (node(1), [1; 8]),
            (node(2), [1; 8]),
            (node(3), [1; 8]),
            (node(4), [2; 8]),
        ];
        let direct = FrozenMap::from_iter(entries);
        let deduplicated = FrozenExpressionMap::from_iter(entries);

        assert!(
            ruff_memory_usage::heap_size(&deduplicated) < ruff_memory_usage::heap_size(&direct)
        );
    }
}
