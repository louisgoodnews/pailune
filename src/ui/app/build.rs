//! Building the application state from the config, the database and the paths.

use crate::backup::snapshot;
use crate::config::Config;
use crate::config::detect::{self, Discovery};
use crate::config::paths::DataPaths;
use crate::db;
use crate::jobs::{JobKind, pool::JobPool, tasks};
use crate::launch::run;
use crate::mod_engine::registry;
use crate::nexus::{handler, key};
use crate::steam::locate;
use crate::ui::guide::GuideState;
use crate::ui::{
    CreatorState, DataBrowserState, Level, LogState, ModsState, NexusState, PailuneApp,
    ProfilesState, SettingsDraft, StatusLine, Tab,
};
use eframe::egui;
use std::sync::Arc;
use std::time::Instant;

impl PailuneApp {
    /// Builds the application state around any egui context (a window's,
    /// or a headless one in tests).
    pub fn build(
        ctx: egui::Context,
        paths: DataPaths,
        config: Config,
        mut conn: rusqlite::Connection,
        notice: Option<String>,
    ) -> Self {
        let (config, discovery) = detect::resolve_game(config, &paths.config_file);
        let now = db::now();
        let staging = paths.staging.clone();
        // Startup problems are shown, never swallowed: a failed rescan falls
        // back to the stored list and reports the error.
        let synced = registry::scan(&staging)
            .and_then(|scan| db::mods::update(&mut conn, |r| Ok(registry::merge(r, &scan, now))));
        let (registry, scan_error) = match synced {
            Ok(registry) => (registry, None),
            Err(err) => (
                db::mods::load(&conn).unwrap_or_default(),
                Some(format!("Rescan failed: {err}")),
            ),
        };
        let book = db::profiles::load(&conn).unwrap_or_default();
        let collections = db::collections::load(&conn).unwrap_or_default();
        if let Err(err) = db::events::trim(&conn, 20_000) {
            tracing::warn!(%err, "could not trim the event journal");
        }
        let notice = notice.map(|n| StatusLine::new(Level::Warning, n));
        let notice = notice.or(scan_error.map(|e| StatusLine::new(Level::Error, e)));
        let pool = JobPool::spawn(
            config.jobs.max_parallel,
            paths.clone(),
            Arc::new(tasks::run),
            Arc::new(move || ctx.request_repaint()),
        );
        let info = locate::resolve(&config);
        let mut app = Self {
            draft: SettingsDraft::from_config(&config),
            applied_ui: config.ui,
            game: locate::game_status(&info),
            loader: locate::detect_loader(&info),
            backup: snapshot::status(&info, &Default::default()),
            status: notice.unwrap_or_else(|| crate::ui::startup::initial_status(&info, &discovery)),
            deployed_links: 0,
            confirm: None,
            dirty: false,
            tab: Tab::Mods,
            process: run::game_process(),
            mods: ModsState::default(),
            profiles: ProfilesState {
                book,
                ..ProfilesState::default()
            },
            nexus: NexusState {
                handler_registered: handler::is_registered(),
                collections,
                ..NexusState::default()
            },
            log: LogState::default(),
            data_browser: DataBrowserState::default(),
            creator: CreatorState::default(),
            jobs: Vec::new(),
            launch_after: None,
            last_poll: Instant::now(),
            close_refused: false,
            focus_requested: false,
            setup_open: discovery == Discovery::NotFound,
            guide: GuideState {
                open: config.behavior.show_guide && discovery != Discovery::NotFound,
                ..GuideState::default()
            },
            archives: Default::default(),
            inplace_versions: Vec::new(),
            backups: Vec::new(),
            save_backups: Vec::new(),
            save_slots: Vec::new(),
            plugins: Vec::new(),
            window: Default::default(),
            notices: Default::default(),
            loader_off: false,
            headless: false,
            job_failures: Vec::new(),
            save_view: None,
            pool,
            paths,
            config,
            conn,
            registry,
            info,
        };
        app.refresh_environment();
        app.backups = crate::app_backup::create::list(&app.paths.backups);
        app.save_backups = crate::save_backup::list(&app.paths.save_backups);
        app.save_slots = crate::save_backup::save_dir(app.info.prefix_dir.as_deref())
            .map(|dir| crate::savefile::slots::slots(&dir))
            .unwrap_or_default();
        app.schedule_auto_backup();
        app.request_conflicts();
        if key::load(&app.paths.nexus_key).is_some() {
            app.submit(JobKind::ValidateKey);
            if app.config.behavior.check_updates_on_start {
                app.submit(JobKind::CheckUpdates);
            }
        }
        app
    }
}
