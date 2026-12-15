//! The JSON patches section of a mod's details panel: the heading, then one editor per JSON file.

use super::editor::editor;
use crate::mod_engine::model::{ModDetails, ModEntry};
use crate::mod_engine::plan::Placement;
use crate::ui::theme::muted;
use crate::ui::{Action, PailuneApp};
use eframe::egui::{self, RichText};
use std::path::PathBuf;

/// The JSON patches section of a mod; empty when it ships none.
pub fn show(
    ui: &mut egui::Ui,
    entry: &ModEntry,
    details: &ModDetails,
    app: &PailuneApp,
) -> Vec<Action> {
    let files = json_files(details);
    if files.is_empty() {
        return Vec::new();
    }
    let root = app.paths.staging.join(&entry.name);
    let game_dir = match app.game {
        crate::steam::GameStatus::Ready => Some(app.info.game_dir.as_path()),
        _ => None,
    };
    ui.separator();
    ui.label(RichText::new("JSON patches").strong());
    ui.label(
        RichText::new("Edits take effect with the next Apply. Original bytes are checked first.")
            .color(muted()),
    );
    files
        .iter()
        .flat_map(|rel| editor(ui, &root.join(rel), rel, files.len() == 1, game_dir, entry))
        .collect()
}

/// The JSON patch files among the mod's (already listed) files.
fn json_files(details: &ModDetails) -> Vec<PathBuf> {
    details
        .files
        .iter()
        .filter(|f| f.placement == Placement::JsonPatch)
        .map(|f| f.rel.clone())
        .collect()
}
