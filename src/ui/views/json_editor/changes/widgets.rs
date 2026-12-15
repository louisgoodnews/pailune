//! Small widgets shared by the change rows: the status icon, the two-line label and the editable cell.

use crate::patch::dry_run::DryRunStatus;
use crate::ui::theme::{danger, muted, success};
use eframe::egui::{self, RichText, TextStyle};

/// Renders a verification status icon for dry-run checks.
pub(super) fn status_icon(ui: &mut egui::Ui, status: Option<&DryRunStatus>) {
    match status {
        Some(DryRunStatus::Verified) => {
            ui.label(RichText::new("✔").color(success()).strong())
                .on_hover_text("Verified: matches installed game data");
        }
        Some(DryRunStatus::Failed(err)) => {
            ui.label(RichText::new("✖").color(danger()).strong())
                .on_hover_text(format!("Dry run failed: {err}"));
        }
        Some(DryRunStatus::Skipped(reason)) => {
            ui.label(RichText::new("—").color(muted()))
                .on_hover_text(format!("Dry run skipped: {reason}"));
        }
        None => {
            ui.label(RichText::new("—").color(muted()));
        }
    }
}

/// A text cell that keeps what is typed while it has focus, so half-typed
/// values (`-`, an odd hex digit) are not replaced by the stored value.
/// Returns the text when it changed.
pub(super) fn cell(ui: &mut egui::Ui, id: egui::Id, current: &str, width: f32) -> Option<String> {
    let mut text: String = ui
        .data(|d| d.get_temp(id))
        .unwrap_or_else(|| current.to_string());
    let response = ui.add(
        egui::TextEdit::singleline(&mut text)
            .font(TextStyle::Monospace)
            .desired_width(width),
    );
    match response.has_focus() {
        true => ui.data_mut(|d| {
            d.insert_temp(id, text.clone());
        }),
        false => ui.data_mut(|d| d.remove::<String>(id)),
    }
    response.changed().then_some(text)
}

/// A name with a small, muted second line under it, `width` wide (longer
/// text wraps).
pub(super) fn two_lines(ui: &mut egui::Ui, main: &str, small: &str, width: f32) -> egui::Response {
    ui.vertical(|ui| {
        ui.set_width(width);
        ui.label(main);
        ui.label(RichText::new(small).small().monospace().color(muted()));
    })
    .response
}
