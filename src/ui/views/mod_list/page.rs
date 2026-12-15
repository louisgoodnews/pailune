//! Page layout for the mod list: the toolbar, the filter, then the table or the empty-state prompt.

use super::empty_state::empty_state;
use super::table::mod_table;
use super::toolbar::toolbar;
use super::trash::trash;
use crate::ui::theme::muted;
use crate::ui::{Action, PailuneApp};
use eframe::egui::{self, RichText};

/// Renders the mod table and returns triggered actions.
pub fn show(ui: &mut egui::Ui, app: &mut PailuneApp) -> Vec<Action> {
    let mut actions = toolbar(ui);
    ui.horizontal(|ui| {
        ui.label("🔍");
        ui.add(
            egui::TextEdit::singleline(&mut app.mods.filter)
                .id(crate::ui::shortcuts::search_id())
                .hint_text("Filter mods (Ctrl+F)")
                .desired_width(260.0),
        );
    });
    let app: &PailuneApp = app;
    let needle = app.mods.filter.trim().to_lowercase();
    ui.label(
        RichText::new("Load order runs top to bottom — later mods win file conflicts. Click a name for details.")
            .small()
            .color(muted()),
    );
    ui.separator();

    if app.registry.mods.is_empty() {
        ui.add_space(40.0);
        actions.extend(empty_state(ui));
        actions.extend(trash(ui, app));
        return actions;
    }
    actions.extend(trash(ui, app));
    actions.extend(mod_table(ui, app, &needle));
    actions
}
