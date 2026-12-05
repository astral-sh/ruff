//! Index intersections in a union by which bounds they exclude.
//!
//! For example, `A & B & ~C` and `A & ~B & ~C` mention the same classes but
//! disagree on `B`. If the classes are unrelated and can overlap pairwise,
//! union simplification keeps both members. Neither member subsumes the other,
//! and merging disjoint exclusions requires equal positives. With at least
//! two such bounds, neither member covers a whole bound, so it cannot restore
//! the other's exclusions. The incoming member must have an exclusion so its
//! complement includes a whole bound as well.

use std::ops::Range;

use rustc_hash::FxHashMap;
use smallvec::SmallVec;

use super::{UnionBuilder, UnionElement, WIDE_UNION};
use crate::types::{ClassBase, ClassLiteral, ClassType, IntersectionType, KnownClass, Type};
use crate::{Db, Program, ProgramEnvironment};

#[derive(Clone, Default)]
pub(super) struct IntersectionIndex {
    first_by_mask: FxHashMap<u64, usize>,
    run: Range<usize>,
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
        // This lets subsequent appends reuse both the masks and the proof.
        let UnionElement::Type(Type::Intersection(bounds)) = self.elements[ANCHOR] else {
            return None;
        };
        let bound_count = bounds.positive(db).len() + bounds.negative(db).len();
        if self.elements.len() + 1 < bound_count {
            return None;
        }
        let mask = exclusion_mask(db, bounds, incoming)?;
        let index = self
            .checks
            .get_or_insert_default()
            .intersections
            .get_or_insert_default();
        if index.independent == Some(false) {
            return None;
        }
        while let Some(element) = self.elements.get(index.run.end) {
            if let UnionElement::Type(Type::Intersection(existing)) = element
                && let Some(key) = exclusion_mask(db, bounds, *existing)
            {
                index.first_by_mask.entry(key).or_insert(index.run.end);
            } else if index.run.end < ANCHOR {
                // Only index the contiguous run containing the reference.
                index.first_by_mask.clear();
                index.run.start = index.run.end + 1;
            } else {
                break;
            }
            index.run.end += 1;
        }
        let end = index
            .first_by_mask
            .get(&mask)
            .copied()
            .unwrap_or(index.run.end);
        let skip = index.run.start..end;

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
