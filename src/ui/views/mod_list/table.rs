//! The mod table: one row for each mod whose name matches the filter, under a column header.

use super::row::row;
use crate::mod_engine::model::ModEntry;
use crate::ui::theme::muted;
use crate::ui::{Action, PailuneApp};
use eframe::egui::{self, RichText};
use egui_extras::{Column, TableBuilder};

/// Renders the mod table for the mods whose name contains `needle`, and returns the actions its rows raised.
///
/// An empty `needle` matches every mod.
pub(super) fn mod_table(ui: &mut egui::Ui, app: &PailuneApp, needle: &str) -> Vec<Action> {
    let shown: Vec<(usize, &ModEntry)> = app
        .registry
        .mods
        .iter()
        .enumerate()
        .filter(|(_, m)| needle.is_empty() || m.name.to_lowercase().contains(needle))
        .collect();

    // The name column takes the remaining width, so the table fills the
    // page; the other columns fit their content.
    let mut actions = Vec::new();
    TableBuilder::new(ui)
        .id_salt("mod_table")
        .striped(true)
        .auto_shrink([false, false])
        .cell_layout(egui::Layout::left_to_right(egui::Align::Center))
        .column(Column::auto().at_least(24.0))
        .column(Column::auto())
        .column(Column::remainder().at_least(160.0).clip(true))
        .column(Column::auto())
        .column(Column::auto().at_least(40.0))
        .column(Column::auto().at_least(80.0))
        .column(Column::auto())
        .header(22.0, |mut header| {
            ["#", "On", "Name", "Type", "Files", "Status", "Order"]
                .iter()
                .for_each(|h| {
                    header.col(|ui| drop(ui.label(RichText::new(*h).small().color(muted()))));
                });
        })
        .body(|body| {
            body.rows(30.0, shown.len(), |cells| {
                let (index, entry) = shown[cells.index()];
                actions.extend(row(cells, index, entry, app));
            });
        });
    actions
}
