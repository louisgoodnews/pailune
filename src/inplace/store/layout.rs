//! The store's folder layout: its base and version folders, and saving a version.

use super::Manifest;
use super::Snapshot;
use super::Store;
use super::Stored;
use super::sha256;
use super::write_atomic;
use crate::error::IoContext;
use crate::error::{PailuneError, Result};
use std::fs;
use std::path::PathBuf;

impl Store {
    pub fn folder(&self, number: u32) -> PathBuf {
        match number {
            0 => self.root.join("base"),
            n => self.root.join("versions").join(n.to_string()),
        }
    }

    /// Whether the base backup (0) exists.
    pub fn has_base(&self) -> bool {
        self.folder(0).join("manifest.json").exists()
    }

    /// The manifest of the base (0) or a version.
    pub fn manifest(&self, number: u32) -> Result<Manifest> {
        let path = self.folder(number).join("manifest.json");
        Ok(serde_json::from_slice(&fs::read(&path).at(&path)?)?)
    }

    /// Stored versions, oldest first (without the base).
    pub fn versions(&self) -> Vec<Manifest> {
        let mut found: Vec<Manifest> = fs::read_dir(self.root.join("versions"))
            .into_iter()
            .flatten()
            .filter_map(|e| e.ok()?.file_name().to_str()?.parse().ok())
            .filter_map(|n| self.manifest(n).ok())
            .collect();
        found.sort_by_key(|m| m.number);
        found
    }

    /// Stores a snapshot as the base (0) or the next version.
    pub fn save(&self, base: bool, snapshot: Snapshot, now: i64) -> Result<Manifest> {
        let Snapshot {
            label,
            game_build,
            files,
            archives,
            links,
        } = snapshot;
        let number = match base {
            true => 0,
            false => self.versions().last().map_or(1, |m| m.number + 1),
        };
        let folder = self.folder(number);
        if base && folder.join("manifest.json").exists() {
            return Err(PailuneError::Invalid("a base backup already exists".into()));
        }
        files
            .iter()
            .try_for_each(|(rel, bytes)| write_atomic(&folder.join("files").join(rel), bytes))?;
        let manifest = Manifest {
            number,
            created_at: now,
            label,
            game_build,
            files: files
                .iter()
                .map(|(rel, bytes)| Stored {
                    rel: rel.clone(),
                    sha256: sha256(bytes),
                })
                .collect(),
            archives,
            links,
        };
        // The manifest last: a folder without one is an interrupted save.
        write_atomic(
            &folder.join("manifest.json"),
            &serde_json::to_vec_pretty(&manifest)?,
        )?;
        Ok(manifest)
    }
}
