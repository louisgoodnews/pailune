//! One mod's row in the mod table: index, enable switch, name, type, file count, status and order buttons.

use super::super::clicked;
use super::status_cell::status_cell;
use crate::mod_engine::model::{ModEntry, MoveTo};
use crate::ui::theme::{self, muted};
use crate::ui::{Action, ModAction, PailuneApp};
use eframe::egui::{self, RichText};
use egui_extras::TableRow;

/// Renders one table row and returns the actions it triggered.
pub(super) fn row(
    mut cells: TableRow,
    index: usize,
    entry: &ModEntry,
    app: &PailuneApp,
) -> Vec<Action> {
    let last = app.registry.mods.len().saturating_sub(1);
    let name = entry.name.clone();
    let selected = app.mods.selected.as_ref() == Some(&entry.name);
    cells.set_selected(selected);
    cells.col(|ui| drop(ui.label(RichText::new(format!("{}", index + 1)).color(muted()))));
    let mut enabled = entry.enabled;
    let mut toggled = false;
    cells.col(|ui| toggled = ui.checkbox(&mut enabled, "").changed());
    let mut select = false;
    cells.col(|ui| {
        select = ui
            .selectable_label(selected, RichText::new(&entry.name).strong())
            .clicked();
    });
    cells.col(|ui| {
        let (kind, color) = theme::kind_style(entry.kind);
        theme::badge(ui, kind, color);
    });
    cells.col(|ui| {
        let files = match entry.paz_files {
            0 => entry.file_count.to_string(),
            paz => format!("{} (+{paz} PAZ)", entry.file_count),
        };
        ui.label(RichText::new(files).color(muted()));
    });
    cells.col(|ui| status_cell(ui, entry, app));
    let (mut up, mut down) = (false, false);
    cells.col(|ui| {
        up = ui
            .add_enabled(index > 0, egui::Button::new("⏶").small())
            .clicked();
        down = ui
            .add_enabled(index < last, egui::Button::new("⏷").small())
            .clicked();
    });
    clicked([
        (
            toggled,
            Action::Mod(ModAction::SetEnabled(name.clone(), enabled)),
        ),
        (select, Action::Mod(ModAction::Select(name.clone()))),
        (up, Action::Mod(ModAction::Move(name.clone(), MoveTo::Up))),
        (down, Action::Mod(ModAction::Move(name, MoveTo::Down))),
    ])
}
