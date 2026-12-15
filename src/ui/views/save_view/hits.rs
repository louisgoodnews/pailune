//! Search matching for the save tree: which nodes a query shows, computed once per query.

use crate::savefile::view::Node;

/// Which nodes match the search: a node is shown when it or a descendant
/// contains the text. Computed once per query, not every frame.
#[derive(Debug, Default)]
pub(super) struct Hits {
    /// True when the node itself or one of its descendants matches.
    pub(super) shown: bool,
    /// The match result of each child, in the same order as the node's children.
    pub(super) children: Vec<Hits>,
}

/// Computes the match result for `node` and all its descendants.
///
/// An empty `needle` matches every node.
pub(super) fn hits(node: &Node, needle: &str) -> Hits {
    let children: Vec<Hits> = node.children.iter().map(|c| hits(c, needle)).collect();
    Hits {
        shown: needle.is_empty()
            || node.label.to_lowercase().contains(needle)
            || children.iter().any(|c| c.shown),
        children,
    }
}
