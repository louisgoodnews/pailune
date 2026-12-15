//! ASI plugins section of the diagnostics page: each plugin in the game folder and who installed it.

use crate::mod_engine::plugins::Plugin;
use crate::ui::theme::{muted, warning};
use crate::ui::PailuneApp;
use eframe::egui::{self, RichText};

/// ASI plugins in the game folder and who installed them (D-12).
pub(super) fn plugin_section(ui: &mut egui::Ui, app: &PailuneApp) {
    ui.heading("ASI plugins");
    if app.plugins.is_empty() {
        ui.label(RichText::new("No .asi plugins in bin64/, scripts/ or plugins/.").color(muted()));
        return;
    }
    egui::Grid::new("asi_plugins")
        .striped(true)
        .num_columns(3)
        .show(ui, |ui| {
            app.plugins.iter().for_each(|p| plugin_row(ui, p));
        });
    ui.label(
        RichText::new("Plugins hook the game's code and often break after game updates; check their mod pages then.")
            .color(muted()),
    );
}

/// Renders one plugin's row: its name, its owner, and whether it has an ini file.
fn plugin_row(ui: &mut egui::Ui, p: &Plugin) {
    ui.label(&p.name);
    match &p.owner {
        Some(owner) => drop(ui.label(format!("from {owner}"))),
        None => {
            drop(ui.label(RichText::new("not installed by Pailune").color(warning())))
        }
    }
    ui.label(
        RichText::new(if p.ini.is_some() {
            "has settings (.ini)"
        } else {
            ""
        })
        .color(muted()),
    );
    ui.end_row();
}
