//! Variance inference separates constructing equations from evaluating them. Recursive types
//! contribute named variables, so references such as `P[list[T]]` do not expand indefinitely.
//!
//! Ordinary evaluation follows equations on an explicit stack. Related methods share
//! completed answers in a [`VarianceEvaluator`]. Independent lookups share intermediate
//! results through Salsa at [`CacheLevel`] boundaries. Both keep the Rust stack bounded
//! even when there are no cached answers.
//!
//! Ordinary evaluation honors explicit protocol declarations. To validate a declaration, we
//! instead solve the equations in that parameter's strongly connected component, starting at
//! bivariance. Declarations outside the component still apply: referencing an independent
//! protocol does not make its declared variance part of the validation problem.
//!
//! Dependencies follow variance composition, not just syntax. An argument erased by a bivariant
//! parameter cannot connect two components. Conversely, reaching invariance does not erase
//! later dependencies, even though ordinary evaluation can stop there.

use std::collections::VecDeque;
use std::hash::BuildHasher;

use rustc_hash::{FxBuildHasher, FxHashMap, FxHashSet};
use salsa::plumbing::AsId;
use smallvec::SmallVec;

use crate::types::{
    BoundTypeVarIdentity, ClassType, FunctionType, GenericAlias, RecursiveType, StaticClassLiteral,
    TypeAliasType, TypeVarVariance, TypedDictType,
};
use crate::{Db, FxIndexMap, ProgramEnvironment};

/// A variance expression whose recursive references name equations rather than expand types.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, get_size2::GetSize, salsa::SalsaValue)]
pub(crate) enum VarianceTerm<'db> {
    Constant(TypeVarVariance),
    Variable(VarianceVariable<'db>),
    Join(VarianceSum<'db>),
    Compose(VarianceProduct<'db>),
}

impl<'db> VarianceTerm<'db> {
    pub(crate) const BIVARIANT: Self = Self::Constant(TypeVarVariance::Bivariant);

    pub(crate) fn variable(
        db: &'db dyn Db,
        origin: VarianceOrigin<'db>,
        typevar: BoundTypeVarIdentity<'db>,
    ) -> Self {
        Self::Variable(VarianceVariable::new(db, origin, typevar))
    }

    /// Combine occurrences without discarding symbolic dependencies at `Invariant`.
    /// Only evaluation can short-circuit there: later terms can still connect a recursive group.
    pub(crate) fn join(db: &'db dyn Db, terms: impl IntoIterator<Item = Self>) -> Self {
        let mut constant = TypeVarVariance::Bivariant;
        let mut symbolic = Vec::new();
        for term in terms {
            match term {
                Self::Constant(variance) => constant = constant.join(variance),
                _ => symbolic.push(term),
            }
        }
        if constant != TypeVarVariance::Bivariant {
            symbolic.push(Self::Constant(constant));
        }
        match symbolic.as_slice() {
            [] => Self::BIVARIANT,
            [term] => *term,
            _ => Self::Join(VarianceSum::new(db, symbolic.into_boxed_slice())),
        }
    }

    /// Compose definition-site and use-site variance, preserving erasure in either position.
    pub(crate) fn compose_thunk(self, db: &'db dyn Db, other: impl FnOnce() -> Self) -> Self {
        if self == Self::BIVARIANT {
            return self;
        }
        let other = other();
        match (self, other) {
            (Self::Constant(left), Self::Constant(right)) => left.compose(right).into(),
            (_, Self::Constant(TypeVarVariance::Bivariant)) => Self::BIVARIANT,
            (Self::Constant(TypeVarVariance::Covariant), _) => other,
            (_, Self::Constant(TypeVarVariance::Covariant)) => self,
            _ => Self::Compose(VarianceProduct::new(db, self, other)),
        }
    }

    /// Share the results for this expression's named references with other callers.
    pub(crate) fn evaluate(self, db: &'db dyn Db) -> TypeVarVariance {
        self.evaluate_with(db, |variable| variable.effective_variance(db))
    }

    /// Substitute already known values, including the protocol solver's current approximations.
    fn evaluate_with(
        self,
        db: &'db dyn Db,
        lookup: impl Fn(VarianceVariable<'db>) -> TypeVarVariance,
    ) -> TypeVarVariance {
        match self {
            Self::Constant(value) => value,
            Self::Variable(variable) => lookup(variable),
            _ => VarianceEvaluator::default()
                .solve_local(db, self, |variable| lookup(variable).into()),
        }
    }

    /// Visit only references that survive composition. For example, the equation for the
    /// parameter in `type Ignore[T] = int` is bivariant, so `Ignore[P[T]]` adds no edge to `P`.
    fn visit_live_variables(self, db: &'db dyn Db, mut visit: impl FnMut(VarianceVariable<'db>)) {
        let mut pending = vec![self];
        let mut visited = FxHashSet::default();
        while let Some(term) = pending.pop() {
            if !visited.insert(term) || term.evaluate(db) == TypeVarVariance::Bivariant {
                continue;
            }
            match term {
                Self::Constant(_) => {}
                Self::Variable(variable) => visit(variable),
                Self::Join(sum) => pending.extend(sum.terms(db).iter().copied()),
                Self::Compose(product) => pending.extend([product.left(db), product.right(db)]),
            }
        }
    }
}

/// Separate lookups can start at every node of the same branching graph. Share
/// answers when paths cross a common block of variable IDs. For example, paths
/// from 4 and 5 to 6 can both use the answer for 6 in the block 4..=7.
///
/// A single jump between distant IDs can cover most of the graph. Within a block
/// we also share at progressively rarer IDs, as in a skip list. Block boundaries
/// help parallel paths through a diamond, where a path could otherwise bypass
/// every high-ranked variable on its sibling.
///
/// Each nested query increases at least one coordinate and never decreases the
/// other. This bounds query nesting by the sum of the bit widths, even on a cold
/// graph. ID allocation affects reuse but never the inferred variance.
#[derive(
    Clone, Copy, Debug, Default, Eq, Hash, PartialEq, get_size2::GetSize, salsa::SalsaValue,
)]
struct CacheLevel {
    bits: u32,
    rank: u32,
}

impl CacheLevel {
    /// Return the next level, or `None` to evaluate this reference locally.
    fn nested(self, root: VarianceVariable<'_>, variable: VarianceVariable<'_>) -> Option<Self> {
        let different = root.as_id().index() ^ variable.as_id().index();
        let next = Self {
            bits: self.bits.max(different.bit_width()),
            rank: self
                .rank
                .max(FxBuildHasher.hash_one(variable).trailing_zeros()),
        };
        (next != self).then_some(next)
    }
}

/// If a recursive join skipped an operand, a later lookup may need the intermediate
/// answers that made it short-circuit. Subsequent lookups can still share acyclic
/// results, but must keep recursive work on the stack with those answers.
#[derive(Clone, Copy, Debug, Eq, PartialEq, get_size2::GetSize, salsa::SalsaValue)]
struct VarianceSolution {
    variance: TypeVarVariance,
    entry_sensitive: bool,
}

#[derive(Clone, Copy)]
struct SharedLookup<'db> {
    root: VarianceVariable<'db>,
    level: CacheLevel,
    acyclic_only: bool,
}

impl<'db> SharedLookup<'db> {
    fn solve(self, db: &'db dyn Db) -> Option<VarianceSolution> {
        VarianceEvaluator::default().solve(
            db,
            VarianceTerm::Variable(self.root),
            Some(self),
            |variable| variable.effective_equation(db),
        )
    }
}

/// Evaluate related expressions, such as the methods of a class, with a shared set of solutions.
#[derive(Default)]
pub(crate) struct VarianceEvaluator<'db> {
    solved: FxHashMap<VarianceVariable<'db>, TypeVarVariance>,
}

impl<'db> VarianceEvaluator<'db> {
    /// Follow references locally, honoring declared protocol variance. Even if no intermediate
    /// results are cached, a long chain of references uses a single stack frame.
    pub(crate) fn evaluate(&mut self, db: &'db dyn Db, root: VarianceTerm<'db>) -> TypeVarVariance {
        if let VarianceTerm::Constant(value) = root {
            return value;
        }
        self.solve_local(db, root, |variable| variable.effective_equation(db))
    }

    fn solve_local(
        &mut self,
        db: &'db dyn Db,
        root: VarianceTerm<'db>,
        equation: impl Fn(VarianceVariable<'db>) -> VarianceTerm<'db>,
    ) -> TypeVarVariance {
        self.solve(db, root, None, equation)
            .expect("only a shared lookup can defer to its caller")
            .variance
    }

    /// Solve the supplied equations on an explicit stack. In a shared query we can
    /// delegate to higher cache levels and return `None` if our caller needs to
    /// evaluate a cycle locally. Otherwise, the entire solve stays on this stack.
    ///
    /// Finish each operand before starting the next so that an invariant join or a
    /// bivariant composition can skip the rest, even when the first operand is recursive.
    fn solve(
        &mut self,
        db: &'db dyn Db,
        root: VarianceTerm<'db>,
        shared: Option<SharedLookup<'db>>,
        equation: impl Fn(VarianceVariable<'db>) -> VarianceTerm<'db>,
    ) -> Option<VarianceSolution> {
        enum Step<'db> {
            Evaluate(VarianceTerm<'db>),
            Join(TypeVarVariance, &'db [VarianceTerm<'db>]),
            ComposeLeft(VarianceTerm<'db>),
            ComposeRight(TypeVarVariance),
            Finish {
                variable: VarianceVariable<'db>,
                index: usize,
                parent: usize,
                term: VarianceTerm<'db>,
            },
        }

        // After a recursive join short-circuits, later operands may need the
        // intermediate answers that made it stop. If we have them on this stack,
        // only nested queries must stop at a back edge. If we got just the final
        // variance from another query, we must stop at a back edge ourselves.
        let mut acyclic_only = shared.is_some_and(|lookup| lookup.acyclic_only);
        let mut entry_sensitive = false;

        // As in Tarjan's algorithm, track the earliest open equation each result depends on.
        // An open equation is either still being evaluated or waiting for a cycle to settle.
        // Independent results can enter the shared cache immediately and survive retries.
        let mut open: FxIndexMap<_, Option<(usize, TypeVarVariance)>> = FxIndexMap::default();
        let mut earliest = 0;
        // Only a back edge needs an approximation. Start at the least variance and
        // retry the equation if the value we used for that edge was too low.
        let mut recursive = FxHashMap::default();
        // Index of the outermost equation that must stay on this stack. Unlike
        // `earliest`, this survives retries. Even a dependency that disappears
        // on a later pass may have influenced which operands we evaluated.
        let mut local_from: Option<usize> = None;
        // A direct self-reference always enters at the same equation.
        let mut multiple_entries = false;
        let mut stack = SmallVec::<[_; 4]>::new();
        stack.push(Step::Evaluate(root));
        let mut value = TypeVarVariance::Bivariant;
        while let Some(step) = stack.pop() {
            match step {
                Step::Evaluate(VarianceTerm::Constant(constant)) => value = constant,
                Step::Evaluate(VarianceTerm::Variable(variable)) => {
                    if let Some(&known) = self.solved.get(&variable) {
                        value = known;
                        continue;
                    }
                    if let Some((index, _, &result)) = open.get_full(&variable) {
                        if acyclic_only {
                            return None;
                        }
                        // A nested query can cross its caller's stack on the way back
                        // to its own root. Let the caller choose where to enter the cycle
                        // before opening any more operands. If the entire path consists
                        // of compositions, every member stays bivariant from every entry.
                        if index == 0
                            && open.len() > 1
                            && shared.is_some_and(|lookup| lookup.level != CacheLevel::default())
                        {
                            return stack
                                .iter()
                                .all(|step| !matches!(step, Step::Join(..)))
                                .then_some(VarianceSolution {
                                    variance: TypeVarVariance::Bivariant,
                                    entry_sensitive,
                                });
                        }
                        let (dependency, known) = result.unwrap_or_else(|| {
                            let assumed = recursive
                                .entry(variable)
                                .or_insert(TypeVarVariance::Bivariant);
                            (index, *assumed)
                        });
                        multiple_entries |= index + 1 < open.len();
                        let start = local_from.get_or_insert(dependency);
                        *start = (*start).min(dependency);
                        earliest = earliest.min(dependency);
                        value = known;
                        continue;
                    }
                    if local_from.is_none()
                        && let Some(lookup) = shared
                        && variable != lookup.root
                        && let Some(level) = lookup.level.nested(lookup.root, variable)
                    {
                        if let Some(known) =
                            variable.shared_variance(db, level, acyclic_only || entry_sensitive)
                        {
                            acyclic_only |= known.entry_sensitive;
                            entry_sensitive |= known.entry_sensitive;
                            value = known.variance;
                            self.solved.insert(variable, value);
                            continue;
                        }
                        if acyclic_only {
                            return None;
                        }
                        local_from = Some(open.len());
                    }
                    let term = equation(variable);
                    if let VarianceTerm::Constant(constant) = term {
                        value = constant;
                        continue;
                    }
                    let (index, _) = open.insert_full(variable, None);
                    stack.push(Step::Finish {
                        variable,
                        index,
                        parent: earliest,
                        term,
                    });
                    earliest = index;
                    stack.push(Step::Evaluate(term));
                }
                Step::Finish {
                    variable,
                    index,
                    parent,
                    term,
                } => {
                    if let Some(assumed) = recursive.get_mut(&variable) {
                        // A retry can enter a nested cycle through a different variable.
                        // Its previous approximation is still a lower bound. Each variable
                        // can increase at most twice, from bivariance to a polarity to invariance.
                        value = assumed.join(value);
                        if *assumed != value {
                            *assumed = value;
                            open.truncate(index + 1);
                            earliest = index;
                            stack.push(step);
                            stack.push(Step::Evaluate(term));
                            continue;
                        }
                    }
                    open[index] = Some((earliest, value));
                    // No member depends on an earlier assumption. All the values
                    // since this equation was opened are now safe to reuse.
                    if earliest == index {
                        if local_from.is_some_and(|local| local >= index) {
                            local_from = None;
                            multiple_entries = false;
                        }
                        for (member, result) in open.drain(index..) {
                            let (_, variance) =
                                result.expect("all equations in the component have finished");
                            self.solved.insert(member, variance);
                        }
                    }
                    earliest = parent.min(earliest);
                }
                Step::Evaluate(VarianceTerm::Join(sum)) => {
                    value = TypeVarVariance::Bivariant;
                    stack.push(Step::Join(value, sum.terms(db)));
                }
                Step::Join(prefix, rest) => {
                    value = prefix.join(value);
                    if let Some((&next, rest)) = rest.split_first() {
                        if value != TypeVarVariance::Invariant {
                            stack.push(Step::Join(value, rest));
                            stack.push(Step::Evaluate(next));
                        } else if multiple_entries && !matches!(next, VarianceTerm::Constant(_)) {
                            // Entering this cycle elsewhere could reach the skipped operand
                            // before the prefix becomes invariant. The only constant
                            // in a sum is its last term and cannot open a new equation.
                            // Compositions skipped at their settled value are safe because
                            // a bivariant left operand stays bivariant at every lower value.
                            entry_sensitive = true;
                        }
                    }
                }
                Step::Evaluate(VarianceTerm::Compose(product)) => {
                    stack.push(Step::ComposeLeft(product.right(db)));
                    stack.push(Step::Evaluate(product.left(db)));
                }
                Step::ComposeLeft(right) => {
                    if value != TypeVarVariance::Bivariant {
                        stack.push(Step::ComposeRight(value));
                        stack.push(Step::Evaluate(right));
                    }
                }
                Step::ComposeRight(left) => value = left.compose(value),
            }
        }
        Some(VarianceSolution {
            variance: value,
            entry_sensitive,
        })
    }
}

impl From<TypeVarVariance> for VarianceTerm<'_> {
    fn from(variance: TypeVarVariance) -> Self {
        Self::Constant(variance)
    }
}

#[salsa::interned(debug, heap_size=ruff_memory_usage::heap_size)]
pub(crate) struct VarianceSum<'db> {
    #[returns(ref)]
    terms: Box<[VarianceTerm<'db>]>,
}

impl get_size2::GetSize for VarianceSum<'_> {}

#[salsa::interned(debug, heap_size=ruff_memory_usage::heap_size)]
pub(crate) struct VarianceProduct<'db> {
    #[returns(copy)]
    left: VarianceTerm<'db>,
    #[returns(copy)]
    right: VarianceTerm<'db>,
}

impl get_size2::GetSize for VarianceProduct<'_> {}

/// Definition bodies that can occur recursively in variance expressions.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, get_size2::GetSize, salsa::SalsaValue)]
pub(crate) enum VarianceOrigin<'db> {
    Class(StaticClassLiteral<'db>),
    /// A use of an explicitly declared protocol parameter, distinct from inferring its body.
    ProtocolParameter(StaticClassLiteral<'db>, TypeVarVariance),
    GenericAlias(GenericAlias<'db>),
    TypeAlias(TypeAliasType<'db>),
    Recursive(RecursiveType<'db>),
    Function(FunctionType<'db>),
    TypedDict(ClassType<'db>),
}

/// One unknown in the equation graph. Generic references use the origin's formal parameters;
/// specialization arguments contribute separate terms instead of expanding definition bodies.
#[salsa::interned(debug, heap_size=ruff_memory_usage::heap_size)]
pub(crate) struct VarianceVariable<'db> {
    #[returns(copy)]
    origin: VarianceOrigin<'db>,
    #[returns(copy)]
    typevar: BoundTypeVarIdentity<'db>,
}

impl get_size2::GetSize for VarianceVariable<'_> {}

#[salsa::tracked]
impl<'db> VarianceVariable<'db> {
    /// Share an answer across ordinary lookups. When the caller skipped part of
    /// a recursive join, defer at the first back edge. Until then all completed
    /// operands have their exact values, so a different entry cannot expose a
    /// skipped operand. This keeps earlier cycle histories out of the cache key.
    #[salsa::tracked(returns(copy), cycle_initial=|_, _, _, _, _, _| None, heap_size=ruff_memory_usage::heap_size)]
    fn shared_variance(
        self,
        db: &'db dyn Db,
        level: CacheLevel,
        acyclic_only: bool,
    ) -> Option<VarianceSolution> {
        SharedLookup {
            root: self,
            level,
            acyclic_only,
        }
        .solve(db)
    }

    #[salsa::tracked(returns(copy), cycle_initial=|_, _, _, _| TypeVarVariance::Bivariant, heap_size=ruff_memory_usage::heap_size)]
    fn effective_variance(self, db: &'db dyn Db) -> TypeVarVariance {
        SharedLookup {
            root: self,
            level: CacheLevel::default(),
            acyclic_only: false,
        }
        .solve(db)
        .map_or_else(
            || VarianceEvaluator::default().evaluate(db, VarianceTerm::Variable(self)),
            |solution| solution.variance,
        )
    }

    fn effective_equation(self, db: &'db dyn Db) -> VarianceTerm<'db> {
        match self.origin(db) {
            VarianceOrigin::ProtocolParameter(_, declared) => declared.into(),
            _ => self.equation(db),
        }
    }

    /// Cache the defining expression once per variable. Recursive references remain
    /// symbolic, allowing ordinary evaluation and declaration validation to share
    /// the same equation. Unsupported protocols keep their declared variance.
    #[salsa::tracked(returns(copy), cycle_initial=|_, _, _, _| VarianceTerm::BIVARIANT, heap_size=ruff_memory_usage::heap_size)]
    fn equation(self, db: &'db dyn Db) -> VarianceTerm<'db> {
        let typevar = self.typevar(db);
        match self.origin(db) {
            // Checking structural support opens the protocol's interface. Defer that work until
            // validation needs the equation; ordinary evaluation only needs the declaration.
            VarianceOrigin::ProtocolParameter(class, declared)
                if class
                    .into_protocol_class(db)
                    .is_none_or(|protocol| !protocol.supports_variance_inference(db)) =>
            {
                declared.into()
            }
            VarianceOrigin::Class(class) | VarianceOrigin::ProtocolParameter(class, _) => {
                class.variance_equation(db, typevar)
            }
            VarianceOrigin::GenericAlias(alias) => alias.variance_equation(db, typevar),
            VarianceOrigin::TypeAlias(alias) => alias.variance_equation(db, typevar),
            VarianceOrigin::Recursive(recursive) => recursive.variance_equation(db, typevar),
            VarianceOrigin::Function(function) => function.variance_equation(db, typevar),
            VarianceOrigin::TypedDict(class) => {
                let env = ProgramEnvironment::from_file(class.class_literal(db).program_file(db));
                TypedDictType::new(class).variance_of_items(db, &env, typevar)
            }
        }
    }

    /// Return unique references that survive composition under ordinary, declaration-honoring
    /// evaluation. Component discovery and the solver's work queue share these cached edges.
    #[salsa::tracked(returns(ref), cycle_initial=|_, _, _, _| Box::default(), heap_size=ruff_memory_usage::heap_size)]
    fn dependencies(self, db: &'db dyn Db) -> Box<[Self]> {
        let mut dependencies = Vec::new();
        self.equation(db)
            .visit_live_variables(db, |dependency| dependencies.push(dependency));
        dependencies.into_boxed_slice()
    }
}

/// A recursive component, ordered by variable ID so every member uses the same cached solution.
#[salsa::interned(debug, heap_size=ruff_memory_usage::heap_size)]
struct VarianceComponent<'db> {
    #[returns(ref)]
    variables: Box<[VarianceVariable<'db>]>,
}

impl get_size2::GetSize for VarianceComponent<'_> {}

#[salsa::tracked]
impl<'db> VarianceComponent<'db> {
    /// Solve all equations together, revisiting only the dependents of a changed value.
    ///
    /// Results follow the component's canonical variable order. The empty Salsa cycle seed
    /// represents bivariance for every member until the solution is available.
    #[salsa::tracked(returns(ref), cycle_initial=|_, _, _, _| Box::default(), heap_size=ruff_memory_usage::heap_size)]
    fn solution(self, db: &'db dyn Db) -> Box<[TypeVarVariance]> {
        let variables = self.variables(db);
        let indices: FxHashMap<_, _> = variables
            .iter()
            .enumerate()
            .map(|(index, variable)| (*variable, index))
            .collect();
        let equations: Vec<_> = variables
            .iter()
            .map(|variable| variable.equation(db))
            .collect();
        let mut dependents = vec![Vec::new(); variables.len()];
        for (index, variable) in variables.iter().enumerate() {
            for dependency in variable.dependencies(db) {
                if let Some(&dependency_index) = indices.get(dependency) {
                    dependents[dependency_index].push(index);
                }
            }
        }

        let mut values = vec![TypeVarVariance::Bivariant; variables.len()];
        let mut pending: VecDeque<_> = (0..variables.len()).collect();
        let mut queued = vec![true; variables.len()];
        // Join and composition are monotone. Each value can move from bivariance to a polarity
        // and then to invariance, so even negative cycles need only finitely many updates.
        while let Some(index) = pending.pop_front() {
            queued[index] = false;
            let variance = equations[index].evaluate_with(db, |dependency| {
                indices.get(&dependency).map_or_else(
                    || dependency.effective_variance(db),
                    |&dependency_index| values[dependency_index],
                )
            });
            if values[index] != variance {
                values[index] = variance;
                for &dependent in &dependents[index] {
                    if !queued[dependent] {
                        queued[dependent] = true;
                        pending.push_back(dependent);
                    }
                }
            }
        }
        values.into_boxed_slice()
    }
}

/// Infer the root protocol parameter together with its mutually dependent parameters.
/// Declarations outside that component remain authoritative. Equations and effective values are
/// cached separately, so dependency discovery does not repeat the semantic type traversal.
///
/// For example, this infers contravariance for `T_co` despite its declaration:
///
/// ```python
/// from typing import Protocol, TypeVar
///
/// T_co = TypeVar("T_co", covariant=True)
/// class Sink(Protocol[T_co]):
///     def write(self, value: T_co) -> None: ...
///     def next(self) -> "Sink[T_co]": ...
/// ```
///
/// Callers select supported protocol parameters and normalize bivariance to covariance only
/// after inference, so unused parameters do not introduce constraints into a recursive component.
#[salsa::tracked(returns(copy), cycle_initial=|_, _, _, _, _, _| TypeVarVariance::Bivariant, heap_size=ruff_memory_usage::heap_size)]
pub(crate) fn infer_protocol_variance<'db>(
    db: &'db dyn Db,
    class: StaticClassLiteral<'db>,
    typevar: BoundTypeVarIdentity<'db>,
    declared: TypeVarVariance,
) -> TypeVarVariance {
    let root = VarianceVariable::new(
        db,
        VarianceOrigin::ProtocolParameter(class, declared),
        typevar,
    );
    let mut pending = vec![root];
    let mut visited = FxHashSet::default();
    let mut incoming: FxHashMap<_, Vec<_>> = FxHashMap::default();
    let mut variables = Vec::new();

    while let Some(variable) = pending.pop() {
        if !visited.insert(variable) {
            continue;
        }
        for &dependency in variable.dependencies(db) {
            incoming.entry(dependency).or_default().push(variable);
            pending.push(dependency);
        }
        variables.push(variable);
    }

    // Every visited variable is reachable from the root. Those with a path back to the root
    // therefore form exactly its strongly connected component.
    let mut component = FxHashSet::default();
    pending.push(root);
    while let Some(variable) = pending.pop() {
        if component.insert(variable)
            && let Some(predecessors) = incoming.get(&variable)
        {
            pending.extend(predecessors.iter().copied());
        }
    }
    variables.retain(|variable| component.contains(variable));
    variables.sort_unstable_by_key(AsId::as_id);
    let root_index = variables.binary_search_by_key(&root.as_id(), AsId::as_id);
    let component = VarianceComponent::new(db, variables.into_boxed_slice());
    root_index
        .ok()
        .and_then(|index| component.solution(db).get(index).copied())
        .unwrap_or(TypeVarVariance::Bivariant)
}
