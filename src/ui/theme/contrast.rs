//! WCAG contrast maths: relative luminance, contrast ratio and the readable text colour.

use super::rgb;
use eframe::egui::Color32;

/// WCAG 2.2 relative luminance.
fn luminance(c: Color32) -> f64 {
    let lin = |v: u8| {
        let v = f64::from(v) / 255.0;
        match v <= 0.04045 {
            true => v / 12.92,
            false => ((v + 0.055) / 1.055).powf(2.4),
        }
    };
    0.2126 * lin(c.r()) + 0.7152 * lin(c.g()) + 0.0722 * lin(c.b())
}

/// WCAG contrast ratio of two colours (1 … 21).
pub fn contrast(a: Color32, b: Color32) -> f64 {
    let (x, y) = (luminance(a), luminance(b));
    (x.max(y) + 0.05) / (x.min(y) + 0.05)
}

/// Black or white, whichever reads better on `fill`.
pub fn text_on(fill: Color32) -> Color32 {
    let dark = rgb(0x11, 0x12, 0x14);
    match contrast(Color32::WHITE, fill) >= contrast(dark, fill) {
        true => Color32::WHITE,
        false => dark,
    }
}
