//! Edit bar of the save view: the coins shortcut, the pending-change list, and the Save and Discard buttons.

use super::value_field::value_field;
use crate::savefile::view::item_count;
use crate::ui::state::SaveView;
use crate::ui::theme::{accent, danger};
use crate::ui::{Action, BackupAction};
use eframe::egui::{self, RichText};

/// Coins shortcut, pending changes and the Save / Discard buttons.
pub(super) fn edit_bar(ui: &mut egui::Ui, view: &mut SaveView) -> Vec<Action> {
    if let Some(coins) = item_count(&view.tree, 1).cloned() {
        ui.horizontal(|ui| {
            ui.label(RichText::new("Copper coins in the pouch:").strong());
            value_field(ui, &coins, &mut view.edits);
        });
    }
    let pending = view.edits.len() + view.list_ops.len();
    let changes = match pending {
        0 => Ok(Vec::new()),
        _ => crate::ui::actions::save_changes(view),
    };
    let valid = changes.is_ok();
    // What will be written, so nothing has to be found in the tree again.
    match &changes {
        Ok(list) => list.iter().for_each(|c| {
            ui.label(
                RichText::new(format!("• {}", c.label))
                    .small()
                    .color(accent()),
            );
        }),
        Err(err) => drop(ui.label(RichText::new(err.to_string()).small().color(danger()))),
    }
    let mut actions = Vec::new();
    ui.horizontal(|ui| {
        let label = format!("💾 Save changes ({pending})…");
        if ui
            .add_enabled(pending > 0 && valid, egui::Button::new(label))
            .on_disabled_hover_text("Change a value first; red values are not valid")
            .clicked()
        {
            actions.push(Action::Backup(BackupAction::SaveEdits));
        }
        if ui
            .add_enabled(pending > 0, egui::Button::new("Discard"))
            .clicked()
        {
            actions.push(Action::Backup(BackupAction::DiscardSaveEdits));
        }
    });
    actions
}
