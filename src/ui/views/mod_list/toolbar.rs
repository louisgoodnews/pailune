//! Toolbar of the mod list: import, create, rescan and bulk enable or disable buttons.

use super::super::clicked;
use crate::ui::{Action, ModAction};
use eframe::egui;

/// Import, rescan and bulk enable buttons.
pub(super) fn toolbar(ui: &mut egui::Ui) -> Vec<Action> {
    ui.horizontal(|ui| {
        clicked([
            (
                ui.button("📁 Import folder…").clicked(),
                Action::Mod(ModAction::ImportFolder),
            ),
            (
                ui.button("📦 Import archives / files…")
                    .on_hover_text(
                        ".zip .7z .rar .asi .dll .json — several at once run in parallel (Ctrl+I)",
                    )
                    .clicked(),
                Action::Mod(ModAction::ImportFiles),
            ),
            (
                ui.button("✨ Create mod…")
                    .on_hover_text("Start a new JSON mod in staging and edit it here")
                    .clicked(),
                Action::Mod(ModAction::CreateModPrompt),
            ),
            (
                ui.button("🛠 SDK Project…")
                    .on_hover_text(
                        "Spawn a new ASI plugin or JSON mod project with build templates & docs",
                    )
                    .clicked(),
                Action::Mod(ModAction::SpawnProjectPrompt),
            ),
            (
                ui.button("⟳ Rescan")
                    .on_hover_text("Look for changes in the staging folder (F5)")
                    .clicked(),
                Action::Mod(ModAction::Rescan),
            ),
            (
                ui.button("Enable all").clicked(),
                Action::Mod(ModAction::SetAll(true)),
            ),
            (
                ui.button("Disable all").clicked(),
                Action::Mod(ModAction::SetAll(false)),
            ),
        ])
    })
    .inner
}
