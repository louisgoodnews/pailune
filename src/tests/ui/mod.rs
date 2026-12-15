//! UI actions end to end: a real `PailuneApp` with a headless egui context,
//! driven through `dispatch` and `poll` like the buttons do.
//!
//! This module holds the shared helpers; each behaviour has its own file.

mod creator;
mod data_browser;
mod dry_run;
mod mods;
mod nexus;
mod packaging;
mod profiles;
mod rebase;
mod spawn_project;

use crate::config::paths::DataPaths;
use crate::ui::{JobState, PailuneApp};
use std::time::{Duration, Instant};

/// A `PailuneApp` with the fixture's paths and a headless egui context.
pub(super) fn app(fx: &crate::tests::Fixture) -> PailuneApp {
    let root = fx.staging.parent().unwrap().to_path_buf();
    let paths = DataPaths::under(&root, &root);
    paths.create_dirs().unwrap();
    let conn = crate::db::open(&paths.database).unwrap();
    PailuneApp::build(
        eframe::egui::Context::default(),
        paths,
        fx.config.clone(),
        conn,
        None,
    )
}

/// Polls until no job is queued or running.
pub(super) fn settle(app: &mut PailuneApp) {
    let start = Instant::now();
    loop {
        app.poll();
        let busy = app
            .jobs
            .iter()
            .any(|j| matches!(j.state, JobState::Queued | JobState::Running));
        if !busy || start.elapsed() > Duration::from_secs(20) {
            return;
        }
        std::thread::sleep(Duration::from_millis(10));
    }
}
