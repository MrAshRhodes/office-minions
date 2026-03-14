use std::collections::HashMap;
use std::path::PathBuf;
use std::time::{Duration, Instant};

use clap::Parser;
use crossterm::event::{self, Event};
use pathfinding::prelude::astar;

use crate::events;
use crate::jsonl::{self, SessionInfo};
use crate::render::office::{
    AnchorTarget, GridPos, OfficeMap, activity_pads, desk_anchor, manhattan_distance,
};
use crate::render::sprites::{EASTER_EGG_COUNT, REGULAR_PERSONA_COUNT};
use crate::watcher;

// ---------------------------------------------------------------------------
// Phrase tables for speech bubbles
// ---------------------------------------------------------------------------

const CODING_PHRASES: &[&str] = &["hacking away!", "*typing furiously*", "almost got it..."];
const READING_PHRASES: &[&str] = &["ooh, found something!", "scanning...", "hmm, let me think..."];
const RUNNING_PHRASES: &[&str] = &["running it!", "test time!", "fingers crossed..."];
const WAITING_PHRASES: &[&str] = &["anyone there?", "waiting...", "hello?"];

/// Frame render rate: ~30fps
pub const FRAME_RATE: Duration = Duration::from_millis(33);
/// Simulation tick rate: 10Hz
pub const SIM_TICK: Duration = Duration::from_millis(100);
/// Splash screen display duration before transitioning to SplashFade
const SPLASH_DURATION: Duration = Duration::from_millis(750);
/// Duration for splash fade-out transition before Office state
const SPLASH_FADE_DURATION: Duration = Duration::from_millis(500);
/// Ticks a speech bubble remains visible (3.5 seconds at 10Hz)
pub const BUBBLE_TICKS: u8 = 35;
/// Ticks for fade-in/fade-out animation (~1 second at 10Hz)
pub const FADE_TICKS: f32 = 10.0;
/// Ticks for state-change flash effect (~0.3 seconds at 10Hz)
pub const FLASH_TICKS: u8 = 3;
/// Walking cadence: one grid cell every 3 simulation ticks.
pub const WALK_TICKS_PER_CELL: u8 = 3;
/// Stability window before rerouting an in-flight walk.
pub const REROUTE_STABILITY_TICKS: u8 = 4;
const DESK_SLOT_COUNT: usize = 8;

/// Ticks until agent dims to Idle (~60 seconds at 10Hz = 600 ticks)
pub const IDLE_TIMEOUT_TICKS: u32 = 600;
/// Ticks until agent is removed (~5 minutes at 10Hz = 3000 ticks)
pub const REMOVAL_TIMEOUT_TICKS: u32 = 3000;
/// Maximum agents in the office (8 desk slots) — default value for AppConfig
pub const MAX_AGENTS: usize = 8;

// ---------------------------------------------------------------------------
// CLI argument parsing
// ---------------------------------------------------------------------------

// ---------------------------------------------------------------------------
// FilterMode
// ---------------------------------------------------------------------------

/// Determines which agent sessions are shown in the office.
///
/// `Cwd(path)` — show only sessions whose canonical `cwd` matches `path`.
/// `All` — show sessions from all projects (v1.0 behavior; activated by `--all`).
#[derive(Debug, Clone)]
pub enum FilterMode {
    /// Filter to sessions whose cwd canonicalizes to this path.
    Cwd(std::path::PathBuf),
    /// Show all sessions regardless of cwd.
    All,
}

/// Validate that max_agents is in the range 1..=16 for the --max-agents flag.
fn parse_max_agents(s: &str) -> Result<usize, String> {
    let n: usize = s
        .parse()
        .map_err(|_| format!("'{s}' is not a valid integer"))?;
    if !(1..=16).contains(&n) {
        Err(format!(
            "{n} is not in range 1..=16 (office has 8 desks per row, max 16 total)"
        ))
    } else {
        Ok(n)
    }
}

#[derive(Parser, Debug)]
#[command(
    name = "office-minions",
    version,
    about = "Watch your Claude Code agents work in a charming ASCII pixel-art office"
)]
pub struct CliArgs {
    /// Directory to watch for Claude Code JSONL files (default: ~/.claude/projects)
    #[arg(long, value_name = "PATH")]
    pub watch_dir: Option<PathBuf>,

    /// Skip splash screen and start directly in office view
    #[arg(long)]
    pub no_splash: bool,

    /// Maximum number of agents to display (1-16)
    #[arg(long, default_value_t = 8, value_parser = parse_max_agents)]
    pub max_agents: usize,

    /// Show demo agents (for screenshots and demos; works in release builds)
    #[arg(long)]
    pub debug: bool,

    /// Show agents from all projects (overrides default CWD filtering)
    #[arg(long, conflicts_with = "project_dir")]
    pub all: bool,

    /// Show agents from this project directory only (default: current directory)
    #[arg(long, value_name = "PATH", conflicts_with = "all")]
    pub project_dir: Option<PathBuf>,
}

// ---------------------------------------------------------------------------
// AppConfig: runtime configuration passed to App::new()
// ---------------------------------------------------------------------------

/// Runtime configuration for the application.
///
/// Constructed from parsed CLI arguments in main() and passed to `App::new()`.
/// Separates argument parsing (clap) from application construction (App).
#[derive(Debug, Clone)]
pub struct AppConfig {
    /// Override the directory to watch for JSONL files.
    /// When None, defaults to `~/.claude/projects/`.
    pub watch_dir: Option<PathBuf>,
    /// If true, skip the splash screen and start directly in `AppState::Office`.
    pub no_splash: bool,
    /// Maximum number of agents to display (1-16). Enforced in handle_fs_event.
    pub max_agents: usize,
    /// If true, load demo agents instead of starting the real filesystem watcher.
    /// Replaces the old `#[cfg(debug_assertions)]` gate — works in release builds.
    pub debug: bool,
    /// Which sessions to show: filtered by cwd (default) or all projects.
    pub filter_mode: FilterMode,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            watch_dir: None,
            no_splash: false,
            max_agents: MAX_AGENTS,
            debug: false,
            filter_mode: FilterMode::Cwd(
                std::env::current_dir().unwrap_or_else(|_| PathBuf::from(".")),
            ),
        }
    }
}

// ---------------------------------------------------------------------------
// AppState
// ---------------------------------------------------------------------------

/// The visual state of the application
#[derive(Debug)]
pub enum AppState {
    /// Splash screen showing the "Office Minions" logo
    Splash { started: Instant },
    /// Splash fading out before transitioning to Office
    SplashFade { started: Instant },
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
/// `status` is the coarse visual state (used by tinting/status_style).
/// `activity` is the finer state that selects which pose sprite to display.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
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

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WalkState {
    pub target: AnchorTarget,
    pub path: Vec<GridPos>,
    pub next_idx: usize,
    pub ticks_until_step: u8,
    pub frame: usize,
    pub pending_target: Option<AnchorTarget>,
    pub pending_ticks: u8,
}

/// Runtime state for a single Claude Code agent being monitored
#[derive(Debug, Clone)]
pub struct AgentState {
    /// The project directory name (used as the display label)
    pub project_name: String,
    /// Coarse visual status — must stay in sync with activity.to_status()
    pub status: AgentStatus,
    /// Persona sprite index (0-39), assigned from the shuffled session pools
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
    /// Path to the JSONL file for this agent session (None for debug demo agents)
    pub jsonl_path: Option<PathBuf>,
    /// Ticks since last JSONL activity (for inactivity timeout)
    pub idle_ticks: u32,
    /// Whether this agent was discovered from a subagent JSONL
    pub is_subagent: bool,
    /// Mock event tick counter for debug demo agents.
    /// Unconditionally present (not #[cfg(debug_assertions)]) so --debug works in release builds.
    pub mock_tick: u16,
    /// Fade progress: 0.0 = just spawned (invisible), 1.0 = fully visible
    pub fade_progress: f32,
    /// Whether this agent is fading out (session ended, counting down to removal)
    pub fading_out: bool,
    /// Ticks remaining for state-change flash effect (0 = no flash)
    pub flash_ticks: u8,
    /// Stable desk identity independent of Vec ordering.
    pub desk_slot: usize,
    /// Current office-local foot anchor for walking/rendering.
    pub walk_anchor: GridPos,
    /// Sticky preferred activity pad for working trips.
    pub preferred_activity_pad: usize,
    /// Active walk state while the agent is moving.
    pub walk: Option<WalkState>,
}

fn preferred_activity_pad_for_desk(desk_slot: usize) -> usize {
    let desk = desk_anchor(desk_slot);
    activity_pads()
        .iter()
        .enumerate()
        .min_by_key(|(idx, pad)| (manhattan_distance(desk, **pad), *idx))
        .map(|(idx, _)| idx)
        .unwrap_or(0)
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
            jsonl_path: None,
            idle_ticks: 0,
            is_subagent: false,
            mock_tick: 0,
            fade_progress: 0.0,
            fading_out: false,
            flash_ticks: 0,
            desk_slot: 0,
            walk_anchor: desk_anchor(0),
            preferred_activity_pad: preferred_activity_pad_for_desk(0),
            walk: None,
        }
    }

    /// Construct an AgentState from a discovered JSONL session.
    ///
    /// - If `info.is_subagent`, the project_name is prefixed with "sub:"
    /// - If `suffix` is Some(N), "#N" is appended to the name (dedup for same project)
    /// - persona is derived from the base project_name (before suffix) for consistency
    pub fn from_session(info: &SessionInfo, suffix: Option<usize>) -> AgentState {
        let base_name = info.project_name.clone();
        let persona = Self::persona_from_name(&base_name);
        let blink_offset = Self::blink_offset_from_name(&base_name);

        let project_name = {
            let mut n = if info.is_subagent {
                format!("sub:{base_name}")
            } else {
                base_name.clone()
            };
            if let Some(s) = suffix {
                n.push_str(&format!("#{s}"));
            }
            n
        };

        AgentState {
            project_name,
            status: AgentStatus::Idle,
            persona,
            activity: ToolActivity::Idle,
            bubble_text: None,
            bubble_ticks: 0,
            blink_offset,
            is_blinking: false,
            jsonl_path: Some(info.jsonl_path.clone()),
            idle_ticks: 0,
            is_subagent: info.is_subagent,
            mock_tick: 0,
            fade_progress: 0.0,
            fading_out: false,
            flash_ticks: 0,
            desk_slot: 0,
            walk_anchor: desk_anchor(0),
            preferred_activity_pad: preferred_activity_pad_for_desk(0),
            walk: None,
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

/// Select a playful phrase for a speech bubble based on activity, persona, and tick.
///
/// Returns `None` for `ToolActivity::Idle` (no bubble when idle).
/// Phrase selection varies by `(persona + tick as usize) % phrases.len()` for variety.
pub fn select_phrase(activity: &ToolActivity, persona: usize, tick: u8) -> Option<String> {
    let phrases: &[&str] = match activity {
        ToolActivity::Idle => return None,
        ToolActivity::Coding => CODING_PHRASES,
        ToolActivity::Reading => READING_PHRASES,
        ToolActivity::Running => RUNNING_PHRASES,
        ToolActivity::Waiting => WAITING_PHRASES,
    };
    let idx = (persona + tick as usize) % phrases.len();
    Some(phrases[idx].to_string())
}

// ---------------------------------------------------------------------------
// Persona pool shuffle
// ---------------------------------------------------------------------------

/// Create a shuffled pool of persona indices using Fisher-Yates with a seeded LCG.
///
/// Returns a Vec of `pool_size` elements containing each index 0..pool_size exactly once,
/// in a randomized order determined by `seed`.
pub fn shuffle_pool(seed: u64, pool_size: usize) -> Vec<usize> {
    let mut pool: Vec<usize> = (0..pool_size).collect();
    let mut rng = seed;
    for i in (1..pool_size).rev() {
        // LCG step: Knuth multiplicative hash
        rng = rng
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        let j = (rng >> 33) as usize % (i + 1);
        pool.swap(i, j);
    }
    pool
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
    /// Filesystem watcher guard — kept alive to maintain watching
    pub _watcher: Option<watcher::WatcherGuard>,
    /// Receiver for filtered .jsonl file change paths
    pub fs_rx: Option<std::sync::mpsc::Receiver<PathBuf>>,
    /// Byte offsets for incremental JSONL reading
    pub file_offsets: HashMap<PathBuf, u64>,
    /// Project name occurrence counter for suffix assignment
    pub name_counts: HashMap<String, usize>,
    /// Runtime configuration (watch_dir, max_agents, no_splash, debug flags)
    pub config: AppConfig,
    /// Shuffled pool of persona indices for this session (no duplicates within a cycle)
    pub persona_pool: Vec<usize>,
    /// Next index into persona_pool to assign
    pub next_persona_idx: usize,
    /// Easter egg persona indices (indices >= TOTAL_PERSONA_COUNT).
    /// Currently empty — plan 03 will populate this list.
    pub easter_egg_pool: Vec<usize>,
    /// Seeded LCG state for Easter egg probability rolls
    rng_state: u64,
}

impl Default for App {
    fn default() -> Self {
        App::new(AppConfig::default())
    }
}

impl App {
    /// Create an App with the given runtime configuration.
    ///
    /// - If `config.debug` is true: create demo agents (no real watcher started).
    /// - Otherwise: compute watch_dir from config (or HOME default), scan JSONL sessions,
    ///   start filesystem watcher.
    /// - If `config.no_splash` is true: start in `AppState::Office` instead of `AppState::Splash`.
    pub fn new(config: AppConfig) -> Self {
        // Build session seed from wall clock time for randomness.
        // In debug mode, use a fixed seed 42 for deterministic demo behaviour.
        let session_seed: u64 = if config.debug {
            42
        } else {
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap_or_default()
                .as_secs()
        };

        // Initialise the shuffled persona pool for this session
        let persona_pool = shuffle_pool(session_seed, REGULAR_PERSONA_COUNT);
        let mut next_persona_idx: usize = 0;
        let mut rng_state: u64 = session_seed;
        let easter_egg_seed = session_seed ^ 0xA11C_E55E_ED5E_ED55;

        /// Inline helper: draw the next persona index from pool / Easter egg pool.
        /// Mirrors App::next_persona() but operates on raw fields before App is constructed.
        fn draw_persona(
            rng_state: &mut u64,
            persona_pool: &[usize],
            next_persona_idx: &mut usize,
            easter_egg_pool: &mut Vec<usize>,
        ) -> usize {
            *rng_state = rng_state
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            let roll = (*rng_state >> 56) as u8;
            if roll < 13 && !easter_egg_pool.is_empty() {
                return easter_egg_pool.remove(0);
            }
            let idx = persona_pool[*next_persona_idx % persona_pool.len()];
            *next_persona_idx += 1;
            idx
        }

        let mut easter_egg_pool: Vec<usize> = shuffle_pool(easter_egg_seed, EASTER_EGG_COUNT)
            .into_iter()
            .map(|idx| idx + REGULAR_PERSONA_COUNT)
            .collect();

        let (agents, watcher_guard, fs_rx, file_offsets, name_counts) = if config.debug {
            // Debug mode: create demo agents with staggered mock_tick offsets
            let mut v = vec![
                AgentState::new("vibe-agent".to_string(), AgentStatus::Idle),
                AgentState::new("pixel-art".to_string(), AgentStatus::Working),
                AgentState::new("code-review".to_string(), AgentStatus::Waiting),
            ];
            // Assign personas from shuffled pool
            v[0].persona = draw_persona(&mut rng_state, &persona_pool, &mut next_persona_idx, &mut easter_egg_pool);
            v[1].persona = draw_persona(&mut rng_state, &persona_pool, &mut next_persona_idx, &mut easter_egg_pool);
            v[2].persona = draw_persona(&mut rng_state, &persona_pool, &mut next_persona_idx, &mut easter_egg_pool);
            for (slot, agent) in v.iter_mut().enumerate() {
                Self::assign_agent_layout(agent, slot);
            }
            // Stagger mock_tick offsets so agents don't all change state simultaneously
            v[0].mock_tick = 0;
            v[1].mock_tick = 37; // ~1/3 of 110-tick cycle
            v[2].mock_tick = 73; // ~2/3 of 110-tick cycle
            (v, None, None, HashMap::new(), HashMap::new())
        } else {
            // Release / non-debug mode: use real JSONL scanning and filesystem watcher
            let watch_dir = config.watch_dir.clone().unwrap_or_else(|| {
                let home = std::env::var("HOME").unwrap_or_default();
                PathBuf::from(home).join(".claude").join("projects")
            });

            // Startup scan: find sessions active in the last 5 minutes, filtered by mode
            let sessions = jsonl::scan_claude_projects(
                &watch_dir,
                Duration::from_secs(300),
                &config.filter_mode,
            );

            // Build agents with dedup suffixes
            let mut name_counts: HashMap<String, usize> = HashMap::new();
            let mut agents = Vec::new();
            for info in &sessions {
                let count = name_counts.entry(info.project_name.clone()).or_insert(0);
                *count += 1;
                let suffix = if *count > 1 { Some(*count) } else { None };
                let mut agent = AgentState::from_session(info, suffix);
                // Override hash-based persona with pool-drawn persona
                agent.persona = draw_persona(&mut rng_state, &persona_pool, &mut next_persona_idx, &mut easter_egg_pool);
                Self::assign_agent_layout(&mut agent, agents.len());
                agents.push(agent);
            }

            // Truncate to max_agents
            agents.truncate(config.max_agents);

            // Read initial state from each JSONL (find last tool event)
            let mut file_offsets: HashMap<PathBuf, u64> = HashMap::new();
            for agent in &mut agents {
                if let Some(path) = &agent.jsonl_path.clone() {
                    if let Ok(lines) = jsonl::read_new_lines(path, &mut file_offsets) {
                        // Process lines to find last tool event (scan in reverse)
                        for line in lines.iter().rev() {
                            if let Some((activity, bubble)) = jsonl::parse_tool_event(line) {
                                agent.activity = activity;
                                agent.status = activity.to_status();
                                agent.bubble_text = Some(bubble);
                                agent.bubble_ticks = BUBBLE_TICKS;
                                break;
                            }
                        }
                    }
                }
            }

            // Start watcher — silent fallback if it fails (no live updates)
            let (watcher_guard, rx) = match watcher::spawn_watcher(&watch_dir) {
                Ok((g, r)) => (Some(g), Some(r)),
                Err(_) => (None, None),
            };

            (agents, watcher_guard, rx, file_offsets, name_counts)
        };

        let initial_state = if config.no_splash {
            AppState::Office
        } else {
            AppState::Splash {
                started: Instant::now(),
            }
        };

        Self {
            state: initial_state,
            should_quit: false,
            agents,
            tick_counter: 0,
            _watcher: watcher_guard,
            fs_rx,
            file_offsets,
            name_counts,
            config,
            persona_pool,
            next_persona_idx,
            easter_egg_pool,
            rng_state,
        }
    }

    /// Create an App with a specific splash start time (for testing).
    pub fn with_splash_start(started: Instant) -> Self {
        Self {
            state: AppState::Splash { started },
            should_quit: false,
            agents: Vec::new(),
            tick_counter: 0,
            _watcher: None,
            fs_rx: None,
            file_offsets: HashMap::new(),
            name_counts: HashMap::new(),
            config: AppConfig::default(),
            persona_pool: shuffle_pool(42, REGULAR_PERSONA_COUNT),
            next_persona_idx: 0,
            easter_egg_pool: shuffle_pool(42 ^ 0xA11C_E55E_ED5E_ED55, EASTER_EGG_COUNT)
                .into_iter()
                .map(|idx| idx + REGULAR_PERSONA_COUNT)
                .collect(),
            rng_state: 42,
        }
    }

    /// Draw the next persona index from the shuffled pool.
    ///
    /// Rolls a low-probability Easter egg check first. If Easter eggs are available
    /// and the roll succeeds, returns an Easter egg index instead.
    /// Otherwise cycles through the shuffled persona pool (wrapping around when exhausted).
    pub fn next_persona(&mut self) -> usize {
        // LCG step for Easter egg roll
        self.rng_state = self
            .rng_state
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        let roll = (self.rng_state >> 56) as u8; // top 8 bits, 0-255

        // ~5% chance: roll < 13 (13/256 ≈ 5.1%)
        if roll < 13 && !self.easter_egg_pool.is_empty() {
            return self.easter_egg_pool.remove(0);
        }

        // Normal pool draw
        let idx = self.persona_pool[self.next_persona_idx % self.persona_pool.len()];
        self.next_persona_idx += 1;
        idx
    }

    fn assign_agent_layout(agent: &mut AgentState, desk_slot: usize) {
        agent.desk_slot = desk_slot.min(DESK_SLOT_COUNT.saturating_sub(1));
        agent.walk_anchor = desk_anchor(agent.desk_slot);
        agent.preferred_activity_pad = preferred_activity_pad_for_desk(agent.desk_slot);
        agent.walk = None;
    }

    fn allocate_desk_slot(&self) -> usize {
        let mut occupied = [false; DESK_SLOT_COUNT];
        for agent in &self.agents {
            if agent.desk_slot < DESK_SLOT_COUNT {
                occupied[agent.desk_slot] = true;
            }
        }
        occupied
            .iter()
            .position(|used| !used)
            .unwrap_or(self.agents.len() % DESK_SLOT_COUNT)
    }

    fn current_target(agent: &AgentState) -> AnchorTarget {
        if let Some(walk) = &agent.walk {
            return walk.target;
        }
        if let Some(idx) = activity_pads()
            .iter()
            .position(|pad| *pad == agent.walk_anchor)
        {
            AnchorTarget::ActivityPad(idx)
        } else {
            AnchorTarget::Desk
        }
    }

    fn target_anchor(agent: &AgentState, target: AnchorTarget) -> GridPos {
        match target {
            AnchorTarget::Desk => desk_anchor(agent.desk_slot),
            AnchorTarget::ActivityPad(idx) => activity_pads()[idx.min(activity_pads().len() - 1)],
        }
    }

    fn reserved_activity_pad(agent: &AgentState) -> Option<usize> {
        match Self::current_target(agent) {
            AnchorTarget::ActivityPad(idx) => Some(idx),
            AnchorTarget::Desk => None,
        }
    }

    fn desired_target_for_agent(&self, agent_idx: usize) -> Option<AnchorTarget> {
        let agent = &self.agents[agent_idx];
        match agent.activity {
            ToolActivity::Idle | ToolActivity::Waiting => Some(AnchorTarget::Desk),
            ToolActivity::Reading | ToolActivity::Coding | ToolActivity::Running => {
                let pads = activity_pads();
                let mut occupied = [false; 6];
                for (idx, other) in self.agents.iter().enumerate() {
                    if idx == agent_idx || other.fading_out {
                        continue;
                    }
                    if let Some(pad_idx) = Self::reserved_activity_pad(other) {
                        occupied[pad_idx] = true;
                    }
                }

                if let Some(existing_idx) = Self::reserved_activity_pad(agent) {
                    if !occupied[existing_idx] {
                        return Some(AnchorTarget::ActivityPad(existing_idx));
                    }
                }

                if !occupied[agent.preferred_activity_pad] {
                    return Some(AnchorTarget::ActivityPad(agent.preferred_activity_pad));
                }

                let mut free_pads: Vec<usize> = occupied
                    .iter()
                    .enumerate()
                    .filter_map(|(idx, used)| (!used).then_some(idx))
                    .collect();

                free_pads.sort_by_key(|idx| {
                    (
                        manhattan_distance(agent.walk_anchor, pads[*idx]),
                        *idx,
                    )
                });

                free_pads
                    .first()
                    .copied()
                    .map(AnchorTarget::ActivityPad)
            }
        }
    }

    fn plan_route(map: &OfficeMap, start: GridPos, goal: GridPos) -> Option<Vec<GridPos>> {
        astar(
            &start,
            |pos| map.neighbors(*pos),
            |pos| manhattan_distance(*pos, goal),
            |pos| *pos == goal,
        )
        .map(|(path, _)| path)
    }

    fn apply_desired_target(
        &mut self,
        agent_idx: usize,
        desired_target: Option<AnchorTarget>,
        map: &OfficeMap,
    ) {
        let Some(desired_target) = desired_target else {
            return;
        };

        let current_target = Self::current_target(&self.agents[agent_idx]);
        let goal = Self::target_anchor(&self.agents[agent_idx], desired_target);

        if let Some(walk) = &mut self.agents[agent_idx].walk {
            if desired_target == walk.target {
                walk.pending_target = None;
                walk.pending_ticks = 0;
            } else if walk.pending_target == Some(desired_target) {
                walk.pending_ticks = walk.pending_ticks.saturating_add(1);
            } else {
                walk.pending_target = Some(desired_target);
                walk.pending_ticks = 1;
            }
            return;
        }

        if desired_target == current_target || self.agents[agent_idx].walk_anchor == goal {
            return;
        }

        if let Some(path) = Self::plan_route(map, self.agents[agent_idx].walk_anchor, goal) {
            if path.len() > 1 {
                self.agents[agent_idx].walk = Some(WalkState {
                    target: desired_target,
                    path,
                    next_idx: 1,
                    ticks_until_step: WALK_TICKS_PER_CELL,
                    frame: 0,
                    pending_target: None,
                    pending_ticks: 0,
                });
            } else {
                self.agents[agent_idx].walk_anchor = goal;
            }
        }
    }

    fn sync_walking_targets(&mut self) {
        let map = OfficeMap::from_layout();
        let desired_targets: Vec<Option<AnchorTarget>> = (0..self.agents.len())
            .map(|idx| self.desired_target_for_agent(idx))
            .collect();

        for (idx, desired_target) in desired_targets.into_iter().enumerate() {
            self.apply_desired_target(idx, desired_target, &map);
        }
    }

    fn reroute_walk_if_ready(&mut self, agent_idx: usize, map: &OfficeMap) {
        let Some((desired_target, start)) = self.agents[agent_idx]
            .walk
            .as_ref()
            .and_then(|walk| {
                (walk.pending_ticks >= REROUTE_STABILITY_TICKS
                    && walk.ticks_until_step == WALK_TICKS_PER_CELL)
                    .then_some((walk.pending_target?, self.agents[agent_idx].walk_anchor))
            })
        else {
            return;
        };

        let goal = Self::target_anchor(&self.agents[agent_idx], desired_target);
        if let Some(path) = Self::plan_route(map, start, goal) {
            if path.len() > 1 {
                if let Some(walk) = &mut self.agents[agent_idx].walk {
                    walk.target = desired_target;
                    walk.path = path;
                    walk.next_idx = 1;
                    walk.ticks_until_step = WALK_TICKS_PER_CELL;
                    walk.frame = 0;
                    walk.pending_target = None;
                    walk.pending_ticks = 0;
                }
            } else {
                self.agents[agent_idx].walk_anchor = goal;
                self.agents[agent_idx].walk = None;
            }
        }
    }

    fn advance_walking(&mut self) {
        let map = OfficeMap::from_layout();
        for idx in 0..self.agents.len() {
            self.reroute_walk_if_ready(idx, &map);

            let mut completed = false;
            let agent = &mut self.agents[idx];
            if let Some(walk) = &mut agent.walk {
                walk.ticks_until_step = walk.ticks_until_step.saturating_sub(1);
                if walk.ticks_until_step == 0 {
                    if let Some(next_anchor) = walk.path.get(walk.next_idx).copied() {
                        agent.walk_anchor = next_anchor;
                        walk.next_idx += 1;
                        walk.frame = (walk.frame + 1) % 2;
                    }

                    if walk.next_idx >= walk.path.len() {
                        completed = true;
                    } else {
                        walk.ticks_until_step = WALK_TICKS_PER_CELL;
                    }
                }
            }

            if completed {
                agent.walk = None;
            }
        }
    }

    /// Handle a filesystem event for a changed JSONL file.
    ///
    /// If the path matches an existing agent's `jsonl_path`, reads new lines and
    /// updates the agent's activity with the latest tool event.
    ///
    /// If the path is unknown, creates a new agent. If the office is full
    /// (config.max_agents), the longest-idle agent is evicted first.
    pub fn handle_fs_event(&mut self, path: PathBuf) {
        // Read new lines from the changed file
        let lines = match jsonl::read_new_lines(&path, &mut self.file_offsets) {
            Ok(l) => l,
            Err(_) => return,
        };

        // Find existing agent for this path
        let agent_idx = self
            .agents
            .iter()
            .position(|a| a.jsonl_path.as_deref() == Some(path.as_path()));

        if let Some(idx) = agent_idx {
            // Update existing agent with latest tool event
            for line in lines.iter().rev() {
                if let Some((activity, bubble)) = jsonl::parse_tool_event(line) {
                    let agent = &mut self.agents[idx];
                    if activity != agent.activity {
                        agent.activity = activity;
                        agent.status = activity.to_status();
                        agent.flash_ticks = FLASH_TICKS; // trigger visual flash on state change
                    }
                    agent.bubble_text = Some(bubble);
                    agent.bubble_ticks = BUBBLE_TICKS;
                    agent.idle_ticks = 0; // Reset inactivity counter
                    break;
                }
            }
            self.sync_walking_targets();
        } else {
            // New agent discovered — extract raw cwd and project name from JSONL
            let raw_cwd: Option<PathBuf> = lines
                .iter()
                .filter_map(|l| serde_json::from_str::<serde_json::Value>(l).ok())
                .find_map(|v| v["cwd"].as_str().map(PathBuf::from));

            // Filter guard: reject new agents whose cwd does not match the active filter
            if let FilterMode::Cwd(filter_path) = &self.config.filter_mode {
                let matches = raw_cwd
                    .as_ref()
                    .and_then(|p| std::fs::canonicalize(p).ok())
                    .map(|canonical| &canonical == filter_path)
                    .unwrap_or(false);
                if !matches {
                    return;
                }
            }

            let project_name = raw_cwd
                .as_ref()
                .and_then(|p| p.to_str())
                .map(jsonl::project_name_from_cwd)
                .unwrap_or_else(|| "unknown".to_string());

            let is_subagent = jsonl::is_subagent_path(&path);

            // Handle desk overflow: evict longest-idle agent if at capacity
            if self.agents.len() >= self.config.max_agents {
                if let Some(evict_idx) = self
                    .agents
                    .iter()
                    .enumerate()
                    .max_by_key(|(_, a)| a.idle_ticks)
                    .map(|(i, _)| i)
                {
                    self.agents.remove(evict_idx);
                }
            }

            // Build name with dedup suffix
            let count = self
                .name_counts
                .entry(project_name.clone())
                .or_insert(0);
            *count += 1;
            let suffix = if *count > 1 { Some(*count) } else { None };

            let info = SessionInfo {
                jsonl_path: path.clone(),
                project_name,
                cwd: raw_cwd.clone(),
                is_subagent,
                last_modified: std::time::SystemTime::now(),
            };
            let mut agent = AgentState::from_session(&info, suffix);
            // Override hash-based persona with pool-drawn persona
            agent.persona = self.next_persona();
            Self::assign_agent_layout(&mut agent, self.allocate_desk_slot());

            // Set initial state from the lines just read
            for line in lines.iter().rev() {
                if let Some((activity, bubble)) = jsonl::parse_tool_event(line) {
                    agent.activity = activity;
                    agent.status = activity.to_status();
                    agent.bubble_text = Some(bubble);
                    agent.bubble_ticks = BUBBLE_TICKS;
                    break;
                }
            }

            self.agents.push(agent);
            self.sync_walking_targets();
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

    /// Advance mock events for each agent (runtime debug mode).
    ///
    /// Increments each agent's mock_tick and computes the new activity
    /// based on the tick modulo a 110-tick cycle. On activity change:
    ///   - Updates activity and status fields
    ///   - Sets bubble_text and bubble_ticks from phrase selection
    ///   - Clears bubble immediately on Idle transition
    ///
    /// Note: Previously gated by #[cfg(debug_assertions)]; now uses runtime
    /// self.config.debug so --debug works in release builds too.
    fn advance_mock_events(&mut self) {
        for agent in &mut self.agents {
            // Only advance mock events for debug demo agents (no jsonl_path).
            // JSONL-tracked agents get their activity from real filesystem events.
            if agent.jsonl_path.is_some() {
                continue;
            }
            agent.mock_tick = agent.mock_tick.wrapping_add(1);
            let new_activity = match agent.mock_tick % 110 {
                0..=19 => ToolActivity::Idle,
                20..=34 => ToolActivity::Reading,
                35..=59 => ToolActivity::Coding,
                60..=69 => ToolActivity::Running,
                70..=89 => ToolActivity::Waiting,
                90..=109 => ToolActivity::Coding,
                _ => ToolActivity::Idle,
            };
            if new_activity != agent.activity {
                agent.activity = new_activity;
                agent.status = new_activity.to_status();
                if let Some(phrase) =
                    select_phrase(&new_activity, agent.persona, self.tick_counter)
                {
                    agent.bubble_text = Some(phrase);
                    agent.bubble_ticks = BUBBLE_TICKS;
                }
                // When transitioning to Idle, no bubble (select_phrase returns None)
                // but we still clear any existing bubble
                if new_activity == ToolActivity::Idle {
                    agent.bubble_text = None;
                    agent.bubble_ticks = 0;
                }
            }
        }
    }

    /// Advance simulation state by one tick.
    ///
    /// 1. Transitions Splash -> SplashFade after SPLASH_DURATION.
    /// 2. Transitions SplashFade -> Office after SPLASH_FADE_DURATION.
    /// 3. During Office state:
    ///    a. Drains filesystem watcher events and calls handle_fs_event for each.
    ///    b. Increments idle_ticks for JSONL-tracked agents; dims to Idle at threshold.
    ///    c. Marks agents silent for REMOVAL_TIMEOUT_TICKS as fading_out.
    ///    d. Advances blink cycle and bubble timers for all agents.
    ///    e. Advances fade-in/fade-out progress and flash timer for all agents.
    ///    f. Removes agents that have fully faded out (fading_out && fade_progress == 0.0).
    ///    g. If config.debug, advances mock events (runtime flag, works in release too).
    pub fn tick(&mut self) {
        if let AppState::Splash { started } = &self.state {
            if started.elapsed() >= SPLASH_DURATION {
                self.state = AppState::SplashFade {
                    started: std::time::Instant::now(),
                };
            }
        }

        if let AppState::SplashFade { started } = &self.state {
            if started.elapsed() >= SPLASH_FADE_DURATION {
                self.state = AppState::Office;
            }
        }

        // Blink cycle, bubble timers, and live-update logic: Office state only
        if let AppState::Office = &self.state {
            // Drain filesystem watcher events
            // Collect paths first to avoid holding a borrow on self
            let changed_paths: Vec<PathBuf> = if let Some(rx) = &self.fs_rx {
                let mut paths = Vec::new();
                while let Ok(path) = rx.try_recv() {
                    paths.push(path);
                }
                // Deduplicate: watcher may fire multiple events for the same file
                paths.sort();
                paths.dedup();
                paths
            } else {
                Vec::new()
            };

            for path in changed_paths {
                self.handle_fs_event(path);
            }

            // Inactivity timeout management (JSONL-tracked agents only)
            for agent in &mut self.agents {
                if agent.jsonl_path.is_some() {
                    agent.idle_ticks = agent.idle_ticks.saturating_add(1);
                    // Dim to Idle after IDLE_TIMEOUT_TICKS
                    if agent.idle_ticks >= IDLE_TIMEOUT_TICKS
                        && agent.activity != ToolActivity::Idle
                    {
                        agent.activity = ToolActivity::Idle;
                        agent.status = AgentStatus::Idle;
                        agent.bubble_text = None;
                        agent.bubble_ticks = 0;
                    }
                }
            }

            // Mark agents that have been silent for REMOVAL_TIMEOUT_TICKS as fading out.
            // Agents without jsonl_path are debug demo agents — never removed.
            for agent in &mut self.agents {
                if agent.jsonl_path.is_some()
                    && agent.idle_ticks >= REMOVAL_TIMEOUT_TICKS
                    && !agent.fading_out
                {
                    agent.fading_out = true;
                    agent.walk = None;
                }
            }

            self.sync_walking_targets();
            self.advance_walking();

            // Bubble timer countdown and blink cycle
            for agent in &mut self.agents {
                // Bubble timer countdown
                if agent.bubble_ticks > 0 {
                    agent.bubble_ticks -= 1;
                    if agent.bubble_ticks == 0 {
                        agent.bubble_text = None;
                    }
                }
                // Blink for 1 tick every ~40 ticks (4 seconds at 10Hz)
                if agent.walk.is_some() {
                    agent.is_blinking = false;
                } else {
                    let blink_phase = self.tick_counter.wrapping_add(agent.blink_offset);
                    agent.is_blinking = blink_phase % 40 == 0;
                }
            }
            self.tick_counter = self.tick_counter.wrapping_add(1);

            // Fade animation and flash timer
            for agent in &mut self.agents {
                if !agent.fading_out && agent.fade_progress < 1.0 {
                    agent.fade_progress = (agent.fade_progress + 1.0 / FADE_TICKS).min(1.0);
                }
                if agent.fading_out {
                    agent.fade_progress = (agent.fade_progress - 1.0 / FADE_TICKS).max(0.0);
                }
                // Flash timer countdown
                if agent.flash_ticks > 0 {
                    agent.flash_ticks -= 1;
                }
            }
            // Remove fully faded-out agents
            self.agents
                .retain(|a| !(a.fading_out && a.fade_progress <= 0.0));

            if self.config.debug {
                self.advance_mock_events();
                self.sync_walking_targets();
            }

        }
    }
}

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    /// Verify that shuffle_pool contains all expected indices with no duplicates.
    #[test]
    fn test_shuffle_pool_no_duplicates() {
        let pool_size = 30;
        let pool = shuffle_pool(42, pool_size);
        assert_eq!(pool.len(), pool_size, "Pool should have exactly {pool_size} elements");

        // All indices 0..pool_size must be present exactly once
        let mut sorted = pool.clone();
        sorted.sort();
        let expected: Vec<usize> = (0..pool_size).collect();
        assert_eq!(sorted, expected, "Pool should contain all indices 0..{pool_size} exactly once");
    }

    /// Verify that shuffle_pool is deterministic for the same seed.
    #[test]
    fn test_shuffle_pool_deterministic() {
        let seed = 12345u64;
        let pool1 = shuffle_pool(seed, 10);
        let pool2 = shuffle_pool(seed, 10);
        assert_eq!(pool1, pool2, "Same seed should produce identical shuffle order");
    }

    /// Verify that different seeds produce different orders (with high probability).
    #[test]
    fn test_shuffle_pool_different_seeds() {
        let pool_a = shuffle_pool(1, 10);
        let pool_b = shuffle_pool(999, 10);
        // With a pool of 10, the probability of collision is 1/10! ≈ negligible
        assert_ne!(pool_a, pool_b, "Different seeds should produce different shuffle orders");
    }

    /// Verify that the regular-persona pool contains all expected indices.
    #[test]
    fn test_persona_pool_covers_all_personas() {
        let pool = shuffle_pool(42, REGULAR_PERSONA_COUNT);
        assert_eq!(pool.len(), REGULAR_PERSONA_COUNT);
        let mut sorted = pool.clone();
        sorted.sort();
        let expected: Vec<usize> = (0..REGULAR_PERSONA_COUNT).collect();
        assert_eq!(sorted, expected, "Persona pool should cover all regular persona indices");
    }

    /// Verify that the Easter egg pool contains only reserved indices in shuffled order.
    #[test]
    fn test_easter_egg_pool_bounds() {
        let app = App::with_splash_start(std::time::Instant::now());
        for &idx in &app.persona_pool {
            assert!(
                idx < REGULAR_PERSONA_COUNT,
                "Normal persona pool index {idx} should be < REGULAR_PERSONA_COUNT ({REGULAR_PERSONA_COUNT})"
            );
        }
        assert_eq!(app.easter_egg_pool.len(), EASTER_EGG_COUNT);
        let mut sorted = app.easter_egg_pool.clone();
        sorted.sort();
        let expected: Vec<usize> =
            (REGULAR_PERSONA_COUNT..crate::render::sprites::TOTAL_PERSONA_COUNT).collect();
        assert_eq!(
            sorted, expected,
            "Easter egg pool should contain every reserved Easter egg index exactly once"
        );
    }

    /// Verify that AgentState::new() and from_session() fallback to persona_from_name
    /// (used when App context is unavailable, e.g. standalone tests).
    #[test]
    fn test_agent_state_fallback_persona() {
        let agent = AgentState::new("test-project".to_string(), AgentStatus::Idle);
        // Should be deterministic from name
        let expected = AgentState::persona_from_name("test-project");
        assert_eq!(agent.persona, expected, "AgentState::new() should use persona_from_name as fallback");
    }
}
