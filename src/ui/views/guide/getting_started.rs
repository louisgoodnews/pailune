//! Getting-started page of the guide: the three concepts, progress through the steps, and the step buttons.

use super::super::clicked;
use crate::ui::guide::steps::{CONCEPTS, Facts, STEPS, Step};
use crate::ui::guide::{GuideAction, GuidePage};
use crate::ui::theme::{accent, muted, success};
use crate::ui::{Action, DeployAction, ModAction, Tab};
use eframe::egui::{self, RichText};

/// Buttons that perform a step for the user.
fn step_actions(ui: &mut egui::Ui, step: Step) -> Vec<Action> {
    let buttons: &[(&str, Action)] = match step {
        Step::FindGame => &[(
            "📁 Choose game folder…",
            Action::Guide(GuideAction::ChooseGame),
        )],
        Step::AddMod => &[
            (
                "📦 Import archives / files…",
                Action::Mod(ModAction::ImportFiles),
            ),
            ("🌐 Nexus tab", Action::SwitchTab(Tab::Nexus)),
        ],
        Step::EnableMod => &[("Show the mod list", Action::SwitchTab(Tab::Mods))],
        Step::Apply => &[("✔ Apply now", Action::Deploy(DeployAction::Apply))],
        Step::Play => &[("▶ Play", Action::Deploy(DeployAction::Launch))],
    };
    ui.horizontal_wrapped(|ui| {
        clicked(
            buttons
                .iter()
                .map(|(label, action)| (ui.button(*label).clicked(), action.clone())),
        )
    })
    .inner
}

/// One step: its state mark, title, and for the current step the explanation and buttons.
fn step_row(
    ui: &mut egui::Ui,
    facts: &Facts,
    (step, title, help): (Step, &str, &str),
) -> Vec<Action> {
    let current = facts.current() == Some(step);
    let (mark, color) = match (facts.done(step), current) {
        (true, _) => ("✔", success()),
        (false, true) => ("➡", accent()),
        (false, false) => ("○", muted()),
    };
    ui.horizontal(|ui| {
        ui.label(RichText::new(mark).strong().color(color));
        let text = RichText::new(title).strong();
        ui.label(match current {
            true => text.color(accent()),
            false => text,
        });
    });
    match current {
        true => {
            ui.label(help);
            step_actions(ui, step)
        }
        false => Vec::new(),
    }
}

/// Concepts, progress and the steps; a finish state when all are done.
pub(super) fn getting_started(ui: &mut egui::Ui, facts: &Facts) -> Vec<Action> {
    ui.label(RichText::new("Three things to know").strong());
    CONCEPTS
        .iter()
        .for_each(|c| drop(ui.label(format!("• {c}"))));
    ui.add_space(8.0);
    let done = facts.completed();
    ui.add(
        egui::ProgressBar::new(done as f32 / STEPS.len() as f32)
            .text(format!("{done} of {} done", STEPS.len())),
    );
    ui.add_space(4.0);
    let mut actions: Vec<Action> = STEPS.iter().flat_map(|s| step_row(ui, facts, *s)).collect();
    if facts.current().is_none() {
        ui.add_space(8.0);
        ui.label(RichText::new("🎉 You're all set").strong().color(success()));
        ui.label("Next: save your setup as a profile, check for updates, or browse the topics.");
        actions.extend(clicked([
            (
                ui.button("Profiles").clicked(),
                Action::SwitchTab(Tab::Profiles),
            ),
            (
                ui.button("How do I…").clicked(),
                Action::Guide(GuideAction::Open(GuidePage::Topics)),
            ),
        ]));
    }
    actions
}
