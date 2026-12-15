//! Page layout for the mod details panel: the selected mod's heading, then its sections in a scroll area.

use super::conflicts::conflicts;
use super::info_grid::info_grid;
use crate::ui::theme::{self, accent, muted};
use crate::ui::{Action, PailuneApp};
use eframe::egui::{self, RichText};

/// Renders the details panel and returns triggered actions.
pub fn show(ui: &mut egui::Ui, app: &PailuneApp) -> Vec<Action> {
    let selected = app.mods.selected.as_ref();
    let entry = selected.and_then(|name| app.registry.mods.iter().find(|m| &m.name == name));
    let details = app
        .mods
        .details
        .as_ref()
        .filter(|(name, _)| Some(name) == selected)
        .map(|(_, d)| d);
    let (Some(entry), Some(details)) = (entry, details) else {
        ui.label(RichText::new("Select a mod.").color(muted()));
        return Vec::new();
    };
    egui::ScrollArea::vertical()
        .auto_shrink([false, false])
        .show(ui, |ui| {
            ui.label(
                RichText::new(&entry.name)
                    .size(18.0)
                    .strong()
                    .color(accent()),
            );
            let (kind, color) = theme::kind_style(entry.kind);
            theme::badge(ui, kind, color);
            ui.add_space(4.0);
            let mut actions = super::super::mod_actions::show(ui, entry, app);
            ui.separator();
            info_grid(ui, entry, details);
            actions.extend(super::super::variant::show(ui, entry, details));
            actions.extend(super::super::installer::show(ui, entry, details));
            actions.extend(super::super::plugin_settings::show(ui, entry, details, app));
            actions.extend(super::super::json_editor::show(ui, entry, details, app));
            ui.separator();
            conflicts(
                ui,
                app.mods.conflicts.get(&entry.name),
                entry.enabled,
                app.analysis_active(),
            );
            ui.separator();
            ui.label(RichText::new("Readme & documentation").strong());
            if details.readmes.is_empty() {
                ui.label(
                    RichText::new("No readme found in this mod.")
                        .small()
                        .color(muted()),
                );
            }
            actions.extend(super::super::mod_files::show(ui, details));
            actions
        })
        .inner
}
