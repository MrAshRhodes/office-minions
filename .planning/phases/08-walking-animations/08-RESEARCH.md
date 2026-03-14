# Phase 8: Walking Animations - Research

**Researched:** 2026-03-14
**Domain:** Rust tick-driven movement state, terminal-grid pathfinding, ratatui sprite anchoring
**Confidence:** HIGH

## Summary

Phase 8 should extend the existing `App::tick()` simulation loop rather than introduce a new animation subsystem. The current codebase already has the right primitives: a 10 Hz simulation tick in [`src/app.rs`](src/app.rs), 7x7 walk frames in [`src/render/sprites.rs`](src/render/sprites.rs), and deterministic office geometry in [`src/render/office.rs`](src/render/office.rs). The missing pieces are:

1. A movement model stored on `AgentState`
2. A shared office-local coordinate system that is independent of terminal resize
3. An `OfficeMap` collision layer derived from existing furniture constants
4. A render path that uses the agent's live position instead of desk-slot index

The critical architectural choice is to pathfind on an office-local "foot anchor" grid, not raw terminal coordinates and not sprite top-left coordinates. The existing renderer positions sprites by top-left cell, but walking should reason about the character's floor contact point. That keeps the map small, makes cardinal routing simple, and avoids the false-collision problem where a full 7x7 bounding box would make the central aisle effectively unusable.

The implementation should stay small and explicit: `pathfinding = "4"` for A*, a compact `WalkState` on `AgentState`, layout helpers exported from the office renderer, and a few focused render changes so labels/bubbles follow the moving anchor. Avoid multi-agent physics, continuous interpolation, or a separate ECS-style world model. The current app is a deterministic ticked dashboard, not a game engine.

**Primary recommendation:** add a persistent walk anchor to `AgentState` first, then derive an `OfficeMap` from the current office constants, then wire A* route planning on Idle <-> Working transitions, and only after that switch rendering from desk slots to current anchor position.

---

<user_constraints>
## User Constraints (from CONTEXT.md)

### Locked Decisions

**Activity-zone layout**
- Working agents walk to shared central activity pads in the existing aisle / meeting-table floor area rather than desk-specific pads
- Only one agent may occupy a destination pad at a time; treat pads as exclusive targets
- Waiting agents stay at their desks; walking is scoped to Idle <-> Working transitions
- Each agent keeps a sticky destination preference for the session

**Mid-walk state changes**
- If live state changes while walking, finish the current grid cell and then reroute
- If the intended destination pad becomes unavailable, pick another free shared pad instead of stalling or snapping back
- Add a short stability window before rerouting to prevent twitchy oscillation
- If a session disappears while still moving, fade out from the current walk position

**Moving-agent UI behavior**
- Name labels follow the walking agent instead of staying desk-anchored
- Active speech bubbles follow the walking agent
- Moving labels and bubbles clamp inside office bounds and flip above/below the sprite as needed
- Walking agents get a subtle extra motion emphasis beyond normal status tint

### Claude's Discretion
- Exact activity-pad coordinates inside the current office layout
- Exact duration of the reroute stability window
- Exact cadence inside the required ~2-3 ticks-per-cell movement target
- Tie-breaking rules for alternate free-pad selection
- Exact visual treatment for subtle walking emphasis

### Deferred Ideas (OUT OF SCOPE)
- New office layouts
- Non-terminal renderers
- Separate waiting-zone behavior
- Full multi-agent collision avoidance / crowd simulation
</user_constraints>

---

<phase_requirements>
## Phase Requirements

| ID | Description | Research Support |
|----|-------------|-----------------|
| WALK-01 | Agents walk between desk and activity zones using A* pathfinding on state change | Add `WalkState` + `OfficeMap` + `pathfinding::prelude::astar`; trigger route planning from `handle_fs_event()`/idle-timeout transitions |
| WALK-02 | Walking uses cardinal-only grid movement at ~2-3 ticks per cell | `OfficeMap::neighbors()` returns N/E/S/W only; use `WALK_TICKS_PER_CELL = 3` on the existing 10 Hz tick |
| WALK-03 | Collision map derived from furniture layout constants prevents walking through walls/desks | Build a shared office-local map from `CLUSTER_WIDTH`, desk positions, meeting table, plants, cooler, and wall bounds in `render/office.rs` |
| WALK-04 | Walking agents render at their path position, not fixed desk slot | Add persistent `walk_anchor` to `AgentState`; convert anchor -> sprite top-left during render; labels and bubbles follow the anchor |
| WALK-05 | Walk animation suppresses blink cycle during movement | When `agent.walk.is_some()`, render `walk_sprite()` and force `is_blinking = false` during tick |
</phase_requirements>

---

## Standard Stack

### Core

| Library | Version | Purpose | Why Standard |
|---------|---------|---------|--------------|
| Rust std | current toolchain | Tick timing, state transitions, coordinate structs, collections | Existing app architecture is already stdlib-first |
| ratatui | existing (`0.30`) | Buffer rendering, bounds math, label/bubble placement | Already owns all rendering |
| pathfinding | `4.x` | A* route planning on a small grid | Mature crate with the exact `astar` primitive this phase needs; avoids hand-rolled search |

### Supporting

| Library | Version | Purpose | When to Use |
|---------|---------|---------|-------------|
| tempfile | existing dev-dependency | Walking/pathfinding tests with synthetic JSONL sessions | Extend lifecycle tests without new tooling |

**Installation**

Add one dependency:

```toml
[dependencies]
pathfinding = "4"
```

No other new crates are necessary.

---

## Architecture Patterns

### Recommended File Structure

Minimal blast radius:

```text
Cargo.toml                 # add pathfinding = "4"
src/app.rs                 # AgentState walk fields, routing decisions, tick advancement
src/render/office.rs       # shared layout helpers, OfficeMap, moving render positions, label/bubble clamping
src/render/sprites.rs      # existing walk_sprite() reused directly
tests/agent_lifecycle_tests.rs
tests/render_tests.rs
tests/app_tests.rs
```

No separate movement engine is required. If the office geometry helpers become too large for `office.rs`, extract a small shared `office_map.rs`; otherwise keep the layout in one place and export only the helpers needed by `app.rs`.

### Pattern 1: Use Office-Local Anchor Coordinates

**What:** Track each agent on a coordinate system relative to the office furniture cluster, not terminal `Rect` coordinates.

**Why:** `render_office()` recenters the cluster horizontally on every draw. If walking uses absolute buffer coordinates, agents will desync or teleport on resize. Office-local coordinates avoid that completely.

**Important detail:** The pathfinding coordinate should represent the sprite's floor-contact anchor, not the sprite's top-left cell. Current sprites are 7x7; top-left coordinates make collision overly conservative. A foot anchor keeps desk/activity pads intuitive and makes cardinal routing practical.

Recommended representation:

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct GridPos {
    pub x: i16,
    pub y: i16,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AnchorTarget {
    Desk,
    ActivityPad(usize),
}
```

Render transform:

- `anchor.x` / `anchor.y` live in office-local cells
- `sprite_x = cluster_x0 + anchor.x - 3`
- `sprite_y = cluster_y0 + anchor.y - 6`

That transform keeps the current 7x7 front-facing sprites intact and decouples world motion from screen layout.

### Pattern 2: Persist Desk Identity on AgentState

**What:** Give each `AgentState` a stable home desk slot, plus a persistent current anchor.

**Why:** Current rendering implicitly uses `agents[i] -> desk slot i`. That is acceptable for static desk sprites, but walking makes the coupling visible. If an agent is removed or the vector is reordered, the remaining agents will inherit new desks and their routes will silently change.

Recommended additions:

```rust
pub struct AgentState {
    // existing fields...
    pub desk_slot: usize,
    pub walk_anchor: GridPos,
    pub preferred_activity_pad: usize,
    pub walk: Option<WalkState>,
}
```

`desk_slot` should be assigned when the agent is created and stay stable for its lifetime. `walk_anchor` starts at the desk anchor. `preferred_activity_pad` can be deterministic, for example `persona % ACTIVITY_PADS.len()`, which gives a sticky per-session preference without new randomness.

### Pattern 3: Model Only the Current Walk, Not a General Movement System

**What:** Store a small `WalkState` only while the agent is in transit.

Recommended shape:

```rust
pub struct WalkState {
    pub target: AnchorTarget,
    pub path: Vec<GridPos>,          // includes start and goal
    pub next_idx: usize,             // next cell to enter; starts at 1
    pub ticks_until_step: u8,        // 3 -> 2 -> 1 -> move
    pub frame: usize,                // 0 or 1 for walk_sprite()
    pub pending_target: Option<AnchorTarget>,
    pub pending_ticks: u8,           // stability window for reroute
}
```

Recommended constants:

```rust
const WALK_TICKS_PER_CELL: u8 = 3;
const REROUTE_STABILITY_TICKS: u8 = 4;
```

At 10 Hz, `3` ticks per cell is a readable 300 ms/cell and stays inside the required `~2-3 ticks per cell` envelope. Use the existing `tick_counter` cadence; do not add a second movement clock.

### Pattern 4: Derive OfficeMap from Existing Layout Math

**What:** Build a shared `OfficeMap` from the geometry already encoded in `render/office.rs`.

**Why:** WALK-03 explicitly requires the collision map to derive from furniture layout constants, not a duplicated hand-maintained map. The current code already knows:

- `CLUSTER_WIDTH = 52`
- `WALL_ROWS`, `WALL_COLS`
- top and bottom desk rows via `TOP_DESK_ROW_OFFSET`, `BOT_DESK_ROW_OFFSET`
- meeting table size/position
- plant positions
- water cooler position

Recommended API:

```rust
pub struct OfficeMap {
    pub walkable: std::collections::HashSet<GridPos>,
    pub desk_anchors: [GridPos; 8],
    pub activity_pads: [GridPos; 6],
}

impl OfficeMap {
    pub fn neighbors(&self, pos: GridPos) -> impl Iterator<Item = (GridPos, u32)> + '_ {
        const CARDINAL: [(i16, i16); 4] = [(0, -1), (1, 0), (0, 1), (-1, 0)];
        CARDINAL.into_iter().filter_map(move |(dx, dy)| {
            let next = GridPos { x: pos.x + dx, y: pos.y + dy };
            self.walkable.contains(&next).then_some((next, 1))
        })
    }
}
```

**Concrete recommendation:** keep six shared activity pads in the central aisle at a single readable anchor row, rather than distributing them around the bottom of the room. A good initial layout is one row of six anchors across the central work area. That preserves readability and avoids overlap with the bottom desks.

Recommended first pass:

- 8 desk anchors derived from existing desk slot sprite positions
- 6 activity pads in the aisle / meeting-table band
- walls, desks, meeting table, plants, and cooler blocked
- whiteboard does not need a separate blocker because the wall boundary already excludes it

### Pattern 5: Plan Routes with A* and Manhattan Heuristic

**What:** Use `pathfinding::prelude::astar` over `OfficeMap::neighbors()`.

**Why:** The grid is tiny, cardinal-only, and static per frame. This is exactly the case A* handles cleanly. The `pathfinding` crate already exposes the right interface and keeps the implementation small.

Use:

```rust
use pathfinding::prelude::astar;

fn manhattan(a: GridPos, b: GridPos) -> u32 {
    a.x.abs_diff(b.x) as u32 + a.y.abs_diff(b.y) as u32
}

let result = astar(
    &start,
    |pos| office_map.neighbors(*pos),
    |pos| manhattan(*pos, goal),
    |pos| *pos == goal,
);
```

Notes:

- `astar` returns the full path, including `start` and `goal`
- movement should start from `next_idx = 1`
- if the path is `None`, leave the agent where it is and retry on the next stable state transition; do not panic or snap

### Pattern 6: Route on Target-State Changes, Not on Every Tick

**What:** Convert the agent's coarse desired destination into either `Desk` or `ActivityPad(n)` and only replan when that target changes or becomes invalid.

Suggested target policy:

- `Idle` and `Waiting` -> `Desk`
- `Reading`, `Coding`, `Running` -> `ActivityPad`
- `Error` -> `Desk` unless a future design wants error wandering

Suggested pad selection policy:

1. Try `preferred_activity_pad` if free
2. Otherwise choose the nearest free pad by Manhattan distance from current anchor
3. Tie-break by pad index for deterministic behavior
4. If no pads are free, stay at the current anchor and retry after the stability window

This matches the locked "sticky preference" decision without introducing random-looking pad churn.

### Pattern 7: Finish the Current Cell Before Rerouting

**What:** Mid-walk state changes should not replace the path immediately. Queue the new target, then apply it only after the current step completes and the new target has remained stable for a few ticks.

Suggested tick logic:

1. Determine desired target from `agent.activity`
2. If walking and desired target differs from `walk.target`, store it in `pending_target`
3. Increment `pending_ticks` while the target stays the same
4. Once `pending_ticks >= REROUTE_STABILITY_TICKS` and `ticks_until_step == 0`, rebuild the path from the current anchor

Because movement is cell-based, "finish the current grid cell" is naturally satisfied by waiting until the next step boundary.

### Pattern 8: Render from walk_anchor First, Desk Slot Second

**What:** `render_agents()` should use `agent.walk_anchor` as the source of truth for sprite, label, and speech-bubble placement.

Current code path:

- desk slot is chosen by render index
- sprite always draws at `cluster_x0 + slot.desk_x`, `slot.sprite_y`
- label always uses `slot.label_y`
- speech bubble uses the desk sprite position

Phase 8 render path:

1. Resolve `anchor = agent.walk_anchor`
2. Convert to sprite top-left (`anchor -> sprite_x/sprite_y`)
3. If walking, render `walk_sprite(agent.persona, walk.frame)`
4. Otherwise render `pose_sprite(agent.persona, activity.pose_index(), agent.is_blinking)`
5. Center the label on the current sprite, not on `SLOT_WIDTH`
6. Clamp label/bubble X inside the interior office bounds
7. Bubble still chooses above/below, but with horizontal clamping

That directly satisfies WALK-04 and the moving-agent UI rules from the context.

### Pattern 9: Suppress Blink by State, Not by Accident

**What:** Walking must explicitly disable blink.

Do both:

1. In `tick()`, if `agent.walk.is_some()`, set `agent.is_blinking = false`
2. In `render_agents()`, choose `walk_sprite()` whenever walking is active

That prevents accidental blink reappearance if a future render branch reuses `pose_sprite()`.

### Pattern 10: Freeze In-Flight Walks on Fade-Out

**What:** When a session times out while walking, stop route progression and fade the agent from its current anchor.

Why this is correct:

- It matches the locked decision
- It avoids a last-second teleport back to the desk
- It keeps fade logic untouched, because fade already works on the rendered sprite position

Implementation: when `fading_out` becomes `true`, clear `agent.walk` but leave `agent.walk_anchor` unchanged.

---

## Don't Hand-Roll

| Problem | Don't Build | Use Instead | Why |
|---------|-------------|-------------|-----|
| Grid search | Custom A* or BFS implementation | `pathfinding::prelude::astar` | Mature, tiny integration, fewer correctness bugs |
| Screen-space movement | Store absolute terminal coords in `AgentState` | Office-local anchor coords + render transform | Resizes otherwise break walking |
| Full 7x7 collision body | Bounding-box collision per sprite cell | Foot-anchor path grid + furniture blockers | Simpler and actually fits the current layout |
| Dynamic crowd simulation | Agent-agent steering / reservations | Static furniture map + exclusive destination pads | Out of scope and much higher complexity |
| Duplicate layout data | Separate hardcoded walk map unrelated to renderer | Derive `OfficeMap` from `office.rs` constants/helpers | WALK-03 requires geometry consistency |

**Key insight:** this phase is not "make a general office game." It is "let state changes move sprites through a fixed scene cleanly."

---

## Common Pitfalls

### Pitfall 1: Using `agents[i]` as Both Desk Identity and Render Position

**What goes wrong:** An agent's home desk changes if the vector order changes after a removal or insertion. That becomes very obvious once routes originate from desks.

**Why it happens:** `render_agents()` currently enumerates `agents` and maps index to `desk_slots()`.

**How to avoid:** Add `desk_slot` to `AgentState` and stop using render index as identity. Render index should only control draw order, not home location.

**Warning signs:** An agent fades out and another agent's next route starts from a different desk than before.

### Pitfall 2: Planning in Terminal Coordinates

**What goes wrong:** A terminal resize causes walking agents to shift relative to the office or route through walls.

**Why it happens:** `cluster_x0` is recalculated from `area.width` on every draw.

**How to avoid:** Keep `walk_anchor` in office-local coordinates and only apply the `cluster_x0` transform in the renderer.

**Warning signs:** Walking paths differ between 80x24 and wider terminals.

### Pitfall 3: Treating the Sprite Top-Left as the Path Node

**What goes wrong:** The 7x7 footprint appears to collide with nearly everything, especially the meeting table and bottom desk row. The central work area becomes unusable.

**Why it happens:** Front-facing sprites are visually tall; their top-left is not the semantic floor position.

**How to avoid:** Pathfind on a foot anchor and render from `anchor -> top-left`.

**Warning signs:** A* returns no path for obvious desk-to-aisle moves.

### Pitfall 4: Rerouting Every Tick During Noisy Tool Updates

**What goes wrong:** Agents visibly zig-zag or reverse direction immediately when JSONL events alternate between `Reading`, `Coding`, `Running`, and `Idle`.

**Why it happens:** `handle_fs_event()` can receive multiple updates quickly, and all active working activities map to the same "working zone" concept for this phase.

**How to avoid:** Route only on target-zone changes (`Desk` vs `ActivityPad`) and apply a short `REROUTE_STABILITY_TICKS` gate.

**Warning signs:** Agents twitch in place even though they remain broadly "working."

### Pitfall 5: Desk-Anchored Bubbles and Labels

**What goes wrong:** The sprite moves, but the label and bubble stay over the desk or get clipped offscreen.

**Why it happens:** Current label and bubble math depends on `slot.label_y` and raw `sprite_x` from the desk slot.

**How to avoid:** Compute label and bubble from the live `walk_anchor` transform and clamp inside the office interior.

**Warning signs:** Bubble tail points at empty floor while the sprite is moving.

### Pitfall 6: Blink Continuing Under walk_sprite()

**What goes wrong:** The renderer picks walk frames, but `is_blinking` still toggles, creating inconsistent state or future regressions if pose rendering is reused.

**Why it happens:** Blink is currently global and tick-driven for every agent.

**How to avoid:** Explicitly force `is_blinking = false` while `walk.is_some()`.

**Warning signs:** Tests pass visually today, but internal state says a walking agent is blinking.

### Pitfall 7: Activity-Pad Reservation Without Tie-Break Rules

**What goes wrong:** Two agents choose the same pad or keep swapping pads when one becomes busy.

**Why it happens:** "Pick any free pad" is underspecified.

**How to avoid:** Use deterministic ordering: preferred pad first, then nearest free, then lowest index.

**Warning signs:** Consecutive runs with the same session layout produce different walking patterns.

---

## Code Examples

Verified patterns from the current codebase, plus the recommended adaptation points for Phase 8:

### Existing Tick Ownership

```rust
// Source: src/app.rs
pub const SIM_TICK: Duration = Duration::from_millis(100);

pub fn tick(&mut self) {
    // drains watcher events
    // updates inactivity state
    // updates bubble timers and blink cycle
    // updates fade / flash
}
```

**Phase 8 implication:** walking should plug into `tick()` beside blink/bubble/fade. No new timer thread and no render-driven simulation.

### Existing Desk-Coupled Render Path

```rust
// Source: src/render/office.rs
for (i, agent) in agents.iter().take(displayed).enumerate() {
    let slot = &slots[i];
    let sprite_x = cluster_x0 + slot.desk_x;
    let sprite_y = slot.sprite_y;
    let label_y = slot.label_y;
    let pose = agent.activity.pose_index();
    let sprite = sprites::pose_sprite(agent.persona, pose, agent.is_blinking);
    sprites::render_sprite(sprite, sprite_x, sprite_y, buf);
}
```

**Phase 8 change:** replace `slot`-derived sprite position with `agent.walk_anchor`-derived sprite position. Keep `desk_slots()` only for static desk anchors and furniture rendering.

### Recommended AgentState Extension

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct GridPos {
    pub x: i16,
    pub y: i16,
}

pub struct WalkState {
    pub target: AnchorTarget,
    pub path: Vec<GridPos>,
    pub next_idx: usize,
    pub ticks_until_step: u8,
    pub frame: usize,
    pub pending_target: Option<AnchorTarget>,
    pub pending_ticks: u8,
}

pub struct AgentState {
    // existing fields...
    pub desk_slot: usize,
    pub walk_anchor: GridPos,
    pub preferred_activity_pad: usize,
    pub walk: Option<WalkState>,
}
```

This matches the current project style: state lives on `AgentState`, with explicit primitive fields rather than indirect handles or generic components.

### Recommended A* Route Builder

```rust
use pathfinding::prelude::astar;

fn plan_route(map: &OfficeMap, start: GridPos, goal: GridPos) -> Option<Vec<GridPos>> {
    astar(
        &start,
        |pos| map.neighbors(*pos),
        |pos| pos.x.abs_diff(goal.x) as u32 + pos.y.abs_diff(goal.y) as u32,
        |pos| *pos == goal,
    )
    .map(|(path, _cost)| path)
}
```

This is the correct complexity level for a fixed office grid. No weighted terrain and no diagonal branches are required.

### Recommended Tick Advancement

```rust
if let Some(walk) = &mut agent.walk {
    agent.is_blinking = false;
    walk.frame = (walk.frame + 1) % 2;

    if walk.ticks_until_step > 0 {
        walk.ticks_until_step -= 1;
    }

    if walk.ticks_until_step == 0 {
        if let Some(next) = walk.path.get(walk.next_idx).copied() {
            agent.walk_anchor = next;
            walk.next_idx += 1;
            walk.ticks_until_step = WALK_TICKS_PER_CELL;
        } else {
            agent.walk = None; // arrived
        }
    }
}
```

This keeps movement discrete and readable while still giving the walk frames visible animation every tick.

### Recommended Moving Render Branch

```rust
let anchor = agent.walk_anchor;
let sprite_x = cluster_x0 as i16 + anchor.x - 3;
let sprite_y = cluster_y0 as i16 + anchor.y - 6;

let sprite = if let Some(walk) = &agent.walk {
    sprites::walk_sprite(agent.persona, walk.frame)
} else {
    sprites::pose_sprite(agent.persona, agent.activity.pose_index(), agent.is_blinking)
};
```

From there, labels and bubbles should also use `sprite_x`/`sprite_y` derived from the same anchor.

### Existing Bubble Placement Needs Horizontal Clamp

```rust
// Source: src/render/office.rs
let bubble_x = sprite_x.saturating_add(3).saturating_sub(bubble_w / 2);
let render_above = above_y >= area.top().saturating_add(WALL_ROWS);
```

**Phase 8 addition:** clamp `bubble_x` into the interior office bounds:

```rust
let bubble_min_x = area.left() + WALL_COLS;
let bubble_max_x = area.right().saturating_sub(WALL_COLS + bubble_w);
let bubble_x = raw_bubble_x.clamp(bubble_min_x, bubble_max_x);
```

Without that clamp, moving bubbles will crop against the side walls.

---

## State of the Art

| Old Approach | Recommended Phase 8 Approach | Why It Wins |
|--------------|------------------------------|-------------|
| Static desk-bound sprite render | Anchor-based render position | Reuses existing render loop while unlocking movement |
| No path layer | `OfficeMap` derived from current layout constants | Geometry stays truthful to the actual office |
| Hash/persona only on `AgentState` | `desk_slot` + `walk_anchor` + optional `WalkState` | Makes movement state explicit and testable |
| Pose-only rendering | `walk_sprite()` when in transit, `pose_sprite()` otherwise | The assets already exist; Phase 8 should consume them |
| Global blink tick for all agents | Blink disabled while `walk.is_some()` | Avoids WALK-05 regressions |

**External current practice**

- Rust TUI apps still commonly keep simulation in a single tick loop and render from current state instead of introducing a scene graph
- `pathfinding` 4.x remains a standard lightweight choice for grid A* in Rust
- On small fixed maps, deterministic tie-breaking and local coordinate systems are preferred over heavy navigation frameworks

**Deprecated / avoid**

- Hardcoded waypoint scripts that ignore furniture
- Screen-space positions stored in state
- Full crowd simulation for agents that only need state-zone walking

---

## Open Questions

1. **How many activity pads should ship in the first implementation?**
   - What we know: pads must be exclusive and live in the central aisle / meeting-table band.
   - Recommendation: start with 6 pads. That is enough for a lively office, preserves readability, and is easier to validate than trying to fit 8 moving agents into the same center band.

2. **What should happen if all activity pads are occupied?**
   - What we know: the agent should not snap back or choose an occupied pad.
   - Recommendation: keep the agent at its current anchor, keep its target as "working zone wanted," and retry pad selection after the stability window. This is the only acceptable stall case.

3. **Should pad preference update when an alternate pad is chosen?**
   - What we know: the session needs a sticky preference so movement feels intentional.
   - Recommendation: no. Keep `preferred_activity_pad` fixed for the session; alternate pads are temporary fallbacks only.

4. **Should walking agents receive a visual effect beyond frame animation?**
   - What we know: the context wants subtle extra motion emphasis.
   - Recommendation: add a small `BOLD` modifier to the walking sprite tint or label only while moving. Do not add extra particles, trails, or floor markers in this phase.

---

## Validation Architecture

### Test Framework

| Property | Value |
|----------|-------|
| Framework | Rust built-in (`cargo test`) |
| Config file | none beyond Cargo test discovery |
| Quick run command | `cargo test --test agent_lifecycle_tests --test render_tests 2>&1` |
| Full suite command | `cargo test 2>&1` |

### Phase Requirements -> Test Map

| Req ID | Behavior | Test Type | Automated Command | File Exists? |
|--------|----------|-----------|-------------------|-------------|
| WALK-01 | Idle <-> Working transitions create a route between desk and activity zone | integration | `cargo test --test agent_lifecycle_tests walking_route_created_on_state_change` | ✅ existing file |
| WALK-01 | Reroute waits for current cell completion + stability window | integration | `cargo test --test agent_lifecycle_tests walking_reroute_after_stability_window` | ✅ existing file |
| WALK-02 | Route neighbors are cardinal only; no diagonal path cells | unit | `cargo test office_map_neighbors_cardinal_only` | ✅ add in `src/render/office.rs` tests |
| WALK-02 | Step cadence advances one cell every 3 ticks | integration | `cargo test --test app_tests walking_advances_every_three_ticks` | ✅ existing file |
| WALK-03 | OfficeMap blocks desks, walls, meeting table, plants, cooler | unit | `cargo test office_map_blocks_furniture_cells` | ✅ add in `src/render/office.rs` tests |
| WALK-03 | Desk/activity anchors are on walkable cells | unit | `cargo test office_map_anchors_walkable` | ✅ add in `src/render/office.rs` tests |
| WALK-04 | Moving sprite renders away from its desk slot | render | `cargo test --test render_tests moving_agent_renders_at_walk_anchor` | ✅ existing file |
| WALK-04 | Labels and bubbles follow/clamp with moving sprite | render | `cargo test --test render_tests moving_bubble_and_label_follow_anchor` | ✅ existing file |
| WALK-05 | Walking uses walk frames and suppresses blink | render/unit | `cargo test --test render_tests walking_uses_walk_sprite_and_no_blink` | ✅ existing file |
| WALK-05 | After arrival, blink resumes on the normal schedule | integration | `cargo test --test app_tests blink_resumes_after_walk_completion` | ✅ existing file |

### Sampling Rate

- **Per task commit:** `cargo test --test app_tests --test render_tests`
- **Per wave merge:** `cargo test`
- **Phase gate:** full suite green plus `cargo run -- --debug` manual visual check

### Manual Verification Checklist

1. Launch `office-minions --debug`
2. Confirm working agents leave desks and return on idle transitions
3. Confirm no diagonal motion occurs
4. Confirm moving sprites route around desks and the meeting table
5. Confirm speech bubbles remain attached to moving agents and stay within bounds
6. Confirm walking agents do not blink mid-walk
7. Confirm a fading-out moving agent disappears from its current position, not from the desk

### Wave 0 Gaps

- [ ] `src/render/office.rs` needs pure layout/map tests for blockers and anchor validity
- [ ] `tests/agent_lifecycle_tests.rs` needs route/reroute/fade-while-walking coverage
- [ ] `tests/render_tests.rs` needs moving-anchor render assertions
- [ ] `tests/app_tests.rs` needs cadence and blink-resume assertions

---

## Sources

### Primary (HIGH confidence)
- `src/app.rs` — `AgentState`, `handle_fs_event()`, `advance_mock_events()`, `tick()`, existing timing constants
- `src/render/office.rs` — desk geometry, meeting table/walls/furniture positions, current sprite/label/bubble placement, status bar and layout constants
- `src/render/sprites.rs` — existing `walk_sprite()`, `pose_sprite()`, blink constants, 7x7 sprite dimension
- `src/render/mod.rs` — resize-dependent centering boundary through `render_office(area, ...)`
- `.planning/phases/08-walking-animations/08-CONTEXT.md` — locked phase decisions and UI behavior rules
- `.planning/REQUIREMENTS.md` — WALK-01 through WALK-05
- `.planning/STATE.md` — prior decision that `walk_pos` belongs on `AgentState` and `pathfinding = "4"` is the only new dependency
- `.planning/ROADMAP.md` — phase goal and success criteria

### Secondary (MEDIUM confidence)
- `.planning/phases/06-project-directory-filter/06-RESEARCH.md` — established GSD research structure
- `.planning/phases/07-sprite-redesign/07-RESEARCH.md` — recent style, validation sections, and sprite integration details
- `.planning/todos/pending/2026-03-12-animate-sprites-walking-around-office-when-working.md` — earlier intent for desk <-> activity-zone motion

### External Primary (HIGH confidence)
- `docs.rs/pathfinding` — current 4.x crate documentation for `pathfinding::prelude::astar`

---

## Metadata

**Confidence breakdown**

- Architecture patterns: HIGH — all recommendations are derived from the current app loop and renderer structure
- Collision-map approach: HIGH — furniture geometry is directly readable from `render/office.rs`
- Dependency recommendation: HIGH — one small, mature crate matches the existing state decision and avoids hand-rolled search
- Exact pad coordinates: MEDIUM — final numbers still need a debug render smoke test against the current office layout
- Visual walking emphasis: MEDIUM — low-risk modifier recommendation, but final feel still needs terminal validation

**Research date:** 2026-03-14
**Valid until:** 2026-06-14
