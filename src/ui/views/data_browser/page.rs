//! Page layout for the Data Browser: game and load gating, then the table, record and inspector columns.

use super::{inspector, records, states, tables};
use crate::steam::GameStatus;
use crate::ui::intent::DataBrowserAction;
use crate::ui::theme::warning;
use crate::ui::{Action, PailuneApp};
use eframe::egui::{self, RichText};

/// Renders the Data Browser page.
pub fn show(ui: &mut egui::Ui, app: &PailuneApp) -> Vec<Action> {
    let mut actions = Vec::new();
    if app.game != GameStatus::Ready {
        states::game_missing(ui, &mut actions);
        return actions;
    }

    if !app.data_browser.loaded {
        actions.push(Action::DataBrowser(DataBrowserAction::RefreshTables));
        states::loading(ui);
        return actions;
    }

    if let Some(err) = &app.data_browser.error {
        ui.label(RichText::new(format!("⚠ {err}")).color(warning()));
    }

    let col_w = (ui.available_width() / 3.0).max(240.0);
    ui.horizontal(|ui| {
        tables::tables_column(ui, app, col_w, &mut actions);
        ui.separator();
        records::records_column(ui, app, col_w, &mut actions);
        ui.separator();
        inspector::inspector_column(ui, app, &mut actions);
    });

    actions
}
