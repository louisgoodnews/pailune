//! Toolbar of the profiles page: the new-profile name field, save, import, and the mod-list export and import.

use super::super::clicked;
use crate::ui::{Action, ModListAction, PailuneApp, ProfileAction};
use eframe::egui;

/// Renders the toolbar row and returns the actions its buttons trigger.
pub(super) fn toolbar(ui: &mut egui::Ui, app: &mut PailuneApp) -> Vec<Action> {
    let (save, import, list) = ui
        .horizontal(|ui| {
            ui.add(
                egui::TextEdit::singleline(&mut app.profiles.name_draft)
                    .hint_text("New profile name"),
            );
            let valid = !app.profiles.name_draft.trim().is_empty();
            let save = ui
                .add_enabled(valid, egui::Button::new("💾 Save current as"))
                .clicked();
            let import = ui
                .button("📥 Import…")
                .on_hover_text("Load a profile from a .json file")
                .clicked();
            ui.separator();
            let list = clicked([
                (
                    ui.button("📤 Export mod list…")
                        .on_hover_text(
                            "Order, options and Nexus origins of every mod, to share or keep",
                        )
                        .clicked(),
                    Action::ModList(ModListAction::Export),
                ),
                (
                    ui.button("📥 Import mod list…")
                        .on_hover_text(
                            "Rebuild a setup from a mod list; missing mods can be downloaded",
                        )
                        .clicked(),
                    Action::ModList(ModListAction::Import),
                ),
            ]);
            (save, import, list)
        })
        .inner;

    let mut actions = clicked([(import, Action::Profile(ProfileAction::Import))]);
    actions.extend(list);
    actions.extend(clicked([(
        save,
        Action::Profile(ProfileAction::Save(app.profiles.name_draft.clone())),
    )]));
    actions
}
