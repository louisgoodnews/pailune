//! Details of a fetched Nexus mod: its heading, its replace target, and the table of downloadable files.

use crate::nexus::{NexusFile, NexusMod};
use crate::ui::theme::{accent, muted, warning};
use crate::ui::{Action, NexusAction, PailuneApp};
use eframe::egui::{self, RichText};

/// One downloadable file of the fetched mod.
pub(super) fn file_row(ui: &mut egui::Ui, file: &NexusFile, can_download: bool) -> Option<Action> {
    ui.label(RichText::new(&file.name).strong());
    ui.label(&file.version);
    ui.label(RichText::new(file.category_name.as_deref().unwrap_or("-")).color(muted()));
    ui.label(RichText::new(format!("{:.1} MB", file.size_kb as f32 / 1024.0)).color(muted()));
    let clicked = ui
        .add_enabled(can_download, egui::Button::new("⬇ Download"))
        .on_disabled_hover_text("Free accounts: use \"Mod Manager Download\" on the website")
        .clicked();
    ui.end_row();
    clicked.then_some(Action::Nexus(NexusAction::Download(file.file_id)))
}

/// The fetched mod and its files.
pub(super) fn details(
    ui: &mut egui::Ui,
    info: &NexusMod,
    files: &[NexusFile],
    app: &PailuneApp,
) -> Vec<Action> {
    ui.label(
        RichText::new(&info.name)
            .size(18.0)
            .strong()
            .color(accent()),
    );
    ui.label(
        RichText::new(format!(
            "by {} · version {} · id {}",
            info.author, info.version, info.mod_id
        ))
        .color(muted()),
    );
    ui.label(&info.summary);
    if let Some(target) = &app.nexus.replace_target {
        ui.label(RichText::new(format!("The next download replaces '{target}'")).color(warning()));
    }
    let can_download = app.nexus.user.as_ref().is_none_or(|u| u.is_premium);
    egui::Grid::new("nexus_files")
        .striped(true)
        .num_columns(5)
        .spacing([12.0, 6.0])
        .show(ui, |ui| {
            files
                .iter()
                .filter_map(|f| file_row(ui, f, can_download))
                .collect()
        })
        .inner
}
