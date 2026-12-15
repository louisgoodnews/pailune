//! The CLI engine: its state type, the job timeout and its constructor and accessors.

use super::super::ops::{Op, Report};
use super::actions;
use super::doctor_repair;
use super::export;
use super::import;
use super::settle;
use crate::config::Config;
use crate::config::paths::DataPaths;
use crate::error::{PailuneError, Result};
use crate::instance::{self, InstanceLock};
use crate::ui::Level;
use crate::ui::PailuneApp;
use crate::ui::StatusLine;
use std::time::Duration;

/// Longest wait for background jobs of one operation.
pub(super) const JOB_TIMEOUT: Duration = Duration::from_secs(3600);

/// A headless application holding the instance lock.
pub struct Engine {
    pub(super) app: PailuneApp,
    pub(super) _lock: InstanceLock,
}

impl Engine {
    /// Takes the instance lock and starts the application without a window.
    pub fn open(paths: DataPaths, config: Config) -> Result<Self> {
        let lock =
            instance::try_lock_for(&paths, Duration::from_millis(500))?.ok_or_else(|| {
                PailuneError::Invalid(
                    "the Pailune window is open — make changes there, or close it first".into(),
                )
            })?;
        let conn = crate::db::open(&paths.database)?;
        let ctx = eframe::egui::Context::default();
        let mut app = PailuneApp::build(ctx, paths, config, conn, None);
        app.guide.open = false;
        app.headless = true;
        settle(&mut app);
        Ok(Self { app, _lock: lock })
    }

    /// Runs one changing operation to completion, including its jobs.
    pub fn run(self, op: &Op) -> Result<Report> {
        let mut app = self.app;
        let known = |name: &str| app.registry.mods.iter().any(|m| m.name == name);
        let unknown: Vec<&String> = match op {
            Op::SetEnabled { names, .. } => names.iter().filter(|n| !known(n)).collect(),
            Op::Move { name, .. } | Op::SetVariant { name, .. } | Op::Delete { name } => {
                std::iter::once(name).filter(|n| !known(n)).collect()
            }
            _ => Vec::new(),
        };
        if let Some(name) = unknown.first() {
            return Err(PailuneError::Invalid(format!("no mod named '{name}'")));
        }
        match op {
            Op::ExportList { path } => return export(&app, path),
            Op::ImportList { path } => return import(&mut app, path),
            Op::DoctorRepair(confirmed) => return doctor_repair(&app, *confirmed),
            _ => {}
        }
        app.process = crate::launch::run::game_process();
        app.status = StatusLine::new(Level::Info, "");
        app.job_failures.clear();
        actions(op).into_iter().for_each(|a| app.dispatch(a));
        settle(&mut app);
        let failures = std::mem::take(&mut app.job_failures);
        match (
            app.status.level,
            failures.is_empty(),
            app.status.text.is_empty(),
        ) {
            (Level::Error, _, _) => Err(PailuneError::Invalid(app.status.text.clone())),
            (_, false, _) => Err(PailuneError::Invalid(failures.join("; "))),
            (_, true, true) => Ok(Report::text("nothing to do")),
            _ => Ok(Report::text(app.status.text.clone())),
        }
    }
}
