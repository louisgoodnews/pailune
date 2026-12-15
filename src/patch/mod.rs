//! Byte-patch JSON mods ("JSON mod", JMM v1/v2, `"format": 2`), per
//! `docs/paz-format.md` §10.1. A mod lists changes to the decrypted,
//! decompressed bytes of archived game files; Pailune applies them to the
//! vanilla bytes and packs the result into its overlay.

pub mod apply;
pub mod css;
pub mod document;
pub mod dry_run;
pub mod html;
pub mod parse;
pub mod text;
pub mod xml;

/// The change model and the table index form live in `formats`, shared with `tables`.
pub use crate::formats::change::{Anchor, Change, Edit, FilePatch};
pub use crate::formats::table;

#[cfg(test)]
mod tests;

/// A parsed JSON mod.
#[derive(Debug, Clone, PartialEq)]
pub struct JsonMod {
    pub title: String,
    /// Apply the changes that match even if others do not.
    pub allow_partial: bool,
    pub patches: Vec<FilePatch>,
}

/// Outcome of applying one file patch.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ApplyReport {
    pub applied: usize,
    /// Changes whose bytes were already in the patched state.
    pub already: usize,
    /// Labels (or offsets) of changes that could not be applied, with reasons.
    pub failed: Vec<String>,
    /// Updated companion table header/index when table changes altered record lengths.
    pub rewritten_header: Option<Vec<u8>>,
}
