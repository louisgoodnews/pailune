//! Title row of the top bar: the app name, the indicators, and the Play, Guide and notices buttons.

use super::super::clicked;
use super::indicators;
use crate::launch::GameProcess;
use crate::steam::GameStatus;
use crate::ui::guide::{GuideAction, GuidePage};
use crate::ui::theme::{self, accent, muted, success};
use crate::ui::{Action, DeployAction, PailuneApp};
use eframe::egui::{self, RichText};

/// Renders the title row: app name and indicators on the left, main buttons on the right.
pub(super) fn render(ui: &mut egui::Ui, app: &PailuneApp, actions: &mut Vec<Action>) {
    ui.horizontal(|ui| {
        ui.label(RichText::new("Pailune").size(24.0).strong().color(accent()));
        ui.label(RichText::new("Crimson Desert mod manager").color(muted()));
        ui.add_space(12.0);
        indicators::render(ui, app, actions);
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            main_buttons(ui, app, actions);
        });
    });
}

/// Renders the Play, Guide and notices buttons, and queues the actions they trigger.
fn main_buttons(ui: &mut egui::Ui, app: &PailuneApp, actions: &mut Vec<Action>) {
    let ready = app.process == GameProcess::Stopped && app.game == GameStatus::Ready;
    let play = ui
        .add_enabled_ui(ready && app.launch_after.is_none(), |ui| {
            theme::filled_button(ui, "▶  PLAY", success())
        })
        .inner
        .on_hover_text(
            "Launch with the active profile's options (applies pending changes first if enabled)",
        );
    let guide = ui
        .button("❓ Guide")
        .on_hover_text("Getting started and how-to topics (F1)");
    let bell = match app.notices.unread() {
        0 => "🔔".to_string(),
        n => format!("🔔 {n}"),
    };
    let notices = ui
        .selectable_label(app.notices.open, bell)
        .on_hover_text("Notifications: installs, applies, errors");
    actions.extend(clicked([
        (
            notices.clicked(),
            Action::Notice(crate::ui::notify::NoticeAction::ToggleCenter),
        ),
        (play.clicked(), Action::Deploy(DeployAction::Launch)),
        (
            guide.clicked(),
            Action::Guide(GuideAction::Open(GuidePage::GettingStarted)),
        ),
    ]));
}
