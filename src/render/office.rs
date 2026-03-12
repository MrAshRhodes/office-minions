use ratatui::{buffer::Buffer, layout::Rect, style::Style};

use crate::palette;

/// Render the office view (stub — full rendering implemented in Plan 02).
/// For now renders a checkerboard floor placeholder.
pub fn render_office(area: Rect, buf: &mut Buffer) {
    for y in area.top()..area.bottom() {
        for x in area.left()..area.right() {
            let style = if (x + y) % 2 == 0 {
                Style::default()
                    .bg(palette::FLOOR_LIGHT)
                    .fg(palette::FLOOR_LIGHT)
            } else {
                Style::default()
                    .bg(palette::FLOOR_DARK)
                    .fg(palette::FLOOR_DARK)
            };
            buf[(x, y)].set_symbol(" ").set_style(style);
        }
    }
}
