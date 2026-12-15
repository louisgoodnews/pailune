//! Page layout for the profiles page: heading, toolbar, then the profile cards or the empty-state prompt.

use super::card::card;
use super::toolbar::toolbar;
use crate::ui::theme::{self, accent, muted};
use crate::ui::{Action, PailuneApp};
use eframe::egui::{self, RichText};

/// Renders the profiles page and returns triggered actions.
pub fn show(ui: &mut egui::Ui, app: &mut PailuneApp) -> Vec<Action> {
    ui.heading("Profiles");
    ui.label(
        RichText::new(
            "A profile remembers which mods are active, their load order and its own launch options. \
             Options with environment variables (KEY=value) start the game through Proton directly.",
        )
        .small()
        .color(muted()),
    );
    ui.separator();
    let mut actions = toolbar(ui, app);
    ui.add_space(8.0);

    if app.profiles.book.profiles.is_empty() {
        // Teach the next step (R-19).
        ui.label(RichText::new("No profiles yet").strong());
        ui.label(
            RichText::new(
                "A profile remembers which mods are enabled and their order. Type a name above \
                 and press \"Save current as\" to keep your current setup; load it later to switch \
                 back.",
            )
            .color(muted()),
        );
        return actions;
    }
    if let Some(active) = &app.profiles.book.active {
        theme::badge(ui, &format!("ACTIVE: {active}"), accent());
    }
    let book = app.profiles.book.clone();
    egui::ScrollArea::vertical()
        .auto_shrink([false, false])
        .show(ui, |ui| {
            book.profiles.iter().for_each(|profile| {
                let draft = app
                    .profiles
                    .option_drafts
                    .entry(profile.name.clone())
                    .or_insert_with(|| profile.launch_options.clone());
                let active = book.active.as_ref() == Some(&profile.name);
                actions.extend(card(ui, profile, active, draft));
                ui.add_space(4.0);
            });
        });
    actions
}
