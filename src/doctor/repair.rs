//! Repairs the findings that have a repair, once the user confirmed them.
//! Orphan links go through the undeploy rules and the journal. `0.papgt` is
//! restored only from a snapshot that passes the same checks as the file.

use super::Finding;
use super::rules::papgt_problems;
use super::scan::index_crc;
use crate::backup::MetaBackup;
use crate::backup::reset::restore_files;
use crate::backup::snapshot::meta_backup_state;
use crate::error::{PailuneError, Result};
use crate::paz::papgt;
use crate::steam::SteamInfo;
use crate::symlink::journal::Journal;
use crate::symlink::undeploy::undeploy_links;
use crate::symlink::{Manifest, Report, bak_path};
use std::collections::HashSet;
use std::fs;
use std::path::Path;

/// Proof that the user confirmed the repairs. [`repair`] takes one, so a
/// repair can never run as a side effect of checking.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Confirmed;

/// Turns the user's confirmation into a [`Confirmed`] value. Without it the
/// repair is refused and nothing is changed.
///
/// Fails with `Invalid` when `confirmed` is false.
pub fn confirm(confirmed: bool) -> Result<Confirmed> {
    match confirmed {
        true => Ok(Confirmed),
        false => Err(PailuneError::Invalid(
            "repairs change the game directory — repeat with --yes to confirm".into(),
        )),
    }
}

/// What happened to `meta/0.papgt`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PapgtOutcome {
    /// No finding asked for it.
    Untouched,
    /// Restored from its metadata snapshot.
    Restored,
    /// Left as it is; the reason says what to do first.
    Skipped(String),
}

/// Result of [`repair`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RepairOutcome {
    /// Orphan links that were unlinked.
    pub links: Report,
    /// What happened to `0.papgt`.
    pub papgt: PapgtOutcome,
}

/// Repairs the repairable `findings`. Other findings are ignored here: they
/// are reported and left to the user.
///
/// If the unlink fails part way, the error is returned and the journal keeps
/// every record not yet reverted, so the next run continues from there.
pub fn repair(
    info: &SteamInfo,
    manifest: &mut Manifest,
    journal: &mut dyn Journal,
    findings: &[Finding],
    _confirmed: Confirmed,
) -> Result<RepairOutcome> {
    let orphan_targets: HashSet<&Path> = findings
        .iter()
        .filter_map(|finding| match finding {
            Finding::OrphanLink { target, .. } => Some(target.as_path()),
            _ => None,
        })
        .collect();
    let links = unlink_orphans(manifest, journal, &orphan_targets)?;
    let wants_papgt = findings
        .iter()
        .any(|finding| matches!(finding, Finding::PapgtMismatch { .. }));
    let papgt = match wants_papgt {
        true => restore_papgt(info, manifest)?,
        false => PapgtOutcome::Untouched,
    };
    Ok(RepairOutcome { links, papgt })
}

/// Unlinks the recorded links in `targets` whose source is still missing.
/// The state is checked again here, so a link that healed since the scan is kept.
fn unlink_orphans(
    manifest: &mut Manifest,
    journal: &mut dyn Journal,
    targets: &HashSet<&Path>,
) -> Result<Report> {
    let (mut orphans, kept): (Vec<_>, Vec<_>) = std::mem::take(&mut manifest.links)
        .into_iter()
        .partition(|record| targets.contains(record.target.as_path()) && !record.source.exists());
    manifest.links = kept;
    undeploy_links(&mut orphans, journal)
}

/// Restores `0.papgt` from its snapshot when that is safe; otherwise says why not.
fn restore_papgt(info: &SteamInfo, manifest: &Manifest) -> Result<PapgtOutcome> {
    match papgt_refusal(info, manifest) {
        Some(reason) => Ok(PapgtOutcome::Skipped(reason)),
        None => restore_files(info, &["0.papgt"]).map(|_| PapgtOutcome::Restored),
    }
}

/// Why `0.papgt` must not be restored now, or `None` when it may be.
fn papgt_refusal(info: &SteamInfo, manifest: &Manifest) -> Option<String> {
    if !manifest.links.is_empty() {
        return Some("unlink all mods first: links are still deployed".into());
    }
    if meta_backup_state(info) != MetaBackup::Current {
        return Some("the metadata snapshot is missing or predates the installed game".into());
    }
    let snapshot = fs::read(bak_path(&info.meta_dir.join("0.papgt")))
        .ok()
        .and_then(|data| papgt::parse(&data).ok());
    let Some(table) = snapshot else {
        return Some("the 0.papgt snapshot cannot be read".into());
    };
    let problems = papgt_problems(&table, |name| index_crc(&info.game_dir.join(name)));
    (!problems.is_empty()).then(|| {
        format!(
            "the snapshot itself disagrees with the archives: {}",
            problems.join("; ")
        )
    })
}
