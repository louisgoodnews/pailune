//! Verified-fields table of the Data Browser inspector: one row per decoded field, with an edit button.

use crate::tables::browser::{DecodedField, InspectedRecord};
use crate::ui::intent::DataBrowserAction;
use crate::ui::theme::{accent, muted};
use crate::ui::{Action, ActiveFieldEdit};
use eframe::egui::{self, RichText};
use egui_extras::{Column, TableBody, TableBuilder, TableRow};

/// Renders the verified fields of a record as a table.
pub(super) fn verified_fields(ui: &mut egui::Ui, rec: &InspectedRecord, actions: &mut Vec<Action>) {
    ui.label(RichText::new("Verified Fields").strong());
    egui::ScrollArea::vertical()
        .id_salt("inspector_fields_scroll")
        .show(ui, |ui| {
            TableBuilder::new(ui)
                .id_salt("fields_table")
                .striped(true)
                .column(Column::initial(120.0).resizable(true))
                .column(Column::initial(70.0).resizable(true))
                .column(Column::remainder())
                .column(Column::initial(65.0))
                .header(20.0, |mut header| {
                    header.col(|ui| {
                        ui.strong("Field");
                    });
                    header.col(|ui| {
                        ui.strong("Type");
                    });
                    header.col(|ui| {
                        ui.strong("Value");
                    });
                    header.col(|ui| {
                        ui.strong("Action");
                    });
                })
                .body(|body| fields_body(body, &rec.fields, actions));
        });
}

/// Fills the table body with one row for each field.
fn fields_body(mut body: TableBody<'_>, fields: &[DecodedField], actions: &mut Vec<Action>) {
    for field in fields {
        body.row(20.0, |row| field_row(row, field, actions));
    }
}

/// Fills one table row with a field's name, type, value and edit button.
fn field_row(mut row: TableRow<'_, '_>, field: &DecodedField, actions: &mut Vec<Action>) {
    row.col(|ui| {
        ui.label(RichText::new(&field.name).strong());
    });
    row.col(|ui| {
        ui.label(RichText::new(&field.meaning).small().color(muted()));
    });
    row.col(|ui| {
        ui.label(RichText::new(&field.value).color(accent()));
    });
    row.col(|ui| edit_button(ui, field, actions));
}

/// Renders the Edit button of an editable field and queues a field edit when it is clicked.
fn edit_button(ui: &mut egui::Ui, field: &DecodedField, actions: &mut Vec<Action>) {
    if field.editable
        && ui
            .button("✏ Edit")
            .on_hover_text("Modify this field and add to mod")
            .clicked()
    {
        actions.push(Action::DataBrowser(DataBrowserAction::StartFieldEdit(
            ActiveFieldEdit {
                field_name: field.name.clone(),
                field_type: field.meaning.clone(),
                original_value: field.value.clone(),
                new_value: field.value.clone(),
                is_raw: false,
                rel_offset: field.offset,
                original_hex: field.raw_hex.clone(),
            },
        )));
    }
}
