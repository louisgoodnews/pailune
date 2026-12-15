//! Page layout for the top bar: title row, tab row and the notification banner.

use super::{tabs, title_row};
use crate::ui::{Action, PailuneApp};
use eframe::egui;

/// Renders the header and returns triggered actions.
pub fn show(ui: &mut egui::Ui, app: &PailuneApp) -> Vec<Action> {
    let mut actions = Vec::new();
    ui.add_space(6.0);
    title_row::render(ui, app, &mut actions);
    ui.add_space(4.0);
    tabs::render(ui, app, &mut actions);
    actions.extend(super::super::banner::show(ui, app));
    ui.add_space(6.0);
    actions
}
