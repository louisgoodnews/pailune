//! One format-3 row of the change table: the new value is JSON (a number, `true`, or text).

use super::columns::WIDTHS;
use super::edits::write;
use super::widgets::{cell, status_icon, two_lines};
use crate::patch::document::Slot;
use crate::patch::dry_run::DryRunStatus;
use crate::tables::format3::Intent;
use eframe::egui;
use serde_json::Value;

/// One format-3 row: the new value is JSON (number, `true`, "text").
pub(super) fn intent_row(
    ui: &mut egui::Ui,
    id: egui::Id,
    text: &mut String,
    slot: Slot,
    intent: &Intent,
    status: Option<&DryRunStatus>,
) {
    status_icon(ui, status);
    let record = intent
        .entry
        .clone()
        .or(intent.key.map(|k| format!("key {k}")))
        .unwrap_or_default();
    two_lines(
        ui,
        &record,
        intent.field.as_deref().unwrap_or("raw bytes"),
        WIDTHS[0],
    );
    two_lines(
        ui,
        intent.old.as_deref().unwrap_or("—"),
        &intent.op,
        WIDTHS[1],
    );
    if let Some(typed) = cell(ui, id.with("new"), &intent.new.to_string(), WIDTHS[2]) {
        let value = serde_json::from_str(&typed).unwrap_or(Value::String(typed));
        write(ui, text, slot, value);
    }
    ui.end_row();
}
