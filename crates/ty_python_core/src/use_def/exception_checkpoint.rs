use bitvec::prelude::BitVec;
use ruff_index::{Idx, IndexSlice, IndexVec};
use rustc_hash::FxHashMap;

use super::{
    FlowSnapshot, PendingPlaceState, PendingReachability, PendingReachabilityId, UseDefMapBuilder,
};
use crate::member::ScopedMemberId;
use crate::place::ScopedPlaceId;
use crate::reachability_constraints::ScopedReachabilityConstraintId;
use crate::symbol::ScopedSymbolId;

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

/// Each handler records its own sequence of checkpoints. A bare handler or
/// intervening finally can prevent an enclosing handler from seeing a checkpoint.
#[derive(Debug, Default)]
pub(crate) struct ExceptionCheckpoints {
    runs: Vec<CheckpointRun>,
    revision: Revision,
    // Until the first update the run's initial snapshot is also its latest.
    latest: Option<Box<FlowSnapshot>>,
}

/// Along one path, keep only changes since the preceding checkpoint. Writing
/// one field at a time then takes linear space. Restores and joins change the
/// control-flow revision and start a new run.
#[derive(Debug)]
struct CheckpointRun {
    first: FlowSnapshot,
    updates: Vec<CheckpointUpdate>,
}

#[derive(Debug)]
struct CheckpointUpdate {
    state: ExceptionCheckpointSnapshot,
    reachability: ScopedReachabilityConstraintId,
    checkpoint_flow: ScopedReachabilityConstraintId,
    pending_reachability: PendingReachabilityId,
    places: Box<[(ScopedPlaceId, PendingPlaceState)]>,
}

impl ExceptionCheckpoints {
    pub(crate) fn push(&mut self, builder: &UseDefMapBuilder<'_>) {
        let revision = builder.checkpoint_state.control_flow_revision;
        if self.revision == revision
            && let Some(run) = self.runs.last_mut()
            && let Some(update) =
                CheckpointUpdate::between(self.latest.as_deref().unwrap_or(&run.first), builder)
        {
            if let Some(latest) = &mut self.latest {
                latest.apply_update(&update);
            } else {
                self.latest = Some(Box::new(builder.snapshot()));
            }
            run.updates.push(update);
            return;
        }

        self.revision = revision;
        self.latest = None;
        self.runs.push(CheckpointRun {
            first: builder.snapshot(),
            updates: Vec::new(),
        });
    }
}

impl CheckpointUpdate {
    fn between(previous: &FlowSnapshot, current: &UseDefMapBuilder<'_>) -> Option<Self> {
        fn changed<'a, I: Idx + Into<ScopedPlaceId>>(
            previous: &IndexSlice<I, PendingPlaceState>,
            current: &'a IndexSlice<I, PendingPlaceState>,
            changes: &mut Vec<(ScopedPlaceId, &'a PendingPlaceState)>,
        ) {
            for (index, (state, old)) in current.iter().zip(previous.iter()).enumerate() {
                if !state.shares_state_with(old) {
                    changes.push((I::new(index).into(), state));
                }
            }
            // Place tables only grow. Every new entry must be replayed.
            for (index, state) in current.iter().enumerate().skip(previous.len()) {
                changes.push((I::new(index).into(), state));
            }
        }

        // Rebinding the owner of many fields can invalidate all of them. Compare
        // before cloning so a dense update only clones the place tables once.
        let mut changes = Vec::new();
        changed(
            &previous.symbol_states,
            &current.symbol_states,
            &mut changes,
        );
        changed(
            &previous.member_states,
            &current.member_states,
            &mut changes,
        );
        let count = current.symbol_states.len() + current.member_states.len();
        if changes.len() * size_of::<(ScopedPlaceId, PendingPlaceState)>()
            >= count * size_of::<PendingPlaceState>()
        {
            return None;
        }
        Some(Self {
            state: current.checkpoint_state.snapshot(),
            reachability: current.reachability,
            checkpoint_flow: current.checkpoint_flow,
            pending_reachability: current.pending_reachability.current,
            places: changes
                .into_iter()
                .map(|(id, state)| (id, state.clone()))
                .collect(),
        })
    }
}

impl FlowSnapshot {
    fn apply_update(&mut self, update: &CheckpointUpdate) {
        fn apply<I: Idx>(
            states: &mut IndexVec<I, PendingPlaceState>,
            id: I,
            state: PendingPlaceState,
        ) {
            if let Some(old) = states.get_mut(id) {
                *old = state;
            } else {
                let added = states.push(state);
                debug_assert_eq!(added, id);
            }
        }

        self.checkpoint_state = update.state;
        self.reachability = update.reachability;
        self.checkpoint_flow = update.checkpoint_flow;
        self.pending_reachability = update.pending_reachability;
        for (place, state) in update.places.iter().cloned() {
            match place {
                ScopedPlaceId::Symbol(id) => apply(&mut self.symbol_states, id, state),
                ScopedPlaceId::Member(id) => apply(&mut self.member_states, id, state),
            }
        }
    }
}

impl UseDefMapBuilder<'_> {
    /// Enters the exceptional path and returns the normal exit of the `try` or `with` suite.
    /// With no checkpoints, leaves the current state unchanged and returns `None`.
    pub(crate) fn merge_exception_checkpoints(
        &mut self,
        checkpoints: ExceptionCheckpoints,
    ) -> Option<FlowSnapshot> {
        drop(checkpoints.latest);
        let run_count = checkpoints.runs.len();
        let mut coverage = if run_count > 1 && self.can_cover_checkpoints() {
            self.pending_reachability
                .checkpoint_coverage(&checkpoints.runs)
        } else {
            RunCoverage::default()
        };
        let mut runs = checkpoints.runs.into_iter();
        let mut normal_exit = None;
        let mut changed = ChangedPlaces::default();
        while let Some(run) = runs.next() {
            let later = runs.as_slice();
            let index = run_count - later.len() - 1;
            let mut snapshot = run.first;
            if self.can_cover_checkpoints() {
                coverage.prepare(index, 0, &snapshot, later);
            }
            if index == 0 {
                if run.updates.is_empty() {
                    normal_exit = Some(self.restore(snapshot));
                    continue;
                }
                normal_exit = Some(self.restore(snapshot.clone()));
            } else {
                let changes = coverage
                    .changes
                    .get_mut(index)
                    .and_then(Option::take)
                    .map(|masks| {
                        changed.set_from_coverage(&masks);
                        &changed
                    });
                self.merge_checkpoint(&snapshot, changes);
            }
            for (offset, update) in run.updates.into_iter().enumerate() {
                snapshot.apply_update(&update);
                let changes = self.can_cover_checkpoints().then(|| {
                    changed.set_from_update(&update);
                    &changed
                });
                self.merge_checkpoint(&snapshot, changes);
                if self.can_cover_checkpoints() {
                    coverage.prepare(index, offset + 1, &snapshot, later);
                }
            }
        }
        normal_exit
    }

    fn merge_checkpoint(&mut self, snapshot: &FlowSnapshot, changes: Option<&ChangedPlaces>) {
        let branch = self.start_merge(snapshot);
        // Joining different tips creates a node newer than every checkpoint. While
        // the tips still match, every checkpoint so far has had the same tip.
        let same_tip = branch.joined == snapshot.pending_reachability;
        self.finish_merge(
            branch,
            snapshot.checkpoint_flow,
            MergePlaces::Checkpoint(CheckpointPlaces {
                states: &snapshot.symbol_states,
                changed: changes.map(|changes| changes.symbols.as_slice()),
                same_tip,
            }),
            MergePlaces::Checkpoint(CheckpointPlaces {
                states: &snapshot.member_states,
                changed: changes.map(|changes| changes.members.as_slice()),
                same_tip,
            }),
        );
    }

    fn can_cover_checkpoints(&self) -> bool {
        !self.has_finally_terminal_predicate
            && !self.reachability_constraints.is_saturated()
            && !self.narrowing_constraints.is_saturated()
    }
}

/// Reuse the same sorted place IDs for full checkpoints and their updates.
/// Keeping only masks for later runs bounds memory when many siblings change
/// most of their places.
#[derive(Default)]
struct ChangedPlaces {
    symbols: Vec<ScopedSymbolId>,
    members: Vec<ScopedMemberId>,
}

impl ChangedPlaces {
    fn set_from_coverage(&mut self, coverage: &CheckpointCoverage) {
        self.symbols.clear();
        self.symbols
            .extend(coverage.symbols.iter_zeros().map(ScopedSymbolId::new));
        self.members.clear();
        self.members
            .extend(coverage.members.iter_zeros().map(ScopedMemberId::new));
    }

    fn set_from_update(&mut self, update: &CheckpointUpdate) {
        // Updates already contain exactly the changed places, in ID order.
        self.symbols.clear();
        self.members.clear();
        for (place, _) in &update.places {
            match place {
                ScopedPlaceId::Symbol(id) => self.symbols.push(*id),
                ScopedPlaceId::Member(id) => self.members.push(*id),
            }
        }
    }
}

/// Within a run the preceding checkpoint always covers unchanged places. A new
/// run can branch from any earlier checkpoint, including one before a call in
/// the middle of a run. Compare each branch's first checkpoint as soon as
/// replay reaches its ancestor. Keeping only the masks lets sibling
/// branches merge without forcing copies of the ancestor's place states.
#[derive(Default)]
struct RunCoverage {
    changes: Vec<Option<CheckpointCoverage>>,
    // (source run, update count, destination run), in reverse replay order.
    consumers: Vec<(usize, usize, usize)>,
}

impl RunCoverage {
    fn prepare(
        &mut self,
        run: usize,
        offset: usize,
        snapshot: &FlowSnapshot,
        later: &[CheckpointRun],
    ) {
        while let Some(&(source, position, next)) = self.consumers.last()
            && (source, position) == (run, offset)
        {
            self.changes[next] = Some(CheckpointCoverage::between(
                snapshot,
                &later[next - run - 1].first,
            ));
            self.consumers.pop();
        }
    }
}

impl PendingReachability {
    /// Along one path, intervening conditions and calls can only restrict the visibility
    /// of an unchanged binding. Find the nearest earlier checkpoint on that path.
    fn checkpoint_coverage(&self, runs: &[CheckpointRun]) -> RunCoverage {
        let mut consumers = Vec::new();
        let mut earlier = FxHashMap::default();
        let mut earliest = usize::MAX;
        for (index, run) in runs.iter().enumerate() {
            let tip = run.first.pending_reachability;
            // Parents have smaller IDs. Stop before walking the prefix that predates
            // every checkpoint in this handler.
            let mut ancestor = tip;
            while ancestor.index() >= earliest {
                if let Some(&(previous, offset)) = earlier.get(&ancestor) {
                    consumers.push((previous, offset, index));
                    break;
                }
                let parent = self.constraints[ancestor].parent;
                if parent == ancestor {
                    break;
                }
                ancestor = parent;
            }
            if index + 1 == runs.len() {
                break;
            }
            // Only the latest checkpoint at each tip can cover a later run.
            earliest = earliest.min(tip.index());
            earlier.insert(tip, (index, 0));
            for (offset, update) in run.updates.iter().enumerate() {
                earlier.insert(update.pending_reachability, (index, offset + 1));
            }
        }
        consumers.sort_unstable_by(|a, b| b.cmp(a));
        RunCoverage {
            changes: (0..runs.len()).map(|_| None).collect(),
            consumers,
        }
    }
}

/// Places whose contribution to an exception handler is already present in an earlier checkpoint.
#[derive(Default)]
struct CheckpointCoverage {
    symbols: BitVec,
    members: BitVec,
}

impl CheckpointCoverage {
    fn between(earlier: &FlowSnapshot, incoming: &FlowSnapshot) -> Self {
        Self {
            symbols: covered_places(&earlier.symbol_states, &incoming.symbol_states),
            members: covered_places(&earlier.member_states, &incoming.member_states),
        }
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

/// Ordinary joins can consume their input. Exception joins borrow the checkpoint
/// because subsequent updates need the original state, including its shared places.
pub(super) enum MergePlaces<'a, I: Idx> {
    Branch(std::vec::IntoIter<PendingPlaceState>),
    Checkpoint(CheckpointPlaces<'a, I>),
}

pub(super) struct CheckpointPlaces<'a, I: Idx> {
    states: &'a IndexSlice<I, PendingPlaceState>,
    // None disables coverage. An empty slice means every place is covered.
    changed: Option<&'a [I]>,
    same_tip: bool,
}

impl<'a, I: Idx> CheckpointPlaces<'a, I> {
    /// Find the next place that needs merging and whether an earlier checkpoint
    /// already contributed it. A missing incoming state means the place was undefined.
    /// Shared places need neither a coverage check nor a clone of the incoming state.
    pub(super) fn next_distinct(
        &mut self,
        current: &IndexSlice<I, PendingPlaceState>,
        next: usize,
        can_use_coverage: bool,
    ) -> Option<(I, Option<&'a PendingPlaceState>, bool)> {
        // At the same tip, unchanged places have no gates to apply.
        if can_use_coverage
            && self.same_tip
            && let Some(changed) = &mut self.changed
        {
            while let Some((&id, rest)) = changed.split_first() {
                *changed = rest;
                let incoming = &self.states[id];
                if !current[id].shares_state_with(incoming) {
                    return Some((id, Some(incoming), false));
                }
            }
            return None;
        }

        // After a branch, even a covered place may need to resume at a different join.
        for (index, current) in current.iter().enumerate().skip(next) {
            let id = I::new(index);
            let incoming = self.states.get(id);
            if incoming.is_some_and(|other| current.shares_state_with(other)) {
                continue;
            }
            let covered = can_use_coverage
                && self.changed.as_mut().is_some_and(|changed| {
                    while changed.first().is_some_and(|place| place.index() < index) {
                        *changed = &changed[1..];
                    }
                    changed.first() != Some(&id)
                });
            return Some((id, incoming, covered));
        }
        None
    }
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
