//! One JSON file in the JSON patches section: its collapsible section, the checks, and the editor body.

use super::buttons::buttons;
use super::changes;
use super::draft::Draft;
use super::summary::summary;
use crate::mod_engine::model::ModEntry;
use crate::patch::dry_run::ModDryRun;
use crate::patch::{JsonMod, document};
use crate::ui::Action;
use crate::ui::theme::{danger, muted};
use eframe::egui::{self, RichText};
use std::path::Path;

/// One JSON file: summary, table or raw text, and the buttons. The file is
/// read only while its section is open; a mod's only file starts open.
pub(super) fn editor(
    ui: &mut egui::Ui,
    path: &Path,
    rel: &Path,
    only: bool,
    game_dir: Option<&Path>,
    entry: &ModEntry,
) -> Vec<Action> {
    let id = egui::Id::unique(("pailune_json", path));
    let mut actions = Vec::new();
    egui::CollapsingHeader::new(rel.display().to_string())
        .id_salt(id)
        .default_open(only)
        .show(ui, |ui| {
            file_body(ui, id, path, entry, game_dir, &mut actions)
        });
    actions
}

/// Renders the open file: its status, summary, buttons and body, then stores the draft back.
fn file_body(
    ui: &mut egui::Ui,
    id: egui::Id,
    path: &Path,
    entry: &ModEntry,
    game_dir: Option<&Path>,
    actions: &mut Vec<Action>,
) {
    let saved = std::fs::read_to_string(path).unwrap_or_default();
    let mut draft: Draft = ui.data(|d| d.get_temp(id)).unwrap_or_default();
    // Untouched drafts follow the file on disk.
    if draft.text == draft.base && draft.base != saved {
        draft.base = saved.clone();
        draft.text = saved.clone();
    }
    if draft.base != saved {
        ui.label(
            RichText::new("The file changed since you started editing — Revert loads it.")
                .color(danger()),
        );
    }

    let checked = document::check(&draft.text);
    if draft.text != draft.checked_text {
        draft.checked_text = draft.text.clone();
        draft.dry_run = dry_run_for(&checked, game_dir);
    }
    summary(ui, &checked, draft.dry_run.as_ref());
    actions.extend(buttons(
        ui,
        &mut draft,
        &saved,
        checked.is_ok(),
        path,
        entry,
    ));
    body(ui, id, &mut draft, &checked);
    ui.data_mut(|d| d.insert_temp(id, draft));
}

/// Runs the dry run against the installed game files, when the text parsed and the game is found.
fn dry_run_for(checked: &Result<JsonMod, String>, game_dir: Option<&Path>) -> Option<ModDryRun> {
    match (checked, game_dir) {
        (Ok(json), Some(dir)) => Some(crate::patch::dry_run::check_mod(
            dir,
            json,
            &crate::tables::GameTables,
        )),
        _ => None,
    }
}

/// Renders the change table, a hint about the error, or the raw JSON editor.
fn body(ui: &mut egui::Ui, id: egui::Id, draft: &mut Draft, checked: &Result<JsonMod, String>) {
    match (checked, draft.raw) {
        (Ok(json), false) => {
            changes::show(ui, id, &mut draft.text, json, draft.dry_run.as_ref());
        }
        (Err(_), false) => drop(ui.label(
            RichText::new("Fix the error in “Raw JSON” to see the changes.").color(muted()),
        )),
        (_, true) => drop(
            ui.add(
                egui::TextEdit::multiline(&mut draft.text)
                    .code_editor()
                    .desired_rows(14)
                    .desired_width(f32::INFINITY),
            ),
        ),
    }
}
