//! Per-frame housekeeping: job events, game process, nxm queue.

mod finish;
mod success;

use crate::instance;
use crate::launch::run;
use crate::ui::{JobState, Level, PailuneApp, StatusLine};
use std::time::{Duration, Instant};

/// How often the game process and the request spool are checked.
const POLL_INTERVAL: Duration = Duration::from_secs(1);
/// How long finished jobs stay visible in the jobs panel.
const FINISHED_LINGER: Duration = Duration::from_secs(8);

impl PailuneApp {
    /// Handles everything that happened since the last frame.
    pub fn poll(&mut self) {
        let events = self.pool.poll();
        events.into_iter().for_each(|e| self.on_job_event(e));
        self.jobs
            .retain(|j| j.finished_at.is_none_or(|t| t.elapsed() < FINISHED_LINGER));
        if self.last_poll.elapsed() < POLL_INTERVAL {
            return;
        }
        self.last_poll = Instant::now();
        self.close_refused &= self.game_job_active();
        self.process = run::game_process();
        let requests = match self.headless {
            true => Vec::new(),
            false => instance::drain(&self.paths.spool),
        };
        requests.iter().for_each(|request| match request.as_str() {
            instance::FOCUS_REQUEST => self.focus_requested = true,
            url => self.status = self.handle_nxm(url),
        });
    }

    /// Whether a job that changes the game directory is queued or running.
    pub fn game_job_active(&self) -> bool {
        self.jobs.iter().any(|j| {
            matches!(j.state, JobState::Queued | JobState::Running)
                && j.kind.access() == crate::jobs::Access::Exclusive
        })
    }

    /// Refuses the first close request while a game-folder job runs, so the
    /// job is not killed halfway; a second request closes anyway.
    pub fn guard_close(&mut self, ctx: &eframe::egui::Context) {
        let requested = ctx.input(|i| i.viewport().close_requested());
        if !requested || !self.game_job_active() || self.close_refused {
            return;
        }
        ctx.send_viewport_cmd(eframe::egui::ViewportCommand::CancelClose);
        self.close_refused = true;
        self.status = StatusLine::new(
            Level::Warning,
            "A job is changing the game folder — wait for it, or close again to quit anyway \
             (the next Unlink/Apply repairs an interrupted run)",
        );
    }
}
