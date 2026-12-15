//! The store's archives and restoring from them.

use super::Manifest;
use super::Store;
use super::sha256;
use super::write_atomic;
use crate::error::IoContext;
use crate::error::{PailuneError, Result};
use std::fs;
use std::path::{Path, PathBuf};

impl Store {
    /// Stores one of Pailune's archives by content; returns its hash.
    pub fn put_archive(&self, bytes: &[u8]) -> Result<String> {
        let hash = sha256(bytes);
        let path = self.archive_path(&hash);
        if !path.exists() {
            write_atomic(&path, bytes)?;
        }
        Ok(hash)
    }

    /// Where an archive with this content hash is kept.
    pub fn archive_path(&self, hash: &str) -> PathBuf {
        self.root.join("archives").join(format!("{hash}.paz"))
    }

    /// The stored bytes of one file, checked against the manifest.
    pub fn read(&self, manifest: &Manifest, rel: &str) -> Result<Vec<u8>> {
        let stored = manifest
            .files
            .iter()
            .find(|f| f.rel == rel)
            .ok_or_else(|| PailuneError::Invalid(format!("{rel} is not in this backup")))?;
        let path = self.folder(manifest.number).join("files").join(rel);
        let bytes = fs::read(&path).at(&path)?;
        match sha256(&bytes) == stored.sha256 {
            true => Ok(bytes),
            false => Err(PailuneError::Invalid(format!(
                "backup copy of {rel} is damaged"
            ))),
        }
    }

    /// Puts every file of the base (0) or a version back into `game_dir`.
    /// All copies are read and checked before the first one is written.
    pub fn restore(&self, number: u32, game_dir: &Path) -> Result<Manifest> {
        let manifest = self.manifest(number)?;
        let files = manifest
            .files
            .iter()
            .map(|f| Ok((f.rel.clone(), self.read(&manifest, &f.rel)?)))
            .collect::<Result<Vec<_>>>()?;
        files
            .iter()
            .try_for_each(|(rel, bytes)| write_atomic(&game_dir.join(rel), bytes))?;
        Ok(manifest)
    }

    /// Which stored state the game folder is in: the base (0), a version,
    /// or `None` when something else changed the files.
    pub fn live_state(&self, game_dir: &Path) -> Result<Option<u32>> {
        let base = self.manifest(0)?;
        let matches = |m: &Manifest| {
            m.files
                .iter()
                .all(|f| fs::read(game_dir.join(&f.rel)).is_ok_and(|b| sha256(&b) == f.sha256))
        };
        let latest_first = self.versions().into_iter().rev();
        Ok(latest_first
            .chain(std::iter::once(base))
            .find(|m| matches(m))
            .map(|m| m.number))
    }
}
