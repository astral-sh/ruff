//! Bounded projections of correlated constraint solutions.

use rustc_hash::FxHashSet;

use super::{
    CandidateSearch, CandidateSolutions, CandidateTypeVarSolution, Constraint, ConstraintSet,
    ConstructionBudget, PathBoundSolution, ReportDiagnostics, SolutionCache, SolutionContext,
    Solutions, TypeVarSolution, UnspecializedTypeVarPolicy,
};
use crate::types::typevar::TypeVarSet;
use crate::types::{Type, TypeVarVariance};
use crate::{Db, Program, ProgramEnvironment};

/// Identifies a bounded projection within a single constraint set builder.
///
/// The same diagram can yield different candidate paths depending on the source order
/// of its constraints, so the node ID alone does not identify the projection.
#[derive(Debug, PartialEq, Eq)]
pub(super) struct ProjectionKey<'db> {
    program: Program<'db>,
    node: super::NodeId,
    source_order: Option<super::SourceOrderId>,
    inferable: TypeVarSet<'db>,
    budget: SolutionBudget,
    diagnostics: ReportDiagnostics,
}

impl<'db> ProjectionKey<'db> {
    /// Reuse paths across builders when the diagram is cheap to freeze and may contain a
    /// constrained type variable. A declared choice requires a search even for a simple
    /// conjunction of bounds. Checking the builder's variable registry is a cost heuristic.
    fn shared_candidates(
        &self,
        db: &'db dyn Db,
        builder: &super::ConstraintSetBuilder<'db>,
        construction: &ConstructionBudget,
    ) -> Option<&'db SharedCandidates<'db>> {
        // Even on a cache hit, we have to copy and hash the diagram. Use the arena
        // sizes as a cheap estimate of how much that will cost.
        const MAX_ARENA: usize = 256;

        // A shared solve must not bypass a caller's construction or traversal limits.
        if !matches!(construction, ConstructionBudget::Unlimited)
            || self.budget != SolutionBudget::default()
        {
            return None;
        }
        let super::Node::Interior(root) = self.node.node() else {
            return None;
        };
        let storage = builder.storage.borrow();
        if storage.compacted.is_some()
            || storage.constraints.local.len() > MAX_ARENA
            || storage.nodes.local.len() > MAX_ARENA
            || storage.source_orders.local.len() > MAX_ARENA
            || storage.typevars.len() > MAX_ARENA
            || !storage
                .typevars
                .iter()
                .any(|v| v.typevar(db).is_constrained(db))
        {
            return None;
        }
        // Local node IDs alone cannot identify the same solve across builders. Freezing
        // retains the reachable constraints, their source order and the typevar registry.
        let set = super::OwnedConstraintSetBuilder::build_for_projection(
            &storage,
            root,
            self.source_order?,
        );
        drop(storage);
        shared_candidates(db, self.program, set, self.inferable, self.diagnostics).as_ref()
    }
}

/// The candidate paths and the constraints interned while collecting them, in insertion order.
#[derive(Debug, Eq, PartialEq, get_size2::GetSize, salsa::SalsaValue)]
struct SharedCandidates<'db> {
    candidates: CandidateSolutions<'db>,
    constraints: Box<[Constraint<'db>]>,
}

/// Collect raw paths in isolation so callers with the same owned diagram can reuse them.
/// Solution selection and the resulting type-term charges still belong to each caller.
#[salsa::tracked(
    returns(ref),
    cycle_result=|_, _, _, _, _, _| None,
    heap_size=ruff_memory_usage::heap_size,
)]
#[allow(clippy::needless_pass_by_value, reason = "Salsa owns the query key")]
fn shared_candidates<'db>(
    db: &'db dyn Db,
    program: Program<'db>,
    set: super::OwnedConstraintSet<'db>,
    inferable: TypeVarSet<'db>,
    diagnostics: ReportDiagnostics,
) -> Option<SharedCandidates<'db>> {
    // A small diagram can have exponentially many paths. Limit how much Salsa
    // retains per result and how much each builder has to clone.
    const MAX_SHARED_BYTES: usize = 4096;

    set.query(|builder, when| {
        // Estimate how many paths fit, assuming one binding per typevar. Otherwise
        // we could collect every path here, discard the oversized result and
        // collect them all again in the caller.
        let typevars = builder
            .storage
            .borrow()
            .node_support(set.node)?
            .iter()
            .count();
        let bytes_per_path = size_of::<super::CandidateSolution>()
            + typevars * size_of::<CandidateTypeVarSolution>();
        let paths = MAX_SHARED_BYTES / bytes_per_path;
        if paths == 0 {
            return None;
        }

        let candidates = when
            .collect_candidates(
                db,
                &ProgramEnvironment::from_program(program),
                inferable,
                SolutionContext::bounded(
                    SolutionBudget {
                        paths,
                        ..SolutionBudget::default()
                    },
                    &ConstructionBudget::Unlimited,
                    &SolutionCache::default(),
                ),
                diagnostics,
            )
            .ok()?;

        // The input typevars live in compacted storage. Any local entries were discovered
        // during collection, e.g. `U` in a `Self` bound of `Box[U]`. The caller must register
        // them too, since the first instance registered for each typevar determines the
        // bounds used for later arguments.
        let mut storage = builder.storage.borrow_mut();
        if !storage.typevars.is_empty() {
            return None;
        }

        // Only the newly interned constraints live in the local arena. Include them
        // alongside the bounds and diagnostics in the size limit for a shared result.
        let shared = SharedCandidates {
            candidates,
            constraints: std::mem::take(&mut storage.constraints.local.raw).into_boxed_slice(),
        };
        (get_size2::GetSize::get_heap_size(&shared) <= MAX_SHARED_BYTES).then_some(shared)
    })
}

/// Limits for one projection, including preprocessing, path collection, and its result.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct SolutionBudget {
    /// Satisfied paths collected before per-variable solution selection can reject them.
    pub(crate) paths: usize,
    /// Interior and terminal visits, shared by preprocessing and path collection.
    pub(crate) visits: usize,
    /// Set-theoretic terms contributed to the result, including terms exposed by aliases.
    /// Also bounds storage when retaining alternatives.
    pub(crate) type_terms: usize,
}

impl Default for SolutionBudget {
    fn default() -> Self {
        // Allow long, simple conjunctions and sizable existing unions without allowing their
        // alternatives to expand into an equally large family of specializations.
        Self {
            paths: 4_096,
            visits: 32_768,
            type_terms: 8_192,
        }
    }
}

/// Why an exact projection could not be completed.
///
/// None of these outcomes proves that the constraint set is unsatisfiable. In particular, a
/// caller must not use the prefix visited before a limit was reached as the complete answer.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum ProjectionError {
    ConstructionBudgetExceeded,
    PathBudgetExceeded,
    TraversalBudgetExceeded,
    TypeBudgetExceeded,
    IncompleteSolution,
}

/// An exact projection of all retained solution paths.
#[derive(Debug, Eq, PartialEq)]
pub(crate) enum SolutionProjection<T> {
    Unsatisfiable,
    Unconstrained,
    Constrained(T),
}

/// A shared limit on the type terms consumed while constructing a projection.
///
/// Union projections charge each contribution before adding it. An intersection projection must
/// additionally use `IntersectionType::bounded_from_elements`, since distributing intersections
/// over unions can multiply, rather than add, the number of terms.
pub(crate) struct ProjectionTypeBudget {
    remaining: usize,
}

impl ProjectionTypeBudget {
    pub(crate) fn new(remaining: usize) -> Self {
        Self { remaining }
    }

    /// Charges the set-theoretic terms that a type constructor may flatten or inspect. Aliases
    /// are included so a large union cannot evade the limit by being hidden behind a name.
    pub(crate) fn charge_type<'db>(
        &mut self,
        db: &'db dyn Db,
        ty: Type<'db>,
    ) -> Result<(), ProjectionError> {
        self.charge_type_inner(db, ty, &mut FxHashSet::default())
    }

    fn charge_type_inner<'db>(
        &mut self,
        db: &'db dyn Db,
        ty: Type<'db>,
        seen_aliases: &mut FxHashSet<Type<'db>>,
    ) -> Result<(), ProjectionError> {
        self.remaining = self
            .remaining
            .checked_sub(1)
            .ok_or(ProjectionError::TypeBudgetExceeded)?;
        match ty {
            Type::Union(union) => {
                for element in union.elements(db) {
                    self.charge_type_inner(db, *element, seen_aliases)?;
                }
            }
            Type::Intersection(intersection) => {
                for element in intersection
                    .iter_positive(db)
                    .chain(intersection.iter_negative(db))
                {
                    self.charge_type_inner(db, element, seen_aliases)?;
                }
            }
            Type::TypeAlias(alias) if seen_aliases.insert(ty) => {
                self.charge_type_inner(db, alias.value_type(db), seen_aliases)?;
            }
            _ => {}
        }
        Ok(())
    }
}

impl<'db> CandidateSolutions<'db> {
    pub(super) fn solve_with_budget(
        &self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        budget: SolutionBudget,
        choose: impl FnMut(
            TypeVarVariance,
            &CandidateTypeVarSolution<'db>,
        ) -> Result<PathBoundSolution<'db>, ProjectionError>,
    ) -> Result<Solutions<'db>, ProjectionError> {
        let mut type_budget = ProjectionTypeBudget::new(budget.type_terms);
        self.try_solve_with(db, env, choose, |solution| {
            for violation in solution.violations() {
                for evidence in violation.evidence_types() {
                    type_budget.charge_type(db, *evidence)?;
                }
            }
            for binding in &solution.solved_typevars {
                type_budget.charge_type(db, binding.solution)?;
            }
            Ok(())
        })
    }
}

impl<'db> ConstraintSet<'db, '_> {
    /// Computes default solutions for each BDD path within the default projection budget.
    /// Constraints on non-inferable typevars are not necessarily retained in the solutions.
    pub(crate) fn solutions(
        self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        inferable: TypeVarSet<'db>,
    ) -> Result<Solutions<'db>, ProjectionError> {
        self.solutions_during_construction(db, env, inferable, &ConstructionBudget::Unlimited)
    }

    pub(in crate::types) fn solutions_during_construction(
        self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        inferable: TypeVarSet<'db>,
        construction: &ConstructionBudget,
    ) -> Result<Solutions<'db>, ProjectionError> {
        let build = self.diagram()?.builder.with_budget(construction);
        let cache = SolutionCache::default();
        self.try_solutions_with(
            db,
            env,
            inferable,
            SolutionBudget::default(),
            construction,
            &cache,
            ReportDiagnostics::Yes,
            |_variance, path_bound| {
                CandidateSolutions::try_solve_with_preference(
                    db, env, build, path_bound, true, &cache,
                )
            },
        )
    }

    /// Computes solutions using a caller-provided selector within the given projection budget.
    ///
    /// The selector receives the typevar's variance and explicit lower and upper bounds. Its
    /// outcome distinguishes missing evidence, invalid paths, and exhausted solution budgets.
    /// The caller is responsible for combining the resulting paths (typically via union).
    /// Constraints on non-inferable typevars are not necessarily retained in the solutions.
    /// The selector must preserve the typevar's declared bound: path validation does not
    /// revalidate an arbitrary type selected afterward.
    ///
    /// Per-variable budget exhaustion preserves available fallback bindings and marks the path
    /// family as [`SolutionPaths::BudgetExceeded`](super::SolutionPaths::BudgetExceeded).
    /// Exhausting a limit in the supplied [`SolutionBudget`] instead returns an error without a
    /// partial path family.
    pub(crate) fn solutions_with(
        self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        inferable: TypeVarSet<'db>,
        budget: SolutionBudget,
        report_diagnostics: ReportDiagnostics,
        mut choose: impl FnMut(
            TypeVarVariance,
            &CandidateTypeVarSolution<'db>,
        ) -> PathBoundSolution<'db>,
    ) -> Result<Solutions<'db>, ProjectionError> {
        self.try_solutions_with(
            db,
            env,
            inferable,
            budget,
            &ConstructionBudget::Unlimited,
            &SolutionCache::default(),
            report_diagnostics,
            |variance, bounds| Ok(choose(variance, bounds)),
        )
    }

    fn collect_candidates(
        self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        inferable: TypeVarSet<'db>,
        context: SolutionContext<'_, 'db>,
        diagnostics: ReportDiagnostics,
    ) -> Result<CandidateSolutions<'db>, ProjectionError> {
        CandidateSolutions::compute(
            db,
            env,
            self,
            inferable,
            context,
            UnspecializedTypeVarPolicy::Ignore,
            CandidateSearch::All(diagnostics),
        )
    }

    #[expect(clippy::too_many_arguments)]
    fn try_solutions_with(
        self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        inferable: TypeVarSet<'db>,
        budget: SolutionBudget,
        construction: &ConstructionBudget,
        cache: &SolutionCache<'db>,
        report_diagnostics: ReportDiagnostics,
        choose: impl FnMut(
            TypeVarVariance,
            &CandidateTypeVarSolution<'db>,
        ) -> Result<PathBoundSolution<'db>, ProjectionError>,
    ) -> Result<Solutions<'db>, ProjectionError> {
        let diagram = self.diagram()?;
        let collect = || {
            self.collect_candidates(
                db,
                env,
                inferable,
                SolutionContext::bounded(budget, construction, cache),
                report_diagnostics,
            )
        };
        if diagram.node.is_terminal() {
            return collect()?.solve_with_budget(db, env, budget, choose);
        }

        // For a single argument, preliminary inference, the call-wide solve and
        // diagnostic recovery can all project the same constraints. Only reuse
        // the raw paths: each solve has its own selector and type-term budget.
        let key = ProjectionKey {
            program: env.program(db),
            node: diagram.node,
            source_order: diagram.source_order,
            inferable,
            budget,
            diagnostics: report_diagnostics,
        };
        let last = diagram.builder.storage.borrow_mut().last_projection.take();
        let projection = match last {
            Some(previous) if previous.0 == key => previous,
            _ => {
                let candidates = match key.shared_candidates(db, diagram.builder, construction) {
                    Some(shared) => {
                        // Constraint IDs determine the BDD variable order for later arguments.
                        // Give this builder the same registrations as a local collection.
                        let mut storage = diagram.builder.storage.borrow_mut();
                        for constraint in &shared.constraints {
                            storage.intern_constraint(db, env, constraint.clone());
                        }
                        shared.candidates.clone()
                    }
                    None => collect()?,
                };
                Box::new((key, candidates))
            }
        };
        let result = projection.1.solve_with_budget(db, env, budget, choose);
        diagram.builder.storage.borrow_mut().last_projection = Some(projection);
        result
    }

    /// Folds complete, correlated solutions without first allocating every solved path.
    ///
    /// Raw paths are collected within the traversal limits and sorted in the same source order
    /// as [`Self::solutions_with`]. The storage borrow is released before invoking either
    /// callback, so they can safely use the constraint builder. Each call to `fold` receives the
    /// complete bindings for one retained path, including an empty slice for a valid path on
    /// which no variable was solved. As with [`Self::solutions_with`], the selector must preserve
    /// each typevar's declared bound.
    ///
    /// The accumulator is returned only if the entire projection succeeds. `fold` must charge
    /// newly accumulated types to its supplied budget and use bounded constructors for operations
    /// that can expand them. It should combine alternatives commutatively when their order is not
    /// meaningful to its consumer. Existing limitations in solution extraction still apply; this
    /// API does not make an order-sensitive selector or fold order-independent.
    #[expect(clippy::too_many_arguments)]
    pub(crate) fn try_fold_solutions<T>(
        self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        inferable: TypeVarSet<'db>,
        budget: SolutionBudget,
        choose: impl FnMut(TypeVarVariance, &CandidateTypeVarSolution<'db>) -> PathBoundSolution<'db>,
        initial: T,
        fold: impl FnMut(
            T,
            &[TypeVarSolution<'db>],
            &mut ProjectionTypeBudget,
        ) -> Result<T, ProjectionError>,
    ) -> Result<SolutionProjection<T>, ProjectionError> {
        let path_bounds = CandidateSolutions::compute(
            db,
            env,
            self,
            inferable,
            SolutionContext::bounded(
                budget,
                &ConstructionBudget::Unlimited,
                &SolutionCache::default(),
            ),
            UnspecializedTypeVarPolicy::Ignore,
            // The fold consumes only valid solutions and never exposes violations.
            CandidateSearch::All(ReportDiagnostics::No),
        )?;

        path_bounds.try_fold_with(
            db,
            env,
            choose,
            initial,
            &mut ProjectionTypeBudget::new(budget.type_terms),
            fold,
        )
    }
}

impl<'db> CandidateSolutions<'db> {
    fn try_fold_with<T>(
        &self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        mut choose: impl FnMut(
            TypeVarVariance,
            &CandidateTypeVarSolution<'db>,
        ) -> PathBoundSolution<'db>,
        mut accumulated: T,
        budget: &mut ProjectionTypeBudget,
        mut fold: impl FnMut(
            T,
            &[TypeVarSolution<'db>],
            &mut ProjectionTypeBudget,
        ) -> Result<T, ProjectionError>,
    ) -> Result<SolutionProjection<T>, ProjectionError> {
        let candidates = match self {
            Self::Unsatisfiable => return Ok(SolutionProjection::Unsatisfiable),
            Self::Unconstrained => return Ok(SolutionProjection::Unconstrained),
            Self::Constrained(candidates) => candidates,
        };

        let mut retained = false;
        for candidate in candidates {
            let Some((solution, incomplete)) =
                Self::solve_path_with(db, env, candidate, &mut |variance, bounds| {
                    Ok(choose(variance, bounds))
                })?
            else {
                continue;
            };
            if !solution.is_valid() {
                continue;
            }
            if incomplete {
                return Err(ProjectionError::IncompleteSolution);
            }
            accumulated = fold(accumulated, &solution.solved_typevars, budget)?;
            retained = true;
        }

        Ok(if retained {
            SolutionProjection::Constrained(accumulated)
        } else {
            SolutionProjection::Unsatisfiable
        })
    }
}

#[cfg(test)]
mod tests;
