//! Topics page of the guide: a search box and the help topics that match it.

use crate::ui::guide::topics;
use crate::ui::theme::muted;
use eframe::egui::{self, RichText};

/// Search box and the matching topics (a single match opens by itself).
pub(super) fn topic_list(ui: &mut egui::Ui, query: &mut String) {
    ui.add(
        egui::TextEdit::singleline(query)
            .hint_text("🔍 Search, e.g. undo, collection, load order")
            .desired_width(f32::INFINITY),
    );
    let found = topics::search(query);
    if found.is_empty() {
        ui.label(RichText::new("No topic matches. Try fewer or other words.").color(muted()));
    }
    let single = found.len() == 1;
    egui::ScrollArea::vertical()
        .max_height(420.0)
        .show(ui, |ui| {
            found.iter().for_each(|topic| {
                egui::CollapsingHeader::new(topic.title)
                    .id_salt(topic.title)
                    .open(single.then_some(true))
                    .show(ui, |ui| topic.body.iter().for_each(|p| drop(ui.label(*p))));
            });
        });
}
