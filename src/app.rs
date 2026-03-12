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

/// The current activity status of an agent
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AgentStatus {
    /// Agent is idle / not active
    Idle,
    /// Agent is actively working
    Working,
    /// Agent is waiting for input or a resource
    Waiting,
    /// Agent has encountered an error
    Error,
}

/// Runtime state for a single Claude Code agent being monitored
#[derive(Debug, Clone)]
pub struct AgentState {
    /// The project directory name (used as the display label)
    pub project_name: String,
    /// Current activity status
    pub status: AgentStatus,
    /// Persona sprite index (0-5), derived deterministically from project_name
    pub persona: usize,
}

impl AgentState {
    /// Derive a deterministic persona index (0..6) from a project name.
    ///
    /// Uses a simple byte-sum hash modulo 6, which is fast, stable across runs,
    /// and produces a roughly uniform distribution over varied project names.
    pub fn persona_from_name(name: &str) -> usize {
        let sum: usize = name.bytes().map(|b| b as usize).sum();
        sum % 6
    }

    /// Return a display label for this agent, truncated to at most 8 characters.
    ///
    /// Truncation is performed on char boundaries (not byte boundaries) so that
    /// multi-byte UTF-8 strings do not cause panics.
    pub fn label(&self) -> &str {
        const MAX_CHARS: usize = 8;
        let s = self.project_name.as_str();
        // Find the byte offset of the 8th char boundary (or end-of-string)
        match s.char_indices().nth(MAX_CHARS) {
            Some((byte_idx, _)) => &s[..byte_idx],
            None => s,
        }
    }
}

/// Application state
pub struct App {
    /// Current visual state
    pub state: AppState,
    /// Set to true to exit the run loop
    pub should_quit: bool,
    /// Active agents being monitored
    pub agents: Vec<AgentState>,
}

impl Default for App {
    fn default() -> Self {
        #[cfg(debug_assertions)]
        let agents = vec![
            AgentState {
                project_name: "my-project".to_string(),
                status: AgentStatus::Working,
                persona: AgentState::persona_from_name("my-project"),
            },
            AgentState {
                project_name: "api-gateway".to_string(),
                status: AgentStatus::Waiting,
                persona: AgentState::persona_from_name("api-gateway"),
            },
            AgentState {
                project_name: "data-pipeline".to_string(),
                status: AgentStatus::Idle,
                persona: AgentState::persona_from_name("data-pipeline"),
            },
            AgentState {
                project_name: "frontend-ui".to_string(),
                status: AgentStatus::Error,
                persona: AgentState::persona_from_name("frontend-ui"),
            },
            AgentState {
                project_name: "auth-service".to_string(),
                status: AgentStatus::Working,
                persona: AgentState::persona_from_name("auth-service"),
            },
            AgentState {
                project_name: "ml-trainer".to_string(),
                status: AgentStatus::Working,
                persona: AgentState::persona_from_name("ml-trainer"),
            },
        ];
        #[cfg(not(debug_assertions))]
        let agents = Vec::new();
        Self {
            state: AppState::Splash {
                started: Instant::now(),
            },
            should_quit: false,
            agents,
        }
    }
}

impl App {
    /// Create an App with a specific splash start time (for testing).
    pub fn with_splash_start(started: Instant) -> Self {
        Self {
            state: AppState::Splash { started },
            should_quit: false,
            agents: Vec::new(),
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
