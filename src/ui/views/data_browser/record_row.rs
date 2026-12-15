//! One row in the Data Browser's record list: a selectable label with the record key and name.

use crate::tables::Record;
use crate::ui::Action;
use crate::ui::intent::DataBrowserAction;
use crate::ui::theme::accent;
use eframe::egui::{self, RichText};

/// Renders one record row and queues a select action when it is clicked.
///
/// Records with no name are shown as `Record #<key>`.
pub(super) fn record_row(
    ui: &mut egui::Ui,
    record: &Record,
    is_selected: bool,
    actions: &mut Vec<Action>,
) {
    let name_text = if record.name.is_empty() {
        format!("Record #{}", record.key)
    } else {
        record.name.clone()
    };
    let text = format!("{}: {}", record.key, name_text);
    let label = if is_selected {
        RichText::new(text).strong().color(accent())
    } else {
        RichText::new(text)
    };
    if ui.selectable_label(is_selected, label).clicked() {
        actions.push(Action::DataBrowser(DataBrowserAction::SelectRecord(
            record.key,
        )));
    }
}
