//! Tables column of the Data Browser: heading, table filter and the list of archive tables.

use super::table_row::table_row;
use crate::ui::intent::DataBrowserAction;
use crate::ui::theme::muted;
use crate::ui::{Action, PailuneApp};
use eframe::egui::{self, RichText};

/// Renders the tables column: heading, filter box and the filtered table list.
pub(super) fn tables_column(
    ui: &mut egui::Ui,
    app: &PailuneApp,
    col_w: f32,
    actions: &mut Vec<Action>,
) {
    ui.allocate_ui(egui::vec2(col_w, ui.available_height()), |ui| {
        ui.vertical(|ui| {
            table_header(ui, app, actions);
            ui.add(
                egui::TextEdit::singleline(&mut app.data_browser.table_filter.clone())
                    .hint_text("Filter tables…")
                    .desired_width(ui.available_width()),
            );
            ui.separator();
            table_list(ui, app, actions);
        });
    });
}

/// Renders the heading with the table count and the refresh button.
fn table_header(ui: &mut egui::Ui, app: &PailuneApp, actions: &mut Vec<Action>) {
    ui.horizontal(|ui| {
        ui.heading("Tables");
        let count = app.data_browser.tables.len();
        ui.label(RichText::new(format!("({count})")).color(muted()));
        if ui.button("⟳").on_hover_text("Refresh table list").clicked() {
            actions.push(Action::DataBrowser(DataBrowserAction::RefreshTables));
        }
    });
}

/// Renders the scrollable list of tables whose stem matches the filter.
fn table_list(ui: &mut egui::Ui, app: &PailuneApp, actions: &mut Vec<Action>) {
    egui::ScrollArea::vertical()
        .id_salt("db_tables_scroll")
        .auto_shrink([false, false])
        .show(ui, |ui| {
            let filter = app.data_browser.table_filter.to_lowercase();
            let visible = app
                .data_browser
                .tables
                .iter()
                .filter(|t| matches_filter(&t.stem, &filter));
            for t in visible {
                let is_selected = app.data_browser.selected_table.as_deref() == Some(&t.stem);
                table_row(ui, t, is_selected, actions);
            }
        });
}

/// Returns true when the table stem contains the lower-case filter, or when there is no filter.
fn matches_filter(stem: &str, filter: &str) -> bool {
    filter.is_empty() || stem.to_lowercase().contains(filter)
}
