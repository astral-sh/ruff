//! First, some terminology:
//!
//! * A "place" is semantically a location where a value can be read or written, and syntactically,
//!   an expression that can be the target of an assignment, e.g. `x`, `x[0]`, `x.y`. (The term is
//!   borrowed from Rust). In Python syntax, an expression like `f().x` is also allowed as the
//!   target so it can be called a place, but we do not record declarations / bindings like `f().x:
//!   int`, `f().x = ...`. Type checking itself can be done by recording only assignments to names,
//!   but in order to perform type narrowing by attribute/subscript assignments, they must also be
//!   recorded.
//!
//! * A "binding" gives a new value to a place. This includes many different Python statements
//!   (assignment statements of course, but also imports, `def` and `class` statements, `as`
//!   clauses in `with` and `except` statements, match patterns, and others) and even one
//!   expression kind (named expressions). It notably does not include annotated assignment
//!   statements without a right-hand side value; these do not assign any new value to the place.
//!   We consider function parameters to be bindings as well, since (from the perspective of the
//!   function's internal scope), a function parameter begins the scope bound to a value.
//!
//! * A "declaration" establishes an upper bound type for the values that a variable may be
//!   permitted to take on. Annotated assignment statements (with or without an RHS value) are
//!   declarations; annotated function parameters are also declarations. We consider `def` and
//!   `class` statements to also be declarations, so as to prohibit accidentally shadowing them.
//!
//! Annotated assignments with a right-hand side, and annotated function parameters, are both
//! bindings and declarations.
//!
//! We use [`Definition`] as the universal term (and Salsa tracked struct) encompassing both
//! bindings and declarations. (This sacrifices a bit of type safety in exchange for improved
//! performance via fewer Salsa tracked structs and queries, since most declarations -- typed
//! parameters and annotated assignments with RHS -- are both bindings and declarations.)
//!
//! At any given use of a variable, we can ask about both its "declared type" and its "inferred
//! type". These may be different, but the inferred type must always be assignable to the declared
//! type; that is, the declared type is always wider, and the inferred type may be more precise. If
//! we see an invalid assignment, we emit a diagnostic and abandon our inferred type, deferring to
//! the declared type (this allows an explicit annotation to override bad inference, without a
//! cast), maintaining the invariant.
//!
//! The **inferred type** represents the most precise type we believe encompasses all possible
//! values for the variable at a given use. It is based on a union of the bindings which can reach
//! that use through some control flow path, and the narrowing constraints that control flow must
//! have passed through between the binding and the use. For example, in this code:
//!
//! ```python
//! x = 1 if flag else None
//! if x is not None:
//!     use(x)
//! ```
//!
//! For the use of `x` on the third line, the inferred type should be `Literal[1]`. This is based
//! on the binding on the first line, which assigns the type `Literal[1] | None`, and the narrowing
//! constraint on the second line, which rules out the type `None`, since control flow must pass
//! through this constraint to reach the use in question.
//!
//! The **declared type** represents the code author's declaration (usually through a type
//! annotation) that a given variable should not be assigned any type outside the declared type. In
//! our model, declared types are also control-flow-sensitive; we allow the code author to
//! explicitly redeclare the same variable with a different type. So for a given binding of a
//! variable, we will want to ask which declarations of that variable can reach that binding, in
//! order to determine whether the binding is permitted, or should be a type error. For example:
//!
//! ```python
//! from pathlib import Path
//! def f(path: str):
//!     path: Path = Path(path)
//! ```
//!
//! In this function, the initial declared type of `path` is `str`, meaning that the assignment
//! `path = Path(path)` would be a type error, since it assigns to `path` a value whose type is not
//! assignable to `str`. This is the purpose of declared types: they prevent accidental assignment
//! of the wrong type to a variable.
//!
//! But in some cases it is useful to "shadow" or "redeclare" a variable with a new type, and we
//! permit this, as long as it is done with an explicit re-annotation. So `path: Path =
//! Path(path)`, with the explicit `: Path` annotation, is permitted.
//!
//! The general rule is that whatever declaration(s) can reach a given binding determine the
//! validity of that binding. If there is a path in which the place is not declared, that is a
//! declaration of `Unknown`. If multiple declarations can reach a binding, we union them, but by
//! default we also issue a type error, since this implicit union of declared types may hide an
//! error.
//!
//! Imports are bindings rather than declarations, but a member or wildcard import can inherit a
//! `Final` qualifier from its source. We track this as a qualifier-only declaration that
//! does not establish a declared type or replace a declaration or the undeclared sentinel.
//! Ordinary assignments preserve it, another import replaces or clears it, and an explicit
//! declaration shadows it. This storage is an implementation detail: declaration queries still
//! return only genuine declarations, while separate imported-`Final` queries expose the imports
//! whose source qualifiers need to be checked during type inference.
//!
//! To support type inference, we build a map from each use of a place to the bindings live at
//! that use, and the type narrowing constraints that apply to each binding.
//!
//! Let's take this code sample:
//!
//! ```python
//! x = 1
//! x = 2
//! y = x
//! if flag:
//!     x = 3
//! else:
//!     x = 4
//! z = x
//! ```
//!
//! In this snippet, we have four bindings of `x` (the statements assigning `1`, `2`, `3`, and `4`
//! to it), and two uses of `x` (the `y = x` and `z = x` assignments). The first binding of `x`
//! does not reach any use, because it's immediately replaced by the second binding, before any use
//! happens. (A linter could thus flag the statement `x = 1` as likely superfluous.)
//!
//! The first use of `x` has one live binding: the assignment `x = 2`.
//!
//! Things get a bit more complex when we have branches. We will definitely take either the `if` or
//! the `else` branch. Thus, the second use of `x` has two live bindings: `x = 3` and `x = 4`. The
//! `x = 2` assignment is no longer visible, because it must be replaced by either `x = 3` or `x =
//! 4`, no matter which branch was taken. We don't know which branch was taken, so we must consider
//! both bindings as live, which means eventually we would (in type inference) look at these two
//! bindings and infer a type of `Literal[3, 4]` -- the union of `Literal[3]` and `Literal[4]` --
//! for the second use of `x`.
//!
//! So that's one question our use-def map needs to answer: given a specific use of a place, which
//! binding(s) can reach that use. In [`crate::ast_ids::AstIds`] we number
//! all uses (that means a `Name`/`ExprAttribute`/`ExprSubscript` node with `Load` context)
//! so we have a `ScopedUseId` to efficiently represent each use.
//!
//! We also need to know, for a given definition of a place, what type narrowing constraints apply
//! to it. For instance, in this code sample:
//!
//! ```python
//! x = 1 if flag else None
//! if x is not None:
//!     use(x)
//! ```
//!
//! At the use of `x`, the live binding of `x` is `1 if flag else None`, which would infer as the
//! type `Literal[1] | None`. But the constraint `x is not None` dominates this use, which means we
//! can rule out the possibility that `x` is `None` here, which should give us the type
//! `Literal[1]` for this use.
//!
//! For declared types, we need to be able to answer the question "given a binding to a place,
//! which declarations of that place can reach the binding?" This allows us to emit a diagnostic
//! if the binding is attempting to bind a value of a type that is not assignable to the declared
//! type for that place, at that point in control flow.
//!
//! We also need to know, given a declaration of a place, what the inferred type of that place is
//! at that point. This allows us to emit a diagnostic in a case like `x = "foo"; x: int`. The
//! binding `x = "foo"` occurs before the declaration `x: int`, so according to our
//! control-flow-sensitive interpretation of declarations, the assignment is not an error. But the
//! declaration is an error, since it would violate the "inferred type must be assignable to
//! declared type" rule.
//!
//! Another case we need to handle is when a place is referenced from a different scope (for
//! example, an import or a nonlocal reference). We call this "public" use of a place. For public
//! use of a place, we prefer the declared type, if there are any declarations of that place; if
//! not, we fall back to the inferred type. So we also need to know which declarations and bindings
//! can reach the end of the scope.
//!
//! Technically, public use of a place could occur from any point in control flow of the scope
//! where the place is defined (via inline imports and import cycles, in the case of an import, or
//! via a function call partway through the local scope that ends up using a place from the scope
//! via a global or nonlocal reference.) But modeling this fully accurately requires whole-program
//! analysis that isn't tractable for an efficient analysis, since it means a given place could
//! have a different type every place it's referenced throughout the program, depending on the
//! shape of arbitrarily-sized call/import graphs. So we follow other Python type checkers in
//! making the simplifying assumption that usually the scope will finish execution before its
//! places are made visible to other scopes; for instance, most imports will import from a
//! complete module, not a partially-executed module. (We may want to get a little smarter than
//! this in the future for some closures, but for now this is where we start.)
//!
//! The data structure we build to answer these questions is the `UseDefMap`. It has a
//! `bindings_by_use` table of reaching bindings indexed by [`ScopedUseId`]
//! (plus an interned bindings table), a
//! `definitions_by_definition` map of [`DefinitionsAtDefinition`], and `symbol_states` and
//! `member_states` vectors indexed by [`ScopedSymbolId`]/[`ScopedMemberId`]. The values are (in
//! principle) a list of live bindings at that use/definition, or at the end of the scope for that
//! place, with a list of the dominating constraints for each binding.
//!
//! In order to avoid vectors-of-vectors-of-vectors and all the allocations that would entail, we
//! don't actually store these "list of visible definitions" as a vector of [`Definition`].
//! Instead, [`Bindings`] and [`Declarations`] are structs which use bit-sets to track
//! definitions (and constraints, in the case of bindings) in terms of [`ScopedDefinitionId`] and
//! [`ScopedPredicateId`], which are indices into the `all_definitions` and `predicates`
//! indexvecs in the [`UseDefMap`].
//!
//! There is another special kind of possible "definition" for a place: there might be a path from
//! the scope entry to a given use in which the place is never bound. We model this with a special
//! "unbound/undeclared" definition at logical index zero. If that sentinel definition is present
//! in the live bindings at a given use, it means that there is a possible path through control
//! flow in which that place is unbound. Similarly, if that sentinel is present in the live
//! declarations, it means that the place is (possibly) undeclared.
//!
//! To build a [`UseDefMap`], the [`UseDefMapBuilder`] is notified of each new use, definition, and
//! constraint as they are encountered by the
//! [`crate::builder::SemanticIndexBuilder`] AST visit. For
//! each place, the builder tracks the `PlaceState` (`Bindings` and `Declarations`) for that place.
//! When we hit a use or definition of a place, we record the necessary parts of the current state
//! for that place that we need for that use or definition. When we reach the end of the scope, it
//! records the state for each place as the public definitions of that place.
//!
//! ```python
//! x = 1
//! x = 2
//! y = x
//! if flag:
//!     x = 3
//! else:
//!     x = 4
//! z = x
//! ```
//!
//! Let's walk through the above example. Initially we do not have any record of `x`. When we add
//! the new place (before we process the first binding), we create a new undefined `PlaceState`
//! which has a single live binding (the "unbound" definition) and a single live declaration (the
//! "undeclared" definition). When we see `x = 1`, we record that as the sole live binding of `x`.
//! The "unbound" binding is no longer visible. Then we see `x = 2`, and we replace `x = 1` as the
//! sole live binding of `x`. When we get to `y = x`, we record that the live bindings for that use
//! of `x` are just the `x = 2` definition.
//!
//! Then we hit the `if` branch. We visit the `test` node (`flag` in this case), since that will
//! happen regardless. Then we take a pre-branch snapshot of the current state for all places,
//! which we'll need later. Then we record `flag` as a possible constraint on the current binding
//! (`x = 2`), and go ahead and visit the `if` body. When we see `x = 3`, it replaces `x = 2`
//! (constrained by `flag`) as the sole live binding of `x`. At the end of the `if` body, we take
//! another snapshot of the current place state; we'll call this the post-if-body snapshot.
//!
//! Now we need to visit the `else` clause. The conditions when entering the `else` clause should
//! be the pre-if conditions; if we are entering the `else` clause, we know that the `if` test
//! failed and we didn't execute the `if` body. So we first reset the builder to the pre-if state,
//! using the snapshot we took previously (meaning we now have `x = 2` as the sole binding for `x`
//! again), and record a *negative* `flag` constraint for all live bindings (`x = 2`). We then
//! visit the `else` clause, where `x = 4` replaces `x = 2` as the sole live binding of `x`.
//!
//! Now we reach the end of the if/else, and want to visit the following code. The state here needs
//! to reflect that we might have gone through the `if` branch, or we might have gone through the
//! `else` branch, and we don't know which. So we need to "merge" our current builder state
//! (reflecting the end-of-else state, with `x = 4` as the only live binding) with our post-if-body
//! snapshot (which has `x = 3` as the only live binding). The result of this merge is that we now
//! have two live bindings of `x`: `x = 3` and `x = 4`.
//!
//! Another piece of information that the `UseDefMap` needs to provide are reachability constraints.
//! See `reachability_constraints.rs` for more details, in particular how they apply to bindings.
//!
//! The [`UseDefMapBuilder`] itself just exposes methods for taking a snapshot, resetting to a
//! snapshot, and merging a snapshot into the current state. The logic using these methods lives in
//! [`SemanticIndexBuilder`](crate::builder::SemanticIndexBuilder), e.g. where it
//! visits a `StmtIf` node.

use bitvec::slice::BitSlice;
use hashbrown::hash_table::Entry;
use std::borrow::{Borrow, Cow};
use std::hash::{BuildHasher as _, Hash as _, Hasher as _};
use std::ops::Index;
use std::rc::Rc;
use std::sync::{Arc, LazyLock};

use ruff_index::{FrozenIndexVec, Idx, IndexSlice, IndexVec, newtype_index};
use ruff_python_ast::NodeIndex;
use ruff_text_size::TextRange;
use rustc_hash::{FxBuildHasher, FxHashMap, FxHashSet, FxHasher};
use smallvec::SmallVec;
use thin_vec::ThinVec;

use crate::ast_ids::ScopedUseId;
use crate::definition::{Definition, DefinitionCategory, DefinitionKind, DefinitionState};
use crate::frozen::{FrozenMap, PackedIds};
use crate::interned_nodes::ConstraintRestriction;
use crate::member::ScopedMemberId;
use crate::narrowing_constraints::{
    ConstraintKey, NarrowingConstraints, NarrowingConstraintsBuilder, ScopedNarrowingConstraint,
};
use crate::place::{PlaceExprRef, PlaceTableBuilder, ScopedPlaceId};
use crate::predicate::{PredicateOrLiteral, Predicates, PredicatesBuilder, ScopedPredicateId};
use crate::reachability_constraints::{
    ReachabilityConstraints, ReachabilityConstraintsBuilder, ScopedReachabilityConstraintId,
};
use crate::scope::{FileScopeId, ScopeKind, ScopeLaziness};
use crate::symbol::ScopedSymbolId;
use crate::use_def::place_state::{
    Bindings, Declarations, EnclosingSnapshot, LiveBindingsIterator, LiveDeclaration,
    LiveDeclarationsIterator, PlaceState,
};
use crate::{
    BoundnessAnalysis, Db, EnclosingSnapshotResult, LoopHeader, PossiblyNarrowedPlaces,
    SemanticIndex,
};

mod exception_checkpoint;
mod place_state;

use exception_checkpoint::{
    CheckpointCoverage, ExceptionCheckpointSnapshot, ExceptionCheckpointState,
};
pub(super) use exception_checkpoint::{ExceptionCheckpointKey, ExceptionCheckpoints};
pub use place_state::LiveBinding;
pub use place_state::ScopedDefinitionId;
pub(super) use place_state::{FutureDefinitions, PreviousDefinitions};

/// Summarizes whether the live control-flow paths leave a symbol bound.
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub(super) enum LiveBindingStatus {
    /// No live path contains a binding.
    Unbound,
    /// Some live paths contain a binding and others leave the symbol unbound.
    PossiblyBound,
    /// Every live path contains a binding.
    Bound,
}

/// Describes how a binding changes the imported qualifiers for a place.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum ImportedQualifierAction {
    /// An ordinary binding leaves previous imported qualifiers in place.
    Preserve,
    /// The imported member or wildcard binding may contribute a `Final` qualifier.
    Record,
    /// A module import removes previous imported qualifiers from its scope.
    Clear,
}

/// Identifies a [`LoopHeader`] within a single scope's [`UseDefMap`].
#[newtype_index]
#[derive(get_size2::GetSize, salsa::SalsaValue)]
pub struct LoopHeaderId;

/// Uniquely identifies an interned [`Bindings`] entry in [`UseDefMap::interned_bindings`].
#[newtype_index]
#[derive(get_size2::GetSize, salsa::SalsaValue)]
struct InternedBindingsId;

/// Identifies the bindings and constraints for one place at a point in control flow.
/// An absent table ID represents an unbound place.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct BindingsSnapshotId(Option<InternedBindingsId>);

/// Uniquely identifies an interned [`Declarations`] entry in [`UseDefMap::interned_declarations`].
#[newtype_index]
#[derive(get_size2::GetSize, salsa::SalsaValue)]
struct InternedDeclarationsId;

#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash, get_size2::GetSize)]
struct InternedPlaceStateId(InternedBindingsId, InternedDeclarationsId);

impl InternedPlaceStateId {
    fn bindings_id(self) -> InternedBindingsId {
        self.0
    }

    fn declarations_id(self) -> InternedDeclarationsId {
        self.1
    }
}

struct PlaceStateInterner {
    interned_bindings: RetainedBindingsBuilder,
    interned_ids_by_bindings: hashbrown::HashTable<InternedBindingsId>,
    interned_declarations: RetainedDeclarationsBuilder,
    interned_ids_by_declarations: hashbrown::HashTable<InternedDeclarationsId>,
    // Undeclared states are common and can be interned by their dense constraint IDs.
    undeclared_declarations_by_constraint:
        IndexVec<ScopedReachabilityConstraintId, Option<InternedDeclarationsId>>,
    // These values are extremely common, so avoid repeatedly hashing their small vectors.
    always_unbound_bindings: Option<InternedBindingsId>,
    always_undeclared_declarations: Option<InternedDeclarationsId>,
}

impl PlaceStateInterner {
    fn with_capacity(bindings: usize, declaration_map: usize, declarations: usize) -> Self {
        Self {
            interned_bindings: RetainedBindingsBuilder::with_capacity(bindings),
            interned_ids_by_bindings: hashbrown::HashTable::with_capacity(bindings),
            interned_declarations: RetainedDeclarationsBuilder::with_capacity(declarations),
            interned_ids_by_declarations: hashbrown::HashTable::with_capacity(declaration_map),
            undeclared_declarations_by_constraint: IndexVec::new(),
            always_unbound_bindings: None,
            always_undeclared_declarations: None,
        }
    }

    fn intern_bindings(&mut self, bindings: &Bindings) -> InternedBindingsId {
        // Reachable places with no explicit bindings share an empty slice.
        if bindings.as_slice().is_empty() {
            return InternedBindingsId::new(0);
        }
        if bindings.is_always_unbound() {
            if let Some(interned_id) = self.always_unbound_bindings {
                return interned_id;
            }

            let interned_id = self.interned_bindings.push(bindings);
            self.always_unbound_bindings = Some(interned_id);
            return interned_id;
        }

        // The retained representation discards the unbound narrowing constraint, so it isn't
        // part of the interned identity.
        let hash = Self::hash(bindings.as_slice());
        let interned_bindings = &mut self.interned_bindings;
        let entry = self.interned_ids_by_bindings.entry(
            hash,
            |id| interned_bindings.get(*id) == bindings.as_slice(),
            |id| Self::hash(interned_bindings.get(*id)),
        );
        match entry {
            Entry::Occupied(entry) => *entry.get(),
            Entry::Vacant(entry) => {
                let interned_id = interned_bindings.push(bindings);
                entry.insert(interned_id);
                interned_id
            }
        }
    }

    fn hash<T: std::hash::Hash>(values: &[T]) -> u64 {
        let mut hasher = FxHasher::default();
        values.hash(&mut hasher);
        hasher.finish()
    }

    fn intern_declarations(&mut self, declarations: &Declarations) -> InternedDeclarationsId {
        if declarations.as_slice().is_empty() {
            return InternedDeclarationsId::new(0);
        }
        if declarations.is_always_undeclared() {
            if let Some(interned_id) = self.always_undeclared_declarations {
                return interned_id;
            }

            let interned_id = self.interned_declarations.push(declarations);
            self.always_undeclared_declarations = Some(interned_id);
            return interned_id;
        }

        if let Some(reachability_constraint) = declarations.undeclared_reachability_constraint()
            && !reachability_constraint.is_terminal()
        {
            let index = reachability_constraint.index();
            let len = self.undeclared_declarations_by_constraint.len();
            if index >= len {
                self.undeclared_declarations_by_constraint
                    .resize(index + 1, None);
            } else if let Some(interned_id) =
                self.undeclared_declarations_by_constraint[reachability_constraint]
            {
                return interned_id;
            }

            let interned_id = self.interned_declarations.push(declarations);
            self.undeclared_declarations_by_constraint[reachability_constraint] = Some(interned_id);
            return interned_id;
        }

        let interned = &mut self.interned_declarations;
        let entry = self.interned_ids_by_declarations.entry(
            Self::hash(declarations.as_slice()),
            |id| interned.get(*id) == declarations.as_slice(),
            |id| Self::hash(interned.get(*id)),
        );
        match entry {
            Entry::Occupied(entry) => *entry.get(),
            Entry::Vacant(entry) => {
                let interned_id = interned.push(declarations);
                entry.insert(interned_id);
                interned_id
            }
        }
    }

    fn intern_place_state(
        &mut self,
        bindings: &Bindings,
        declarations: &Declarations,
    ) -> InternedPlaceStateId {
        InternedPlaceStateId(
            self.intern_bindings(bindings),
            self.intern_declarations(declarations),
        )
    }

    fn retain_place_state(
        &mut self,
        bindings: &Bindings,
        declarations: &Declarations,
    ) -> InternedPlaceStateId {
        // Other retained declarations rarely repeat. Keep the compact IDs without hashing every
        // declaration vector to find the occasional duplicate.
        let declarations_id = if declarations.undeclared_reachability_constraint().is_some() {
            self.intern_declarations(declarations)
        } else {
            self.interned_declarations.push(declarations)
        };
        InternedPlaceStateId(self.intern_bindings(bindings), declarations_id)
    }
}

/// State zero is empty. While all other states are singletons, their IDs
/// are also their exclusive end offsets, so no offset table is needed.
fn push_retained_state<I: Idx, T: Clone>(
    ends: &mut IndexVec<I, u32>,
    entries: &mut Vec<T>,
    state: &[T],
) -> I {
    debug_assert!(!state.is_empty());
    let start = entries.len();
    let capacity = entries.capacity();
    entries.extend_from_slice(state);
    let end =
        u32::try_from(entries.len()).expect("Expected retained state length to fit into a u32");

    if ends.is_empty() {
        if state.len() == 1 {
            return I::new(entries.len());
        }
        // Materialize the implicit offsets, preserving every existing state ID.
        *ends = IndexVec::with_capacity(capacity.max(start + 2));
        ends.extend(0..=u32::try_from(start).unwrap());
    }
    ends.push(end)
}

/// Returns the range for a state, using its ID as the end offset until a table exists.
fn retained_state_range<I: Idx>(ends: &IndexSlice<I, u32>, index: I) -> std::ops::Range<usize> {
    let id = index.index();
    if id == 0 {
        0..0
    } else if ends.is_empty() {
        id - 1..id
    } else {
        ends[I::new(id - 1)] as usize..ends[index] as usize
    }
}

/// Compact, retained representation of the interned binding vectors for a scope.
///
/// The builder needs a `SmallVec` and an optional unbound constraint while constructing each
/// binding state. Neither is needed after the semantic index is built, so the retained map stores
/// one contiguous array, with explicit end offsets only when needed.
#[derive(Debug, PartialEq, Eq, Hash, get_size2::GetSize)]
struct RetainedBindings {
    ends: FrozenIndexVec<InternedBindingsId, u32>,
    live_bindings: Box<[LiveBinding]>,
}

#[derive(Hash)]
struct RetainedBindingsBuilder {
    ends: IndexVec<InternedBindingsId, u32>,
    live_bindings: Vec<LiveBinding>,
}

impl RetainedBindingsBuilder {
    fn with_capacity(bindings: usize) -> Self {
        Self {
            ends: IndexVec::new(),
            live_bindings: Vec::with_capacity(bindings),
        }
    }

    fn push(&mut self, bindings: &Bindings) -> InternedBindingsId {
        push_retained_state(&mut self.ends, &mut self.live_bindings, bindings.as_slice())
    }

    fn get(&self, index: InternedBindingsId) -> &[LiveBinding] {
        &self.live_bindings[retained_state_range(&self.ends, index)]
    }

    fn finish(
        self,
        narrowing_constraints: &mut NarrowingConstraintsBuilder,
        reachability_constraints: &mut ReachabilityConstraintsBuilder,
        interner: &mut UseDefMapInterner,
    ) -> Arc<RetainedBindings> {
        for binding in &self.live_bindings {
            reachability_constraints.mark_used(binding.reachability_constraint());
            narrowing_constraints.mark_used(binding.narrowing_constraint());
        }
        UseDefMapInterner::intern_table(
            &mut interner.bindings,
            self,
            |existing, builder| {
                *existing.ends == *builder.ends && *existing.live_bindings == *builder.live_bindings
            },
            |builder| RetainedBindings {
                ends: builder.ends.into(),
                live_bindings: builder.live_bindings.into_boxed_slice(),
            },
        )
    }
}

impl Index<InternedBindingsId> for RetainedBindings {
    type Output = [LiveBinding];

    fn index(&self, index: InternedBindingsId) -> &Self::Output {
        &self.live_bindings[retained_state_range(&self.ends, index)]
    }
}

/// Compact, retained representation of the interned declaration vectors for a scope.
#[derive(Debug, PartialEq, Eq, Hash, get_size2::GetSize)]
struct RetainedDeclarations {
    /// Explicit end offsets when some states have multiple declarations.
    ends: FrozenIndexVec<InternedDeclarationsId, u32>,
    live_declarations: Box<[LiveDeclaration]>,
}

#[derive(Hash)]
struct RetainedDeclarationsBuilder {
    ends: IndexVec<InternedDeclarationsId, u32>,
    live_declarations: Vec<LiveDeclaration>,
}

impl RetainedDeclarationsBuilder {
    fn with_capacity(declarations: usize) -> Self {
        Self {
            ends: IndexVec::new(),
            live_declarations: Vec::with_capacity(declarations),
        }
    }

    fn push(&mut self, declarations: &Declarations) -> InternedDeclarationsId {
        push_retained_state(
            &mut self.ends,
            &mut self.live_declarations,
            declarations.as_slice(),
        )
    }

    fn get(&self, index: InternedDeclarationsId) -> &[LiveDeclaration] {
        &self.live_declarations[retained_state_range(&self.ends, index)]
    }

    fn finish(
        self,
        reachability_constraints: &mut ReachabilityConstraintsBuilder,
        interner: &mut UseDefMapInterner,
    ) -> Arc<RetainedDeclarations> {
        for declaration in &self.live_declarations {
            reachability_constraints.mark_used(declaration.reachability_constraint);
        }
        UseDefMapInterner::intern_table(
            &mut interner.declarations,
            self,
            |existing, builder| {
                *existing.ends == *builder.ends
                    && *existing.live_declarations == *builder.live_declarations
            },
            |builder| RetainedDeclarations {
                ends: builder.ends.into(),
                live_declarations: builder.live_declarations.into_boxed_slice(),
            },
        )
    }
}

impl Index<InternedDeclarationsId> for RetainedDeclarations {
    type Output = [LiveDeclaration];

    fn index(&self, index: InternedDeclarationsId) -> &Self::Output {
        &self.live_declarations[retained_state_range(&self.ends, index)]
    }
}

#[derive(Clone, Debug, Eq, PartialEq, get_size2::GetSize)]
struct RetainedPlaceStates {
    end_of_scope: InternedPlaceStateId,
    /// The reachable histories exclude their implicit initial unbound/undeclared entries.
    reachable: InternedPlaceStateId,
    /// Both initial entries have this reachability constraint and are reconstructed by iterators.
    initial_reachability: ScopedReachabilityConstraintId,
}

#[derive(Debug, PartialEq, Eq, get_size2::GetSize, salsa::SalsaValue)]
struct DefinitionsAtDefinition<B, D> {
    bindings: B,
    declarations: Option<D>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, get_size2::GetSize)]
enum InternedEnclosingSnapshotId {
    Constraint(ScopedNarrowingConstraint),
    Bindings(InternedBindingsId),
}

/// Lookup tables needed to evaluate reachability and narrowing constraints.
#[derive(Debug, PartialEq, Eq, get_size2::GetSize, salsa::SalsaValue)]
struct ConstraintTables<'db> {
    predicates: Predicates<'db>,
    predicate_narrowing_targets: PredicateNarrowingTargets,
    reachability_constraints: ReachabilityConstraints,
    narrowing_constraints: NarrowingConstraints,
}

/// Predicate-place pairs for which type narrowing may produce a constraint.
///
/// Reachability gates can contain predicates that are unrelated to the place being narrowed.
/// Keeping the conservative targets computed while building the semantic index lets type
/// inference skip constructing those predicates' full narrowing maps.
#[derive(Debug, Default, PartialEq, Eq, get_size2::GetSize, salsa::SalsaValue)]
pub struct PredicateNarrowingTargets(Box<[(ScopedPredicateId, ScopedPlaceId)]>);

impl PredicateNarrowingTargets {
    fn from_entries(mut entries: Vec<(ScopedPredicateId, ScopedPlaceId)>) -> Self {
        entries.sort_unstable_by_key(|&(predicate, place)| (place, predicate));
        entries.dedup();

        Self(entries.into_boxed_slice())
    }

    /// Returns the predicate entries for a single place, in predicate order.
    pub fn for_place(&self, place: ScopedPlaceId) -> &[(ScopedPredicateId, ScopedPlaceId)] {
        let start = self.0.partition_point(|&(_, target)| target < place);
        let remaining = &self.0[start..];
        if remaining.first().is_none_or(|&(_, target)| target != place) {
            return &[];
        }
        let len = remaining.partition_point(|&(_, target)| target == place);
        &remaining[..len]
    }

    /// Returns whether any predicate may narrow `place`.
    fn contains_place(&self, place: ScopedPlaceId) -> bool {
        self.0
            .binary_search_by_key(&place, |&(_, target)| target)
            .is_ok()
    }
}

/// Fields that are empty in most use-def maps.
///
/// These fields share an allocation to avoid storing five collection headers in every
/// [`UseDefMap`]. They are not otherwise semantically related.
#[derive(Debug, PartialEq, Eq, get_size2::GetSize)]
struct UseDefMapExtra {
    /// [`Bindings`] reaching a [`ScopedUseId`].
    bindings_by_use: PackedIds<InternedBindingsId>,

    /// Bindings before an `if` chain, for uses in its final `elif` condition.
    if_chain_start_by_use: FrozenMap<ScopedUseId, InternedBindingsId>,

    /// [`Bindings`] for each member reaching a [`ScopedUseId`].
    ///
    /// This is only used for kwargs expressions, whose corresponding `bindings_by_use` entry
    /// is empty.
    multi_bindings_by_use: MultiBindingsByUse,

    /// Retained [`PlaceState`] values for each member.
    member_states: FrozenIndexVec<ScopedMemberId, RetainedPlaceStates>,

    /// Snapshots of bindings used to resolve references from nested scopes.
    enclosing_snapshots: FrozenIndexVec<ScopedEnclosingSnapshotId, InternedEnclosingSnapshotId>,

    /// Completed loop headers in this scope.
    loop_headers: FrozenIndexVec<LoopHeaderId, LoopHeader>,

    /// Node IDs of "boolean tests".
    ///
    /// See [`super::SemanticIndexBuilder::visit_boolean_test`] for details on what a boolean
    /// test is, and how this field is used during type inference.
    ///
    /// The stored IDs exclude any entries that are nested inside another such test in this
    /// scope. They are guaranteed to be in sorted order, so that they can be queried using a
    /// binary search.
    boolean_test_roots: Box<[NodeIndex]>,
}

static EMPTY_CONSTRAINT_TABLES: LazyLock<ConstraintTables<'static>> =
    LazyLock::new(|| ConstraintTables {
        predicates: IndexVec::new().into(),
        predicate_narrowing_targets: PredicateNarrowingTargets::default(),
        reachability_constraints: ReachabilityConstraintsBuilder::default().build(),
        narrowing_constraints: NarrowingConstraintsBuilder::default().build(),
    });

static ALWAYS_UNBOUND_BINDINGS: LazyLock<Bindings> =
    LazyLock::new(|| Bindings::unbound(ScopedReachabilityConstraintId::ALWAYS_TRUE));

static ALWAYS_UNDECLARED_DECLARATIONS: LazyLock<Declarations> =
    LazyLock::new(|| Declarations::undeclared(ScopedReachabilityConstraintId::ALWAYS_TRUE));

/// Distinguishes bindings that need special handling during place resolution.
///
/// Recording this alongside usage avoids reading the tracked definition kind
/// each time we resolve a binding, including from other files.
#[derive(Clone, Copy, Debug, PartialEq, Eq, get_size2::GetSize, salsa::SalsaValue)]
pub enum BindingKind {
    /// A binding that needs no special handling during lookup, such as `x` here.
    ///
    /// ```python
    /// x = 1
    /// ```
    Default,
    /// A binding for `d["key"]` synthesized from a dictionary literal.
    ///
    /// ```python
    /// d = {"key": 1}
    /// ```
    DictKeyAssignment,
    /// A binding that carries writes to `x` from one loop iteration to the next.
    ///
    /// ```python
    /// x = 0
    /// while x < 3:
    ///     x += 1
    /// ```
    LoopHeader,
    /// A binding in the enclosing scope that accounts for writes from a nested scope.
    ///
    /// ```python
    /// x = 0
    /// def update():
    ///     global x
    ///     x = 1
    /// ```
    NestedBindings,
}

/// One event in a scope's use-def history.
#[derive(Clone, Copy, Debug, PartialEq, Eq, get_size2::GetSize, salsa::SalsaValue)]
enum DefinitionEntry<'db> {
    /// The early declaration of a combined definition whose binding is recorded separately.
    /// It participates in declaration lookup, but not in binding-usage analysis.
    DeclarationPart(Definition<'db>),
    /// A binding or standalone declaration with no recorded use.
    Unused(Definition<'db>, BindingKind),
    Used(Definition<'db>, BindingKind),
    Undefined,
    Deleted,
}

impl<'db> DefinitionEntry<'db> {
    fn binding_kind(self) -> BindingKind {
        match self {
            Self::Unused(_, kind) | Self::Used(_, kind) => kind,
            Self::DeclarationPart(_) | Self::Undefined | Self::Deleted => BindingKind::Default,
        }
    }

    fn state(self) -> DefinitionState<'db> {
        match self {
            Self::DeclarationPart(definition)
            | Self::Unused(definition, _)
            | Self::Used(definition, _) => DefinitionState::Defined(definition),
            Self::Undefined => DefinitionState::Undefined,
            Self::Deleted => DefinitionState::Deleted,
        }
    }
}

static_assertions::assert_eq_size!(DefinitionEntry<'static>, DefinitionState<'static>);

/// Retained definition states, excluding the implicit unbound definition at index zero.
#[derive(Debug, PartialEq, Eq, get_size2::GetSize, salsa::SalsaValue)]
struct RetainedDefinitions<'db> {
    states: Box<[DefinitionEntry<'db>]>,
}

impl<'db> RetainedDefinitions<'db> {
    fn new(states: IndexVec<ScopedDefinitionId, DefinitionEntry<'db>>) -> Self {
        let mut states = states.into_iter();

        let unbound_state = states.next();
        debug_assert_eq!(unbound_state, Some(DefinitionEntry::Undefined));

        Self {
            states: states.collect(),
        }
    }

    #[inline]
    fn get(&self, id: ScopedDefinitionId) -> DefinitionEntry<'db> {
        let index = id.index();
        if index == 0 {
            DefinitionEntry::Undefined
        } else {
            self.states[index - 1]
        }
    }

    fn iter_enumerated(
        &self,
    ) -> impl Iterator<Item = (ScopedDefinitionId, DefinitionEntry<'db>)> + '_ {
        self.states
            .iter()
            .copied()
            .enumerate()
            .map(|(index, entry)| (ScopedDefinitionId::new(index + 1), entry))
    }
}

/// Applicable definitions and constraints for every use of a name.
#[derive(Debug, PartialEq, Eq, get_size2::GetSize, salsa::SalsaValue)]
pub struct UseDefMap<'db> {
    /// Definition states in this scope, plus an implicit "unbound"/"undeclared" definition at
    /// index zero.
    all_definitions: RetainedDefinitions<'db>,

    /// Constraint lookup tables, absent when all retained constraints are built-in terminal
    /// values that require no table lookup.
    constraint_tables: Option<Box<ConstraintTables<'db>>>,

    /// Interned [`Bindings`] values.
    interned_bindings: Arc<RetainedBindings>,
    /// Interned [`Declarations`] values.
    interned_declarations: Arc<RetainedDeclarations>,

    /// If the definition is a binding (only) -- `x = 1` for example -- then we need
    /// [`Declarations`] to know whether this binding is permitted by the live declarations and
    /// imported qualifiers.
    ///
    /// If the definition is both a declaration and a binding -- `x: int = 1` for example -- then
    /// we don't actually need anything here, all we'll need to validate is that our own RHS is a
    /// valid assignment to our own annotation.
    ///
    /// If the definition is a declaration (only) -- `x: int` for example -- then we need
    /// [`Bindings`] to know whether this declaration is consistent with the previously
    /// inferred type.
    ///
    /// If we see a binding to a `Final`-qualified symbol, we also need the bindings to find
    /// previous bindings to that symbol. If there are any, the assignment is invalid.
    ///
    /// Entries whose prior state is the start-of-scope default (always unbound and, if present,
    /// always undeclared) are omitted. Lookups use [`ALWAYS_UNBOUND_BINDINGS`] and
    /// [`ALWAYS_UNDECLARED_DECLARATIONS`], which are initialized lazily and shared by every map.
    definitions_by_definition: FrozenMap<
        Definition<'db>,
        DefinitionsAtDefinition<InternedBindingsId, InternedDeclarationsId>,
    >,

    /// Retained [`PlaceState`] values for each symbol.
    symbol_states: FrozenIndexVec<ScopedSymbolId, RetainedPlaceStates>,

    /// Collection fields omitted when they would all be empty.
    extra: Option<Box<UseDefMapExtra>>,

    reachability: ScopeReachability,
}

/// How to find containing ranges without changing their evaluation order.
#[derive(Debug, Clone, Copy, PartialEq, Eq, get_size2::GetSize)]
enum RangeSearch {
    /// Nested expressions or evaluation out of source order can require a full scan.
    Linear,
    /// Both the start offsets and the end offsets are nondecreasing.
    Binary,
}

/// Reachability within a scope and at its end.
#[derive(Debug, PartialEq, Eq, get_size2::GetSize)]
struct ScopeReachability {
    /// Ranges of statements and certain sub-expressions, such as ternary branches
    /// and boolean operands, in evaluation order.
    ranges: Box<[(TextRange, RangeInfo)]>,
    search: RangeSearch,
    end_of_scope: ScopedReachabilityConstraintId,
}

impl ScopeReachability {
    fn new(
        mut ranges: Vec<(TextRange, RangeInfo)>,
        end_of_scope: ScopedReachabilityConstraintId,
    ) -> Self {
        // Default ranges kept non-contiguous ranges with the same reachability from merging.
        ranges.retain(|(_, info)| *info != RangeInfo::default());
        let search =
            if ranges.is_sorted_by(|(a, _), (b, _)| a.start() <= b.start() && a.end() <= b.end()) {
                RangeSearch::Binary
            } else {
                RangeSearch::Linear
            };
        Self {
            ranges: ranges.into_boxed_slice(),
            search,
            end_of_scope,
        }
    }

    /// Returns information about each retained range that fully contains `range`.
    fn ranges_containing(&self, range: TextRange) -> impl Iterator<Item = &RangeInfo> {
        let candidates = match self.search {
            RangeSearch::Linear => &self.ranges[..],
            RangeSearch::Binary => {
                // The containing ranges form a contiguous slice. Skip those that end
                // too early, then stop before those that start too late.
                let first = self
                    .ranges
                    .partition_point(|(entry, _)| entry.end() < range.end());
                let remaining = &self.ranges[first..];
                let count = remaining.partition_point(|(entry, _)| entry.start() <= range.start());
                &remaining[..count]
            }
        };
        candidates
            .iter()
            .filter_map(move |(entry, info)| entry.contains_range(range).then_some(info))
    }
}

/// Shares equivalent scope-local binding and declaration tables within a file.
///
/// Their IDs are interpreted through each scope's own definitions and constraints, so
/// identical tables can share storage without sharing the scope-specific data they reference.
#[derive(Default)]
pub(super) struct UseDefMapInterner {
    bindings: hashbrown::HashTable<(u64, Arc<RetainedBindings>)>,
    declarations: hashbrown::HashTable<(u64, Arc<RetainedDeclarations>)>,
    stub_layouts: FxHashMap<SmallVec<[bool; 8]>, StubParameterLayout>,
}

/// Binding and declaration tables for a function whose body contains only an optional
/// docstring and zero or more `pass` or `...` statements.
/// Each distinct parameter binds its symbol once. An annotated parameter also declares it.
/// These functions share a layout because the tables refer to definitions by scope-local index.
///
/// ```python
/// def first(x: int, y): ...
/// def second(a: str, b): pass
/// ```
struct StubParameterLayout {
    bindings: Arc<RetainedBindings>,
    declarations: Arc<RetainedDeclarations>,
    symbols: FrozenIndexVec<ScopedSymbolId, RetainedPlaceStates>,
}

#[derive(Debug, Copy, Clone, PartialEq, Eq, get_size2::GetSize, salsa::SalsaValue)]
pub(super) struct StubParameter<'db> {
    pub(super) symbol: ScopedSymbolId,
    pub(super) definition: Definition<'db>,
    pub(super) annotated: bool,
}

impl StubParameterLayout {
    /// Returns the annotation pattern in definition order. A repeated symbol shadows an
    /// earlier parameter, so the annotation pattern alone cannot describe that scope.
    fn key(parameters: &[StubParameter<'_>]) -> Option<SmallVec<[bool; 8]>> {
        let mut key = SmallVec::with_capacity(parameters.len());
        for (index, parameter) in parameters.iter().enumerate() {
            if parameter.symbol.index() != index {
                return None;
            }
            key.push(parameter.annotated);
        }
        Some(key)
    }

    /// Pairs the shared tables with the definitions their indices refer to in this function.
    /// The function also keeps its own reachability information for source ranges.
    fn instantiate<'db>(
        &self,
        parameters: Vec<StubParameter<'db>>,
        reachability: ScopeReachability,
    ) -> UseDefMap<'db> {
        UseDefMap {
            all_definitions: RetainedDefinitions {
                states: parameters
                    .into_iter()
                    .map(|p| DefinitionEntry::Unused(p.definition, BindingKind::Default))
                    .collect(),
            },
            constraint_tables: None,
            interned_bindings: Arc::clone(&self.bindings),
            interned_declarations: Arc::clone(&self.declarations),
            definitions_by_definition: FrozenMap::default(),
            symbol_states: self.symbols.clone(),
            extra: None,
            reachability,
        }
    }
}

/// Sibling leaf scopes share one inline builder slot. A scope moves to the heap
/// when we add its first child or need its builder after leaving the scope.
#[derive(Default)]
pub(super) struct UseDefMaps<'db> {
    scopes: IndexVec<FileScopeId, ScopeMap<'db>>,
    leaf: Option<UseDefMapBuilder<'db>>,
    interner: UseDefMapInterner,
}

enum ScopeMap<'db> {
    Leaf,
    Building(Box<UseDefMapBuilder<'db>>),
    Finished(Arc<UseDefMap<'db>>),
    /// A stub function whose map will be built from its parameters on first use.
    Deferred,
}

impl<'db> UseDefMaps<'db> {
    // The inline builder must belong to the last scope, even when adding a deferred child.
    fn promote_parent(&mut self) {
        if let Some(parent) = self.leaf.take() {
            let scope = self.scopes.last_mut().expect("expected a parent scope");
            debug_assert!(matches!(scope, ScopeMap::Leaf));
            *scope = ScopeMap::Building(Box::new(parent));
        }
    }

    pub(super) fn push_deferred(&mut self) {
        self.promote_parent();
        self.scopes.push(ScopeMap::Deferred);
    }

    pub(super) fn push(&mut self, kind: ScopeKind) {
        self.promote_parent();
        self.scopes.push(ScopeMap::Leaf);
        self.leaf = Some(UseDefMapBuilder::new(kind));
    }

    pub(super) fn pop(&mut self, scope: FileScopeId, has_walrus: bool) {
        let slot = &mut self.scopes[scope];
        *slot = match std::mem::replace(slot, ScopeMap::Leaf) {
            ScopeMap::Leaf => {
                let builder = self.leaf.take().expect("expected a leaf scope");
                if has_walrus {
                    ScopeMap::Building(Box::new(builder))
                } else {
                    ScopeMap::Finished(self.interner.finish(builder))
                }
            }
            // Only parents own snapshots. A later assignment in an ancestor can update them.
            ScopeMap::Building(builder)
                if has_walrus || !builder.enclosing_snapshots.is_empty() =>
            {
                ScopeMap::Building(builder)
            }
            ScopeMap::Building(builder) => ScopeMap::Finished(self.interner.finish(*builder)),
            ScopeMap::Finished(_) | ScopeMap::Deferred => {
                unreachable!("scope has already been finalized")
            }
        };
    }

    pub(super) fn finish(mut self) -> FrozenIndexVec<FileScopeId, Option<Arc<UseDefMap<'db>>>> {
        self.scopes
            .into_iter()
            .map(|scope| match scope {
                ScopeMap::Leaf => unreachable!("all scopes have been popped"),
                ScopeMap::Building(builder) => Some(self.interner.finish(*builder)),
                ScopeMap::Finished(map) => Some(map),
                ScopeMap::Deferred => None,
            })
            .collect()
    }
}

impl<'db> std::ops::Index<FileScopeId> for UseDefMaps<'db> {
    type Output = UseDefMapBuilder<'db>;

    fn index(&self, scope: FileScopeId) -> &Self::Output {
        match &self.scopes[scope] {
            ScopeMap::Leaf => self.leaf.as_ref().expect("expected a leaf scope"),
            ScopeMap::Building(builder) => builder,
            ScopeMap::Finished(_) | ScopeMap::Deferred => {
                unreachable!("scope has already been finalized")
            }
        }
    }
}

impl std::ops::IndexMut<FileScopeId> for UseDefMaps<'_> {
    fn index_mut(&mut self, scope: FileScopeId) -> &mut Self::Output {
        match &mut self.scopes[scope] {
            ScopeMap::Leaf => self.leaf.as_mut().expect("expected a leaf scope"),
            ScopeMap::Building(builder) => builder,
            ScopeMap::Finished(_) | ScopeMap::Deferred => {
                unreachable!("scope has already been finalized")
            }
        }
    }
}

impl UseDefMapInterner {
    /// Reuses the layout of an earlier stub in this file when the same parameter positions
    /// have annotations. The first occurrence and signatures with duplicate names build
    /// their binding and declaration tables from the individual parameters.
    fn finish<'db>(&mut self, mut builder: UseDefMapBuilder<'db>) -> Arc<UseDefMap<'db>> {
        let Some(parameters) = builder.stub_parameters.take() else {
            return Arc::new(builder.finish(self));
        };
        let shape = StubParameterLayout::key(&parameters);
        if let Some(layout) = shape
            .as_ref()
            .and_then(|shape| self.stub_layouts.get(shape))
        {
            let reachability =
                ScopeReachability::new(builder.range_reachability, builder.reachability);
            return Arc::new(layout.instantiate(parameters, reachability));
        }

        builder.record_stub_parameters(parameters);
        let map = Arc::new(builder.finish(self));
        if let Some(shape) = shape {
            self.stub_layouts.insert(
                shape,
                StubParameterLayout {
                    bindings: Arc::clone(&map.interned_bindings),
                    declarations: Arc::clone(&map.interned_declarations),
                    symbols: map.symbol_states.clone(),
                },
            );
        }
        map
    }

    /// Freeze the table only when it cannot share storage with an earlier scope.
    /// Cache the hash so growing the interner never rehashes the tables.
    fn intern_table<T, B: std::hash::Hash>(
        values: &mut hashbrown::HashTable<(u64, Arc<T>)>,
        builder: B,
        matches: impl Fn(&T, &B) -> bool,
        freeze: impl FnOnce(B) -> T,
    ) -> Arc<T> {
        let hash = FxBuildHasher.hash_one(&builder);
        match values.entry(
            hash,
            |(stored_hash, existing)| *stored_hash == hash && matches(existing, &builder),
            |(stored_hash, _)| *stored_hash,
        ) {
            Entry::Occupied(entry) => Arc::clone(&entry.get().1),
            Entry::Vacant(entry) => {
                let value = Arc::new(freeze(builder));
                entry.insert((hash, Arc::clone(&value)));
                value
            }
        }
    }
}

/// Information about a given range of source code.
#[derive(Debug, Copy, Clone, PartialEq, Eq, get_size2::GetSize)]
struct RangeInfo {
    reachability: ScopedReachabilityConstraintId,
    in_type_checking_block: bool,
}

impl Default for RangeInfo {
    fn default() -> Self {
        Self {
            reachability: ScopedReachabilityConstraintId::ALWAYS_TRUE,
            in_type_checking_block: false,
        }
    }
}

#[derive(Debug, PartialEq, Eq, get_size2::GetSize)]
struct MultiBindingsByUse(ThinVec<(ScopedUseId, Box<[Bindings]>)>);

impl MultiBindingsByUse {
    fn from_map(map: FxHashMap<ScopedUseId, Vec<Bindings>>) -> Self {
        let mut entries = ThinVec::with_capacity(map.len());
        entries.extend(
            map.into_iter()
                .map(|(use_id, bindings)| (use_id, bindings.into_boxed_slice())),
        );
        entries.sort_unstable_by_key(|(use_id, _)| *use_id);
        Self(entries)
    }

    fn get(&self, use_id: ScopedUseId) -> Option<&[Bindings]> {
        self.0
            .binary_search_by_key(&use_id, |(candidate, _)| *candidate)
            .ok()
            .map(|index| self.0[index].1.as_ref())
    }
}

pub enum ApplicableConstraints<'map, 'db> {
    UnboundBinding(NarrowingEvaluator<'map, 'db>),
    ConstrainedBindings(BindingWithConstraintsIterator<'map, 'db>),
}

impl<'db> UseDefMap<'db> {
    pub(super) fn for_stub_parameters(
        parameters: impl IntoIterator<Item = StubParameter<'db>>,
    ) -> Self {
        let mut builder = UseDefMapBuilder::new(ScopeKind::Function);
        builder.record_stub_parameters(parameters);
        builder.finish(&mut UseDefMapInterner::default())
    }

    fn constraint_tables(&self) -> &ConstraintTables<'db> {
        self.constraint_tables
            .as_deref()
            .map_or(&EMPTY_CONSTRAINT_TABLES, |tables| tables)
    }

    fn extra(&self) -> &UseDefMapExtra {
        self.extra
            .as_deref()
            .expect("extra use-def data should have been retained")
    }

    pub fn loop_header(&self, id: LoopHeaderId) -> &LoopHeader {
        &self.extra().loop_headers[id]
    }

    pub fn reachability_constraints(&self) -> &ReachabilityConstraints {
        &self.constraint_tables().reachability_constraints
    }

    pub fn predicates(&self) -> &Predicates<'db> {
        &self.constraint_tables().predicates
    }

    pub fn range_reachability(
        &self,
    ) -> impl Iterator<Item = (TextRange, ScopedReachabilityConstraintId)> + '_ {
        self.reachability
            .ranges
            .iter()
            .map(|(range, info)| (*range, info.reachability))
    }

    /// Returns the constraints on ranges that fully contain `range`, in evaluation order.
    /// If any constraint is false, `range` is unreachable.
    pub fn reachability_constraints_for(
        &self,
        range: TextRange,
    ) -> impl Iterator<Item = ScopedReachabilityConstraintId> + '_ {
        self.reachability
            .ranges_containing(range)
            .map(|info| info.reachability)
    }

    /// The constraint that determines whether control can reach the end of this scope.
    ///
    /// In a function, this determines whether it can implicitly return `None`.
    /// Here `f` can implicitly return `None`, but `g` cannot.
    ///
    /// ```python
    /// def f(cond: bool) -> int | None:
    ///     if cond:
    ///         return 1
    ///
    /// def g() -> int:
    ///     if True:
    ///         return 1
    /// ```
    pub fn end_of_scope_reachability(&self) -> ScopedReachabilityConstraintId {
        self.reachability.end_of_scope
    }

    /// Definitions relevant to usage analysis, including standalone declarations.
    ///
    /// The early declaration part of a combined definition is omitted: its later binding entry
    /// carries the usage information for that definition.
    pub fn definitions_with_usage(
        &self,
    ) -> impl Iterator<Item = (ScopedDefinitionId, Definition<'db>, bool)> + '_ {
        self.all_definitions
            .iter_enumerated()
            .filter_map(|(id, entry)| match entry {
                DefinitionEntry::Unused(definition, _) => Some((id, definition, false)),
                DefinitionEntry::Used(definition, _) => Some((id, definition, true)),
                DefinitionEntry::DeclarationPart(_)
                | DefinitionEntry::Undefined
                | DefinitionEntry::Deleted => None,
            })
    }

    pub fn bindings_at_use(&self, use_id: ScopedUseId) -> BindingWithConstraintsIterator<'_, 'db> {
        let bindings_id = self.extra().bindings_by_use.get(use_id.index());
        self.bindings_iterator(
            &self.interned_bindings[bindings_id],
            BoundnessAnalysis::BasedOnUnboundVisibility,
        )
    }

    /// Return the state before the enclosing `if` chain for a use in its final `elif` condition.
    /// No snapshot is recorded when the chain ends with an `else` branch.
    pub fn if_chain_start_for_use(&self, use_id: ScopedUseId) -> Option<BindingsSnapshotId> {
        self.extra
            .as_deref()?
            .if_chain_start_by_use
            .get(&use_id)
            .copied()
            .map(|id| BindingsSnapshotId(Some(id)))
    }

    /// Returns a snapshot of the bindings that reach `use_id` on the first evaluation of the
    /// `while` condition for `header`. Both IDs must belong to this scope.
    ///
    /// If this loop's header reaches the use, we return a snapshot even when the name is
    /// initially unbound. Otherwise, we return `None` because the bindings at the use already
    /// describe the first read.
    pub fn loop_entry_for_use(
        &self,
        db: &'db dyn Db,
        use_id: ScopedUseId,
        header: LoopHeaderId,
    ) -> Option<BindingsSnapshotId> {
        self.bindings_at_use(use_id).find_map(|binding| {
            if binding.kind == BindingKind::LoopHeader
                && let Some(definition) = binding.binding.definition()
                && let DefinitionKind::LoopHeader(kind) = definition.kind(db)
                && kind.loop_header_id() == header
            {
                // The first test of an inner loop can still see assignments from earlier
                // iterations of an enclosing loop, so only look past this loop's header.
                Some(self.snapshot_before_definition(definition))
            } else {
                None
            }
        })
    }

    pub fn bindings_at_snapshot(
        &self,
        snapshot: BindingsSnapshotId,
    ) -> BindingWithConstraintsIterator<'_, 'db> {
        let bindings = snapshot
            .0
            .map(|id| &self.interned_bindings[id])
            .unwrap_or_else(|| ALWAYS_UNBOUND_BINDINGS.as_slice());
        self.bindings_iterator(bindings, BoundnessAnalysis::BasedOnUnboundVisibility)
    }

    pub fn multi_bindings_at_use(
        &self,
        use_id: ScopedUseId,
    ) -> impl Iterator<Item = BindingWithConstraintsIterator<'_, 'db>> {
        self.extra
            .as_deref()
            .and_then(|extra| extra.multi_bindings_by_use.get(use_id))
            .map(|member_bindings| {
                member_bindings.iter().map(|bindings| {
                    self.bindings_iterator(
                        bindings.as_slice(),
                        BoundnessAnalysis::BasedOnUnboundVisibility,
                    )
                })
            })
            .into_iter()
            .flatten()
    }

    pub fn applicable_constraints(
        &self,
        db: &'db dyn Db,
        constraint_key: ConstraintKey,
        enclosing_scope: FileScopeId,
        expr: PlaceExprRef,
        index: &'db SemanticIndex<'db>,
    ) -> ApplicableConstraints<'_, 'db> {
        match constraint_key {
            ConstraintKey::NarrowingConstraint(constraint) => {
                ApplicableConstraints::UnboundBinding(NarrowingEvaluator {
                    constraint,
                    constraint_tables: self.constraint_tables(),
                })
            }
            ConstraintKey::NestedScope(nested_scope) => {
                let EnclosingSnapshotResult::FoundBindings(bindings) =
                    index.enclosing_snapshot(db, enclosing_scope, expr, nested_scope)
                else {
                    unreachable!(
                        "The result of `SemanticIndex::eager_snapshot` must be `FoundBindings`"
                    )
                };
                ApplicableConstraints::ConstrainedBindings(bindings)
            }
            ConstraintKey::UseId(use_id) => {
                ApplicableConstraints::ConstrainedBindings(self.bindings_at_use(use_id))
            }
            ConstraintKey::Snapshot(snapshot) => {
                ApplicableConstraints::ConstrainedBindings(self.bindings_at_snapshot(snapshot))
            }
        }
    }

    pub fn definition(&self, id: ScopedDefinitionId) -> DefinitionState<'db> {
        self.all_definitions.get(id).state()
    }

    /// Returns whether any predicate in this scope may narrow `place`.
    pub fn may_narrow(&self, place: ScopedPlaceId) -> bool {
        self.constraint_tables()
            .predicate_narrowing_targets
            .contains_place(place)
    }

    pub fn narrowing_evaluator(
        &self,
        constraint: ScopedNarrowingConstraint,
    ) -> NarrowingEvaluator<'_, 'db> {
        NarrowingEvaluator {
            constraint,
            constraint_tables: self.constraint_tables(),
        }
    }

    pub(crate) fn is_range_in_type_checking_block(&self, range: TextRange) -> bool {
        self.reachability
            .ranges
            .iter()
            .take_while(|(entry_range, _)| entry_range.start() <= range.start())
            .any(|&(entry_range, block)| {
                block.in_type_checking_block && entry_range.contains_range(range)
            })
    }

    /// Return `true` if `node` is one of the tests recorded in
    /// [`UseDefMapExtra::boolean_test_roots`].
    ///
    /// See [`super::SemanticIndexBuilder::visit_boolean_test`] for details on what this is used for.
    pub(crate) fn is_boolean_test_root(&self, node: NodeIndex) -> bool {
        self.extra.as_ref().is_some_and(|extra| {
            debug_assert!(
                extra.boolean_test_roots.is_sorted(),
                "`boolean_test_roots` must be in sorted order \
                to use a binary search in `is_boolean_test_root`"
            );
            extra.boolean_test_roots.binary_search(&node).is_ok()
        })
    }

    pub fn end_of_scope_bindings(
        &self,
        place: ScopedPlaceId,
    ) -> BindingWithConstraintsIterator<'_, 'db> {
        match place {
            ScopedPlaceId::Symbol(symbol) => self.end_of_scope_symbol_bindings(symbol),
            ScopedPlaceId::Member(member) => self.end_of_scope_member_bindings(member),
        }
    }

    pub fn end_of_scope_symbol_bindings(
        &self,
        symbol: ScopedSymbolId,
    ) -> BindingWithConstraintsIterator<'_, 'db> {
        let place_state_id = self.symbol_states[symbol].end_of_scope;
        self.bindings_iterator(
            &self.interned_bindings[place_state_id.bindings_id()],
            BoundnessAnalysis::BasedOnUnboundVisibility,
        )
    }

    fn end_of_scope_member_bindings(
        &self,
        member: ScopedMemberId,
    ) -> BindingWithConstraintsIterator<'_, 'db> {
        let place_state_id = self.extra().member_states[member].end_of_scope;
        self.bindings_iterator(
            &self.interned_bindings[place_state_id.bindings_id()],
            BoundnessAnalysis::BasedOnUnboundVisibility,
        )
    }

    pub fn reachable_bindings(
        &self,
        place: ScopedPlaceId,
    ) -> BindingWithConstraintsIterator<'_, 'db> {
        let state = match place {
            ScopedPlaceId::Symbol(symbol) => &self.symbol_states[symbol],
            ScopedPlaceId::Member(member) => &self.extra().member_states[member],
        };
        let bindings = &self.interned_bindings[state.reachable.bindings_id()];
        BindingWithConstraintsIterator {
            initial_unbound: Some(state.initial_reachability),
            ..self.bindings_iterator(bindings, BoundnessAnalysis::AssumeBound)
        }
    }

    pub fn reachable_symbol_bindings(
        &self,
        symbol: ScopedSymbolId,
    ) -> BindingWithConstraintsIterator<'_, 'db> {
        self.reachable_bindings(symbol.into())
    }

    pub fn reachable_member_bindings(
        &self,
        member: ScopedMemberId,
    ) -> BindingWithConstraintsIterator<'_, 'db> {
        self.reachable_bindings(member.into())
    }

    pub(crate) fn enclosing_snapshot(
        &self,
        snapshot_id: ScopedEnclosingSnapshotId,
        nested_laziness: ScopeLaziness,
    ) -> EnclosingSnapshotResult<'_, 'db> {
        let boundness_analysis = if nested_laziness.is_eager() {
            BoundnessAnalysis::BasedOnUnboundVisibility
        } else {
            // TODO: We haven't implemented proper boundness analysis for nonlocal symbols, so we assume the boundness is bound for now.
            BoundnessAnalysis::AssumeBound
        };

        let Some(extra) = self.extra.as_deref() else {
            return EnclosingSnapshotResult::NotFound;
        };

        match extra.enclosing_snapshots.get(snapshot_id) {
            Some(InternedEnclosingSnapshotId::Constraint(constraint)) => {
                EnclosingSnapshotResult::FoundConstraint(*constraint)
            }
            Some(InternedEnclosingSnapshotId::Bindings(bindings_id)) => {
                EnclosingSnapshotResult::FoundBindings(
                    self.bindings_iterator(
                        &self.interned_bindings[*bindings_id],
                        boundness_analysis,
                    ),
                )
            }
            None => EnclosingSnapshotResult::NotFound,
        }
    }

    /// Returns the bindings immediately before this definition, including the implicit unbound
    /// state when the map has no entry for the definition.
    fn snapshot_before_definition(&self, definition: Definition<'db>) -> BindingsSnapshotId {
        BindingsSnapshotId(
            self.definitions_by_definition
                .get(&definition)
                .map(|state| state.bindings),
        )
    }

    pub fn bindings_at_definition(
        &self,
        definition: Definition<'db>,
    ) -> BindingWithConstraintsIterator<'_, 'db> {
        self.bindings_at_snapshot(self.snapshot_before_definition(definition))
    }

    pub fn declarations_at_binding(
        &self,
        binding: Definition<'db>,
    ) -> DeclarationsIterator<'_, 'db> {
        self.declaration_sources_at_binding(binding)
            .unwrap_or_else(|| DeclarationSources {
                map: self,
                live: ALWAYS_UNDECLARED_DECLARATIONS.as_slice(),
            })
            .declarations()
    }

    /// Returns the declarations and imports reaching this binding in its own scope.
    ///
    /// A missing entry means that the place was unbound and undeclared here. Declarations
    /// in other scopes, including annotations inherited from a base class, can still apply.
    pub fn declaration_sources_at_binding(
        &self,
        binding: Definition<'db>,
    ) -> Option<DeclarationSources<'_, 'db>> {
        let definitions = self.definitions_by_definition.get(&binding)?;
        let id = definitions
            .declarations
            .expect("binding definition should have retained declarations");
        Some(DeclarationSources {
            map: self,
            live: &self.interned_declarations[id],
        })
    }

    /// Returns the declarations and imports that reach the end of this scope.
    pub fn end_of_scope_declaration_sources(
        &self,
        place: ScopedPlaceId,
    ) -> DeclarationSources<'_, 'db> {
        let state = match place {
            ScopedPlaceId::Symbol(symbol) => self.symbol_states[symbol].end_of_scope,
            ScopedPlaceId::Member(member) => self.extra().member_states[member].end_of_scope,
        };
        DeclarationSources {
            map: self,
            live: &self.interned_declarations[state.declarations_id()],
        }
    }

    pub fn end_of_scope_declarations(&self, place: ScopedPlaceId) -> DeclarationsIterator<'_, 'db> {
        self.end_of_scope_declaration_sources(place).declarations()
    }

    pub fn end_of_scope_symbol_declarations(
        &self,
        symbol: ScopedSymbolId,
    ) -> DeclarationsIterator<'_, 'db> {
        self.end_of_scope_declarations(symbol.into())
    }

    pub fn reachable_symbol_declarations(
        &self,
        symbol: ScopedSymbolId,
    ) -> DeclarationsIterator<'_, 'db> {
        self.reachable_declarations(symbol.into())
    }

    pub fn reachable_member_declarations(
        &self,
        member: ScopedMemberId,
    ) -> DeclarationsIterator<'_, 'db> {
        self.reachable_declarations(member.into())
    }

    pub fn reachable_declarations(&self, place: ScopedPlaceId) -> DeclarationsIterator<'_, 'db> {
        let state = match place {
            ScopedPlaceId::Symbol(symbol) => &self.symbol_states[symbol],
            ScopedPlaceId::Member(member) => &self.extra().member_states[member],
        };
        let declarations = &self.interned_declarations[state.reachable.declarations_id()];
        DeclarationsIterator {
            initial_undeclared: Some(state.initial_reachability),
            ..self.declarations_iterator(declarations, BoundnessAnalysis::AssumeBound)
        }
    }

    /// Imports that may contribute a `Final` qualifier at the end of the scope.
    pub fn end_of_scope_imported_final_candidates(
        &self,
        place: ScopedPlaceId,
    ) -> ImportedFinalCandidatesIterator<'_, 'db> {
        self.end_of_scope_declaration_sources(place)
            .imported_final_candidates()
    }

    /// Imports that may contribute a `Final` qualifier anywhere in the scope.
    pub fn reachable_imported_final_candidates(
        &self,
        place: ScopedPlaceId,
    ) -> ImportedFinalCandidatesIterator<'_, 'db> {
        let place_state_id = match place {
            ScopedPlaceId::Symbol(symbol) => self.symbol_states[symbol].reachable,
            ScopedPlaceId::Member(member) => self.extra().member_states[member].reachable,
        };
        self.imported_final_candidates_iterator(
            &self.interned_declarations[place_state_id.declarations_id()],
        )
    }

    pub fn all_end_of_scope_symbol_declarations<'map>(
        &'map self,
    ) -> impl Iterator<Item = (ScopedSymbolId, DeclarationsIterator<'map, 'db>)> + 'map {
        self.symbol_states
            .indices()
            .map(|symbol_id| (symbol_id, self.end_of_scope_symbol_declarations(symbol_id)))
    }

    pub fn all_end_of_scope_symbol_bindings<'map>(
        &'map self,
    ) -> impl Iterator<Item = (ScopedSymbolId, BindingWithConstraintsIterator<'map, 'db>)> + 'map
    {
        self.symbol_states
            .indices()
            .map(|symbol_id| (symbol_id, self.end_of_scope_symbol_bindings(symbol_id)))
    }

    pub fn all_reachable_symbols<'map>(
        &'map self,
    ) -> impl Iterator<
        Item = (
            ScopedSymbolId,
            DeclarationsIterator<'map, 'db>,
            BindingWithConstraintsIterator<'map, 'db>,
        ),
    > + 'map {
        self.symbol_states.indices().map(|symbol_id| {
            (
                symbol_id,
                self.reachable_symbol_declarations(symbol_id),
                self.reachable_symbol_bindings(symbol_id),
            )
        })
    }

    fn bindings_iterator<'map>(
        &'map self,
        bindings: &'map [LiveBinding],
        boundness_analysis: BoundnessAnalysis,
    ) -> BindingWithConstraintsIterator<'map, 'db> {
        BindingWithConstraintsIterator {
            all_definitions: &self.all_definitions,
            constraint_tables: self.constraint_tables(),
            boundness_analysis,
            initial_unbound: None,
            inner: bindings.iter(),
        }
    }

    fn declarations_iterator<'map>(
        &'map self,
        declarations: &'map [LiveDeclaration],
        boundness_analysis: BoundnessAnalysis,
    ) -> DeclarationsIterator<'map, 'db> {
        DeclarationsIterator {
            all_definitions: &self.all_definitions,
            constraint_tables: self.constraint_tables(),
            boundness_analysis,
            initial_undeclared: None,
            inner: declarations.iter(),
        }
    }

    fn imported_final_candidates_iterator<'map>(
        &'map self,
        declarations: &'map [LiveDeclaration],
    ) -> ImportedFinalCandidatesIterator<'map, 'db> {
        ImportedFinalCandidatesIterator {
            all_definitions: &self.all_definitions,
            constraint_tables: self.constraint_tables(),
            inner: declarations.iter(),
        }
    }
}

/// Uniquely identifies a snapshot of an enclosing scope place state that can be used to resolve a
/// reference in a nested scope.
///
/// An eager scope has its entire body executed immediately at the location where it is defined.
/// For any free references in the nested scope, we use the bindings that are visible at the point
/// where the nested scope is defined, instead of using the public type of the place.
///
/// There is a unique ID for each distinct [`EnclosingSnapshotKey`] in the file.
#[newtype_index]
#[derive(get_size2::GetSize)]
pub(crate) struct ScopedEnclosingSnapshotId;

#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd, get_size2::GetSize)]
pub(crate) struct EnclosingSnapshotKey {
    /// The enclosing scope containing the bindings
    pub(crate) enclosing_scope: FileScopeId,
    /// The referenced place (in the enclosing scope)
    pub(crate) enclosing_place: ScopedPlaceId,
    /// The nested scope containing the reference
    pub(crate) nested_scope: FileScopeId,
    /// Laziness of the nested scope (technically redundant, but convenient to have here)
    pub(crate) nested_laziness: ScopeLaziness,
}

/// Snapshots of enclosing scope place states for resolving a reference in a nested scope.
/// If the nested scope is eager, the snapshot is simply recorded and used as is.
/// If it is lazy, every time the outer symbol is reassigned, the snapshot is updated to add the
/// new binding.
type EnclosingSnapshots = IndexVec<ScopedEnclosingSnapshotId, EnclosingSnapshot>;

#[derive(Clone, Debug)]
pub struct BindingWithConstraintsIterator<'map, 'db> {
    all_definitions: &'map RetainedDefinitions<'db>,
    constraint_tables: &'map ConstraintTables<'db>,
    boundness_analysis: BoundnessAnalysis,
    initial_unbound: Option<ScopedReachabilityConstraintId>,
    inner: LiveBindingsIterator<'map>,
}

impl<'map, 'db> BindingWithConstraintsIterator<'map, 'db> {
    /// Whether every remaining binding is implicit and unbound. The optional
    /// initial unbound entry always qualifies, so only the live bindings matter.
    #[inline]
    pub fn is_unbound(&self) -> bool {
        match self.inner.as_slice() {
            [] => true,
            [binding] => binding.binding().is_unbound(),
            _ => false,
        }
    }

    /// Returns the only remaining binding if there is exactly one.
    pub fn as_single(&self) -> Option<BindingWithConstraints<'map, 'db>> {
        let len = self.inner.len() + usize::from(self.initial_unbound.is_some());
        if len == 1 { self.clone().next() } else { None }
    }

    /// Returns the sole definition if it has no reachability or narrowing constraints
    /// and needs no special handling during lookup.
    pub fn single_unconstrained_binding(&self) -> Option<Definition<'db>> {
        let row = self.as_single()?;
        if row.reachability_constraint != ScopedReachabilityConstraintId::ALWAYS_TRUE
            || row.narrowing_constraint.constraint() != ScopedNarrowingConstraint::ALWAYS_TRUE
        {
            return None;
        }

        let definition = row.binding.definition()?;
        (row.kind == BindingKind::Default).then_some(definition)
    }

    pub const fn predicates(&self) -> &'map Predicates<'db> {
        &self.constraint_tables.predicates
    }

    pub const fn reachability_constraints(&self) -> &'map ReachabilityConstraints {
        &self.constraint_tables.reachability_constraints
    }

    pub const fn boundness_analysis(&self) -> BoundnessAnalysis {
        self.boundness_analysis
    }
}

impl<'map, 'db> Iterator for BindingWithConstraintsIterator<'map, 'db> {
    type Item = BindingWithConstraints<'map, 'db>;

    fn next(&mut self) -> Option<Self::Item> {
        if let Some(reachability_constraint) = self.initial_unbound.take() {
            return Some(BindingWithConstraints {
                binding: DefinitionState::Undefined,
                binding_order: ScopedDefinitionId::UNBOUND,
                kind: BindingKind::Default,
                narrowing_constraint: NarrowingEvaluator {
                    constraint: ScopedNarrowingConstraint::ALWAYS_TRUE,
                    constraint_tables: self.constraint_tables,
                },
                reachability_constraint,
            });
        }

        self.inner.next().map(|live_binding| {
            let entry = self.all_definitions.get(live_binding.binding());
            BindingWithConstraints {
                binding: entry.state(),
                kind: entry.binding_kind(),
                binding_order: live_binding.binding(),
                narrowing_constraint: NarrowingEvaluator {
                    constraint: live_binding.narrowing_constraint(),
                    constraint_tables: self.constraint_tables,
                },
                reachability_constraint: live_binding.reachability_constraint(),
            }
        })
    }
}

impl std::iter::FusedIterator for BindingWithConstraintsIterator<'_, '_> {}

pub struct BindingWithConstraints<'map, 'db> {
    pub binding: DefinitionState<'db>,
    /// Stable binding order within the containing scope.
    pub binding_order: ScopedDefinitionId,
    pub kind: BindingKind,
    pub narrowing_constraint: NarrowingEvaluator<'map, 'db>,
    pub reachability_constraint: ScopedReachabilityConstraintId,
}

pub struct NarrowingEvaluator<'map, 'db> {
    constraint: ScopedNarrowingConstraint,
    constraint_tables: &'map ConstraintTables<'db>,
}

impl<'map, 'db> NarrowingEvaluator<'map, 'db> {
    pub fn constraint(&self) -> ScopedNarrowingConstraint {
        self.constraint
    }

    pub fn predicates(&self) -> &'map Predicates<'db> {
        &self.constraint_tables.predicates
    }

    pub fn predicate_narrowing_targets(&self) -> &'map PredicateNarrowingTargets {
        &self.constraint_tables.predicate_narrowing_targets
    }

    pub fn narrowing_constraints(&self) -> &'map NarrowingConstraints {
        &self.constraint_tables.narrowing_constraints
    }
}

/// Declarations and imports live at the same point in control flow.
///
/// An import can contribute a qualifier without declaring a type. Each iterator reads
/// the same history independently, so consuming one never skips entries in the other.
#[derive(Clone, Copy)]
pub struct DeclarationSources<'map, 'db> {
    map: &'map UseDefMap<'db>,
    live: &'map [LiveDeclaration],
}

impl<'map, 'db> DeclarationSources<'map, 'db> {
    pub fn declarations(self) -> DeclarationsIterator<'map, 'db> {
        self.map
            .declarations_iterator(self.live, BoundnessAnalysis::BasedOnUnboundVisibility)
    }

    pub fn imported_final_candidates(self) -> ImportedFinalCandidatesIterator<'map, 'db> {
        self.map.imported_final_candidates_iterator(self.live)
    }
}

#[derive(Clone)]
pub struct DeclarationsIterator<'map, 'db> {
    all_definitions: &'map RetainedDefinitions<'db>,
    constraint_tables: &'map ConstraintTables<'db>,
    boundness_analysis: BoundnessAnalysis,
    initial_undeclared: Option<ScopedReachabilityConstraintId>,
    inner: LiveDeclarationsIterator<'map>,
}

impl<'map, 'db> DeclarationsIterator<'map, 'db> {
    pub const fn predicates(&self) -> &'map Predicates<'db> {
        &self.constraint_tables.predicates
    }

    pub const fn reachability_constraints(&self) -> &'map ReachabilityConstraints {
        &self.constraint_tables.reachability_constraints
    }

    pub const fn boundness_analysis(&self) -> BoundnessAnalysis {
        self.boundness_analysis
    }
}

#[derive(Debug, Clone)]
pub struct DeclarationWithConstraint<'db> {
    pub declaration: DefinitionState<'db>,
    /// Stable declaration order within the containing scope.
    pub declaration_order: ScopedDefinitionId,
    pub reachability_constraint: ScopedReachabilityConstraintId,
}

impl<'db> Iterator for DeclarationsIterator<'_, 'db> {
    type Item = DeclarationWithConstraint<'db>;

    fn next(&mut self) -> Option<Self::Item> {
        if let Some(reachability_constraint) = self.initial_undeclared.take() {
            return Some(DeclarationWithConstraint {
                declaration: DefinitionState::Undefined,
                declaration_order: ScopedDefinitionId::UNBOUND,
                reachability_constraint,
            });
        }

        self.inner
            .find(|declaration| !declaration.is_imported_qualifier())
            .map(|declaration| DeclarationWithConstraint {
                declaration: self.all_definitions.get(declaration.declaration()).state(),
                declaration_order: declaration.declaration(),
                reachability_constraint: declaration.reachability_constraint,
            })
    }
}

impl std::iter::FusedIterator for DeclarationsIterator<'_, '_> {}

/// A member or wildcard import whose source may carry a `Final` qualifier.
#[derive(Debug, Clone, Copy)]
pub struct ImportedFinalCandidate<'db> {
    pub definition: Definition<'db>,
    pub reachability_constraint: ScopedReachabilityConstraintId,
}

/// Imports whose source qualifiers can affect a place at a particular point in control flow.
///
/// Unlike declaration iterators, this iterator never includes an undeclared sentinel.
#[derive(Clone)]
pub struct ImportedFinalCandidatesIterator<'map, 'db> {
    all_definitions: &'map RetainedDefinitions<'db>,
    constraint_tables: &'map ConstraintTables<'db>,
    inner: LiveDeclarationsIterator<'map>,
}

impl<'map, 'db> ImportedFinalCandidatesIterator<'map, 'db> {
    pub const fn predicates(&self) -> &'map Predicates<'db> {
        &self.constraint_tables.predicates
    }

    pub const fn reachability_constraints(&self) -> &'map ReachabilityConstraints {
        &self.constraint_tables.reachability_constraints
    }
}

impl<'db> Iterator for ImportedFinalCandidatesIterator<'_, 'db> {
    type Item = ImportedFinalCandidate<'db>;

    fn next(&mut self) -> Option<Self::Item> {
        self.inner.find_map(|declaration| {
            if declaration.is_imported_qualifier()
                && let Some(definition) = self
                    .all_definitions
                    .get(declaration.declaration())
                    .state()
                    .definition()
            {
                Some(ImportedFinalCandidate {
                    definition,
                    reachability_constraint: declaration.reachability_constraint,
                })
            } else {
                None
            }
        })
    }
}

impl std::iter::FusedIterator for ImportedFinalCandidatesIterator<'_, '_> {}

#[derive(Clone, Debug, PartialEq, Eq, Hash, get_size2::GetSize)]
struct ReachableDefinitions {
    /// Reachability when the place was first encountered. Reachable histories always retain this
    /// initial unbound/undeclared state. End-of-scope histories can discard it when a later
    /// definition shadows it. Keeping it separate lets the remaining definitions share storage.
    initial_reachability: ScopedReachabilityConstraintId,
    bindings: Bindings,
    declarations: Declarations,
}

impl ReachableDefinitions {
    fn new(initial_reachability: ScopedReachabilityConstraintId) -> Self {
        Self {
            initial_reachability,
            bindings: Bindings::default(),
            declarations: Declarations::default(),
        }
    }
}

/// A snapshot of the definitions and constraints state at a particular point in control flow.
#[derive(Clone, Debug)]
pub(super) struct FlowSnapshot {
    symbol_states: IndexVec<ScopedSymbolId, PendingPlaceState>,
    member_states: IndexVec<ScopedMemberId, PendingPlaceState>,
    reachability: ScopedReachabilityConstraintId,
    checkpoint_flow: ScopedReachabilityConstraintId,
    checkpoint_state: ExceptionCheckpointSnapshot,
    pending_reachability: PendingReachabilityId,
}

impl FlowSnapshot {
    pub(super) fn is_always_unreachable(&self) -> bool {
        self.reachability == ScopedReachabilityConstraintId::ALWAYS_FALSE
    }
}

/// Identifies a node in the tree of pending reachability constraints.
#[newtype_index]
struct PendingReachabilityId;

/// How control flow continues from a node in the pending constraint tree.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum PendingNodeKind {
    Linear,
    /// Restoring a snapshot here lets another path start at this node.
    Fork,
}

/// Narrowing from the node that stores this prefix through `fork`, starting at `input`.
#[derive(Clone, Copy, Debug)]
struct NarrowingPrefix {
    fork: PendingReachabilityId,
    input: ScopedNarrowingConstraint,
    constraint: ScopedNarrowingConstraint,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum PendingNarrowing {
    Constraint(ScopedNarrowingConstraint),
    /// Tips of two paths that start at this node's parent.
    Join(PendingReachabilityId, PendingReachabilityId),
}

impl PendingNarrowing {
    const ALWAYS_TRUE: Self = Self::Constraint(ScopedNarrowingConstraint::ALWAYS_TRUE);
}

#[derive(Debug)]
struct PendingReachabilityConstraint {
    parent: PendingReachabilityId,
    kind: PendingNodeKind,
    narrowing_prefix: Option<NarrowingPrefix>,
    reachability_constraint: ScopedReachabilityConstraintId,
    narrowing_constraint: PendingNarrowing,
    scope_reachability: ScopedReachabilityConstraintId,
    /// Gates through the last merge are visible even to reads of unchanged places.
    last_join: PendingReachabilityId,
}

/// An append-only tree of scope-wide reachability constraints and narrowing gates.
///
/// Each [`PendingPlaceState`] remembers the last node applied for each constraint kind, so
/// snapshots can share place states and defer applying subsequent constraints until needed.
#[derive(Debug)]
struct PendingReachability {
    /// Bindings with the same narrowing constraint at a fork share the result of its join.
    join_cache:
        FxHashMap<(PendingReachabilityId, ScopedNarrowingConstraint), ScopedNarrowingConstraint>,
    constraints: IndexVec<PendingReachabilityId, PendingReachabilityConstraint>,
    current: PendingReachabilityId,
}

impl Default for PendingReachability {
    fn default() -> Self {
        let mut constraints = IndexVec::new();
        let root = constraints.next_index();
        constraints.push(PendingReachabilityConstraint {
            parent: root,
            kind: PendingNodeKind::Linear,
            narrowing_prefix: None,
            reachability_constraint: ScopedReachabilityConstraintId::ALWAYS_TRUE,
            narrowing_constraint: PendingNarrowing::ALWAYS_TRUE,
            scope_reachability: ScopedReachabilityConstraintId::ALWAYS_TRUE,
            last_join: root,
        });
        Self {
            constraints,
            join_cache: FxHashMap::default(),
            current: root,
        }
    }
}

impl PendingReachability {
    fn restore(&mut self, cursor: PendingReachabilityId) {
        self.current = cursor;
        self.constraints[cursor].kind = PendingNodeKind::Fork;
    }

    fn push(
        &mut self,
        reachability_constraint: ScopedReachabilityConstraintId,
        narrowing_constraint: ScopedNarrowingConstraint,
        scope_reachability: ScopedReachabilityConstraintId,
    ) {
        let parent = &self.constraints[self.current];
        self.current = self.constraints.push(PendingReachabilityConstraint {
            parent: self.current,
            kind: PendingNodeKind::Linear,
            narrowing_prefix: None,
            reachability_constraint,
            narrowing_constraint: PendingNarrowing::Constraint(narrowing_constraint),
            scope_reachability,
            last_join: parent.last_join,
        });
    }

    /// Applies both constraint kinds between the place's last materialized nodes and `target`.
    ///
    /// The place's node must be an ancestor of `target`. After materialization, the place is
    /// uniquely owned for mutation and records `target` as its last applied node.
    fn materialize<'a>(
        &mut self,
        pending: &'a mut PendingPlaceState,
        target: PendingReachabilityId,
        narrowing_constraints: &mut NarrowingConstraintsBuilder,
        reachability_constraints: &mut ReachabilityConstraintsBuilder,
    ) -> &'a mut PlaceState {
        self.materialize_reachability(pending, target, reachability_constraints);
        self.materialize_narrowing(pending, target, narrowing_constraints);

        Rc::make_mut(&mut pending.state)
    }

    fn materialize_narrowing(
        &mut self,
        pending: &mut PendingPlaceState,
        target: PendingReachabilityId,
        narrowing_constraints: &mut NarrowingConstraintsBuilder,
    ) {
        if pending.narrowing != target {
            let mut unapplied = SmallVec::<[PendingReachabilityId; 4]>::new();
            let mut current = target;
            while current != pending.narrowing {
                let event = &self.constraints[current];
                if event.narrowing_constraint != PendingNarrowing::ALWAYS_TRUE {
                    unapplied.push(current);
                }
                assert_ne!(
                    current, event.parent,
                    "pending narrowing must be an ancestor"
                );
                current = event.parent;
            }

            if !unapplied.is_empty() {
                let state = Rc::make_mut(&mut pending.state);
                for constraint in unapplied.into_iter().rev() {
                    match self.constraints[constraint].narrowing_constraint {
                        PendingNarrowing::Constraint(gate) => {
                            state.record_narrowing_constraint(narrowing_constraints, gate);
                        }
                        PendingNarrowing::Join(..) => state.map_narrowing_constraints(|prefix| {
                            self.apply_join(constraint, prefix, narrowing_constraints)
                        }),
                    }
                }
            }
            pending.narrowing = target;
        }
    }

    fn materialize_reachability(
        &self,
        pending: &mut PendingPlaceState,
        target: PendingReachabilityId,
        reachability_constraints: &mut ReachabilityConstraintsBuilder,
    ) {
        if pending.reachability == target {
            return;
        }

        let state = Rc::make_mut(&mut pending.state);
        let previous = pending.reachability;
        pending.reachability = target;
        let target_event = &self.constraints[target];
        // At each step the scope and a place with the same reachability follow
        // the same path, including across merges.
        if state.try_replace_reachability(
            self.constraints[previous].scope_reachability,
            target_event.scope_reachability,
        ) {
            return;
        }

        let mut unapplied = SmallVec::<[ScopedReachabilityConstraintId; 4]>::new();
        let mut current = target;
        while current != previous {
            let event = &self.constraints[current];
            if event.reachability_constraint != ScopedReachabilityConstraintId::ALWAYS_TRUE {
                unapplied.push(event.reachability_constraint);
            }
            assert_ne!(
                current, event.parent,
                "pending reachability must be an ancestor"
            );
            current = event.parent;
        }
        for constraint in unapplied.into_iter().rev() {
            state.record_reachability_constraint(reachability_constraints, constraint);
        }
    }

    /// Returns the materialized place state for immutable access.
    ///
    /// Call this instead of [`Self::materialize`] when the state will only be read. If the pending
    /// constraints are already materialized, this preserves the shared [`Rc`] instead of making
    /// the state uniquely owned.
    fn materialize_ref<'a>(
        &mut self,
        pending: &'a mut PendingPlaceState,
        target: PendingReachabilityId,
        narrowing_constraints: &mut NarrowingConstraintsBuilder,
        reachability_constraints: &mut ReachabilityConstraintsBuilder,
    ) -> &'a PlaceState {
        if pending.reachability != target || pending.narrowing != target {
            self.materialize(
                pending,
                target,
                narrowing_constraints,
                reachability_constraints,
            );
        }
        &pending.state
    }

    /// Returns the place state needed to resolve a use.
    ///
    /// Materialize narrowing through the last merge, but leave subsequent gates pending
    /// until the next place change or merge.
    fn materialize_ref_at_use<'a>(
        &mut self,
        pending: &'a mut PendingPlaceState,
        target: PendingReachabilityId,
        narrowing_constraints: &mut NarrowingConstraintsBuilder,
        reachability_constraints: &mut ReachabilityConstraintsBuilder,
    ) -> &'a PlaceState {
        self.materialize_reachability(pending, target, reachability_constraints);
        let joined = self.constraints[target].last_join;
        if pending.narrowing.index() < joined.index() {
            self.materialize_narrowing(pending, joined, narrowing_constraints);
        }
        &pending.state
    }

    /// Remember the result so a later fork on the same path can extend it.
    fn narrowing_at_fork(
        &mut self,
        start: PendingReachabilityId,
        fork: PendingReachabilityId,
        input: ScopedNarrowingConstraint,
        narrowing: &mut NarrowingConstraintsBuilder,
    ) -> ScopedNarrowingConstraint {
        let constraint = self.apply_narrowing_between(start, fork, input, narrowing);
        let prefix = &mut self.constraints[start].narrowing_prefix;
        // Many bindings can share the unconstrained prefix. If narrowed and
        // unconstrained bindings alternate, evicting it repeats the walk at every fork.
        if input == ScopedNarrowingConstraint::ALWAYS_TRUE
            || prefix.is_none_or(|cached| cached.input != ScopedNarrowingConstraint::ALWAYS_TRUE)
        {
            *prefix = Some(NarrowingPrefix {
                fork,
                input,
                constraint,
            });
        }
        constraint
    }

    /// Applies the narrowing gates after `ancestor` through `target` to `input`.
    ///
    /// `ancestor` must be an ancestor of `target`.
    fn apply_narrowing_between(
        &mut self,
        ancestor: PendingReachabilityId,
        target: PendingReachabilityId,
        input: ScopedNarrowingConstraint,
        narrowing_constraints: &mut NarrowingConstraintsBuilder,
    ) -> ScopedNarrowingConstraint {
        let mut unapplied = SmallVec::<[PendingReachabilityId; 4]>::new();
        let mut current = target;
        let mut constraint = input;
        let prefix = self.constraints[ancestor]
            .narrowing_prefix
            .filter(|prefix| prefix.input == input);
        while current != ancestor {
            // The previous fork need not be on this path. Only reuse its
            // conjunction if the walk actually reaches it.
            if let Some(prefix) = prefix
                && current == prefix.fork
            {
                constraint = prefix.constraint;
                break;
            }
            let event = &self.constraints[current];
            if event.narrowing_constraint != PendingNarrowing::ALWAYS_TRUE {
                unapplied.push(current);
            }
            assert_ne!(
                current, event.parent,
                "pending narrowing must be an ancestor"
            );
            current = event.parent;
        }

        for pending in unapplied.into_iter().rev() {
            constraint = match self.constraints[pending].narrowing_constraint {
                PendingNarrowing::Constraint(gate) => {
                    narrowing_constraints.add_and_constraint(constraint, gate)
                }
                PendingNarrowing::Join(..) => {
                    self.apply_join(pending, constraint, narrowing_constraints)
                }
            };
        }
        constraint
    }

    /// Narrows along both paths starting from the same prefix before taking their union.
    ///
    /// A flat `if`/`elif` chain can produce deeply nested joins, so use an explicit stack.
    fn apply_join(
        &mut self,
        join: PendingReachabilityId,
        prefix: ScopedNarrowingConstraint,
        constraints: &mut NarrowingConstraintsBuilder,
    ) -> ScopedNarrowingConstraint {
        enum Step {
            Apply(PendingReachabilityId),
            Right {
                join: PendingReachabilityId,
                tip: PendingReachabilityId,
                input: ScopedNarrowingConstraint,
            },
            Merge {
                join: PendingReachabilityId,
                input: ScopedNarrowingConstraint,
                left: ScopedNarrowingConstraint,
            },
        }

        if let Some(&result) = self.join_cache.get(&(join, prefix)) {
            return result;
        }

        let mut steps = SmallVec::<[Step; 8]>::new();
        steps.push(Step::Apply(join));
        // Each Right step saves the input while we evaluate the left path.
        // Each Merge step saves that result while we evaluate the right path.
        let mut value = prefix;
        while let Some(step) = steps.pop() {
            let (fork, mut tip) = match step {
                Step::Apply(id) => {
                    let node = &self.constraints[id];
                    match node.narrowing_constraint {
                        PendingNarrowing::Constraint(gate) => {
                            value = constraints.add_and_constraint(value, gate);
                            continue;
                        }
                        PendingNarrowing::Join(left, right) => {
                            if let Some(&result) = self.join_cache.get(&(id, value)) {
                                value = result;
                                continue;
                            }
                            steps.push(Step::Right {
                                join: id,
                                tip: right,
                                input: value,
                            });
                            (node.parent, left)
                        }
                    }
                }
                Step::Right { join, tip, input } => {
                    steps.push(Step::Merge {
                        join,
                        input,
                        left: value,
                    });
                    value = input;
                    (self.constraints[join].parent, tip)
                }
                Step::Merge { join, input, left } => {
                    value = constraints.add_or_constraint(left, value);
                    self.join_cache.insert((join, input), value);
                    continue;
                }
            };
            // Push gates backwards so they apply in source order.
            while tip != fork {
                let node = &self.constraints[tip];
                if node.narrowing_constraint != PendingNarrowing::ALWAYS_TRUE {
                    steps.push(Step::Apply(tip));
                }
                tip = node.parent;
            }
        }
        value
    }

    /// Returns the lowest common ancestor and whether either path applies narrowing after it.
    fn common_ancestor(
        &self,
        mut left: PendingReachabilityId,
        mut right: PendingReachabilityId,
    ) -> (PendingReachabilityId, bool) {
        let mut has_narrowing = false;
        while left != right {
            let cursor = if left.index() > right.index() {
                &mut left
            } else {
                &mut right
            };
            let event = &self.constraints[*cursor];
            has_narrowing |= event.narrowing_constraint != PendingNarrowing::ALWAYS_TRUE;
            *cursor = event.parent;
        }
        (left, has_narrowing)
    }
}

/// A copy-on-write place state and the last reachability node materialized into it.
#[derive(Clone, Debug)]
struct PendingPlaceState {
    state: Rc<PlaceState>,
    reachability: PendingReachabilityId,
    narrowing: PendingReachabilityId,
}

impl From<&PendingPlaceState> for PendingPlaceState {
    fn from(state: &PendingPlaceState) -> Self {
        state.clone()
    }
}

impl PendingPlaceState {
    fn new(state: PlaceState, reachability: PendingReachabilityId) -> Self {
        Self {
            state: Rc::new(state),
            reachability,
            narrowing: reachability,
        }
    }

    /// Whether both paths share the same state and pending constraints.
    fn shares_state_with(&self, other: &Self) -> bool {
        self.reachability == other.reachability
            && self.narrowing == other.narrowing
            && Rc::ptr_eq(&self.state, &other.state)
    }

    /// Start accumulating new constraints at the join after an eager merge.
    fn resume_at(&mut self, joined: PendingReachabilityId) {
        self.reachability = joined;
        self.narrowing = joined;
    }
}

fn pending_place_state_mut<'a>(
    place: ScopedPlaceId,
    symbol_states: &'a mut IndexVec<ScopedSymbolId, PendingPlaceState>,
    member_states: &'a mut IndexVec<ScopedMemberId, PendingPlaceState>,
) -> &'a mut PendingPlaceState {
    match place {
        ScopedPlaceId::Symbol(symbol) => &mut symbol_states[symbol],
        ScopedPlaceId::Member(member) => &mut member_states[member],
    }
}

/// The path of an incoming branch, shared by all symbol and member merges.
#[derive(Clone, Copy)]
struct PendingBranch {
    reachability: ScopedReachabilityConstraintId,
    /// A fresh predicate that selects the incoming branch, if the join can be undone.
    alternative: Option<ScopedPredicateId>,
    tip: PendingReachabilityId,
    joined: PendingReachabilityId,
    last_fork: PendingReachabilityId,
}

impl PendingReachability {
    /// Creates the pending path after a merge and locates the last fork of the incoming path.
    fn branch_to_merge(
        &mut self,
        snapshot: &FlowSnapshot,
        alternative: Option<ScopedPredicateId>,
        scope_reachability: ScopedReachabilityConstraintId,
        narrowing: &mut NarrowingConstraintsBuilder,
    ) -> PendingBranch {
        let tip = snapshot.pending_reachability;
        let (common_ancestor, has_narrowing) = self.common_ancestor(self.current, tip);
        let mut last_fork = tip;
        while last_fork != common_ancestor
            && self.constraints[last_fork].kind != PendingNodeKind::Fork
        {
            last_fork = self.constraints[last_fork].parent;
        }
        // Keep the common prefix shared. Changed places are merged eagerly and resume
        // at the join. Unchanged places apply the prefix and the joined gates on demand.
        let joined = if self.current == tip {
            tip
        } else {
            let narrowing_constraint = if !has_narrowing
                || common_ancestor == self.current
                || common_ancestor == tip
            {
                PendingNarrowing::ALWAYS_TRUE
            } else if self.constraints[self.current].last_join != self.constraints[tip].last_join {
                // At least one path crosses a merge after the fork. Eager narrowing
                // would have applied the binding's prefix there, giving us
                // (prefix & left) | (prefix & right). Simplifying left | right first
                // can remove a test of a Never value, even though neither outcome
                // of that test is possible.
                PendingNarrowing::Join(self.current, tip)
            } else {
                let current = self.apply_narrowing_between(
                    common_ancestor,
                    self.current,
                    ScopedNarrowingConstraint::ALWAYS_TRUE,
                    narrowing,
                );
                let incoming = self.apply_narrowing_between(
                    common_ancestor,
                    tip,
                    ScopedNarrowingConstraint::ALWAYS_TRUE,
                    narrowing,
                );
                PendingNarrowing::Constraint(narrowing.add_or_constraint(current, incoming))
            };
            let parent = &self.constraints[common_ancestor];
            // Every binding and declaration reaching the fork already requires the
            // common prefix. The merged scope therefore supplies the remaining guard
            // without rebuilding either path relative to the fork.
            let reachability_constraint = if scope_reachability == parent.scope_reachability {
                ScopedReachabilityConstraintId::ALWAYS_TRUE
            } else {
                scope_reachability
            };
            // Keep a distinct last_join even when both constraints cancel. An outer
            // merge still needs to know that this path went through a merge.
            self.constraints.push(PendingReachabilityConstraint {
                parent: common_ancestor,
                kind: PendingNodeKind::Linear,
                narrowing_prefix: None,
                reachability_constraint,
                narrowing_constraint,
                scope_reachability,
                last_join: self.constraints.next_index(),
            })
        };
        PendingBranch {
            reachability: snapshot.reachability,
            alternative,
            tip,
            joined,
            last_fork,
        }
    }

    /// Materializes a place on the incoming branch, reusing narrowing up to its last fork.
    ///
    /// In a short-circuit expression, a place narrowed by one operand can reach many
    /// later forks with that same initial constraint. Extend its previous result instead
    /// of walking back to that operand for every fork.
    fn materialize_branch<'a>(
        &mut self,
        pending: &'a mut PendingPlaceState,
        branch: PendingBranch,
        narrowing_constraints: &mut NarrowingConstraintsBuilder,
        reachability_constraints: &mut ReachabilityConstraintsBuilder,
    ) -> &'a PlaceState {
        let start = pending.narrowing;
        let fork = branch.last_fork;
        let bindings = pending.state.bindings().as_slice();
        // Both cursors lie on the path to the tip, so their indices give their order.
        if start.index() < fork.index()
            && let Some((first, rest)) = bindings.split_first()
            && rest
                .iter()
                .all(|binding| binding.narrowing_constraint() == first.narrowing_constraint())
        {
            let constraint = self.narrowing_at_fork(
                start,
                fork,
                first.narrowing_constraint(),
                narrowing_constraints,
            );
            Rc::make_mut(&mut pending.state).map_narrowing_constraints(|_| constraint);
            pending.narrowing = fork;
        }
        self.materialize_ref(
            pending,
            branch.tip,
            narrowing_constraints,
            reachability_constraints,
        )
    }

    /// Merges an alternative branch's place states into the current control-flow path.
    ///
    /// Shared states can stay pending. For other places, merge the incoming bindings and
    /// declarations unless an earlier exception checkpoint already covers them. A place
    /// absent from the incoming branch is undefined on that path.
    fn merge_place_states<I: Idx, P: Borrow<PendingPlaceState> + Into<PendingPlaceState>>(
        &mut self,
        current_states: &mut IndexVec<I, PendingPlaceState>,
        branch_states: impl Borrow<IndexVec<I, PendingPlaceState>> + IntoIterator<Item = P>,
        covered: Option<&BitSlice>,
        branch: PendingBranch,
        narrowing_constraints: &mut NarrowingConstraintsBuilder,
        reachability_constraints: &mut ReachabilityConstraintsBuilder,
    ) {
        let mut last_singleton_merge = None;
        // Joining different tips creates a node newer than every checkpoint. If the
        // join still has the incoming tip, all earlier checkpoints had that tip too.
        // A covered place either still shares its state or was already merged at this
        // tip, so there are no new gates to apply. If either arena fills, resume
        // visiting every place, including places missing from the incoming branch.
        //
        // Search the mask only when we can skip most of the table. An owning
        // iterator still has to visit each skipped state to drop it.
        let mut remaining = covered.filter(|mask| {
            !std::mem::needs_drop::<P>()
                && branch.tip == branch.joined
                && mask.count_zeros() * 2 < current_states.len()
        });
        let mut current_states = current_states.iter_mut().enumerate();
        let mut branch_states = branch_states.into_iter();
        loop {
            if let Some(mask) = remaining
                && !reachability_constraints.is_saturated()
                && !narrowing_constraints.is_saturated()
            {
                let Some(skip) = mask.first_zero() else {
                    break;
                };
                remaining = Some(&mask[skip + 1..]);
                if skip > 0 {
                    current_states.nth(skip - 1);
                    branch_states.nth(skip - 1);
                }
            }
            let Some((index, current)) = current_states.next() else {
                break;
            };
            let incoming = branch_states.next();

            // Both paths lead to the same place. Its pending gates now
            // include the joined branch, so its state can remain shared.
            if incoming
                .as_ref()
                .is_some_and(|other| current.shares_state_with(other.borrow()))
            {
                continue;
            }

            // An earlier checkpoint already contributed this place to the union.
            // Place tables only grow, so a place beyond the incoming mask was
            // undefined at both checkpoints and is also covered.
            if let Some(covered) = covered
                && covered.get(index).is_none_or(|bit| *bit)
                && !reachability_constraints.is_saturated()
                && !narrowing_constraints.is_saturated()
            {
                // Keep the destination's pending constraints before resuming at the join.
                self.materialize_ref(
                    current,
                    self.current,
                    narrowing_constraints,
                    reachability_constraints,
                );
                current.resume_at(branch.joined);
                continue;
            }

            let Some(incoming) = incoming else {
                let state = self.materialize(
                    current,
                    self.current,
                    narrowing_constraints,
                    reachability_constraints,
                );
                state.merge(
                    &PlaceState::undefined(branch.reachability),
                    branch.alternative,
                    narrowing_constraints,
                    reachability_constraints,
                );
                current.resume_at(branch.joined);
                continue;
            };

            // Distinct definitions can carry the same path constraints. When both branches
            // retain the same binding and declaration for a place, only these constraints
            // change. Reuse an earlier eager merge with identical inputs and pending paths.
            let branch_state = incoming.borrow();
            let inputs = current
                .state
                .singleton_merge_inputs(&branch_state.state)
                .map(|constraints| {
                    (
                        current.reachability,
                        current.narrowing,
                        branch_state.reachability,
                        branch_state.narrowing,
                        constraints,
                    )
                });
            if let (Some(inputs), Some((previous, merged))) = (inputs, last_singleton_merge)
                && inputs == previous
            {
                Rc::make_mut(&mut current.state).set_singleton_constraints(merged);
                current.resume_at(branch.joined);
                continue;
            }

            let mut branch_state = incoming.into();
            let branch_state = self.materialize_branch(
                &mut branch_state,
                branch,
                narrowing_constraints,
                reachability_constraints,
            );
            let state = self.materialize(
                current,
                self.current,
                narrowing_constraints,
                reachability_constraints,
            );
            if let Some(inputs) = inputs {
                let merged = state.merge_singleton(
                    branch_state,
                    narrowing_constraints,
                    reachability_constraints,
                );
                last_singleton_merge = Some((inputs, merged));
            } else {
                state.merge(
                    branch_state,
                    branch.alternative,
                    narrowing_constraints,
                    reachability_constraints,
                );
            }
            current.resume_at(branch.joined);
        }
    }
}

/// A snapshot of the state of a single symbol (e.g. `obj`) and all of its associated members
/// (e.g. `obj.attr`, `obj["key"]`).
pub(super) struct SingleSymbolSnapshot {
    symbol_state: PlaceState,
    associated_member_states: FxHashMap<ScopedMemberId, PlaceState>,
}

/// How a definition affects the members visible outside a class namespace.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum ClassBindingChange<'a> {
    Assignment,
    Deletion,
    /// All places that the loop can bind or invalidate.
    LoopHeader(&'a FxHashSet<ScopedPlaceId>),
}

/// Paths through a class body grouped by whether the class namespace binds a given name.
struct ClassNamePaths {
    bound: ScopedReachabilityConstraintId,
    unbound: ScopedReachabilityConstraintId,
}

#[derive(Debug)]
pub(super) struct UseDefMapBuilder<'db> {
    pub(super) stub_parameters: Option<Vec<StubParameter<'db>>>,
    /// Append-only history of declarations and bindings, including their usage state.
    all_definitions: IndexVec<ScopedDefinitionId, DefinitionEntry<'db>>,

    /// Builder of predicates.
    predicates: PredicatesBuilder<'db>,

    /// Predicate-place pairs for which a narrowing constraint was recorded.
    predicate_narrowing_targets: Vec<(ScopedPredicateId, ScopedPlaceId)>,

    /// Builder of reachability constraints.
    pub(super) reachability_constraints: ReachabilityConstraintsBuilder,

    /// Builder of narrowing constraints.
    pub(super) narrowing_constraints: NarrowingConstraintsBuilder,

    /// Live bindings at each use.
    bindings_by_use: IndexVec<ScopedUseId, Bindings>,

    /// Live bindings associated with each so-far-recorded use.
    ///
    /// Unlike `bindings_by_use`, this field supports associating multiple bindings with a
    /// single use. This is only used for kwargs expressions, whose corresponding `bindings_by_use`
    /// entry is empty.
    multi_bindings_by_use: FxHashMap<ScopedUseId, Vec<Bindings>>,

    /// Tracks whether or not the current point in control flow is reachable from the
    /// start of the scope.
    pub(super) reachability: ScopedReachabilityConstraintId,

    /// Tracks the reachability constraint for statements and certain sub-expressions,
    /// keyed by their text range.
    range_reachability: Vec<(TextRange, RangeInfo)>,

    /// Node IDs collected for [`UseDefMapExtra::boolean_test_roots`], before sorting.
    boolean_test_roots: Vec<NodeIndex>,

    /// Identifies the current control-flow path for exception checkpoints.
    ///
    /// Unlike `reachability`, this excludes per-call gates so repeated calls with unchanged
    /// bindings share a checkpoint.
    checkpoint_flow: ScopedReachabilityConstraintId,

    /// Restorable identity of the bindings visible to exception handlers.
    checkpoint_state: ExceptionCheckpointState,

    /// Active only while visiting the final `elif` condition of an `if` chain without an `else`.
    if_chain_start: Option<FlowSnapshot>,

    if_chain_start_by_use: Vec<(ScopedUseId, Bindings)>,

    /// Live bindings for each so-far-recorded definition and, for binding-only definitions, the
    /// live declarations, including qualifier-only declarations for imports.
    definitions_by_definition:
        FxHashMap<Definition<'db>, DefinitionsAtDefinition<Bindings, Declarations>>,

    /// Currently live bindings and declarations for each place.
    symbol_states: IndexVec<ScopedSymbolId, PendingPlaceState>,

    member_states: IndexVec<ScopedMemberId, PendingPlaceState>,

    /// Member definitions to exclude when looking up the outer object, in definition order.
    /// A later join can give the bound and unbound paths overlapping reachability,
    /// so we cannot always recover this information from the root at a use.
    class_local_member_definitions: ThinVec<ScopedDefinitionId>,

    /// Reachability constraints that apply to every currently live place are recorded here and
    /// folded into individual place states only when that place is observed or changed.
    pending_reachability: PendingReachability,

    /// All potentially reachable bindings and declarations, for each place.
    reachable_symbol_definitions: IndexVec<ScopedSymbolId, ReachableDefinitions>,

    reachable_member_definitions: IndexVec<ScopedMemberId, ReachableDefinitions>,

    /// Snapshots of place states in this scope that can be used to resolve a reference in a
    /// nested scope.
    enclosing_snapshots: EnclosingSnapshots,

    /// Loop headers reserved before walking a loop and populated afterward.
    loop_headers: IndexVec<LoopHeaderId, LoopHeader>,

    /// Is this a class scope?
    is_class_scope: bool,

    /// Whether reachability predicates should also preserve narrowing across branches.
    reachability_narrowing_enabled: bool,
}

impl<'db> UseDefMapBuilder<'db> {
    pub(super) fn new(scope_kind: ScopeKind) -> Self {
        Self {
            stub_parameters: None,
            all_definitions: IndexVec::from_iter([DefinitionEntry::Undefined]),
            predicates: PredicatesBuilder::default(),
            predicate_narrowing_targets: Vec::new(),
            reachability_constraints: ReachabilityConstraintsBuilder::default(),
            narrowing_constraints: NarrowingConstraintsBuilder::default(),
            bindings_by_use: IndexVec::new(),
            multi_bindings_by_use: FxHashMap::default(),
            reachability: ScopedReachabilityConstraintId::ALWAYS_TRUE,
            range_reachability: Vec::new(),
            boolean_test_roots: Vec::new(),
            checkpoint_flow: ScopedReachabilityConstraintId::ALWAYS_TRUE,
            checkpoint_state: ExceptionCheckpointState::default(),
            if_chain_start: None,
            if_chain_start_by_use: Vec::new(),
            definitions_by_definition: FxHashMap::default(),
            symbol_states: IndexVec::new(),
            member_states: IndexVec::new(),
            class_local_member_definitions: ThinVec::new(),
            pending_reachability: PendingReachability::default(),
            reachable_member_definitions: IndexVec::new(),
            reachable_symbol_definitions: IndexVec::new(),
            enclosing_snapshots: EnclosingSnapshots::default(),
            loop_headers: IndexVec::new(),
            is_class_scope: scope_kind.is_class(),
            reachability_narrowing_enabled: matches!(
                scope_kind,
                ScopeKind::Module | ScopeKind::Class | ScopeKind::Function | ScopeKind::Lambda
            ),
        }
    }

    pub(super) fn reserve_loop_header(&mut self) -> LoopHeaderId {
        self.loop_headers.push(LoopHeader::new())
    }

    pub(super) fn set_loop_header(&mut self, id: LoopHeaderId, header: LoopHeader) {
        self.loop_headers[id] = header;
    }

    fn push_definition(&mut self, entry: DefinitionEntry<'db>) -> ScopedDefinitionId {
        // Declaration-only entries also change the type visible to an exception handler.
        self.checkpoint_state.record_binding_change();
        self.all_definitions.push(entry)
    }

    pub(super) fn definition(&self, def_id: ScopedDefinitionId) -> DefinitionState<'db> {
        self.all_definitions[def_id].state()
    }

    /// Remove nested writes from the final class namespace while preserving snapshots of reads.
    pub(super) fn remove_nested_class_bindings(&mut self, symbol: ScopedSymbolId) {
        debug_assert!(self.is_class_scope);
        Rc::make_mut(&mut self.symbol_states[symbol].state).retain_bindings(|id| {
            self.all_definitions[id].binding_kind() != BindingKind::NestedBindings
        });
    }

    pub(super) fn mark_unreachable(&mut self) {
        self.record_reachability_constraint(ScopedReachabilityConstraintId::ALWAYS_FALSE);
    }

    pub(super) fn add_place(&mut self, place: ScopedPlaceId) {
        // Earlier snapshots restore new places as undefined. The first definition
        // changes the bindings visible to an exception handler.
        match place {
            ScopedPlaceId::Symbol(symbol) => {
                let new_place = self.symbol_states.push(PendingPlaceState::new(
                    PlaceState::undefined(self.reachability),
                    self.pending_reachability.current,
                ));
                debug_assert_eq!(symbol, new_place);
                let new_place = self
                    .reachable_symbol_definitions
                    .push(ReachableDefinitions::new(self.reachability));
                debug_assert_eq!(symbol, new_place);
            }
            ScopedPlaceId::Member(member) => {
                let new_place = self.member_states.push(PendingPlaceState::new(
                    PlaceState::undefined(self.reachability),
                    self.pending_reachability.current,
                ));
                debug_assert_eq!(member, new_place);
                let new_place = self
                    .reachable_member_definitions
                    .push(ReachableDefinitions::new(self.reachability));
                debug_assert_eq!(member, new_place);
            }
        }
    }

    pub(super) fn next_definition_id(&self) -> ScopedDefinitionId {
        self.all_definitions.next_index()
    }

    /// Identifies the visible bindings and control-flow path observed by an exception handler.
    pub(super) fn exception_checkpoint_key(&self) -> ExceptionCheckpointKey {
        self.checkpoint_state
            .key((!self.reachability_constraints.is_saturated()).then_some(self.checkpoint_flow))
    }

    /// Record a binding and update imported qualifiers according to `imported_qualifier_action`.
    ///
    /// Ordinary bindings preserve imported qualifiers. Imports replace them: member and wildcard
    /// imports may themselves carry qualifiers, while module imports clear them.
    pub(super) fn record_binding(
        &mut self,
        place: ScopedPlaceId,
        binding: Definition<'db>,
        previous_definitions: PreviousDefinitions,
        can_be_shadowed: FutureDefinitions,
        imported_qualifier_action: ImportedQualifierAction,
        kind: BindingKind,
    ) {
        let pending = self.pending_reachability.current;
        let def_id = self.push_definition(DefinitionEntry::Unused(binding, kind));
        let place_state =
            pending_place_state_mut(place, &mut self.symbol_states, &mut self.member_states);
        let place_state = self.pending_reachability.materialize(
            place_state,
            pending,
            &mut self.narrowing_constraints,
            &mut self.reachability_constraints,
        );
        // The retained map uses implicit start-of-scope defaults for missing entries.
        // Avoid cloning and storing those states for the common first binding.
        if place_state.bindings().is_always_unbound()
            && place_state.declarations().is_always_undeclared()
        {
            self.definitions_by_definition.remove(&binding);
        } else {
            self.definitions_by_definition.insert(
                binding,
                DefinitionsAtDefinition {
                    bindings: place_state.bindings().clone(),
                    declarations: Some(place_state.declarations().clone()),
                },
            );
        }

        place_state.record_binding(
            def_id,
            self.reachability,
            (self.is_class_scope && place.is_symbol()).then_some(&mut self.narrowing_constraints),
            previous_definitions,
            can_be_shadowed,
        );
        match imported_qualifier_action {
            ImportedQualifierAction::Record => {
                place_state.record_imported_qualifier(def_id, self.reachability);
            }
            ImportedQualifierAction::Clear => place_state.clear_imported_qualifiers(),
            ImportedQualifierAction::Preserve => {}
        }
        let definitions = match place {
            ScopedPlaceId::Symbol(symbol) => &mut self.reachable_symbol_definitions[symbol],
            ScopedPlaceId::Member(member) => &mut self.reachable_member_definitions[member],
        };

        definitions.bindings.record_binding(
            def_id,
            self.reachability,
            PreviousDefinitions::AreKept,
            can_be_shadowed,
        );

        if let ImportedQualifierAction::Record = imported_qualifier_action {
            definitions.declarations.record_imported_qualifier(
                def_id,
                self.reachability,
                PreviousDefinitions::AreKept,
            );
        }
    }

    pub(crate) fn bindings_at_use(
        &self,
        use_id: ScopedUseId,
    ) -> impl Iterator<Item = &LiveBinding> {
        self.bindings_by_use[use_id].iter()
    }

    pub(super) fn add_predicate(
        &mut self,
        predicate: PredicateOrLiteral<'db>,
    ) -> ScopedPredicateId {
        match predicate {
            PredicateOrLiteral::Predicate(predicate) => self.predicates.add_predicate(predicate),
            PredicateOrLiteral::Literal(true) => ScopedPredicateId::ALWAYS_TRUE,
            PredicateOrLiteral::Literal(false) => ScopedPredicateId::ALWAYS_FALSE,
        }
    }

    /// Restricts the current flow state to the alternative where `predicate` has the given `value`.
    ///
    /// Substitutes `value` for `predicate` in the reachability and narrowing constraints
    /// rather than adding another condition. For example, restricting `(P && A) || (!P && B)`
    /// to `P = true` leaves `A`, not `P && A`.
    pub(super) fn restrict(&mut self, predicate: ScopedPredicateId, value: bool) {
        let mut restrict_reachability = ConstraintRestriction::new(predicate, value);
        let mut restrict_narrowing = ConstraintRestriction::new(predicate, value);
        let reachability =
            restrict_reachability.apply(&mut self.reachability_constraints, self.reachability);
        if reachability == ScopedReachabilityConstraintId::ALWAYS_FALSE {
            self.mark_unreachable();
            return;
        }
        self.reachability = reachability;
        self.checkpoint_flow =
            restrict_reachability.apply(&mut self.reachability_constraints, self.checkpoint_flow);
        self.checkpoint_state.record_binding_change();

        // Start a new pending path with the specialized scope reachability. Saved
        // snapshots can still refer to the unrestricted state.
        let pending = self.pending_reachability.current;
        self.pending_reachability.push(
            ScopedReachabilityConstraintId::ALWAYS_TRUE,
            ScopedNarrowingConstraint::ALWAYS_TRUE,
            reachability,
        );
        for state in self
            .symbol_states
            .iter_mut()
            .chain(self.member_states.iter_mut())
        {
            let place = self.pending_reachability.materialize(
                state,
                pending,
                &mut self.narrowing_constraints,
                &mut self.reachability_constraints,
            );
            place.restrict(
                |root| restrict_reachability.apply(&mut self.reachability_constraints, root),
                |root| restrict_narrowing.apply(&mut self.narrowing_constraints, root),
            );
            state.resume_at(self.pending_reachability.current);
        }
    }

    /// Records a narrowing constraint for only the specified places.
    pub(super) fn record_narrowing_constraint_for_places(
        &mut self,
        predicate: ScopedPredicateId,
        places: &PossiblyNarrowedPlaces,
    ) {
        if predicate == ScopedPredicateId::ALWAYS_TRUE
            || predicate == ScopedPredicateId::ALWAYS_FALSE
        {
            // No need to record a narrowing constraint for `True` or `False`.
            return;
        }

        self.predicate_narrowing_targets
            .extend(places.iter().map(|place| (predicate, *place)));

        let atom = self.narrowing_constraints.add_atom(predicate);
        self.record_narrowing_constraint_node_for_places(atom, places);
    }

    /// Records a narrowing constraint on the current live bindings that were read by the
    /// corresponding earlier uses.
    pub(super) fn record_narrowing_constraint_for_bindings_at_use(
        &mut self,
        predicate: ScopedPredicateId,
        place: ScopedPlaceId,
        use_id: ScopedUseId,
    ) {
        if predicate == ScopedPredicateId::ALWAYS_TRUE
            || predicate == ScopedPredicateId::ALWAYS_FALSE
        {
            return;
        }

        self.predicate_narrowing_targets.push((predicate, place));

        let constraint = self.narrowing_constraints.add_atom(predicate);
        let pending = self.pending_reachability.current;
        let state =
            pending_place_state_mut(place, &mut self.symbol_states, &mut self.member_states);
        let state = self.pending_reachability.materialize(
            state,
            pending,
            &mut self.narrowing_constraints,
            &mut self.reachability_constraints,
        );
        state.record_narrowing_constraint_for_bindings_at_use(
            &mut self.narrowing_constraints,
            constraint,
            &self.bindings_by_use[use_id],
        );
    }

    /// Records a narrowing constraint on the current live bindings selected by definition ID.
    pub(super) fn record_narrowing_constraint_for_bindings(
        &mut self,
        predicate: ScopedPredicateId,
        place: ScopedPlaceId,
        bindings: &[ScopedDefinitionId],
    ) {
        if predicate == ScopedPredicateId::ALWAYS_TRUE
            || predicate == ScopedPredicateId::ALWAYS_FALSE
        {
            return;
        }

        self.predicate_narrowing_targets.push((predicate, place));

        let constraint = self.narrowing_constraints.add_atom(predicate);
        let pending = self.pending_reachability.current;
        let state =
            pending_place_state_mut(place, &mut self.symbol_states, &mut self.member_states);
        let state = self.pending_reachability.materialize(
            state,
            pending,
            &mut self.narrowing_constraints,
            &mut self.reachability_constraints,
        );
        state.record_narrowing_constraint_for_bindings(
            &mut self.narrowing_constraints,
            constraint,
            bindings,
        );
    }

    /// Records a negated narrowing constraint for only the specified places.
    ///
    /// The positive and negative constraints use the same predicate ID. This lets `P or not P`
    /// simplify to `ALWAYS_TRUE`, so narrowing cancels out after a complete `if`/`else`. The
    /// predicate's possible targets are independent of its polarity and were already recorded
    /// with the positive constraint.
    pub(super) fn record_negated_narrowing_constraint_for_places(
        &mut self,
        predicate: ScopedPredicateId,
        places: &PossiblyNarrowedPlaces,
    ) {
        if predicate == ScopedPredicateId::ALWAYS_TRUE
            || predicate == ScopedPredicateId::ALWAYS_FALSE
        {
            return;
        }

        let negated = self.narrowing_constraints.add_negated_atom(predicate);
        self.record_narrowing_constraint_node_for_places(negated, places);
    }

    /// Records a narrowing constraint node for the specified places.
    fn record_narrowing_constraint_node_for_places(
        &mut self,
        constraint: ScopedNarrowingConstraint,
        places: &PossiblyNarrowedPlaces,
    ) {
        let pending = self.pending_reachability.current;
        #[expect(
            clippy::iter_over_hash_type,
            reason = "the same constraint is recorded independently for each place"
        )]
        for place in places {
            match place {
                ScopedPlaceId::Symbol(symbol_id) => {
                    if let Some(state) = self.symbol_states.get_mut(*symbol_id) {
                        let state = self.pending_reachability.materialize(
                            state,
                            pending,
                            &mut self.narrowing_constraints,
                            &mut self.reachability_constraints,
                        );
                        state.record_narrowing_constraint(
                            &mut self.narrowing_constraints,
                            constraint,
                        );
                    }
                }
                ScopedPlaceId::Member(member_id) => {
                    if let Some(state) = self.member_states.get_mut(*member_id) {
                        let state = self.pending_reachability.materialize(
                            state,
                            pending,
                            &mut self.narrowing_constraints,
                            &mut self.reachability_constraints,
                        );
                        state.record_narrowing_constraint(
                            &mut self.narrowing_constraints,
                            constraint,
                        );
                    }
                }
            }
        }
    }

    /// Snapshot the state of a single symbol and all of its associated members, at the current
    /// point in control flow.
    ///
    /// This is only used for `*`-import reachability constraints, which are handled differently
    /// to most other reachability constraints. See the doc-comment for
    /// [`Self::record_and_negate_star_import_reachability_constraint`] for more details.
    pub(super) fn single_symbol_snapshot(
        &mut self,
        symbol: ScopedSymbolId,
        associated_member_ids: &[ScopedMemberId],
    ) -> SingleSymbolSnapshot {
        let pending = self.pending_reachability.current;
        let symbol_state = self
            .pending_reachability
            .materialize_ref(
                &mut self.symbol_states[symbol],
                pending,
                &mut self.narrowing_constraints,
                &mut self.reachability_constraints,
            )
            .clone();
        let mut associated_member_states = FxHashMap::default();
        for &member_id in associated_member_ids {
            let state = self.pending_reachability.materialize_ref(
                &mut self.member_states[member_id],
                pending,
                &mut self.narrowing_constraints,
                &mut self.reachability_constraints,
            );
            associated_member_states.insert(member_id, state.clone());
        }
        SingleSymbolSnapshot {
            symbol_state,
            associated_member_states,
        }
    }

    /// This method exists solely for handling `*`-import reachability constraints.
    ///
    /// The reason why we add reachability constraints for [`Definition`]s created by `*` imports
    /// is laid out in the doc-comment for `StarImportPlaceholderPredicate`. But treating these
    /// reachability constraints in the use-def map the same way as all other reachability constraints
    /// was shown to lead to [significant regressions] for small codebases where typeshed
    /// dominates. (Although `*` imports are not common generally, they are used in several
    /// important places by typeshed.)
    ///
    /// To solve these regressions, it was observed that we could do significantly less work for
    /// `*`-import definitions. We do a number of things differently here to our normal handling of
    /// reachability constraints:
    ///
    /// - We only apply and negate the reachability constraints to a single symbol, rather than to
    ///   all symbols. This is possible here because, unlike most definitions, we know in advance that
    ///   exactly one definition occurs inside the "if-true" predicate branch, and we know exactly
    ///   which definition it is.
    ///
    /// - We only snapshot the state for a single place prior to the definition, rather than doing
    ///   expensive calls to [`Self::snapshot`]. Again, this is possible because we know
    ///   that only a single definition occurs inside the "if-predicate-true" predicate branch.
    ///
    /// - Normally we take care to check whether an "if-predicate-true" branch or an
    ///   "if-predicate-false" branch contains a terminal statement: these can affect the reachability
    ///   of symbols defined inside either branch. However, in the case of `*`-import definitions,
    ///   this is unnecessary (and therefore not done in this method), since we know that a `*`-import
    ///   predicate cannot create a terminal statement inside either branch.
    ///
    /// [significant regressions]: https://github.com/astral-sh/ruff/pull/17286#issuecomment-2786755746
    pub(super) fn record_and_negate_star_import_reachability_constraint(
        &mut self,
        reachability_id: ScopedReachabilityConstraintId,
        symbol: ScopedSymbolId,
        pre_definition: SingleSymbolSnapshot,
    ) {
        self.checkpoint_state.record_binding_change();
        let negated_reachability_id = self
            .reachability_constraints
            .add_not_constraint(reachability_id);
        let pending = self.pending_reachability.current;

        let symbol_state = self.pending_reachability.materialize(
            &mut self.symbol_states[symbol],
            pending,
            &mut self.narrowing_constraints,
            &mut self.reachability_constraints,
        );
        let mut post_definition_state =
            std::mem::replace(symbol_state, pre_definition.symbol_state);

        post_definition_state
            .record_reachability_constraint(&mut self.reachability_constraints, reachability_id);

        symbol_state.record_reachability_constraint(
            &mut self.reachability_constraints,
            negated_reachability_id,
        );

        symbol_state.merge(
            &post_definition_state,
            None,
            &mut self.narrowing_constraints,
            &mut self.reachability_constraints,
        );

        // And similarly for all associated members:
        #[expect(
            clippy::iter_over_hash_type,
            reason = "associated member states are merged independently"
        )]
        for (member_id, pre_definition_member_state) in pre_definition.associated_member_states {
            let member_state = self.pending_reachability.materialize(
                &mut self.member_states[member_id],
                pending,
                &mut self.narrowing_constraints,
                &mut self.reachability_constraints,
            );
            let mut post_definition_state =
                std::mem::replace(member_state, pre_definition_member_state);

            post_definition_state.record_reachability_constraint(
                &mut self.reachability_constraints,
                reachability_id,
            );

            member_state.record_reachability_constraint(
                &mut self.reachability_constraints,
                negated_reachability_id,
            );

            member_state.merge(
                &post_definition_state,
                None,
                &mut self.narrowing_constraints,
                &mut self.reachability_constraints,
            );
        }
    }

    pub(super) fn record_reachability_constraint(
        &mut self,
        reachability_constraint: ScopedReachabilityConstraintId,
    ) {
        self.checkpoint_flow = self
            .reachability_constraints
            .add_and_constraint(self.checkpoint_flow, reachability_constraint);
        let narrowing_constraint = if self.reachability_narrowing_enabled {
            self.reachability_constraints
                .narrowing_gate(reachability_constraint, &mut self.narrowing_constraints)
        } else {
            ScopedNarrowingConstraint::ALWAYS_TRUE
        };
        self.record_reachability_constraint_impl(reachability_constraint, narrowing_constraint);
    }

    /// Restricts this path to the given call outcome, including exception suppression.
    ///
    /// Track calls separately from `checkpoint_flow` so successive calls with unchanged
    /// bindings can share an exception checkpoint.
    ///
    /// Reachability is materialized when a place is used, while the narrowing gate remains pending
    /// until that place is changed or merged.
    pub(super) fn record_call_gate(&mut self, predicate: ScopedPredicateId) {
        let reachability = self.reachability_constraints.add_atom(predicate);
        let narrowing = self.narrowing_constraints.add_atom(predicate);
        self.checkpoint_state.record_call_gate();
        self.record_reachability_constraint_impl(reachability, narrowing);
    }

    fn record_reachability_constraint_impl(
        &mut self,
        reachability_constraint: ScopedReachabilityConstraintId,
        narrowing_constraint: ScopedNarrowingConstraint,
    ) {
        let previous_scope_reachability = self.reachability;
        self.reachability = self
            .reachability_constraints
            .add_and_constraint(previous_scope_reachability, reachability_constraint);
        self.pending_reachability.push(
            reachability_constraint,
            narrowing_constraint,
            self.reachability,
        );
    }

    pub(super) fn record_declaration(
        &mut self,
        place: ScopedPlaceId,
        declaration: Definition<'db>,
    ) {
        let def_id =
            self.push_definition(DefinitionEntry::Unused(declaration, BindingKind::Default));
        let pending = self.pending_reachability.current;
        let place_state =
            pending_place_state_mut(place, &mut self.symbol_states, &mut self.member_states);
        let place_state = self.pending_reachability.materialize(
            place_state,
            pending,
            &mut self.narrowing_constraints,
            &mut self.reachability_constraints,
        );

        if place_state.bindings().is_always_unbound() {
            self.definitions_by_definition.remove(&declaration);
        } else {
            self.definitions_by_definition.insert(
                declaration,
                DefinitionsAtDefinition {
                    bindings: place_state.bindings().clone(),
                    declarations: None,
                },
            );
        }
        place_state.record_declaration(def_id, self.reachability);

        let definitions = match place {
            ScopedPlaceId::Symbol(symbol) => &mut self.reachable_symbol_definitions[symbol],
            ScopedPlaceId::Member(member) => &mut self.reachable_member_definitions[member],
        };

        definitions.declarations.record_declaration(
            def_id,
            self.reachability,
            PreviousDefinitions::AreKept,
        );
    }

    /// Record some or all of a definition that both declares a type and binds a value.
    ///
    /// Annotated assignments can declare before their RHS and bind afterward. Each phase gets a
    /// fresh scoped ID, so definitions created by the RHS remain in execution order.
    pub(super) fn record_combined_definition(
        &mut self,
        place: ScopedPlaceId,
        definition: Definition<'db>,
        part: DefinitionCategory,
    ) {
        // We don't need to store prior state for a definition that is both a declaration and a
        // binding.
        let entry = if part.is_binding() {
            DefinitionEntry::Unused(definition, BindingKind::Default)
        } else {
            DefinitionEntry::DeclarationPart(definition)
        };
        let def_id = self.push_definition(entry);
        let pending = self.pending_reachability.current;
        let place_state =
            pending_place_state_mut(place, &mut self.symbol_states, &mut self.member_states);
        let place_state = self.pending_reachability.materialize(
            place_state,
            pending,
            &mut self.narrowing_constraints,
            &mut self.reachability_constraints,
        );
        let reachable_definitions = match place {
            ScopedPlaceId::Symbol(symbol) => &mut self.reachable_symbol_definitions[symbol],
            ScopedPlaceId::Member(member) => &mut self.reachable_member_definitions[member],
        };

        if part.is_declaration() {
            place_state.record_declaration(def_id, self.reachability);
            reachable_definitions.declarations.record_declaration(
                def_id,
                self.reachability,
                PreviousDefinitions::AreKept,
            );
        }
        if part.is_binding() {
            place_state.record_binding(
                def_id,
                self.reachability,
                (self.is_class_scope && place.is_symbol())
                    .then_some(&mut self.narrowing_constraints),
                PreviousDefinitions::AreShadowed,
                FutureDefinitions::ShadowThisOne,
            );
            reachable_definitions.bindings.record_binding(
                def_id,
                self.reachability,
                PreviousDefinitions::AreKept,
                FutureDefinitions::ShadowThisOne,
            );
        }
    }

    /// Preserves the outer object's members across a change to a class-local name
    /// and identifies member definitions that apply only to the local object.
    /// Call immediately before recording the definition, while the old bindings are live.
    pub(super) fn prepare_class_binding(
        &mut self,
        place: ScopedPlaceId,
        places: &PlaceTableBuilder,
        change: ClassBindingChange,
    ) {
        if !self.is_class_scope {
            return;
        }
        match place {
            ScopedPlaceId::Symbol(root) if places.symbol(root).is_local() => {
                let members = places.associated_place_ids(place);
                if members.is_empty() || matches!(change, ClassBindingChange::LoopHeader(_)) {
                    return;
                }
                let paths = self.class_name_paths(root);
                if change == ClassBindingChange::Assignment
                    && paths.unbound == ScopedReachabilityConstraintId::ALWAYS_FALSE
                {
                    return;
                }
                for &member in members {
                    let outer = self.outer_member_bindings(member, &paths);
                    let state = Rc::make_mut(&mut self.member_states[member].state);
                    if change == ClassBindingChange::Deletion {
                        state.restore_member(outer);
                    } else {
                        state.shadow_member(outer);
                    }
                }
            }
            ScopedPlaceId::Symbol(_) => {}
            ScopedPlaceId::Member(member) => {
                let Some(root) = places.member_root(member) else {
                    return;
                };
                if places.symbol(root).is_global() || places.symbol(root).is_nonlocal() {
                    return;
                }

                // A loop that rebinds the root can carry invalidations of this
                // member from a later iteration. Only keep the member header
                // for the outer object if the loop leaves the root alone.
                let loop_rebinds_root = matches!(
                    change,
                    ClassBindingChange::LoopHeader(targets) if targets.contains(&root.into())
                );
                if loop_rebinds_root
                    || self.current_binding_ids(root.into()).all(|id| {
                        !matches!(
                            self.all_definitions[id],
                            DefinitionEntry::Undefined | DefinitionEntry::Deleted
                        )
                    })
                {
                    self.class_local_member_definitions
                        .push(self.next_definition_id());
                }
            }
        }
    }

    /// Separates paths on which the class namespace binds `root` from those where it doesn't.
    fn class_name_paths(&mut self, root: ScopedSymbolId) -> ClassNamePaths {
        let state = self.pending_reachability.materialize_ref(
            &mut self.symbol_states[root],
            self.pending_reachability.current,
            &mut self.narrowing_constraints,
            &mut self.reachability_constraints,
        );
        let mut paths = ClassNamePaths {
            bound: ScopedReachabilityConstraintId::ALWAYS_FALSE,
            unbound: ScopedReachabilityConstraintId::ALWAYS_FALSE,
        };
        for binding in state.bindings().iter() {
            let definition = self.all_definitions[binding.binding()];
            let path = match definition {
                DefinitionEntry::Undefined | DefinitionEntry::Deleted => &mut paths.unbound,
                _ if definition.binding_kind() == BindingKind::LoopHeader => continue,
                _ => &mut paths.bound,
            };
            *path = self
                .reachability_constraints
                .add_or_constraint(*path, binding.reachability_constraint());
        }
        paths
    }

    /// Combines the saved and still-live bindings for a member of the outer object.
    fn outer_member_bindings(
        &mut self,
        member: ScopedMemberId,
        paths: &ClassNamePaths,
    ) -> Bindings {
        let state = self.pending_reachability.materialize_ref(
            &mut self.member_states[member],
            self.pending_reachability.current,
            &mut self.narrowing_constraints,
            &mut self.reachability_constraints,
        );
        state.outer_member_bindings(
            paths,
            &self.class_local_member_definitions,
            &mut self.narrowing_constraints,
            &mut self.reachability_constraints,
        )
    }

    pub(super) fn delete_binding(&mut self, place: ScopedPlaceId, places: &PlaceTableBuilder) {
        self.prepare_class_binding(place, places, ClassBindingChange::Deletion);
        let def_id = self.push_definition(DefinitionEntry::Deleted);
        let pending = self.pending_reachability.current;
        let place_state =
            pending_place_state_mut(place, &mut self.symbol_states, &mut self.member_states);
        let place_state = self.pending_reachability.materialize(
            place_state,
            pending,
            &mut self.narrowing_constraints,
            &mut self.reachability_constraints,
        );

        place_state.record_binding(
            def_id,
            self.reachability,
            (self.is_class_scope && place.is_symbol()).then_some(&mut self.narrowing_constraints),
            PreviousDefinitions::AreShadowed,
            FutureDefinitions::ShadowThisOne,
        );
    }

    /// Appends the bindings for a source use and returns its scope-local ordinal.
    pub(super) fn record_use(&mut self, place: ScopedPlaceId) -> ScopedUseId {
        let use_id = self.bindings_by_use.next_index();
        if let Some(snapshot) = &mut self.if_chain_start {
            let state = match place {
                ScopedPlaceId::Symbol(symbol) => snapshot.symbol_states.get_mut(symbol),
                ScopedPlaceId::Member(member) => snapshot.member_states.get_mut(member),
            };
            let bindings = state.map_or_else(
                || Bindings::unbound(snapshot.reachability),
                |state| {
                    self.pending_reachability
                        .materialize_ref_at_use(
                            state,
                            snapshot.pending_reachability,
                            &mut self.narrowing_constraints,
                            &mut self.reachability_constraints,
                        )
                        .bindings()
                        .clone()
                },
            );
            self.if_chain_start_by_use.push((use_id, bindings));
        }

        let pending = self.pending_reachability.current;
        let place_state =
            pending_place_state_mut(place, &mut self.symbol_states, &mut self.member_states);
        let place_state = self.pending_reachability.materialize_ref_at_use(
            place_state,
            pending,
            &mut self.narrowing_constraints,
            &mut self.reachability_constraints,
        );
        let bindings = place_state.bindings().clone();

        self.record_use_bindings(bindings)
    }

    pub(super) fn set_if_chain_start(&mut self, snapshot: Option<FlowSnapshot>) {
        self.if_chain_start = snapshot;
    }

    pub(super) fn record_multi_use(
        &mut self,
        places: impl Iterator<Item = ScopedPlaceId>,
    ) -> ScopedUseId {
        let use_id = self.bindings_by_use.next_index();
        let pending = self.pending_reachability.current;
        for place in places {
            let place_state =
                pending_place_state_mut(place, &mut self.symbol_states, &mut self.member_states);
            let place_state = self.pending_reachability.materialize_ref_at_use(
                place_state,
                pending,
                &mut self.narrowing_constraints,
                &mut self.reachability_constraints,
            );
            let bindings = place_state.bindings().clone();

            let binding_definition_ids = bindings.iter().map(LiveBinding::binding);
            self.mark_definition_ids_used(binding_definition_ids);

            self.multi_bindings_by_use
                .entry(use_id)
                .or_default()
                .push(bindings);
        }

        // Record a placeholder use of the parent expression to preserve the indices of `bindings_by_use`.
        self.record_use_bindings(Bindings::default())
    }

    fn record_use_bindings(&mut self, bindings: Bindings) -> ScopedUseId {
        let binding_definition_ids = bindings.iter().map(LiveBinding::binding);
        self.mark_definition_ids_used(binding_definition_ids);

        // We have a use of a place; clone the current bindings for that place, and record them
        // as the live bindings for this use.
        self.bindings_by_use.push(bindings)
    }

    pub(super) fn symbol_binding_definition_ids(
        &self,
        symbol: ScopedSymbolId,
    ) -> impl Iterator<Item = ScopedDefinitionId> + '_ {
        self.symbol_states[symbol]
            .state
            .bindings()
            .iter()
            .map(LiveBinding::binding)
    }

    /// Returns the current boundness of `symbol` after applying pending reachability constraints.
    ///
    /// Bindings on statically unreachable paths do not contribute to the result. This is stricter
    /// than [`Symbol::is_bound`](crate::symbol::Symbol::is_bound), which records whether the symbol
    /// is bound anywhere in the scope without considering control flow.
    pub(super) fn symbol_live_binding_status(
        &mut self,
        symbol: ScopedSymbolId,
    ) -> LiveBindingStatus {
        let mut has_binding = false;
        let mut has_unbound = false;

        for binding in self.current_bindings(symbol.into()) {
            if binding.reachability_constraint() == ScopedReachabilityConstraintId::ALWAYS_FALSE {
                continue;
            }

            if binding.binding().is_unbound() {
                has_unbound = true;
            } else {
                has_binding = true;
            }
        }

        match (has_binding, has_unbound) {
            (true, true) => LiveBindingStatus::PossiblyBound,
            (true, false) => LiveBindingStatus::Bound,
            (false, _) => LiveBindingStatus::Unbound,
        }
    }

    pub(super) fn mark_binding_definitions_used(
        &mut self,
        binding_definition_ids: impl IntoIterator<Item = ScopedDefinitionId>,
    ) {
        self.mark_definition_ids_used(binding_definition_ids);
    }

    pub(super) fn record_range_reachability(
        &mut self,
        range: TextRange,
        is_type_checking_block: bool,
    ) {
        let this_range_info = RangeInfo {
            reachability: self.reachability,
            in_type_checking_block: is_type_checking_block,
        };

        // If the last entry has the same reachability constraint and the same
        // "in-TYPE_CHECKING" status, extend it to cover this range too, collapsing
        // consecutive statements in a contiguous range into a single entry.
        if let Some((last_range, last_range_info)) = self.range_reachability.last_mut()
            && *last_range_info == this_range_info
        {
            *last_range = last_range.cover(range);
            return;
        }
        self.range_reachability.push((range, this_range_info));
    }

    /// Record a "boolean test" expression that Python tests for truthiness.
    ///
    /// See [`super::SemanticIndexBuilder::visit_boolean_test`] for details on what a boolean
    /// test is, and how the recorded "boolean test roots" are used during type inference.
    pub(super) fn record_boolean_test_root(&mut self, node: NodeIndex) {
        self.boolean_test_roots.push(node);
    }

    /// Records the bindings or narrowing a nested scope can use to resolve this place.
    /// When `snapshot_symbol_bindings` is false, the nested scope skips a class
    /// namespace but can still see writes to members of objects whose names the
    /// class has since shadowed.
    pub(super) fn snapshot_enclosing_state(
        &mut self,
        enclosing_place: ScopedPlaceId,
        places: &PlaceTableBuilder,
        snapshot_symbol_bindings: bool,
    ) -> ScopedEnclosingSnapshotId {
        let enclosing_place_expr = places.place(enclosing_place);
        // A loop header can carry a later class-local write before we reach
        // the first assignment, so we can't require the root to be marked local yet.
        let (bindings, forwards_lookup) = if !snapshot_symbol_bindings
            && let ScopedPlaceId::Member(member) = enclosing_place
            && let Some(root) = places.member_root(member)
            && !places.symbol(root).is_global()
            && !places.symbol(root).is_nonlocal()
        {
            let paths = self.class_name_paths(root);
            (Cow::Owned(self.outer_member_bindings(member, &paths)), true)
        } else {
            let place_state = pending_place_state_mut(
                enclosing_place,
                &mut self.symbol_states,
                &mut self.member_states,
            );
            let state = self.pending_reachability.materialize_ref(
                place_state,
                self.pending_reachability.current,
                &mut self.narrowing_constraints,
                &mut self.reachability_constraints,
            );
            let is_forwarding_symbol = enclosing_place_expr
                .as_symbol()
                .is_some_and(|symbol| symbol.is_global() || symbol.is_nonlocal());
            (Cow::Borrowed(state.bindings()), is_forwarding_symbol)
        };

        // The class may have bound a member only on the replacement object. If the
        // original member is unbound, keep its narrowing and continue lookup outside
        // the class. Likewise, an unbound `global` or `nonlocal` declaration forwards
        // the lookup, but a write to the forwarded name is visible to nested scopes.
        if (enclosing_place.is_symbol() && !snapshot_symbol_bindings)
            || !enclosing_place_expr.is_bound()
            || (forwards_lookup
                && bindings
                    .iter()
                    .all(|binding| binding.binding().is_unbound()))
        {
            self.enclosing_snapshots.push(EnclosingSnapshot::Constraint(
                bindings.unbound_narrowing_constraint(&mut self.narrowing_constraints),
            ))
        } else {
            self.enclosing_snapshots
                .push(EnclosingSnapshot::Bindings(bindings.into_owned()))
        }
    }

    pub(super) fn update_enclosing_snapshot(
        &mut self,
        snapshot_id: ScopedEnclosingSnapshotId,
        enclosing_symbol: ScopedSymbolId,
    ) {
        let pending = self.pending_reachability.current;
        let new_bindings = self
            .pending_reachability
            .materialize_ref(
                &mut self.symbol_states[enclosing_symbol],
                pending,
                &mut self.narrowing_constraints,
                &mut self.reachability_constraints,
            )
            .bindings();
        match self.enclosing_snapshots.get_mut(snapshot_id) {
            Some(EnclosingSnapshot::Bindings(bindings)) => {
                bindings.merge(
                    new_bindings,
                    None,
                    &mut self.narrowing_constraints,
                    &mut self.reachability_constraints,
                );
            }
            Some(EnclosingSnapshot::Constraint(constraint)) => {
                *constraint = ScopedNarrowingConstraint::ALWAYS_TRUE;
            }
            None => {}
        }
    }

    fn mark_definition_ids_used(
        &mut self,
        definition_ids: impl IntoIterator<Item = ScopedDefinitionId>,
    ) {
        for definition_id in definition_ids {
            self.mark_definition_used(definition_id);
        }
    }

    fn mark_definition_used(&mut self, definition_id: ScopedDefinitionId) {
        let entry = &mut self.all_definitions[definition_id];
        if let DefinitionEntry::Unused(definition, kind) = *entry {
            *entry = DefinitionEntry::Used(definition, kind);
        }
    }

    /// Take a snapshot of the current visible-places state.
    pub(super) fn snapshot(&self) -> FlowSnapshot {
        FlowSnapshot {
            symbol_states: self.symbol_states.clone(),
            member_states: self.member_states.clone(),
            reachability: self.reachability,
            checkpoint_flow: self.checkpoint_flow,
            checkpoint_state: self.checkpoint_state.snapshot(),
            pending_reachability: self.pending_reachability.current,
        }
    }

    /// Get the current binding IDs for a place without materializing pending constraints.
    pub(super) fn current_binding_ids(
        &self,
        place: ScopedPlaceId,
    ) -> impl Iterator<Item = ScopedDefinitionId> + '_ {
        let pending = match place {
            ScopedPlaceId::Symbol(symbol) => &self.symbol_states[symbol],
            ScopedPlaceId::Member(member) => &self.member_states[member],
        };
        pending.state.bindings().iter().map(LiveBinding::binding)
    }

    /// Get the current live bindings for a place.
    pub(super) fn current_bindings(
        &mut self,
        place: ScopedPlaceId,
    ) -> impl Iterator<Item = LiveBinding> + '_ {
        let pending = self.pending_reachability.current;
        let place_state =
            pending_place_state_mut(place, &mut self.symbol_states, &mut self.member_states);
        let bindings = self
            .pending_reachability
            .materialize_ref(
                place_state,
                pending,
                &mut self.narrowing_constraints,
                &mut self.reachability_constraints,
            )
            .bindings();

        bindings.iter().copied()
    }

    /// Restore a snapshot, returning the outgoing state without cloning its place tables.
    pub(super) fn restore(&mut self, snapshot: FlowSnapshot) -> FlowSnapshot {
        // We never remove places from `place_states` (it's an IndexVec, and the place
        // IDs must line up), so the current number of known places must always be equal to or
        // greater than the number of known places in a previously-taken snapshot.
        let num_symbols = self.symbol_states.len();
        let num_members = self.member_states.len();
        debug_assert!(num_symbols >= snapshot.symbol_states.len());

        // Restore the current visible-definitions state to the given snapshot.
        let previous = FlowSnapshot {
            symbol_states: std::mem::replace(&mut self.symbol_states, snapshot.symbol_states),
            member_states: std::mem::replace(&mut self.member_states, snapshot.member_states),
            reachability: self.reachability,
            checkpoint_flow: self.checkpoint_flow,
            checkpoint_state: self.checkpoint_state.snapshot(),
            pending_reachability: self.pending_reachability.current,
        };
        self.checkpoint_state.restore(snapshot.checkpoint_state);
        self.reachability = snapshot.reachability;
        self.checkpoint_flow = snapshot.checkpoint_flow;
        self.pending_reachability
            .restore(snapshot.pending_reachability);

        // If the snapshot we are restoring is missing some places we've recorded since, we need
        // to fill them in so the place IDs continue to line up. Since they don't exist in the
        // snapshot, the correct state to fill them in with is "undefined".
        if self.symbol_states.len() != num_symbols || self.member_states.len() != num_members {
            let undefined = PendingPlaceState::new(
                PlaceState::undefined(self.reachability),
                self.pending_reachability.current,
            );
            self.symbol_states.resize(num_symbols, undefined.clone());
            self.member_states.resize(num_members, undefined);
        }
        previous
    }

    /// Merge the given snapshot into the current state, reflecting that we might have taken either
    /// path to get here. The new state for each place should include definitions from both the
    /// prior state and the snapshot.
    pub(super) fn merge(&mut self, snapshot: FlowSnapshot) {
        self.merge_paths(Cow::Owned(snapshot), None, None);
    }

    /// Merges the current state with `other` so that [`Self::restrict`] can select either path.
    ///
    /// The fresh `predicate` is true on the current path and false on `other`.
    pub(super) fn merge_alternative(&mut self, other: FlowSnapshot, predicate: ScopedPredicateId) {
        let selected = self.reachability_constraints.add_atom(predicate);
        self.record_reachability_constraint(selected);
        let selected_path = self.restore(other);
        let remaining = self.reachability_constraints.add_not_constraint(selected);
        self.record_reachability_constraint(remaining);
        self.merge_paths(Cow::Owned(selected_path), None, Some(predicate));
    }

    fn merge_paths(
        &mut self,
        snapshot: Cow<'_, FlowSnapshot>,
        covered: Option<&CheckpointCoverage>,
        alternative: Option<ScopedPredicateId>,
    ) {
        // As an optimization, if we know statically that either of the snapshots is always
        // unreachable, we can leave it out of the merged result entirely. Note that we cannot
        // perform any type inference at this point, so this is largely limited to unreachability
        // via terminal statements. If a flow's reachability depends on an expression in the code,
        // we will include the flow in the merged result; the reachability constraints of its
        // bindings will include this reachability condition, so that later during type inference,
        // we can determine whether any particular binding is non-visible due to unreachability.
        if snapshot.is_always_unreachable() {
            return;
        }
        if self.reachability == ScopedReachabilityConstraintId::ALWAYS_FALSE {
            self.restore(snapshot.into_owned());
            return;
        }

        self.checkpoint_state.merge(snapshot.checkpoint_state);

        // We never remove places from `place_states` (it's an IndexVec, and the place
        // IDs must line up), so the current number of known places must always be equal to or
        // greater than the number of known places in a previously-taken snapshot.
        debug_assert!(self.symbol_states.len() >= snapshot.symbol_states.len());
        debug_assert!(self.member_states.len() >= snapshot.member_states.len());

        self.reachability = self
            .reachability_constraints
            .add_or_constraint(self.reachability, snapshot.reachability);
        let branch = self.pending_reachability.branch_to_merge(
            &snapshot,
            alternative,
            self.reachability,
            &mut self.narrowing_constraints,
        );
        let checkpoint_flow = snapshot.checkpoint_flow;
        match snapshot {
            Cow::Owned(snapshot) => self.merge_tables(
                snapshot.symbol_states,
                snapshot.member_states,
                covered,
                branch,
            ),
            Cow::Borrowed(snapshot) => self.merge_tables(
                &snapshot.symbol_states,
                &snapshot.member_states,
                covered,
                branch,
            ),
        }

        self.pending_reachability.current = branch.joined;
        self.checkpoint_flow = self
            .reachability_constraints
            .add_or_constraint(self.checkpoint_flow, checkpoint_flow);
    }

    fn merge_tables<P: Borrow<PendingPlaceState> + Into<PendingPlaceState>>(
        &mut self,
        symbols: impl Borrow<IndexVec<ScopedSymbolId, PendingPlaceState>> + IntoIterator<Item = P>,
        members: impl Borrow<IndexVec<ScopedMemberId, PendingPlaceState>> + IntoIterator<Item = P>,
        covered: Option<&CheckpointCoverage>,
        branch: PendingBranch,
    ) {
        self.pending_reachability.merge_place_states(
            &mut self.symbol_states,
            symbols,
            covered.map(|coverage| coverage.symbols.as_bitslice()),
            branch,
            &mut self.narrowing_constraints,
            &mut self.reachability_constraints,
        );
        if !self.member_states.is_empty() {
            self.pending_reachability.merge_place_states(
                &mut self.member_states,
                members,
                covered.map(|coverage| coverage.members.as_bitslice()),
                branch,
                &mut self.narrowing_constraints,
                &mut self.reachability_constraints,
            );
        }
    }

    /// Records deferred stub parameters in definition order so duplicate names retain
    /// their earlier bindings and declarations during construction.
    fn record_stub_parameters(&mut self, parameters: impl IntoIterator<Item = StubParameter<'db>>) {
        for StubParameter {
            symbol,
            definition,
            annotated,
        } in parameters
        {
            let place = symbol.into();
            if symbol == self.symbol_states.next_index() {
                self.add_place(place);
            }
            if annotated {
                self.record_combined_definition(
                    place,
                    definition,
                    DefinitionCategory::DeclarationAndBinding,
                );
            } else {
                self.record_binding(
                    place,
                    definition,
                    PreviousDefinitions::AreShadowed,
                    FutureDefinitions::ShadowThisOne,
                    ImportedQualifierAction::Preserve,
                    BindingKind::Default,
                );
            }
        }
    }

    pub(super) fn finish(mut self, interner: &mut UseDefMapInterner) -> UseDefMap<'db> {
        let reachability = ScopeReachability::new(self.range_reachability, self.reachability);
        let pending = self.pending_reachability.current;
        for state in self
            .symbol_states
            .iter_mut()
            .chain(self.member_states.iter_mut())
        {
            // End-of-scope lookups see the same gates as a read after the last merge.
            self.pending_reachability.materialize_ref_at_use(
                state,
                pending,
                &mut self.narrowing_constraints,
                &mut self.reachability_constraints,
            );
        }

        let place_state_count = self.symbol_states.len()
            + self.member_states.len()
            + self.reachable_symbol_definitions.len()
            + self.reachable_member_definitions.len();
        let definitions_with_declarations_count = self
            .definitions_by_definition
            .values()
            .filter(|definitions| definitions.declarations.is_some())
            .count();
        let interned_bindings_capacity = self.definitions_by_definition.len()
            + self.bindings_by_use.len()
            + self.if_chain_start_by_use.len()
            + self.enclosing_snapshots.len()
            + place_state_count;
        let interned_declarations_capacity =
            definitions_with_declarations_count + place_state_count;
        let interned_ids_by_declarations_capacity =
            definitions_with_declarations_count + self.member_states.len();
        let mut place_state_interner = PlaceStateInterner::with_capacity(
            interned_bindings_capacity,
            interned_ids_by_declarations_capacity,
            interned_declarations_capacity,
        );
        // These fields are manually interned because they have a statistically high duplication rate (>50%).
        let definitions_by_definition = Self::intern_definitions_by_definition(
            self.definitions_by_definition,
            &mut place_state_interner,
        );
        let has_uses = !self.bindings_by_use.is_empty();
        let bindings_by_use = self
            .bindings_by_use
            .into_iter()
            .map(|bindings| place_state_interner.intern_bindings(&bindings))
            .collect::<Vec<_>>()
            .into();
        let if_chain_start_by_use = FrozenMap::from_entries(
            self.if_chain_start_by_use
                .into_iter()
                .map(|(use_id, bindings)| (use_id, place_state_interner.intern_bindings(&bindings)))
                .collect(),
        );
        let end_of_scope_symbols = self
            .symbol_states
            .into_iter()
            .map(|pending| {
                place_state_interner
                    .retain_place_state(pending.state.bindings(), pending.state.declarations())
            })
            .collect();
        let end_of_scope_members = self
            .member_states
            .into_iter()
            .map(|pending| {
                place_state_interner
                    .intern_place_state(pending.state.bindings(), pending.state.declarations())
            })
            .collect();
        let symbol_states = Self::intern_reachable_place_states(
            end_of_scope_symbols,
            self.reachable_symbol_definitions,
            &mut place_state_interner,
            &mut self.reachability_constraints,
        );
        let member_states = Self::intern_reachable_place_states(
            end_of_scope_members,
            self.reachable_member_definitions,
            &mut place_state_interner,
            &mut self.reachability_constraints,
        );
        let enclosing_snapshots =
            Self::intern_enclosing_snapshots(self.enclosing_snapshots, &mut place_state_interner);
        let PlaceStateInterner {
            interned_bindings,
            interned_declarations,
            ..
        } = place_state_interner;

        // We only walk the fields that are copied through to the UseDefMap when we finish building
        // it.
        let interned_bindings = interned_bindings.finish(
            &mut self.narrowing_constraints,
            &mut self.reachability_constraints,
            interner,
        );
        let interned_declarations =
            interned_declarations.finish(&mut self.reachability_constraints, interner);
        for bindings in self.multi_bindings_by_use.values_mut().flatten() {
            bindings.finish(
                &mut self.narrowing_constraints,
                &mut self.reachability_constraints,
            );
        }
        for (_, info) in &reachability.ranges {
            self.reachability_constraints.mark_used(info.reachability);
        }
        self.reachability_constraints
            .mark_used(reachability.end_of_scope);
        for enclosing_snapshot in &enclosing_snapshots {
            // Bindings are already marked above.
            if let InternedEnclosingSnapshotId::Constraint(constraint) = enclosing_snapshot {
                self.narrowing_constraints.mark_used(*constraint);
            }
        }
        let multi_bindings_by_use = MultiBindingsByUse::from_map(self.multi_bindings_by_use);
        let loop_headers = self.loop_headers;
        let mut boolean_test_roots = self.boolean_test_roots;
        // In `body if test else other`, we visit `test` before `body`, but node indices follow
        // source order. Sort the recorded IDs so root membership can use binary search.
        boolean_test_roots.sort_unstable();
        let extra = (has_uses
            || !member_states.is_empty()
            || !enclosing_snapshots.is_empty()
            || !loop_headers.is_empty()
            || !boolean_test_roots.is_empty())
        .then(|| {
            Box::new(UseDefMapExtra {
                bindings_by_use,
                if_chain_start_by_use,
                multi_bindings_by_use,
                member_states,
                enclosing_snapshots: enclosing_snapshots.into(),
                loop_headers: loop_headers.into(),
                boolean_test_roots: boolean_test_roots.into_boxed_slice(),
            })
        });
        let predicates = self.predicates.build();
        let predicate_narrowing_targets =
            PredicateNarrowingTargets::from_entries(self.predicate_narrowing_targets);
        let reachability_constraints = self.reachability_constraints.build();
        let narrowing_constraints = self.narrowing_constraints.build();
        let constraint_tables = (!reachability_constraints.used_interiors().is_empty()
            || !narrowing_constraints.is_empty())
        .then(|| {
            Box::new(ConstraintTables {
                predicates,
                predicate_narrowing_targets,
                reachability_constraints,
                narrowing_constraints,
            })
        });
        let all_definitions = RetainedDefinitions::new(self.all_definitions);

        UseDefMap {
            all_definitions,
            constraint_tables,
            interned_bindings,
            interned_declarations,
            definitions_by_definition,
            symbol_states,
            extra,
            reachability,
        }
    }

    /// Retains reachable definitions without duplicating their initial unbound/undeclared entries.
    fn intern_reachable_place_states<I: Idx>(
        end_of_scope: IndexVec<I, InternedPlaceStateId>,
        reachable: IndexVec<I, ReachableDefinitions>,
        place_state_interner: &mut PlaceStateInterner,
        reachability_constraints: &mut ReachabilityConstraintsBuilder,
    ) -> FrozenIndexVec<I, RetainedPlaceStates> {
        assert_eq!(end_of_scope.len(), reachable.len());

        end_of_scope
            .into_iter()
            .zip(reachable)
            .map(|(end_of_scope, definitions)| {
                let ReachableDefinitions {
                    initial_reachability,
                    bindings,
                    declarations,
                } = definitions;
                // The implicit entries are reconstructed by iterators, so their constraint does
                // not appear in the binding/declaration tables visited during compaction.
                reachability_constraints.mark_used(initial_reachability);

                // A place with one declaration commonly has identical end-of-scope and reachable
                // declarations after removing the initial undeclared entry. Compare this pair
                // directly because end-of-scope declarations are not all interned.
                let declarations_id = if place_state_interner
                    .interned_declarations
                    .get(end_of_scope.declarations_id())
                    == declarations.as_slice()
                {
                    end_of_scope.declarations_id()
                } else {
                    place_state_interner.intern_declarations(&declarations)
                };
                RetainedPlaceStates {
                    end_of_scope,
                    reachable: InternedPlaceStateId(
                        place_state_interner.intern_bindings(&bindings),
                        declarations_id,
                    ),
                    initial_reachability,
                }
            })
            .collect()
    }

    fn intern_definitions_by_definition(
        definitions_by_definition: FxHashMap<
            Definition<'db>,
            DefinitionsAtDefinition<Bindings, Declarations>,
        >,
        place_state_interner: &mut PlaceStateInterner,
    ) -> FrozenMap<
        Definition<'db>,
        DefinitionsAtDefinition<InternedBindingsId, InternedDeclarationsId>,
    > {
        let mut interned_ids_by_definition = Vec::with_capacity(definitions_by_definition.len());

        // Keep the builder map hash-based because it is updated for every definition. We only need
        // stable iteration here, where insertion order determines the generated interned IDs.
        let mut definitions_by_definition =
            definitions_by_definition.into_iter().collect::<Vec<_>>();
        definitions_by_definition.sort_unstable_by_key(|(definition, _)| *definition);

        for (
            definition,
            DefinitionsAtDefinition {
                bindings,
                declarations,
            },
        ) in definitions_by_definition
        {
            let bindings = place_state_interner.intern_bindings(&bindings);
            let declarations = declarations
                .map(|declarations| place_state_interner.intern_declarations(&declarations));
            interned_ids_by_definition.push((
                definition,
                DefinitionsAtDefinition {
                    bindings,
                    declarations,
                },
            ));
        }

        FrozenMap::from_entries(interned_ids_by_definition)
    }

    fn intern_enclosing_snapshots(
        enclosing_snapshots: EnclosingSnapshots,
        place_state_interner: &mut PlaceStateInterner,
    ) -> IndexVec<ScopedEnclosingSnapshotId, InternedEnclosingSnapshotId> {
        let mut interned_ids_by_snapshot: IndexVec<
            ScopedEnclosingSnapshotId,
            InternedEnclosingSnapshotId,
        > = IndexVec::with_capacity(enclosing_snapshots.len());

        for snapshot in enclosing_snapshots {
            let interned_id = match snapshot {
                EnclosingSnapshot::Bindings(bindings) => {
                    let interned_bindings_id = place_state_interner.intern_bindings(&bindings);
                    InternedEnclosingSnapshotId::Bindings(interned_bindings_id)
                }
                EnclosingSnapshot::Constraint(constraint) => {
                    InternedEnclosingSnapshotId::Constraint(constraint)
                }
            };
            interned_ids_by_snapshot.push(interned_id);
        }

        interned_ids_by_snapshot
    }
}
