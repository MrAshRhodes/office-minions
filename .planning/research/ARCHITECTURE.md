# Architecture Research

**Domain:** Rust TUI application — v1.1 integration architecture for sprite redesign, A* walking animations, and project directory filtering
**Researched:** 2026-03-14
**Confidence:** HIGH (existing codebase is first-party; integration points are exact, not estimated)

---

## Context: What Already Exists (v1.0 Baseline)

This document is an **integration supplement** to the original v1.0 architecture research. It answers one question: how do the three v1.1 features fit into the existing codebase with minimum disruption?

### v1.0 Structural Summary

```
src/
├── app.rs          — App struct, AppConfig, AgentState, ToolActivity, tick(), run()
├── events.rs       — crossterm key handler
├── jsonl.rs        — JSONL scanning, tail-reading, tool→activity mapping
├── lib.rs          — pub mod declarations
├── main.rs         — CLI entry, terminal setup
├── palette.rs      — Color constants
├── watcher.rs      — notify-rs watcher, WatcherGuard, channel bridge
└── render/
    ├── mod.rs      — Widget impl for &App, size guard, AppState dispatch
    ├── office.rs   — render_office(), DeskSlot, render_agents(), render_furniture()
    ├── splash.rs   — render_splash()
    ├── sprites.rs  — POSES[6][3], BLINK_POSES[6][3], pose_sprite(), render_sprite(), apply_status_tint()
    └── too_small.rs — render_too_small()
```

### Key v1.0 Data Paths

1. **FS event** → `watcher::spawn_watcher` channel → `App::tick()` drains → `App::handle_fs_event()` → mutates `AgentState` in `App::agents: Vec<AgentState>`
2. **Render** → `Widget::render()` → `render_office(area, buf, &self.agents)` → `render_agents()` → `pose_sprite()` + `render_sprite()` + `apply_status_tint()`
3. **Simulation tick** → `App::tick()` at 10 Hz → advances `fade_progress`, `flash_ticks`, `bubble_ticks`, `blink`
4. **Agent lifecycle** → spawned in `handle_fs_event()` with `fade_progress: 0.0`; removed when `fading_out && fade_progress <= 0.0`

---

## System Overview: v1.1 Integration

```
┌──────────────────────────────────────────────────────────────────────────┐
│                           INPUT / EVENT LAYER  (unchanged)               │
│  ┌──────────────┐  ┌──────────────┐  ┌──────────────┐                   │
│  │  Crossterm   │  │  Tick (10Hz) │  │  FS Watcher  │                   │
│  │  keyboard    │  │  sim advance │  │  notify-rs   │                   │
│  └──────┬───────┘  └──────┬───────┘  └──────┬───────┘                   │
│         └─────────────────┴─────────────────┘                           │
│                            │ event::poll + mpsc                          │
├────────────────────────────┼────────────────────────────────────────────┤
│                        APP LAYER  (modified)                             │
│                ┌───────────▼──────────────┐                              │
│                │  App / AppConfig          │                              │
│                │  + project_filter: Option │  ← NEW field                │
│                └───────────┬──────────────┘                              │
│                            │                                             │
│  ┌─────────────────────────┼─────────────────────────────────────┐       │
│  │          ┌──────────────┴──────────────┐                      │       │
│  │          │                             │                      │       │
│  │  ┌───────▼────────┐      ┌─────────────▼──────────────┐       │       │
│  │  │  Vec<AgentState│      │  OfficeMap (new module)    │       │       │
│  │  │  + walk_path   │      │  - walkable cell grid       │       │       │
│  │  │  + walk_step   │      │  - desk/furniture positions │       │       │
│  │  │  + walk_pos    │      │  - A* collision mask        │       │       │
│  │  └───────┬────────┘      └─────────────┬──────────────┘       │       │
│  │          │                             │                      │       │
│  │  ┌───────▼─────────────────────────────▼──────────────┐       │       │
│  │  │  walk::tick_walking (new module)                    │       │       │
│  │  │  - advance step along path on each tick             │       │       │
│  │  │  - call astar() when agent needs new destination    │       │       │
│  │  └─────────────────────────────────────────────────────┘       │       │
│  └─────────────────────────────────────────────────────────────────┘       │
├──────────────────────────────────────────────────────────────────────────┤
│                        RENDER LAYER  (modified)                           │
│  ┌────────────────────────────────────────────────────────────────┐       │
│  │  render/mod.rs — Widget for &App (unchanged routing)           │       │
│  │   └── render/office.rs — render_agents()  (modified)           │       │
│  │         - reads agent.walk_pos for sprite placement            │       │
│  │         - calls pose_sprite() with walk/idle/work pose         │       │
│  │   └── render/sprites.rs  (redesigned sprite data only)         │       │
│  └────────────────────────────────────────────────────────────────┘       │
└──────────────────────────────────────────────────────────────────────────┘
```

---

## New Components

### 1. `src/walk.rs` — Walking Simulation (NEW file)

Owns all A* pathfinding and walk-tick advancement. Keeps `app.rs` from growing further.

**Responsibilities:**
- Expose an `OfficeMap` struct: 2D walkable grid derived from the existing desk/furniture layout constants in `render/office.rs`
- Expose `plan_path(map, from, to) -> Vec<(u16, u16)>` — A* over the grid using the `pathfinding` crate
- Expose `tick_walking(agents, map)` — called once per sim tick; advances each walking agent by one step, clears `walk_path` when destination reached

**Why isolated:** The A* grid and step-advance logic have no render concerns and no JSONL concerns. Isolation makes it trivially testable.

**Interface to `app.rs`:**
```rust
// Called in App::tick() after the existing inactivity / bubble logic
walk::tick_walking(&mut self.agents, &self.office_map);
```

**Interface to trigger a walk:**
```rust
// In handle_fs_event() when activity changes — agent walks to desk or aisle
if agent.activity != new_activity {
    let dest = compute_destination(&agent, new_activity, &self.office_map);
    agent.walk_path = walk::plan_path(&self.office_map, agent.walk_pos, dest);
    agent.walk_step = 0;
}
```

### 2. `src/walk.rs` — `OfficeMap` struct (NEW, within `walk.rs`)

Encodes which cells are walkable. Built once at `App::new()` from the same layout constants used by `render/office.rs`.

```rust
pub struct OfficeMap {
    pub width: u16,
    pub height: u16,
    /// Row-major flat bool array: true = walkable floor cell
    pub walkable: Vec<bool>,
}

impl OfficeMap {
    pub fn from_layout(area: Rect) -> Self { ... }
    pub fn is_walkable(&self, x: u16, y: u16) -> bool { ... }
}
```

**Why not a separate file:** `OfficeMap` is small enough to live in `walk.rs`. Splitting further would fragment a tightly coupled pair (map + pathfinder).

---

## Modified Components

### `AgentState` in `app.rs`

Add three walk-state fields:

```rust
pub struct AgentState {
    // ... existing fields unchanged ...

    // v1.1 additions
    /// Current pixel position (col, row) of the agent in the buffer.
    /// When not walking, equals the home desk slot position.
    pub walk_pos: (u16, u16),
    /// Remaining steps in the current walk path. Empty when idle at desk.
    pub walk_path: Vec<(u16, u16)>,
    /// Index into walk_path for the current step.
    pub walk_step: usize,
}
```

**Initialization:** `walk_pos` is set to the desk slot position in `AgentState::from_session()`. `walk_path` starts empty. `walk_step` starts at 0.

**Why not a separate `WalkState` enum:** The existing `AgentState` already carries multiple optional fields (`bubble_text`, `flash_ticks`). Adding three walk fields is consistent with this pattern and avoids nested struct complexity for a feature with at most two modes (at-desk, walking).

### `AppConfig` in `app.rs`

Add one filter field:

```rust
pub struct AppConfig {
    // ... existing fields unchanged ...

    /// If Some, only show agents whose JSONL cwd matches this path prefix.
    /// Set from --project flag or auto-detected from CWD at launch.
    pub project_filter: Option<PathBuf>,
}
```

### `App` in `app.rs`

Add one map field:

```rust
pub struct App {
    // ... existing fields unchanged ...

    /// Walkable-cell grid built once from the terminal layout on first render.
    /// None until the first Office render provides a concrete Rect.
    pub office_map: Option<walk::OfficeMap>,
}
```

**Late initialization:** Terminal size is not known at `App::new()` — it requires a draw cycle. On the first `AppState::Office` tick where `office_map.is_none()`, build it from the last known terminal size.

Alternatively, pass a placeholder map built from a default 80x24 area, rebuilt on first render. The v1.0 pattern (`MIN_WIDTH=60, MIN_HEIGHT=20`) provides a safe lower bound.

### `render/office.rs` — `render_agents()`

Change sprite placement from fixed desk-slot coordinates to `agent.walk_pos`:

```rust
// Before (v1.0):
let sprite_x = cluster_x0 + slot.desk_x;
let sprite_y = slot.sprite_y;

// After (v1.1):
let sprite_x = agent.walk_pos.0;
let sprite_y = agent.walk_pos.1;
```

The desk slot coordinates become the **home position** written to `walk_pos` at spawn and on walk completion. The render layer just draws at `walk_pos` — it has no awareness of pathfinding.

Also add a walk-pose selection branch in the existing pose dispatch:

```rust
// Before (v1.0):
let pose = agent.activity.pose_index();  // 0=Idle, 1=Working, 2=Waiting

// After (v1.1):
let pose = if !agent.walk_path.is_empty() {
    WALK_POSE_INDEX  // new constant, maps to a new walk frame
} else {
    agent.activity.pose_index()
};
```

### `render/sprites.rs` — Sprite Data

**Only the sprite definitions change.** The `Sprite` type alias, `SpriteCell`, `POSES`, `BLINK_POSES`, `pose_sprite()`, `render_sprite()`, and `apply_status_tint()` interfaces remain identical. Larger/more-detailed sprites require updating the `Sprite` type dimensions:

Current: `pub type Sprite = [[SpriteCell; 5]; 5];`

If redesigned sprites move to 7x7 or 9x9, update this type alias and all callers. The callers are:
- `pose_sprite()` — returns `&'static Sprite`, no signature change
- `render_sprite()` — loops over sprite rows/cols, already bounds-checked, works for any size
- `apply_status_tint()` — currently hardcoded `for row in 0..5u16 { for col in 0..5u16` — must update these loop bounds to match new sprite dimensions

**Recommendation:** Keep sprites at 5x5 for v1.1. The "detailed and colourful" goal is achievable within the 5x5 constraint by richer color palettes per cell. Changing sprite size forces updates to DeskSlot geometry, speech bubble positioning, and the size guard constants — high blast radius for marginal gain.

If 7x7 is chosen instead, the dimension constant should be extracted:

```rust
pub const SPRITE_W: u16 = 7;
pub const SPRITE_H: u16 = 7;
pub type Sprite = [[SpriteCell; SPRITE_W as usize]; SPRITE_H as usize];
// and in apply_status_tint:
for row in 0..SPRITE_H { for col in 0..SPRITE_W { ... } }
```

### `jsonl.rs` — Project Filtering

Add one pure function. No structural change to `scan_claude_projects` or `parse_tool_event`.

```rust
/// Return true if `session_path` belongs to the `filter_dir` project.
///
/// Matches when the JSONL cwd extracted from the file starts with
/// the canonicalized `filter_dir` path.
pub fn matches_project_filter(session_path: &Path, filter_dir: &Path) -> bool { ... }
```

Filter is applied in **two places**:

1. `App::new()` startup scan — filter sessions before building agents
2. `App::handle_fs_event()` — skip new agents whose path does not match filter

```rust
// In handle_fs_event, near the top of the else { /* new agent */ } branch:
if let Some(filter) = &self.config.project_filter {
    if !jsonl::matches_project_filter(&path, filter) {
        return;  // ignore agent from different project
    }
}
```

### `main.rs` / `CliArgs`

Add `--project` flag:

```rust
/// Filter agents to a specific project directory (defaults to current directory)
#[arg(long, value_name = "PATH")]
pub project: Option<PathBuf>,

/// Show agents from all projects, not just the current directory
#[arg(long)]
pub all_projects: bool,
```

**Default behavior (opinionated):** When neither `--project` nor `--all-projects` is given, auto-detect by taking `std::env::current_dir()` and filtering to that directory. This makes `office-minions` immediately useful when run from a project root without requiring flags.

---

## Component Boundaries

| Boundary | Communication | Notes |
|----------|---------------|-------|
| `walk.rs` ↔ `app.rs` | Direct function call in `tick()` | No channel needed; synchronous tick |
| `walk.rs` ↔ `render/office.rs` | None — render reads `agent.walk_pos` | Walk module writes position; render reads it |
| `walk.rs` ↔ `jsonl.rs` | None | Walk reacts to `activity` field; JSONL sets activity |
| `jsonl.rs` ↔ `app.rs` | `matches_project_filter()` called in `handle_fs_event` | Pure fn, no coupling beyond function call |
| `render/sprites.rs` ↔ `render/office.rs` | `pose_sprite()`, `render_sprite()`, `apply_status_tint()` | Unchanged interface; only sprite data arrays change |

---

## Data Flow Changes

### Walk Trigger Flow (NEW)

```
JSONL event → handle_fs_event() detects activity change
    │
    ▼ agent.activity != new_activity
compute_destination(agent, new_activity, &office_map)
    │
    ▼ target (col, row) on the office grid
walk::plan_path(&office_map, agent.walk_pos, target)
    │
    ▼ Vec<(u16,u16)> path or empty if already adjacent
agent.walk_path = path
agent.walk_step = 0
```

### Walk Advance Flow (NEW, per tick)

```
App::tick() at 10 Hz
    │
    ▼ (after existing inactivity / bubble / fade logic)
walk::tick_walking(&mut agents, &office_map)
    │
    for each agent with non-empty walk_path:
        agent.walk_step += 1
        agent.walk_pos = walk_path[walk_step]
        if walk_step >= walk_path.len():
            agent.walk_path.clear()
            agent.walk_pos = destination   ← snapped to exact desk slot
```

### Render Flow Change (MODIFIED)

```
render_agents(area, buf, agents)
    │
    for (i, agent) in agents.iter().take(displayed).enumerate():
        // v1.0: sprite_x, sprite_y from desk slot
        // v1.1: sprite_x, sprite_y from agent.walk_pos
        let (sprite_x, sprite_y) = agent.walk_pos;
        let pose = if agent.is_walking() { WALK_POSE } else { agent.activity.pose_index() };
        render_sprite(pose_sprite(persona, pose, blinking), sprite_x, sprite_y, buf)
        apply_status_tint(...)
```

### Filter Flow (NEW, at startup + on FS event)

```
App::new() with config.project_filter = Some(dir):
    scan_claude_projects(watch_dir, max_age)
        → sessions filtered by matches_project_filter(session.jsonl_path, &dir)
        → only matching sessions become AgentState entries

App::handle_fs_event(path):
    if config.project_filter is Some(dir):
        if !matches_project_filter(&path, &dir): return early
    → remainder of handle_fs_event unchanged
```

---

## Suggested Build Order

The three features have the following dependency shape:

```
Project filtering  ─────────────────────────────────────────► standalone
Sprite redesign    ─────────────────────────────────────────► standalone
A* walking         ─── depends on: sprite data (walk pose) ─► depends on sprites
                   ─── depends on: office layout constants ──┘
```

### Recommended Phase Sequence

**Phase A: Project filtering** — lowest risk, zero render/animation changes, immediately useful
1. Add `project_filter: Option<PathBuf>` to `AppConfig`
2. Add `--project` and `--all-projects` CLI flags with auto-detect default
3. Add `matches_project_filter()` to `jsonl.rs`
4. Apply filter in `App::new()` startup scan and `handle_fs_event()`
5. Tests: filter accepts matching paths, rejects others, auto-detect picks CWD

**Phase B: Sprite redesign** — isolated to `render/sprites.rs`, no logic changes
1. Decide final sprite dimensions (recommendation: keep 5x5; richer colors only)
2. Redesign all 6 personas × 3 poses × 2 blink variants in `sprites.rs`
3. If size changes: update `SPRITE_W`/`SPRITE_H` constants, `apply_status_tint` loops, DeskSlot offsets
4. Add a WALK pose variant per persona (6 new sprites or 6 new const arrays)
5. Tests: visual regression is manual; unit-test that `pose_sprite()` returns the right array index

**Phase C: A* walking** — most complex; build on A and B being stable
1. Add `pathfinding` crate to `Cargo.toml`
2. Create `src/walk.rs` with `OfficeMap` and `plan_path()`
3. Add `walk_pos`, `walk_path`, `walk_step` fields to `AgentState`; initialize from desk slot in `from_session()`
4. Add `office_map: Option<OfficeMap>` to `App`; build in `App::new()` from a default area, rebuild on terminal resize
5. Add `tick_walking()` call in `App::tick()`
6. Trigger path planning in `handle_fs_event()` on activity change
7. Update `render_agents()` to read `agent.walk_pos` instead of fixed slot coords
8. Add walk-pose selection logic in `render_agents()`
9. Tests: path reaches destination in N ticks, agents stop when path empty, no off-map positions

**Rationale:** Filtering first because it is a user-visible quality-of-life improvement that can ship independently. Sprites second because the walk pose data is needed by walking. Walking last because it has the most moving parts and benefits from the sprite work being settled.

---

## Anti-Patterns to Avoid

### Anti-Pattern 1: Storing A* path as screen coordinates before layout is known

**What people do:** Pre-compute paths in `App::new()` using hardcoded pixel offsets.
**Why it's wrong:** Terminal size is not known until after the first `terminal.draw()`. Paths computed against a wrong area will place agents off-screen.
**Do this instead:** Build `OfficeMap` lazily on first `AppState::Office` render, or re-build it any time terminal resize is detected. Store `walk_pos` in buffer-coordinate space; always re-derive from the live Rect.

### Anti-Pattern 2: Adding a walk-state enum that duplicates `ToolActivity`

**What people do:** Add `AgentState::Walking` as a new variant of `ToolActivity`.
**Why it's wrong:** Walking is a *locomotion* state, not a *tool* state. An agent can walk while transitioning between Coding and Idle. Mixing locomotion and activity in the same enum forces impossible state combinations (Walking::Coding?) and breaks the existing pose-index logic.
**Do this instead:** Keep `ToolActivity` for activity (drives pose + speech bubble). Add separate `walk_path: Vec<(u16,u16)>` to `AgentState`. The walking pose is selected at render time when `walk_path.is_empty() == false`, independent of `ToolActivity`.

### Anti-Pattern 3: Re-running A* every tick

**What people do:** Call `plan_path()` on every sim tick for every walking agent.
**Why it's wrong:** A* on a ~100x40 grid is fast but unnecessary. The path doesn't change between activity-trigger events.
**Do this instead:** Compute the path once when the trigger fires (`handle_fs_event` detects activity change). Store it in `walk_path`. `tick_walking()` only advances the step counter.

### Anti-Pattern 4: Changing sprite dimensions mid-implementation

**What people do:** Start with 5x5, switch to 7x7 during walking implementation when they realize the walk animation needs more rows.
**Why it's wrong:** Sprite size change has a high blast radius: `DeskSlot` y-offsets, `LABEL_OFFSET`, speech bubble positioning, `apply_status_tint` loops, and the minimum terminal size guard all assume a specific sprite height.
**Do this instead:** Decide on final sprite dimensions in Phase B before writing any walking code. Lock it with a `pub const SPRITE_H: u16 = 5;` constant so changes are a single-point edit with obvious compile errors at all dependent sites.

### Anti-Pattern 5: Applying project filter based on filename patterns only

**What people do:** Filter by checking whether the JSONL filename contains the project name.
**Why it's wrong:** Multiple projects can have similar names; JSONL filenames are session UUIDs, not project names. The project name lives inside the file's `cwd` field.
**Do this instead:** Filter on the `cwd` path prefix extracted from the JSONL content, as done in `extract_project_name_from_file()`. Use `Path::starts_with()` for canonicalized comparison to handle symlinks and trailing slashes.

---

## Integration Points Summary

| Feature | New Files | Modified Files | Untouched Files |
|---------|-----------|----------------|-----------------|
| Project filtering | none | `app.rs` (AppConfig, handle_fs_event), `jsonl.rs` (new fn), `main.rs` (new flag) | `watcher.rs`, all render files, `sprites.rs` |
| Sprite redesign | none | `render/sprites.rs` (data only) | `app.rs`, `jsonl.rs`, `watcher.rs`, `render/office.rs` routing |
| A* walking | `src/walk.rs` | `app.rs` (AgentState fields, tick, handle_fs_event), `render/office.rs` (walk_pos placement, walk pose) | `jsonl.rs`, `watcher.rs`, `render/mod.rs`, `render/splash.rs` |

---

## Sources

- First-party codebase: `/src/app.rs`, `/src/render/office.rs`, `/src/render/sprites.rs`, `/src/jsonl.rs`, `/src/watcher.rs` (read 2026-03-14)
- v1.0 architecture research: `.planning/research/ARCHITECTURE.md` (2026-03-12) — Component model, pathfinding patterns, file-watcher pipeline
- `pathfinding` crate pattern: `pathfinding::directed::astar` with Manhattan heuristic (established in v1.0 STACK.md; HIGH confidence)

---
*Architecture research for: Office Minions v1.1 — integration of sprite redesign, A* walking, project filtering*
*Researched: 2026-03-14*
