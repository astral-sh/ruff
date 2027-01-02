//! [`PathAssignments`] and friends

use std::cmp::Ordering;
use std::collections::VecDeque;
use std::fmt::Debug;
use std::ops::{ControlFlow, Range};

use indexmap::map::Entry;
use itertools::Itertools;
use rustc_hash::{FxHashMap, FxHashSet};
use smallvec::SmallVec;

use ruff_index::{IndexVec, newtype_index};

use crate::types::Type;
use crate::types::constraints::sequents::{
    CachedDiagram, CachedSequent, GroupedSequents, Sequent, SequentGroup, SequentMap,
};
use crate::types::constraints::support::Support;
use crate::types::constraints::variables::AtomicConstraint::{
    ConcreteEquivalence, ConcreteLower, ConcreteUpper, TypeVarEquivalence, TypeVarRange,
};
use crate::types::constraints::variables::{AtomicConstraint, UnspecializedTypeVarPolicy};
use crate::types::constraints::{
    ALWAYS_FALSE, Assignment, AtomicConstraintId, ConstraintSetStorage, ConstructionBudget, Node,
    NodeId, PathVisitor, ProjectionError, SourceOrderId, TypeVarId,
};
use crate::types::typevar::TypeVarSet;
use crate::{Db, FxIndexMap, FxIndexSet, ProgramEnvironment};

/// The position of an assignment in insertion order.
#[newtype_index]
struct AssignmentIndex;

/// Index into `diagrams` and, during projection, `projected_diagrams`.
#[newtype_index]
struct DiagramId;

type LocalSequent = Sequent<AtomicConstraintId, DiagramId, u16>;

// TODO(#29027): Only projection needs to combine the conclusion with another diagram
// in the same builder. Solution walking can use the original variable order throughout.
#[derive(Debug)]
struct ProjectedDiagram {
    node: NodeId,
    atoms: Box<[AtomicConstraintId]>,
}

/// A diagram implication whose antecedents hold on the current path.
#[derive(Debug)]
struct ActiveDiagram {
    id: DiagramId,
    /// Remaining per-path fuel for deductions from this conclusion.
    fuel: u16,
}

/// The collection of constraints that we know to be true or false at a certain point when
/// traversing a BDD.
///
/// An important part of this traversal is that not all of those constraints come directly from the
/// BDD, since constraints are not independent. In particular, there can be "implications", which
/// record e.g. when two constraints both being true imply another:
/// `A ≤ list[B] ∧ B ≤ int → A ≤ list[int]`. If we see `A ≤ list[B]` and `B ≤ int` in a BDD path,
/// we can _assume_ that `A ≤ list[int]` also holds, even if it doesn't actually appear in the BDD.
///
/// Unfortunately, there are certain implications that are technically true, but not helpful;
/// for instance, because they cause us to endlessly expand a constraint by substituting a bound
/// into itself.
///
/// We use a "fuel" mechanism to prevent these kinds of situations, without having to play
/// whack-a-mole to implement detection patterns for all of the pathological patterns. Each
/// derived constraint costs at least one unit of fuel. Nested typevars increase that cost according
/// to their depth, as does any constructor depth introduced relative to the antecedents. Measuring
/// structural growth instead of absolute depth ensures that propagating an existing complex
/// concrete bound remains cheap, while repeatedly wrapping that bound continues to consume path
/// fuel after no nested typevars remain.
///
/// We track this fuel in two ways: First, there is a global limit on the total amount of work we
/// are willing to do for a particular BDD path traversal. Second, there is a more focused
/// "per-path" limit, which records how far removed a derived constraint is from a constraint that
/// actually appears in the BDD. If either of those limits are exceeded, we ignore the derived
/// constraint that we are currently considering.
#[derive(Debug)]
pub(crate) struct PathAssignments<'db> {
    /// All of the rules that we know for inferring derived constraints on the current path.
    sequents: Vec<LocalSequent>,
    /// Rules with the same conclusion share a diagram ID so we only charge for and visit
    /// it once per path. The conclusion includes its provenance and fuel cost.
    diagrams: FxIndexSet<&'db CachedDiagram<'db>>,
    /// During projection, each entry in `diagrams` also has a builder-local copy at the same index.
    projected_diagrams: Option<IndexVec<DiagramId, ProjectedDiagram>>,
    /// Diagram implications in the order they were triggered on this path.
    active_diagrams: Vec<ActiveDiagram>,
    /// The sequents to check when an assignment is added to the path, keyed by the assignment
    /// ignoring provenance. Implications still require evidence from their exact antecedents.
    sequent_antecedents: FxHashMap<Assignment<AtomicConstraintId>, Vec<usize>>,
    /// Each assignment's source constraint and greatest remaining per-path fuel.
    pub(super) assignments: FxIndexMap<Assignment<AtomicConstraintId>, (AtomicConstraintId, u16)>,
    /// A view of `assignments` that ignores provenance. This lets us check for contradictions
    /// between assignments with different provenances.
    assignments_ignoring_provenance: FxIndexSet<Assignment<AtomicConstraintId>>,
    /// Constraints that have been _replaced_ with other constraints on this path, because a
    /// sequent substituted an exact type for some typevar.
    substituted_constraints: FxIndexSet<AtomicConstraintId>,
    /// Substitutions awaiting admission of their replacement assignment.
    pending_substitutions: Vec<(AtomicConstraintId, AtomicConstraintId)>,
    /// The typevars that are bound by a quantifier on this path.
    pub(super) quantified_typevars: Support,
    /// Positions in `assignments`, cleared when their branch is left. Fuel stays in the map so
    /// replenishment and rollback do not need to update these indices.
    positive_assignment_indices: IndexVec<AtomicConstraintId, Option<AssignmentIndex>>,
    /// Replenishing an assignment can also change its source if a branch assumes a previously
    /// derived constraint directly. Restore both when leaving that branch.
    fuel_undo: Vec<(usize, (AtomicConstraintId, u16))>,
    /// The amount of global fuel that remains across all assignments and paths.
    remaining_overall_fuel: u16,
    /// Constraints that we have discovered, mapped to whether we have processed them yet. (This
    /// ensures a stable order for all of the derived constraints that we create, while still
    /// letting us create them lazily.)
    discovered: FxIndexMap<AtomicConstraintId, bool>,

    /// Consequents grouped by the discovery call that introduced their sequents.
    single_replay_consequents: FxHashMap<AtomicConstraintId, Vec<AtomicConstraintId>>,
    pair_replay_consequents:
        FxHashMap<(AtomicConstraintId, AtomicConstraintId), Vec<AtomicConstraintId>>,

    /// Type variables that only involve concrete constraints and so do not participate in sequent
    /// discovery.
    independent_typevars: FxHashSet<TypeVarId>,

    queue: ImplicationQueue,
}

/// New facts from assuming an edge. These ranges remain valid until we backtrack.
pub(super) struct PathExtension {
    assignments: Range<usize>,
    pub(super) diagrams: Range<usize>,
}

/// Branch-local state restored after visiting an edge.
pub(super) struct PathSnapshot {
    active_diagrams: usize,
    assignments: usize,
    assignments_ignoring_provenance: usize,
    substituted_constraints: usize,
    fuel_undo: usize,
    remaining_overall_fuel: u16,
}

/// The total amount of fuel that we are willing to spend for this path traversal. This was
/// chosen empirically, to balance performance with accurate ecosystem diagnostics.
const OVERALL_FUEL_BUDGET: u16 = 256;

/// Whether two constraints with disjoint, complete supports can still derive sequents.
///
/// A concrete lower/upper, lower/equality, or upper/equality pair can relate its type variables
/// through a shared concrete pivot. Every other pair requires a shared type variable.
fn can_interact_without_shared_typevars(
    left: AtomicConstraint<'_>,
    right: AtomicConstraint<'_>,
) -> bool {
    match (left, right) {
        (ConcreteLower(_), ConcreteUpper(_) | ConcreteEquivalence(_))
        | (ConcreteUpper(_) | ConcreteEquivalence(_), ConcreteLower(_))
        | (ConcreteUpper(_), ConcreteEquivalence(_))
        | (ConcreteEquivalence(_), ConcreteUpper(_)) => true,
        (
            ConcreteLower(_)
            | ConcreteUpper(_)
            | ConcreteEquivalence(_)
            | TypeVarRange(_)
            | TypeVarEquivalence(_),
            ConcreteLower(_)
            | ConcreteUpper(_)
            | ConcreteEquivalence(_)
            | TypeVarRange(_)
            | TypeVarEquivalence(_),
        ) => false,
    }
}

/// The maximum number of "trips through the sequent map" that we are willing to take for a
/// derived constraint. This records how far removed we are from a constraint that comes
/// directly from the BDD.
const PATH_FUEL_BUDGET: u16 = 8;

/// The fuel cost of deriving a particular assignment during BDD path walking.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct AssignmentFuel {
    /// The amount of fuel consumed when deriving the assignment, or None if this assignment came
    /// directly from the BDD
    consumed: Option<u16>,
    /// The amount of fuel remaining on the derivation path after deriving this assignment
    remaining: u16,
}

impl AssignmentFuel {
    fn origin() -> AssignmentFuel {
        AssignmentFuel {
            consumed: None,
            remaining: PATH_FUEL_BUDGET,
        }
    }

    fn derived(consumed: u16, remaining: u16) -> AssignmentFuel {
        AssignmentFuel {
            consumed: Some(consumed),
            remaining,
        }
    }

    fn is_derived(self) -> bool {
        self.consumed.is_some()
    }
}

impl PartialOrd for AssignmentFuel {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for AssignmentFuel {
    fn cmp(&self, other: &Self) -> Ordering {
        let self_key = (self.remaining, std::cmp::Reverse(self.consumed));
        let other_key = (other.remaining, std::cmp::Reverse(other.consumed));
        self_key.cmp(&other_key)
    }
}

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
enum Conclusion {
    Assignment(Assignment<AtomicConstraintId>),
    Diagram(DiagramId),
}

#[derive(Clone, Copy, Debug)]
enum Priority {
    Simplification,
    Ordinary([AtomicConstraintId; 2]),
}

/// Deductions awaiting admission to the current path.
///
/// Apply equivalences and substitutions first so that we can spend the remaining fuel on
/// the simplified bounds. A rule that needs the original bound may still be the only way
/// to derive another fact, so run those rules last.
#[derive(Debug, Default)]
struct ImplicationQueue {
    simplifications: VecDeque<(Conclusion, AssignmentFuel)>,
    ordinary: VecDeque<(Conclusion, AssignmentFuel, [AtomicConstraintId; 2])>,
    deferred: VecDeque<(Conclusion, AssignmentFuel)>,
    batch: FxIndexMap<Conclusion, (AssignmentFuel, Priority)>,
}

impl ImplicationQueue {
    fn clear(&mut self) {
        self.simplifications.clear();
        self.ordinary.clear();
        self.deferred.clear();
        self.batch.clear();
    }

    fn enqueue(&mut self, post: Conclusion, fuel: AssignmentFuel, priority: Priority) {
        // For each new assignment, keep the proof with the most remaining fuel. Any
        // substitution for this conclusion makes it worth processing immediately.
        self.batch
            .entry(post)
            .and_modify(|(best, kind)| {
                if fuel > *best && !matches!(kind, Priority::Simplification)
                    || matches!(priority, Priority::Simplification)
                {
                    *kind = priority;
                }
                *best = (*best).max(fuel);
            })
            .or_insert((fuel, priority));
    }

    fn flush(&mut self) {
        for (post, (fuel, priority)) in self.batch.drain(..) {
            match priority {
                Priority::Simplification => self.simplifications.push_back((post, fuel)),
                Priority::Ordinary(antecedents) => {
                    self.ordinary.push_back((post, fuel, antecedents))
                }
            }
        }
    }

    fn pop_ordinary(
        &mut self,
        substituted: &FxIndexSet<AtomicConstraintId>,
    ) -> Option<(Conclusion, AssignmentFuel)> {
        // A substitution may have been admitted since we queued this implication.
        while let Some((post, fuel, [ante1, ante2])) = self.ordinary.pop_front() {
            if substituted.contains(&ante1) || substituted.contains(&ante2) {
                self.deferred.push_back((post, fuel));
            } else {
                return Some((post, fuel));
            }
        }
        self.deferred.pop_front()
    }
}

impl Default for PathAssignments<'_> {
    fn default() -> Self {
        Self {
            sequents: Vec::default(),
            diagrams: FxIndexSet::default(),
            projected_diagrams: None,
            active_diagrams: Vec::new(),
            sequent_antecedents: FxHashMap::default(),
            assignments: FxIndexMap::default(),
            assignments_ignoring_provenance: FxIndexSet::default(),
            substituted_constraints: FxIndexSet::default(),
            pending_substitutions: Vec::default(),
            quantified_typevars: Support::default(),
            positive_assignment_indices: IndexVec::default(),
            fuel_undo: Vec::default(),
            remaining_overall_fuel: OVERALL_FUEL_BUDGET,
            discovered: FxIndexMap::default(),
            single_replay_consequents: FxHashMap::default(),
            pair_replay_consequents: FxHashMap::default(),
            independent_typevars: FxHashSet::default(),
            queue: ImplicationQueue::default(),
        }
    }
}

impl<'db> PathAssignments<'db> {
    pub(super) fn for_projection(mut self) -> Self {
        self.projected_diagrams = Some(IndexVec::default());
        self
    }

    /// Orders projected facts by replaying the rules already discovered during this walk.
    ///
    /// Projection emits derived facts in TDD branch order. Retaining that order can prevent
    /// recursive relations from converging when an equivalent diagram is rebuilt in a different
    /// arena. Start with the original source order and visit each rule's consequences in order,
    /// including intermediate facts that are themselves projected away. This only replays cached
    /// rules; it does not derive more facts or change the walk's assignments and fuel.
    pub(super) fn projection_source_order(
        &self,
        storage: &mut ConstraintSetStorage<'_>,
        original_source_order: Option<SourceOrderId>,
        derived_source_order: Option<SourceOrderId>,
    ) -> Option<SourceOrderId> {
        let emitted = storage.calculate_source_orders(derived_source_order);
        if emitted.is_empty() {
            return None;
        }
        let mut ordered = storage.calculate_source_orders(original_source_order);
        ordered.retain(|constraint| self.discovered.contains_key(constraint));
        let mut index = 0;
        // Once all emitted facts have positions, later appends cannot change their relative order.
        while !emitted.is_subset(&ordered)
            && let Some(constraint) = ordered.get_index(index).copied()
        {
            if self.discovered.get(&constraint) == Some(&true) {
                if let Some(consequents) = self.single_replay_consequents.get(&constraint) {
                    ordered.extend(
                        consequents
                            .iter()
                            .copied()
                            .filter(|constraint| self.discovered.contains_key(constraint)),
                    );
                }
            }
            for earlier_index in 0..index {
                let earlier = ordered[earlier_index];
                // Pair rules are not commutative. Replay the orientation used by this walk,
                // which can differ from the order in which the replay reaches its inputs.
                if let Some(consequents) = [(earlier, constraint), (constraint, earlier)]
                    .iter()
                    .find_map(|pair| self.pair_replay_consequents.get(pair))
                {
                    ordered.extend(
                        consequents
                            .iter()
                            .copied()
                            .filter(|constraint| self.discovered.contains_key(constraint)),
                    );
                }
            }
            index += 1;
        }
        debug_assert!(emitted.is_subset(&ordered));
        ordered
            .into_iter()
            .filter(|constraint| emitted.contains(constraint))
            .fold(None, |source_order, constraint| {
                let next = storage.atomic_constraint_source_order(constraint);
                storage.ordered_source_order(source_order, Some(next))
            })
    }

    /// Seeds the path with each reachable atomic constraint in source order.
    pub(super) fn new(
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        storage: &mut ConstraintSetStorage<'db>,
        constraints: impl IntoIterator<Item = AtomicConstraintId>,
    ) -> Self {
        let discovered: FxIndexMap<_, _> = constraints
            .into_iter()
            .map(|constraint| (constraint, false))
            .collect();
        let bound_is_concrete = |bound: Type<'db>| {
            !bound.has_typevar(db, env)
                && !bound.has_unspecialized_type_var(db, env)
                && bound.bottom_materialization(db, env) == bound.top_materialization(db, env)
        };

        let mut independent_typevars = FxHashSet::default();
        let mut dependent_typevars = FxHashSet::default();
        for &constraint_id in discovered.keys() {
            let constraint = storage.atomic_constraint_data(constraint_id);
            if let Some((typevar, bound)) = constraint.as_concrete()
                && bound_is_concrete(bound)
            {
                let typevar = storage.typevar_id(db, typevar);
                independent_typevars.insert(typevar);
            } else {
                dependent_typevars.extend(
                    storage
                        .constraint_support(constraint_id.into_inner())
                        .iter(),
                );
            }
        }

        independent_typevars.retain(|typevar| !dependent_typevars.contains(typevar));

        Self {
            discovered,
            independent_typevars,
            ..Self::default()
        }
    }

    fn conclusions<'a>(&'a self, rule: &'a LocalSequent) -> &'a [AtomicConstraintId] {
        match rule {
            Sequent::SingleImplication { post, .. } | Sequent::PairImplication { post, .. } => {
                std::slice::from_ref(post)
            }
            Sequent::DiagramImplication { post, .. } => self
                .projected_diagrams
                .as_ref()
                .map_or(&[], |diagrams| &diagrams[*post].atoms),
            Sequent::SingleTautology { .. } | Sequent::PairImpossibility { .. } => &[],
        }
    }

    pub(super) fn implied_diagram(&self, index: usize) -> (&'db CachedDiagram<'db>, u16) {
        let ActiveDiagram { id, fuel } = self.active_diagrams[index];
        (self.diagrams[id.as_usize()], fuel)
    }

    pub(super) fn projected_diagram(&self, index: usize) -> (NodeId, &[AtomicConstraintId]) {
        let id = self.active_diagrams[index].id;
        let diagram = &self
            .projected_diagrams
            .as_ref()
            .expect("projecting this path")[id];
        (diagram.node, &diagram.atoms)
    }

    /// Seed discovery in source order before traversal chooses which alternative to visit first.
    pub(super) fn seed_implied_atom(&mut self, atom: AtomicConstraintId) {
        self.discovered.entry(atom).or_insert(false);
    }

    // TODO(#29027): Scoped existentials keep the body intact until solution walking.
    // We can then remove this traversal and its only visitor, `AbstractVisitor`.
    #[expect(clippy::too_many_arguments)]
    pub(super) fn visit<V: PathVisitor<Break = ProjectionError>>(
        &mut self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        storage: &mut ConstraintSetStorage<'db>,
        inferable: TypeVarSet<'db>,
        node: NodeId,
        visitor: &mut V,
        construction: &ConstructionBudget,
        derived_fuel: Option<u16>,
        remaining: &[(NodeId, Option<u16>)],
    ) -> ControlFlow<ProjectionError, V::Result> {
        visitor.visit_node()?;
        match node.node() {
            Node::AlwaysTrue => match remaining.split_last() {
                Some((&(next, fuel), rest)) => self.visit(
                    db,
                    env,
                    storage,
                    inferable,
                    next,
                    visitor,
                    construction,
                    fuel,
                    rest,
                ),
                None => visitor.visit_satisfied(db, storage, self),
            },
            Node::AlwaysFalse => visitor.visit_unsatisfied(db, storage, self),
            Node::Interior(interior) => {
                let interior_value = visitor.enter_interior(db, storage, interior)?;
                let interior = storage.interior_node_data(node);
                let constraint = interior.constraint.expect_atomic(storage);
                let mut visit_edge = |assignment, child| {
                    self.walk_edge(
                        db,
                        env,
                        storage,
                        inferable,
                        assignment,
                        UnspecializedTypeVarPolicy::Ignore,
                        derived_fuel,
                        construction,
                        |storage, path, extension| {
                            let Some(PathExtension {
                                assignments,
                                diagrams,
                            }) = extension
                            else {
                                return visitor.visit_impossible(db, storage, path);
                            };
                            let mut retained = SmallVec::<[_; 1]>::new();
                            let mut pending = SmallVec::<[_; 1]>::new();
                            if child != ALWAYS_FALSE {
                                for index in diagrams {
                                    let ActiveDiagram { id, fuel } = path.active_diagrams[index];
                                    let diagram = &path
                                        .projected_diagrams
                                        .as_ref()
                                        .expect("projecting this path")[id];
                                    if visitor.retain_diagram(storage, diagram.node) {
                                        retained.push(index);
                                    } else if path.diagrams[id.as_usize()].is_conjunction {
                                        pending.push((diagram.node, Some(fuel)));
                                    } else {
                                        // Projecting a disjunction can enumerate exponentially many
                                        // paths. We lose some bounds here until we can keep the
                                        // quantified variables in the diagram.
                                        continue;
                                    }
                                    for &atom in &diagram.atoms {
                                        path.discovered.entry(atom).or_insert(false);
                                    }
                                }
                            }
                            // Each satisfying alternative resumes the remaining diagrams and
                            // finally the original child.
                            let mut rest;
                            let (next, fuel, remaining) =
                                if let Some((&(node, fuel), others)) = pending.split_first() {
                                    rest = remaining.to_vec();
                                    rest.push((child, derived_fuel));
                                    rest.extend(others.iter().rev());
                                    (node, fuel, rest.as_slice())
                                } else {
                                    (child, derived_fuel, remaining)
                                };
                            let subtree = path.visit(
                                db,
                                env,
                                storage,
                                inferable,
                                next,
                                visitor,
                                construction,
                                fuel,
                                remaining,
                            )?;
                            visitor.visit_edge(
                                storage,
                                &interior_value,
                                subtree,
                                path,
                                assignments,
                                &retained,
                            )
                        },
                    )
                };
                let if_true = visit_edge(constraint.when_true(), interior.if_true)?;
                let if_uncertain =
                    visit_edge(constraint.when_unconstrained(), interior.if_uncertain)?;
                let if_false = visit_edge(constraint.when_false(), interior.if_false)?;
                visitor.leave_interior(
                    db,
                    storage,
                    &interior_value,
                    if_true,
                    if_uncertain,
                    if_false,
                )
            }
        }
    }

    /// Add an assignment and propagate its consequences. On conflict, the caller
    /// must discard the path or roll back the edge before adding another assignment.
    #[expect(clippy::too_many_arguments)]
    pub(super) fn assume(
        &mut self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        storage: &mut ConstraintSetStorage<'db>,
        inferable: TypeVarSet<'db>,
        assignment: Assignment<AtomicConstraintId>,
        unspecialized_type_var_policy: UnspecializedTypeVarPolicy,
        derived_fuel: Option<u16>,
        construction: &ConstructionBudget,
    ) -> Result<bool, ProjectionError> {
        debug_assert!(self.queue.simplifications.is_empty());
        // The implication has already paid for the derivation of its conclusion.
        let fuel = derived_fuel.map_or_else(AssignmentFuel::origin, |remaining| {
            AssignmentFuel::derived(0, remaining)
        });
        self.queue
            .simplifications
            .push_back((Conclusion::Assignment(assignment), fuel));
        match self.drain_assignment_queue(
            db,
            env,
            storage,
            inferable,
            assignment.constraint(),
            unspecialized_type_var_policy,
            construction,
        ) {
            Ok(()) => Ok(true),
            Err(PathError::Conflict) => Ok(false),
            Err(PathError::Limit(error)) => Err(error),
        }
    }

    pub(super) fn snapshot(&self) -> PathSnapshot {
        PathSnapshot {
            active_diagrams: self.active_diagrams.len(),
            assignments: self.assignments.len(),
            assignments_ignoring_provenance: self.assignments_ignoring_provenance.len(),
            substituted_constraints: self.substituted_constraints.len(),
            fuel_undo: self.fuel_undo.len(),
            remaining_overall_fuel: self.remaining_overall_fuel,
        }
    }

    pub(super) fn truncate(&mut self, snapshot: &PathSnapshot) {
        self.active_diagrams.truncate(snapshot.active_diagrams);
        self.queue.clear();
        self.pending_substitutions.clear();
        // A branch can replenish an assignment more than once. Restore in reverse order while
        // every referenced assignment still exists.
        for (index, previous) in self.fuel_undo.drain(snapshot.fuel_undo..).rev() {
            self.assignments[index] = previous;
        }
        for assignment in self.assignments[snapshot.assignments..].keys() {
            if let Assignment::Positive(constraint) = *assignment {
                self.positive_assignment_indices[constraint] = None;
            }
        }
        self.assignments.truncate(snapshot.assignments);
        self.assignments_ignoring_provenance
            .truncate(snapshot.assignments_ignoring_provenance);
        self.substituted_constraints
            .truncate(snapshot.substituted_constraints);
        self.remaining_overall_fuel = snapshot.remaining_overall_fuel;
    }

    /// Assume an edge for the duration of the callback. A contradiction yields `None`.
    /// Otherwise, the caller must satisfy all newly implied diagrams on this same path.
    #[expect(clippy::too_many_arguments)]
    pub(super) fn walk_edge<B: From<ProjectionError>, R>(
        &mut self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        storage: &mut ConstraintSetStorage<'db>,
        inferable: TypeVarSet<'db>,
        assignment: Assignment<AtomicConstraintId>,
        unspecialized_type_var_policy: UnspecializedTypeVarPolicy,
        derived_fuel: Option<u16>,
        construction: &ConstructionBudget,
        f: impl FnOnce(
            &mut ConstraintSetStorage<'db>,
            &mut Self,
            Option<PathExtension>,
        ) -> ControlFlow<B, R>,
    ) -> ControlFlow<B, R> {
        let snapshot = self.snapshot();
        let start = snapshot.assignments;

        // Add the new assignment and anything we can derive from it.
        tracing::trace!(
            target: "ty_python_semantic::types::constraints::PathAssignment",
            before = %format_args!(
                "[{}]",
                self.assignments[..start].iter().map(|(assignment, _)| {
                    assignment.into_inner().display(db, env, storage)
                }).format(", "),
            ),
            edge = %assignment.into_inner().display(db, env, storage),
            "walk edge",
        );
        let outcome = self.assume(
            db,
            env,
            storage,
            inferable,
            assignment,
            unspecialized_type_var_policy,
            derived_fuel,
            construction,
        );
        if let Ok(true) = outcome {
            tracing::trace!(
                target: "ty_python_semantic::types::constraints::PathAssignment",
                new = %format_args!(
                    "[{}]",
                    self.assignments[start..].iter().map(|(assignment, _)| {
                        assignment.into_inner().display(db, env, storage)
                    }).format(", "),
                ),
                "new assignments",
            );
        }
        let result = match outcome {
            Ok(consistent) => {
                let extension = consistent.then_some(PathExtension {
                    assignments: start..self.assignments.len(),
                    diagrams: snapshot.active_diagrams..self.active_diagrams.len(),
                });
                f(storage, self, extension)
            }
            Err(error) => ControlFlow::Break(error.into()),
        };

        self.truncate(&snapshot);
        result
    }

    pub(super) fn with_quantified_typevars<R>(
        &mut self,
        quantified_typevars: &Support,
        f: impl FnOnce(&mut Self) -> R,
    ) -> R {
        let previous_quantified_typevars = self.quantified_typevars.clone();
        self.quantified_typevars |= quantified_typevars;
        let result = f(self);
        self.quantified_typevars = previous_quantified_typevars;
        result
    }

    /// Return the active candidate constraints in source order, each with its source order
    /// and whether the path assumes it directly.
    pub(super) fn ordered_constraints(
        &self,
        source_orders: &FxIndexSet<AtomicConstraintId>,
    ) -> Vec<(AtomicConstraintId, usize, bool)> {
        let mut constraints = Vec::with_capacity(self.assignments.len());

        // Without sequents, each assignment is its own source, so we can iterate
        // over the constraints in source order and skip the sort.
        //
        // The length check is purely a performance heuristic. If the path contains
        // only a small fraction of the source constraints, it's cheaper to sort
        // the assignments on the path than to scan all the source constraints.
        if self.sequents.is_empty() && source_orders.len() <= 2 * self.assignments.len() {
            constraints.extend(source_orders.iter().enumerate().filter_map(|(order, &id)| {
                // Only the exact constraint supplies this evidence, including its provenance.
                self.positive_assignment_indices.get(id)?.as_ref()?;
                Some((id, order, true))
            }));
        } else {
            for (id, source) in self.positive_constraints() {
                // Ignore constraints that we replaced on this path when we substituted an exact
                // type for a type variable.
                if !self.constraint_is_substituted(id) {
                    let order = source_orders
                        .get_index_of(&source)
                        .expect("every TDD constraint should have a source order");
                    constraints.push((id, order, id == source));
                }
            }
            // Several derived constraints can share a source. `positive_constraints` yields
            // them in a stable order, so use a stable sort to preserve that order within ties.
            constraints.sort_by_key(|(_, order, _)| *order);
        }
        constraints
    }

    /// Each positive constraint and its source. A constraint assumed directly on this path
    /// is its own source, even if we also derived it from other constraints.
    pub(super) fn positive_constraints(
        &self,
    ) -> impl Iterator<Item = (AtomicConstraintId, AtomicConstraintId)> + '_ {
        self.assignments.iter().filter_map(
            |(assignment, (source_constraint, _))| match assignment {
                Assignment::Positive(constraint) => Some((*constraint, *source_constraint)),
                Assignment::Negative(_) | Assignment::Unconstrained(_) => None,
            },
        )
    }

    pub(super) fn constraint_is_substituted(&self, constraint: AtomicConstraintId) -> bool {
        self.substituted_constraints.contains(&constraint)
    }

    pub(super) fn assigned_value(
        &self,
        storage: &mut ConstraintSetStorage<'db>,
        atom: AtomicConstraint<'db>,
    ) -> Option<bool> {
        let id = storage.lookup_atomic_constraint(atom)?;
        if self.assignments.contains_key(&id.when_true()) {
            Some(true)
        } else if self.assignments.contains_key(&id.when_false()) {
            Some(false)
        } else {
            None
        }
    }

    fn assignment_holds(
        &self,
        storage: &mut ConstraintSetStorage<'_>,
        assignment: Assignment<AtomicConstraintId>,
    ) -> bool {
        self.representative_assignment_holds(assignment.ignoring_provenance(storage))
    }

    fn representative_assignment_holds(
        &self,
        representative: Assignment<AtomicConstraintId>,
    ) -> bool {
        self.assignments_ignoring_provenance
            .contains(&representative)
    }

    fn contains_constraint_ignoring_provenance(&self, representative: AtomicConstraintId) -> bool {
        self.representative_assignment_holds(representative.when_true())
            || self.representative_assignment_holds(representative.when_false())
            || self.representative_assignment_holds(representative.when_unconstrained())
    }

    /// Returns the greatest remaining fuel for any positive derivation of `constraint` on this path.
    fn max_remaining_fuel_for(&self, constraint: AtomicConstraintId) -> Option<u16> {
        let index = self.positive_assignment_indices.get(constraint)?.as_ref()?;
        Some(self.assignments[index.as_usize()].1)
    }

    fn add_sequents(
        &mut self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        storage: &mut ConstraintSetStorage<'db>,
        map: &'db SequentMap<'db>,
        construction: &ConstructionBudget,
    ) -> Result<Range<usize>, ProjectionError> {
        fn intern_sequents<'db>(
            db: &'db dyn Db,
            env: &ProgramEnvironment<'db>,
            storage: &mut ConstraintSetStorage<'db>,
            sequents: &'db [CachedSequent<'db>],
            path: &mut PathAssignments<'db>,
            construction: &ConstructionBudget,
        ) -> Result<(), ProjectionError> {
            for sequent in sequents {
                let sequent_index = path.sequents.len();
                let mut add_antecedent =
                    |storage: &mut ConstraintSetStorage<'db>,
                     assignment: Assignment<AtomicConstraintId>| {
                        path.sequent_antecedents
                            .entry(assignment.ignoring_provenance(storage))
                            .or_default()
                            .push(sequent_index);
                    };

                let sequent = match sequent {
                    Sequent::SingleTautology { ante } => {
                        let ante = storage.intern_atomic_constraint(db, env, ante.constraint(db));
                        add_antecedent(storage, ante.when_false());
                        Sequent::SingleTautology { ante }
                    }
                    Sequent::PairImpossibility { ante1, ante2 } => {
                        let ante1 = storage.intern_atomic_constraint(db, env, ante1.constraint(db));
                        let ante2 = storage.intern_atomic_constraint(db, env, ante2.constraint(db));
                        add_antecedent(storage, ante1.when_true());
                        add_antecedent(storage, ante2.when_true());
                        Sequent::PairImpossibility { ante1, ante2 }
                    }
                    Sequent::DiagramImplication { ante1, ante2, post } => {
                        let ante1 = storage.intern_atomic_constraint(db, env, ante1.constraint(db));
                        let ante2 = storage.intern_atomic_constraint(db, env, ante2.constraint(db));
                        add_antecedent(storage, ante1.when_true());
                        add_antecedent(storage, ante2.when_true());
                        let (index, is_new) = path.diagrams.insert_full(post);
                        if is_new && let Some(projected) = &mut path.projected_diagrams {
                            let (node, order) = storage.load_with_provenance(
                                db,
                                env,
                                &post.constraints,
                                Some(post.provenance),
                                construction,
                            )?;
                            let order = storage.calculate_source_orders(order);
                            let atoms = node.atoms_by_source_order(storage, &order).collect();
                            projected.push(ProjectedDiagram { node, atoms });
                        }
                        let post = DiagramId::from_usize(index);
                        Sequent::DiagramImplication { ante1, ante2, post }
                    }
                    Sequent::PairImplication {
                        ante1,
                        ante2,
                        post,
                        is_substitution,
                        ..
                    } => {
                        let ante1 = storage.intern_atomic_constraint(db, env, ante1.constraint(db));
                        let ante2 = storage.intern_atomic_constraint(db, env, ante2.constraint(db));
                        let post = storage.intern_atomic_constraint(db, env, post.constraint(db));
                        add_antecedent(storage, ante1.when_true());
                        add_antecedent(storage, ante2.when_true());
                        let (ante1_depth, _) =
                            storage.cached_constraint_bound_depth(db, env, ante1);
                        let (ante2_depth, _) =
                            storage.cached_constraint_bound_depth(db, env, ante2);
                        let fuel_cost =
                            storage.sequent_fuel_cost(db, env, post, ante1_depth.max(ante2_depth));
                        Sequent::PairImplication {
                            ante1,
                            ante2,
                            post,
                            fuel_cost,
                            is_substitution: *is_substitution,
                        }
                    }
                    Sequent::SingleImplication { ante, post, .. } => {
                        let ante = storage.intern_atomic_constraint(db, env, ante.constraint(db));
                        let post = storage.intern_atomic_constraint(db, env, post.constraint(db));
                        add_antecedent(storage, ante.when_true());
                        let (ante_depth, _) = storage.cached_constraint_bound_depth(db, env, ante);
                        let fuel_cost = storage.sequent_fuel_cost(db, env, post, ante_depth);
                        Sequent::SingleImplication {
                            ante,
                            post,
                            fuel_cost,
                        }
                    }
                };

                path.sequents.push(sequent);
            }
            Ok(())
        }

        let start = self.sequents.len();
        for group in &map.sequents {
            match group {
                SequentGroup::Ungrouped(sequents) => {
                    intern_sequents(db, env, storage, sequents, self, construction)?;
                }
                SequentGroup::Grouped(grouped) => {
                    let GroupedSequents {
                        equivalence,
                        leftwards,
                        rightwards,
                    } = grouped.as_ref();
                    let (first, _) = equivalence.in_builder(db, storage);
                    let (first, second) = if first.is_same_typevar_as(db, equivalence.left) {
                        (leftwards, rightwards)
                    } else {
                        (rightwards, leftwards)
                    };
                    intern_sequents(db, env, storage, first, self, construction)?;
                    intern_sequents(db, env, storage, second, self, construction)?;
                }
            }
        }
        let end = self.sequents.len();
        Ok(start..end)
    }

    /// Update our sequent map to ensure that it holds all of the sequents that involve the given
    /// constraint. We do not calculate the new sequents directly. Instead, we call
    /// [`SequentMap::for_constraint`] and [`for_constraint_pair`][SequentMap::for_constraint_pair]
    /// to calculate _and cache_ the constraints, so that if we walk another constraint set
    /// containing this constraint, we reuse the work to calculate its sequents.
    fn discover_constraint(
        &mut self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        storage: &mut ConstraintSetStorage<'db>,
        inferable: TypeVarSet<'db>,
        constraint: AtomicConstraintId,
        construction: &ConstructionBudget,
    ) -> Result<(), ProjectionError> {
        // If we've already processed this constraint, we can skip it.
        let (constraint_index, existing) = self.discovered.insert_full(constraint, true);
        let already_processed = existing.is_some_and(|existing| existing);
        if already_processed {
            return Ok(());
        }

        let constraint_data = storage.atomic_constraint_data(constraint);
        if let Some(map) = SequentMap::for_constraint(db, env, constraint_data, inferable) {
            let added = self.add_sequents(db, env, storage, map, construction)?;

            // `projection_source_order` depends on knowing the order that sequents were discovered for
            // each constraint. Since we are salsa-caching sequent derivation, we don't have easy
            // access to that in ConstraintSetStorage, so we need to maintain a local view of that
            // information here.
            self.single_replay_consequents.insert(
                constraint,
                self.sequents[added]
                    .iter()
                    .flat_map(|rule| self.conclusions(rule).iter().copied())
                    .collect(),
            );
        }

        for existing_index in 0..self.discovered.len() {
            let (existing, _) = self
                .discovered
                .get_index(existing_index)
                .expect("element should be present");
            if *existing == constraint {
                continue;
            }

            let existing_data = storage.atomic_constraint_data(*existing);
            let existing_support = storage.constraint_support(existing.into_inner());
            let constraint_support = storage.constraint_support(constraint.into_inner());

            if existing_support.is_complete()
                && constraint_support.is_complete()
                && !existing_support.overlaps_with(constraint_support)
            {
                // Independent typevars must be checked for disjoint or invalid constraints, but
                // are otherwise already constrained and do not participate in sequent discovery.
                let independent = existing_support
                    .iter()
                    .chain(constraint_support.iter())
                    .any(|typevar| self.independent_typevars.contains(&typevar));

                if independent
                    || !can_interact_without_shared_typevars(existing_data, constraint_data)
                {
                    continue;
                }
            }

            let (a, a_data, b, b_data) = if existing_index < constraint_index {
                (*existing, existing_data, constraint, constraint_data)
            } else {
                (constraint, constraint_data, *existing, existing_data)
            };
            let key = (env.program(db), inferable, a, b);
            if storage.empty_sequent_pairs.contains(&key)
                || self.pair_replay_consequents.contains_key(&(a, b))
            {
                continue;
            }

            let Some(map) = SequentMap::for_constraint_pair(db, env, a_data, b_data, inferable)
            else {
                continue;
            };
            // Empty maps have no path-local effects. Nonempty maps must still be
            // imported once per walk, even when they produce no replay consequents.
            if map.sequents.is_empty() {
                storage.empty_sequent_pairs.insert(key);
                continue;
            }
            let added = self.add_sequents(db, env, storage, map, construction)?;

            // `projection_source_order` depends on knowing the order that sequents were discovered for
            // each constraint. Since we are salsa-caching sequent derivation, we don't have easy
            // access to that in ConstraintSetStorage, so we need to maintain a local view of that
            // information here.
            self.pair_replay_consequents.insert(
                (a, b),
                self.sequents[added]
                    .iter()
                    .flat_map(|rule| self.conclusions(rule).iter().copied())
                    .collect(),
            );
        }
        Ok(())
    }

    #[expect(clippy::too_many_arguments)]
    fn drain_assignment_queue(
        &mut self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        storage: &mut ConstraintSetStorage<'db>,
        inferable: TypeVarSet<'db>,
        source_constraint: AtomicConstraintId,
        unspecialized_type_var_policy: UnspecializedTypeVarPolicy,
        construction: &ConstructionBudget,
    ) -> Result<(), PathError> {
        while let Some((post, fuel)) = self.queue.simplifications.pop_front().or_else(|| {
            // Even if the substitution ran out of fuel, another rule might have admitted
            // its replacement since we last checked.
            self.apply_substitutions(db, env, storage, unspecialized_type_var_policy);
            self.queue.pop_ordinary(&self.substituted_constraints)
        }) {
            match post {
                Conclusion::Assignment(assignment) => self.add_assignment(
                    db,
                    env,
                    storage,
                    inferable,
                    assignment,
                    source_constraint,
                    fuel,
                    construction,
                )?,
                Conclusion::Diagram(id) => {
                    let cost = self.diagrams[id.as_usize()].fuel_cost;
                    if !self.active_diagrams.iter().any(|d| d.id == id)
                        && let Some(overall) = self.remaining_overall_fuel.checked_sub(cost)
                    {
                        self.remaining_overall_fuel = overall;
                        self.active_diagrams.push(ActiveDiagram {
                            id,
                            fuel: fuel.remaining,
                        });
                    }
                }
            }
        }
        self.pending_substitutions.clear();
        Ok(())
    }

    fn apply_substitutions(
        &mut self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        storage: &ConstraintSetStorage<'db>,
        unspecialized_type_var_policy: UnspecializedTypeVarPolicy,
    ) {
        // Keep the original evidence until the replacement actually holds. Process
        // pending substitutions in discovery order to avoid replacing both sides of a cycle.
        self.pending_substitutions
            .retain(|&(original, replacement)| {
                if !self
                    .positive_assignment_indices
                    .get(replacement)
                    .is_some_and(Option::is_some)
                {
                    return true;
                }
                if self.substituted_constraints.contains(&replacement) {
                    return false;
                }

                let replacement = storage.atomic_constraint_data(replacement);
                if replacement.provides_candidate_bound(
                    db,
                    env,
                    replacement.as_concrete().map(|(_, bound)| bound),
                    unspecialized_type_var_policy,
                ) {
                    self.substituted_constraints.insert(original);
                }
                false
            });
    }

    /// Adds a new assignment, along with any derived information that we can infer from the new
    /// assignment combined with the assignments we've already seen. If any of this causes the path
    /// to become invalid, due to a contradiction, returns a [`PathError::Conflict`] error.
    #[expect(clippy::too_many_arguments)]
    fn add_assignment(
        &mut self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        storage: &mut ConstraintSetStorage<'db>,
        inferable: TypeVarSet<'db>,
        assignment: Assignment<AtomicConstraintId>,
        source_constraint: AtomicConstraintId,
        fuel: AssignmentFuel,
        construction: &ConstructionBudget,
    ) -> Result<(), PathError> {
        let representative = assignment.ignoring_provenance(storage);
        if matches!(assignment, Assignment::Unconstrained(_)) {
            // An `Unconstrained` assignment means "this constraint can go either way". If there is
            // already any assignment for this constraint (positive, negative, or unconstrained),
            // the existing assignment is at least as informative, and we skip.
            if self.contains_constraint_ignoring_provenance(representative.constraint()) {
                return Ok(());
            }

            // Since we don't know whether the assignment's constraint holds or not, we cannot
            // derive any additional information from the sequent map. We still want to record the
            // assignment, but as an optimization we can return early without actually querying the
            // sequent map.
            self.assignments
                .insert(assignment, (source_constraint, fuel.remaining));
            self.assignments_ignoring_provenance.insert(representative);
            return Ok(());
        }

        if self.representative_assignment_holds(representative.negated()) {
            tracing::trace!(
                target: "ty_python_semantic::types::constraints::PathAssignment",
                assignment = %assignment.into_inner().display(db, env, storage),
                facts = %format_args!(
                    "[{}]",
                    self.assignments.iter().map(|(assignment, _)| {
                        assignment.into_inner().display(db, env, storage)
                    }).format(", "),
                ),
                "found contradiction",
            );
            return Err(PathError::Conflict);
        }

        match self.assignments.entry(assignment) {
            Entry::Vacant(entry) => {
                if let Some(fuel_cost) = fuel.consumed {
                    self.remaining_overall_fuel =
                        match self.remaining_overall_fuel.checked_sub(fuel_cost) {
                            Some(updated_fuel) => updated_fuel,
                            None => return Ok(()),
                        };
                }
                let index = entry.index();
                entry.insert((source_constraint, fuel.remaining));
                if let Assignment::Positive(constraint) = assignment {
                    let indices = &mut self.positive_assignment_indices;
                    if indices.len() <= constraint.into_inner().as_usize() {
                        indices.resize(constraint.into_inner().as_usize() + 1, None);
                    }
                    indices[constraint] = Some(AssignmentIndex::from_usize(index));
                }
                self.assignments_ignoring_provenance.insert(representative);
            }

            Entry::Occupied(mut entry) => {
                let index = entry.index();
                let previous = *entry.get();
                let (existing_source_constraint, existing_fuel) = entry.get_mut();

                // If a constraint appears both as an "origin" constraint (it actually appears in
                // the BDD structure) and as a "derived" constraint (we infer it from other
                // constraints), we should prefer the origin source constraint, regardless of which
                // order we encounter the various constraints in the BDD.
                if !fuel.is_derived() {
                    *existing_source_constraint = source_constraint;
                }

                // We've already seen this assignment, and in theory have already queried the
                // sequent map for its consequents, which should let us return early.
                //
                // However, a new derivation chain can replenish the fuel for this assignment,
                // giving it more chances to participate in multi-step sequent chains. That means
                // there might be some consequents that were skipped previously due to a lack of
                // fuel, that can be added now because of the replinished fuel budget.

                // There is another derivation of this assignment that already provides at least as
                // much fuel as this constraint. That means replenishing the fuel won't have any
                // effect.
                if *existing_fuel >= fuel.remaining {
                    return Ok(());
                }

                self.fuel_undo.push((index, previous));
                *existing_fuel = fuel.remaining;
            }
        }

        // Then use our sequents to add additional facts that we know to be true.
        //
        // TODO: This is very naive at the moment, partly for expediency, and partly because we
        // don't anticipate the sequent maps to be very large. We might consider avoiding the
        // brute-force search.

        let previous_sequents_len = self.sequents.len();
        let previous_antecedents_len = self
            .sequent_antecedents
            .get(&representative)
            .map_or(0, Vec::len);
        self.discover_constraint(
            db,
            env,
            storage,
            inferable,
            assignment.constraint(),
            construction,
        )
        .map_err(PathError::Limit)?;
        let sequents_len = self.sequents.len();

        // Previously discovered sequents can only start firing if the assignment that we just
        // added is one of their antecedents.
        for index in 0..previous_antecedents_len {
            let sequent_index = self.sequent_antecedents[&representative][index];
            let sequent = self.sequents[sequent_index];
            self.check_sequent(db, env, storage, sequent)?;
        }

        // Sequent elaboration can produce rules whose antecedents do not include the constraint
        // that caused us to discover them. Check every newly discovered sequent once against the
        // complete set of assignments on the current path.
        for sequent_index in previous_sequents_len..sequents_len {
            let sequent = self.sequents[sequent_index];
            self.check_sequent(db, env, storage, sequent)?;
        }

        self.queue.flush();
        Ok(())
    }

    fn check_sequent(
        &mut self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        storage: &mut ConstraintSetStorage<'db>,
        sequent: LocalSequent,
    ) -> Result<(), PathError> {
        match sequent {
            Sequent::SingleTautology { ante } => {
                self.check_single_tautology(db, env, storage, ante)
            }
            Sequent::PairImpossibility { ante1, ante2 } => {
                self.check_pair_impossibility(db, env, storage, ante1, ante2)
            }
            Sequent::DiagramImplication { ante1, ante2, post } => {
                let cost = self.diagrams[post.as_usize()].fuel_cost;
                if let Some(left) = self.max_remaining_fuel_for(ante1)
                    && let Some(right) = self.max_remaining_fuel_for(ante2)
                    && let Some(remaining) = left.min(right).checked_sub(cost)
                {
                    self.queue.enqueue(
                        Conclusion::Diagram(post),
                        AssignmentFuel::derived(cost, remaining),
                        Priority::Ordinary([ante1, ante2]),
                    );
                }
                Ok(())
            }
            Sequent::PairImplication {
                ante1,
                ante2,
                post,
                is_substitution,
                fuel_cost,
            } => {
                self.check_implication(
                    db,
                    storage,
                    [ante1, ante2],
                    post,
                    is_substitution,
                    fuel_cost,
                );
                Ok(())
            }
            Sequent::SingleImplication {
                ante,
                post,
                fuel_cost,
            } => {
                self.check_implication(db, storage, [ante, ante], post, false, fuel_cost);
                Ok(())
            }
        }
    }

    fn check_single_tautology(
        &mut self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        storage: &mut ConstraintSetStorage<'db>,
        ante: AtomicConstraintId,
    ) -> Result<(), PathError> {
        if self.assignment_holds(storage, ante.when_false()) {
            // The sequent map says (ante1) is always true, and the current path asserts that
            // it's false.
            tracing::trace!(
                target: "ty_python_semantic::types::constraints::PathAssignment",
                ante = %ante.into_inner().display(db, env, storage),
                facts = %format_args!(
                    "[{}]",
                    self.assignments.iter().map(|(assignment, _)| {
                        assignment.into_inner().display(db, env, storage)
                    }).format(", "),
                ),
                "found contradiction",
            );
            return Err(PathError::Conflict);
        }

        Ok(())
    }

    fn check_pair_impossibility(
        &mut self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        storage: &mut ConstraintSetStorage<'db>,
        ante1: AtomicConstraintId,
        ante2: AtomicConstraintId,
    ) -> Result<(), PathError> {
        if self.assignment_holds(storage, ante1.when_true())
            && self.assignment_holds(storage, ante2.when_true())
        {
            // The sequent map says (ante1 ∧ ante2) is an impossible combination, and the
            // current path asserts that both are true.
            tracing::trace!(
                target: "ty_python_semantic::types::constraints::PathAssignment",
                ante1 = %ante1.into_inner().display(db, env, storage),
                ante2 = %ante2.into_inner().display(db, env, storage),
                facts = %format_args!(
                    "[{}]",
                    self.assignments.iter().map(|(assignment, _)| {
                        assignment.into_inner().display(db, env, storage)
                    }).format(", "),
                ),
                "found contradiction",
            );
            return Err(PathError::Conflict);
        }

        Ok(())
    }

    fn check_implication(
        &mut self,
        db: &'db dyn Db,
        storage: &ConstraintSetStorage<'db>,
        [ante1, ante2]: [AtomicConstraintId; 2],
        post: AtomicConstraintId,
        is_substitution: bool,
        fuel_cost: u16,
    ) {
        let constraint = storage.atomic_constraint_data(post);
        if constraint.is_trivial_self_relation(db) {
            return;
        }
        let Some(ante1_fuel) = self.max_remaining_fuel_for(ante1) else {
            return;
        };
        let Some(ante2_fuel) = self.max_remaining_fuel_for(ante2) else {
            return;
        };
        if is_substitution {
            self.pending_substitutions.push((ante1, post));
        }
        let available_fuel = ante1_fuel.min(ante2_fuel);
        if let Some(post_fuel) = available_fuel.checked_sub(fuel_cost) {
            let priority = if is_substitution
                || matches!(constraint, ConcreteEquivalence(_) | TypeVarEquivalence(_))
            {
                Priority::Simplification
            } else {
                Priority::Ordinary([ante1, ante2])
            };
            self.queue.enqueue(
                Conclusion::Assignment(post.when_true()),
                AssignmentFuel::derived(fuel_cost, post_fuel),
                priority,
            );
        }
    }
}

#[derive(Debug)]
enum PathError {
    Conflict,
    Limit(ProjectionError),
}

#[cfg(test)]
mod tests {
    use super::super::sequents::{InternedSequentConstraint, Sequent, SequentGroup, SequentMap};
    use super::super::solutions::{Polarity, SolutionWalker};
    use super::super::variables::ConcreteEquivalenceBound;
    use super::super::*;

    use crate::db::tests::{TestDb, setup_db};
    use crate::types::{BoundTypeVarInstance, KnownClass, TypeVarVariance};
    use ruff_python_ast::name::Name;

    fn create_typevar<'db>(db: &'db TestDb, name: &'static str) -> BoundTypeVarInstance<'db> {
        BoundTypeVarInstance::synthetic(
            db,
            &db.program_environment(),
            Name::new_static(name),
            TypeVarVariance::Invariant,
        )
    }

    fn create_constraint<'db, 'c>(
        db: &'db TestDb,
        build: Construction<'_, 'c, 'db>,
        bound_typevar: BoundTypeVarInstance<'db>,
        bound: KnownClass,
    ) -> ConstraintSet<'db, 'c> {
        let env = db.program_environment();
        let ty = bound.to_instance(db, &env);
        ConstraintSet::constrain_typevar_equivalence_bound(
            db,
            &env,
            build,
            ConstraintProvenance::INFERRED,
            TypeVarSet::All,
            bound_typevar,
            ty,
        )
    }

    #[test]
    fn eager_and_lazy_negation_are_equivalent() {
        let db = setup_db();
        let db = &db;
        let env = db.program_environment();
        let t = create_typevar(db, "T");
        let u = create_typevar(db, "U");
        let builder = ConstraintSetBuilder::new();
        let build = builder.unlimited();

        let t_int = create_constraint(db, build, t, KnownClass::Int);
        let t_bool = create_constraint(db, build, t, KnownClass::Bool);
        let u_str = create_constraint(db, build, u, KnownClass::Str);
        let u_int = create_constraint(db, build, u, KnownClass::Int);

        let lhs = t_int.or(db, build, || u_str);
        let rhs = t_bool.or(db, build, || u_int);
        let intersection = lhs.and(db, build, || rhs);
        let tautology = lhs.or(db, build, || lhs.negate(db, build));

        let t_bool_upper = ConstraintSet::constrain_typevar_upper_bound(
            db,
            &env,
            build,
            ConstraintProvenance::INFERRED,
            TypeVarSet::All,
            t,
            KnownClass::Bool.to_instance(db, &env),
        );
        let t_int_upper = ConstraintSet::constrain_typevar_upper_bound(
            db,
            &env,
            build,
            ConstraintProvenance::INFERRED,
            TypeVarSet::All,
            t,
            KnownClass::Int.to_instance(db, &env),
        );
        let implication = t_bool_upper.negate(db, build).or(db, build, || t_int_upper);

        for set in [lhs, rhs, intersection, tautology, implication] {
            assert_eq!(
                set.is_always_satisfied(db, &env, TypeVarSet::All),
                set.negate(db, build)
                    .is_never_satisfied(db, &env, TypeVarSet::All)
            );
        }
    }

    #[test]
    fn path_assignments_follow_constraint_source_order() {
        let db = setup_db();
        let db = &db;
        let env = db.program_environment();
        let t = create_typevar(db, "T");
        let u = create_typevar(db, "U");
        let builder = ConstraintSetBuilder::new();
        let build = builder.unlimited();
        let t_int = create_constraint(db, build, t, KnownClass::Int);
        let u_str = create_constraint(db, build, u, KnownClass::Str);

        // Construct the set in the opposite order from constraint creation. This ensures the
        // initializer follows the sidecar rather than either TDD traversal or constraint IDs.
        let set = u_str.and(db, build, || t_int).diagram().unwrap();
        let mut storage = builder.storage.borrow_mut();
        let source_orders = storage.calculate_source_orders(set.source_order);
        let path = set
            .node
            .path_assignments(db, &env, &mut storage, &source_orders);
        let expected = [u_str.diagram().unwrap().node, t_int.diagram().unwrap().node].map(|node| {
            storage
                .interior_node_data(node)
                .constraint
                .expect_atomic(&storage)
        });
        let actual: Vec<_> = path.discovered.keys().copied().collect();

        assert_eq!(actual, expected);
    }

    #[test]
    fn provenance_of_previously_discovered_sequents() -> Result<(), ProjectionError> {
        let db = setup_db();
        let db = &db;
        let env = db.program_environment();
        let mut storage = ConstraintSetStorage::default();
        let mut path = PathAssignments::default();

        // Register A → B and B ∧ C → ⊥ before walking the path. Newly discovered
        // sequents are checked immediately, which would bypass the antecedent lookup.
        let [a, b, c] = ["A", "B", "C"].map(|name| {
            let bound = ConcreteEquivalenceBound::new(
                ConstraintProvenance::INFERRED,
                create_typevar(db, name),
                KnownClass::Int.to_instance(db, &env),
            );
            InternedSequentConstraint::new(db, AtomicConstraint::ConcreteEquivalence(bound))
        });
        let rules = SequentMap {
            sequents: Box::new([SequentGroup::Ungrouped(Box::new([
                Sequent::SingleImplication {
                    ante: a,
                    post: b,
                    fuel_cost: (),
                },
                Sequent::PairImpossibility { ante1: b, ante2: c },
            ]))]),
        };
        let budget = &ConstructionBudget::Unlimited;
        path.add_sequents(db, &env, &mut storage, &rules, budget)?;

        let [inferred_a, inferred_b] =
            [a, b].map(|atom| storage.intern_atomic_constraint(db, &env, atom.constraint(db)));
        let [a, b, c] = [a, b, c].map(|atom| {
            let bound = atom
                .constraint(db)
                .with_provenance(ConstraintProvenance::VALIDITY);
            storage.intern_atomic_constraint(db, &env, bound)
        });
        let mut assume = |path: &mut _, id: AtomicConstraintId| {
            PathAssignments::assume(
                path,
                db,
                &env,
                &mut storage,
                TypeVarSet::All,
                id.when_true(),
                UnspecializedTypeVarPolicy::Ignore,
                None,
                budget,
            )
        };

        // A implies B. Assuming B directly in one branch must not make it direct evidence
        // in a sibling branch.
        let start = path.snapshot();
        assert!(assume(&mut path, inferred_a)?);
        let branch = path.snapshot();
        assert!(assume(&mut path, inferred_b)?);
        assert_eq!(path.assignments[&inferred_b.when_true()].0, inferred_b);
        path.truncate(&branch);
        assert_eq!(path.assignments[&inferred_b.when_true()].0, inferred_a);
        path.truncate(&start);

        // Validating A cannot supply inference evidence for B.
        assert!(assume(&mut path, a)?);
        assert!(path.positive_constraints().map(|(id, _)| id).eq([a]));

        // Validating B and C together still contradicts the second rule.
        assert!(assume(&mut path, b)?);
        assert!(!assume(&mut path, c)?);
        Ok(())
    }

    #[test]
    fn solution_walker_break_restores_path_assignments() {
        let db = setup_db();
        let db = &db;
        let env = db.program_environment();
        let t = create_typevar(db, "T");
        let builder = ConstraintSetBuilder::new();
        let build = builder.unlimited();
        let t_int = create_constraint(db, build, t, KnownClass::Int);
        let t_str = create_constraint(db, build, t, KnownClass::Str);
        let set = t_int.or(db, build, || t_str);
        let diagram = set.diagram().unwrap();
        let source_orders = builder
            .storage
            .borrow()
            .calculate_source_orders(diagram.source_order);
        let inferable = TypeVarSet::from_typevars(db, [t]);
        let expected = CandidateSolutions::compute(
            db,
            &env,
            set,
            inferable,
            SolutionContext::unbounded(build.budget, &SolutionCache::default()),
            UnspecializedTypeVarPolicy::Ignore,
            CandidateSearch::All(ReportDiagnostics::Yes),
        )
        .unwrap();

        // Both limits interrupt an edge with path-local assignments: the visit limit stops
        // below the root, and the path limit stops after collecting the first alternative.
        for (remaining_paths, remaining_visits, error) in [
            (usize::MAX, 1, ProjectionError::TraversalBudgetExceeded),
            (1, usize::MAX, ProjectionError::PathBudgetExceeded),
        ] {
            let mut storage = builder.storage.borrow_mut();
            let cache = SolutionCache::default();
            let context = SolutionContext::bounded(
                SolutionBudget {
                    paths: remaining_paths,
                    visits: remaining_visits,
                    ..SolutionBudget::default()
                },
                build.budget,
                &cache,
            );
            let (mut walker, mut path) = SolutionWalker::for_node(
                db,
                &env,
                &mut storage,
                source_orders.clone(),
                inferable,
                context,
                diagram.node,
            );
            assert_eq!(
                walker.visit_node(
                    db,
                    &env,
                    &mut storage,
                    &mut path,
                    None,
                    Polarity::Positive,
                    diagram.node
                ),
                ControlFlow::Break(error)
            );
            drop(walker);

            let context = SolutionContext::unbounded(build.budget, &cache);
            let (mut walker, _) = SolutionWalker::for_node(
                db,
                &env,
                &mut storage,
                source_orders.clone(),
                inferable,
                context,
                diagram.node,
            );
            walker
                .visit_node(
                    db,
                    &env,
                    &mut storage,
                    &mut path,
                    None,
                    Polarity::Positive,
                    diagram.node,
                )
                .continue_ok()
                .unwrap();
            assert_eq!(walker.finish(), expected);
        }
    }
}
