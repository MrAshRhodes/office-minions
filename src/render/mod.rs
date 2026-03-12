pub mod office;
pub mod splash;
pub mod sprites;
pub mod too_small;

use ratatui::{buffer::Buffer, layout::Rect, widgets::Widget};

use crate::app::{App, AppState};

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
            AppState::Office => office::render_office(area, buf, &self.agents),
        }
    }
}
