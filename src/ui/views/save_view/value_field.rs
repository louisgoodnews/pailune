//! One editable value of a save: its field name and a text field, coloured by its state.

use crate::savefile::edit::parse_value;
use crate::savefile::view::{Editable, scalar};
use crate::ui::theme::{accent, danger, muted};
use eframe::egui::{self, RichText};
use std::collections::BTreeMap;

/// One editable value: its field name and a text field. Accent while
/// changed (with the old value), red while not a valid value of its type.
pub(super) fn value_field(
    ui: &mut egui::Ui,
    value: &Editable,
    edits: &mut BTreeMap<usize, String>,
) {
    let current = scalar(&value.type_name, &value.bytes);
    let mut text = edits
        .get(&value.at)
        .cloned()
        .unwrap_or_else(|| current.clone());
    let edited = ui
        .horizontal(|ui| {
            ui.label(format!("{} =", value.field));
            let valid = parse_value(&value.type_name, value.bytes.len(), &text).is_ok();
            let changed = text != current;
            let mut field = egui::TextEdit::singleline(&mut text).desired_width(140.0);
            field = match (valid, changed) {
                (false, _) => field.text_color(danger()),
                (true, true) => field.text_color(accent()),
                (true, false) => field,
            };
            let response = ui.add(field).on_hover_text(&value.type_name);
            if changed {
                ui.label(
                    RichText::new(format!("was {current}"))
                        .small()
                        .color(muted()),
                );
            }
            response.changed()
        })
        .inner;
    if edited {
        match text == current {
            true => edits.remove(&value.at),
            false => edits.insert(value.at, text.clone()),
        };
    }
}
