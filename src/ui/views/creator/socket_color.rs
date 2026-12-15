//! Colour of each socket type on the Visual Creator canvas.

use crate::visual::graph::SocketType;
use eframe::egui::Color32;

/// Returns the color associated with a socket type.
pub(super) fn socket_color(st: SocketType) -> Color32 {
    match st {
        SocketType::ItemRef => Color32::from_rgb(0x5a, 0x9c, 0xe0), // Blue
        SocketType::DropTableRef => Color32::from_rgb(0xb3, 0x7d, 0xde), // Purple
        SocketType::Number => Color32::from_rgb(0x5f, 0xb3, 0x6b),  // Green
        SocketType::Boolean => Color32::from_rgb(0xe0, 0xb3, 0x4a), // Yellow
        SocketType::Text => Color32::from_rgb(0x9a, 0x9f, 0xa8),    // Grey
    }
}
