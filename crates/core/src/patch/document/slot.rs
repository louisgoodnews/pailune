//! The slots a patch can set, and the keys it patches.

use super::super::JsonMod;

/// Which value of the document an edit replaces.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Slot {
    /// The new bytes of change `change` in byte patch `patch`.
    Patched { patch: usize, change: usize },
    /// The `new` value of intent `intent` in format-3 target `target`.
    Intent { target: usize, intent: usize },
}

/// Keys that may hold a change's new bytes, in the order the parser reads them.
pub(super) const PATCHED_KEYS: [&str; 3] = ["patched", "new", "bytes"];

/// Parses `text` exactly as Apply does; the error names line and column for
/// JSON syntax errors.
pub fn check(text: &str) -> Result<JsonMod, String> {
    super::super::parse::parse(text).map_err(|err| err.to_string())
}
