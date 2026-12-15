//! Page layout for the diagnostics page: the sections in order, then the locations of Pailune's files.

use super::meta_backup::backup_section;
use super::plugins::plugin_section;
use super::proton::proton_section;
use crate::ui::theme::muted;
use crate::ui::{Action, PailuneApp};
use eframe::egui::{self, RichText};

/// Renders the diagnostics page: archives, Proton, metadata backup, paths.
pub fn show(ui: &mut egui::Ui, app: &PailuneApp) -> Vec<Action> {
    proton_section(ui, app);
    ui.separator();
    plugin_section(ui, app);
    ui.separator();
    let actions = backup_section(ui, app);
    ui.separator();
    path_list(ui, app);
    actions
}

/// Renders the locations of Pailune's config, staging, database, backup and log files.
fn path_list(ui: &mut egui::Ui, app: &PailuneApp) {
    let paths = [
        ("Settings", &app.paths.config_file),
        ("Staging", &app.paths.staging),
        ("Database", &app.paths.database),
        ("Backups", &app.paths.backups),
        ("Logs", &app.paths.logs),
    ];
    paths.into_iter().for_each(|(what, path)| {
        ui.label(
            RichText::new(format!("{what}: {}", path.display()))
                .small()
                .color(muted()),
        );
    });
}
