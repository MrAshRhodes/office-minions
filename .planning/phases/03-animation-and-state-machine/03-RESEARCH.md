# Phase 3: Animation and State Machine - Research

**Researched:** 2026-03-12
**Domain:** Rust enum FSM, ratatui direct buffer rendering, tick-based timer management
**Confidence:** HIGH

---

<user_constraints>
## User Constraints (from CONTEXT.md)

### Locked Decisions

**Pose Design**
- Eyes + arms change per state; head/hair/accessories stay fixed per persona
- 3 distinct poses per persona: Idle (arms relaxed, sleepy `--` eyes), Working (hands on keyboard, focused `··` eyes), Waiting (hand on chin, open `oo` eyes)
- Error reuses the Working pose body with `XX` eyes + red tint (not a separate pose)
- Shared body template across all 6 personas — only head/hair/accessories differ between personas, arm/body positions are the same for a given state
- Subtle idle blink animation: eyes close briefly every ~4 seconds (using 10Hz sim tick)
- Blink timing offset per agent (random start offset) so agents don't blink in sync

**Speech Bubble Style**
- Bubbles appear above the agent sprite with a tail pointer (▼) pointing down
- Box-drawing border characters (┌─┐│└┘) for the bubble frame
- Staggered timing when multiple agents change state simultaneously — delay second bubble by ~1 second to avoid visual overlap
- Speech bubble appears instantly (no typing animation) on state change
- Speech bubble disappears instantly after 3-4 seconds (no fade)
- When a new state change arrives while a bubble is showing, replace immediately with fresh timer

**Activity Text**
- Playful, in-character first-person tone — agents "talk" with personality
- Multiple random variants per tool type (2-3 phrases each) for variety
- Examples: "hacking away!", "hmm, let me think...", "*typing furiously*", "ooh, found something!", "anyone there?"
- Tool-type mapping for Phase 4 JSONL integration: Read → reading phrases, Edit/Write → coding phrases, Bash → running phrases, etc.

**Mock Event System**
- Debug-default behavior: `#[cfg(debug_assertions)]` auto-cycles agents through mock events on launch
- Mock events cycle through realistic tool sequences: Idle → Read → Edit → Bash → Waiting → Edit → Idle
- Shows off full speech bubble variety and pose transitions during visual verification
- Release builds show empty office (no agents) — waiting for Phase 4 JSONL
- Same pattern as Phase 2 debug demo agents (compiled out in `--release`)

**Transition Behavior**
- State changes are instant: pose and tint swap on the next frame, no fade or tweening
- The speech bubble appearing IS the visual cue for state change
- Game-like snappy feel — here one frame, changed the next

### Claude's Discretion
- Speech bubble border color approach (status-colored borders vs neutral)
- Exact playful phrase variants for each tool type
- Blink animation frame count and exact timing interval
- Mock event cycle timing (exact seconds between state changes)
- Speech bubble text truncation length / max width

### Deferred Ideas (OUT OF SCOPE)
None — discussion stayed within phase scope
</user_constraints>

---

<phase_requirements>
## Phase Requirements

| ID | Description | Research Support |
|----|-------------|-----------------|
| ANIM-01 | Agent state machine with Idle, Working, and Waiting states | Enum-based FSM pattern using existing `AgentStatus` enum — extend with event dispatch in `App::tick()` |
| ANIM-02 | Activity-mapped sprite poses — distinct visual for typing, reading, thinking, idle, waiting | Restructure `PERSONAS` from `[Sprite; 6]` to `[[Sprite; 3]; 6]` (persona × pose); swap eye row on render |
| ANIM-03 | Speech bubbles appear on activity change showing current tool ("writing code", "searching files") | Direct `buf[(x, y)]` cell writes; box-drawing chars already used for whiteboard — same pattern |
| ANIM-04 | Speech bubbles are transient — appear for 3-4 seconds then fade | Tick counter in `AgentState` (u8 ticks remaining at 10Hz = 30-40 ticks); decrement in `App::tick()` |
</phase_requirements>

---

## Summary

Phase 3 builds on the stable foundation from Phase 2 without adding any new crate dependencies. All required capabilities — enum-based state machines, direct buffer cell writes, and tick-based timer management — are already present in the codebase through `app.rs` and `render/sprites.rs`.

The core work is three connected changes: (1) extend `AgentState` with an FSM-driven `AgentActivity` enum plus timer/blink fields, (2) add a second pose dimension to the sprite data (`PERSONAS[persona][pose]`), and (3) write a `render_speech_bubble()` function that places box-drawing framed text above each sprite. The 10Hz sim tick in `App::tick()` is the natural home for FSM transitions, timer countdown, and blink cycling.

The mock event system follows the exact `#[cfg(debug_assertions)]` pattern established in Phase 2 for demo agents. No new runtime dependencies are needed — `std::time::Instant` covers all timing needs.

**Primary recommendation:** Use a plain Rust enum FSM (no external crate), extend `AgentState` inline, render speech bubbles as direct `buf[(x,y)]` writes in `office.rs`, and drive all animation from the existing 10Hz `tick()`.

---

## Standard Stack

### Core (unchanged from Phase 2)
| Library | Version | Purpose | Why Standard |
|---------|---------|---------|--------------|
| ratatui | 0.30 | Buffer/cell rendering, box-drawing chars | Already in use; `buf[(x,y)]` pattern proven |
| crossterm | 0.28 | Terminal backend | Already in use |

### No New Dependencies
Phase 3 requires no new crate additions. Everything needed is in `std` + existing dependencies:
- `std::time::Instant` — already used for splash timer; same pattern for bubble timers
- Rust enums — FSM implementation with zero-cost state representation
- `rand`-free randomness — use agent index or a simple XOR-shift seeded from agent name byte-sum for phrase selection and blink offset

**Note on randomness:** The codebase has no `rand` dependency. For blink offset and phrase selection, derive a deterministic pseudo-random value from `persona_from_name`'s byte sum. This avoids adding a new dependency and stays consistent with the existing deterministic persona assignment approach.

### Installation
No new packages needed. The `Cargo.toml` stays unchanged.

---

## Architecture Patterns

### Recommended Data Structure Changes

```
src/
├── app.rs          # Extend AgentState + AgentActivity; FSM logic in tick()
├── render/
│   ├── sprites.rs  # Restructure PERSONAS to [[[SpriteCell;5];5]; 3] per persona
│   └── office.rs   # Add render_speech_bubble(); call from render_agents()
└── (no new files needed)
```

### Pattern 1: Enum FSM with Inline State Data

**What:** Extend the existing `AgentStatus` enum and add `AgentActivity` to carry per-agent FSM data inside `AgentState`. No trait objects, no heap allocation.

**When to use:** When states are few (3-4), transitions are driven by external events, and state data is small — exactly this situation.

```rust
// In app.rs — extend existing types

/// Which tool category an agent is currently using (maps to phrase set)
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ToolActivity {
    Idle,
    Reading,   // Read tool
    Coding,    // Edit / Write tool
    Running,   // Bash tool
    Waiting,   // waiting for human input
}

impl ToolActivity {
    /// Map to the FSM-visible AgentStatus
    pub fn to_status(&self) -> AgentStatus {
        match self {
            ToolActivity::Idle    => AgentStatus::Idle,
            ToolActivity::Reading => AgentStatus::Working,
            ToolActivity::Coding  => AgentStatus::Working,
            ToolActivity::Running => AgentStatus::Working,
            ToolActivity::Waiting => AgentStatus::Waiting,
        }
    }
    /// Which pose index (0=Idle, 1=Working, 2=Waiting) to display
    pub fn pose_index(&self) -> usize {
        match self {
            ToolActivity::Idle    => 0,
            ToolActivity::Reading => 1,
            ToolActivity::Coding  => 1,
            ToolActivity::Running => 1,
            ToolActivity::Waiting => 2,
        }
    }
}

/// Bubble state: ticks_remaining counts down from BUBBLE_TICKS to 0
/// at 10Hz tick rate (30 ticks = 3 seconds)
pub const BUBBLE_TICKS: u8 = 35; // ~3.5 seconds at 10Hz

/// Extend AgentState with FSM + animation fields
pub struct AgentState {
    pub project_name: String,
    pub status: AgentStatus,
    pub persona: usize,
    // --- Phase 3 additions ---
    pub activity: ToolActivity,
    pub bubble_text: Option<String>,     // None = no bubble visible
    pub bubble_ticks: u8,               // ticks remaining; 0 = hidden
    pub blink_offset: u8,               // tick offset so agents blink at different times
    pub is_blinking: bool,              // true = show closed eyes this frame
}
```

### Pattern 2: Tick-Based Timer Countdown

**What:** Decrement `bubble_ticks` by 1 each `tick()` call (10Hz). When it hits 0, clear `bubble_text`. No `Instant` needed — tick counting is simpler and deterministic.

**When to use:** Timers measured in seconds that only need ~10Hz resolution. Already proven by splash timer design.

```rust
// In App::tick() — add after splash transition logic
for agent in &mut self.agents {
    // Bubble timer countdown
    if agent.bubble_ticks > 0 {
        agent.bubble_ticks -= 1;
        if agent.bubble_ticks == 0 {
            agent.bubble_text = None;
        }
    }

    // Blink cycle: close eyes for 1 tick every ~40 ticks (4 seconds)
    // Use blink_offset to stagger agents
    // tick_counter is a u8 field on App that wraps around
    let blink_phase = self.tick_counter.wrapping_add(agent.blink_offset);
    agent.is_blinking = blink_phase % 40 == 0;
}
self.tick_counter = self.tick_counter.wrapping_add(1);
```

### Pattern 3: Pose-Indexed Sprite Array

**What:** Change `PERSONAS` from `[Sprite; 6]` to `[[Sprite; 3]; 6]` where index `[persona][pose]` gives the correct sprite. Pose 0 = Idle, 1 = Working, 2 = Waiting.

**When to use:** When poses share the same head/hair/accessories (fixed rows 0-2) and only arms/body differ (rows 3-4). Extract a `pose_sprite()` helper.

```rust
// In sprites.rs
/// All poses per persona: POSES[persona][pose]
/// pose 0 = Idle, 1 = Working, 2 = Waiting
pub const POSES: [[Sprite; 3]; 6] = [
    [PERSONA_0_IDLE, PERSONA_0_WORKING, PERSONA_0_WAITING],
    // ... repeat for all 6 personas
];

/// Get the correct sprite for an agent's current pose, accounting for blink
pub fn pose_sprite(persona: usize, pose: usize, is_blinking: bool) -> &'static Sprite {
    let base = &POSES[persona][pose];
    if is_blinking {
        // Return a blinking variant — either a separate const array
        // or construct dynamically by overwriting row 1 eyes
        // Recommendation: use separate POSES_BLINK[persona][pose] arrays
        &BLINK_POSES[persona][pose]
    } else {
        base
    }
}
```

**Blink implementation:** Maintain a parallel `BLINK_POSES: [[Sprite; 3]; 6]` where only the eye cells in row 1 differ (replaced with `"─"` or `"-"` for closed eyes). The body, hair, and accessories are identical to the base pose. This avoids runtime mutation of const data.

### Pattern 4: Speech Bubble Direct Buffer Rendering

**What:** Write box-drawing frame characters and text directly to `buf[(x,y)]` cells. This is the established pattern — the whiteboard in `office.rs` already uses exactly this approach.

**When to use:** Any fixed-position ASCII art that doesn't need ratatui's layout system.

```rust
// In office.rs — new function
/// Render a speech bubble above the agent sprite at (sprite_x, sprite_y).
/// Bubble appears ABOVE the sprite, ending at sprite_y - 1 (tail row).
/// Maximum text width is clamped to MAX_BUBBLE_WIDTH.
fn render_speech_bubble(
    text: &str,
    sprite_x: u16,
    sprite_y: u16,
    border_color: Color,
    buf: &mut Buffer,
    area: Rect,
) {
    const MAX_BUBBLE_WIDTH: usize = 18; // chars; truncate beyond this
    let text = if text.chars().count() > MAX_BUBBLE_WIDTH {
        // Truncate at char boundary
        let end = text.char_indices().nth(MAX_BUBBLE_WIDTH - 1)
            .map(|(i, _)| i).unwrap_or(text.len());
        &text[..end]
    } else {
        text
    };

    let inner_w = text.chars().count() as u16;
    let bubble_w = inner_w + 2; // left + right border
    let bubble_h = 3u16;        // top border + text row + tail row

    // Position bubble centered above sprite (sprite is 5 wide)
    let bubble_x = sprite_x.saturating_sub((bubble_w.saturating_sub(5)) / 2);
    let bubble_y = sprite_y.saturating_sub(bubble_h);

    let style = Style::default().fg(border_color).bg(palette::BG_DARK);
    let text_style = Style::default().fg(Color::White).bg(palette::BG_DARK);

    // Top border: ┌───┐
    // Middle:     │txt│
    // Tail:          ▼  (centered under the bubble)

    if in_bounds(bubble_x, bubble_y, area) {
        buf[(bubble_x, bubble_y)].set_symbol("┌").set_style(style);
    }
    for dx in 1..=inner_w {
        let cx = bubble_x + dx;
        if in_bounds(cx, bubble_y, area) {
            buf[(cx, bubble_y)].set_symbol("─").set_style(style);
        }
    }
    if in_bounds(bubble_x + inner_w + 1, bubble_y, area) {
        buf[(bubble_x + inner_w + 1, bubble_y)].set_symbol("┐").set_style(style);
    }

    // Text row
    let text_y = bubble_y + 1;
    if in_bounds(bubble_x, text_y, area) {
        buf[(bubble_x, text_y)].set_symbol("│").set_style(style);
    }
    for (ci, ch) in text.chars().enumerate() {
        let cx = bubble_x + 1 + ci as u16;
        if in_bounds(cx, text_y, area) {
            buf[(cx, text_y)].set_symbol(&ch.to_string()).set_style(text_style);
        }
    }
    if in_bounds(bubble_x + inner_w + 1, text_y, area) {
        buf[(bubble_x + inner_w + 1, text_y)].set_symbol("│").set_style(style);
    }

    // Tail row: ▼ centered under the bubble
    let tail_y = bubble_y + 2;
    let tail_x = bubble_x + bubble_w / 2;
    if in_bounds(tail_x, tail_y, area) {
        buf[(tail_x, tail_y)].set_symbol("▼").set_style(style);
    }
}
```

### Pattern 5: Mock Event System (debug_assertions)

**What:** Auto-cycle agents through state transitions in debug builds using a fixed event schedule driven by `App::tick()` and a per-agent tick counter.

```rust
// In app.rs — App::tick() addition (debug only)
#[cfg(debug_assertions)]
fn advance_mock_events(&mut self) {
    // Realistic work cycle: Idle(20t) → Reading(15t) → Coding(25t) → Running(10t) → Waiting(20t) → Coding(20t) → Idle
    for agent in &mut self.agents {
        agent.mock_tick = agent.mock_tick.wrapping_add(1);
        let new_activity = match agent.mock_tick % 110 {
            0..=19   => ToolActivity::Idle,
            20..=34  => ToolActivity::Reading,
            35..=59  => ToolActivity::Coding,
            60..=69  => ToolActivity::Running,
            70..=89  => ToolActivity::Waiting,
            90..=109 => ToolActivity::Coding,
            _        => ToolActivity::Idle,
        };
        if new_activity != agent.activity {
            let phrase = select_phrase(&new_activity, agent.persona);
            agent.activity = new_activity.clone();
            agent.status = new_activity.to_status();
            agent.bubble_text = Some(phrase);
            agent.bubble_ticks = BUBBLE_TICKS;
        }
    }
}
```

**Staggered bubble timing:** Initialize mock agents with different `mock_tick` start offsets (e.g., `i * 13` for agent index `i`) so state changes don't coincide.

### Anti-Patterns to Avoid

- **Runtime sprite mutation:** Never modify `const` sprite arrays at runtime. Use separate `BLINK_POSES` const arrays — the blink is just a pre-authored const variant, not a runtime cell swap.
- **Heap-allocated bubble text per frame:** Store `bubble_text: Option<String>` on `AgentState` and update it only on state transitions, not every tick. The render loop reads it immutably.
- **Using ratatui `Paragraph` widget for bubbles:** Direct `buf[(x,y)]` writes are the correct pattern for exact-position pixel art rendering. Paragraph adds padding/wrapping logic that fights positional rendering.
- **External FSM crate:** Zero justification for adding `rust-fsm` or similar. The state space is 3 states + 5 activities — a plain enum match handles this perfectly with no allocation.
- **`Instant`-based bubble timer:** Tick counting (`u8` decrementing at 10Hz) is simpler, deterministic, and test-friendly. The existing splash timer uses `Instant` because it runs before the sim tick is established — bubbles live entirely within the sim tick world.

---

## Don't Hand-Roll

| Problem | Don't Build | Use Instead | Why |
|---------|-------------|-------------|-----|
| Box drawing border rendering | Custom border system | Direct `buf[(x,y)]` writes with Unicode box chars | Proven by whiteboard renderer in `office.rs` — identical approach |
| Phrase randomization | A full random number generator | Deterministic selection via `(persona + tick_counter) % phrase_count` | No `rand` dep needed; consistent with persona_from_name pattern |
| Sprite pose switching | Runtime cell mutation / overlay | Separate `const Sprite` arrays per pose | Const arrays are zero-cost, no runtime allocation, compiler-verified |
| State machine framework | External crate | Plain Rust `match` on enum variants | 3 states × 5 events = 15 arms; entirely manageable without a framework |

**Key insight:** This codebase already does "hand-rolled" direct cell manipulation correctly for the whiteboard and agent labels. Speech bubbles are the same pattern — no new rendering abstraction is needed.

---

## Common Pitfalls

### Pitfall 1: Bubble Renders Outside Buffer Bounds
**What goes wrong:** `sprite_y - bubble_h` underflows when an agent is near the top of the office area (top desk row sprites sit at `sprite_y` just below the wall).
**Why it happens:** Top row sprites start at `sprite_y_top = top_desk_y - 5`. With a 3-row bubble, `bubble_y = sprite_y_top - 3`, which may be negative or within the wall rows.
**How to avoid:** Use `saturating_sub` for bubble_y calculation. Check `in_bounds()` before every cell write (already done for all rendering). If `bubble_y` would land in wall rows (y < WALL_ROWS + area.top()), clip the bubble or skip rendering it.
**Warning signs:** Test `test_speech_bubble_does_not_corrupt_wall` — scan wall rows for non-wall symbols after rendering a bubble on a top-row agent.

### Pitfall 2: Blink Sync Across All Agents
**What goes wrong:** All agents blink simultaneously every 4 seconds, looking robotic rather than organic.
**Why it happens:** If blink logic uses `tick_counter % N == 0` without per-agent offset, all agents blink together.
**How to avoid:** Use `tick_counter.wrapping_add(agent.blink_offset) % 40 == 0` where `blink_offset` is derived deterministically from the agent's persona or name byte sum.
**Warning signs:** During debug visual run, all 6 agents' eyes change simultaneously.

### Pitfall 3: Bubble Text Width Corrupts Desk Neighbors
**What goes wrong:** Long bubble text extends over adjacent desk positions, overwriting their sprites.
**Why it happens:** Each desk slot is only 11 chars wide (`SLOT_WIDTH = 11`). A wide bubble overflows to the neighboring slot's area.
**How to avoid:** Cap `MAX_BUBBLE_WIDTH` at ~16 chars. Truncate with char-boundary safety (`char_indices().nth(MAX_BUBBLE_WIDTH)`). The rendering already uses `in_bounds()` which will clip, but visual truncation is better than mid-word clipping.
**Warning signs:** Test with max-length phrases. Check that bubble rendering doesn't place any character in x >= `sprite_x + SLOT_WIDTH`.

### Pitfall 4: Pose Array Index Out of Bounds
**What goes wrong:** `POSES[persona][pose]` panics if `pose_index()` returns a value >= 3.
**Why it happens:** If `ToolActivity` gains a new variant without updating `pose_index()`.
**How to avoid:** Add a `_ => 0` fallback in `pose_index()`. Add a test that all `ToolActivity` variants return `pose_index() < 3`.
**Warning signs:** Runtime panic in release build when a new tool activity is added.

### Pitfall 5: Bubble Tail Overlaps Sprite Row 0
**What goes wrong:** The tail character `▼` renders on the same row as the sprite's top hair row, overwriting part of the sprite.
**Why it happens:** Top-row agents have sprites that start at `sprite_y_top`, and `bubble_y + 2 = sprite_y_top - 1` — which is correct. But if bubble height is miscalculated as 2 instead of 3, the tail lands on the sprite.
**How to avoid:** Keep `bubble_h = 3` (top border + text + tail). The tail row is `sprite_y - 1`. Verify with `test_speech_bubble_tail_row_is_above_sprite`.

### Pitfall 6: Cell.symbol() Returns Multi-Byte String
**What goes wrong:** When checking `if cell.symbol() != " "` to skip empty cells, Unicode box-drawing chars (3 bytes each) compare fine, but code assuming `symbol().len() == 1` for width calculations breaks.
**Why it happens:** ratatui's `symbol()` returns a `&str` that may be 1-3 bytes for Unicode chars.
**How to avoid:** Use `cell.symbol().chars().count()` for character width, not `.len()`. In the existing `apply_status_tint`, checking `!= " "` is correct (checks string equality, not length).

---

## Code Examples

### Tick Counter on App Struct
```rust
// Source: existing App struct pattern (app.rs)
pub struct App {
    pub state: AppState,
    pub should_quit: bool,
    pub agents: Vec<AgentState>,
    pub tick_counter: u8,  // NEW: wraps every 256 ticks (~25.6 seconds at 10Hz)
}
```

### Deriving Blink Offset Without rand
```rust
// Deterministic per-agent blink offset from name hash (same approach as persona_from_name)
// Source: existing pattern in AgentState::persona_from_name
pub fn blink_offset_from_name(name: &str) -> u8 {
    let sum: usize = name.bytes().map(|b| b as usize).sum();
    (sum % 40) as u8  // spreads across the 40-tick blink cycle
}
```

### Phrase Selection Without rand
```rust
// Deterministic phrase selection: varies by persona + tick counter
const CODING_PHRASES: &[&str] = &["hacking away!", "*typing furiously*", "almost got it..."];
const READING_PHRASES: &[&str] = &["ooh, found something!", "scanning...", "hmm, let me think..."];
const RUNNING_PHRASES: &[&str] = &["running it!", "test time!", "fingers crossed..."];
const WAITING_PHRASES: &[&str] = &["anyone there?", "waiting...", "hello?"];
const IDLE_PHRASES: &[&str] = &["", "", ""]; // no bubble when idle

pub fn select_phrase(activity: &ToolActivity, persona: usize, tick: u8) -> Option<String> {
    let phrases = match activity {
        ToolActivity::Idle    => return None,
        ToolActivity::Coding  => CODING_PHRASES,
        ToolActivity::Reading => READING_PHRASES,
        ToolActivity::Running => RUNNING_PHRASES,
        ToolActivity::Waiting => WAITING_PHRASES,
    };
    let idx = (persona + tick as usize) % phrases.len();
    Some(phrases[idx].to_string())
}
```

### Sprite Restructure: 3 Poses Per Persona
```rust
// In sprites.rs — restructure from:
//   pub const PERSONAS: [Sprite; 6]
// To:
//   pub const POSES: [[Sprite; 3]; 6]
//
// Indices: POSES[persona_idx][pose_idx]
// pose 0 = Idle, 1 = Working, 2 = Waiting
//
// Also add parallel blink variants:
//   pub const BLINK_POSES: [[Sprite; 3]; 6]

// Eye string constants for each state:
const EYE_IDLE: &str = "--";    // sleepy / dozing
const EYE_WORKING: &str = "··"; // focused middle-dots (existing EYE const)
const EYE_WAITING: &str = "oo"; // wide open
const EYE_BLINK: &str = "──";   // closed (all states blink to this)
const EYE_ERROR: &str = "XX";   // error (applied via tint + eye swap, not separate pose)
```

### render_agents() Extension
```rust
// In office.rs render_agents() — add after sprite + tint:
if let Some(text) = &agent.bubble_text {
    if agent.bubble_ticks > 0 {
        let border_color = sprites::status_style(&agent.status)
            .fg.unwrap_or(Color::White); // reuse existing status color
        render_speech_bubble(text, sprite_x, sprite_y, border_color, buf, area);
    }
}
```

---

## State of the Art

| Old Approach | Current Approach | When Changed | Impact |
|--------------|------------------|--------------|--------|
| `WidgetRef` trait | `impl Widget for &App` | ratatui 0.26+ | Already applied in Phase 1 — no change needed |
| `PERSONAS: [Sprite; 6]` | `POSES: [[Sprite; 3]; 6]` | Phase 3 | Adds pose dimension; backward-compatible rename |
| Single `AgentStatus` field | `AgentStatus` + `ToolActivity` + `bubble_text` + timers | Phase 3 | Full animation state in `AgentState` |
| Static sprites | Pose-selected + blink-variant sprites | Phase 3 | Two const tables: `POSES` + `BLINK_POSES` |

**Deprecated/outdated:**
- `pub const PERSONAS: [Sprite; 6]` — renamed and restructured to `POSES: [[Sprite; 3]; 6]`. The old name should be removed and all call sites updated (currently only `render_agents()` in `office.rs`).
- The single `EYE` constant (`·`) in sprites.rs — replaced by per-state eye string constants.

---

## Open Questions

1. **Bubble position for bottom-row agents**
   - What we know: Bottom-row agents have `sprite_y = bot_desk_y + 1` — sprites render BELOW the desk, so "above sprite" means between the desk and the back of the room. This is unobstructed.
   - What's unclear: Whether a 3-row bubble above a bottom-row sprite might overlap with the meeting table in the aisle between desk rows.
   - Recommendation: During Wave 0, add a test that renders a bubble above slot 4 (first bottom-row agent) and verify no overlap with meeting table coordinates. If overlap detected, shift bubble 1-2 rows higher or skip bubbles for slots 4-7 entirely (fallback to status-bar text only).

2. **Eye-cell address in each persona**
   - What we know: Eye cells are in row 1 (index `[1][1]` and `[1][3]` for left and right eyes) in all 6 current personas.
   - What's unclear: Persona 3 (headphones) has `(FULL, SKIN_B, RESET)` in col 0 and 4 of row 1 — the eye cells at col 1 and 3 may need careful arm/eye handling for the waiting pose (hand on chin).
   - Recommendation: During sprite authoring in Wave 1, validate row 1 col 1 and col 3 are the eye cells for all 6 personas before committing pose variants.

3. **Phrase inventory completeness**
   - What we know: 4 tool activity categories × 2-3 phrases each = 8-12 phrases total.
   - What's unclear: Whether 2-3 variants is enough variety for a long-running demo session or if repetition becomes noticeable.
   - Recommendation: Start with 3 variants per category (12 total). This is enough for the debug demo cycle which rotates through ~6 state changes per loop. Phase 4 can expand if users request more variety.

---

## Validation Architecture

### Test Framework
| Property | Value |
|----------|-------|
| Framework | Rust built-in test harness (cargo test) |
| Config file | None — standard `[lib]` + `[[bin]]` in Cargo.toml |
| Quick run command | `cargo test 2>&1` |
| Full suite command | `cargo test 2>&1` |

**Current baseline:** 26 tests pass in `tests/app_tests.rs` + `tests/render_tests.rs`. All new tests extend these files.

### Phase Requirements → Test Map

| Req ID | Behavior | Test Type | Automated Command | File Exists? |
|--------|----------|-----------|-------------------|-------------|
| ANIM-01 | FSM transitions: Idle→Working→Waiting on events | unit | `cargo test test_fsm` | ❌ Wave 0 |
| ANIM-01 | tick() advances mock event cycle (debug) | unit | `cargo test test_mock_event_cycle` | ❌ Wave 0 |
| ANIM-01 | AgentStatus matches ToolActivity.to_status() | unit | `cargo test test_activity_to_status` | ❌ Wave 0 |
| ANIM-02 | pose_index() returns 0/1/2 for all ToolActivity variants | unit | `cargo test test_pose_index_range` | ❌ Wave 0 |
| ANIM-02 | POSES array has 6 personas × 3 poses | unit | `cargo test test_pose_count` | ❌ Wave 0 |
| ANIM-02 | Personas visually distinct per pose (≥3 cell diffs) | unit | `cargo test test_poses_distinct` | ❌ Wave 0 |
| ANIM-02 | is_blinking swaps eye row (blink pose differs from base) | unit | `cargo test test_blink_pose_differs` | ❌ Wave 0 |
| ANIM-03 | Speech bubble renders box-drawing frame in buffer | unit | `cargo test test_bubble_renders_frame` | ❌ Wave 0 |
| ANIM-03 | Bubble text appears in buffer above sprite position | unit | `cargo test test_bubble_text_above_sprite` | ❌ Wave 0 |
| ANIM-03 | Bubble truncates at MAX_BUBBLE_WIDTH | unit | `cargo test test_bubble_truncation` | ❌ Wave 0 |
| ANIM-03 | Bubble does not corrupt wall rows | unit | `cargo test test_bubble_no_wall_corruption` | ❌ Wave 0 |
| ANIM-04 | bubble_ticks decrements each tick() call | unit | `cargo test test_bubble_timer_countdown` | ❌ Wave 0 |
| ANIM-04 | bubble_text cleared when bubble_ticks reaches 0 | unit | `cargo test test_bubble_auto_clear` | ❌ Wave 0 |
| ANIM-04 | New state change resets bubble_ticks to BUBBLE_TICKS | unit | `cargo test test_bubble_reset_on_transition` | ❌ Wave 0 |

### Sampling Rate
- **Per task commit:** `cargo test 2>&1`
- **Per wave merge:** `cargo test 2>&1`
- **Phase gate:** Full suite green before `/gsd:verify-work`

### Wave 0 Gaps
- [ ] Test stubs in `tests/app_tests.rs` — covers ANIM-01 FSM tests
- [ ] Test stubs in `tests/render_tests.rs` — covers ANIM-02, ANIM-03, ANIM-04 render tests
- [ ] No new test files needed — extend existing integration test files

*(Wave 0: add test function stubs with `todo!()` or `assert!(true)` placeholder bodies so compilation confirms the API shape before implementation)*

---

## Sources

### Primary (HIGH confidence)
- Existing codebase (`src/app.rs`, `src/render/sprites.rs`, `src/render/office.rs`) — direct inspection of current patterns
- [ratatui Cell docs](https://docs.rs/ratatui/latest/ratatui/buffer/struct.Cell.html) — verified `set_symbol`, `set_style`, `symbol()` API in 0.30
- [ratatui v0.30 highlights](https://ratatui.rs/highlights/v030/) — confirmed `impl Widget for &App` pattern stable; no breaking buffer API changes affecting this work

### Secondary (MEDIUM confidence)
- [Moonbench: Event-driven FSM in Rust](https://moonbench.xyz/projects/rust-event-driven-finite-state-machine/) — enum FSM pattern verified against existing `AgentStatus` enum design
- [Yoshua Wuyts: State Machines II](https://blog.yoshuawuyts.com/state-machines-2) — enum-based design principles
- [ratatui rendering under the hood](https://ratatui.rs/concepts/rendering/under-the-hood/) — confirmed direct buffer cell write approach

### Tertiary (LOW confidence)
- WebSearch results on tick-based timers — general pattern confirmed by existing `SPLASH_DURATION` + `Instant::elapsed()` code in `App::tick()`

---

## Metadata

**Confidence breakdown:**
- Standard stack: HIGH — no new dependencies; all tools proven in existing code
- Architecture: HIGH — patterns directly extrapolated from Phase 2 code that's already working
- Pitfalls: HIGH — bounds-check and overflow pitfalls are known from Phase 2 implementation

**Research date:** 2026-03-12
**Valid until:** 2026-06-12 (ratatui 0.30 API is stable; no external crate additions)
