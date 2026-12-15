//! Account section of the Nexus page: the API key, the signed-in state, and the nxm:// handler.

use super::intents::pick;
use crate::nexus::limits;
use crate::ui::theme::{self, muted, success, warning};
use crate::ui::{Action, NexusAction, PailuneApp};
use eframe::egui::{self, RichText};

/// Page where the user creates or copies their personal Nexus API key.
const KEY_URL: &str = "https://www.nexusmods.com/users/myaccount?tab=api";

/// API key, account state and the nxm:// handler.
pub(super) fn account(ui: &mut egui::Ui, app: &mut PailuneApp) -> Vec<Action> {
    let (text, color) = match &app.nexus.user {
        Some(user) if user.is_premium => (format!("{} · PREMIUM", user.name), success()),
        Some(user) => (
            format!("{} · FREE (use nxm:// downloads)", user.name),
            warning(),
        ),
        None => ("NOT SIGNED IN".to_string(), muted()),
    };
    ui.horizontal(|ui| {
        theme::badge(ui, &text, color);
        let limits = limits::current();
        if let (Some(hourly), Some(daily)) = (limits.hourly, limits.daily) {
            ui.label(
                RichText::new(format!("API budget left: {hourly}/hour, {daily}/day"))
                    .small()
                    .color(muted()),
            );
        }
    });
    let (save, validate) = ui
        .horizontal(|ui| {
            ui.add(
                egui::TextEdit::singleline(&mut app.nexus.key_draft)
                    .password(true)
                    .hint_text("Personal API key"),
            );
            let save = ui.button("Save key").clicked();
            let validate = ui.button("Validate").clicked();
            ui.hyperlink_to("Get key", KEY_URL);
            (save, validate)
        })
        .inner;
    match app.nexus.handler_registered {
        true => drop(
            ui.label(
                RichText::new(
                    "✔ \"Mod manager download\" buttons on nexusmods.com send files to Pailune",
                )
                .color(success()),
            ),
        ),
        false => drop(
            ui.label(
                RichText::new(
                    "\"Mod manager download\" buttons on nexusmods.com do not reach Pailune yet",
                )
                .color(muted()),
            ),
        ),
    }
    let register = !app.nexus.handler_registered
        && ui
            .button("Make Pailune the nxm:// handler")
            .on_hover_text(
                "Lets the website's \"Mod Manager Download\" button send files to Pailune",
            )
            .clicked();
    pick([
        (save, NexusAction::SaveKey),
        (validate, NexusAction::Validate),
        (register, NexusAction::RegisterHandler),
    ])
}
