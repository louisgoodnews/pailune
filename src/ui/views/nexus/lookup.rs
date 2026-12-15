//! Lookup section of the Nexus page: the mod number or address field with Fetch, Open and Check updates.

use super::intents::pick;
use crate::ui::{Action, NexusAction, PailuneApp};
use eframe::egui;

/// Mod number or address field with Fetch, Open and Check updates.
pub(super) fn lookup(ui: &mut egui::Ui, app: &mut PailuneApp) -> Vec<Action> {
    ui.horizontal(|ui| {
        ui.add(
            egui::TextEdit::singleline(&mut app.nexus.mod_id_draft)
                .hint_text("Mod id or nexusmods.com URL"),
        );
        let fetch = ui.button("🔍 Fetch").clicked();
        let open = ui.button("🌐 Open on Nexus").clicked();
        let updates = ui.button("⬆ Check updates").clicked();
        pick([
            (fetch, NexusAction::Fetch),
            (open, NexusAction::OpenPage),
            (updates, NexusAction::CheckUpdates),
        ])
    })
    .inner
}
