use ratatui::{
    buffer::Buffer,
    layout::{Alignment, Rect},
    style::{Color, Style},
    text::{Line, Span},
    widgets::{Paragraph, Widget},
};

use crate::palette;

const SPLASH_ART: &str = r#"
  ___  __  __ ___ ___ ___
 / _ \|  \/  | __|_ _/ __|
| (_) | |\/| | _| | | (__
 \___/|_|  |_|_| |___\___|
  __  __ ___ _  _ ___ ___  _  _ ___
 |  \/  |_ _| \| |_ _/ _ \| \| / __|
 | |\/| || || .` || | (_) | .` \__ \
 |_|  |_|___|_|\_|___\___/|_|\_|___/
"#;

/// Render the splash screen — ASCII art logo on a dark background.
pub fn render_splash(area: Rect, buf: &mut Buffer) {
    let bg_style = Style::default().bg(palette::BG_DARK);

    // Fill background
    for y in area.top()..area.bottom() {
        for x in area.left()..area.right() {
            buf[(x, y)].set_symbol(" ").set_style(bg_style);
        }
    }

    let lines: Vec<Line> = SPLASH_ART
        .lines()
        .map(|l| {
            Line::from(Span::styled(
                l.to_string(),
                Style::default()
                    .fg(palette::SPLASH_TEXT)
                    .bg(palette::BG_DARK),
            ))
        })
        .collect();

    Paragraph::new(lines)
        .alignment(Alignment::Center)
        .style(Style::default().bg(palette::BG_DARK).fg(Color::White))
        .render(area, buf);
}
