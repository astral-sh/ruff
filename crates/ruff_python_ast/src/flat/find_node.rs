use ruff_text_size::{Ranged, TextRange};
use std::fmt::{self, Formatter};

/// Returns the node with a minimal range that fully contains `range`.
///
/// If `range` is empty and falls within a parser *synthesized* node generated during error recovery,
/// then the first node with the given range is returned.
///
/// ## Panics
/// Panics if `range` is not contained within `root`.
pub fn covering_node(root: crate::SyntaxNode<'_>, range: TextRange) -> CoveringNode<'_> {
    assert!(
        root.range().contains_range(range),
        "Range is not contained within root"
    );

    let mut node = root;
    let mut ancestors = vec![node];
    while let Some(child) = node.children().covering(range) {
        ancestors.push(child);
        node = child;
    }
    CoveringNode::from_ancestors(ancestors)
}

/// The node with a minimal range that fully contains the search range.
pub struct CoveringNode<'a> {
    /// The covering node, along with all of its ancestors up to the
    /// root. The root is always the first element and the covering
    /// node found is always the last node. This sequence is guaranteed
    /// to be non-empty.
    nodes: Vec<crate::SyntaxNode<'a>>,
}

impl<'a> CoveringNode<'a> {
    /// Creates a new `CoveringNode` from a list of ancestor nodes.
    /// The ancestors should be ordered from root to the covering node.
    pub fn from_ancestors(ancestors: Vec<crate::SyntaxNode<'a>>) -> Self {
        Self { nodes: ancestors }
    }

    /// Returns the covering node found.
    pub fn node(&self) -> crate::SyntaxNode<'a> {
        *self
            .nodes
            .last()
            .expect("`CoveringNode::nodes` should always be non-empty")
    }

    /// Returns the node's parent.
    pub fn parent(&self) -> Option<crate::SyntaxNode<'a>> {
        let penultimate = self.nodes.len().checked_sub(2)?;
        self.nodes.get(penultimate).copied()
    }

    /// Finds the first node that fully covers the range and fulfills
    /// the given predicate.
    ///
    /// The "first" here means that the node closest to a leaf is
    /// returned.
    pub fn find_first(mut self, f: impl Fn(crate::SyntaxNode<'a>) -> bool) -> Result<Self, Self> {
        let Some(index) = self.find_first_index(f) else {
            return Err(self);
        };
        self.nodes.truncate(index + 1);
        Ok(self)
    }

    /// Finds the last node that fully covers the range and fulfills
    /// the given predicate.
    ///
    /// The "last" here means that after finding the "first" such node,
    /// the highest ancestor found satisfying the given predicate is
    /// returned. Note that this is *not* the same as finding the node
    /// closest to the root that satisfies the given predicate.
    pub fn find_last(mut self, f: impl Fn(crate::SyntaxNode<'a>) -> bool) -> Result<Self, Self> {
        let Some(mut index) = self.find_first_index(&f) else {
            return Err(self);
        };
        while index > 0 && f(self.nodes[index - 1]) {
            index -= 1;
        }
        self.nodes.truncate(index + 1);
        Ok(self)
    }

    /// Returns an iterator over the ancestor nodes, starting with the node itself
    /// and walking towards the root.
    pub fn ancestors(&self) -> impl DoubleEndedIterator<Item = crate::SyntaxNode<'a>> + '_ {
        self.nodes.iter().copied().rev()
    }

    /// Finds the index of the node that fully covers the range and
    /// fulfills the given predicate.
    ///
    /// If there are no nodes matching the given predicate, then
    /// `None` is returned.
    fn find_first_index(&self, f: impl Fn(crate::SyntaxNode<'a>) -> bool) -> Option<usize> {
        self.nodes.iter().rposition(|node| f(*node))
    }
}

impl fmt::Debug for CoveringNode<'_> {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        f.debug_tuple("CoveringNode").field(&self.node()).finish()
    }
}

#[cfg(test)]
mod tests {
    use ruff_text_size::TextRange;

    use super::covering_node;
    use crate::{BuildId, Builder, build, kind};

    #[test]
    fn empty_range_at_shared_boundary_prefers_earlier_statement() {
        let mut builder = Builder::default();
        let body = builder.map_list([0, 4, 8], |builder, start| {
            let range = TextRange::new(start.into(), (start + 4).into());
            BuildId::<kind::Stmt>::from(builder.add(build::StmtPass { range }))
        });
        let root = builder.add(build::ModModule {
            range: TextRange::up_to(12.into()),
            body,
        });
        let module = builder.get(root);

        let covering = covering_node(module.into(), TextRange::empty(8.into()));
        assert!(covering.node().ptr_eq(module.body().at(1).into()));
    }
}
