//! Status badges shown after a mod's name: Nexus origin, collection, update available, conflicts, and missing requirements.

use crate::mod_engine::conflicts::ModConflicts;
use crate::mod_engine::model::ModEntry;
use crate::ui::PailuneApp;
use crate::ui::theme::{self, accent, danger, muted, warning};
use eframe::egui;

/// Badges after the name: Nexus origin, update available, conflicts, missing requirements.
pub(super) fn status_cell(ui: &mut egui::Ui, entry: &ModEntry, app: &PailuneApp) {
    let collection = app.nexus.collections.iter().find(|c| {
        c.members
            .iter()
            .any(|m| m.mod_name.as_ref() == Some(&entry.name))
    });
    let origin = match (collection, entry.nexus.is_some()) {
        (Some(c), _) => Some((format!("📚 {}", c.name), accent())),
        (None, true) => Some(("NEXUS".to_string(), muted())),
        (None, false) => None,
    };
    ui.horizontal(|ui| {
        if let Some((text, color)) = &origin {
            drop(theme::badge(ui, text, *color));
        }
        if let Some(version) = app.nexus.updates.get(&entry.name) {
            theme::badge(ui, &format!("⬆ {version}"), warning());
        }
        if let Some(c) = app.mods.conflicts.get(&entry.name) {
            conflict_badges(ui, c);
        }
    });
}

/// Badges for the files won and lost, and for the requirements still missing.
fn conflict_badges(ui: &mut egui::Ui, c: &ModConflicts) {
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
