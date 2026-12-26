use std::iter::FusedIterator;
use std::mem;
use std::num::NonZeroU32;
use std::slice;

use ruff_text_size::{Ranged, TextRange};

use super::{Ast, AstNode, AstNodeId, Row, SyntaxNode};

/// Skip absent keys in dictionary unpackings. Each absent key is followed by
/// a value, so every nonempty suffix of a child list contains a real node.
#[inline]
fn next_child(rows: &mut slice::Iter<'_, u32>) -> Option<u32> {
    rows.find(|&&slot| slot != 0).copied()
}

/// The immediate children of a syntax node, in source order.
pub struct Children<'a> {
    ast: &'a Ast,
    source: ChildSource<'a>,
}

enum ChildSource<'a> {
    Arguments(super::ArgumentsSourceOrder<'a>),
    Empty,
    Rows(slice::Iter<'a, u32>),
    #[cfg(target_endian = "big")]
    InlineWords(&'a [u32]),
    Sequence {
        first: Option<AstNodeId<crate::kind::Any>>,
        rows: slice::Iter<'a, u32>,
        last: Option<AstNodeId<crate::kind::Any>>,
    },
    Fields {
        row: &'a Row,
        unvisited: std::ops::Range<u8>,
        rows: slice::Iter<'a, u32>,
    },
}

/// A child field holds either a single node or a list of arena rows.
pub(super) enum Field<'a> {
    One(Option<AstNodeId<crate::kind::Any>>),
    Rows(&'a [u32]),
}

impl<'a> Children<'a> {
    /// Find the first child containing the entire range.
    pub(super) fn covering(mut self, range: TextRange) -> Option<SyntaxNode<'a>> {
        while let Some(mut child) = self.next() {
            // Statements always occur in suites. Once we reach the first statement,
            // the remaining rows of this field are its siblings in source order.
            if child.is_statement()
                && let ChildSource::Rows(rows)
                | ChildSource::Sequence { rows, .. }
                | ChildSource::Fields { rows, .. } = &mut self.source
            {
                let rest = mem::take(rows).as_slice();
                // Siblings don't overlap. At a shared boundary, prefer the earlier
                // statement for an empty range, just as a linear scan does.
                if child.end() < range.end() {
                    let index = rest.partition_point(|&slot| {
                        SyntaxNode::from_slot(self.ast, slot as usize).end() < range.end()
                    });
                    let Some(&slot) = rest.get(index) else {
                        continue;
                    };
                    child = SyntaxNode::from_slot(self.ast, slot as usize);
                }
            }
            if child.range().contains_range(range) {
                return Some(child);
            }
        }
        None
    }

    pub(super) fn arguments(arguments: crate::Arguments<'a>) -> Self {
        Self {
            ast: arguments.syntax_node().ast,
            source: ChildSource::Arguments(arguments.iter_source_order()),
        }
    }

    pub(super) fn empty(ast: &'a Ast) -> Self {
        Self {
            ast,
            source: ChildSource::Empty,
        }
    }

    /// Inline fields use little-endian integers. Lists in the extra buffer use native integers.
    #[inline]
    pub(super) fn inline(ast: &'a Ast, words: &'a [u32]) -> Self {
        #[cfg(target_endian = "little")]
        let source = ChildSource::Rows(words.iter());
        #[cfg(target_endian = "big")]
        let source = ChildSource::InlineWords(words);
        Self { ast, source }
    }

    pub(super) fn sequence(
        ast: &'a Ast,
        first: Option<AstNodeId<crate::kind::Any>>,
        rows: &'a [u32],
        last: Option<AstNodeId<crate::kind::Any>>,
    ) -> Self {
        Self {
            ast,
            source: ChildSource::Sequence {
                first,
                rows: rows.iter(),
                last,
            },
        }
    }

    #[inline]
    pub(super) fn rows(ast: &'a Ast, rows: &'a [u32]) -> Self {
        Self {
            ast,
            source: ChildSource::Rows(rows.iter()),
        }
    }

    pub(super) fn fields(node: SyntaxNode<'a>, count: u8) -> Self {
        Self {
            ast: node.ast,
            source: ChildSource::Fields {
                row: node.row,
                unvisited: 0..count,
                rows: slice::Iter::default(),
            },
        }
    }
}

impl<'a> Iterator for Children<'a> {
    type Item = SyntaxNode<'a>;

    #[inline]
    fn next(&mut self) -> Option<Self::Item> {
        let handle = match &mut self.source {
            ChildSource::Empty => return None,
            ChildSource::Arguments(items) => {
                return items.next().map(super::ArgOrKeyword::syntax_node);
            }
            ChildSource::Rows(words) => AstNodeId::from_word(next_child(words)?),
            #[cfg(target_endian = "big")]
            ChildSource::InlineWords(words) => {
                AstNodeId::from_word(u32::from_le(*words.split_off_first()?))
            }
            ChildSource::Sequence { first, rows, last } => first
                .take()
                .or_else(|| rows.next().copied().map(AstNodeId::from_word))
                .or_else(|| last.take())?,
            ChildSource::Fields {
                row,
                unvisited,
                rows,
            } => loop {
                if let Some(&word) = rows.next() {
                    break AstNodeId::from_word(word);
                }
                let parent = SyntaxNode { ast: self.ast, row };
                match self.ast.child_field(parent, unvisited.next()?) {
                    Field::One(Some(handle)) => break handle,
                    Field::One(None) => {}
                    Field::Rows(words) => *rows = words.iter(),
                }
            },
        };
        Some(self.ast.at(handle))
    }
}

impl FusedIterator for Children<'_> {}

/// A node and all its descendants, in preorder.
pub struct Descendants<'a> {
    ast: &'a Ast,
    next: Option<NonZeroU32>,
    pending: Pending<'a>,
}

impl<'a> Descendants<'a> {
    pub(super) fn new(root: SyntaxNode<'a>) -> Self {
        Self {
            ast: root.ast,
            next: Some(root.node_id().slot),
            pending: Pending::default(),
        }
    }
}

impl<'a> Iterator for Descendants<'a> {
    type Item = SyntaxNode<'a>;

    #[inline]
    fn next(&mut self) -> Option<Self::Item> {
        let node = self.ast.child(u64::from(self.next?.get()));
        self.next = NonZeroU32::new(self.ast.next_descendant(node, &mut self.pending));
        Some(node)
    }
}

impl FusedIterator for Descendants<'_> {}

/// Fixed child fields need only a handle. A list stores its cursor at the depth
/// where its next sibling should be visited after nested fields finish.
pub(super) struct Pending<'a> {
    nodes: Vec<u32>,
    // Resume this slice once all scalar fields pushed after it have been consumed.
    // With no suspended list, the sentinel depth makes `resume` pop scalar fields directly.
    rows: slice::Iter<'a, u32>,
    depth: usize,
    outer: Vec<(usize, &'a [u32])>,
}

impl Default for Pending<'_> {
    fn default() -> Self {
        Self {
            nodes: Vec::new(),
            rows: slice::Iter::default(),
            depth: usize::MAX,
            outer: Vec::new(),
        }
    }
}

impl<'a> Pending<'a> {
    #[inline]
    pub(super) fn push_node(&mut self, node: u32) {
        self.nodes.push(node);
    }

    #[inline]
    fn suspend(&mut self) {
        if !self.rows.as_slice().is_empty() {
            self.outer
                .push((self.depth, mem::take(&mut self.rows).as_slice()));
        }
        self.depth = self.nodes.len();
    }

    pub(super) fn descend_arguments(&mut self, arguments: crate::Arguments<'a>) -> u32 {
        // Usually both lists form one source-ordered slice. Only interleaved
        // arguments like `f(key=value, *args)` need a merge.
        if let Some(last) = arguments.args().last()
            && let Some(first) = arguments.keywords().first()
            && last.start() > first.start()
        {
            for argument in arguments.iter_source_order().rev() {
                self.push_node(argument.syntax_node().slot());
            }
            return self.resume();
        }
        let node = arguments.syntax_node();
        self.descend_list(node.ast.list_words(node.row.arguments_items()))
    }

    #[inline]
    pub(super) fn descend_list(&mut self, words: &'a [u32]) -> u32 {
        let mut rows = words.iter();
        let Some(first) = next_child(&mut rows) else {
            return self.resume();
        };
        self.push_list(rows.as_slice());
        first
    }

    /// Returns the next stored child ID, or the reserved slot zero at the end of the walk.
    #[inline]
    pub(super) fn resume(&mut self) -> u32 {
        if self.nodes.len() != self.depth {
            return self.nodes.pop().unwrap_or(0);
        }
        if let Some(first) = next_child(&mut self.rows) {
            return first;
        }
        self.resume_outer()
    }

    fn resume_outer(&mut self) -> u32 {
        let Some(&(depth, rows)) = self.outer.last() else {
            self.depth = usize::MAX;
            return self.nodes.pop().unwrap_or(0);
        };
        self.depth = depth;
        if self.nodes.len() != depth {
            return self.nodes.pop().unwrap_or(0);
        }
        self.outer.pop();
        self.rows = rows.iter();
        next_child(&mut self.rows).unwrap_or(0)
    }

    #[inline]
    pub(super) fn push_list(&mut self, words: &'a [u32]) {
        match words {
            [] => {}
            &[only] => self.nodes.push(only),
            words => {
                self.suspend();
                self.rows = words.iter();
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use std::ptr;

    use ruff_text_size::TextRange;

    use super::ChildSource;
    use crate::{AstNode, AstNodeId, BuildId, Builder, Emit, NodeKind, Operator, build};

    #[test]
    fn children_borrow_inline_operands() {
        let range = TextRange::default();
        let mut builder = Builder::default();
        let left = build::ExprNoneLiteral { range }.emit(&mut builder);
        let right = build::ExprNoneLiteral { range }.emit(&mut builder);
        let binary = build::ExprBinOp {
            range,
            left: left.into(),
            op: Operator::Add,
            right: right.into(),
        }
        .emit(&mut builder);
        let tree = builder.finish_tree(binary);
        let binary: crate::ExprBinOp<'_> = tree.root();
        let id: AstNodeId<crate::kind::ExprBinOp> = binary.node_id();
        assert_eq!(tree.ast().view(id), Some(binary));
        assert_eq!(
            binary.syntax_node().cast::<crate::ExprBinOp>(),
            Some(binary)
        );
        assert_eq!(format!("{:?}", binary.syntax_node()), "ExprBinOp@0..0");
        assert_eq!(
            format!("{:#?}", binary.syntax_node()),
            format!("{binary:#?}")
        );
        let mut children = binary.children();
        let words = match &children.source {
            ChildSource::Rows(rows) => Some(rows.as_slice()),
            #[cfg(target_endian = "big")]
            ChildSource::InlineWords(words) => Some(*words),
            _ => None,
        };
        assert_eq!(
            words.map(<[u32]>::as_ptr),
            Some(ptr::from_ref(binary.syntax_node().row).cast())
        );
        assert_eq!(children.next(), Some(binary.left().syntax_node()));
        assert_eq!(children.next(), Some(binary.right().syntax_node()));
        assert!(children.next().is_none());
    }

    #[test]
    fn descendants_borrow_wide_suites() {
        let mut builder = Builder::default();
        let range = TextRange::default();
        let body = builder.map_list(0..1024, |builder, _| {
            BuildId::<crate::kind::Stmt>::from(builder.add(build::StmtPass { range }))
        });
        let root = builder.add(build::ModModule { range, body });
        let module = builder.get(root);
        let mut nodes = module.descendants();
        assert_eq!(
            nodes.next().map(AstNode::node_kind),
            Some(NodeKind::ModModule)
        );
        assert_eq!(
            nodes.next().map(AstNode::node_kind),
            Some(NodeKind::StmtPass)
        );
        let words = module.body().words();
        let pending = nodes.pending.rows.as_slice();
        assert!(pending.len() >= words.len() - 2);
        assert_eq!(
            pending.as_ptr(),
            words[words.len() - pending.len()..].as_ptr()
        );
        assert_eq!(nodes.pending.nodes.capacity(), 0);
        assert_eq!(nodes.pending.outer.capacity(), 0);
    }
}
