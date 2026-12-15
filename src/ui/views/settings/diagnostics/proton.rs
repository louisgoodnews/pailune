//! Proton section of the diagnostics page: the archives, the Proton prefix and install, and the launch options ASI mods need.

use super::archives::archive_section;
use crate::launch::proton;
use crate::steam::locate::launch_options;
use crate::ui::theme::{muted, warning};
use crate::ui::PailuneApp;
use eframe::egui::{self, RichText};

/// Archives, Proton prefix and the launch options ASI mods need.
pub(super) fn proton_section(ui: &mut egui::Ui, app: &PailuneApp) {
    archive_section(ui, app);
    ui.separator();
    ui.heading("Proton");
    let prefix = app
        .info
        .prefix_dir
        .as_ref()
        .map_or("not found".to_string(), |p| p.display().to_string());
    ui.label(
        RichText::new(format!("Prefix: {prefix}"))
            .small()
            .color(muted()),
    );
    let proton = proton::setup(&app.info).map_or(
        "not found (start the game once from Steam)".to_string(),
        |s| s.proton_dir.display().to_string(),
    );
    ui.label(
        RichText::new(format!("Proton: {proton}"))
            .small()
            .color(muted()),
    );
    match launch_options(app.loader) {
        Some(opts) => {
            ui.label(
                RichText::new("Steam launch options (or a profile's options) for ASI mods:")
                    .small(),
            );
            ui.code(opts);
        }
        None => drop(
            ui.label(
                RichText::new("Install an ASI loader (e.g. version.dll) to use ASI mods.")
                    .small()
                    .color(warning()),
            ),
        ),
    }
}
