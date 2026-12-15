//! Tab row of the top bar: one selectable label per page, with the folder actions on the right.

use super::super::clicked;
use super::folder_actions;
use crate::ui::{Action, PailuneApp, Tab};
use eframe::egui::{self, RichText};

/// Pages shown in the tab row, in display order, with their labels.
const TABS: [(Tab, &str); 8] = [
    (Tab::Mods, "Mods"),
    (Tab::Saves, "Saves"),
    (Tab::DataBrowser, "Data Browser"),
    (Tab::Creator, "Visual Creator"),
    (Tab::Profiles, "Profiles"),
    (Tab::Nexus, "Nexus"),
    (Tab::Log, "Log"),
    (Tab::Settings, "Settings"),
];

/// Renders the tab row: page tabs on the left, the folder actions on the right.
pub(super) fn render(ui: &mut egui::Ui, app: &PailuneApp, actions: &mut Vec<Action>) {
    ui.horizontal(|ui| {
        let tabs = TABS.map(|(tab, label)| {
            let text = RichText::new(label).strong().size(15.0);
            (
                ui.selectable_label(app.tab == tab, text).clicked(),
                Action::SwitchTab(tab),
            )
        });
        actions.extend(clicked(tabs));
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            folder_actions::render(ui, app, actions);
        });
    });
}
