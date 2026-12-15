//! Conflicts section of the mod details panel: the files this mod wins or loses against other mods.

use crate::mod_engine::conflicts::{Contest, ModConflicts};
use crate::ui::theme::{muted, success};
use eframe::egui::{self, RichText};

/// Conflict summary of the selected mod.
pub(super) fn conflicts(
    ui: &mut egui::Ui,
    report: Option<&ModConflicts>,
    enabled: bool,
    analysing: bool,
) {
    ui.label(RichText::new("File conflicts").strong());
    match (report, enabled) {
        (None, true) if analysing => {
            drop(ui.label(RichText::new("Analysing…").small().color(muted())))
        }
        (_, false) => drop(
            ui.label(
                RichText::new("Enable the mod to see its conflicts.")
                    .small()
                    .color(muted()),
            ),
        ),
        (None, true) => drop(
            ui.label(
                RichText::new("No conflicts with other active mods.")
                    .small()
                    .color(success()),
            ),
        ),
        (Some(c), true) => {
            contest_list(ui, "Overrides", &c.wins, "overrides");
            contest_list(ui, "Overridden", &c.loses, "overridden by");
        }
    }
}

/// Files won or lost against other mods, as a collapsible list.
fn contest_list(ui: &mut egui::Ui, title: &str, contests: &[Contest], verb: &str) {
    if contests.is_empty() {
        return;
    }
    egui::CollapsingHeader::new(format!("{title} ({})", contests.len()))
        .id_salt(title)
        .show(ui, |ui| {
            contests.iter().for_each(|c| {
                let values = match c.values.as_slice() {
                    [] => String::new(),
                    few @ [_, _] | few @ [_] => format!(" ({})", few.join(", ")),
                    many => format!(" ({}, … {} values)", many[..2].join(", "), many.len()),
                };
                ui.label(
                    RichText::new(format!("{}{values} — {verb} {}", c.file.display(), c.other))
                        .small()
                        .monospace(),
                );
            });
        });
}
