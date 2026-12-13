use std::sync::Arc;

use ruff_index::{Idx, IndexVec};
use rustc_hash::FxHashSet;
use ty_python_core::rank::{RankBitBox, RankBitBoxVec};

use crate::types::constraints::support::Support;
use crate::types::constraints::variables::Constraint;
use crate::types::constraints::{
    ConstraintId, ConstraintSetStorage, InteriorNode, NodeId, OwnedConstraintSet,
    OwnedConstraintSetInner, SourceOrder, SourceOrderId, SupportId,
};

pub(super) struct OwnedConstraintSetBuilder {
    used_nodes: RankBitBoxVec,
    used_constraints: RankBitBoxVec,
    used_supports: RankBitBoxVec,
    live_support: Option<Support>,
    source_orders: IndexVec<SourceOrderId, SourceOrder>,
}

impl OwnedConstraintSetBuilder {
    pub(super) fn build<'db>(
        storage: &ConstraintSetStorage<'db>,
        root: InteriorNode,
        source_order: SourceOrderId,
    ) -> OwnedConstraintSet<'db> {
        let live_support = storage.node_support(root.node()).cloned();
        Self::build_with_support(storage, root, source_order, live_support)
    }

    /// Preserve the first occurrence of every source constraint for solution selection.
    /// Validation can reintroduce a constraint on a variable absent from the reduced BDD.
    pub(super) fn build_for_projection<'db>(
        storage: &ConstraintSetStorage<'db>,
        root: InteriorNode,
        source_order: SourceOrderId,
    ) -> OwnedConstraintSet<'db> {
        Self::build_with_support(storage, root, source_order, None)
    }

    fn build_with_support<'db>(
        storage: &ConstraintSetStorage<'db>,
        root: InteriorNode,
        source_order: SourceOrderId,
        live_support: Option<Support>,
    ) -> OwnedConstraintSet<'db> {
        let mut builder = Self {
            used_nodes: RankBitBox::bits_with_capacity(storage.nodes.local.len()),
            used_constraints: RankBitBox::bits_with_capacity(storage.constraints.local.len()),
            used_supports: RankBitBox::bits_with_capacity(storage.supports.len()),
            live_support,
            source_orders: IndexVec::default(),
        };
        builder.mark_node_used(storage, root.node());
        let mapped_source_order = builder
            .mark_source_order_used(storage, source_order, &mut FxHashSet::default())
            .expect("non-terminal BDD should have source_order");
        builder.finish(storage, root, mapped_source_order)
    }

    fn mark_node_used(&mut self, storage: &ConstraintSetStorage<'_>, node: NodeId) {
        if node.is_terminal() || self.used_nodes[node.index()] {
            return;
        }
        self.used_nodes.set(node.index(), true);

        let node_support = storage
            .node_support_id(node)
            .expect("node should be non-terminal");
        self.mark_support_used(storage, node_support);

        let interior = storage.interior_node_data(node);
        self.mark_constraint_used(storage, interior.constraint);
        self.mark_node_used(storage, interior.if_true);
        self.mark_node_used(storage, interior.if_uncertain);
        self.mark_node_used(storage, interior.if_false);
    }

    fn mark_constraint_used(
        &mut self,
        storage: &ConstraintSetStorage<'_>,
        constraint: ConstraintId,
    ) {
        if self.used_constraints[constraint.index()] {
            return;
        }
        self.used_constraints.set(constraint.index(), true);

        let constraint_support = storage.constraint_support_id(constraint);
        self.mark_support_used(storage, constraint_support);

        let constraint_data = storage.constraint_data(constraint);
        match constraint_data {
            Constraint::Atomic(_) => {}
        }
    }

    fn mark_support_used(&mut self, _storage: &ConstraintSetStorage<'_>, support: SupportId) {
        self.used_supports.set(support.index(), true);
    }

    fn mark_source_order_used(
        &mut self,
        storage: &ConstraintSetStorage<'_>,
        source_order: SourceOrderId,
        seen_source_orders: &mut FxHashSet<SourceOrderId>,
    ) -> Option<SourceOrderId> {
        // TODO: Deduplicate source-order constraints when constructing a `ConstraintSet`,
        // rather than only when freezing it into an `OwnedConstraintSet`.

        // Later occurrences do not affect the order, but retaining them can prevent
        // recursive queries from converging as their stored trees keep growing.
        // Source-order nodes are interned, so this also deduplicates atomic constraints
        // while avoiding an exponential walk through shared subtrees.
        if !seen_source_orders.insert(source_order) {
            return None;
        }
        let source_order_data = storage.source_order_data(source_order);
        match source_order_data {
            SourceOrder::Ordered(left, right) => {
                let mapped_left = self.mark_source_order_used(storage, left, seen_source_orders);
                let mapped_right = self.mark_source_order_used(storage, right, seen_source_orders);
                match (mapped_left, mapped_right) {
                    (None, None) => None,
                    (None, other) | (other, None) => other,
                    (Some(left), Some(right)) if left == right => Some(left),
                    (Some(left), Some(right)) => {
                        Some(self.source_orders.push(SourceOrder::Ordered(left, right)))
                    }
                }
            }
            SourceOrder::AtomicConstraint(constraint) => {
                // If a constraint is not used anywhere in the BDD, and doesn't mention any
                // typevars that are used in the BDD, we don't have to include it in the compacted
                // source_order list.
                let constraint_support_id = storage.constraint_support_id(constraint.into_inner());
                let constraint_support = storage.support_data(constraint_support_id);
                if !self.used_constraints[constraint.index()]
                    && let Some(live_support) = self.live_support.as_ref()
                    && live_support.is_complete()
                    && constraint_support.is_complete()
                    && !constraint_support.overlaps_with(live_support)
                {
                    return None;
                }

                self.mark_constraint_used(storage, constraint.into_inner());
                self.mark_support_used(storage, constraint_support_id);
                let mapped = self
                    .source_orders
                    .push(SourceOrder::AtomicConstraint(constraint));
                Some(mapped)
            }
        }
    }

    fn finish<'db>(
        mut self,
        storage: &ConstraintSetStorage<'db>,
        root: InteriorNode,
        mapped_source_order: SourceOrderId,
    ) -> OwnedConstraintSet<'db> {
        let largest = self.used_nodes.last_one().map_or(0, |last| last + 1);
        self.used_nodes.truncate(largest);
        let largest = self.used_constraints.last_one().map_or(0, |last| last + 1);
        self.used_constraints.truncate(largest);
        let largest = self.used_supports.last_one().map_or(0, |last| last + 1);
        self.used_supports.truncate(largest);

        let nodes = storage
            .nodes
            .local
            .iter()
            .zip(&self.used_nodes)
            .filter_map(|(node, used)| used.then_some(node.data))
            .collect();
        let node_supports = storage
            .nodes
            .local
            .iter()
            .zip(&self.used_nodes)
            .filter_map(|(node, used)| used.then_some(node.support))
            .collect();
        let node_indices = RankBitBox::from_bits(self.used_nodes);

        let constraints = storage
            .constraints
            .local
            .iter()
            .zip(&self.used_constraints)
            .filter_map(|(constraint, used)| used.then_some(constraint))
            .cloned()
            .collect();
        let constraint_supports = storage
            .constraint_supports
            .iter()
            .zip(&self.used_constraints)
            .filter_map(|(support, used)| used.then_some(support))
            .copied()
            .collect();
        let constraint_indices = RankBitBox::from_bits(self.used_constraints);

        let supports = storage
            .supports
            .iter()
            .zip(&self.used_supports)
            .filter_map(|(support, used)| used.then_some(support))
            .cloned()
            .collect();
        let support_indices = RankBitBox::from_bits(self.used_supports);

        OwnedConstraintSet {
            node: root.node(),
            source_order: Some(mapped_source_order),
            inner: Some(Arc::new(OwnedConstraintSetInner {
                constraints,
                constraint_supports,
                constraint_indices,
                typevars: storage.typevars.clone(),
                nodes,
                node_supports,
                node_indices,
                supports,
                support_indices,
                source_orders: self.source_orders.raw.into_boxed_slice(),
            })),
        }
    }
}
