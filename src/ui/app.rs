//! Bootstrapping and the eframe [`App`](eframe::App) implementation.

mod build;
mod frame;

use super::theme;
use super::{PailuneApp, Tab};
use crate::config::Config;
use crate::config::paths::DataPaths;
use eframe::egui;

impl PailuneApp {
    /// Opens the database, starts the job pool and takes the first backup.
    pub fn new(
        cc: &eframe::CreationContext<'_>,
        paths: DataPaths,
        config: Config,
        conn: rusqlite::Connection,
        notice: Option<String>,
    ) -> Self {
        theme::apply(&cc.egui_ctx, &config.ui);
        super::startup::spawn_ticker(cc.egui_ctx.clone());
        Self::build(cc.egui_ctx.clone(), paths, config, conn, notice)
    }

    /// Applies appearance preferences when they change; on the settings
    /// page the unsaved draft is previewed live (R-29).
    fn sync_appearance(&mut self, ctx: &egui::Context) {
        let wanted = match self.tab {
            Tab::Settings => self.draft.config.ui,
            _ => self.config.ui,
        };
        if wanted != self.applied_ui {
            theme::apply(ctx, &wanted);
            self.applied_ui = wanted;
        }
        theme::sync(ctx);
    }
}
