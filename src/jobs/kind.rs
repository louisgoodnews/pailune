//! The kinds of job the pool runs, and how each one is named.

use super::Access;
use crate::nexus::download::DownloadJob;
use std::path::PathBuf;

/// Every kind of background work.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum JobKind {
    /// Stage a file, archive or folder; `replace` updates an existing mod.
    Import {
        source: PathBuf,
        replace: Option<String>,
    },
    /// Download from Nexus and stage.
    Download(DownloadJob),
    Apply,
    UnlinkAll,
    CleanSlate,
    RestoreOverlays,
    RefreshBackup,
    /// Delete a staged mod (and redeploy if it was linked).
    Remove(String),
    /// Restore a deleted mod from the trash (by trash id).
    RestoreDeleted(String),
    /// Delete a trash entry for good.
    PurgeDeleted(String),
    /// Back up settings and the mod list (`full`: with mod files).
    CreateBackup {
        full: bool,
        label: String,
    },
    /// Restore a backup archive (needs nothing deployed).
    RestoreBackup(PathBuf),
    DeleteBackup(PathBuf),
    /// Roll the game back to in-place version `number`; `confirmed` must be set by the UI.
    RollBackInplace {
        number: u32,
        confirmed: bool,
    },
    /// Back up the game's save files.
    BackupSaves,
    /// Replace the game's save files with a backup.
    RestoreSaves(PathBuf),
    /// Change values of one save slot in place (all saves are backed up first).
    EditSave {
        slot: PathBuf,
        edits: Vec<crate::savefile::edit::SaveEdit>,
    },
    ValidateKey,
    FetchMod(u64),
    /// Fetch a collection revision (latest when `revision` is `None`).
    FetchCollection {
        slug: String,
        revision: Option<u32>,
    },
    /// Look up names for an incoming `nxm://` download.
    DescribeFile {
        mod_id: u64,
        file_id: u64,
    },
    CheckUpdates,
    /// Conflict analysis; the generation lets the UI drop stale results.
    AnalyzeConflicts(u64),
}

impl JobKind {
    /// Whether the job must run alone.
    pub fn access(&self) -> Access {
        match self {
            JobKind::Apply
            | JobKind::UnlinkAll
            | JobKind::CleanSlate
            | JobKind::RestoreOverlays
            | JobKind::RefreshBackup
            | JobKind::Remove(_)
            | JobKind::CreateBackup { .. }
            | JobKind::RestoreBackup(_)
            | JobKind::RollBackInplace { .. }
            | JobKind::EditSave { .. } => Access::Exclusive,
            _ => Access::Shared,
        }
    }

    /// Short human-readable title for the jobs panel.
    pub fn title(&self) -> String {
        match self {
            JobKind::Import {
                source,
                replace: None,
            } => format!("Import {}", file_name(source)),
            JobKind::Import {
                replace: Some(name),
                ..
            } => format!("Update {name}"),
            JobKind::Download(job) => format!("Download Nexus file {}", job.file_id),
            JobKind::Apply => "Apply mods".into(),
            JobKind::UnlinkAll => "Unlink all".into(),
            JobKind::CleanSlate => "Clean slate".into(),
            JobKind::RestoreOverlays => "Restore overlays".into(),
            JobKind::RefreshBackup => "Refresh backup".into(),
            JobKind::Remove(name) => format!("Delete {name}"),
            JobKind::RestoreDeleted(_) => "Restore deleted mod".into(),
            JobKind::PurgeDeleted(_) => "Empty trash entry".into(),
            JobKind::CreateBackup { full: true, .. } => "Full backup".into(),
            JobKind::CreateBackup { .. } => "Back up settings and mod list".into(),
            JobKind::RestoreBackup(_) => "Restore backup".into(),
            JobKind::DeleteBackup(_) => "Delete backup".into(),
            JobKind::BackupSaves => "Back up save games".into(),
            JobKind::RestoreSaves(_) => "Restore save games".into(),
            JobKind::RollBackInplace { number, .. } => {
                format!("Roll back to in-place version {number}")
            }
            JobKind::EditSave { slot, .. } => format!("Edit save {}", file_name(slot)),
            JobKind::ValidateKey => "Validate Nexus key".into(),
            JobKind::FetchMod(id) => format!("Fetch Nexus mod {id}"),
            JobKind::DescribeFile { file_id, .. } => format!("Look up Nexus file {file_id}"),
            JobKind::FetchCollection { slug, .. } => format!("Fetch collection {slug}"),
            JobKind::CheckUpdates => "Check updates".into(),
            JobKind::AnalyzeConflicts(_) => "Analyze conflicts".into(),
        }
    }
}

/// File name of a path for display, falling back to the whole path.
fn file_name(path: &std::path::Path) -> String {
    path.file_name().map_or_else(
        || path.display().to_string(),
        |n| n.to_string_lossy().into_owned(),
    )
}
