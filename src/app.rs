use std::time::{Duration, Instant};

use crossterm::event::{self, Event};

use crate::events;

/// Frame render rate: ~30fps
pub const FRAME_RATE: Duration = Duration::from_millis(33);
/// Simulation tick rate: 10Hz
pub const SIM_TICK: Duration = Duration::from_millis(100);
/// Splash screen display duration before transitioning to Office
const SPLASH_DURATION: Duration = Duration::from_millis(750);

/// The visual state of the application
#[derive(Debug)]
pub enum AppState {
    /// Splash screen showing the "Office Minions" logo
    Splash { started: Instant },
    /// Main office view
    Office,
}

/// Application state
pub struct App {
    /// Current visual state
    pub state: AppState,
    /// Set to true to exit the run loop
    pub should_quit: bool,
}

impl Default for App {
    fn default() -> Self {
        Self {
            state: AppState::Splash {
                started: Instant::now(),
            },
            should_quit: false,
        }
    }
}

impl App {
    /// Create an App with a specific splash start time (for testing).
    pub fn with_splash_start(started: Instant) -> Self {
        Self {
            state: AppState::Splash { started },
            should_quit: false,
        }
    }

    /// Main run loop. Drives rendering at ~30fps and simulation at 10Hz.
    pub fn run(&mut self, terminal: &mut ratatui::DefaultTerminal) -> std::io::Result<()> {
        let mut last_frame = Instant::now();
        let mut last_sim = Instant::now();

        while !self.should_quit {
            // Wait up to the next frame deadline for an event
            let timeout = FRAME_RATE.saturating_sub(last_frame.elapsed());
            if event::poll(timeout)? {
                self.handle_event(event::read()?);
            }

            // Simulation tick (decoupled from render rate)
            if last_sim.elapsed() >= SIM_TICK {
                self.tick();
                last_sim = Instant::now();
            }

            // Render frame
            if last_frame.elapsed() >= FRAME_RATE {
                terminal.draw(|frame| frame.render_widget(&*self, frame.area()))?;
                last_frame = Instant::now();
            }
        }

        Ok(())
    }

    /// Dispatch an incoming crossterm event to the appropriate handler.
    pub fn handle_event(&mut self, event: Event) {
        match event {
            Event::Key(key) => events::handle_key(self, key),
            Event::Resize(_, _) => {
                // ratatui re-queries terminal size on each draw; the size guard
                // in render/mod.rs handles too-small detection naturally.
            }
            _ => {}
        }
    }

    /// Advance simulation state by one tick.
    /// Transitions Splash -> Office after SPLASH_DURATION.
    pub fn tick(&mut self) {
        if let AppState::Splash { started } = &self.state {
            if started.elapsed() >= SPLASH_DURATION {
                self.state = AppState::Office;
            }
        }
    }
}
