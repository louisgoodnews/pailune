//! The link operations, the link plan and the mod file types of a deploy plan.

pub use super::super::placement::Placement;
use std::path::PathBuf;

/// A single symlink to create: `target` -> `source`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LinkOp {
    /// File inside the staging folder.
    pub source: PathBuf,
    /// Location inside the game directory.
    pub target: PathBuf,
}

/// The full set of links for all enabled mods, plus conflict information.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct LinkPlan {
    /// Links to create, conflict-free (one per target).
    pub ops: Vec<LinkOp>,
    /// Targets provided by more than one enabled mod.
    pub conflicts: usize,
}

/// A deployable file of a staged mod.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModFile {
    /// The staged file.
    pub source: PathBuf,
    /// Path in the game layout (relative to the mod root, without the
    /// variant folder).
    pub rel: PathBuf,
    pub place: Placement,
}
