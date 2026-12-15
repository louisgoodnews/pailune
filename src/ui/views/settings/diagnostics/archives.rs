//! Game archives section of the diagnostics page: game version, registered pack groups and inactive archive folders.

use crate::ui::PailuneApp;
use crate::ui::theme::{danger, warning};
use eframe::egui::{self, RichText};

/// Game version, registered pack groups and inactive archive folders.
pub(super) fn archive_section(ui: &mut egui::Ui, app: &PailuneApp) {
    ui.heading("Game archives");
    let status = &app.archives;
    let version = status.version.as_deref().unwrap_or("unknown");
    ui.label(
        RichText::new(format!(
            "Game version {version} · {} pack groups registered",
            status.registered
        ))
        .small(),
    );
    if let Some(err) = &status.error {
        ui.label(
            RichText::new(format!("Cannot read meta/0.papgt: {err}"))
                .small()
                .color(danger()),
        );
    }
    if !status.unregistered.is_empty() {
        ui.label(
            RichText::new(format!(
                "Inactive archive folders (not loaded by the game, e.g. left by another mod manager): {}",
                status.unregistered.join(", ")
            ))
            .small()
            .color(warning()),
        );
    }
}
