use std::cell::Cell;
use std::marker::PhantomData;
use std::ops::{ControlFlow, Range};

use indexmap::map::Slice;
use ruff_index::Idx;
use rustc_hash::{FxHashMap, FxHashSet};
use smallvec::SmallVec;

use crate::types::constraints::paths::PathAssignments;
use crate::types::constraints::sequents::{CachedDiagram, SequentMap};
use crate::types::constraints::support::Support;
use crate::types::constraints::variables::{
    AtomicConstraint, ConcreteEquivalenceBound, Constraint, ConstraintProvenance,
    UnsatisfiableBound, UnspecializedTypeVarPolicy,
};
use crate::types::constraints::{
    ALWAYS_FALSE, ALWAYS_TRUE, Assignment, AtomicConstraintId, BoundedSolutionLimits,
    CandidateSearch, CandidateSolution, CandidateSolutions, CandidateTypeVarSolution,
    CandidateTypeVarSolver, ConstraintFailureEvidence, ConstraintSetStorage,
    DeclaredConstraintSolution, EvidenceSource, InteriorNodeData, Node, NodeId, ProjectionError,
    SolutionContext, SolutionDependencies, SolutionValidity, SolutionViolation,
    SolutionViolationKind, TypeVarId, continue_if_ok,
};
use crate::types::typevar::{TypeVarBoundOrConstraints, TypeVarConstraints, TypeVarSet};
use crate::types::visitor::any_over_type_expanding_aliases;
use crate::types::{BoundTypeVarIdentity, BoundTypeVarInstance, Type, UnionType, any_over_type};
use crate::{Db, FxIndexMap, FxIndexSet, ProgramEnvironment};

type ProcessNode<'a, 'db, 'budget, B, R> = dyn Fn(
        &mut SolutionWalker<'db, 'budget>,
        &mut ConstraintSetStorage<'db>,
        &mut PathAssignments<'db>,
        Polarity,
        NodeId,
    ) -> ControlFlow<B, R>
    + 'a;

type ProcessSatisfied<'a, 'db, 'budget, B> = dyn Fn(
        &mut SolutionWalker<'db, 'budget>,
        &mut ConstraintSetStorage<'db>,
        &mut PathAssignments<'db>,
    ) -> ControlFlow<B>
    + 'a;

/// Whether [`SolutionWalker`] walks a BDD or its negation. (We can walk the negation of a BDD
/// lazily, which is more efficient than actually constructing the negation and then walking it
/// normally.)
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub(super) enum Polarity {
    Positive,
    Negative,
}

type ExploredNodeKey = (
    Polarity,
    NodeId,
    Box<[TypeVarId]>,
    Box<[(Assignment<AtomicConstraintId>, AtomicConstraintId)]>,
);

enum Break {
    Limits(ProjectionError),
    EarlyBreak,
}

impl From<ProjectionError> for Break {
    fn from(error: ProjectionError) -> Self {
        Self::Limits(error)
    }
}

impl Break {
    #[track_caller]
    fn expect_limits(self) -> ProjectionError {
        match self {
            Break::Limits(b) => b,
            Break::EarlyBreak => panic!("EarlyBreak should not leak"),
        }
    }
}

pub(super) struct SolutionWalker<'db, 'budget> {
    /// The source order of any constraints we encounter during this walk. This
    /// determines the order of the bounds within each candidate solution, the
    /// order of elements of any union or intersection types we construct within
    /// those bounds, and the order of the candidate solutions themselves.
    ///
    /// We determine the source order of the original BDD constraints before
    /// walking any paths. A derived constraint inherits its source order from
    /// the constraint that triggered its derivation, so that related constraints,
    /// and the resulting types, appear near each other.
    ///
    /// TODO: Can we also determine the source order of validity constraints
    /// before walking any paths? Currently their source order depends on when
    /// we first visit them, which means that pruning a validation on one path
    /// can affect the order of solutions on another. Decoupling source order
    /// from traversal order would let us remove `record_skipped_choice`.
    source_orders: FxIndexSet<AtomicConstraintId>,
    /// The root of the relation. Used to recover the original upper bounds for diagnostics,
    /// since derived bounds can obscure the original evidence.
    original_node: NodeId,
    inferable: TypeVarSet<'db>,
    /// Start each path's capture search here. `inferable` also includes typevars
    /// captured on other paths.
    requested_typevars: TypeVarSet<'db>,
    context: SolutionContext<'budget, 'db>,
    /// Number of valid candidates still needed, if the caller can stop early.
    remaining_valid: Option<usize>,
    /// How many rejected paths can be rechecked within the traversal budget.
    remaining_failed_paths: Option<usize>,

    declared_constraint_solutions:
        FxHashMap<BoundTypeVarIdentity<'db>, DeclaredConstraintSolution<'db>>,

    /// Different paths often share atoms. Cache only facts that are independent
    /// of the path, and compute them lazily so pruned paths do no extra work.
    candidate_subjects: FxHashMap<AtomicConstraintId, [Option<BoundTypeVarInstance<'db>>; 2]>,

    /// Whether each lower bound contains a type variable after expanding type aliases.
    symbolic_lowers: FxHashMap<Type<'db>, bool>,

    /// Nodes that we have already explored. We can't cache this only on the node ID, since the
    /// constraints that are in scope when we encounter the node can affect how we interpret its
    /// downstream edges. Even assignments to variables absent from the remaining subtree
    /// can determine whether a solution satisfies the variables' declared bounds.
    explored_nodes: FxHashSet<ExploredNodeKey>,

    /// Nodes that we have already checked the satisfiability of.
    node_is_satisfiable_on_path_cache: FxHashMap<ExploredNodeKey, bool>,

    /// Candidate solutions for each satisfiable path in the BDD.
    ///
    /// We check each path against the declared bounds and constraints of the typevars in scope.
    /// A satisfiable path that violates a declaration can still produce a candidate whose
    /// [`validity`][CandidateSolution::validity] is [`Invalid`][SolutionValidity::Invalid].
    pending: Vec<PendingCandidateSolution<'db>>,

    unspecialized_type_var_policy: UnspecializedTypeVarPolicy,

    _phantom: PhantomData<&'db ()>,
}

struct PendingCandidateSolution<'db> {
    /// The candidate solution for a satisfiable path in the BDD
    candidate: CandidateSolution<'db>,

    /// The `source_orders` of the constraints in the path that this candidate solution was created
    /// from. We retain this so that our final result is sorted in a stable order.
    source_orders: Vec<usize>,
}

impl<'db, 'budget> SolutionWalker<'db, 'budget> {
    pub(super) fn for_node(
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        storage: &mut ConstraintSetStorage<'db>,
        source_orders: FxIndexSet<AtomicConstraintId>,
        inferable: TypeVarSet<'db>,
        context: SolutionContext<'budget, 'db>,
        original_node: NodeId,
    ) -> (Self, PathAssignments<'db>) {
        // Sequent discovery must also happen in source order. Sorting the collected paths is
        // too late: sequent pairs are not commutative, and TDD traversal order can otherwise
        // discard gradual evidence before solution extraction.
        let path = original_node.path_assignments(db, env, storage, &source_orders);
        let captures = inferable.captured_typevars(db, storage, || path.discovered_constraints());
        let walker = Self {
            source_orders,
            original_node,
            requested_typevars: inferable,
            // Witnesses are inferable within their bodies. Path assignments track which
            // witnesses are in scope so that they do not escape into a returned solution.
            inferable: inferable
                .merge(db, captures)
                .merge(db, original_node.quantified_typevars(db, storage)),
            context,
            remaining_valid: None,
            remaining_failed_paths: None,
            declared_constraint_solutions: FxHashMap::default(),
            candidate_subjects: FxHashMap::default(),
            symbolic_lowers: FxHashMap::default(),
            explored_nodes: FxHashSet::default(),
            node_is_satisfiable_on_path_cache: FxHashMap::default(),
            pending: Vec::default(),
            unspecialized_type_var_policy: UnspecializedTypeVarPolicy::Ignore,
            _phantom: PhantomData,
        };
        (walker, path)
    }

    pub(super) fn with_search(mut self, search: CandidateSearch) -> Self {
        self.remaining_valid = match search {
            CandidateSearch::All(_) => None,
            CandidateSearch::FirstValid(limit) => Some(limit),
        };
        self
    }

    pub(super) fn with_unspecialized_type_var_policy(
        mut self,
        unspecialized_type_var_policy: UnspecializedTypeVarPolicy,
    ) -> Self {
        self.candidate_subjects.clear();
        self.unspecialized_type_var_policy = unspecialized_type_var_policy;
        self
    }

    /// With every atom on this path false, the diagram reaches its false terminal.
    /// Add those assignments to the path and check whether they can hold together.
    fn has_all_negative_counterexample(
        &mut self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        storage: &mut ConstraintSetStorage<'db>,
        path: &mut PathAssignments<'db>,
        atoms: &[AtomicConstraintId],
    ) -> ControlFlow<ProjectionError, bool> {
        for atom in atoms {
            // With only negative assignments, no pair implication can fire.
            if !continue_if_ok(path.assume(
                db,
                env,
                storage,
                self.inferable,
                atom.when_false(),
                self.unspecialized_type_var_policy,
                None,
                self.context.limits.construction,
            ))? {
                return ControlFlow::Continue(false);
            }
        }
        ControlFlow::Continue(
            self.pending_candidate_solution(db, env, storage, path, None)?
                .is_some(),
        )
    }

    pub(super) fn is_never_satisfied(
        &mut self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        storage: &mut ConstraintSetStorage<'db>,
        path: &mut PathAssignments<'db>,
        polarity: Polarity,
    ) -> ControlFlow<ProjectionError, bool> {
        let node = self.original_node;
        // Bounded callers account for each visit in the exact traversal.
        if polarity == Polarity::Negative
            && self.context.limits.traversal.is_none()
            && let Some(atoms) = node.all_negative_path_to_false(storage)
        {
            let snapshot = path.snapshot();
            if self.has_all_negative_counterexample(db, env, storage, path, &atoms)? {
                return ControlFlow::Continue(false);
            }
            // Keep discovered rules for the fallback, as when backtracking to a sibling.
            path.truncate(&snapshot);
        }
        self.node_is_satisfiable_on_path(db, env, storage, path, polarity, node, None)
            .map_continue(|satisfiable| !satisfiable)
    }

    /// Checks for a satisfiable path including the type variables' declared bounds and constraints,
    /// stopping at the first valid path. Reaching a computation limit leaves the result unknown.
    pub(super) fn has_valid_solution(
        &mut self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        storage: &mut ConstraintSetStorage<'db>,
        polarity: Polarity,
        path: &mut PathAssignments<'db>,
    ) -> ControlFlow<ProjectionError, bool> {
        let validations = storage
            .node_supports(self.original_node)
            .map(|supports| supports.validation.clone())
            .map(|support| Validations::from_support(db, env, storage, self.inferable, &support));
        self.node_is_satisfiable_on_path(
            db,
            env,
            storage,
            path,
            polarity,
            self.original_node,
            validations.as_ref(),
        )
    }

    /// Visit a BDD node and all of its descendants. We will add pending candidate solutions for
    /// any satisfiable path we discover from the node.
    #[expect(clippy::too_many_arguments)]
    pub(super) fn visit_node(
        &mut self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        storage: &mut ConstraintSetStorage<'db>,
        path: &mut PathAssignments<'db>,
        validation_support: Option<&Support>,
        polarity: Polarity,
        node: NodeId,
    ) -> ControlFlow<ProjectionError> {
        let validations = validation_support.map(|validation_support| {
            Validations::from_support(db, env, storage, self.inferable, validation_support)
        });
        let validations = validations.as_ref();
        self.remaining_failed_paths = None;
        if polarity == Polarity::Positive
            && path.assignments.is_empty()
            && self.explored_nodes.is_empty()
            && let Some(validations) = validations
            && let Some(limits) = &self.context.limits.traversal
            && let Some((visits, bounds_per_path)) =
                self.binary_lower_bound_visits(db, env, storage, node, validations, limits)
        {
            let Some(extra_visits) = limits.remaining_visits.checked_sub(visits) else {
                return ControlFlow::Break(ProjectionError::TraversalBudgetExceeded);
            };
            self.remaining_failed_paths = Some(extra_visits / bounds_per_path);
        }
        self.visit_node_inner(db, env, storage, path, polarity, node, validations)
    }

    /// Count the visits required to validate independent binary choices of lower bounds, e.g.
    /// `(A ≤ T or B ≤ T) and (C ≤ T or D ≤ T)`. Each rejected path repeats its lower-bound
    /// scan during failure attribution.
    fn binary_lower_bound_visits(
        &self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        storage: &ConstraintSetStorage<'db>,
        mut node: NodeId,
        validations: &Validations<'db>,
        limits: &BoundedSolutionLimits,
    ) -> Option<(usize, usize)> {
        let path_limit = limits
            .remaining_paths
            .min(self.remaining_valid.unwrap_or(usize::MAX));
        if path_limit == 0
            || validations.upper_bounds.len() != 1
            || !validations.constrained.is_empty()
        {
            return None;
        }
        let (typevar, upper) = validations.upper_bounds.first()?;
        let typevar = storage.typevar_data(*typevar);
        let [upper] = upper.constraints.as_deref()? else {
            return None;
        };
        if !typevar.is_inferable(db, self.inferable) {
            return None;
        }

        let mut atoms = Vec::new();
        let mut paths = 1usize;
        // Checking pairs for sequents costs quadratic work in the number of atoms.
        let max_atoms = limits.remaining_visits.isqrt();
        while !node.is_terminal() {
            if atoms.len() + 2 > max_atoms {
                return None;
            }
            let first = storage.interior_node_data(node);
            if first.if_false != ALWAYS_FALSE || first.if_uncertain.is_terminal() {
                return None;
            }
            let second = storage.interior_node_data(first.if_uncertain);
            if second.if_true != first.if_true
                || second.if_uncertain != ALWAYS_FALSE
                || second.if_false != ALWAYS_FALSE
            {
                return None;
            }
            // The single upper bound produces at most one candidate per leaf. The walk must
            // visit at least this many leaves to satisfy the request or exhaust the path budget.
            paths = paths.saturating_mul(2).min(path_limit);
            atoms.extend([
                first.constraint.as_atomic(storage)?,
                second.constraint.as_atomic(storage)?,
            ]);
            node = first.if_true;
        }
        if node != ALWAYS_TRUE || atoms.is_empty() {
            return None;
        }
        // The subtree connecting any P leaves has P - 1 forks where both sides are visited.
        // Each such fork visits both TDD nodes. Each leaf visits its terminal and scans one
        // lower bound per choice, even when only part of the full tree fits the path budget.
        let bounds_per_path = atoms.len() / 2;
        let visits = paths
            .checked_mul(bounds_per_path + 1)?
            .checked_add(2 * (paths - 1))?;
        if visits.saturating_add(paths * bounds_per_path) <= limits.remaining_visits {
            return None;
        }
        if !atoms.iter().all(|&atom| {
            matches!(storage.atomic_constraint_data(atom), AtomicConstraint::ConcreteLower(lower)
                if lower.typevar == typevar
                    && !any_over_type_expanding_aliases(db, env, lower.bound, Type::is_type_var))
        }) {
            return None;
        }

        // Without any sequent, each choice takes the ordinary edge and the positive constraints
        // distinguish all visited states. Include the declared bound, which is added at every
        // terminal, and use the same pair orientation as PathAssignments.
        atoms.sort_unstable_by_key(|atom| self.source_orders.get_index_of(atom));
        atoms.push(*upper);
        for (i, &id) in atoms.iter().enumerate() {
            let atom = storage.atomic_constraint_data(id);
            if SequentMap::for_constraint(db, env, atom, self.inferable)
                .is_some_and(|map| !map.sequents.is_empty())
                || atoms[i + 1..].iter().any(|&other| {
                    SequentMap::for_constraint_pair(
                        db,
                        env,
                        atom,
                        storage.atomic_constraint_data(other),
                        self.inferable,
                    )
                    .is_some_and(|map| !map.sequents.is_empty())
                })
            {
                return None;
            }
        }
        Some((visits, bounds_per_path))
    }

    /// Visit a BDD node and all of its descendants, invoking the `process_satisfied` callback for
    /// any satisfiable path that is discovered.
    #[expect(clippy::too_many_arguments)]
    fn visit_node_inner(
        &mut self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        storage: &mut ConstraintSetStorage<'db>,
        path: &mut PathAssignments<'db>,
        polarity: Polarity,
        node: NodeId,
        validations: Option<&Validations<'db>>,
    ) -> ControlFlow<ProjectionError> {
        if self.remaining_valid == Some(0) {
            return ControlFlow::Continue(());
        }
        self.context.limits.visit_node()?;
        if let (Polarity::Positive, ALWAYS_FALSE) | (Polarity::Negative, ALWAYS_TRUE) =
            (polarity, node)
        {
            return ControlFlow::Continue(());
        }

        let key = Self::explored_node_key(path, polarity, node);
        let is_new = self.explored_nodes.insert(key);
        if !is_new {
            return ControlFlow::Continue(());
        }

        // If the current node is ALWAYS_TRUE, we can immediately report the current solution.
        if let (Polarity::Positive, ALWAYS_TRUE) | (Polarity::Negative, ALWAYS_FALSE) =
            (polarity, node)
        {
            return self.validate_solutions(db, env, storage, path, validations);
        }

        self.visit_constraint(
            db,
            env,
            storage,
            path,
            polarity,
            node,
            None,
            validations,
            &|this, storage, path, polarity, child| {
                this.visit_node_inner(db, env, storage, path, polarity, child, validations)
            },
        )
    }

    fn validate_solutions(
        &mut self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        storage: &mut ConstraintSetStorage<'db>,
        path: &mut PathAssignments<'db>,
        validations: Option<&Validations<'db>>,
    ) -> ControlFlow<ProjectionError> {
        let initially_pending = self.pending.len();
        let satisfied = Cell::new(false);
        self.validate_satisfied_path(
            db,
            env,
            storage,
            path,
            validations,
            &|this, storage, path| {
                if this.found_satisfied_path(db, env, storage, path)? {
                    satisfied.set(true);
                }
                ControlFlow::Continue(())
            },
        )
        .map_break(Break::expect_limits)?;

        // Validation can retract tentative candidates while choosing a declared constraint.
        // Count the valid candidates it kept before appending any failures for diagnostics.
        if let Some(remaining) = &mut self.remaining_valid {
            *remaining = remaining.saturating_sub(self.pending.len() - initially_pending);
        }

        // If this path is not satisfied, we want to identify which particular upper
        // bounds or constraints were violated. To do that, we have to re-check this
        // path against each one individually.
        if let Some(validations) = validations
            && !satisfied.into_inner()
        {
            let upper_bounds = validations.upper_bounds.as_slice();
            let constrained = validations.constrained.as_slice();
            self.attribute_typevar_failures(db, env, storage, path, upper_bounds, constrained)?;
        }

        ControlFlow::Continue(())
    }

    /// Returns whether there is _any_ satisfiable path in `node`, assuming that the assignments in
    /// `path` already hold. Avoids walking the entire subtree if possible, by returning early once
    /// we find the first satisfied path.
    #[expect(clippy::too_many_arguments)]
    fn node_is_satisfiable_on_path(
        &mut self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        storage: &mut ConstraintSetStorage<'db>,
        path: &mut PathAssignments<'db>,
        polarity: Polarity,
        node: NodeId,
        validations: Option<&Validations<'db>>,
    ) -> ControlFlow<ProjectionError, bool> {
        let result = self.node_is_satisfiable_on_path_inner(
            db,
            env,
            storage,
            path,
            polarity,
            node,
            validations,
        );
        match result {
            ControlFlow::Break(Break::Limits(b)) => ControlFlow::Break(b),
            ControlFlow::Break(Break::EarlyBreak) => ControlFlow::Continue(true),
            ControlFlow::Continue(()) => ControlFlow::Continue(false),
        }
    }

    #[expect(clippy::too_many_arguments)]
    fn node_is_satisfiable_on_path_inner(
        &mut self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        storage: &mut ConstraintSetStorage<'db>,
        path: &mut PathAssignments<'db>,
        polarity: Polarity,
        node: NodeId,
        validations: Option<&Validations<'db>>,
    ) -> ControlFlow<Break, ()> {
        self.context.limits.visit_node().map_break(Break::Limits)?;
        let break_into_bool = |result: &ControlFlow<Break, ()>| match result {
            ControlFlow::Break(Break::Limits(_)) => None,
            ControlFlow::Break(Break::EarlyBreak) => Some(true),
            ControlFlow::Continue(()) => Some(false),
        };
        let bool_into_break = |result: bool| {
            if result {
                // break when we find the first solution
                ControlFlow::Break(Break::EarlyBreak)
            } else {
                ControlFlow::Continue(())
            }
        };

        if let (Polarity::Positive, ALWAYS_FALSE) | (Polarity::Negative, ALWAYS_TRUE) =
            (polarity, node)
        {
            return ControlFlow::Continue(());
        }

        let key = Self::explored_node_key(path, polarity, node);
        if let Some(result) = self.node_is_satisfiable_on_path_cache.get(&key) {
            return bool_into_break(*result);
        }
        let result = if let (Polarity::Positive, ALWAYS_TRUE) | (Polarity::Negative, ALWAYS_FALSE) =
            (polarity, node)
        {
            self.validate_satisfied_path(
                db,
                env,
                storage,
                path,
                validations,
                &|this, storage, path| {
                    let has_solution = this
                        .pending_candidate_solution(db, env, storage, path, None)?
                        .is_some();
                    bool_into_break(has_solution)
                },
            )
        } else {
            self.visit_constraint(
                db,
                env,
                storage,
                path,
                polarity,
                node,
                None,
                validations,
                &|this, storage, path, polarity, child| {
                    this.node_is_satisfiable_on_path_inner(
                        db,
                        env,
                        storage,
                        path,
                        polarity,
                        child,
                        validations,
                    )
                },
            )
        };

        if let Some(cached) = break_into_bool(&result) {
            self.node_is_satisfiable_on_path_cache.insert(key, cached);
        }
        result
    }

    fn explored_node_key(
        path: &PathAssignments<'db>,
        polarity: Polarity,
        node: NodeId,
    ) -> ExploredNodeKey {
        // Every atom has an inferable subject, so every assignment can affect the solution.
        let mut relevant_path = Vec::with_capacity(path.assignments.len());
        for (assignment, (source, _)) in &path.assignments {
            if assignment.as_constrained().is_some() {
                relevant_path.push((*assignment, *source));
            }
        }
        // Constraint IDs give us a canonical order within this walk.
        relevant_path.sort_unstable_by_key(|(assignment, _)| assignment.constraint().index());
        // The same assignments can require different validations under different binders.
        (
            polarity,
            node,
            path.quantified_typevars.iter().collect(),
            relevant_path.into_boxed_slice(),
        )
    }

    #[expect(clippy::too_many_arguments)]
    fn visit_constraint<B: From<ProjectionError>>(
        &mut self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        storage: &mut ConstraintSetStorage<'db>,
        path: &mut PathAssignments<'db>,
        polarity: Polarity,
        node: NodeId,
        derived_fuel: Option<u16>,
        validations: Option<&Validations<'db>>,
        process_node: &ProcessNode<'_, 'db, 'budget, B, ()>,
    ) -> ControlFlow<B> {
        let interior = storage.interior_node_data(node);
        let constraint_id = interior.constraint;
        let constraint = storage.constraint_data(constraint_id);
        match constraint {
            Constraint::Atomic(_) => self.visit_atomic_constraint(
                db,
                env,
                storage,
                path,
                polarity,
                interior,
                AtomicConstraintId(constraint_id),
                derived_fuel,
                process_node,
            ),
            Constraint::Existential(existential) => {
                let locals = existential.locals.clone();
                let body = existential.body;
                self.visit_existential_constraint(
                    db,
                    env,
                    storage,
                    path,
                    polarity,
                    interior,
                    body,
                    &locals,
                    derived_fuel,
                    validations,
                    process_node,
                )
            }
        }
    }

    #[expect(clippy::too_many_arguments)]
    fn visit_atomic_constraint<B: From<ProjectionError>>(
        &mut self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        storage: &mut ConstraintSetStorage<'db>,
        path: &mut PathAssignments<'db>,
        polarity: Polarity,
        interior: InteriorNodeData,
        constraint: AtomicConstraintId,
        derived_fuel: Option<u16>,
        process_node: &ProcessNode<'_, 'db, 'budget, B, ()>,
    ) -> ControlFlow<B> {
        debug_assert!(
            storage
                .atomic_constraint_data(constraint)
                .subjects()
                .all(|subject| subject.is_inferable(db, self.inferable)),
            "solver encountered a constraint on a fixed type variable",
        );
        // The repetitive nature of the visit_atomic_edge calls is intentional; in the negative
        // polarity case, it's important that we not construct the `if_false` edge sink unless we
        // actually need to visit it.
        let if_true = if polarity == Polarity::Positive {
            interior.if_true
        } else {
            continue_if_ok(interior.if_true.or(
                storage,
                interior.if_uncertain,
                self.context.limits.construction,
            ))?
        };
        self.visit_atomic_edge(
            db,
            env,
            storage,
            path,
            polarity,
            constraint.when_true(),
            if_true,
            derived_fuel,
            process_node,
        )?;

        if polarity == Polarity::Positive {
            self.visit_atomic_edge(
                db,
                env,
                storage,
                path,
                polarity,
                constraint.when_unconstrained(),
                interior.if_uncertain,
                derived_fuel,
                process_node,
            )?;
        }

        let if_false = if polarity == Polarity::Positive {
            interior.if_false
        } else {
            continue_if_ok(interior.if_false.or(
                storage,
                interior.if_uncertain,
                self.context.limits.construction,
            ))?
        };
        self.visit_atomic_edge(
            db,
            env,
            storage,
            path,
            polarity,
            constraint.when_false(),
            if_false,
            derived_fuel,
            process_node,
        )?;

        ControlFlow::Continue(())
    }

    /// Visits one of the outgoing edges from a BDD node.
    #[expect(clippy::too_many_arguments)]
    fn visit_atomic_edge<B: From<ProjectionError>>(
        &mut self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        storage: &mut ConstraintSetStorage<'db>,
        path: &mut PathAssignments<'db>,
        polarity: Polarity,
        assignment: Assignment<AtomicConstraintId>,
        child: NodeId,
        derived_fuel: Option<u16>,
        process_node: &ProcessNode<'_, 'db, 'budget, B, ()>,
    ) -> ControlFlow<B> {
        // Don't bother adding the assignment and checking the sequent map if the edge takes us to
        // the ALWAYS_FALSE terminal.
        if let (Polarity::Positive, ALWAYS_FALSE) | (Polarity::Negative, ALWAYS_TRUE) =
            (polarity, child)
        {
            return ControlFlow::Continue(());
        }

        self.visit_assignment(
            db,
            env,
            storage,
            path,
            assignment,
            derived_fuel,
            &|this, storage, path| process_node(this, storage, path, polarity, child),
        )
    }

    #[expect(clippy::too_many_arguments)]
    fn visit_assignment<B: From<ProjectionError>>(
        &mut self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        storage: &mut ConstraintSetStorage<'db>,
        path: &mut PathAssignments<'db>,
        assignment: Assignment<AtomicConstraintId>,
        derived_fuel: Option<u16>,
        process_satisfied: &ProcessSatisfied<'_, 'db, 'budget, B>,
    ) -> ControlFlow<B> {
        path.walk_edge(
            db,
            env,
            storage,
            self.inferable,
            assignment,
            self.unspecialized_type_var_policy,
            derived_fuel,
            self.context.limits.construction,
            |storage, path, extension| {
                let Some(extension) = extension else {
                    return ControlFlow::Continue(());
                };
                self.visit_implied_diagrams(
                    db,
                    env,
                    storage,
                    path,
                    extension.diagrams,
                    process_satisfied,
                )
            },
        )
    }

    #[expect(clippy::too_many_arguments)]
    fn visit_node_and_then<B: From<ProjectionError>>(
        &mut self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        storage: &mut ConstraintSetStorage<'db>,
        path: &mut PathAssignments<'db>,
        polarity: Polarity,
        node: NodeId,
        derived_fuel: Option<u16>,
        validations: Option<&Validations<'db>>,
        process_satisfied: &ProcessSatisfied<'_, 'db, 'budget, B>,
    ) -> ControlFlow<B> {
        self.context.limits.visit_node().map_break(B::from)?;
        match (polarity, node) {
            (Polarity::Positive, ALWAYS_FALSE) | (Polarity::Negative, ALWAYS_TRUE) => {
                ControlFlow::Continue(())
            }
            (Polarity::Positive, ALWAYS_TRUE) | (Polarity::Negative, ALWAYS_FALSE) => {
                process_satisfied(self, storage, path)
            }
            _ => self.visit_constraint(
                db,
                env,
                storage,
                path,
                polarity,
                node,
                derived_fuel,
                validations,
                &|this, storage, path, polarity, child| {
                    this.visit_node_and_then(
                        db,
                        env,
                        storage,
                        path,
                        polarity,
                        child,
                        derived_fuel,
                        validations,
                        process_satisfied,
                    )
                },
            ),
        }
    }

    #[expect(clippy::too_many_arguments)]
    fn visit_existential_constraint<B: From<ProjectionError>>(
        &mut self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        storage: &mut ConstraintSetStorage<'db>,
        path: &mut PathAssignments<'db>,
        polarity: Polarity,
        interior: InteriorNodeData,
        existential_body: NodeId,
        locals: &Support,
        derived_fuel: Option<u16>,
        validations: Option<&Validations<'db>>,
        process_node: &ProcessNode<'_, 'db, 'budget, B, ()>,
    ) -> ControlFlow<B> {
        let (if_holds, if_not_holds) = match polarity {
            Polarity::Positive => (interior.if_true, interior.if_false),
            Polarity::Negative => (
                continue_if_ok(interior.if_true.or(
                    storage,
                    interior.if_uncertain,
                    self.context.limits.construction,
                ))?,
                continue_if_ok(interior.if_false.or(
                    storage,
                    interior.if_uncertain,
                    self.context.limits.construction,
                ))?,
            ),
        };

        // Walk the outgoing edge that depends on the existential holding. If we find any candidate
        // solutions, walk the existential's body to make sure there are valid existential
        // solutions that are compatible with that candidate solution.
        self.visit_node_and_then(
            db,
            env,
            storage,
            path,
            polarity,
            if_holds,
            derived_fuel,
            validations,
            &|this, storage, path| {
                // Note that we never negate existential's body, even when we are walking the
                // negation of the existential _node_.
                path.with_quantified_typevars(locals, |path| {
                    process_node(this, storage, path, Polarity::Positive, existential_body)
                })
            },
        )?;

        // Under positive polarity, the existential's `if_uncertain` edge holds regardless of
        // whether the quantifier itself holds, so we don't need to check the body.
        if polarity == Polarity::Positive {
            process_node(self, storage, path, polarity, interior.if_uncertain)?;
        }

        // Last, walk the outgoing edge that depends on the existential _not_ holding. For each
        // candidate solution, we check whether the existential's body has any solutions _given
        // that candidate solution_.
        self.visit_node_and_then(
            db,
            env,
            storage,
            path,
            polarity,
            if_not_holds,
            derived_fuel,
            validations,
            &|this, storage, path| {
                // Note that we never negate existential's body, even when we are walking the
                // negation of the existential _node_.
                let has_any_solutions = path
                    .with_quantified_typevars(locals, |path| {
                        this.node_is_satisfiable_on_path(
                            db,
                            env,
                            storage,
                            path,
                            Polarity::Positive,
                            existential_body,
                            validations,
                        )
                    })
                    .map_break(B::from)?;
                if has_any_solutions {
                    // Conservatively reject this candidate solution if the existential has at
                    // least one solution.
                    return ControlFlow::Continue(());
                }
                process_node(this, storage, path, Polarity::Positive, ALWAYS_TRUE)
            },
        )
    }

    /// Returns whether we can reach the `true` terminal of `diagram` using only what
    /// we already know about its atoms on the current path.
    ///
    /// We can always follow an `if_uncertain` edge. We can follow a guarded edge only
    /// if the path establishes the corresponding assignment. Otherwise we may still
    /// satisfy the diagram by adding assignments.
    fn already_satisfied(
        &mut self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        storage: &mut ConstraintSetStorage<'db>,
        path: &PathAssignments<'db>,
        diagram: &CachedDiagram<'db>,
    ) -> ControlFlow<ProjectionError, bool> {
        let mut pending = SmallVec::<[_; 4]>::from_slice(&[diagram.constraints.node]);
        let mut seen = FxHashSet::default();
        while let Some(node) = pending.pop() {
            self.context.limits.visit_node()?;
            match node {
                ALWAYS_TRUE => return ControlFlow::Continue(true),
                ALWAYS_FALSE => continue,
                _ if !seen.insert(node) => continue,
                _ => {}
            }
            let interior = diagram.constraints.interior(node);
            pending.push(interior.if_uncertain);
            let post = diagram.atom(interior.constraint);
            if let Some(value) = path.assigned_value(storage, post) {
                pending.push(if value {
                    interior.if_true
                } else {
                    interior.if_false
                });
            } else if path.positive_constraints().any(|(ante, _)| {
                storage
                    .atomic_constraint_data(ante)
                    .directly_implies(db, env, post)
            }) {
                // The path may already imply an atom that sequent discovery hasn't seen yet.
                // For example, `T = str` proves every `Literal["..."] ≤ T` in a union without
                // having to propagate each literal as a new assignment.
                pending.push(interior.if_true);
            }
        }
        ControlFlow::Continue(false)
    }

    fn visit_implied_diagrams<B: From<ProjectionError>>(
        &mut self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        storage: &mut ConstraintSetStorage<'db>,
        path: &mut PathAssignments<'db>,
        mut diagrams: Range<usize>,
        process_satisfied: &ProcessSatisfied<'_, 'db, 'budget, B>,
    ) -> ControlFlow<B> {
        while let Some(index) = diagrams.next() {
            let (diagram, fuel) = path.implied_diagram(index);
            let resume = |this: &mut Self,
                          storage: &mut ConstraintSetStorage<'db>,
                          path: &mut PathAssignments<'db>| {
                this.visit_implied_diagrams(
                    db,
                    env,
                    storage,
                    path,
                    diagrams.clone(),
                    process_satisfied,
                )
            };
            // The direct walk below only interns atoms. An existential also needs its
            // body and its local type variables in the current builder.
            if diagram
                .constraints
                .nonterminal()
                .node_supports(diagram.constraints.node)
                .quantified
                .iter()
                .next()
                .is_some()
            {
                let (node, order) = continue_if_ok(storage.load_with_provenance(
                    db,
                    env,
                    &diagram.constraints,
                    Some(diagram.provenance),
                    self.context.limits.construction,
                ))?;
                let order = storage.calculate_source_orders(order);
                for atom in node.atoms_by_source_order(storage, &order) {
                    self.source_orders.insert(atom);
                    path.seed_implied_atom(atom);
                }
                let previous = self.inferable;
                self.inferable = previous.merge(db, node.quantified_typevars(db, storage));
                let result = self.visit_node_and_then(
                    db,
                    env,
                    storage,
                    path,
                    Polarity::Positive,
                    node,
                    Some(fuel),
                    None,
                    &resume,
                );
                self.inferable = previous;
                return result;
            }
            // A single alternative established by the current path discharges the implication.
            // Exploring the others can introduce redundant bounds and trigger more implications.
            // Even interning the atoms of a redundant conclusion can give later diagrams
            // an exponentially worse variable order when we load them into this builder.
            if self
                .already_satisfied(db, env, storage, path, diagram)
                .map_break(B::from)?
            {
                continue;
            }
            // Preserve discovery order independently of the order in which we visit edges.
            for atom in diagram.atoms() {
                let local = storage.intern_atomic_constraint(db, env, atom);
                self.source_orders.insert(local);
                path.seed_implied_atom(local);
            }
            return self.visit_implied_node(
                db,
                env,
                storage,
                path,
                diagram,
                diagram.constraints.node,
                fuel,
                &resume,
            );
        }
        process_satisfied(self, storage, path)
    }

    // Only resume the cached walk once we've satisfied all the diagrams, since
    // the cache key doesn't include the continuation.
    #[expect(clippy::too_many_arguments)]
    fn visit_implied_node<B: From<ProjectionError>>(
        &mut self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        storage: &mut ConstraintSetStorage<'db>,
        path: &mut PathAssignments<'db>,
        diagram: &CachedDiagram<'db>,
        node: NodeId,
        fuel: u16,
        process_satisfied: &ProcessSatisfied<'_, 'db, 'budget, B>,
    ) -> ControlFlow<B> {
        if self.remaining_valid == Some(0) {
            return ControlFlow::Continue(());
        }
        self.context.limits.visit_node().map_break(B::from)?;
        match node {
            ALWAYS_FALSE => ControlFlow::Continue(()),
            ALWAYS_TRUE => process_satisfied(self, storage, path),
            _ => {
                // Follow edges in the owned diagram. Only the assignments on the path
                // need IDs from the current builder. Rebuilding the diagram in that
                // builder's order can separate correlated atoms and take exponential space.
                let interior = diagram.constraints.interior(node);
                let atom = diagram.atom(interior.constraint);
                let atom = storage.intern_atomic_constraint(db, env, atom);
                // In positive polarity, the edge visitor passes each child straight back
                // to us, so it never looks up an owned node ID in the current builder.
                self.visit_atomic_constraint(
                    db,
                    env,
                    storage,
                    path,
                    Polarity::Positive,
                    interior,
                    atom,
                    Some(fuel),
                    &|this, storage, path, _, child| {
                        this.visit_implied_node(
                            db,
                            env,
                            storage,
                            path,
                            diagram,
                            child,
                            fuel,
                            process_satisfied,
                        )
                    },
                )
            }
        }
    }

    fn declared_constraint(
        &self,
        db: &'db dyn Db,
        typevar: BoundTypeVarInstance<'db>,
    ) -> DeclaredConstraintSolution<'db> {
        self.declared_constraint_solutions
            .get(&typevar.identity(db))
            .copied()
            .unwrap_or(DeclaredConstraintSolution::Unrestricted)
    }

    fn with_declared_constraint_solution<R>(
        &mut self,
        db: &'db dyn Db,
        bound_typevar: BoundTypeVarInstance<'db>,
        declared_constraint_solution: DeclaredConstraintSolution<'db>,
        f: impl FnOnce(&mut Self) -> R,
    ) -> R {
        let identity = bound_typevar.identity(db);
        self.declared_constraint_solutions
            .insert(identity, declared_constraint_solution);
        let result = f(self);
        self.declared_constraint_solutions.remove(&identity);
        result
    }

    fn visit_constraints_and_then<B: From<ProjectionError>>(
        &mut self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        storage: &mut ConstraintSetStorage<'db>,
        path: &mut PathAssignments<'db>,
        constraints: &[AtomicConstraintId],
        process_satisfied: &ProcessSatisfied<'_, 'db, 'budget, B>,
    ) -> ControlFlow<B> {
        let Some((constraint, constraints)) = constraints.split_first() else {
            return process_satisfied(self, storage, path);
        };
        self.source_orders.insert(*constraint);
        self.visit_assignment(
            db,
            env,
            storage,
            path,
            constraint.when_true(),
            None,
            &|this, storage, path| {
                this.visit_constraints_and_then(
                    db,
                    env,
                    storage,
                    path,
                    constraints,
                    process_satisfied,
                )
            },
        )
    }

    fn candidate_evidence<B: From<ProjectionError>>(
        &self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        storage: &mut ConstraintSetStorage<'db>,
        path: &PathAssignments<'db>,
        constraints: impl Iterator<Item = AtomicConstraintId>,
        bound_typevar: BoundTypeVarInstance<'db>,
    ) -> ControlFlow<B, Option<CandidateTypeVarSolution<'db>>> {
        let mut evidence = CandidateTypeVarSolver::default();
        for constraint in constraints {
            // A witness is local to its existential body. Like final solution construction,
            // candidate evidence must use the derived outer constraints instead of retaining
            // bounds that mention that witness.
            if path
                .quantified_typevars
                .overlaps_with(storage.constraint_support(constraint.into_inner()))
            {
                continue;
            }
            let constraint = storage.atomic_constraint_data(constraint);
            if constraint
                .subjects()
                .any(|subject| subject.is_same_typevar_as(db, bound_typevar))
                && constraint.provides_candidate_evidence(
                    db,
                    env,
                    constraint.as_concrete().map(|(_, bound)| bound),
                    UnspecializedTypeVarPolicy::Ignore,
                )
            {
                evidence.add_constraint(db, bound_typevar, constraint);
            }
        }
        continue_if_ok(evidence.finish(db, env, bound_typevar, self.inferable, &self.context))
    }

    /// Check an inferable variable's lower bound against its declared upper bound without
    /// restricting caller-fixed variables.
    ///
    /// For example, if `S <= T`, `T: str`, `T` is inferable, and `S` is fixed by the caller, the
    /// ordinary path walk can derive `S <= str` and accept the path under that condition. That
    /// condition must instead hold for every specialization permitted by `S`'s own declaration;
    /// an unconstrained `S` might be `int`.
    ///
    /// TODO(#29027): Scoped quantifiers may allow this check to be expressed more directly by
    /// universally quantifying the caller-fixed variables.
    fn inferred_lower_satisfies_upper_bound(
        &mut self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        storage: &mut ConstraintSetStorage<'db>,
        path: &mut PathAssignments<'db>,
        bound_typevar: BoundTypeVarInstance<'db>,
    ) -> ControlFlow<Break, bool> {
        if !bound_typevar.is_inferable(db, self.inferable) {
            return ControlFlow::Continue(true);
        }
        let Some(bound) = bound_typevar.typevar(db).upper_bound(db, env) else {
            return ControlFlow::Continue(true);
        };
        let mut lower_bounds = SmallVec::<[(AtomicConstraintId, Type<'db>); 4]>::new();
        let mut has_lower_inference = false;
        let mut has_symbolic_lower = false;
        // Inference or mixed lower bounds determine whether a solution is chosen, but validity
        // lower bounds also contribute to that solution.
        for (constraint, source) in path.positive_constraints() {
            // `binary_lower_bound_visits` counts this visit for every bound on an eligible path.
            self.context.limits.visit_node().map_break(Break::Limits)?;
            if path.constraint_is_substituted(constraint) {
                continue;
            }
            let data = storage.atomic_constraint_data(constraint);
            if let Some(lower) = data.lower_bound_for(db, bound_typevar) {
                has_lower_inference |= data.provenance() != ConstraintProvenance::VALIDITY;
                has_symbolic_lower |= *self.symbolic_lowers.entry(lower).or_insert_with(|| {
                    any_over_type_expanding_aliases(db, env, lower, Type::is_type_var)
                });
                lower_bounds.push((source, lower));
            }
        }
        if !has_lower_inference || !has_symbolic_lower {
            return ControlFlow::Continue(true);
        }
        lower_bounds.sort_by_cached_key(|(source, _)| {
            self.source_orders
                .get_index_of(source)
                .unwrap_or(usize::MAX)
        });
        let lower = UnionType::from_elements(db, env, lower_bounds.into_iter().map(|(_, ty)| ty));
        // Normalization can remove all type variables, as in `S | object`.
        if !any_over_type_expanding_aliases(db, env, lower, Type::is_type_var) {
            return ControlFlow::Continue(true);
        }

        // Leave relationships involving variables still being inferred to the path walk, which
        // can solve them jointly. Checking them independently would lose those relationships.
        let has_inferable = |nested: Type<'db>| {
            nested
                .as_typevar()
                .is_some_and(|typevar| typevar.is_inferable(db, self.inferable))
        };
        if any_over_type_expanding_aliases(db, env, lower, has_inferable)
            || any_over_type_expanding_aliases(db, env, bound, has_inferable)
        {
            return ControlFlow::Continue(true);
        }

        let relation = lower.when_assignable_to_owned(db, env, bound, self.inferable);
        let (node, source_order) =
            continue_if_ok(storage.load(db, env, &relation, self.context.limits.construction))?;
        if node == ALWAYS_TRUE {
            return ControlFlow::Continue(true);
        }
        if node == ALWAYS_FALSE {
            return ControlFlow::Continue(false);
        }
        let source_orders = storage.calculate_source_orders(source_order);
        // Test the negation from an empty path: the evidence path may itself constrain a fixed
        // typevar, but the declared bound has to hold for every allowed specialization of it.
        // This relation can introduce its own existential witnesses. Give it its own walker
        // so that we prepare validations for those witnesses, sharing the remaining budget.
        let limits = super::SolutionLimits {
            traversal: self.context.limits.traversal.take(),
            construction: self.context.limits.construction,
        };
        let (walker, mut relation_path) = Self::for_node(
            db,
            env,
            storage,
            source_orders,
            self.inferable,
            SolutionContext {
                limits,
                cache: self.context.cache,
            },
            node,
        );
        let mut walker =
            walker.with_unspecialized_type_var_policy(self.unspecialized_type_var_policy);
        let has_counterexample =
            walker.has_valid_solution(db, env, storage, Polarity::Negative, &mut relation_path);
        self.context.limits.traversal = walker.context.limits.traversal;
        has_counterexample
            .map_break(Break::Limits)
            .map_continue(|found| !found)
    }

    /// Give a skipped choice the source position it would get in `visit_constraints_and_then`.
    /// A later path may admit this choice alongside others. Its solutions must not be ordered
    /// by which choices happened to pass validation on earlier paths.
    fn record_skipped_choice(&mut self, choice: &DeclaredConstraint<'db>) {
        if let Some(assignments) = &choice.constraints {
            for &assignment in assignments {
                self.source_orders.insert(assignment);
            }
        }
    }

    /// Returns the assignments for a declared choice that admits the original evidence.
    /// This check is independent of extending the path with those assignments. In particular,
    /// selecting a choice must not specialize a caller's fixed typevar to make it fit.
    fn compatible_assignments<'a, B: From<ProjectionError>>(
        &mut self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        storage: &mut ConstraintSetStorage<'db>,
        evidence: &CandidateTypeVarSolution<'db>,
        choice: &'a DeclaredConstraint<'db>,
    ) -> ControlFlow<B, Option<&'a [AtomicConstraintId]>> {
        let Some(assignments) = choice.constraints.as_deref() else {
            return ControlFlow::Continue(None);
        };
        let compatible = continue_if_ok(
            self.declared_constraint_accepts_bounds(
                db,
                env,
                storage,
                choice.constrained_ty,
                evidence.evidence_lower,
                evidence
                    .upper
                    .iter_evidence_without_validity(EvidenceSource::All),
            ),
        )?;
        if !compatible {
            self.record_skipped_choice(choice);
        }
        ControlFlow::Continue(compatible.then_some(assignments))
    }

    fn declared_constraint_accepts_bounds(
        &self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        storage: &mut ConstraintSetStorage<'db>,
        constrained_ty: Type<'db>,
        lower: Option<Type<'db>>,
        uppers: impl Iterator<Item = Type<'db>>,
    ) -> Result<bool, ProjectionError> {
        let construction = self.context.limits.construction;
        let assignable = |storage: &mut ConstraintSetStorage<'db>, lower: Type<'db>, upper| {
            let relation = lower.when_assignable_to_owned(db, env, upper, self.inferable);
            storage.load(db, env, &relation, construction)
        };
        let (when_lower, lower_order) = match lower {
            Some(lower) => assignable(storage, lower, constrained_ty.top_materialization(db, env))?,
            None => (ALWAYS_TRUE, None),
        };
        if when_lower == ALWAYS_FALSE {
            return Ok(false);
        }
        let mut uppers = uppers.peekable();
        let (mut when_upper, mut upper_order) = (ALWAYS_TRUE, None);
        if uppers.peek().is_some() {
            let constraint_lower = constrained_ty.bottom_materialization(db, env);
            for upper in uppers {
                let (next, next_order) = assignable(storage, constraint_lower, upper)?;
                when_upper = when_upper.and(storage, next, construction)?;
                if when_upper == ALWAYS_FALSE {
                    return Ok(false);
                }
                upper_order = storage.ordered_source_order(upper_order, next_order);
            }
        }
        let when = when_lower.and(storage, when_upper, construction)?;
        let when_source_order = storage.ordered_source_order(lower_order, upper_order);
        Ok(!when.is_unsatisfiable(
            db,
            env,
            storage,
            self.inferable,
            when_source_order,
            Polarity::Positive,
            self.context.nested(),
        )?)
    }

    /// Finds evidence that excludes every declared constraint without relying on both sides of
    /// the inferred range together. A conflict between otherwise valid bounds is not itself a
    /// violation of the type variable's declaration.
    fn constraint_failure_evidence(
        &mut self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        storage: &mut ConstraintSetStorage<'db>,
        evidence: &CandidateTypeVarSolution<'db>,
        constrained: &Constrained<'db>,
    ) -> Result<Option<ConstraintFailureEvidence<'db>>, ProjectionError> {
        let excludes_all = |this: &Self,
                            storage: &mut ConstraintSetStorage<'db>,
                            lower: Option<Type<'db>>,
                            upper: &[Type<'db>]| {
            if lower.is_none() && upper.is_empty() {
                return Ok(false);
            }
            for declared in &constrained.declared_constraints {
                if this.declared_constraint_accepts_bounds(
                    db,
                    env,
                    storage,
                    declared.constrained_ty,
                    lower,
                    upper.iter().copied(),
                )? {
                    return Ok(false);
                }
            }
            Ok::<_, ProjectionError>(true)
        };
        if let Some(lower) = evidence.inference_lower()
            && excludes_all(self, storage, Some(lower), &[])?
        {
            return Ok(Some(ConstraintFailureEvidence::Lower(lower)));
        }

        // The projected path may contain derived constraints such as `T <= Never`, and source
        // order also contains constraints from other alternatives. Only collect individual bounds
        // from the original relation when it is a single conjunction: then each positive edge
        // necessarily applies to the whole relation. Both
        // a second live branch and an uncertain branch rule out that interpretation. Charge this
        // scan to the traversal budget because diagnostic collection can occur on many paths.
        let bound_typevar = evidence.bound_typevar;
        let mut upper_bounds = Vec::new();
        let mut current = self.original_node;
        loop {
            self.context.limits.visit_node().continue_ok()?;
            let interior = match current.node() {
                Node::AlwaysTrue => break,
                Node::AlwaysFalse => {
                    upper_bounds.clear();
                    break;
                }
                Node::Interior(_) => storage.interior_node_data(current),
            };
            if interior.if_uncertain != ALWAYS_FALSE
                || (interior.if_true != ALWAYS_FALSE && interior.if_false != ALWAYS_FALSE)
            {
                upper_bounds.clear();
                break;
            }
            if interior.if_true == ALWAYS_FALSE {
                current = interior.if_false;
                continue;
            }
            current = interior.if_true;
            let Some(constraint_id) = interior.constraint.as_atomic(storage) else {
                continue;
            };
            let constraint = storage.atomic_constraint_data(constraint_id);
            if let Some(upper) = constraint.upper_bound_for(db, bound_typevar)
                && constraint.provides_candidate_evidence(
                    db,
                    env,
                    Some(upper),
                    UnspecializedTypeVarPolicy::Ignore,
                )
            {
                let order = self
                    .source_orders
                    .get_index_of(&constraint_id)
                    .unwrap_or(usize::MAX);
                upper_bounds.push((order, upper));
            }
        }
        upper_bounds.sort_by_key(|(order, _)| *order);
        let mut unique = FxIndexSet::default();
        unique.extend(upper_bounds.into_iter().map(|(_, upper)| upper));
        let has_never = unique.shift_remove(&Type::Never);
        let upper_bounds: Box<[_]> = unique.into_iter().collect();

        if excludes_all(self, storage, None, &upper_bounds)? {
            return Ok(Some(ConstraintFailureEvidence::Upper(upper_bounds)));
        }
        if has_never && excludes_all(self, storage, None, &[Type::Never])? {
            return Ok(Some(ConstraintFailureEvidence::Upper(Box::new([
                Type::Never,
            ]))));
        }
        // The solver can still establish an upper-bound failure after projection, even when the
        // original relation has alternatives or no longer contains the individual clauses.
        let inferred_upper: Vec<_> = evidence
            .upper
            .iter_evidence_without_validity(EvidenceSource::All)
            .collect();
        Ok(excludes_all(self, storage, None, &inferred_upper)?
            .then_some(ConstraintFailureEvidence::UpperUnknown))
    }

    /// Having found a satisfiable path in the BDD, validates that path against the declared upper
    /// bound (TODO and constraints) of all relevant typevars.
    fn validate_satisfied_path(
        &mut self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        storage: &mut ConstraintSetStorage<'db>,
        path: &mut PathAssignments<'db>,
        validations: Option<&Validations<'db>>,
        process_satisfied: &ProcessSatisfied<'_, 'db, 'budget, Break>,
    ) -> ControlFlow<Break> {
        let Some(validations) = validations else {
            return process_satisfied(self, storage, path);
        };

        // We have a path that represents a valid solution to the constraint set. Check if the
        // solution satisfies all of the typevars' declared upper bounds (TODO and constraints).
        let upper_bounds = validations.upper_bounds.as_slice();
        let constrained = validations.constrained.as_slice();
        self.validate_upper_bound(
            db,
            env,
            storage,
            path,
            upper_bounds,
            constrained,
            process_satisfied,
        )
    }

    /// We prepare each validation once for the whole diagram. An existential's locals
    /// have fresh identities, so their inferability is unambiguous wherever they occur.
    /// Only apply their validations on paths that actually enter the body.
    fn next_validation<'a, V>(
        &self,
        storage: &ConstraintSetStorage<'db>,
        path: &PathAssignments<'db>,
        mut remaining: &'a Slice<TypeVarId, V>,
    ) -> Option<(BoundTypeVarInstance<'db>, &'a V, &'a Slice<TypeVarId, V>)> {
        let supports = storage.node_supports(self.original_node)?;
        while let Some(((&typevar, validation), rest)) = remaining.split_first() {
            if !supports.quantified.contains(typevar) || path.quantified_typevars.contains(typevar)
            {
                return Some((storage.typevar_data(typevar), validation, rest));
            }
            remaining = rest;
        }
        None
    }

    #[expect(clippy::too_many_arguments)]
    fn validate_upper_bound(
        &mut self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        storage: &mut ConstraintSetStorage<'db>,
        path: &mut PathAssignments<'db>,
        upper_bounds: &Slice<TypeVarId, UpperBound>,
        constrained: &Slice<TypeVarId, Constrained<'db>>,
        process_satisfied: &ProcessSatisfied<'_, 'db, 'budget, Break>,
    ) -> ControlFlow<Break> {
        let Some((bound_typevar, upper_bound, upper_bounds)) =
            self.next_validation(storage, path, upper_bounds)
        else {
            // We've checked all typevars that have an upper bound. Next check the typevars with
            // declared constraints.
            return self.validate_constrained(
                db,
                env,
                storage,
                path,
                constrained,
                process_satisfied,
            );
        };

        let Some(constraints) = upper_bound.constraints.as_deref() else {
            // This upper bound is entirely unsatisfiable.
            return ControlFlow::Continue(());
        };

        if !self.inferred_lower_satisfies_upper_bound(db, env, storage, path, bound_typevar)? {
            return ControlFlow::Continue(());
        }

        // Verify that we can add all of the upper bound's constraints to the current path without
        // making it unsatisfiable. If we can, make a recursive call to check the next typevar with
        // an upper bound.
        self.visit_constraints_and_then(
            db,
            env,
            storage,
            path,
            constraints,
            &|this, storage, path| {
                this.validate_upper_bound(
                    db,
                    env,
                    storage,
                    path,
                    upper_bounds,
                    constrained,
                    process_satisfied,
                )
            },
        )
    }

    fn validate_constrained(
        &mut self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        storage: &mut ConstraintSetStorage<'db>,
        path: &mut PathAssignments<'db>,
        constrained: &Slice<TypeVarId, Constrained<'db>>,
        process_satisfied: &ProcessSatisfied<'_, 'db, 'budget, Break>,
    ) -> ControlFlow<Break> {
        let Some((bound_typevar, constrained_typevar, constrained)) =
            self.next_validation(storage, path, constrained)
        else {
            // We've checked all constrained typevars, and we now know that the candidate solution
            // is valid.
            return process_satisfied(self, storage, path);
        };

        // Constrained typevars are more complex than bounded typevars, since they introduce a
        // disjunction; and because they are _equivalence_ bounds, not _upper_ bounds. As long as
        // the candidate solution satisfies _at least one_ of the declared constraints, the
        // solution is valid.
        //
        // Naively, that means we would just check each of the declared constraints separately,
        // adding the respective equivalence bound to the current path. Because the constraint
        // gives an equivalence bound, this will "tighten" the solution to be exactly the declared
        // constraint, as long as the solution satisfies that constraint. If more than one declared
        // constraint is valid, we first prune them with a "tightest constraint wins" heuristic. If
        // there are still multiple valid declared constraints, it would be the caller's
        // responsibility to decide whether to report that as an ambiguous solve, or to do
        // something useful with the different possible solutions.
        //
        // However, if the candidate solution maps this typevar to a dynamic type, or to another
        // typevar, and that solution satisfies more than one declared constraint, then we _don't_
        // want to report separate tightened solutions for each compatible constraint. Rather, we
        // want to report the dynamic type or typevar itself as the solution.

        // First see if we should return a "family" solution. If multiple declared constraints are
        // satisfied, _and_ the solution is either dynamic or another typevar, then we can consider
        // using the solution as-is, rather than trying to force it to be exactly equal to one of
        // those constraints. (We call this a "family" solution since it's a single solution that
        // satisfies a family of compatible declared constraints.)
        //
        // Note that a fixed caller typevar can only be preserved when its constraints are a subset
        // of this typevar's constraints. A bounded typevar may specialize below its bound, so it
        // must be promoted to an individual declared constraint instead.
        let Some(evidence) = self.candidate_evidence(
            db,
            env,
            storage,
            path,
            path.positive_constraints()
                .map(|(constraint, _)| constraint),
            bound_typevar,
        )?
        else {
            // If the evidence is not satisfiable, then we can return early; none of the
            // constraints can possibly be satisfied.
            return ControlFlow::Continue(());
        };
        // A caller's constrained U can be the solution for T for every choice of U.
        // For example, U: (int, str) satisfies T: (int, str, bytes), even though neither
        // T = int nor T = str works for every U.
        let inferable = self.inferable;
        let is_witness = |ty: Type<'db>| {
            ty.as_typevar().is_some_and(|var| {
                !var.is_inferable(db, inferable)
                    && var.can_specialize_typevar(db, env, bound_typevar)
            })
        };
        let mut witnesses = SmallVec::<[_; 2]>::new();
        if inferable != TypeVarSet::All {
            let bounds = path.positive_constraints().filter_map(|(id, _)| {
                let (subject, ty) = storage.atomic_constraint_data(id).as_concrete()?;
                subject.is_same_typevar_as(db, bound_typevar).then_some(ty)
            });
            // Prefer the combined lower bound when both ends of the range are possible solutions.
            for ty in evidence.evidence_lower.into_iter().chain(bounds) {
                if is_witness(ty) && !witnesses.contains(&ty) {
                    witnesses.push(ty);
                }
            }
        }
        let try_witness = |this: &mut Self,
                           storage: &mut ConstraintSetStorage<'db>,
                           path: &mut PathAssignments<'db>,
                           witness: Type<'db>| {
            let satisfied = Cell::new(false);
            let check_candidate: &ProcessSatisfied<'_, 'db, 'budget, Break> =
                &|this, storage, path| {
                    if this
                        .pending_candidate_solution(db, env, storage, path, None)?
                        .is_some()
                    {
                        satisfied.set(true);
                        return process_satisfied(this, storage, path);
                    }
                    ControlFlow::Continue(())
                };

            // With a lower bound L, prefer a declared choice C over a fixed U if
            // L <= C <= U for every specialization. If L is U itself, it is already
            // the narrowest possible solution.
            //
            // TODO: Rank viable fixed typevars and declared choices together in
            // `preferred_constraint`. Stop at the first valid candidate only when
            // it is preferred over all remaining candidates.
            if let Some(lower) = evidence.evidence_lower
                && lower != witness
                && let Some(preferred) =
                    constrained_typevar.preferred_constraint(db, env, true, |idx| {
                        let declared = &constrained_typevar.declared_constraints[idx];
                        declared.constraints.is_some()
                            && lower.is_subtype_of(db, env, declared.constrained_ty)
                            && declared.constrained_ty.is_subtype_of(db, env, witness)
                    })
            {
                this.validate_single_declared_constraint(
                    db,
                    env,
                    storage,
                    path,
                    bound_typevar,
                    &evidence,
                    &constrained_typevar.declared_constraints[preferred],
                    constrained,
                    check_candidate,
                )?;
                if satisfied.get() {
                    return ControlFlow::Continue(true);
                }
            }

            let equality = ConcreteEquivalenceBound::new(
                ConstraintProvenance::VALIDITY,
                bound_typevar,
                witness,
            );
            let equality = storage.intern_atomic_constraint(db, env, equality.into());
            this.visit_constraints_and_then(
                db,
                env,
                storage,
                path,
                &[equality],
                &|this, storage, path| {
                    this.validate_constrained(db, env, storage, path, constrained, check_candidate)
                },
            )?;
            ControlFlow::Continue(satisfied.into_inner())
        };
        for &witness in &witnesses {
            if try_witness(self, storage, path, witness)? {
                return ControlFlow::Continue(());
            }
        }

        let has_no_evidence = evidence.evidence_lower.is_none()
            && !evidence
                .upper
                .has_evidence_without_validity(EvidenceSource::All);
        let is_preservable_typevar = |typevar: BoundTypeVarInstance<'db>| {
            typevar.can_specialize_typevar(db, env, bound_typevar)
        };
        let mut bounds = evidence
            .evidence_lower
            .into_iter()
            .chain(evidence.as_single_upper_bound(db, env));
        let mut try_family_solution =
            has_no_evidence || evidence.has_only_non_concrete_evidence == Some(true);
        let mut preserve = false;
        for peer in bounds.clone().filter_map(Type::as_typevar) {
            if is_preservable_typevar(peer) {
                try_family_solution = true;
            } else if peer.is_inferable(db, self.inferable) {
                if !bound_typevar.can_specialize_typevar(db, env, peer) {
                    try_family_solution = false;
                    break;
                }
                // For example, matching `[T](x: T) -> T` against `Callable[P, R]` gives
                // `T ≤ R`. The captured signature can bind T in the result, so we can
                // choose R = T without having to choose a particular T.
                try_family_solution = true;
                preserve = true;
            }
        }

        if try_family_solution && preserve {
            // A capture on a different path cannot supply the binder for this solution.
            let captures = self.requested_typevars.captured_typevars(db, storage, || {
                path.positive_constraints().map(|(id, _)| id)
            });
            try_family_solution = bound_typevar.is_inferable(db, captures);
        }

        if try_family_solution {
            // Keeping the original binder exposes all its declared choices to the caller.
            let required_choices = if preserve {
                constrained_typevar.declared_constraints.len()
            } else {
                2
            };
            let has_preservable_typevar_evidence = preserve
                || bounds.any(|ty| {
                    any_over_type(db, env, ty, false, |ty| {
                        ty.as_typevar().is_some_and(is_preservable_typevar)
                    })
                });

            // Visit all choices in both family checks, even after two match. Walking a choice
            // can discover implications that affect solutions on later paths.
            let mut potentially_satisfied_constraint_count = 0;
            for declared_constraint in &constrained_typevar.declared_constraints {
                let Some(constraints) = declared_constraint.constraints.as_deref() else {
                    continue;
                };

                let satisfied = Cell::new(false);
                self.visit_constraints_and_then(
                    db,
                    env,
                    storage,
                    path,
                    constraints,
                    &|_this, _storage, _path| {
                        // We don't need to use pending_candidate_solution here to verify that the
                        // solution is actually valid, because we can accept false positives. We
                        // will catch the failure when we fall through to the full family solution
                        // check below.
                        satisfied.set(true);
                        ControlFlow::Continue(())
                    },
                )?;

                if satisfied.into_inner() {
                    potentially_satisfied_constraint_count += 1;
                }
            }

            if potentially_satisfied_constraint_count >= required_choices {
                // We're eligible to return a family solution, but first we need to find it! First
                // check any remaining constrained typevars with _no_ validity assignment for this
                // typevar.
                let previously_pending = self.pending.len();
                let has_family_solution = Cell::new(false);
                let individual_solution_is_required = Cell::new(false);
                self.validate_constrained(
                    db,
                    env,
                    storage,
                    path,
                    constrained,
                    &|this, storage, path| {
                        // Check which declared constraints are compatible with this complete
                        // solution for the remaining constrained typevars. Note that we _don't_
                        // update the candidate solution for those declared constraints — we want
                        // to return the family solution, after all. We just want to make sure that
                        // the individual declared constraints don't _invalidate_ that solution.
                        let mut satisfied_constraint_count = 0;
                        for declared_constraint in &constrained_typevar.declared_constraints {
                            let satisfied = Cell::new(false);
                            let assignments = if has_preservable_typevar_evidence {
                                declared_constraint.constraints.as_deref()
                            } else {
                                this.compatible_assignments(
                                    db,
                                    env,
                                    storage,
                                    &evidence,
                                    declared_constraint,
                                )?
                            };
                            if let Some(constraints) = assignments {
                                this.visit_constraints_and_then(
                                    db,
                                    env,
                                    storage,
                                    path,
                                    constraints,
                                    &|this, storage, path| {
                                        let solution = this.pending_candidate_solution(
                                            db, env, storage, path, None,
                                        )?;
                                        if solution.is_some() {
                                            satisfied.set(true);
                                        }
                                        ControlFlow::Continue(())
                                    },
                                )?;
                            }
                            if satisfied.into_inner() {
                                satisfied_constraint_count += 1;
                            }
                        }

                        if satisfied_constraint_count == 0 {
                            return ControlFlow::Continue(());
                        }
                        if satisfied_constraint_count < required_choices {
                            individual_solution_is_required.set(true);
                            return ControlFlow::Continue(());
                        }

                        has_family_solution.set(true);
                        if preserve {
                            this.with_declared_constraint_solution(
                                db,
                                bound_typevar,
                                DeclaredConstraintSolution::Preserve,
                                |this| process_satisfied(this, storage, path),
                            )
                        } else {
                            process_satisfied(this, storage, path)
                        }
                    },
                )?;

                if has_family_solution.into_inner() && !individual_solution_is_required.into_inner()
                {
                    return ControlFlow::Continue(());
                }

                // If any viable path needs individual solutions, discard the tentative
                // families and check each declared choice below.
                self.pending.truncate(previously_pending);
            }
        }

        // We cannot return only family solutions, so also check which individual declared
        // constraints can be used in the solution.
        let previously_pending = self.pending.len();
        let has_lower_bound_evidence = path.positive_constraints().any(|(constraint, _)| {
            let constraint = storage.atomic_constraint_data(constraint);
            constraint.lower_bound_for(db, bound_typevar).is_some()
        });

        // A constraint preferred over every potentially valid alternative will also be preferred
        // over any subset of those alternatives. Try it first so that a successful branch can
        // discard the dominated alternatives before they multiply with later typevars.
        let preferred =
            constrained_typevar.preferred_constraint(db, env, has_lower_bound_evidence, |idx| {
                constrained_typevar.declared_constraints[idx]
                    .constraints
                    .is_some()
            });
        if let Some(preferred) = preferred
            && self.validate_single_declared_constraint(
                db,
                env,
                storage,
                path,
                bound_typevar,
                &evidence,
                &constrained_typevar.declared_constraints[preferred],
                constrained,
                process_satisfied,
            )?
        {
            return ControlFlow::Continue(());
        }

        let constraint_count = constrained_typevar.declared_constraints.len();
        let mut constraint_satisfied = SmallVec::<[bool; 4]>::with_capacity(constraint_count);
        let mut constraint_solutions =
            SmallVec::<[Range<usize>; 4]>::with_capacity(constraint_count);
        for (idx, declared_constraint) in
            constrained_typevar.declared_constraints.iter().enumerate()
        {
            let start = self.pending.len();
            if preferred == Some(idx) {
                // We already checked this one above.
                constraint_satisfied.push(false);
                constraint_solutions.push(start..start);
                continue;
            }

            let satisfied = self.validate_single_declared_constraint(
                db,
                env,
                storage,
                path,
                bound_typevar,
                &evidence,
                declared_constraint,
                constrained,
                process_satisfied,
            )?;
            let end = self.pending.len();
            constraint_satisfied.push(satisfied);
            constraint_solutions.push(start..end);
        }

        let satisfied_constraint_count = constraint_satisfied
            .iter()
            .filter(|satisfied| **satisfied)
            .count();
        // For `T <= U | None`, `T = U` may work even if no single declared choice does.
        // Try these witnesses last so `T <= U | int` can still select a declared `int`.
        // Keep the union intact when checking each witness against the full path.
        if satisfied_constraint_count == 0 && inferable != TypeVarSet::All {
            for witness in evidence
                .upper
                .iter_evidence(EvidenceSource::All)
                .filter_map(|ty| ty.resolve_type_alias(db).as_union())
                .flat_map(|union| union.elements(db).iter().copied())
            {
                if !is_witness(witness) || witnesses.contains(&witness) {
                    continue;
                }
                if try_witness(self, storage, path, witness)? {
                    return ControlFlow::Continue(());
                }
                witnesses.push(witness);
            }
        }
        if satisfied_constraint_count <= 1 {
            return ControlFlow::Continue(());
        }

        // At this point, we know that more than one constraint was satisfied. Check to see if any
        // one of them is preferred over all of the others. If so, we prefer that single solution.
        let preferred =
            constrained_typevar.preferred_constraint(db, env, has_lower_bound_evidence, |idx| {
                constraint_satisfied[idx]
            });

        // If there was a single preferred constraint, remove the solutions from the other
        // constraints. Otherwise keep them all, and let the caller decide how to handle the
        // ambiguity.
        if let Some(best) = preferred {
            let solutions = &constraint_solutions[best];
            self.pending.truncate(solutions.end);
            self.pending.drain(previously_pending..solutions.start);
        }

        ControlFlow::Continue(())
    }

    #[expect(clippy::too_many_arguments)]
    fn validate_single_declared_constraint(
        &mut self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        storage: &mut ConstraintSetStorage<'db>,
        path: &mut PathAssignments<'db>,
        bound_typevar: BoundTypeVarInstance<'db>,
        evidence: &CandidateTypeVarSolution<'db>,
        declared_constraint: &DeclaredConstraint<'db>,
        constrained: &Slice<TypeVarId, Constrained<'db>>,
        process_satisfied: &ProcessSatisfied<'_, 'db, 'budget, Break>,
    ) -> ControlFlow<Break, bool> {
        let satisfied = Cell::new(false);
        let assignments =
            self.compatible_assignments(db, env, storage, evidence, declared_constraint)?;
        if let Some(constraints) = assignments {
            self.with_declared_constraint_solution(
                db,
                bound_typevar,
                DeclaredConstraintSolution::Individual(declared_constraint.constrained_ty),
                |this| {
                    this.visit_constraints_and_then(
                        db,
                        env,
                        storage,
                        path,
                        constraints,
                        &|this, storage, path| {
                            // The candidate solution satisfies this declared constraint, but we still
                            // need to check any remaining constrained typevars.
                            this.validate_constrained(
                                db,
                                env,
                                storage,
                                path,
                                constrained,
                                &|this, storage, path| {
                                    satisfied.set(true);
                                    process_satisfied(this, storage, path)
                                },
                            )
                        },
                    )
                },
            )?;
        }
        ControlFlow::Continue(satisfied.into_inner())
    }

    /// Create a pending candidate solution for the current path.
    ///
    /// This method is fallible because a path to the `true` terminal might still be unsatisfiable,
    /// if it introduces conflicting bounds for a typevar. (The sequent map _should_ detect most
    /// cases of conflicting bounds, but we have some final last-minute checks here to catch cases
    /// that the sequent map can't handle yet.)
    ///
    /// TODO(dcreager): I consider this a bug in the sequent map, which should be addressed in its
    /// own right, since there are many other methods that assume that a path to `true` terminal
    /// indicates satisfiability.
    fn pending_candidate_solution<B: From<ProjectionError>>(
        &mut self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        storage: &mut ConstraintSetStorage<'db>,
        path: &PathAssignments<'db>,
        typevar_violations: Option<
            &FxHashMap<BoundTypeVarInstance<'db>, SolutionViolationKind<'db>>,
        >,
    ) -> ControlFlow<B, Option<PendingCandidateSolution<'db>>> {
        // Visit the constraints in source order so that we construct any unions or intersections
        // in our type mappings in a stable order.
        let mut typevars = path.ordered_constraints(&self.source_orders);
        // Ignore any constraints that reference a quantified-away typevar. Those are local to
        // the existential's body, and should not leak outside. The sequent map should have
        // propagated any information about how the quantified-away typevars related to the
        // inferable typevars.
        typevars.retain(|(constraint, _, _)| {
            let constraint_support = storage.constraint_support(constraint.into_inner());
            !path.quantified_typevars.overlaps_with(constraint_support)
        });
        let source_orders = typevars
            .iter()
            .map(|(_, source_order, _)| *source_order)
            .collect();

        // Then collect the combined lower and upper bounds for each typevar.
        let mut mappings: FxIndexMap<BoundTypeVarInstance<'db>, CandidateTypeVarSolver<'db>> =
            FxIndexMap::default();

        let mut dependencies = Vec::new();
        for (id, _, is_original) in typevars {
            let constraint = storage.atomic_constraint_data(id);
            let subjects = self.candidate_subjects.entry(id).or_insert_with(|| {
                constraint.candidate_subjects(
                    db,
                    env,
                    storage,
                    self.inferable,
                    self.unspecialized_type_var_policy,
                )
            });
            let mut add_bound = |typevar| {
                let entry = mappings.entry(typevar);
                let index = entry.index();
                entry.or_default().add_constraint(db, typevar, constraint);
                (typevar, index)
            };
            let left = subjects[0].map(&mut add_bound);
            let right = subjects[1].map(add_bound);

            // A fixed or preserved endpoint is a symbolic bound. Deferring that bound
            // would assume we can still choose a specialization for it later.
            if let (Some((left, i)), Some((right, j))) = (left, right)
                && left.is_inferable(db, self.inferable)
                && right.is_inferable(db, self.inferable)
                && self.declared_constraint(db, left) != DeclaredConstraintSolution::Preserve
                && self.declared_constraint(db, right) != DeclaredConstraintSolution::Preserve
            {
                dependencies.resize_with(mappings.len(), SolutionDependencies::default);
                if dependencies[i].successors.insert(right, j).is_none() {
                    dependencies[j].predecessors += 1;
                }
                if matches!(constraint, AtomicConstraint::TypeVarEquivalence(_))
                    && dependencies[j].successors.insert(left, i).is_none()
                {
                    dependencies[i].predecessors += 1;
                }
            } else if is_original && constraint.provenance().is_evidence() {
                for (_, index) in [left, right].into_iter().flatten() {
                    mappings[index].has_original_evidence = true;
                }
            }
        }

        if !dependencies.is_empty() {
            dependencies.resize_with(mappings.len(), SolutionDependencies::default);
        }

        let mut violations = Vec::new();
        let mut typevars = Vec::with_capacity(mappings.len());
        for (bound_typevar, solver) in mappings {
            if let Some(node) = dependencies.get_mut(typevars.len())
                && (node.predecessors != 0 || !node.successors.is_empty())
            {
                node.lower = solver.lower.clauses.iter().copied().collect();
                node.has_original_evidence = solver.has_original_evidence;
                node.successors.shrink_to_fit();
            }
            let Some(mut solution) = continue_if_ok(solver.finish(
                db,
                env,
                bound_typevar,
                self.inferable,
                &self.context,
            ))?
            else {
                return ControlFlow::Continue(None);
            };
            solution.declared_constraint = self.declared_constraint(db, bound_typevar);
            let argument = match solution.declared_constraint.individual() {
                Some(ty) => Some(ty),
                None => solution
                    .has_lower_inference()
                    .then(|| solution.effective_lower(db, env, EvidenceSource::All)),
            };

            if let Some(typevar_violations) = typevar_violations
                && let Some(kind) = typevar_violations.get(&bound_typevar)
            {
                violations.push(SolutionViolation {
                    bound_typevar,
                    variance: solution.variance(),
                    kind: match kind {
                        SolutionViolationKind::UpperBound(_) => {
                            SolutionViolationKind::UpperBound(argument)
                        }
                        kind @ SolutionViolationKind::Constraints { .. } => kind.clone(),
                    },
                });
            }

            typevars.push(solution);
        }
        let typevars = typevars.into_boxed_slice();

        let validity = match typevar_violations {
            None => SolutionValidity::Valid,
            Some(_) if violations.is_empty() => return ControlFlow::Continue(None),
            Some(_) => SolutionValidity::Invalid(violations.into_boxed_slice()),
        };
        let candidate = CandidateSolution {
            typevars,
            dependencies: dependencies.into_boxed_slice(),
            validity,
        };
        let pending = PendingCandidateSolution {
            candidate,
            source_orders,
        };
        ControlFlow::Continue(Some(pending))
    }

    fn found_satisfied_path(
        &mut self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        storage: &mut ConstraintSetStorage<'db>,
        path: &PathAssignments<'db>,
    ) -> ControlFlow<Break, bool> {
        let Some(pending) = self.pending_candidate_solution(db, env, storage, path, None)? else {
            return ControlFlow::Continue(false);
        };
        self.context
            .limits
            .satisfied_path()
            .map_break(Break::Limits)?;
        self.pending.push(pending);
        ControlFlow::Continue(true)
    }

    /// Having already determined that a satisfiable path violates the declared upper bounds (TODO
    /// and constraints) of the relevant typevars, determines _which particular_ upper bounds or
    /// constraints were violated. Adds an [`Invalid`][SolutionValidity::Invalid] candidate
    /// solution for the path recording those violations, so that a later stage can transform them
    /// into useful diagnostics.
    fn attribute_typevar_failures(
        &mut self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        storage: &mut ConstraintSetStorage<'db>,
        path: &mut PathAssignments<'db>,
        mut upper_bounds: &Slice<TypeVarId, UpperBound>,
        mut constrained: &Slice<TypeVarId, Constrained<'db>>,
    ) -> ControlFlow<ProjectionError> {
        if let Some(remaining) = &mut self.remaining_failed_paths {
            let Some(next) = remaining.checked_sub(1) else {
                return ControlFlow::Break(ProjectionError::TraversalBudgetExceeded);
            };
            *remaining = next;
        }
        let mut violations = FxHashMap::default();

        while let Some((bound_typevar, upper_bound, rest)) =
            self.next_validation(storage, path, upper_bounds)
        {
            upper_bounds = rest;
            let satisfied = Cell::new(false);
            if self
                .inferred_lower_satisfies_upper_bound(db, env, storage, path, bound_typevar)
                .map_break(Break::expect_limits)?
                && let Some(constraints) = upper_bound.constraints.as_deref()
            {
                self.visit_constraints_and_then(
                    db,
                    env,
                    storage,
                    path,
                    constraints,
                    &|this, storage, path| {
                        let pending =
                            this.pending_candidate_solution(db, env, storage, path, None)?;
                        if pending.is_some() {
                            satisfied.set(true);
                        }
                        ControlFlow::Continue(())
                    },
                )?;
            }
            if !satisfied.into_inner() {
                violations.insert(bound_typevar, SolutionViolationKind::UpperBound(None));
            }
        }

        // Only constrained variables need the original evidence in source order.
        let inference_constraints = if constrained.is_empty() {
            Vec::new()
        } else {
            let mut constraints: Vec<_> = path.positive_constraints().collect();
            constraints.sort_by_key(|(_, source)| self.source_orders.get_index_of(source));
            constraints
        };
        while let Some((bound_typevar, constrained_typevar, rest)) =
            self.next_validation(storage, path, constrained)
        {
            constrained = rest;
            let Some(evidence) = self.candidate_evidence(
                db,
                env,
                storage,
                path,
                inference_constraints
                    .iter()
                    .map(|(constraint, _)| *constraint),
                bound_typevar,
            )?
            else {
                continue;
            };

            // One match rules out this typevar as the cause of the failure, but walking the
            // remaining compatible choices can discover implications for later paths.
            let satisfied = Cell::new(false);
            for declared_constraint in &constrained_typevar.declared_constraints {
                let assignments =
                    self.compatible_assignments(db, env, storage, &evidence, declared_constraint)?;
                if let Some(constraints) = assignments {
                    self.visit_constraints_and_then(
                        db,
                        env,
                        storage,
                        path,
                        constraints,
                        &|this, storage, path| {
                            let pending =
                                this.pending_candidate_solution(db, env, storage, path, None)?;
                            if pending.is_some() {
                                satisfied.set(true);
                            }
                            ControlFlow::Continue(())
                        },
                    )?;
                }
            }
            if !satisfied.into_inner()
                && let Some(evidence) = continue_if_ok(self.constraint_failure_evidence(
                    db,
                    env,
                    storage,
                    &evidence,
                    constrained_typevar,
                ))?
            {
                violations.insert(
                    bound_typevar,
                    SolutionViolationKind::Constraints {
                        constraints: constrained_typevar.typevar_constraints,
                        evidence,
                    },
                );
            }
        }

        // Complete validation failed, but no single declaration explains why. The declarations
        // are only inconsistent in combination, so there is no attributable candidate to retain.
        if violations.is_empty() {
            return ControlFlow::Continue(());
        }

        if let Some(pending) =
            self.pending_candidate_solution(db, env, storage, path, Some(&violations))?
        {
            self.context.limits.satisfied_path()?;
            self.pending.push(pending);
        }
        ControlFlow::Continue(())
    }

    pub(super) fn finish(mut self) -> CandidateSolutions<'db> {
        if self.pending.is_empty() {
            return CandidateSolutions::Unsatisfiable;
        }
        if let [single] = self.pending.as_slice()
            && single.candidate.typevars.is_empty()
        {
            return CandidateSolutions::Unconstrained;
        }

        self.pending.sort_by(|pending1, pending2| {
            let source_orders1 = pending1.source_orders.iter().copied();
            let source_orders2 = pending2.source_orders.iter().copied();
            source_orders1.cmp(source_orders2)
        });

        let result = self
            .pending
            .drain(..)
            .map(|pending| pending.candidate)
            .collect();
        CandidateSolutions::Constrained(result)
    }
}

/// Validations that must be verified for each candidate solution.
#[derive(Default)]
struct Validations<'db> {
    upper_bounds: FxIndexMap<TypeVarId, UpperBound>,
    constrained: FxIndexMap<TypeVarId, Constrained<'db>>,
}

type ValidationConstraints = Option<SmallVec<[AtomicConstraintId; 4]>>;

struct UpperBound {
    constraints: ValidationConstraints,
}

struct Constrained<'db> {
    typevar_constraints: TypeVarConstraints<'db>,
    declared_constraints: SmallVec<[DeclaredConstraint<'db>; 4]>,
}

struct DeclaredConstraint<'db> {
    constraints: ValidationConstraints,
    constrained_ty: Type<'db>,
}

impl<'db> Validations<'db> {
    fn from_support(
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        storage: &mut ConstraintSetStorage<'db>,
        inferable: TypeVarSet<'db>,
        validation_support: &Support,
    ) -> Self {
        let mut result = Self::default();
        for typevar in validation_support.iter() {
            let bound_typevar = storage.typevar_data(typevar);
            if bound_typevar.is_inferable(db, inferable) {
                result.add_typevar(db, env, storage, inferable, typevar);
            }
        }
        result
    }

    fn add_typevar(
        &mut self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        storage: &mut ConstraintSetStorage<'db>,
        inferable: TypeVarSet<'db>,
        typevar: TypeVarId,
    ) {
        let bound_typevar = storage.typevar_data(typevar);
        let Some(bound_or_constraints) = bound_typevar.typevar(db).bound_or_constraints(db, env)
        else {
            return;
        };
        match bound_or_constraints {
            TypeVarBoundOrConstraints::UpperBound(bound) => {
                self.add_upper_bound(db, env, storage, inferable, typevar, bound);
            }
            TypeVarBoundOrConstraints::Constraints(declared_constraints) => {
                self.add_constrained(db, env, storage, inferable, typevar, declared_constraints);
            }
        }
    }

    fn intern_typevar_constraints(
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        storage: &mut ConstraintSetStorage<'db>,
        constraints: impl Iterator<Item = Result<AtomicConstraint<'db>, UnsatisfiableBound>>,
    ) -> ValidationConstraints {
        constraints
            .map(Result::ok)
            .map(|constraint| {
                constraint.map(|constraint| storage.intern_atomic_constraint(db, env, constraint))
            })
            .collect()
    }

    fn add_upper_bound(
        &mut self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        storage: &mut ConstraintSetStorage<'db>,
        inferable: TypeVarSet<'db>,
        typevar: TypeVarId,
        bound: Type<'db>,
    ) {
        self.upper_bounds.entry(typevar).or_insert_with(|| {
            let bound_typevar = storage.typevar_data(typevar);
            let constraints = AtomicConstraint::new_upper_bound(
                db,
                env,
                ConstraintProvenance::VALIDITY,
                bound_typevar,
                bound,
                inferable,
            );
            let constraints = Self::intern_typevar_constraints(db, env, storage, constraints);
            UpperBound { constraints }
        });
    }

    fn add_constrained(
        &mut self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        storage: &mut ConstraintSetStorage<'db>,
        inferable: TypeVarSet<'db>,
        typevar: TypeVarId,
        declared_constraints: TypeVarConstraints<'db>,
    ) {
        self.constrained.entry(typevar).or_insert_with(|| {
            let bound_typevar = storage.typevar_data(typevar);
            let validations = declared_constraints
                .elements(db)
                .iter()
                .map(|&constrained_ty| {
                    let constraints = AtomicConstraint::new_equivalence_bound(
                        db,
                        env,
                        ConstraintProvenance::VALIDITY,
                        bound_typevar,
                        constrained_ty,
                        inferable,
                    );
                    let constraints =
                        Self::intern_typevar_constraints(db, env, storage, constraints);
                    DeclaredConstraint {
                        constraints,
                        constrained_ty,
                    }
                })
                .collect();
            Constrained {
                typevar_constraints: declared_constraints,
                declared_constraints: validations,
            }
        });
    }
}

impl<'db> Constrained<'db> {
    fn preferred_constraint(
        &self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        has_lower_bound_evidence: bool,
        is_eligible: impl Fn(usize) -> bool,
    ) -> Option<usize> {
        'candidate: for (candidate_idx, declared_constraint) in
            self.declared_constraints.iter().enumerate()
        {
            if !is_eligible(candidate_idx) {
                continue;
            }

            let candidate = declared_constraint.constrained_ty;
            for (other_idx, other_constraint) in self.declared_constraints.iter().enumerate() {
                if candidate_idx == other_idx || !is_eligible(other_idx) {
                    continue;
                }

                let other = other_constraint.constrained_ty;
                let candidate_assignable_to_other = candidate.is_assignable_to(db, env, other);
                let other_assignable_to_candidate = other.is_assignable_to(db, env, candidate);

                // Lower-bound evidence asks for the narrowest compatible declared constraint
                // above the lower bound. With only upper-bound evidence, ask for the widest
                // compatible declared constraint below the upper bound. If the candidates are
                // assignable in both directions, prefer a fully static constraint over a gradual
                // one. Equivalent constraints preserve declaration order.
                let candidate_is_at_least_as_good =
                    match (candidate_assignable_to_other, other_assignable_to_candidate) {
                        (false, false) => false,
                        (true, false) => has_lower_bound_evidence,
                        (false, true) => !has_lower_bound_evidence,
                        (true, true) => {
                            candidate.is_fully_static(db, env) || !other.is_fully_static(db, env)
                        }
                    };
                if !candidate_is_at_least_as_good {
                    continue 'candidate;
                }
            }

            return Some(candidate_idx);
        }
        None
    }
}
