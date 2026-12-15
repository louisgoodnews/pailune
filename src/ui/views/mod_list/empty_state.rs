//! Empty-state prompt of the mod list, shown when no mods are staged yet. It names the next step and offers it.

use super::super::clicked;
use crate::ui::theme::{self, accent, muted};
use crate::ui::{Action, ModAction};
use eframe::egui::{self, RichText};

/// Renders the empty-state prompt and returns the actions its buttons trigger.
pub(super) fn empty_state(ui: &mut egui::Ui) -> Vec<Action> {
    // An empty list teaches the next step and offers it (R-19).
    ui.vertical_centered(|ui| {
        ui.label(RichText::new("No mods yet").size(18.0));
        ui.label(RichText::new("Import a downloaded mod (.zip, .7z, .rar, folder, .asi, .dll, .json), drop it onto this window, or download one from Nexus Mods.").color(muted()));
        ui.label(RichText::new("Nothing in the game folder changes until you press Apply.").color(muted()));
        ui.add_space(6.0);
        clicked([
            (theme::filled_button(ui, "📦 Import archives / files…", accent()).clicked(), Action::Mod(ModAction::ImportFiles)),
            (ui.button("✨ Create new mod…").clicked(), Action::Mod(ModAction::CreateModPrompt)),
            (ui.button("🌐 Find mods on Nexus").clicked(), Action::SwitchTab(crate::ui::Tab::Nexus)),
            (ui.button("❓ Getting started").clicked(), Action::Guide(crate::ui::guide::GuideAction::Open(crate::ui::guide::GuidePage::GettingStarted))),
        ])
    })
    .inner
}
