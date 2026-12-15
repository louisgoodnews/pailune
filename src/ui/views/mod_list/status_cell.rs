//! Status badges shown after a mod's name: Nexus origin, collection, update available, conflicts, and missing requirements.

use crate::mod_engine::model::ModEntry;
use crate::ui::PailuneApp;
use crate::ui::theme::{self, accent, danger, muted, warning};
use eframe::egui;

/// Badges after the name: Nexus origin, update available, conflicts, missing requirements.
pub(super) fn status_cell(ui: &mut egui::Ui, entry: &ModEntry, app: &PailuneApp) {
    ui.horizontal(|ui| {
        let collection = app.nexus.collections.iter().find(|c| {
            c.members
                .iter()
                .any(|m| m.mod_name.as_ref() == Some(&entry.name))
        });
        match collection {
            Some(c) => drop(theme::badge(ui, &format!("📚 {}", c.name), accent())),
            None if entry.nexus.is_some() => drop(theme::badge(ui, "NEXUS", muted())),
            None => {}
        }
        if let Some(version) = app.nexus.updates.get(&entry.name) {
            theme::badge(ui, &format!("⬆ {version}"), warning());
        }
        if let Some(c) = app.mods.conflicts.get(&entry.name) {
            if !c.wins.is_empty() || !c.loses.is_empty() {
                let color = if c.loses.is_empty() {
                    accent()
                } else {
                    danger()
                };
                theme::badge(ui, &format!("⚔ {}/{}", c.wins.len(), c.loses.len()), color)
                    .on_hover_text("Conflicts: files won / files lost");
            }
            if !c.missing.is_empty() {
                theme::badge(ui, &format!("⚠ {}", c.missing.len()), warning())
                    .on_hover_text(format!("Missing requirements: {}", c.missing.join(", ")));
            }
        }
    });
}
