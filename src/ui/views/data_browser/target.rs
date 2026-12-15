//! Target mod picker in the Data Browser inspector: chooses the mod that field edits are written to.

use crate::ui::intent::DataBrowserAction;
use crate::ui::{Action, PailuneApp};
use eframe::egui::{self, RichText};

/// Returns the names of every mod in the registry, in registry order.
pub(super) fn available_mods(app: &PailuneApp) -> Vec<String> {
    app.registry.mods.iter().map(|m| m.name.clone()).collect()
}

/// Returns the mod that edits are written to.
///
/// Prefers the explicit choice, then the mod selected in the mod list, then the
/// first available mod. Returns an empty string when there are no mods.
pub(super) fn current_target(app: &PailuneApp, available: &[String]) -> String {
    app.data_browser
        .target_mod
        .clone()
        .or_else(|| app.mods.selected.clone())
        .or_else(|| available.first().cloned())
        .unwrap_or_default()
}

/// Renders the target row: the mod dropdown and the New Mod button.
pub(super) fn target_row(
    ui: &mut egui::Ui,
    available: &[String],
    current: &str,
    actions: &mut Vec<Action>,
) {
    ui.horizontal(|ui| {
        ui.label(RichText::new("Target Mod:").strong());
        mod_dropdown(ui, available, current, actions);
        new_mod_button(ui, actions);
    });
}

/// Renders the dropdown of mods, with the current target shown as its label.
fn mod_dropdown(ui: &mut egui::Ui, available: &[String], current: &str, actions: &mut Vec<Action>) {
    let label = if current.is_empty() {
        "Select a mod…"
    } else {
        current
    };
    egui::ComboBox::from_id_salt("db_inspector_target_mod")
        .selected_text(label)
        .show_ui(ui, |ui| {
            for name in available {
                mod_choice(ui, name, current, actions);
            }
        });
}

/// Renders one mod entry in the dropdown and queues a select when it is clicked.
fn mod_choice(ui: &mut egui::Ui, name: &str, current: &str, actions: &mut Vec<Action>) {
    if ui.selectable_label(name == current, name).clicked() {
        actions.push(Action::DataBrowser(DataBrowserAction::SetTargetMod(
            name.to_string(),
        )));
    }
}

/// Renders the New Mod button and queues the create prompt when it is clicked.
fn new_mod_button(ui: &mut egui::Ui, actions: &mut Vec<Action>) {
    if ui
        .button("+ New Mod")
        .on_hover_text("Create a new JSON mod in staging")
        .clicked()
    {
        actions.push(Action::Mod(crate::ui::ModAction::CreateModPrompt));
    }
}
