//! Sockets of a node: their types and the sockets themselves.

use serde::{Deserialize, Serialize};

/// Supported socket data types for connections.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SocketType {
    /// References an item name, key, or category in `iteminfo`.
    ItemRef,
    /// References a loot drop set in `dropsetinfo`.
    DropTableRef,
    /// Numeric scalar or multiplier (int/float).
    Number,
    /// Boolean condition or toggle flag.
    Boolean,
    /// Arbitrary text or identifier.
    Text,
}

/// An input or output port on a node.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Socket {
    pub id: String,
    pub label: String,
    pub socket_type: SocketType,
}

impl Socket {
    pub fn new(id: impl Into<String>, label: impl Into<String>, socket_type: SocketType) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            socket_type,
        }
    }
}
