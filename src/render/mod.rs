pub mod office;
pub mod splash;
pub mod sprites;
pub mod too_small;

use ratatui::{buffer::Buffer, layout::Rect, widgets::Widget};

use crate::app::{App, AppState, FilterMode};

/// Minimum terminal width for office rendering
const MIN_WIDTH: u16 = 60;
/// Minimum terminal height for office rendering
const MIN_HEIGHT: u16 = 20;

impl Widget for &App {
    fn render(self, area: Rect, buf: &mut Buffer) {
        // Size guard: render "too small" message if below minimum dimensions.
        // Must check BEFORE any layout math to prevent out-of-bounds panics.
        if area.width < MIN_WIDTH || area.height < MIN_HEIGHT {
            too_small::render_too_small(area, buf, area.width, area.height);
            return;
        }

        match &self.state {
            AppState::Splash { .. } => splash::render_splash(area, buf),
            AppState::SplashFade { .. } => {
                splash::render_splash(area, buf);
                // Apply DIM to entire buffer for fade effect
                for y in area.top()..area.bottom() {
                    for x in area.left()..area.right() {
                        let cell = &mut buf[(x, y)];
                        let existing = cell.style();
                        cell.set_style(existing.add_modifier(ratatui::style::Modifier::DIM));
                    }
                }
            }
            AppState::Office => {
                let filter_path = match &self.config.filter_mode {
                    FilterMode::Cwd(p) => Some(p.as_path()),
                    FilterMode::All => None,
                };
                office::render_office(area, buf, &self.agents, filter_path)
            }
        }
    }
}
