//! Rolling back to a recorded in-place version (STORY-026).
//!
//! The version's index files go back into the game folder, and its archives
//! are returned as links for the caller to deploy. The base and the other
//! versions are only read, so the history stays intact.

use super::super::store::{Store, sha256_file};
use crate::error::{PailuneError, Result};
use crate::mod_engine::plan::LinkOp;
use std::path::Path;

/// Puts version `number` (1…) back into `game_dir` and returns the links to its archives.
///
/// Every archive and index copy is checked before anything is written, so a
/// damaged version changes nothing. The base (0) is not a version: it comes
/// back when the links are removed (unlink all). Fails with `Invalid` for
/// version 0 and for damaged or missing copies.
pub fn rollback(game_dir: &Path, store: &Store, number: u32) -> Result<Vec<LinkOp>> {
    if number == 0 {
        return Err(PailuneError::Invalid(
            "the base is not a version; unlink all mods to return to vanilla".into(),
        ));
    }
    let manifest = store.manifest(number)?;
    let links = manifest
        .links
        .iter()
        .map(|link| {
            let source = store.archive_path(&link.sha256);
            match sha256_file(&source).is_ok_and(|hash| hash == link.sha256) {
                true => Ok(LinkOp {
                    source,
                    target: game_dir.join(&link.rel),
                }),
                false => Err(PailuneError::Invalid(format!(
                    "stored archive for {} is missing or damaged",
                    link.rel
                ))),
            }
        })
        .collect::<Result<Vec<_>>>()?;
    store.restore(number, game_dir)?;
    Ok(links)
}
