//! Updating the jobs panel when a job finishes, and reporting its failure.

use crate::jobs::{JobEvent, JobKind, JobUpdate};
use crate::ui::{JobState, Level, PailuneApp, StatusLine};
use std::time::Instant;

impl PailuneApp {
    /// Updates the jobs panel and reacts to a finished job.
    pub(super) fn on_job_event(&mut self, event: JobEvent) {
        let Some(view) = self.jobs.iter_mut().find(|j| j.id == event.id) else {
            return;
        };
        let result = match event.update {
            JobUpdate::Started => {
                view.state = JobState::Running;
                return;
            }
            JobUpdate::Progress { done, total } => {
                view.progress = Some((done, total));
                return;
            }
            JobUpdate::Finished(result) => result,
        };
        view.state = if result.is_ok() {
            JobState::Succeeded
        } else {
            JobState::Failed
        };
        view.finished_at = Some(Instant::now());
        let kind = view.kind.clone();
        let (noted, ok) = (kind.clone(), result.is_ok());
        if matches!(kind, JobKind::AnalyzeConflicts(_))
            && std::mem::take(&mut self.mods.conflicts_rerun)
        {
            self.request_conflicts();
        }
        match result {
            Ok(output) => self.on_success(event.id, kind, output),
            Err(message) => {
                if self.launch_after == Some(event.id) {
                    self.launch_after = None;
                }
                if let JobKind::DescribeFile { mod_id, file_id } = kind {
                    self.lookup_failed(mod_id, file_id, &message);
                }
                self.job_failures.push(message.clone());
                self.status = StatusLine::new(Level::Error, message);
            }
        }
        self.notify_job(&noted, ok);
        if let Err(err) = self.reload() {
            self.status = StatusLine::new(Level::Error, err.to_string());
        }
        self.refresh_environment();
    }

    /// Shows the ids (and why names are missing) instead of a lookup spinner.
    fn lookup_failed(&mut self, mod_id: u64, file_id: u64, message: &str) {
        let summary = crate::nexus::FileSummary {
            mod_id,
            file_id,
            mod_name: format!("Nexus mod {mod_id}"),
            file_name: format!("file {file_id} (names unavailable: {message})"),
            version: String::new(),
            size_kb: 0,
        };
        self.nexus
            .incoming
            .iter_mut()
            .filter(|i| i.link.mod_id == mod_id && i.link.file_id == file_id && i.summary.is_none())
            .for_each(|i| i.summary = Some(summary.clone()));
    }
}
