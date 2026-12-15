//! Builds the in-place archives and index redirects for the candidate files.

use super::super::store::{Snapshot, Store, Stored, write_atomic};
use super::InPlacePlan;
use super::ensure_base_backup;
use super::group_candidates;
use super::pack_entries;
use super::verify_redirects;
use crate::error::Result;
use crate::mod_engine::plan::LinkOp;
use crate::paz::hash::pa_hash;
use crate::paz::pamt_edit::AddedPaz;
use crate::paz::vanilla::Vanilla;
use crate::paz::{pamt_edit, papgt};
use std::collections::BTreeMap;
use std::path::Path;
use std::path::PathBuf;

/// Builds in-place archives and rewrites `0.pamt` index files for candidate files.
pub fn build(
    game_dir: &Path,
    store: &Store,
    meta_dir: &Path,
    vanilla: &Vanilla,
    files: &BTreeMap<String, PathBuf>,
    now: i64,
) -> Result<InPlacePlan> {
    if files.is_empty() {
        return Ok(InPlacePlan {
            papgt: vanilla.papgt.clone(),
            ..Default::default()
        });
    }

    ensure_base_backup(game_dir, store, meta_dir, vanilla, now)?;
    let base_manifest = store.manifest(0)?;

    let mut skipped: Vec<String> = Vec::new();
    let grouped = group_candidates(vanilla, files, &mut skipped);

    if grouped.is_empty() {
        return Ok(InPlacePlan {
            papgt: vanilla.papgt.clone(),
            skipped,
            ..Default::default()
        });
    }

    let mut links = Vec::new();
    let mut version_links = Vec::new();
    let mut version_files = Vec::new();
    let mut updated_papgt = vanilla.papgt.clone();
    let mut affected_groups = Vec::new();
    let mut total_files = 0;

    for (group_name, entries) in grouped {
        let base_pamt = store.read(&base_manifest, &format!("{group_name}/0.pamt"))?;
        let (paz_bytes, redirects) = pack_entries(entries)?;
        total_files += redirects.len();

        let paz_hash = store.put_archive(&paz_bytes)?;
        let added = AddedPaz {
            crc: pa_hash(&paz_bytes),
            size: paz_bytes.len() as u32,
        };

        let (new_pamt, archive_index) = pamt_edit::redirect(&base_pamt, added, &redirects)?;
        verify_redirects(&new_pamt, &redirects, archive_index)?;

        let paz_rel = format!("{group_name}/{archive_index}.paz");
        links.push(LinkOp {
            source: store.archive_path(&paz_hash),
            target: game_dir.join(&paz_rel),
        });
        version_links.push(Stored {
            rel: paz_rel,
            sha256: paz_hash,
        });

        let new_pamt_crc = pa_hash(&new_pamt[12..]);
        version_files.push((format!("{group_name}/0.pamt"), new_pamt));

        if let Some(g) = updated_papgt
            .groups
            .iter_mut()
            .find(|g| g.name == group_name)
        {
            g.pamt_crc = new_pamt_crc;
        }
        affected_groups.push(group_name);
    }

    let updated_papgt_bytes = papgt::serialize(&updated_papgt)?;
    version_files.push(("meta/0.papgt".to_string(), updated_papgt_bytes));

    // Preserve any unchanged index files from base
    for f in &base_manifest.files {
        if !version_files.iter().any(|(rel, _)| rel == &f.rel) {
            let bytes = store.read(&base_manifest, &f.rel)?;
            version_files.push((f.rel.clone(), bytes));
        }
    }

    let snap = Snapshot {
        label: format!(
            "in-place apply ({} files, {} groups)",
            total_files,
            affected_groups.len()
        ),
        game_build: base_manifest.game_build,
        files: version_files.clone(),
        archives: Vec::new(),
        links: version_links,
    };
    store.save(false, snap, now)?;

    for (rel, bytes) in &version_files {
        write_atomic(&game_dir.join(rel), bytes)?;
    }

    Ok(InPlacePlan {
        links,
        file_count: total_files,
        groups: affected_groups,
        papgt: updated_papgt,
        skipped,
    })
}
