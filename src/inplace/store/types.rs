//! The stored types of the in-place store: stored files, fingerprints, manifests and snapshots, and the store.

use serde::{Deserialize, Serialize};
use std::path::PathBuf;

/// One stored file: its path relative to the game folder and its hash.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Stored {
    pub rel: String,
    pub sha256: String,
}

/// A large game archive that must stay untouched: size and hash.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Fingerprint {
    pub rel: String,
    pub size: u64,
    pub sha256: String,
}

/// What a base or version folder holds.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Manifest {
    /// 0 for the base, 1… for versions.
    pub number: u32,
    pub created_at: i64,
    pub label: String,
    /// `meta/0.paver` of the build this belongs to, hex.
    pub game_build: String,
    pub files: Vec<Stored>,
    /// Base only: the vanilla archives of the covered groups.
    #[serde(default)]
    pub archives: Vec<Fingerprint>,
    /// Versions only: Pailune's added archives, game-relative path → content
    /// hash in the store's `archives/` folder (linked into the game).
    #[serde(default)]
    pub links: Vec<Stored>,
}

/// What to store: the files (`rel` → bytes) and what belongs to them.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Snapshot {
    pub label: String,
    pub game_build: String,
    pub files: Vec<(String, Vec<u8>)>,
    /// Base only.
    pub archives: Vec<Fingerprint>,
    /// Versions only.
    pub links: Vec<Stored>,
}

/// The store under `root` (`<data>/game-backup`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Store {
    pub root: PathBuf,
}
