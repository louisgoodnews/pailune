//! Buttons under the Data Browser edit card: add the change to the target mod, cancel, or open the mod.

use super::edit_panel::EditDraft;
use crate::tables::browser::InspectedRecord;
use crate::ui::intent::DataBrowserAction;
use crate::ui::theme::accent;
use crate::ui::{ActiveFieldEdit, Action, PailuneApp};
use eframe::egui::{self, RichText};

/// Renders the add, cancel and open-in-editor buttons, and queues the actions they trigger.
///
/// The add button is disabled while there is no target mod or no new value.
pub(super) fn render(
    ui: &mut egui::Ui,
    app: &PailuneApp,
    edit: &ActiveFieldEdit,
    rec: &InspectedRecord,
    target: &str,
    draft: &EditDraft,
    actions: &mut Vec<Action>,
) {
    ui.horizontal(|ui| {
        let can_add = !target.is_empty() && !draft.new_value.trim().is_empty();
        let add_btn = egui::Button::new(
            RichText::new("💾 Add change to mod")
                .strong()
                .color(egui::Color32::WHITE),
        )
        .fill(accent());

        if ui.add_enabled(can_add, add_btn).clicked() {
            actions.push(add_change(app, edit, rec, target, draft));
        }
        if ui.button("Cancel").clicked() {
            actions.push(Action::DataBrowser(DataBrowserAction::CancelFieldEdit));
        }
        if !target.is_empty()
            && ui
                .button("🔍 Open in Editor")
                .on_hover_text("Open target mod in JSON editor")
                .clicked()
        {
            actions.push(Action::Mod(crate::ui::ModAction::Select(
                target.to_string(),
            )));
            actions.push(Action::SwitchTab(crate::ui::Tab::Mods));
        }
    });
}

/// Builds the action that adds the edit as a change in the target mod.
fn add_change(
    app: &PailuneApp,
    edit: &ActiveFieldEdit,
    rec: &InspectedRecord,
    target: &str,
    draft: &EditDraft,
) -> Action {
    Action::DataBrowser(DataBrowserAction::AddChangeToMod {
        mod_name: target.to_string(),
        table_stem: app.data_browser.selected_table.clone().unwrap_or_default(),
        record_name: rec.name.clone(),
        record_key: rec.key,
        field_name: if edit.is_raw {
            None
        } else {
            Some(edit.field_name.clone())
        },
        new_value: draft.new_value.clone(),
        is_raw: edit.is_raw,
        rel_offset: parse_offset(&draft.rel_offset),
        original_hex: draft.original_hex.clone(),
    })
}

/// Parses a relative offset typed in the edit card.
///
/// Text starting with `0x` or `0X` is read as hex, anything else as decimal.
/// Returns 0 when the text does not parse.
fn parse_offset(text: &str) -> usize {
    if text.starts_with("0x") || text.starts_with("0X") {
        usize::from_str_radix(
            text.trim_start_matches("0x").trim_start_matches("0X"),
            16,
        )
        .unwrap_or(0)
    } else {
        text.parse().unwrap_or(0)
    }
}
