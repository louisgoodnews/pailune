//! Installing Pailune's palettes, text sizes and spacing into egui.

use super::{LIGHT, rgb};
use crate::config::prefs::{Density, SCALE_RANGE, Theme, UiConfig};
use eframe::egui::{self, CornerRadius, Stroke};
use std::sync::atomic::Ordering;

/// Pailune's dark palette on top of egui's dark visuals.
pub(super) fn dark_visuals() -> egui::Visuals {
    let mut visuals = egui::Visuals::dark();
    visuals.panel_fill = rgb(0x17, 0x19, 0x1d);
    visuals.window_fill = rgb(0x1e, 0x21, 0x26);
    visuals.extreme_bg_color = rgb(0x10, 0x11, 0x14);
    visuals.selection.bg_fill = rgb(0xd0, 0x8a, 0x3c).linear_multiply(0.6);
    visuals.hyperlink_color = rgb(0xd0, 0x8a, 0x3c);
    visuals.window_corner_radius = CornerRadius::same(8);
    visuals.widgets.noninteractive.corner_radius = CornerRadius::same(5);
    visuals.widgets.inactive.corner_radius = CornerRadius::same(5);
    visuals.widgets.hovered.corner_radius = CornerRadius::same(5);
    visuals.widgets.active.corner_radius = CornerRadius::same(5);
    visuals.widgets.open.corner_radius = CornerRadius::same(5);
    visuals.widgets.hovered.bg_stroke =
        Stroke::new(1.0, rgb(0xd0, 0x8a, 0x3c).linear_multiply(0.6));
    visuals.widgets.active.bg_stroke = Stroke::new(1.0, rgb(0xd0, 0x8a, 0x3c));
    visuals
}

/// Pailune's light palette on top of egui's light visuals.
pub(super) fn light_visuals() -> egui::Visuals {
    let mut visuals = egui::Visuals::light();
    visuals.panel_fill = rgb(0xf6, 0xf5, 0xf2);
    visuals.window_fill = rgb(0xff, 0xff, 0xff);
    visuals.extreme_bg_color = rgb(0xff, 0xff, 0xff);
    visuals.selection.bg_fill = rgb(0xf0, 0xc8, 0x96);
    visuals.hyperlink_color = rgb(0x9a, 0x55, 0x10);
    visuals.window_corner_radius = CornerRadius::same(8);
    visuals.widgets.noninteractive.corner_radius = CornerRadius::same(5);
    visuals.widgets.inactive.corner_radius = CornerRadius::same(5);
    visuals.widgets.hovered.corner_radius = CornerRadius::same(5);
    visuals.widgets.active.corner_radius = CornerRadius::same(5);
    visuals.widgets.open.corner_radius = CornerRadius::same(5);
    visuals.widgets.hovered.bg_stroke =
        Stroke::new(1.0, rgb(0x9a, 0x55, 0x10).linear_multiply(0.6));
    visuals.widgets.active.bg_stroke = Stroke::new(1.0, rgb(0x9a, 0x55, 0x10));
    visuals
}

/// Installs both palettes and the preferred one, scale, spacing and motion.
pub fn apply(ctx: &egui::Context, prefs: &UiConfig) {
    ctx.set_visuals_of(egui::Theme::Dark, dark_visuals());
    ctx.set_visuals_of(egui::Theme::Light, light_visuals());
    ctx.set_theme(match prefs.theme {
        Theme::System => egui::ThemePreference::System,
        Theme::Dark => egui::ThemePreference::Dark,
        Theme::Light => egui::ThemePreference::Light,
    });
    ctx.set_zoom_factor(prefs.scale.clamp(*SCALE_RANGE.start(), *SCALE_RANGE.end()));
    let (gap, padding) = match prefs.density {
        Density::Compact => (egui::vec2(6.0, 3.0), egui::vec2(6.0, 2.0)),
        Density::Comfortable => (egui::vec2(8.0, 6.0), egui::vec2(10.0, 5.0)),
    };
    let animation = match prefs.reduced_motion {
        true => 0.0,
        false => 1.0 / 12.0,
    };
    ctx.all_styles_mut(|style| {
        legible_text(style);
        // Bigger checkboxes: enabling mods is the most frequent click (R-13).
        style.spacing.icon_width = 18.0;
        style.spacing.icon_width_inner = 10.0;
        style.spacing.item_spacing = gap;
        style.spacing.button_padding = padding;
        style.animation_time = animation;
    });
    sync(ctx);
}

/// Text sizes in points. egui's defaults (9 pt small, 12.5 pt body) are
/// below comfortable reading size; nothing here is smaller than 11.5 pt.
fn legible_text(style: &mut egui::Style) {
    use egui::{FontFamily, FontId, TextStyle};
    let sizes = [
        (TextStyle::Small, 11.5, FontFamily::Proportional),
        (TextStyle::Body, 14.0, FontFamily::Proportional),
        (TextStyle::Button, 14.0, FontFamily::Proportional),
        (TextStyle::Monospace, 13.0, FontFamily::Monospace),
        (TextStyle::Heading, 20.0, FontFamily::Proportional),
    ];
    sizes.into_iter().for_each(|(text, size, family)| {
        style.text_styles.insert(text, FontId::new(size, family));
    });
}

/// Matches the palette functions to the theme egui resolved (relevant for
/// [`Theme::System`]); call once per frame.
pub fn sync(ctx: &egui::Context) {
    LIGHT.store(!ctx.global_style().visuals.dark_mode, Ordering::Relaxed);
}
