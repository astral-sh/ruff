//! Branch instructions refer to saved flow by index. Recording the number of
//! reads lets evaluation move the place tables on the last read and discard
//! unused states, including the outgoing state of a restore.
//!
//! If the visitor needs live flow partway through a scope, it may still hold
//! branches from the recorded prefix. Weak references let us find those branches
//! and give them their snapshots. Only the indices and read counts go into Salsa.

use std::cell::OnceCell;
use std::rc::{Rc, Weak};

use crate::use_def::{FlowSnapshot, UseDefMapBuilder};

/// Flow at a branch point. While recording, clones refer to the same saved state.
#[derive(Clone, Debug)]
pub(crate) struct Branch(BranchState);

#[derive(Clone, Debug)]
enum BranchState {
    Recorded(Rc<SavePoint>),
    Live(FlowSnapshot),
}

#[derive(Clone, Debug)]
struct SavePoint {
    id: u32,
    /// Filled if the visitor still holds this branch when it requests live flow.
    snapshot: OnceCell<Box<FlowSnapshot>>,
}

impl From<FlowSnapshot> for Branch {
    fn from(snapshot: FlowSnapshot) -> Self {
        Self(BranchState::Live(snapshot))
    }
}

impl Branch {
    /// Reads reachability after the visitor has requested live flow for this scope.
    pub(crate) fn is_always_unreachable(&self) -> bool {
        match &self.0 {
            BranchState::Live(snapshot) => snapshot.is_always_unreachable(),
            BranchState::Recorded(point) => point
                .snapshot
                .get()
                .expect("live branch")
                .is_always_unreachable(),
        }
    }

    /// Moves out the live state when this is the last reference to a promoted branch.
    pub(super) fn into_snapshot(self) -> FlowSnapshot {
        match self.0 {
            BranchState::Live(snapshot) => snapshot,
            BranchState::Recorded(point) => *Rc::unwrap_or_clone(point)
                .snapshot
                .into_inner()
                .expect("live branch"),
        }
    }
}

/// Both save and restore produce a state, numbered in visitation order.
#[derive(Clone, Copy, Debug, Eq, PartialEq, get_size2::GetSize, salsa::SalsaValue)]
pub(super) enum BranchOp {
    Save,
    Restore(u32),
    Merge(u32),
    SetIfChainStart(u32),
    ClearIfChainStart,
}

/// Tracks uses in the graph and branches still held by the visitor separately.
#[derive(Default)]
pub(super) struct BranchRecorder {
    uses: Vec<u32>,
    points: Vec<Weak<SavePoint>>,
}

impl BranchRecorder {
    fn save(&mut self) -> Branch {
        let point = Rc::new(SavePoint {
            id: u32::try_from(self.uses.len()).expect("too many branch points"),
            snapshot: OnceCell::new(),
        });
        self.uses.push(0);
        self.points.push(Rc::downgrade(&point));
        Branch(BranchState::Recorded(point))
    }

    fn record_use(&mut self, branch: Branch) -> u32 {
        let BranchState::Recorded(point) = branch.0 else {
            unreachable!("live branch during recording")
        };
        self.uses[point.id as usize] += 1;
        point.id
    }

    pub(super) fn snapshot(&mut self) -> (BranchOp, Branch) {
        (BranchOp::Save, self.save())
    }

    pub(super) fn restore(&mut self, branch: Branch) -> (BranchOp, Branch) {
        (BranchOp::Restore(self.record_use(branch)), self.save())
    }

    pub(super) fn merge(&mut self, branch: Branch) -> BranchOp {
        BranchOp::Merge(self.record_use(branch))
    }

    pub(super) fn set_if_chain_start(&mut self, branch: Option<Branch>) -> BranchOp {
        match branch {
            Some(branch) => BranchOp::SetIfChainStart(self.record_use(branch)),
            None => BranchOp::ClearIfChainStart,
        }
    }

    pub(super) fn finish(self) -> Box<[u32]> {
        self.uses.into_boxed_slice()
    }

    /// Reserves one additional use for each state still needed by the visitor.
    pub(super) fn replay(&self) -> BranchReplay {
        let mut replay = BranchReplay::new(&self.uses);
        for (point, uses) in self.points.iter().zip(&mut replay.uses) {
            if point.strong_count() > 0 {
                *uses += 1;
            }
        }
        replay
    }

    /// Hands the remaining saved states to the visitor after replaying a partial graph.
    pub(super) fn promote(&self, replay: BranchReplay) {
        for (point, snapshot) in self.points.iter().zip(replay.snapshots) {
            if let Some(point) = point.upgrade() {
                point
                    .snapshot
                    .set(snapshot.expect("reserved branch"))
                    .expect("branch promoted twice");
            }
        }
    }
}

/// Moves saved states on their last use and skips snapshots the visitor discarded.
pub(super) struct BranchReplay {
    uses: Vec<u32>,
    snapshots: Vec<Option<Box<FlowSnapshot>>>,
}

impl BranchReplay {
    pub(super) fn new(uses: &[u32]) -> Self {
        Self {
            uses: uses.to_vec(),
            snapshots: Vec::with_capacity(uses.len()),
        }
    }

    fn save(&mut self, snapshot: impl FnOnce() -> FlowSnapshot) {
        let used = self.uses[self.snapshots.len()] > 0;
        self.snapshots.push(used.then(|| Box::new(snapshot())));
    }

    fn take(&mut self, id: u32) -> FlowSnapshot {
        let uses = &mut self.uses[id as usize];
        *uses -= 1;
        let snapshot = &mut self.snapshots[id as usize];
        if *uses == 0 {
            *snapshot.take().expect("saved branch")
        } else {
            snapshot.as_deref().expect("saved branch").clone()
        }
    }

    pub(super) fn apply(&mut self, op: BranchOp, builder: &mut UseDefMapBuilder<'_>) {
        match op {
            BranchOp::Save => self.save(|| builder.snapshot()),
            BranchOp::Restore(id) => {
                let previous = builder.restore(self.take(id));
                self.save(|| previous);
            }
            BranchOp::Merge(id) => builder.merge(self.take(id)),
            BranchOp::SetIfChainStart(id) => builder.set_if_chain_start(Some(self.take(id))),
            BranchOp::ClearIfChainStart => builder.set_if_chain_start(None),
        }
    }
}
