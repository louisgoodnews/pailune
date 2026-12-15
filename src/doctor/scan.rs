//! Gathers every finding from the game installation. Reads only: nothing is
//! written, so the check is safe to run while the window is open.

use super::Finding;
use super::rules::{orphan_links, papgt_problems, snapshot_finding};
use super::walk::stray_findings;
use crate::backup::snapshot::meta_backup_state;
use crate::paz::{pamt, papgt};
use crate::steam::SteamInfo;
use crate::symlink::{Manifest, bak_path};
use std::fs;
use std::path::Path;

/// Every problem the installation has, given the links Pailune recorded.
pub fn scan(info: &SteamInfo, manifest: &Manifest) -> Vec<Finding> {
    let papgt_bak = bak_path(&info.meta_dir.join("0.papgt"));
    let mut findings = orphan_links(&manifest.links, |source| source.exists());
    findings.extend(papgt_finding(info));
    findings.extend(snapshot_finding(meta_backup_state(info), &papgt_bak));
    findings.extend(stray_findings(&info.game_dir, &info.meta_dir, manifest));
    findings
}

/// The finding for `meta/0.papgt`, if it cannot be parsed or disagrees with the group indexes.
fn papgt_finding(info: &SteamInfo) -> Option<Finding> {
    let parsed = fs::read(info.meta_dir.join("0.papgt"))
        .map_err(|err| err.to_string())
        .and_then(|data| papgt::parse(&data).map_err(|err| err.to_string()));
    let problems = match parsed {
        Err(err) => vec![format!("0.papgt cannot be read: {err}")],
        Ok(table) => papgt_problems(&table, |name| index_crc(&info.game_dir.join(name))),
    };
    (!problems.is_empty()).then_some(Finding::PapgtMismatch { problems })
}

/// The checksum recorded in the `0.pamt` of the group in `dir`, if it parses.
pub(super) fn index_crc(dir: &Path) -> Option<u32> {
    let data = fs::read(dir.join("0.pamt")).ok()?;
    pamt::parse(
        dir.file_name().and_then(|n| n.to_str()).unwrap_or_default(),
        &data,
    )
    .ok()
    .map(|index| index.crc)
}
