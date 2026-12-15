//! The problems the health check reports.

use std::path::PathBuf;

/// One problem found in the game installation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Finding {
    /// A link Pailune recorded whose staged source no longer exists.
    OrphanLink {
        /// Symlink location inside the game directory.
        target: PathBuf,
        /// The staged file it should point to, which is gone.
        source: PathBuf,
    },
    /// A symlink in the game directory that no record accounts for and that points nowhere.
    DanglingLink {
        /// Location of the dangling symlink.
        target: PathBuf,
    },
    /// A `.bak` file that is no longer needed, or a metadata snapshot made before a game update.
    StaleBak {
        /// The `.bak` file.
        path: PathBuf,
        /// Why it is considered stale.
        reason: String,
    },
    /// `meta/0.papgt` cannot be read or disagrees with the group indexes on disk.
    PapgtMismatch {
        /// One sentence per disagreement.
        problems: Vec<String>,
    },
}

impl Finding {
    /// Whether `repair` can act on this finding. The rest is reported only: a
    /// stale `.bak` may be the only copy of a vanilla file, so deleting it needs a person.
    pub fn repairable(&self) -> bool {
        matches!(
            self,
            Finding::OrphanLink { .. } | Finding::PapgtMismatch { .. }
        )
    }
}
