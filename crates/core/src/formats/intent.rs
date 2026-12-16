//! The intents of a format-3 file, and the list of intents for one table file.

use serde_json::Value;

/// One intent of a format-3 file.
#[derive(Debug, Clone, PartialEq)]
pub struct Intent {
    /// Record name.
    pub entry: Option<String>,
    /// Record key.
    pub key: Option<u64>,
    pub field: Option<String>,
    pub op: String,
    pub new: Value,
    /// Raw replace: bytes to find in the record.
    pub old: Option<String>,
    /// Format 3.1: records chosen by field values (`"match"`), not yet
    /// supported.
    pub matches: Option<Value>,
}

/// The intents for one table file.
#[derive(Debug, Clone, PartialEq)]
pub struct FieldPatch {
    pub target: String,
    pub intents: Vec<Intent>,
}
