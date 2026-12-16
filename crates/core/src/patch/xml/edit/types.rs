//! The edit and action types that describe a change to an XML document.

/// Replace `start..end` with `text`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Edit {
    pub start: usize,
    pub end: usize,
    pub text: String,
}

/// What to do with a selected element.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Action {
    Replace(String),
    Append(String),
    /// Insert as the first child.
    Prepend(String),
    /// Replace the content between the tags.
    Inner(String),
    Before(String),
    After(String),
    Remove,
    SetAttr(String, String),
    RemoveAttr(String),
}
