//! The result of an in-place build: the links, counts, groups, index and skipped files.

use crate::mod_engine::plan::LinkOp;
use crate::paz::papgt::Papgt;

/// What an in-place build produces.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct InPlacePlan {
    /// Symlinks to create for added archives (`<group>/<k>.paz`).
    pub links: Vec<LinkOp>,
    /// Number of files successfully redirected.
    pub file_count: usize,
    /// Names of affected vanilla groups (e.g. `["0008"]`).
    pub groups: Vec<String>,
    /// The updated `Papgt` containing new `pamt_crc`s for modified groups.
    pub papgt: Papgt,
    /// Files skipped with a reason.
    pub skipped: Vec<String>,
}
