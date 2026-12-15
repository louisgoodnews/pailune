//! Game-folder buttons at the right end of the tab row: clean slate, quit, unlink and apply.

use super::super::clicked;
use crate::launch::GameProcess;
use crate::ui::theme::{self, accent, danger};
use crate::ui::{Action, Confirm, DeployAction, PailuneApp};
use eframe::egui::{self, RichText};

/// Renders the game-folder buttons, disabled while the game runs or a game-folder job is active.
pub(super) fn render(ui: &mut egui::Ui, app: &PailuneApp, actions: &mut Vec<Action>) {
    // Game-folder actions wait while the game runs or one is queued (A-22).
    let blocked = match (app.process, app.game_job_active()) {
        (GameProcess::Running, _) => Some("Close Crimson Desert first"),
        (_, true) => Some("A game-folder job is already running"),
        _ => None,
    };
    let free = blocked.is_none();
    let why = blocked.unwrap_or_default();

    // Rare and destructive, so out of reach of slips (R-06). Quit is
    // always available; only Clean slate waits for the game.
    let menu = ui.menu_button("More ⏷", |ui| {
        let reset = ui
            .add_enabled(
                free,
                egui::Button::new(RichText::new("⚠ Clean slate…").color(danger())),
            )
            .on_hover_text("Put the game back to its original state and disable every mod")
            .on_disabled_hover_text(why)
            .clicked();
        ui.separator();
        let quit = ui
            .button("✖ Quit Pailune")
            .on_hover_text("Close Pailune (Ctrl+Q); mods stay applied")
            .clicked();
        (reset, quit)
    });
    let (reset_clicked, quit_clicked) = menu.inner.unwrap_or_default();

    let unlink = ui
        .add_enabled(free, egui::Button::new("Unlink all"))
        .on_disabled_hover_text(why);

    // The primary action only while changes are pending (R-01, R-10).
    let apply = ui
        .add_enabled_ui(free, |ui| match app.dirty {
            true => theme::filled_button(ui, "✔ Apply", accent()),
            false => ui.button("✔ Apply"),
        })
        .inner
        .on_hover_text("Link all enabled mods into the game (Ctrl+Enter)")
        .on_disabled_hover_text(why);

    actions.extend(clicked([
        (reset_clicked, Action::Ask(Confirm::CleanSlate)),
        (quit_clicked, Action::Quit),
        (unlink.clicked(), Action::Deploy(DeployAction::UnlinkAll)),
        (apply.clicked(), Action::Deploy(DeployAction::Apply)),
    ]));
}
