//! Writing typed values back into the draft text, or showing why they cannot be written.

use crate::patch::document::{self, Slot};
use crate::ui::theme::danger;
use eframe::egui::{self, RichText};
use serde_json::Value;

/// Applies `value` at `slot` to the draft, or shows why it cannot.
pub(super) fn write(ui: &mut egui::Ui, text: &mut String, slot: Slot, value: Value) {
    match document::set(text, slot, value) {
        Ok(next) => *text = next,
        Err(err) => drop(ui.label(RichText::new(err).color(danger()))),
    }
}

/// Writes a typed number as bytes of the same length, or says it can't.
pub(super) fn write_number(
    ui: &mut egui::Ui,
    text: &mut String,
    slot: Slot,
    typed: &str,
    len: usize,
) {
    let bytes = typed
        .trim()
        .parse::<i128>()
        .ok()
        .and_then(|v| document::number_bytes(v, len));
    match bytes {
        Some(bytes) => write(ui, text, slot, Value::String(document::hex(&bytes))),
        None => drop(ui.label(RichText::new(format!("not a {len}-byte number")).color(danger()))),
    }
}
