use std::borrow::Cow;
use std::cell::LazyCell;
use std::cmp::Ordering;
use std::collections::{BTreeMap, btree_map::Entry as BTreeEntry, hash_map::Entry};

use crate::place::loop_header_reachability;
use crate::reachability::{
    PatternSubjectExpansion, binding_reachability, narrow_type_by_constraint,
    type_narrowed_by_previous_patterns,
};
use crate::subscript::PyIndex;
use crate::types::function::KnownFunction;
use crate::types::infer::{ExpressionInference, infer_same_file_expression_type};
use crate::types::iteration::extract_literal_container_element_types;
use crate::types::match_pattern::PatternCacheKey;
use crate::types::special_form::TypeQualifier;
use crate::types::tuple::{TupleElement, TupleLength, TupleSpec, TupleSpecBuilder, TupleType};
use crate::types::typed_dict::{TypedDictFieldBuilder, TypedDictSchema, TypedDictType};
use crate::types::unpacker::collected_list_type;
use crate::types::{
    CallableType, ClassBase, ClassLiteral, ClassPatternPositionalSource, ClassType, CycleDetector,
    IntersectionBuilder, IntersectionType, KnownClass, KnownInstanceType, LiteralValueTypeKind,
    Parameter, Parameters, Signature, SpecialFormType, SubclassOfInner, SubclassOfType, Truthiness,
    Type, TypeContext, TypeVarBoundOrConstraints, UnfoldResult, UnionBuilder, binding_type,
    class_pattern_positional_sources, definite_match_pattern_type_for_subject,
    exact_sequence_pattern_type, infer_expression_types, mapping_pattern_type,
    pattern_binding_fallthrough_type, same_enum_or_pattern_type, sequence_pattern_type_builder,
    singleton_pattern_type, starred_sequence_pattern_type, typed_dict_matches_class_pattern,
};
use crate::{Db, FxIndexMap, FxIndexSet, ProgramEnvironment};
use ty_python_core::ast_ids::HasScopedUseId;
use ty_python_core::definition::{Definition, DefinitionKind};
use ty_python_core::expression::Expression;
use ty_python_core::frozen::FrozenMap;
use ty_python_core::place::{PlaceExpr, PlaceTable, ScopedPlaceId};
use ty_python_core::predicate::{
    ClassPatternPredicateKind, MappingPatternPredicateKind, PatternPredicate, PatternPredicateKind,
    Predicate, PredicateNode, SequencePatternPredicateKind, SubjectElementPatternPredicate,
};
use ty_python_core::scope::{ScopeId, ScopeKind};
use ty_python_core::symbol::Symbol;
use ty_python_core::{
    ExpressionNodeKey, NarrowingAliasPredicate, NarrowingEvaluator, place_table, semantic_index,
};

use ruff_db::parsed::{ParsedModuleRef, parsed_module};
use ruff_python_ast::helpers::any_over_expr;
use ruff_python_ast::name::Name;
use ruff_python_stdlib::identifiers::is_identifier;

use super::UnionType;
use super::call::CallArguments;
use super::constraints::{ConstraintSetBuilder, Solutions};
use super::equality::{
    ComparisonSoundnessPolicy, equality_exclusion_constraint, equality_truthiness,
    evaluate_type_equality, evaluate_type_inequality,
};
use super::literal::{LiteralComparisonKind, WideLiteralComparison};
use super::match_pattern::is_typed_dict_runtime_domain;
use super::set_theoretic::builder::remove_covered_exclusions;
use itertools::{Either, Itertools};
use ruff_python_ast as ast;
use ruff_python_ast::{BoolOp, ExprBoolOp};
use ruff_text_size::Ranged;
use rustc_hash::{FxHashMap, FxHashSet};
use smallvec::{SmallVec, smallvec, smallvec_inline};

mod containment;

use self::containment::{elements_of, narrow_string_membership};

/// Return the type constraints that `test` would place on `symbol` if true and false.
///
/// For example, if we have this code:
///
/// ```python
/// y = 1 if flag else None
/// x = 1 if flag else None
/// if x is not None:
///     ...
/// ```
///
/// The `test` expression `x is not None` places the constraint "not None" on the definition of
/// `x`, so in that case we'd return `Some(Type::Intersection(negative=[Type::None]))`.
///
/// But if we called this with the same `test` expression, but the `symbol` of `y`, no
/// constraint is applied to that symbol, so we'd just return `(None, None)`.
pub(crate) fn infer_narrowing_constraints<'db>(
    db: &'db dyn Db,
    predicate: Predicate<'db>,
    place: ScopedPlaceId,
) -> (
    Option<NarrowingConstraint<'db>>,
    Option<NarrowingConstraint<'db>>,
) {
    let constraints = match predicate.node {
        PredicateNode::Expression(expression) => {
            let constraints = all_narrowing_constraints_for_expression(db, expression);
            (constraints.get(place, true), constraints.get(place, false))
        }
        PredicateNode::Pattern(pattern) => {
            let positive = all_narrowing_constraints_for_pattern(db, pattern)
                .and_then(|constraints| constraints.get(&place).cloned());
            let negative = all_negative_narrowing_constraints_for_pattern(db, pattern)
                .and_then(|constraints| constraints.get(&place).cloned());
            (positive, negative)
        }
        PredicateNode::SubjectElementPattern(subject_element) => {
            let positive = all_narrowing_constraints_for_subject_element_pattern(
                db,
                subject_element.pattern,
                subject_element.target,
            )
            .and_then(|constraints| constraints.get(&place).cloned());
            (positive, None)
        }
        PredicateNode::ContextManagerSuppresses { .. }
        | PredicateNode::FinallyNormalPathImpossible { .. }
        | PredicateNode::IsNonTerminalCall(_)
        | PredicateNode::IsNonEmptyIterable(_)
        | PredicateNode::OrPatternAlternative(_)
        | PredicateNode::StarImportPlaceholder(_) => (None, None),
    };

    if predicate.is_positive {
        constraints
    } else {
        (constraints.1, constraints.0)
    }
}

#[salsa::tracked(
    returns(as_ref),
    cycle_initial=|_, _, _, _| None,
    heap_size=ruff_memory_usage::heap_size,
)]
fn all_narrowing_constraints_for_pattern<'db>(
    db: &'db dyn Db,
    pattern: PatternPredicate<'db>,
) -> Option<FrozenNarrowingConstraints<'db>> {
    let program_file = pattern.program_file(db);
    let python_file = program_file.python_file(db);
    let env = ProgramEnvironment::from_file(program_file);
    let module = parsed_module(db, python_file).load(db);
    NarrowingConstraintsBuilder::new(db, &env, &module, PredicateNode::Pattern(pattern), true)
        .finish()
}

#[salsa::tracked(
    returns(ref),
    cycle_initial=|_, _, _, _| ExpressionNarrowingConstraints::Inferred { positive: None, negative: None },
    heap_size=ruff_memory_usage::heap_size,
)]
fn all_narrowing_constraints_for_expression<'db>(
    db: &'db dyn Db,
    expression: Expression<'db>,
) -> ExpressionNarrowingConstraints<'db> {
    let program_file = expression.program_file(db);
    let python_file = program_file.python_file(db);
    let env = ProgramEnvironment::from_file(program_file);
    let module = parsed_module(db, python_file).load(db);
    let predicate = PredicateNode::Expression(expression);
    let mut positive = NarrowingConstraintsBuilder::new(db, &env, &module, predicate, true);
    let positive_constraints = positive.finish();
    let mut negative = NarrowingConstraintsBuilder::new(db, &env, &module, predicate, false);
    let negative_constraints = negative.finish();

    if positive.is_provisional || negative.is_provisional {
        ExpressionNarrowingConstraints::Provisional
    } else {
        ExpressionNarrowingConstraints::Inferred {
            positive: positive_constraints,
            negative: negative_constraints,
        }
    }
}

#[salsa::tracked(
    returns(as_ref),
    cycle_initial=|_, _, _, _| None,
    heap_size=ruff_memory_usage::heap_size,
)]
fn all_negative_narrowing_constraints_for_pattern<'db>(
    db: &'db dyn Db,
    pattern: PatternPredicate<'db>,
) -> Option<FrozenNarrowingConstraints<'db>> {
    let program_file = pattern.program_file(db);
    let python_file = program_file.python_file(db);
    let env = ProgramEnvironment::from_file(program_file);
    let module = parsed_module(db, python_file).load(db);
    NarrowingConstraintsBuilder::new(db, &env, &module, PredicateNode::Pattern(pattern), false)
        .finish()
}

#[salsa::tracked(
    returns(as_ref),
    cycle_initial=|_, _, _, _, _| None,
    heap_size=ruff_memory_usage::heap_size,
)]
fn all_narrowing_constraints_for_subject_element_pattern<'db>(
    db: &'db dyn Db,
    pattern: PatternPredicate<'db>,
    target: ExpressionNodeKey,
) -> Option<FrozenNarrowingConstraints<'db>> {
    let program_file = pattern.program_file(db);
    let python_file = program_file.python_file(db);
    let env = ProgramEnvironment::from_file(program_file);
    let module = parsed_module(db, python_file).load(db);
    NarrowingConstraintsBuilder::new(
        db,
        &env,
        &module,
        PredicateNode::SubjectElementPattern(SubjectElementPatternPredicate { pattern, target }),
        true,
    )
    .finish()
}

/// The types produced when a match pattern succeeds.
///
/// This positive structural analysis infers the type of each supported name bound by a successful
/// pattern. Definite-match analysis, which is used for negative narrowing and exhaustiveness,
/// intentionally remains separate.
#[derive(Debug, Eq, PartialEq, get_size2::GetSize, salsa::SalsaValue)]
pub(crate) struct PatternSuccessTypes<'db> {
    bindings: FrozenMap<ScopedPlaceId, Type<'db>>,
    missing_binding_ty: Type<'db>,
}

impl<'db> PatternSuccessTypes<'db> {
    /// Return the inferred binding type.
    ///
    /// A missing entry is `Never` when the whole pattern cannot match. Otherwise, it is `Unknown`
    /// as defensive recovery for a malformed pattern or a binding that was not recorded. During
    /// cycle recovery, it is the divergent type for that cycle.
    pub(crate) fn binding_type(&self, place: ScopedPlaceId) -> Type<'db> {
        // An OR pattern's alternatives define one runtime binding, so their types are merged by
        // place.
        self.bindings
            .get(&place)
            .copied()
            .unwrap_or(self.missing_binding_ty)
    }

    fn cycle_initial(missing_binding_ty: Type<'db>) -> Self {
        Self {
            bindings: FrozenMap::default(),
            missing_binding_ty,
        }
    }

    fn cycle_normalized(
        mut self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        previous: &Self,
        cycle: &salsa::Cycle,
    ) -> Self {
        for (place, ty) in &mut self.bindings {
            *ty = ty.cycle_normalized(db, env, previous.binding_type(*place), cycle);
        }
        self.missing_binding_ty =
            self.missing_binding_ty
                .cycle_normalized(db, env, previous.missing_binding_ty, cycle);
        self
    }
}

/// The types produced by one pattern node when that complete node succeeds.
///
/// Bindings are retained only when the complete pattern succeeds:
///
/// ```python
/// def f(value: tuple[str, str]) -> None:
///     match value:
///         case [item, int()]:
///             ...
/// ```
///
/// The pattern produces `Never` for the matched subject and commits no `item` binding, because the
/// second element prevents the complete sequence pattern from matching.
#[derive(Clone)]
struct PatternSuccessResult<'db> {
    /// The type established while this pattern is being evaluated.
    matched_subject_ty: Type<'db>,
    /// The subject type safe to assign to a binding created by this pattern.
    ///
    /// Exact tuples can retain matched length and element facts. Other sequence types can have
    /// mutable or stateful length and item access, so their bindings retain only facts that remain
    /// valid after the pattern finishes.
    binding_subject_ty: Type<'db>,
    bindings: BTreeMap<ScopedPlaceId, PatternBindingTypes<'db>>,
}

/// The candidate types for one name bound by a successful pattern.
///
/// Contributions from distinct subject or `or`-pattern arms remain separate until captures that
/// alias the current subject have been restored to the original subject type:
///
/// ```python
/// match value:
///     case [item] as whole:
///         ...
/// ```
///
/// Here, `whole` aliases the subject, while `item` refers to a value extracted from it. Keeping
/// that distinction prevents `item` from being restored as if it referred to `value`.
#[derive(Clone)]
struct PatternBindingTypes<'db> {
    contributions: SmallVec<[PatternBindingType<'db>; 2]>,
}

/// One successful pattern arm's contribution to a binding type.
#[derive(Clone, Copy, PartialEq, Eq)]
struct PatternBindingType<'db> {
    /// The type inferred for the binding in this arm.
    ty: Type<'db>,
    /// Whether the binding aliases the subject at the current level of pattern analysis.
    aliases_subject: bool,
}

/// Controls when pattern analysis restores an original subject type after filtering its arms.
///
/// Class and mapping patterns use [`Self::EquivalentTypes`] because their successful subject type
/// only filters the original type. Sequence and OR patterns can construct a more precise success
/// type, so they use [`Self::TypeVariablesOnly`] to retain that precision while still preserving
/// the identity of an original type variable.
#[derive(Clone, Copy)]
enum OriginalSubjectPreservation {
    EquivalentTypes,
    TypeVariablesOnly,
}

impl<'db> PatternBindingTypes<'db> {
    /// Create a binding that aliases the current subject.
    fn subject(subject_ty: Type<'db>) -> Self {
        Self {
            contributions: smallvec![PatternBindingType {
                ty: subject_ty,
                aliases_subject: true,
            }],
        }
    }

    fn extracted(extracted_ty: Type<'db>) -> Self {
        Self {
            contributions: smallvec![PatternBindingType {
                ty: extracted_ty,
                aliases_subject: false,
            }],
        }
    }

    /// Return the union of all contributions to this binding.
    fn ty(&self, db: &'db dyn Db, env: &ProgramEnvironment<'db>) -> Type<'db> {
        UnionType::from_elements(db, env, self.contributions.iter().map(|binding| binding.ty))
    }

    /// Mark every contribution as referring to a value extracted from the current subject.
    fn demote_subject(&mut self) {
        for contribution in &mut self.contributions {
            contribution.aliases_subject = false;
        }
    }

    /// Add the distinct contributions from another successful pattern arm.
    fn merge(&mut self, other: Self) {
        // Repeated contributions do not affect the union, but subject aliases and extracted
        // values must remain separate because only subject aliases are restored after filtering.
        for contribution in other.contributions {
            if !self.contributions.contains(&contribution) {
                self.contributions.push(contribution);
            }
        }
    }

    /// Return the union of the contributions that alias the current subject.
    fn subject_ty(&self, db: &'db dyn Db, env: &ProgramEnvironment<'db>) -> Type<'db> {
        UnionType::from_elements(
            db,
            env,
            self.contributions
                .iter()
                .filter(|binding| binding.aliases_subject)
                .map(|binding| binding.ty),
        )
    }

    /// Replace all subject-aliasing contributions with one restored subject type.
    ///
    /// Contributions for extracted values remain unchanged.
    fn restore_subject(&mut self, restored_subject_ty: Type<'db>) {
        let mut restored = false;
        self.contributions.retain_mut(|contribution| {
            if !contribution.aliases_subject {
                return true;
            }
            if restored {
                return false;
            }
            contribution.ty = restored_subject_ty;
            restored = true;
            true
        });
    }
}

struct ClassPatternContext<'db> {
    class: Option<ClassLiteral<'db>>,
    class_ty: Type<'db>,
    positional_sources: Vec<ClassPatternPositionalSource>,
}

struct ClassPatternArgument<'db> {
    ty: Type<'db>,
    source: PatternValueSource,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum PatternValueSource {
    Subject,
    Extracted,
}

/// Computes the subject and binding types produced by successful match patterns.
///
/// Subject narrowing and binding inference use separate recursive entry points. Structural
/// patterns share the lower-level operations that filter subject arms, extract child values, and
/// preserve type variables.
struct PatternSuccessAnalyzer<'db, 'pattern> {
    db: &'db dyn Db,
    env: ProgramEnvironment<'db>,
    scope: ScopeId<'db>,
    /// Caches structural-pattern analysis results, including subject and binding types.
    ///
    /// ```python
    /// def f(value: tuple[tuple[int | str], int] | tuple[tuple[int | str], str]) -> None:
    ///     match value:
    ///         case [[item], _]:
    ///             reveal_type(item)  # int | str
    /// ```
    ///
    /// Both union arms reach `[item]` with the same `tuple[int | str]` type, so its result,
    /// including the type of `item`, can be reused instead of analyzing it twice.
    successful_patterns: FxHashMap<PatternCacheKey<'pattern, 'db>, PatternSuccessResult<'db>>,

    /// Caches the subject type established by a structural pattern, without storing bindings.
    ///
    /// ```python
    /// def f(value: int | str) -> None:
    ///     match value:
    ///         case int():
    ///             reveal_type(value)  # int
    /// ```
    ///
    /// For `int()` and an incoming subject type of `int | str`, the matched subject type is `int`.
    matched_subjects: FxHashMap<PatternCacheKey<'pattern, 'db>, Type<'db>>,
    /// Tuple alternatives often reuse the same element union. Expand and normalize each such
    /// union once while analyzing the pattern.
    sequence_element_types: FxHashMap<Type<'db>, Type<'db>>,
}

/// Infer the types of all names bound when `pattern` succeeds.
///
/// The subject starts with its inferred type after removing values definitely matched by earlier
/// cases with no guard or an always-true guard. The analysis then checks the complete pattern
/// before recording any bindings:
///
/// ```python
/// def f(value: int | str) -> None:
///     match value:
///         case int():
///             pass
///         case item:
///             reveal_type(item)  # str
/// ```
#[salsa::tracked(
    returns(ref),
    cycle_initial=|_, id, _, _| PatternSuccessTypes::cycle_initial(Type::divergent(id)),
    cycle_fn=|db: &'db dyn Db, cycle, previous: &PatternSuccessTypes<'db>, result: PatternSuccessTypes<'db>, pattern: PatternPredicate<'db>| {
        let env = ProgramEnvironment::from_scope(pattern.subject(db).scope(db));
        result.cycle_normalized(db, &env, previous, cycle)
    },
    heap_size=ruff_memory_usage::heap_size
)]
pub(crate) fn pattern_success_types<'db>(
    db: &'db dyn Db,
    pattern: PatternPredicate<'db>,
) -> PatternSuccessTypes<'db> {
    let subject = pattern.subject(db);
    let env = ProgramEnvironment::from_scope(subject.scope(db));
    let incoming_subject_ty =
        type_narrowed_by_previous_patterns(db, pattern, PatternSubjectExpansion::Raw);
    let mut analyzer = PatternSuccessAnalyzer::new(db, pattern.scope(db));
    let result = analyzer.analyze_successful_pattern(pattern.kind(db), incoming_subject_ty);
    PatternSuccessTypes {
        bindings: result
            .bindings
            .into_iter()
            .map(|(place, binding)| (place, binding.ty(db, &env)))
            .collect(),
        missing_binding_ty: if result.matched_subject_ty.is_never() {
            Type::Never
        } else {
            Type::unknown()
        },
    }
}

/// Functions that can be used to narrow the type of a first argument using a "classinfo" second argument.
///
/// A "classinfo" argument is either a class or a tuple of classes, or a tuple of tuples of classes
/// (etc. for arbitrary levels of recursion)
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ClassInfoConstraintFunction {
    /// `builtins.isinstance`
    IsInstance,
    /// `builtins.issubclass`
    IsSubclass,
}

impl ClassInfoConstraintFunction {
    /// Generate a constraint from the type of a `classinfo` argument to `isinstance` or `issubclass`.
    ///
    /// The `classinfo` argument can be a class literal, a tuple of (tuples of) class literals. PEP 604
    /// union types are not yet supported. Returns `None` if the `classinfo` argument has a wrong type.
    fn generate_constraint<'db>(
        self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        classinfo: Type<'db>,
        is_positive: bool,
        use_generic_filtering: bool,
    ) -> Option<Type<'db>> {
        ClassInfoConstraint {
            function: self,
            env,
            is_positive,
            use_generic_filtering,
            visitor: CycleDetector::new(is_positive.then_some(Type::Never)),
        }
        .generate(db, classinfo)
    }
}

/// Collect the classes reachable through one class-info argument.
struct ClassInfoConstraint<'a, 'db> {
    function: ClassInfoConstraintFunction,
    env: &'a ProgramEnvironment<'db>,
    is_positive: bool,
    use_generic_filtering: bool,
    visitor: CycleDetector<'db, ClassInfoConstraintFunction, Type<'db>, Option<Type<'db>>, 1>,
}

impl<'db> ClassInfoConstraint<'_, 'db> {
    fn generate(&self, db: &'db dyn Db, classinfo: Type<'db>) -> Option<Type<'db>> {
        // Revisiting a finite tuple tree adds no classes. Growing arguments can add
        // new classes at each depth, so no finite narrowing constraint covers them.
        self.visitor
            .try_visit(
                db,
                classinfo,
                |_| true,
                || self.generate_impl(db, classinfo),
            )
            .unwrap_or(None)
    }

    fn generate_impl(&self, db: &'db dyn Db, classinfo: Type<'db>) -> Option<Type<'db>> {
        let env = self.env;
        let is_positive = self.is_positive;
        let use_generic_filtering = self.use_generic_filtering;
        let constraint_from_class_literal = |class: ClassLiteral<'db>| {
            let specialization = if use_generic_filtering {
                class.unknown_specialization(db)
            } else {
                class.top_materialization(db)
            };
            let constraint = match self.function {
                ClassInfoConstraintFunction::IsInstance => Type::instance(db, env, specialization),
                ClassInfoConstraintFunction::IsSubclass => {
                    SubclassOfType::from(db, env, specialization)
                }
            };

            if use_generic_filtering {
                constraint
            } else {
                // Strict positive narrowing and negative narrowing both cover every
                // materialization. Materialize the whole type, including gradual protocol members.
                constraint.top_materialization(db, env)
            }
        };

        match classinfo {
            Type::RecursiveVar(_) => {
                unreachable!("semantic operation on an unbound recursive variable")
            }
            Type::TypeAlias(alias) => self.generate(db, alias.value_type(db)),
            Type::Recursive(recursive) => {
                self.generate(db, recursive.unfold(db, env).into_unfolded()?)
            }
            Type::ClassLiteral(class_literal) => Some(constraint_from_class_literal(class_literal)),
            Type::SubclassOf(subclass_of_ty) => {
                // We can't narrow negatively from a `SubclassOf` type. `if !isinstance(x, y)`
                // where `y: type[A]` doesn't ensure that `x` is not an instance of `A`, because
                // `y` could be some subclass of `A`.
                if !is_positive {
                    return None;
                }

                match subclass_of_ty.subclass_of() {
                    SubclassOfInner::Class(ClassType::NonGeneric(class_literal)) => {
                        Some(constraint_from_class_literal(class_literal))
                    }
                    // It's not valid to use a generic alias as the second argument to `isinstance()` or `issubclass()`,
                    // e.g. `isinstance(x, list[int])` fails at runtime.
                    SubclassOfInner::Class(ClassType::Generic(_)) => None,
                    SubclassOfInner::Dynamic(dynamic) => Some(Type::Dynamic(dynamic)),
                    // TODO: This narrowing is not fully sound:
                    // - `type[protocol]` currently admits non-concrete classes, some of which are
                    //   not valid runtime class-info arguments.
                    // - A class can inhabit `type[protocol]` because its metaclass constructs
                    //   protocol-conforming objects even if its nominal instances do not conform.
                    SubclassOfInner::Protocol(protocol) => match self.function {
                        ClassInfoConstraintFunction::IsInstance => {
                            let constraint = Type::ProtocolInstance(protocol);
                            Some(if use_generic_filtering {
                                constraint
                            } else {
                                constraint.top_materialization(db, env)
                            })
                        }
                        ClassInfoConstraintFunction::IsSubclass => Some(classinfo),
                    },
                    SubclassOfInner::TypeVar(bound_typevar) => match self.function {
                        ClassInfoConstraintFunction::IsSubclass => Some(classinfo),
                        ClassInfoConstraintFunction::IsInstance => {
                            Some(Type::TypeVar(bound_typevar))
                        }
                    },
                }
            }
            Type::Dynamic(_) | Type::Divergent(_) => Some(classinfo),
            Type::Intersection(intersection) => {
                // The positive members bound what can match even when negative members rule out
                // some class-info values. That bound does not tell us what must match.
                if !is_positive && !intersection.negative(db).is_empty() {
                    return None;
                }

                // A member such as a parameterized generic alias may yield no constraint.
                // The remaining members can still narrow the subject.
                intersection
                    .bounded_filter_map_positive(db, env, |element| self.generate(db, element))
            }
            Type::Union(union) => union.try_map(db, env, |element| self.generate(db, *element)),
            Type::TypeVar(bound_typevar) => {
                match bound_typevar.typevar(db).bound_or_constraints(db, env)? {
                    TypeVarBoundOrConstraints::UpperBound(bound) => self.generate(db, bound),
                    TypeVarBoundOrConstraints::Constraints(constraints) => {
                        self.generate(db, constraints.as_type(db, env))
                    }
                }
            }

            // It's not valid to use a generic alias as the second argument to `isinstance()` or `issubclass()`,
            // e.g. `isinstance(x, list[int])` fails at runtime.
            Type::GenericAlias(_) => None,

            Type::NominalInstance(nominal) if let Some(tuple) = nominal.tuple_spec(db, env) => {
                UnionType::try_from_elements(
                    db,
                    env,
                    tuple
                        .iter_element_types(db)
                        .map(|element| self.generate(db, element)),
                )
            }

            Type::KnownInstance(KnownInstanceType::UnionType(instance)) => {
                UnionType::try_from_elements(
                    db,
                    env,
                    instance
                        .value_expression_types(db, env)
                        .map(|element| self.generate(db, element)),
                )
            }

            Type::SpecialForm(form) => match form {
                SpecialFormType::LegacyStdlibAlias(alias) => {
                    self.generate(db, alias.aliased_class().to_class_literal(db, env))
                }
                SpecialFormType::Tuple => {
                    self.generate(db, KnownClass::Tuple.to_class_literal(db, env))
                }
                SpecialFormType::Type => {
                    self.generate(db, KnownClass::Type.to_class_literal(db, env))
                }
                // We don't have a good meta-type for `Callable`s right now,
                // so only apply `isinstance()` narrowing, not `issubclass()`
                SpecialFormType::TypingCallable | SpecialFormType::CollectionsAbcCallable => {
                    (self.function == ClassInfoConstraintFunction::IsInstance).then(|| {
                        if use_generic_filtering {
                            Type::Callable(CallableType::unknown(db))
                        } else {
                            Type::Callable(CallableType::top(db))
                        }
                    })
                }

                // `InitVar` is a class at runtime, so can be used in `isinstance()`,
                // but we can't represent internally the type that we should narrow to after an `isinstance()` check,
                // so just intersect with `Any` in those cases.
                SpecialFormType::TypeQualifier(TypeQualifier::InitVar) => Some(Type::any()),

                _ => None,
            },

            Type::AlwaysFalsy
            | Type::AlwaysTruthy
            | Type::EnumComplement(_)
            | Type::LiteralValue(_)
            | Type::BoundMethod(_)
            | Type::BoundSuper(_)
            | Type::Callable(_)
            | Type::DataclassDecorator(_)
            | Type::Never
            | Type::KnownBoundMethod(_)
            | Type::ModuleLiteral(_)
            | Type::FunctionLiteral(_)
            | Type::ProtocolInstance(_)
            | Type::PropertyInstance(_)
            | Type::SlotDescriptor(_)
            | Type::KnownInstance(_)
            | Type::TypeIs(_)
            | Type::TypeGuard(_)
            | Type::TypeForm(_)
            | Type::WrapperDescriptor(_)
            | Type::DataclassTransformer(_)
            | Type::TypedDict(_)
            | Type::NominalInstance(_)
            | Type::NewTypeInstance(_) => None,
        }
    }
}

#[derive(Hash, PartialEq, Debug, Eq, Clone, Copy, get_size2::GetSize, salsa::SalsaValue)]
enum NarrowingOperation<'db> {
    /// Narrow the subject by intersecting it directly with this type.
    Intersection(Type<'db>),
    /// Narrow to this generic type while preserving type arguments already known about the subject.
    GenericFiltering(Type<'db>),
}

impl<'db> NarrowingOperation<'db> {
    const fn ty(self) -> Type<'db> {
        match self {
            Self::Intersection(ty) | Self::GenericFiltering(ty) => ty,
        }
    }
}

#[derive(Hash, PartialEq, Debug, Eq, Clone, get_size2::GetSize, salsa::SalsaValue)]
struct Conjunctions<'db> {
    conjuncts: SmallVec<[NarrowingOperation<'db>; 2]>,
}

impl<'db> Conjunctions<'db> {
    fn singleton(ty: Type<'db>) -> Self {
        Self::from_operation(NarrowingOperation::Intersection(ty))
    }

    fn from_operation(operation: NarrowingOperation<'db>) -> Self {
        Self {
            conjuncts: smallvec![operation],
        }
    }

    fn contains_never(&self) -> bool {
        self.conjuncts
            .iter()
            .any(|conjunct| conjunct.ty().is_never())
    }

    fn and_with(mut self, other: Self) -> Self {
        if self.contains_never() || other.contains_never() {
            return Self::singleton(Type::Never);
        }

        for conjunct in other.conjuncts {
            if !self.conjuncts.contains(&conjunct) {
                self.conjuncts.push(conjunct);
            }
        }
        self
    }

    fn evaluate_constraint_type(
        &self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
    ) -> Type<'db> {
        if self.conjuncts.len() == 1 {
            return self.conjuncts[0].ty();
        }

        // Collapse shared union arms before distributing the next constraint over them.
        self.conjuncts.iter().copied().fold(
            Type::object(),
            |accumulated, conjunct| match conjunct {
                NarrowingOperation::Intersection(ty) => {
                    IntersectionType::from_two_elements(db, env, accumulated, ty)
                }
                NarrowingOperation::GenericFiltering(ty) => {
                    filter_generic_narrowing_constraint(db, env, accumulated, ty)
                }
            },
        )
    }
}

/// Preserve known generic arguments when narrowing a specialized base to one of its subclasses.
///
/// For example, filtering `Sequence[int]` with `list[Unknown]` first infers `list[int]` from
/// the target class's specialized `Sequence` base. Unrelated union arms and intersection elements
/// are still intersected with the original unknown-specialized target.
fn filter_generic_narrowing_constraint<'db>(
    db: &'db dyn Db,
    env: &ProgramEnvironment<'db>,
    subject: Type<'db>,
    target: Type<'db>,
) -> Type<'db> {
    match (subject, target) {
        (Type::Union(union), target) => union.map(db, env, |element| {
            filter_generic_narrowing_constraint(db, env, *element, target)
        }),
        (subject, Type::Union(union)) => union.map(db, env, |element| {
            filter_generic_narrowing_constraint(db, env, subject, *element)
        }),
        (subject, target @ (Type::ProtocolInstance(_) | Type::Callable(_)))
            if subject.is_subtype_of(db, env, target.top_materialization(db, env)) =>
        {
            subject
        }
        (subject, target)
            if is_typed_dict_runtime_domain(db, env, subject)
                && target.nominal_class(db, env).is_some_and(|class| {
                    !class.is_protocol(db)
                        && typed_dict_matches_class_pattern(db, env, class.class_literal(db))
                        && target.is_equivalent_to(
                            db,
                            env,
                            Type::instance(
                                db,
                                env,
                                class.class_literal(db).unknown_specialization(db),
                            ),
                        )
                }) =>
        {
            // A TypedDict is a dictionary at runtime, but intersecting it with the target would
            // expose dict's unrestricted mutations and discard its required-key guarantees.
            subject
        }
        (subject, target) => {
            let specialized_target = match subject {
                Type::Intersection(intersection) => {
                    specialize_narrowing_target_from_intersection(db, env, intersection, target)
                        .or_else(|| {
                            intersection.positive(db).iter().find_map(|element| {
                                specialize_narrowing_target(db, env, *element, target)
                            })
                        })
                }
                _ => specialize_narrowing_target(db, env, subject, target),
            }
            .filter(|specialized| {
                specialized.is_subtype_of(db, env, target.top_materialization(db, env))
            })
            .unwrap_or(target);
            IntersectionType::from_two_elements(db, env, subject, specialized_target)
        }
    }
}

/// Combine the constraints contributed by multiple specialized bases in an intersection.
///
/// For example, if `Both[L, R]` inherits from `Left[L]` and `Right[R]`, narrowing
/// `Left[int] & Right[str]` to `Both` must infer `Both[int, str]`.
fn specialize_narrowing_target_from_intersection<'db>(
    db: &'db dyn Db,
    env: &ProgramEnvironment<'db>,
    intersection: IntersectionType<'db>,
    target: Type<'db>,
) -> Option<Type<'db>> {
    let target_class = target.nominal_class(db, env)?.class_literal(db);
    let generic_context = target_class.generic_context(db)?;
    let target_identity = target_class.identity_specialization(db);

    let compatible_bases: SmallVec<[(ClassType<'db>, ClassType<'db>); 2]> = intersection
        .positive(db)
        .iter()
        .filter_map(|element| {
            let subject_class = element.nominal_class(db, env)?;
            subject_class.into_generic_alias()?;
            let target_base = target_identity
                .iter_mro(db)
                .filter_map(ClassBase::into_class)
                .find(|base| base.class_literal(db) == subject_class.class_literal(db))?;
            Some((target_base, subject_class))
        })
        .collect();

    if compatible_bases.len() < 2 {
        return None;
    }

    let inferable = generic_context.inferable_typevars(db);
    let constraints = ConstraintSetBuilder::new();
    let build = constraints.unlimited();
    let mut base_constraints = compatible_bases
        .into_iter()
        .map(|(target_base, subject_class)| {
            Type::instance(db, env, target_base).when_constraint_set_assignable_to(
                db,
                env,
                Type::instance(db, env, subject_class),
                build,
                inferable,
            )
        });
    let mut combined_constraints = base_constraints.next()?;
    for base_constraint in base_constraints {
        combined_constraints.intersect(db, build, base_constraint);
    }

    let solutions = combined_constraints.solutions(db, env, inferable).ok()?;
    let specialized_class =
        specialize_generic_class_from_solutions(db, env, target_class, solutions)?;
    Some(Type::instance(db, env, specialized_class))
}

fn specialize_narrowing_target<'db>(
    db: &'db dyn Db,
    env: &ProgramEnvironment<'db>,
    subject: Type<'db>,
    target: Type<'db>,
) -> Option<Type<'db>> {
    if let Type::TypeVar(typevar) = subject {
        let bound = match typevar.typevar(db).bound_or_constraints(db, env)? {
            TypeVarBoundOrConstraints::UpperBound(bound) => bound,
            TypeVarBoundOrConstraints::Constraints(constraints) => constraints.as_type(db, env),
        };

        return match bound {
            Type::Union(union) => {
                let mut candidates = UnionBuilder::new(db, env);
                for element in union.elements(db) {
                    if let Some(specialized) =
                        specialize_narrowing_target(db, env, *element, target)
                    {
                        candidates.add_in_place(specialized);
                    }
                }
                (!candidates.is_empty()).then(|| candidates.build())
            }
            Type::Intersection(intersection) => intersection
                .positive(db)
                .iter()
                .find_map(|element| specialize_narrowing_target(db, env, *element, target)),
            bound if bound != subject => specialize_narrowing_target(db, env, bound, target),
            _ => None,
        };
    }

    let (target_class, subject_class, is_subclass) = match target {
        Type::SubclassOf(target) => {
            let SubclassOfInner::Class(target_class) = target.subclass_of() else {
                return None;
            };
            let Type::SubclassOf(subject) = subject else {
                return None;
            };
            let SubclassOfInner::Class(subject_class) = subject.subclass_of() else {
                return None;
            };
            (target_class, subject_class, true)
        }
        _ => (
            target.nominal_class(db, env)?,
            subject.nominal_class(db, env)?,
            false,
        ),
    };

    // An unspecialized class cannot contribute type arguments to the narrowing target.
    subject_class.into_generic_alias()?;

    let target_class =
        if subject_class.is_subtype_of_class_literal(db, target_class.class_literal(db)) {
            subject_class
        } else {
            specialize_generic_class_for_subject(
                db,
                env,
                target_class.class_literal(db),
                subject_class,
            )?
        };

    Some(if is_subclass {
        SubclassOfType::from(db, env, target_class)
    } else {
        Type::instance(db, env, target_class)
    })
}

/// Infer a generic subclass specialization from a specialized base class.
///
/// For example, if `target_class` is `list` and `subject_class` is `Sequence[int]`,
/// this returns the specialized class `list[int]`.
fn specialize_generic_class_for_subject<'db>(
    db: &'db dyn Db,
    env: &ProgramEnvironment<'db>,
    target_class: ClassLiteral<'db>,
    subject_class: ClassType<'db>,
) -> Option<ClassType<'db>> {
    let generic_context = target_class.generic_context(db)?;
    let target_identity = target_class.identity_specialization(db);
    let target_base = target_identity
        .iter_mro(db)
        .filter_map(ClassBase::into_class)
        .find(|base| base.class_literal(db) == subject_class.class_literal(db));

    let (source, target) = if let Some(target_base) = target_base {
        (target_base, subject_class)
    } else if target_class.is_protocol(db) {
        (subject_class, target_identity)
    } else if subject_class.is_protocol(db) {
        (target_identity, subject_class)
    } else {
        return None;
    };

    let constraints = ConstraintSetBuilder::new();
    let inferable = generic_context.inferable_typevars(db);
    let solutions = Type::instance(db, env, source)
        .assignable_solutions_with_inferable(db, env, Type::instance(db, env, target), inferable)
        .solve(db, env, &constraints);

    specialize_generic_class_from_solutions(db, env, target_class, solutions)
}

fn specialize_generic_class_from_solutions<'db>(
    db: &'db dyn Db,
    env: &ProgramEnvironment<'db>,
    target_class: ClassLiteral<'db>,
    solutions: Solutions<'db>,
) -> Option<ClassType<'db>> {
    let generic_context = target_class.generic_context(db)?;
    let Solutions::Constrained(solutions) = solutions else {
        return None;
    };
    let [solution] = solutions.as_slice() else {
        return None;
    };

    let typevars = generic_context.variables(db);
    let unknown_specialization = generic_context.unknown_specialization(db, target_class.known(db));
    let types = typevars
        .clone()
        .map(|typevar| {
            solution
                .solved_typevars
                .iter()
                .find(|binding| binding.bound_typevar == typevar)
                .map(|binding| binding.solution)
                .or_else(|| unknown_specialization.get(db, typevar))
        })
        .collect::<Option<Vec<_>>>()?;
    if types.iter().any(|ty| {
        typevars
            .clone()
            .any(|typevar| ty.references_typevar(db, env, typevar.typevar(db).identity(db)))
    }) {
        return None;
    }

    let specialization = if target_class.is_known(db, KnownClass::Tuple)
        && let [element] = types.as_slice()
    {
        generic_context.specialize_tuple(db, *element, TupleType::homogeneous(db, env, *element))
    } else {
        generic_context.specialize(db, types)
    };

    Some(target_class.apply_specialization(db, |_| specialization))
}

/// Represents narrowing constraints in Disjunctive Normal Form (DNF).
///
/// This is a disjunction (OR) of conjunctions (AND) of constraints.
/// The DNF representation allows us to properly track "replacement" constraints
/// (created by `TypeGuard` types and similar) through boolean operations.
///
/// For example:
/// - `f(x) and g(x)` where f returns `TypeIs[A]` and g returns `TypeGuard[B]`
///   combines `Intersection(A)` and `Replacement(B)` into `Replacement(B)`. It evaluates to `B`
///   because `TypeGuard` replaces previously known type information.
///
/// - `f(x) or g(x)` where f returns `TypeIs[A]` and g returns `TypeGuard[B]`
///   keeps both disjuncts and evaluates to `(P & A) | B`, where `P` is the previously known type.
#[derive(Hash, PartialEq, Debug, Eq, Clone, Default, get_size2::GetSize, salsa::SalsaValue)]
pub(crate) struct NarrowingConstraint<'db>(NarrowingConstraintKind<'db>);

/// Store a single narrowing operation inline; only combined conditions need a separate payload.
#[derive(Hash, PartialEq, Debug, Eq, Clone, Default, get_size2::GetSize, salsa::SalsaValue)]
enum NarrowingConstraintKind<'db> {
    #[default]
    Empty,
    Intersection(NarrowingOperation<'db>),
    Replacement(NarrowingOperation<'db>),
    Combined(Box<CombinedNarrowingConstraint<'db>>),
}

#[derive(Hash, PartialEq, Debug, Eq, Clone, get_size2::GetSize, salsa::SalsaValue)]
struct CombinedNarrowingConstraint<'db> {
    /// Intersection constraints are retained as disjunctions of conjunctions to avoid eagerly
    /// constructing union and intersection types when combining conditions.
    intersection_disjuncts: SmallVec<[Conjunctions<'db>; 1]>,

    /// Replacement constraints, such as `TypeGuard`, replace the previously known type.
    /// An intersection following a replacement still applies within its disjunct.
    replacement_disjuncts: SmallVec<[Conjunctions<'db>; 1]>,
}

/// Successive reads under the same guard often evaluate the same conjunctions,
/// including the type before narrowing. Memoize their complete ordered inputs
/// to avoid interning every intermediate intersection and union comparison.
#[salsa::interned(heap_size=ruff_memory_usage::heap_size)]
struct NarrowingInput<'db> {
    #[returns(copy)]
    program: crate::Program<'db>,
    #[returns(deref)]
    constraint: Box<CombinedNarrowingConstraint<'db>>,
}

impl<'db> NarrowingInput<'db> {
    #[expect(
        clippy::unnecessary_wraps,
        reason = "Salsa supplies None during cycle recovery"
    )]
    fn evaluate(self, db: &'db dyn Db) -> Type<'db> {
        fn evaluate<'db>(db: &'db dyn Db, input: NarrowingInput<'db>) -> Type<'db> {
            let env = ProgramEnvironment::from_program(input.program(db));
            let combined = input.constraint(db);
            let types: SmallVec<[_; 2]> = combined
                .replacement_disjuncts
                .iter()
                .chain(&combined.intersection_disjuncts)
                .map(|conjunctions| conjunctions.evaluate_constraint_type(db, &env))
                .collect();
            UnionType::normalize_place_types(db, &env, &types)
        }

        // Let the underlying relations recover cycles in the original caller.
        #[salsa::tracked(returns(copy), cycle_result=|_, _, _| None, heap_size=ruff_memory_usage::heap_size)]
        fn cached<'db>(db: &'db dyn Db, input: NarrowingInput<'db>) -> Option<Type<'db>> {
            Some(evaluate(db, input))
        }

        cached(db, self).unwrap_or_else(|| evaluate(db, self))
    }
}

/// After a test on `P`, one path excludes `P` and the other must satisfy a
/// guard. For example, after `case P() if isinstance(x, Ready): return`,
/// the bypass excludes `P` and the tested path excludes `Ready`.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash, get_size2::GetSize, salsa::SalsaValue)]
pub(crate) struct ConditionalSplit<'db> {
    excluded: Type<'db>,
    tested_excludes: bool,
    condition: Type<'db>,
}

// Many intersections and subsequent tests can refer to the same class. Walk
// its explicit ancestors once, even when the next test differs across branches.
#[salsa::tracked(
    returns(copy),
    cycle_result=|_, _, _, _| false,
    heap_size=ruff_memory_usage::heap_size,
)]
fn can_merge_nominal<'db>(db: &'db dyn Db, program: crate::Program<'db>, ty: Type<'db>) -> bool {
    let Some(instance) = ty.as_nominal_instance() else {
        return false;
    };
    // On non-generic nominal types, generic filtering has no type arguments
    // to specialize and acts as an ordinary intersection.
    if instance.is_definition_generic(db) {
        return false;
    }

    // The gradual argument can be inherited at any depth. For example, a
    // subclass of Box[Row] where Row inherits list[Any] can materialize as
    // Box[list[int]] on one path and Box[list[str]] on the other.
    let env = &ProgramEnvironment::from_program(program);
    let mut pending = vec![ty];
    let mut arguments = FxHashMap::default();
    let mut ancestors = FxHashSet::default();
    while let Some(term) = pending.pop() {
        let class = match term {
            // A subclass of Any is assignable to every specialization too.
            Type::NominalInstance(instance) if !instance.inherits_from_explicit_any() => {
                instance.class(db, env)
            }
            Type::Union(union) => {
                pending.extend_from_slice(union.elements(db));
                continue;
            }
            Type::Intersection(intersection) => {
                pending.extend(intersection.iter_positive(db));
                pending.extend(intersection.iter_negative(db));
                continue;
            }
            Type::Never => continue,
            Type::LiteralValue(literal) if !literal.is_enum() => continue,
            // Keep the split for gradual arguments and types we cannot inspect.
            _ => return false,
        };
        // An exact cycle (such as str inheriting Sequence[str]) adds nothing.
        // Stop on a different specialization, which can grow without bound.
        if let Some(previous) = arguments.insert(class.class_literal(db), class) {
            if previous != class {
                return false;
            }
            continue;
        }

        // The MRO can omit specializations contributed by other bases.
        for ancestor in class.iter_explicit_ancestors_if(db, env, |base| ancestors.insert(base)) {
            let Some(specialization) = ancestor.specialization(db) else {
                continue;
            };
            pending.extend_from_slice(specialization.types(db));
            if let Some(tuple) = specialization.tuple(db) {
                pending.extend(tuple.iter_element_types(db));
            }
        }
    }
    true
}

impl<'db> ConditionalSplit<'db> {
    // Keeping the split can help call checking and overload resolution.
    // Only give up those distinctions when the next test can split many pairs.
    const MAX_PAIRS: usize = 16;

    pub(crate) fn repeated_test(self, next: Self) -> Option<Type<'db>> {
        (self.condition == next.condition && self.excluded != next.excluded)
            .then_some(next.excluded)
    }

    pub(crate) fn is_wide(db: &'db dyn Db, ty: Type<'db>) -> bool {
        ty.as_union()
            .is_some_and(|union| union.elements(db).len() > Self::MAX_PAIRS)
    }

    pub(crate) fn new(
        db: &'db dyn Db,
        tested: &NarrowingConstraint<'db>,
        bypass: &NarrowingConstraint<'db>,
        condition: Type<'db>,
    ) -> Option<Self> {
        let tested = tested.intersection_target()?;
        let bypass = bypass.intersection_target()?;
        let exclusion = |ty| match ty {
            Type::Intersection(i) if i.is_simple_negation(db) => i.iter_negative(db).next(),
            _ => None,
        };
        let (excluded, tested_excludes) = if exclusion(bypass) == Some(tested) {
            (tested, false)
        } else if exclusion(tested) == Some(bypass) {
            (bypass, true)
        } else {
            return None;
        };
        Some(Self {
            excluded,
            tested_excludes,
            condition,
        })
    }

    /// If `S` already satisfies the guard, the two paths `S & ~P` and `S & P`
    /// cover all of `S`. Combine such pairs before the next test with the same
    /// guard if that test could split a member of more than `MAX_PAIRS` pairs.
    /// For example, a following `case object()` matches all of `S`, so we can
    /// keep the distinction between `S & P` and `S & ~P` without further growth.
    pub(crate) fn join(
        self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        tested: Type<'db>,
        bypass: Type<'db>,
        next_test: Type<'db>,
    ) -> Option<Type<'db>> {
        let (negative, positive) = if self.tested_excludes {
            (tested, bypass)
        } else {
            (bypass, tested)
        };
        let positive = positive.as_union()?.elements(db);
        let negative = negative.as_union()?.elements(db);
        let program = env.program(db);
        let can_merge = |term| can_merge_nominal(db, program, term);
        if ![self.condition, self.excluded, next_test]
            .into_iter()
            .chain(positive.iter().chain(negative).copied())
            .all(|ty| match ty {
                Type::Intersection(i) => i
                    .iter_positive(db)
                    .chain(i.iter_negative(db))
                    .all(can_merge),
                _ => can_merge(ty),
            })
        {
            return None;
        }

        // If the input already includes Q & S, it covers the Q part of
        // any arm that is a subtype of S. The same holds for ~Q & S.
        // For example, P & Q covers the Q part of every subclass of P.
        // Keep the S terms to check coverage without expanding the union.
        let mut covers = Vec::new();
        for &arm in positive.iter().chain(negative) {
            if arm == next_test {
                return None;
            }
            if let Type::Intersection(i) = arm
                && i.iter_positive(db)
                    .chain(i.iter_negative(db))
                    .any(|term| term == next_test)
            {
                let mut rest = IntersectionBuilder::new(db, env)
                    .positive_elements(i.iter_positive(db).filter(|&term| term != next_test));
                for term in i.iter_negative(db).filter(|&term| term != next_test) {
                    rest.add_negative_in_place(term);
                }
                covers.push(rest.build());
            }
        }
        let can_split = |arm: Type<'db>| {
            !arm.is_subtype_of(db, env, next_test)
                && !arm.is_disjoint_from(db, env, next_test)
                && !covers.iter().any(|&rest| arm.is_subtype_of(db, env, rest))
        };

        // The two intersections can list their terms in different orders.
        let mut terms = FxIndexSet::default();
        let mut key = |ty: Type<'db>| {
            let mut ids = SmallVec::<[usize; 8]>::new();
            let mut add = |term| ids.push(terms.insert_full(term).0);
            if let Type::Intersection(i) = ty {
                for t in i.iter_positive(db) {
                    add((true, t));
                }
                for t in i.iter_negative(db) {
                    add((false, t));
                }
            } else {
                add((true, ty));
            }
            ids.sort_unstable();
            ids
        };
        let mut remaining: FxIndexMap<_, _> =
            positive.iter().map(|&ty| (key(ty), Some(ty))).collect();
        let mut take_counterpart = |common, negative_arm| {
            let counterpart = IntersectionType::from_two_elements(db, env, common, self.excluded);
            remaining
                .get_mut(&key(counterpart))?
                .take_if(|&mut positive_arm| can_split(negative_arm) || can_split(positive_arm))
        };

        // Start with the exclusion. Intersecting a base class with its subclass
        // can erase the base class, so removing the subclass from the positive
        // alternative wouldn't necessarily recover the common type.
        let mut merged = Vec::with_capacity(negative.len());
        let mut pairs = 0;
        for &ty in negative {
            if let Some(common) = remove_covered_exclusions(db, env, ty, |t| t == self.excluded)
                && common.is_subtype_of(db, env, self.condition)
                // Growth requires a new partition within at least one existing arm.
                && take_counterpart(common, ty).is_some()
            {
                merged.push(common);
                pairs += 1;
            } else {
                merged.push(ty);
            }
        }
        if pairs <= Self::MAX_PAIRS {
            return None;
        }
        Some(UnionType::from_elements(
            db,
            env,
            merged.into_iter().chain(remaining.into_values().flatten()),
        ))
    }
}

impl<'db> NarrowingConstraint<'db> {
    /// Return the target of a single intersection or generic filtering operation.
    /// A replacement such as `TypeGuard` discards the input instead.
    pub(crate) fn intersection_target(&self) -> Option<Type<'db>> {
        let NarrowingConstraintKind::Intersection(operation) = self.0 else {
            return None;
        };
        Some(operation.ty())
    }

    /// Create an "intersection" constraint: the previous type will be
    /// intersected with this constraint
    pub(crate) fn intersection(constraint: Type<'db>) -> Self {
        Self(NarrowingConstraintKind::Intersection(
            NarrowingOperation::Intersection(constraint),
        ))
    }

    /// Create an intersection constraint that preserves generic arguments already known about
    /// the subject when narrowing it to a subclass.
    fn generic_filtering(constraint: Type<'db>) -> Self {
        Self(NarrowingConstraintKind::Intersection(
            NarrowingOperation::GenericFiltering(constraint),
        ))
    }

    /// Create a "replacement" constraint: the previous type will be
    /// replaced wholesale with this constraint
    fn replacement(constraint: Type<'db>) -> Self {
        Self(NarrowingConstraintKind::Replacement(
            NarrowingOperation::Intersection(constraint),
        ))
    }

    fn from_disjuncts(
        intersection_disjuncts: SmallVec<[Conjunctions<'db>; 1]>,
        replacement_disjuncts: SmallVec<[Conjunctions<'db>; 1]>,
    ) -> Self {
        match (
            intersection_disjuncts.as_slice(),
            replacement_disjuncts.as_slice(),
        ) {
            ([], []) => Self(NarrowingConstraintKind::Empty),
            ([conjunctions], []) if let [operation] = conjunctions.conjuncts.as_slice() => {
                Self(NarrowingConstraintKind::Intersection(*operation))
            }
            ([], [conjunctions]) if let [operation] = conjunctions.conjuncts.as_slice() => {
                Self(NarrowingConstraintKind::Replacement(*operation))
            }
            _ => Self(NarrowingConstraintKind::Combined(Box::new(
                CombinedNarrowingConstraint {
                    intersection_disjuncts,
                    replacement_disjuncts,
                },
            ))),
        }
    }

    fn into_disjuncts(
        self,
    ) -> (
        SmallVec<[Conjunctions<'db>; 1]>,
        SmallVec<[Conjunctions<'db>; 1]>,
    ) {
        match self.0 {
            NarrowingConstraintKind::Empty => (smallvec![], smallvec![]),
            NarrowingConstraintKind::Intersection(operation) => (
                smallvec_inline![Conjunctions::from_operation(operation)],
                smallvec![],
            ),
            NarrowingConstraintKind::Replacement(operation) => (
                smallvec![],
                smallvec_inline![Conjunctions::from_operation(operation)],
            ),
            NarrowingConstraintKind::Combined(combined) => (
                combined.intersection_disjuncts,
                combined.replacement_disjuncts,
            ),
        }
    }

    fn has_intersection_disjuncts(&self) -> bool {
        match &self.0 {
            NarrowingConstraintKind::Intersection(_) => true,
            NarrowingConstraintKind::Combined(combined) => {
                !combined.intersection_disjuncts.is_empty()
            }
            NarrowingConstraintKind::Empty | NarrowingConstraintKind::Replacement(_) => false,
        }
    }

    fn disjuncts(&self, intersection: bool) -> impl Iterator<Item = Cow<'_, Conjunctions<'db>>> {
        let single = match (intersection, &self.0) {
            (true, NarrowingConstraintKind::Intersection(operation))
            | (false, NarrowingConstraintKind::Replacement(operation)) => {
                Some(Conjunctions::from_operation(*operation))
            }
            _ => None,
        };
        let combined = match (intersection, &self.0) {
            (true, NarrowingConstraintKind::Combined(combined)) => {
                combined.intersection_disjuncts.as_slice()
            }
            (false, NarrowingConstraintKind::Combined(combined)) => {
                combined.replacement_disjuncts.as_slice()
            }
            _ => &[],
        };

        single
            .into_iter()
            .map(Cow::Owned)
            .chain(combined.iter().map(Cow::Borrowed))
    }

    /// Merge two constraints, taking their intersection but respecting "replacement" semantics (with
    /// `other` winning)
    pub(crate) fn merge_constraint_and(&self, other: Self) -> Self {
        // Distribute AND over OR: (A1 | A2 | ...) AND (B1 | B2 | ...)
        // becomes (A1 & B1) | (A1 & B2) | ... | (A2 & B1) | ...
        //
        // In our representation, the RHS `replacement_disjuncts` will all clobber the LHS disjuncts
        // when they are `and`ed, so they'll just stay as is.
        //
        // The thing we actually need to deal with is the RHS `intersection_disjuncts`. Each RHS
        // disjunct gets intersected with each LHS disjunct, producing the cartesian product.
        // This is still deferred as conjunction lists.
        //
        // We also intersect each LHS `replacement_disjunct` with every RHS intersection disjunct
        // to form new additional `replacement_disjuncts`.
        if !other.has_intersection_disjuncts() {
            return other;
        }

        let (other_intersection_disjuncts, mut new_replacement_disjuncts) = other.into_disjuncts();
        let mut new_intersection_disjuncts = smallvec![];
        for intersection_disjunct in self.disjuncts(true) {
            for other_intersection_disjunct in &other_intersection_disjuncts {
                let merged = intersection_disjunct
                    .as_ref()
                    .clone()
                    .and_with(other_intersection_disjunct.clone());
                if !new_intersection_disjuncts.contains(&merged) {
                    new_intersection_disjuncts.push(merged);
                }
            }
        }

        let mut additional_replacement_disjuncts: SmallVec<[Conjunctions<'db>; 1]> = smallvec![];
        for replacement_disjunct in self.disjuncts(false) {
            for other_intersection_disjunct in &other_intersection_disjuncts {
                let merged = replacement_disjunct
                    .as_ref()
                    .clone()
                    .and_with(other_intersection_disjunct.clone());
                if !additional_replacement_disjuncts.contains(&merged) {
                    additional_replacement_disjuncts.push(merged);
                }
            }
        }

        new_replacement_disjuncts.extend(additional_replacement_disjuncts);

        Self::from_disjuncts(new_intersection_disjuncts, new_replacement_disjuncts)
    }

    /// Merge two constraints with OR semantics (union/disjunction).
    fn merge_constraint_or(&mut self, other: Self) {
        if let NarrowingConstraintKind::Combined(combined) = &mut self.0 {
            let (intersection_disjuncts, replacement_disjuncts) = other.into_disjuncts();
            combined
                .intersection_disjuncts
                .extend(intersection_disjuncts);
            combined.replacement_disjuncts.extend(replacement_disjuncts);
            return;
        }

        let (mut intersection_disjuncts, mut replacement_disjuncts) =
            std::mem::take(self).into_disjuncts();
        let (other_intersection_disjuncts, other_replacement_disjuncts) = other.into_disjuncts();
        intersection_disjuncts.extend(other_intersection_disjuncts);
        replacement_disjuncts.extend(other_replacement_disjuncts);
        *self = Self::from_disjuncts(intersection_disjuncts, replacement_disjuncts);
    }

    /// Evaluate the type this effectively constrains to
    ///
    /// Forgets whether each constraint originated from a `replacement` disjunct or not
    pub(crate) fn evaluate_constraint_type(
        self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
    ) -> Type<'db> {
        match self.0 {
            NarrowingConstraintKind::Intersection(operation)
            | NarrowingConstraintKind::Replacement(operation) => {
                let mut union = UnionBuilder::new(db, env);
                union.add_in_place(operation.ty());
                union.build()
            }
            NarrowingConstraintKind::Empty => Type::Never,
            NarrowingConstraintKind::Combined(combined) => {
                // A single guard already forms a conjunction with the original type.
                // Avoid retaining that pair when neither operand is a union to distribute.
                if let ([pair], []) | ([], [pair]) = (
                    combined.intersection_disjuncts.as_slice(),
                    combined.replacement_disjuncts.as_slice(),
                ) && let [
                    NarrowingOperation::Intersection(left),
                    NarrowingOperation::Intersection(right),
                ] = pair.conjuncts.as_slice()
                    && !left.is_union()
                    && !right.is_union()
                {
                    let ty = pair.evaluate_constraint_type(db, env);
                    return UnionType::normalize_place_types(db, env, &[ty]);
                }
                NarrowingInput::new(db, env.program(db), combined).evaluate(db)
            }
        }
    }
}

impl<'db> From<Type<'db>> for NarrowingConstraint<'db> {
    fn from(constraint: Type<'db>) -> Self {
        Self::intersection(constraint)
    }
}

type NarrowingConstraints<'db> = FxHashMap<ScopedPlaceId, NarrowingConstraint<'db>>;
type FrozenNarrowingConstraints<'db> = FrozenMap<ScopedPlaceId, NarrowingConstraint<'db>>;

/// The narrowing constraints contributed by a match pattern.
///
/// An impossible alternative is omitted from an OR pattern, while a possible alternative with no
/// constraints prevents the OR pattern from narrowing.
enum PatternNarrowingResult<'db> {
    Impossible,
    Possible(Option<NarrowingConstraints<'db>>),
}

impl<'db> PatternNarrowingResult<'db> {
    fn merge_alternatives(
        alternatives: impl Iterator<Item = Self>,
        merge_constraints: fn(
            Option<NarrowingConstraints<'db>>,
            Option<NarrowingConstraints<'db>>,
        ) -> Option<NarrowingConstraints<'db>>,
    ) -> Self {
        let mut alternatives = alternatives.filter_map(|alternative| match alternative {
            Self::Impossible => None,
            Self::Possible(constraints) => Some(constraints),
        });
        let Some(first) = alternatives.next() else {
            return Self::Impossible;
        };

        Self::Possible(alternatives.fold(first, merge_constraints))
    }

    fn into_constraints(self) -> Option<NarrowingConstraints<'db>> {
        match self {
            Self::Impossible | Self::Possible(None) => None,
            Self::Possible(Some(constraints)) => Some(constraints),
        }
    }
}

#[derive(PartialEq, Eq, get_size2::GetSize, salsa::SalsaValue)]
enum ExpressionNarrowingConstraints<'db> {
    Inferred {
        positive: Option<FrozenNarrowingConstraints<'db>>,
        negative: Option<FrozenNarrowingConstraints<'db>>,
    },
    /// A predicate's type is not yet available during cycle recovery. The semantic index already
    /// restricts narrowing to places this predicate could affect, so the fallback applies to any
    /// requested place until inference resolves the predicate.
    Provisional,
}

impl<'db> ExpressionNarrowingConstraints<'db> {
    fn get(&self, place: ScopedPlaceId, is_positive: bool) -> Option<NarrowingConstraint<'db>> {
        match self {
            Self::Provisional => Some(NarrowingConstraint::intersection(Type::pending_narrowing())),
            Self::Inferred { positive, negative } => if is_positive { positive } else { negative }
                .as_ref()?
                .get(&place)
                .cloned(),
        }
    }
}

fn insert_narrowing_constraint<'db>(
    constraints: &mut NarrowingConstraints<'db>,
    place: ScopedPlaceId,
    constraint: NarrowingConstraint<'db>,
) {
    constraints
        .entry(place)
        .and_modify(|existing| {
            *existing = existing.merge_constraint_and(constraint.clone());
        })
        .or_insert(constraint);
}

/// Merge constraints with AND semantics (intersection/conjunction).
///
/// When we have `constraint1 & constraint2`, we need to distribute AND over the OR
/// in the DNF representations:
/// `(A | B) & (C | D)` becomes `(A & C) | (A & D) | (B & C) | (B & D)`
///
/// For each conjunction pair, we:
/// - Take the right conjunct if it has a `replacement`
/// - Intersect the constraints normally otherwise
fn merge_constraints_and<'db>(
    into: &mut NarrowingConstraints<'db>,
    from: NarrowingConstraints<'db>,
) {
    #[expect(
        clippy::iter_over_hash_type,
        reason = "constraints for distinct places are merged independently"
    )]
    for (key, from_constraint) in from {
        match into.entry(key) {
            Entry::Occupied(mut entry) => {
                let into_constraint = entry.get();

                entry.insert(into_constraint.merge_constraint_and(from_constraint));
            }
            Entry::Vacant(entry) => {
                entry.insert(from_constraint);
            }
        }
    }
}

/// Merge constraints with OR semantics (union/disjunction).
///
/// When we have `constraint1 OR constraint2`, we simply concatenate the disjuncts
/// from both constraints: `(A | B) OR (C | D)` becomes `A | B | C | D`
///
/// However, if a place appears in only one branch of the OR, we need to widen it
/// to `object` in the overall result (because the other branch doesn't constrain it).
fn merge_constraints_or<'db>(
    into: &mut NarrowingConstraints<'db>,
    from: NarrowingConstraints<'db>,
) {
    // For places that appear in `into` but not in `from`, widen to object
    into.retain(|key, _| from.contains_key(key));

    #[expect(
        clippy::iter_over_hash_type,
        reason = "constraints for distinct places are merged independently"
    )]
    for (key, from_constraint) in from {
        match into.entry(key) {
            Entry::Occupied(mut entry) => {
                let into_constraint = entry.get_mut();
                into_constraint.merge_constraint_or(from_constraint);
            }
            Entry::Vacant(_) => {
                // Place only appears in `from`, not in `into`. No constraint needed.
            }
        }
    }
}

/// Return the type established by a successful class pattern.
///
/// This also handles indirect class expressions such as `PatternClass: type[A]`. It is only a
/// positive constraint: failing to match `PatternClass()` does not exclude every `A`, because the
/// value of `PatternClass` may be a subclass of `A`.
fn positive_class_pattern_type<'db>(
    db: &'db dyn Db,
    env: &ProgramEnvironment<'db>,
    class_expression_ty: Type<'db>,
    use_generic_filtering: bool,
) -> Option<Type<'db>> {
    match class_expression_ty {
        Type::SpecialForm(SpecialFormType::CollectionsAbcCallable) => {
            Some(if use_generic_filtering {
                Type::Callable(CallableType::unknown(db))
            } else {
                Type::Callable(CallableType::top(db))
            })
        }
        _ if class_expression_ty.is_assignable_to(
            db,
            env,
            KnownClass::Type.to_instance(db, env),
        ) =>
        {
            ClassInfoConstraintFunction::IsInstance.generate_constraint(
                db,
                env,
                class_expression_ty,
                true,
                use_generic_filtering,
            )
        }
        _ => None,
    }
}

/// Refine an exact tuple with the element types established by an exact sequence pattern.
///
/// As elsewhere in tuple-pattern narrowing, this assumes that values represented by a `tuple[...]`
/// annotation preserve the builtin relationship between iteration and indexing. Statically known
/// tuple subclasses are not refined here.
///
/// Gradual tuple elements retain their uncertainty through intersection with the observed pattern
/// type. For example, matching `tuple[Any]` against `[str()]` produces `tuple[Any & str]`.
///
/// In the example below, `subject_ty` is `tuple[int | str]`, `pattern_element_types` is `[str]`,
/// and the refined type returned is `tuple[str]`.
///
/// ```python
/// def f(value: tuple[int | str]) -> None:
///     match value:
///         case [str()]:
///             reveal_type(value)  # tuple[str]
/// ```
fn refine_exact_tuple_for_sequence_pattern<'db>(
    db: &'db dyn Db,
    env: &ProgramEnvironment<'db>,
    subject_ty: Type<'db>,
    pattern_element_types: &[Type<'db>],
) -> Option<Type<'db>> {
    let tuple = subject_ty.exact_tuple_instance_spec(db)?;
    let pattern_tuple = TupleSpec::heterogeneous(pattern_element_types.iter().copied());
    Some(
        TupleSpecBuilder::from(tuple.as_ref())
            .intersect(db, env, &pattern_tuple)
            .map_or(Type::Never, |refined| {
                Type::tuple(TupleType::new(db, env, &refined.build()))
            }),
    )
}

/// Return a type that contains every value that can match `pattern`.
///
/// For example, given:
///
/// ```python
/// def f(x: list[object]):
///     match x:
///         case [int(real=0)]:
///             reveal_type(x)
/// ```
///
/// Every `x` that matches `[int(real=0)]` must be a one-element sequence
/// containing an `int`. We can represent this information in the returned
/// type; however, that type omits the `real=0` constraint, and so includes
/// values like `[1]`, which do not match the pattern. In other words, the
/// returned type may include values that do not match, but it must include
/// every value that does.
fn necessary_match_pattern_type<'db>(
    db: &'db dyn Db,
    env: &ProgramEnvironment<'db>,
    pattern: &PatternPredicateKind<'db>,
) -> Type<'db> {
    match pattern {
        PatternPredicateKind::Singleton(singleton) => singleton_pattern_type(db, env, *singleton),
        PatternPredicateKind::Class(kind) => positive_class_pattern_type(
            db,
            env,
            infer_same_file_expression_type(db, kind.class, TypeContext::default()),
            false,
        )
        .unwrap_or_else(Type::object),
        PatternPredicateKind::Mapping(_) => mapping_pattern_type(db, env),
        PatternPredicateKind::Sequence(kind) => necessary_sequence_pattern_type(db, env, kind),
        PatternPredicateKind::Or(predicates) => UnionType::from_elements(
            db,
            env,
            predicates
                .iter()
                .map(|predicate| necessary_match_pattern_type(db, env, predicate)),
        ),
        PatternPredicateKind::As(pattern, _) => pattern
            .as_deref()
            .map(|pattern| necessary_match_pattern_type(db, env, pattern))
            .unwrap_or_else(Type::object),
        PatternPredicateKind::Value(_) | PatternPredicateKind::Star(_) => Type::object(),
    }
}

/// Preserve the sequence element constraints that can be addressed at fixed indices.
fn necessary_sequence_pattern_type<'db>(
    db: &'db dyn Db,
    env: &ProgramEnvironment<'db>,
    kind: &SequencePatternPredicateKind<'db>,
) -> Type<'db> {
    if let Some((prefix_patterns, suffix_patterns)) = kind.split_around_star() {
        let prefix_element_types = prefix_patterns
            .iter()
            .map(|pattern| necessary_match_pattern_type(db, env, pattern));
        let suffix_element_types = suffix_patterns
            .iter()
            .map(|pattern| necessary_match_pattern_type(db, env, pattern));

        starred_sequence_pattern_type(db, env, prefix_element_types, suffix_element_types)
    } else {
        let element_types = kind
            .patterns
            .iter()
            .map(|pattern| necessary_match_pattern_type(db, env, pattern));
        exact_sequence_pattern_type(db, env, element_types)
    }
}

/// A comparison with an integer length, expressed as a required or excluded ordering.
/// For example, `<=` excludes `Ordering::Greater`.
#[derive(Clone, Copy)]
struct LengthComparison {
    ordering: Ordering,
    is_positive: bool,
}

impl LengthComparison {
    fn from_op(op: ast::CmpOp, is_positive: bool) -> Option<Self> {
        let (ordering, matches_ordering) = match op {
            ast::CmpOp::Eq => (Ordering::Equal, true),
            ast::CmpOp::NotEq => (Ordering::Equal, false),
            ast::CmpOp::Lt => (Ordering::Less, true),
            ast::CmpOp::LtE => (Ordering::Greater, false),
            ast::CmpOp::Gt => (Ordering::Greater, true),
            ast::CmpOp::GtE => (Ordering::Less, false),
            _ => return None,
        };
        Some(Self {
            ordering,
            is_positive: matches_ordering == is_positive,
        })
    }

    fn reflected(self) -> Self {
        Self {
            ordering: self.ordering.reverse(),
            ..self
        }
    }

    fn is_equality(self) -> bool {
        self.ordering == Ordering::Equal && self.is_positive
    }

    fn matches(self, actual: i128, expected: i64) -> bool {
        (actual.cmp(&i128::from(expected)) == self.ordering) == self.is_positive
    }

    fn matches_tuple_length(self, actual: TupleLength, expected: i64) -> bool {
        match actual {
            TupleLength::Fixed(actual) => self.matches(actual as i128, expected),
            TupleLength::Variable(..) => {
                let minimum = actual.minimum() as i128;
                let expected = i128::from(expected);
                match (self.ordering, self.is_positive) {
                    (Ordering::Equal, true) | (Ordering::Greater, false) => minimum <= expected,
                    (Ordering::Less, true) => minimum < expected,
                    // An unbounded tuple can exceed any upper bound or differ from any exact length.
                    _ => true,
                }
            }
        }
    }
}

struct NarrowingConstraintsBuilder<'db, 'ast> {
    db: &'db dyn Db,
    env: ProgramEnvironment<'db>,
    module: &'ast ParsedModuleRef,
    predicate: PredicateNode<'db>,
    is_positive: bool,
    is_provisional: bool,
}

impl<'db, 'ast> NarrowingConstraintsBuilder<'db, 'ast> {
    fn new(
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        module: &'ast ParsedModuleRef,
        predicate: PredicateNode<'db>,
        is_positive: bool,
    ) -> Self {
        Self {
            db,
            env: env.clone(),
            module,
            predicate,
            is_positive,
            is_provisional: false,
        }
    }

    fn finish(&mut self) -> Option<FrozenNarrowingConstraints<'db>> {
        let constraints: Option<NarrowingConstraints<'db>> = match self.predicate {
            PredicateNode::Expression(expression) => {
                self.evaluate_expression_predicate(expression, self.is_positive)
            }
            PredicateNode::Pattern(pattern) => {
                self.evaluate_pattern_predicate(pattern, self.is_positive)
            }
            PredicateNode::SubjectElementPattern(subject_element) => {
                self.evaluate_subject_element_pattern(subject_element)
            }
            PredicateNode::ContextManagerSuppresses { .. }
            | PredicateNode::FinallyNormalPathImpossible { .. }
            | PredicateNode::IsNonTerminalCall(_) => return None,
            PredicateNode::IsNonEmptyIterable(_) => return None,
            PredicateNode::OrPatternAlternative(_) => return None,
            PredicateNode::StarImportPlaceholder(_) => return None,
        };

        constraints.map(FrozenNarrowingConstraints::from)
    }

    fn evaluate_expression_predicate(
        &mut self,
        expression: Expression<'db>,
        is_positive: bool,
    ) -> Option<NarrowingConstraints<'db>> {
        let db = self.db;
        let expression_node = expression.node_ref(db).node(self.module);
        self.evaluate_expression_node_predicate(expression_node, expression, is_positive)
    }

    fn evaluate_expression_node_predicate(
        &mut self,
        expression_node: &ruff_python_ast::Expr,
        expression: Expression<'db>,
        is_positive: bool,
    ) -> Option<NarrowingConstraints<'db>> {
        let db = self.db;
        match expression_node {
            ast::Expr::Name(name) => {
                let index = semantic_index(db, expression.program_file(db));
                let constraints = self.evaluate_simple_expr(expression_node, is_positive);
                if let Some(alias_predicate) = index.narrowing_alias_predicate(expression_node)
                    && self.is_valid_alias(name, expression, alias_predicate, is_positive)
                {
                    let aliased_constraints =
                        self.evaluate_expression_predicate(alias_predicate.expression, is_positive);
                    // For example, suppose we have an alias `is_none = x is None`.
                    // When this alias is used for narrowing, that is, within a block like `if is_none: ...`,
                    // both the constraint `is_none: Literal[True]` and the constraint `x: None` should be imposed.
                    // The former is `constraints` and the latter is `aliased_constraints`.
                    Self::merge_optional_constraints_and(constraints, aliased_constraints)
                } else {
                    constraints
                }
            }
            ast::Expr::Attribute(attribute) => {
                let constraints = self.evaluate_simple_expr(expression_node, is_positive);
                let inference = infer_expression_types(db, expression, TypeContext::default());
                let nominal_constraints = self
                    .narrow_nominal_attribute_by_truthiness(
                        inference.expression_type(&*attribute.value),
                        &attribute.value,
                        attribute.attr.id(),
                        is_positive,
                    )
                    .map(|(place, constraint)| {
                        NarrowingConstraints::from_iter([(place, constraint)])
                    });

                Self::merge_optional_constraints_and(constraints, nominal_constraints)
            }
            ast::Expr::Subscript(subscript) => {
                let constraints = self.evaluate_simple_expr(expression_node, is_positive);
                let inference = infer_expression_types(db, expression, TypeContext::default());
                let subscript_constraints = self
                    .narrow_typeddict_subscript_by_truthiness(
                        inference.expression_type(&*subscript.value),
                        &subscript.value,
                        inference.expression_type(&*subscript.slice),
                        is_positive,
                    )
                    .or_else(|| {
                        self.narrow_tuple_subscript_by_truthiness(inference, subscript, is_positive)
                    })
                    .map(|(place, constraint)| {
                        NarrowingConstraints::from_iter([(place, constraint)])
                    });

                Self::merge_optional_constraints_and(constraints, subscript_constraints)
            }
            ast::Expr::Compare(expr_compare) => {
                self.evaluate_expr_compare(expr_compare, expression, is_positive)
            }
            ast::Expr::Call(expr_call) => {
                self.evaluate_expr_call(expr_call, expression, is_positive)
            }
            ast::Expr::UnaryOp(unary_op) if unary_op.op == ast::UnaryOp::Not => {
                self.evaluate_expression_node_predicate(&unary_op.operand, expression, !is_positive)
            }
            ast::Expr::BoolOp(bool_op) => self.evaluate_bool_op(bool_op, expression, is_positive),
            ast::Expr::If(expr_if) => self.evaluate_expr_if(expr_if, expression, is_positive),
            ast::Expr::Named(expr_named) => {
                self.evaluate_expr_named(expr_named, expression, is_positive)
            }
            _ => None,
        }
    }

    /// Check that the alias still describes the narrowed places and that every binding that can
    /// produce this outcome evaluates the recorded alias.
    fn is_valid_alias(
        &self,
        name: &ast::ExprName,
        expression: Expression<'db>,
        alias: &NarrowingAliasPredicate<'db>,
        is_positive: bool,
    ) -> bool {
        let db = self.db;
        let scope = expression.scope(db);
        let index = semantic_index(db, expression.program_file(db));
        let use_def = index.use_def_map(db, scope.file_scope_id(db));

        let mut visited_headers = FxHashSet::default();
        if alias
            .intervening_loop_headers
            .iter()
            .filter_map(|id| use_def.definition(*id).definition())
            .any(|definition| self.loop_header_rebinds_target(definition, &mut visited_headers))
        {
            return false;
        }

        let alias_key = ExpressionNodeKey::from(alias.expression.node_ref(db).node(self.module));
        // An unbound local raises before the condition is evaluated. Other scopes can fall back
        // to a different binding, such as a global with the same name in a class body.
        let unbound_is_terminal = scope.node(db).scope_kind().is_function_like()
            && index
                .place_table(scope.file_scope_id(db))
                .symbol_by_name(name.id.as_str())
                .is_some_and(Symbol::is_local);

        use_def
            .bindings_at_use(name.scoped_use_id(db, expression.program_file(db)))
            .all(|binding| {
                let Some(definition) = binding.binding.definition() else {
                    return unbound_is_terminal
                        || binding_reachability(db, use_def, &binding).is_always_false();
                };
                if self.binding_assigns_alias(definition, alias_key, unbound_is_terminal)
                    || binding_reachability(db, use_def, &binding).is_always_false()
                {
                    return true;
                }
                if matches!(definition.kind(db), DefinitionKind::LoopHeader(_)) {
                    // Inferring a mixed loop header could depend on this predicate itself.
                    return false;
                }

                // A different binding need not prevent narrowing if it cannot produce this
                // outcome: `if not check: check = x is None` still narrows `x` when `check` is false.
                let ty = binding.narrowing_constraint.narrow(
                    db,
                    &self.env,
                    binding_type(db, definition),
                    definition.place(db),
                );
                !ty.bool(db, &self.env).negate_if(!is_positive).may_be_true()
            })
    }

    fn loop_header_rebinds_target(
        &self,
        definition: Definition<'db>,
        visited: &mut FxHashSet<Definition<'db>>,
    ) -> bool {
        if !visited.insert(definition) {
            return false;
        }
        let db = self.db;
        let header = loop_header_reachability(db, definition);
        !header.deleted_reachability.is_always_false()
            || header.reachable_bindings.iter().any(|binding| {
                let definition = binding.definition;
                // A nested header can reach the back edge even when its own writes cannot.
                !definition.kind(db).is_loop_header()
                    || self.loop_header_rebinds_target(definition, visited)
            })
    }

    fn binding_assigns_alias(
        &self,
        definition: Definition<'db>,
        alias: ExpressionNodeKey,
        unbound_is_terminal: bool,
    ) -> bool {
        let db = self.db;
        match definition.kind(db) {
            DefinitionKind::LoopHeader(_) => {
                let loop_header = loop_header_reachability(db, definition);
                (unbound_is_terminal || loop_header.deleted_reachability.is_always_false())
                    && loop_header.reachable_bindings.iter().all(|binding| {
                        self.binding_assigns_alias(binding.definition, alias, unbound_is_terminal)
                    })
            }
            kind => kind
                .value(self.module)
                .is_some_and(|value| ExpressionNodeKey::from(value) == alias),
        }
    }

    fn merge_optional_constraints_and(
        left: Option<NarrowingConstraints<'db>>,
        right: Option<NarrowingConstraints<'db>>,
    ) -> Option<NarrowingConstraints<'db>> {
        match (left, right) {
            (Some(mut left), Some(right)) => {
                merge_constraints_and(&mut left, right);
                Some(left)
            }
            (Some(left), None) => Some(left),
            (None, Some(right)) => Some(right),
            (None, None) => None,
        }
    }

    fn merge_optional_constraints_or(
        left: Option<NarrowingConstraints<'db>>,
        right: Option<NarrowingConstraints<'db>>,
    ) -> Option<NarrowingConstraints<'db>> {
        match (left, right) {
            (Some(mut left), Some(right)) => {
                merge_constraints_or(&mut left, right);
                Some(left)
            }
            _ => None,
        }
    }

    fn evaluate_expr_if(
        &mut self,
        expr_if: &ast::ExprIf,
        expression: Expression<'db>,
        is_positive: bool,
    ) -> Option<NarrowingConstraints<'db>> {
        let db = self.db;
        let test_truthiness = infer_expression_types(db, expression, TypeContext::default())
            .expression_type(&expr_if.test)
            .bool(db, &self.env);

        match test_truthiness {
            Truthiness::Uninhabited => None,
            Truthiness::AlwaysTrue => {
                self.evaluate_expression_node_predicate(&expr_if.body, expression, is_positive)
            }
            Truthiness::AlwaysFalse => {
                self.evaluate_expression_node_predicate(&expr_if.orelse, expression, is_positive)
            }
            Truthiness::Ambiguous => {
                let body_constraints = Self::merge_optional_constraints_and(
                    self.evaluate_expression_node_predicate(&expr_if.test, expression, true),
                    self.evaluate_expression_node_predicate(&expr_if.body, expression, is_positive),
                );
                let orelse_constraints = Self::merge_optional_constraints_and(
                    self.evaluate_expression_node_predicate(&expr_if.test, expression, false),
                    self.evaluate_expression_node_predicate(
                        &expr_if.orelse,
                        expression,
                        is_positive,
                    ),
                );

                // `a if c else b` is equivalent to `(c and a) or (not c and b)`.
                Self::merge_optional_constraints_or(body_constraints, orelse_constraints)
            }
        }
    }

    fn evaluate_negative_pattern_predicate_kind(
        &mut self,
        pattern_predicate_kind: &PatternPredicateKind<'db>,
        subject: Expression<'db>,
    ) -> PatternNarrowingResult<'db> {
        match pattern_predicate_kind {
            PatternPredicateKind::Singleton(singleton) => PatternNarrowingResult::Possible(
                self.evaluate_negative_match_pattern_singleton(subject, *singleton),
            ),
            PatternPredicateKind::Class(_) | PatternPredicateKind::Mapping(_) => {
                PatternNarrowingResult::Possible(
                    self.evaluate_negative_match_pattern(subject, pattern_predicate_kind),
                )
            }
            PatternPredicateKind::Sequence(kind) => {
                self.evaluate_negative_match_pattern_sequence(subject, kind, pattern_predicate_kind)
            }
            PatternPredicateKind::Value(expr) => PatternNarrowingResult::Possible(
                self.evaluate_match_pattern_value(subject, *expr, false),
            ),
            // A match on an attribute or subscript can also narrow the receiver, which requires
            // evaluating the alternatives individually.
            PatternPredicateKind::Or(patterns)
                if matches!(patterns.first(), Some(PatternPredicateKind::Value(_)))
                    && matches!(
                        subject.node_ref(self.db).node(self.module),
                        ast::Expr::Name(_)
                    )
                    && let Some(constraints) =
                        self.evaluate_negative_match_pattern(subject, pattern_predicate_kind) =>
            {
                PatternNarrowingResult::Possible(Some(constraints))
            }
            PatternPredicateKind::Or(predicates) => PatternNarrowingResult::merge_alternatives(
                predicates.iter().map(|predicate| {
                    self.evaluate_negative_pattern_predicate_kind(predicate, subject)
                }),
                Self::merge_optional_constraints_and,
            ),
            PatternPredicateKind::As(Some(pattern), _) => {
                self.evaluate_negative_pattern_predicate_kind(pattern, subject)
            }
            PatternPredicateKind::As(None, _) | PatternPredicateKind::Star(_) => {
                PatternNarrowingResult::Possible(None)
            }
        }
    }

    fn evaluate_pattern_predicate(
        &mut self,
        pattern: PatternPredicate<'db>,
        is_positive: bool,
    ) -> Option<NarrowingConstraints<'db>> {
        let db = self.db;
        let kind = pattern.kind(db);
        let subject = pattern.subject(db);
        if !is_positive {
            return self
                .evaluate_negative_pattern_predicate_kind(kind, subject)
                .into_constraints();
        }

        let subject_node = subject.node_ref(db).node(self.module);
        let expression_constraints = self
            .evaluate_positive_pattern_related_expressions(kind, subject, subject_node)
            .into_constraints();

        let Some(subject_place) = PlaceExpr::try_from_expr(subject_node) else {
            return expression_constraints;
        };
        let place = self.expect_place(&subject_place);
        let subject_ty = infer_same_file_expression_type(db, subject, TypeContext::default());
        let mut constraints = expression_constraints.unwrap_or_default();
        constraints.remove(&place);
        if let Some(subject_constraint) = self.positive_subject_constraint(kind, subject_ty) {
            constraints.insert(place, subject_constraint);
        }
        (!constraints.is_empty()).then_some(constraints)
    }

    fn evaluate_positive_pattern_related_expressions(
        &mut self,
        pattern: &PatternPredicateKind<'db>,
        subject: Expression<'db>,
        subject_node: &ast::Expr,
    ) -> PatternNarrowingResult<'db> {
        if Self::sequence_expression_elements(subject_node).is_some() {
            return self.evaluate_match_pattern_for_subject_element(
                subject,
                subject_node,
                pattern,
                None,
            );
        }

        match pattern {
            PatternPredicateKind::Value(value)
                if matches!(
                    subject_node,
                    ast::Expr::Attribute(_) | ast::Expr::Subscript(_)
                ) =>
            {
                PatternNarrowingResult::Possible(
                    self.evaluate_match_pattern_value(subject, *value, true),
                )
            }
            PatternPredicateKind::Or(patterns) => PatternNarrowingResult::merge_alternatives(
                patterns.iter().map(|pattern| {
                    self.evaluate_positive_pattern_related_expressions(
                        pattern,
                        subject,
                        subject_node,
                    )
                }),
                Self::merge_optional_constraints_or,
            ),
            PatternPredicateKind::As(Some(pattern), _) => {
                self.evaluate_positive_pattern_related_expressions(pattern, subject, subject_node)
            }
            _ => PatternNarrowingResult::Possible(None),
        }
    }

    /// Return the positive constraint produced when `pattern` matches `subject_ty`.
    ///
    /// Leaf patterns return their direct runtime-test constraint; the caller applies that constraint
    /// to the current subject type. Structural patterns use the type established by successful
    /// pattern analysis.
    fn positive_subject_constraint(
        &mut self,
        pattern: &PatternPredicateKind<'db>,
        subject_ty: Type<'db>,
    ) -> Option<NarrowingConstraint<'db>> {
        let db = self.db;
        match pattern {
            PatternPredicateKind::Value(value) => {
                let value_ty = infer_same_file_expression_type(db, *value, TypeContext::default());
                self.evaluate_expr_compare_op(
                    subject_ty,
                    value_ty,
                    ast::CmpOp::Eq,
                    true,
                    self.comparison_soundness_policy(),
                )
                .map(NarrowingConstraint::intersection)
            }
            PatternPredicateKind::Singleton(singleton) => Some(NarrowingConstraint::intersection(
                singleton_pattern_type(db, &self.env, *singleton),
            )),
            PatternPredicateKind::As(Some(pattern), _) => {
                self.positive_subject_constraint(pattern, subject_ty)
            }
            PatternPredicateKind::As(None, _) | PatternPredicateKind::Star(_) => None,
            PatternPredicateKind::Or(patterns) => {
                let mut patterns = patterns.iter();
                let mut constraint =
                    self.positive_subject_constraint(patterns.next()?, subject_ty)?;
                for pattern in patterns {
                    constraint.merge_constraint_or(
                        self.positive_subject_constraint(pattern, subject_ty)?,
                    );
                }
                Some(constraint)
            }
            _ => {
                let matched_subject_ty = PatternSuccessAnalyzer::new(db, self.scope())
                    .matched_subject_type(pattern, subject_ty);
                (!matched_subject_ty.is_equivalent_to(db, &self.env, subject_ty))
                    .then(|| NarrowingConstraint::intersection(matched_subject_ty))
            }
        }
    }
}

impl<'db, 'pattern> PatternSuccessAnalyzer<'db, 'pattern> {
    fn new(db: &'db dyn Db, scope: ScopeId<'db>) -> Self {
        Self {
            db,
            env: ProgramEnvironment::from_scope(scope),
            scope,
            successful_patterns: FxHashMap::default(),
            matched_subjects: FxHashMap::default(),
            sequence_element_types: FxHashMap::default(),
        }
    }

    fn comparison_soundness_policy(&self) -> ComparisonSoundnessPolicy {
        let db = self.db;
        ComparisonSoundnessPolicy::from_analysis_settings(db.analysis_settings(self.scope.file(db)))
    }

    fn use_generic_filtering(&self) -> bool {
        let db = self.db;
        !db.analysis_settings(self.scope.file(db))
            .strict_generic_narrowing
    }

    fn merge_binding(
        bindings: &mut BTreeMap<ScopedPlaceId, PatternBindingTypes<'db>>,
        place: ScopedPlaceId,
        binding: PatternBindingTypes<'db>,
    ) {
        match bindings.entry(place) {
            BTreeEntry::Occupied(mut entry) => {
                entry.get_mut().merge(binding);
            }
            BTreeEntry::Vacant(entry) => {
                entry.insert(binding);
            }
        }
    }

    fn merge_bindings(
        into: &mut BTreeMap<ScopedPlaceId, PatternBindingTypes<'db>>,
        from: BTreeMap<ScopedPlaceId, PatternBindingTypes<'db>>,
    ) {
        for (place, binding) in from {
            Self::merge_binding(into, place, binding);
        }
    }

    fn demote_subject_bindings(bindings: &mut BTreeMap<ScopedPlaceId, PatternBindingTypes<'db>>) {
        for binding in bindings.values_mut() {
            binding.demote_subject();
        }
    }

    /// Compute the subject and binding types produced by a successful pattern.
    ///
    /// `subject_ty` is the type of the value reaching this pattern node. Structural patterns
    /// determine the type reaching each child before recursively recording that child's bindings:
    ///
    /// ```python
    /// def f(value: tuple[int, str, bool]) -> None:
    ///     match value:
    ///         case [first, *rest]:
    ///             reveal_type(first)  # int
    ///             reveal_type(rest)  # list[str | bool]
    /// ```
    ///
    /// A failed pattern binds no names. For an `or` pattern, each later alternative sees only the
    /// values not definitely matched by an earlier alternative.
    fn analyze_successful_pattern(
        &mut self,
        pattern: &'pattern PatternPredicateKind<'db>,
        subject_ty: Type<'db>,
    ) -> PatternSuccessResult<'db> {
        let key = PatternCacheKey {
            pattern,
            subject_ty,
        };
        let cacheable = key.is_structural();
        if cacheable && let Some(result) = self.successful_patterns.get(&key) {
            return result.clone();
        }

        let db = self.db;
        let result = match pattern {
            PatternPredicateKind::Class(kind) => {
                self.analyze_successful_class_pattern(kind, subject_ty)
            }
            PatternPredicateKind::Mapping(kind) => {
                self.analyze_successful_mapping_pattern(kind, subject_ty)
            }
            PatternPredicateKind::Sequence(kind) => {
                self.analyze_successful_sequence_pattern(kind, subject_ty)
            }
            PatternPredicateKind::Or(patterns) => {
                self.analyze_successful_or_pattern(patterns, subject_ty)
            }
            PatternPredicateKind::As(pattern, name) => {
                let mut result = pattern.as_deref().map_or_else(
                    || PatternSuccessResult {
                        matched_subject_ty: subject_ty,
                        binding_subject_ty: subject_ty,
                        bindings: BTreeMap::new(),
                    },
                    |pattern| self.analyze_successful_pattern(pattern, subject_ty),
                );
                if !result.matched_subject_ty.is_never()
                    && let Some(place) = name
                        .as_ref()
                        .and_then(|name| self.places().symbol_id(name.as_str()))
                {
                    Self::merge_binding(
                        &mut result.bindings,
                        place.into(),
                        PatternBindingTypes::subject(result.binding_subject_ty),
                    );
                }
                result
            }
            PatternPredicateKind::Star(name) => {
                let mut bindings = BTreeMap::new();
                if let Some(place) = name
                    .as_ref()
                    .and_then(|name| self.places().symbol_id(name.as_str()))
                {
                    bindings.insert(place.into(), PatternBindingTypes::subject(subject_ty));
                }
                PatternSuccessResult {
                    matched_subject_ty: subject_ty,
                    binding_subject_ty: subject_ty,
                    bindings,
                }
            }
            PatternPredicateKind::Value(value) => {
                let matched_subject_ty = self.match_value_pattern_subject_type(*value, subject_ty);
                PatternSuccessResult {
                    matched_subject_ty,
                    binding_subject_ty: matched_subject_ty,
                    bindings: BTreeMap::new(),
                }
            }
            PatternPredicateKind::Singleton(_) => {
                let matched_subject_ty = self.intersect_types(
                    subject_ty,
                    necessary_match_pattern_type(db, &self.env, pattern),
                );
                PatternSuccessResult {
                    matched_subject_ty,
                    binding_subject_ty: matched_subject_ty,
                    bindings: BTreeMap::new(),
                }
            }
        };
        if cacheable {
            self.successful_patterns.insert(key, result.clone());
        }
        result
    }

    /// Return the type established when `pattern` matches `subject_ty`.
    ///
    /// This analysis is independent of binding inference. In particular, every `or`-pattern
    /// alternative is checked against the original subject, and sequence patterns retain the
    /// structural facts established by their child patterns.
    fn matched_subject_type(
        &mut self,
        pattern: &'pattern PatternPredicateKind<'db>,
        subject_ty: Type<'db>,
    ) -> Type<'db> {
        let key = PatternCacheKey {
            pattern,
            subject_ty,
        };
        let cacheable = key.is_structural();
        if cacheable && let Some(result) = self.matched_subjects.get(&key) {
            return *result;
        }

        let db = self.db;
        let result = match pattern {
            PatternPredicateKind::Class(kind) => {
                self.matched_class_pattern_subject_type(kind, subject_ty)
            }
            PatternPredicateKind::Mapping(kind) => {
                self.matched_mapping_pattern_subject_type(kind, subject_ty)
            }
            PatternPredicateKind::Sequence(kind) => {
                self.matched_sequence_pattern_subject_type(kind, subject_ty)
            }
            PatternPredicateKind::Or(patterns) => {
                self.matched_or_pattern_subject_type(patterns, subject_ty)
            }
            PatternPredicateKind::As(Some(pattern), _) => {
                self.matched_subject_type(pattern, subject_ty)
            }
            PatternPredicateKind::As(None, _) | PatternPredicateKind::Star(_) => subject_ty,
            PatternPredicateKind::Value(value) => {
                self.match_value_pattern_subject_type(*value, subject_ty)
            }
            PatternPredicateKind::Singleton(_) => self.intersect_types(
                subject_ty,
                necessary_match_pattern_type(db, &self.env, pattern),
            ),
        };
        if cacheable {
            self.matched_subjects.insert(key, result);
        }
        result
    }

    fn matched_or_pattern_subject_type(
        &mut self,
        patterns: &'pattern [PatternPredicateKind<'db>],
        subject_ty: Type<'db>,
    ) -> Type<'db> {
        let db = self.db;
        self.analyze_matched_subject_arms(
            subject_ty,
            OriginalSubjectPreservation::TypeVariablesOnly,
            |analyzer, _, subject_ty| {
                let env = analyzer.env.clone();
                Some(UnionType::from_elements(
                    db,
                    &env,
                    patterns
                        .iter()
                        .map(|pattern| analyzer.matched_subject_type(pattern, subject_ty)),
                ))
            },
        )
    }

    /// Return the type of the subject when a value pattern succeeds.
    ///
    /// A value pattern uses Python equality, so a successful match does not always narrow to the
    /// type of the value in the pattern:
    ///
    /// ```python
    /// def f(target: int | str) -> None:
    ///     match target:
    ///         case 1 as item:
    ///             reveal_type(item)  # int | str
    /// ```
    ///
    /// The `str` arm remains because a `str` subclass can compare equal to `1`.
    fn match_value_pattern_subject_type(
        &self,
        value: Expression<'db>,
        subject_ty: Type<'db>,
    ) -> Type<'db> {
        let db = self.db;
        let value_ty = infer_same_file_expression_type(db, value, TypeContext::default());
        evaluate_type_equality(
            db,
            &self.env,
            subject_ty,
            value_ty,
            true,
            self.comparison_soundness_policy(),
        )
        .map(|constraint| self.intersect_types(subject_ty, constraint))
        .unwrap_or(subject_ty)
    }

    fn analyze_successful_or_pattern(
        &mut self,
        patterns: &'pattern [PatternPredicateKind<'db>],
        subject_ty: Type<'db>,
    ) -> PatternSuccessResult<'db> {
        self.analyze_pattern_subject_arms(
            subject_ty,
            OriginalSubjectPreservation::TypeVariablesOnly,
            |analyzer, _, arm_ty| {
                Some(analyzer.analyze_successful_or_pattern_arm(patterns, arm_ty))
            },
        )
    }

    fn analyze_successful_or_pattern_arm(
        &mut self,
        patterns: &'pattern [PatternPredicateKind<'db>],
        subject_ty: Type<'db>,
    ) -> PatternSuccessResult<'db> {
        let db = self.db;
        let mut patterns = patterns.iter();
        let Some(first_pattern) = patterns.next() else {
            return PatternSuccessResult {
                matched_subject_ty: Type::Never,
                binding_subject_ty: Type::Never,
                bindings: BTreeMap::new(),
            };
        };
        let first = self.analyze_successful_pattern(first_pattern, subject_ty);
        let mut matched_subject_types = UnionBuilder::new(db, &self.env);
        matched_subject_types.add_in_place(first.matched_subject_ty);
        let mut binding_subject_types = UnionBuilder::new(db, &self.env);
        binding_subject_types.add_in_place(first.binding_subject_ty);
        // All alternatives bind the same names. Merge by logical place so the case body sees the
        // union even though the semantic walk visits the definitions in order.
        let mut bindings = first.bindings;
        let mut remaining_subject_ty = subject_ty;
        let mut previous_pattern = first_pattern;

        for pattern in patterns {
            remaining_subject_ty = pattern_binding_fallthrough_type(
                db,
                &self.env,
                previous_pattern,
                remaining_subject_ty,
            );
            let alternative = self.analyze_successful_pattern(pattern, remaining_subject_ty);
            binding_subject_types.add_in_place(alternative.binding_subject_ty);
            Self::merge_bindings(&mut bindings, alternative.bindings);

            matched_subject_types.add_in_place(self.matched_subject_type(pattern, subject_ty));
            previous_pattern = pattern;
        }

        PatternSuccessResult {
            matched_subject_ty: matched_subject_types.build(),
            binding_subject_ty: binding_subject_types.build(),
            bindings,
        }
    }

    /// Narrow a class-pattern binding while keeping the original type arguments and aliases.
    ///
    /// For example, `children` keeps the recursive element type from `Node` instead of becoming a
    /// broad `list` type:
    ///
    /// ```python
    /// type Node = int | list[Node]
    ///
    /// def visit(node: Node) -> None:
    ///     match node:
    ///         case list() as children:
    ///             for child in children:
    ///                 visit(child)
    /// ```
    fn filter_class_pattern_subject_type(
        &self,
        class: Option<ClassLiteral<'db>>,
        class_ty: Type<'db>,
        subject_ty: Type<'db>,
    ) -> Type<'db> {
        let db = self.db;
        let intersect = |subject_ty| {
            if self.use_generic_filtering() {
                filter_generic_narrowing_constraint(db, &self.env, subject_ty, class_ty)
            } else {
                self.intersect_types(subject_ty, class_ty)
            }
        };
        match subject_ty {
            Type::TypeAlias(alias) => {
                self.filter_class_pattern_subject_type(class, class_ty, alias.value_type(db))
            }
            Type::Union(union) => union.map(db, &self.env, |element| {
                self.filter_class_pattern_subject_type(class, class_ty, *element)
            }),
            Type::Intersection(intersection) if intersection.positive(db).is_empty() => {
                intersect(subject_ty)
            }
            Type::Intersection(intersection) => {
                intersection.map_positive(db, &self.env, |positive| {
                    self.filter_class_pattern_subject_type(class, class_ty, *positive)
                })
            }
            Type::NominalInstance(instance) => {
                let Some(class) = class else {
                    return intersect(subject_ty);
                };
                let subject_class = instance.class(db, &self.env);
                if subject_class.is_subtype_of_class_literal(db, class) {
                    subject_ty
                } else if subject_ty.is_disjoint_from(db, &self.env, class_ty) {
                    Type::Never
                } else {
                    intersect(subject_ty)
                }
            }
            Type::TypedDict(_)
                if class.is_some_and(|class| {
                    typed_dict_matches_class_pattern(db, &self.env, class)
                }) =>
            {
                subject_ty
            }
            Type::Callable(_) if matches!(class_ty, Type::Callable(_)) => subject_ty,
            _ if subject_ty.is_subtype_of(db, &self.env, class_ty) => subject_ty,
            _ if subject_ty.is_disjoint_from(db, &self.env, class_ty) => Type::Never,
            _ => intersect(subject_ty),
        }
    }

    fn class_pattern_arguments_for_arm(
        &self,
        kind: &ClassPatternPredicateKind<'db>,
        context: &ClassPatternContext<'db>,
        original_subject_ty: Type<'db>,
        subject_ty: Type<'db>,
    ) -> Option<Vec<ClassPatternArgument<'db>>> {
        if kind.is_empty() {
            return Some(Vec::new());
        }
        let db = self.db;
        let use_generic_filtering = self.use_generic_filtering();
        // Strict narrowing already includes the pattern's constraints in the subject type.
        // Its full member type must not be replaced by one specialization from an intersection.
        let specialized_pattern_class = if !use_generic_filtering
            || (context.positional_sources.is_empty() && kind.keywords.is_empty())
        {
            None
        } else {
            context
                .class
                .filter(|pattern_class| pattern_class.generic_context(db).is_some())
                .and_then(|pattern_class| {
                    subject_ty
                        .nominal_class(db, &self.env)
                        .filter(|subject_class| subject_class.class_literal(db) == pattern_class)
                        .or_else(|| {
                            if let Type::Intersection(intersection) = subject_ty {
                                intersection.positive(db).iter().find_map(|element| {
                                    element
                                        .nominal_class(db, &self.env)
                                        .filter(|class| class.class_literal(db) == pattern_class)
                                })
                            } else {
                                None
                            }
                        })
                })
        };
        let member_type = |name: &Name| {
            let place = subject_ty.member(db, &self.env, name.as_str()).place;
            let mut member_ty = place.ignore_possibly_undefined();

            if let Some(specialized_pattern_class) = specialized_pattern_class
                && let Some(specialized_member_ty) =
                    Type::instance(db, &self.env, specialized_pattern_class)
                        .member(db, &self.env, name.as_str())
                        .place
                        .ignore_possibly_undefined()
                && !specialized_member_ty.is_unknown()
            {
                member_ty = Some(specialized_member_ty);
            } else if use_generic_filtering
                && let Some(pattern_class) = context.class
                && let class @ ClassType::Generic(_) = pattern_class.identity_specialization(db)
                && class
                    .instance_member(db, &self.env, name.as_str())
                    .place
                    .ignore_possibly_undefined()
                    .is_some_and(|ty| ty.has_typevar(db, &self.env))
            {
                let unknown_pattern_class = pattern_class.unknown_specialization(db);
                let unknown_pattern_member_ty =
                    Type::instance(db, &self.env, unknown_pattern_class)
                        .member(db, &self.env, name.as_str())
                        .place
                        .ignore_possibly_undefined();
                // For example, `Child[int]` and `Base[T]` share a generic hierarchy, so a `Base`
                // pattern can reuse `int` from the subject. This is also the conservative fallback
                // when the subject does not determine one exact specialization of the pattern
                // subclass.
                if original_subject_ty
                    .nominal_class(db, &self.env)
                    .is_some_and(|original_class| {
                        unknown_pattern_class
                            .is_subtype_of_class_literal(db, original_class.class_literal(db))
                            || original_class.is_subtype_of_class_literal(
                                db,
                                unknown_pattern_class.class_literal(db),
                            )
                    })
                {
                    // The pattern class's unknown specialization loses type arguments known
                    // through the related subject type. Prefer the subject's member type when it
                    // exists, but retain a member declared only by the pattern class.
                    member_ty = Some(
                        original_subject_ty
                            .member(db, &self.env, name.as_str())
                            .place
                            .ignore_possibly_undefined()
                            .or(unknown_pattern_member_ty)
                            .unwrap_or_else(Type::unknown),
                    );
                } else if let Some(pattern_member_ty) = unknown_pattern_member_ty {
                    // Unrelated classes can overlap through multiple inheritance, so retain the
                    // generic pattern class's member as a possible runtime value.
                    member_ty = Some(UnionType::from_elements(
                        db,
                        &self.env,
                        member_ty.into_iter().chain([pattern_member_ty]),
                    ));
                }
            }
            member_ty.or_else(|| {
                (!subject_ty
                    .nominal_class(db, &self.env)
                    .is_some_and(|class| class.is_final(db)))
                .then_some(Type::unknown())
            })
        };

        context
            .positional_sources
            .iter()
            .map(|source| match source {
                ClassPatternPositionalSource::MatchSelf => Some(ClassPatternArgument {
                    ty: subject_ty,
                    source: PatternValueSource::Subject,
                }),
                ClassPatternPositionalSource::Attribute(name) => {
                    member_type(name).map(|ty| ClassPatternArgument {
                        ty,
                        source: PatternValueSource::Extracted,
                    })
                }
                ClassPatternPositionalSource::Unknown => Some(ClassPatternArgument {
                    ty: Type::unknown(),
                    source: PatternValueSource::Extracted,
                }),
            })
            .chain(kind.keywords.iter().map(|keyword| {
                member_type(&keyword.attr).map(|ty| ClassPatternArgument {
                    ty,
                    source: PatternValueSource::Extracted,
                })
            }))
            .collect()
    }

    fn class_pattern_contexts(
        &self,
        kind: &ClassPatternPredicateKind<'db>,
    ) -> SmallVec<[ClassPatternContext<'db>; 2]> {
        let db = self.db;
        let class_expr_ty = infer_same_file_expression_type(db, kind.class, TypeContext::default())
            .resolve_type_alias(db);
        let use_generic_filtering = self.use_generic_filtering();
        let context = |class_expr_ty: Type<'db>| {
            let class = class_expr_ty.as_class_literal();
            ClassPatternContext {
                class,
                class_ty: positive_class_pattern_type(
                    db,
                    &self.env,
                    class_expr_ty,
                    use_generic_filtering,
                )
                .unwrap_or_else(Type::object),
                positional_sources: class.map_or_else(
                    || vec![ClassPatternPositionalSource::Unknown; kind.positional.len()],
                    |class| {
                        class_pattern_positional_sources(
                            db,
                            &self.env,
                            class,
                            kind.positional.len(),
                        )
                    },
                ),
            }
        };
        match class_expr_ty {
            Type::Union(union) => union.elements(db).iter().copied().map(context).collect(),
            _ => smallvec![context(class_expr_ty)],
        }
    }

    fn class_pattern_arm(
        &self,
        kind: &ClassPatternPredicateKind<'db>,
        context: &ClassPatternContext<'db>,
        original_subject_ty: Type<'db>,
        subject_ty: Type<'db>,
    ) -> Option<(Type<'db>, Vec<ClassPatternArgument<'db>>)> {
        let narrowed_subject_ty =
            self.filter_class_pattern_subject_type(context.class, context.class_ty, subject_ty);
        if narrowed_subject_ty.is_never() {
            return None;
        }
        let arguments = self.class_pattern_arguments_for_arm(
            kind,
            context,
            original_subject_ty,
            narrowed_subject_ty,
        )?;
        Some((narrowed_subject_ty, arguments))
    }

    fn matched_class_pattern_subject_type(
        &mut self,
        kind: &'pattern ClassPatternPredicateKind<'db>,
        subject_ty: Type<'db>,
    ) -> Type<'db> {
        let db = self.db;
        let env = self.env.clone();
        UnionType::from_elements(
            db,
            &env,
            self.class_pattern_contexts(kind).iter().map(|context| {
                self.matched_class_pattern_subject_type_for_context(kind, context, subject_ty)
            }),
        )
    }

    fn matched_class_pattern_subject_type_for_context(
        &mut self,
        kind: &'pattern ClassPatternPredicateKind<'db>,
        context: &ClassPatternContext<'db>,
        subject_ty: Type<'db>,
    ) -> Type<'db> {
        self.analyze_matched_subject_arms(
            subject_ty,
            OriginalSubjectPreservation::EquivalentTypes,
            |analyzer, original_subject_ty, subject_ty| {
                let (narrowed_subject_ty, arguments) =
                    analyzer.class_pattern_arm(kind, context, original_subject_ty, subject_ty)?;
                let mut matched_subject_ty = narrowed_subject_ty;
                for (pattern, argument) in kind
                    .positional
                    .iter()
                    .chain(kind.keywords.iter().map(|keyword| &keyword.pattern))
                    .zip(arguments)
                {
                    let child_ty = analyzer.matched_subject_type(pattern, argument.ty);
                    if child_ty.is_never() {
                        return None;
                    }
                    if argument.source == PatternValueSource::Subject {
                        matched_subject_ty = child_ty;
                    }
                }
                Some(matched_subject_ty)
            },
        )
    }

    fn analyze_successful_class_pattern(
        &mut self,
        kind: &'pattern ClassPatternPredicateKind<'db>,
        subject_ty: Type<'db>,
    ) -> PatternSuccessResult<'db> {
        let db = self.db;
        let mut matched_subject_types = UnionBuilder::new(db, &self.env);
        let mut binding_subject_types = UnionBuilder::new(db, &self.env);
        let mut bindings = BTreeMap::new();
        for context in self.class_pattern_contexts(kind) {
            let result =
                self.analyze_successful_class_pattern_for_context(kind, &context, subject_ty);
            matched_subject_types.add_in_place(result.matched_subject_ty);
            binding_subject_types.add_in_place(result.binding_subject_ty);
            Self::merge_bindings(&mut bindings, result.bindings);
        }
        PatternSuccessResult {
            matched_subject_ty: matched_subject_types.build(),
            binding_subject_ty: binding_subject_types.build(),
            bindings,
        }
    }

    fn analyze_successful_class_pattern_for_context(
        &mut self,
        kind: &'pattern ClassPatternPredicateKind<'db>,
        context: &ClassPatternContext<'db>,
        subject_ty: Type<'db>,
    ) -> PatternSuccessResult<'db> {
        self.analyze_pattern_subject_arms(
            subject_ty,
            OriginalSubjectPreservation::EquivalentTypes,
            |analyzer, original_subject_ty, subject_ty| {
                let (narrowed_subject_ty, arguments) =
                    analyzer.class_pattern_arm(kind, context, original_subject_ty, subject_ty)?;
                let mut matched_subject_ty = narrowed_subject_ty;
                let mut binding_subject_ty = narrowed_subject_ty;
                let mut bindings = BTreeMap::new();
                for (pattern, argument) in kind
                    .positional
                    .iter()
                    .chain(kind.keywords.iter().map(|keyword| &keyword.pattern))
                    .zip(arguments)
                {
                    let mut child = analyzer.analyze_successful_pattern(pattern, argument.ty);
                    if child.matched_subject_ty.is_never() {
                        return None;
                    }
                    if argument.source != PatternValueSource::Subject {
                        Self::demote_subject_bindings(&mut child.bindings);
                    } else {
                        matched_subject_ty = child.matched_subject_ty;
                        binding_subject_ty = child.binding_subject_ty;
                    }
                    Self::merge_bindings(&mut bindings, child.bindings);
                }

                Some(PatternSuccessResult {
                    matched_subject_ty,
                    binding_subject_ty,
                    bindings,
                })
            },
        )
    }

    fn mapping_pattern_value_type_for_arm(
        &self,
        subject_ty: Type<'db>,
        key_ty: Type<'db>,
    ) -> Option<Type<'db>> {
        let db = self.db;
        if let Type::TypedDict(typed_dict) = subject_ty.resolve_type_alias(db) {
            let key_ty = key_ty.resolve_type_alias(db);
            let typed_dict_key_ty = typed_dict.key_type(db, &self.env);
            let policy = self.comparison_soundness_policy();
            if typed_dict_key_ty.is_never()
                || equality_truthiness(db, &self.env, typed_dict_key_ty, key_ty, policy)
                    == Truthiness::AlwaysFalse
            {
                return None;
            }
            if let Some(key) = key_ty.as_string_literal() {
                return typed_dict
                    .item(db, key.value(db))
                    .map(|field| field.declared_ty)
                    .or_else(|| {
                        typed_dict
                            .openness(db)
                            .is_implicitly_open()
                            .then_some(Type::object())
                    });
            }
            return Some(typed_dict.value_type(db, &self.env));
        }

        let Some((_, mapping_value_ty)) = subject_ty.unpack_keys_and_items(db, &self.env) else {
            return Some(Type::unknown());
        };
        let Some(get_method) = subject_ty
            .member(db, &self.env, "get")
            .place
            .ignore_possibly_undefined()
        else {
            return Some(Type::unknown());
        };
        let default_ty = if self.is_standard_mapping_get(get_method) {
            mapping_value_ty
        } else {
            Type::object()
        };
        Some(
            get_method
                .try_call(
                    db,
                    &self.env,
                    &CallArguments::positional([key_ty, default_ty]),
                )
                .map(|bindings| bindings.return_type(db, &self.env))
                .unwrap_or_else(|error| error.return_type(db, &self.env)),
        )
    }

    /// Identify `dict.get` and `Mapping.get` by their definitions, even when the receiver
    /// has been narrowed to an intersection and no longer has a single nominal class.
    fn is_standard_mapping_get(&self, get_method: Type<'db>) -> bool {
        let db = self.db;
        let Type::BoundMethod(method) = get_method else {
            return false;
        };
        let Some(function) = method.function(db) else {
            return false;
        };
        function.name(db) == "get"
            && [KnownClass::Dict, KnownClass::Mapping]
                .into_iter()
                .filter_map(|class| class.try_to_class_literal(db, &self.env))
                .any(|class| class.body_scope(db) == function.definition(db).scope(db))
    }

    fn mapping_pattern_key_types(&self, kind: &MappingPatternPredicateKind<'db>) -> Vec<Type<'db>> {
        let db = self.db;
        kind.entries
            .iter()
            .map(|entry| infer_same_file_expression_type(db, entry.key, TypeContext::default()))
            .collect()
    }

    fn mapping_pattern_arm(
        &self,
        subject_ty: Type<'db>,
        key_types: &[Type<'db>],
    ) -> Option<(Type<'db>, Vec<Type<'db>>)> {
        let db = self.db;
        let narrowed_subject_ty =
            self.intersect_types(subject_ty, mapping_pattern_type(db, &self.env));
        if narrowed_subject_ty.is_never() {
            return None;
        }
        let value_types = key_types
            .iter()
            .map(|key_ty| self.mapping_pattern_value_type_for_arm(narrowed_subject_ty, *key_ty))
            .collect::<Option<Vec<_>>>()?;
        Some((narrowed_subject_ty, value_types))
    }

    fn matched_mapping_pattern_subject_type(
        &mut self,
        kind: &'pattern MappingPatternPredicateKind<'db>,
        subject_ty: Type<'db>,
    ) -> Type<'db> {
        let key_types = self.mapping_pattern_key_types(kind);
        self.analyze_matched_subject_arms(
            subject_ty,
            OriginalSubjectPreservation::EquivalentTypes,
            |analyzer, _, subject_ty| {
                let (narrowed_subject_ty, value_types) =
                    analyzer.mapping_pattern_arm(subject_ty, &key_types)?;
                for (entry, value_ty) in kind.entries.iter().zip(value_types) {
                    if analyzer
                        .matched_subject_type(&entry.pattern, value_ty)
                        .is_never()
                    {
                        return None;
                    }
                }
                Some(narrowed_subject_ty)
            },
        )
    }

    fn analyze_successful_mapping_pattern(
        &mut self,
        kind: &'pattern MappingPatternPredicateKind<'db>,
        subject_ty: Type<'db>,
    ) -> PatternSuccessResult<'db> {
        let key_types = self.mapping_pattern_key_types(kind);
        self.analyze_pattern_subject_arms(
            subject_ty,
            OriginalSubjectPreservation::EquivalentTypes,
            |analyzer, _, subject_ty| {
                let (narrowed_subject_ty, value_types) =
                    analyzer.mapping_pattern_arm(subject_ty, &key_types)?;
                let mut bindings = BTreeMap::new();
                for (entry, value_ty) in kind.entries.iter().zip(value_types) {
                    let mut child = analyzer.analyze_successful_pattern(&entry.pattern, value_ty);
                    if child.matched_subject_ty.is_never() {
                        return None;
                    }
                    Self::demote_subject_bindings(&mut child.bindings);
                    Self::merge_bindings(&mut bindings, child.bindings);
                }

                if let Some(place) = kind
                    .rest
                    .as_ref()
                    .and_then(|name| analyzer.places().symbol_id(name.as_str()))
                {
                    Self::merge_binding(
                        &mut bindings,
                        place.into(),
                        PatternBindingTypes::extracted(
                            analyzer.mapping_pattern_rest_type_for_arm(narrowed_subject_ty),
                        ),
                    );
                }

                Some(PatternSuccessResult {
                    matched_subject_ty: narrowed_subject_ty,
                    binding_subject_ty: narrowed_subject_ty,
                    bindings,
                })
            },
        )
    }

    fn mapping_pattern_rest_type_for_arm(&self, subject_ty: Type<'db>) -> Type<'db> {
        let db = self.db;
        let (key_ty, value_ty) = match subject_ty.resolve_type_alias(db) {
            Type::TypedDict(_) => (KnownClass::Str.to_instance(db, &self.env), Type::object()),
            _ => subject_ty
                .unpack_keys_and_items(db, &self.env)
                .unwrap_or_else(|| (Type::unknown(), Type::unknown())),
        };
        KnownClass::Dict.to_specialized_instance(db, &self.env, &[key_ty, value_ty])
    }

    fn matched_sequence_pattern_subject_type(
        &mut self,
        kind: &'pattern SequencePatternPredicateKind<'db>,
        subject_ty: Type<'db>,
    ) -> Type<'db> {
        let db = self.db;
        let target_len = Self::sequence_pattern_target_len(kind);
        let sequence_ty = sequence_pattern_type_builder(db, &self.env).build();
        self.analyze_matched_subject_arms(
            subject_ty,
            OriginalSubjectPreservation::TypeVariablesOnly,
            |analyzer, _, subject_ty| {
                let (narrowed_subject_ty, element_types) =
                    analyzer.sequence_pattern_arm(subject_ty, target_len, sequence_ty)?;
                let mut persistent_element_types = Vec::with_capacity(kind.patterns.len());
                for (pattern, element_ty) in kind.patterns.iter().zip(element_types) {
                    let child = analyzer.analyze_successful_pattern(pattern, element_ty);
                    if child.matched_subject_ty.is_never() {
                        return None;
                    }
                    // Use the mutation-safe type so an exact tuple does not retain stale facts
                    // about a mutable sequence stored in one of its elements.
                    persistent_element_types.push(child.binding_subject_ty);
                }
                Some(analyzer.successful_sequence_subject_type(
                    kind,
                    subject_ty,
                    narrowed_subject_ty,
                    &persistent_element_types,
                ))
            },
        )
    }

    /// Return the subject and binding types of a successful sequence pattern.
    ///
    /// Each union member is checked against the complete pattern before element types are combined.
    /// This keeps related tuple elements together:
    ///
    /// ```python
    /// from typing import Literal
    ///
    /// def f(value: tuple[Literal[1], int] | tuple[Literal[2], str]) -> None:
    ///     match value:
    ///         case [1, item]:
    ///             reveal_type(item)  # int
    /// ```
    fn analyze_successful_sequence_pattern(
        &mut self,
        kind: &'pattern SequencePatternPredicateKind<'db>,
        subject_ty: Type<'db>,
    ) -> PatternSuccessResult<'db> {
        let db = self.db;
        let target_len = Self::sequence_pattern_target_len(kind);
        let sequence_ty = sequence_pattern_type_builder(db, &self.env).build();
        self.analyze_pattern_subject_arms(
            subject_ty,
            OriginalSubjectPreservation::TypeVariablesOnly,
            |analyzer, _, subject_ty| {
                let (narrowed_subject_ty, element_types) =
                    analyzer.sequence_pattern_arm(subject_ty, target_len, sequence_ty)?;
                let mut bindings = BTreeMap::new();
                let mut matched_element_types = Vec::with_capacity(kind.patterns.len());
                let mut binding_element_types = Vec::with_capacity(kind.patterns.len());
                for (pattern, element_ty) in kind.patterns.iter().zip(element_types) {
                    let mut child = analyzer.analyze_successful_pattern(pattern, element_ty);
                    if child.matched_subject_ty.is_never() {
                        return None;
                    }
                    matched_element_types.push(child.matched_subject_ty);
                    binding_element_types.push(child.binding_subject_ty);
                    Self::demote_subject_bindings(&mut child.bindings);
                    Self::merge_bindings(&mut bindings, child.bindings);
                }
                let matched_subject_ty = analyzer.successful_sequence_subject_type(
                    kind,
                    subject_ty,
                    narrowed_subject_ty,
                    &matched_element_types,
                );
                // Exact-length patterns refine exact tuples identically for matching and binding
                // when their child types agree. Other sequences need separate binding treatment.
                let binding_subject_ty = if kind.split_around_star().is_none()
                    && subject_ty.exact_tuple_instance_spec(db).is_some()
                    && matched_element_types == binding_element_types
                {
                    matched_subject_ty
                } else {
                    analyzer.successful_sequence_binding_type(
                        kind,
                        subject_ty,
                        &binding_element_types,
                    )
                };
                Some(PatternSuccessResult {
                    matched_subject_ty,
                    binding_subject_ty,
                    bindings,
                })
            },
        )
    }

    /// Return the type established while a sequence pattern is being evaluated.
    ///
    /// Exact tuples can refine their tuple element types with the facts established by successful
    /// child patterns. For other sequences, retain the observed length and indexed-element facts
    /// while type-checking the successful case branch.
    fn successful_sequence_subject_type(
        &self,
        kind: &SequencePatternPredicateKind<'db>,
        subject_ty: Type<'db>,
        narrowed_subject_ty: Type<'db>,
        matched_element_types: &[Type<'db>],
    ) -> Type<'db> {
        let db = self.db;
        if kind.split_around_star().is_none()
            && let Some(refined) = refine_exact_tuple_for_sequence_pattern(
                db,
                &self.env,
                subject_ty,
                matched_element_types,
            )
        {
            return refined;
        }

        self.intersect_types(
            narrowed_subject_ty,
            self.successful_sequence_pattern_type(kind, matched_element_types),
        )
    }

    /// Return the sequence type safe to assign to a binding created by the pattern.
    ///
    /// An exact tuple encodes immutable length and element types, so it can retain facts established
    /// by successful child patterns. Other sequence types retain only sequence-pattern eligibility;
    /// observed length and indexed element facts could become stale after mutation or stateful
    /// access.
    fn successful_sequence_binding_type(
        &self,
        kind: &SequencePatternPredicateKind<'db>,
        subject_ty: Type<'db>,
        binding_element_types: &[Type<'db>],
    ) -> Type<'db> {
        let db = self.db;
        if kind.split_around_star().is_none()
            && let Some(refined) = refine_exact_tuple_for_sequence_pattern(
                db,
                &self.env,
                subject_ty,
                binding_element_types,
            )
        {
            return refined;
        }

        if subject_ty.exact_tuple_instance_spec(db).is_some() {
            self.intersect_types(
                subject_ty,
                self.successful_sequence_pattern_type(kind, binding_element_types),
            )
        } else {
            self.intersect_types(
                subject_ty,
                sequence_pattern_type_builder(db, &self.env).build(),
            )
        }
    }

    fn successful_sequence_pattern_type(
        &self,
        kind: &SequencePatternPredicateKind<'db>,
        matched_element_types: &[Type<'db>],
    ) -> Type<'db> {
        let db = self.db;
        if let Some((prefix, suffix)) = kind.split_around_star() {
            let prefix_types = matched_element_types.iter().copied().take(prefix.len());
            let suffix_types = matched_element_types
                .iter()
                .copied()
                .skip(matched_element_types.len().saturating_sub(suffix.len()));
            starred_sequence_pattern_type(db, &self.env, prefix_types, suffix_types)
        } else {
            exact_sequence_pattern_type(db, &self.env, matched_element_types.iter().copied())
        }
    }

    /// Check one subject union member against the complete sequence pattern.
    ///
    /// Return the narrowed sequence and its elements when the length and every element can match.
    /// Return `None` when any part cannot match, so callers can discard the whole union member
    /// before combining capture types.
    fn sequence_pattern_arm(
        &mut self,
        subject_ty: Type<'db>,
        target_len: TupleLength,
        sequence_ty: Type<'db>,
    ) -> Option<(Type<'db>, Vec<Type<'db>>)> {
        let db = self.db;
        let (narrowed_subject_ty, tuple) =
            if let Some(tuple) = subject_ty.exact_tuple_instance_spec(db) {
                (subject_ty, tuple)
            } else {
                let narrowed_subject_ty = self.intersect_types(subject_ty, sequence_ty);
                if narrowed_subject_ty.is_never() {
                    return None;
                }
                let tuple = subject_ty
                    .try_iterate(db, &self.env)
                    .unwrap_or_else(|error| {
                        let fallback_element_ty = error.fallback_element_type(db, &self.env);
                        Cow::Owned(TupleSpec::homogeneous(
                            if fallback_element_ty.is_unknown() {
                                Type::object()
                            } else {
                                fallback_element_ty
                            },
                        ))
                    });
                (narrowed_subject_ty, tuple)
            };
        let unpacked = tuple
            .unpack(
                target_len,
                |segment| vec![segment.element_type(db)],
                |elements| {
                    UnionType::from_elements_leave_aliases(db, &self.env, elements.iter().copied())
                },
            )
            .ok()?;
        let element_types = unpacked
            .into_all_elements_with_kind()
            .map(|element| match element {
                // `case [1, *rest]:` still needs the precise first element to select matching
                // tuple union members. Only the fresh list for `rest` undergoes promotion.
                TupleElement::Variable(elements) => {
                    collected_list_type(db, &self.env, elements.into_iter().map(|ty| (ty, None)))
                }
                TupleElement::Fixed(ty) | TupleElement::Prefix(ty) | TupleElement::Suffix(ty) => {
                    *self.sequence_element_types.entry(ty).or_insert_with(|| {
                        UnionBuilder::new(db, &self.env)
                            .add(ty)
                            .try_build()
                            .unwrap_or_else(Type::unknown)
                    })
                }
            })
            .collect();
        Some((narrowed_subject_ty, element_types))
    }

    fn analyze_matched_subject_arms(
        &mut self,
        subject_ty: Type<'db>,
        preservation: OriginalSubjectPreservation,
        analyze_arm: impl Fn(&mut Self, Type<'db>, Type<'db>) -> Option<Type<'db>>,
    ) -> Type<'db> {
        let db = self.db;
        let subject_arms = self.match_pattern_subject_arms(subject_ty);
        let grouped_arms = subject_arms
            .into_iter()
            .chunk_by(|(original_subject_ty, _)| *original_subject_ty);
        let mut matched_subject_types = UnionBuilder::new(db, &self.env);
        let env = self.env.clone();

        for (original_subject_ty, arms) in &grouped_arms {
            let matched_types = UnionType::from_elements(
                db,
                &env,
                arms.filter_map(|(_, filtering_subject_ty)| {
                    analyze_arm(self, original_subject_ty, filtering_subject_ty)
                }),
            );
            matched_subject_types.add_in_place(self.preserve_original_subject_type(
                original_subject_ty,
                matched_types,
                preservation,
            ));
        }

        matched_subject_types.build()
    }

    fn analyze_pattern_subject_arms(
        &mut self,
        subject_ty: Type<'db>,
        preservation: OriginalSubjectPreservation,
        analyze_arm: impl Fn(&mut Self, Type<'db>, Type<'db>) -> Option<PatternSuccessResult<'db>>,
    ) -> PatternSuccessResult<'db> {
        let db = self.db;
        let subject_arms = self.match_pattern_subject_arms(subject_ty);
        let grouped_arms = subject_arms
            .into_iter()
            .chunk_by(|(original_subject_ty, _)| *original_subject_ty);
        let mut matched_subject_types = UnionBuilder::new(db, &self.env);
        let mut binding_subject_types = Vec::new();
        let mut binding_subjects_match = true;
        let mut bindings = BTreeMap::new();

        for (original_subject_ty, arms) in &grouped_arms {
            let mut matched_types = UnionBuilder::new(db, &self.env);
            let mut binding_types = Vec::new();
            let mut binding_types_match = true;
            let mut arm_bindings = BTreeMap::new();

            for (_, filtering_subject_ty) in arms {
                if let Some(arm) = analyze_arm(self, original_subject_ty, filtering_subject_ty) {
                    matched_types.add_in_place(arm.matched_subject_ty);
                    binding_types.push(arm.binding_subject_ty);
                    binding_types_match &= arm.matched_subject_ty == arm.binding_subject_ty;
                    Self::merge_bindings(&mut arm_bindings, arm.bindings);
                }
            }

            for binding in arm_bindings.values_mut() {
                let subject_ty = binding.subject_ty(db, &self.env);
                if !subject_ty.is_never() {
                    binding.restore_subject(self.preserve_original_subject_type(
                        original_subject_ty,
                        subject_ty,
                        preservation,
                    ));
                }
            }
            Self::merge_bindings(&mut bindings, arm_bindings);

            // Most patterns produce identical matched and binding types. Normalize and restore
            // that union once, retaining the separate path for mutable or stateful subjects.
            let matched_subject_type = self.preserve_original_subject_type(
                original_subject_ty,
                matched_types.build(),
                preservation,
            );
            let binding_subject_type = if binding_types_match {
                matched_subject_type
            } else {
                self.preserve_original_subject_type(
                    original_subject_ty,
                    UnionType::from_elements(db, &self.env, binding_types),
                    preservation,
                )
            };
            matched_subject_types.add_in_place(matched_subject_type);
            binding_subject_types.push(binding_subject_type);
            binding_subjects_match &= matched_subject_type == binding_subject_type;
        }

        let matched_subject_ty = matched_subject_types.build();
        PatternSuccessResult {
            matched_subject_ty,
            binding_subject_ty: if binding_subjects_match {
                matched_subject_ty
            } else {
                UnionType::from_elements(db, &self.env, binding_subject_types)
            },
            bindings,
        }
    }

    fn preserve_original_subject_type(
        &self,
        original_subject_ty: Type<'db>,
        filtered_ty: Type<'db>,
        preservation: OriginalSubjectPreservation,
    ) -> Type<'db> {
        let db = self.db;
        let has_typevar = original_subject_ty.has_typevar(db, &self.env);
        if matches!(preservation, OriginalSubjectPreservation::TypeVariablesOnly) && !has_typevar {
            return filtered_ty;
        }
        let filtering_ty = self.pattern_filtering_type(original_subject_ty);
        if filtered_ty.is_equivalent_to(db, &self.env, filtering_ty) {
            original_subject_ty
        } else if has_typevar {
            self.intersect_types(original_subject_ty, filtered_ty)
        } else {
            filtered_ty
        }
    }

    /// Pair each original subject type with the union members used to test the pattern.
    ///
    /// An upper-bounded type variable uses its bound for matching, but each arm keeps the original
    /// type so a successful result can preserve that type variable. Constrained type variables are
    /// left opaque; selecting and correlating one of their constraints is handled separately.
    fn match_pattern_subject_arms(
        &self,
        subject_ty: Type<'db>,
    ) -> SmallVec<[(Type<'db>, Type<'db>); 2]> {
        let db = self.db;
        let subject_ty = subject_ty.resolve_type_alias(db);
        let mut arms = SmallVec::new();
        let mut add_arm = |original_subject_ty: Type<'db>| {
            let filtering_subject_ty = self.pattern_filtering_type(original_subject_ty);
            match filtering_subject_ty {
                Type::Union(union) => arms.extend(
                    union
                        .elements(db)
                        .iter()
                        .map(|element| (original_subject_ty, *element)),
                ),
                _ => arms.push((original_subject_ty, filtering_subject_ty)),
            }
        };

        match subject_ty {
            Type::Union(union) => union.elements(db).iter().copied().for_each(&mut add_arm),
            _ => add_arm(subject_ty),
        }

        arms
    }

    fn pattern_filtering_type(&self, ty: Type<'db>) -> Type<'db> {
        let db = self.db;
        let ty = ty.resolve_type_alias(db);
        if let Type::TypeVar(typevar) = ty
            && let Some(bound) = typevar.typevar(db).upper_bound(db, &self.env)
        {
            bound.resolve_type_alias(db)
        } else {
            ty
        }
    }

    fn sequence_pattern_target_len(kind: &SequencePatternPredicateKind<'db>) -> TupleLength {
        if let Some((prefix, suffix)) = kind.split_around_star() {
            TupleLength::Variable(prefix.len(), suffix.len())
        } else {
            TupleLength::Fixed(kind.patterns.len())
        }
    }

    fn intersect_types(&self, left: Type<'db>, right: Type<'db>) -> Type<'db> {
        IntersectionType::from_two_elements(self.db, &self.env, left, right)
    }

    fn places(&self) -> &'db PlaceTable {
        let db = self.db;
        place_table(db, self.scope)
    }
}

impl<'db> NarrowingConstraintsBuilder<'db, '_> {
    fn evaluate_subject_element_pattern(
        &mut self,
        subject_element: SubjectElementPatternPredicate<'db>,
    ) -> Option<NarrowingConstraints<'db>> {
        let db = self.db;
        let pattern = subject_element.pattern;
        let subject_expression = pattern.subject(db);
        let subject = subject_expression.node_ref(db).node(self.module);
        self.evaluate_match_pattern_for_subject_element(
            subject_expression,
            subject,
            pattern.kind(db),
            Some(subject_element.target),
        )
        .into_constraints()
    }

    fn places(&self) -> &'db PlaceTable {
        let db = self.db;
        place_table(db, self.scope())
    }

    fn scope(&self) -> ScopeId<'db> {
        let db = self.db;
        match self.predicate {
            PredicateNode::Expression(expression)
            | PredicateNode::ContextManagerSuppresses { expression, .. } => expression.scope(db),
            PredicateNode::Pattern(pattern) => pattern.scope(db),
            PredicateNode::FinallyNormalPathImpossible { scope, .. } => scope,
            PredicateNode::OrPatternAlternative(scope) => scope,
            PredicateNode::SubjectElementPattern(subject_element) => {
                subject_element.pattern.scope(db)
            }
            PredicateNode::IsNonTerminalCall(call) => call.callable(db).scope(db),
            PredicateNode::IsNonEmptyIterable(expression) => expression.scope(db),
            PredicateNode::StarImportPlaceholder(predicate) => predicate.import.scope(db),
        }
    }

    fn comparison_soundness_policy(&self) -> ComparisonSoundnessPolicy {
        let db = self.db;
        ComparisonSoundnessPolicy::from_analysis_settings(
            db.analysis_settings(self.scope().file(db)),
        )
    }

    #[track_caller]
    fn expect_place(&self, place_expr: &PlaceExpr) -> ScopedPlaceId {
        self.places()
            .place_id(place_expr)
            .expect("We should always have a place for every `PlaceExpr`")
    }

    /// Check if a type is directly narrowable by `len()` (without considering unions or intersections).
    ///
    /// In order for this to return `true`, we must know that the truthiness of the object returned by
    /// `len(obj)` will always be consistent with the truthiness of `obj` for all `obj`s of type `ty`.
    ///
    /// We know that this is true for:
    /// - Certain `Literal` types where we know that `__len__` is always well-behaved, and where we
    ///   know that the type cannot be subclassed (because it's a `Literal` type).
    /// - Tuple types (we generally assume that tuples have well-behaved `__len__` methods,
    ///   and much of our special-casing for tuples elsewhere depends on this assumption).
    /// - Arbitrary user types that return `Literal` types from both `__len__` and `__bool__`,
    ///   where the returned `Literal` types are mutually consistent in their truthiness.
    fn is_base_type_narrowable_by_len(
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        ty: Type<'db>,
    ) -> bool {
        match ty {
            Type::NominalInstance(instance) if instance.tuple_spec(db, env).is_some() => true,
            Type::LiteralValue(literal)
                if matches!(
                    literal.kind(),
                    LiteralValueTypeKind::String(_)
                        | LiteralValueTypeKind::LiteralString
                        | LiteralValueTypeKind::Bytes(_)
                ) =>
            {
                true
            }
            _ => ty.len(db, env).is_some_and(|len_ty| {
                let len_ty_bool = len_ty.bool(db, env);
                len_ty_bool != Truthiness::Ambiguous && len_ty_bool == ty.bool(db, env)
            }),
        }
    }

    /// Narrow a type based on `len()`, only narrowing the parts that are safe to narrow.
    ///
    /// For narrowable types (literals, tuples), we apply `~AlwaysFalsy` (positive) or
    /// `~AlwaysTruthy` (negative). For non-narrowable types, we return them unchanged.
    ///
    /// Returns `None` if no part of the type is narrowable.
    fn narrow_type_by_len(
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        ty: Type<'db>,
        is_positive: bool,
    ) -> Option<Type<'db>> {
        match ty {
            Type::Union(union) => {
                let mut has_narrowable = false;
                let narrowed_elements: Vec<_> = union
                    .elements(db)
                    .iter()
                    .map(|element| {
                        if let Some(narrowed) =
                            Self::narrow_type_by_len(db, env, *element, is_positive)
                        {
                            has_narrowable = true;
                            narrowed
                        } else {
                            // Non-narrowable elements are kept unchanged.
                            *element
                        }
                    })
                    .collect();

                if has_narrowable {
                    Some(UnionType::from_elements(db, env, narrowed_elements))
                } else {
                    None
                }
            }
            Type::Intersection(intersection) => {
                // For intersections, check if any positive element is narrowable.
                let positive = intersection.positive(db);
                let has_narrowable = positive
                    .iter()
                    .any(|element| Self::is_base_type_narrowable_by_len(db, env, *element));

                if has_narrowable {
                    // Apply the narrowing constraint to the whole intersection.
                    let mut builder = IntersectionBuilder::new(db, env).add_positive(ty);
                    if is_positive {
                        builder.add_negative_in_place(Type::AlwaysFalsy);
                    } else {
                        builder.add_negative_in_place(Type::AlwaysTruthy);
                    }
                    Some(builder.build())
                } else {
                    None
                }
            }
            _ if Self::is_base_type_narrowable_by_len(db, env, ty) => {
                let mut builder = IntersectionBuilder::new(db, env).add_positive(ty);
                if is_positive {
                    builder.add_negative_in_place(Type::AlwaysFalsy);
                } else {
                    builder.add_negative_in_place(Type::AlwaysTruthy);
                }
                Some(builder.build())
            }
            _ => None,
        }
    }

    /// Filter a type based on a comparison against an integer length.
    ///
    /// Equality comparisons specialize exact tuple types to the observed length. Other comparisons
    /// filter types that encode their possible lengths. Unknown-length types are left unchanged
    /// because persisting an observed length would become stale after mutation.
    fn narrow_type_by_len_comparison(
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        ty: Type<'db>,
        length: i64,
        comparison: LengthComparison,
    ) -> Type<'db> {
        let resolved = ty.resolve_type_alias(db);

        let narrowed = match resolved {
            Type::Union(union) => union.map(db, env, |element| {
                Self::narrow_type_by_len_comparison(db, env, *element, length, comparison)
            }),
            Type::Intersection(intersection) => intersection.map_positive(db, env, |element| {
                Self::narrow_type_by_len_comparison(db, env, *element, length, comparison)
            }),
            Type::TypeVar(typevar) => {
                let Some(bound_or_constraints) = typevar.typevar(db).bound_or_constraints(db, env)
                else {
                    return ty;
                };

                let upper_bound = bound_or_constraints.as_type(db, env);
                let narrowed_upper_bound = match bound_or_constraints {
                    TypeVarBoundOrConstraints::UpperBound(bound) => {
                        Self::narrow_type_by_len_comparison(db, env, bound, length, comparison)
                    }
                    TypeVarBoundOrConstraints::Constraints(constraints) => {
                        UnionType::from_elements(
                            db,
                            env,
                            constraints.elements(db).iter().map(|constraint| {
                                Self::narrow_type_by_len_comparison(
                                    db,
                                    env,
                                    *constraint,
                                    length,
                                    comparison,
                                )
                            }),
                        )
                    }
                };

                if narrowed_upper_bound == upper_bound {
                    resolved
                } else {
                    IntersectionType::from_two_elements(db, env, resolved, narrowed_upper_bound)
                }
            }
            _ => {
                if comparison.is_equality()
                    && let Ok(length) = usize::try_from(length)
                    && let Some(tuple) = resolved.exact_tuple_instance_spec(db)
                {
                    match tuple.resize(db, env, TupleLength::Fixed(length)) {
                        Ok(resized) => {
                            let narrowed = Type::tuple(TupleType::new(db, env, &resized));
                            if let TupleSpec::Variable(variable) = tuple.as_ref()
                                && variable.variable().typevartuple().is_some()
                            {
                                // Resizing forgets which TypeVarTuple these elements came from.
                                // Retain that identity alongside the observed length and elements.
                                IntersectionType::from_two_elements(db, env, resolved, narrowed)
                            } else {
                                narrowed
                            }
                        }
                        Err(_) => Type::Never,
                    }
                } else {
                    let tuple_length = resolved.tuple_instance_spec(db, env).map(|spec| spec.len());
                    let satisfies_comparison = |length_type: Type<'db>| {
                        length_type
                            .as_int_literal()
                            .is_some_and(|actual| comparison.matches(i128::from(actual), length))
                    };
                    let comparison_possible = resolved
                        .len(db, env)
                        .map(|length_type| match length_type {
                            Type::Union(union) => union
                                .elements(db)
                                .iter()
                                .any(|element| satisfies_comparison(*element)),
                            _ => satisfies_comparison(length_type),
                        })
                        .or_else(|| {
                            tuple_length
                                .map(|actual| comparison.matches_tuple_length(actual, length))
                        });

                    if comparison_possible == Some(false) {
                        Type::Never
                    } else {
                        resolved
                    }
                }
            }
        };

        if narrowed == resolved { ty } else { narrowed }
    }

    fn evaluate_simple_expr(
        &mut self,
        expr: &ast::Expr,
        is_positive: bool,
    ) -> Option<NarrowingConstraints<'db>> {
        let db = self.db;
        let target = PlaceExpr::try_from_expr(expr)?;
        let place = self.expect_place(&target);

        let ty = if is_positive {
            Type::AlwaysFalsy.negate(db, &self.env)
        } else {
            Type::AlwaysTruthy.negate(db, &self.env)
        };

        Some(NarrowingConstraints::from_iter([(
            place,
            NarrowingConstraint::intersection(ty),
        )]))
    }

    fn evaluate_expr_named(
        &mut self,
        expr_named: &ast::ExprNamed,
        expression: Expression<'db>,
        is_positive: bool,
    ) -> Option<NarrowingConstraints<'db>> {
        let target_constraints = self.evaluate_simple_expr(&expr_named.target, is_positive);
        let mut value_constraints =
            self.evaluate_expression_node_predicate(&expr_named.value, expression, is_positive);

        if let Some(value_constraints) = value_constraints.as_mut()
            && let Some(target) = PlaceExpr::try_from_expr(&expr_named.target)
            && let Some(target_place) = self.places().place_id(&target)
        {
            let places = self.places();
            // The target is rebound after the value is evaluated, invalidating constraints on the
            // target and any member places rooted at it.
            value_constraints.retain(|place, _| {
                *place != target_place
                    && !places
                        .parents(places.place(*place))
                        .any(|parent| parent == target_place)
            });
        }

        match (target_constraints, value_constraints) {
            (Some(mut target), Some(value)) => {
                merge_constraints_and(&mut target, value);
                Some(target)
            }
            (Some(constraints), None) | (None, Some(constraints)) => Some(constraints),
            (None, None) => None,
        }
    }

    fn evaluate_expr_in(&self, lhs_ty: Type<'db>, rhs_ty: Type<'db>) -> Option<Type<'db>> {
        let db = self.db;
        let rhs_ty = rhs_ty.resolve_type_alias(db);

        // The supported containers compare against their iterated elements, so union arms can be
        // combined. String membership also accepts multi-character substrings, so evaluate literal
        // haystacks separately, including when they occur in a union.
        if let Some(haystack) = rhs_ty.as_string_literal() {
            return narrow_string_membership(db, &self.env, lhs_ty, haystack.value(db), true);
        }
        if let Type::Union(union) = rhs_ty
            && union
                .elements(db)
                .iter()
                .any(|element| element.resolve_type_alias(db).as_string_literal().is_some())
        {
            let mut builder = UnionBuilder::new(db, &self.env);
            for element in union.elements(db) {
                builder = builder.add(self.evaluate_expr_in(lhs_ty, *element)?);
            }
            let narrowed = builder.build();
            return (narrowed != lhs_ty).then_some(narrowed);
        }
        let membership_type = elements_of(db, &self.env, rhs_ty)?;
        let iterable = membership_type.try_iterate(db, &self.env).ok()?;

        if iterable
            .as_fixed_length()
            .is_some_and(|fixed| fixed.all_elements().is_empty())
        {
            return Some(Type::Never);
        }
        evaluate_type_equality(
            db,
            &self.env,
            lhs_ty,
            iterable.homogeneous_element_type(db, &self.env),
            true,
            self.comparison_soundness_policy(),
        )
    }

    fn evaluate_expr_not_in(&self, lhs_ty: Type<'db>, rhs_ty: Type<'db>) -> Option<Type<'db>> {
        let db = self.db;
        if let Some(haystack) = rhs_ty.resolve_type_alias(db).as_string_literal() {
            return narrow_string_membership(db, &self.env, lhs_ty, haystack.value(db), false);
        }
        let membership_type = elements_of(db, &self.env, rhs_ty)?;
        let iterable = membership_type.try_iterate(db, &self.env).ok()?;
        let fixed_length = iterable.as_fixed_length()?;
        let mut builder = IntersectionBuilder::new(db, &self.env);
        let mut constrained = false;

        // `not in` negates equality with every element; it does not use `__ne__`. Only add an
        // exclusion when every value represented by a slot is known to compare equal.
        for element_ty in fixed_length.all_elements().iter().copied() {
            if let Some(constraint) = equality_exclusion_constraint(
                db,
                &self.env,
                element_ty,
                self.comparison_soundness_policy(),
            ) {
                builder = builder.add_positive(constraint);
                constrained = true;
            }
        }

        constrained.then(|| builder.build())
    }

    /// Preserve the precise element types of an immediately consumed list or set literal.
    ///
    /// A tuple carries the element types into equality-based narrowing, including negative
    /// constraints for singleton elements. This view does not describe a set's length or order.
    fn inline_membership_rhs_type(
        &self,
        rhs: &ast::Expr,
        inference: &ExpressionInference<'db>,
    ) -> Option<Type<'db>> {
        let db = self.db;
        let elements = extract_literal_container_element_types(db, &self.env, rhs, |element| {
            inference.expression_type(element)
        })?;
        Some(Type::heterogeneous_tuple(
            db,
            &self.env,
            elements.iter().copied(),
        ))
    }

    fn evaluate_expr_compare_op(
        &self,
        lhs_ty: Type<'db>,
        rhs_ty: Type<'db>,
        op: ast::CmpOp,
        is_positive: bool,
        soundness_policy: ComparisonSoundnessPolicy,
    ) -> Option<Type<'db>> {
        let db = self.db;
        if op == ast::CmpOp::Eq {
            return evaluate_type_equality(
                db,
                &self.env,
                lhs_ty,
                rhs_ty,
                is_positive,
                soundness_policy,
            );
        }
        if op == ast::CmpOp::NotEq {
            return evaluate_type_inequality(
                db,
                &self.env,
                lhs_ty,
                rhs_ty,
                is_positive,
                soundness_policy,
            );
        }

        let op = if is_positive { op } else { op.negate() };

        match op {
            ast::CmpOp::Is
                if let Some(comparison) =
                    WideLiteralComparison::new(db, &self.env, lhs_ty, rhs_ty) =>
            {
                comparison.positive_constraint(db, &self.env, LiteralComparisonKind::Identity)
            }
            // Testing each possible substring against each possible haystack is quadratic.
            ast::CmpOp::In | ast::CmpOp::NotIn
                if WideLiteralComparison::new(db, &self.env, lhs_ty, rhs_ty).is_some() =>
            {
                None
            }
            ast::CmpOp::IsNot => {
                let rhs_identity_ty = rhs_ty.identity_comparison_type(db, &self.env);
                let rhs_constraint = if rhs_identity_ty.is_singleton(db, &self.env) {
                    rhs_identity_ty
                } else if matches!(rhs_ty.resolve_type_alias(db), Type::TypeVar(_))
                    && rhs_ty.is_singleton(db, &self.env)
                {
                    rhs_ty
                } else {
                    return None;
                };
                Some(rhs_constraint.negate(db, &self.env))
            }
            ast::CmpOp::Is => {
                let rhs_identity_ty = rhs_ty.identity_comparison_type(db, &self.env);
                // Identity transfers the runtime type, not a `NewType` tag or type-variable
                // selection belonging to the other operand.
                let mut builder = UnionBuilder::new(db, &self.env).add(rhs_identity_ty);
                let rhs_resolved = rhs_ty.resolve_type_alias(db);
                let add_runtime_overlap = |builder: UnionBuilder<'db>, element: Type<'db>| {
                    let overlaps_only_at_runtime = |rhs_element| {
                        element.is_disjoint_from(db, &self.env, rhs_element)
                            && element
                                .identity_comparison_truthiness(db, &self.env, rhs_element)
                                .may_be_true()
                    };
                    let has_runtime_only_overlap = match rhs_resolved {
                        Type::Union(union) => union
                            .elements(db)
                            .iter()
                            .copied()
                            .any(overlaps_only_at_runtime),
                        Type::TypeVar(typevar) => {
                            match typevar.typevar(db).bound_or_constraints(db, &self.env) {
                                Some(TypeVarBoundOrConstraints::UpperBound(bound)) => {
                                    overlaps_only_at_runtime(bound)
                                }
                                Some(TypeVarBoundOrConstraints::Constraints(constraints)) => {
                                    constraints
                                        .elements(db)
                                        .iter()
                                        .copied()
                                        .any(overlaps_only_at_runtime)
                                }
                                None => overlaps_only_at_runtime(rhs_ty),
                            }
                        }
                        rhs_ty => overlaps_only_at_runtime(rhs_ty),
                    };
                    if !has_runtime_only_overlap {
                        return builder;
                    }

                    let runtime_overlap = IntersectionType::from_two_elements(
                        db,
                        &self.env,
                        element,
                        rhs_identity_ty,
                    );
                    builder.add(if runtime_overlap.is_never() {
                        element
                    } else {
                        runtime_overlap
                    })
                };

                if let Type::Union(union) = lhs_ty.resolve_type_alias(db) {
                    builder = union
                        .elements(db)
                        .iter()
                        .copied()
                        .fold(builder, add_runtime_overlap);
                } else {
                    builder = add_runtime_overlap(builder, lhs_ty);
                }
                Some(builder.build())
            }
            ast::CmpOp::In => self.evaluate_expr_in(lhs_ty, rhs_ty),
            ast::CmpOp::NotIn => self.evaluate_expr_not_in(lhs_ty, rhs_ty),
            _ => None,
        }
    }

    fn evaluate_expr_compare(
        &mut self,
        expr_compare: &ast::ExprCompare,
        expression: Expression<'db>,
        is_positive: bool,
    ) -> Option<NarrowingConstraints<'db>> {
        fn is_narrowing_target_candidate(expr: &ast::Expr) -> bool {
            matches!(
                expr,
                ast::Expr::Name(_)
                    | ast::Expr::Attribute(_)
                    | ast::Expr::Subscript(_)
                    | ast::Expr::Call(_)
                    | ast::Expr::Named(_)
            )
        }

        fn narrowable_ast(expr: &ast::Expr) -> bool {
            matches!(
                expr,
                ast::Expr::Name(_)
                    | ast::Expr::Attribute(_)
                    | ast::Expr::Subscript(_)
                    | ast::Expr::Named(_)
            )
        }

        /// Attempt to find an underlying class literal for purposes of `if type(x) is Y` narrowing.
        ///
        /// We deliberately return `None` for generic-alias types, since narrowing based
        /// on `if type(x) is Y[int]` isn't valid (this expression will never return `true`
        /// at runtime). Similarly, we return `None` for `type[Y[int]]`, type variables
        /// bound to `type[Y[int]]`, and type aliases where the underlying value is a
        /// generic class.
        fn find_underlying_class<'db>(
            db: &'db dyn Db,
            env: &ProgramEnvironment<'db>,
            ty: Type<'db>,
        ) -> Option<ClassLiteral<'db>> {
            match ty {
                Type::ClassLiteral(class) => Some(class),
                Type::SubclassOf(subclass_of) => {
                    match subclass_of.subclass_of().with_transposed_type_var(db, env) {
                        SubclassOfInner::Class(ClassType::NonGeneric(class)) => Some(class),
                        SubclassOfInner::Class(ClassType::Generic(_))
                        | SubclassOfInner::Dynamic(_)
                        | SubclassOfInner::Protocol(_) => None,
                        SubclassOfInner::TypeVar(tvar) => {
                            find_underlying_class(db, env, tvar.typevar(db).upper_bound(db, env)?)
                        }
                    }
                }
                Type::TypeVar(tvar) => {
                    find_underlying_class(db, env, tvar.typevar(db).upper_bound(db, env)?)
                }
                Type::TypeAlias(alias) => find_underlying_class(db, env, alias.value_type(db)),
                _ => None,
            }
        }

        /// Return the expression being tested by an exact runtime-class check.
        ///
        /// `x.__class__` is modeled as equivalent to `type(x)` by [`Type::dunder_class`], so
        /// comparing either expression with a class can narrow `x`.
        fn exact_class_narrowing_target<'a, 'db>(
            db: &'db dyn Db,
            inference: &ExpressionInference<'db>,
            expr: &'a ast::Expr,
        ) -> Option<&'a ast::Expr> {
            match expr.expression_value() {
                ast::Expr::Call(ast::ExprCall {
                    func,
                    arguments: ast::Arguments { args, keywords, .. },
                    ..
                }) => {
                    if keywords.is_empty()
                        && let [single_argument] = &**args
                        && let Type::ClassLiteral(called_class) = inference.expression_type(func)
                        && called_class.is_known(db, KnownClass::Type)
                    {
                        Some(single_argument)
                    } else {
                        None
                    }
                }
                ast::Expr::Attribute(ast::ExprAttribute { value, attr, .. })
                    if attr.as_str() == "__class__" =>
                {
                    Some(value)
                }
                _ => None,
            }
        }
        let db = self.db;

        let ast::ExprCompare {
            range: _,
            node_index: _,
            ops,
            operands,
        } = expr_compare;

        // Performance optimization: early return if there are no potential narrowing targets.
        if operands
            .iter()
            .all(|operand| !is_narrowing_target_candidate(operand))
        {
            return None;
        }

        if !is_positive && ops.len() > 1 {
            // We can't negate a constraint made by a multi-comparator expression, since we can't
            // know which comparison part is the one being negated.
            // For example, the negation of  `x is 1 is y is 2`, would be `(x is not 1) or (y is not 1) or (y is not 2)`
            // and that requires cross-symbol constraints, which we don't support yet.
            return None;
        }

        let inference = infer_expression_types(db, expression, TypeContext::default());

        let mut constraints = NarrowingConstraints::default();

        // Narrow unions of tuples based on element checks. For example:
        //
        //     def _(t: tuple[int, int] | tuple[None, None]):
        //         if t[0] is not None:
        //             reveal_type(t)  # tuple[int, int]
        if let Some((left, op @ (ast::CmpOp::Is | ast::CmpOp::IsNot), right)) =
            expr_compare.as_single()
            && let is_positive_check = is_positive == (*op == ast::CmpOp::Is)
            && let ast::Expr::Subscript(subscript) = left.expression_value()
            && let Type::Union(union) = inference
                .expression_type(&*subscript.value)
                .resolve_type_alias(db)
            && let Some(subscript_place_expr) = PlaceExpr::try_from_expr(&subscript.value)
            && let Some(index) = inference
                .expression_type(&*subscript.slice)
                .as_int_literal()
            && let Ok(index) = i32::try_from(index)
            && let rhs_ty = inference.expression_type(right)
        {
            let filtered = union.filter(db, |elem| {
                elem.tuple_instance_spec(db, &self.env)
                    .and_then(|spec| spec.py_index(db, &self.env, index).ok())
                    .is_none_or(|el_ty| {
                        el_ty
                            .identity_comparison_truthiness(db, &self.env, rhs_ty)
                            .negate_if(!is_positive_check)
                            .may_be_true()
                    })
            });
            if filtered != Type::Union(union) {
                let place = self.expect_place(&subscript_place_expr);
                constraints.insert(place, NarrowingConstraint::replacement(filtered));
            }
        }

        if let Some((left, op, right)) = expr_compare.as_single()
            && let Some(comparison) = LengthComparison::from_op(*op, is_positive)
        {
            let mut narrow_len_call =
                |call: &ast::ExprCall, length_type: Type<'db>, comparison: LengthComparison| {
                    let Type::FunctionLiteral(function_type) =
                        inference.expression_type(&*call.func)
                    else {
                        return;
                    };
                    if function_type.known(db) != Some(KnownFunction::Len)
                        || !call.arguments.keywords.is_empty()
                    {
                        return;
                    }
                    let [arg] = &*call.arguments.args else {
                        return;
                    };
                    let Some(length) = length_type.resolve_type_alias(db).as_int_like_literal()
                    else {
                        return;
                    };
                    let Some(target) = PlaceExpr::try_from_expr(arg) else {
                        return;
                    };

                    let arg_type = inference.expression_type(arg);
                    let narrowed = Self::narrow_type_by_len_comparison(
                        db, &self.env, arg_type, length, comparison,
                    );
                    if narrowed != arg_type {
                        insert_narrowing_constraint(
                            &mut constraints,
                            self.expect_place(&target),
                            NarrowingConstraint::replacement(narrowed),
                        );
                    }
                };

            // E.g., `len(items) == 2`
            if let ast::Expr::Call(call) = left.expression_value() {
                narrow_len_call(call, inference.expression_type(right), comparison);
            }

            // E.g., `2 == len(items)`
            if let ast::Expr::Call(call) = right.expression_value() {
                narrow_len_call(
                    call,
                    inference.expression_type(left),
                    comparison.reflected(),
                );
            }
        }

        // Narrow tagged unions of `TypedDict`s with `Literal` keys, for example:
        //
        //     class Foo(TypedDict):
        //         tag: Literal["foo"]
        //     class Bar(TypedDict):
        //         tag: Literal["bar"]
        //     def _(union: Foo | Bar):
        //         if union["tag"] == "foo":
        //             reveal_type(union)  # Foo
        //
        // Importantly, `my_typeddict_union["tag"]` isn't the place we're going to constrain.
        // Instead, we're going to constrain `my_typeddict_union` itself.
        if let Some((left, operator @ (ast::CmpOp::Eq | ast::CmpOp::NotEq), right)) =
            expr_compare.as_single()
        {
            let mut narrow_subscript = |subscript: &ast::ExprSubscript, other_type: Type<'db>| {
                let value_type = inference.expression_type(&*subscript.value);
                let slice_type = inference.expression_type(&*subscript.slice);

                if let Some((place, constraint)) = self.narrow_typeddict_subscript(
                    value_type,
                    &subscript.value,
                    slice_type,
                    other_type,
                    *operator,
                    is_positive,
                ) {
                    insert_narrowing_constraint(&mut constraints, place, constraint);
                } else if let Some((place, constraint)) = self.narrow_tuple_subscript(
                    value_type,
                    &subscript.value,
                    slice_type,
                    other_type,
                    *operator,
                    is_positive,
                ) {
                    insert_narrowing_constraint(&mut constraints, place, constraint);
                }
            };

            if let ast::Expr::Subscript(subscript) = left.expression_value() {
                narrow_subscript(subscript, inference.expression_type(right));
            }

            if let ast::Expr::Subscript(subscript) = right.expression_value() {
                narrow_subscript(subscript, inference.expression_type(left));
            }
        }

        // Narrow types when a key membership test proves that a key is present, and narrow unions
        // and intersections of `TypedDict` when a key membership test proves that a required key is
        // absent:
        //
        // class Foo(TypedDict):
        //     foo: int
        // class Bar(TypedDict):
        //     bar: int
        //
        // def _(u: Foo | Bar):
        //     if "foo" not in u:
        //         reveal_type(u)  # revealed: Bar
        if let Some((left, op @ (ast::CmpOp::In | ast::CmpOp::NotIn), right)) =
            expr_compare.as_single()
            && let Some(key) = inference.expression_type(left).as_string_literal()
            && let rhs_expr = right.expression_value()
            && let rhs_type = inference.expression_type(right)
            && is_or_contains_typeddict(db, rhs_type)
        {
            let key = key.value(db);
            let apply_constraint =
                |constraints: &mut NarrowingConstraints<'db>,
                 constraint: NarrowingConstraint<'db>| {
                    let comparator_place = PlaceExpr::try_from_expr(right)
                        .and_then(|place_expr| self.places().place_id(&place_expr));
                    if let Some(place) = comparator_place {
                        constraints.insert(place, constraint.clone());
                    }

                    let value_place = PlaceExpr::try_from_expr(rhs_expr)
                        .and_then(|place_expr| self.places().place_id(&place_expr));
                    if value_place != comparator_place
                        && let Some(place) = value_place
                    {
                        constraints.insert(place, constraint);
                    }
                };

            if is_positive == (*op == ast::CmpOp::In) {
                let narrowed = self.narrow_with_present_key(rhs_type, key);
                if narrowed != rhs_type.resolve_type_alias(db) {
                    apply_constraint(&mut constraints, NarrowingConstraint::replacement(narrowed));
                }
            } else {
                let requires_key = |td: TypedDictType<'db>| -> bool {
                    td.key_membership_truthiness(db, key).is_always_true()
                };

                let resolved_rhs_type = rhs_type.resolve_type_alias(db);

                let narrowed = match resolved_rhs_type {
                    Type::TypedDict(td) => {
                        if requires_key(td) {
                            Type::Never
                        } else {
                            resolved_rhs_type
                        }
                    }
                    Type::Intersection(intersection) => {
                        if intersection
                            .positive(db)
                            .iter()
                            .copied()
                            .filter_map(Type::as_typed_dict)
                            .any(requires_key)
                        {
                            Type::Never
                        } else {
                            resolved_rhs_type
                        }
                    }
                    Type::Union(union) => {
                        // remove all members of the union that would require the key
                        union.filter(db, |ty| match ty {
                            Type::TypedDict(td) => !requires_key(*td),
                            Type::Intersection(intersection) => !intersection
                                .positive(db)
                                .iter()
                                .copied()
                                .filter_map(Type::as_typed_dict)
                                .any(requires_key),
                            _ => true,
                        })
                    }
                    _ => resolved_rhs_type,
                };

                if narrowed != resolved_rhs_type {
                    apply_constraint(&mut constraints, NarrowingConstraint::replacement(narrowed));
                }
            }
        }

        // Expression-inference cycles can replace every subexpression's type, including literals,
        // with a cycle placeholder. This can prevent comparisons against `None` from narrowing
        // recursively inferred attributes. Other literals can encounter the same issue, but a
        // general solution would require broader changes to cycle recovery. For now, intentionally
        // preserve only `None`, whose type can be recovered directly.
        let expression_type = |expr: &ast::Expr, env: &ProgramEnvironment<'db>| {
            if expr.is_none_literal_expr() {
                Type::none(db, env)
            } else {
                inference.expression_type(expr)
            }
        };
        let mut last_rhs_ty: Option<Type> = None;

        // A comparison constrains the value that was read. In `type(x) == (x := C)` the
        // branch sees a later binding of x. Collect assignments once for the whole chain.
        let last_assignments = LazyCell::new(|| {
            let mut ends = FxHashMap::default();
            for operand in operands {
                any_over_expr(operand, |expr| {
                    if let ast::Expr::Named(named) = expr
                        && let Some(name) = named.target.as_name_expr()
                    {
                        // A comprehension forwards the assignment to its enclosing scope.
                        // A nested lambda body binds its own local name.
                        let scope = expression.scope(db);
                        let index = semantic_index(db, scope.program_file(db));
                        if let Some(inner) = index.try_expression_scope_id(expr)
                            && index
                                .ancestor_scopes(inner)
                                .take_while(|(id, _)| *id != scope.file_scope_id(db))
                                .any(|(_, inner)| inner.kind() == ScopeKind::Lambda)
                        {
                            return false;
                        }
                        let end = ends.entry(name.id.clone()).or_default();
                        *end = std::cmp::max(*end, named.end());
                    }
                    false
                });
            }
            ends
        });
        let rebound_after = |target: &ast::Expr| {
            !last_assignments.is_empty()
                && any_over_expr(target, |part| {
                    part.as_name_expr()
                        .and_then(|name| last_assignments.get(&name.id))
                        .is_some_and(|end| *end > target.end())
                })
        };

        if let Some((
            left,
            operator @ (ast::CmpOp::Eq | ast::CmpOp::NotEq | ast::CmpOp::Is | ast::CmpOp::IsNot),
            right,
        )) = expr_compare.as_single()
        {
            for (expr, other) in [(left, right), (right, left)] {
                if let ast::Expr::Attribute(attribute) = expr
                    && let Some((place, constraint)) = self.narrow_nominal_attribute(
                        inference.expression_type(&*attribute.value),
                        &attribute.value,
                        attribute.attr.id(),
                        inference.expression_type(other),
                        *operator,
                        is_positive,
                    )
                    && !rebound_after(&attribute.value)
                {
                    insert_narrowing_constraint(&mut constraints, place, constraint);
                }
            }
        }

        for (left, op, right) in expr_compare.iter() {
            let lhs_ty = last_rhs_ty.unwrap_or_else(|| expression_type(left, &self.env));
            let rhs_ty = expression_type(right, &self.env);
            let lhs_narrowing_rhs_ty = if matches!(op, ast::CmpOp::In | ast::CmpOp::NotIn) {
                self.inline_membership_rhs_type(right, inference)
                    .unwrap_or(rhs_ty)
            } else {
                rhs_ty
            };

            // A comparison of `type(x)` or `x.__class__` can constrain `x` on either side.
            for (expr, other) in [(left, rhs_ty), (right, lhs_ty)] {
                let Some(target_expr) = exact_class_narrowing_target(db, inference, expr) else {
                    continue;
                };
                let Some(target) = PlaceExpr::try_from_expr(target_expr) else {
                    continue;
                };
                let positive = match op {
                    ast::CmpOp::Is | ast::CmpOp::Eq => is_positive,
                    ast::CmpOp::IsNot | ast::CmpOp::NotEq => !is_positive,
                    _ => continue,
                };
                let Some(other_class) = find_underlying_class(db, &self.env, other) else {
                    continue;
                };
                if rebound_after(target_expr) {
                    continue;
                }
                // Excluding the exact class still permits instances of its subclasses.
                if !positive && !other_class.is_final(db) {
                    continue;
                }
                let instance_constraint =
                    Type::instance(db, &self.env, other_class.top_materialization(db))
                        .negate_if(db, &self.env, !positive);
                let constraint = if matches!(op, ast::CmpOp::Eq | ast::CmpOp::NotEq) {
                    // Keep union members whose metaclass could make a different class compare equal.
                    let target_ty = inference.expression_type(target_expr);
                    let expected_class = other.negate_if(db, &self.env, !positive);
                    let soundness_policy = self.comparison_soundness_policy();
                    let narrow_instance = |instance: Type<'db>| match self.evaluate_expr_compare_op(
                        instance.dunder_class(db, &self.env),
                        other,
                        *op,
                        is_positive,
                        soundness_policy,
                    ) {
                        Some(Type::Never) => Type::Never,
                        Some(classes) if classes.is_subtype_of(db, &self.env, expected_class) => {
                            IntersectionType::from_two_elements(
                                db,
                                &self.env,
                                instance,
                                instance_constraint,
                            )
                        }
                        _ => instance,
                    };
                    let narrowed = match target_ty.resolve_type_alias(db) {
                        Type::Union(union) => {
                            union.map(db, &self.env, |element| narrow_instance(*element))
                        }
                        _ => narrow_instance(target_ty),
                    };
                    if narrowed == target_ty {
                        continue;
                    }
                    narrowed
                } else {
                    instance_constraint
                };
                let place = self.expect_place(&target);
                constraints.insert(place, NarrowingConstraint::intersection(constraint));
            }

            // Left-hand-side narrowing for:
            // - `if x == y`
            // - `if x != y`
            // - `if x is y`
            // - `if x is not y`
            // - `if x in y`
            // - `if x not in y`
            if narrowable_ast(left)
                && let Some(narrowable) = PlaceExpr::try_from_expr(left)
                && let Some(ty) = self.evaluate_expr_compare_op(
                    lhs_ty,
                    lhs_narrowing_rhs_ty,
                    *op,
                    is_positive,
                    self.comparison_soundness_policy(),
                )
            {
                let place = self.expect_place(&narrowable);
                let constraint = NarrowingConstraint::intersection(ty);
                constraints
                    .entry(place)
                    .and_modify(|existing| {
                        *existing = existing.merge_constraint_and(constraint.clone());
                    })
                    .or_insert(constraint);
            }

            // Right-hand side narrowing for:
            // - `if y == x`
            // - `if y != x`
            // - `if y is x`
            // - `if y is not x`
            //
            // `in` and `not in` are not symmetric, so we don't narrow the right-hand side.
            if !matches!(op, ast::CmpOp::In | ast::CmpOp::NotIn)
                && narrowable_ast(right)
                && let Some(narrowable) = PlaceExpr::try_from_expr(right)
                && let Some(ty) = self.evaluate_expr_compare_op(
                    rhs_ty,
                    lhs_ty,
                    *op,
                    is_positive,
                    self.comparison_soundness_policy(),
                )
            {
                let place = self.expect_place(&narrowable);
                let constraint = NarrowingConstraint::intersection(ty);
                constraints
                    .entry(place)
                    .and_modify(|existing| {
                        *existing = existing.merge_constraint_and(constraint.clone());
                    })
                    .or_insert(constraint);

                // Use the narrowed type for subsequent comparisons in a chain.
                last_rhs_ty = Some(IntersectionType::from_two_elements(
                    db, &self.env, rhs_ty, ty,
                ));
            } else {
                last_rhs_ty = Some(rhs_ty);
            }
        }
        Some(constraints)
    }

    fn evaluate_expr_call(
        &mut self,
        expr_call: &ast::ExprCall,
        expression: Expression<'db>,
        is_positive: bool,
    ) -> Option<NarrowingConstraints<'db>> {
        let db = self.db;
        let inference = infer_expression_types(db, expression, TypeContext::default());

        // During loop inference, even the callee can temporarily be `Divergent`. Treating that
        // as a call with no narrowing would expose unguarded alternatives to the loop body. For
        // example, `while isinstance(x, list): x = x[0]` could subscript an `int` alternative and
        // feed the resulting recovery `Unknown` back into every subsequent cycle iteration.
        if inference.is_provisional() {
            self.is_provisional = true;
            return None;
        }

        if let Some(type_guard_call_constraints) =
            self.evaluate_type_guard_call(inference, expr_call, is_positive)
        {
            return Some(type_guard_call_constraints);
        }

        let callable_ty = inference.expression_type(&*expr_call.func);

        match callable_ty {
            // For the expression `len(E)`, we narrow the type based on whether len(E) is truthy
            // (i.e., whether E is non-empty). We only narrow the parts of the type where we know
            // `__bool__` and `__len__` are consistent (literals, tuples). Non-narrowable parts
            // (str, list, etc.) are kept unchanged.
            Type::FunctionLiteral(function_type)
                if expr_call.arguments.args.len() == 1
                    && expr_call.arguments.keywords.is_empty()
                    && function_type.known(db) == Some(KnownFunction::Len) =>
            {
                let arg = &expr_call.arguments.args[0];
                let arg_ty = inference.expression_type(arg);

                // Narrow only the parts of the type that are safe to narrow based on len().
                if let Some(narrowed_ty) =
                    Self::narrow_type_by_len(db, &self.env, arg_ty, is_positive)
                {
                    let target = PlaceExpr::try_from_expr(arg)?;
                    let place = self.expect_place(&target);
                    Some(NarrowingConstraints::from_iter([(
                        place,
                        NarrowingConstraint::intersection(narrowed_ty),
                    )]))
                } else {
                    None
                }
            }
            Type::FunctionLiteral(function_type) if expr_call.arguments.keywords.is_empty() => {
                let [first_arg, second_arg] = &*expr_call.arguments.args else {
                    return None;
                };
                let first_arg = PlaceExpr::try_from_expr(first_arg)?;
                let function = function_type.known(db)?;
                let place = self.expect_place(&first_arg);

                if function == KnownFunction::HasAttr {
                    let attr = inference
                        .expression_type(second_arg)
                        .as_string_literal()?
                        .value(db);

                    if !is_identifier(attr) {
                        return None;
                    }

                    // Since `hasattr` only checks if an attribute is readable,
                    // the type of the protocol member should be a read-only property that returns `object`.
                    let constraint = Type::protocol_with_readonly_members(
                        db,
                        &self.env,
                        [(attr, Type::object())],
                    );

                    return Some(NarrowingConstraints::from_iter([(
                        place,
                        NarrowingConstraint::intersection(constraint.negate_if(
                            db,
                            &self.env,
                            !is_positive,
                        )),
                    )]));
                }

                let function = function.into_classinfo_constraint_function()?;

                let class_info_ty = inference.expression_type(second_arg);

                let use_generic_filtering = is_positive
                    && !self
                        .db
                        .analysis_settings(self.scope().file(self.db))
                        .strict_generic_narrowing;
                function
                    .generate_constraint(
                        db,
                        &self.env,
                        class_info_ty,
                        is_positive,
                        use_generic_filtering,
                    )
                    .map(|target| {
                        let constraint_type = target.negate_if(db, &self.env, !is_positive);
                        let constraint = if use_generic_filtering {
                            NarrowingConstraint::generic_filtering(target)
                        } else {
                            NarrowingConstraint::intersection(constraint_type)
                        };
                        let mut constraints =
                            NarrowingConstraints::from_iter([(place, constraint)]);
                        let argument = &expr_call.arguments.args[0];
                        if let ast::Expr::Subscript(subscript) = argument.expression_value()
                            && let Some((tuple_place, tuple_constraint)) = self
                                .narrow_tuple_subscript_by_type(
                                    inference,
                                    expr_call,
                                    subscript,
                                    constraint_type,
                                    use_generic_filtering,
                                )
                        {
                            insert_narrowing_constraint(
                                &mut constraints,
                                tuple_place,
                                tuple_constraint,
                            );
                        }
                        constraints
                    })
            }
            // for the expression `bool(E)`, we further narrow the type based on `E`
            Type::ClassLiteral(class_type)
                if expr_call.arguments.args.len() == 1
                    && expr_call.arguments.keywords.is_empty()
                    && class_type.is_known(db, KnownClass::Bool) =>
            {
                self.evaluate_expression_node_predicate(
                    &expr_call.arguments.args[0],
                    expression,
                    is_positive,
                )
            }
            _ => None,
        }
    }

    // Helper to evaluate TypeGuard/TypeIs narrowing for a call expression.
    // This is based on the call expression's return type, so it applies to any callable type.
    fn evaluate_type_guard_call(
        &mut self,
        inference: &ExpressionInference<'db>,
        expr_call: &ast::ExprCall,
        is_positive: bool,
    ) -> Option<NarrowingConstraints<'db>> {
        let db = self.db;
        let return_ty = inference.expression_type(expr_call);

        let place_and_constraint = match return_ty {
            Type::TypeIs(type_is) => {
                let (_, place) = type_is.place_info(db)?;
                let mut target = type_is.return_type(db);

                // An unresolved target does not establish that either branch is unreachable.
                // Materializing Divergent to object here would discard the recursive marker
                // from the negative branch before its target type becomes available.
                if target.is_divergent() {
                    self.is_provisional = true;
                    return None;
                }

                if let Some(kind) = type_is.materialization_kind(db) {
                    let kind = if is_positive { kind } else { kind.flip() };
                    target = target.materialization(db, &self.env, kind);
                }

                let use_generic_filtering = is_positive
                    && !db
                        .analysis_settings(self.scope().file(db))
                        .strict_generic_narrowing;
                let constraint_type = if use_generic_filtering {
                    target
                } else {
                    target
                        .top_materialization(db, &self.env)
                        .negate_if(db, &self.env, !is_positive)
                };
                let constraint = if use_generic_filtering {
                    NarrowingConstraint::generic_filtering(constraint_type)
                } else {
                    NarrowingConstraint::intersection(constraint_type)
                };
                let mut constraints = NarrowingConstraints::from_iter([(place, constraint)]);
                for argument in expr_call.arguments.args.iter().chain(
                    expr_call
                        .arguments
                        .keywords
                        .iter()
                        .map(|keyword| &keyword.value),
                ) {
                    if let ast::Expr::Subscript(subscript) = argument.expression_value()
                        && let Some(argument_place) = PlaceExpr::try_from_expr(argument)
                        && self.expect_place(&argument_place) == place
                        && let Some((tuple_place, tuple_constraint)) = self
                            .narrow_tuple_subscript_by_type(
                                inference,
                                expr_call,
                                subscript,
                                constraint_type,
                                use_generic_filtering,
                            )
                    {
                        insert_narrowing_constraint(
                            &mut constraints,
                            tuple_place,
                            tuple_constraint,
                        );
                    }
                }
                return Some(constraints);
            }
            // TypeGuard only narrows in the positive case
            Type::TypeGuard(type_guard) if is_positive => {
                let (_, place) = type_guard.place_info(db)?;
                Some((
                    place,
                    NarrowingConstraint::replacement(type_guard.return_type(db)),
                ))
            }
            _ => None,
        }?;

        Some(NarrowingConstraints::from_iter([place_and_constraint]))
    }

    fn evaluate_negative_match_pattern_singleton(
        &mut self,
        subject: Expression<'db>,
        singleton: ast::Singleton,
    ) -> Option<NarrowingConstraints<'db>> {
        let db = self.db;
        let subject = PlaceExpr::try_from_expr(subject.node_ref(db).node(self.module))?;
        let place = self.expect_place(&subject);

        let ty = singleton_pattern_type(db, &self.env, singleton).negate(db, &self.env);
        Some(NarrowingConstraints::from_iter([(
            place,
            NarrowingConstraint::intersection(ty),
        )]))
    }

    fn evaluate_negative_match_pattern(
        &self,
        subject: Expression<'db>,
        pattern: &PatternPredicateKind<'db>,
    ) -> Option<NarrowingConstraints<'db>> {
        let db = self.db;
        let subject_place = PlaceExpr::try_from_expr(subject.node_ref(db).node(self.module))?;
        let place = self.expect_place(&subject_place);
        let subject_ty = infer_same_file_expression_type(db, subject, TypeContext::default());
        let definitely_matched = match pattern {
            PatternPredicateKind::Or(patterns) => {
                same_enum_or_pattern_type(db, &self.env, patterns, subject_ty)?
            }
            _ => definite_match_pattern_type_for_subject(db, &self.env, pattern, subject_ty),
        };
        if definitely_matched.is_never() {
            return None;
        }

        Some(NarrowingConstraints::from_iter([(
            place,
            NarrowingConstraint::intersection(definitely_matched.negate(db, &self.env)),
        )]))
    }

    fn evaluate_negative_match_pattern_sequence(
        &mut self,
        subject: Expression<'db>,
        kind: &SequencePatternPredicateKind<'db>,
        pattern: &PatternPredicateKind<'db>,
    ) -> PatternNarrowingResult<'db> {
        let db = self.db;
        let subject_node = subject.node_ref(db).node(self.module);

        // A tuple or list expression has no place that can be narrowed as a whole. For example:
        //
        //     match (a, b):
        //         case (A(), B()):
        //
        // Apply the element constraints to the narrowable elements of the subject expression.
        if let Some(elements) = Self::sequence_expression_elements(subject_node) {
            return self.evaluate_match_pattern_sequence_for_subject_element(
                subject, elements, kind, false, None,
            );
        }

        let Some(subject_place) = PlaceExpr::try_from_expr(subject_node) else {
            return PatternNarrowingResult::Possible(None);
        };

        let subject_ty = infer_same_file_expression_type(db, subject, TypeContext::default());
        let narrowed_ty = pattern_binding_fallthrough_type(db, &self.env, pattern, subject_ty);
        if narrowed_ty == subject_ty {
            return PatternNarrowingResult::Possible(None);
        }

        let place = self.expect_place(&subject_place);

        PatternNarrowingResult::Possible(Some(NarrowingConstraints::from_iter([(
            place,
            NarrowingConstraint::intersection(narrowed_ty),
        )])))
    }

    fn sequence_expression_elements(expression: &ast::Expr) -> Option<&[ast::Expr]> {
        match expression {
            ast::Expr::List(list) => Some(&list.elts),
            ast::Expr::Tuple(tuple) => Some(&tuple.elts),
            _ => None,
        }
    }

    fn evaluate_match_pattern_sequence_for_subject_element(
        &mut self,
        subject_expression: Expression<'db>,
        elements: &[ast::Expr],
        kind: &SequencePatternPredicateKind<'db>,
        is_positive: bool,
        target: Option<ExpressionNodeKey>,
    ) -> PatternNarrowingResult<'db> {
        // A starred display has variable runtime length, so its elements cannot be aligned with
        // the pattern without separately modeling the value consumed by the star.
        if elements.iter().any(ast::Expr::is_starred_expr) {
            return PatternNarrowingResult::Possible(None);
        }

        let (prefix_patterns, suffix_patterns) =
            if let Some((prefix, suffix)) = kind.split_around_star() {
                if elements.len() < prefix.len() + suffix.len() {
                    return PatternNarrowingResult::Impossible;
                }
                (prefix, suffix)
            } else {
                if elements.len() != kind.patterns.len() {
                    return PatternNarrowingResult::Impossible;
                }
                (kind.patterns.as_ref(), &[][..])
            };

        if !is_positive {
            return PatternNarrowingResult::Possible(None);
        }

        let element_patterns = elements
            .iter()
            .zip(prefix_patterns)
            .chain(elements.iter().rev().zip(suffix_patterns.iter().rev()));
        let mut constraints = None;
        for (element, pattern) in element_patterns {
            match self.evaluate_match_pattern_for_subject_element(
                subject_expression,
                element,
                pattern,
                target,
            ) {
                PatternNarrowingResult::Impossible => return PatternNarrowingResult::Impossible,
                PatternNarrowingResult::Possible(element_constraints) => {
                    constraints =
                        Self::merge_optional_constraints_and(constraints, element_constraints);
                }
            }
        }

        PatternNarrowingResult::Possible(constraints)
    }

    fn evaluate_match_pattern_for_subject_element(
        &mut self,
        subject_expression: Expression<'db>,
        subject: &ast::Expr,
        pattern: &PatternPredicateKind<'db>,
        target: Option<ExpressionNodeKey>,
    ) -> PatternNarrowingResult<'db> {
        let db = self.db;
        if let Some(elements) = Self::sequence_expression_elements(subject) {
            return match pattern {
                PatternPredicateKind::Sequence(kind) => self
                    .evaluate_match_pattern_sequence_for_subject_element(
                        subject_expression,
                        elements,
                        kind,
                        true,
                        target,
                    ),
                PatternPredicateKind::As(Some(pattern), _) => self
                    .evaluate_match_pattern_for_subject_element(
                        subject_expression,
                        subject,
                        pattern,
                        target,
                    ),
                PatternPredicateKind::Or(patterns) => PatternNarrowingResult::merge_alternatives(
                    patterns.iter().map(|pattern| {
                        self.evaluate_match_pattern_for_subject_element(
                            subject_expression,
                            subject,
                            pattern,
                            target,
                        )
                    }),
                    Self::merge_optional_constraints_or,
                ),
                _ => PatternNarrowingResult::Possible(None),
            };
        }

        let subject_expr = subject;
        let Some(subject) = PlaceExpr::try_from_expr(subject_expr) else {
            return PatternNarrowingResult::Possible(None);
        };
        let subject_ty = infer_expression_types(db, subject_expression, TypeContext::default())
            .expression_type(subject_expr);
        let Some(constraint) = self.positive_subject_constraint(pattern, subject_ty) else {
            return PatternNarrowingResult::Possible(None);
        };
        if NarrowingConstraint::intersection(subject_ty)
            .merge_constraint_and(constraint.clone())
            .evaluate_constraint_type(db, &self.env)
            .is_never()
        {
            return PatternNarrowingResult::Impossible;
        }
        if let Some(target) = target
            && ExpressionNodeKey::from(subject_expr) != target
        {
            return PatternNarrowingResult::Possible(None);
        }
        PatternNarrowingResult::Possible(Some(NarrowingConstraints::from_iter([(
            self.expect_place(&subject),
            constraint,
        )])))
    }

    fn evaluate_match_pattern_value(
        &mut self,
        subject: Expression<'db>,
        value: Expression<'db>,
        is_positive: bool,
    ) -> Option<NarrowingConstraints<'db>> {
        let db = self.db;
        let subject_node = subject.node_ref(db).node(self.module);
        let place = {
            let subject = PlaceExpr::try_from_expr(subject_node)?;
            self.expect_place(&subject)
        };
        let subject_ty = infer_same_file_expression_type(db, subject, TypeContext::default());
        let value_ty = infer_same_file_expression_type(db, value, TypeContext::default());

        let mut constraints = self
            .evaluate_expr_compare_op(
                subject_ty,
                value_ty,
                ast::CmpOp::Eq,
                is_positive,
                self.comparison_soundness_policy(),
            )
            .map_or_default(|ty| {
                NarrowingConstraints::from_iter([(place, NarrowingConstraint::intersection(ty))])
            });

        // Narrow tagged unions of `TypedDict`s with `Literal` keys, for example:
        //
        //     class Foo(TypedDict):
        //         tag: Literal["foo"]
        //     class Bar(TypedDict):
        //         tag: Literal["bar"]
        //     def _(union: Foo | Bar):
        //         match union["tag"]:
        //             case "foo":
        //                 reveal_type(union)  # Foo
        //
        // Like in the `if` statement case, we're constraining `union` itself, not `union["tag"]`.
        if let ast::Expr::Subscript(subscript) = subject_node {
            let inference = infer_expression_types(db, subject, TypeContext::default());
            if let Some((place, constraint)) = self.narrow_typeddict_subscript(
                inference.expression_type(&*subscript.value),
                &subscript.value,
                inference.expression_type(&*subscript.slice),
                value_ty,
                ast::CmpOp::Eq,
                is_positive,
            ) {
                constraints.insert(place, constraint);
            }
            // Narrow tagged unions of tuples with `Literal` elements, just like `if` statements.
            else if let Some((place, constraint)) = self.narrow_tuple_subscript(
                inference.expression_type(&*subscript.value),
                &subscript.value,
                inference.expression_type(&*subscript.slice),
                value_ty,
                ast::CmpOp::Eq,
                is_positive,
            ) {
                constraints.insert(place, constraint);
            }
        } else if let ast::Expr::Attribute(attribute) = subject_node {
            let inference = infer_expression_types(db, subject, TypeContext::default());
            if let Some((place, constraint)) = self.narrow_nominal_attribute(
                inference.expression_type(&*attribute.value),
                &attribute.value,
                attribute.attr.id(),
                value_ty,
                ast::CmpOp::Eq,
                is_positive,
            ) {
                constraints.insert(place, constraint);
            }
        }

        Some(constraints)
    }

    fn evaluate_bool_op(
        &mut self,
        expr_bool_op: &ExprBoolOp,
        expression: Expression<'db>,
        is_positive: bool,
    ) -> Option<NarrowingConstraints<'db>> {
        let db = self.db;
        let inference = infer_expression_types(db, expression, TypeContext::default());
        let env = self.env.clone();
        let sub_constraints = expr_bool_op
            .values
            .iter()
            // filter our arms with statically known truthiness
            .filter(|expr| {
                inference.expression_type(*expr).bool(db, &env)
                    != match expr_bool_op.op {
                        BoolOp::And => Truthiness::AlwaysTrue,
                        BoolOp::Or => Truthiness::AlwaysFalse,
                    }
            })
            .map(|sub_expr| {
                self.evaluate_expression_node_predicate(sub_expr, expression, is_positive)
            })
            .collect::<Vec<_>>();
        match (expr_bool_op.op, is_positive) {
            (BoolOp::And, true) | (BoolOp::Or, false) => {
                let mut aggregation: Option<NarrowingConstraints> = None;
                for sub_constraint in sub_constraints.into_iter().flatten() {
                    if let Some(ref mut some_aggregation) = aggregation {
                        merge_constraints_and(some_aggregation, sub_constraint);
                    } else {
                        aggregation = Some(sub_constraint);
                    }
                }
                aggregation
            }
            (BoolOp::Or, true) | (BoolOp::And, false) => {
                let (mut first, rest) = {
                    let mut it = sub_constraints.into_iter();
                    (it.next()?, it)
                };

                if let Some(ref mut first) = first {
                    for rest_constraint in rest {
                        merge_constraints_or(first, rest_constraint?);
                    }
                }
                first
            }
        }
    }

    /// Narrow tagged unions of `TypedDict`s with `Literal` keys.
    ///
    /// Given a subscript expression like `union["tag"]` where `union` is a `TypedDict` (or union
    /// containing `TypedDict`s), and a comparison value like `"foo"`, this method creates a
    /// constraint on `union` (not `union["tag"]`) that narrows it based on the tag value.
    ///
    /// Returns `Some((place, constraint))` if narrowing is possible, `None` otherwise.
    fn narrow_typeddict_subscript(
        &self,
        subscript_value_type: Type<'db>,
        subscript_value_expr: &ast::Expr,
        subscript_key_type: Type<'db>,
        rhs_type: Type<'db>,
        operator: ast::CmpOp,
        is_positive: bool,
    ) -> Option<(ScopedPlaceId, NarrowingConstraint<'db>)> {
        let db = self.db;
        // Check preconditions: we need a TypedDict and a string key.
        if !is_or_contains_typeddict(db, subscript_value_type) {
            return None;
        }
        let subscript_place_expr = PlaceExpr::try_from_expr(subscript_value_expr)?;
        let key_literal = subscript_key_type.as_string_literal()?;

        // Compare each field before combining tag types: `str | Literal["b"]` simplifies to
        // `str`, but a field declared as `Literal["b"]` can still be ruled out by `== "a"`.
        // Use conservative semantics when constraining the containing dictionary, since a broad
        // tag can contain subclasses with arbitrary comparison methods.
        let mut excluded_tags = UnionBuilder::new(db, &self.env);
        visit_matching_typeddict_field_types(
            db,
            &self.env,
            subscript_value_type,
            key_literal.value(db),
            &mut |tag_type| {
                if let Some(constraint) = self.evaluate_expr_compare_op(
                    tag_type,
                    rhs_type,
                    operator,
                    is_positive,
                    ComparisonSoundnessPolicy::CONSERVATIVE,
                ) {
                    // A constraint can be relative to this field's type, so its complement need
                    // not describe other possible tags. Exclude only values from this domain.
                    excluded_tags.add_in_place(
                        IntersectionBuilder::new(db, &self.env)
                            .add_positive(tag_type)
                            .add_negative(constraint)
                            .build(),
                    );
                }
            },
        );
        let excluded_tags = excluded_tags.build();
        if excluded_tags.is_never() {
            return None;
        }

        let field_name = Name::from(key_literal.value(db));
        // Create a synthesized `TypedDict` describing the excluded tags. We don't
        // want to constrain the mutability or required-ness of the field, so the most
        // compatible form is not-required and read-only.
        let field = TypedDictFieldBuilder::new(excluded_tags)
            .required(false)
            .read_only(true)
            .build();
        let schema = TypedDictSchema::from_iter([(field_name, field)]);
        let synthesized_typeddict = TypedDictType::from_schema_items(db, schema);
        // Negating the synthesized `TypedDict` excludes alternatives whose tags cannot match,
        // without excluding non-`TypedDict` alternatives.
        let intersection = Type::TypedDict(synthesized_typeddict).negate(db, &self.env);
        let place = self.expect_place(&subscript_place_expr);
        Some((place, NarrowingConstraint::intersection(intersection)))
    }

    /// Narrow tagged unions of `TypedDict`s based on the truthiness of a `Literal` key.
    fn narrow_typeddict_subscript_by_truthiness(
        &self,
        subscript_value_type: Type<'db>,
        subscript_value_expr: &ast::Expr,
        subscript_key_type: Type<'db>,
        is_positive: bool,
    ) -> Option<(ScopedPlaceId, NarrowingConstraint<'db>)> {
        let db = self.db;
        if !is_or_contains_typeddict(db, subscript_value_type) {
            return None;
        }
        let subscript_place_expr = PlaceExpr::try_from_expr(subscript_value_expr)?;
        let key_literal = subscript_key_type.as_string_literal()?;

        let excluded_field_type = if is_positive {
            Type::AlwaysFalsy
        } else {
            Type::AlwaysTruthy
        };
        let field = TypedDictFieldBuilder::new(excluded_field_type)
            .required(false)
            .read_only(true)
            .build();
        let schema = TypedDictSchema::from_iter([(Name::from(key_literal.value(db)), field)]);
        let synthesized_typeddict = TypedDictType::from_schema_items(db, schema);
        let intersection = Type::TypedDict(synthesized_typeddict).negate(db, &self.env);
        let place = self.expect_place(&subscript_place_expr);
        Some((place, NarrowingConstraint::intersection(intersection)))
    }

    // TODO: Restructure this helper to return the key-presence constraint and apply it with
    // `NarrowingConstraint::intersection` at the call site instead of constructing a replacement
    // type here.
    fn narrow_with_present_key(&self, ty: Type<'db>, key: &str) -> Type<'db> {
        let db = self.db;
        let constrain = |ty, key_presence_constraint| {
            IntersectionType::from_two_elements(db, &self.env, ty, key_presence_constraint)
        };

        match ty.resolve_type_alias(db) {
            Type::Union(union) => union.map(db, &self.env, |element| {
                self.narrow_with_present_key(*element, key)
            }),
            Type::TypedDict(typed_dict)
                if typed_dict
                    .key_membership_truthiness(db, key)
                    .is_always_false() =>
            {
                Type::Never
            }
            resolved if typeddict_declares_key(db, resolved, key) => resolved,
            // TODO: Extend this to subtypes of `Mapping[str, object]` whose membership and
            // subscript operations obey the `Mapping` contract.
            resolved if is_or_contains_typeddict(db, resolved) => constrain(
                ty,
                Type::TypedDict(required_typeddict_key(db, key, Type::object())),
            ),
            _ => constrain(ty, key_membership_contains_protocol(db, &self.env, key)),
        }
    }

    /// Narrow unions of tuples by comparing an element's value.
    ///
    /// Given a subscript expression like `t[0]` where `t` is a union of tuple types, and a
    /// comparison value like `"foo"`, this method creates a constraint on `t` that narrows it
    /// based on the element value at that index.
    ///
    /// For example:
    /// ```python
    /// def _(t: tuple[Literal["a"], A] | tuple[Literal["b"], B]):
    ///     if t[0] == "a":
    ///         reveal_type(t)  # tuple[Literal["a"], A]
    /// ```
    ///
    /// Returns `Some((place, constraint))` if narrowing is possible, `None` otherwise.
    fn narrow_tuple_subscript(
        &self,
        subscript_value_type: Type<'db>,
        subscript_value_expr: &ast::Expr,
        subscript_index_type: Type<'db>,
        rhs_type: Type<'db>,
        operator: ast::CmpOp,
        is_positive: bool,
    ) -> Option<(ScopedPlaceId, NarrowingConstraint<'db>)> {
        // Filter the union based on whether each tuple element at the index could match the rhs.
        self.filter_tuple_subscript(
            subscript_value_type,
            subscript_value_expr,
            subscript_index_type,
            |element| {
                self.evaluate_expr_compare_op(
                    element,
                    rhs_type,
                    operator,
                    is_positive,
                    ComparisonSoundnessPolicy::CONSERVATIVE,
                )
                .is_none_or(|constraint| !element.is_disjoint_from(self.db, &self.env, constraint))
            },
        )
    }

    /// Narrow unions of tuples based on the truthiness of an element.
    fn narrow_tuple_subscript_by_truthiness(
        &self,
        inference: &ExpressionInference<'db>,
        subscript: &ast::ExprSubscript,
        is_positive: bool,
    ) -> Option<(ScopedPlaceId, NarrowingConstraint<'db>)> {
        // Evaluating the index can replace the tuple after it was read. Until we track
        // which binding was checked, skip tuple narrowing for subscripts containing assignment expressions.
        if any_over_expr(&subscript.value, ast::Expr::is_named_expr)
            || any_over_expr(&subscript.slice, ast::Expr::is_named_expr)
        {
            return None;
        }

        self.filter_tuple_subscript(
            inference.expression_type(&*subscript.value),
            &subscript.value,
            inference.expression_type(&*subscript.slice),
            |element| {
                element
                    .bool(self.db, &self.env)
                    .negate_if(!is_positive)
                    .may_be_true()
            },
        )
    }

    /// Apply an element's type constraint to its containing tuple union.
    fn narrow_tuple_subscript_by_type(
        &self,
        inference: &ExpressionInference<'db>,
        call: &ast::ExprCall,
        subscript: &ast::ExprSubscript,
        constraint: Type<'db>,
        use_generic_filtering: bool,
    ) -> Option<(ScopedPlaceId, NarrowingConstraint<'db>)> {
        // An assignment can replace the tuple after its element was read. Until we track
        // which binding was checked, skip tuple narrowing for calls containing assignment expressions.
        if any_over_expr(&call.func, ast::Expr::is_named_expr)
            || call
                .arguments
                .iter_source_order()
                .any(|argument| any_over_expr(argument.value(), ast::Expr::is_named_expr))
        {
            return None;
        }

        self.filter_tuple_subscript(
            inference.expression_type(&*subscript.value),
            &subscript.value,
            inference.expression_type(&*subscript.slice),
            |element| {
                if use_generic_filtering {
                    !filter_generic_narrowing_constraint(self.db, &self.env, element, constraint)
                        .is_never()
                } else {
                    !element.is_disjoint_from(self.db, &self.env, constraint)
                }
            },
        )
    }

    /// Retain tuple union members whose indexed element can satisfy a predicate.
    fn filter_tuple_subscript(
        &self,
        subscript_value_type: Type<'db>,
        subscript_value_expr: &ast::Expr,
        subscript_index_type: Type<'db>,
        mut matches: impl FnMut(Type<'db>) -> bool,
    ) -> Option<(ScopedPlaceId, NarrowingConstraint<'db>)> {
        let db = self.db;
        // We need a union type for narrowing to be useful.
        let Type::Union(union) = subscript_value_type.resolve_type_alias(db) else {
            return None;
        };

        // The subscript index must be an integer literal.
        let index = i32::try_from(subscript_index_type.as_int_literal()?).ok()?;

        let subscript_place_expr = PlaceExpr::try_from_expr(subscript_value_expr)?;
        // Skip narrowing if any tuple in the union has an out-of-bounds index.
        // A diagnostic will be emitted elsewhere for the out-of-bounds access.
        if any_tuple_has_out_of_bounds_index(db, &self.env, union, index) {
            return None;
        }

        let filtered = union.filter(db, |element| {
            element
                .tuple_instance_spec(db, &self.env)
                .and_then(|spec| spec.py_index(db, &self.env, index).ok())
                .is_none_or(&mut matches)
        });

        // Only create a constraint if we actually narrowed something.
        if filtered != Type::Union(union) {
            let place = self.expect_place(&subscript_place_expr);
            Some((place, NarrowingConstraint::replacement(filtered)))
        } else {
            None
        }
    }

    fn narrow_nominal_attribute(
        &self,
        attribute_value_type: Type<'db>,
        attribute_value_expr: &ast::Expr,
        attribute_name: &str,
        rhs_type: Type<'db>,
        operator: ast::CmpOp,
        is_positive: bool,
    ) -> Option<(ScopedPlaceId, NarrowingConstraint<'db>)> {
        let db = self.db;
        let Type::Union(union) = attribute_value_type.resolve_type_alias(db) else {
            return None;
        };

        let narrowed = union.filter_expanding_aliases(db, &self.env, |element| {
            element
                .member(db, &self.env, attribute_name)
                .place
                .ignore_possibly_undefined()
                .is_none_or(|attribute_type| match operator {
                    ast::CmpOp::Eq | ast::CmpOp::NotEq => self
                        .evaluate_expr_compare_op(
                            attribute_type,
                            rhs_type,
                            operator,
                            is_positive,
                            ComparisonSoundnessPolicy::CONSERVATIVE,
                        )
                        .is_none_or(|constraint| {
                            !attribute_type.is_disjoint_from(db, &self.env, constraint)
                        }),
                    ast::CmpOp::Is | ast::CmpOp::IsNot => attribute_type
                        .identity_comparison_truthiness(db, &self.env, rhs_type)
                        .negate_if(is_positive != operator.is_is())
                        .may_be_true(),
                    _ => true,
                })
        });

        if narrowed == Type::Union(union) {
            return None;
        }

        let attribute_value_place_expr = PlaceExpr::try_from_expr(attribute_value_expr)?;
        let place = self.expect_place(&attribute_value_place_expr);
        Some((place, NarrowingConstraint::replacement(narrowed)))
    }

    fn narrow_nominal_attribute_by_truthiness(
        &self,
        attribute_value_type: Type<'db>,
        attribute_value_expr: &ast::Expr,
        attribute_name: &str,
        is_positive: bool,
    ) -> Option<(ScopedPlaceId, NarrowingConstraint<'db>)> {
        let db = self.db;
        let Type::Union(union) = attribute_value_type.resolve_type_alias(db) else {
            return None;
        };

        let narrowed = union.filter_expanding_aliases(db, &self.env, |element| {
            element
                .member(db, &self.env, attribute_name)
                .place
                .ignore_possibly_undefined()
                .is_none_or(|attribute_type| {
                    let truthiness = attribute_type.bool(db, &self.env);
                    if is_positive {
                        truthiness.may_be_true()
                    } else {
                        truthiness.may_be_false()
                    }
                })
        });

        if narrowed == Type::Union(union) {
            return None;
        }

        let attribute_value_place_expr = PlaceExpr::try_from_expr(attribute_value_expr)?;
        let place = self.expect_place(&attribute_value_place_expr);
        Some((place, NarrowingConstraint::replacement(narrowed)))
    }
}

// Return true if the given type is a `TypedDict` or a union or intersection that includes at least
// one `TypedDict` (even if other types are also present), or a type alias to such a type.
fn is_or_contains_typeddict<'db>(db: &'db dyn Db, ty: Type<'db>) -> bool {
    match ty {
        Type::RecursiveVar(_) => {
            unreachable!("semantic operation on an unbound recursive variable")
        }
        Type::TypedDict(_) => true,
        Type::Intersection(intersection) => intersection
            .positive(db)
            .iter()
            .any(|intersection_element_ty| is_or_contains_typeddict(db, *intersection_element_ty)),
        Type::Union(union) => union
            .elements(db)
            .iter()
            .any(|union_member_ty| is_or_contains_typeddict(db, *union_member_ty)),
        Type::TypeAlias(alias) => is_or_contains_typeddict(db, alias.value_type(db)),
        Type::Recursive(recursive) => recursive
            .unfold(db, &recursive.environment(db))
            .is_unfolded_and(|unfolded| is_or_contains_typeddict(db, unfolded)),

        Type::Dynamic(_)
        | Type::Divergent(_)
        | Type::Never
        | Type::EnumComplement(_)
        | Type::FunctionLiteral(_)
        | Type::BoundMethod(_)
        | Type::KnownBoundMethod(_)
        | Type::WrapperDescriptor(_)
        | Type::DataclassDecorator(_)
        | Type::DataclassTransformer(_)
        | Type::Callable(_)
        | Type::ModuleLiteral(_)
        | Type::ClassLiteral(_)
        | Type::GenericAlias(_)
        | Type::SubclassOf(_)
        | Type::NominalInstance(_)
        | Type::ProtocolInstance(_)
        | Type::SpecialForm(_)
        | Type::KnownInstance(_)
        | Type::PropertyInstance(_)
        | Type::SlotDescriptor(_)
        | Type::AlwaysTruthy
        | Type::AlwaysFalsy
        | Type::LiteralValue(_)
        | Type::TypeVar(_)
        | Type::BoundSuper(_)
        | Type::TypeIs(_)
        | Type::TypeGuard(_)
        | Type::TypeForm(_)
        | Type::NewTypeInstance(_) => false,
    }
}

fn typeddict_declares_key<'db>(db: &'db dyn Db, ty: Type<'db>, key: &str) -> bool {
    match ty {
        Type::TypedDict(typed_dict) => typed_dict.items(db).contains_key(key),
        Type::Intersection(intersection) => intersection
            .positive(db)
            .iter()
            .any(|element| typeddict_declares_key(db, *element, key)),
        Type::Union(union) => union
            .elements(db)
            .iter()
            .any(|element| typeddict_declares_key(db, *element, key)),
        Type::TypeAlias(alias) => typeddict_declares_key(db, alias.value_type(db), key),
        _ => false,
    }
}

/// Return a synthesized `TypedDict` that represents safe subscript access for a present key on a
/// `TypedDict`-containing type.
///
/// For `TypedDict`s, a positive key-membership test proves more than containment: it also makes
/// string-literal subscript access with that key valid. In the `if` branch below, the `Bar` arm
/// keeps its original shape but is intersected with this schema so `u["foo"]` is accepted:
///
/// ```python
/// class Foo(TypedDict):
///     foo: int
///
/// class Bar(TypedDict):
///     bar: int
///
/// def f(u: Foo | Bar):
///     if "foo" in u:
///         reveal_type(u["foo"])  # object
/// ```
fn required_typeddict_key<'db>(
    db: &'db dyn Db,
    key: &str,
    value_ty: Type<'db>,
) -> TypedDictType<'db> {
    let field = TypedDictFieldBuilder::new(value_ty)
        .required(true)
        .read_only(true)
        .build();
    let schema = TypedDictSchema::from_iter([(Name::from(key), field)]);
    TypedDictType::from_schema_items(db, schema)
}

/// Return a synthesized protocol that records a true key-membership test without implying
/// subscript access.
///
/// For non-`TypedDict` types, `"key" in value` only proves that membership is true. It does not
/// prove that `value["key"]` is valid:
///
/// ```python
/// def f(s: Literal["abc"]):
///     if "a" in s:
///         s["a"]  # Runtime `TypeError`
/// ```
///
/// Non-`TypedDict` union arms therefore receive this `__contains__` protocol instead of the
/// synthesized `TypedDict` used for `TypedDict` arms.
fn key_membership_contains_protocol<'db>(
    db: &'db dyn Db,
    env: &ProgramEnvironment<'db>,
    key: &str,
) -> Type<'db> {
    let signature = Signature::new(
        Parameters::standard([
            Parameter::positional_only(Some(Name::new_static("self"))),
            Parameter::positional_only(Some(Name::new_static("key")))
                .with_annotated_type(Type::string_literal(db, key)),
        ]),
        Type::bool_literal(true),
    );

    Type::protocol_with_methods(
        db,
        env,
        [("__contains__", CallableType::function_like(db, signature))],
    )
}

/// Visit matching `TypedDict` field types, ignoring other alternatives and missing fields.
fn visit_matching_typeddict_field_types<'db>(
    db: &'db dyn Db,
    env: &ProgramEnvironment<'db>,
    ty: Type<'db>,
    field_name: &str,
    visit: &mut impl FnMut(Type<'db>),
) {
    let elements = match ty {
        Type::RecursiveVar(_) => {
            unreachable!("semantic operation on an unbound recursive variable")
        }
        Type::TypedDict(td) => {
            if let Some(field) = td.items(db).get(field_name) {
                visit(field.declared_ty);
            }
            return;
        }
        Type::TypeAlias(alias) => {
            return visit_matching_typeddict_field_types(
                db,
                env,
                alias.value_type(db),
                field_name,
                visit,
            );
        }
        Type::Recursive(recursive) => {
            if let UnfoldResult::Unfolded(unfolded) = recursive.unfold(db, env) {
                visit_matching_typeddict_field_types(db, env, unfolded, field_name, visit);
            }
            return;
        }
        Type::Union(union) => Either::Left(union.elements(db).iter()),
        Type::Intersection(intersection) => Either::Right(intersection.positive(db).iter()),
        _ => return,
    };

    for element in elements {
        visit_matching_typeddict_field_types(db, env, *element, field_name, visit);
    }
}

/// Check if any tuple in the union has an out-of-bounds index.
///
/// If the index is out of bounds for any tuple, we should skip narrowing entirely
/// since a diagnostic will be emitted elsewhere for the out-of-bounds access.
fn any_tuple_has_out_of_bounds_index<'db>(
    db: &'db dyn Db,
    env: &ProgramEnvironment<'db>,
    union: UnionType<'db>,
    index: i32,
) -> bool {
    union.elements(db).iter().any(|elem| {
        elem.tuple_instance_spec(db, env)
            .is_some_and(|spec| spec.py_index(db, env, index).is_err())
    })
}

pub(crate) trait NarrowingEvaluatorExtension<'db> {
    fn narrow(
        &self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        base_type: Type<'db>,
        place: ScopedPlaceId,
    ) -> Type<'db>;
}

impl<'db> NarrowingEvaluatorExtension<'db> for NarrowingEvaluator<'_, 'db> {
    fn narrow(
        &self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        base_type: Type<'db>,
        place: ScopedPlaceId,
    ) -> Type<'db> {
        narrow_type_by_constraint(db, env, self, base_type, place)
    }
}
