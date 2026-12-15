//! The change model of a JSON mod: the anchors, edits and changes of one game
//! file. Shared by `patch` (which applies and checks them) and `tables` (which
//! resolves format-3 intents into them).

use super::intent::Intent;

/// Where a change applies.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Anchor {
    /// Absolute byte offset (relative to the end of `signature`, if given).
    Offset(u64),
    /// Offset from the end of a table record's name (v2 `entry` + `rel_offset`).
    Entry { name: String, rel_offset: u64 },
}

/// What a change does.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Edit {
    /// Replace bytes; `original` is verified first when given.
    Replace {
        original: Option<Vec<u8>>,
        patched: Vec<u8>,
    },
    /// Insert bytes (not allowed inside table bodies).
    Insert { bytes: Vec<u8> },
}

/// One change of a patch.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Change {
    pub anchor: Anchor,
    pub edit: Edit,
    pub label: String,
}

/// All changes to one game file.
#[derive(Debug, Clone, PartialEq)]
pub struct FilePatch {
    /// Virtual path or bare file name as written by the mod author.
    pub game_file: String,
    /// Optional anchor bytes: offsets count from the end of their first match.
    pub signature: Option<Vec<u8>>,
    pub changes: Vec<Change>,
    /// Format-3 intents, resolved against the table when applied.
    pub fields: Vec<Intent>,
}
