//! # Reachability evaluation
//!
//! During semantic index building, we record so-called reachability constraints that keep track
//! of a set of conditions that need to apply in order for a certain statement or expression to
//! be reachable from the start of the scope. As an example, consider the following situation where
//! we have just processed an `if`-statement:
//! ```py
//! if test:
//!     <is this reachable?>
//! ```
//! In this case, we would record a reachability constraint of `test`, which would later allow us
//! to re-analyze the control flow during type-checking, once we actually know the static truthiness
//! of `test`. When evaluating a constraint, there are three possible outcomes: always true, always
//! false, or ambiguous. For a simple constraint like this, always-true and always-false correspond
//! to the case in which we can infer that the type of `test` is `Literal[True]` or `Literal[False]`.
//! In any other case, like if the type of `test` is `bool` or `Unknown`, we cannot statically
//! determine whether `test` is truthy or falsy, so the outcome would be "ambiguous".
//!
//!
//! ## Sequential constraints (ternary AND)
//!
//! Whenever control flow branches, we record reachability constraints. If we already have a
//! constraint, we create a new one using a ternary AND operation. Consider the following example:
//! ```py
//! if test1:
//!     if test2:
//!         <is this reachable?>
//! ```
//! Here, we would accumulate a reachability constraint of `test1 AND test2`. We can statically
//! determine that this position is *always* reachable only if both `test1` and `test2` are
//! always true. On the other hand, we can statically determine that this position is *never*
//! reachable if *either* `test1` or `test2` is always false. In any other case, we cannot
//! determine whether this position is reachable or not, so the outcome is "ambiguous". This
//! corresponds to a ternary *AND* operation in [Kleene] logic:
//!
//! ```text
//!       | AND          | always-false | ambiguous    | always-true  |
//!       |--------------|--------------|--------------|--------------|
//!       | always false | always-false | always-false | always-false |
//!       | ambiguous    | always-false | ambiguous    | ambiguous    |
//!       | always true  | always-false | ambiguous    | always-true  |
//! ```
//!
//!
//! ## Merged constraints (ternary OR)
//!
//! We also need to consider the case where control flow merges again. Consider a case like this:
//! ```py
//! def _():
//!     if test1:
//!         pass
//!     elif test2:
//!         pass
//!     else:
//!         return
//!
//!     <is this reachable?>
//! ```
//! Here, the first branch has a `test1` constraint, and the second branch has a `test2` constraint.
//! The third branch ends in a terminal statement [^1]. When we merge control flow, we need to consider
//! the reachability through either the first or the second branch. The current position is only
//! *definitely* unreachable if both `test1` and `test2` are always false. It is definitely
//! reachable if *either* `test1` or `test2` is always true. In any other case, we cannot statically
//! determine whether it is reachable or not. This operation corresponds to a ternary *OR* operation:
//!
//! ```text
//!       | OR           | always-false | ambiguous    | always-true  |
//!       |--------------|--------------|--------------|--------------|
//!       | always false | always-false | ambiguous    | always-true  |
//!       | ambiguous    | ambiguous    | ambiguous    | always-true  |
//!       | always true  | always-true  | always-true  | always-true  |
//! ```
//!
//! [^1]: What's actually happening here is that we merge all three branches using a ternary OR. The
//! third branch has a reachability constraint of `always-false`, and `t OR always-false` is equal
//! to `t` (see first column in that table), so it was okay to omit the third branch in the discussion
//! above.
//!
//!
//! ## Negation
//!
//! Control flow elements like `if-elif-else` or `match` statements can also lead to negated
//! constraints. For example, we record a constraint of `~test` for the `else` branch here:
//! ```py
//! if test:
//!     pass
//! else:
//!    <is this reachable?>
//! ```
//!
//! ## Explicit ambiguity
//!
//! In some cases, we explicitly record an “ambiguous” constraint. We do this when branching on
//! something that we cannot (or intentionally do not want to) analyze statically. `for` loops are
//! one example:
//! ```py
//! def _():
//!     for _ in range(2):
//!        return
//!
//!     <is this reachable?>
//! ```
//! If we would not record any constraints at the branching point, we would have an `always-true`
//! reachability for the no-loop branch, and a `always-true` reachability for the branch which enters
//! the loop. Merging those would lead to a reachability of `always-true OR always-true = always-true`,
//! i.e. we would consider the end of the scope to be unconditionally reachable, which is not correct.
//!
//! Recording an ambiguous constraint at the branching point modifies the constraints in both branches to
//! `always-true AND ambiguous = ambiguous`. Merging these two using OR correctly leads to `ambiguous` for
//! the end-of-scope reachability.
//!
//!
//! ## Reachability constraints and bindings
//!
//! To understand how reachability constraints apply to bindings in particular, consider the following
//! example:
//! ```py
//! x = <unbound>  # not a live binding for the use of x below, shadowed by `x = 1`
//! y = <unbound>  # reachability constraint: ~test
//!
//! x = 1  # reachability constraint: ~test
//! if test:
//!     x = 2  # reachability constraint: test
//!
//!     y = 2  # reachability constraint: test
//!
//! use(x)
//! use(y)
//! ```
//! Both the type and the boundness of `x` and `y` are affected by reachability constraints:
//!
//! ```text
//!       | `test` truthiness | type of `x`     | boundness of `y` |
//!       |-------------------|-----------------|------------------|
//!       | always false      | `Literal[1]`    | unbound          |
//!       | ambiguous         | `Literal[1, 2]` | possibly unbound |
//!       | always true       | `Literal[2]`    | bound            |
//! ```
//!
//! To achieve this, we apply reachability constraints retroactively to bindings that came before
//! the branching point. In the example above, the `x = 1` binding has a `test` constraint in the
//! `if` branch, and a `~test` constraint in the implicit `else` branch. Since it is shadowed by
//! `x = 2` in the `if` branch, we are only left with the `~test` constraint after control flow
//! has merged again.
//!
//! For live bindings, the reachability constraint therefore refers to the following question:
//! Is the binding reachable from the start of the scope, and is there a control flow path from
//! that binding to a use of that symbol at the current position?
//!
//! In the example above, `x = 1` is always reachable, but that binding can only reach the use of
//! `x` at the current position if `test` is falsy.
//!
//! To handle boundness correctly, we also add implicit `y = <unbound>` bindings at the start of
//! the scope. This allows us to determine whether a symbol is definitely bound (if that implicit
//! `y = <unbound>` binding is not visible), possibly unbound (if the reachability constraint
//! evaluates to `Ambiguous`), or definitely unbound (in case the `y = <unbound>` binding is
//! always visible).
//!
//!
//! ### Representing formulas
//!
//! Given everything above, we can represent a reachability constraint as a _ternary formula_. This
//! is like a boolean formula (which maps several true/false variables to a single true/false
//! result), but which allows the third "ambiguous" value in addition to "true" and "false".
//!
//! [_Binary decision diagrams_][bdd] (BDDs) are a common way to represent boolean formulas when
//! doing program analysis. We extend this to a _ternary decision diagram_ (TDD) to support
//! ambiguous values.
//!
//! A TDD is a graph, and a ternary formula is represented by a node in this graph. There are three
//! possible leaf nodes representing the "true", "false", and "ambiguous" constant functions.
//! Interior nodes consist of a ternary variable to evaluate, and outgoing edges for whether the
//! variable evaluates to true, false, or ambiguous.
//!
//! Our TDDs are _reduced_ and _ordered_ (as is typical for BDDs).
//!
//! An ordered TDD means that variables appear in the same order in all paths within the graph.
//!
//! A reduced TDD means two things: First, we intern the graph nodes, so that we only keep a single
//! copy of interior nodes with the same contents. Second, we eliminate any nodes that are "noops",
//! where the "true" and "false" outgoing edges lead to the same node. (This implies that it
//! doesn't matter what value that variable has when evaluating the formula, and we can leave it
//! out of the evaluation chain completely.)
//!
//! Reduced and ordered decision diagrams are _normal forms_, which means that two equivalent
//! formulas (which have the same outputs for every combination of inputs) are represented by
//! exactly the same graph node. (Because of interning, this is not _equal_ nodes, but _identical_
//! ones.) That means that we can compare formulas for equivalence in constant time, and in
//! particular, can check whether a reachability constraint is statically always true or false,
//! regardless of any Python program state, by seeing if the constraint's formula is the "true" or
//! "false" leaf node.
//!
//! [Kleene]: <https://en.wikipedia.org/wiki/Three-valued_logic#Kleene_and_Priest_logics>
//! [bdd]: https://en.wikipedia.org/wiki/Binary_decision_diagram

use std::cell::RefCell;

use crate::{
    Db, ProgramEnvironment,
    dunder_all::dunder_all_names,
    place::{DefinedPlace, Definedness, Place, RequiresExplicitReExport, imported_symbol},
    types::{
        CallableType, ComparisonSoundnessPolicy, EnumClassLiteral, IntersectionType,
        KnownInstanceType, NarrowingConstraint, SpecialFormType, Type, TypeContext, UnionType,
        class_pattern_coverage_target, definite_match_pattern_type,
        definite_match_pattern_type_for_subject, equality_truthiness, expand_type,
        infer_narrowing_constraints, infer_predicate_truthiness, infer_same_file_expression_type,
        mapping_pattern_type, narrow::ConditionalSplit, pattern_binding_fallthrough_type,
        same_enum_or_pattern_type, sequence_pattern_type_builder, singleton_pattern_type,
    },
};
use ruff_index::{Idx, IndexSlice};
use ruff_python_ast::name::Name;
use ruff_text_size::TextRange;
use rustc_hash::{FxHashMap, FxHashSet};
use smallvec::SmallVec;
use ty_python_core::{
    BindingWithConstraints, DeclarationWithConstraint, DeclarationsIterator, EvaluationMode,
    FileScopeId, NarrowingEvaluator, PredicateNarrowingTargets, ScopedDefinitionId, SemanticIndex,
    Truthiness, UseDefMap,
    definition::{DefinitionKind, DefinitionState},
    expression::Expression,
    narrowing_constraints::{
        InteriorNode as NarrowingNode, NarrowingConstraints, ScopedNarrowingConstraint,
    },
    place::ScopedPlaceId,
    place_table,
    predicate::{
        CallableAndCallExpr, PatternPredicate, PatternPredicateKind, Predicate, PredicateNode,
        ScopedPredicateId,
    },
    reachability_constraints::{
        InteriorNode, ReachabilityConstraints, ScopedReachabilityConstraintId,
    },
    scope::ScopeId,
    use_def_map,
};

/// Controls whether the inferred match subject type is expanded before narrowing it by preceding
/// patterns.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum PatternSubjectExpansion {
    /// Use the inferred subject type directly when inferring pattern bindings.
    Raw,
    /// Expand the subject into a union of possible subtypes when analyzing pattern reachability.
    /// If the subject cannot be expanded, use its inferred type directly.
    Expanded,
}

/// Narrow the subject by preceding match patterns with no guard or an always-true guard.
///
/// Caching the subject type narrowed by the patterns before each case lets the next case reuse it
/// instead of rebuilding it from the union of all preceding patterns, which can repeatedly
/// distribute the same intersections.
pub(crate) fn type_narrowed_by_previous_patterns<'db>(
    db: &'db dyn Db,
    predicate: PatternPredicate<'db>,
    expansion: PatternSubjectExpansion,
) -> Type<'db> {
    let Some(previous) = predicate.previous_predicate(db) else {
        let subject = predicate.subject(db);
        let subject_ty = infer_same_file_expression_type(db, subject, TypeContext::default());
        return match expansion {
            PatternSubjectExpansion::Raw => subject_ty,
            PatternSubjectExpansion::Expanded => {
                let env = ProgramEnvironment::from_scope(subject.scope(db));
                expand_type(db, &env, subject_ty)
                    .map(|types| UnionType::from_elements(db, &env, types))
                    .unwrap_or(subject_ty)
            }
        };
    };
    type_narrowed_after_pattern(db, *previous, expansion)
}

/// Return the match subject's type after this case, excluding values matched by its pattern when
/// its guard cannot reject them.
///
/// Reachability analysis can reuse this result for an unguarded case when checking whether the
/// pattern covers every remaining value. Later cases use it to exclude values already matched.
///
/// The query key excludes the inferred subject type, which can change during a cycle through a
/// pattern capture. Inferring it within the query lets Salsa recognize and normalize that cycle.
#[salsa::tracked(
    returns(copy),
    cycle_initial = |_, id, _, _, _| Type::divergent(id),
    cycle_fn = |db: &'db dyn Db, cycle, previous: &Type<'db>, result: Type<'db>, predicate: PatternPredicate<'db>, _| {
        let env = ProgramEnvironment::from_scope(predicate.subject(db).scope(db));
        result.cycle_normalized(db, &env, *previous, cycle)
    },
    heap_size = ruff_memory_usage::heap_size
)]
fn type_narrowed_after_pattern<'db>(
    db: &'db dyn Db,
    predicate: PatternPredicate<'db>,
    expansion: PatternSubjectExpansion,
) -> Type<'db> {
    let narrowed_by_previous_patterns =
        type_narrowed_by_previous_patterns(db, predicate, expansion);

    let narrowed_by_pattern =
        type_narrowed_by_pattern(db, predicate, narrowed_by_previous_patterns);
    // If the pattern does not narrow the subject, the guard's truthiness cannot affect the result.
    // Skipping its inference also avoids cycles through the subject or a pattern capture.
    if narrowed_by_pattern == narrowed_by_previous_patterns
        || !pattern_guard_allows_all_matches(db, predicate)
    {
        narrowed_by_previous_patterns
    } else {
        narrowed_by_pattern
    }
}

/// Whether the guard cannot reject a value matched by the pattern.
fn pattern_guard_allows_all_matches(db: &dyn Db, predicate: PatternPredicate<'_>) -> bool {
    // Condition analysis recovers cycles as ambiguous, so an unresolved guard cannot exclude values.
    predicate
        .guard(db)
        .is_none_or(|guard| infer_predicate_truthiness(db, guard).is_always_true())
}

/// Narrow `subject_ty` by a match pattern.
///
/// If the case has no guard, or its guard is always true, the result is the subject type remaining
/// after the case.
///
/// The callers cache the narrowed subject type and pattern reachability. While tracking this
/// function separately might seem useful for caching, it can create a new query whenever a cyclic
/// subject type changes, introducing fresh recursive markers on every iteration.
fn type_narrowed_by_pattern<'db>(
    db: &'db dyn Db,
    predicate: PatternPredicate<'db>,
    subject_ty: Type<'db>,
) -> Type<'db> {
    let env = ProgramEnvironment::from_file(predicate.program_file(db));
    pattern_binding_fallthrough_type(db, &env, predicate.kind(db), subject_ty)
}

/// Return the enum class and canonical member names represented by an enum-literal subject type.
///
/// This succeeds only when the subject is a single enum literal, a union of enum literals from the
/// same enum class, or an alias to either form. Enum aliases are normalized to the canonical member
/// name so previous `match` cases can be compared by member identity.
fn enum_literal_subject_names<'db>(
    db: &'db dyn Db,
    subject_ty: Type<'db>,
) -> Option<(EnumClassLiteral<'db>, FxHashSet<Name>)> {
    fn add_enum_literal<'db>(
        db: &'db dyn Db,
        enum_class: &mut Option<EnumClassLiteral<'db>>,
        names: &mut FxHashSet<Name>,
        ty: Type<'db>,
    ) -> Option<()> {
        let enum_literal = ty.as_enum_literal()?;
        let class = enum_literal.enum_class_literal(db);

        if let Some(existing_class) = *enum_class {
            if existing_class != class {
                return None;
            }
        } else {
            *enum_class = Some(class);
        }

        let name = enum_literal.name(db);
        let canonical_name = class.resolve_member(db, name)?;
        names.insert(canonical_name.clone());
        Some(())
    }

    let mut enum_class = None;
    let mut names = FxHashSet::default();

    match subject_ty {
        Type::LiteralValue(_) => {
            add_enum_literal(db, &mut enum_class, &mut names, subject_ty)?;
        }
        Type::Union(union) => {
            for element in union.elements(db) {
                add_enum_literal(db, &mut enum_class, &mut names, *element)?;
            }
        }
        Type::TypeAlias(alias) => {
            return enum_literal_subject_names(db, alias.value_type(db));
        }
        _ => return None,
    }

    Some((enum_class?, names))
}

/// Return the canonical enum-member name matched by a single value pattern.
///
/// This recognizes patterns like `case Color.RED:` only when the pattern expression is
/// an enum member belonging to the expected enum class. Enum aliases are resolved to their
/// canonical member names before returning.
fn enum_member_pattern_name<'db>(
    db: &'db dyn Db,
    env: &ProgramEnvironment<'db>,
    enum_class: EnumClassLiteral<'db>,
    kind: &PatternPredicateKind<'db>,
) -> Option<Name> {
    let value_ty = definite_match_pattern_type(db, env, kind);
    let enum_literal = value_ty.as_enum_literal()?;
    if enum_literal.enum_class_literal(db) != enum_class {
        return None;
    }

    let name = enum_literal.name(db);
    let canonical_name = enum_class.resolve_member(db, name)?;
    Some(canonical_name.clone())
}

struct EnumMemberPatternCoverage {
    /// Enum members that this pattern definitely matches.
    definitely_matched: FxHashSet<Name>,
    /// Whether the collected coverage is known to represent every possible matching enum member.
    is_exact: bool,
}

/// Returns enum-member coverage evidence for a pattern.
///
/// This recognizes patterns like `case Color.RED | Color.GREEN` when the pattern
/// belongs to the expected enum class. Enum aliases are resolved to their canonical member names
/// before returning. A pattern with additional alternatives such as `Color.GREEN | Color()`
/// produces only a lower bound: it definitely matches `Color.GREEN`, but can match other members.
fn enum_member_pattern_coverage<'db>(
    db: &'db dyn Db,
    env: &ProgramEnvironment<'db>,
    enum_class: EnumClassLiteral<'db>,
    kind: &PatternPredicateKind<'db>,
) -> EnumMemberPatternCoverage {
    let mut coverage = EnumMemberPatternCoverage {
        definitely_matched: FxHashSet::default(),
        is_exact: true,
    };
    match kind {
        PatternPredicateKind::Or(alts) => {
            for alt in alts {
                let alt_coverage = enum_member_pattern_coverage(db, env, enum_class, alt);
                coverage
                    .definitely_matched
                    .extend(alt_coverage.definitely_matched);
                coverage.is_exact &= alt_coverage.is_exact;
            }
        }
        PatternPredicateKind::As(Some(inner), _) => {
            return enum_member_pattern_coverage(db, env, enum_class, inner);
        }
        _ => {
            if let Some(name) = enum_member_pattern_name(db, env, enum_class, kind) {
                coverage.definitely_matched.insert(name);
            } else {
                coverage.is_exact = false;
            }
        }
    }
    coverage
}

/// Determine the static truthiness of a `match` case over a union of enum literals.
///
/// The analysis removes enum members already matched by earlier cases whose guards cannot reject
/// them, then decides whether the current case is impossible, exhaustive, or still ambiguous.
/// If any members remain and the current case has a guard, a pattern covering all of them is
/// conservatively treated as ambiguous.
fn analyze_enum_literal_union_pattern_predicate<'db>(
    db: &'db dyn Db,
    env: &ProgramEnvironment<'db>,
    predicate: PatternPredicate<'db>,
    subject_ty: Type<'db>,
) -> Option<Truthiness> {
    let (enum_class, mut remaining_names) = enum_literal_subject_names(db, subject_ty)?;
    let current_coverage = enum_member_pattern_coverage(db, env, enum_class, predicate.kind(db));
    let current_names = &current_coverage.definitely_matched;
    if current_names.is_empty() {
        return None;
    }

    let mut previous_predicate = predicate;
    while let Some(previous) = previous_predicate.previous_predicate(db) {
        previous_predicate = *previous;

        if !pattern_guard_allows_all_matches(db, previous_predicate) {
            continue;
        }

        let previous_coverage =
            enum_member_pattern_coverage(db, env, enum_class, previous_predicate.kind(db));
        #[expect(
            clippy::iter_over_hash_type,
            reason = "set removal is independent of iteration order"
        )]
        for previous_name in previous_coverage.definitely_matched {
            remaining_names.remove(&previous_name);
        }
    }

    if remaining_names.is_empty() {
        return Some(Truthiness::AlwaysFalse);
    }

    if remaining_names.is_subset(current_names) {
        if predicate.guard(db).is_some() {
            Some(Truthiness::Ambiguous)
        } else {
            Some(Truthiness::AlwaysTrue)
        }
    } else if current_coverage.is_exact {
        if remaining_names.is_disjoint(current_names) {
            Some(Truthiness::AlwaysFalse)
        } else {
            Some(Truthiness::Ambiguous)
        }
    } else {
        None
    }
}

/// Analyze a pattern predicate to determine its static truthiness.
///
/// This is a Salsa tracked function to enable memoization. Without memoization, for a match
/// statement with N cases where each case references the subject (e.g., `self`), we would
/// re-analyze each pattern O(N) times (once per reference), leading to O(N²) total work.
/// With memoization, each pattern is analyzed exactly once.
#[salsa::tracked(
    returns(copy),
    cycle_initial = |_, _, _, _| Truthiness::Ambiguous,
    heap_size = get_size2::GetSize::get_heap_size
)]
fn analyze_pattern_predicate<'db>(db: &'db dyn Db, predicate: PatternPredicate<'db>) -> Truthiness {
    let env = ProgramEnvironment::from_scope(predicate.subject(db).scope(db));
    let subject_ty =
        infer_same_file_expression_type(db, predicate.subject(db), TypeContext::default());

    if let Some(truthiness) =
        analyze_enum_literal_union_pattern_predicate(db, &env, predicate, subject_ty)
    {
        return truthiness;
    }

    let narrowed_subject_ty =
        type_narrowed_by_previous_patterns(db, predicate, PatternSubjectExpansion::Expanded);

    // Consider a case where we match on a subject type of `Self` with an upper bound of `Answer`,
    // where `Answer` is a {YES, NO} enum. After a previous pattern matching on `NO`, the narrowed
    // subject type is `Self & ~Literal[NO]`. This type is *not* equivalent to `Literal[YES]`,
    // because `Self` could also specialize to `Literal[NO]` or `Never`, making the intersection
    // empty. However, if the current pattern matches on `YES`, the *next* narrowed subject type
    // will be `Self & ~Literal[NO] & ~Literal[YES]`, which *is* always equivalent to `Never`. This
    // means that subsequent patterns can never match. And we know that if we reach this point,
    // the current pattern will have to match. We return `AlwaysTrue` here, since the call to
    // `analyze_single_pattern_predicate_kind` below would return `Ambiguous` in this case.
    // This check concerns the pattern itself. The cached type after the case also accounts for
    // its guard and may therefore retain values matched by the pattern.
    let next_narrowed_subject_ty = if predicate.guard(db).is_none() {
        type_narrowed_after_pattern(db, predicate, PatternSubjectExpansion::Expanded)
    } else {
        type_narrowed_by_pattern(db, predicate, narrowed_subject_ty)
    };
    if !narrowed_subject_ty.is_never() && next_narrowed_subject_ty.is_never() {
        return Truthiness::AlwaysTrue;
    }

    let truthiness = analyze_single_pattern_predicate_kind(
        db,
        &env,
        predicate.kind(db),
        narrowed_subject_ty,
        None,
    );

    if truthiness == Truthiness::AlwaysTrue && predicate.guard(db).is_some() {
        // Fall back to ambiguous, the guard might change the result.
        // TODO: actually analyze guard truthiness
        Truthiness::Ambiguous
    } else {
        truthiness
    }
}

/// AND a new optional narrowing constraint with an accumulated one.
fn accumulate_constraint<'db>(
    accumulated: Option<NarrowingConstraint<'db>>,
    new: Option<NarrowingConstraint<'db>>,
) -> Option<NarrowingConstraint<'db>> {
    match (accumulated, new) {
        (Some(acc), Some(new_c)) => Some(new_c.merge_constraint_and(acc)),
        (None, Some(new_c)) => Some(new_c),
        (Some(acc), None) => Some(acc),
        (None, None) => None,
    }
}

const NON_TERMINAL_CALL_CHUNK_SIZE: usize = 16;
const REACHABILITY_CHECKPOINT_INTERVAL: u32 = 8;
const INITIAL_CHECKPOINT_MASK: u32 = !(REACHABILITY_CHECKPOINT_INTERVAL - 1);
const CHECKPOINT_MASK_SHIFT: u32 = 3;
const NARROWING_EVALUATION_CHECKPOINT_INTERVAL: usize = 8;

fn narrowing_checkpoint_level(index: usize) -> Option<u32> {
    let position = index ^ (index / NARROWING_EVALUATION_CHECKPOINT_INTERVAL);
    (position + 1)
        .is_multiple_of(NARROWING_EVALUATION_CHECKPOINT_INTERVAL)
        .then(|| position.trailing_ones())
}

fn predicate_scope<'db>(db: &'db dyn Db, predicate: &Predicate<'db>) -> ScopeId<'db> {
    match predicate.node {
        PredicateNode::Expression(expression)
        | PredicateNode::ContextManagerSuppresses { expression, .. } => expression.scope(db),
        PredicateNode::IsNonTerminalCall(call) => call.callable(db).scope(db),
        PredicateNode::Pattern(pattern) => pattern.scope(db),
        PredicateNode::FinallyNormalPathImpossible { scope, .. } => scope,
        PredicateNode::OrPatternAlternative(scope) => scope,
        PredicateNode::SubjectElementPattern(subject_element) => subject_element.pattern.scope(db),
        PredicateNode::IsNonEmptyIterable(expression) => expression.scope(db),
        PredicateNode::StarImportPlaceholder(star_import) => star_import.import.scope(db),
    }
}

/// Infers complete blocks of call predicates at or before the given predicate, in source order.
///
/// Predicate IDs are assigned in source order, but the decision diagrams intentionally order
/// predicates in reverse to reduce their size. Inferring a later call can depend on the
/// reachability of all preceding calls, which otherwise creates a deeply recursive Salsa query
/// chain. Inferring the expressions in source order turns that chain into cache lookups while
/// preserving normal reachability and narrowing during every inference.
///
/// Because calls are selected by predicate indices rather than graph reachability, branch-heavy
/// code can cause earlier calls to be cached from branches that this evaluation would not otherwise
/// visit.
/// A demand-driven graph walk could avoid that work, but would require a more complex work list. We
/// accept the broader eager pass because it keeps the ordering simple, and checking a scope will
/// typically exercise most of its predicates eventually.
///
/// Reentrant analysis is handled by Salsa cycle recovery on the cached-range queries. The final
/// incomplete block is left for the reachability walk: it can add at most 15 nested call queries,
/// and analyzing it eagerly would bypass the range query's cycle recovery and could introduce a
/// divergent inference cycle. For large scopes, the decision to warm calls depends only on the
/// structure of the constraint, so every thread takes the same path. A condition whose branches
/// are all terminals has no call prefix to warm unless it is itself a statement call. Small
/// scopes evaluate calls on demand because their reverse call chains are already bounded.
fn analyze_non_terminal_calls_up_to_predicate<'db>(
    db: &'db dyn Db,
    scope: ScopeId<'db>,
    predicates: &IndexSlice<ScopedPredicateId, Predicate<'db>>,
    root: InteriorNode,
) {
    if predicates.len() <= NON_TERMINAL_CALL_CHUNK_SIZE
        || root.atom().index() + 1 < NON_TERMINAL_CALL_CHUNK_SIZE
    {
        return;
    }

    let root_predicate = root.atom();
    if !matches!(
        predicates[root_predicate].node,
        PredicateNode::IsNonTerminalCall(_)
    ) && [root.if_true(), root.if_false(), root.if_ambiguous()]
        .into_iter()
        .all(|id| terminal_reachability(id).is_some())
    {
        // No branch of this constraint can visit a statement-call predicate. If inferring
        // the condition itself needs earlier calls, their own reachability walks warm them.
        return;
    }
    let call_predicates = non_terminal_call_predicates(db, scope);
    if call_predicates.len() <= NON_TERMINAL_CALL_CHUNK_SIZE {
        return;
    }

    let call_count = call_predicates.partition_point(|predicate| *predicate <= root_predicate);
    let mut start = 0;
    // Leave the incomplete final block demand-driven. Its reverse dependency chain is bounded by
    // the block size, and every eagerly analyzed call remains behind a recoverable range query.
    let mut remaining = call_count / NON_TERMINAL_CALL_CHUNK_SIZE;
    while remaining > 0 {
        let level = remaining.ilog2();
        let length = 1 << level;
        analyze_non_terminal_call_range(db, scope, level, start >> level);
        start += length;
        remaining -= length;
    }
}

/// Returns the statement-call predicates for `scope` in source order.
///
/// This tracked index is used only once a scope has more than [`NON_TERMINAL_CALL_CHUNK_SIZE`]
/// predicates. Smaller scopes never need to warm a call prefix.
#[salsa::tracked(returns(deref), heap_size = get_size2::GetSize::get_heap_size)]
fn non_terminal_call_predicates<'db>(
    db: &'db dyn Db,
    scope: ScopeId<'db>,
) -> Box<[ScopedPredicateId]> {
    use_def_map(db, scope)
        .predicates()
        .iter_enumerated()
        .filter_map(|(id, predicate)| {
            matches!(predicate.node, PredicateNode::IsNonTerminalCall(_)).then_some(id)
        })
        .collect()
}

fn analyze_non_terminal_calls<'db>(
    db: &'db dyn Db,
    env: &ProgramEnvironment<'db>,
    predicates: &IndexSlice<ScopedPredicateId, Predicate<'db>>,
    call_predicates: &[ScopedPredicateId],
) {
    for id in call_predicates {
        analyze_single(db, env, &predicates[*id]);
    }
}

/// Analyzes a power-of-two range of call-predicate blocks in source order.
///
/// Calls at or before a predicate can be split into these canonical ranges, which later
/// expression-inference queries can reuse. Splitting ranges in half keeps the Salsa query stack
/// logarithmic even when a request covers thousands of calls. Each leaf handles multiple calls
/// iteratively to avoid retaining a Salsa argument and query result for every individual predicate.
///
/// Analyzing a call can re-enter reachability through expression inference and request this same
/// range. Recovery is a no-op because the range only warms call queries; any call still needed for
/// reachability is evaluated directly by the decision-diagram walk.
#[salsa::tracked(
    returns(copy),
    cycle_initial = |_, _, _, _, _, _| (),
    heap_size = get_size2::GetSize::get_heap_size
)]
fn analyze_non_terminal_call_range<'db>(
    db: &'db dyn Db,
    scope: ScopeId<'db>,
    level: u32,
    index: usize,
) {
    if level == 0 {
        let env = ProgramEnvironment::from_scope(scope);
        let use_def = use_def_map(db, scope);
        let call_predicates = non_terminal_call_predicates(db, scope);
        let start = index * NON_TERMINAL_CALL_CHUNK_SIZE;
        let end = start + NON_TERMINAL_CALL_CHUNK_SIZE;
        analyze_non_terminal_calls(db, &env, use_def.predicates(), &call_predicates[start..end]);
        return;
    }

    let child_index = index * 2;
    analyze_non_terminal_call_range(db, scope, level - 1, child_index);
    analyze_non_terminal_call_range(db, scope, level - 1, child_index + 1);
}

/// Evaluates a reachability constraint, first caching complete blocks of statement calls up to its
/// root predicate when the scope has many calls.
///
/// Large scopes reuse canonical call ranges and sparse decision-diagram checkpoints; small scopes
/// retain the direct evaluation path without creating either cached index.
fn evaluate_reachability_constraint<'db>(
    db: &'db dyn Db,
    constraints: &ReachabilityConstraints,
    predicates: &IndexSlice<ScopedPredicateId, Predicate<'db>>,
    id: ScopedReachabilityConstraintId,
    cache: Option<&ReachabilityEvaluationCache<'db>>,
) -> Truthiness {
    if let Some(reachability) = terminal_reachability(id) {
        return reachability;
    }

    let root = constraints.get_interior_node(id);
    // The primary graph belongs to the scope that created the cache. Only look up
    // the scope from the predicate when evaluating a different graph.
    let (scope, predicate_cache) = match cache {
        Some(cache) if cache.primary_constraints == std::ptr::from_ref(constraints).addr() => {
            debug_assert_eq!(
                cache.primary_scope,
                predicate_scope(db, &predicates[root.atom()])
            );
            (cache.primary_scope, Some(&cache.primary_predicates))
        }
        _ => (predicate_scope(db, &predicates[root.atom()]), None),
    };
    analyze_non_terminal_calls_up_to_predicate(db, scope, predicates, root);

    evaluate_reachability_path(
        db,
        scope,
        constraints,
        PredicateEvaluator {
            entries: predicates,
            cache: predicate_cache,
        },
        id,
        INITIAL_CHECKPOINT_MASK,
    )
    .resolve(db, scope)
}

/// Evaluates the normal continuation captured by a deferred `finally` predicate.
///
/// Unlike other reachability predicates, a deferred `finally` predicate recursively evaluates
/// another reachability constraint, which may contain earlier deferred `finally` predicates.
/// Caching these continuations prevents a sequence of `finally` suites from repeatedly evaluating
/// all preceding continuations, which would otherwise take exponential time.
///
/// Other expensive predicates already use tracked queries, while ordinary reachability
/// constraints are cached within each inference region and at sparse checkpoints. Tracking
/// [`evaluate_reachability_constraint`] itself would instead retain a Salsa query key and memo for
/// every constraint.
#[salsa::tracked(
    returns(copy),
    cycle_initial = |_, _, _, _, _| Truthiness::Ambiguous,
    heap_size = get_size2::GetSize::get_heap_size
)]
fn evaluate_finally_continuation<'db>(
    db: &'db dyn Db,
    scope: ScopeId<'db>,
    continuation: ScopedReachabilityConstraintId,
) -> Truthiness {
    evaluate_reachability(db, use_def_map(db, scope), continuation)
}

fn terminal_reachability(id: ScopedReachabilityConstraintId) -> Option<Truthiness> {
    match id {
        ScopedReachabilityConstraintId::ALWAYS_TRUE => Some(Truthiness::AlwaysTrue),
        ScopedReachabilityConstraintId::AMBIGUOUS => Some(Truthiness::Ambiguous),
        ScopedReachabilityConstraintId::ALWAYS_FALSE => Some(Truthiness::AlwaysFalse),
        _ => None,
    }
}

#[derive(Default, Clone, Copy)]
struct CheckpointBoundary {
    visited: u32,
    lower_bound: u32,
}

impl CheckpointBoundary {
    /// Selects the first predicate below an aligned boundary. Predicate IDs decrease along
    /// every path, so nearby walks can share a checkpoint even when simplification leaves
    /// gaps in the IDs. Choose the boundary after a short prefix to avoid caching short paths.
    fn crossed(&mut self, predicate: ScopedPredicateId, mask: u32) -> bool {
        #[expect(
            clippy::cast_possible_truncation,
            reason = "ScopedPredicateId stores a u32"
        )]
        let index = predicate.index() as u32;
        self.visited += 1;
        if self.visited == REACHABILITY_CHECKPOINT_INTERVAL {
            self.lower_bound = index & mask;
        }
        index < self.lower_bound
    }
}

/// A segment can finish the evaluation or leave a single suffix for its caller to resolve.
#[derive(Debug, Clone, Copy, PartialEq, Eq, get_size2::GetSize)]
enum ReachabilitySegment {
    Complete(Truthiness),
    Continue {
        id: ScopedReachabilityConstraintId,
        mask: u32,
    },
}

impl ReachabilitySegment {
    fn resolve<'db>(mut self, db: &'db dyn Db, scope: ScopeId<'db>) -> Truthiness {
        loop {
            match self {
                Self::Complete(result) => return result,
                Self::Continue { id, mask } => {
                    self = evaluate_reachability_checkpoint(db, scope, id, mask);
                }
            }
        }
    }
}

/// Predicates from one use-def map. An inference region can share their outcomes between
/// reachability checks and narrowing projections that consult the same map.
#[derive(Clone, Copy)]
struct PredicateEvaluator<'a, 'db> {
    entries: &'a IndexSlice<ScopedPredicateId, Predicate<'db>>,
    cache: Option<&'a TruthinessCache>,
}

impl<'a, 'db> PredicateEvaluator<'a, 'db> {
    fn uncached(entries: &'a IndexSlice<ScopedPredicateId, Predicate<'db>>) -> Self {
        Self {
            entries,
            cache: None,
        }
    }

    fn evaluate(
        &self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        id: ScopedPredicateId,
    ) -> Truthiness {
        let evaluate = || analyze_single(db, env, &self.entries[id]);
        self.cache.map_or_else(evaluate, |cache| {
            cache.get_or_evaluate(id.index(), evaluate)
        })
    }
}

/// Walk a segment of a reachability decision diagram.
///
/// An inhabited predicate selects its true, false, or ambiguous branch. An uninhabited predicate
/// cannot select either boolean branch, so only paths that bypass it remain reachable. Such paths
/// occur in both its true and false branches: evaluate both and take the conjunction of their
/// reachability. A stack holds pending branches, and a set avoids evaluating shared suffixes twice.
/// Stop as soon as any required branch is unreachable.
fn evaluate_reachability_path<'db>(
    db: &'db dyn Db,
    scope: ScopeId<'db>,
    constraints: &ReachabilityConstraints,
    predicates: PredicateEvaluator<'_, 'db>,
    mut id: ScopedReachabilityConstraintId,
    mask: u32,
) -> ReachabilitySegment {
    let env = ProgramEnvironment::from_scope(scope);
    let mut boundary = CheckpointBoundary::default();
    let mut pending = SmallVec::<[(_, _); 2]>::new();
    let mut seen: Option<FxHashSet<ScopedReachabilityConstraintId>> = None;
    let mut result = Truthiness::AlwaysTrue;

    loop {
        let reachability = if seen.as_mut().is_some_and(|seen| !seen.insert(id)) {
            // Every visited suffix already contributes to the conjunction.
            Truthiness::AlwaysTrue
        } else if let Some(reachability) = terminal_reachability(id) {
            reachability
        } else {
            let node = constraints.get_interior_node(id);
            if boundary.crossed(node.atom(), mask) {
                // Widen the alignment eightfold at each checkpoint to keep the number of
                // lookups logarithmic. After ten shifts the mask is zero and the walk finishes
                // locally. This also bounds nested queries while combining uninhabited branches.
                let next = ReachabilitySegment::Continue {
                    id,
                    mask: mask << CHECKPOINT_MASK_SHIFT,
                };
                if pending.is_empty() && result.is_always_true() {
                    return next;
                }
                next.resolve(db, scope)
            } else {
                id = match predicates.evaluate(db, &env, node.atom()) {
                    Truthiness::AlwaysTrue => node.if_true(),
                    Truthiness::Ambiguous => node.if_ambiguous(),
                    Truthiness::AlwaysFalse => node.if_false(),
                    Truthiness::Uninhabited => {
                        // An uninhabited condition cannot take either branch. Retain only paths
                        // that bypass the condition, which are represented in both branches.
                        pending.push((node.if_false(), boundary));
                        seen.get_or_insert_with(FxHashSet::default);
                        node.if_true()
                    }
                };
                continue;
            }
        };

        result = result.and(reachability);
        if result.is_always_false() {
            return ReachabilitySegment::Complete(result);
        }
        let Some(next) = pending.pop() else {
            return ReachabilitySegment::Complete(result);
        };
        (id, boundary) = next;
    }
}

/// Caches a segment of a reachability decision diagram.
///
/// Returning a continuation keeps consecutive segments of a linear path independent during
/// both cold evaluation and Salsa validation after an edit.
#[salsa::tracked(
    returns(copy),
    cycle_initial = |_, _, _, _, _, _| ReachabilitySegment::Complete(Truthiness::Ambiguous),
    heap_size = get_size2::GetSize::get_heap_size
)]
fn evaluate_reachability_checkpoint<'db>(
    db: &'db dyn Db,
    scope: ScopeId<'db>,
    id: ScopedReachabilityConstraintId,
    mask: u32,
) -> ReachabilitySegment {
    let use_def = use_def_map(db, scope);
    let predicates = use_def.predicates();
    evaluate_reachability_path(
        db,
        scope,
        use_def.reachability_constraints(),
        PredicateEvaluator::uncached(predicates),
        id,
        mask,
    )
}

pub(crate) trait ReachabilityConstraintsExtension<'db> {
    /// Analyze the statically known reachability for a given constraint.
    fn evaluate(
        &self,
        db: &'db dyn Db,
        predicates: &IndexSlice<ScopedPredicateId, Predicate<'db>>,
        id: ScopedReachabilityConstraintId,
    ) -> Truthiness;
}

impl<'db> ReachabilityConstraintsExtension<'db> for ReachabilityConstraints {
    /// Analyze the statically known reachability for a given constraint.
    fn evaluate(
        &self,
        db: &'db dyn Db,
        predicates: &IndexSlice<ScopedPredicateId, Predicate<'db>>,
        id: ScopedReachabilityConstraintId,
    ) -> Truthiness {
        evaluate_reachability_constraint(db, self, predicates, id, None)
    }
}

pub(crate) fn narrow_type_by_constraint<'db>(
    db: &'db dyn Db,
    env: &ProgramEnvironment<'db>,
    evaluator: &NarrowingEvaluator<'_, 'db>,
    base_ty: Type<'db>,
    place: ScopedPlaceId,
) -> Type<'db> {
    let id = evaluator.constraint();
    match id {
        ScopedNarrowingConstraint::ALWAYS_TRUE => return base_ty,
        ScopedNarrowingConstraint::ALWAYS_FALSE => return Type::Never,
        _ => {}
    }

    NarrowingProjector::new(
        db,
        env,
        evaluator.narrowing_constraints(),
        evaluator.predicates(),
        evaluator.predicate_narrowing_targets(),
        place,
        base_ty,
    )
    .narrow(id, base_ty)
}

/// A checkpoint can change the number of alternatives by applying a
/// constraint before a union simplifies. When considering a reduction,
/// place checkpoints according to the number of guarded joins along paths
/// through the input for this place. Evaluate both outcomes of each test
/// on their shared input.
/// Use this result only if the following test can split enough pairs.
/// Otherwise keep the original narrowing order.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash, get_size2::GetSize, salsa::SalsaValue)]
enum NarrowingMode {
    Original,
    Materialized,
}

/// A later branch with the same guard can split each alternative again. Keep
/// the original paths until we know whether that happens. An ordinary read
/// can use the distinction between the paths, for example to resolve overloads.
#[derive(Clone, Copy, Debug, Eq, PartialEq, get_size2::GetSize, salsa::SalsaValue)]
enum Narrowed<'db> {
    Single(Type<'db>),
    Split(PendingSplit<'db>),
}

/// Both paths are plain types, so a checkpoint never retains nested splits.
#[salsa::interned(debug, heap_size=ruff_memory_usage::heap_size)]
struct PendingSplit<'db> {
    #[returns(copy)]
    split: ConditionalSplit<'db>,
    #[returns(copy)]
    branches: BranchTypes<'db>,
}

impl get_size2::GetSize for PendingSplit<'_> {}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash, get_size2::GetSize, salsa::SalsaValue)]
struct BranchTypes<'db> {
    positive: Type<'db>,
    bypass: Type<'db>,
    negative: Type<'db>,
}

impl<'db> BranchTypes<'db> {
    fn union(self, db: &'db dyn Db, env: &ProgramEnvironment<'db>) -> Type<'db> {
        let positive_or_bypass = UnionType::from_two_elements(db, env, self.positive, self.bypass);
        UnionType::from_two_elements(db, env, positive_or_bypass, self.negative)
    }

    /// In a conditional split, exactly one of the two conditional edges is live.
    fn tested(self) -> Type<'db> {
        if self.positive.is_never() {
            self.negative
        } else {
            self.positive
        }
    }
}

/// Cache both successful and failed attempts to reduce a split. Both paths
/// through the following test ask for the same reduction.
#[salsa::tracked(
    returns(copy),
    cycle_result=|_, _, _, _, _| None,
    heap_size=ruff_memory_usage::heap_size,
)]
fn reduce_split<'db>(
    db: &'db dyn Db,
    pending: PendingSplit<'db>,
    program: crate::Program<'db>,
    next_test: Type<'db>,
) -> Option<Type<'db>> {
    let env = ProgramEnvironment::from_program(program);
    let branches = pending.branches(db);
    pending
        .split(db)
        .join(db, &env, branches.tested(), branches.bypass, next_test)
}

impl<'db> Narrowed<'db> {
    fn reduced_type(
        self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        next: ConditionalSplit<'db>,
    ) -> Option<Type<'db>> {
        let Self::Split(pending) = self else {
            return None;
        };
        let test = pending.split(db).repeated_test(next)?;
        let branches = pending.branches(db);
        if !ConditionalSplit::is_wide(db, branches.bypass)
            || !ConditionalSplit::is_wide(db, branches.tested())
        {
            return None;
        }
        reduce_split(db, pending, env.program(db), test)
    }

    fn into_type(self, db: &'db dyn Db, env: &ProgramEnvironment<'db>) -> Type<'db> {
        match self {
            Self::Single(ty) => ty,
            Self::Split(pending) => pending.branches(db).union(db, env),
        }
    }

    fn apply(
        self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        later: Option<NarrowingConstraint<'db>>,
    ) -> Self {
        let Some(later) = later else { return self };
        Self::Single(
            NarrowingConstraint::intersection(self.into_type(db, env))
                .merge_constraint_and(later)
                .evaluate_constraint_type(db, env),
        )
    }
}

/// Identifier for a node in a projected narrowing graph.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
struct ProjectedNarrowingNodeId(usize);

impl ProjectedNarrowingNodeId {
    /// Terminal node for paths that remain reachable.
    const ALWAYS_TRUE: Self = Self(usize::MAX);
    /// Terminal node for paths that are statically unreachable.
    const ALWAYS_FALSE: Self = Self(usize::MAX - 1);

    fn is_terminal(self) -> bool {
        self == Self::ALWAYS_TRUE || self == Self::ALWAYS_FALSE
    }
}

/// Interior node in a projected narrowing graph.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
struct ProjectedNarrowingNode {
    atom: ScopedPredicateId,
    if_true: ProjectedNarrowingNodeId,
    if_uncertain: ProjectedNarrowingNodeId,
    if_false: ProjectedNarrowingNodeId,
}

impl ProjectedNarrowingNode {
    /// The only live conditional branch and the polarity needed to take it.
    /// The unconditional edge is handled separately.
    fn single_branch(self) -> Option<(ProjectedNarrowingNodeId, bool)> {
        type Id = ProjectedNarrowingNodeId;
        match (self.if_true, self.if_false) {
            (branch, Id::ALWAYS_FALSE) if !branch.is_terminal() => Some((branch, true)),
            (Id::ALWAYS_FALSE, branch) if !branch.is_terminal() => Some((branch, false)),
            _ => None,
        }
    }
}

/// A projected predicate or a suffix whose projection can be deferred until it is needed.
#[derive(Clone, Copy, Debug)]
enum ProjectedNarrowingEntry<'db> {
    Predicate(ProjectedNarrowingNode),
    /// A nonterminal suffix. Constant suffixes use the graph's existing terminal IDs instead.
    Checkpoint {
        constraint: ScopedNarrowingConstraint,
        ty: Narrowed<'db>,
    },
}

/// Original constraint from which a guarded join was projected.
#[derive(Clone, Copy)]
struct GuardedSource<'db> {
    scope: ScopeId<'db>,
    place: ScopedPlaceId,
    constraint: ScopedNarrowingConstraint,
}

/// Narrowing graph containing only predicates that can narrow one place.
#[derive(Default)]
struct ProjectedNarrowingGraph<'db> {
    nodes: Vec<ProjectedNarrowingEntry<'db>>,
    referenced: Vec<bool>,
    joins: Vec<bool>,
    guarded_sources: FxHashMap<ProjectedNarrowingNodeId, GuardedSource<'db>>,
    node_cache: FxHashMap<ProjectedNarrowingNode, ProjectedNarrowingNodeId>,
    or_cache:
        FxHashMap<(ProjectedNarrowingNodeId, ProjectedNarrowingNodeId), ProjectedNarrowingNodeId>,
    predicate_constraints_cache: FxHashMap<
        ScopedPredicateId,
        (
            Option<NarrowingConstraint<'db>>,
            Option<NarrowingConstraint<'db>>,
        ),
    >,
}

impl<'db> ProjectedNarrowingGraph<'db> {
    /// Returns an interior projected node by ID.
    fn node(&self, id: ProjectedNarrowingNodeId) -> ProjectedNarrowingEntry<'db> {
        self.nodes[id.0]
    }

    /// Marks a projected node as shared once multiple paths or binding roots reach it.
    fn record_reference(&mut self, id: ProjectedNarrowingNodeId) {
        if !id.is_terminal() && std::mem::replace(&mut self.referenced[id.0], true) {
            self.joins[id.0] = true;
        }
    }
}

/// A cached type together with the shape of its canonical projected graph.
///
/// Joins need to recognize an unconstrained suffix before applying `TypeGuard` replacement.
/// Similarly, an unreachable graph must be eliminated before a later predicate can replace `Never`.
#[derive(Clone, Copy, Debug, Eq, PartialEq, get_size2::GetSize, salsa::SalsaValue)]
enum ProjectedNarrowingCheckpoint<'db> {
    Unreachable,
    Unconstrained,
    Narrowed {
        ty: Narrowed<'db>,
        /// The projected root may be an inner guard, or a join synthesized by
        /// combining paths when a predicate can't narrow this place.
        guarded_source: Option<ScopedNarrowingConstraint>,
    },
}

impl<'db> ProjectedNarrowingCheckpoint<'db> {
    fn narrowed(self, base_ty: Type<'db>) -> Narrowed<'db> {
        match self {
            Self::Unreachable => Narrowed::Single(Type::Never),
            Self::Unconstrained => Narrowed::Single(base_ty),
            Self::Narrowed { ty, .. } => ty,
        }
    }
}

/// A guarded source needs a bypass and a nonterminal conditional path.
fn possible_guarded_source(
    node: &NarrowingNode,
    targets: &[(ScopedPredicateId, ScopedPlaceId)],
) -> bool {
    !node.if_uncertain.is_terminal()
        && (!node.if_true.is_terminal() || !node.if_false.is_terminal())
        && targets
            .binary_search_by_key(&node.atom, |&(id, _)| id)
            .is_ok()
}

/// Count possible guarded sources on the longest path in this constraint.
/// We only place materialized checkpoints on these sources. A run of filters
/// can then be discarded by a later replacement without being evaluated separately.
#[salsa::tracked(returns(copy))]
fn guarded_source_depth<'db>(
    db: &'db dyn Db,
    scope: ScopeId<'db>,
    place: ScopedPlaceId,
    root: ScopedNarrowingConstraint,
    group_bits: u32,
) -> usize {
    let use_def = use_def_map(db, scope);
    let evaluator = use_def.narrowing_evaluator(root);
    let constraints = evaluator.narrowing_constraints();
    let targets = evaluator.predicate_narrowing_targets().for_place(place);
    let Some(&(first_target, _)) = targets.first() else {
        return 0;
    };
    let root_atom = constraints.get_interior_node(root).atom.index();
    let mut pending = vec![root];
    let mut depths = FxHashMap::default();
    depths.insert(ScopedNarrowingConstraint::ALWAYS_FALSE, 0);
    depths.insert(ScopedNarrowingConstraint::ALWAYS_TRUE, 0);

    while let Some(id) = pending.pop() {
        if depths.contains_key(&id) {
            continue;
        }
        let node = constraints.get_interior_node(id);
        if node.atom < first_target {
            depths.insert(id, 0);
            continue;
        }

        // Cache the depth when crossing into an earlier group of predicate IDs.
        // Each nested query at least doubles the group size, so even the first
        // walk needs logarithmically many stack frames. Grouping only controls
        // sharing. The returned depth depends solely on the input graph.
        let is_source = possible_guarded_source(node, targets);
        if is_source
            && let Some(bit) = (root_atom ^ node.atom.index()).checked_ilog2()
            && bit >= group_bits
        {
            depths.insert(id, guarded_source_depth(db, scope, place, id, bit + 1));
            continue;
        }

        let children = [node.if_true, node.if_uncertain, node.if_false];
        let [Some(positive), Some(bypass), Some(negative)] =
            children.map(|id| depths.get(&id).copied())
        else {
            pending.push(id);
            pending.extend(
                children
                    .into_iter()
                    .filter(|child| !depths.contains_key(child)),
            );
            continue;
        };
        let child_depth = positive.max(bypass).max(negative);
        depths.insert(id, child_depth + usize::from(is_source));
    }
    depths[&root]
}

/// Evaluates a stable suffix with the canonical projected-graph evaluator.
///
/// The root is projected directly to avoid querying its own checkpoint. Descendant checkpoints
/// contribute their cached types and terminal shape. Nonterminal suffixes are expanded locally only
/// when simplifying a join requires their predicates.
#[salsa::tracked(
    returns(copy),
    cycle_initial = |_, id, _, _, _, _, _, _| ProjectedNarrowingCheckpoint::Narrowed {
        ty: Narrowed::Single(Type::divergent(id)),
        guarded_source: None,
    },
    cycle_fn = |db: &'db dyn Db, cycle, previous: &ProjectedNarrowingCheckpoint<'db>, result: ProjectedNarrowingCheckpoint<'db>, scope: ScopeId<'db>, _, _, base_ty, _| {
        match result {
            ProjectedNarrowingCheckpoint::Narrowed { ty, .. } => {
                let env = ProgramEnvironment::from_scope(scope);
                let ty = ty.into_type(db, &env).cycle_normalized(db, &env, previous.narrowed(base_ty).into_type(db, &env), cycle);
                ProjectedNarrowingCheckpoint::Narrowed {
                    ty: Narrowed::Single(ty),
                    guarded_source: None,
                }
            }
            _ => result,
        }
    },
    heap_size = get_size2::GetSize::get_heap_size
)]
fn evaluate_projected_narrowing_checkpoint<'db>(
    db: &'db dyn Db,
    scope: ScopeId<'db>,
    place: ScopedPlaceId,
    constraint: ScopedNarrowingConstraint,
    base_ty: Type<'db>,
    mode: NarrowingMode,
) -> ProjectedNarrowingCheckpoint<'db> {
    let env = ProgramEnvironment::from_scope(scope);
    let use_def = use_def_map(db, scope);
    let evaluator = use_def.narrowing_evaluator(constraint);
    let mut projector = NarrowingProjector::new(
        db,
        &env,
        evaluator.narrowing_constraints(),
        use_def.predicates(),
        evaluator.predicate_narrowing_targets(),
        place,
        base_ty,
    );
    projector.mode = mode;
    if mode == NarrowingMode::Materialized {
        // Each nested query advances to a more widely spaced checkpoint.
        let atom = projector.constraints.get_interior_node(constraint).atom;
        projector.root_level = projector.checkpoint_level(constraint, atom).unwrap_or(0);
    }
    let root = projector.project(constraint, false);
    match root {
        ProjectedNarrowingNodeId::ALWAYS_FALSE => ProjectedNarrowingCheckpoint::Unreachable,
        ProjectedNarrowingNodeId::ALWAYS_TRUE => ProjectedNarrowingCheckpoint::Unconstrained,
        _ => ProjectedNarrowingCheckpoint::Narrowed {
            ty: projector.narrow_projected(root, base_ty),
            guarded_source: projector
                .graph
                .guarded_sources
                .get(&root)
                .map(|source| source.constraint),
        },
    }
}

type ProjectionCache = FxHashMap<ScopedNarrowingConstraint, ProjectedNarrowingNodeId>;

enum ProjectionAction<'a> {
    Visit(ScopedNarrowingConstraint),
    VisitBranches(ScopedNarrowingConstraint, &'a NarrowingNode),
    FinishNonTerminal {
        id: ScopedNarrowingConstraint,
        branch: ScopedNarrowingConstraint,
        bypass: ScopedNarrowingConstraint,
    },
    FinishPredicate(ScopedNarrowingConstraint, &'a NarrowingNode),
    MarkJoin(ScopedNarrowingConstraint),
}

/// Narrows bindings of one place while reusing their shared constraint suffixes.
pub(crate) struct NarrowingProjector<'a, 'db> {
    db: &'db dyn Db,
    env: &'a ProgramEnvironment<'db>,
    constraints: &'a NarrowingConstraints,
    predicates: PredicateEvaluator<'a, 'db>,
    narrowing_predicates: &'a [(ScopedPredicateId, ScopedPlaceId)],
    place: ScopedPlaceId,
    base_ty: Type<'db>,
    mode: NarrowingMode,
    root_level: u32,
    /// Checkpoint entries retain narrowed types, so projections are specific to the binding type.
    project_cache: ProjectionCache,
    other_projections: FxHashMap<Type<'db>, ProjectionCache>,
    graph: ProjectedNarrowingGraph<'db>,
    narrowed_cache: FxHashMap<(ProjectedNarrowingNodeId, Type<'db>), Narrowed<'db>>,
}

impl<'a, 'db> NarrowingProjector<'a, 'db> {
    /// Creates a projector for narrowing `place`.
    pub(crate) fn new(
        db: &'db dyn Db,
        env: &'a ProgramEnvironment<'db>,
        constraints: &'a NarrowingConstraints,
        predicates: &'a IndexSlice<ScopedPredicateId, Predicate<'db>>,
        predicate_narrowing_targets: &'a PredicateNarrowingTargets,
        place: ScopedPlaceId,
        base_ty: Type<'db>,
    ) -> Self {
        Self {
            db,
            env,
            constraints,
            predicates: PredicateEvaluator::uncached(predicates),
            narrowing_predicates: predicate_narrowing_targets.for_place(place),
            place,
            base_ty,
            mode: NarrowingMode::Original,
            root_level: 0,
            project_cache: ProjectionCache::default(),
            other_projections: FxHashMap::default(),
            graph: ProjectedNarrowingGraph::default(),
            narrowed_cache: FxHashMap::default(),
        }
    }

    pub(crate) fn with_reachability_cache(
        mut self,
        cache: Option<&'a ReachabilityEvaluationCache<'db>>,
        constraints: &ReachabilityConstraints,
    ) -> Self {
        self.predicates.cache = cache
            .filter(|cache| cache.primary_constraints == std::ptr::from_ref(constraints).addr())
            .map(|cache| &cache.primary_predicates);
        self
    }

    /// Narrows a binding while reusing projections and shared suffixes from earlier bindings.
    pub(crate) fn narrow(
        &mut self,
        constraint: ScopedNarrowingConstraint,
        base_ty: Type<'db>,
    ) -> Type<'db> {
        match constraint {
            ScopedNarrowingConstraint::ALWAYS_TRUE => return base_ty,
            ScopedNarrowingConstraint::ALWAYS_FALSE => return Type::Never,
            _ => {}
        }

        // Reachability gates can mention predicates that do not narrow this place.
        // Avoid evaluating unrelated expressions, which can introduce inference cycles.
        if self.narrowing_predicates.is_empty() {
            return base_ty;
        }

        // Keep the current type out of the key for every visited node. Only places with
        // bindings of different types need more than one projection table.
        if self.base_ty != base_ty {
            let next = self.other_projections.remove(&base_ty).unwrap_or_default();
            let previous = std::mem::replace(&mut self.project_cache, next);
            self.other_projections.insert(self.base_ty, previous);
            self.base_ty = base_ty;
        }

        let root = self.project(constraint, true);
        self.narrow_projected(root, base_ty)
            .into_type(self.db, self.env)
    }

    /// Narrows a projected constraint while reusing suffix results for its original binding type.
    ///
    /// Registering each root lets the graph recognize shared joins incrementally.
    fn narrow_projected(
        &mut self,
        root: ProjectedNarrowingNodeId,
        base_ty: Type<'db>,
    ) -> Narrowed<'db> {
        if root == ProjectedNarrowingNodeId::ALWAYS_TRUE {
            return Narrowed::Single(base_ty);
        }
        if root == ProjectedNarrowingNodeId::ALWAYS_FALSE {
            return Narrowed::Single(Type::Never);
        }
        self.graph.record_reference(root);

        let mode = self.mode;
        ProjectedNarrowingContext {
            db: self.db,
            env: self.env,
            base_ty,
            graph: &self.graph,
            project_cache: &self.project_cache,
            join_cache: &mut self.narrowed_cache,
        }
        .narrow_join(root, mode)
    }

    /// Returns whether the predicate can narrow the place being projected.
    fn can_narrow(&self, predicate: ScopedPredicateId) -> bool {
        self.narrowing_predicates
            .binary_search_by_key(&predicate, |&(id, _)| id)
            .is_ok()
    }

    fn checkpoint_level(
        &self,
        constraint: ScopedNarrowingConstraint,
        atom: ScopedPredicateId,
    ) -> Option<u32> {
        if self.mode == NarrowingMode::Materialized {
            // Predicate IDs decrease on every path.
            let (first_possible, _) = *self
                .narrowing_predicates
                .get(NARROWING_EVALUATION_CHECKPOINT_INTERVAL - 1)?;
            if atom < first_possible
                || !possible_guarded_source(
                    self.constraints.get_interior_node(constraint),
                    self.narrowing_predicates,
                )
            {
                return None;
            }
            let depth = guarded_source_depth(
                self.db,
                predicate_scope(self.db, &self.predicates.entries[atom]),
                self.place,
                constraint,
                NARROWING_EVALUATION_CHECKPOINT_INTERVAL.ilog2(),
            );
            return narrowing_checkpoint_level(depth - 1);
        }
        let level = narrowing_checkpoint_level(atom.index())?;
        (self.can_narrow(atom)
            || matches!(
                self.predicates.entries[atom].node,
                PredicateNode::ContextManagerSuppresses { .. }
                    | PredicateNode::FinallyNormalPathImpossible { .. }
            ))
        .then_some(level)
    }

    fn record_guarded_source(
        &mut self,
        id: ProjectedNarrowingNodeId,
        atom: ScopedPredicateId,
        constraint: ScopedNarrowingConstraint,
    ) {
        if self.mode == NarrowingMode::Materialized || id.is_terminal() {
            return;
        }
        if let ProjectedNarrowingEntry::Predicate(node) = self.graph.node(id)
            && node.atom == atom
            && !node.if_uncertain.is_terminal()
            && node.single_branch().is_some()
        {
            self.graph
                .guarded_sources
                .entry(id)
                .or_insert_with(|| GuardedSource {
                    scope: predicate_scope(self.db, &self.predicates.entries[atom]),
                    place: self.place,
                    constraint,
                });
        }
    }

    /// Returns the cached positive and negative narrowing constraints for a predicate.
    fn predicate_constraints(
        &mut self,
        predicate_id: ScopedPredicateId,
    ) -> (
        Option<NarrowingConstraint<'db>>,
        Option<NarrowingConstraint<'db>>,
    ) {
        if !self.can_narrow(predicate_id) {
            return (None, None);
        }

        let db = self.db;
        if let Some(cached) = self.graph.predicate_constraints_cache.get(&predicate_id) {
            return cached.clone();
        }

        let constraints =
            infer_narrowing_constraints(db, self.predicates.entries[predicate_id], self.place);
        self.graph
            .predicate_constraints_cache
            .insert(predicate_id, constraints.clone());
        constraints
    }

    /// Interns a projected node, collapsing nodes with identical branches.
    fn add_node(&mut self, node: ProjectedNarrowingNode) -> ProjectedNarrowingNodeId {
        if node.if_uncertain == ProjectedNarrowingNodeId::ALWAYS_TRUE {
            return ProjectedNarrowingNodeId::ALWAYS_TRUE;
        }
        if node.if_true == node.if_false && node.if_true == node.if_uncertain {
            return node.if_true;
        }

        // Find and absorb cofactors if we can. (See `ty_python_core::narrowing_constraints` for
        // more details.)
        // `if_uncertain` contributes to both cofactors. If either cofactor is already true,
        // then the remaining cofactor can be lifted into `if_uncertain`, avoiding shapes like
        // `A or (not A and B)`.
        let when_true = self.or(node.if_true, node.if_uncertain);
        let when_false = self.or(node.if_false, node.if_uncertain);
        if when_true == when_false {
            return when_true;
        }
        if when_true == ProjectedNarrowingNodeId::ALWAYS_TRUE
            && !(node.if_true == ProjectedNarrowingNodeId::ALWAYS_TRUE
                && node.if_false == ProjectedNarrowingNodeId::ALWAYS_FALSE)
        {
            return self.add_node(ProjectedNarrowingNode {
                atom: node.atom,
                if_true: ProjectedNarrowingNodeId::ALWAYS_TRUE,
                if_uncertain: when_false,
                if_false: ProjectedNarrowingNodeId::ALWAYS_FALSE,
            });
        }
        if when_false == ProjectedNarrowingNodeId::ALWAYS_TRUE
            && !(node.if_true == ProjectedNarrowingNodeId::ALWAYS_FALSE
                && node.if_false == ProjectedNarrowingNodeId::ALWAYS_TRUE)
        {
            return self.add_node(ProjectedNarrowingNode {
                atom: node.atom,
                if_true: ProjectedNarrowingNodeId::ALWAYS_FALSE,
                if_uncertain: when_true,
                if_false: ProjectedNarrowingNodeId::ALWAYS_TRUE,
            });
        }

        if let Some(cached) = self.graph.node_cache.get(&node) {
            return *cached;
        }

        let id = ProjectedNarrowingNodeId(self.graph.nodes.len());
        self.graph
            .nodes
            .push(ProjectedNarrowingEntry::Predicate(node));
        self.graph.referenced.push(false);
        self.graph.joins.push(false);
        self.graph.node_cache.insert(node, id);

        for next in [node.if_true, node.if_uncertain, node.if_false] {
            self.graph.record_reference(next);
        }

        id
    }

    /// Combines two paths without copying one path into both outcomes of the other's predicate.
    fn or(
        &mut self,
        left: ProjectedNarrowingNodeId,
        right: ProjectedNarrowingNodeId,
    ) -> ProjectedNarrowingNodeId {
        if left == right || left == ProjectedNarrowingNodeId::ALWAYS_TRUE {
            return left;
        }
        if right == ProjectedNarrowingNodeId::ALWAYS_TRUE {
            return right;
        }
        if left == ProjectedNarrowingNodeId::ALWAYS_FALSE {
            return right;
        }
        if right == ProjectedNarrowingNodeId::ALWAYS_FALSE {
            return left;
        }

        let key = if left.0 <= right.0 {
            (left, right)
        } else {
            (right, left)
        };
        if let Some(cached) = self.graph.or_cache.get(&key) {
            return *cached;
        }

        let (left_node, right_node) = match (self.graph.node(left), self.graph.node(right)) {
            (ProjectedNarrowingEntry::Checkpoint { constraint, .. }, _) => {
                let expanded = self.expand_checkpoint(left, constraint);
                return self.or(expanded, right);
            }
            (_, ProjectedNarrowingEntry::Checkpoint { constraint, .. }) => {
                let expanded = self.expand_checkpoint(right, constraint);
                return self.or(left, expanded);
            }
            (
                ProjectedNarrowingEntry::Predicate(left),
                ProjectedNarrowingEntry::Predicate(right),
            ) => (left, right),
        };
        let result = match left_node.atom.cmp(&right_node.atom).reverse() {
            std::cmp::Ordering::Equal => {
                let if_true = self.or(left_node.if_true, right_node.if_true);
                let if_uncertain = self.or(left_node.if_uncertain, right_node.if_uncertain);
                let if_false = self.or(left_node.if_false, right_node.if_false);
                self.add_node(ProjectedNarrowingNode {
                    atom: left_node.atom,
                    if_true,
                    if_uncertain,
                    if_false,
                })
            }
            std::cmp::Ordering::Less => {
                let if_uncertain = self.or(left_node.if_uncertain, right);
                self.add_node(ProjectedNarrowingNode {
                    atom: left_node.atom,
                    if_true: left_node.if_true,
                    if_uncertain,
                    if_false: left_node.if_false,
                })
            }
            std::cmp::Ordering::Greater => {
                let if_uncertain = self.or(left, right_node.if_uncertain);
                self.add_node(ProjectedNarrowingNode {
                    atom: right_node.atom,
                    if_true: right_node.if_true,
                    if_uncertain,
                    if_false: right_node.if_false,
                })
            }
        };

        self.graph.or_cache.insert(key, result);
        result
    }

    /// Expands a deferred suffix when canonicalizing a join requires its predicates.
    ///
    /// Keeping checkpoints opaque during evaluation avoids repeated work. During projection,
    /// however, inspecting their predicates lets complementary branches cancel before `TypeGuard`
    /// replacement or ordinary narrowing is applied.
    fn expand_checkpoint(
        &mut self,
        id: ProjectedNarrowingNodeId,
        constraint: ScopedNarrowingConstraint,
    ) -> ProjectedNarrowingNodeId {
        if let Some(cached) = self.project_cache.get(&constraint).copied()
            && cached != id
        {
            return cached;
        }
        self.project_cache.remove(&constraint);
        self.project(constraint, false)
    }

    /// Projects one constraint node into the graph for this place.
    fn project(
        &mut self,
        root: ScopedNarrowingConstraint,
        use_root_checkpoint: bool,
    ) -> ProjectedNarrowingNodeId {
        let mut actions = SmallVec::new();
        actions.push(ProjectionAction::Visit(root));

        while let Some((id, scope)) =
            self.project_until_checkpoint(root, use_root_checkpoint, &mut actions)
        {
            let checkpoint = evaluate_projected_narrowing_checkpoint(
                self.db,
                scope,
                self.place,
                id,
                self.base_ty,
                self.mode,
            );
            let projected = match checkpoint {
                ProjectedNarrowingCheckpoint::Unreachable => ProjectedNarrowingNodeId::ALWAYS_FALSE,
                ProjectedNarrowingCheckpoint::Unconstrained => {
                    ProjectedNarrowingNodeId::ALWAYS_TRUE
                }
                ProjectedNarrowingCheckpoint::Narrowed { ty, guarded_source } => {
                    let projected = ProjectedNarrowingNodeId(self.graph.nodes.len());
                    self.graph
                        .nodes
                        .push(ProjectedNarrowingEntry::Checkpoint { constraint: id, ty });
                    self.graph.referenced.push(false);
                    self.graph.joins.push(false);
                    if let Some(constraint) = guarded_source {
                        self.graph.guarded_sources.insert(
                            projected,
                            GuardedSource {
                                scope,
                                place: self.place,
                                constraint,
                            },
                        );
                    }
                    projected
                }
            };
            self.project_cache.insert(id, projected);
        }

        self.projected_node(root)
    }

    /// Runs the worklist up to the next query. Keep the projection temporaries
    /// off the stack while a cold checkpoint projects its suffix.
    #[inline(never)]
    fn project_until_checkpoint(
        &mut self,
        root: ScopedNarrowingConstraint,
        use_root_checkpoint: bool,
        actions: &mut SmallVec<[ProjectionAction<'a>; 8]>,
    ) -> Option<(ScopedNarrowingConstraint, ScopeId<'db>)> {
        use ProjectionAction as Action;

        while let Some(action) = actions.pop() {
            match action {
                Action::Visit(id) => {
                    if id.is_terminal() || self.project_cache.contains_key(&id) {
                        continue;
                    }

                    let node = self.constraints.get_interior_node(id);
                    let predicate = self.predicates.entries[node.atom];
                    let level = self
                        .checkpoint_level(id, node.atom)
                        .filter(|_| id != root || use_root_checkpoint);
                    if level.is_some_and(|level| level <= self.root_level) {
                        // Preserve the narrowing order of this boundary while
                        // evaluating the suffix on the local worklist.
                        actions.push(Action::MarkJoin(id));
                    } else if level.is_some() {
                        return Some((id, predicate_scope(self.db, &predicate)));
                    }
                    actions.push(Action::VisitBranches(id, node));
                    actions.push(Action::Visit(node.if_uncertain));
                }
                Action::MarkJoin(id) => {
                    let projected = self.projected_node(id);
                    if !projected.is_terminal() {
                        self.graph.joins[projected.0] = true;
                    }
                }
                Action::VisitBranches(id, node) => {
                    // This path bypasses the predicate. If it admits every value, the
                    // conditional paths cannot narrow this place.
                    if self.projected_node(node.if_uncertain)
                        == ProjectedNarrowingNodeId::ALWAYS_TRUE
                    {
                        self.project_cache
                            .insert(id, ProjectedNarrowingNodeId::ALWAYS_TRUE);
                        continue;
                    }
                    let predicate = self.predicates.entries[node.atom];
                    if !matches!(
                        predicate.node,
                        PredicateNode::IsNonTerminalCall(_)
                            | PredicateNode::ContextManagerSuppresses { .. }
                            | PredicateNode::FinallyNormalPathImpossible { .. }
                    ) {
                        actions.push(Action::FinishPredicate(id, node));
                        actions.push(Action::Visit(node.if_false));
                        actions.push(Action::Visit(node.if_true));
                        continue;
                    }
                    let branch = match self.predicates.evaluate(self.db, self.env, node.atom) {
                        Truthiness::AlwaysTrue => node.if_true,
                        Truthiness::AlwaysFalse => node.if_false,
                        Truthiness::Uninhabited => ScopedNarrowingConstraint::ALWAYS_FALSE,
                        Truthiness::Ambiguous => {
                            unreachable!(
                                "statically decidable predicates should never be Ambiguous"
                            )
                        }
                    };

                    actions.push(Action::FinishNonTerminal {
                        id,
                        branch,
                        bypass: node.if_uncertain,
                    });
                    actions.push(Action::Visit(branch));
                }
                Action::FinishNonTerminal { id, branch, bypass } => {
                    let branch = self.projected_node(branch);
                    let if_uncertain = self.projected_node(bypass);
                    let projected = self.or(branch, if_uncertain);
                    self.project_cache.insert(id, projected);
                }
                Action::FinishPredicate(id, node) => {
                    let if_true = self.projected_node(node.if_true);
                    let if_uncertain = self.projected_node(node.if_uncertain);
                    let if_false = self.projected_node(node.if_false);
                    // If the bypass already covers both conditional branches, their
                    // predicate cannot affect the projection.
                    if [if_true, if_false].into_iter().all(|branch| {
                        branch == ProjectedNarrowingNodeId::ALWAYS_FALSE || branch == if_uncertain
                    }) {
                        self.project_cache.insert(id, if_uncertain);
                        continue;
                    }
                    let (pos_constraint, neg_constraint) = self.predicate_constraints(node.atom);

                    let projected = if pos_constraint.is_none() && neg_constraint.is_none() {
                        // This node represents `if_uncertain || (P && if_true) || (!P && if_false)`.
                        // Since the predicate `P` cannot narrow this place, remove it while retaining only branches that `P` can take.
                        // Including a statically unreachable branch could erase narrowing from the reachable branch.
                        match self.predicates.evaluate(self.db, self.env, node.atom) {
                            Truthiness::AlwaysTrue => self.or(if_true, if_uncertain),
                            Truthiness::AlwaysFalse => self.or(if_false, if_uncertain),
                            Truthiness::Ambiguous => {
                                let either = self.or(if_true, if_false);
                                self.or(either, if_uncertain)
                            }
                            Truthiness::Uninhabited => if_uncertain,
                        }
                    } else {
                        let projected = ProjectedNarrowingNode {
                            atom: node.atom,
                            if_true,
                            if_uncertain,
                            if_false,
                        };
                        let projected = self.add_node(projected);
                        self.record_guarded_source(projected, node.atom, id);
                        projected
                    };
                    self.project_cache.insert(id, projected);
                }
            }
        }

        None
    }

    fn projected_node(&self, id: ScopedNarrowingConstraint) -> ProjectedNarrowingNodeId {
        match id {
            ScopedNarrowingConstraint::ALWAYS_TRUE => ProjectedNarrowingNodeId::ALWAYS_TRUE,
            ScopedNarrowingConstraint::ALWAYS_FALSE => ProjectedNarrowingNodeId::ALWAYS_FALSE,
            _ => self.project_cache[&id],
        }
    }
}

/// Evaluates narrowed types over a projected narrowing graph.
struct ProjectedNarrowingContext<'a, 'db> {
    db: &'db dyn Db,
    env: &'a ProgramEnvironment<'db>,
    base_ty: Type<'db>,
    graph: &'a ProjectedNarrowingGraph<'db>,
    project_cache: &'a ProjectionCache,
    /// Caches each shared suffix for the binding type being narrowed.
    join_cache: &'a mut FxHashMap<(ProjectedNarrowingNodeId, Type<'db>), Narrowed<'db>>,
}

impl<'db> ProjectedNarrowingContext<'_, 'db> {
    fn is_join(&self, id: ProjectedNarrowingNodeId) -> bool {
        !id.is_terminal() && self.graph.joins[id.0]
    }

    /// Combining the two branches in `add_node` already opened any checkpoints
    /// hiding the test. Inspect those predicates without evaluating their common input.
    fn branch_predicate(&self, id: ProjectedNarrowingNodeId) -> Option<ProjectedNarrowingNode> {
        let mut entry = self.graph.node(id);
        if let ProjectedNarrowingEntry::Checkpoint { constraint, .. } = entry {
            let expanded = *self.project_cache.get(&constraint)?;
            if expanded.is_terminal() {
                return None;
            }
            entry = self.graph.node(expanded);
        }
        match entry {
            ProjectedNarrowingEntry::Predicate(node) => Some(node),
            ProjectedNarrowingEntry::Checkpoint { .. } => None,
        }
    }

    /// Look for two paths from the same input. One outcome of a test reaches
    /// the join directly. The other must satisfy the guard.
    fn conditional_split(&self, node: ProjectedNarrowingNode) -> Option<ConditionalSplit<'db>> {
        if node.if_uncertain.is_terminal() {
            return None;
        }
        let (branch, when_true) = node.single_branch()?;
        let (positive, negative) = self.graph.predicate_constraints_cache.get(&node.atom)?;
        let guard = if when_true { positive } else { negative }
            .as_ref()?
            .intersection_target()?;
        let tested = self.branch_predicate(branch)?;
        let bypass = self.branch_predicate(node.if_uncertain)?;
        if tested.atom != bypass.atom
            || tested.if_uncertain != ProjectedNarrowingNodeId::ALWAYS_FALSE
            || bypass.if_uncertain != ProjectedNarrowingNodeId::ALWAYS_FALSE
            || tested.if_true != bypass.if_false
            || tested.if_false != bypass.if_true
        {
            return None;
        }
        let (_, test_positive) = tested.single_branch()?;
        let (positive, negative) = self.graph.predicate_constraints_cache.get(&tested.atom)?;
        let (tested, bypass) = if test_positive {
            (positive, negative)
        } else {
            (negative, positive)
        };
        ConditionalSplit::new(self.db, tested.as_ref()?, bypass.as_ref()?, guard)
    }

    /// Check the input's shape before evaluating it. A checkpoint on a test
    /// already holds its narrowed type, so visiting its input independently
    /// would repeat work when the preceding guard differs.
    fn repeated_guard_source(
        &self,
        input: ProjectedNarrowingNodeId,
        next: ConditionalSplit<'db>,
    ) -> Option<GuardedSource<'db>> {
        // Projection can synthesize a join with no corresponding source
        // constraint. Keep the ordinary evaluation order for that input.
        let source = self.graph.guarded_sources.get(&input)?;
        let previous = match self.graph.node(input) {
            ProjectedNarrowingEntry::Predicate(node) => self.conditional_split(node),
            ProjectedNarrowingEntry::Checkpoint {
                ty: Narrowed::Split(pending),
                ..
            } => Some(pending.split(self.db)),
            ProjectedNarrowingEntry::Checkpoint { .. } => None,
        };
        previous?.repeated_test(next)?;
        Some(*source)
    }

    /// Evaluate a projected graph and cache its shared suffixes. Different uses
    /// of the same suffix can have different splits, or need the full type for a read.
    fn narrow_join(
        &mut self,
        root: ProjectedNarrowingNodeId,
        mode: NarrowingMode,
    ) -> Narrowed<'db> {
        // Walk the true, unconditional and false paths in order. Each frame
        // records how to use the result of the path we are about to visit.
        enum Resume<'db> {
            TryReducedInput {
                branch: ProjectedNarrowingNodeId,
                test: ScopedPredicateId,
                when_true: bool,
                accumulated: Option<NarrowingConstraint<'db>>,
                next: ConditionalSplit<'db>,
            },
            CacheSuffix {
                id: ProjectedNarrowingNodeId,
                accumulated: Option<NarrowingConstraint<'db>>,
            },
            VisitBypass {
                split: Option<ConditionalSplit<'db>>,
                node: ProjectedNarrowingNode,
                accumulated: Option<NarrowingConstraint<'db>>,
            },
            VisitNegative {
                split: Option<ConditionalSplit<'db>>,
                child: ProjectedNarrowingNodeId,
                accumulated: Option<NarrowingConstraint<'db>>,
                positive: Type<'db>,
            },
            Join {
                split: Option<ConditionalSplit<'db>>,
                positive: Type<'db>,
                bypass: Type<'db>,
            },
        }

        let db = self.db;
        let env = self.env;
        let mut pending = SmallVec::<[Resume<'db>; 4]>::new();
        let mut id = root;
        let mut accumulated: Option<NarrowingConstraint<'db>> = None;
        let mut next_split: Option<ConditionalSplit<'db>> = None;

        'visit: loop {
            let mut result = loop {
                if id == ProjectedNarrowingNodeId::ALWAYS_FALSE {
                    break Narrowed::Single(Type::Never);
                }
                if id == ProjectedNarrowingNodeId::ALWAYS_TRUE {
                    break Narrowed::Single(self.base_ty).apply(db, env, accumulated);
                }
                // The two paths of the following split share an input. Inspect
                // that input before either path applies its test. A checkpoint
                // on the test itself has already narrowed its input.
                if let Some(next) = next_split.take()
                    && let Some(test) = self.branch_predicate(id)
                    && let Some((input, when_true)) = test.single_branch()
                {
                    let source = self.repeated_guard_source(input, next);
                    if mode == NarrowingMode::Materialized || source.is_some() {
                        pending.push(Resume::TryReducedInput {
                            branch: id,
                            test: test.atom,
                            when_true,
                            accumulated: accumulated.take(),
                            next,
                        });
                        if let Some(source) = source {
                            break evaluate_projected_narrowing_checkpoint(
                                db,
                                source.scope,
                                source.place,
                                source.constraint,
                                self.base_ty,
                                NarrowingMode::Materialized,
                            )
                            .narrowed(self.base_ty);
                        }
                        id = input;
                        continue;
                    }
                }
                if id == root || self.is_join(id) {
                    if let Some(&cached) = self.join_cache.get(&(id, self.base_ty)) {
                        break cached.apply(db, env, accumulated);
                    }
                    // Evaluate the shared suffix without the constraints of this
                    // particular use. Apply them after caching its result.
                    pending.push(Resume::CacheSuffix {
                        id,
                        accumulated: accumulated.take(),
                    });
                }
                let node = match self.graph.node(id) {
                    ProjectedNarrowingEntry::Predicate(node) => node,
                    ProjectedNarrowingEntry::Checkpoint { ty, .. } => {
                        break ty.apply(db, env, accumulated);
                    }
                };
                let (positive, negative) = &self.graph.predicate_constraints_cache[&node.atom];
                if node.if_uncertain == ProjectedNarrowingNodeId::ALWAYS_FALSE {
                    if node.if_true == ProjectedNarrowingNodeId::ALWAYS_FALSE {
                        id = node.if_false;
                        accumulated = accumulate_constraint(accumulated, negative.clone());
                        continue;
                    }
                    if node.if_false == ProjectedNarrowingNodeId::ALWAYS_FALSE {
                        id = node.if_true;
                        accumulated = accumulate_constraint(accumulated, positive.clone());
                        continue;
                    }
                }

                next_split = self.conditional_split(node);
                pending.push(Resume::VisitBypass {
                    split: next_split,
                    node,
                    accumulated: accumulated.clone(),
                });
                id = node.if_true;
                accumulated = accumulate_constraint(accumulated, positive.clone());
            };

            while let Some(resume) = pending.pop() {
                match resume {
                    Resume::TryReducedInput {
                        branch,
                        test,
                        when_true,
                        accumulated: later,
                        next,
                    } => {
                        let input = result.reduced_type(db, env, next).or_else(|| {
                            (mode == NarrowingMode::Materialized).then(|| result.into_type(db, env))
                        });
                        if let Some(input) = input {
                            let (positive, negative) =
                                &self.graph.predicate_constraints_cache[&test];
                            let constraint = if when_true { positive } else { negative };
                            let later = accumulate_constraint(later, constraint.clone());
                            result = Narrowed::Single(input).apply(db, env, later);
                        } else {
                            // Resume at the original test. Its checkpoint may
                            // have applied constraints in a different order.
                            id = branch;
                            accumulated = later;
                            next_split = None;
                            continue 'visit;
                        }
                    }
                    Resume::CacheSuffix { id, accumulated } => {
                        self.join_cache.insert((id, self.base_ty), result);
                        result = result.apply(db, env, accumulated);
                    }
                    Resume::VisitBypass {
                        split,
                        node,
                        accumulated: later,
                    } => {
                        let (_, negative) = &self.graph.predicate_constraints_cache[&node.atom];
                        pending.push(Resume::VisitNegative {
                            split,
                            child: node.if_false,
                            accumulated: accumulate_constraint(later.clone(), negative.clone()),
                            positive: result.into_type(db, env),
                        });
                        id = node.if_uncertain;
                        accumulated = later;
                        next_split = split;
                        continue 'visit;
                    }
                    Resume::VisitNegative {
                        split,
                        child,
                        accumulated: later,
                        positive,
                    } => {
                        let bypass = result.into_type(db, env);
                        pending.push(Resume::Join {
                            split,
                            positive,
                            bypass,
                        });
                        id = child;
                        accumulated = later;
                        next_split = split;
                        continue 'visit;
                    }
                    Resume::Join {
                        split,
                        positive,
                        bypass,
                    } => {
                        let branches = BranchTypes {
                            positive,
                            bypass,
                            negative: result.into_type(db, env),
                        };
                        result = self.join_branches(split, branches);
                    }
                }
            }
            return result;
        }
    }

    fn join_branches(
        &self,
        split: Option<ConditionalSplit<'db>>,
        branches: BranchTypes<'db>,
    ) -> Narrowed<'db> {
        let db = self.db;
        if let Some(split) = split {
            return Narrowed::Split(PendingSplit::new(db, split, branches));
        }
        Narrowed::Single(branches.union(db, self.env))
    }
}

fn analyze_single_pattern_predicate_kind<'db>(
    db: &'db dyn Db,
    env: &ProgramEnvironment<'db>,
    predicate_kind: &PatternPredicateKind<'db>,
    subject_ty: Type<'db>,
    precomputed_definite_match_ty: Option<Type<'db>>,
) -> Truthiness {
    match predicate_kind {
        PatternPredicateKind::Value(value) => {
            let value_ty = infer_same_file_expression_type(db, *value, TypeContext::default());

            equality_truthiness(
                db,
                env,
                subject_ty,
                value_ty,
                ComparisonSoundnessPolicy::from_analysis_settings(
                    db.analysis_settings(value.file(db)),
                ),
            )
        }
        PatternPredicateKind::Singleton(singleton) => {
            let singleton_ty = singleton_pattern_type(db, env, *singleton);

            if subject_ty.is_equivalent_to(db, env, singleton_ty) {
                Truthiness::AlwaysTrue
            } else if subject_ty.is_disjoint_from(db, env, singleton_ty) {
                Truthiness::AlwaysFalse
            } else {
                Truthiness::Ambiguous
            }
        }
        PatternPredicateKind::Or(predicates)
            if let Some(matched) = same_enum_or_pattern_type(db, env, predicates, subject_ty) =>
        {
            if subject_ty.is_disjoint_from(db, env, matched) {
                Truthiness::AlwaysFalse
            } else if IntersectionType::from_positive_and_negative(db, env, subject_ty, matched)
                .is_never()
            {
                Truthiness::AlwaysTrue
            } else {
                Truthiness::Ambiguous
            }
        }
        PatternPredicateKind::Or(predicates) => {
            use std::ops::ControlFlow;

            let mut remaining_subject_ty = subject_ty;
            let (ControlFlow::Break(truthiness) | ControlFlow::Continue(truthiness)) = predicates
                .iter()
                .map(|p| {
                    let narrowed_subject_ty = remaining_subject_ty;

                    let definitely_matched =
                        definite_match_pattern_type_for_subject(db, env, p, narrowed_subject_ty);

                    let truthiness =
                        if narrowed_subject_ty.is_subtype_of(db, env, definitely_matched) {
                            Truthiness::AlwaysTrue
                        } else {
                            analyze_single_pattern_predicate_kind(
                                db,
                                env,
                                p,
                                narrowed_subject_ty,
                                Some(definitely_matched),
                            )
                        };

                    remaining_subject_ty =
                        pattern_binding_fallthrough_type(db, env, p, narrowed_subject_ty);
                    truthiness
                })
                // this is just a "max", but with a slight optimization:
                // `AlwaysTrue` is the "greatest" possible element, so we short-circuit if we get there
                .try_fold(Truthiness::AlwaysFalse, |acc, next| match (acc, next) {
                    (Truthiness::AlwaysTrue, _) | (_, Truthiness::AlwaysTrue) => {
                        ControlFlow::Break(Truthiness::AlwaysTrue)
                    }
                    (Truthiness::Ambiguous, _) | (_, Truthiness::Ambiguous) => {
                        ControlFlow::Continue(Truthiness::Ambiguous)
                    }
                    (
                        Truthiness::AlwaysFalse | Truthiness::Uninhabited,
                        Truthiness::AlwaysFalse | Truthiness::Uninhabited,
                    ) => ControlFlow::Continue(Truthiness::AlwaysFalse),
                });
            truthiness
        }
        PatternPredicateKind::Class(kind) => {
            let class_ty = match class_pattern_coverage_target(db, kind) {
                Type::ClassLiteral(class) => Type::instance(db, env, class.top_materialization(db)),
                Type::SpecialForm(SpecialFormType::CollectionsAbcCallable) => {
                    Type::Callable(CallableType::top(db))
                }
                _ => return Truthiness::Ambiguous,
            };
            let definitely_matched = precomputed_definite_match_ty.unwrap_or_else(|| {
                definite_match_pattern_type_for_subject(db, env, predicate_kind, subject_ty)
            });

            if subject_ty.is_pure_redundant_with(db, env, definitely_matched) {
                Truthiness::AlwaysTrue
            } else if subject_ty.is_disjoint_from(db, env, class_ty) {
                Truthiness::AlwaysFalse
            } else {
                Truthiness::Ambiguous
            }
        }
        PatternPredicateKind::Mapping(kind) => {
            let mapping_ty = mapping_pattern_type(db, env);
            if subject_ty.is_subtype_of(db, env, mapping_ty) {
                if kind.is_irrefutable() {
                    Truthiness::AlwaysTrue
                } else {
                    Truthiness::Ambiguous
                }
            } else if subject_ty.is_disjoint_from(db, env, mapping_ty) {
                Truthiness::AlwaysFalse
            } else {
                Truthiness::Ambiguous
            }
        }
        PatternPredicateKind::Sequence(kind) => {
            // Exact tuples are always eligible for sequence patterns. Avoid projecting their
            // element types into a generic tuple specialization just to establish this fact.
            let is_exact_tuple = |ty: Type<'db>| ty.exact_tuple_instance_spec(db).is_some();
            let is_tuple_subject = match subject_ty {
                Type::Union(union) => union.elements(db).iter().copied().all(is_exact_tuple),
                _ => is_exact_tuple(subject_ty),
            };
            let sequence_ty = sequence_pattern_type_builder(db, env).build();
            if is_tuple_subject || subject_ty.is_subtype_of(db, env, sequence_ty) {
                if kind.is_irrefutable() {
                    Truthiness::AlwaysTrue
                } else {
                    Truthiness::Ambiguous
                }
            } else if subject_ty.is_disjoint_from(db, env, sequence_ty) {
                Truthiness::AlwaysFalse
            } else {
                Truthiness::Ambiguous
            }
        }
        PatternPredicateKind::As(pattern, _) => pattern
            .as_deref()
            .map(|p| {
                analyze_single_pattern_predicate_kind(
                    db,
                    env,
                    p,
                    subject_ty,
                    precomputed_definite_match_ty,
                )
            })
            .unwrap_or(Truthiness::AlwaysTrue),
        PatternPredicateKind::Star(_) => Truthiness::AlwaysTrue,
    }
}

/// Determines whether a statement-level call can return.
///
/// Only a call known to return `Never` is treated as terminal. Unsupported or uncertain callable
/// forms are conservatively treated as returning so that subsequent code remains reachable.
///
/// Cycle recovery conservatively treats the call as returning so that a cyclic type inference
/// dependency cannot make subsequent code unreachable.
#[salsa::tracked(
    returns(copy),
    cycle_initial = |_, _, _, _| Truthiness::AlwaysTrue,
    cycle_fn = |_, cycle: &salsa::Cycle, previous: &Truthiness, result: Truthiness, _| {
        // A call can determine whether its own target is reachable, as with `sys.exit()` before
        // `import sys` in a loop. Expression inference can lose its previous result when it stops
        // being a cycle head, so widen the predicate itself to ensure convergence. Delay widening
        // to allow the optimistic initial value to resolve to a terminal call.
        if cycle.iteration() > crate::TAINTED_CYCLES {
            previous.or(result)
        } else {
            result
        }
    },
    heap_size = get_size2::GetSize::get_heap_size
)]
fn analyze_non_terminal_call<'db>(db: &'db dyn Db, call: CallableAndCallExpr<'db>) -> Truthiness {
    let callable = call.callable(db);
    let env = ProgramEnvironment::from_scope(callable.scope(db));
    // We first infer just the type of the callable. In the most likely case that the function is
    // not marked with `NoReturn`, or that it always returns `NoReturn`, doing so allows us to avoid
    // the more expensive work of inferring the entire call expression (which could involve
    // inferring argument types to possibly run the overload selection algorithm). Avoiding this on
    // the happy path is important because these constraints can be very large in number, since we
    // add them on all statement-level function calls.
    let ty = infer_same_file_expression_type(db, callable, TypeContext::default());

    is_non_terminal_call(db, &env, ty, call.is_await(db), || {
        infer_same_file_expression_type(db, call.call_expr(db), TypeContext::default())
    })
}

/// Shares terminal-call classification between scope reachability and defensive-check exemptions.
/// The result type is only needed when overload selection, generics, or awaiting can affect it.
pub(crate) fn is_non_terminal_call<'db>(
    db: &'db dyn Db,
    env: &ProgramEnvironment<'db>,
    ty: Type<'db>,
    is_await: bool,
    call_type: impl FnOnce() -> Type<'db>,
) -> Truthiness {
    // Short-circuit for well-known types that are known not to return `Never` when called. Without
    // the short-circuit, we've seen that threads keep blocking each other because they all try to
    // acquire Salsa's `CallableType` lock that ensures each type is only interned once. The lock is
    // so heavily congested because there are only very few dynamic types, in which case Salsa's
    // sharding the locks by value doesn't help much. See <https://github.com/astral-sh/ty/issues/968>.
    if matches!(ty, Type::Dynamic(_)) {
        return Truthiness::AlwaysTrue;
    }

    let Some(callables) = ty.try_upcast_to_callable(db, env) else {
        return Truthiness::AlwaysTrue;
    };

    let mut no_overloads_return_never = true;
    let mut all_overloads_return_never = true;
    let mut any_overload_is_generic = false;

    for overload in callables.signatures(db) {
        let returns_never = overload.return_ty.is_equivalent_to(db, env, Type::Never);
        no_overloads_return_never &= !returns_never;
        all_overloads_return_never &= returns_never;
        any_overload_is_generic |= overload.return_ty.has_typevar(db, env);
    }

    if no_overloads_return_never && !any_overload_is_generic && !is_await {
        Truthiness::AlwaysTrue
    } else if all_overloads_return_never || call_type().is_equivalent_to(db, env, Type::Never) {
        Truthiness::AlwaysFalse
    } else {
        Truthiness::AlwaysTrue
    }
}

fn analyze_non_empty_iterable(db: &dyn Db, iterable: Expression) -> Truthiness {
    match infer_same_file_expression_type(db, iterable, TypeContext::default()) {
        Type::KnownInstance(KnownInstanceType::Range { is_non_empty }) => {
            Truthiness::from(is_non_empty)
        }
        _ => Truthiness::Ambiguous,
    }
}

/// Cache the whole predicate so repeated reachability walks can reuse one query result
/// instead of looking up the expression's type and suppression behavior separately.
/// Separate sync and async queries use the expression directly as their Salsa key.
#[salsa::tracked(
    returns(copy),
    cycle_initial = |_, _, _, _| false,
    heap_size = get_size2::GetSize::get_heap_size
)]
fn sync_context_manager_suppresses<'db>(db: &'db dyn Db, expression: Expression<'db>) -> bool {
    context_manager_suppresses(db, expression, EvaluationMode::Sync)
}

#[salsa::tracked(
    returns(copy),
    cycle_initial = |_, _, _, _| false,
    heap_size = get_size2::GetSize::get_heap_size
)]
fn async_context_manager_suppresses<'db>(db: &'db dyn Db, expression: Expression<'db>) -> bool {
    context_manager_suppresses(db, expression, EvaluationMode::Async)
}

fn context_manager_suppresses<'db>(
    db: &'db dyn Db,
    expression: Expression<'db>,
    evaluation_mode: EvaluationMode,
) -> bool {
    let env = ProgramEnvironment::from_scope(expression.scope(db));
    infer_same_file_expression_type(db, expression, TypeContext::default()).can_suppress_exceptions(
        db,
        &env,
        evaluation_mode,
    )
}

/// Evaluate a predicate, returning `Uninhabited` when it cannot produce a boolean outcome.
///
/// Unlike ambiguous truthiness, an uninhabited condition does not make either branch reachable.
/// In particular, treating `Never` as ambiguous can introduce loop bindings that then exclude each
/// other, causing inference to settle on different types depending on file-checking order.
fn analyze_single(db: &dyn Db, env: &ProgramEnvironment<'_>, predicate: &Predicate) -> Truthiness {
    let _span = tracing::trace_span!("analyze_single", ?predicate).entered();

    match predicate.node {
        PredicateNode::Expression(expression) => {
            infer_predicate_truthiness(db, expression).negate_if(!predicate.is_positive)
        }
        PredicateNode::ContextManagerSuppresses {
            expression,
            is_async,
        } => Truthiness::from(if is_async {
            async_context_manager_suppresses(db, expression)
        } else {
            sync_context_manager_suppresses(db, expression)
        })
        .negate_if(!predicate.is_positive),
        PredicateNode::FinallyNormalPathImpossible {
            scope,
            continuation,
        } => Truthiness::from(
            evaluate_finally_continuation(db, scope, continuation).is_always_false(),
        )
        .negate_if(!predicate.is_positive),
        PredicateNode::IsNonTerminalCall(call) => {
            analyze_non_terminal_call(db, call).negate_if(!predicate.is_positive)
        }
        PredicateNode::Pattern(inner) => analyze_pattern_predicate(db, inner),
        PredicateNode::OrPatternAlternative(_) => Truthiness::Ambiguous,
        PredicateNode::SubjectElementPattern(subject_element) => {
            analyze_pattern_predicate(db, subject_element.pattern)
        }
        PredicateNode::IsNonEmptyIterable(iterable) => {
            analyze_non_empty_iterable(db, iterable).negate_if(!predicate.is_positive)
        }
        PredicateNode::StarImportPlaceholder(star_import) => {
            let place_table = place_table(db, star_import.import.scope(db));
            let symbol = place_table.symbol(star_import.symbol_id);
            let program_file = star_import.import.referenced_file(db);
            let requires_explicit_reexport = match dunder_all_names(db, program_file) {
                Some(all_names) => {
                    if all_names.contains(symbol.name()) {
                        Some(RequiresExplicitReExport::No)
                    } else {
                        tracing::trace!(
                            "Symbol `{}` (via star import) not found in `__all__` of `{}`",
                            symbol.name(),
                            program_file.file(db).path(db)
                        );
                        return Truthiness::AlwaysFalse;
                    }
                }
                None => None,
            };

            match imported_symbol(
                db,
                env,
                Some(program_file),
                symbol.name(),
                requires_explicit_reexport,
            )
            .place
            {
                Place::Defined(DefinedPlace {
                    definedness: Definedness::AlwaysDefined,
                    ..
                }) => Truthiness::AlwaysTrue,
                Place::Defined(DefinedPlace {
                    definedness: Definedness::PossiblyUndefined,
                    ..
                }) => Truthiness::Ambiguous,
                Place::Undefined => Truthiness::AlwaysFalse,
            }
        }
    }
}

/// Check whether a diagnostic emitted at `range` is in reachable code, considering both
/// scope reachability and statement-level reachability within the scope.
pub(crate) fn is_range_reachable<'db>(
    db: &'db dyn Db,
    index: &SemanticIndex<'db>,
    scope_id: FileScopeId,
    range: TextRange,
) -> bool {
    index.ancestor_scopes(scope_id).all(|(scope_id, _)| {
        let use_def = index.use_def_map(db, scope_id);
        use_def
            .reachability_constraints_for(range)
            .all(|constraint| is_reachable(db, use_def, constraint))
    })
}

/// Returns whether control flow can reach the end of `scope`.
///
/// This can be used to check if a function can implicitly return `None`.
pub(crate) fn is_end_of_scope_reachable<'db>(db: &'db dyn Db, scope: ScopeId<'db>) -> bool {
    let use_def = use_def_map(db, scope);
    is_reachable(db, use_def, use_def.end_of_scope_reachability())
}

pub(crate) fn is_reachable<'db>(
    db: &'db dyn Db,
    use_def: &UseDefMap<'db>,
    reachability: ScopedReachabilityConstraintId,
) -> bool {
    evaluate_reachability(db, use_def, reachability).may_be_true()
}

pub(crate) fn binding_reachability<'db, 'map>(
    db: &'db dyn Db,
    use_def: &'map UseDefMap<'db>,
    binding: &BindingWithConstraints<'map, 'db>,
) -> Truthiness {
    evaluate_reachability(db, use_def, binding.reachability_constraint)
}

pub(crate) fn evaluate_reachability(
    db: &dyn Db,
    use_def: &UseDefMap,
    reachability: ScopedReachabilityConstraintId,
) -> Truthiness {
    use_def
        .reachability_constraints()
        .evaluate(db, use_def.predicates(), reachability)
}

#[derive(Default)]
struct TruthinessCache(RefCell<Vec<Option<Truthiness>>>);

impl TruthinessCache {
    fn get_or_evaluate(&self, index: usize, evaluate: impl FnOnce() -> Truthiness) -> Truthiness {
        if let Some(value) = self.0.borrow().get(index).copied().flatten() {
            return value;
        }
        let value = evaluate();
        let mut entries = self.0.borrow_mut();
        if entries.len() <= index {
            entries.resize(index + 1, None);
        }
        entries[index] = Some(value);
        value
    }
}

/// Inference-local cache for static reachability evaluations.
///
/// Place lookup may evaluate the same reachability constraint many times while inferring a single
/// region: once for declarations, again for bindings, and again while recursively looking up
/// related places. Those evaluations can in turn infer predicate truthiness, so reusing the result
/// avoids repeating non-trivial work.
///
/// A region may visit only a few constraints in a large graph. Store the results by
/// graph address and local ID because constraint IDs are only unique within a graph.
/// Within the primary scope, distinct paths can test the same predicate, so also
/// cache its truthiness for the lifetime of this inference, including during cycles.
pub(crate) struct ReachabilityEvaluationCache<'db> {
    primary_scope: ScopeId<'db>,
    primary_constraints: usize,
    primary_predicates: TruthinessCache,
    entries: RefCell<FxHashMap<(usize, ScopedReachabilityConstraintId), Truthiness>>,
}

impl<'db> ReachabilityEvaluationCache<'db> {
    /// Creates a cache optimized for the use-def map of `primary_scope`.
    ///
    /// `primary_constraints` must be the reachability graph for `primary_scope`'s use-def map. The
    /// cache uses the graph's address to decide whether to share predicate evaluations.
    pub(crate) fn new(
        primary_scope: ScopeId<'db>,
        primary_constraints: &ReachabilityConstraints,
    ) -> Self {
        Self {
            primary_scope,
            primary_constraints: std::ptr::from_ref(primary_constraints).addr(),
            primary_predicates: TruthinessCache::default(),
            entries: RefCell::new(FxHashMap::default()),
        }
    }

    /// Evaluates `id`, reusing a cached result when possible.
    ///
    /// Trivial constraint IDs return immediately and are not stored.
    fn evaluate(
        &self,
        db: &'db dyn Db,
        constraints: &ReachabilityConstraints,
        predicates: &IndexSlice<ScopedPredicateId, Predicate<'db>>,
        id: ScopedReachabilityConstraintId,
    ) -> Truthiness {
        match id {
            ScopedReachabilityConstraintId::ALWAYS_TRUE => return Truthiness::AlwaysTrue,
            ScopedReachabilityConstraintId::ALWAYS_FALSE => return Truthiness::AlwaysFalse,
            ScopedReachabilityConstraintId::AMBIGUOUS => return Truthiness::Ambiguous,
            _ => {}
        }

        let graph = std::ptr::from_ref(constraints).addr();
        let key = (graph, id);
        if let Some(result) = self.entries.borrow().get(&key).copied() {
            return result;
        }

        let result = evaluate_reachability_constraint(db, constraints, predicates, id, Some(self));
        self.entries.borrow_mut().insert(key, result);
        result
    }
}

/// Evaluates a reachability constraint, optionally using an inference-local cache.
pub(crate) fn evaluate_reachability_with_cache<'db>(
    db: &'db dyn Db,
    cache: Option<&ReachabilityEvaluationCache<'db>>,
    constraints: &ReachabilityConstraints,
    predicates: &IndexSlice<ScopedPredicateId, Predicate<'db>>,
    id: ScopedReachabilityConstraintId,
) -> Truthiness {
    if let Some(cache) = cache {
        cache.evaluate(db, constraints, predicates, id)
    } else {
        constraints.evaluate(db, predicates, id)
    }
}

pub(crate) trait DeclarationsIteratorExtension<'db> {
    /// Returns whether every reachable declaration is an annotated assignment.
    ///
    /// Unbound entries and unreachable definitions do not affect the result. This distinguishes
    /// attribute annotations from other declarations, such as methods, imports, and nested classes.
    fn contains_only_annotated_assignments(self, db: &'db dyn Db) -> bool;

    fn any_reachable(
        self,
        db: &'db dyn Db,
        predicate: impl FnMut(DefinitionState<'db>) -> bool,
    ) -> bool;

    /// Return the first reachable declaration that matches the passed in predicate function.
    fn first_reachable_declaration_order(
        self,
        db: &'db dyn Db,
        predicate: impl FnMut(DefinitionState<'db>) -> bool,
    ) -> Option<ScopedDefinitionId>;
}

impl<'db> DeclarationsIteratorExtension<'db> for DeclarationsIterator<'_, 'db> {
    fn contains_only_annotated_assignments(self, db: &'db dyn Db) -> bool {
        !self.any_reachable(db, |declaration| {
            declaration.is_defined_and(|definition| {
                !matches!(definition.kind(db), DefinitionKind::AnnotatedAssignment(_))
            })
        })
    }

    fn any_reachable(
        mut self,
        db: &'db dyn Db,
        mut predicate: impl FnMut(DefinitionState<'db>) -> bool,
    ) -> bool {
        let predicates = self.predicates();
        let reachability_constraints = self.reachability_constraints();

        self.any(
            |DeclarationWithConstraint {
                 declaration,
                 reachability_constraint,
                 ..
             }| {
                predicate(declaration)
                    && !reachability_constraints
                        .evaluate(db, predicates, reachability_constraint)
                        .is_always_false()
            },
        )
    }

    fn first_reachable_declaration_order(
        mut self,
        db: &'db dyn Db,
        mut predicate: impl FnMut(DefinitionState<'db>) -> bool,
    ) -> Option<ScopedDefinitionId> {
        let reachability_predicates = self.predicates();
        let reachability_constraints = self.reachability_constraints();

        self.find_map(
            |DeclarationWithConstraint {
                 declaration,
                 declaration_order,
                 reachability_constraint,
             }| {
                (predicate(declaration)
                    && !reachability_constraints
                        .evaluate(db, reachability_predicates, reachability_constraint)
                        .is_always_false())
                .then_some(declaration_order)
            },
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::tests::setup_db;
    use ruff_db::files::system_path_to_file;
    use ruff_db::system::DbWithWritableSystem as _;
    use ty_python_core::ProgramFile;
    use ty_python_core::narrowing_constraints::InteriorNode;
    use ty_python_core::predicate::Predicates;
    use ty_python_core::semantic_index;

    #[test]
    fn sparse_paths_reuse_checkpoint_segments() {
        const LENGTH: usize = 1024;
        const STRIDE: usize = 256;
        let levels = (LENGTH * STRIDE).ilog2() as usize;
        let mut cached = FxHashSet::default();
        let mut visits = 0;

        // Evaluate every prefix, starting with the full path and an empty checkpoint cache.
        // Simplifying no-op branches can leave gaps of arbitrary size between predicate IDs.
        for length in (1..=LENGTH).rev() {
            let mut boundary = CheckpointBoundary::default();
            let mut mask = INITIAL_CHECKPOINT_MASK;
            let mut lookups = 0;
            let mut cold = true;
            for index in (0..length).rev() {
                let predicate = ScopedPredicateId::new(STRIDE * index + 1);
                if boundary.crossed(predicate, mask) {
                    lookups += 1;
                    mask <<= CHECKPOINT_MASK_SHIFT;
                    cold = cached.insert((predicate, mask));
                    boundary = CheckpointBoundary::default();
                    // The next segment starts at the predicate that crossed the boundary.
                    assert!(!boundary.crossed(predicate, mask));
                }
                // Only the first lookup of a segment evaluates its predicates.
                visits += usize::from(cold);
            }
            assert!(lookups <= levels);
        }

        // Sharing aligned segments should keep the average work to a short walk per level.
        let interval = REACHABILITY_CHECKPOINT_INTERVAL as usize;
        assert!(visits <= LENGTH * interval * levels);
    }

    #[test]
    fn non_terminal_call_range_recovers_cross_file_cycle() -> anyhow::Result<()> {
        let mut db = setup_db();
        let calls = "        other.target.ping()\n".repeat(NON_TERMINAL_CALL_CHUNK_SIZE + 1);
        let a = format!(
            r#"from b import B

class A:
    def setup(self, other: B) -> None:
{calls}        self.target = TargetA()

class TargetA:
    def ping(self) -> None: ...
"#
        );
        let b = format!(
            r#"from a import A

class B:
    def setup(self, other: A) -> None:
{calls}        self.target = TargetB()

class TargetB:
    def ping(self) -> None: ...
"#
        );
        db.write_files([("/src/a.py", a.as_str()), ("/src/b.py", b.as_str())])?;

        let file = system_path_to_file(&db, "/src/a.py").unwrap();
        let program_file = ProgramFile::new(&db, file, db.program_environment().program(&db));
        let index = semantic_index(&db, program_file);
        let class_scope = index
            .child_scopes(FileScopeId::global())
            .find(|(_, scope)| scope.node().as_class().is_some())
            .unwrap()
            .0;
        let setup_scope = index
            .child_scopes(class_scope)
            .find(|(_, scope)| scope.node().as_function().is_some())
            .unwrap()
            .0
            .to_scope_id(&db, program_file);

        // Enter the range directly so it becomes the cycle head when inferring `other.target`
        // reaches the other module and then re-enters this scope.
        analyze_non_terminal_call_range(&db, setup_scope, 0, 0);
        Ok(())
    }

    #[test]
    fn non_terminal_call_range_invalidates_when_callable_changes() -> anyhow::Result<()> {
        fn end_reachability<'db>(db: &'db dyn Db, scope: ScopeId<'db>) -> Truthiness {
            let use_def = use_def_map(db, scope);
            let constraints = use_def.reachability_constraints();
            let predicates = use_def.predicates();
            let end = use_def.end_of_scope_reachability();
            let uncached = evaluate_reachability_constraint(db, constraints, predicates, end, None);
            let cached = ReachabilityEvaluationCache::new(scope, constraints).evaluate(
                db,
                constraints,
                predicates,
                end,
            );
            assert_eq!(cached, uncached);
            uncached
        }

        let mut db = setup_db();
        // Only the first call depends on the edited module. Place it in a complete call
        // range and a cached reachability segment when evaluating the end of the scope.
        let source = format!(
            "from dependency import callback\n\ndef f() -> None:\n    callback()\n{}",
            "    print()\n".repeat(4 * NON_TERMINAL_CALL_CHUNK_SIZE)
        );
        db.write_files([
            ("/src/dependency.py", "def callback() -> None: ..."),
            ("/src/test.py", source.as_str()),
        ])?;

        let file = system_path_to_file(&db, "/src/test.py").unwrap();
        let function_scope = {
            let program_file = ProgramFile::new(&db, file, db.program_environment().program(&db));
            let index = semantic_index(&db, program_file);
            index.child_scopes(FileScopeId::global()).next().unwrap().0
        };
        {
            let program_file = ProgramFile::new(&db, file, db.program_environment().program(&db));
            let scope = function_scope.to_scope_id(&db, program_file);
            assert!(end_reachability(&db, scope).may_be_true());
        }

        db.write_file(
            "/src/dependency.py",
            "from typing import NoReturn\ndef callback() -> NoReturn: ...",
        )?;

        let program_file = ProgramFile::new(&db, file, db.program_environment().program(&db));
        let scope = function_scope.to_scope_id(&db, program_file);
        assert!(end_reachability(&db, scope).is_always_false());
        Ok(())
    }

    #[test]
    fn deep_projected_branches_do_not_overflow() {
        let db = setup_db();
        let env = db.program_environment();
        let mut graph = ProjectedNarrowingGraph::default();
        let mut root = ProjectedNarrowingNodeId::ALWAYS_FALSE;
        let ty = Type::int_literal(1);

        // Projecting a disjunction can leave a long chain of unconditional edges.
        // Every positive branch narrows the place to the same literal.
        for index in 0..16_384 {
            let atom = ScopedPredicateId::new(index);
            graph
                .predicate_constraints_cache
                .insert(atom, (Some(NarrowingConstraint::intersection(ty)), None));
            let node = ProjectedNarrowingNode {
                atom,
                if_true: ProjectedNarrowingNodeId::ALWAYS_TRUE,
                if_uncertain: root,
                if_false: ProjectedNarrowingNodeId::ALWAYS_FALSE,
            };
            graph.nodes.push(ProjectedNarrowingEntry::Predicate(node));
            graph.joins.push(false);
            root = ProjectedNarrowingNodeId(index);
        }

        let result = ProjectedNarrowingContext {
            db: &db,
            env: &env,
            base_ty: Type::object(),
            graph: &graph,
            project_cache: &ProjectionCache::default(),
            join_cache: &mut FxHashMap::default(),
        }
        .narrow_join(root, NarrowingMode::Original);
        assert_eq!(result, Narrowed::Single(ty));
    }

    #[test]
    fn deep_constraint_projection_does_not_overflow() -> anyhow::Result<()> {
        const DEPTH: usize = 100_000;

        let handle = std::thread::Builder::new()
            .name("deep-narrowing-projection".into())
            .stack_size(ruff_db::STACK_SIZE)
            .spawn(|| -> anyhow::Result<()> {
                let mut db = setup_db();
                db.write_dedented(
                    "/src/test.py",
                    r#"
                    def f(x: int, flag: bool) -> None:
                        if flag:
                            y = x
                    "#,
                )?;

                let file = system_path_to_file(&db, "/src/test.py").unwrap();
                let program_file =
                    ProgramFile::new(&db, file, db.program_environment().program(&db));
                let index = semantic_index(&db, program_file);
                let function_scope = index.child_scopes(FileScopeId::global()).next().unwrap().0;
                let use_def = index.use_def_map(&db, function_scope);
                let predicate = use_def
                    .predicates()
                    .iter()
                    .find(|predicate| matches!(predicate.node, PredicateNode::Expression(_)))
                    .unwrap();
                let predicates: Predicates = std::iter::repeat_n(*predicate, DEPTH).collect();

                // Build `p99_999 or ... or p0`. Each predicate concerns `flag`, so projecting the
                // graph for `x` removes every interior node and leaves `ALWAYS_TRUE`.
                let nodes = (0..DEPTH)
                    .map(|index| InteriorNode {
                        atom: ScopedPredicateId::new(index),
                        if_true: ScopedNarrowingConstraint::ALWAYS_TRUE,
                        if_uncertain: if index == 0 {
                            ScopedNarrowingConstraint::ALWAYS_FALSE
                        } else {
                            ScopedNarrowingConstraint::new(index - 1)
                        },
                        if_false: ScopedNarrowingConstraint::ALWAYS_FALSE,
                    })
                    .collect();
                let constraints = NarrowingConstraints::from_test_nodes(nodes);
                let x = index.place_table(function_scope).symbol_id("x").unwrap();
                let env = db.program_environment();
                let evaluator = use_def.narrowing_evaluator(ScopedNarrowingConstraint::ALWAYS_TRUE);
                let mut projector = NarrowingProjector::new(
                    &db,
                    &env,
                    &constraints,
                    &predicates,
                    evaluator.predicate_narrowing_targets(),
                    ScopedPlaceId::Symbol(x),
                    Type::unknown(),
                );

                assert_eq!(
                    projector.project(ScopedNarrowingConstraint::new(DEPTH - 1), false),
                    ProjectedNarrowingNodeId::ALWAYS_TRUE
                );
                Ok(())
            })?;

        handle.join().expect("projection thread panicked")
    }
}
