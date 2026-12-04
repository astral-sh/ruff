use std::rc::Rc;

use ruff_index::{Idx, IndexSlice, IndexVec};
use rustc_hash::FxHashMap;
use smallvec::SmallVec;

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

/// A full checkpoint starts a run. On the same path, later checkpoints can store
/// just the places touched since the previous one. Writing one field at a time
/// then takes linear space. Rebinding their owner can invalidate all the fields
/// at once, in which case a new full checkpoint is cheaper.
#[derive(Debug, Default)]
pub(crate) struct ExceptionCheckpoints(Vec<CheckpointRun>);

#[derive(Debug)]
struct CheckpointRun {
    first: FlowSnapshot,
    updates: Vec<CheckpointUpdate>,
    last: Revision,
}

#[derive(Clone, Debug)]
struct CheckpointUpdate {
    state: ExceptionCheckpointSnapshot,
    places: Rc<[(ScopedPlaceId, PendingPlaceState)]>,
}

/// The predecessor identifies which handlers can use the changes. An enclosing
/// handler can miss a checkpoint consumed by a bare handler or an intervening finally.
#[derive(Debug)]
pub(super) struct CheckpointChanges {
    since: Revision,
    symbols: Vec<ScopedSymbolId>,
    members: Vec<ScopedMemberId>,
}

impl CheckpointChanges {
    pub(super) fn touch(log: &mut Option<Box<Self>>, place: ScopedPlaceId, place_count: usize) {
        Self::record(log, place_count, |changes| match place {
            ScopedPlaceId::Symbol(id) => changes.symbols.push(id),
            ScopedPlaceId::Member(id) => changes.members.push(id),
        });
    }

    pub(super) fn touch_members(
        log: &mut Option<Box<Self>>,
        members: &[ScopedMemberId],
        place_count: usize,
    ) {
        Self::record(log, place_count, |changes| {
            changes.members.extend_from_slice(members);
        });
    }

    fn record(log: &mut Option<Box<Self>>, place_count: usize, append: impl FnOnce(&mut Self)) {
        let Some(changes) = log else {
            return;
        };
        append(changes);
        // Repeated reads or invalidations can fill the log before the next
        // checkpoint. At this size a temporary flag per place lets us discard
        // duplicates in linear time. Only the checkpoint needs the IDs sorted.
        if changes.symbols.len() + changes.members.len() >= place_count {
            let mut seen = vec![false; place_count];
            changes
                .symbols
                .retain(|id| !std::mem::replace(&mut seen[id.index()], true));
            seen.fill(false);
            changes
                .members
                .retain(|id| !std::mem::replace(&mut seen[id.index()], true));
            if !changes.is_sparse(place_count) {
                *log = None;
            }
        }
    }

    /// Deduplicate in replay order and check whether to store a sparse update.
    fn compact(&mut self, place_count: usize) -> bool {
        self.symbols.sort_unstable();
        self.symbols.dedup();
        self.members.sort_unstable();
        self.members.dedup();
        self.is_sparse(place_count)
    }

    fn is_sparse(&self, place_count: usize) -> bool {
        // A sparse entry also stores the place ID. Prefer a full checkpoint
        // when the entries would cost as much as copying both place tables.
        let touched = self.symbols.len() + self.members.len();
        touched == 0
            || touched * size_of::<(ScopedPlaceId, PendingPlaceState)>()
                < place_count * size_of::<PendingPlaceState>()
    }
}

pub(crate) struct Checkpoint {
    revision: Revision,
    update: Option<(Revision, CheckpointUpdate)>,
}

impl UseDefMapBuilder<'_> {
    /// Capture the changes once per exception point, even when several handlers
    /// receive it. A new gate, restore or merge clears the change log because
    /// updates inherit the first checkpoint's reachability and pending constraints.
    pub(crate) fn take_checkpoint(&mut self) -> Checkpoint {
        let revision = self.checkpoint_state.fresh_revision();
        let place_count = self.places.symbols.len() + self.places.members.len();
        let update = if let Some(changes) = &mut self.places.changes
            && changes.compact(place_count)
        {
            // Replay symbols, then members, in ID order. This preserves the order in
            // which a full merge allocates constraints, including at the arena limits.
            let symbols = changes
                .symbols
                .drain(..)
                .map(|id| (ScopedPlaceId::Symbol(id), self.places.symbols[id].clone()));
            let members = changes
                .members
                .drain(..)
                .map(|id| (ScopedPlaceId::Member(id), self.places.members[id].clone()));
            let previous = std::mem::replace(&mut changes.since, revision);
            let update = CheckpointUpdate {
                state: self.checkpoint_state.snapshot(),
                places: symbols.chain(members).collect(),
            };
            Some((previous, update))
        } else {
            self.places.changes = Some(Box::new(CheckpointChanges {
                since: revision,
                symbols: Vec::new(),
                members: Vec::new(),
            }));
            None
        };
        Checkpoint { revision, update }
    }
}

impl ExceptionCheckpoints {
    pub(crate) fn push(&mut self, builder: &UseDefMapBuilder<'_>, checkpoint: &Checkpoint) {
        if let Some((previous, update)) = &checkpoint.update
            && let Some(run) = self.0.last_mut()
            && run.last == *previous
        {
            debug_assert_eq!(
                run.first.pending_reachability,
                builder.pending_reachability.current
            );
            run.updates.push(update.clone());
            run.last = checkpoint.revision;
        } else {
            self.0.push(CheckpointRun {
                first: builder.snapshot(),
                updates: Vec::new(),
                last: checkpoint.revision,
            });
        }
    }
}

impl FlowSnapshot {
    /// Reconstruct the next checkpoint and identify the places whose previous
    /// contribution no longer covers it. Reads can leave the place unchanged.
    fn apply_update(
        &mut self,
        update: &CheckpointUpdate,
        symbols: &mut Vec<ScopedSymbolId>,
        members: &mut Vec<ScopedMemberId>,
    ) {
        fn apply<I: Idx>(
            states: &mut IndexVec<I, PendingPlaceState>,
            changed: &mut Vec<I>,
            id: I,
            state: PendingPlaceState,
        ) {
            if let Some(old) = states.get_mut(id) {
                if old.shares_state_with(&state) {
                    return;
                }
                *old = state;
            } else {
                let added = states.push(state);
                debug_assert_eq!(added, id);
            }
            changed.push(id);
        }

        self.checkpoint_state = update.state;
        symbols.clear();
        members.clear();
        for (place, state) in update.places.iter().cloned() {
            match place {
                ScopedPlaceId::Symbol(id) => apply(&mut self.symbol_states, symbols, id, state),
                ScopedPlaceId::Member(id) => apply(&mut self.member_states, members, id, state),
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
        let mut coverage = if checkpoints.0.len() > 1 && self.can_cover_checkpoints() {
            self.pending_reachability
                .checkpoint_coverage(&checkpoints.0)
        } else {
            Vec::new()
        };
        let mut runs = checkpoints.0.into_iter();
        let mut first = runs.next()?;
        if runs.as_slice().is_empty() && first.updates.is_empty() {
            return Some(self.restore(first.first));
        }

        // If only the next run can use the first checkpoint, move its places
        // into the accumulator to avoid copying them on mutation. Any covered
        // place present in that next run still shares its state with the
        // accumulator and will be skipped. The empty tables retain coverage
        // for places missing from both checkpoints.
        let initial = if first.updates.is_empty()
            && coverage
                .first()
                .is_none_or(|run| matches!(run.consumers.as_slice(), [] | [1]))
        {
            FlowSnapshot {
                symbol_states: std::mem::take(&mut first.first.symbol_states),
                member_states: std::mem::take(&mut first.first.member_states),
                ..first.first
            }
        } else {
            // Updates and later sibling runs still need the original states.
            first.first.clone()
        };
        let normal_exit = self.restore(initial);
        let mut symbols = Vec::new();
        let mut members = Vec::new();
        for (index, run) in std::iter::once(first).chain(runs).enumerate() {
            let mut snapshot = run.first;
            let tip = snapshot.pending_reachability;
            if index > 0 {
                let previous = coverage.get_mut(index).and_then(|run| run.previous.take());
                let branch = self.start_merge(&snapshot);
                self.finish_merge(
                    branch,
                    snapshot.checkpoint_flow,
                    MergePlaces::checkpoint(
                        &snapshot.symbol_states,
                        previous.as_ref().map(|s| &*s.symbol_states),
                    ),
                    MergePlaces::checkpoint(
                        &snapshot.member_states,
                        previous.as_ref().map(|s| &*s.member_states),
                    ),
                );
            }
            for update in run.updates {
                snapshot.apply_update(&update, &mut symbols, &mut members);
                let branch = self.start_merge(&snapshot);
                // A dense checkpoint can start another run on the same pending path.
                let same_path = branch.joined == tip;
                let allow_coverage = !self.has_finally_terminal_predicate;
                self.finish_merge(
                    branch,
                    snapshot.checkpoint_flow,
                    MergePlaces::update(
                        &snapshot.symbol_states,
                        &symbols,
                        same_path,
                        allow_coverage,
                    ),
                    MergePlaces::update(
                        &snapshot.member_states,
                        &members,
                        same_path,
                        allow_coverage,
                    ),
                );
            }
            // Once either arena fills, no later run can use a saved snapshot.
            if !self.can_cover_checkpoints() {
                coverage.clear();
            } else if let Some(current) = coverage.get_mut(index)
                && !current.consumers.is_empty()
            {
                let snapshot = Rc::new(snapshot);
                for next in std::mem::take(&mut current.consumers) {
                    coverage[next].previous = Some(Rc::clone(&snapshot));
                }
            }
        }
        Some(normal_exit)
    }

    fn can_cover_checkpoints(&self) -> bool {
        !self.has_finally_terminal_predicate
            && !self.reachability_constraints.is_saturated()
            && !self.narrowing_constraints.is_saturated()
    }
}

/// Only the runs that will compare against a snapshot hold a reference to it.
/// On a linear path this releases each snapshot at the next run. Sibling paths
/// can still refer back to the same ancestor.
#[derive(Default)]
struct RunCoverage {
    previous: Option<Rc<FlowSnapshot>>,
    consumers: SmallVec<[usize; 1]>,
}

impl PendingReachability {
    /// Along one path, intervening conditions and calls can only restrict the visibility
    /// of an unchanged binding. Find the nearest earlier checkpoint on that path.
    fn checkpoint_coverage(&self, runs: &[CheckpointRun]) -> Vec<RunCoverage> {
        let mut coverage = Vec::<RunCoverage>::with_capacity(runs.len());
        let mut earlier = FxHashMap::<PendingReachabilityId, usize>::default();
        let mut earliest = usize::MAX;
        for (index, run) in runs.iter().enumerate() {
            let tip = run.first.pending_reachability;
            // Parents have smaller IDs. Stop before walking the prefix that predates
            // every checkpoint in this handler.
            let mut ancestor = tip;
            while ancestor.index() >= earliest {
                if let Some(&previous) = earlier.get(&ancestor) {
                    coverage[previous].consumers.push(index);
                    break;
                }
                let parent = self.constraints[ancestor].parent;
                if parent == ancestor {
                    break;
                }
                ancestor = parent;
            }
            // A dense update can start another run at the same tip. Only the latest
            // run at that tip can cover a subsequent checkpoint.
            coverage.push(RunCoverage::default());
            earliest = earliest.min(tip.index());
            earlier.insert(tip, index);
        }
        coverage
    }
}

/// Ordinary joins can consume their input. Exception joins borrow the checkpoint
/// because subsequent updates need the original state, including its shared places.
pub(super) enum MergePlaces<'a, I: Idx> {
    Branch(std::vec::IntoIter<PendingPlaceState>),
    Checkpoint(CheckpointPlaces<'a, I>),
}

pub(super) enum CheckpointPlaces<'a, I: Idx> {
    Full {
        states: &'a IndexSlice<I, PendingPlaceState>,
        previous: Option<&'a IndexSlice<I, PendingPlaceState>>,
    },
    Update {
        states: &'a IndexSlice<I, PendingPlaceState>,
        changed: &'a [I],
        same_path: bool,
    },
}

impl<'a, I: Idx> MergePlaces<'a, I> {
    fn checkpoint(
        states: &'a IndexSlice<I, PendingPlaceState>,
        previous: Option<&'a IndexSlice<I, PendingPlaceState>>,
    ) -> Self {
        Self::Checkpoint(CheckpointPlaces::Full { states, previous })
    }

    fn update(
        states: &'a IndexSlice<I, PendingPlaceState>,
        changed: &'a [I],
        same_path: bool,
        allow_coverage: bool,
    ) -> Self {
        if allow_coverage {
            Self::Checkpoint(CheckpointPlaces::Update {
                states,
                changed,
                same_path,
            })
        } else {
            Self::checkpoint(states, None)
        }
    }
}

impl<'a, I: Idx> CheckpointPlaces<'a, I> {
    /// Find the next place that needs merging and whether an earlier checkpoint
    /// already contributed it. A missing incoming state means the place was undefined.
    /// Shared places need neither a coverage check nor a clone of the incoming state.
    pub(super) fn next_distinct(
        &mut self,
        current: &IndexSlice<I, PendingPlaceState>,
        mut next: usize,
        can_use_coverage: bool,
    ) -> Option<(I, Option<&'a PendingPlaceState>, bool)> {
        match self {
            Self::Full { states, previous } => {
                for (index, current) in current.iter().enumerate().skip(next) {
                    let id = I::new(index);
                    let incoming = states.get(id);
                    if incoming.is_some_and(|other| current.shares_state_with(other)) {
                        continue;
                    }
                    // Place tables only grow. An absent place was undefined at both checkpoints.
                    let covered = can_use_coverage
                        && previous.is_some_and(|previous| {
                            incoming.is_none_or(|state| {
                                previous
                                    .get(id)
                                    .is_some_and(|old| state.shares_state_with(old))
                            })
                        });
                    return Some((id, incoming, covered));
                }
                None
            }
            Self::Update {
                states,
                changed,
                same_path,
            } => {
                while next < current.len() {
                    // On the same pending path, unchanged places have no gates to apply.
                    // After a branch, even a covered place may need to resume at a different join.
                    let id = if can_use_coverage && *same_path {
                        *changed.first()?
                    } else {
                        I::new(next)
                    };
                    let covered = if changed.first() == Some(&id) {
                        *changed = &changed[1..];
                        false
                    } else {
                        can_use_coverage
                    };
                    let incoming = states.get(id);
                    if incoming.is_some_and(|other| current[id].shares_state_with(other)) {
                        next = id.index() + 1;
                        continue;
                    }
                    return Some((id, incoming, covered));
                }
                None
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scope::ScopeKind;

    const FLOW: Option<ScopedReachabilityConstraintId> =
        Some(ScopedReachabilityConstraintId::AMBIGUOUS);

    #[test]
    fn sibling_runs_share_the_latest_checkpoint_at_the_fork() {
        let mut builder = UseDefMapBuilder::new(ScopeKind::Function);
        let mut checkpoints = ExceptionCheckpoints::default();
        let mut record = |builder: &mut UseDefMapBuilder<'_>| {
            let checkpoint = builder.take_checkpoint();
            checkpoints.push(builder, &checkpoint);
        };

        record(&mut builder);
        let fork = builder.snapshot();
        builder.restore(fork.clone());
        record(&mut builder);
        builder.record_reachability_constraint(ScopedReachabilityConstraintId::AMBIGUOUS);
        record(&mut builder);
        builder.restore(fork);
        builder.record_reachability_constraint(ScopedReachabilityConstraintId::AMBIGUOUS);
        record(&mut builder);

        let coverage = builder
            .pending_reachability
            .checkpoint_coverage(&checkpoints.0);
        assert_eq!(coverage[0].consumers.as_slice(), [1]);
        assert_eq!(coverage[1].consumers.as_slice(), [2, 3]);
        assert!(coverage[2].consumers.is_empty());
        assert!(coverage[3].consumers.is_empty());
    }

    #[test]
    fn sparse_updates_resume_after_a_full_checkpoint() {
        let mut builder = UseDefMapBuilder::new(ScopeKind::Function);
        let mut checkpoints = ExceptionCheckpoints::default();
        for i in 0..8 {
            builder.add_place(ScopedSymbolId::new(i).into());
        }
        let first = builder.take_checkpoint();
        checkpoints.push(&builder, &first);

        // Touch a member before a symbol. Replay must follow the full merge's ID order.
        let member = ScopedMemberId::new(0).into();
        let symbol = ScopedSymbolId::new(8).into();
        builder.add_place(member);
        builder.add_place(symbol);
        let sparse = builder.take_checkpoint();
        checkpoints.push(&builder, &sparse);

        // Most places change, then only one does. Neither checkpoint changes paths.
        for i in 1..32 {
            builder.add_place(ScopedMemberId::new(i).into());
        }
        let dense = builder.take_checkpoint();
        checkpoints.push(&builder, &dense);
        builder.add_place(ScopedMemberId::new(32).into());
        let sparse = builder.take_checkpoint();
        checkpoints.push(&builder, &sparse);

        assert_eq!(checkpoints.0.len(), 2);
        let first = &checkpoints.0[0];
        let second = &checkpoints.0[1];
        assert_eq!(first.updates.len(), 1);
        assert_eq!(first.updates[0].places.len(), 2);
        assert_eq!(first.updates[0].places[0].0, symbol);
        assert_eq!(first.updates[0].places[1].0, member);
        assert_eq!(second.first.member_states.len(), 32);
        assert_eq!(second.updates.len(), 1);
        assert_eq!(second.updates[0].places.len(), 1);
        assert!(builder.merge_exception_checkpoints(checkpoints).is_some());
    }

    #[test]
    fn repeated_invalidations_stay_sparse_and_ordered() {
        let mut builder = UseDefMapBuilder::new(ScopeKind::Function);
        let symbol = ScopedSymbolId::new(0).into();
        builder.add_place(symbol);
        for i in 0..8 {
            builder.add_place(ScopedMemberId::new(i).into());
        }
        let first = builder.take_checkpoint();

        // Touch enough places to compact the log several times, but only change
        // four distinct places. The checkpoint must capture their latest states.
        let [a, b, c] = [1, 3, 5].map(ScopedMemberId::new);
        for _ in 0..10 {
            builder.delete_associated_bindings(&[b, c]);
            builder.delete_binding(symbol);
            builder.delete_associated_bindings(&[a, b]);
        }
        let (previous, update) = builder.take_checkpoint().update.unwrap();
        assert_eq!(previous, first.revision);
        let expected = [symbol, a.into(), b.into(), c.into()];
        assert_eq!(update.places.len(), expected.len());
        for ((place, state), expected) in update.places.iter().zip(expected) {
            assert_eq!(*place, expected);
            assert!(state.shares_state_with(&builder.places[*place]));
        }
        assert!(
            builder
                .take_checkpoint()
                .update
                .unwrap()
                .1
                .places
                .is_empty()
        );
    }

    #[test]
    fn full_checkpoint_skips_shared_places_but_visits_missing_ones() {
        let mut builder = UseDefMapBuilder::new(ScopeKind::Function);
        for i in 0..3 {
            builder.add_place(ScopedSymbolId::new(i).into());
        }
        let snapshot = builder.snapshot();
        let changed = ScopedSymbolId::new(1);
        let added = ScopedSymbolId::new(3);
        builder.delete_binding(changed.into());
        builder.add_place(added.into());

        let mut places = CheckpointPlaces::Full {
            states: &snapshot.symbol_states,
            previous: Some(&snapshot.symbol_states),
        };
        let current = &builder.places.symbols;
        let (id, state, covered) = places.next_distinct(current, 0, true).unwrap();
        assert_eq!(id, changed);
        assert!(state.is_some() && covered);
        let (id, state, covered) = places.next_distinct(current, 2, false).unwrap();
        assert_eq!(id, added);
        assert!(state.is_none() && !covered);
    }

    #[test]
    fn losing_coverage_mid_update_resumes_at_the_next_place() {
        let mut builder = UseDefMapBuilder::new(ScopeKind::Function);
        for i in 0..5 {
            builder.add_place(ScopedSymbolId::new(i).into());
        }
        let mut current = UseDefMapBuilder::new(ScopeKind::Function);
        for i in 0..6 {
            current.add_place(ScopedSymbolId::new(i).into());
        }
        // The first changed ID is still shared with the destination. Skipping it
        // must also advance the cursor through the changed IDs.
        let shared = ScopedSymbolId::new(0);
        current.places.symbols[shared] = builder.places.symbols[shared].clone();
        let current = &current.places.symbols;
        let changed = [shared, ScopedSymbolId::new(1), ScopedSymbolId::new(4)];
        let mut places = CheckpointPlaces::Update {
            states: &builder.places.symbols,
            changed: &changed,
            same_path: true,
        };
        assert_eq!(
            places.next_distinct(current, 0, true).unwrap().0,
            changed[1]
        );

        // An arena filled while merging place 1. Even unchanged places must now
        // contribute, including places added after this checkpoint.
        for index in 2..=5 {
            let (id, state, covered) = places.next_distinct(current, index, false).unwrap();
            assert_eq!(id.index(), index);
            assert_eq!(state.is_some(), index < 5);
            assert!(!covered);
        }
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
