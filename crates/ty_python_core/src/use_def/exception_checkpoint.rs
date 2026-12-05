use std::rc::Rc;

use bitvec::slice::BitSlice;
use bitvec::vec::BitVec;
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

/// A full checkpoint starts a run. As the path extends, later checkpoints can store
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
    reachability: ScopedReachabilityConstraintId,
    checkpoint_flow: ScopedReachabilityConstraintId,
    pending_reachability: PendingReachabilityId,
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
        // Each associated member appears once. If this invalidation alone
        // warrants a full checkpoint, skip logging and sorting its IDs.
        if !Self::is_sparse(members.len(), place_count) {
            *log = None;
            return;
        }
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
            if !Self::is_sparse(changes.symbols.len() + changes.members.len(), place_count) {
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
        Self::is_sparse(self.symbols.len() + self.members.len(), place_count)
    }

    fn is_sparse(touched: usize, place_count: usize) -> bool {
        // A sparse entry also stores the place ID. Prefer a full checkpoint
        // when the entries would cost as much as copying both place tables.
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
    /// receive it. A gate extends the current path without changing any places.
    /// Restoring or merging paths clears the log and starts a new run.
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
                reachability: self.reachability,
                checkpoint_flow: self.checkpoint_flow,
                pending_reachability: self.pending_reachability.current,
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

/// Reuse the same buffers when replaying updates.
#[derive(Default)]
struct UpdateChanges {
    symbols: Vec<ScopedSymbolId>,
    members: Vec<ScopedMemberId>,
}

/// A checkpoint can cover many sibling branches at once. Store one bit per
/// incoming place until each branch is merged, even when most places changed.
struct RunChanges {
    symbols: BitVec,
    members: BitVec,
}

impl RunChanges {
    fn compare(snapshot: &FlowSnapshot, previous: &FlowSnapshot) -> Self {
        fn compare<I: Idx>(
            states: &IndexSlice<I, PendingPlaceState>,
            previous: &IndexSlice<I, PendingPlaceState>,
        ) -> BitVec {
            // Place tables only grow. New places changed, and missing places
            // were undefined at the earlier checkpoint too.
            let mut changed = BitVec::repeat(false, states.len());
            for ((id, state), old) in states.iter_enumerated().zip(previous.iter()) {
                if !state.shares_state_with(old) {
                    changed.set(id.index(), true);
                }
            }
            changed[previous.len()..].fill(true);
            changed
        }

        Self {
            symbols: compare(&snapshot.symbol_states, &previous.symbol_states),
            members: compare(&snapshot.member_states, &previous.member_states),
        }
    }
}

impl FlowSnapshot {
    /// Reconstruct the next checkpoint and identify the places whose previous
    /// contribution no longer covers it. Reads can leave the place unchanged.
    fn apply_update(&mut self, update: &CheckpointUpdate, changed: &mut UpdateChanges) {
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
        self.reachability = update.reachability;
        self.checkpoint_flow = update.checkpoint_flow;
        self.pending_reachability = update.pending_reachability;
        changed.symbols.clear();
        changed.members.clear();
        for (place, state) in update.places.iter().cloned() {
            match place {
                ScopedPlaceId::Symbol(id) => {
                    apply(&mut self.symbol_states, &mut changed.symbols, id, state);
                }
                ScopedPlaceId::Member(id) => {
                    apply(&mut self.member_states, &mut changed.members, id, state);
                }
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
        let run_count = checkpoints.0.len();
        let mut coverage = if run_count > 1 && self.can_cover_checkpoints() {
            self.pending_reachability
                .checkpoint_coverage(&checkpoints.0)
        } else {
            CheckpointCoverage::default()
        };
        let mut runs = checkpoints.0.into_iter();
        let mut normal_exit = None;
        let mut changed = UpdateChanges::default();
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
                let masks = coverage.changes.get_mut(index).and_then(Option::take);
                self.merge_checkpoint(
                    &snapshot,
                    masks.as_ref().map(|m| PlaceChanges::Mask(&m.symbols)),
                    masks.as_ref().map(|m| PlaceChanges::Mask(&m.members)),
                );
            }
            for (offset, update) in run.updates.into_iter().enumerate() {
                snapshot.apply_update(&update, &mut changed);
                let can_cover = self.can_cover_checkpoints();
                self.merge_checkpoint(
                    &snapshot,
                    can_cover.then_some(PlaceChanges::Sparse(&changed.symbols)),
                    can_cover.then_some(PlaceChanges::Sparse(&changed.members)),
                );
                if self.can_cover_checkpoints() {
                    coverage.prepare(index, offset + 1, &snapshot, later);
                }
            }
        }
        normal_exit
    }

    fn merge_checkpoint(
        &mut self,
        snapshot: &FlowSnapshot,
        symbols: Option<PlaceChanges<'_, ScopedSymbolId>>,
        members: Option<PlaceChanges<'_, ScopedMemberId>>,
    ) {
        let branch = self.start_merge(snapshot);
        // Joining different tips creates a node newer than every checkpoint. While
        // the tips still match, every checkpoint so far has had the same tip.
        let same_tip = branch.joined == snapshot.pending_reachability;
        self.finish_merge(
            branch,
            snapshot.checkpoint_flow,
            MergePlaces::Checkpoint(CheckpointPlaces {
                states: &snapshot.symbol_states,
                changed: symbols,
                same_tip,
            }),
            MergePlaces::Checkpoint(CheckpointPlaces {
                states: &snapshot.member_states,
                changed: members,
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

/// Within a run the preceding checkpoint always covers unchanged places. A new
/// run can branch from any earlier checkpoint, including one before a call in
/// the middle of a run. Compare each branch's first checkpoint as soon as
/// replay reaches its ancestor. Keeping only the masks lets sibling
/// branches merge without forcing copies of the ancestor's place states.
#[derive(Default)]
struct CheckpointCoverage {
    changes: Vec<Option<RunChanges>>,
    // (source run, update count, destination run), in reverse replay order.
    consumers: Vec<(usize, usize, usize)>,
}

impl CheckpointCoverage {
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
            self.changes[next] = Some(RunChanges::compare(&later[next - run - 1].first, snapshot));
            self.consumers.pop();
        }
    }
}

impl PendingReachability {
    /// Along one path, intervening conditions and calls can only restrict the visibility
    /// of an unchanged binding. Find the nearest earlier checkpoint on that path.
    fn checkpoint_coverage(&self, runs: &[CheckpointRun]) -> CheckpointCoverage {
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
        CheckpointCoverage {
            changes: (0..runs.len()).map(|_| None).collect(),
            consumers,
        }
    }
}

/// Ordinary joins can consume their input. Exception joins borrow the checkpoint
/// because subsequent updates need the original state, including its shared places.
pub(super) enum MergePlaces<'a, I: Idx> {
    Branch(std::vec::IntoIter<PendingPlaceState>),
    Checkpoint(CheckpointPlaces<'a, I>),
}

enum PlaceChanges<'a, I> {
    Sparse(&'a [I]),
    Mask(&'a BitSlice),
}

pub(super) struct CheckpointPlaces<'a, I: Idx> {
    states: &'a IndexSlice<I, PendingPlaceState>,
    // None disables coverage. An empty set means every place is covered.
    changed: Option<PlaceChanges<'a, I>>,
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
            && let Some(PlaceChanges::Sparse(changed)) = &mut self.changed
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

        for (index, current) in current.iter().enumerate().skip(next) {
            let id = I::new(index);
            let incoming = self.states.get(id);
            if incoming.is_some_and(|other| current.shares_state_with(other)) {
                continue;
            }
            let covered = can_use_coverage
                && match &mut self.changed {
                    Some(PlaceChanges::Sparse(changed)) => {
                        while changed.first().is_some_and(|place| place.index() < index) {
                            *changed = &changed[1..];
                        }
                        changed.first() != Some(&id)
                    }
                    Some(PlaceChanges::Mask(mask)) => incoming.is_none() || !mask[index],
                    None => false,
                };
            // After a branch, even a covered place may need to resume at a different join.
            if self.same_tip && covered {
                continue;
            }
            return Some((id, incoming, covered));
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::predicate::ScopedPredicateId;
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

        for i in 0..8 {
            builder.add_place(ScopedSymbolId::new(i).into());
        }
        let symbol = ScopedSymbolId::new(0).into();
        record(&mut builder);
        builder.record_call_gate(ScopedPredicateId::new(0));
        builder.delete_binding(symbol);
        record(&mut builder);
        let fork = builder.snapshot();

        // Stay in the same run across a second call. Both siblings below need
        // the checkpoint at the fork, before this last change to the symbol.
        builder.record_call_gate(ScopedPredicateId::new(1));
        builder.delete_binding(symbol);
        record(&mut builder);
        for _ in 0..2 {
            builder.restore(fork.clone());
            builder.record_reachability_constraint(ScopedReachabilityConstraintId::AMBIGUOUS);
            record(&mut builder);
        }

        assert_eq!(checkpoints.0.len(), 3);
        assert_eq!(checkpoints.0[0].updates.len(), 2);
        let coverage = builder
            .pending_reachability
            .checkpoint_coverage(&checkpoints.0);
        assert_eq!(coverage.consumers, [(0, 1, 2), (0, 1, 1)]);
        assert!(builder.merge_exception_checkpoints(checkpoints).is_some());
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
        let previous = builder.snapshot();
        let shared = ScopedSymbolId::new(0);
        let covered = ScopedSymbolId::new(1);
        let added = ScopedSymbolId::new(3);
        let missing = ScopedSymbolId::new(4);
        builder.delete_binding(shared.into());
        builder.add_place(added.into());
        let snapshot = builder.snapshot();
        builder.delete_binding(covered.into());
        builder.delete_binding(added.into());
        builder.add_place(missing.into());

        let changes = RunChanges::compare(&snapshot, &previous);
        assert!(
            changes
                .symbols
                .iter_ones()
                .map(ScopedSymbolId::new)
                .eq([shared, added])
        );
        let mut places = CheckpointPlaces {
            states: &snapshot.symbol_states,
            changed: Some(PlaceChanges::Mask(&changes.symbols)),
            same_tip: false,
        };

        // The first change is still shared with the destination. Skip it, then
        // distinguish the place covered by the previous checkpoint from the new one.
        let current = &builder.places.symbols;
        let (id, state, is_covered) = places.next_distinct(current, 0, true).unwrap();
        assert_eq!(id, covered);
        assert!(state.is_some() && is_covered);
        let (id, state, is_covered) = places.next_distinct(current, 2, true).unwrap();
        assert_eq!(id, added);
        assert!(state.is_some() && !is_covered);
        let (id, state, is_covered) = places.next_distinct(current, 4, true).unwrap();
        assert_eq!(id, missing);
        assert!(state.is_none() && is_covered);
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
        let mut places = CheckpointPlaces {
            states: &builder.places.symbols,
            changed: Some(PlaceChanges::Sparse(&changed)),
            same_tip: true,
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
