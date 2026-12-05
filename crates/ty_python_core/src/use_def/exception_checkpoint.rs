use std::borrow::Cow;
use std::mem::swap;

use bitvec::prelude::BitVec;
use ruff_index::{Idx, IndexSlice, IndexVec};
use rustc_hash::FxHashMap;

use super::{
    FlowSnapshot, PendingPlaceState, PendingReachability, PendingReachabilityId, UseDefMapBuilder,
};
use crate::place::ScopedPlaceId;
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

/// Each handler records its own sequence of checkpoints. A bare handler or
/// intervening finally can prevent an enclosing handler from seeing a checkpoint.
#[derive(Debug, Default)]
pub(crate) struct ExceptionCheckpoints {
    runs: Vec<CheckpointRun>,
    revision: Revision,
    /// Highest pending reachability ID recorded by this handler.
    highest_tip: usize,
    // Lengths of the first checkpoint in the active run.
    initial_symbols: usize,
    initial_members: usize,
}

/// Keep changes since the preceding checkpoint along one path. A guard such
/// as `if err: raise ValueError(err)` can also record one checkpoint on a
/// side branch. Store both arms as updates from the checkpoint at the fork.
///
/// During capture, the snapshot holds the latest checkpoint on the current
/// path. Updates on that path save the values they replaced. We undo a side
/// branch when we return to the fork, and the remaining updates in reverse
/// order when the run ends. This leaves the first checkpoint in the snapshot
/// and the values needed to replay every checkpoint in the updates.
#[derive(Debug)]
struct CheckpointRun {
    snapshot: FlowSnapshot,
    updates: Vec<CheckpointUpdate>,
}

#[derive(Debug)]
enum UpdateKind {
    InPlace,
    AddsPlaces,
    /// Already undone during capture. Undo it after replaying this checkpoint too.
    SideBranch,
}

#[derive(Debug)]
struct CheckpointUpdate {
    kind: UpdateKind,
    state: ExceptionCheckpointSnapshot,
    reachability: ScopedReachabilityConstraintId,
    checkpoint_flow: ScopedReachabilityConstraintId,
    pending_reachability: PendingReachabilityId,
    places: Box<[(ScopedPlaceId, PendingPlaceState)]>,
}

impl ExceptionCheckpoints {
    pub(crate) fn push(&mut self, builder: &UseDefMapBuilder<'_>) {
        let revision = builder.checkpoint_state.control_flow_revision;
        let same_path = self.revision == revision;
        self.revision = revision;
        let pending = &builder.pending_reachability;
        // Pending IDs are append-only. For a new tip, its parent is the nearest
        // possible earlier checkpoint and can cover unchanged places during replay.
        let fresh_tip = pending.current.index() > self.highest_tip;
        self.highest_tip = self.highest_tip.max(pending.current.index());
        let retained_places = if same_path {
            builder.symbol_states.len() + builder.member_states.len()
        } else {
            // Starting a run would shrink the old tables to their initial sizes.
            // Continuing replaces those tables with an update.
            self.initial_symbols + self.initial_members
        };
        if let Some(run) = self.runs.last_mut()
            && (same_path
                || (fresh_tip && run.resume_at(pending.constraints[pending.current].parent)))
            && let Some(mut update) =
                CheckpointUpdate::between(&run.snapshot, builder, retained_places)
        {
            run.snapshot.swap_update(&mut update);
            run.updates.push(update);
            return;
        }

        if let Some(previous) = self.rewind() {
            previous.symbol_states.shrink_to_fit();
            previous.member_states.shrink_to_fit();
        }
        self.initial_symbols = builder.symbol_states.len();
        self.initial_members = builder.member_states.len();
        self.runs.push(CheckpointRun {
            snapshot: builder.snapshot(),
            updates: Vec::new(),
        });
    }

    /// Rewind the active run once, when it ends, to prepare it for replay.
    fn rewind(&mut self) -> Option<&mut FlowSnapshot> {
        let run = self.runs.last_mut()?;
        for update in run.updates.iter_mut().rev() {
            if !matches!(update.kind, UpdateKind::SideBranch) {
                run.snapshot.swap_update(update);
            }
        }
        // A place added during the run has no previous value to swap back in.
        // Remove it now that its initial value is in the update that introduced it.
        run.snapshot.symbol_states.truncate(self.initial_symbols);
        run.snapshot.member_states.truncate(self.initial_members);
        Some(&mut run.snapshot)
    }
}

impl CheckpointRun {
    /// Resume at the latest checkpoint or undo a single update to recover the fork.
    fn resume_at(&mut self, parent: PendingReachabilityId) -> bool {
        if parent == self.snapshot.pending_reachability {
            return true;
        }
        if let Some(arm) = self.updates.last_mut()
            && parent == arm.pending_reachability
            && matches!(arm.kind, UpdateKind::InPlace)
        {
            // With no new places, swapping back restores the exact fork.
            self.snapshot.swap_update(arm);
            arm.kind = UpdateKind::SideBranch;
            return true;
        }
        false
    }
}

impl CheckpointUpdate {
    fn between(
        previous: &FlowSnapshot,
        current: &UseDefMapBuilder<'_>,
        retained_places: usize,
    ) -> Option<Self> {
        fn changed<'a, I: Idx + Into<ScopedPlaceId>>(
            previous: &IndexSlice<I, PendingPlaceState>,
            current: &'a IndexSlice<I, PendingPlaceState>,
            remaining: &mut usize,
            changes: &mut Vec<(ScopedPlaceId, &'a PendingPlaceState)>,
        ) -> Option<()> {
            for (index, (state, old)) in current.iter().zip(previous.iter()).enumerate() {
                if !state.shares_state_with(old) {
                    *remaining -= 1;
                    if *remaining == 0 {
                        return None;
                    }
                    changes.push((I::new(index).into(), state));
                }
            }
            for (index, state) in current.iter().enumerate().skip(previous.len()) {
                changes.push((I::new(index).into(), state));
            }
            Some(())
        }

        // Rebinding the owner of many fields can invalidate all of them. Stop
        // collecting changes as soon as a full snapshot would be just as cheap.
        // Place tables only grow, so we can count all new entries before scanning.
        let count = current.symbol_states.len() + current.member_states.len();
        let cutoff = (retained_places * size_of::<PendingPlaceState>())
            .div_ceil(size_of::<(ScopedPlaceId, PendingPlaceState)>());
        let added = count - (previous.symbol_states.len() + previous.member_states.len());
        if added >= cutoff {
            return None;
        }
        let mut remaining = cutoff - added;
        let mut changes = Vec::new();
        changed(
            &previous.symbol_states,
            &current.symbol_states,
            &mut remaining,
            &mut changes,
        )?;
        changed(
            &previous.member_states,
            &current.member_states,
            &mut remaining,
            &mut changes,
        )?;
        Some(Self {
            kind: if added == 0 {
                UpdateKind::InPlace
            } else {
                UpdateKind::AddsPlaces
            },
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
    /// Exchange the changed values between the snapshot and the update.
    fn swap_update(&mut self, update: &mut CheckpointUpdate) {
        fn apply<I: Idx>(
            states: &mut IndexVec<I, PendingPlaceState>,
            id: I,
            state: &mut PendingPlaceState,
        ) {
            if let Some(old) = states.get_mut(id) {
                swap(old, state);
            } else {
                // Keep the new value in the update for replay after the table is truncated.
                let added = states.push(state.clone());
                debug_assert_eq!(added, id);
            }
        }

        let Self {
            symbol_states,
            member_states,
            reachability,
            checkpoint_flow,
            checkpoint_state,
            pending_reachability,
        } = self;
        swap(checkpoint_state, &mut update.state);
        swap(reachability, &mut update.reachability);
        swap(checkpoint_flow, &mut update.checkpoint_flow);
        swap(pending_reachability, &mut update.pending_reachability);
        for (place, state) in &mut update.places {
            match *place {
                ScopedPlaceId::Symbol(id) => apply(symbol_states, id, state),
                ScopedPlaceId::Member(id) => apply(member_states, id, state),
            }
        }
    }
}

impl UseDefMapBuilder<'_> {
    /// Enters the exceptional path and returns the normal exit of the `try` or `with` suite.
    /// With no checkpoints, leaves the current state unchanged and returns `None`.
    pub(crate) fn merge_exception_checkpoints(
        &mut self,
        mut checkpoints: ExceptionCheckpoints,
    ) -> Option<FlowSnapshot> {
        // Keep the final run's spare capacity for replay.
        checkpoints.rewind()?;
        let run_count = checkpoints.runs.len();
        let mut coverage = if run_count > 1 && self.can_cover_checkpoints() {
            self.pending_reachability
                .checkpoint_coverage(&checkpoints.runs)
        } else {
            RunCoverage::default()
        };
        let mut runs = checkpoints.runs.into_iter();
        let mut normal_exit = None;
        while let Some(run) = runs.next() {
            let later = runs.as_slice();
            let index = run_count - later.len() - 1;
            let mut snapshot = run.snapshot;
            let mut covered = coverage.changes.get_mut(index).and_then(Option::take);
            let mut updates = run.updates.into_iter();
            let mut side_branch = None;
            let mut offset = 0;
            loop {
                if self.can_cover_checkpoints() {
                    coverage.prepare(index, offset, &snapshot, later);
                }

                let mut replay = |snapshot: Cow<'_, FlowSnapshot>| {
                    if normal_exit.is_none() {
                        normal_exit = Some(self.restore(snapshot.into_owned()));
                    } else {
                        self.merge_with_coverage(snapshot, covered.as_ref());
                    }
                };

                // Borrow the tables while another update still needs them.
                let Some(mut update) = updates.next() else {
                    replay(Cow::Owned(snapshot));
                    break;
                };
                replay(Cow::Borrowed(&snapshot));
                if let Some(mut arm) = side_branch.take() {
                    // The next update starts at the fork.
                    snapshot.swap_update(&mut arm);
                }
                snapshot.swap_update(&mut update);
                offset += 1;
                if self.can_cover_checkpoints() {
                    covered.get_or_insert_default().reset(&snapshot, &update);
                } else {
                    covered = None;
                }
                if matches!(update.kind, UpdateKind::SideBranch) {
                    side_branch = Some(update);
                }
            }
        }
        normal_exit
    }

    fn can_cover_checkpoints(&self) -> bool {
        !self.has_finally_terminal_predicate
            && !self.reachability_constraints.is_saturated()
            && !self.narrowing_constraints.is_saturated()
    }
}

impl CheckpointCoverage {
    /// The checkpoint at the source of this update covers exactly the places omitted from the update.
    fn reset(&mut self, snapshot: &FlowSnapshot, update: &CheckpointUpdate) {
        self.symbols.resize(snapshot.symbol_states.len(), true);
        self.symbols.fill(true);
        self.members.resize(snapshot.member_states.len(), true);
        self.members.fill(true);
        for (place, _) in &update.places {
            match place {
                ScopedPlaceId::Symbol(id) => self.symbols.set(id.index(), false),
                ScopedPlaceId::Member(id) => self.members.set(id.index(), false),
            }
        }
    }
}

/// Within a run the source checkpoint always covers unchanged places. A new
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
                &later[next - run - 1].snapshot,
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
            let tip = run.snapshot.pending_reachability;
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
    use crate::scope::ScopeKind;
    use crate::symbol::ScopedSymbolId;

    const FLOW: Option<ScopedReachabilityConstraintId> =
        Some(ScopedReachabilityConstraintId::AMBIGUOUS);

    #[test]
    fn sibling_update_must_fit_in_the_rewound_tables() {
        let mut builder = UseDefMapBuilder::new(ScopeKind::Function);
        let mut checkpoints = ExceptionCheckpoints::default();
        for index in 0..2 {
            builder.add_place(ScopedSymbolId::from_usize(index).into());
            checkpoints.push(&builder);
        }

        let fork = builder.snapshot();
        builder.record_reachability_constraint(ScopedReachabilityConstraintId::AMBIGUOUS);
        checkpoints.push(&builder);
        let arm = builder.restore(fork);
        builder.record_reachability_constraint(ScopedReachabilityConstraintId::AMBIGUOUS);
        builder.add_place(ScopedSymbolId::from_usize(2).into());
        checkpoints.push(&builder);

        // The indexed change fits in the two-place table at the fork. Splitting
        // the run retains just its first place and costs less.
        assert_eq!(checkpoints.runs.len(), 2);
        let previous = &checkpoints.runs[0];
        assert_eq!(previous.snapshot.symbol_states.len(), 1);
        // The arm was already undone to compare the sibling with the fork.
        // Its update still holds the values for replay after the split.
        assert_eq!(
            previous.updates[1].pending_reachability,
            arm.pending_reachability,
        );
    }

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
