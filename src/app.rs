use std::time::{Duration, Instant};

use crossterm::event::{self, Event};

use crate::events;

/// Frame render rate: ~30fps
pub const FRAME_RATE: Duration = Duration::from_millis(33);
/// Simulation tick rate: 10Hz
pub const SIM_TICK: Duration = Duration::from_millis(100);
/// Splash screen display duration before transitioning to Office
const SPLASH_DURATION: Duration = Duration::from_millis(750);
/// Ticks a speech bubble remains visible (3.5 seconds at 10Hz)
pub const BUBBLE_TICKS: u8 = 35;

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

/// Fine-grained tool activity for an agent — drives pose selection and status.
///
/// `status` is the coarse visual state (used by tint/status_style).
/// `activity` is the finer state that selects which pose sprite to display.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ToolActivity {
    /// Agent is idle — no active work
    Idle,
    /// Agent is reading files or docs
    Reading,
    /// Agent is writing/editing code
    Coding,
    /// Agent is running commands or tests
    Running,
    /// Agent is waiting for a tool response or human input
    Waiting,
}

impl ToolActivity {
    /// Map this activity to the coarse AgentStatus used for visual tinting.
    pub fn to_status(&self) -> AgentStatus {
        match self {
            ToolActivity::Idle => AgentStatus::Idle,
            ToolActivity::Reading | ToolActivity::Coding | ToolActivity::Running => {
                AgentStatus::Working
            }
            ToolActivity::Waiting => AgentStatus::Waiting,
        }
    }

    /// Return the pose index (0=Idle, 1=Working, 2=Waiting) for sprite selection.
    pub fn pose_index(&self) -> usize {
        match self {
            ToolActivity::Idle => 0,
            ToolActivity::Reading | ToolActivity::Coding | ToolActivity::Running => 1,
            ToolActivity::Waiting => 2,
        }
    }
}

/// Runtime state for a single Claude Code agent being monitored
#[derive(Debug, Clone)]
pub struct AgentState {
    /// The project directory name (used as the display label)
    pub project_name: String,
    /// Coarse visual status — must stay in sync with activity.to_status()
    pub status: AgentStatus,
    /// Persona sprite index (0-5), derived deterministically from project_name
    pub persona: usize,
    /// Fine-grained tool activity — drives pose selection
    pub activity: ToolActivity,
    /// Current speech bubble text (if any)
    pub bubble_text: Option<String>,
    /// Ticks remaining for speech bubble display
    pub bubble_ticks: u8,
    /// Blink timing offset (0..40) derived from project_name, staggers blinks
    pub blink_offset: u8,
    /// Whether the agent is currently blinking (eyes closed)
    pub is_blinking: bool,
    /// Debug: mock event tick counter (only compiled in debug builds)
    #[cfg(debug_assertions)]
    pub mock_tick: u16,
}

impl AgentState {
    /// Construct an AgentState with all fields initialized from a name and status.
    ///
    /// Computes persona and blink_offset deterministically from the name.
    /// The activity is set to match the provided status (coarse mapping).
    pub fn new(name: String, status: AgentStatus) -> AgentState {
        let persona = Self::persona_from_name(&name);
        let blink_offset = Self::blink_offset_from_name(&name);
        let activity = match status {
            AgentStatus::Idle => ToolActivity::Idle,
            AgentStatus::Working => ToolActivity::Coding,
            AgentStatus::Waiting => ToolActivity::Waiting,
            AgentStatus::Error => ToolActivity::Idle, // Error reuses Idle pose with tint
        };
        AgentState {
            project_name: name,
            status,
            persona,
            activity,
            bubble_text: None,
            bubble_ticks: 0,
            blink_offset,
            is_blinking: false,
            #[cfg(debug_assertions)]
            mock_tick: 0,
        }
    }

    /// Derive a deterministic persona index (0..6) from a project name.
    ///
    /// Uses a simple byte-sum hash modulo 6, which is fast, stable across runs,
    /// and produces a roughly uniform distribution over varied project names.
    pub fn persona_from_name(name: &str) -> usize {
        let sum: usize = name.bytes().map(|b| b as usize).sum();
        sum % 6
    }

    /// Derive a deterministic blink offset (0..40) from a project name.
    ///
    /// Same byte-sum pattern as persona_from_name but modulo 40.
    /// Used to stagger blink timing between agents so they don't blink in sync.
    pub fn blink_offset_from_name(name: &str) -> u8 {
        let sum: usize = name.bytes().map(|b| b as usize).sum();
        (sum % 40) as u8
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
    /// Simulation tick counter (wrapping u8, drives blink cycle)
    pub tick_counter: u8,
}

impl Default for App {
    fn default() -> Self {
        Self {
            state: AppState::Splash {
                started: Instant::now(),
            },
            should_quit: false,
            agents: Vec::new(),
            tick_counter: 0,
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
            tick_counter: 0,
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
    /// Advances the blink cycle for each agent during Office state.
    pub fn tick(&mut self) {
        if let AppState::Splash { started } = &self.state {
            if started.elapsed() >= SPLASH_DURATION {
                self.state = AppState::Office;
            }
        }

        // Blink cycle and bubble timer: runs only during Office state
        if let AppState::Office = &self.state {
            for agent in &mut self.agents {
                // Bubble timer countdown
                if agent.bubble_ticks > 0 {
                    agent.bubble_ticks -= 1;
                    if agent.bubble_ticks == 0 {
                        agent.bubble_text = None;
                    }
                }
                // Blink for 1 tick every ~40 ticks (4 seconds at 10Hz)
                let blink_phase = self.tick_counter.wrapping_add(agent.blink_offset);
                agent.is_blinking = blink_phase % 40 == 0;
            }
            self.tick_counter = self.tick_counter.wrapping_add(1);
        }
    }
}
