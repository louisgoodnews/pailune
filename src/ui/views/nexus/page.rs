//! Page layout for the Nexus page: heading, account, collections, lookup, then the fetched mod.

use super::account::account;
use super::details::details;
use super::lookup::lookup;
use crate::ui::theme::muted;
use crate::ui::{Action, PailuneApp};
use eframe::egui::{self, RichText};

/// Renders the Nexus page and returns triggered actions.
pub fn show(ui: &mut egui::Ui, app: &mut PailuneApp) -> Vec<Action> {
    ui.heading("Nexus Mods");
    ui.label(
        RichText::new(format!("Game: nexusmods.com/{}", app.config.nexus.domain))
            .small()
            .color(muted()),
    );
    ui.separator();
    let mut actions = account(ui, app);
    ui.separator();
    actions.extend(super::super::collections::show(ui, app));
    ui.separator();
    ui.heading("Find a mod");
    actions.extend(lookup(ui, app));
    ui.add_space(6.0);
    let browsing = app.nexus.browsing.clone();
    egui::ScrollArea::vertical()
        .auto_shrink([false, false])
        .show(ui, |ui| match &browsing {
            Some((info, files)) => actions.extend(details(ui, info, files, app)),
            None => drop(ui.label(
                RichText::new("Enter a mod's number or paste its address from nexusmods.com, then Fetch to see its files.")
                    .color(muted()),
            )),
        });
    actions
}
