//! Status indicators in the top bar: game state, ASI loader, launch-option fix and active profile.

use crate::launch::GameProcess;
use crate::steam::{AsiLoader, GameStatus};
use crate::ui::theme::{self, accent, danger, success, warning};
use crate::ui::{Action, PailuneApp};
use eframe::egui::{self, Color32};

/// Label and colour of the game indicator.
fn game_badge(status: GameStatus, process: GameProcess) -> (&'static str, Color32) {
    match (status, process) {
        (_, GameProcess::Running) => ("GAME RUNNING", accent()),
        (GameStatus::Ready, _) => ("GAME FOUND", success()),
        (GameStatus::Unrecognised, _) => ("NOT CRIMSON DESERT", warning()),
        (GameStatus::Missing, _) => ("GAME MISSING", danger()),
    }
}

/// Label and colour of the ASI loader indicator.
fn loader_badge(loader: AsiLoader) -> (&'static str, Color32) {
    match loader {
        AsiLoader::Winmm => ("ASI LOADER: winmm.dll", success()),
        AsiLoader::Version => ("ASI LOADER: version.dll", success()),
        AsiLoader::Dinput8 => ("ASI LOADER: dinput8.dll", success()),
        AsiLoader::Absent => ("NO ASI LOADER", warning()),
    }
}

/// Renders the indicators: game state, loader status, and the active profile when one is set.
pub(super) fn render(ui: &mut egui::Ui, app: &PailuneApp, actions: &mut Vec<Action>) {
    let (text, color) = game_badge(app.game, app.process);
    theme::badge(ui, text, color);

    match (
        app.loader_off,
        crate::steam::locate::launch_options(app.loader),
    ) {
        (true, Some(line)) => launch_fix_badge(ui, line, actions),
        _ => {
            let (text, color) = loader_badge(app.loader);
            theme::badge(ui, text, color);
        }
    }

    if let Some(profile) = &app.profiles.book.active {
        theme::badge(ui, &format!("PROFILE: {profile}"), accent());
    }
}

/// Renders the warning badge shown when the loader is off, which copies the launch-option fix when clicked.
fn launch_fix_badge(ui: &mut egui::Ui, line: String, actions: &mut Vec<Action>) {
    let badge = theme::badge(ui, "ASI LOADER OFF — click to copy the fix", warning())
        .interact(egui::Sense::click())
        .on_hover_text(format!(
            "Steam's launch options don't enable the ASI loader, so no ASI plugin runs.\n\
             Steam › Crimson Desert › Properties › Launch options:\n{line}"
        ));
    if badge.clicked() {
        actions.push(Action::Copy(line));
    }
}
