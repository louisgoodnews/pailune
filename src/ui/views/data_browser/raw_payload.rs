//! Collapsible raw payload section of the Data Browser inspector: the record's hex dump and the byte patch button.

use crate::tables::browser::InspectedRecord;
use crate::ui::intent::DataBrowserAction;
use crate::ui::{ActiveFieldEdit, Action};
use eframe::egui;

/// Renders the collapsible raw payload of a record, open by default when it has no verified fields.
pub(super) fn render(ui: &mut egui::Ui, rec: &InspectedRecord, actions: &mut Vec<Action>) {
    egui::CollapsingHeader::new(format!("Raw Payload ({} bytes)", rec.payload_size))
        .id_salt("raw_payload_collapsing")
        .default_open(rec.fields.is_empty())
        .show(ui, |ui| {
            ui.horizontal(|ui| byte_patch_button(ui, actions));
            ui.add_space(4.0);
            egui::ScrollArea::vertical()
                .id_salt("raw_hex_scroll")
                .max_height(200.0)
                .show(ui, |ui| {
                    ui.add(
                        egui::TextEdit::multiline(&mut rec.raw_hex.as_str())
                            .font(egui::TextStyle::Monospace)
                            .desired_rows(6)
                            .desired_width(f32::INFINITY),
                    );
                });
        });
}

/// Renders the Add byte patch button and queues a raw field edit when it is clicked.
fn byte_patch_button(ui: &mut egui::Ui, actions: &mut Vec<Action>) {
    if ui
        .button("✏ Add byte patch")
        .on_hover_text("Create a raw byte replacement on this record")
        .clicked()
    {
        actions.push(Action::DataBrowser(DataBrowserAction::StartFieldEdit(
            ActiveFieldEdit {
                field_name: "Raw Bytes".into(),
                field_type: "hex".into(),
                original_value: String::new(),
                new_value: String::new(),
                is_raw: true,
                rel_offset: 0,
                original_hex: String::new(),
            },
        )));
    }
}
