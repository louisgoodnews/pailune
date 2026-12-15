//! Queuing background jobs, and the conflict analysis that follows a change.

use crate::jobs::{JobId, JobKind};
use crate::ui::{JobState, JobView, PailuneApp};

impl PailuneApp {
    /// Queues a background job and adds it to the jobs panel.
    pub(in crate::ui) fn submit(&mut self, kind: JobKind) -> JobId {
        let id = self.pool.submit(kind.clone(), &self.config);
        self.jobs.push(JobView {
            id,
            title: kind.title(),
            kind,
            state: JobState::Queued,
            progress: None,
            finished_at: None,
        });
        id
    }

    /// Starts a conflict analysis; older pending results will be ignored.
    ///
    /// At most one analysis is in flight: further requests only mark it for a
    /// re-run, so rapid toggling does not flood the pool (A-19).
    pub(in crate::ui) fn request_conflicts(&mut self) {
        if self.analysis_active() {
            self.mods.conflicts_rerun = true;
            return;
        }
        self.mods.conflict_generation += 1;
        let generation = self.mods.conflict_generation;
        self.submit(JobKind::AnalyzeConflicts(generation));
    }

    /// Whether a conflict analysis is queued or running.
    pub fn analysis_active(&self) -> bool {
        self.jobs.iter().any(|j| {
            matches!(j.kind, JobKind::AnalyzeConflicts(_))
                && matches!(j.state, JobState::Queued | JobState::Running)
        })
    }
}
