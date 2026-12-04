use bitvec::prelude::BitVec;
use ruff_index::{Idx, IndexSlice};
use rustc_hash::FxHashMap;

use super::{FlowSnapshot, PendingPlaceState, PendingReachability, PendingReachabilityId};
use crate::reachability_constraints::ScopedReachabilityConstraintId;

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
struct Revision(u64);

/// The provenance of the visible bindings and the call gates applied to them.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub(super) struct ExceptionCheckpointSnapshot {
    bindings: Revision,
    calls: Revision,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum CheckpointFlow {
    Normalized(ScopedReachabilityConstraintId),
    Conservative(Revision),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct ExceptionCheckpointKey {
    bindings: Revision,
    flow: CheckpointFlow,
}

/// Tracks state changes that normalized scope-wide reachability cannot distinguish.
///
/// Binding identities are restored with flow snapshots. Joining different identities creates a
/// fresh one, even if both paths have ambiguous reachability. Calls do not immediately change the
/// checkpoint key, since a later straight-line call cannot expose additional bindings. Their
/// identities still matter when restoring or joining paths: catching an exception from a
/// `NoReturn` call can make previously unreachable bindings visible again.
#[derive(Debug, Default)]
pub(super) struct ExceptionCheckpointState {
    current: ExceptionCheckpointSnapshot,
    next_revision: Revision,
    control_flow_revision: Revision,
}

impl ExceptionCheckpointState {
    fn fresh_revision(&mut self) -> Revision {
        self.next_revision.0 += 1;
        self.next_revision
    }

    pub(super) fn record_binding_change(&mut self) {
        self.current.bindings = self.fresh_revision();
    }

    pub(super) fn record_call_gate(&mut self) {
        self.current.calls = self.fresh_revision();
    }

    pub(super) fn snapshot(&self) -> ExceptionCheckpointSnapshot {
        self.current
    }

    pub(super) fn restore(&mut self, snapshot: ExceptionCheckpointSnapshot) {
        let calls_changed = self.current.calls != snapshot.calls;
        self.control_flow_revision = self.fresh_revision();
        self.current = snapshot;
        if calls_changed {
            self.current.bindings = self.control_flow_revision;
        }
    }

    pub(super) fn merge(&mut self, snapshot: ExceptionCheckpointSnapshot) {
        self.control_flow_revision = self.fresh_revision();
        if self.current != snapshot {
            if self.current.calls != snapshot.calls {
                self.current.calls = self.control_flow_revision;
            }
            self.current.bindings = self.control_flow_revision;
        }
    }

    /// Uses the conservative control-flow revision when the reachability arena is saturated.
    pub(super) fn key(
        &self,
        normalized_flow: Option<ScopedReachabilityConstraintId>,
    ) -> ExceptionCheckpointKey {
        ExceptionCheckpointKey {
            bindings: self.current.bindings,
            flow: normalized_flow.map_or(
                CheckpointFlow::Conservative(self.control_flow_revision),
                CheckpointFlow::Normalized,
            ),
        }
    }
}

/// Places whose contribution to an exception handler is already present in an earlier checkpoint.
pub(super) struct CheckpointCoverage {
    pub(super) symbols: BitVec,
    pub(super) members: BitVec,
}

impl CheckpointCoverage {
    fn between(earlier: &FlowSnapshot, incoming: &FlowSnapshot) -> Self {
        Self {
            symbols: covered_places(&earlier.symbol_states, &incoming.symbol_states),
            members: covered_places(&earlier.member_states, &incoming.member_states),
        }
    }
}

impl PendingReachability {
    /// Computes coverage for each checkpoint after the first.
    ///
    /// Along one path, intervening conditions and calls can only restrict the visibility
    /// of an unchanged binding. A checkpoint on a sibling path gives no such guarantee,
    /// even if it shares the same place state.
    pub(super) fn checkpoint_coverage(
        &self,
        first: &FlowSnapshot,
        rest: &[FlowSnapshot],
    ) -> Vec<Option<CheckpointCoverage>> {
        let mut checkpoints = FxHashMap::default();
        checkpoints.insert(first.pending_reachability, first);
        let mut earliest = first.pending_reachability.index();
        let mut coverage = Vec::with_capacity(rest.len());

        for snapshot in rest {
            let tip = snapshot.pending_reachability;
            let earlier = self
                .nearest_checkpoint(tip, &checkpoints, earliest)
                .filter(|checkpoint| !checkpoint.is_always_unreachable());
            coverage.push(earlier.map(|earlier| CheckpointCoverage::between(earlier, snapshot)));
            earliest = earliest.min(tip.index());
            checkpoints.insert(tip, snapshot);
        }
        coverage
    }

    fn nearest_checkpoint<'a>(
        &self,
        mut tip: PendingReachabilityId,
        checkpoints: &FxHashMap<PendingReachabilityId, &'a FlowSnapshot>,
        earliest: usize,
    ) -> Option<&'a FlowSnapshot> {
        // Parents have smaller IDs. Stop before walking the prefix that predates
        // every checkpoint in this handler.
        while tip.index() >= earliest {
            if let Some(&checkpoint) = checkpoints.get(&tip) {
                return Some(checkpoint);
            }
            let parent = self.constraints[tip].parent;
            if parent == tip {
                break;
            }
            tip = parent;
        }
        None
    }
}

fn covered_places<I: Idx>(
    earlier: &IndexSlice<I, PendingPlaceState>,
    incoming: &IndexSlice<I, PendingPlaceState>,
) -> BitVec {
    // Most places are unchanged. Only clear bits for changed or newly discovered places.
    let mut covered = BitVec::repeat(true, incoming.len());
    for (place, state) in incoming.iter_enumerated() {
        if earlier
            .get(place)
            .is_none_or(|old| !state.shares_state_with(old))
        {
            covered.set(place.index(), false);
        }
    }
    covered
}

#[cfg(test)]
mod tests {
    use super::*;

    const FLOW: Option<ScopedReachabilityConstraintId> =
        Some(ScopedReachabilityConstraintId::AMBIGUOUS);

    #[test]
    fn unchanged_branches_preserve_binding_identity() {
        let mut state = ExceptionCheckpointState::default();
        state.record_binding_change();
        state.record_call_gate();
        let snapshot = state.snapshot();
        let key = state.key(FLOW);

        state.restore(snapshot);
        state.merge(snapshot);
        assert_eq!(state.key(FLOW), key);
    }

    #[test]
    fn conservative_keys_still_coalesce_straight_line_calls() {
        let mut state = ExceptionCheckpointState::default();
        state.record_binding_change();
        let key = state.key(None);
        assert_ne!(key, state.key(FLOW));
        state.record_call_gate();
        state.record_call_gate();
        assert_eq!(state.key(None), key);

        let snapshot = state.snapshot();
        state.restore(snapshot);
        let restored_key = state.key(None);
        assert_ne!(restored_key, key);
        state.merge(snapshot);
        assert_ne!(state.key(None), restored_key);
    }
}
