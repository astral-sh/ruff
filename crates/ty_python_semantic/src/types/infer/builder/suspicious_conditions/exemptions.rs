//! Redundant-condition exemptions for assertions, environment guards, and defensive exits.
//!
//! "Environment guards" select code for a particular Python version, platform, or type-checking
//! context. For example, `if sys.version_info >= (3, 14)`, `if sys.platform == "win32"`,
//! `if os.name == "posix"`, and `if TYPE_CHECKING` are all environment guards. Their outcomes
//! may be fixed for the configured environment while still serving a purpose in code that is
//! designed to support multiple environments.

use ruff_db::parsed::parsed_module;
use ruff_python_ast::{self as ast, helpers::any_over_expr, name::Name};
use ruff_text_size::Ranged;
use rustc_hash::{FxHashMap, FxHashSet};
use smallvec::SmallVec;
use ty_module_resolver::{KnownModule, file_to_module};
use ty_python_core::{
    BindingWithConstraintsIterator, ProgramFile,
    definition::{Definition, DefinitionKind},
    expression::Expression,
    global_scope,
    place::{PlaceExpr, ScopedPlaceId},
    place_table,
    predicate::PredicateNode,
    reachability_constraints::ScopedReachabilityConstraintId,
    scope::ScopeId,
    semantic_index, use_def_map,
};

use crate::{
    Db, Program, ProgramEnvironment,
    place::{ConsideredDefinitions, RequiresExplicitReExport, place_by_id, place_from_bindings},
    place_load::{
        ImplicitPlaceLoad, PlaceLoadMode, PlaceLoadResolutionProcedure, PlaceLoadResolutionStep,
        PlaceLoadSourceKind,
    },
    reachability::{CheckpointBoundary, INITIAL_CHECKPOINT_MASK, terminal_reachability},
    types::{
        Type, TypeContext,
        definition_resolution::{
            ImportAliasResolution, ResolvedDefinition, definitions_for_attribute,
            definitions_for_name, resolve_definition,
        },
        diagnostic::REDUNDANT_CONDITION_STRICT,
        infer::{
            TypeInferenceBuilder,
            builder::suspicious_conditions::{SuiteExitKind, suite_ends_with_exit},
        },
        infer_definition_types, infer_expression_types,
    },
};

use super::{ConditionKind, RedundantCondition};

/// The context in which a boolean test occurs.
///
/// This is used to help determine whether a test should be exempt from one or both
/// redundant-condition rules. For example, the same always-true comparison can be reported in
/// an `if` condition but exempt in an assertion.
///
/// [`ConditionKind`] determines the rule that will be applied if the condition is not exempted.
/// This context determines whether the test serves a purpose that makes reporting it undesirable.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum RedundantConditionContext {
    /// A boolean test checked without the additional exemptions represented by the other variants.
    ///
    /// This includes ordinary `if` conditions. For example:
    ///
    /// ```python
    /// def check(value: str):
    ///     if isinstance(value, str):  # Always true; flagged by `redundant-condition-strict`.
    ///         print(value)
    /// ```
    ///
    /// The special cases for assertions and checks that reject unexpected input are described
    /// by [`Self::Assertion`] and [`Self::DefensiveExit`].
    Standalone,

    /// A test within an assertion, including the complete assertion and tests in call arguments.
    ///
    /// Tests classified as [`ConditionKind::Boolean`] or [`ConditionKind::ShortCircuit`] are exempt.
    /// Other always-truthy or always-falsy values remain eligible for `redundant-condition`, or
    /// `redundant-condition-strict` if classified as [`ConditionKind::ContainsWalrus`].
    ///
    /// ```python
    /// def check(value: int, other: object, flag: bool):
    ///     assert isinstance(value, int)  # Defensive runtime check; exempt.
    ///     assert flag and (other or True)  # No diagnostic on `other or True`.
    ///     assert other or True  # Short-circuit assertion; exempt.
    /// ```
    ///
    /// An uncalled function in `assert not ready` is still reported: the function itself is an
    /// always-truthy value even though the complete assertion always fails.
    Assertion,

    /// Whether the branches of an `if` or `elif` test reject unexpected input or an
    /// unsupported operation.
    ///
    /// We call that rejection a "defensive exit". For example, a function might raise `TypeError`
    /// if its argument has the wrong type. Type annotations do not enforce this at runtime, so
    /// the check can still be useful when the function is called from untyped code. We therefore
    /// exempt conditions in [`ConditionKind::Boolean`] and [`ConditionKind::ShortCircuit`] when
    /// their fixed truthiness rules out taking a defensive branch.
    ///
    /// ```python
    /// def check(value: int):
    ///     # Always false according to the annotation,
    ///     # but exempted from diagnostics due to the defensive exit in the branch body:
    ///     if not isinstance(value, int):  
    ///         raise TypeError("expected an integer")
    /// ```
    ///
    /// The code that rejects the input can also be in an `else` branch:
    ///
    /// ```python
    /// def check(value: int):
    ///     # Always true according to the annotation,
    ///     # but exempted from diagnostics due to the defensive exit in the `else`-branch body:
    ///     if isinstance(value, int):  
    ///         ...
    ///     else:
    ///         raise TypeError("expected an integer")
    /// ```
    ///
    /// Or after an always-true final `if` or `elif` whose body ends in a recognized exit:
    ///
    /// ```python
    /// def check(value: int):
    ///     # Always true according to the annotation,
    ///     # but exempted from diagnostics due to the defensive exit in the body
    ///     # of the "implicit `else`" after the final `if`:
    ///     if isinstance(value, int):  # Always true according to the annotation; exempt.
    ///         return value
    ///     raise TypeError("expected an integer")
    /// ```
    ///
    /// [`suite_ends_with_exit`] describes the forms of rejection we recognize
    /// with [`SuiteExitKind::Defensive`].
    ///
    /// Boolean operands inherit these exemptions even when the complete condition has unknown
    /// truthiness. Negation reverses which branch their truthiness selects. Independent tests in
    /// call arguments do not inherit the exemptions, and mistakes such as testing an uncalled
    /// function can still be reported. Each field records whether that branch ends in a defensive exit.
    DefensiveExit {
        truthy_branch: bool,
        falsy_branch: bool,
    },
}

impl RedundantConditionContext {
    /// Identify the defensive branches of an `if` or `elif` once for the complete condition.
    ///
    /// This depends on the surrounding statements, not on whether the condition itself has
    /// fixed truthiness. A redundant operand can be part of an otherwise ambiguous condition.
    pub(super) fn for_if_statement(
        builder: &TypeInferenceBuilder<'_, '_>,
        body: &[ast::Stmt],
        following_clauses: &[ast::ElifElseClause],
        following_statements: &[ast::Stmt],
    ) -> Self {
        if !builder.context.is_lint_enabled(&REDUNDANT_CONDITION_STRICT) {
            return Self::Standalone;
        }

        let falsy_suite = match following_clauses {
            [else_clause] if else_clause.test.is_none() => Some(else_clause.body.as_slice()),
            [] if suite_ends_with_exit(builder, body, SuiteExitKind::Any) => {
                Some(following_statements)
            }
            _ => None,
        };

        Self::DefensiveExit {
            truthy_branch: suite_ends_with_exit(builder, body, SuiteExitKind::Defensive),
            falsy_branch: falsy_suite.is_some_and(|suite| {
                suite_ends_with_exit(builder, suite, SuiteExitKind::Defensive)
            }),
        }
    }

    /// Return `true` if a given diagnostic candidate should be exempted.
    ///
    /// Reasons for exemption could be that the condition serves a defensive-programming purpose,
    /// or that the condition depends on an environment/compatibility check such as `sys.version_info`
    /// or `sys.platform`.
    pub(super) fn exempts(
        self,
        builder: &TypeInferenceBuilder<'_, '_>,
        condition: &RedundantCondition<'_, '_>,
    ) -> bool {
        match condition.kind {
            // These checks should always be considered suspicious.
            ConditionKind::NoneUnion(_) | ConditionKind::Iterable | ConditionKind::Callable(_) => {
                return false;
            }

            // These checks are exempted if they are clearly part of a "defensive exit"
            // that asserts that a branch is unreachable
            ConditionKind::Boolean | ConditionKind::ShortCircuit => {
                let defensive = match self {
                    Self::Assertion => true,
                    Self::DefensiveExit {
                        truthy_branch,
                        falsy_branch,
                    } => {
                        if condition.truthiness.is_always_true() {
                            falsy_branch
                        } else {
                            truthy_branch
                        }
                    }
                    Self::Standalone => false,
                };
                if defensive {
                    return true;
                }
            }

            // For these checks, fall through to the exemptions below
            ConditionKind::ContainsWalrus | ConditionKind::Value => {}
        }

        match condition.expression {
            // The inferred types for these will always be the same,
            // even if a subexpression is defined in terms of `sys.version_info`, `sys.platform`, `os.name`, or
            // `typing.TYPE_CHECKING`. We don't need to recurse into them *at the top level*, and it's more
            // accurate not to do so.
            //
            // Note that this is only true at the *top level* of the condition!
            //
            // We *do* need to recurse into subexpressions of a generator expression, for example, if that
            // generator is a subexpression of a call expression, e.g.
            // `any(x for x in range(10) if sys.version_info >= (3, 14))`. Similar concerns apply to lambdas,
            // which can be eagerly called, etc. etc.
            ast::Expr::StringLiteral(_)
            | ast::Expr::BytesLiteral(_)
            | ast::Expr::NumberLiteral(_)
            | ast::Expr::BooleanLiteral(_)
            | ast::Expr::EllipsisLiteral(_)
            | ast::Expr::Dict(_)
            | ast::Expr::DictComp(_)
            | ast::Expr::Generator(_)
            | ast::Expr::Lambda(_)
            | ast::Expr::Set(_)
            | ast::Expr::SetComp(_)
            | ast::Expr::List(_)
            | ast::Expr::ListComp(_)
            | ast::Expr::TString(_)
            | ast::Expr::NoneLiteral(_) => false,

            // These expressions can contain subexpressions that are defined in terms of `sys.version_info`,
            // `sys.platform`, `os.name`, or `typing.TYPE_CHECKING`. We need to recurse into them to check for
            // those subexpressions, since the type of the overall expression can depend on the types of those
            // subexpressions.
            ast::Expr::Name(_)
            | ast::Expr::UnaryOp(_)
            | ast::Expr::If(_)
            | ast::Expr::FString(_)
            | ast::Expr::Yield(_)
            | ast::Expr::YieldFrom(_)
            | ast::Expr::Attribute(_)
            | ast::Expr::Named(_)
            | ast::Expr::Call(_)
            | ast::Expr::Subscript(_)
            | ast::Expr::BinOp(_)
            | ast::Expr::Await(_)
            | ast::Expr::BoolOp(_)
            | ast::Expr::Tuple(_)
            | ast::Expr::Slice(_)
            | ast::Expr::Starred(_)
            | ast::Expr::IpyEscapeCommand(_)
            | ast::Expr::Compare(_) => expression_contains_environment_guard(
                builder.db(),
                builder.program_file(),
                condition.expression,
                |expr| builder.expression_type(expr),
                |definition| {
                    definition_contains_special_cased_condition(builder.db(), definition, None)
                },
            ),
        }
    }

    /// Reverse the defensive branches for the operand of `not`: a truthy operand makes the
    /// containing condition false, and a falsy operand makes it true.
    ///
    /// For example, the body of this `if` is a defensive exit:
    ///
    /// ```python
    /// def check(value: int):
    ///     if not isinstance(value, int):
    ///         raise TypeError("expected an integer")
    /// ```
    ///
    /// The `raise` is reached when `not isinstance(value, int)` is true, which means that
    /// `isinstance(value, int)` is false. When checking that operand, we therefore move the
    /// defensive-exit flag from `truthy_branch` to `falsy_branch`. This preserves the exemption:
    /// although the annotation tells us that `isinstance(value, int)` is always true, the check
    /// still protects against unexpected input at runtime.
    pub(super) const fn negated(self) -> Self {
        match self {
            Self::DefensiveExit {
                truthy_branch,
                falsy_branch,
            } => Self::DefensiveExit {
                truthy_branch: falsy_branch,
                falsy_branch: truthy_branch,
            },
            context => context,
        }
    }

    /// Return the context for a boolean test inside another expression, such as a `not`
    /// expression passed as a call argument.
    ///
    /// An [`Self::Assertion`] context also exempts boolean and integer tests within call arguments.
    /// For example, the assertion in `assert consume(not flag)` exempts the test of `flag` if it has
    /// a boolean or integer type.
    ///
    /// Tests within call arguments do not select the containing condition's branches, so they
    /// do not inherit its [defensive-exit exemptions](Self::DefensiveExit).
    pub(super) const fn nested_test(self) -> Self {
        match self {
            // Assertions also exempt boolean tests embedded in calls or other value expressions.
            Self::Assertion => self,
            Self::Standalone | Self::DefensiveExit { .. } => Self::Standalone,
        }
    }
}

/// Check whether a value depends on a Python version, platform, or type-checking guard.
///
/// Check direct guards here and let the caller decide how to follow references.
/// When inspecting a definition, we collect its dependencies for an iterative walk.
fn expression_contains_environment_guard<'db>(
    db: &'db dyn Db,
    file: ProgramFile<'db>,
    expression: &ast::Expr,
    mut expression_type: impl FnMut(&ast::Expr) -> Type<'db>,
    mut visit: impl FnMut(Definition<'db>) -> bool,
) -> bool {
    any_over_expr(expression, |expr| {
        // As elsewhere in ty, recognize TYPE_CHECKING even without resolving its origin.
        match expr {
            ast::Expr::Name(name) if name.id == "TYPE_CHECKING" => return true,
            ast::Expr::Attribute(attribute) => {
                let module = match &*attribute.attr.id {
                    "TYPE_CHECKING" => return true,
                    "name" => Some(KnownModule::Os),
                    "version_info" | "platform" => Some(KnownModule::Sys),
                    _ => None,
                };
                if let Some(known) = module {
                    let receiver = expression_type(&attribute.value);
                    if receiver.is_never()
                        || matches!(receiver, Type::ModuleLiteral(module) if module.module(db).is_known(db, known))
                    {
                        return true;
                    }
                }
            }
            ast::Expr::Name(_) => {}
            _ => return false,
        }

        condition_definition_info(db, file, expr, &mut expression_type, &mut visit)
            .is_guarded_by(&mut visit)
    })
}

/// Annotation hints only need the identity of a unique definition.
pub(super) fn single_condition_definition<'db>(
    db: &'db dyn Db,
    file: ProgramFile<'db>,
    expression: &ast::Expr,
    expression_type: impl FnMut(&ast::Expr) -> Type<'db>,
) -> Option<Definition<'db>> {
    match condition_definition_info(db, file, expression, expression_type, &mut |_| false) {
        ConditionDefinitionInfo::Single(definition) => Some(definition),
        ConditionDefinitionInfo::Unknown | ConditionDefinitionInfo::Multiple { .. } => None,
    }
}

/// Resolves definitions that reach this read, falling back to member lookup for attributes without
/// a definite assignment. The receiver type comes from the caller to avoid re-entering inference
/// of the enclosing scope.
fn condition_definition_info<'db>(
    db: &'db dyn Db,
    file: ProgramFile<'db>,
    expression: &ast::Expr,
    expression_type: impl FnMut(&ast::Expr) -> Type<'db>,
    visit: &mut impl FnMut(Definition<'db>) -> bool,
) -> ConditionDefinitionInfo<'db> {
    // Walking assignment expressions also visits their targets, which have no use-site bindings.
    match expression {
        ast::Expr::Name(name) if name.ctx.is_load() => {}
        ast::Expr::Attribute(attribute) if attribute.ctx.is_load() => {}
        _ => return ConditionDefinitionInfo::default(),
    }
    place_condition_definition_info(db, file, expression, expression_type, visit)
}

/// Also accepts augmented-assignment targets, which have a recorded load despite their store context.
fn place_condition_definition_info<'db>(
    db: &'db dyn Db,
    file: ProgramFile<'db>,
    expression: &ast::Expr,
    mut expression_type: impl FnMut(&ast::Expr) -> Type<'db>,
    visit: &mut impl FnMut(Definition<'db>) -> bool,
) -> ConditionDefinitionInfo<'db> {
    let mut info = ConditionDefinitionInfo::default();
    let index = semantic_index(db, file);
    if let Some(scope) = index.try_expression_scope_id(expression)
        && let Some(place_expr) = PlaceExpr::try_from_expr(expression)
    {
        let scope = scope.to_scope_id(db, file);
        let env = ProgramEnvironment::from_scope(scope);
        let procedure = PlaceLoadResolutionProcedure::new(
            db,
            index,
            scope,
            &place_expr,
            PlaceLoadMode::AtExpression(expression.into()),
        );
        for step in procedure {
            let source = match step {
                PlaceLoadResolutionStep::Source(source) => source,
                PlaceLoadResolutionStep::MemberResolutionCondition(prefixes) => {
                    if prefixes.has_bound_prefix(db, &env, None) {
                        break;
                    }
                    continue;
                }
                PlaceLoadResolutionStep::Exhausted(_) => break,
            };
            let (source_info, definitely_bound) = match source.kind {
                PlaceLoadSourceKind::Bindings(bindings) => {
                    let definitely_bound = place_from_bindings(db, &env, bindings.clone())
                        .place
                        .is_definitely_bound();
                    (
                        ConditionDefinitionInfo::from_bindings(db, bindings, visit),
                        definitely_bound,
                    )
                }
                PlaceLoadSourceKind::DefinitionsFromOwningScope { scope, id } => {
                    owning_scope_condition_definition_info(db, scope, id)
                }
                PlaceLoadSourceKind::Implicit(ImplicitPlaceLoad::ExplicitGlobalSymbol {
                    file,
                    name,
                }) => {
                    info.merge(
                        visit,
                        name_condition_definition_info(db, global_scope(db, file), name),
                    );
                    break;
                }
                PlaceLoadSourceKind::Implicit(_) => continue,
            };
            info.merge(visit, source_info);
            if definitely_bound {
                return info;
            }
        }
    }

    if let ast::Expr::Attribute(attribute) = expression {
        info.merge(
            visit,
            attribute_condition_definition_info(
                db,
                file.program(db),
                expression_type(&attribute.value),
                attribute.attr.id.clone(),
            ),
        );
    }
    info
}

/// Keep a single definition for annotation hints. Deferring its guard lookup lets us
/// follow assignments such as `b = a` without nesting a query for each name. When
/// several definitions contribute, visit them as we merge. This lets us collect the
/// assignments to `x` in both arms of an `if` without recursing through either one.
/// Cached lookups can instead summarize many bindings with a single boolean.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, get_size2::GetSize, salsa::SalsaValue)]
enum ConditionDefinitionInfo<'db> {
    #[default]
    Unknown,
    Single(Definition<'db>),
    Multiple {
        guarded: bool,
    },
}

impl<'db> ConditionDefinitionInfo<'db> {
    fn is_guarded_by(self, visit: &mut impl FnMut(Definition<'db>) -> bool) -> bool {
        match self {
            Self::Unknown => false,
            Self::Single(definition) => visit(definition),
            Self::Multiple { guarded } => guarded,
        }
    }

    fn contains_special_cased_condition(self, db: &'db dyn Db) -> bool {
        self.is_guarded_by(&mut |definition| {
            definition_contains_special_cased_condition(db, definition, None)
        })
    }

    fn merge(&mut self, visit: &mut impl FnMut(Definition<'db>) -> bool, other: Self) {
        if *self == Self::Unknown {
            *self = other;
        } else if other != Self::Unknown && *self != other {
            *self = Self::Multiple {
                guarded: self.is_guarded_by(visit) || other.is_guarded_by(visit),
            };
        }
    }

    fn from_binding(db: &'db dyn Db, definition: Definition<'db>) -> Self {
        if definition.kind(db).is_import() {
            return imported_condition_definition_info(db, definition);
        }
        Self::Single(definition)
    }

    /// Follow only bindings retained at the read. Keep environment-dependent alternatives even
    /// when their predicates are false for the configured platform or Python version.
    fn from_bindings(
        db: &'db dyn Db,
        bindings: BindingWithConstraintsIterator<'_, 'db>,
        visit: &mut impl FnMut(Definition<'db>) -> bool,
    ) -> Self {
        let mut info = Self::default();
        for binding in bindings {
            if binding.reachability_constraint == ScopedReachabilityConstraintId::ALWAYS_FALSE {
                continue;
            }
            let Some(definition) = binding.binding.definition() else {
                continue;
            };
            info.merge(visit, Self::from_binding(db, definition));
        }
        info
    }

    fn from_definitions(db: &'db dyn Db, definitions: &[ResolvedDefinition<'db>]) -> Self {
        match definitions {
            [] => Self::Unknown,
            [ResolvedDefinition::Definition(definition)] => Self::Single(*definition),
            _ => Self::Multiple {
                guarded: definitions
                    .iter()
                    .filter_map(ResolvedDefinition::definition)
                    .any(|definition| {
                        definition_contains_special_cased_condition(db, definition, None)
                    }),
            },
        }
    }
}

/// Cache the original guards separately from the bindings selected at each read. A read inside
/// an environment guard does not make an earlier, unconditional assignment environment-dependent.
/// Index once per place to avoid scanning all its assignments for each condition.
#[salsa::tracked(returns(ref), heap_size = ruff_memory_usage::heap_size)]
fn definition_reachability<'db>(
    db: &'db dyn Db,
    scope: ScopeId<'db>,
    place: ScopedPlaceId,
) -> FxHashMap<Definition<'db>, ScopedReachabilityConstraintId> {
    // A place is a variable or attribute, and several definitions can bind the same place.
    // Each map entry records the paths from the start of the scope to that binding. For example:
    //
    // ```python
    // if sys.platform == "win32":
    //     prefix = "\n"
    // else:
    //     prefix = ""
    // ```
    //
    // The map for `prefix` has two entries: the `"\n"` binding is guarded by the platform
    // comparison, and the `""` binding by its negation. The constraint IDs refer to those
    // formulas in the scope's use-def map, not the conditions' evaluated truthiness.
    let mut reachability: FxHashMap<_, _> = use_def_map(db, scope)
        .reachable_bindings(place)
        .filter_map(|binding| {
            Some((
                binding.binding.definition()?,
                binding.reachability_constraint,
            ))
        })
        .collect();
    reachability.shrink_to_fit();
    reachability
}

/// Resolve an import behind a query boundary so callers do not depend directly on the
/// definitions in the imported file.
#[salsa::tracked(
    returns(copy),
    cycle_initial = |_, _, _, _| ConditionDefinitionInfo::default(),
    heap_size = ruff_memory_usage::heap_size
)]
fn imported_condition_definition_info<'db>(
    db: &'db dyn Db,
    definition: Definition<'db>,
) -> ConditionDefinitionInfo<'db> {
    let scope = definition.scope(db);
    let places = place_table(db, scope);
    let symbol_name = places
        .place(definition.place(db))
        .as_symbol()
        .map(|symbol| symbol.name().as_str());
    ConditionDefinitionInfo::from_definitions(
        db,
        &resolve_definition(
            db,
            &ProgramEnvironment::from_scope(scope),
            definition,
            symbol_name,
            ImportAliasResolution::ResolveAliases,
        ),
    )
}

/// Lazy closure reads share all reachable definitions in the owning scope. Cache both the provenance
/// traversal and boundness analysis so repeated conditions do not rescan all those bindings.
#[salsa::tracked(
    returns(copy),
    cycle_initial = |_, _, _, _, _| (ConditionDefinitionInfo::default(), false),
    heap_size = ruff_memory_usage::heap_size
)]
fn owning_scope_condition_definition_info<'db>(
    db: &'db dyn Db,
    scope: ScopeId<'db>,
    place: ScopedPlaceId,
) -> (ConditionDefinitionInfo<'db>, bool) {
    let use_def = use_def_map(db, scope);
    let mut visit = |definition| definition_contains_special_cased_condition(db, definition, None);
    let mut info =
        ConditionDefinitionInfo::from_bindings(db, use_def.reachable_bindings(place), &mut visit);
    for declaration in use_def.reachable_declarations(place) {
        if let Some(definition) = declaration.declaration.definition() {
            info.merge(
                &mut visit,
                ConditionDefinitionInfo::from_binding(db, definition),
            );
        }
    }
    let definitely_bound = place_by_id(
        db,
        scope,
        place,
        RequiresExplicitReExport::No,
        ConsideredDefinitions::AllReachable,
    )
    .place
    .is_definitely_bound();
    (info, definitely_bound)
}

/// Caches definition information for global reads in lazy scopes.
///
/// Any reachable module binding can supply such a read. Repeating this lookup for every condition
/// can be quadratic in the number of assignments, even when the per-definition traversal is cached.
#[salsa::tracked(
    returns(copy),
    cycle_initial = |_, _, _, _, _| ConditionDefinitionInfo::default(),
    heap_size = ruff_memory_usage::heap_size
)]
// Salsa copies this attribute to both the query wrapper and its inner function. The wrapper
// consumes `name`, so `#[expect]` would produce an unfulfilled lint expectation there.
#[allow(clippy::needless_pass_by_value, reason = "Salsa owns the query key")]
fn name_condition_definition_info<'db>(
    db: &'db dyn Db,
    scope: ScopeId<'db>,
    name: Name,
) -> ConditionDefinitionInfo<'db> {
    ConditionDefinitionInfo::from_definitions(
        db,
        &definitions_for_name(db, scope, &name, ImportAliasResolution::ResolveAliases),
    )
}

/// Caches definition information for a member of an already-inferred receiver type.
///
/// Attribute lookup can also repeatedly collect many bindings. Include the receiver type in the
/// key because narrowing or rebinding a receiver can change which definitions its members resolve
/// to. Taking that type from the caller avoids re-entering inference of the use-site scope.
#[salsa::tracked(
    returns(copy),
    cycle_initial = |_, _, _, _, _, _| ConditionDefinitionInfo::default(),
    heap_size = ruff_memory_usage::heap_size
)]
// Salsa copies this attribute to both the query wrapper and its inner function. The wrapper
// consumes `name`, so `#[expect]` would produce an unfulfilled lint expectation there.
#[allow(clippy::needless_pass_by_value, reason = "Salsa owns the query key")]
fn attribute_condition_definition_info<'db>(
    db: &'db dyn Db,
    program: Program<'db>,
    receiver: Type<'db>,
    name: Name,
) -> ConditionDefinitionInfo<'db> {
    ConditionDefinitionInfo::from_definitions(
        db,
        &definitions_for_attribute(
            db,
            &ProgramEnvironment::from_program(program),
            receiver,
            &name,
        ),
    )
}

/// A definition can be guarded directly, or inherit a guard from any name in
/// its value. Most assignments refer to at most one other definition.
#[derive(Debug, Eq, PartialEq, get_size2::GetSize, salsa::SalsaValue)]
enum EnvironmentGuard<'db> {
    Known(bool),
    Sources {
        offset: u32,
        definitions: SmallVec<[Definition<'db>; 1]>,
    },
}

/// Follow assignments without nesting a Salsa query for every name. Cache the
/// answer at increasingly distant source offsets so nearby reads can share the
/// rest of the walk. Within a segment, visit each definition once, even if two
/// names refer to the same value or imports form a cycle.
#[salsa::tracked(
    returns(copy),
    cycle_initial = |_, _, _, _, _| false,
    heap_size = ruff_memory_usage::heap_size
)]
fn definition_contains_special_cased_condition<'db>(
    db: &'db dyn Db,
    definition: Definition<'db>,
    checkpoint_mask: Option<u32>,
) -> bool {
    let mask = checkpoint_mask.unwrap_or(INITIAL_CHECKPOINT_MASK);
    let mut pending = SmallVec::<[(_, _); 2]>::new();
    pending.push((definition, CheckpointBoundary::default()));
    let mut seen = FxHashSet::default();
    while let Some((current, mut boundary)) = pending.pop() {
        match definition_guard(db, current) {
            EnvironmentGuard::Known(true) => return true,
            EnvironmentGuard::Known(false) => continue,
            EnvironmentGuard::Sources {
                offset,
                definitions,
            } => {
                if !seen.insert(current) {
                    continue;
                }
                // Many aliases can share one large expression. Cache its answer at
                // the first fork, even on a short path. After that, only checkpoint
                // at widening boundaries so a chain of forks also stays shallow.
                let next_mask = if checkpoint_mask.is_none() && definitions.len() > 1 {
                    Some(mask)
                } else {
                    boundary.crossed_index(*offset, mask)
                };
                if let Some(next_mask) = next_mask {
                    if definition_contains_special_cased_condition(db, current, Some(next_mask)) {
                        return true;
                    }
                    continue;
                }
                pending.extend(definitions.iter().rev().map(|&source| (source, boundary)));
            }
        }
    }
    false
}

/// Check the assigned value and the predicates controlling whether the binding is reached.
/// For example, `if sys.platform == "win32": prefix = "\n"` makes `prefix` environment-dependent
/// even though the assigned string does not mention `sys.platform`.
///
/// Cache each step so aliases of the same expression share its analysis and reads
/// in other files do not depend directly on the defining AST.
#[salsa::tracked(
    returns(ref),
    cycle_initial = |_, _, _, _| EnvironmentGuard::Known(false),
    heap_size = ruff_memory_usage::heap_size
)]
fn definition_guard<'db>(db: &'db dyn Db, definition: Definition<'db>) -> EnvironmentGuard<'db> {
    let module = parsed_module(db, definition.python_file(db)).load(db);
    let definition_kind = definition.kind(db);
    let file = definition.file(db);
    let program_file = definition.program_file(db);

    let in_known_module = |known| {
        file_to_module(db, program_file.resolver_file(db))
            .is_some_and(|module| module.is_known(db, known))
    };

    if let DefinitionKind::AnnotatedAssignment(annotated_assignment) = definition_kind
        && file.is_stub(db)
        && let ast::Expr::Name(ast::ExprName { id, .. }) = annotated_assignment.target(&module)
    {
        match &**id {
            "version_info" | "platform" if in_known_module(KnownModule::Sys) => {
                return EnvironmentGuard::Known(true);
            }
            "name" if in_known_module(KnownModule::Os) => {
                return EnvironmentGuard::Known(true);
            }
            "TYPE_CHECKING" if in_known_module(KnownModule::Typing) => {
                return EnvironmentGuard::Known(true);
            }
            _ => {}
        }
    }

    let mut definitions = SmallVec::new();
    let mut collect = |source| {
        definitions.push(source);
        false
    };
    let source_expression = match definition_kind {
        DefinitionKind::Assignment(assignment) => Some(assignment.value(&module)),
        DefinitionKind::AnnotatedAssignment(assignment) => assignment.value(&module),
        DefinitionKind::NamedExpression(named) => Some(&*named.node(&module).value),
        DefinitionKind::For(for_statement) => Some(for_statement.iterable(&module)),
        DefinitionKind::Comprehension(comprehension) => Some(comprehension.iterable(&module)),
        DefinitionKind::WithItem(with_item) => Some(with_item.context_expr(&module)),
        DefinitionKind::MatchPattern(pattern) => {
            Some(pattern.predicate().subject(db).node_ref(db).node(&module))
        }
        DefinitionKind::LoopHeader(header) => {
            let use_def = use_def_map(db, definition.scope(db));
            return EnvironmentGuard::Known(
                use_def
                    .loop_header(header.loop_header_id())
                    .bindings_for_place(header.place())
                    .filter(|binding| {
                        binding.reachability_constraint()
                            != ScopedReachabilityConstraintId::ALWAYS_FALSE
                    })
                    .filter_map(|binding| use_def.definition(binding.binding()).definition())
                    .any(|source| {
                        ConditionDefinitionInfo::from_binding(db, source)
                            .contains_special_cased_condition(db)
                    }),
            );
        }
        DefinitionKind::NestedBindings(nested) => {
            let mut visit =
                |definition| definition_contains_special_cased_condition(db, definition, None);
            return EnvironmentGuard::Known(
                nested
                    .visible_binding_sources(
                        db,
                        semantic_index(db, program_file),
                        definition.file_scope(db),
                    )
                    .any(|bindings| {
                        ConditionDefinitionInfo::from_bindings(db, bindings, &mut visit)
                            .is_guarded_by(&mut visit)
                    }),
            );
        }
        DefinitionKind::AugmentedAssignment(assignment) => {
            let assignment = assignment.node(&module);
            if place_condition_definition_info(
                db,
                program_file,
                &assignment.target,
                |expr| infer_definition_types(db, definition).expression_type(expr),
                &mut collect,
            )
            .is_guarded_by(&mut collect)
            {
                return EnvironmentGuard::Known(true);
            }
            Some(&*assignment.value)
        }
        DefinitionKind::Import(_)
        | DefinitionKind::ImportFrom(_)
        | DefinitionKind::ImportFromSubmodule(_)
        | DefinitionKind::StarImport(_)
        | DefinitionKind::Function(_)
        | DefinitionKind::Class(_)
        | DefinitionKind::TypeAlias(_)
        | DefinitionKind::DictKeyAssignment(_)
        | DefinitionKind::Parameter(_)
        | DefinitionKind::LambdaParameter(_)
        | DefinitionKind::ExceptHandler(_)
        | DefinitionKind::TypeVar(_)
        | DefinitionKind::ParamSpec(_)
        | DefinitionKind::TypeVarTuple(_) => None,
    };
    let Some(source_expression) = source_expression else {
        return EnvironmentGuard::Known(false);
    };

    // A version guard can select a different function signature without changing the fact that
    // the function object is always truthy. Only definitions with a source expression above
    // inherit the provenance of their guards.
    if definition.has_folded_environment_guard(db, &module) {
        return EnvironmentGuard::Known(true);
    }
    let reachability = definition_reachability(db, definition.scope(db), definition.place(db))
        .get(&definition)
        .copied()
        .unwrap_or(ScopedReachabilityConstraintId::ALWAYS_TRUE);
    if terminal_reachability(reachability).is_none()
        && reachability_contains_special_cased_condition(
            db,
            definition.scope(db),
            reachability,
            INITIAL_CHECKPOINT_MASK,
        )
    {
        return EnvironmentGuard::Known(true);
    }

    // Binding inference does not always retain the source expression's types: unpacked targets
    // share a source, and a comprehension's first iterable belongs to the enclosing scope.
    // Read those types from the standalone expression query, without re-entering scope inference.
    let standalone = semantic_index(db, program_file).try_expression(source_expression);
    let mut expression_inference = None;
    let mut definition_inference = None;

    let guarded = expression_contains_environment_guard(
        db,
        program_file,
        source_expression,
        |expr| {
            if let Some(standalone) = standalone {
                expression_inference
                    .get_or_insert_with(|| {
                        infer_expression_types(db, standalone, TypeContext::default())
                    })
                    .expression_type(expr)
            } else {
                definition_inference
                    .get_or_insert_with(|| infer_definition_types(db, definition))
                    .expression_type(expr)
            }
        },
        collect,
    );
    if guarded || definitions.is_empty() {
        EnvironmentGuard::Known(guarded)
    } else {
        EnvironmentGuard::Sources {
            offset: source_expression.start().into(),
            definitions,
        }
    }
}

/// Check a nonterminal reachability node and all its descendants for environment guards.
///
/// Successive statements often share a long path of earlier calls. Walk it iteratively
/// between increasingly spaced checkpoints so later lookups can reuse the result without
/// keeping a query on the stack for each call.
#[salsa::tracked(
    returns(copy),
    cycle_initial = |_, _, _, _, _, _| false,
    heap_size = ruff_memory_usage::heap_size
)]
fn reachability_contains_special_cased_condition<'db>(
    db: &'db dyn Db,
    scope: ScopeId<'db>,
    reachability: ScopedReachabilityConstraintId,
    mask: u32,
) -> bool {
    let use_def = use_def_map(db, scope);
    let constraints = use_def.reachability_constraints();
    let mut pending = SmallVec::<[(_, _); 3]>::new();
    pending.push((reachability, CheckpointBoundary::default()));
    let mut seen: Option<FxHashSet<ScopedReachabilityConstraintId>> = None;

    while let Some((id, mut boundary)) = pending.pop() {
        if seen.as_mut().is_some_and(|seen| !seen.insert(id)) {
            continue;
        }
        let node = constraints.get_interior_node(id);
        if let Some(next_mask) = boundary.crossed(node.atom(), mask) {
            if reachability_contains_special_cased_condition(db, scope, id, next_mask) {
                return true;
            }
            continue;
        }
        if predicate_contains_special_cased_condition(db, use_def.predicates()[node.atom()].node) {
            return true;
        }

        // All three branches contribute, regardless of the configured environment's truthiness.
        // Only a fork can lead us back to a shared descendant in this acyclic graph.
        let children = [node.if_true(), node.if_ambiguous(), node.if_false()];
        for (i, &child) in children.iter().enumerate().rev() {
            if terminal_reachability(child).is_none() && !children[..i].contains(&child) {
                pending.push((child, boundary));
            }
        }
        if pending.len() > 1 {
            seen.get_or_insert_default();
        }
    }
    false
}

/// Implicit control flow cannot contribute an environment guard. Only cache
/// predicates whose expressions need to be inspected.
fn predicate_contains_special_cased_condition<'db>(
    db: &'db dyn Db,
    predicate: PredicateNode<'db>,
) -> bool {
    let expression = match predicate {
        PredicateNode::Expression(expression) | PredicateNode::IsNonEmptyIterable(expression) => {
            expression
        }
        PredicateNode::Pattern(pattern) => pattern.subject(db),
        PredicateNode::SubjectElementPattern(element) => element.pattern.subject(db),
        // These predicates describe implicit control flow rather than a tested value. In
        // particular, a statement such as `print(sys.platform)` should not make every later
        // definition environment-dependent merely because it is reached after that call returns.
        PredicateNode::IsNonTerminalCall(_)
        | PredicateNode::ContextManagerSuppresses { .. }
        | PredicateNode::FinallyNormalPathImpossible { .. }
        | PredicateNode::OrPatternAlternative(_)
        | PredicateNode::StarImportPlaceholder(_) => return false,
    };
    predicate_expression_guard(db, expression)
}

#[salsa::tracked(
    returns(copy),
    cycle_initial = |_, _, _, _| false,
    heap_size = ruff_memory_usage::heap_size
)]
fn predicate_expression_guard<'db>(db: &'db dyn Db, expression: Expression<'db>) -> bool {
    let file = expression.program_file(db);
    let module = parsed_module(db, expression.python_file(db)).load(db);
    let mut inference = None;

    expression_contains_environment_guard(
        db,
        file,
        expression.node_ref(db).node(&module),
        |expr| {
            inference
                .get_or_insert_with(|| {
                    infer_expression_types(db, expression, TypeContext::default())
                })
                .expression_type(expr)
        },
        |definition| definition_contains_special_cased_condition(db, definition, None),
    )
}
