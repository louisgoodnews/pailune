//! Summary lines above a JSON file's table: what it changes, the dry-run outcome, or why Apply would fail.

use crate::patch::dry_run::ModDryRun;
use crate::patch::JsonMod;
use crate::ui::theme::{danger, muted, success};
use eframe::egui::{self, RichText};

/// One line about the document: what it changes, or why Apply would fail.
pub(super) fn summary(
    ui: &mut egui::Ui,
    checked: &Result<JsonMod, String>,
    dry_run: Option<&ModDryRun>,
) {
    match checked {
        Ok(json) => {
            change_line(ui, json);
            if let Some(dr) = dry_run {
                dry_run_line(ui, dr);
            }
        }
        Err(err) => drop(ui.label(RichText::new(format!("✖ {err}")).color(danger()))),
    }
}

/// Renders the headline: the mod's title and how many changes it makes in how many game files.
fn change_line(ui: &mut egui::Ui, json: &JsonMod) {
    let bytes: usize = json.patches.iter().map(|p| p.changes.len()).sum();
    let fields: usize = json.patches.iter().map(|p| p.fields.len()).sum();
    let title = match json.title.is_empty() {
        true => String::new(),
        false => format!("{} — ", json.title),
    };
    ui.label(
        RichText::new(format!(
            "✔ {title}{} change(s) in {} game file(s)",
            bytes + fields,
            json.patches.len()
        ))
        .color(success()),
    );
}

/// Renders the dry-run outcome: failures, full verification, or that the game files are missing.
fn dry_run_line(ui: &mut egui::Ui, dr: &ModDryRun) {
    if dr.failed > 0 {
        ui.label(
            RichText::new(format!(
                "✖ Dry run: {} failed, {} verified against game files",
                dr.failed, dr.passed
            ))
            .color(danger()),
        );
    } else if dr.total > 0 && dr.passed == dr.total {
        ui.label(
            RichText::new(format!(
                "✔ Dry run: all {} change(s) verified against game files",
                dr.total
            ))
            .color(success()),
        );
    } else if dr.total > 0 && dr.passed == 0 && dr.failed == 0 {
        ui.label(
            RichText::new("— Dry run: game files not found in installation").color(muted()),
        );
    }
}
