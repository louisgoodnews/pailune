//! The summary, field and record types of the table browser.

/// High-level summary of one table available in the game archives.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TableSummary {
    /// Stem name, e.g. "iteminfo" or "skill".
    pub stem: String,
    /// Whether Pailune has a verified layout definition for this table.
    pub has_layout: bool,
    /// Number of verified fields if layout exists.
    pub verified_fields: usize,
}

/// One decoded field of a record.
#[derive(Debug, Clone, PartialEq)]
pub struct DecodedField {
    pub name: String,
    pub offset: usize,
    pub shape: String,
    pub meaning: String,
    pub value: String,
    pub raw_hex: String,
    pub editable: bool,
}

/// One inspected record in a table.
#[derive(Debug, Clone, PartialEq)]
pub struct InspectedRecord {
    pub key: u64,
    pub name: String,
    pub payload_size: usize,
    pub fields: Vec<DecodedField>,
    pub raw_hex: String,
}
