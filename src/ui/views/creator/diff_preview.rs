//! Live diff preview panel of the Visual Creator: lists the field changes the graph compiles to.

use crate::tables::format3::FieldPatch;
use crate::ui::theme::{self, accent, muted, success, warning};
use crate::ui::PailuneApp;
use crate::visual::compiler::compile;
use eframe::egui::{self, RichText};

/// Renders the real-time compiled diff preview panel.
///
/// Shows a warning instead of the patch list when the graph does not compile.
pub(super) fn render_diff_preview(ui: &mut egui::Ui, app: &PailuneApp) {
    header(ui);

    let compiled = match compile(&app.creator.graph) {
        Ok(compiled) => compiled,
        Err(err) => {
            ui.label(RichText::new(format!("⚠ Compilation Warning: {err}")).color(warning()));
            return;
        }
    };
    if compiled.field_patches.is_empty() {
        ui.label(
            RichText::new("No active rules generated yet. Connect a Source to an Action node.")
                .color(muted()),
        );
        return;
    }

    egui::ScrollArea::vertical().show(ui, |ui| {
        for patch in &compiled.field_patches {
            patch_rows(ui, patch);
        }
    });
}

/// Renders the title line of the diff preview.
fn header(ui: &mut egui::Ui) {
    ui.horizontal(|ui| {
        ui.label(
            RichText::new("🔍 Live Mod Diff Preview")
                .strong()
                .color(accent()),
        );
        ui.label(
            RichText::new("(Evaluated in real-time against verified table layouts)")
                .small()
                .color(muted()),
        );
    });
}

/// Renders one target's heading and a bullet row for each of its intents.
fn patch_rows(ui: &mut egui::Ui, patch: &FieldPatch) {
    ui.horizontal(|ui| {
        theme::badge(ui, "TARGET", success());
        ui.label(RichText::new(&patch.target).strong());
        ui.label(format!("({} changes)", patch.intents.len()));
    });
    for intent in &patch.intents {
        ui.indent("intent_row", |ui| {
            let entry_str = intent.entry.as_deref().unwrap_or("All / Filtered");
            let field_str = intent.field.as_deref().unwrap_or("<raw>");
            ui.label(format!("• {entry_str} -> {field_str} = {}", intent.new));
        });
    }
}
