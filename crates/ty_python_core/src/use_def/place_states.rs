use std::ops::{Index, IndexMut};
use std::rc::Rc;

use ruff_index::{Idx, IndexVec};
use thin_vec::ThinVec;

use super::PendingPlaceState;

// Bound the cost of copying a chunk on the first mutable access after a snapshot.
const CHUNK_SIZE: usize = 16;

/// Live place states in ID order. Small scopes use only the dense tail. Once the
/// tail fills, snapshots can share it as a chunk until one of the paths changes it.
#[derive(Clone, Debug)]
pub(super) struct PlaceStates<I> {
    chunks: ThinVec<Rc<[PendingPlaceState; CHUNK_SIZE]>>,
    // Pushing promotes the previous tail only when it is full, so only an empty
    // collection has an empty tail.
    tail: IndexVec<I, PendingPlaceState>,
}

impl<I: Idx> PlaceStates<I> {
    pub(super) fn new() -> Self {
        Self {
            chunks: ThinVec::new(),
            tail: IndexVec::new(),
        }
    }

    pub(super) fn len(&self) -> usize {
        self.chunks.len() * CHUNK_SIZE + self.tail.len()
    }

    pub(super) fn is_empty(&self) -> bool {
        self.tail.is_empty()
    }

    pub(super) fn next_index(&self) -> I {
        I::new(self.len())
    }

    pub(super) fn push(&mut self, state: PendingPlaceState) -> I {
        let id = self.next_index();
        if self.tail.len() == CHUNK_SIZE {
            let full = std::mem::take(&mut self.tail.raw);
            self.chunks
                .push(Rc::new(full.try_into().expect("full chunk")));
        }
        self.tail.raw.push(state);
        id
    }

    /// Restore the IDs allocated since the snapshot, initially undefined on this path.
    pub(super) fn extend_to(&mut self, len: usize, undefined: &PendingPlaceState) {
        for _ in self.len()..len {
            self.push(undefined.clone());
        }
    }

    pub(super) fn get_mut(&mut self, id: I) -> Option<&mut PendingPlaceState> {
        let i = id.index();
        let prefix_len = self.chunks.len() * CHUNK_SIZE;
        if let Some(chunk) = self.chunks.get_mut(i / CHUNK_SIZE) {
            Some(&mut Rc::make_mut(chunk)[i % CHUNK_SIZE])
        } else {
            self.tail.raw.get_mut(i - prefix_len)
        }
    }

    pub(super) fn iter_mut(&mut self) -> impl Iterator<Item = &mut PendingPlaceState> {
        self.chunks
            .iter_mut()
            .flat_map(Rc::make_mut)
            .chain(self.tail.iter_mut())
    }

    pub(super) fn into_states(self) -> impl Iterator<Item = PendingPlaceState> {
        self.chunks
            .into_iter()
            .flat_map(Rc::unwrap_or_clone)
            .chain(self.tail)
    }

    /// Visit potentially different places in ID order. Even reads that advance
    /// pending gates use mutable access, so a shared chunk guarantees identical
    /// place handles *and* identical pending gate positions.
    pub(super) fn merge(
        &mut self,
        branch: Self,
        mut merge: impl FnMut(&mut PendingPlaceState, Option<PendingPlaceState>),
    ) {
        debug_assert!(self.len() >= branch.len());
        let (common, added) = self.chunks.split_at_mut(branch.chunks.len());
        for (current, incoming) in common.iter_mut().zip(branch.chunks) {
            if !Rc::ptr_eq(current, &incoming) {
                for (state, other) in Rc::make_mut(current)
                    .iter_mut()
                    .zip(Rc::unwrap_or_clone(incoming))
                {
                    merge(state, Some(other));
                }
            }
        }

        // The other branch's tail may now fall inside a full chunk. Everything
        // after that tail is a place that did not yet exist on the other path.
        let mut incoming = branch.tail.into_iter();
        for state in added
            .iter_mut()
            .flat_map(Rc::make_mut)
            .chain(self.tail.iter_mut())
        {
            merge(state, incoming.next());
        }
    }
}

impl<I: Idx> Index<I> for PlaceStates<I> {
    type Output = PendingPlaceState;

    fn index(&self, id: I) -> &Self::Output {
        let i = id.index();
        if let Some(chunk) = self.chunks.get(i / CHUNK_SIZE) {
            &chunk[i % CHUNK_SIZE]
        } else {
            &self.tail.raw[i - self.chunks.len() * CHUNK_SIZE]
        }
    }
}

impl<I: Idx> IndexMut<I> for PlaceStates<I> {
    fn index_mut(&mut self, id: I) -> &mut Self::Output {
        self.get_mut(id).expect("place ID out of bounds")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::reachability_constraints::ScopedReachabilityConstraintId;
    use crate::symbol::ScopedSymbolId;
    use crate::use_def::{PendingReachabilityId, PlaceState};

    fn places(len: usize) -> PlaceStates<ScopedSymbolId> {
        let mut states = PlaceStates::new();
        for i in 0..len {
            states.push(PendingPlaceState::new(
                PlaceState::undefined(ScopedReachabilityConstraintId::ALWAYS_TRUE),
                PendingReachabilityId::new(i),
            ));
        }
        states
    }

    #[test]
    fn merge_visits_gate_changes_on_either_path() {
        let original = places(3 * CHUNK_SIZE + 1);
        let mut current = original.clone();
        let mut incoming = original.clone();
        let first = ScopedSymbolId::new(0);
        let third = ScopedSymbolId::new(2 * CHUNK_SIZE);
        current[first].narrowing = PendingReachabilityId::new(1);
        incoming[third].narrowing = PendingReachabilityId::new(1);

        let mut changed = Vec::new();
        let mut visited = 0;
        current.merge(incoming, |state, other| {
            visited += 1;
            let other = other.unwrap();
            if state.narrowing != other.narrowing {
                changed.push(state.reachability.index());
            }
        });
        assert_eq!(changed, [0, 2 * CHUNK_SIZE]);
        assert_eq!(visited, 2 * CHUNK_SIZE + 1);
        assert_eq!(original[first].narrowing.index(), 0);
        assert_eq!(original[third].narrowing.index(), 2 * CHUNK_SIZE);
    }

    #[test]
    fn merge_aligns_an_older_tail_with_new_chunks() {
        let old_len = CHUNK_SIZE + 3;
        let new_len = 3 * CHUNK_SIZE + 2;
        let mut original = places(old_len);
        let mut current = original.clone();
        let undefined = original[ScopedSymbolId::new(0)].clone();
        current.extend_to(new_len, &undefined);
        assert!(original.get_mut(ScopedSymbolId::new(old_len)).is_none());

        let mut id = CHUNK_SIZE;
        current.merge(original, |state, other| {
            if id < old_len {
                assert_eq!(state.reachability.index(), id);
                assert_eq!(other.unwrap().reachability.index(), id);
            } else {
                assert!(other.is_none());
            }
            id += 1;
        });
        assert_eq!(id, new_len);
    }
}
