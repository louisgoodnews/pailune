//! Named colours of both palettes, and the colour and label of each mod category.

use super::{pick, rgb};
use crate::mod_engine::model::ModKind;
use crate::ui::Level;
use eframe::egui::Color32;

/// Highlight colour for primary actions and links.
pub fn accent() -> Color32 {
    pick(rgb(0xd0, 0x8a, 0x3c), rgb(0x9a, 0x55, 0x10))
}

/// Destructive actions and errors.
pub fn danger() -> Color32 {
    pick(rgb(0xd9, 0x55, 0x55), rgb(0xb0, 0x26, 0x26))
}

/// Successful outcomes.
pub fn success() -> Color32 {
    pick(rgb(0x5f, 0xb3, 0x6b), rgb(0x2a, 0x77, 0x36))
}

/// Warnings and pending state.
pub fn warning() -> Color32 {
    pick(rgb(0xe0, 0xb3, 0x4a), rgb(0x87, 0x5c, 0x00))
}

/// Secondary text.
pub fn muted() -> Color32 {
    pick(rgb(0x9a, 0x9f, 0xa8), rgb(0x55, 0x5a, 0x62))
}

/// Colour associated with a status level.
pub fn level_color(level: Level) -> Color32 {
    match level {
        Level::Info => muted(),
        Level::Success => success(),
        Level::Warning => warning(),
        Level::Error => danger(),
    }
}

/// Label and colour for a mod category.
pub fn kind_style(kind: ModKind) -> (&'static str, Color32) {
    match kind {
        ModKind::Json => ("JSON", pick(rgb(0x5a, 0x9c, 0xe0), rgb(0x1f, 0x5f, 0xa8))),
        ModKind::Raw => ("RAW", teal()),
        ModKind::Asi => ("ASI", pick(rgb(0xb3, 0x7d, 0xde), rgb(0x76, 0x3a, 0xa8))),
        ModKind::Overlay => ("OVERLAY", teal()),
        ModKind::Mixed => ("MIXED", accent()),
        ModKind::Empty => ("EMPTY", muted()),
    }
}

/// Badge colour of RAW and overlay mods.
fn teal() -> Color32 {
    pick(rgb(0x3f, 0xa8, 0x9a), rgb(0x1a, 0x6e, 0x63))
}
