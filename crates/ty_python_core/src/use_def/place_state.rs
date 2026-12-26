//! Track live bindings per place, applicable constraints per binding, and live declarations.
//!
//! These data structures operate entirely on scope-local newtype-indices for definitions and
//! constraints, referring to their location in the `all_definitions` and `all_constraints`
//! indexvecs in [`super::UseDefMapBuilder`].
//!
//! We need to track arbitrary associations between bindings and constraints, not just a single set
//! of currently dominating constraints (where "dominating" means "control flow must have passed
//! through it to reach this point"), because we can have dominating constraints that apply to some
//! bindings but not others, as in this code:
//!
//! ```python
//! x = 1 if flag else None
//! if x is not None:
//!     if flag2:
//!         x = 2 if flag else None
//!     x
//! ```
//!
//! The `x is not None` constraint dominates the final use of `x`, but it applies only to the first
//! binding of `x`, not the second, so `None` is a possible value for `x`.
//!
//! And we can't just track, for each binding, an index into a list of dominating constraints,
//! either, because we can have bindings which are still visible, but subject to constraints that
//! are no longer dominating, as in this code:
//!
//! ```python
//! x = 0
//! if flag1:
//!     x = 1 if flag2 else None
//!     assert x is not None
//! x
//! ```
//!
//! From the point of view of the final use of `x`, the `x is not None` constraint no longer
//! dominates, but it does dominate the `x = 1 if flag2 else None` binding, so we have to keep
//! track of that.
//!
//! The data structures use `IndexVec` arenas to store all data compactly and contiguously, while
//! supporting very cheap clones.
//!
//! Tracking live declarations is simpler, since narrowing constraints are not involved, but
//! otherwise very similar to tracking live bindings.
//!
//! We also store tagged entries for member and wildcard imports, whose source might be `Final`.
//! Semantic indexing cannot determine whether the imported value is actually `Final`, so type
//! inference checks these entries later. Imports are bindings, not type declarations, but an
//! inherited `Final` constrains later assignments even after an ordinary assignment replaces the
//! imported value binding. Reusing declaration flow preserves this metadata and gives it the same
//! reachability and branch-merging behavior without another flow channel. These entries neither
//! establish nor shadow a declared type, and the use-def map exposes them through separate
//! imported-`Final` queries.

use itertools::{EitherOrBoth, Itertools};
use ruff_index::newtype_index;
use thin_vec::{ThinVec, thin_vec};

use super::ClassNamePaths;
use crate::ReachabilityConstraintsBuilder;
use crate::narrowing_constraints::{NarrowingConstraintsBuilder, ScopedNarrowingConstraint};
use crate::predicate::ScopedPredicateId;
use crate::reachability_constraints::ScopedReachabilityConstraintId;

/// An index into a scope's use-def history. A combined definition can have separate declaration
/// and binding entries when they take effect at different points in control flow.
#[newtype_index]
#[derive(Ord, PartialOrd, get_size2::GetSize)]
pub struct ScopedDefinitionId;

impl ScopedDefinitionId {
    /// A special ID that is used to describe an implicit start-of-scope state. When
    /// we see that this definition is live, we know that the place is (possibly)
    /// unbound or undeclared at a given usage site.
    /// When creating a use-def-map builder, we always add an empty `DefinitionState::Undefined` definition
    /// at index 0, so this ID is always present.
    pub(super) const UNBOUND: ScopedDefinitionId = ScopedDefinitionId::from_u32(0);

    pub(crate) fn is_unbound(self) -> bool {
        self == Self::UNBOUND
    }
}

/// A place usually has one live definition, even after merging branches that only
/// change its constraints. Keep that value inline to make branch snapshots cheap.
#[derive(Clone, Debug, Default, PartialEq, Eq, Hash, get_size2::GetSize)]
enum LiveDefinitions<T> {
    #[default]
    Empty,
    Single(T),
    // Always contains at least two definitions so equality is independent of history.
    Multiple(ThinVec<T>),
}

impl<T: Copy> LiveDefinitions<T> {
    fn as_slice(&self) -> &[T] {
        match self {
            Self::Empty => &[],
            Self::Single(value) => std::slice::from_ref(value),
            Self::Multiple(values) => values,
        }
    }

    fn as_mut_slice(&mut self) -> &mut [T] {
        match self {
            Self::Empty => &mut [],
            Self::Single(value) => std::slice::from_mut(value),
            Self::Multiple(values) => values,
        }
    }

    fn push(&mut self, value: T) {
        match self {
            Self::Empty => *self = Self::Single(value),
            Self::Single(first) => *self = Self::Multiple(thin_vec![*first, value]),
            Self::Multiple(values) => values.push(value),
        }
    }

    fn retain(&mut self, keep: impl Fn(&T) -> bool) {
        match self {
            Self::Single(value) if !keep(value) => *self = Self::Empty,
            Self::Multiple(values) => {
                values.retain(keep);
                match values.as_slice() {
                    [] => *self = Self::Empty,
                    [value] => *self = Self::Single(*value),
                    _ => {}
                }
            }
            _ => {}
        }
    }
}

/// Merges two lists sorted by definition ID, combining constraints for shared definitions.
fn merge_definitions<T: Copy>(
    left: &mut LiveDefinitions<T>,
    right: &[T],
    id: impl Fn(&T) -> ScopedDefinitionId,
    mut combine: impl FnMut(&mut T, &T),
) {
    // Branches often change only the constraints on a place. When the
    // definitions line up, keep the existing list and update it in place.
    let current = left.as_mut_slice();
    if current.len() == right.len() && current.iter().zip(right).all(|(a, b)| id(a) == id(b)) {
        for (a, b) in current.iter_mut().zip(right) {
            combine(a, b);
        }
        return;
    }

    let previous = std::mem::take(left);
    for pair in previous
        .as_slice()
        .iter()
        .copied()
        .merge_join_by(right.iter().copied(), |a, b| id(a).cmp(&id(b)))
    {
        left.push(match pair {
            EitherOrBoth::Both(mut a, b) => {
                combine(&mut a, &b);
                a
            }
            EitherOrBoth::Left(value) | EitherOrBoth::Right(value) => value,
        });
    }
}

/// Live declarations for a single place at some point in control flow, with their
/// corresponding reachability constraints.
#[derive(Clone, Debug, Default, PartialEq, Eq, Hash, get_size2::GetSize)]
pub(super) struct Declarations {
    /// A list of live declarations for this place, sorted by their `ScopedDefinitionId`.
    live_declarations: LiveDefinitions<LiveDeclaration>,
}

/// One of the live declarations for a single place at some point in control flow.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, get_size2::GetSize)]
pub(super) struct LiveDeclaration {
    declaration: PackedDeclarationId,
    pub(super) reachability_constraint: ScopedReachabilityConstraintId,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, get_size2::GetSize)]
struct PackedDeclarationId(u32);

impl PackedDeclarationId {
    // Use the high bit to distinguish imported qualifiers without increasing the size of every
    // declaration. Scope-local IDs retain 31 bits.
    const IMPORTED_QUALIFIER: u32 = 1 << 31;
    const DEFINITION_MASK: u32 = !Self::IMPORTED_QUALIFIER;

    fn new(declaration: ScopedDefinitionId, is_imported_qualifier: bool) -> Self {
        let declaration = declaration.as_u32();
        assert_eq!(
            declaration & Self::IMPORTED_QUALIFIER,
            0,
            "scopes cannot contain more than 2^31 definitions"
        );

        let qualifier_bit = if is_imported_qualifier {
            Self::IMPORTED_QUALIFIER
        } else {
            0
        };

        Self(declaration | qualifier_bit)
    }

    const fn definition(self) -> ScopedDefinitionId {
        ScopedDefinitionId::from_u32(self.0 & Self::DEFINITION_MASK)
    }

    const fn is_imported_qualifier(self) -> bool {
        self.0 & Self::IMPORTED_QUALIFIER != 0
    }
}

impl LiveDeclaration {
    fn new(
        declaration: ScopedDefinitionId,
        reachability_constraint: ScopedReachabilityConstraintId,
        is_imported_qualifier: bool,
    ) -> Self {
        Self {
            declaration: PackedDeclarationId::new(declaration, is_imported_qualifier),
            reachability_constraint,
        }
    }

    pub(super) const fn declaration(self) -> ScopedDefinitionId {
        self.declaration.definition()
    }

    pub(super) const fn is_imported_qualifier(self) -> bool {
        self.declaration.is_imported_qualifier()
    }
}

static_assertions::assert_eq_size!(LiveDeclaration, [u32; 2]);

pub(super) type LiveDeclarationsIterator<'a> = std::slice::Iter<'a, LiveDeclaration>;

/// What happens to any preexisting definitions when a new binding of the same place is added.
/// `AreShadowed` is how normal assignments behave, but we model some features (loop headers,
/// `nonlocal` writes from nested scopes) as "synthetic" bindings that don't shadow other bindings.
#[derive(Clone, Copy, Debug)]
pub(crate) enum PreviousDefinitions {
    AreShadowed,
    AreKept,
}

/// What will happen to a definition if/when a when a new binding of the same place is added later.
/// `ShadowThisOne` is how normal assignments behave, and it's also how some "synthetic" bindings
/// behave (loop headers), but there are other synthetic bindings (nested `nonlocal` writes) that
/// cannot be shadowed.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, get_size2::GetSize)]
pub(crate) enum FutureDefinitions {
    ShadowThisOne,
    DontShadowThisOne,
}

impl PreviousDefinitions {
    fn are_shadowed(self) -> bool {
        matches!(self, PreviousDefinitions::AreShadowed)
    }
}

impl Declarations {
    pub(super) fn undeclared_reachability_constraint(
        &self,
    ) -> Option<ScopedReachabilityConstraintId> {
        let [declaration] = self.live_declarations.as_slice() else {
            return None;
        };

        (declaration.declaration() == ScopedDefinitionId::UNBOUND)
            .then_some(declaration.reachability_constraint)
    }

    pub(super) fn is_always_undeclared(&self) -> bool {
        self.undeclared_reachability_constraint()
            == Some(ScopedReachabilityConstraintId::ALWAYS_TRUE)
    }

    pub(super) fn undeclared(reachability_constraint: ScopedReachabilityConstraintId) -> Self {
        let initial_declaration =
            LiveDeclaration::new(ScopedDefinitionId::UNBOUND, reachability_constraint, false);
        Self {
            live_declarations: LiveDefinitions::Single(initial_declaration),
        }
    }

    /// Record a newly-encountered declaration for this place.
    pub(super) fn record_declaration(
        &mut self,
        declaration: ScopedDefinitionId,
        reachability_constraint: ScopedReachabilityConstraintId,
        previous_definitions: PreviousDefinitions,
    ) {
        if previous_definitions.are_shadowed() {
            // A real declaration replaces all earlier declarations, including imported qualifiers.
            self.live_declarations = LiveDefinitions::Empty;
        }
        self.live_declarations.push(LiveDeclaration::new(
            declaration,
            reachability_constraint,
            false,
        ));
    }

    /// Record an import that may contribute qualifiers without declaring a type.
    ///
    /// Imports replace earlier imported qualifiers, but keep real declarations and the undeclared
    /// sentinel so that an existing annotation or the absence of one remains visible.
    pub(super) fn record_imported_qualifier(
        &mut self,
        declaration: ScopedDefinitionId,
        reachability_constraint: ScopedReachabilityConstraintId,
        previous_definitions: PreviousDefinitions,
    ) {
        if previous_definitions.are_shadowed() {
            self.clear_imported_qualifiers();
        }

        self.live_declarations.push(LiveDeclaration::new(
            declaration,
            reachability_constraint,
            true,
        ));
    }

    fn clear_imported_qualifiers(&mut self) {
        self.live_declarations
            .retain(|declaration| !declaration.is_imported_qualifier());
    }

    /// Add given reachability constraint to all live declarations.
    fn record_reachability_constraint(
        &mut self,
        reachability_constraints: &mut ReachabilityConstraintsBuilder,
        constraint: ScopedReachabilityConstraintId,
    ) {
        for declaration in self.live_declarations.as_mut_slice() {
            declaration.reachability_constraint = reachability_constraints
                .add_and_constraint(declaration.reachability_constraint, constraint);
        }
    }

    pub(super) fn as_slice(&self) -> &[LiveDeclaration] {
        self.live_declarations.as_slice()
    }

    fn merge(&mut self, b: &Self, reachability_constraints: &mut ReachabilityConstraintsBuilder) {
        merge_definitions(
            &mut self.live_declarations,
            b.live_declarations.as_slice(),
            |d| d.declaration(),
            |a, b| {
                debug_assert_eq!(a.is_imported_qualifier(), b.is_imported_qualifier());
                a.reachability_constraint = reachability_constraints
                    .add_or_constraint(a.reachability_constraint, b.reachability_constraint);
            },
        );
    }
}

/// A snapshot of a place state that can be used to resolve a reference in a nested scope.
/// When a nested scope skips a class namespace, only the outer name's narrowing
/// survives, but writes to the outer object's members remain visible.
#[derive(Clone, Debug, PartialEq, Eq, Hash, get_size2::GetSize)]
pub(super) enum EnclosingSnapshot {
    Constraint(ScopedNarrowingConstraint),
    Bindings(Bindings),
}

/// Live bindings for a single place at some point in control flow. Each live binding comes
/// with a set of narrowing constraints and a reachability constraint.
#[derive(Clone, Debug, Default, PartialEq, Eq, Hash, get_size2::GetSize)]
pub(super) struct Bindings {
    /// Narrowing of the outer name on paths where a class attribute shadows it. Nested
    /// scopes skip class attributes, so they still need this constraint. On other paths
    /// the live `UNBOUND` binding continues to accumulate narrowing. A non-shadowing
    /// binding alone contributes `Some(ALWAYS_FALSE)`, not `None`, so merging it with
    /// an assignment preserves the narrowing saved on the assignment's path.
    shadowed_narrowing: Option<ScopedNarrowingConstraint>,
    /// A list of live bindings for this place, sorted by their `ScopedDefinitionId`
    live_bindings: LiveDefinitions<LiveBinding>,
}

impl Bindings {
    pub(super) fn is_always_unbound(&self) -> bool {
        let [binding] = self.live_bindings.as_slice() else {
            return false;
        };
        self.shadowed_narrowing.is_none()
            && binding.binding() == ScopedDefinitionId::UNBOUND
            && binding.narrowing_constraint == ScopedNarrowingConstraint::ALWAYS_TRUE
            && binding.reachability_constraint == ScopedReachabilityConstraintId::ALWAYS_TRUE
            && binding.can_be_shadowed() == FutureDefinitions::ShadowThisOne
    }

    fn live_unbound(&self) -> Option<&LiveBinding> {
        // Bindings are sorted by definition ID, and `UNBOUND` has ID zero.
        self.live_bindings
            .as_slice()
            .first()
            .filter(|binding| binding.binding().is_unbound())
    }

    /// Returns the narrowing visible to a nested scope. A class can shadow the
    /// outer name on one path while leaving it visible on another.
    pub(super) fn unbound_narrowing_constraint(
        &self,
        narrowing: &mut NarrowingConstraintsBuilder,
    ) -> ScopedNarrowingConstraint {
        if let Some(saved) = self.shadowed_narrowing {
            return self.live_unbound().map_or(saved, |live| {
                narrowing.add_or_constraint(saved, live.narrowing_constraint)
            });
        }
        self.live_bindings.as_slice().first().map_or(
            ScopedNarrowingConstraint::ALWAYS_TRUE,
            LiveBinding::narrowing_constraint,
        )
    }

    pub(super) fn finish(
        &mut self,
        narrowing_constraints: &mut NarrowingConstraintsBuilder,
        reachability_constraints: &mut ReachabilityConstraintsBuilder,
    ) {
        if let LiveDefinitions::Multiple(bindings) = &mut self.live_bindings {
            bindings.shrink_to_fit();
        }
        for binding in self.live_bindings.as_slice() {
            reachability_constraints.mark_used(binding.reachability_constraint);
            narrowing_constraints.mark_used(binding.narrowing_constraint);
        }
    }
}

/// One of the live bindings for a single place at some point in control flow.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, get_size2::GetSize)]
pub struct LiveBinding {
    binding: PackedDefinitionId,
    narrowing_constraint: ScopedNarrowingConstraint,
    reachability_constraint: ScopedReachabilityConstraintId,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, get_size2::GetSize)]
struct PackedDefinitionId(u32);

impl PackedDefinitionId {
    // Scope-local definition IDs cannot practically use the high bit, so retain the shadowing
    // policy there instead of adding a byte plus padding to every `LiveBinding`.
    const DONT_SHADOW: u32 = 1 << 31;
    const DEFINITION_MASK: u32 = !Self::DONT_SHADOW;

    fn new(binding: ScopedDefinitionId, can_be_shadowed: FutureDefinitions) -> Self {
        let binding = binding.as_u32();
        assert_eq!(
            binding & Self::DONT_SHADOW,
            0,
            "scopes cannot contain more than 2^31 definitions"
        );
        Self(
            binding
                | match can_be_shadowed {
                    FutureDefinitions::ShadowThisOne => 0,
                    FutureDefinitions::DontShadowThisOne => Self::DONT_SHADOW,
                },
        )
    }

    const fn definition(self) -> ScopedDefinitionId {
        ScopedDefinitionId::from_u32(self.0 & Self::DEFINITION_MASK)
    }

    const fn can_be_shadowed(self) -> FutureDefinitions {
        if self.0 & Self::DONT_SHADOW == 0 {
            FutureDefinitions::ShadowThisOne
        } else {
            FutureDefinitions::DontShadowThisOne
        }
    }
}

impl LiveBinding {
    fn new(
        binding: ScopedDefinitionId,
        narrowing_constraint: ScopedNarrowingConstraint,
        reachability_constraint: ScopedReachabilityConstraintId,
        can_be_shadowed: FutureDefinitions,
    ) -> Self {
        Self {
            binding: PackedDefinitionId::new(binding, can_be_shadowed),
            narrowing_constraint,
            reachability_constraint,
        }
    }

    pub const fn binding(&self) -> ScopedDefinitionId {
        self.binding.definition()
    }

    pub const fn narrowing_constraint(&self) -> ScopedNarrowingConstraint {
        self.narrowing_constraint
    }

    pub const fn reachability_constraint(&self) -> ScopedReachabilityConstraintId {
        self.reachability_constraint
    }

    const fn can_be_shadowed(&self) -> FutureDefinitions {
        self.binding.can_be_shadowed()
    }
}

static_assertions::assert_eq_size!(LiveBinding, [u32; 3]);

pub(super) type LiveBindingsIterator<'a> = std::slice::Iter<'a, LiveBinding>;

impl Bindings {
    pub(super) fn unbound(reachability_constraint: ScopedReachabilityConstraintId) -> Self {
        let initial_binding = LiveBinding::new(
            ScopedDefinitionId::UNBOUND,
            ScopedNarrowingConstraint::ALWAYS_TRUE,
            reachability_constraint,
            FutureDefinitions::ShadowThisOne,
        );
        Self {
            shadowed_narrowing: None,
            live_bindings: LiveDefinitions::Single(initial_binding),
        }
    }

    /// Record a newly-encountered binding for this place.
    pub(super) fn record_binding(
        &mut self,
        binding: ScopedDefinitionId,
        reachability_constraint: ScopedReachabilityConstraintId,
        previous_definitions: PreviousDefinitions,
        can_be_shadowed: FutureDefinitions,
    ) {
        // If the new binding is a shadowing type, it replaces previous live bindings in this path
        // (unless they're marked as not shadowable), and has no constraints.
        if previous_definitions.are_shadowed() {
            self.live_bindings
                .retain(|b| b.can_be_shadowed() == FutureDefinitions::DontShadowThisOne);
        }
        self.live_bindings.push(LiveBinding::new(
            binding,
            ScopedNarrowingConstraint::ALWAYS_TRUE,
            reachability_constraint,
            can_be_shadowed,
        ));
    }

    /// Add given constraint to all live bindings.
    fn record_narrowing_constraint(
        &mut self,
        narrowing_constraints: &mut NarrowingConstraintsBuilder,
        constraint: ScopedNarrowingConstraint,
    ) {
        for binding in self.live_bindings.as_mut_slice() {
            binding.narrowing_constraint =
                narrowing_constraints.add_and_constraint(binding.narrowing_constraint, constraint);
        }
    }

    /// Add given reachability constraint to all live bindings.
    fn record_reachability_constraint(
        &mut self,
        reachability_constraints: &mut ReachabilityConstraintsBuilder,
        constraint: ScopedReachabilityConstraintId,
    ) {
        for binding in self.live_bindings.as_mut_slice() {
            binding.reachability_constraint = reachability_constraints
                .add_and_constraint(binding.reachability_constraint, constraint);
        }
    }

    /// Iterate over currently live bindings for this place
    pub(super) fn iter(&self) -> LiveBindingsIterator<'_> {
        self.live_bindings.as_slice().iter()
    }

    pub(super) fn as_slice(&self) -> &[LiveBinding] {
        self.live_bindings.as_slice()
    }

    pub(super) fn merge(
        &mut self,
        b: &Self,
        alternative: Option<ScopedPredicateId>,
        narrowing_constraints: &mut NarrowingConstraintsBuilder,
        reachability_constraints: &mut ReachabilityConstraintsBuilder,
    ) {
        let current = self.shadowed_narrowing;
        let incoming = b.shadowed_narrowing;
        if current != incoming {
            // Unlike live bindings, a shadowed name doesn't acquire new path conditions.
            // If we can later restrict this join, tag its saved narrowing explicitly.
            // A path without a saved constraint contributes only its live `UNBOUND`.
            self.shadowed_narrowing = if let Some(predicate) = alternative {
                Some(narrowing_constraints.add_conditional(
                    predicate,
                    incoming.unwrap_or(ScopedNarrowingConstraint::ALWAYS_FALSE),
                    current.unwrap_or(ScopedNarrowingConstraint::ALWAYS_FALSE),
                ))
            } else {
                current
                    .zip(incoming)
                    .map(|(a, b)| narrowing_constraints.add_or_constraint(a, b))
            };
        }

        self.merge_live_bindings(b, narrowing_constraints, reachability_constraints);
    }

    fn merge_live_bindings(
        &mut self,
        b: &Self,
        narrowing_constraints: &mut NarrowingConstraintsBuilder,
        reachability_constraints: &mut ReachabilityConstraintsBuilder,
    ) {
        merge_definitions(
            &mut self.live_bindings,
            b.live_bindings.as_slice(),
            LiveBinding::binding,
            |a, b| {
                debug_assert_eq!(a.can_be_shadowed(), b.can_be_shadowed());
                // A shared binding can be reached and narrowed through either path.
                a.narrowing_constraint = narrowing_constraints
                    .add_or_constraint(a.narrowing_constraint, b.narrowing_constraint);
                a.reachability_constraint = reachability_constraints
                    .add_or_constraint(a.reachability_constraint, b.reachability_constraint);
            },
        );
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Hash, get_size2::GetSize)]
pub(crate) struct PlaceState {
    declarations: Declarations,
    bindings: Bindings,
    /// Bindings of the original object's member on paths where the class has
    /// shadowed its name. On other paths, `bindings` continues to track changes
    /// to the original object, including narrowing by subsequent predicates.
    shadowed_member: Option<Box<Bindings>>,
}

impl PlaceState {
    /// Return a new [`PlaceState`] representing an unbound, undeclared place.
    pub(super) fn undefined(reachability: ScopedReachabilityConstraintId) -> Self {
        Self {
            declarations: Declarations::undeclared(reachability),
            bindings: Bindings::unbound(reachability),
            shadowed_member: None,
        }
    }

    /// Saves the outer object's member before a class assignment hides it.
    pub(super) fn shadow_member(&mut self, outer: Bindings) {
        self.shadowed_member = Some(Box::new(outer));
    }

    /// Makes the outer object's member live again when the class deletes its local name.
    pub(super) fn restore_member(&mut self, outer: Bindings) {
        self.shadowed_member = None;
        self.bindings = outer;
    }

    /// Returns the bindings of the original object's member across all paths.
    /// `paths` describes the member's root name. `class_local` lists the definitions
    /// to exclude from the result, sorted by definition ID.
    pub(super) fn outer_member_bindings(
        &self,
        paths: &ClassNamePaths,
        class_local: &[ScopedDefinitionId],
        narrowing: &mut NarrowingConstraintsBuilder,
        reachability: &mut ReachabilityConstraintsBuilder,
    ) -> Bindings {
        let mut outer = self.shadowed_member.as_deref().cloned().unwrap_or_default();
        // Filter unreachable bindings from both sets before merging. Otherwise
        // ORing the narrowing constraints for the same definition ID can erase
        // the narrowing of a reachable binding.
        outer.live_bindings.retain(|binding| {
            binding.reachability_constraint != ScopedReachabilityConstraintId::ALWAYS_FALSE
        });

        // The class can bind the name before it first mentions this member. On
        // those paths the original member has no definition in the class.
        let mut saved = ScopedReachabilityConstraintId::ALWAYS_FALSE;
        for binding in outer.iter() {
            saved = reachability.add_or_constraint(saved, binding.reachability_constraint);
        }
        if paths.bound != saved {
            let unsaved = reachability.add_not_constraint(saved);
            let missing = reachability.add_and_constraint(paths.bound, unsaved);
            if missing != ScopedReachabilityConstraintId::ALWAYS_FALSE {
                outer.merge_live_bindings(&Bindings::unbound(missing), narrowing, reachability);
            }
        }

        if paths.unbound != ScopedReachabilityConstraintId::ALWAYS_FALSE {
            let mut live = self.bindings.clone();
            live.record_reachability_constraint(reachability, paths.unbound);
            live.live_bindings.retain(|binding| {
                binding.reachability_constraint != ScopedReachabilityConstraintId::ALWAYS_FALSE
                    && class_local.binary_search(&binding.binding()).is_err()
            });
            outer.merge_live_bindings(&live, narrowing, reachability);
        }
        outer
    }

    /// Record a newly-encountered binding for this place.
    ///
    /// Pass `class_name_narrowing` only for names in class scopes, where nested
    /// scopes can still see the outer name after this binding shadows it.
    pub(super) fn record_binding(
        &mut self,
        binding_id: ScopedDefinitionId,
        reachability_constraint: ScopedReachabilityConstraintId,
        class_name_narrowing: Option<&mut NarrowingConstraintsBuilder>,
        previous_definitions: PreviousDefinitions,
        can_be_shadowed: FutureDefinitions,
    ) {
        debug_assert_ne!(binding_id, ScopedDefinitionId::UNBOUND);
        if let Some(narrowing) = class_name_narrowing
            && self.bindings.live_unbound().is_some()
        {
            if previous_definitions.are_shadowed() {
                self.bindings.shadowed_narrowing =
                    Some(self.bindings.unbound_narrowing_constraint(narrowing));
            } else {
                // A loop header keeps `UNBOUND` live. Don't save its narrowing until
                // an assignment in the loop actually shadows the outer name.
                self.bindings
                    .shadowed_narrowing
                    .get_or_insert(ScopedNarrowingConstraint::ALWAYS_FALSE);
            }
        }
        self.bindings.record_binding(
            binding_id,
            reachability_constraint,
            previous_definitions,
            can_be_shadowed,
        );
    }

    /// Add given constraint to all live bindings.
    pub(super) fn record_narrowing_constraint(
        &mut self,
        narrowing_constraints: &mut NarrowingConstraintsBuilder,
        constraint: ScopedNarrowingConstraint,
    ) {
        self.bindings
            .record_narrowing_constraint(narrowing_constraints, constraint);
    }

    /// Add the given constraint to live bindings that were also present at an earlier use.
    pub(super) fn record_narrowing_constraint_for_bindings_at_use(
        &mut self,
        narrowing_constraints: &mut NarrowingConstraintsBuilder,
        constraint: ScopedNarrowingConstraint,
        bindings_at_use: &Bindings,
    ) {
        for binding in self.bindings.live_bindings.as_mut_slice() {
            if bindings_at_use
                .iter()
                .any(|binding_at_use| binding_at_use.binding() == binding.binding())
            {
                binding.narrowing_constraint = narrowing_constraints
                    .add_and_constraint(binding.narrowing_constraint, constraint);
            }
        }
    }

    /// Applies a pending join to the current constraint of each live binding.
    pub(super) fn map_narrowing_constraints(
        &mut self,
        mut apply: impl FnMut(ScopedNarrowingConstraint) -> ScopedNarrowingConstraint,
    ) {
        for binding in self.bindings.live_bindings.as_mut_slice() {
            binding.narrowing_constraint = apply(binding.narrowing_constraint);
        }
    }

    /// Specializes the live definitions to a single control-flow alternative.
    pub(super) fn restrict(
        &mut self,
        mut reachability: impl FnMut(ScopedReachabilityConstraintId) -> ScopedReachabilityConstraintId,
        mut narrowing: impl FnMut(ScopedNarrowingConstraint) -> ScopedNarrowingConstraint,
    ) {
        for declaration in self.declarations.live_declarations.as_mut_slice() {
            declaration.reachability_constraint = reachability(declaration.reachability_constraint);
        }
        self.declarations.live_declarations.retain(|declaration| {
            declaration.reachability_constraint != ScopedReachabilityConstraintId::ALWAYS_FALSE
        });
        for bindings in
            std::iter::once(&mut self.bindings).chain(self.shadowed_member.as_deref_mut())
        {
            for binding in bindings.live_bindings.as_mut_slice() {
                binding.reachability_constraint = reachability(binding.reachability_constraint);
                binding.narrowing_constraint = narrowing(binding.narrowing_constraint);
            }
            bindings.live_bindings.retain(|binding| {
                binding.reachability_constraint != ScopedReachabilityConstraintId::ALWAYS_FALSE
            });
        }
        self.bindings.shadowed_narrowing = self.bindings.shadowed_narrowing.map(narrowing);
        // If only the unbound path survives, subsequent checks can narrow it directly.
        if self.bindings.shadowed_narrowing == Some(ScopedNarrowingConstraint::ALWAYS_FALSE)
            && let [binding] = self.bindings.as_slice()
            && binding.binding().is_unbound()
        {
            self.bindings.shadowed_narrowing = None;
        }
    }

    /// Add the given constraint to live bindings selected by definition ID.
    pub(super) fn record_narrowing_constraint_for_bindings(
        &mut self,
        narrowing_constraints: &mut NarrowingConstraintsBuilder,
        constraint: ScopedNarrowingConstraint,
        bindings: &[ScopedDefinitionId],
    ) {
        for binding in self.bindings.live_bindings.as_mut_slice() {
            if bindings.contains(&binding.binding()) {
                binding.narrowing_constraint = narrowing_constraints
                    .add_and_constraint(binding.narrowing_constraint, constraint);
            }
        }
    }

    /// Add given reachability constraint to all live bindings.
    pub(super) fn record_reachability_constraint(
        &mut self,
        reachability_constraints: &mut ReachabilityConstraintsBuilder,
        constraint: ScopedReachabilityConstraintId,
    ) {
        self.bindings
            .record_reachability_constraint(reachability_constraints, constraint);
        if let Some(outer) = &mut self.shadowed_member {
            outer.record_reachability_constraint(reachability_constraints, constraint);
        }
        self.declarations
            .record_reachability_constraint(reachability_constraints, constraint);
    }

    /// Record a newly-encountered declaration of this place.
    pub(super) fn record_declaration(
        &mut self,
        declaration_id: ScopedDefinitionId,
        reachability_constraint: ScopedReachabilityConstraintId,
    ) {
        self.declarations.record_declaration(
            declaration_id,
            reachability_constraint,
            PreviousDefinitions::AreShadowed,
        );
    }

    /// Record an import that may contribute qualifiers independently of a declared type.
    pub(super) fn record_imported_qualifier(
        &mut self,
        declaration_id: ScopedDefinitionId,
        reachability_constraint: ScopedReachabilityConstraintId,
    ) {
        self.declarations.record_imported_qualifier(
            declaration_id,
            reachability_constraint,
            PreviousDefinitions::AreShadowed,
        );
    }

    pub(super) fn clear_imported_qualifiers(&mut self) {
        self.declarations.clear_imported_qualifiers();
    }

    /// Merge another [`PlaceState`] into this one.
    pub(super) fn merge(
        &mut self,
        b: &PlaceState,
        alternative: Option<ScopedPredicateId>,
        narrowing_constraints: &mut NarrowingConstraintsBuilder,
        reachability_constraints: &mut ReachabilityConstraintsBuilder,
    ) {
        if let Some(incoming) = &b.shadowed_member {
            self.shadowed_member.get_or_insert_with(Box::default).merge(
                incoming,
                alternative,
                narrowing_constraints,
                reachability_constraints,
            );
        }
        self.bindings.merge(
            &b.bindings,
            alternative,
            narrowing_constraints,
            reachability_constraints,
        );
        self.declarations
            .merge(&b.declarations, reachability_constraints);
    }

    /// Updates reachability if every live binding and declaration starts at `previous`
    /// and the place has no separate bindings for a shadowed member.
    pub(super) fn try_replace_reachability(
        &mut self,
        previous: ScopedReachabilityConstraintId,
        next: ScopedReachabilityConstraintId,
    ) -> bool {
        let bindings = self.bindings.live_bindings.as_mut_slice();
        let declarations = self.declarations.live_declarations.as_mut_slice();
        if self.shadowed_member.is_some()
            || bindings
                .iter()
                .any(|b| b.reachability_constraint != previous)
            || declarations
                .iter()
                .any(|d| d.reachability_constraint != previous)
        {
            return false;
        }

        for binding in bindings {
            binding.reachability_constraint = next;
        }
        for declaration in declarations {
            declaration.reachability_constraint = next;
        }
        true
    }

    /// Return the sole binding and declaration if they share a reachability constraint
    /// and the place has no separate state for a shadowed name or member.
    fn singleton(&self) -> Option<(&LiveBinding, &LiveDeclaration)> {
        let [binding] = self.bindings.live_bindings.as_slice() else {
            return None;
        };
        let [declaration] = self.declarations.live_declarations.as_slice() else {
            return None;
        };
        (self.shadowed_member.is_none()
            && self.bindings.shadowed_narrowing.is_none()
            && binding.reachability_constraint == declaration.reachability_constraint)
            .then_some((binding, declaration))
    }

    /// Return each branch's constraints if both branches retain the same binding and declaration.
    /// Different places can reuse the merged constraints when these inputs and the pending paths
    /// match. In this example, `x` and `y` keep their own definitions but follow the same paths.
    ///
    /// ```python
    /// def f(flag: bool, x: int, y: str):
    ///     if flag:
    ///         pair = (x, y)
    ///     else:
    ///         pair = (y, x)
    ///     return pair
    /// ```
    pub(super) fn singleton_merge_inputs(
        &self,
        other: &Self,
    ) -> Option<(SingletonConstraints, SingletonConstraints)> {
        let (left, left_decl) = self.singleton()?;
        let (right, right_decl) = other.singleton()?;
        (left.binding == right.binding && left_decl.declaration == right_decl.declaration)
            .then(|| (left.into(), right.into()))
    }

    /// Merge a pair accepted by [`Self::singleton_merge_inputs`] after applying both branches'
    /// pending paths. Each path applies the same reachability constraint to its binding and
    /// declaration, so a single OR combines reachability for both.
    pub(super) fn merge_singleton(
        &mut self,
        other: &Self,
        narrowing: &mut NarrowingConstraintsBuilder,
        reachability: &mut ReachabilityConstraintsBuilder,
    ) -> SingletonConstraints {
        let a = &self.bindings.live_bindings.as_slice()[0];
        let b = &other.bindings.live_bindings.as_slice()[0];
        let merged = SingletonConstraints {
            narrowing: narrowing.add_or_constraint(a.narrowing_constraint, b.narrowing_constraint),
            reachability: reachability
                .add_or_constraint(a.reachability_constraint, b.reachability_constraint),
        };
        self.set_singleton_constraints(merged);
        merged
    }

    /// Apply a merged result to a matching singleton, preserving this place's definition IDs.
    pub(super) fn set_singleton_constraints(&mut self, constraints: SingletonConstraints) {
        let binding = &mut self.bindings.live_bindings.as_mut_slice()[0];
        binding.narrowing_constraint = constraints.narrowing;
        binding.reachability_constraint = constraints.reachability;
        self.declarations.live_declarations.as_mut_slice()[0].reachability_constraint =
            constraints.reachability;
    }

    pub(super) fn retain_bindings(&mut self, keep: impl Fn(ScopedDefinitionId) -> bool) {
        self.bindings.live_bindings.retain(|b| keep(b.binding()));
    }

    pub(super) fn bindings(&self) -> &Bindings {
        &self.bindings
    }

    pub(super) fn declarations(&self) -> &Declarations {
        &self.declarations
    }
}

/// The binding's narrowing constraint and the reachability it shares with the declaration.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) struct SingletonConstraints {
    narrowing: ScopedNarrowingConstraint,
    reachability: ScopedReachabilityConstraintId,
}

impl From<&LiveBinding> for SingletonConstraints {
    fn from(binding: &LiveBinding) -> Self {
        Self {
            narrowing: binding.narrowing_constraint,
            reachability: binding.reachability_constraint,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ruff_index::Idx;

    use crate::predicate::ScopedPredicateId;

    #[track_caller]
    fn assert_bindings(place: &PlaceState, expected: &[(u32, ScopedNarrowingConstraint)]) {
        let actual: Vec<(u32, ScopedNarrowingConstraint)> = place
            .bindings()
            .iter()
            .map(|live_binding| {
                (
                    live_binding.binding().as_u32(),
                    live_binding.narrowing_constraint,
                )
            })
            .collect();
        assert_eq!(actual, expected);
    }

    #[track_caller]
    fn assert_declarations(place: &PlaceState, expected: &[&str]) {
        let actual = place
            .declarations()
            .as_slice()
            .iter()
            .map(|live_declaration| {
                let declaration = live_declaration.declaration();
                if declaration == ScopedDefinitionId::UNBOUND {
                    "undeclared".into()
                } else if live_declaration.is_imported_qualifier() {
                    format!("{} (imported qualifier)", declaration.as_u32())
                } else {
                    declaration.as_u32().to_string()
                }
            })
            .collect::<Vec<_>>();
        assert_eq!(actual, expected);
    }

    #[test]
    fn unbound() {
        let sym = PlaceState::undefined(ScopedReachabilityConstraintId::ALWAYS_TRUE);

        assert_bindings(&sym, &[(0, ScopedNarrowingConstraint::ALWAYS_TRUE)]);
    }

    #[test]
    fn with() {
        let mut sym = PlaceState::undefined(ScopedReachabilityConstraintId::ALWAYS_TRUE);
        sym.record_binding(
            ScopedDefinitionId::from_u32(1),
            ScopedReachabilityConstraintId::ALWAYS_TRUE,
            None,
            PreviousDefinitions::AreShadowed,
            FutureDefinitions::ShadowThisOne,
        );

        assert_bindings(&sym, &[(1, ScopedNarrowingConstraint::ALWAYS_TRUE)]);
    }

    #[test]
    fn future_definitions_can_opt_out_of_shadowing() {
        let mut sym = PlaceState::undefined(ScopedReachabilityConstraintId::ALWAYS_TRUE);
        sym.record_binding(
            ScopedDefinitionId::from_u32(1),
            ScopedReachabilityConstraintId::ALWAYS_TRUE,
            None,
            PreviousDefinitions::AreKept,
            FutureDefinitions::DontShadowThisOne,
        );
        sym.record_binding(
            ScopedDefinitionId::from_u32(2),
            ScopedReachabilityConstraintId::ALWAYS_TRUE,
            None,
            PreviousDefinitions::AreShadowed,
            FutureDefinitions::ShadowThisOne,
        );

        assert_bindings(
            &sym,
            &[
                (1, ScopedNarrowingConstraint::ALWAYS_TRUE),
                (2, ScopedNarrowingConstraint::ALWAYS_TRUE),
            ],
        );

        sym.record_binding(
            ScopedDefinitionId::from_u32(3),
            ScopedReachabilityConstraintId::ALWAYS_TRUE,
            None,
            PreviousDefinitions::AreShadowed,
            FutureDefinitions::ShadowThisOne,
        );

        assert_bindings(
            &sym,
            &[
                (1, ScopedNarrowingConstraint::ALWAYS_TRUE),
                (3, ScopedNarrowingConstraint::ALWAYS_TRUE),
            ],
        );
    }

    #[test]
    fn record_constraint() {
        let mut narrowing_constraints = NarrowingConstraintsBuilder::default();
        let mut sym = PlaceState::undefined(ScopedReachabilityConstraintId::ALWAYS_TRUE);
        sym.record_binding(
            ScopedDefinitionId::from_u32(1),
            ScopedReachabilityConstraintId::ALWAYS_TRUE,
            None,
            PreviousDefinitions::AreShadowed,
            FutureDefinitions::ShadowThisOne,
        );
        let atom = narrowing_constraints.add_atom(ScopedPredicateId::new(0));
        sym.record_narrowing_constraint(&mut narrowing_constraints, atom);

        assert_bindings(&sym, &[(1, atom)]);
    }

    #[test]
    fn merge() {
        let mut narrowing_constraints = NarrowingConstraintsBuilder::default();
        let mut reachability_constraints = ReachabilityConstraintsBuilder::default();

        // merging the same definition with the same constraint keeps the constraint
        let mut sym1a = PlaceState::undefined(ScopedReachabilityConstraintId::ALWAYS_TRUE);
        sym1a.record_binding(
            ScopedDefinitionId::from_u32(1),
            ScopedReachabilityConstraintId::ALWAYS_TRUE,
            None,
            PreviousDefinitions::AreShadowed,
            FutureDefinitions::ShadowThisOne,
        );
        let atom0 = narrowing_constraints.add_atom(ScopedPredicateId::new(0));
        sym1a.record_narrowing_constraint(&mut narrowing_constraints, atom0);

        let mut sym1b = PlaceState::undefined(ScopedReachabilityConstraintId::ALWAYS_TRUE);
        sym1b.record_binding(
            ScopedDefinitionId::from_u32(1),
            ScopedReachabilityConstraintId::ALWAYS_TRUE,
            None,
            PreviousDefinitions::AreShadowed,
            FutureDefinitions::ShadowThisOne,
        );
        sym1b.record_narrowing_constraint(&mut narrowing_constraints, atom0);

        sym1a.merge(
            &sym1b,
            None,
            &mut narrowing_constraints,
            &mut reachability_constraints,
        );
        let mut sym1 = sym1a;
        // Same constraint on both sides → OR(atom0, atom0) = atom0
        assert_bindings(&sym1, &[(1, atom0)]);

        // merging the same definition with differing constraints produces OR (not empty)
        let mut sym2a = PlaceState::undefined(ScopedReachabilityConstraintId::ALWAYS_TRUE);
        sym2a.record_binding(
            ScopedDefinitionId::from_u32(2),
            ScopedReachabilityConstraintId::ALWAYS_TRUE,
            None,
            PreviousDefinitions::AreShadowed,
            FutureDefinitions::ShadowThisOne,
        );
        let atom1 = narrowing_constraints.add_atom(ScopedPredicateId::new(1));
        sym2a.record_narrowing_constraint(&mut narrowing_constraints, atom1);

        let mut sym1b = PlaceState::undefined(ScopedReachabilityConstraintId::ALWAYS_TRUE);
        sym1b.record_binding(
            ScopedDefinitionId::from_u32(2),
            ScopedReachabilityConstraintId::ALWAYS_TRUE,
            None,
            PreviousDefinitions::AreShadowed,
            FutureDefinitions::ShadowThisOne,
        );
        let atom2 = narrowing_constraints.add_atom(ScopedPredicateId::new(2));
        sym1b.record_narrowing_constraint(&mut narrowing_constraints, atom2);

        sym2a.merge(
            &sym1b,
            None,
            &mut narrowing_constraints,
            &mut reachability_constraints,
        );
        let sym2 = sym2a;
        // Different constraints: OR(atom1, atom2) produces a new TDD node (not a terminal)
        let merged_constraint = sym2.bindings().iter().next().unwrap().narrowing_constraint;
        assert_ne!(merged_constraint, ScopedNarrowingConstraint::ALWAYS_TRUE);
        assert_ne!(merged_constraint, ScopedNarrowingConstraint::ALWAYS_FALSE);
        assert_ne!(merged_constraint, atom1);
        assert_ne!(merged_constraint, atom2);

        // merging a constrained definition with unbound keeps both
        let mut sym3a = PlaceState::undefined(ScopedReachabilityConstraintId::ALWAYS_TRUE);
        sym3a.record_binding(
            ScopedDefinitionId::from_u32(3),
            ScopedReachabilityConstraintId::ALWAYS_TRUE,
            None,
            PreviousDefinitions::AreShadowed,
            FutureDefinitions::ShadowThisOne,
        );
        let atom3 = narrowing_constraints.add_atom(ScopedPredicateId::new(3));
        sym3a.record_narrowing_constraint(&mut narrowing_constraints, atom3);

        let sym2b = PlaceState::undefined(ScopedReachabilityConstraintId::ALWAYS_TRUE);

        sym3a.merge(
            &sym2b,
            None,
            &mut narrowing_constraints,
            &mut reachability_constraints,
        );
        let sym3 = sym3a;
        let bindings: Vec<_> = sym3
            .bindings()
            .iter()
            .map(|b| (b.binding().as_u32(), b.narrowing_constraint))
            .collect();
        assert_eq!(bindings.len(), 2);
        assert_eq!(bindings[0].0, 0); // unbound
        assert_eq!(bindings[1].0, 3);
        assert_eq!(bindings[1].1, atom3);

        // merging different definitions keeps them each with their existing constraints
        sym1.merge(
            &sym3,
            None,
            &mut narrowing_constraints,
            &mut reachability_constraints,
        );
        let sym = sym1;
        let bindings: Vec<_> = sym
            .bindings()
            .iter()
            .map(|b| (b.binding().as_u32(), b.narrowing_constraint))
            .collect();
        assert_eq!(bindings.len(), 3);
        assert_eq!(bindings[0].0, 0); // unbound
        assert_eq!(bindings[1].0, 1);
        assert_eq!(bindings[1].1, atom0);
        assert_eq!(bindings[2].0, 3);
        assert_eq!(bindings[2].1, atom3);
    }

    #[test]
    fn no_declaration() {
        let sym = PlaceState::undefined(ScopedReachabilityConstraintId::ALWAYS_TRUE);

        assert_declarations(&sym, &["undeclared"]);
    }

    #[test]
    fn record_declaration() {
        let mut sym = PlaceState::undefined(ScopedReachabilityConstraintId::ALWAYS_TRUE);
        sym.record_declaration(
            ScopedDefinitionId::from_u32(1),
            ScopedReachabilityConstraintId::ALWAYS_TRUE,
        );

        assert_declarations(&sym, &["1"]);
    }

    #[test]
    fn record_declaration_override() {
        let mut sym = PlaceState::undefined(ScopedReachabilityConstraintId::ALWAYS_TRUE);
        sym.record_declaration(
            ScopedDefinitionId::from_u32(1),
            ScopedReachabilityConstraintId::ALWAYS_TRUE,
        );
        sym.record_declaration(
            ScopedDefinitionId::from_u32(2),
            ScopedReachabilityConstraintId::ALWAYS_TRUE,
        );

        assert_declarations(&sym, &["2"]);
    }

    #[test]
    fn imported_qualifier_preserves_existing_declaration() {
        let mut sym = PlaceState::undefined(ScopedReachabilityConstraintId::ALWAYS_TRUE);
        sym.record_declaration(
            ScopedDefinitionId::from_u32(1),
            ScopedReachabilityConstraintId::ALWAYS_TRUE,
        );
        sym.record_imported_qualifier(
            ScopedDefinitionId::from_u32(2),
            ScopedReachabilityConstraintId::ALWAYS_TRUE,
        );

        assert_declarations(&sym, &["1", "2 (imported qualifier)"]);

        sym.record_imported_qualifier(
            ScopedDefinitionId::from_u32(3),
            ScopedReachabilityConstraintId::ALWAYS_TRUE,
        );

        assert_declarations(&sym, &["1", "3 (imported qualifier)"]);

        sym.clear_imported_qualifiers();

        assert_declarations(&sym, &["1"]);
    }

    #[test]
    fn imported_qualifier_merge_preserves_alternative_declaration() {
        let mut narrowing_constraints = NarrowingConstraintsBuilder::default();
        let mut reachability_constraints = ReachabilityConstraintsBuilder::default();
        let mut imported = PlaceState::undefined(ScopedReachabilityConstraintId::ALWAYS_TRUE);
        imported.record_imported_qualifier(
            ScopedDefinitionId::from_u32(1),
            ScopedReachabilityConstraintId::ALWAYS_TRUE,
        );

        let mut declared = PlaceState::undefined(ScopedReachabilityConstraintId::ALWAYS_TRUE);
        declared.record_declaration(
            ScopedDefinitionId::from_u32(2),
            ScopedReachabilityConstraintId::ALWAYS_TRUE,
        );

        imported.merge(
            &declared,
            None,
            &mut narrowing_constraints,
            &mut reachability_constraints,
        );

        assert_declarations(&imported, &["undeclared", "1 (imported qualifier)", "2"]);
    }

    #[test]
    fn record_declaration_merge() {
        let mut narrowing_constraints = NarrowingConstraintsBuilder::default();
        let mut reachability_constraints = ReachabilityConstraintsBuilder::default();
        let mut sym = PlaceState::undefined(ScopedReachabilityConstraintId::ALWAYS_TRUE);
        sym.record_declaration(
            ScopedDefinitionId::from_u32(1),
            ScopedReachabilityConstraintId::ALWAYS_TRUE,
        );

        let mut sym2 = PlaceState::undefined(ScopedReachabilityConstraintId::ALWAYS_TRUE);
        sym2.record_declaration(
            ScopedDefinitionId::from_u32(2),
            ScopedReachabilityConstraintId::ALWAYS_TRUE,
        );

        sym.merge(
            &sym2,
            None,
            &mut narrowing_constraints,
            &mut reachability_constraints,
        );

        assert_declarations(&sym, &["1", "2"]);
    }

    #[test]
    fn record_declaration_merge_partial_undeclared() {
        let mut narrowing_constraints = NarrowingConstraintsBuilder::default();
        let mut reachability_constraints = ReachabilityConstraintsBuilder::default();
        let mut sym = PlaceState::undefined(ScopedReachabilityConstraintId::ALWAYS_TRUE);
        sym.record_declaration(
            ScopedDefinitionId::from_u32(1),
            ScopedReachabilityConstraintId::ALWAYS_TRUE,
        );

        let sym2 = PlaceState::undefined(ScopedReachabilityConstraintId::ALWAYS_TRUE);

        sym.merge(
            &sym2,
            None,
            &mut narrowing_constraints,
            &mut reachability_constraints,
        );

        assert_declarations(&sym, &["undeclared", "1"]);
    }

    #[test]
    fn live_definitions_keep_canonical_representation_after_shadowing() {
        for len in 0..5 {
            let mut all = LiveDefinitions::default();
            for id in 0..len {
                all.push(id);
            }
            for mask in 0..(1 << len) {
                let keep = |id: &i32| mask & (1 << id) != 0;
                let mut expected = LiveDefinitions::default();
                for id in (0..len).filter(keep) {
                    expected.push(id);
                }
                let mut actual = all.clone();
                actual.retain(keep);
                assert_eq!(actual, expected);
            }
        }
    }
}
