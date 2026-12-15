//! Metadata backup section of the diagnostics page: backup health, foreign overlay folders, and the restore and refresh buttons.

use crate::backup::MetaBackup;
use crate::ui::theme::{self, danger, muted, success, warning};
use crate::ui::views::clicked;
use crate::ui::{Action, Confirm, DeployAction, PailuneApp};
use eframe::egui::{self, RichText};

/// Label and colour of the metadata backup state.
fn meta_badge(meta: MetaBackup) -> (&'static str, egui::Color32) {
    match meta {
        MetaBackup::Current => ("META BACKUP OK", success()),
        MetaBackup::Outdated => ("BACKUP OUTDATED", warning()),
        MetaBackup::Missing => ("NO META BACKUP", danger()),
    }
}

/// Metadata backup state and set-aside archive folders.
pub(super) fn backup_section(ui: &mut egui::Ui, app: &PailuneApp) -> Vec<Action> {
    ui.heading("Game metadata backup");
    let (text, color) = meta_badge(app.backup.meta);
    theme::badge(ui, text, color);
    let name = |p: &std::path::PathBuf| p.file_name().map(|n| n.to_string_lossy().into_owned());
    let list =
        |paths: &[std::path::PathBuf]| paths.iter().filter_map(name).collect::<Vec<_>>().join(", ");
    match app.backup.foreign_overlays.as_slice() {
        [] => drop(
            ui.label(
                RichText::new("No foreign overlay folders (> 0035)")
                    .small()
                    .color(muted()),
            ),
        ),
        foreign => drop(
            ui.label(
                RichText::new(format!("Foreign overlays: {}", list(foreign)))
                    .small()
                    .color(warning()),
            ),
        ),
    }
    let archived = &app.backup.archived_overlays;
    let restore = !archived.is_empty()
        && ui
            .button(format!("Restore {} archived overlay(s)", archived.len()))
            .on_hover_text(list(archived))
            .clicked();
    let refresh = ui
        .button("Refresh metadata backup")
        .on_hover_text("Re-snapshot meta/ to .bak, e.g. after a game update")
        .clicked();
    let mut actions = versions_section(ui, app);
    actions.extend(clicked([
        (restore, Action::Deploy(DeployAction::RestoreOverlays)),
        (refresh, Action::Deploy(DeployAction::RefreshBackup)),
    ]));
    actions
}

/// The recorded in-place versions, newest first, each with a rollback button.
/// The base is not listed: it comes back when the mods are unlinked.
fn versions_section(ui: &mut egui::Ui, app: &PailuneApp) -> Vec<Action> {
    let mut actions = Vec::new();
    if app.inplace_versions.is_empty() {
        return actions;
    }
    ui.label(RichText::new("In-place versions").small().strong());
    for m in app.inplace_versions.iter().rev() {
        if version_row(ui, m) {
            actions.push(Action::Ask(Confirm::RollBackInplace(m.number)));
        }
    }
    actions
}

/// One version line; true when its rollback button was clicked.
fn version_row(ui: &mut egui::Ui, m: &crate::inplace::store::Manifest) -> bool {
    ui.horizontal(|ui| {
        ui.label(RichText::new(format!("#{} · {}", m.number, m.label)).small());
        ui.small_button("Roll back…").clicked()
    })
    .inner
}
