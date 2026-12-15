//! Reusable egui widgets drawn in the palette: badges, cards and filled buttons.

use super::contrast::text_on;
use super::{LIGHT, rgb};
use eframe::egui::{self, Color32, CornerRadius, RichText, Stroke};
use std::sync::atomic::Ordering;

/// A small pill with tinted fill, subtle outline, and coloured text.
pub fn badge(ui: &mut egui::Ui, text: &str, color: Color32) -> egui::Response {
    let fill = color.linear_multiply(if LIGHT.load(Ordering::Relaxed) {
        0.12
    } else {
        0.18
    });
    let stroke_color = color.linear_multiply(if LIGHT.load(Ordering::Relaxed) {
        0.65
    } else {
        0.50
    });
    egui::Frame::new()
        .fill(fill)
        .stroke(Stroke::new(1.0, stroke_color))
        .corner_radius(CornerRadius::same(5))
        .inner_margin(egui::Margin::symmetric(7, 2))
        .show(ui, |ui| {
            ui.label(RichText::new(text).small().strong().color(color))
        })
        .response
}

/// A styled panel/card container for grouping related content with palette-aware background and subtle border.
pub fn card_frame(visuals: &egui::Visuals) -> egui::Frame {
    let (fill, stroke) = match visuals.dark_mode {
        true => (
            rgb(0x1c, 0x1f, 0x24),
            Stroke::new(1.0, rgb(0x2b, 0x2f, 0x38)),
        ),
        false => (
            rgb(0xfb, 0xfa, 0xf8),
            Stroke::new(1.0, rgb(0xe2, 0xe0, 0xd8)),
        ),
    };
    egui::Frame::new()
        .fill(fill)
        .stroke(stroke)
        .corner_radius(CornerRadius::same(6))
        .inner_margin(egui::Margin::same(10))
}

/// A filled, prominent button; the label colour follows the fill (R-24).
pub fn filled_button(ui: &mut egui::Ui, text: &str, fill: Color32) -> egui::Response {
    ui.add(
        egui::Button::new(RichText::new(text).strong().color(text_on(fill)))
            .fill(fill)
            .min_size(egui::vec2(0.0, 30.0)),
    )
}
