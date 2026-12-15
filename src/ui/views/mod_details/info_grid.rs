//! Facts grid of the mod details panel: state, file counts, size, source and Nexus link.

use crate::mod_engine::model::{ModDetails, ModEntry};
use crate::ui::theme::{self, muted};
use eframe::egui::{self, RichText};

/// State, file counts, size and source of the mod.
pub(super) fn info_grid(ui: &mut egui::Ui, entry: &ModEntry, details: &ModDetails) {
    egui::Grid::new("mod_info")
        .num_columns(2)
        .spacing([10.0, 4.0])
        .show(ui, |ui| {
            let row = |ui: &mut egui::Ui, key: &str, value: String| {
                ui.label(RichText::new(key).color(muted()));
                ui.label(value);
                ui.end_row();
            };
            row(
                ui,
                "State",
                if entry.enabled {
                    "enabled".into()
                } else {
                    "disabled".into()
                },
            );
            row(
                ui,
                "Files",
                format!(
                    "{} linkable / {} total",
                    entry.file_count,
                    details.files.len()
                ),
            );
            if entry.paz_files > 0 {
                ui.label(RichText::new("Archive Files").color(theme::accent()));
                ui.label(
                    RichText::new(format!(
                        "{} file(s) are JSON patches, loose game assets, or audio/XML files. These \
                     are packed into game PAZ archive overlays or redirected in-place during deployment.",
                        entry.paz_files
                    ))
                    .color(theme::muted()),
                );
                ui.end_row();
            }
            row(
                ui,
                "Size",
                format!("{:.2} MiB", details.total_bytes as f64 / 1_048_576.0),
            );
            row(
                ui,
                "Source",
                if entry.source.is_empty() {
                    "unknown".into()
                } else {
                    entry.source.clone()
                },
            );
            if let Some(n) = &entry.nexus {
                row(
                    ui,
                    "Nexus",
                    format!("mod {} · file {} · v{}", n.mod_id, n.file_id, n.version),
                );
            }
        });
}
