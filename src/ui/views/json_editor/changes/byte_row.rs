//! One byte-patch row of the change table: status, rebase button, label, original value, and the new value as a number and as hex.

use super::columns::{anchor, WIDTHS};
use super::edits::{write, write_number};
use super::widgets::{cell, status_icon, two_lines};
use crate::patch::document::{self, Slot};
use crate::patch::dry_run::{DryRunStatus, RebaseSuggestion};
use crate::patch::{Change, Edit};
use crate::ui::theme::accent;
use eframe::egui::{self, RichText};
use serde_json::Value;

/// One byte-patch row: what and where, the original value, the new value
/// as a number (when the bytes are one) and as hex.
// Each argument is a separate piece of the row's state, and a struct would only carry them.
#[allow(clippy::too_many_arguments)]
pub(super) fn change_row(
    ui: &mut egui::Ui,
    id: egui::Id,
    text: &mut String,
    slot: Slot,
    patch_idx: usize,
    change_idx: usize,
    change: &Change,
    status: Option<&DryRunStatus>,
    rebase: Option<&RebaseSuggestion>,
) {
    ui.horizontal(|ui| {
        status_icon(ui, status);
        if let Some(sug) = rebase
            && ui
                .button(
                    RichText::new(format!("⚡ Rebase +{}", sug.new_offset))
                        .color(accent())
                        .small(),
                )
                .on_hover_text(format!(
                    "Update offset from +{} to +{} matching the current game table",
                    sug.old_offset, sug.new_offset
                ))
                .clicked()
            && let Ok(updated) =
                document::rebase_offset(text, patch_idx, change_idx, sug.new_offset)
        {
            *text = updated;
        }
    });
    let (original, patched) = match &change.edit {
        Edit::Replace { original, patched } => (original.as_deref(), patched),
        Edit::Insert { bytes } => (None, bytes),
    };
    let label = match change.label.is_empty() {
        true => "(no label)",
        false => &change.label,
    };
    two_lines(ui, label, &anchor(&change.anchor), WIDTHS[0]);
    original_cell(ui, original);
    ui.vertical(|ui| {
        if let Some(n) = document::number(patched)
            && let Some(typed) = cell(ui, id.with("num"), &n.to_string(), WIDTHS[2])
        {
            write_number(ui, text, slot, &typed, patched.len());
        }
        if let Some(hex) = cell(ui, id.with("hex"), &document::hex(patched), WIDTHS[2]) {
            write(ui, text, slot, Value::String(hex));
        }
    });
    ui.end_row();
}

/// Renders the original value of a replaced span, or "inserted" when there was none.
fn original_cell(ui: &mut egui::Ui, original: Option<&[u8]>) {
    match original {
        Some(o) => drop(
            two_lines(
                ui,
                &document::number(o).map_or("—".into(), |n| n.to_string()),
                &format!("{} bytes", o.len()),
                WIDTHS[1],
            )
            .on_hover_text(document::hex(o)),
        ),
        None => drop(two_lines(ui, "—", "inserted", WIDTHS[1])),
    }
}
