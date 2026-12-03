//! Inference of explicit return annotations that depend on function signatures.
//!
//! A pending return can have a lower bound for comparing signatures, but
//! only a supplied type can establish that a call cannot return. Start a
//! cyclic return with a reference to its declaration. If that reference
//! comes back unguarded, use any supplied alternative. With no other input,
//! recover gradually and retain the origin so later inputs can revise it.
//!
//! A constructor or a group of overloads can supply several independent
//! results. Forward exact references with known answers within one revision.
//! Reevaluate computations on those inputs, including conditions and uses
//! of values as types. Salsa tracks dependencies across revisions and heads.

mod decision;

use std::cell::{OnceCell, RefCell};

pub(in crate::types) use decision::ReturnChoice;
use decision::supplied_returns;

use ruff_db::parsed::parsed_module;
use rustc_hash::{FxHashMap, FxHashSet};

use ty_python_core::definition::{Definition, DefinitionKind};
use ty_python_core::scope::ScopeId;

use super::try_function_signature_expression_type;
use crate::types::generics::Specialization;
use crate::types::set_theoretic::builder::MAX_NON_RECURSIVE_UNION_LITERALS;
use crate::types::tuple::{TupleSpec, TupleType, VariableLengthTuple, VariableSegment};
use crate::types::visitor::TypeKind;
use crate::types::{
    CallableType, ClassType, DivergentFlags, DivergentOrigin, DivergentType, DynamicType,
    GenericAlias, IntersectionType, MaterializationKind, NegativeIntersectionElements,
    SubclassOfType, Type, TypeContext, TypeMapping, UnionType,
    any_over_type_including_alias_arguments, infer_definition_types,
};
use crate::{Db, FxIndexMap, FxIndexSet, FxOrderSet, ProgramEnvironment};

/// A signature can have several independently recursive returns. Also, several inference
/// queries use the definition itself as their key. Give each return a distinct identity so
/// we can recognize feedback to *this annotation*, even across nested Salsa cycles.
#[salsa::interned(debug, heap_size=ruff_memory_usage::heap_size)]
pub(in crate::types) struct ReturnAnnotation<'db> {
    #[returns(copy)]
    definition: Definition<'db>,
}

fn infer_annotation<'db>(db: &'db dyn Db, definition: Definition<'db>) -> Option<Type<'db>> {
    annotation_inputs(db, definition).map(|(ty, _)| ty)
}

fn annotation_inputs<'db>(
    db: &'db dyn Db,
    definition: Definition<'db>,
) -> Option<(Type<'db>, bool)> {
    let module = parsed_module(db, definition.python_file(db)).load(db);
    let DefinitionKind::Function(function) = definition.kind(db) else {
        unreachable!("expected a function definition");
    };
    let Some(returns) = function.node(&module).returns.as_deref() else {
        return Some((Type::unknown(), false));
    };
    try_function_signature_expression_type(db, definition, returns)
        .ok()
        .map(|(ty, flags)| {
            (
                ty,
                flags.contains(super::TypeExpressionFlags::READ_RETURN_TRIAL),
            )
        })
}

/// Salsa returns `None` if obtaining the annotation would close a cycle.
#[salsa::tracked(returns(copy), cycle_result=|_, _, _| None, heap_size=ruff_memory_usage::heap_size)]
fn independent_return<'db>(db: &'db dyn Db, definition: Definition<'db>) -> Option<Type<'db>> {
    infer_annotation(db, definition)
}

/// Ask whether a *different* inference region can already read a finished
/// signature which still has unresolved inputs. Salsa returns the fallback
/// whenever this query participates in an active cycle. A declaration can
/// consequently be pending for one reader but complete for another.
#[salsa::tracked(returns(copy), cycle_result=|_, _, _, _, _, _| false, heap_size=ruff_memory_usage::heap_size)]
fn has_residual_return<'db>(
    db: &'db dyn Db,
    definition: Definition<'db>,
    _scope: ScopeId<'db>,
    _observer: Option<Definition<'db>>,
    observed: Option<Type<'db>>,
) -> bool {
    let Some(mut function) = infer_definition_types(db, definition).function_type(definition)
    else {
        return false;
    };

    // Re-read the actual callable. A single overload's raw signature
    // can stabilize before the public group has supplied all of its inputs.
    if function.literal(db).last_definition.is_overload(db)
        && function.last_definition(db) == definition
    {
        let uses = ty_python_core::use_def_map(db, definition.scope(db));
        let mut definitions = uses
            .end_of_scope_bindings(definition.place(db))
            .filter_map(|binding| binding.binding.definition());
        let Some(last) = definitions.next() else {
            return false;
        };
        if definitions.next().is_some() || !last.kind(db).is_function_def() {
            return false;
        }
        let Some(public) = infer_definition_types(db, last).function_type(last) else {
            return false;
        };
        function = public;
    }

    // A later binding may have shadowed the original function.
    let Some(signature) = function
        .signature(db)
        .overloads
        .iter()
        .find(|sig| sig.definition == Some(definition))
    else {
        return false;
    };
    any_over_type_including_alias_arguments(
        db,
        &ProgramEnvironment::from_definition(definition),
        signature.return_ty,
        |v| match observed {
            Some(ty) => ty == v,
            None => v.is_return_estimate(),
        },
    )
}

impl<'db> Type<'db> {
    /// An unfinished calculation can have several operands. Check for
    /// this operation in the finished return of its producer. One of
    /// the operands can have a concrete type in a different overload.
    pub(in crate::types) fn observe_computation(
        self,
        db: &'db dyn Db,
        source: Definition<'db>,
        scope: ScopeId<'db>,
        observer: Option<Definition<'db>>,
    ) -> Self {
        if self.as_divergent().is_some_and(|m| {
            m.is_named_calculation() && !m.flags().contains(DivergentFlags::EXPLICIT_BOUND)
        }) && !observer
            .is_some_and(|d| d.scope(db) == source.scope(db) && d.place(db) == source.place(db))
            && has_residual_return(db, source, scope, observer, Some(self))
        {
            return Type::unknown();
        }
        self
    }

    /// A group of positive references can reach a fixed point without
    /// supplying an answer to any of them. Outside that group, evaluate
    /// expressions on the resulting gradual value normally.
    pub(in crate::types) fn observe_return(
        self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        scope: ScopeId<'db>,
        observer: Option<Definition<'db>>,
    ) -> Self {
        if let Type::Union(u) = self
            && self.only_return_estimates(db)
        {
            return UnionType::from_elements_cycle_recovery(
                db,
                env,
                u.elements(db)
                    .iter()
                    .map(|t| t.observe_return(db, env, scope, observer)),
            );
        }
        let Self::Divergent(marker) = self else {
            return self;
        };
        if !marker.is_return_estimate() {
            return self;
        }
        if let DivergentOrigin::Choice(c, _, true) = marker.origin
            && let Some(e) = c.expression(db)
        {
            return self.observe_computation(db, e.definition(db), scope, observer);
        }
        let source = match marker.source(db).origin {
            DivergentOrigin::Return(annotation, _) => annotation.definition(db),
            DivergentOrigin::Field(position, _) => position.definition(db),
            _ => return self,
        };
        // Building a sibling overload can reenter the same callable's
        // initializer. Only an outside reader can observe a completed group.
        if observer
            .is_some_and(|d| d.scope(db) == source.scope(db) && d.place(db) == source.place(db))
            || !has_residual_return(db, source, scope, observer, None)
        {
            return self;
        }
        if marker.flags().contains(DivergentFlags::EXPLICIT_BOUND)
            && let Some(kind) = marker.materialization_kind()
        {
            Self::unknown().materialization(db, env, kind)
        } else {
            Self::unknown()
        }
    }
}

fn is_placeholder(ty: Type<'_>) -> bool {
    matches!(
        ty,
        Type::Divergent(_) | Type::Dynamic(DynamicType::Any | DynamicType::UndeterminedReturn(_))
    )
}

/// A scalar without a back-reference can be propagated immediately. A constructor can
/// enclose a dependency on this declaration even when the outer type is already known.
fn is_resolved_scalar<'db>(db: &'db dyn Db, ty: Type<'db>) -> bool {
    match ty {
        Type::Union(union) => union
            .elements(db)
            .iter()
            .all(|&element| is_resolved_scalar(db, element)),
        Type::NominalInstance(_) => {
            ty.exact_tuple_instance_spec(db).is_none() && !ty.is_specialized_generic(db)
        }
        _ => matches!(TypeKind::from(ty), TypeKind::Atomic) && !is_placeholder(ty),
    }
}

pub(in crate::types) fn annotated_return<'db>(
    db: &'db dyn Db,
    definition: Definition<'db>,
) -> Type<'db> {
    annotated_return_input(db, definition).0
}

pub(super) fn annotated_return_input<'db>(
    db: &'db dyn Db,
    definition: Definition<'db>,
) -> (Type<'db>, bool) {
    if let Some(ty) = independent_return(db, definition) {
        return (ty, false);
    }
    let annotation = ReturnAnnotation::new(db, definition);
    cyclic_return(db, annotation)
        .map(|r| (r.ty, r.trial))
        .unwrap_or_else(|| {
            (
                Type::Divergent(DivergentType::return_estimate(annotation)),
                false,
            )
        })
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, get_size2::GetSize, salsa::SalsaValue)]
struct CyclicReturn<'db> {
    trial: bool,
    computed: Option<ComputedPositions<'db>>,
    ty: Type<'db>,
    common: Option<Type<'db>>,
}

#[salsa::tracked(
    returns(copy),
    cycle_initial=|_, _, _, _| None,
    cycle_fn=revise_cyclic_return,
    heap_size=ruff_memory_usage::heap_size
)]
fn cyclic_return<'db>(
    db: &'db dyn Db,
    annotation: ReturnAnnotation<'db>,
) -> Option<CyclicReturn<'db>> {
    let definition = annotation.definition(db);
    let ty = annotation_inputs(db, definition);
    // A different query can already be the head of this cycle. Make this declaration a
    // head as well so its estimate is revised regardless of which query was read first.
    let before = cyclic_return(db, annotation).map(|r| r.ty);
    let (ty, trial) = ty?;
    let ty = verify_empty_alternatives(db, annotation, ty, before);
    let ty = release_computations(db, annotation, ty);
    let ty = revalidate_copied_returns(db, annotation, ty);
    let ty = advance_fields(db, annotation, ty);
    // An alias body can depend on another active query. Read it here so
    // Salsa knows all the cycle heads before it invokes recovery.
    let env = ProgramEnvironment::from_definition(definition);
    let ty = ty.expose_previous_return(db, &env, before, definition);
    Some(CyclicReturn {
        trial,
        computed: None,
        ty,
        common: None,
    })
}

#[derive(Debug, PartialEq, Eq, get_size2::GetSize, salsa::SalsaValue)]
pub(in crate::types) struct OverloadGroup<'db> {
    pub(in crate::types) signature: super::CallableSignature<'db>,
    copies: Option<std::sync::Arc<[Option<usize>]>>,
}

impl<'db> OverloadGroup<'db> {
    pub(in crate::types) fn new(signature: super::CallableSignature<'db>) -> Self {
        Self {
            signature,
            copies: None,
        }
    }

    pub(in crate::types) fn forward(&mut self, db: &'db dyn Db, env: &ProgramEnvironment<'db>) {
        let group = &mut self.signature.overloads;
        if group.iter().any(
            |s| matches!(s.return_ty, Type::Divergent(d) if d.flags() == DivergentFlags::FROM_RETURN),
        ) {
            let mut ids = FxHashMap::default();
            for (i, s) in group.iter().enumerate() {
                if let Some(def) = s.definition {
                    ids.entry(def)
                        .and_modify(|e| *e = None)
                        .or_insert(s.generic_context.is_none().then_some(i));
                }
            }
            let links: Vec<_> = group
                .iter()
                .enumerate()
                .map(|(i, s)| {
                    let m = s.return_ty.as_divergent()?;
                    let DivergentOrigin::Return(a, _) = m.origin else {
                        return None;
                    };
                    if m != DivergentType::return_estimate(a)
                        || ids.get(&s.definition?) != Some(&Some(i))
                    {
                        return None;
                    }
                    ids.get(&a.definition(db))
                        .copied()
                        .flatten()
                        .filter(|&j| i != j)
                })
                .collect();
            if links.iter().any(Option::is_some) {
                self.copies = Some(links.into());
            }
        }
        forward_overloads(db, env, None, group);
    }

    pub(in crate::types) fn normalize(
        mut self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        earlier: &Self,
        cycle: &salsa::Cycle,
    ) -> Self {
        let old = &earlier.signature;
        self.signature = self.signature.cycle_normalized(db, env, old, cycle);
        let values = &mut self.signature.overloads;
        if cycle.iteration() >= Type::MAX_TYPE_CYCLE_ITERATIONS
            || old.overloads.len() != values.len()
        {
            self.copies = None;
            return self;
        }
        if let Some(links) = &earlier.copies
            && old.overloads.iter().zip(values.iter()).all(|(a, b)| {
                a.definition == b.definition && a.generic_context == b.generic_context
            })
        {
            if let Some(current) = &mut self.copies {
                for (a, b) in std::sync::Arc::make_mut(current)
                    .iter_mut()
                    .zip(links.iter())
                {
                    *a = a.or(*b);
                }
            } else {
                self.copies = Some(links.clone());
            }
            let now: Vec<_> = values.iter().map(|s| s.return_ty).collect();
            let before: Vec<_> = old.overloads.iter().map(|s| s.return_ty).collect();
            if let Some(wider) = widen_copies(
                db,
                &now,
                &before,
                self.copies.as_ref().unwrap().iter().copied(),
            ) {
                for (s, ty) in values.iter_mut().zip(wider) {
                    s.return_ty = ty;
                }
            }
        }
        self
    }
}
fn grow_equal_positions<'db>(
    db: &'db dyn Db,
    env: &ProgramEnvironment<'db>,
    definition: Definition<'db>,
    current: Type<'db>,
    old: Type<'db>,
    template: Type<'db>,
) -> Option<Type<'db>> {
    let current = current.exact_tuple_instance_spec(db)?;
    let old = old.exact_tuple_instance_spec(db)?;
    let template = template.exact_tuple_instance_spec(db)?;
    let values = current.as_fixed_length()?.all_elements();
    let old = old.as_fixed_length()?.all_elements();
    let template = template.as_fixed_length()?.all_elements();
    if values.len() != old.len() || old.len() != template.len() {
        return None;
    }
    let sources = template.iter().enumerate().map(|(i, &source)| {
        if let Type::Divergent(m) = source
            && let DivergentOrigin::Field(field, flags) = m.origin
            && flags == DivergentFlags::FIELD
            && field.definition(db) == definition
            && let [(Constructor::Tuple(n), j)] = field.path(db).as_ref()
            && *n == values.len()
            && *j < *n
            && *j != i
        {
            Some(*j)
        } else {
            None
        }
    });
    widen_copies(db, values, old, sources).map(|v| Type::heterogeneous_tuple(db, env, v))
}

fn widen_copies<'db>(
    db: &'db dyn Db,
    values: &[Type<'db>],
    old: &[Type<'db>],
    sources: impl Iterator<Item = Option<usize>>,
) -> Option<Vec<Type<'db>>> {
    let mut dependents = vec![Vec::new(); values.len()];
    let mut stack = Vec::new();
    for (i, source) in sources.enumerate() {
        if let Some(j) = source
            && old[j] == values[i]
        {
            dependents[j].push(i);
        }
        if old[i] != values[i] && values[i] != Type::Never && values[i].is_closed_return(db) {
            stack.push(i);
        }
    }
    if stack.is_empty() {
        return None;
    }
    let mut next = values.to_vec();
    let mut visited = vec![false; next.len()];
    while let Some(j) = stack.pop() {
        for &i in &dependents[j] {
            if !visited[i]
                && next[i] != Type::Never
                && next[i] != next[j]
                && next[i].is_closed_return(db)
                && next[j].as_union().is_some_and(|u| match next[i] {
                    Type::Union(v) => v.elements(db).iter().all(|&x| u.contains_member(db, x)),
                    t => u.contains_member(db, t),
                })
            {
                visited[i] = true;
                next[i] = next[j];
                stack.push(i);
            }
        }
    }
    (next != values).then_some(next)
}

fn positions_for_projection<'db>(
    db: &'db dyn Db,
    env: &ProgramEnvironment<'db>,
    definition: Definition<'db>,
    first: Type<'db>,
    second: Type<'db>,
) -> FxHashSet<&'db [(Constructor<'db>, usize)]> {
    let paths = RefCell::new(FxHashSet::default());
    for ty in [first, second] {
        any_over_type_including_alias_arguments(db, env, ty, |t| {
            if let Type::Divergent(m) = t
                && let DivergentOrigin::Field(p, flags) = m.origin
                && flags == DivergentFlags::FIELD
                && p.definition(db) == definition
            {
                let path = p.path(db);
                let mut paths = paths.borrow_mut();
                for n in (0..path.len()).rev() {
                    if !paths.insert(&path[..n]) {
                        break;
                    }
                }
            }
            false
        });
    }
    paths.into_inner()
}

/// Positions at which an operation consumed a pending input. A positive copy
/// can collect large, independently declared sets without expanding them.
#[salsa::interned(debug, heap_size = ruff_memory_usage::heap_size)]
struct ComputedPositions<'db> {
    #[returns(ref)]
    positions: Box<[DivergentType<'db>]>,
}

impl get_size2::GetSize for ComputedPositions<'_> {}

fn has_pending_calculation<'db>(db: &'db dyn Db, ty: Type<'db>) -> bool {
    let pending = |term: Type<'db>| {
        term.as_divergent()
            .or_else(|| term.return_reference())
            .is_some_and(|input| input.flags().contains(DivergentFlags::DEPENDENT))
    };
    ty.as_union().map_or_else(
        || pending(ty),
        |union| union.elements(db).iter().copied().any(pending),
    )
}

/// Widen rapidly growing sets of inferred literals at the same return position.
/// An operation can read this position through a chain of copies. Its first
/// pending operand alone need not identify the feedback. Instead, consider
/// pairing the newly inferred members of one family with its prior members.
/// Apply ordinary recursive promotion only if that product exceeds the union
/// budget. A small recurrence can still close exactly. A later supplied
/// result can replace this approximation before the usual widening limit.
fn growing_literals<'db>(
    db: &'db dyn Db,
    env: &ProgramEnvironment<'db>,
    previous: Type<'db>,
    ty: Type<'db>,
) -> Option<Type<'db>> {
    let earlier = previous.as_union()?;
    let now = ty.as_union()?;
    let old = earlier.elements(db);
    let new = now.elements(db);
    let delta = new.len().saturating_sub(old.len());
    if delta.saturating_mul(old.len()) <= MAX_NON_RECURSIVE_UNION_LITERALS
        || !old.iter().all(|&v| now.contains_member(db, v))
    {
        return None;
    }
    let family = |v: Type<'db>| match v {
        Type::LiteralValue(lit) if lit.is_promotable() => Some(std::mem::discriminant(&lit.kind())),
        _ => None,
    };
    let mut added = new
        .iter()
        .copied()
        .filter(|&t| !earlier.contains_member(db, t));
    let key = family(added.next()?)?;
    if !added.all(|t| family(t) == Some(key)) {
        return None;
    }

    let generated = old.iter().copied().filter(|&t| family(t) == Some(key));
    if delta.saturating_mul(generated.clone().count()) <= MAX_NON_RECURSIVE_UNION_LITERALS {
        return None;
    }
    let bound =
        UnionType::from_elements_cycle_recovery(db, env, generated).promoted_literals(db, env)?;
    let retained = new.iter().copied().filter(|&v| family(v) != Some(key));
    Some(UnionType::from_elements_cycle_recovery(
        db,
        env,
        retained.chain([bound]),
    ))
}

#[expect(
    clippy::ref_option,
    reason = "Salsa passes the previous value by reference"
)]
fn revise_cyclic_return<'db>(
    db: &'db dyn Db,
    cycle: &salsa::Cycle,
    previous: &Option<CyclicReturn<'db>>,
    current: Option<CyclicReturn<'db>>,
    annotation: ReturnAnnotation<'db>,
) -> Option<CyclicReturn<'db>> {
    let old = previous.map(|r| r.ty);
    let definition = annotation.definition(db);
    let env = ProgramEnvironment::from_definition(definition);
    let input = current.map(|r| r.ty);
    let mut computed = previous.and_then(|p| p.computed);
    let mut ty = revise_return(db, cycle, &old, input, annotation, &mut computed)?;
    if cycle.iteration() < Type::MAX_TYPE_CYCLE_ITERATIONS {
        let owner = DivergentType::return_estimate(annotation);
        let was_computed = computed.is_some_and(|g| g.positions(db).contains(&owner));
        let calculating = !was_computed && input.is_some_and(|t| has_pending_calculation(db, t));
        if calculating {
            let mut positions = computed.map_or_else(Vec::new, |g| g.positions(db).to_vec());
            positions.push(owner);
            computed = Some(ComputedPositions::new(db, positions.into_boxed_slice()));
        }
        if (was_computed || calculating)
            && let Some(wider) = old.and_then(|earlier| growing_literals(db, &env, earlier, ty))
        {
            ty = wider;
        }
    }
    let mut common = previous.and_then(|p| p.common);
    let project = |value: Type<'db>, earlier: Type<'db>, finalize| {
        ReturnFields {
            positions: positions_for_projection(db, &env, definition, value, earlier),
            projection: Some(finalize),
            definition: Some(definition),
            ..ReturnFields::default()
        }
        .field(db, &env, value, Some(earlier))
    };
    // Keep agreeing structure by position. This template is never a supplied
    // type. In particular, preserve bare copy positions before forwarding
    // replaces them with estimates that happen to equal a sibling's value.
    if cycle.iteration() < Type::MAX_TYPE_CYCLE_ITERATIONS {
        if ReturnFields::is_data(ty) && !is_resolved_scalar(db, ty) {
            if let Some(template) = common
                && let Some(before) = old
                && before != ty
                && let Some(wider) =
                    grow_equal_positions(db, &env, definition, ty, before, template)
            {
                ty = wider;
            }
            common = Some(match common {
                Some(prior) if prior != ty => {
                    let value = input.filter(|t| ReturnFields::is_data(*t)).unwrap_or(ty);
                    project(value, prior, false)
                }
                _ => ty,
            });
        }
    } else if let Some(template) = common
        && let Some(before) = old
        && let Some(now) = input
        && ReturnFields::is_data(now)
        && (ty == Type::unknown()
            || (cycle.iteration() == Type::MAX_TYPE_CYCLE_ITERATIONS
                && now != before
                && ty != before))
    {
        // Revalidate against both current estimates. Use a product bound at
        // most once, so further incompatible growth still stops.
        let interim = project(before, template, true);
        let bound = project(now, interim, true);
        if bound != Type::unknown() {
            ty = bound;
        }
        common = None;
    }
    // Evaluating a trial can yield a static type, e.g. one arm of a
    // conditional. That type is still provisional. A first supplied scalar
    // can replace it at widening. Never re-arm this exception after widening.
    let was_trial = previous.is_some_and(|p| p.trial);
    let read_trial = current.map_or(was_trial, |p| p.trial);
    let trial = if cycle.iteration() < Type::MAX_TYPE_CYCLE_ITERATIONS
        || cycle.iteration() == Type::MAX_TYPE_CYCLE_ITERATIONS && read_trial
    {
        read_trial
    } else if was_trial
        && !read_trial
        && let Some(supplied) = input.filter(|v| v.is_closed_return(db))
    {
        ty = supplied;
        false
    } else {
        was_trial && (read_trial || input.is_some_and(|v| v.only_return_estimates(db)))
    };
    // A trial first consumed after widening can make an operation appear
    // to supply a static answer. It can neither start another round of
    // trials nor permanently contribute that speculative alternative.
    if cycle.iteration() > Type::MAX_TYPE_CYCLE_ITERATIONS
        && read_trial
        && !was_trial
        && old.is_some_and(Type::is_return_trial)
        && ty.is_closed_return(db)
    {
        ty = Type::unknown();
    }
    Some(CyclicReturn {
        trial,
        computed,
        ty,
        common,
    })
}

/// Evaluate pending operations and specialized aliases where Salsa can track their inputs.
/// The recovery callback can only shorten, compare and forward stored types.
fn advance_fields<'db>(
    db: &'db dyn Db,
    annotation: ReturnAnnotation<'db>,
    ty: Type<'db>,
) -> Type<'db> {
    let definition = annotation.definition(db);
    let env = ProgramEnvironment::from_definition(definition);
    if !ReturnFields::is_data(ty) && !matches!(ty, Type::Union(_))
        || !any_over_type_including_alias_arguments(db, &env, ty, |term| match term {
            Type::Divergent(m) => matches!(m.origin, DivergentOrigin::Choice(_, _, true)),
            Type::TypeAlias(alias) => alias.specialization(db).is_some(),
            _ => false,
        })
    {
        return ty;
    }
    let mut fields = ReturnFields {
        definition: Some(definition),
        checked_inputs: Some(Box::new(CheckedInputs {
            pass: InputPass::Advance,
            ..CheckedInputs::default()
        })),
        ..ReturnFields::default()
    };
    fields.field(db, &env, ty, None)
}

fn record_inputs<'db>(
    db: &'db dyn Db,
    decl: Definition<'db>,
    current: Type<'db>,
    inputs: &mut FxIndexMap<DivergentType<'db>, Type<'db>>,
) {
    let scope = ProgramEnvironment::from_definition(decl);
    let mut reader = ReturnFields {
        definition: Some(decl),
        checked_inputs: Some(Box::default()),
        ..ReturnFields::default()
    };
    reader.field(db, &scope, current, None);
    inputs.extend(reader.checked_inputs.unwrap().terms);
}

/// Determine whether it is time to evaluate a disjunction of computations
/// with a gradual input. One arm feeding back into the annotation does
/// not tell us whether the other arms are about to receive values.
fn release_computations<'db>(
    db: &'db dyn Db,
    annotation: ReturnAnnotation<'db>,
    ty: Type<'db>,
) -> Type<'db> {
    let definition = annotation.definition(db);
    let env = ProgramEnvironment::from_definition(definition);
    let pending = |v: Type<'db>| {
        v.as_union().is_some_and(|u| {
            v.only_return_estimates(db)
                && u.elements(db).iter().any(|t| {
                    t.as_divergent().is_some_and(|m| {
                        m.flags()
                            .contains(DivergentFlags::PROJECTION | DivergentFlags::DEPENDENT)
                            && matches!(
                                m.source(db).origin,
                                DivergentOrigin::Return(..) | DivergentOrigin::Field(..)
                            )
                    })
                })
        })
    };
    if !any_over_type_including_alias_arguments(db, &env, ty, pending) {
        return ty;
    }
    check_inputs(db, definition, ty, InputCheck::Trial, |owner, t| {
        pending(t)
            && t.as_union().unwrap().elements(db).iter().any(|value| {
                value
                    .as_divergent()
                    .is_some_and(|m| m.references(db, owner))
            })
    })
}

#[derive(Clone, Copy, PartialEq)]
enum InputCheck {
    /// Every position must reach a supplied empty answer.
    Empty,
    /// Every operand must still be waiting. This only permits reevaluation.
    Trial,
}

/// Verify a proposed empty alternative using current positive dependencies.
fn verify_empty_alternatives<'db>(
    db: &'db dyn Db,
    annotation: ReturnAnnotation<'db>,
    ty: Type<'db>,
    before: Option<Type<'db>>,
) -> Type<'db> {
    let definition = annotation.definition(db);
    let env = ProgramEnvironment::from_definition(definition);
    let empty = |t: Type<'db>| {
        t.as_divergent().is_some_and(|m| {
            m.flags()
                .intersects(DivergentFlags::NEVER_ALTERNATIVE | DivergentFlags::EMPTY_SOURCE)
        })
    };
    // A copied return may reach an empty source through another head.
    // Looking through an overload before the group is ready can read an
    // initializer in place of that group. Until a source appears, only
    // follow a copy when this declaration supplies the whole binding.
    let copies = ty.only_return_estimates(db) && {
        let uses = ty_python_core::use_def_map(db, definition.scope(db));
        let mut bindings = uses.end_of_scope_bindings(definition.place(db));
        bindings
            .next()
            .is_some_and(|b| b.binding.definition() == Some(definition))
            && bindings.next().is_none()
    };
    // The earlier answer can trigger a check, but only the current
    // equations can prove that a reopened position is still empty.
    let reopen = before.is_some_and(|old| {
        old != ty && any_over_type_including_alias_arguments(db, &env, old, |t| t == Type::Never)
    });
    if !any_over_type_including_alias_arguments(db, &env, ty, |t| {
        empty(t)
            || (t.is_forwardable_return()
                && (reopen
                    || copies
                        && matches!(
                            t.as_divergent().map(|m| m.origin),
                            Some(DivergentOrigin::Return(..))
                        )))
    }) {
        return ty;
    }
    check_inputs(db, definition, ty, InputCheck::Empty, |_, value| {
        value.only_return_estimates(db)
    })
}

/// Read each declaration at most once per check, in the tracked body. Cycle
/// recovery itself must not introduce a head. Propagate blockers back to
/// every dependent position, including those in other heads.
fn check_inputs<'db>(
    db: &'db dyn Db,
    definition: Definition<'db>,
    ty: Type<'db>,
    goal: InputCheck,
    root_input: impl Fn(DivergentType<'db>, Type<'db>) -> bool,
) -> Type<'db> {
    let env = ProgramEnvironment::from_definition(definition);
    let root = ty.expose_return_aliases(db, &env);
    let mut seen = FxHashSet::default();
    let mut incoming = FxIndexMap::default();
    record_inputs(db, definition, root, &mut incoming);
    seen.insert(definition);
    let mut positions = FxIndexSet::default();
    for (&key, &value) in &incoming {
        if root_input(key, value) {
            positions.insert(key);
        }
    }
    let roots = positions.len();
    if roots == 0 {
        return ty;
    }
    let mut callers = vec![Vec::new(); roots];
    let mut sources = Vec::new();
    let mut blocked = Vec::new();
    let mut rejected = Vec::new();
    let mut visit = 0;
    while visit < positions.len() {
        let i = visit;
        visit += 1;
        let key = positions[i];
        let decl = match key.origin {
            DivergentOrigin::Return(a, _) => a.definition(db),
            DivergentOrigin::Field(p, _) => p.definition(db),
            _ => unreachable!(),
        };
        if seen.insert(decl)
            // A result computed on a recovery trial is still provisional,
            // even if the operation on that trial produced a static type.
            && let Some((input, false)) = annotation_inputs(db, decl)
        {
            let local = ProgramEnvironment::from_definition(decl);
            record_inputs(
                db,
                decl,
                input.expose_return_aliases(db, &local),
                &mut incoming,
            );
        }
        let Some(&value) = incoming.get(&key) else {
            blocked.push(i);
            continue;
        };
        if goal == InputCheck::Trial && !value.only_return_estimates(db) {
            blocked.push(i);
            continue;
        }
        if value == Type::Never {
            sources.push(i);
            continue;
        }
        // An actual nonempty or gradual answer refutes the offer. Other
        // positions can now copy it through a union with Never.
        if value.is_closed_return(db) || value == Type::unknown() {
            rejected.push(i);
            blocked.push(i);
            continue;
        }
        let terms = match &value {
            Type::Union(u) => u.elements(db),
            _ => std::slice::from_ref(&value),
        };
        for &term in terms {
            let Type::Divergent(m) = term else {
                blocked.push(i);
                continue;
            };
            // Canonicalization can discard operands of a captured or
            // incomplete computation. Its representative cannot establish
            // that all the operands are waiting.
            if goal == InputCheck::Trial
                && let DivergentOrigin::Choice(c, _, true) = m.origin
                && c.independent(db) == Type::Never
                && !m
                    .flags()
                    .intersects(DivergentFlags::EMPTY_SOURCE | DivergentFlags::ISSUED)
                && let Some(operands) = m.trial_inputs(db)
            {
                for dependency in operands {
                    let (index, new) = positions.insert_full(dependency);
                    if new {
                        callers.push(Vec::new());
                    }
                    callers[index].push(i);
                }
                continue;
            }
            if goal == InputCheck::Trial
                && (matches!(m.origin, DivergentOrigin::Choice(c, _, exact)
                    if !exact || c.expression(db).is_some() || c.independent(db) != Type::Never)
                    || m.flags()
                        .intersects(DivergentFlags::EMPTY_SOURCE | DivergentFlags::ISSUED)
                    || m.source(db) == key)
            {
                blocked.push(i);
                break;
            }
            let m = m.source(db);
            // A producer may have issued an estimate for a computation.
            // Follow it only by checking that producer's entire input as well.
            if goal == InputCheck::Empty && !m.without_issuance().preserves_empty() {
                // A named computation can introduce values even if its input
                // is empty. Withdraw this offer. A shared signature still
                // waiting for its declaration does not refute the offer.
                if m.flags().intersects(
                    DivergentFlags::DEPENDENT
                        | DivergentFlags::NEGATIVE
                        | DivergentFlags::COMPLEMENT,
                ) && matches!(
                    m.origin,
                    DivergentOrigin::Return(..) | DivergentOrigin::Field(..)
                ) {
                    rejected.push(i);
                }
                blocked.push(i);
                continue;
            }
            let dependency = match m.origin {
                DivergentOrigin::Return(a, _) => DivergentType::return_estimate(a),
                DivergentOrigin::Field(p, _) => DivergentType::field(p),
                _ => {
                    blocked.push(i);
                    if goal == InputCheck::Trial {
                        break;
                    }
                    continue;
                }
            };
            let (index, new) = positions.insert_full(dependency);
            if new {
                callers.push(Vec::new());
            }
            callers[index].push(i);
            if m.flags().contains(DivergentFlags::NEVER_ALTERNATIVE) {
                sources.push(i);
            }
        }
    }
    // Every dependency must itself reach a supplied answer. An empty
    // alternative in a caller doesn't supply its unproductive callee.
    let ancestors = |mut stack: Vec<usize>| {
        let mut reached = vec![false; positions.len()];
        while let Some(i) = stack.pop() {
            if !std::mem::replace(&mut reached[i], true) {
                stack.extend(&callers[i]);
            }
        }
        reached
    };
    if goal == InputCheck::Empty {
        let anchored = ancestors(sources);
        blocked.extend(
            anchored
                .iter()
                .enumerate()
                .filter_map(|(i, &a)| (!a).then_some(i)),
        );
    }
    let unresolved = ancestors(blocked);
    let excluded = ancestors(rejected);
    let mut results = CheckedInputs {
        pass: InputPass::Verify,
        ..CheckedInputs::default()
    };
    for (i, key) in positions.into_iter().enumerate() {
        if goal == InputCheck::Trial {
            if i < roots && !unresolved[i] {
                results.trials.insert(key);
            }
            continue;
        }
        if excluded[i] && i < roots {
            results.rejected.insert(key);
        }
        if !unresolved[i]
            && (i < roots
                || matches!(key.origin, DivergentOrigin::Field(p, _) if p.definition(db) == definition))
        {
            results.terms.insert(key, incoming[&key]);
        }
    }
    if results.terms.is_empty() && results.rejected.is_empty() && results.trials.is_empty() {
        return ty;
    }
    let mut rewrite = ReturnFields {
        definition: Some(definition),
        checked_inputs: Some(Box::new(results)),
        ..ReturnFields::default()
    };
    rewrite.field(db, &env, root, None)
}

#[derive(Default, PartialEq, Eq)]
enum InputPass {
    #[default]
    Record,
    Verify,
    Advance,
}

#[derive(Default)]
struct CheckedInputs<'db> {
    pass: InputPass,
    trials: FxHashSet<DivergentType<'db>>,
    terms: FxIndexMap<DivergentType<'db>, Type<'db>>,
    seen: FxHashSet<Type<'db>>,
    rejected: FxHashSet<DivergentType<'db>>,
}

/// Several heads can keep passing around a copy of an earlier gradual answer
/// even after its source has resolved. Read the source here, in the tracked
/// body, so that a change there invalidates the copy. Only remove a copy if
/// the union already contains the entire new answer.
fn revalidate_copied_returns<'db>(
    db: &'db dyn Db,
    annotation: ReturnAnnotation<'db>,
    ty: Type<'db>,
) -> Type<'db> {
    let members = match &ty {
        Type::Union(union) => union.elements(db),
        // A written Never doesn't occupy a slot in the union.
        Type::Dynamic(DynamicType::UndeterminedReturn(marker))
            if marker.flags().contains(DivergentFlags::NEVER_ALTERNATIVE) =>
        {
            std::slice::from_ref(&ty)
        }
        _ => return ty,
    };
    let env = ProgramEnvironment::from_definition(annotation.definition(db));
    let obsolete = |&member: &Type<'db>| {
        let Type::Dynamic(DynamicType::UndeterminedReturn(marker)) = member else {
            return false;
        };
        let DivergentOrigin::Return(source, _) = marker.origin else {
            return false;
        };
        if source == annotation
            || marker.materialization_kind().is_some()
            || marker.flags().difference(DivergentFlags::NEVER_ALTERNATIVE)
                != DivergentFlags::RECOVERED
        {
            return false;
        }

        let Some(answer) = cyclic_return(db, source).map(|r| r.ty) else {
            return false;
        };
        if answer == Type::Never {
            return marker.flags().contains(DivergentFlags::NEVER_ALTERNATIVE);
        }
        let present = |ty: &Type<'db>| !ty.is_dynamic() && members.contains(ty);
        let represented = match answer {
            Type::Union(union) => union.elements(db).iter().all(present),
            ty => present(&ty),
        };
        // A supplied list[Unknown] identifies a list. A reference inside
        // the list or an argument awaiting specialization can still change.
        represented
            && !any_over_type_including_alias_arguments(db, &env, answer, |ty| match ty {
                Type::Dynamic(DynamicType::Any | DynamicType::Unknown) => false,
                Type::Dynamic(_)
                | Type::Divergent(_)
                | Type::TypeVar(_)
                | Type::RecursiveVar(_) => true,
                _ => false,
            })
    };
    let Some(first) = members.iter().position(obsolete) else {
        return ty;
    };
    UnionType::from_elements_cycle_recovery(
        db,
        &env,
        members[..first].iter().copied().chain(
            members[first + 1..]
                .iter()
                .copied()
                .filter(|ty| !obsolete(ty)),
        ),
    )
}

#[expect(
    clippy::ref_option,
    reason = "Salsa passes the previous value by reference"
)]
fn revise_return<'db>(
    db: &'db dyn Db,
    cycle: &salsa::Cycle,
    previous: &Option<Type<'db>>,
    current: Option<Type<'db>>,
    annotation: ReturnAnnotation<'db>,
    computed: &mut Option<ComputedPositions<'db>>,
) -> Option<Type<'db>> {
    let owner = DivergentType::return_estimate(annotation);
    let reference = Type::Divergent(owner);
    // A nested head can re-enter the lexical region even after this return
    // has an answer. Its initializer has supplied no new input. In particular,
    // the previous estimate coming back this way tells us nothing about feedback.
    let Some(current) = current else {
        return Some(previous.unwrap_or(reference));
    };
    let env = ProgramEnvironment::from_definition(annotation.definition(db));
    let current = current.canonical_input(db, &env, Some(owner));
    if let Some(old) = *previous
        && cycle.iteration() < Type::MAX_TYPE_CYCLE_ITERATIONS
        && current.delays_answer(db, old)
    {
        return Some(old);
    }
    if cycle.iteration() < Type::MAX_TYPE_CYCLE_ITERATIONS
        && let Some(proposal) = current.empty_estimate(db, || Some(owner))
    {
        return Some(proposal);
    }

    if previous.is_none() && current.has_pending_projection(db) {
        return Some(reference);
    }
    let current = current
        .clear_empty_sources(db, &env, DivergentFlags::NEVER_ALTERNATIVE)
        .supplied_alternatives(db, &env);
    let current = if cycle.iteration() < Type::MAX_TYPE_CYCLE_ITERATIONS {
        current.position_return_fields(
            db,
            &env,
            *previous,
            annotation.definition(db),
            Some(computed),
        )
    } else if Some(current) != *previous
        && previous.is_some_and(|old| old.contains_return_input(db, &env))
        && Some(current.position_return_fields(
            db,
            &env,
            *previous,
            annotation.definition(db),
            None,
        )) == *previous
    {
        return *previous;
    } else {
        current
    };
    let Some(previous) = *previous else {
        // An already named dependency must be read again when it changes.
        // Replacing every such dependency with a new name can conceal
        // feedback through a chain of computations.
        if current.as_divergent().is_some_and(|m| {
            m.flags().contains(DivergentFlags::DEPENDENT)
                && matches!(m.source(db).origin, DivergentOrigin::Return(..))
        }) {
            return Some(current);
        }
        // A signature copied from another function is also provisional. A
        // constructor written in this annotation can already supply its shape.
        let provisional_signature = matches!(current, Type::Callable(callable)
            if callable.signatures(db).is_cycle_initial()
                || callable.signatures(db).overloads.iter().any(|signature| signature.definition.is_some()));
        return Some(
            if is_placeholder(current)
                || current == Type::unknown()
                || provisional_signature
                || current
                    .as_union()
                    .is_some_and(|union| union.elements(db).iter().copied().any(is_placeholder))
            {
                reference
            } else {
                current
            },
        );
    };

    if cycle.iteration() >= Type::MAX_TYPE_CYCLE_ITERATIONS {
        return Some(current.revise_annotation(db, &env, previous, cycle));
    }

    // An initializer can stand for several results, such as different
    // overloads. Name this return until we know which inputs it reads.
    if current.has_pending_projection(db) && current.only_return_estimates(db) {
        return Some(if previous.only_return_estimates(db) {
            reference
        } else {
            previous
        });
    }
    // A set of positive restrictions can refer to its own position
    // and to other positions. If every input is a materialized
    // restriction, try the neutral element just as for a single input.
    // Keep the other dependencies tracked for the next revision.
    if let Type::Union(u) = current {
        let inputs = u.elements(db);
        if inputs.iter().all(|t| {
            t.as_divergent()
                .is_some_and(|m| m.neutral_input().is_some())
        }) && let Some(input) = inputs
            .iter()
            .filter_map(|t| t.as_divergent())
            .find(|m| m.same_marker(owner))
        {
            return input.neutral_input();
        }
    }
    if let Some(pending) = current.pending_computation(db, &env, || Some(owner)) {
        return Some(pending);
    }
    let whole = current.as_union().is_none();
    let current = without_self_references(db, &env, current, owner);
    let mut result = current.revise_annotation(db, &env, previous, cycle);

    // A whole computation waiting for a particular input can keep its
    // name. In a union, other alternatives (even one just removed as a
    // self-reference) can contribute to the result. Name that result
    // separately so it cannot be mistaken for the input. Positive uses
    // keep the input's name and the restrictions on forwarding its value.
    let computed_input = |ty: Type<'db>| {
        ty.as_divergent().is_some_and(|input| {
            matches!(input.origin, DivergentOrigin::Return(..))
                && !input.same_marker(owner)
                && input.is_return_estimate()
                && !input.without_issuance().preserves_empty()
                && !(whole
                    && input
                        .flags()
                        .contains(DivergentFlags::DEPENDENT | DivergentFlags::PROJECTION))
                && input.flags().intersects(
                    DivergentFlags::DEPENDENT
                        | DivergentFlags::COMPLEMENT
                        | DivergentFlags::EXPLICIT_BOUND,
                )
        })
    };

    if let Type::Union(union) = result {
        let members = union.elements(db);
        if result.only_return_estimates(db) && members.iter().copied().any(computed_input) {
            // A = F(B) | C can still learn a supplied alternative from C.
            return Some(UnionType::from_elements_cycle_recovery(
                db,
                &env,
                members
                    .iter()
                    .map(|&ty| if computed_input(ty) { reference } else { ty }),
            ));
        }
        // Keep the independently supplied gradual information.
        if members
            .iter()
            .any(|ty| ty.is_dynamic() && !ty.is_divergent())
            && members.iter().any(Type::is_divergent)
        {
            result = UnionType::from_elements_cycle_recovery(
                db,
                &env,
                members.iter().copied().filter(|ty| !ty.is_divergent()),
            );
        }
    }

    if let Type::Divergent(marker) = result {
        if marker.flags().contains(DivergentFlags::PROJECTION)
            && (!marker.flags().intersects(
                DivergentFlags::DEPENDENT | DivergentFlags::COMPLEMENT | DivergentFlags::ISSUED,
            ) || matches!(marker.origin, DivergentOrigin::Recursive(..)))
            && !marker.same_marker(owner)
        {
            // Reentry into the enclosing query supplied no new estimate.
            return Some(previous);
        }

        if marker.flags().contains(DivergentFlags::RECOVERED) {
            return Some(result);
        }
        if computed_input(result) {
            let mut name = owner;
            name.attributes_mut().insert(DivergentFlags::ISSUED);
            return Some(Type::Divergent(name));
        }
        if marker.same_marker(owner)
            && let Some(input) = marker.neutral_input()
        {
            return Some(input);
        }
        // An explicit Top or Bottom also specifies how to interpret a gradual
        // estimate. Keep its origin so a subsequent revision can replace it.
        if marker.same_marker(owner)
            && !marker.flags().contains(DivergentFlags::DEPENDENT)
            && marker.flags().contains(DivergentFlags::EXPLICIT_BOUND)
            && let Some(kind) = marker.materialization_kind()
        {
            return Some(Type::Divergent(
                marker.recovered_return().materialized(kind),
            ));
        }
        let residual = !result.is_provisional_bottom()
            && matches!(marker.origin, DivergentOrigin::Recursive(id, _) if !cycle.head_ids().any(|head| head == id));
        if marker.same_marker(owner)
            && marker.flags().contains(DivergentFlags::EMPTY_SOURCE)
            && marker.preserves_empty()
        {
            return Some(result);
        }
        if marker.same_marker(owner) || residual {
            return Some(Type::Dynamic(DynamicType::UndeterminedReturn(
                marker.recovered_return(),
            )));
        }
    }

    Some(result)
}

/// In `R = R | T`, `T` can supply the result. Preserve distinct pending inputs until
/// there is evidence from them.
fn without_self_references<'db>(
    db: &'db dyn Db,
    env: &ProgramEnvironment<'db>,
    current: Type<'db>,
    owner: DivergentType<'db>,
) -> Type<'db> {
    let Type::Union(union) = current else {
        return current;
    };

    let members = union.elements(db);
    let pending = current.only_return_estimates(db);
    let mine = |ty: Type<'db>| {
        ty.return_reference().is_some_and(|marker| {
            marker.same_marker(owner) && (!pending || marker.preserves_empty())
        })
    };
    if !members.iter().copied().any(mine) {
        return current;
    }

    let mut others = members.iter().copied().filter(|ty| !mine(*ty)).peekable();
    if others.peek().is_none() {
        return Type::Divergent(owner);
    }

    UnionType::from_elements_cycle_recovery(db, env, others)
}

/// These operands were supplied by the program. In particular, a `Never` here
/// carries information that a union builder's neutral element does not.
impl<'db> UnionType<'db> {
    pub(in crate::types) fn from_annotation_pair(
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        left: Type<'db>,
        right: Type<'db>,
    ) -> Type<'db> {
        // An alias can forward a pending reference with a requested bound.
        // Inspect it before simplifying the union so the bound can't absorb
        // an independently supplied alternative.
        let mut left = left.expose_return_reference(db, env);
        let mut right = right.expose_return_reference(db, env);
        if right.only_return_estimates(db)
            && matches!(left, Type::TypeAlias(a) if !a.is_recursive(db))
            && left.resolve_type_alias(db) == Type::Never
        {
            left = Type::Never;
        }
        if left.only_return_estimates(db)
            && matches!(right, Type::TypeAlias(a) if !a.is_recursive(db))
            && right.resolve_type_alias(db) == Type::Never
        {
            right = Type::Never;
        }
        if left.only_return_estimates(db) && right.only_return_estimates(db) {
            // A union of comparison bounds has no supplied alternative. Even
            // opposite bounds of one signature may refer to different results.
            return Self::from_elements_cycle_recovery(db, env, [left, right]);
        }
        // One side must enclose a return input and the other a written Never.
        // Check both shapes before searching either. The search visits tuple
        // elements and specialization arguments, but doesn't unfold aliases.
        let can_supply_constructor = |ty| match ty {
            Type::NominalInstance(instance) => instance.is_definition_generic(db),
            Type::TypeAlias(alias) => alias.specialization(db).is_some(),
            Type::Union(_) => true,
            _ => false,
        };
        if left != right
            && can_supply_constructor(left)
            && can_supply_constructor(right)
            && let Some(seeded) = Self::supplied_constructor(db, env, left, right)
                .or_else(|| Self::supplied_constructor(db, env, right, left))
        {
            return seeded;
        }
        if left != Type::Never && right != Type::Never {
            if let Some(v) = left
                .with_prefix(db, env, right)
                .or_else(|| right.with_prefix(db, env, left))
            {
                return v;
            }
        }
        let union = Self::from_two_elements_leave_aliases(db, env, left, right);
        for (estimate, supplied) in [(left, right), (right, left)] {
            // A decision can already carry an independently supplied
            // alternative. Adding an empty alternative to that result
            // preserves the original decision, including its dependency.
            if supplied == Type::Never
                && let Type::Divergent(marker) = estimate
                && let DivergentOrigin::Choice(choice, _, true) = marker.origin
                && choice.independent(db) != Type::Never
            {
                return estimate;
            }
            if matches!(estimate, Type::Dynamic(DynamicType::UndeterminedReturn(_)))
                && matches!(
                    supplied,
                    Type::Dynamic(DynamicType::Unknown | DynamicType::Any)
                )
            {
                return supplied;
            }
            let recovered_bound = supplied
                .as_divergent()
                .is_some_and(|d| d.flags().contains(DivergentFlags::RECOVERED));
            if estimate.only_return_estimates(db)
                && !supplied.only_return_estimates(db)
                && (!supplied.is_divergent() || recovered_bound)
            {
                // A computation can still consume this union before it
                // reaches a positive return position. In particular, the
                // complement of a partial union depends on all its inputs.
                if supplied != Type::Never
                    && !recovered_bound
                    && !supplied.is_dynamic()
                    && !supplied.contains_return_input(db, env)
                    && !any_over_type_including_alias_arguments(db, env, estimate, |t| {
                        t.as_divergent()
                            .is_some_and(|m| m.flags().contains(DivergentFlags::EXPLICIT_BOUND))
                    })
                {
                    return Self::from_elements_cycle_recovery(db, env, [left, right]);
                }
                // A field left by shortening a constructor can also be read
                // outside of the cycle. A computed reference only identifies
                // an input to an operation. Record the alternative, so the
                // owner can decide whether it supplies an answer.
                if supplied.is_never() {
                    return match estimate {
                        Type::Union(u) => Self::from_elements_cycle_recovery(
                            db,
                            env,
                            u.elements(db).iter().copied().map(with_never_alternative),
                        ),
                        _ => with_never_alternative(estimate),
                    };
                }
                return supplied;
            }

            // Bounds in a partial constructor can make it look redundant.
            // Keep the copy so its fields can receive the later input.
            if union == supplied
                && estimate != supplied
                && ReturnFields::is_data(estimate)
                && ReturnFields::is_data(supplied)
                && estimate.contains_return_input(db, env)
            {
                return Self::from_elements_cycle_recovery(db, env, [left, right]);
            }
            // Flattening an earlier union can simplify its structured
            // alternatives again, even when adding an independent type.
            if let Type::Union(input) = estimate
                && estimate != union
                && input.elements(db).iter().any(|&term| {
                    ReturnFields::is_data(term)
                        && term != union
                        && !union
                            .as_union()
                            .is_some_and(|u| u.contains_member(db, term))
                        && term.contains_return_input(db, env)
                })
                && !supplied.contains_return_input(db, env)
            {
                return Self::from_elements_cycle_recovery(db, env, [left, right]);
            }

            if supplied == Type::Never || (recovered_bound && supplied.is_never()) {
                if let Type::Union(alternatives) = estimate
                    && alternatives
                        .elements(db)
                        .iter()
                        .all(|ty| ty.return_reference().is_some())
                {
                    return Self::from_elements_cycle_recovery(
                        db,
                        env,
                        alternatives
                            .elements(db)
                            .iter()
                            .copied()
                            .map(with_never_alternative),
                    );
                }
                if estimate.return_reference().is_some() {
                    return with_never_alternative(estimate);
                }
            }
        }
        if left != right
            && left.is_divergent()
            && right.is_divergent()
            && left.return_reference().is_some()
            && right.return_reference().is_some()
        {
            return Self::from_elements_cycle_recovery(db, env, [left, right]);
        }
        union
    }

    /// In `list[R] | list[Never]`, simplifying either way by the
    /// comparison bound of R loses information. If replacing positive
    /// inputs by Never reconstructs the supplied arm, mark the inputs
    /// with that alternative. Keep both constructors during inference.
    /// Look through union grouping and transparent aliases before comparing.
    fn supplied_constructor(
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        estimate: Type<'db>,
        other: Type<'db>,
    ) -> Option<Type<'db>> {
        if !estimate.contains_return_input(db, env)
            || !any_over_type_including_alias_arguments(db, env, other, |ty| ty == Type::Never)
        {
            return None;
        }
        let exposed = estimate.expose_return_aliases(db, env);
        let inputs = match &exposed {
            Type::Union(u) => u.elements(db),
            ty => std::slice::from_ref(ty),
        };
        let supplied = other.expose_return_aliases(db, env);
        let mut revised = None;
        for (i, &input) in inputs.iter().enumerate() {
            if !matches!(input, Type::NominalInstance(_)) {
                continue;
            }
            let images = RefCell::new(FxHashMap::default());
            let computed = any_over_type_including_alias_arguments(db, env, input, |ty| {
                if ty.is_forwardable_return()
                    || ty.as_union().is_some_and(|u| {
                        u.elements(db)
                            .iter()
                            .copied()
                            .all(Type::is_forwardable_return)
                    })
                {
                    images.borrow_mut().insert(ty, Type::Never);
                    false
                } else {
                    ty.return_reference().is_some() || ty.is_divergent()
                }
            });
            if computed || images.borrow().is_empty() {
                continue;
            }
            let known = input.apply_type_mapping(
                db,
                env,
                &TypeMapping::SubstituteStored(&images),
                TypeContext::default(),
            );
            if known != input
                && (known == supplied
                    || supplied
                        .as_union()
                        .is_some_and(|u| u.contains_member(db, known)))
            {
                // The structural substitution memoizes compound types too.
                // Start the second mapping with only the explicit inputs.
                images.borrow_mut().retain(|&key, value| {
                    if !key.is_forwardable_return() {
                        return false;
                    }
                    *value = with_never_alternative(key);
                    true
                });
                let pending = input.apply_type_mapping(
                    db,
                    env,
                    &TypeMapping::SubstituteStored(&images),
                    TypeContext::default(),
                );
                revised.get_or_insert_with(|| inputs.to_vec())[i] = pending;
            }
        }
        revised.map(|members| {
            Self::from_elements_cycle_recovery(db, env, members.into_iter().chain([supplied]))
        })
    }

    pub(in crate::types) fn from_annotation_elements(
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        elements: impl Iterator<Item = Type<'db>>,
    ) -> Type<'db> {
        let elements: smallvec::SmallVec<[_; 4]> = elements.collect();
        if elements.iter().any(|&element| {
            any_over_type_including_alias_arguments(db, env, element, |ty| {
                ty.is_return_estimate() || ty.return_reference().is_some()
            })
        }) {
            elements
                .into_iter()
                .reduce(|left, right| Self::from_annotation_pair(db, env, left, right))
                .unwrap_or(Type::Never)
        } else {
            Self::from_elements_leave_aliases(db, env, elements)
        }
    }
}

/// An unrelated gradual type unioned with Never must remain gradual. It is
/// only the originating declaration that can identify recursive feedback.
fn with_never_alternative(ty: Type<'_>) -> Type<'_> {
    if let Type::Dynamic(DynamicType::UndeterminedReturn(mut marker)) = ty {
        if marker.flags().contains(DivergentFlags::DEPENDENT) {
            return ty;
        }
        marker
            .attributes_mut()
            .insert(DivergentFlags::NEVER_ALTERNATIVE);
        Type::Dynamic(DynamicType::UndeterminedReturn(marker))
    } else if let Type::Divergent(mut marker) = ty
        && marker.is_return_estimate()
    {
        marker
            .attributes_mut()
            .insert(DivergentFlags::NEVER_ALTERNATIVE);
        Type::Divergent(marker)
    } else {
        ty
    }
}

impl<'db> Type<'db> {
    /// Look through a specialized alias only if it can hide a reference to a return.
    pub(in crate::types) fn expose_return_reference(
        self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
    ) -> Self {
        if matches!(self, Self::TypeAlias(a) if a.specialization(db).is_some())
            && any_over_type_including_alias_arguments(db, env, self, |inner| {
                inner.is_return_estimate() || inner.return_reference().is_some()
            })
        {
            let exposed = self.expose_return_aliases(db, env);
            // A constructed value still needs its original specialization
            // so that a later revision can recognize a repeated argument.
            if !exposed.only_return_estimates(db) && exposed.return_reference().is_none() {
                return self;
            }
            exposed
        } else {
            self
        }
    }

    /// Once a union is a complete return or a stored type argument its
    /// supplied alternatives can seed the cycle. Do this here because a
    /// computation on the union (such as negation) can still depend on
    /// the provisional operands.
    fn supplied_alternatives(self, db: &'db dyn Db, env: &ProgramEnvironment<'db>) -> Self {
        let Type::Union(union) = self else {
            return self;
        };
        let members = union.elements(db);
        if !members.iter().any(|ty| ty.is_return_estimate())
            || !members.iter().any(|ty| !ty.is_divergent())
        {
            return self;
        }
        UnionType::from_elements_cycle_recovery(
            db,
            env,
            members.iter().copied().filter(|t| !t.is_return_estimate()),
        )
    }

    /// Specialization freshens a method's binders when the supplied
    /// argument already contains that method. Shortening the argument can
    /// then remove the only reason for freshening it. Reuse the previous
    /// term if a one-to-one renaming of stored binders reconstructs it
    /// exactly. Do not merge distinct occurrences of the same variable.
    fn same_stored_signature(
        self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        earlier: Self,
    ) -> bool {
        let key = |var: crate::types::BoundTypeVarInstance<'db>| {
            (
                var.typevar(db),
                var.binding_context(db),
                var.paramspec_attr(db),
            )
        };
        let binders = |ty: Self| {
            let found = RefCell::new(FxIndexMap::default());
            any_over_type_including_alias_arguments(db, env, ty, |t| {
                let signatures = match t {
                    Type::FunctionLiteral(f) => f.updated_signature(db),
                    Type::Callable(c) => Some(c.signatures(db)),
                    _ => None,
                };
                if let Some(signatures) = signatures {
                    for s in &signatures.overloads {
                        if let Some(context) = s.generic_context {
                            for var in context.variables(db) {
                                found
                                    .borrow_mut()
                                    .entry(key(var))
                                    .and_modify(|v| {
                                        if *v != Some(var) {
                                            *v = None;
                                        }
                                    })
                                    .or_insert(Some(var));
                            }
                        }
                    }
                }
                false
            });
            found.into_inner()
        };
        let before = binders(earlier);
        if before.is_empty() {
            return false;
        }
        let mut images = FxHashMap::default();
        let mut targets = FxHashSet::default();
        for (key, new) in binders(self) {
            if let Some(new) = new
                && let Some(&Some(old)) = before.get(&key)
                && old != new
            {
                images.insert(Type::TypeVar(new), Type::TypeVar(old));
                if !targets.insert(old.identity(db)) {
                    return false;
                }
            }
        }
        if images.is_empty()
            || any_over_type_including_alias_arguments(db, env, self, |ty| {
                ty.as_typevar()
                    .is_some_and(|var| targets.contains(&var.identity(db)))
            })
        {
            return false;
        }
        let images = RefCell::new(images);
        self.apply_type_mapping(
            db,
            env,
            &TypeMapping::SubstituteStored(&images),
            TypeContext::default(),
        ) == earlier
    }

    /// Promotion in a mutable collection can replace a function literal
    /// with its callable signature. Match that stored form as a whole,
    /// without inferring an original or a lazy signature.
    fn with_stored_callables(self, db: &'db dyn Db, env: &ProgramEnvironment<'db>) -> Option<Self> {
        let images = RefCell::new(FxHashMap::default());
        any_over_type_including_alias_arguments(db, env, self, |t| {
            if let Type::FunctionLiteral(f) = t
                && let Some(signature) = f.updated_signature(db)
            {
                let callable = CallableType::new(db, signature.clone(), f.callable_type_kind(db));
                images.borrow_mut().insert(t, Type::Callable(callable));
            }
            false
        });
        if images.borrow().is_empty() {
            return None;
        }
        let image = self.apply_type_mapping(
            db,
            env,
            &TypeMapping::SubstituteStored(&images),
            TypeContext::default(),
        );
        (image != self).then_some(image)
    }

    /// A bound can be applied to the complete previous expansion of an
    /// alias. Shorten the stored copy before that argument is distributed
    /// across the elements of the new expansion.
    fn expose_previous_return(
        self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        previous: Option<Self>,
        definition: Definition<'db>,
    ) -> Self {
        let expanded = self.expose_return_aliases(db, env);
        if let Some(old) = previous
            && expanded != self
            && expanded != old
            && ReturnFields::is_compound(db, old)
            && self.contains_bound(db, env)
        {
            let check = ReturnFields {
                enclosing: vec![old],
                recovery: Some(Self::recursive_argument(db, definition)),
                ..ReturnFields::default()
            };
            let shorten = |t: Self| {
                if matches!(t, Self::TypeAlias(a) if a.specialization(db).is_some())
                    && (t.contains_bound(db, env) || t.contains_return_input(db, env))
                {
                    check.nested(db, env, t)
                } else {
                    None
                }
            };
            if let Type::Union(u) = self {
                let mut members = None;
                for (i, &t) in u.elements(db).iter().enumerate() {
                    if let Some(ty) = shorten(t)
                        && t != ty
                    {
                        members.get_or_insert_with(|| u.elements(db).to_vec())[i] = ty;
                    }
                }
                if let Some(members) = members {
                    return UnionType::from_elements_cycle_recovery(db, env, members)
                        .expose_return_aliases(db, env);
                }
            } else if let Some(shortened) = shorten(self) {
                return shortened.expose_return_aliases(db, env);
            }
        }
        expanded
    }

    // Expose feedback through an alias before revising an estimate. Otherwise
    // Alias[R] can copy the previous union into a new argument on every pass.
    // Aliases inside constructors remain subject to structural normalization.
    pub(super) fn expose_return_aliases(
        self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
    ) -> Self {
        let specialized =
            |ty: Self| matches!(ty, Type::TypeAlias(a) if a.specialization(db).is_some());
        if let Self::Union(union) = self
            && union.elements(db).iter().copied().any(specialized)
            && self.contains_return_input(db, env)
        {
            return UnionType::from_elements_cycle_recovery(
                db,
                env,
                union
                    .elements(db)
                    .iter()
                    .map(|ty| ty.expand_top_level_aliases(db, env)),
            );
        }
        if specialized(self)
            || self
                .as_union()
                .is_some_and(|u| u.elements(db).iter().copied().any(specialized))
        {
            self.expand_top_level_aliases(db, env)
        } else {
            self
        }
    }

    pub(in crate::types) fn contains_return_field(
        self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
    ) -> bool {
        any_over_type_including_alias_arguments(db, env, self, |ty| {
            ty.return_reference().is_some_and(|m| {
                m.flags().contains(DivergentFlags::FIELD)
                    || m.flags()
                        .contains(DivergentFlags::FROM_RETURN | DivergentFlags::RECOVERED)
            })
        })
    }

    fn contains_bound(self, db: &'db dyn Db, env: &ProgramEnvironment<'db>) -> bool {
        any_over_type_including_alias_arguments(db, env, self, |ty| {
            if let Some(marker) = ty.return_reference() {
                return marker.materialization_kind().is_some() && !marker.is_unbounded_input();
            }
            if let Type::NominalInstance(instance) = ty
                && !instance.is_exact_tuple()
                && let Some(alias) = instance.class(db, env).into_generic_alias()
            {
                return alias.specialization(db).materialization_kind(db).is_some();
            }
            false
        })
    }

    fn partial_bounds(
        self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
    ) -> impl Iterator<Item = Self> {
        [MaterializationKind::Top, MaterializationKind::Bottom]
            .into_iter()
            .filter_map(move |kind| {
                let bound = self.materialization(db, env, kind);
                (bound != self && bound.contains_return_input(db, env)).then_some(bound)
            })
    }

    fn contains_return_input(self, db: &'db dyn Db, env: &ProgramEnvironment<'db>) -> bool {
        any_over_type_including_alias_arguments(db, env, self, |ty| {
            ty.is_return_estimate() || ty.return_reference().is_some()
        })
    }

    /// `Id[T]` can repeatedly acquire another layer of `Id` while
    /// forwarding exactly the same supplied value. Stop copying the older
    /// specialization once the exposed values are identical.
    fn copies_return_alias(
        self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        old: Self,
    ) -> bool {
        let alias =
            |ty: Self| matches!(ty, Self::TypeAlias(alias) if alias.specialization(db).is_some());
        let copies = |ty: Self| {
            let Self::TypeAlias(t) = ty else {
                return false;
            };
            t.specialization(db).is_some_and(|s| {
                s.types(db).iter().any(|&arg| {
                    any_over_type_including_alias_arguments(db, env, arg, |inner| {
                        inner == old
                            || (alias(inner)
                                && old.as_union().is_some_and(|u| u.contains_member(db, inner)))
                    })
                })
            })
        };
        if self == old
            || !(copies(self)
                || self
                    .as_union()
                    .is_some_and(|u| u.elements(db).iter().copied().any(copies)))
        {
            return false;
        }
        let pending = |t| {
            any_over_type_including_alias_arguments(db, env, t, |m| {
                m.is_divergent() || m.return_reference().is_some()
            })
        };
        if pending(self) || pending(old) {
            return false;
        }
        let now = self.expose_return_aliases(db, env);
        let then = old.expose_return_aliases(db, env);
        !pending(now)
            && (now == then
                || matches!((now, then), (Type::Union(a), Type::Union(b))
                    if a.elements(db).len() == b.elements(db).len()
                        && a.elements(db).iter().all(|&m| b.contains_member(db, m))))
    }

    /// Forgetting an incidental recovery origin can reorder the operands
    /// of an intersection. A more restricted static result also still
    /// satisfies all the constraints in a previous upper bound.
    fn covers_constraints(self, db: &'db dyn Db, next: Self, covariant: bool) -> bool {
        let covers = |before: Self, now: Self| {
            if before == now {
                return true;
            }
            let (Self::Intersection(a), Self::Intersection(b)) = (before, now) else {
                return false;
            };
            let complete = |i: IntersectionType<'db>| {
                i.positive(db).iter().chain(i.negative(db)).all(|ty| {
                    ty.is_closed_return(db)
                        || *ty == Self::unknown()
                        || matches!(ty, Self::AlwaysTruthy | Self::AlwaysFalsy)
                })
            };
            a.positive(db).iter().all(|t| b.positive(db).contains(t))
                && a.negative(db).iter().all(|t| b.negative(db).contains(t))
                && ((a.positive(db).len() == b.positive(db).len()
                    && b.negative(db).iter().all(|t| a.negative(db).contains(t)))
                    || (covariant && complete(a) && complete(b)))
        };
        if let (Self::Union(a), Self::Union(b)) = (self, next) {
            let contains = |a: UnionType<'db>, b: UnionType<'db>| {
                b.elements(db).iter().all(|&v| {
                    a.contains_member(db, v)
                        || (matches!(v, Self::Intersection(_))
                            && a.elements(db).iter().any(|&u| covers(u, v)))
                })
            };
            a.elements(db).len() == b.elements(db).len()
                && contains(a, b)
                && (covariant || contains(b, a))
        } else {
            covers(self, next)
        }
    }

    /// A union of calculations on pending inputs has no independent
    /// alternative yet. In particular, a restriction on one of those inputs
    /// can be narrower than the answer obtained by observing the union as
    /// Unknown. Use gradual recovery for feedback to the *input* and let
    /// normal inference evaluate each restriction and condition on it.
    fn pending_computation(
        self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        owner: impl FnOnce() -> Option<DivergentType<'db>>,
    ) -> Option<Self> {
        let terms = self.as_union()?.elements(db);
        let mut calculated = false;
        let mut strict = true;
        let mut mixed = false;
        let mut feedback = false;
        let first = terms.first()?.as_divergent()?.source(db);
        let owner = owner()?;
        for &term in terms {
            let m = term.as_divergent()?;
            if m.has_other_inputs(db) {
                return Some(self);
            }
            let m = m.source(db);
            if !m.is_return_estimate()
                || term.is_forwardable_return()
                || !matches!(
                    m.origin,
                    DivergentOrigin::Field(..) | DivergentOrigin::Return(..)
                )
            {
                return None;
            }
            calculated |= m.flags().contains(DivergentFlags::DEPENDENT);
            feedback |= m.same_marker(owner);
            mixed |= !m.same_marker(first);
            strict &= m.is_required_input() || m.preserves_empty();
        }
        if !calculated {
            return None;
        }
        if mixed {
            if !terms.iter().any(|t| {
                t.as_divergent()
                    .unwrap()
                    .flags()
                    .contains(DivergentFlags::PROJECTION | DivergentFlags::DEPENDENT)
            }) {
                return None;
            }
            if !feedback {
                return Some(self);
            }
            // The other dependencies can still supply an answer.
            // A disjunction need not use each of them. Wait without
            // asserting that any one of them determines this result.
            let inputs = terms.iter().filter_map(|t| {
                let m = t.as_divergent()?.source(db);
                (!m.same_marker(owner)).then(|| Type::Divergent(m.waiting_for_return()))
            });
            return Some(UnionType::from_elements_cycle_recovery(db, env, inputs));
        }
        if feedback {
            return Some(Self::Dynamic(DynamicType::UndeterminedReturn(
                owner.recovered_return(),
            )));
        }
        // A single dependency suffices when all computations read the
        // same position. None of them may bypass it to inherit strictness.
        let mut input = first.waiting_for_return();
        if strict {
            input.attributes_mut().insert(DivergentFlags::STRICT);
        }
        Some(Self::Divergent(input))
    }

    fn has_pending_projection(self, db: &'db dyn Db) -> bool {
        self.as_union().is_some_and(|u| {
            u.elements(db).iter().any(|member| {
                member.as_divergent().is_some_and(|m| {
                    m.flags().contains(DivergentFlags::PROJECTION)
                        && matches!(m.origin, DivergentOrigin::Recursive(..))
                })
            })
        })
    }

    /// Every alternative has a static constraint. The only gradual
    /// inputs allowed are operands of these intersections.
    pub(in crate::types) fn is_constrained_scalar(self, db: &'db dyn Db) -> bool {
        let constrained = |ty: Self| {
            if let Self::Intersection(i) = ty {
                i.positive(db).iter().any(|t| t.is_closed_return(db))
                    && i.positive(db)
                        .iter()
                        .chain(i.negative(db))
                        .all(|t| *t == Self::unknown() || t.is_closed_return(db))
            } else {
                ty.is_closed_return(db)
            }
        };
        match self {
            Self::Union(u) => u.elements(db).iter().copied().all(constrained),
            _ => constrained(self),
        }
    }

    pub(in crate::types) fn same_alternatives(self, db: &'db dyn Db, old: Self) -> bool {
        matches!((self, old), (Type::Union(a), Type::Union(b)) if a != b
            && a.elements(db).len() == b.elements(db).len()
            && a.elements(db).iter().all(|&m| !is_placeholder(m) && b.contains_member(db, m)))
    }

    pub(in crate::types) fn is_return_estimate(self) -> bool {
        self.as_divergent()
            .is_some_and(DivergentType::is_return_estimate)
    }

    pub(in crate::types) fn only_return_estimates(self, db: &'db dyn Db) -> bool {
        self.is_return_estimate()
            || self
                .as_union()
                .is_some_and(|u| u.elements(db).iter().copied().all(Self::is_return_estimate))
    }

    /// A nested cycle can see a provisional copy again after a scalar
    /// answer arrived. Replacing that answer with the reference again
    /// can alternate forever between two heads. Wait for actual input
    /// at this position. A different answer will still replace it.
    pub(in crate::types) fn delays_answer(self, db: &'db dyn Db, old: Self) -> bool {
        // This alternative is supplied even if the condition selects
        // the recursive term. An empty alternative supplies no values.
        if let Self::Divergent(m) = self
            && let DivergentOrigin::Choice(c, _, true) = m.origin
            && old != Self::Never
            && (c.independent(db) == old || c.independent(db).same_alternatives(db, old))
        {
            return true;
        }
        // An empty type must be justified by the current inputs. In
        // particular, a negative input can introduce new values.
        if old.is_never()
            || !self.only_return_estimates(db)
            || old.is_return_estimate()
            || old == Self::unknown()
        {
            return false;
        }
        let positive = |t: Self| {
            t.is_forwardable_return()
                || t.as_divergent().is_some_and(DivergentType::preserves_empty)
        };
        let supplied =
            |t: Self| is_resolved_scalar(db, t) || matches!(t, Self::Dynamic(DynamicType::Any));
        let all = |t: Self, test: &dyn Fn(Self) -> bool| match t {
            Self::Union(u) => u.elements(db).iter().copied().all(test),
            t => test(t),
        };
        if old.recovered_bound() == Some(Self::object()) {
            // Re-reading the unresolved inputs of a materialization cannot
            // improve its gradual upper bound. Keep its origin while
            // waiting for a supplied value or an offer to prove emptiness.
            return all(self, &|t| {
                t.as_divergent().is_some_and(|m| {
                    m.preserves_empty()
                        && !m.flags().intersects(
                            DivergentFlags::EMPTY_SOURCE | DivergentFlags::NEVER_ALTERNATIVE,
                        )
                        && (m.neutral_input().is_some()
                            || m.flags().contains(DivergentFlags::EXPLICIT_BOUND)
                                && m.materialization_kind() == Some(MaterializationKind::Top))
                })
            });
        }
        all(self, &positive) && all(old, &supplied)
    }

    /// Never disappears when a union is built. Keep its source provisional
    /// until the annotation itself supplies an answer or all of its open
    /// inputs refer positively back to this position.
    fn empty_estimate(
        self,
        db: &'db dyn Db,
        owner: impl FnOnce() -> Option<DivergentType<'db>>,
    ) -> Option<Self> {
        let inputs = match &self {
            Self::Union(u) => u.elements(db),
            ty => std::slice::from_ref(ty),
        };
        let supplied = inputs.iter().any(|input| {
            input
                .as_divergent()
                .is_some_and(|m| m.flags().contains(DivergentFlags::NEVER_ALTERNATIVE))
        });
        if !supplied {
            return None;
        }
        let mut producer = owner()?;
        let mut closed = true;
        for &term in inputs {
            let m = term.as_divergent()?;
            if !m.without_issuance().preserves_empty() {
                return None;
            }
            // The producer can hide an operation on an input. Even when
            // this is a self-reference, require verification before closing.
            if m.flags().contains(DivergentFlags::ISSUED) {
                producer.attributes_mut().insert(DivergentFlags::ISSUED);
                closed = false;
            }
            closed &= m.same_marker(producer);
        }
        if closed {
            return Some(Type::Never);
        }
        producer
            .attributes_mut()
            .insert(DivergentFlags::EMPTY_SOURCE);
        Some(Self::Divergent(producer))
    }

    fn clear_empty_sources(
        self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        flags: DivergentFlags,
    ) -> Self {
        let tagged = |t: Self| {
            t.as_divergent()
                .is_some_and(|m| m.flags().intersects(flags))
        };
        let remove = |t: Self| match t {
            Type::Divergent(mut m) => {
                m.attributes_mut().remove(flags);
                Self::Divergent(m)
            }
            t => t,
        };
        if let Type::Union(u) = self
            && u.elements(db).iter().copied().any(tagged)
        {
            UnionType::from_elements_cycle_recovery(
                db,
                env,
                u.elements(db).iter().copied().map(remove),
            )
        } else if tagged(self) {
            remove(self)
        } else {
            self
        }
    }

    /// Distinguish a bound written in an annotation from the initial bound
    /// used to compare partial signatures.
    pub(in crate::types) fn requested_materialization(
        self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        kind: MaterializationKind,
    ) -> Self {
        let materialize = |ty: Self| ty.materialization(db, env, kind).explicit_bound();
        if let Self::Union(union) = self
            && union.elements(db).iter().any(|ty| ty.is_return_estimate())
        {
            // Record the requested bound before any simplification of the union.
            return UnionType::from_elements_cycle_recovery(
                db,
                env,
                union.elements(db).iter().copied().map(materialize),
            );
        }
        let value = materialize(self);
        if let Self::Divergent(before) = self
            && let DivergentOrigin::Choice(_, _, true) = before.origin
            && let Self::Divergent(mut after) = value
            && let DivergentOrigin::Choice(_, _, precise) = &mut after.origin
        {
            *precise = true;
            return Self::Divergent(after);
        }
        value
    }

    pub(in crate::types) fn is_return_trial(self) -> bool {
        matches!(self, Self::Dynamic(DynamicType::UndeterminedReturn(_)))
            || self.recovered_bound().is_some()
    }

    fn explicit_bound(self) -> Self {
        // A materialized trial still depends on its source. Keep that
        // identity when the materialization is itself returned.
        if self.recovered_bound().is_some() {
            return self;
        }
        if let Self::Divergent(mut marker) = self
            && marker.flags().intersects(
                DivergentFlags::FROM_RETURN | DivergentFlags::PROJECTION | DivergentFlags::FIELD,
            )
        {
            marker
                .attributes_mut()
                .insert(DivergentFlags::EXPLICIT_BOUND);
            Self::Divergent(marker)
        } else {
            self
        }
    }
}

/// Two unresolved elements of the same return are distinct inputs. A reference
/// to another element is not evidence of feedback to this one.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash, get_size2::GetSize, salsa::SalsaValue)]
pub(in crate::types) enum Constructor<'db> {
    ClassObject,
    Tuple(usize),
    VariableTuple(usize, usize),
    Callable(CallableType<'db>),
    Class(crate::types::StaticClassLiteral<'db>),
    Alias(Definition<'db>),
}

#[salsa::interned(debug, heap_size=ruff_memory_usage::heap_size)]
pub(in crate::types) struct ReturnPosition<'db> {
    #[returns(copy)]
    definition: Definition<'db>,
    path: Box<[(Constructor<'db>, usize)]>,
}

/// A changing estimate can contain the entire chain of return references.
/// Propagate a supplied answer along exact copies. A restriction on the
/// answer preserves emptiness. Other uses need another pass when the input
/// changes. Keep their consumers pending without guessing the result.
fn forward_returns<'db>(
    db: &'db dyn Db,
    env: &ProgramEnvironment<'db>,
    values: &mut [Type<'db>],
    previous: Option<&[Type<'db>]>,
    keys: impl Iterator<Item = Option<Type<'db>>>,
) {
    #[derive(Clone, Copy)]
    enum Answer<'db> {
        Pending,
        Supplied(Type<'db>),
        Trial(Type<'db>),
        Reevaluate,
    }
    #[derive(Clone, Copy)]
    enum Edge {
        Copy,
        Materialization,
        Restriction,
        Choice,
        Dependency,
    }
    // A position can already hold a reference to a different position.
    // Its own address is still valid when the answer arrives.
    let participant = previous.is_none();
    let previous = previous.unwrap_or_default();
    let mut positions = FxHashMap::default();
    let keys: Vec<_> = keys.collect();
    for (i, key) in keys.iter().enumerate() {
        if let Some(Type::Divergent(marker)) = key {
            positions
                .entry(marker.origin.id())
                .and_modify(|slot| *slot = None)
                .or_insert(Some(i));
        }
    }
    if positions.is_empty() {
        return;
    }
    // A participant runs in the tracked query body. A head is in cycle
    // recovery here and must not discover new dependencies.
    if participant {
        supplied_returns(db, env, values, |reference| {
            let m = reference.bare_return()?;
            let i = positions.get(&m.origin.id()).copied().flatten()?;
            (keys[i] == Some(reference)).then_some(i)
        });
    }
    let incomplete =
        |value| any_over_type_including_alias_arguments(db, env, value, is_placeholder);
    let supplied = |value: Type<'db>| {
        is_resolved_scalar(db, value)
            || value == Type::any()
            || ((matches!(value, Type::Union(_) | Type::Intersection(_))
                || ReturnFields::is_data(value))
                && !matches!(value, Type::Callable(c)
                    if c.signatures(db).is_cycle_initial()
                        || c.signatures(db).overloads.iter().any(|s| s.definition.is_some()))
                && !incomplete(value)
                && !incomplete(value.expose_return_aliases(db, env)))
    };
    let trial_value = |value: Type<'db>| {
        matches!(value, Type::Union(_) | Type::Intersection(_))
            && !any_over_type_including_alias_arguments(db, env, value, |t| match t {
                Type::Union(_) | Type::Intersection(_) => false,
                Type::Dynamic(DynamicType::UndeterminedReturn(m)) => {
                    m.materialization_kind().is_some()
                }
                Type::TypeVar(_) | Type::RecursiveVar(_) | Type::FunctionLiteral(_) => true,
                t => !is_resolved_scalar(db, t),
            })
    };
    // A concrete change can invalidate inputs that no longer have markers.
    // Leave newly identified backedges open for the revision it schedules.
    if previous
        .iter()
        .zip(values.iter())
        .any(|(&old, &new)| old != new && is_resolved_scalar(db, old) && supplied(new))
    {
        for (value, key) in values.iter_mut().zip(&keys) {
            if let Type::Dynamic(DynamicType::UndeterminedReturn(recovery)) = *value
                && let Some(Type::Divergent(identity)) = *key
                && recovery.same_marker(identity)
            {
                *value = Type::Divergent(identity);
            }
        }
    }
    // Equal inputs can come from different computations. Only schedule
    // reevaluation if the previous value identifies a unique position.
    // Count unchanged positions too.
    let mut changes = FxHashMap::default();
    for (i, (&old, &new)) in previous.iter().zip(values.iter()).enumerate() {
        if old.is_return_estimate() || (!old.is_divergent() && incomplete(old)) {
            changes
                .entry(old)
                .and_modify(|slot| *slot = None)
                .or_insert((old != new).then_some(i));
        }
    }
    let mut answers = vec![None; values.len()];
    let mut path: Vec<(usize, Edge)> = Vec::new();
    for i in 0..values.len() {
        let mut next = i;
        let mut answer = loop {
            if let Some(answer) = answers[next] {
                // In a head revision, a closed loop of exact copies has
                // just one gradual input. Separate recoveries would rotate
                // around the loop. A participant can only forward answers.
                if !participant
                    && matches!(answer, Answer::Pending)
                    && let Some(start) = path.iter().position(|&(index, _)| index == next)
                    && path.len() - start > 1
                {
                    let circuit = &path[start..];
                    // Partition equalities at uses that compute a new result.
                    // A directional bound participates in the circuit but
                    // supplies neither a trial input nor proof of emptiness.
                    let mut boundaries = Vec::new();
                    let shared = circuit.iter().enumerate().all(|(offset, &(index, edge))| {
                        let producer = circuit.get(offset + 1).map_or(next, |&(i, _)| i);
                        let (Type::Divergent(input), Some(Type::Divergent(key))) =
                            (values[index], keys[producer])
                        else {
                            return false;
                        };
                        if input.has_other_inputs(db) {
                            return false;
                        }
                        let input = input.source(db);
                        if matches!(edge, Edge::Copy) && input == key {
                            return true;
                        }
                        let mut restricted = key;
                        restricted.attributes_mut().insert(DivergentFlags::STRICT);
                        let dependency = key.waiting_for_return();
                        let mut required = dependency;
                        required.attributes_mut().insert(DivergentFlags::STRICT);
                        let ready = input == restricted || input == required || input == dependency;
                        let roles = input.flags().difference(
                            DivergentFlags::COMPLEMENT
                                | DivergentFlags::NEGATIVE
                                | DivergentFlags::EXPLICIT_BOUND
                                | DivergentFlags::MATERIALIZED_OPERAND,
                        );
                        if !input.same_marker(key)
                            || ![
                                key.flags(),
                                restricted.flags(),
                                required.flags(),
                                dependency.flags(),
                            ]
                            .contains(&roles)
                        {
                            return false;
                        }
                        boundaries.push((offset, ready, input.neutral_input().is_some()));
                        true
                    });
                    let seed = |mut m: DivergentType<'db>| {
                        if m.flags().contains(DivergentFlags::FIELD) {
                            m.attributes_mut().insert(DivergentFlags::RECOVERED);
                        } else {
                            m = m.recovered_return();
                        }
                        Type::Dynamic(DynamicType::UndeterminedReturn(m))
                    };
                    if shared && boundaries.is_empty() {
                        if let Some(Type::Divergent(origin)) = keys[next] {
                            for &(pos, _) in circuit {
                                values[pos] = seed(origin);
                            }
                        }
                    } else if shared
                        && boundaries.iter().any(|&(_, ready, _)| ready)
                        && let Some(&last) = boundaries.last()
                    {
                        let has_neutral = boundaries.iter().any(|&(_, _, neutral)| neutral);
                        let mut reader = last;
                        for &(end, ready, neutral) in &boundaries {
                            let Some(Type::Divergent(origin)) = keys[circuit[end].0] else {
                                break;
                            };
                            let from = (reader.0 + 1) % circuit.len();
                            let mut index = from;
                            loop {
                                let pos = circuit[index].0;
                                values[pos] = if index == from && reader.2 {
                                    Type::Divergent(
                                        origin
                                            .recovered_return()
                                            .materialized(MaterializationKind::Top),
                                    )
                                } else if index == from && reader.1 && !has_neutral {
                                    seed(origin)
                                } else {
                                    Type::Divergent(origin)
                                };
                                if index == end {
                                    break;
                                }
                                index = (index + 1) % circuit.len();
                            }
                            reader = (end, ready, neutral);
                        }
                    }
                }
                break answer;
            }
            // Back edges have no supplied answer.
            answers[next] = Some(Answer::Pending);
            let value = values[next];
            if participant && keys[next].is_none() {
                break Answer::Pending;
            }
            if let Type::Divergent(marker) = value
                && marker.is_return_estimate()
                && let Some(&Some(owner)) = positions.get(&marker.source(db).origin.id())
            {
                // Union with the empty type is an identity on a supplied type.
                let mut input = marker;
                input.attributes_mut().remove(
                    DivergentFlags::NEVER_ALTERNATIVE
                        | DivergentFlags::ISSUED
                        | DivergentFlags::EMPTY_SOURCE,
                );
                let bound = marker.is_materialized_input() && keys[owner].is_some();
                let required = marker.is_required_input();
                let choice = matches!(marker.origin, DivergentOrigin::Choice(_, _, true));
                if participant && keys[owner] != Some(value) && !bound && !required && !choice {
                    break Answer::Pending;
                }
                let edge = if choice {
                    Edge::Choice
                } else if bound {
                    Edge::Materialization
                } else if required {
                    Edge::Restriction
                } else if keys[owner] == Some(Type::Divergent(input)) {
                    Edge::Copy
                } else if marker.preserves_empty()
                    && marker.flags().contains(DivergentFlags::STRICT)
                {
                    Edge::Restriction
                } else {
                    Edge::Dependency
                };
                path.push((next, edge));
                next = owner;
                continue;
            }
            // A group of pending inputs has no single source. When any
            // input has an answer, schedule ordinary reevaluation. Even a
            // supplied Never cannot determine the result of the entire group.
            if !participant
                && let Some(terms) = value.as_union()
                && value.only_return_estimates(db)
                && let Some(owner) = terms.elements(db).iter().find_map(|term| {
                    let origin = term.as_divergent()?.source(db).origin.id();
                    let owner = positions.get(&origin).copied().flatten()?;
                    supplied(values[owner]).then_some(owner)
                })
            {
                path.push((next, Edge::Dependency));
                next = owner;
                continue;
            }
            // Equal wrappers can be the result of different computations
            // on an unresolved field. Only schedule reevaluation.
            if let Some(&Some(owner)) = changes.get(&value) {
                path.push((next, Edge::Dependency));
                next = owner;
                continue;
            }
            let answer = if supplied(value) {
                // A generic answer may need a substitution at the call site.
                if participant
                    && any_over_type_including_alias_arguments(db, env, value, |t| {
                        matches!(
                            t,
                            Type::TypeVar(_)
                                | Type::RecursiveVar(_)
                                | Type::Callable(_)
                                | Type::FunctionLiteral(_)
                        )
                    })
                {
                    break Answer::Pending;
                }
                Answer::Supplied(value)
            } else if !participant && trial_value(value) {
                Answer::Trial(value)
            } else if participant {
                Answer::Pending
            } else {
                // The missing input can be inside an established constructor.
                // A change there schedules another pass but proves no value.
                let dependency = std::cell::Cell::new(None);
                any_over_type_including_alias_arguments(db, env, value, |part| {
                    if let Type::Divergent(marker) = part
                        && marker.is_return_estimate()
                        && let Some(&Some(owner)) = positions.get(&marker.source(db).origin.id())
                    {
                        dependency.set(Some(owner));
                        true
                    } else {
                        false
                    }
                });
                if let Some(owner) = dependency.get() {
                    path.push((next, Edge::Dependency));
                    next = owner;
                    continue;
                }
                Answer::Pending
            };
            answers[next] = Some(answer);
            break answer;
        };
        while let Some((index, edge)) = path.pop() {
            match answer {
                Answer::Supplied(value) if matches!(edge, Edge::Copy) => values[index] = value,
                // Both materializations of a closed static value equal that value.
                Answer::Supplied(value)
                    if matches!(edge, Edge::Materialization) && value.is_closed_return(db) =>
                {
                    values[index] = value;
                }
                Answer::Supplied(Type::Never)
                    if matches!(edge, Edge::Restriction)
                        || matches!(edge, Edge::Choice)
                            && values[index]
                                .as_divergent()
                                .is_some_and(DivergentType::is_required_input) =>
                {
                    values[index] = Type::Never;
                }
                Answer::Supplied(_) | Answer::Reevaluate if participant => {
                    answer = Answer::Pending;
                }
                Answer::Supplied(_) | Answer::Reevaluate => {
                    if values[index].is_return_estimate()
                        && previous[index] != Type::Never
                        && previous[index].is_closed_return(db)
                    {
                        values[index] = previous[index];
                    } else if let Some(key) = keys[index] {
                        values[index] = key;
                    }
                    answer = Answer::Reevaluate;
                }
                Answer::Trial(value)
                    if matches!(edge, Edge::Copy)
                        && values[index].as_divergent().is_some_and(|d| {
                            let mut flags = d.flags();
                            flags.remove(DivergentFlags::EMPTY_SOURCE);
                            flags == DivergentFlags::FIELD || flags == DivergentFlags::FROM_RETURN
                        }) =>
                {
                    values[index] = value;
                }
                Answer::Trial(_) => answer = Answer::Pending,
                Answer::Pending => {}
            }
            answers[index] = Some(answer);
        }
    }
}

/// A signature can participate in a cycle without being its head. Forward
/// positive answers from its actual overloads as soon as they are available.
/// Only a head's revision has information about changing inputs.
pub(in crate::types) fn forward_overloads<'db>(
    db: &'db dyn Db,
    env: &ProgramEnvironment<'db>,
    previous: Option<&[super::Signature<'db>]>,
    current: &mut [super::Signature<'db>],
) {
    if current.len() < 2
        || !previous
            .unwrap_or_default()
            .iter()
            .chain(current.iter())
            .any(|s| s.return_ty.only_return_estimates(db))
    {
        return;
    }
    let mut returns: Vec<_> = current.iter().map(|s| s.return_ty).collect();
    let keys = current.iter().enumerate().map(|(i, new)| {
        match previous {
            Some(old) if old[i].definition != new.definition => return None,
            None if new.generic_context.is_some() => return None,
            _ => {}
        }
        let owner = ReturnAnnotation::new(db, new.definition?);
        Some(Type::Divergent(DivergentType::return_estimate(owner)))
    });
    let old: Option<Vec<_>> = previous.map(|s| s.iter().map(|s| s.return_ty).collect());
    forward_returns(db, env, &mut returns, old.as_deref(), keys);
    for (signature, ty) in current.iter_mut().zip(returns) {
        signature.return_ty = ty;
    }
}

/// Preserve established constructors. If a pending field starts to enclose
/// itself in a new constructor, shorten at that field alone.
#[derive(Default)]
struct ReturnFields<'db> {
    growing: Option<Box<FxIndexSet<DivergentType<'db>>>>,
    positions: FxHashSet<&'db [(Constructor<'db>, usize)]>,
    /// Record the inputs to the empty-type check, or apply its results at
    /// their original positions. Ignore ambiguous and repeated paths.
    checked_inputs: Option<Box<CheckedInputs<'db>>>,
    reference: Option<Type<'db>>,
    enclosing: Vec<Type<'db>>,
    recovery: Option<Type<'db>>,
    projection: Option<bool>,
    widening: bool,
    shortening: bool,
    definition: Option<Definition<'db>>,
    path: Vec<(Constructor<'db>, usize)>,
    normalized: FxHashMap<(Type<'db>, Option<Type<'db>>), Option<Type<'db>>>,
}

impl<'db> ReturnFields<'db> {
    /// Match alternatives by their outer constructor. Only a unique member
    /// can own positions under that constructor. Several new members may
    /// still enclose the same earlier partial value.
    fn alternatives(
        &mut self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        union: UnionType<'db>,
        previous: Option<Type<'db>>,
    ) -> Option<Type<'db>> {
        #[derive(PartialEq, Eq, Hash)]
        enum Shape<'db> {
            Instance(crate::types::ClassLiteral<'db>),
            Tuple,
            Callable,
            ClassObject,
            Alias(Definition<'db>),
            Other(std::mem::Discriminant<Type<'db>>),
        }
        let shape = |member: Type<'db>| match member {
            Type::NominalInstance(i) if i.is_exact_tuple() => Some(Shape::Tuple),
            Type::NominalInstance(i) => Some(Shape::Instance(i.class_literal(db, env))),
            Type::Callable(_) => Some(Shape::Callable),
            Type::ProtocolInstance(_) | Type::TypedDict(_) => member
                .class_specialization(db, env)
                .map(|(c, _)| Shape::Instance(c.into())),
            Type::GenericAlias(_) | Type::SubclassOf(_) => Some(Shape::ClassObject),
            Type::TypeAlias(a) => Some(Shape::Alias(a.definition(db))),
            ty if Self::is_compound(db, ty) => Some(Shape::Other(std::mem::discriminant(&ty))),
            _ => None,
        };
        // An unchanged supplied sibling needs no position and cannot
        // make the changing arm of its shape ambiguous.
        // A new nested group can still contain an enclosing value,
        // even if its members have no remaining references.
        let initial = self.enclosing.is_empty();
        let stable = |member: Type<'db>| {
            let shared = match previous {
                Some(Type::Union(before)) => {
                    before.contains_member(db, member) && union.contains_member(db, member)
                }
                Some(other) => other == member && union.contains_member(db, member),
                None => initial,
            };
            shared && !member.contains_return_input(db, env)
        };
        let unique = |members: &[Type<'db>]| {
            let mut by_shape = FxHashMap::default();
            for &member in members {
                if let Some(key) = shape(member)
                    && !stable(member)
                {
                    by_shape
                        .entry(key)
                        .and_modify(|value| *value = None)
                        .or_insert(Some(member));
                }
            }
            by_shape
        };
        let members = union.elements(db);
        let after = unique(members);
        if after.is_empty() {
            return None;
        }
        let before = match previous {
            Some(Type::Union(u)) => unique(u.elements(db)),
            Some(t) => unique(&[t]),
            None => FxHashMap::default(),
        };

        let mut shorten = ReturnFields {
            shortening: true,
            enclosing: self.enclosing.clone(),
            recovery: self.recovery,
            ..ReturnFields::default()
        };
        let mut revised = None;
        for (i, &member) in members.iter().enumerate() {
            let Some(key) = shape(member) else { continue };
            if stable(member) {
                continue;
            }
            let old = before.get(&key).copied().flatten().or_else(|| {
                // A reentrant read of a query initializer can introduce
                // another occurrence of the only previously supplied shape.
                // Line up those fields too so an initializer leaves the
                // earlier estimate alone until there is a new input.
                let old = previous?;
                if self.definition.is_some()
                    && !matches!(old, Type::Union(_))
                    && shape(old).as_ref() == Some(&key)
                    && after[&key].is_some()
                    && union.contains_member(db, old)
                    && any_over_type_including_alias_arguments(db, env, member, |t| {
                        t.as_divergent().is_some_and(|m| {
                            matches!(m.origin, DivergentOrigin::Recursive(..))
                                && m.flags().difference(DivergentFlags::NEVER_ALTERNATIVE)
                                    == DivergentFlags::PROJECTION
                        })
                    })
                {
                    Some(old)
                } else {
                    None
                }
            });
            if old == Some(member) {
                continue;
            }
            let replacement = if self.definition.is_some() && after[&key].is_some() {
                self.data(db, env, member, old)
            } else if self.checked_inputs.is_some() {
                // An ambiguous shape cannot identify a source. Leave the
                // member alone during both collection and rewriting.
                None
            } else if old.is_some()
                || !shorten.enclosing.is_empty()
                || member.contains_return_input(db, env)
            {
                shorten.data(db, env, member, old)
            } else {
                None
            };
            if let Some(ty) = replacement
                && ty != member
            {
                revised.get_or_insert_with(|| members.to_vec())[i] = ty;
            }
        }
        revised.map(|members| UnionType::from_elements_cycle_recovery(db, env, members))
    }

    /// With no prior shape, keep all data constructors in the first estimate.
    fn data(
        &mut self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        current: Type<'db>,
        previous: Option<Type<'db>>,
    ) -> Option<Type<'db>> {
        if let Some(old) = previous
            && (self.definition.is_some() || self.shortening)
            && Self::is_compound(db, old)
        {
            self.enclosing.push(old);
            let result = self.data_inner(db, env, current, previous);
            self.enclosing.pop();
            return result;
        }
        self.data_inner(db, env, current, previous)
    }

    fn is_compound(db: &'db dyn Db, ty: Type<'db>) -> bool {
        !matches!(ty, Type::RecursiveVar(_))
            && matches!(TypeKind::from(ty), TypeKind::NonAtomic(_))
            && !is_resolved_scalar(db, ty)
    }

    fn is_data(ty: Type<'db>) -> bool {
        matches!(
            ty,
            Type::NominalInstance(_)
                | Type::ProtocolInstance(_)
                | Type::TypedDict(_)
                | Type::SubclassOf(_)
                | Type::GenericAlias(_)
                | Type::Callable(_)
                | Type::TypeAlias(_)
        )
    }

    fn data_inner(
        &mut self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        current: Type<'db>,
        previous: Option<Type<'db>>,
    ) -> Option<Type<'db>> {
        if self.widening {
            // A first supplied scalar can arrive on the last pass. Widening
            // an estimate together with that answer can discard it entirely,
            // in particular when the answer is Never.
            let pending = previous.is_some_and(|ty| ty.only_return_estimates(db));
            if pending && is_resolved_scalar(db, current) && current.is_fully_static(db, env) {
                return Some(current);
            }
            // A restriction on a gradual input can arrive on alternate
            // revisions. At a covariant position keep the join of the
            // answers, as long as both have constraints on every member.
            if let Some(old) = previous
                && (matches!(current, Type::Union(_) | Type::Intersection(_))
                    || matches!(old, Type::Union(_) | Type::Intersection(_)))
                && self
                    .path
                    .iter()
                    .all(|(k, _)| matches!(k, Constructor::Tuple(_)))
            {
                let earlier = self.field(db, env, old, None);
                let now = self.field(db, env, current, None);
                if (!earlier.is_closed_return(db) || !now.is_closed_return(db))
                    && earlier.is_constrained_scalar(db)
                    && now.is_constrained_scalar(db)
                {
                    let bound = UnionType::from_elements_cycle_recovery(db, env, [earlier, now]);
                    if bound == earlier
                        || bound.same_alternatives(db, earlier)
                        || bound.is_equivalent_to(db, env, earlier)
                    {
                        return Some(old);
                    }
                    return Some(bound);
                }
            }
            // A written materialization still applies to the gradual
            // fallback for a pure unresolved input.
            if let Some(old) = previous
                && let Type::Divergent(marker) = current
                && marker.flags().contains(DivergentFlags::EXPLICIT_BOUND)
                && !marker.flags().intersects(
                    DivergentFlags::DEPENDENT
                        | DivergentFlags::NEGATIVE
                        | DivergentFlags::STRICT
                        | DivergentFlags::PROJECTION,
                )
                && let Some(kind) = marker.materialization_kind()
            {
                let fallback = Type::unknown().materialization(db, env, kind);
                if pending || old.recovered_bound().unwrap_or(old) == fallback {
                    return Some(fallback);
                }
            }
        }
        match current {
            Type::Union(union) if !self.widening && self.reference.is_none() => {
                self.alternatives(db, env, union, previous)
            }
            Type::NominalInstance(instance) if instance.is_exact_tuple() => {
                let tuple = current.exact_tuple_instance_spec(db)?;
                if let TupleSpec::Variable(var) = tuple.as_ref() {
                    let prefix = var.prefix_elements().len();
                    let suffix = var.suffix_elements().len();
                    let elems = |tuple: &TupleSpec<'db>| {
                        let TupleSpec::Variable(var) = tuple else {
                            return None;
                        };
                        if var.prefix_elements().len() != prefix
                            || var.suffix_elements().len() != suffix
                        {
                            return None;
                        }
                        let middle = var.variable().homogeneous_type()?;
                        let mut fields = Vec::with_capacity(prefix + suffix + 1);
                        fields.extend_from_slice(var.prefix_elements());
                        fields.push(middle);
                        fields.extend_from_slice(var.suffix_elements());
                        Some(fields)
                    };
                    let old = match previous {
                        Some(ty) => Some(elems(ty.exact_tuple_instance_spec(db)?.as_ref())?),
                        None => None,
                    };
                    let fields = self.fields(
                        db,
                        env,
                        Constructor::VariableTuple(prefix, suffix),
                        &elems(&tuple)?,
                        old.as_deref(),
                    );
                    let spec = VariableLengthTuple::mixed(
                        fields[..prefix].iter().copied(),
                        VariableSegment::Homogeneous(fields[prefix]),
                        fields[prefix + 1..].iter().copied(),
                    );
                    return Some(Type::tuple(TupleType::new(db, env, &spec)));
                }
                let fields = tuple.as_fixed_length()?.all_elements();
                let old = previous.and_then(|ty| ty.exact_tuple_instance_spec(db));
                let old = old.as_ref().and_then(|tuple| tuple.as_fixed_length());
                if previous.is_some()
                    && old.is_none_or(|old| old.all_elements().len() != fields.len())
                {
                    return None;
                }
                let fields = self.fields(
                    db,
                    env,
                    Constructor::Tuple(fields.len()),
                    fields,
                    old.map(crate::types::tuple::FixedLengthTuple::all_elements),
                );
                Some(Type::heterogeneous_tuple(db, env, fields))
            }
            Type::Callable(callable) => {
                // Neutralize just the stored types when comparing signature
                // shapes. In particular, parameter kinds and scopes must agree.
                let parts = |callable: CallableType<'db>| {
                    let signatures = callable.signatures(db);
                    let [sig] = signatures.overloads.as_slice() else {
                        return None;
                    };
                    if sig.definition.is_some() || signatures.is_cycle_initial() {
                        return None;
                    }
                    let mut shape = sig.clone();
                    let params = &mut std::sync::Arc::make_mut(&mut shape.parameters.data).value;
                    let mut fields = Vec::with_capacity(params.len() + 1);
                    fields.push(std::mem::replace(&mut shape.return_ty, Type::unknown()));
                    for param in params.iter_mut() {
                        fields.push(std::mem::replace(
                            &mut param.annotated_type,
                            Type::unknown(),
                        ));
                    }
                    Some((
                        callable.with_signatures(db, super::CallableSignature::single(shape)),
                        fields,
                    ))
                };
                let (shape, now) = parts(callable)?;
                let old = match previous {
                    Some(Type::Callable(previous)) => {
                        let (earlier, fields) = parts(previous)?;
                        if earlier != shape {
                            return None;
                        }
                        Some(fields)
                    }
                    Some(_) => return None,
                    None => None,
                };
                let fields =
                    self.fields(db, env, Constructor::Callable(shape), &now, old.as_deref());
                if fields.as_ref() == now.as_slice() {
                    return Some(current);
                }
                let mut result = shape.signatures(db).clone();
                let sig = &mut result.overloads[0];
                sig.return_ty = fields[0];
                let params = &mut std::sync::Arc::make_mut(&mut sig.parameters.data).value;
                for (param, &ty) in params.iter_mut().zip(&fields[1..]) {
                    param.annotated_type = ty;
                }
                Some(Type::Callable(callable.with_signatures(db, result)))
            }
            Type::Intersection(i) if self.widening => {
                // Two origins can rotate through a cycle carrying the same
                // restriction, e.g. Unknown & ~AlwaysTruthy. Compare the
                // structure on both sides without those origins. Keep every
                // constraint, including any estimates still awaiting proof.
                let normalize = |i: IntersectionType<'db>| {
                    let member = |&t: &Type<'db>| match t {
                        Type::Dynamic(DynamicType::UndeterminedReturn(m))
                            if m.materialization_kind().is_none() =>
                        {
                            Type::unknown()
                        }
                        t => t,
                    };
                    let positive = i.positive(db).iter().map(member).collect::<FxOrderSet<_>>();
                    let mut negative = NegativeIntersectionElements::default();
                    for ty in i.negative(db) {
                        negative.insert(member(ty));
                    }
                    Type::Intersection(IntersectionType::new(db, positive, negative))
                };
                let now = normalize(i);
                match previous {
                    None => Some(now),
                    Some(Type::Intersection(old))
                        if normalize(old).covers_constraints(
                            db,
                            now,
                            self.path
                                .iter()
                                .all(|(kind, _)| matches!(kind, Constructor::Tuple(_))),
                        ) =>
                    {
                        previous
                    }
                    _ => None,
                }
            }
            Type::Union(union) if self.widening => {
                if let Some(old) = previous {
                    // The order and origins of recovered gradual fields can
                    // change while every supplied union alternative stays the
                    // same. Compare without the origins before widening.
                    old.as_union()?;
                    let earlier = self.field(db, env, old, None);
                    let now = self.field(db, env, current, None);
                    return (now.same_alternatives(db, earlier)
                        || earlier.covers_constraints(
                            db,
                            now,
                            self.path
                                .iter()
                                .all(|(kind, _)| matches!(kind, Constructor::Tuple(_))),
                        ))
                    .then_some(old);
                }
                Some(UnionType::from_elements_cycle_recovery(
                    db,
                    env,
                    union
                        .elements(db)
                        .iter()
                        .map(|&t| self.field(db, env, t, None)),
                ))
            }
            Type::SubclassOf(_) | Type::GenericAlias(_) => {
                let instance = |ty| match ty {
                    Type::SubclassOf(meta) => Some(meta.to_instance(db, env)),
                    Type::GenericAlias(alias) => {
                        Some(Type::instance(db, env, ClassType::Generic(alias)))
                    }
                    _ => None,
                };
                let earlier = match previous {
                    Some(ty) => Some(instance(ty)?),
                    None => None,
                };
                let now = instance(current)?;
                self.path.push((Constructor::ClassObject, 0));
                let revised = self.data(db, env, now, earlier);
                self.path.pop();
                let revised = revised?;
                if revised == now {
                    return Some(current);
                }
                SubclassOfType::try_from_instance(db, env, revised).ok()
            }
            Type::NominalInstance(_) | Type::ProtocolInstance(_) | Type::TypedDict(_) => {
                let (origin, args) = current.class_specialization(db, env)?;
                let old = match previous {
                    Some(Type::NominalInstance(i)) if i.is_exact_tuple() => return None,
                    Some(
                        ty @ (Type::NominalInstance(_)
                        | Type::ProtocolInstance(_)
                        | Type::TypedDict(_)),
                    ) => {
                        let (earlier, spec) = ty.class_specialization(db, env)?;
                        if earlier != origin {
                            return None;
                        }
                        Some(spec)
                    }
                    Some(_) => return None,
                    None => None,
                };
                let revised = self.arguments(db, env, Constructor::Class(origin), args, old)?;
                if revised == args {
                    return Some(current);
                }
                let alias = GenericAlias::new(db, origin, revised);
                Some(Type::instance(db, env, ClassType::Generic(alias)))
            }
            Type::TypeAlias(alias) => {
                let old = match previous {
                    None => None,
                    Some(Type::TypeAlias(other))
                        if alias.definition(db) == other.definition(db) =>
                    {
                        Some(other.specialization(db)?)
                    }
                    _ => return None,
                };
                let args = self.arguments(
                    db,
                    env,
                    Constructor::Alias(alias.definition(db)),
                    alias.specialization(db)?,
                    old,
                )?;
                Some(Type::TypeAlias(alias.apply_specialization(db, |_| args)))
            }
            _ => self.nested(db, env, current),
        }
    }

    /// A captured receiver, constraint or other compound type can contain
    /// an earlier estimate without defining new, independently inferred
    /// positions. Shorten nested copies while preserving the enclosing term.
    fn nested(
        &self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        current: Type<'db>,
    ) -> Option<Type<'db>> {
        if self.recovery.is_none() || !Self::is_compound(db, current) {
            return None;
        }
        // A positive alternative at the root isn't a nested copy. The same
        // type can occur below a constructor too. In that case leave both
        // copies alone: a structural substitution would affect both.
        let mut flat = FxHashSet::default();
        let mut remaining = vec![current];
        while let Some(t) = remaining.pop() {
            if flat.insert(t) {
                match t {
                    Type::Union(u) => remaining.extend(u.elements(db)),
                    Type::Intersection(i) => remaining.extend(i.positive(db)),
                    _ => {}
                }
            }
        }
        let mut stored = ReturnFields {
            recovery: self.recovery,
            ..ReturnFields::default()
        };
        if !self.enclosing.is_empty()
            && any_over_type_including_alias_arguments(db, env, current, |t| t.is_callable_type())
        {
            for &input in &self.enclosing {
                if let Some(promoted) = input.with_stored_callables(db, env) {
                    stored.enclosing.push(promoted);
                }
            }
        }
        let images = RefCell::new(FxHashMap::default());
        any_over_type_including_alias_arguments(db, env, current, |t| {
            // A signature seed describes the whole provisional return. Giving
            // it to a non-addressable field could discard its enclosing value.
            if !flat.contains(&t)
                && t.as_divergent().is_some_and(|m| {
                    m.flags().contains(DivergentFlags::PROJECTION)
                        && !m.flags().contains(DivergentFlags::EXPLICIT_BOUND)
                })
                && let Some(recovery) = self.recovery
            {
                images.borrow_mut().insert(t, recovery);
            }
            if !flat.contains(&t)
                && Self::is_compound(db, t)
                && let Some(shorter) = self
                    .fold_impl(db, env, t, None, true)
                    .or_else(|| stored.fold_impl(db, env, t, None, true))
            {
                images.borrow_mut().insert(t, shorter);
            }
            false
        });
        if images.borrow().is_empty() {
            return None;
        }
        let revised = current.apply_type_mapping(
            db,
            env,
            &TypeMapping::SubstituteStored(&images),
            TypeContext::default(),
        );
        if let Some(&earlier) = self.enclosing.last()
            && std::mem::discriminant(&revised) == std::mem::discriminant(&earlier)
            && revised != earlier
            && revised.same_stored_signature(db, env, earlier)
        {
            return Some(earlier);
        }
        Some(revised)
    }

    fn arguments(
        &mut self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        constructor: Constructor<'db>,
        current: Specialization<'db>,
        previous: Option<Specialization<'db>>,
    ) -> Option<Specialization<'db>> {
        if current.tuple(db).is_some()
            || previous.is_some_and(|s| {
                s.generic_context(db) != current.generic_context(db)
                    || (self.widening
                        && (s.materialization_kind(db) != current.materialization_kind(db)
                            || s.tuple(db).is_some()))
                    || s.types(db).len() != current.types(db).len()
            })
        {
            return None;
        }
        let fields = self.fields(
            db,
            env,
            constructor,
            current.types(db),
            previous.map(|args| args.types(db)),
        );
        // Restoring the earlier arguments of a recursive specialization
        // also restores their bound.
        if let Some(previous) = previous
            && self.reference.is_none()
            && fields.as_ref() != current.types(db)
            && fields.as_ref() == previous.types(db)
        {
            return Some(previous);
        }
        Some(Specialization::new(
            db,
            current.generic_context(db),
            fields,
            current.materialization_kind(db),
            None,
        ))
    }

    /// If a changed position has copied the previous contents of another
    /// changing position, check for structural growth across *both* fields.
    /// Values may match by coincidence. These candidates can only shorten
    /// a nested copy, never supply a concrete answer.
    fn peers(
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        previous: &[Type<'db>],
        current: &[Type<'db>],
    ) -> FxIndexMap<Type<'db>, Option<Type<'db>>> {
        let mut changes = FxIndexSet::default();
        for (&old, &new) in previous.iter().zip(current) {
            if old != new && (Self::is_compound(db, old) || old.is_divergent()) {
                changes.insert((old, new));
            }
        }
        if changes.len() < 2 {
            return FxIndexMap::default();
        }
        let register = |index: &mut FxIndexMap<_, _>, input, source| {
            index
                .entry(input)
                .and_modify(|peer| {
                    if *peer != Some(source) {
                        *peer = None;
                    }
                })
                .or_insert(Some(source));
        };
        let has_bound = changes.iter().any(|(_, now)| now.contains_bound(db, env));
        let mut index = FxIndexMap::default();
        for &(old, _) in &changes {
            register(&mut index, old, old);
            if has_bound && old.contains_return_input(db, env) {
                for bound in old.partial_bounds(db, env) {
                    register(&mut index, bound, old);
                }
            }
        }
        // Union construction flattens sub-unions. Index a possible
        // copy by one member and verify that all its members survived.
        let mut unions = FxIndexMap::default();
        for &input in index.keys() {
            if let Type::Union(union) = input
                && let Some(element) = union
                    .elements(db)
                    .iter()
                    .copied()
                    .find(|&x| Self::is_compound(db, x))
            {
                register(&mut unions, element, input);
            }
        }
        let peers = RefCell::new(FxIndexMap::default());
        for (old, new) in changes {
            any_over_type_including_alias_arguments(db, env, new, |t| {
                if let Some(&Some(copied)) = index.get(&t)
                    && copied != old
                {
                    register(&mut peers.borrow_mut(), copied, old);
                }
                if let Type::Union(union) = t
                    && !unions.is_empty()
                {
                    for &member in union.elements(db) {
                        if let Some(&Some(input @ Type::Union(earlier))) = unions.get(&member)
                            && let Some(copied) = index[&input]
                            && copied != old
                            && earlier
                                .elements(db)
                                .iter()
                                .all(|&x| union.contains_member(db, x))
                        {
                            register(&mut peers.borrow_mut(), copied, old);
                        }
                    }
                }
                false
            });
        }
        peers.into_inner()
    }

    fn fields(
        &mut self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        constructor: Constructor<'db>,
        current: &[Type<'db>],
        previous: Option<&[Type<'db>]>,
    ) -> Box<[Type<'db>]> {
        let peers = match previous {
            Some(old)
                if current.len() > 1 && self.definition.is_some() && self.projection.is_none() =>
            {
                Self::peers(db, env, old, current)
            }
            _ => FxIndexMap::default(),
        };
        let mut fields: Box<[_]> = current
            .iter()
            .enumerate()
            .map(|(i, &ty)| {
                // Each top-level position can depend on a different declaration.
                // Share work within one position to bound expansion of repeated
                // subtrees without conflating two such inputs.
                if self.path.is_empty() && !self.widening && self.projection.is_none() {
                    self.normalized.clear();
                }
                self.path.push((constructor, i));
                let old = previous.map(|old| old[i]);
                let peer = old
                    .filter(|t| *t != ty)
                    .and_then(|t| peers.get(&t))
                    .copied()
                    .flatten();
                let result = self.field_with_peer(db, env, ty, old, peer);
                self.path.pop();
                result
            })
            .collect();
        if self
            .checked_inputs
            .as_ref()
            .is_some_and(|c| c.pass == InputPass::Advance)
        {
            let n = fields.len();
            supplied_returns(db, env, &mut fields, |v| {
                let DivergentOrigin::Field(field, _) = v.bare_return()?.origin else {
                    return None;
                };
                let (&(parent, j), rest) = field.path(db).split_last()?;
                (Some(field.definition(db)) == self.definition
                    && parent == constructor
                    && rest == self.path
                    && j < n)
                    .then_some(j)
            });
            return fields;
        }
        if let Some(finalize) = self.projection
            && let Some(definition) = self.definition
            && let Some(old) = previous
            && self.positions.contains(self.path.as_slice())
        {
            let target = |i: usize, value: Type<'db>| {
                let Type::Divergent(m) = value else {
                    return None;
                };
                let DivergentOrigin::Field(field, attributes) = m.origin else {
                    return None;
                };
                let (&(parent, j), rest) = field.path(db).split_last()?;
                (attributes == DivergentFlags::FIELD
                    && field.definition(db) == definition
                    && parent == constructor
                    && rest == self.path
                    && j != i
                    && j < old.len())
                .then_some(j)
            };
            let mut copies = Vec::new();
            for (i, (ty, &was)) in fields.iter_mut().zip(old).enumerate() {
                if let Some(j) = target(i, was) {
                    if !finalize {
                        *ty = was;
                    } else if current[i] == current[j] {
                        *ty = was;
                        copies.push(i);
                    } else {
                        *ty = Type::unknown();
                    }
                } else if !finalize && was.is_return_estimate() && target(i, current[i]).is_some() {
                    *ty = current[i];
                }
            }
            if finalize && !copies.is_empty() {
                let mut deps = vec![Vec::new(); fields.len()];
                for i in copies {
                    let source = target(i, old[i]).unwrap();
                    deps[source].push(i);
                    fields[i] = Type::unknown();
                }
                let mut stack: Vec<_> = fields
                    .iter()
                    .zip(current)
                    .enumerate()
                    .filter_map(|(i, (f, t))| (f == t && *f != Type::unknown()).then_some(i))
                    .collect();
                while let Some(j) = stack.pop() {
                    for &i in &deps[j] {
                        fields[i] = current[i];
                        stack.push(i);
                    }
                }
            }
            return fields;
        }
        if self.definition.is_some()
            && self.projection.is_none()
            && let Some(old) = previous
            && fields.len() > 1
            && old
                .iter()
                .chain(fields.iter())
                .any(|ty| ty.only_return_estimates(db))
        {
            let keys = (0..fields.len()).map(|i| {
                self.path.push((constructor, i));
                let owner = self.position(db);
                self.path.pop();
                owner.map(Type::Divergent)
            });
            forward_returns(db, env, &mut fields, Some(old), keys);
        }
        fields
    }

    fn position(&self, db: &'db dyn Db) -> Option<DivergentType<'db>> {
        let key = ReturnPosition::new(db, self.definition?, self.path.clone().into_boxed_slice());
        Some(DivergentType::field(key))
    }

    fn feedback(
        &self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        ty: Type<'db>,
    ) -> Option<Type<'db>> {
        if matches!(ty, Type::Union(_))
            || matches!(ty, Type::Divergent(m) if matches!(m.origin, DivergentOrigin::Choice(..)))
        {
            let dep = ty.canonical_input(db, env, self.position(db));
            if dep != ty {
                return self.feedback(db, env, dep).or(Some(dep));
            }
        }
        if let Type::Divergent(m) = ty
            && m.flags().contains(DivergentFlags::PROJECTION)
        {
            let Some(position) = self.position(db) else {
                return Some(ty);
            };
            if m.same_marker(position) {
                return self.feedback(db, env, Type::Divergent(position));
            }
            if m.flags().contains(DivergentFlags::DEPENDENT)
                && !matches!(m.origin, DivergentOrigin::Recursive(..))
            {
                return Some(ty);
            }
            return Some(Type::Divergent(position));
        }
        if let Type::Union(u) = ty
            && ty.only_return_estimates(db)
            && u.elements(db)
                .iter()
                .any(|t| matches!(t, Type::Divergent(m) if m.flags() == DivergentFlags::PROJECTION
                      || m.flags().contains(DivergentFlags::PROJECTION) && matches!(m.origin, DivergentOrigin::Recursive(..))))
        {
            return self.position(db).map(Type::Divergent);
        }
        if let Some(pending) = ty.pending_computation(db, env, || self.position(db)) {
            return Some(pending);
        }
        let field = |ty: Type<'db>| {
            if let Type::Divergent(m) = ty
                && m.flags()
                    .contains(DivergentFlags::PROJECTION | DivergentFlags::DEPENDENT)
            {
                Some(m)
            } else {
                ty.return_reference()
                    .filter(|m| m.flags().contains(DivergentFlags::FIELD))
            }
        };
        if let Some(mut marker) = field(ty)
            && marker.same_marker(self.position(db)?)
        {
            if marker.flags().contains(DivergentFlags::EMPTY_SOURCE) && marker.preserves_empty() {
                return Some(ty);
            }
            if let Some(input) = marker.neutral_input() {
                return Some(input);
            }
            if !marker.flags().contains(DivergentFlags::RECOVERED) {
                if marker.flags().contains(DivergentFlags::DEPENDENT) {
                    marker
                        .attributes_mut()
                        .remove(DivergentFlags::DEPENDENT | DivergentFlags::NEVER_ALTERNATIVE);
                }
                marker.attributes_mut().insert(DivergentFlags::RECOVERED);
                return Some(Type::Dynamic(DynamicType::UndeterminedReturn(marker)));
            }
        }
        if let Type::Union(union) = ty
            && union.elements(db).iter().any(|&ty| field(ty).is_some())
        {
            let position = self.position(db)?;
            let pending = ty.only_return_estimates(db);
            let mine = |ty: &Type<'db>| {
                field(*ty)
                    .is_some_and(|m| m.same_marker(position) && (!pending || m.preserves_empty()))
            };
            let members = union.elements(db);
            if members.iter().any(mine) && !members.iter().all(mine) {
                let rest = UnionType::from_elements_cycle_recovery(
                    db,
                    env,
                    members.iter().copied().filter(|ty| !mine(ty)),
                );
                // R = R | F(S) now stands for F(S). A subsequent read
                // of R belongs to this position. If it retains the name
                // of S when F(S) returns Never, the union
                // still contains what looks like a separate input from S.
                if let Type::Divergent(m) = rest
                    && m.flags()
                        .contains(DivergentFlags::PROJECTION | DivergentFlags::DEPENDENT)
                    && !m.same_marker(position)
                {
                    let mut computation = position;
                    computation.attributes_mut().insert(DivergentFlags::ISSUED);
                    return Some(Type::Divergent(computation));
                }
                return Some(rest);
            }
        }
        None
    }

    /// Keep a partial field if every changing alternative encloses that
    /// field, or its original reference, under a constructor. A late
    /// independent alternative must still reach this position.
    fn shorten(
        &self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        ty: Type<'db>,
        old: Option<Type<'db>>,
    ) -> Option<Type<'db>> {
        let partial = old.filter(|&t| {
            any_over_type_including_alias_arguments(db, env, t, |t| t.return_reference().is_some())
        });
        let owner = OnceCell::new();
        let members = match &ty {
            Type::Union(u) => u.elements(db),
            _ => std::slice::from_ref(&ty),
        };
        let mut nested = false;
        let recursive = members.iter().all(|&member| {
            if Some(member) == partial
                || partial
                    .and_then(Type::as_union)
                    .is_some_and(|u| u.contains_member(db, member))
            {
                return true;
            }
            if !Self::is_data(member) {
                return false;
            }
            let found = any_over_type_including_alias_arguments(db, env, member, |t| {
                Some(t) == partial
                    || t.return_reference().is_some_and(|m| {
                        owner
                            .get_or_init(|| self.position(db))
                            .is_some_and(|p| m.same_marker(p))
                            || partial
                                .and_then(Type::return_reference)
                                .is_some_and(|before| before.same_marker(m))
                    })
            });
            nested |= found;
            found
        });
        if recursive && nested {
            return partial.or_else(|| self.position(db).map(Type::Divergent));
        }
        self.fold(db, env, ty, old)
    }

    /// An enclosing return can reappear under a constructor. Match the
    /// whole copy even when a union is flattened, without replacing other
    /// inputs to the same field.
    fn fold(
        &self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        ty: Type<'db>,
        old: Option<Type<'db>>,
    ) -> Option<Type<'db>> {
        self.fold_impl(db, env, ty, old, false)
    }

    fn fold_impl(
        &self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        ty: Type<'db>,
        old: Option<Type<'db>>,
        stored: bool,
    ) -> Option<Type<'db>> {
        // A supplied term may occur in a finite answer too. Replacing
        // the copy with a reference changes the estimate. The next pass
        // can restore the finite term if it has an independent source.
        let reference = self.recovery?;
        let materialization = OnceCell::new();
        for &earlier in &self.enclosing {
            if earlier == ty && old.is_some_and(|t| t.contains_return_input(db, env)) {
                return old;
            }
            let replace = |input: Type<'db>| {
                if !Self::is_compound(db, input) {
                    return None;
                }
                if ty == input || ty.same_alternatives(db, input) {
                    return Some(
                        old.filter(|t| t.return_reference().is_some())
                            .unwrap_or(reference),
                    );
                }
                if stored && input.as_union().is_none() {
                    return None;
                }
                // Negation distributes over a union. A copy of that whole
                // input can thus appear as several exclusions in one nested
                // term. Fold it only if every member is excluded.
                if let Type::Union(earlier) = input {
                    let fold_negative = |term: Type<'db>| {
                        let Type::Intersection(term) = term else {
                            return None;
                        };
                        if !earlier
                            .elements(db)
                            .iter()
                            .all(|v| term.negative(db).contains(v))
                        {
                            return None;
                        }
                        let mut builder = crate::types::IntersectionBuilder::new(db, env);
                        for &member in term.positive(db) {
                            builder = builder.add_positive(member);
                        }
                        for &member in term.negative(db) {
                            if !earlier.contains_member(db, member) {
                                builder = builder.add_negative(member);
                            }
                        }
                        Some(builder.add_negative(reference).build())
                    };
                    if let Some(term) = fold_negative(ty) {
                        return Some(term);
                    }
                    if let Type::Union(union) = ty {
                        let mut revised = None;
                        for (i, &member) in union.elements(db).iter().enumerate() {
                            if let Some(term) = fold_negative(member) {
                                revised.get_or_insert_with(|| union.elements(db).to_vec())[i] =
                                    term;
                            }
                        }
                        if let Some(members) = revised {
                            return Some(UnionType::from_elements_cycle_recovery(db, env, members));
                        }
                    }
                }
                let u = ty.as_union()?;
                let copied = match &input {
                    Type::Union(v) => v.elements(db),
                    other => std::slice::from_ref(other),
                };
                if !copied.iter().all(|&t| u.contains_member(db, t)) {
                    return None;
                }
                let extra = u.elements(db).iter().copied().filter(|&t| {
                    t != input && !input.as_union().is_some_and(|v| v.contains_member(db, t))
                });
                Some(UnionType::from_elements_cycle_recovery(
                    db,
                    env,
                    std::iter::once(reference).chain(extra),
                ))
            };
            if let Some(folded) = replace(earlier) {
                return Some(folded);
            }
            let t = earlier.expose_return_aliases(db, env);
            if t != earlier
                && Self::is_data(t)
                && let Some(folded) = replace(t)
            {
                return Some(folded);
            }
            // A bound with no surviving input can also equal an
            // unrelated, fully supplied type.
            if *materialization.get_or_init(|| ty.contains_bound(db, env))
                && earlier.contains_return_input(db, env)
                && let Some(folded) = earlier.partial_bounds(db, env).find_map(replace)
            {
                return Some(folded);
            }
        }
        None
    }

    fn field(
        &mut self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        ty: Type<'db>,
        old: Option<Type<'db>>,
    ) -> Type<'db> {
        self.field_with_peer(db, env, ty, old, None)
    }

    fn field_with_peer(
        &mut self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        ty: Type<'db>,
        old: Option<Type<'db>>,
        peer: Option<Type<'db>>,
    ) -> Type<'db> {
        if let Some(finalize) = self.projection {
            let Some(before) = old else {
                return Type::unknown();
            };
            if !finalize {
                if before == ty
                    || before == Type::unknown()
                    || ty.only_return_estimates(db)
                    || ty.is_divergent()
                {
                    return before;
                }
                if before.only_return_estimates(db) || before.is_divergent() {
                    return ty;
                }
            }
            let key = (ty, old);
            let indexed = self.positions.contains(self.path.as_slice());
            if !indexed && let Some(Some(projected)) = self.normalized.get(&key) {
                return *projected;
            }
            let disputed = |ty| {
                any_over_type_including_alias_arguments(db, env, ty, |t| {
                    t.is_divergent()
                        || t.return_reference().is_some()
                        || matches!(t, Type::RecursiveVar(_))
                })
            };
            let projected = if before == ty && (!finalize || !disputed(ty)) {
                ty
            } else if ty != Type::Never
                && before != Type::Never
                && ty.is_closed_return(db)
                && before.is_closed_return(db)
            {
                if before.is_subtype_of(db, env, ty) {
                    ty
                } else if ty.is_subtype_of(db, env, before) {
                    before
                } else {
                    Type::unknown()
                }
            } else if Self::is_data(ty) && Self::is_data(before) {
                self.data(db, env, ty, Some(before))
                    .unwrap_or_else(Type::unknown)
            } else if !finalize
                && any_over_type_including_alias_arguments(db, env, ty, Type::is_return_estimate)
            {
                before
            } else if !finalize
                && any_over_type_including_alias_arguments(
                    db,
                    env,
                    before,
                    Type::is_return_estimate,
                )
            {
                ty
            } else {
                Type::unknown()
            };
            if !indexed {
                self.normalized.insert(key, Some(projected));
            }
            return projected;
        }
        if self.checked_inputs.is_some() {
            // An alias body is lazy and can read another cycle head. Resolve
            // it only in the tracked input passes, before recovery.
            let ty = match ty {
                Type::TypeAlias(a) if a.specialization(db).is_some() && !a.is_recursive(db) => {
                    let exposed = ty.expose_return_reference(db, env);
                    if exposed != ty {
                        exposed
                    } else if ty.resolve_type_alias(db) == Type::Never {
                        Type::Never
                    } else {
                        ty
                    }
                }
                _ => ty,
            };
            if ty.only_return_estimates(db) || ty.is_closed_return(db) || ty == Type::unknown() {
                if self
                    .checked_inputs
                    .as_ref()
                    .is_some_and(|c| c.pass == InputPass::Advance)
                {
                    return ty;
                }
                let key = if self.path.is_empty() {
                    DivergentType::return_estimate(ReturnAnnotation::new(
                        db,
                        self.definition.unwrap(),
                    ))
                } else {
                    self.position(db).unwrap()
                };
                let check = self.checked_inputs.as_mut().unwrap();
                if check.pass == InputPass::Verify {
                    if check.trials.contains(&key) {
                        return Type::Dynamic(DynamicType::UndeterminedReturn(
                            key.recovered_return(),
                        ));
                    }
                    if check.rejected.contains(&key) {
                        return ty.clear_empty_sources(
                            db,
                            env,
                            DivergentFlags::NEVER_ALTERNATIVE | DivergentFlags::EMPTY_SOURCE,
                        );
                    }
                    if check.terms.get(&key) == Some(&ty) {
                        return Type::Never;
                    }
                } else {
                    check.terms.insert(key, ty);
                }
            } else if (Self::is_data(ty) || matches!(ty, Type::Union(_)))
                && self.checked_inputs.as_mut().unwrap().seen.insert(ty)
            {
                return self.data_inner(db, env, ty, None).unwrap_or(ty);
            }
            return ty;
        }
        if self.growing.is_some()
            && (ty.is_divergent() || ty.is_return_trial() || ty.as_union().is_some())
            && let Some(key) = self.position(db)
        {
            let growth = self.growing.as_mut().unwrap();
            if old.is_none() && ty.has_pending_projection(db) {
                return Type::Divergent(key);
            }
            if has_pending_calculation(db, ty) {
                growth.insert(key);
            }
            if growth.contains(&key)
                && let Some(wider) = old.and_then(|earlier| growing_literals(db, env, earlier, ty))
            {
                return wider;
            }
        }
        if self.definition.is_some()
            && !self.widening
            && let Some(old) = old
            && ty.delays_answer(db, old)
        {
            return old;
        }
        if self.definition.is_some()
            && !self.widening
            && let Some(proposal) = ty.empty_estimate(db, || self.position(db))
        {
            return proposal;
        }
        let ty = if self.definition.is_some() {
            ty.clear_empty_sources(db, env, DivergentFlags::NEVER_ALTERNATIVE)
        } else {
            ty
        };
        if let Some(term) = peer
            && ty.copies_return_alias(db, env, term)
        {
            return term;
        }
        let ty = if self.definition.is_some() {
            let negative = |t: Type<'db>| {
                t.as_divergent().is_some_and(|m| {
                    m.flags()
                        .intersects(DivergentFlags::COMPLEMENT | DivergentFlags::NEGATIVE)
                        && match m.origin {
                            DivergentOrigin::Return(a, _) => {
                                Some(a.definition(db)) == self.definition
                            }
                            DivergentOrigin::Field(p, _) => {
                                Some(p.definition(db)) == self.definition
                            }
                            DivergentOrigin::Recursive(..) => true,
                            DivergentOrigin::PendingNarrowing(_) | DivergentOrigin::Choice(..) => {
                                false
                            }
                        }
                })
            };
            let replace = |t: Type<'db>| {
                if negative(t) {
                    Type::Dynamic(DynamicType::UndeterminedReturn(
                        self.position(db).unwrap().recovered_return(),
                    ))
                    .computed_return()
                } else {
                    t
                }
            };
            if let Type::Union(u) = ty
                && u.elements(db).iter().copied().any(negative)
                && !ty.only_return_estimates(db)
            {
                UnionType::from_elements_cycle_recovery(
                    db,
                    env,
                    u.elements(db).iter().copied().map(replace),
                )
            } else {
                ty
            }
        } else {
            ty
        };
        // Compare the whole argument before dropping unresolved inputs.
        // An expanded bound can retain the same reference as the enclosing
        // constructor even when every supplied alternative is different.
        if self.reference.is_none()
            && !self.widening
            && old != Some(ty)
            && !self.enclosing.is_empty()
            && ty.as_union().is_some_and(|u| {
                u.elements(db).iter().any(|t| {
                    t.as_divergent().is_some_and(|m| {
                        m.is_return_estimate() && m.materialization_kind().is_some()
                    })
                })
            })
            && let Some(folded) = self.fold(db, env, ty, old)
            && folded.return_reference().is_some()
        {
            return folded;
        }
        let ty = if self.definition.is_some() || self.shortening {
            ty.supplied_alternatives(db, env)
        } else {
            ty
        };
        if let Some(old) = old
            && ty.same_alternatives(db, old)
        {
            return old;
        }
        if !self.widening
            && self.reference.is_none()
            && old != Some(ty)
            && Self::is_compound(db, ty)
            && let Some(shorter) = self.shorten(db, env, ty, old)
        {
            if Some(shorter) != old
                && let Type::Union(rest) = shorter
            {
                // Folding a sub-union can leave another occurrence in
                // a remaining member. Assign no new field identities there.
                let mut more = ReturnFields {
                    shortening: true,
                    enclosing: self.enclosing.clone(),
                    recovery: self.recovery,
                    ..ReturnFields::default()
                };
                return UnionType::from_elements_cycle_recovery(
                    db,
                    env,
                    rest.elements(db).iter().map(|&x| {
                        if Self::is_compound(db, x) {
                            more.field(db, env, x, None)
                        } else {
                            x
                        }
                    }),
                );
            }
            return shorter;
        }
        if self.widening {
            // An unsupported result carries no more information than
            // Unknown. If it moves between fields during widening, use
            // the same absorbing value and preserve the enclosing type.
            if old.is_some_and(|old| old.is_todo()) {
                return Type::unknown();
            }
            if Some(ty) == old || old == Some(Type::unknown()) {
                return old.unwrap_or(ty);
            }
            // An earlier static answer that covers the new one is already
            // an upper bound. A provisional minimum is never such an answer.
            if let Some(earlier) = old
                && is_resolved_scalar(db, earlier)
                && is_resolved_scalar(db, ty)
                && earlier.is_fully_static(db, env)
                && ty.is_fully_static(db, env)
                && ty.is_redundant_with(db, env, earlier)
            {
                return earlier;
            }
            if let Some(before) = old
                && ty != Type::Never
                && before != Type::Never
                && ty.is_closed_return(db)
                && before.is_closed_return(db)
                && before.is_subtype_of(db, env, ty)
            {
                return ty;
            }
            let key = (ty, old);
            if let Some(Some(widened)) = self.normalized.get(&key) {
                return *widened;
            }
            let widened = if old.is_none() {
                // Compare union members structurally at the guard. Change
                // nothing but the identity of unbounded, gradual recoveries.
                if let Type::Dynamic(DynamicType::UndeterminedReturn(d)) = ty
                    && d.materialization_kind().is_none()
                    && !d.flags().contains(DivergentFlags::NEVER_ALTERNATIVE)
                {
                    Type::unknown()
                } else {
                    self.data(db, env, ty, None).unwrap_or(ty)
                }
            } else {
                self.data(db, env, ty, old).unwrap_or_else(Type::unknown)
            };
            self.normalized.insert(key, Some(widened));
            return widened;
        }
        if self.reference.is_none() && !self.shortening {
            if let Some(old) = old
                && let Type::Divergent(m) = ty
                && m.flags().contains(DivergentFlags::PROJECTION)
                && matches!(m.origin, DivergentOrigin::Recursive(..))
                && self.definition.is_some()
                && is_resolved_scalar(db, old)
            {
                return old;
            }
            if let Some(old) = old
                && ty.copies_return_alias(db, env, old)
            {
                return old;
            }
            // A whole return re-entering its own constructor gives this
            // position no new information. Keep the field's identity.
            if let Type::Divergent(m) = ty
                && m.flags() == DivergentFlags::FROM_RETURN
                && let Some(definition) = self.definition
                && let Some(position) = self.position(db)
                && (matches!(m.origin, DivergentOrigin::Return(a, _) if a.definition(db) == definition)
                    || old == Some(Type::Divergent(position)))
            {
                return Type::Divergent(position);
            }
            if old.is_none()
                && ty.only_return_estimates(db)
                && let Some(key) = self.position(db)
            {
                // A copied constructor can move into a different field.
                // Its inputs still have the same indices and keep their
                // original addresses, including the original enclosing path.
                if let Type::Divergent(m) = ty
                    && let DivergentOrigin::Field(source, _) = m.origin
                    && self.path.last() == source.path(db).last()
                {
                    return ty;
                }
                return Type::Divergent(key);
            }
            if let Some(result) = self.feedback(db, env, ty) {
                return result;
            }
        }
        let key = (ty, old);
        // Share work on a repeated subtree, but never share a newly assigned
        // position or discharge another position's reference there.
        let owner = self.definition;
        match self.normalized.get(&key) {
            Some(Some(result)) => return *result,
            Some(None) => self.definition = None,
            None => {}
        }
        let saved = peer.map(|p| {
            // A peer can have added independent scalar alternatives. If
            // it appears inside a constructor, shorten only its structured
            // contents, just as on a pass where the peer is unchanged.
            let p = if let Type::Union(u) = p
                && u.elements(db).iter().any(|&t| is_resolved_scalar(db, t))
            {
                UnionType::from_elements_cycle_recovery(
                    db,
                    env,
                    u.elements(db)
                        .iter()
                        .copied()
                        .filter(|&t| !is_resolved_scalar(db, t)),
                )
            } else {
                p
            };
            self.enclosing.push(p);
            std::mem::take(&mut self.normalized)
        });
        let result = self.data(db, env, ty, old).unwrap_or_else(|| {
            let Some(reference) = self.reference else {
                return ty;
            };
            if matches!(ty, Type::TypeAlias(_))
                && any_over_type_including_alias_arguments(db, env, ty, |t| {
                    t.same_divergent_marker(reference)
                })
            {
                return reference;
            }
            ty.recursive_type_normalized_impl(db, env, reference, true)
                .unwrap_or(reference)
        });
        if let Some(saved) = saved {
            self.enclosing.pop();
            self.normalized = saved;
        }
        let shareable = self.definition.is_none() || ty == result;
        self.normalized.insert(key, shareable.then_some(result));
        self.definition = owner;
        result
    }
}

impl<'db> Type<'db> {
    pub(in crate::types) fn canonical_gradual_return(
        self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
    ) -> Self {
        ReturnFields {
            widening: true,
            ..ReturnFields::default()
        }
        .field(db, env, self, None)
    }

    pub(in crate::types) fn widen_return_fields(
        self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        previous: Self,
    ) -> Option<Self> {
        ReturnFields {
            widening: true,
            ..ReturnFields::default()
        }
        .data(db, env, self, Some(previous))
        .or_else(|| {
            // Distinct class objects can alternate with their common
            // superclass. Even if all the arguments change, this
            // annotation still denotes a class object.
            let classes = |t: Type<'db>| {
                let class = |t: Type<'db>| {
                    t.is_subclass_of() || t.is_instance_of(db, crate::types::KnownClass::Type)
                };
                match t {
                    Type::Union(u) => u.elements(db).iter().copied().all(class),
                    _ => class(t),
                }
            };
            (classes(self) && classes(previous)).then(SubclassOfType::subclass_of_unknown)
        })
    }

    pub(in crate::types) fn revise_fields(
        self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        reference: Self,
        previous: Self,
    ) -> Option<Self> {
        let previous = (!previous.is_divergent()).then_some(previous);
        ReturnFields {
            reference: Some(reference),
            ..ReturnFields::default()
        }
        .data(db, env, self, previous)
    }

    fn recursive_argument(db: &'db dyn Db, definition: Definition<'db>) -> Self {
        let mut marker = DivergentType::return_estimate(ReturnAnnotation::new(db, definition))
            .recovered_return();
        marker
            .attributes_mut()
            .insert(DivergentFlags::FROM_RETURN | DivergentFlags::DEPENDENT);
        Type::Dynamic(DynamicType::UndeterminedReturn(marker))
    }

    fn position_return_fields(
        self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        previous: Option<Self>,
        definition: Definition<'db>,
        computed: Option<&mut Option<ComputedPositions<'db>>>,
    ) -> Self {
        if !ReturnFields::is_compound(db, self)
            || previous.is_none() && !self.contains_return_input(db, env)
        {
            return self;
        }
        let old = previous.filter(|ty| !ty.is_divergent());
        let growing = if computed.is_some() {
            Some(Box::new(
                computed
                    .as_ref()
                    .and_then(|g| **g)
                    .map_or_else(FxIndexSet::default, |g| {
                        g.positions(db).iter().copied().collect()
                    }),
            ))
        } else {
            None
        };
        let mut reducer = ReturnFields {
            growing,
            definition: Some(definition),
            recovery: Some(Self::recursive_argument(db, definition)),
            ..ReturnFields::default()
        };
        let result = reducer.data(db, env, self, old).unwrap_or(self);
        if let Some(computed) = computed
            && let Some(g) = reducer.growing
            && g.len() > computed.map_or(0, |p| p.positions(db).len())
        {
            *computed = Some(ComputedPositions::new(
                db,
                (*g).into_iter().collect::<Box<[_]>>(),
            ));
        }
        result
    }
}
