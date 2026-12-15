//! Light and dark palettes, appearance preferences and small reusable widgets.

mod contrast;
mod palette;
#[cfg(test)]
mod tests;
mod visuals;
mod widgets;

pub use self::contrast::{contrast, text_on};
pub use self::palette::{accent, danger, kind_style, level_color, muted, success, warning};
pub use self::visuals::{apply, sync};
pub use self::widgets::{badge, card_frame, filled_button};

use eframe::egui::Color32;
use std::sync::atomic::{AtomicBool, Ordering};

/// The light palette is in use (set every frame by [`sync`]).
static LIGHT: AtomicBool = AtomicBool::new(false);

/// Picks the variant for the active palette. Both variants reach at least
/// 4.5:1 contrast on their panel colour (WCAG 2.2, R-24).
fn pick(dark: Color32, light: Color32) -> Color32 {
    match LIGHT.load(Ordering::Relaxed) {
        true => light,
        false => dark,
    }
}

/// An opaque colour (usable in constants).
const fn rgb(r: u8, g: u8, b: u8) -> Color32 {
    Color32::from_rgb(r, g, b)
}
