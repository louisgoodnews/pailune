//! Inspector column of the Data Browser: the details of the selected record and its edit panels.

use super::{edit_panel, fields, raw_payload, target};
use crate::tables::browser::InspectedRecord;
use crate::ui::theme::{accent, muted};
use crate::ui::{Action, PailuneApp};
use eframe::egui::{self, RichText};

/// Renders the inspector column, showing the inspected record or a prompt to select one.
pub(super) fn inspector_column(ui: &mut egui::Ui, app: &PailuneApp, actions: &mut Vec<Action>) {
    ui.allocate_ui(
        egui::vec2(ui.available_width(), ui.available_height()),
        |ui| {
            ui.vertical(|ui| inspector_body(ui, app, actions));
        },
    );
}

/// Renders the inspector heading, then the inspected record or a prompt beneath it.
fn inspector_body(ui: &mut egui::Ui, app: &PailuneApp, actions: &mut Vec<Action>) {
    ui.heading("Inspector");
    ui.separator();
    match &app.data_browser.inspected {
        Some(rec) => actions.extend(render_inspector(ui, app, rec)),
        None => {
            ui.label(RichText::new("Select a record to inspect its values.").color(muted()));
        }
    }
}

/// Renders everything for one inspected record and returns the actions it raised.
fn render_inspector(ui: &mut egui::Ui, app: &PailuneApp, rec: &InspectedRecord) -> Vec<Action> {
    let mut actions = Vec::new();
    header_lines(ui, rec);

    let available_mods = target::available_mods(app);
    let current_target = target::current_target(app, &available_mods);
    target::target_row(ui, &available_mods, &current_target, &mut actions);
    ui.add_space(8.0);

    if let Some(edit) = &app.data_browser.active_edit {
        edit_panel::render(ui, app, edit, rec, &current_target, &mut actions);
        ui.add_space(8.0);
    }

    if rec.fields.is_empty() {
        ui.label(
            RichText::new("No verified layout for this table yet. Showing raw payload bytes:")
                .small()
                .color(muted()),
        );
    } else {
        fields::verified_fields(ui, rec, &mut actions);
        ui.add_space(8.0);
    }

    raw_payload::render(ui, rec, &mut actions);
    actions
}

/// Renders the record's name, key and payload size.
fn header_lines(ui: &mut egui::Ui, rec: &InspectedRecord) {
    ui.label(
        RichText::new(format!("Record: {}", rec.name))
            .size(16.0)
            .strong()
            .color(accent()),
    );
    ui.label(
        RichText::new(format!(
            "Key: {} | Size: {} bytes",
            rec.key, rec.payload_size
        ))
        .small()
        .color(muted()),
    );
    ui.add_space(8.0);
}
