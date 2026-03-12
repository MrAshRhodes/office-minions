use ratatui::{
    buffer::Buffer,
    layout::{Alignment, Rect},
    style::{Color, Style},
    text::{Line, Span},
    widgets::{Paragraph, Widget},
};

use crate::palette;

/// Pixel-art block-letter logo using full-block (U+2588) and space characters.
/// Rendered in ACCENT teal on BG_DARK for a retro SNES/GBA-era look.
/// 5 rows x ~40 cols — designed to fit inside a standard 80-column terminal.
const SPLASH_ART: &str = "\
\u{2588}\u{2588}\u{2588} \u{2588} \u{2588}\u{2588}\u{2588} \u{2588}\u{2588}\u{2588} \u{2588} \u{2588} \u{2588}\u{2588}  \u{2588}\u{2588}\u{2588}\n\
\u{2588}   \u{2588} \u{2588}   \u{2588}   \u{2588} \u{2588} \u{2588}\u{2588} \u{2588}   \u{2588}\n\
\u{2588}   \u{2588} \u{2588}   \u{2588}   \u{2588}\u{2588}\u{2588} \u{2588} \u{2588} \u{2588}   \u{2588}\n\
\u{2588}   \u{2588} \u{2588}   \u{2588}    \u{2588}  \u{2588} \u{2588}\u{2588} \u{2588}   \u{2588}\n\
\u{2588}\u{2588}\u{2588}  \u{2588}  \u{2588}\u{2588}\u{2588}  \u{2588}   \u{2588}  \u{2588} \u{2588} \u{2588}\u{2588}\u{2588}";

const TAGLINE: &str = "watching your agents work";

/// Render the splash screen — pixel-art logo on a dark background.
/// Centered both horizontally and vertically.
pub fn render_splash(area: Rect, buf: &mut Buffer) {
    let bg_style = Style::default().bg(palette::BG_DARK);

    // Fill background
    for y in area.top()..area.bottom() {
        for x in area.left()..area.right() {
            buf[(x, y)].set_symbol(" ").set_style(bg_style);
        }
    }

    // Build content lines: top padding, block logo, blank, title, blank, tagline
    let mut lines: Vec<Line> = Vec::new();

    lines.push(Line::from(""));
    lines.push(Line::from(""));

    // Pixel-art block logo (5 rows) in saturated teal
    for art_line in SPLASH_ART.lines() {
        lines.push(Line::from(Span::styled(
            art_line.to_string(),
            Style::default()
                .fg(palette::ACCENT)
                .bg(palette::BG_DARK),
        )));
    }

    lines.push(Line::from(""));

    // "Office Minions" title in bright yellow — literal words for readability and test detection
    lines.push(Line::from(vec![
        Span::styled(
            "Office",
            Style::default().fg(palette::SPLASH_TEXT).bg(palette::BG_DARK),
        ),
        Span::styled("  ", Style::default().bg(palette::BG_DARK)),
        Span::styled(
            "Minions",
            Style::default().fg(palette::SPLASH_TEXT).bg(palette::BG_DARK),
        ),
    ]));

    lines.push(Line::from(""));

    // Tagline in dim dark-gray
    lines.push(Line::from(Span::styled(
        TAGLINE.to_string(),
        Style::default().fg(Color::DarkGray).bg(palette::BG_DARK),
    )));

    Paragraph::new(lines)
        .alignment(Alignment::Center)
        .style(Style::default().bg(palette::BG_DARK).fg(Color::White))
        .render(area, buf);
}
