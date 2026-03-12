use ratatui::{
    buffer::Buffer,
    layout::{Alignment, Rect},
    style::{Color, Style},
    text::{Line, Span},
    widgets::{Paragraph, Widget},
};

use crate::palette;

/// Render the "too small" message when the terminal is below the minimum size.
/// Shows current dimensions and the minimum required size.
pub fn render_too_small(area: Rect, buf: &mut Buffer, current_w: u16, current_h: u16) {
    let bg_style = Style::default().bg(palette::BG_DARK);

    // Fill background
    for y in area.top()..area.bottom() {
        for x in area.left()..area.right() {
            buf[(x, y)].set_symbol(" ").set_style(bg_style);
        }
    }

    let lines = vec![
        Line::from(""),
        Line::from(Span::styled(
            "The office is too cramped!",
            Style::default().fg(Color::Yellow).bg(palette::BG_DARK),
        )),
        Line::from(""),
        Line::from(Span::styled(
            format!(
                "Current: {}x{}  |  Need at least: 80x24",
                current_w, current_h
            ),
            Style::default().fg(Color::White).bg(palette::BG_DARK),
        )),
        Line::from(""),
        Line::from(Span::styled(
            "Resize your terminal to continue.",
            Style::default().fg(Color::DarkGray).bg(palette::BG_DARK),
        )),
    ];

    Paragraph::new(lines)
        .alignment(Alignment::Center)
        .style(Style::default().bg(palette::BG_DARK))
        .render(area, buf);
}
