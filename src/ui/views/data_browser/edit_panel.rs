//! Edit card shown in the Data Browser inspector while a field or raw byte patch is being edited.

use super::edit_actions;
use crate::tables::browser::InspectedRecord;
use crate::ui::theme::{self, accent, muted};
use crate::ui::{ActiveFieldEdit, Action, PailuneApp};
use eframe::egui::{self, RichText};

/// Editable text copies of an active edit, changed in place by the card's inputs.
pub(super) struct EditDraft {
    /// The value the edit will write, as typed.
    pub(super) new_value: String,
    /// The relative offset as typed, in decimal or with a `0x` prefix.
    pub(super) rel_offset: String,
    /// The original bytes as hex, for a raw patch.
    pub(super) original_hex: String,
}

impl EditDraft {
    /// Copies the text values of an active edit into a draft the inputs can change.
    pub(super) fn from_edit(edit: &ActiveFieldEdit) -> Self {
        Self {
            new_value: edit.new_value.clone(),
            rel_offset: edit.rel_offset.to_string(),
            original_hex: edit.original_hex.clone(),
        }
    }
}

/// Renders the edit card for the active field edit, with its inputs and buttons.
pub(super) fn render(
    ui: &mut egui::Ui,
    app: &PailuneApp,
    edit: &ActiveFieldEdit,
    rec: &InspectedRecord,
    target: &str,
    actions: &mut Vec<Action>,
) {
    theme::card_frame(ui.visuals()).show(ui, |ui| {
        title_row(ui, edit);
        if !edit.is_raw {
            current_value_row(ui, edit);
        }
        let mut draft = EditDraft::from_edit(edit);
        draft_inputs(ui, edit.is_raw, &mut draft);
        edit_actions::render(ui, app, edit, rec, target, &draft, actions);
    });
}

/// Renders the card's title: the raw patch label, or the field being modified and its type.
fn title_row(ui: &mut egui::Ui, edit: &ActiveFieldEdit) {
    ui.horizontal(|ui| {
        if edit.is_raw {
            ui.label(RichText::new("✏ Raw Byte Patch").strong().color(accent()));
        } else {
            ui.label(
                RichText::new(format!("✏ Modify field: {}", edit.field_name))
                    .strong()
                    .color(accent()),
            );
            ui.label(
                RichText::new(format!("({})", edit.field_type))
                    .small()
                    .color(muted()),
            );
        }
    });
}

/// Renders the field's current value, shown for a field edit but not for a raw patch.
fn current_value_row(ui: &mut egui::Ui, edit: &ActiveFieldEdit) {
    ui.horizontal(|ui| {
        ui.label("Current value:");
        ui.monospace(&edit.original_value);
    });
}

/// Renders the inputs for the new value, or for the offset and hex of a raw patch.
fn draft_inputs(ui: &mut egui::Ui, is_raw: bool, draft: &mut EditDraft) {
    if is_raw {
        raw_inputs(ui, draft);
        return;
    }
    ui.horizontal(|ui| {
        ui.label("New value:");
        ui.add(egui::TextEdit::singleline(&mut draft.new_value).desired_width(180.0));
    });
}

/// Renders the relative offset, original hex and new hex inputs of a raw byte patch.
fn raw_inputs(ui: &mut egui::Ui, draft: &mut EditDraft) {
    ui.horizontal(|ui| {
        ui.label("Relative offset:");
        ui.add(egui::TextEdit::singleline(&mut draft.rel_offset).desired_width(80.0));
    });
    ui.horizontal(|ui| {
        ui.label("Original hex:");
        ui.add(egui::TextEdit::singleline(&mut draft.original_hex).desired_width(160.0));
    });
    ui.horizontal(|ui| {
        ui.label("New hex:");
        ui.add(egui::TextEdit::singleline(&mut draft.new_value).desired_width(160.0));
    });
}
