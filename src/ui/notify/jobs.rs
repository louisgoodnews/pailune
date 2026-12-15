//! The notification that a finished background job leaves behind.

use super::Level;
use crate::jobs::JobKind;
use crate::ui::PailuneApp;

/// The title of a finished job's notification; `None` for routine jobs.
pub(super) fn job_title(kind: &JobKind, ok: bool) -> Option<&'static str> {
    let title = match (kind, ok) {
        (JobKind::Import { replace: None, .. }, true) => "Mod installed",
        (JobKind::Import { .. }, true) => "Mod updated",
        (JobKind::Download(_), true) => "Download installed",
        (JobKind::Apply, true) => "Mods applied",
        (JobKind::UnlinkAll, true) => "Mods unlinked",
        (JobKind::CleanSlate, true) => "Clean slate done",
        (JobKind::Remove(_), true) => "Mod deleted",
        (JobKind::RestoreDeleted(_), true) => "Mod restored",
        (JobKind::CreateBackup { .. }, true) => "Backup created",
        (JobKind::RestoreBackup(_), true) => "Backup restored",
        (JobKind::BackupSaves, true) => "Saves backed up",
        (JobKind::RestoreSaves(_), true) => "Saves restored",
        (JobKind::RollBackInplace { .. }, true) => "In-place version restored",
        (JobKind::EditSave { .. }, true) => "Save edited",
        (JobKind::CheckUpdates, true) => "Update check finished",
        (JobKind::FetchCollection { .. }, true) => "Collection loaded",
        (JobKind::RefreshBackup, true) => "Metadata backup refreshed",
        (JobKind::AnalyzeConflicts(_) | JobKind::DescribeFile { .. }, _) => return None,
        (JobKind::ValidateKey | JobKind::FetchMod(_), true) => return None,
        (_, true) => return None,
        (_, false) => "Something failed",
    };
    Some(title)
}

impl PailuneApp {
    /// Notifies about a finished job; its message is the status line it set.
    pub(in crate::ui) fn notify_job(&mut self, kind: &JobKind, ok: bool) {
        if let Some(title) = job_title(kind, ok) {
            let level = match ok {
                true => self.status.level,
                false => Level::Error,
            };
            let text = self.status.text.clone();
            self.notices = std::mem::take(&mut self.notices).push(
                level,
                title,
                &text,
                crate::db::now(),
                std::time::Instant::now(),
            );
        }
    }
}
