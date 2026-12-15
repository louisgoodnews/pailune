//! One row in the Data Browser's table list: a layout badge and a selectable table name.

use crate::tables::browser::TableSummary;
use crate::ui::Action;
use crate::ui::intent::DataBrowserAction;
use crate::ui::theme::{self, accent, muted, success};
use eframe::egui::{self, RichText};

/// Renders one table row and queues a select action when it is clicked.
pub(super) fn table_row(
    ui: &mut egui::Ui,
    table: &TableSummary,
    is_selected: bool,
    actions: &mut Vec<Action>,
) {
    ui.horizontal(|ui| {
        if table.has_layout {
            theme::badge(ui, "LAYOUT", success());
        } else {
            theme::badge(ui, "RAW", muted());
        }
        let label = RichText::new(&table.stem);
        let label = if is_selected {
            label.strong().color(accent())
        } else {
            label
        };
        if ui.selectable_label(is_selected, label).clicked() {
            actions.push(Action::DataBrowser(DataBrowserAction::SelectTable(
                table.stem.clone(),
            )));
        }
    });
}
