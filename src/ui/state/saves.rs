//! Save viewer state: the open save and the edits typed into it.

/// A pending operation on a dynamic list item.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ListOp {
    Delete {
        list_at: usize,
        index: usize,
        label: String,
    },
    Duplicate {
        list_at: usize,
        index: usize,
        label: String,
    },
}

/// An open save in the viewer and the values typed into it.
#[derive(Debug, Clone, Default)]
pub struct SaveView {
    /// Slot folder name, e.g. `slot0`.
    pub slot: String,
    pub dir: std::path::PathBuf,
    pub tree: Vec<crate::savefile::view::Node>,
    pub query: String,
    /// Typed text per body offset, while it differs from the save.
    pub edits: std::collections::BTreeMap<usize, String>,
    /// Pending list item operations.
    pub list_ops: Vec<ListOp>,
}
