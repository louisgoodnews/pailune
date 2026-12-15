//! Records column of the Data Browser: heading, record search and the list of records in the selected table.

use super::record_row::record_row;
use crate::tables::Record;
use crate::ui::theme::muted;
use crate::ui::{Action, PailuneApp};
use eframe::egui::{self, RichText};

/// Most records listed at once. Beyond this the list asks for a narrower search.
const RECORD_LIMIT: usize = 500;

/// Renders the records column: heading, search box and the record list.
pub(super) fn records_column(
    ui: &mut egui::Ui,
    app: &PailuneApp,
    col_w: f32,
    actions: &mut Vec<Action>,
) {
    ui.allocate_ui(egui::vec2(col_w, ui.available_height()), |ui| {
        ui.vertical(|ui| records_body(ui, app, actions));
    });
}

/// Renders the column contents below its top edge: heading, search box, then the list or a hint.
fn records_body(ui: &mut egui::Ui, app: &PailuneApp, actions: &mut Vec<Action>) {
    ui.horizontal(|ui| {
        ui.heading("Records");
        let count = app.data_browser.records.len();
        ui.label(RichText::new(format!("({count})")).color(muted()));
    });
    ui.add(
        egui::TextEdit::singleline(&mut app.data_browser.record_filter.clone())
            .hint_text("Search name or key…")
            .desired_width(ui.available_width()),
    );
    ui.separator();

    if app.data_browser.records.is_empty() {
        ui.label(RichText::new("Select a table to view its records.").color(muted()));
    } else {
        record_list(ui, app, actions);
    }
}

/// Renders the scrollable list of records that match the search, up to `RECORD_LIMIT` rows.
fn record_list(ui: &mut egui::Ui, app: &PailuneApp, actions: &mut Vec<Action>) {
    let filter = app.data_browser.record_filter.to_lowercase();
    egui::ScrollArea::vertical()
        .id_salt("db_records_scroll")
        .auto_shrink([false, false])
        .show(ui, |ui| {
            let mut matches = app
                .data_browser
                .records
                .iter()
                .filter(|r| matches_filter(r, &filter));
            for r in matches.by_ref().take(RECORD_LIMIT) {
                let is_selected = app.data_browser.selected_record == Some(r.key);
                record_row(ui, r, is_selected, actions);
            }
            if matches.next().is_some() {
                ui.label(
                    RichText::new("… type more to narrow results …")
                        .small()
                        .color(muted()),
                );
            }
        });
}

/// Returns true when the record's name or key contains the lower-case filter, or when there is no filter.
fn matches_filter(record: &Record, filter: &str) -> bool {
    filter.is_empty()
        || record.name.to_lowercase().contains(filter)
        || record.key.to_string().contains(filter)
}
