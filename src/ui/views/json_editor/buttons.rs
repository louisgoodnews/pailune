//! Buttons above a JSON file's table: save, revert, format, browse data, apply, test, package, and the view switch.

use super::draft::Draft;
use crate::mod_engine::model::ModEntry;
use crate::patch::document;
use crate::ui::{Action, DeployAction, ModAction};
use eframe::egui::{self, RichText};
use std::path::Path;

/// Save, Revert, Format, Test Loop and Packaging controls.
pub(super) fn buttons(
    ui: &mut egui::Ui,
    draft: &mut Draft,
    saved: &str,
    valid: bool,
    path: &Path,
    entry: &ModEntry,
) -> Vec<Action> {
    let changed = draft.text != saved;
    let mut actions = Vec::new();
    ui.horizontal(|ui| {
        let save = ui
            .add_enabled(changed && valid, egui::Button::new("💾 Save"))
            .on_disabled_hover_text("Nothing changed, or the file has an error");
        if save.clicked() {
            actions.push(Action::Mod(ModAction::SaveModFile(
                path.to_path_buf(),
                draft.text.clone(),
            )));
            draft.base = draft.text.clone();
        }
        if ui
            .add_enabled(changed, egui::Button::new("Revert"))
            .clicked()
        {
            draft.text = saved.to_string();
            draft.base = saved.to_string();
        }
        let parsed = serde_json::from_str::<serde_json::Value>(&draft.text);
        if ui
            .add_enabled(parsed.is_ok(), egui::Button::new("Format"))
            .on_hover_text("Indent the JSON evenly")
            .clicked()
        {
            draft.text = parsed.map(|v| document::pretty(&v)).unwrap_or_default();
        }
        ui.separator();
        if ui
            .button("🔍 Browse data")
            .on_hover_text("Open the Game Data Browser to inspect vanilla table records")
            .clicked()
        {
            actions.push(Action::SwitchTab(crate::ui::Tab::DataBrowser));
        }

        ui.separator();
        // In-editor test loop
        if ui
            .button("⚡ Apply")
            .on_hover_text("Save, enable mod, and apply changes to game overlay")
            .clicked()
        {
            save_enable_deploy(
                &mut actions,
                path,
                entry,
                draft,
                changed && valid,
                DeployAction::Apply,
            );
        }
        if ui
            .button(RichText::new("▶ Test").strong())
            .on_hover_text("Apply changes and launch the game directly")
            .clicked()
        {
            save_enable_deploy(
                &mut actions,
                path,
                entry,
                draft,
                changed && valid,
                DeployAction::Launch,
            );
        }
        if ui
            .button("📦 Package")
            .on_hover_text("Package mod into a zip archive with modinfo.json for Nexus upload")
            .clicked()
        {
            actions.push(Action::Mod(ModAction::PackageModPrompt(entry.name.clone())));
        }

        ui.separator();
        ui.selectable_value(&mut draft.raw, false, "Changes");
        ui.selectable_value(&mut draft.raw, true, "Raw JSON");
    });
    actions
}

/// Saves the draft when `can_save` is set, enables the mod if it is off, then queues `deploy`.
fn save_enable_deploy(
    actions: &mut Vec<Action>,
    path: &Path,
    entry: &ModEntry,
    draft: &mut Draft,
    can_save: bool,
    deploy: DeployAction,
) {
    if can_save {
        actions.push(Action::Mod(ModAction::SaveModFile(
            path.to_path_buf(),
            draft.text.clone(),
        )));
        draft.base = draft.text.clone();
    }
    if !entry.enabled {
        actions.push(Action::Mod(ModAction::SetEnabled(entry.name.clone(), true)));
    }
    actions.push(Action::Deploy(deploy));
}
