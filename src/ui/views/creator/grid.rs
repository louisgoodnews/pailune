//! Background grid lines of the Visual Creator canvas.

use eframe::egui::{self, Color32, Pos2, Rect, Stroke};

/// Draws faint grid lines across `rect`.
///
/// The lines are anchored to `origin`, the pan-adjusted canvas origin, so they
/// move with the canvas when it is panned.
pub(super) fn draw(painter: &egui::Painter, rect: Rect, origin: Pos2) {
    let grid_size = 32.0;
    let stroke = Stroke::new(1.0, Color32::from_white_alpha(8));

    let x_start = (origin.x % grid_size).floor();
    let mut x = x_start;
    while x < rect.max.x {
        if x >= rect.min.x {
            painter.line_segment([Pos2::new(x, rect.min.y), Pos2::new(x, rect.max.y)], stroke);
        }
        x += grid_size;
    }

    let y_start = (origin.y % grid_size).floor();
    let mut y = y_start;
    while y < rect.max.y {
        if y >= rect.min.y {
            painter.line_segment([Pos2::new(rect.min.x, y), Pos2::new(rect.max.x, y)], stroke);
        }
        y += grid_size;
    }
}
