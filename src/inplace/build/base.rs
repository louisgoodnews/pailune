//! The base backup of the vanilla index files, and restoring it when an in-place version is active.

use super::super::store::{Fingerprint, Snapshot, Store, sha256_file};
use crate::error::{PailuneError, Result};
use crate::paz::papgt;
use crate::paz::vanilla::Vanilla;
use std::fs;
use std::path::Path;

/// The lowercase hex text of some bytes.
fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

/// The hex text of the game's paver file, or empty when it is missing.
fn read_paver_hex(meta_dir: &Path) -> String {
    let paver = meta_dir.join("0.paver");
    fs::read(&paver).map_or_else(|_| String::new(), |b| hex(&b))
}

/// Ensures the base backup (0) exists in `store`.
pub fn ensure_base_backup(
    game_dir: &Path,
    store: &Store,
    meta_dir: &Path,
    vanilla: &Vanilla,
    now: i64,
) -> Result<()> {
    if store.has_base() {
        let base = store.manifest(0)?;
        let current_paver = read_paver_hex(meta_dir);
        if !base.game_build.is_empty()
            && !current_paver.is_empty()
            && base.game_build != current_paver
        {
            return Err(PailuneError::Invalid(
                "game version changed since in-place base backup was taken — unlink, \
                 verify files in Steam, and refresh backup before applying"
                    .into(),
            ));
        }
        let live = store.live_state(game_dir)?;
        if live.is_none() {
            return Err(PailuneError::Invalid(
                "game index files do not match base or any version; \
                 they may have been modified by a game update or external tool"
                    .into(),
            ));
        }
        if live != Some(0) {
            store.restore(0, game_dir)?;
        }
        return Ok(());
    }

    // Creating initial base backup
    let game_build = read_paver_hex(meta_dir);
    let mut base_files: Vec<(String, Vec<u8>)> = Vec::new();

    let papgt_path = meta_dir.join("0.papgt");
    let papgt_bytes = match fs::read(&papgt_path) {
        Ok(b) => b,
        Err(_) => papgt::serialize(&vanilla.papgt)?,
    };
    base_files.push(("meta/0.papgt".to_string(), papgt_bytes));

    let pathc_path = meta_dir.join("0.pathc");
    if let Ok(pathc_bytes) = fs::read(&pathc_path) {
        base_files.push(("meta/0.pathc".to_string(), pathc_bytes));
    }

    for group in &vanilla.papgt.groups {
        let pamt_path = game_dir.join(&group.name).join("0.pamt");
        if let Ok(bytes) = fs::read(&pamt_path) {
            base_files.push((format!("{}/0.pamt", group.name), bytes));
        }
    }

    let snap = Snapshot {
        label: "vanilla base".into(),
        game_build,
        files: base_files,
        archives: archive_fingerprints(game_dir, vanilla),
        links: Vec::new(),
    };
    store.save(true, snap, now)?;
    Ok(())
}

/// The fingerprint of every `.paz` archive in the group folders of the game. Folders that cannot be
/// read are skipped, and a file whose hash cannot be read gets an empty hash.
fn archive_fingerprints(game_dir: &Path, vanilla: &Vanilla) -> Vec<Fingerprint> {
    let mut archives = Vec::new();
    for group in &vanilla.papgt.groups {
        let Ok(entries) = fs::read_dir(game_dir.join(&group.name)) else {
            continue;
        };
        for entry in entries
            .flatten()
            .filter(|e| e.path().extension().is_some_and(|x| x == "paz"))
        {
            let path = entry.path();
            let rel = format!("{}/{}", group.name, entry.file_name().to_string_lossy());
            let size = entry.metadata().map_or(0, |m| m.len());
            let sha256 = sha256_file(&path).unwrap_or_default();
            archives.push(Fingerprint { rel, size, sha256 });
        }
    }
    archives
}

/// Restores vanilla base index files if an in-place version was active.
pub fn revert(game_dir: &Path, store: &Store) -> Result<()> {
    if store.has_base()
        && let Ok(Some(n)) = store.live_state(game_dir)
        && n > 0
    {
        store.restore(0, game_dir)?;
    }
    Ok(())
}
