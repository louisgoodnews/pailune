//! One profile card on the profiles page: its name and buttons, and its launch-options editor.

use super::super::clicked;
use crate::profiles::Profile;
use crate::ui::theme::{self, accent, muted};
use crate::ui::{Action, Confirm, ProfileAction};
use eframe::egui::{self, RichText};

/// One profile card.
pub(super) fn card(
    ui: &mut egui::Ui,
    profile: &Profile,
    active: bool,
    draft: &mut String,
) -> Vec<Action> {
    theme::card_frame(ui.visuals())
        .show(ui, |ui| {
            let mut actions = title_row(ui, profile, active);
            actions.extend(options_row(ui, profile, draft));
            actions
        })
        .inner
}

/// Renders the card's title row: name, enabled count, and the profile buttons on the right.
fn title_row(ui: &mut egui::Ui, profile: &Profile, active: bool) -> Vec<Action> {
    ui.horizontal(|ui| {
        let color = if active {
            accent()
        } else {
            ui.visuals().text_color()
        };
        let marker = if active { "★ " } else { "" };
        ui.label(
            RichText::new(format!("{marker}{}", profile.name))
                .strong()
                .size(15.0)
                .color(color),
        );
        let enabled = profile.slots.iter().filter(|s| s.enabled).count();
        ui.label(
            RichText::new(format!("{enabled}/{} enabled", profile.slots.len())).color(muted()),
        );
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            card_buttons(ui, &profile.name)
        })
        .inner
    })
    .inner
}

/// Renders the delete, export, overwrite and load buttons of a profile.
fn card_buttons(ui: &mut egui::Ui, name: &str) -> Vec<Action> {
    clicked([
        (
            ui.button("🗑").clicked(),
            Action::Ask(Confirm::DeleteProfile(name.to_string())),
        ),
        (
            ui.button("Export…")
                .on_hover_text("Save as a .json file to share or back up")
                .clicked(),
            Action::Profile(ProfileAction::Export(name.to_string())),
        ),
        (
            ui.button("Overwrite")
                .on_hover_text("Store the current selection in this profile")
                .clicked(),
            Action::Profile(ProfileAction::Save(name.to_string())),
        ),
        (
            ui.button("Load")
                .on_hover_text("Replace the current selection and order")
                .clicked(),
            Action::Profile(ProfileAction::Load(name.to_string())),
        ),
    ])
}

/// Renders the launch-options editor of a profile and its save button.
fn options_row(ui: &mut egui::Ui, profile: &Profile, draft: &mut String) -> Vec<Action> {
    let save = ui
        .horizontal(|ui| {
            ui.label(RichText::new("Launch options").small().color(muted()));
            ui.add(
                egui::TextEdit::singleline(draft)
                    .hint_text("e.g. WINEDLLOVERRIDES=\"winmm=n,b\" %command% -dx12")
                    .desired_width(f32::INFINITY - 60.0),
            );
            let changed = draft.trim() != profile.launch_options.trim();
            ui.add_enabled(changed, egui::Button::new("Save")).clicked()
        })
        .inner;
    clicked([(
        save,
        Action::Profile(ProfileAction::SaveOptions(profile.name.clone())),
    )])
}
