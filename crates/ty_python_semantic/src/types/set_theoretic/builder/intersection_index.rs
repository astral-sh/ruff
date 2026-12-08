//! Index intersections in a union by which bounds they exclude.
//!
//! For example, `A & B & ~C` and `A & ~B & ~C` mention the same classes but
//! disagree on `B`. If the classes are unrelated and can overlap pairwise,
//! union simplification keeps both members. Neither member subsumes the other,
//! and merging disjoint exclusions requires equal positives. With at least
//! two such bounds, neither member covers a whole bound, so it cannot restore
//! the other's exclusions. The incoming member must have an exclusion so its
//! complement includes a whole bound as well.
//!
//! An attribute test introduces a protocol requiring a single read-only
//! member of type `object`. After several pairs of tests fail, each arm
//! excludes one attribute from each pair. We can also index these arms by
//! their exclusions when the attributes can vary independently.

use std::collections::BTreeSet;
use std::hash::BuildHasher;
use std::ops::Range;

use ruff_python_ast::helpers::is_dunder;
use rustc_hash::FxBuildHasher;
use smallvec::SmallVec;

use super::{IndexedRun, UnionBuilder, UnionElement, WIDE_UNION};
use crate::place::builtins_module_scope;
use crate::types::instance::Protocol;
use crate::types::protocol_class::ProtocolInterface;
use crate::types::{ClassBase, ClassLiteral, ClassType, IntersectionType, KnownClass, Type};
use crate::{Db, Program, ProgramEnvironment};

#[derive(Clone, Default)]
pub(super) struct NominalIntersectionIndex {
    masks: IndexedRun<u64>,
    independent: Option<bool>,
}

impl<'db> UnionBuilder<'db> {
    pub(super) fn skippable_intersections(
        &mut self,
        incoming: IntersectionType<'db>,
    ) -> Option<Range<usize>> {
        const ANCHOR: usize = WIDE_UNION - 1;

        let db = self.db;
        // Let the ordinary scan handle an immediate duplicate before we walk the bounds.
        if self.cycle_recovery
            || matches!(self.elements[0], UnionElement::Type(Type::Intersection(first)) if first == incoming)
            || incoming.negative(db).is_empty()
        {
            return None;
        }

        // Use the member that first made the union wide as a stable reference.
        // This lets subsequent appends reuse both the keys and the proof.
        let UnionElement::Type(Type::Intersection(bounds)) = self.elements[ANCHOR] else {
            return None;
        };
        let bound_count = bounds.positive(db).len() + bounds.negative(db).len();
        if self.elements.len() + 1 < bound_count {
            return None;
        }

        let attribute_key = |member| attribute_key(db, &self.env, bounds, member);
        if let Some(key) = attribute_key(incoming) {
            let attributes = self
                .checks
                .get_or_insert_default()
                .attribute_intersections
                .get_or_insert_default();
            attributes.extend(&self.elements, ANCHOR, |_, member| {
                attribute_key(member.as_intersection()?)
            });
            return Some(attributes.range.start..attributes.first_candidate(key));
        }

        let mask = exclusion_mask(db, bounds, incoming)?;
        let index = self
            .checks
            .get_or_insert_default()
            .nominal_intersections
            .get_or_insert_default();
        if index.independent == Some(false) {
            return None;
        }
        index.masks.extend(&self.elements, ANCHOR, |_, member| {
            exclusion_mask(db, bounds, member.as_intersection()?)
        });
        let skip = index.masks.range.start..index.masks.first_candidate(mask);

        // Proving independence compares every pair of bounds. Wait until the
        // run plus the incoming member has at least that many member pairs.
        if index.independent.is_none() && skip.len() + 1 < bound_count {
            return None;
        }
        let independent = index.independent.get_or_insert_with(|| {
            has_independent_nominal_bounds(db, self.env.program(db), bounds)
        });
        independent.then_some(skip)
    }
}

/// Use one member's order as coordinates, independent of the insertion order
/// of the bounds in the other intersections. Fall back for larger families.
fn exclusion_mask<'db>(
    db: &'db dyn Db,
    bounds: IntersectionType<'db>,
    member: IntersectionType<'db>,
) -> Option<u64> {
    let count = bounds.positive(db).len() + bounds.negative(db).len();
    let positive = member.positive(db);
    let negative = member.negative(db);
    if count > u64::BITS as usize || count != positive.len() + negative.len() {
        return None;
    }

    let mut mask = 0;
    for (bit, bound) in bounds
        .iter_positive(db)
        .chain(bounds.iter_negative(db))
        .enumerate()
    {
        match (positive.contains(&bound), negative.contains(&bound)) {
            (true, false) => {}
            (false, true) => mask |= 1 << bit,
            _ => return None,
        }
    }
    Some(mask)
}

/// Check that a family of nominal bounds can be assigned independent signs
/// for the purpose of union simplification. No class implies another class
/// or its exclusion. In particular, with at least two signed bounds, no
/// member covers an entire bound, and none is disjoint from its own positives.
#[salsa::tracked(
    returns(copy),
    cycle_result=|_, _, _, _| false,
    heap_size=ruff_memory_usage::heap_size,
)]
fn has_independent_nominal_bounds<'db>(
    db: &'db dyn Db,
    program: Program<'db>,
    intersection: IntersectionType<'db>,
) -> bool {
    let env = ProgramEnvironment::from_program(program);
    let type_class = KnownClass::Type.to_class_literal(db, &env);
    let mut classes = SmallVec::<[_; 8]>::new();

    for bound in intersection
        .iter_positive(db)
        .chain(intersection.iter_negative(db))
    {
        // Generic bases and custom metaclasses can compare types recursively,
        // using a recursion guard shared across bounds of the intersection.
        let Type::NominalInstance(instance) = bound else {
            return false;
        };
        if instance.is_object() || instance.tuple_spec(db, &env).is_some() {
            return false;
        }
        let class = instance.class(db, &env);
        if !class.iter_mro(db).all(|base| {
            matches!(
                base,
                ClassBase::Class(ClassType::NonGeneric(ClassLiteral::Static(_)))
            )
        }) || class.inferred_metaclass(db).for_inheritance(db, &env) != type_class
        {
            return false;
        }

        for &other in &classes {
            if !instance.has_unrelated_class(db, other)
                || bound.is_disjoint_from(db, &env, Type::NominalInstance(other))
            {
                return false;
            }
        }
        classes.push(instance);
    }
    classes.len() >= 2
}

/// Consider `~A & ~B` and `~A & ~C` for independent attribute tests.
/// An object with B alone satisfies the second arm, and one with C alone
/// satisfies the first. This holds for any distinct sets of exclusions of
/// equal size with the same required attributes. An object with all the
/// attributes satisfies neither arm, and any two excluded attributes can
/// coexist, so the arms cannot restore or merge one another's exclusions.
fn attribute_key<'db>(
    db: &'db dyn Db,
    env: &ProgramEnvironment<'db>,
    bounds: IntersectionType<'db>,
    member: IntersectionType<'db>,
) -> Option<u64> {
    if member.negative(db).len() != bounds.negative(db).len()
        || member.positive(db) != bounds.positive(db)
    {
        return None;
    }

    // All members have the same positive terms. Under union redundancy, a
    // shared `Any` or `Unknown` neither implies nor rules out an attribute.
    let positive = member
        .iter_positive(db)
        .filter(|term| *term != Type::any() && *term != Type::unknown());

    // Reordered exclusions must get the same key. Collisions just leave
    // more work to the ordinary scan.
    let mut names = BTreeSet::new();
    for term in positive.chain(member.iter_negative(db)) {
        let Protocol::Synthesized(protocol) = term.as_protocol_instance()?.inner else {
            return None;
        };
        let interface = protocol.interface();
        if interface.program(db) != env.program(db)
            || !names.insert(independent_attribute_hash(db, interface)?)
        {
            return None;
        }
    }
    Some(FxBuildHasher.hash_one(names))
}

#[salsa::tracked(
    returns(copy),
    cycle_result=|_, _, _| None,
    heap_size=ruff_memory_usage::heap_size,
)]
fn independent_attribute_hash<'db>(
    db: &'db dyn Db,
    interface: ProtocolInterface<'db>,
) -> Option<u64> {
    let name = interface.single_readonly_member(db, Type::object())?;
    let env = ProgramEnvironment::from_program(interface.program(db));
    // An ordinary attribute absent from object can be independently supplied
    // by its subclasses. In custom builtins, even resolving an attribute can
    // depend on the result of the narrowing we're evaluating.
    if is_dunder(name)
        || !builtins_module_scope(db, &env)?
            .file(db)
            .path(db)
            .is_vendored_path()
        || ClassType::object(db, &env)
            .static_class_literal(db)?
            .is_final(db)
        || !Type::object().member(db, &env, name).place.is_undefined()
    {
        return None;
    }
    Some(FxBuildHasher.hash_one(name))
}
