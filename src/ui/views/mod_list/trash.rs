//! Recently deleted mods section of the mod list, with restore and permanent-delete buttons.

use super::super::clicked;
use crate::mod_engine::trash::TrashItem;
use crate::ui::{Action, ModAction, PailuneApp};
use eframe::egui;

/// "Recently deleted" mods with restore and permanent-delete buttons.
pub(super) fn trash(ui: &mut egui::Ui, app: &PailuneApp) -> Vec<Action> {
    if app.mods.trash.is_empty() {
        return Vec::new();
    }
    egui::CollapsingHeader::new(format!("🗑 Recently deleted ({})", app.mods.trash.len()))
        .id_salt("trash")
        .show(ui, |ui| {
            app.mods
                .trash
                .iter()
                .flat_map(|item| trash_row(ui, item))
                .collect()
        })
        .body_returned
        .unwrap_or_default()
}

/// Renders one deleted mod's name with its restore and permanent-delete buttons.
fn trash_row(ui: &mut egui::Ui, item: &TrashItem) -> Vec<Action> {
    ui.horizontal(|ui| {
        ui.label(&item.name);
        clicked([
            (
                ui.small_button("Restore").clicked(),
                Action::Mod(ModAction::RestoreDeleted(item.id.clone())),
            ),
            (
                ui.small_button("Delete forever").clicked(),
                Action::Mod(ModAction::PurgeDeleted(item.id.clone())),
            ),
        ])
    })
    .inner
}
