//! Placeholder states of the Data Browser: no game installation, or tables still loading.

use crate::ui::theme::muted;
use crate::ui::Action;
use eframe::egui::{self, RichText};

/// Renders the notice shown when no game installation is found, with a button to open Settings.
pub(super) fn game_missing(ui: &mut egui::Ui, actions: &mut Vec<Action>) {
    ui.vertical_centered(|ui| {
        ui.add_space(30.0);
        ui.label(RichText::new("Game installation not found").size(18.0));
        ui.label(
            RichText::new(
                "The Data Browser reads data tables from Crimson Desert's archive group 0008. \
                 Configure the game location in Settings › Game.",
            )
            .color(muted()),
        );
        ui.add_space(10.0);
        if ui.button("⚙ Open Settings").clicked() {
            actions.push(Action::SwitchTab(crate::ui::Tab::Settings));
        }
    });
}

/// Renders the placeholder shown while the archive tables are being read.
pub(super) fn loading(ui: &mut egui::Ui) {
    ui.centered_and_justified(|ui| {
        ui.label("Loading archive tables…");
    });
}
