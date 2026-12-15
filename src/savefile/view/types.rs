//! The node, list and editable types of the save view.

/// One line of the inspector tree.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Node {
    pub label: String,
    pub children: Vec<Node>,
    /// Set for values that can be changed in place.
    pub edit: Option<Editable>,
    /// Set for items in a dynamic list (can be deleted or duplicated).
    pub list_item: Option<ListItem>,
    /// Set for dynamic lists.
    pub list: Option<ListInfo>,
}

/// One item of a dynamic list (kinds 6 and 7).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ListItem {
    pub list_at: usize,
    pub index: usize,
    pub count: u32,
}

/// A dynamic list header.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ListInfo {
    pub list_at: usize,
    pub count: u32,
    pub item_type: String,
}

/// A fixed-size value of the body that can be changed without moving
/// anything else (`super::super::edit`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Editable {
    /// Offset in the decompressed body.
    pub at: usize,
    pub field: String,
    pub type_name: String,
    /// The current bytes (checked again when saving).
    pub bytes: Vec<u8>,
}
