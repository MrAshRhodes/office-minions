use ratatui::{
    buffer::Buffer,
    layout::Rect,
    style::Style,
};

use crate::palette;

// Unicode box-drawing and block characters for walls
/// Horizontal wall top edge (solid line along the top of the back wall)
const WALL_TOP_CHAR: &str = "\u{2580}"; // upper half block ▀
/// Wall face — full block used for the back wall surface
const WALL_FACE_CHAR: &str = "\u{2588}"; // full block █
/// Floor tile — space character with colored background
const FLOOR_CHAR: &str = " ";

/// Wall height (rows) at the top of the office (back wall depth illusion)
const WALL_ROWS: u16 = 3;
/// Vertical wall column width on left and right sides
const WALL_COLS: u16 = 2;
/// Reserved rows at the bottom for future status bar (Phase 2)
const STATUS_BAR_ROWS: u16 = 1;

/// Render the office skeleton: back wall, side walls, and checkerboard floor.
/// The office fills the terminal area minus a bottom status bar row.
/// Walls give the illusion of a 3-D room using retro pixel-art color depth.
pub fn render_office(area: Rect, buf: &mut Buffer) {
    let x0 = area.left();
    let y0 = area.top();
    let x1 = area.right(); // exclusive
    let y1 = area.bottom().saturating_sub(STATUS_BAR_ROWS); // exclusive, leaves status row

    // ------------------------------------------------------------------
    // Back wall (top rows): WALL_TOP_CHAR on very top row, WALL_FACE below
    // ------------------------------------------------------------------
    for y in y0..y0.saturating_add(WALL_ROWS).min(y1) {
        for x in x0..x1 {
            let (ch, fg, bg) = if y == y0 {
                // Top row: upper-half-block in WALL_TOP colour over WALL_FACE bg
                (WALL_TOP_CHAR, palette::WALL_TOP, palette::WALL_FACE)
            } else if y == y0 + 1 {
                // Second row: solid wall face
                (WALL_FACE_CHAR, palette::WALL_FACE, palette::WALL_FACE)
            } else {
                // Third row (transition): shadow colour at bottom of back wall
                (WALL_FACE_CHAR, palette::WALL_SHADOW, palette::WALL_SHADOW)
            };
            buf[(x, y)]
                .set_symbol(ch)
                .set_style(Style::default().fg(fg).bg(bg));
        }
    }

    // ------------------------------------------------------------------
    // Side walls (left and right columns, below back wall down to y1)
    // ------------------------------------------------------------------
    let floor_y0 = y0.saturating_add(WALL_ROWS).min(y1);
    for y in floor_y0..y1 {
        // Left wall
        for x in x0..x0.saturating_add(WALL_COLS).min(x1) {
            let style = Style::default()
                .fg(palette::WALL_SHADOW)
                .bg(palette::WALL_FACE);
            buf[(x, y)].set_symbol(WALL_FACE_CHAR).set_style(style);
        }
        // Right wall
        for x in x1.saturating_sub(WALL_COLS)..x1 {
            let style = Style::default()
                .fg(palette::WALL_SHADOW)
                .bg(palette::WALL_FACE);
            buf[(x, y)].set_symbol(WALL_FACE_CHAR).set_style(style);
        }
    }

    // ------------------------------------------------------------------
    // Floor (checkerboard) — inside the walls
    // ------------------------------------------------------------------
    let floor_x0 = x0.saturating_add(WALL_COLS);
    let floor_x1 = x1.saturating_sub(WALL_COLS);

    for y in floor_y0..y1 {
        for x in floor_x0..floor_x1 {
            let bg = if (x + y) % 2 == 0 {
                palette::FLOOR_LIGHT
            } else {
                palette::FLOOR_DARK
            };
            buf[(x, y)]
                .set_symbol(FLOOR_CHAR)
                .set_style(Style::default().fg(bg).bg(bg));
        }
    }

    // ------------------------------------------------------------------
    // Status bar row (bottom) — dark background placeholder for Phase 2
    // ------------------------------------------------------------------
    let status_y = area.bottom().saturating_sub(STATUS_BAR_ROWS);
    for y in status_y..area.bottom() {
        for x in x0..x1 {
            buf[(x, y)]
                .set_symbol(" ")
                .set_style(Style::default().bg(palette::BG_DARK));
        }
    }
}
