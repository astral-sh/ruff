//! The lexical pass allocates stable IDs and records a control-flow graph for
//! each scope. Edges are expressed as saves, restores and joins in evaluation
//! order. Only evaluating the graph needs live bindings and constraint tables.
//!
//! Some lexical decisions themselves depend on flow, e.g. whether a name load
//! can raise inside a try suite. Such a read evaluates the graph so far and the
//! visitor continues on the resulting state. No other scope has to switch modes.

use std::cell::OnceCell;
use std::sync::Arc;

use ruff_index::{Idx, newtype_index};
use ruff_python_ast::NodeIndex;
use ruff_text_size::TextRange;
use rustc_hash::FxHashSet;
use smallvec::SmallVec;

use crate::ast_ids::ScopedUseId;
use crate::definition::{Definition, DefinitionCategory};
use crate::member::ScopedMemberId;
use crate::place::{PlaceExprRef, ScopedPlaceId};
use crate::predicate::{Predicate, PredicateOrLiteral, ScopedPredicateId};
use crate::reachability_constraints::ScopedReachabilityConstraintId;
use crate::scope::ScopeKind;
use crate::symbol::ScopedSymbolId;
use crate::use_def::{
    BindingKind, DeferredParameters, FutureDefinitions, ImportedQualifierAction,
    PreviousDefinitions, ScopedEnclosingSnapshotId, StubParameter, UseDefMapBuilder,
    UseDefMapInterner,
};
use crate::{LoopHeader, LoopHeaderId, PossiblyNarrowedPlaces, ScopedDefinitionId, UseDefMap};

mod branch;
pub(crate) use branch::Branch;
use branch::{BranchOp, BranchRecorder, BranchReplay};

/// Flow inputs shared by the file and the scope query.
#[derive(Debug, Clone, PartialEq, Eq, get_size2::GetSize, salsa::SalsaValue)]
pub(crate) enum ScopeFlow<'db> {
    Deferred(Arc<Graph<'db>>),
    Parameters(Arc<DeferredParameters<'db>>),
    Ready(Arc<UseDefMap<'db>>),
}

impl<'db> ScopeFlow<'db> {
    /// Build the scope's map without revisiting the AST or allocating new tracked IDs.
    pub(crate) fn materialize(&self) -> Arc<UseDefMap<'db>> {
        match self {
            Self::Ready(map) => Arc::clone(map),
            Self::Parameters(parameters) => Arc::new(parameters.materialize()),
            Self::Deferred(graph) => {
                let mut branches = BranchReplay::new(&graph.branch_uses);
                let state = graph.evaluate(&mut branches);
                Arc::new(state.map.finish(&mut UseDefMapInterner::default()))
            }
        }
    }
}

/// The same test may gate several paths. Create its atom at the original
/// evaluation point, even if the constraint arena subsequently saturates.
#[newtype_index]
#[derive(get_size2::GetSize)]
pub(crate) struct TestId;

/// Bindings visible when a nested scope first references a name.
#[newtype_index]
#[derive(get_size2::GetSize)]
pub(crate) struct CaptureId;

#[derive(Debug, Clone, Copy, PartialEq, Eq, get_size2::GetSize)]
enum Op {
    Branch(BranchOp),
    Place(ScopedPlaceId),
    Use(ScopedPlaceId),
    MultiUse(u32),
    Delete(ScopedPlaceId),
    Bind(
        ScopedPlaceId,
        PreviousDefinitions,
        FutureDefinitions,
        ImportedQualifierAction,
        BindingKind,
    ),
    Declare(ScopedPlaceId),
    Combined(ScopedPlaceId, DefinitionCategory),
    Narrow(ScopedPredicateId, bool, u32),
    Atom(ScopedPredicateId),
    Test(TestId, bool),
    Call(ScopedPredicateId),
    Reach(ScopedReachabilityConstraintId),
    Range(TextRange, bool),
    BooleanTest(NodeIndex),
    Enclose(ScopedPlaceId, bool, bool, bool),
    UpdateEnclosing(ScopedEnclosingSnapshotId, ScopedSymbolId),
    Capture(ScopedSymbolId),
    UseCapture(CaptureId),
    UseDefinition(ScopedDefinitionId),
    Loop,
    LoopBack(LoopHeaderId, ScopedDefinitionId, u32),
}

/// Most operations address a single scope-local slot. Store these in two
/// bytes. A wide marker consumes the next full operation, so large IDs and
/// uncommon operations need no special handling in the evaluator.
#[derive(Debug, Clone, Copy, PartialEq, Eq, get_size2::GetSize)]
enum Step {
    Symbol(u8),
    Member(u8),
    ReadSymbol(u8),
    ReadMember(u8),
    Capture(u8),
    UseCapture(u8),
    Save,
    Restore(u8),
    Merge(u8),
    Wide,
}

impl Step {
    fn compact(op: Op) -> Option<Self> {
        Some(match op {
            Op::Place(ScopedPlaceId::Symbol(id)) => Self::Symbol(id.as_u32().try_into().ok()?),
            Op::Place(ScopedPlaceId::Member(id)) => Self::Member(id.as_u32().try_into().ok()?),
            Op::Use(ScopedPlaceId::Symbol(id)) => Self::ReadSymbol(id.as_u32().try_into().ok()?),
            Op::Use(ScopedPlaceId::Member(id)) => Self::ReadMember(id.as_u32().try_into().ok()?),
            Op::Capture(id) => Self::Capture(id.as_u32().try_into().ok()?),
            Op::UseCapture(id) => Self::UseCapture(id.as_u32().try_into().ok()?),
            Op::Branch(BranchOp::Save) => Self::Save,
            Op::Branch(BranchOp::Restore(id)) => Self::Restore(id.try_into().ok()?),
            Op::Branch(BranchOp::Merge(id)) => Self::Merge(id.try_into().ok()?),
            _ => return None,
        })
    }

    fn expand(self, wide: &mut std::slice::Iter<'_, Op>) -> Op {
        match self {
            Self::Symbol(id) => Op::Place(ScopedSymbolId::from_u32(id.into()).into()),
            Self::Member(id) => Op::Place(ScopedMemberId::from_u32(id.into()).into()),
            Self::ReadSymbol(id) => Op::Use(ScopedSymbolId::from_u32(id.into()).into()),
            Self::ReadMember(id) => Op::Use(ScopedMemberId::from_u32(id.into()).into()),
            Self::Capture(id) => Op::Capture(ScopedSymbolId::from_u32(id.into())),
            Self::UseCapture(id) => Op::UseCapture(CaptureId::from_u32(id.into())),
            Self::Save => Op::Branch(BranchOp::Save),
            Self::Restore(id) => Op::Branch(BranchOp::Restore(id.into())),
            Self::Merge(id) => Op::Branch(BranchOp::Merge(id.into())),
            Self::Wide => *wide.next().expect("wide operation"),
        }
    }
}

/// Keep variable-length operands and tracked handles out of the common
/// instruction. Definitions and place lists are consumed in source-walk order.
#[derive(Debug, PartialEq, Eq, get_size2::GetSize, salsa::SalsaValue)]
pub(crate) struct Graph<'db> {
    kind: ScopeKind,
    steps: Vec<Step>,
    wide: Vec<Op>,
    definitions: Vec<Definition<'db>>,
    predicates: Vec<Predicate<'db>>,
    places: Vec<ScopedPlaceId>,
    branch_uses: Box<[u32]>,
}

impl<'db> Graph<'db> {
    fn push(&mut self, op: Op) {
        let step = Step::compact(op).unwrap_or_else(|| {
            self.wide.push(op);
            Step::Wide
        });
        self.steps.push(step);
    }

    /// Apply the operations in lexical visitation order. Predicates have
    /// scope-local IDs and can be installed before any of their atoms are used.
    fn evaluate(&self, branches: &mut BranchReplay) -> Evaluation<'db> {
        let mut state = Evaluation {
            map: Box::new(UseDefMapBuilder::new(self.kind)),
            tests: Vec::new(),
            captures: Vec::new(),
        };
        for &predicate in &self.predicates {
            state
                .map
                .add_predicate(PredicateOrLiteral::Predicate(predicate));
        }
        let mut definitions = self.definitions.iter().copied();
        let mut places = self.places.as_slice();
        let mut wide = self.wide.iter();
        for step in &self.steps {
            let op = step.expand(&mut wide);
            if let Op::Branch(branch) = op {
                branches.apply(branch, &mut state.map);
                continue;
            }
            let definition = match op {
                Op::Bind(..) | Op::Declare(_) | Op::Combined(..) => definitions.next(),
                _ => None,
            };
            let operands = match op {
                Op::Narrow(_, _, count) | Op::LoopBack(_, _, count) | Op::MultiUse(count) => {
                    let (operands, rest) = places.split_at(count as usize);
                    places = rest;
                    operands
                }
                _ => &[],
            };
            state.apply(op, definition, operands);
        }
        debug_assert!(definitions.len() == 0 && places.is_empty() && wide.len() == 0);
        state
    }
}

struct Evaluation<'db> {
    map: Box<UseDefMapBuilder<'db>>,
    tests: Vec<ScopedReachabilityConstraintId>,
    captures: Vec<SmallVec<[ScopedDefinitionId; 1]>>,
}

impl<'db> Evaluation<'db> {
    /// Apply the same transfer function during replay and during a live walk.
    fn apply(&mut self, op: Op, definition: Option<Definition<'db>>, places: &[ScopedPlaceId]) {
        let map = &mut self.map;
        match op {
            Op::Branch(_) => unreachable!("branches have their own snapshot storage"),
            Op::Place(place) => map.add_place(place),
            Op::Use(place) => {
                map.record_use(place);
            }
            Op::MultiUse(_) => {
                map.record_multi_use(places.iter().copied());
            }
            Op::Delete(place) => map.delete_binding(place),
            Op::Bind(place, previous, future, qualifier, kind) => {
                map.record_binding(
                    place,
                    definition.unwrap(),
                    previous,
                    future,
                    qualifier,
                    kind,
                );
            }
            Op::Declare(place) => map.record_declaration(place, definition.unwrap()),
            Op::Combined(place, part) => {
                map.record_combined_definition(place, definition.unwrap(), part);
            }
            Op::Narrow(predicate, true, _) => {
                map.record_narrowing_constraint_for_places(predicate, places);
            }
            Op::Narrow(predicate, false, _) => {
                map.record_negated_narrowing_constraint_for_places(predicate, places);
            }
            Op::Atom(predicate) => self
                .tests
                .push(map.reachability_constraints.add_atom(predicate)),
            Op::Test(test, positive) => {
                let mut constraint = self.tests[test.index()];
                if !positive {
                    constraint = map.reachability_constraints.add_not_constraint(constraint);
                }
                map.record_reachability_constraint(constraint);
            }
            Op::Call(predicate) => {
                let narrowing = map.narrowing_constraints.add_atom(predicate);
                let reachability = map.reachability_constraints.add_atom(predicate);
                map.record_non_terminal_call_constraints(reachability, narrowing);
            }
            Op::Reach(constraint) => map.record_reachability_constraint(constraint),
            Op::Range(range, type_checking) => map.record_range_reachability(range, type_checking),
            Op::BooleanTest(node) => map.record_boolean_test_root(node),
            Op::Enclose(place, bound, forwarding, visible) => {
                map.snapshot_enclosing_state(place, bound, forwarding, visible);
            }
            Op::UpdateEnclosing(id, symbol) => map.update_enclosing_snapshot(id, symbol),
            Op::Capture(symbol) => self
                .captures
                .push(map.symbol_binding_definition_ids(symbol).collect()),
            Op::UseCapture(id) => {
                map.mark_binding_definitions_used(std::mem::take(&mut self.captures[id.index()]));
            }
            Op::UseDefinition(id) => map.mark_binding_definitions_used([id]),
            Op::Loop => {
                map.reserve_loop_header();
            }
            Op::LoopBack(id, min, _) => {
                // Only bindings created in the loop can be carried by its
                // backedges. The header doesn't shadow pre-loop definitions.
                let mut header = LoopHeader::new();
                for &place in places {
                    for binding in map.current_bindings(place) {
                        if binding.binding() >= min {
                            header.add_binding(place, binding);
                        }
                    }
                }
                for &place in places {
                    for binding in header.bindings_for_place(place) {
                        map.reachability_constraints
                            .mark_used(binding.reachability_constraint());
                        map.narrowing_constraints
                            .mark_used(binding.narrowing_constraint());
                    }
                }
                map.set_loop_header(id, header);
            }
        }
    }
}

/// Assign local IDs in exactly the order in which the map builder will
/// allocate them. The file can then publish its AST lookups before evaluation.
pub(crate) struct FlowBuilder<'db> {
    pub(super) stub_parameters: Option<Vec<StubParameter<'db>>>,
    graph: Graph<'db>,
    branches: BranchRecorder,
    live: OnceCell<Evaluation<'db>>,
    definitions: usize,
    uses: usize,
    tests: usize,
    needs_ranges: bool,
    loops: usize,
    captures: usize,
    enclosing: usize,
}

impl<'db> FlowBuilder<'db> {
    pub(crate) fn new(kind: ScopeKind) -> Self {
        Self {
            stub_parameters: None,
            graph: Graph {
                kind,
                steps: Vec::new(),
                wide: Vec::new(),
                definitions: Vec::new(),
                places: Vec::new(),
                predicates: Vec::new(),
                branch_uses: Box::default(),
            },
            branches: BranchRecorder::default(),
            live: OnceCell::new(),
            definitions: 1, // Definition zero is the initial unbound state.
            uses: 0,
            tests: 0,
            needs_ranges: false,
            loops: 0,
            captures: 0,
            enclosing: 0,
        }
    }

    /// Evaluate the prefix when lexical analysis needs to observe live bindings.
    pub(crate) fn materialize(&self) -> &UseDefMapBuilder<'db> {
        &self
            .live
            .get_or_init(|| {
                let mut branches = self.branches.replay();
                let state = self.graph.evaluate(&mut branches);
                self.branches.promote(branches);
                state
            })
            .map
    }

    pub(crate) fn materialize_mut(&mut self) -> &mut UseDefMapBuilder<'db> {
        self.materialize();
        &mut self.live.get_mut().unwrap().map
    }

    /// Publish the scope inputs or the map already needed by the lexical pass.
    pub(crate) fn finish(mut self, interner: &mut UseDefMapInterner) -> ScopeFlow<'db> {
        if let Some(parameters) = self.stub_parameters.take() {
            // Unguarded stub bodies contain only ranges with default reachability.
            // Preserve other ranges (e.g. inside TYPE_CHECKING) using the usual builder.
            if !self.graph.steps.is_empty() {
                self.materialize();
            }
            return interner.finish_stub(parameters, self.live.into_inner().map(|s| s.map));
        }
        if let Some(state) = self.live.into_inner() {
            return ScopeFlow::Ready(Arc::new(state.map.finish(interner)));
        }
        self.graph.branch_uses = self.branches.finish();
        self.graph.steps.shrink_to_fit();
        self.graph.wide.shrink_to_fit();
        self.graph.definitions.shrink_to_fit();
        self.graph.places.shrink_to_fit();
        self.graph.predicates.shrink_to_fit();
        ScopeFlow::Deferred(Arc::new(self.graph))
    }

    fn record(&mut self, op: Op) {
        if let Some(live) = self.live.get_mut() {
            live.apply(op, None, &[]);
        } else {
            self.graph.push(op);
        }
    }

    fn define(&mut self, op: Op, definition: Definition<'db>) {
        self.definitions += 1;
        if let Some(live) = self.live.get_mut() {
            live.apply(op, Some(definition), &[]);
        } else {
            self.graph.definitions.push(definition);
            self.graph.push(op);
        }
    }

    fn record_places(
        &mut self,
        op: impl FnOnce(u32) -> Op,
        places: impl Iterator<Item = ScopedPlaceId>,
    ) {
        let start = self.graph.places.len();
        self.graph.places.extend(places);
        let places = &self.graph.places[start..];
        let op = op(u32::try_from(places.len()).unwrap());
        if let Some(live) = self.live.get_mut() {
            live.apply(op, None, places);
            self.graph.places.truncate(start);
        } else {
            self.graph.push(op);
        }
    }

    pub(crate) fn add_place(&mut self, place: ScopedPlaceId) {
        self.record(Op::Place(place));
    }

    pub(crate) fn record_use(&mut self, place: ScopedPlaceId) -> ScopedUseId {
        let id = ScopedUseId::new(self.uses);
        self.uses += 1;
        self.record(Op::Use(place));
        id
    }

    pub(crate) fn record_multi_use(
        &mut self,
        places: impl Iterator<Item = ScopedPlaceId>,
    ) -> ScopedUseId {
        let id = ScopedUseId::new(self.uses);
        self.uses += 1;
        self.record_places(Op::MultiUse, places);
        id
    }

    pub(crate) fn next_definition_id(&self) -> ScopedDefinitionId {
        let id = ScopedDefinitionId::new(self.definitions);
        debug_assert!(
            self.live
                .get()
                .is_none_or(|state| state.map.next_definition_id() == id)
        );
        id
    }

    pub(crate) fn delete_binding(&mut self, place: ScopedPlaceId) {
        self.definitions += 1;
        self.record(Op::Delete(place));
    }

    pub(crate) fn record_binding(
        &mut self,
        place: ScopedPlaceId,
        definition: Definition<'db>,
        previous: PreviousDefinitions,
        future: FutureDefinitions,
        qualifier: ImportedQualifierAction,
        kind: BindingKind,
    ) {
        self.define(
            Op::Bind(place, previous, future, qualifier, kind),
            definition,
        );
    }

    pub(crate) fn record_declaration(&mut self, place: ScopedPlaceId, definition: Definition<'db>) {
        self.define(Op::Declare(place), definition);
    }

    pub(crate) fn record_combined_definition(
        &mut self,
        place: ScopedPlaceId,
        definition: Definition<'db>,
        part: DefinitionCategory,
    ) {
        self.define(Op::Combined(place, part), definition);
    }

    pub(crate) fn add_predicate(
        &mut self,
        predicate: PredicateOrLiteral<'db>,
    ) -> ScopedPredicateId {
        if let Some(live) = self.live.get_mut() {
            return live.map.add_predicate(predicate);
        }
        match predicate {
            PredicateOrLiteral::Literal(true) => ScopedPredicateId::ALWAYS_TRUE,
            PredicateOrLiteral::Literal(false) => ScopedPredicateId::ALWAYS_FALSE,
            PredicateOrLiteral::Predicate(predicate) => {
                let id = ScopedPredicateId::new(self.graph.predicates.len());
                self.graph.predicates.push(predicate);
                id
            }
        }
    }

    pub(crate) fn add_test(&mut self, predicate: ScopedPredicateId) -> TestId {
        let id = TestId::new(self.tests);
        self.tests += 1;
        self.record(Op::Atom(predicate));
        id
    }

    pub(crate) fn record_test(&mut self, id: TestId, positive: bool) {
        self.needs_ranges = true;
        self.record(Op::Test(id, positive));
    }

    pub(crate) fn record_call(&mut self, predicate: ScopedPredicateId) {
        self.needs_ranges = true;
        self.record(Op::Call(predicate));
    }

    pub(crate) fn record_reachability_constraint(&mut self, id: ScopedReachabilityConstraintId) {
        self.needs_ranges = true;
        self.record(Op::Reach(id));
    }

    pub(crate) fn mark_unreachable(&mut self) {
        self.record_reachability_constraint(ScopedReachabilityConstraintId::ALWAYS_FALSE);
    }

    pub(crate) fn record_narrowing_constraint_for_places(
        &mut self,
        id: ScopedPredicateId,
        places: &PossiblyNarrowedPlaces,
    ) {
        self.record_places(|count| Op::Narrow(id, true, count), places.iter().copied());
    }

    pub(crate) fn record_negated_narrowing_constraint_for_places(
        &mut self,
        id: ScopedPredicateId,
        places: &PossiblyNarrowedPlaces,
    ) {
        self.record_places(|count| Op::Narrow(id, false, count), places.iter().copied());
    }

    pub(crate) fn record_range_reachability(&mut self, range: TextRange, type_checking: bool) {
        // ScopeReachability drops unconditional ranges. Omit the initial run
        // so moving straight-line code doesn't change its graph. Later default
        // ranges can separate two conditional regions and must be preserved.
        self.needs_ranges |= type_checking;
        if !self.needs_ranges && self.live.get().is_none() {
            return;
        }
        self.record(Op::Range(range, type_checking));
    }

    pub(crate) fn record_boolean_test_root(&mut self, node: NodeIndex) {
        self.record(Op::BooleanTest(node));
    }

    pub(crate) fn snapshot_enclosing_state(
        &mut self,
        place: ScopedPlaceId,
        expr: PlaceExprRef,
        visible: bool,
    ) -> ScopedEnclosingSnapshotId {
        let id = ScopedEnclosingSnapshotId::new(self.enclosing);
        self.enclosing += 1;
        let forwarding = expr
            .as_symbol()
            .is_some_and(|s| s.is_global() || s.is_nonlocal());
        self.record(Op::Enclose(place, expr.is_bound(), forwarding, visible));
        id
    }

    pub(crate) fn update_enclosing_snapshot(
        &mut self,
        id: ScopedEnclosingSnapshotId,
        symbol: ScopedSymbolId,
    ) {
        self.record(Op::UpdateEnclosing(id, symbol));
    }

    /// Remember the definitions visible now. Name resolution when the scope
    /// closes determines whether this capture actually counts as a use.
    pub(crate) fn capture_symbol(&mut self, symbol: ScopedSymbolId) -> CaptureId {
        let id = CaptureId::new(self.captures);
        self.captures += 1;
        self.record(Op::Capture(symbol));
        id
    }

    pub(crate) fn mark_capture_used(&mut self, id: CaptureId) {
        self.record(Op::UseCapture(id));
    }

    pub(crate) fn mark_binding_definitions_used(
        &mut self,
        definitions: impl IntoIterator<Item = ScopedDefinitionId>,
    ) {
        for id in definitions {
            self.record(Op::UseDefinition(id));
        }
    }

    pub(crate) fn reserve_loop_header(&mut self) -> LoopHeaderId {
        let id = LoopHeaderId::new(self.loops);
        self.loops += 1;
        self.record(Op::Loop);
        id
    }

    pub(crate) fn populate_loop_header(
        &mut self,
        places: &FxHashSet<ScopedPlaceId>,
        id: LoopHeaderId,
        min: ScopedDefinitionId,
    ) {
        self.record_places(|count| Op::LoopBack(id, min, count), places.iter().copied());
    }

    pub(crate) fn snapshot(&mut self) -> Branch {
        if let Some(live) = self.live.get() {
            return live.map.snapshot().into();
        }
        let (op, branch) = self.branches.snapshot();
        self.graph.push(Op::Branch(op));
        branch
    }

    pub(crate) fn restore(&mut self, branch: Branch) -> Branch {
        if let Some(live) = self.live.get_mut() {
            return live.map.restore(branch.into_snapshot()).into();
        }
        let (op, previous) = self.branches.restore(branch);
        self.graph.push(Op::Branch(op));
        previous
    }

    pub(crate) fn merge(&mut self, branch: Branch) {
        if let Some(live) = self.live.get_mut() {
            live.map.merge(branch.into_snapshot());
        } else {
            self.graph.push(Op::Branch(self.branches.merge(branch)));
        }
    }

    pub(crate) fn set_if_chain_start(&mut self, branch: Option<Branch>) {
        if let Some(live) = self.live.get_mut() {
            live.map
                .set_if_chain_start(branch.map(Branch::into_snapshot));
        } else {
            self.graph
                .push(Op::Branch(self.branches.set_if_chain_start(branch)));
        }
    }
}
