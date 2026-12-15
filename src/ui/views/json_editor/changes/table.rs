//! The change table itself: one grid per game file, with a row for each byte change and format-3 intent.

use super::byte_row::change_row;
use super::intent_row::intent_row;
use crate::patch::document::Slot;
use crate::patch::dry_run::{ModDryRun, PatchDryRun};
use crate::patch::{FilePatch, JsonMod};
use crate::ui::theme::muted;
use eframe::egui::{self, RichText};

/// Renders the table for every game file the mod patches.
pub fn show(
    ui: &mut egui::Ui,
    id: egui::Id,
    text: &mut String,
    json: &JsonMod,
    dry_run: Option<&ModDryRun>,
) {
    for (p, patch) in json.patches.iter().enumerate() {
        let pdr = dry_run.and_then(|dr| dr.patches.get(p));
        ui.label(RichText::new(&patch.game_file).monospace().strong());
        patch_grid(ui, id, text, p, patch, pdr);
        ui.add_space(6.0);
    }
}

/// Renders one game file's grid: column headings, then its byte changes and its intents.
fn patch_grid(
    ui: &mut egui::Ui,
    id: egui::Id,
    text: &mut String,
    p: usize,
    patch: &FilePatch,
    pdr: Option<&PatchDryRun>,
) {
    egui::Grid::new(id.with(("grid", p)))
        .striped(true)
        .num_columns(4)
        .show(ui, |ui| {
            header_row(ui);
            change_rows(ui, id, text, p, patch, pdr);
            intent_rows(ui, id, text, p, patch, pdr);
        });
}

/// Renders the grid's column headings.
fn header_row(ui: &mut egui::Ui) {
    ["Status", "Change", "Original", "New"]
        .into_iter()
        .for_each(|h| drop(ui.label(RichText::new(h).color(muted()))));
    ui.end_row();
}

/// Renders one row for each byte change of the game file.
fn change_rows(
    ui: &mut egui::Ui,
    id: egui::Id,
    text: &mut String,
    p: usize,
    patch: &FilePatch,
    pdr: Option<&PatchDryRun>,
) {
    for (c, change) in patch.changes.iter().enumerate() {
        let slot = Slot::Patched {
            patch: p,
            change: c,
        };
        let status = pdr.and_then(|d| d.changes.get(c));
        let rebase = pdr.and_then(|d| d.rebases.get(&c));
        change_row(
            ui,
            id.with((p, c)),
            text,
            slot,
            p,
            c,
            change,
            status,
            rebase,
        );
    }
}

/// Renders one row for each format-3 intent of the game file.
fn intent_rows(
    ui: &mut egui::Ui,
    id: egui::Id,
    text: &mut String,
    p: usize,
    patch: &FilePatch,
    pdr: Option<&PatchDryRun>,
) {
    for (i, intent) in patch.fields.iter().enumerate() {
        let slot = Slot::Intent {
            target: p,
            intent: i,
        };
        let status = pdr.and_then(|d| d.intents.get(i));
        intent_row(ui, id.with((p, "f", i)), text, slot, intent, status);
    }
}
