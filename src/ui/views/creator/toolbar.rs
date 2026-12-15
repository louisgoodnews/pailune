//! Top toolbar of the Visual Creator: title, menus, deploy buttons and view controls.

use super::{add_menu, templates};
use crate::ui::intent::{CreatorAction, DeployAction};
use crate::ui::theme::{self, accent, muted};
use crate::ui::{Action, PailuneApp};
use eframe::egui::{self, RichText};

/// Renders the toolbar row and appends the actions its buttons trigger.
pub(super) fn render(ui: &mut egui::Ui, app: &mut PailuneApp, actions: &mut Vec<Action>) {
    ui.horizontal(|ui| {
        ui.label(
            RichText::new("Visual Mod Creator")
                .strong()
                .size(18.0)
                .color(accent()),
        );
        ui.add_space(8.0);

        templates::render(ui, actions);
        add_menu::render(ui, app);

        ui.add_space(12.0);

        // Apply & Deploy button
        if theme::filled_button(ui, "⚡ Apply & Deploy", accent()).clicked() {
            actions.push(Action::Creator(CreatorAction::ApplyGraph));
        }

        // Test button
        if ui.button("▶ Test (Launch)").clicked() {
            actions.push(Action::Creator(CreatorAction::ApplyGraph));
            actions.push(Action::Deploy(DeployAction::Launch));
        }

        // Export ZIP button
        if ui.button("📦 Export to ZIP").clicked() {
            actions.push(Action::Creator(CreatorAction::ExportZip));
        }

        // Project buttons: save to and reopen from the projects folder
        if ui.button("💾 Save Project").clicked() {
            actions.push(Action::Creator(CreatorAction::SaveProject));
        }
        if ui.button("📂 Open Project").clicked() {
            actions.push(Action::Creator(CreatorAction::OpenProject));
        }

        ui.checkbox(&mut app.creator.show_diff_preview, "Diff Preview");
        ui.label(RichText::new(format!("{:.0}%", app.creator.zoom * 100.0)).color(muted()));

        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            clear_button(ui, actions);
        });
    });
}

/// Renders the right-aligned Clear Canvas button and queues a clear when it is clicked.
fn clear_button(ui: &mut egui::Ui, actions: &mut Vec<Action>) {
    if ui.button("🗑 Clear Canvas").clicked() {
        actions.push(Action::Creator(CreatorAction::ClearGraph));
    }
}
