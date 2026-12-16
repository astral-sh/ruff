//! _Predicates_ are Python expressions whose runtime values can affect type inference.
//!
//! We currently use predicates in two places:
//!
//! - [_Narrowing constraints_][crate::narrowing_constraints] constrain the type of
//!   a binding that is visible at a particular use.
//! - [_Reachability constraints_][crate::reachability_constraints] determine the
//!   static reachability of a binding, and the reachability of a statement or expression.

use crate::Program;
use ruff_db::PythonFile;
use ruff_db::files::File;
use ruff_index::{FrozenIndexVec, Idx, IndexVec};
use ruff_python_ast::{self as ast, Singleton, name::Name};

use crate::ProgramFile;
use crate::ast_ids::ExpressionNodeKey;
use crate::db::Db;
use crate::expression::Expression;
use crate::reachability_constraints::ScopedReachabilityConstraintId;
use crate::scope::{FileScopeId, ScopeId};
use crate::symbol::ScopedSymbolId;

// A scoped identifier for each `Predicate` in a scope.
#[derive(Clone, Debug, Copy, PartialOrd, Ord, PartialEq, Eq, Hash, get_size2::GetSize)]
pub struct ScopedPredicateId(u32);

impl ScopedPredicateId {
    /// A special ID that is used for an "always true" predicate.
    pub(crate) const ALWAYS_TRUE: ScopedPredicateId = ScopedPredicateId(0xffff_ffff);

    /// A special ID that is used for an "always false" predicate.
    pub(crate) const ALWAYS_FALSE: ScopedPredicateId = ScopedPredicateId(0xffff_fffe);

    const SMALLEST_TERMINAL: ScopedPredicateId = Self::ALWAYS_FALSE;

    fn is_terminal(self) -> bool {
        self >= Self::SMALLEST_TERMINAL
    }
}

impl Idx for ScopedPredicateId {
    #[inline]
    fn new(value: usize) -> Self {
        assert!(value <= (Self::SMALLEST_TERMINAL.0 as usize));
        #[expect(clippy::cast_possible_truncation)]
        Self(value as u32)
    }

    #[inline]
    fn index(self) -> usize {
        debug_assert!(!self.is_terminal());
        self.0 as usize
    }
}

// A collection of predicates for a given scope.
pub type Predicates<'db> = FrozenIndexVec<ScopedPredicateId, Predicate<'db>>;

#[derive(Debug, Default)]
pub(crate) struct PredicatesBuilder<'db> {
    predicates: IndexVec<ScopedPredicateId, Predicate<'db>>,
}

impl<'db> PredicatesBuilder<'db> {
    /// Adds a predicate. Note that we do not deduplicate predicates. If you add a `Predicate`
    /// more than once, you will get distinct `ScopedPredicateId`s for each one. (This lets you
    /// model predicates that might evaluate to different values at different points of execution.)
    pub(crate) fn add_predicate(&mut self, predicate: Predicate<'db>) -> ScopedPredicateId {
        self.predicates.push(predicate)
    }

    pub(crate) fn build(self) -> Predicates<'db> {
        self.predicates.into()
    }
}

#[derive(Clone, Copy, Debug, Hash, PartialEq, Eq, get_size2::GetSize, salsa::SalsaValue)]
pub struct Predicate<'db> {
    pub node: PredicateNode<'db>,
    pub is_positive: bool,
}

#[derive(Clone, Copy, Debug, Hash, PartialEq, Eq, get_size2::GetSize)]
pub(crate) enum PredicateOrLiteral<'db> {
    Literal(bool),
    Predicate(Predicate<'db>),
}

impl PredicateOrLiteral<'_> {
    pub(crate) fn negated(self) -> Self {
        match self {
            PredicateOrLiteral::Literal(value) => PredicateOrLiteral::Literal(!value),
            PredicateOrLiteral::Predicate(Predicate { node, is_positive }) => {
                PredicateOrLiteral::Predicate(Predicate {
                    node,
                    is_positive: !is_positive,
                })
            }
        }
    }
}

/// A call-completion query key owned by the semantic index that creates its expressions.
///
/// Creating it while building predicates lets cached queries use its ID directly, without looking
/// up its components in Salsa's intern table again.
///
/// Tracking the key keeps unrelated revisions from collecting it and invalidating that index.
#[salsa::tracked(debug, heap_size=ruff_memory_usage::heap_size)]
pub struct CallableAndCallExpr<'db> {
    #[returns(copy)]
    pub callable: Expression<'db>,
    #[returns(copy)]
    pub call_expr: Expression<'db>,
    /// Whether the call is wrapped in an `await` expression. If `true`, `call_expr` refers to the
    /// `await` expression rather than the call itself. This is used to detect terminal `await`s of
    /// async functions that return `Never`.
    #[returns(copy)]
    pub is_await: bool,
}

// The Salsa heap is tracked separately.
impl get_size2::GetSize for CallableAndCallExpr<'_> {}

/// A call whose completion determines whether an expression statement can continue.
#[derive(Debug)]
pub struct StatementCall<'ast> {
    pub call: &'ast ast::ExprCall,
    pub is_await: bool,
}

impl<'ast> StatementCall<'ast> {
    /// Extracts a direct or awaited call for checking whether an expression statement can return.
    ///
    /// Callers pass the value of an expression statement, such as `sys.exit()` or `await stop()`.
    /// The semantic-index builder uses the returned call to record a reachability constraint:
    /// if the call returns `Never`, subsequent statements are unreachable. The
    /// `redundant-condition-strict` rule uses the same extraction when recognizing defensive exits.
    ///
    /// The `is_await` flag matters for async functions returning `Never`: calling one creates a
    /// coroutine, while awaiting it prevents execution from continuing.
    ///
    /// Calls inside larger expressions, such as `1 + sys.exit()`, are deliberately excluded.
    /// Tracking their termination would require many more reachability constraints and degrade
    /// analysis performance.
    pub fn from_expression(expression: &'ast ast::Expr) -> Option<Self> {
        match expression {
            ast::Expr::Call(call) => Some(Self {
                call,
                is_await: false,
            }),
            ast::Expr::Await(ast::ExprAwait { value, .. }) => {
                value.as_call_expr().map(|call| Self {
                    call,
                    is_await: true,
                })
            }
            _ => None,
        }
    }
}

#[derive(Clone, Copy, Debug, Hash, PartialEq, Eq, get_size2::GetSize, salsa::SalsaValue)]
pub enum PredicateNode<'db> {
    /// The truthiness of an expression in its evaluation context.
    Expression(Expression<'db>),
    /// Whether a context manager's exit return type allows an exception to be suppressed.
    ///
    /// Resolved during type inference because the context manager's type is unavailable during
    /// semantic indexing.
    ContextManagerSuppresses {
        expression: Expression<'db>,
        is_async: bool,
    },
    /// Whether semantic evaluation rules out every normal entry into a `finally` suite.
    ///
    /// The continuation is captured before constructing this predicate, so its constraint cannot
    /// depend on the predicate itself. Deferring evaluation preserves terminal cleanup paths when
    /// a context manager's suppression behavior is unavailable during semantic indexing.
    FinallyNormalPathImpossible {
        scope: ScopeId<'db>,
        continuation: ScopedReachabilityConstraintId,
    },
    /// These predicates are recorded for statements with call expressions. As part of
    /// reachability constraints, they are used to determine whether control flow can
    /// continue past this statement or not.
    ///
    /// The predicate evaluates to
    /// [`crate::Truthiness::AlwaysTrue`] in the common case where a call
    /// is inferred as returning an inhabited type: in these situations, we will
    /// infer control flow as flowing through the call expression without
    /// terminating. If it can be statically guaranteed that a call always
    /// returns `Never`/`NoReturn`, however, the predicate evaluates to
    /// [`crate::Truthiness::AlwaysFalse`], signaling that control flow
    /// ends as a result of the call: these call expressions are terminal.
    ///
    /// These predicates never evaluate to
    /// [`crate::Truthiness::Ambiguous`], even if the return type of the
    /// call is `Unknown`/`Any`, because that would result in too many false
    /// positives.
    IsNonTerminalCall(CallableAndCallExpr<'db>),
    /// Whether an iterable is statically known to yield at least one item.
    ///
    /// Currently, this predicate is only emitted for direct `range(...)` calls. It is resolved
    /// semantically during type checking, so calls to a shadowed `range` remain ambiguous.
    IsNonEmptyIterable(Expression<'db>),
    Pattern(PatternPredicate<'db>),
    /// Whether control flow takes one branch of an OR pattern instead of its remaining
    /// alternatives. The selected branch is unknown, but recording a predicate and its negation
    /// preserves the fact that exactly one branch is taken.
    OrPatternAlternative(ScopeId<'db>),
    SubjectElementPattern(SubjectElementPatternPredicate<'db>),
    StarImportPlaceholder(StarImportPlaceholderPredicate<'db>),
}

/// A pattern predicate applied to one expression in a sequence-display subject.
///
/// The full pattern determines the predicate's truth value, while `target` selects the subject
/// occurrence whose aligned pattern constraint should be applied to a binding.
#[derive(Clone, Copy, Debug, Hash, PartialEq, Eq, get_size2::GetSize, salsa::SalsaValue)]
pub struct SubjectElementPatternPredicate<'db> {
    pub pattern: PatternPredicate<'db>,
    pub target: ExpressionNodeKey,
}

/// Structural details for sequence patterns that affect narrowing and reachability.
#[derive(Debug, Clone, Hash, PartialEq, get_size2::GetSize, salsa::SalsaValue)]
pub struct SequencePatternPredicateKind<'db> {
    pub patterns: Box<[PatternPredicateKind<'db>]>,
}

impl<'db> SequencePatternPredicateKind<'db> {
    /// Return `true` for `case [*rest]`, the only sequence pattern with no
    /// length or element constraints.
    pub fn is_irrefutable(&self) -> bool {
        matches!(self.patterns.as_ref(), [PatternPredicateKind::Star(_)])
    }

    /// Return the patterns before and after the starred element.
    pub fn split_around_star(
        &self,
    ) -> Option<(&[PatternPredicateKind<'db>], &[PatternPredicateKind<'db>])> {
        let star_index = self
            .patterns
            .iter()
            .position(|pattern| matches!(pattern, PatternPredicateKind::Star(_)))?;
        let (prefix, star_and_suffix) = self.patterns.split_at(star_index);
        Some((prefix, &star_and_suffix[1..]))
    }
}

/// Structural details for a class pattern.
#[derive(Debug, Clone, Hash, PartialEq, get_size2::GetSize, salsa::SalsaValue)]
pub struct ClassPatternPredicateKind<'db> {
    pub class: Expression<'db>,
    pub positional: Box<[PatternPredicateKind<'db>]>,
    pub keywords: Box<[ClassPatternKeywordPredicateKind<'db>]>,
}

impl ClassPatternPredicateKind<'_> {
    pub fn is_empty(&self) -> bool {
        self.positional.is_empty() && self.keywords.is_empty()
    }
}

#[derive(Debug, Clone, Hash, PartialEq, get_size2::GetSize, salsa::SalsaValue)]
pub struct ClassPatternKeywordPredicateKind<'db> {
    pub attr: Name,
    pub pattern: PatternPredicateKind<'db>,
}

/// Structural details for a mapping pattern.
#[derive(Debug, Clone, Hash, PartialEq, get_size2::GetSize, salsa::SalsaValue)]
pub struct MappingPatternPredicateKind<'db> {
    pub entries: Box<[MappingPatternEntryPredicateKind<'db>]>,
    pub rest: Option<Name>,
}

impl MappingPatternPredicateKind<'_> {
    pub fn is_irrefutable(&self) -> bool {
        self.entries.is_empty()
    }
}

#[derive(Debug, Clone, Hash, PartialEq, get_size2::GetSize, salsa::SalsaValue)]
pub struct MappingPatternEntryPredicateKind<'db> {
    pub key: Expression<'db>,
    pub pattern: PatternPredicateKind<'db>,
}

/// Pattern structure used for type narrowing, static reachability, and inferring the types of
/// names bound by a successful match.
#[derive(Debug, Clone, Hash, PartialEq, get_size2::GetSize, salsa::SalsaValue)]
pub enum PatternPredicateKind<'db> {
    Singleton(Singleton),
    Value(Expression<'db>),
    Or(Box<[PatternPredicateKind<'db>]>),
    Class(ClassPatternPredicateKind<'db>),
    Mapping(MappingPatternPredicateKind<'db>),
    Sequence(SequencePatternPredicateKind<'db>),
    As(Option<Box<PatternPredicateKind<'db>>>, Option<Name>),
    Star(Option<Name>),
}

impl<'db> PatternPredicateKind<'db> {
    pub fn from_ast<E>(
        pattern: &ast::Pattern,
        resolve_expr: &mut impl FnMut(&ast::Expr) -> Result<Expression<'db>, E>,
    ) -> Result<Self, E> {
        Ok(match pattern {
            ast::Pattern::MatchValue(pattern) => Self::Value(resolve_expr(&pattern.value)?),
            ast::Pattern::MatchSingleton(singleton) => Self::Singleton(singleton.value),
            ast::Pattern::MatchClass(pattern) => Self::Class(ClassPatternPredicateKind {
                class: resolve_expr(&pattern.cls)?,
                positional: pattern
                    .arguments
                    .patterns
                    .iter()
                    .map(|pattern| Self::from_ast(pattern, &mut *resolve_expr))
                    .collect::<Result<_, _>>()?,
                keywords: pattern
                    .arguments
                    .keywords
                    .iter()
                    .map(|keyword| {
                        Ok::<_, E>(ClassPatternKeywordPredicateKind {
                            attr: keyword.attr.id.clone(),
                            pattern: Self::from_ast(&keyword.pattern, &mut *resolve_expr)?,
                        })
                    })
                    .collect::<Result<_, _>>()?,
            }),
            ast::Pattern::MatchMapping(pattern) => {
                // A final `**name` is stored separately. Exclude it so converting to a
                // boxed slice doesn't have to shrink the buffer for a valid pattern.
                let capacity = pattern.items.len() - usize::from(pattern.rest().is_some());
                let mut entries = Vec::with_capacity(capacity);
                let mut rest = None;
                for item in &pattern.items {
                    match item {
                        ast::MappingPatternItem::KeyPatternPair { key, pattern } => {
                            entries.push(MappingPatternEntryPredicateKind {
                                key: resolve_expr(key)?,
                                pattern: Self::from_ast(pattern, &mut *resolve_expr)?,
                            });
                        }
                        ast::MappingPatternItem::Rest(name) => rest = Some(name),
                    }
                }

                // Retain keyed entries for subject-aware exhaustiveness analysis.
                Self::Mapping(MappingPatternPredicateKind {
                    entries: entries.into_boxed_slice(),
                    rest: rest.map(|name| name.id.clone()),
                })
            }
            ast::Pattern::MatchSequence(pattern) => Self::Sequence(SequencePatternPredicateKind {
                patterns: pattern
                    .patterns
                    .iter()
                    .map(|pattern| Self::from_ast(pattern, &mut *resolve_expr))
                    .collect::<Result<_, _>>()?,
            }),
            ast::Pattern::MatchOr(pattern) => Self::Or(
                pattern
                    .patterns
                    .iter()
                    .map(|pattern| Self::from_ast(pattern, &mut *resolve_expr))
                    .collect::<Result<_, _>>()?,
            ),
            ast::Pattern::MatchAs(pattern) => Self::As(
                pattern
                    .pattern
                    .as_deref()
                    .map(|pattern| Self::from_ast(pattern, &mut *resolve_expr).map(Box::new))
                    .transpose()?,
                pattern.name.as_ref().map(|name| name.id.clone()),
            ),
            ast::Pattern::MatchStar(pattern) => {
                Self::Star(pattern.name.as_ref().map(|name| name.id.clone()))
            }
        })
    }
}

// Print only the Salsa handle. Following all the links would print the same cases over and over.
#[salsa::tracked(heap_size=ruff_memory_usage::heap_size)]
#[derive(Debug)]
pub struct PatternPredicate<'db> {
    #[returns(copy)]
    pub program_file: ProgramFile<'db>,

    #[returns(copy)]
    pub file_scope: FileScopeId,

    #[returns(copy)]
    pub subject: Expression<'db>,

    #[returns(ref)]
    pub kind: PatternPredicateKind<'db>,

    #[returns(copy)]
    pub guard: Option<Expression<'db>>,

    /// The preceding case in the same match.
    #[returns(copy)]
    pub previous_predicate: Option<PatternPredicate<'db>>,

    /// The checkpoint for binding inference never skips the input to a capture.
    #[returns(copy)]
    pub binding_checkpoint: Option<PatternPredicate<'db>>,

    /// Reachability uses the expanded subject and can cache across captures.
    #[returns(copy)]
    pub reachability_checkpoint: Option<PatternPredicate<'db>>,
}

// The Salsa heap is tracked separately.
impl get_size2::GetSize for PatternPredicate<'_> {}

impl<'db> PatternPredicate<'db> {
    pub fn file(self, db: &'db dyn Db) -> File {
        self.program_file(db).file(db)
    }

    pub fn python_file(self, db: &'db dyn Db) -> PythonFile<'db> {
        self.program_file(db).python_file(db)
    }

    pub fn scope(self, db: &'db dyn Db) -> ScopeId<'db> {
        self.file_scope(db).to_scope_id(db, self.program_file(db))
    }

    pub fn program(self, db: &'db dyn Db) -> Program<'db> {
        self.scope(db).program(db)
    }
}

/// The scope and source module shared by all the predicates for a single `*` import.
#[salsa::tracked(debug, heap_size=ruff_memory_usage::heap_size)]
pub struct StarImportContext<'db> {
    #[returns(copy)]
    pub scope: ScopeId<'db>,

    #[returns(copy)]
    pub referenced_file: ProgramFile<'db>,
}

// The Salsa heap is tracked separately.
impl get_size2::GetSize for StarImportContext<'_> {}

/// A "placeholder predicate" that is used to model the fact that the boundness of a (possible)
/// definition or declaration caused by a `*` import cannot be fully determined until type-
/// inference time. This is essentially the same as a standard reachability constraint, so we reuse
/// the [`Predicate`] infrastructure to model it.
///
/// To illustrate, say we have a module `exporter.py` like so:
///
/// ```py
/// if <condition>:
///     class A: ...
/// ```
///
/// and we have a module `importer.py` like so:
///
/// ```py
/// A = 1
///
/// from exporter import *
/// ```
///
/// Since we cannot know whether `<condition>` is true at semantic-index time, we record
/// a definition for `A` in `importer.py` as a result of the `from exporter import *` statement,
/// but place a predicate on it to record the fact that we don't yet know whether this definition
/// will be visible from all control-flow paths or not. Essentially, we model `importer.py` as
/// something similar to this:
///
/// ```py
/// A = 1
///
/// if <star_import_placeholder_predicate>:
///     from exporter import A
/// ```
///
/// At type-check time, the predicate is true if `A` is definitely bound in
/// `exporter.py`, false if it's unbound, and ambiguous if it's possibly bound.
#[derive(Clone, Copy, Debug, Hash, PartialEq, Eq, get_size2::GetSize, salsa::SalsaValue)]
pub struct StarImportPlaceholderPredicate<'db> {
    pub import: StarImportContext<'db>,
    /// The imported symbol in the importing scope.
    pub symbol_id: ScopedSymbolId,
}

impl<'db> From<StarImportPlaceholderPredicate<'db>> for PredicateOrLiteral<'db> {
    fn from(predicate: StarImportPlaceholderPredicate<'db>) -> Self {
        PredicateOrLiteral::Predicate(Predicate {
            node: PredicateNode::StarImportPlaceholder(predicate),
            is_positive: true,
        })
    }
}
