# Feature Research

**Domain:** TUI agent/process visualization — ASCII pixel-art office with real-time JSONL monitoring
**Researched:** 2026-03-14
**Milestone:** v1.1 Sprite Improvements (subsequent milestone, builds on v1.0)
**Confidence:** HIGH (sprite techniques from libtsprites + Unicode art ecosystem), HIGH (A* from pathfinding crate docs.rs v4.15.0), HIGH (path filtering from existing codebase analysis + Claude Code JSONL structure), MEDIUM (walking animation conventions from roguelike patterns)

---

## Scope Note

This document focuses exclusively on the **three new features** for v1.1. The v1.0 feature landscape (table stakes, speech bubbles, status bar, etc.) is documented in the original FEATURES.md from 2026-03-12. Do not re-implement or re-research those.

**New features:**
1. Redesigned sprites — more detailed, colourful character art
2. Walking animations — A* pathfinding between office locations on state change
3. Project directory filter — show only agents matching the current working directory

---

## Feature Landscape

### Table Stakes for v1.1 (Regression Risks)

Features that must keep working from v1.0. Sprite and movement changes create regression risk here.

| Feature | Why at Risk | Complexity | Notes |
|---------|-------------|------------|-------|
| Fade-in / fade-out on agent entry/exit | Walking code adds a new animation state; fade must compose with it, not conflict | LOW | Walking and fading are independent fields on AgentState. Keep fade_progress separate from walk state. Walking agents can also be fading in. |
| Speech bubbles appearing on activity change | If walking is triggered by activity change, bubbles and walk trigger on the same event | LOW | Both are fine — emit bubble AND start walk on the same state transition. No conflict. |
| 5x5 sprite rendering at correct desk positions | Larger sprites (if chosen) change desk slot geometry and hit the 8-slot max layout | MEDIUM | Desk slot pixel budgets are hardcoded. Changing sprite dimensions requires auditing SLOT_WIDTH, TOP_DESK_ROW_OFFSET, BOT_DESK_ROW_OFFSET in office.rs. |
| Blink animation (staggered per agent) | Blink uses pose index; walking adds new pose states (walk frames) that must not break blink | LOW | Blink variants are stored separately in BLINK_POSES. Walking poses need their own blink variants or blink suppression during walk. |
| Status bar agent count and activity labels | Filter means fewer agents shown; status bar must still show only filtered agents | LOW | Status bar should source from the same filtered agent list, not the raw discovered list. |

---

### Table Stakes (Users Expect from the New Features)

Features that feel incomplete or broken if missing from the described capability.

| Feature | Why Expected | Complexity | Notes |
|---------|--------------|------------|-------|
| Sprites visually distinguishable from each other | If redesigned sprites look the same, the redesign has no value | MEDIUM | Each of the 6 personas must differ in silhouette (hair height/shape, accessory) AND color. Color alone is insufficient at 5x5. An accessory (hat, glasses, headphones) creates silhouette variance. |
| Sprites readable at small terminal sizes | Sprites render in a minimum ~60x20 terminal. At that size, 5x5 already fills ~8% of height per agent | LOW | Design constraint: new sprites must remain recognizable at 5x5. Going larger (7x7) requires careful desk slot geometry audit. |
| Walk animation has visible frames (not instant teleport) | Users expect movement to look like movement, not a jump cut | HIGH | Minimum 2 walk frames (left-foot-forward, right-foot-forward) cycling. At 30fps render / 10Hz sim, each frame shows for ~3 sim ticks = visually smooth. 4 frames is the roguelike convention for a walk cycle. |
| Agents return to their desk when idle | Roguelikes and pixel-agents both establish "home position" semantics. Walking away with no return looks buggy | MEDIUM | The state machine needs: idle transition → pathfind to desk. On arrival at desk, switch to idle pose at desk position. |
| Project filter only shows agents matching the working directory | The filter must be exact enough to be useful. Showing all agents for a parent directory defeats the purpose | LOW | Match on the full absolute `cwd` path from the JSONL — not the display name. `std::env::current_dir()` gives the invocation CWD. Match JSONL cwd starts_with or == to filter. |
| Filter is opt-in / opt-out without restart | Users switching projects expect to toggle filtering without killing and restarting the TUI | MEDIUM | A `--project` flag for explicit path, and auto-detect from `$CWD` as default. Or add a runtime toggle (`p` key) to switch between "all agents" and "current project only." |
| An empty office after filter is a valid state | If no agents match the project, the office should show an empty room, not crash or show wrong agents | LOW | Same logic as "no agents discovered" path — already handled in v1.0. No new code needed here, only test coverage. |

---

### Differentiators (Competitive Advantage)

Features that elevate v1.1 beyond a maintenance release into a meaningful improvement.

| Feature | Value Proposition | Complexity | Notes |
|---------|-------------------|------------|-------|
| Walk routes that look natural (avoid furniture) | A* on a collision grid produces paths that curve around desks and the meeting table. Random jumps or straight lines through furniture look broken. The routing IS the animation's quality signal. | HIGH | Requires an `OfficeGrid` struct: a 2D bool array marking walkable vs. blocked cells. Furniture (desks, meeting table, walls) is blocked. Floor and aisle cells are walkable. The A* runs on this grid with (u16, u16) as the node type and Manhattan heuristic. `pathfinding` crate v4.15.0 provides `astar`. |
| "Going to work" micro-narrative | When an agent transitions Idle→Working, they stand up, walk toward a whiteboard or the center aisle, then start their activity pose. This 1-2 second walk creates a micro-story: "they got a task and went to the whiteboard." It makes state changes feel intentional. | HIGH | Destination can be one of a few fixed "working spots" (whiteboard area, meeting table, aisle). Assign the nearest available spot. Walk → arrive → switch to activity pose. |
| Distinctive, colourful chibi art that holds up at 5x5 | The existing sprites already use Skin/Hair/Shirt/Accessory tiers. The redesign opportunity is: add more hair shape variety (not just top-row), use brighter clothing palettes, and ensure each persona's accessory is visible in the idle pose. | MEDIUM | The key insight: at 5x5, a one-cell accessory (hat, glasses, headphones, tie, crown) changes silhouette enough to distinguish personas. Brighter RGB values (`0xFF` range vs. `0xCC` range) read better at small size. |
| Sub-pixel interpolation on walk position | The v1.0 codebase already uses `f32 fade_progress` for sub-tick interpolation. Extending this to `f32 walk_progress` (0.0 to 1.0 within a single cell transition) enables sprite positions that land between character cells, using the existing `UPPER`/`LOWER` half-block trick for vertical sub-cell positioning. | HIGH | This is a "nice-to-have" differentiator, not required. At 10Hz sim with 30fps render, the walk already looks smooth without sub-pixel math. Defer unless the walk looks choppy after basic implementation. |
| Per-persona "working destination" variety | If all 6 personas always walk to the same spot, the office feels mechanical. Assigning different preferred "working zones" per persona (persona 0 likes the whiteboard, persona 3 likes the meeting table) makes the office feel inhabited by distinct characters. | LOW | Simple: precompute a preferred destination array indexed by persona. On Idle→Working transition, use that persona's preferred spot if unoccupied, otherwise nearest free spot. |

---

### Anti-Features (Commonly Requested, Often Problematic)

| Feature | Why Requested | Why Problematic | Alternative |
|---------|---------------|-----------------|-------------|
| Smooth sub-pixel walk (float positions) | Looks more polished in game engines | Terminal cells are integer-positioned; ratatui's `Buffer` is indexed by `(u16, u16)`. Half-block tricks give one bit of vertical sub-cell precision but not horizontal. True float positions require a custom renderer that most terminals cannot guarantee to render consistently. | Use walk frames (4 per cycle) at integer cell positions. Combined with 10Hz ticks, this looks smooth without float complexity. |
| Collision between agents (agents avoid each other) | Feels more realistic | Agent-to-agent collision requires cooperative multi-agent pathfinding (e.g. windowed hierarchical cooperative A*). This is a research-grade problem. With 8 agents and a small grid, the solution space explodes. Also: at 5x5 sprites on a ~44-wide grid, overlapping agents are unavoidable and acceptable visually. | Let agents overlap. Roguelikes allow overlap; users understand it. Add a z-order so the last-moved agent renders on top. |
| Walking animation for every tiny state change | "Micro-responsiveness" — walk on every tool call | At 10Hz, tool calls come fast (especially file reads). Walking for every event means the agent never reaches its destination. The office looks jittery and chaotic. | Walk only on significant state transitions: Idle→Working and Working→Idle. Suppress walking for activity changes within the same status (e.g. Coding→Reading both stay Working). |
| Configurable sprite sizes (user-adjustable) | Power-user flexibility | Sprite size is tightly coupled to desk slot geometry, CLUSTER_WIDTH, and SLOT_WIDTH constants in office.rs. Making size configurable means parameterizing the entire rendering pipeline, which is a rewrite. | Support one larger size (7x7 or 9x9) as a design decision at build time. If user demand is high, add a `--large-sprites` flag later. |
| Live sprite editing in the TUI | "Customization" | This is a TUI sprite editor, a separate product. It would dominate the codebase and has nothing to do with agent monitoring. | Sprites are const arrays in sprites.rs. Advanced users can fork and edit them directly. |
| Project filter as a config file | Persistence across sessions | Adds a config file format, parsing, and location decisions (XDG? ~/.config/office-minions/config.toml?) for a feature that CWD already solves naturally. Running `office-minions` from the project directory is the ergonomically correct default. | Use `std::env::current_dir()` as the default filter. `--project <PATH>` as an explicit override. Both are zero-config. |

---

## Feature Dependencies

```
[Redesigned Sprites]
    └──requires──> [SpriteCell / Sprite type aliases — EXISTING]
    └──requires──> [POSES[6][3] and BLINK_POSES[6][3] arrays — EXISTING, to be replaced]

[Walking Animations]
    └──requires──> [OfficeGrid (collision map)] — NEW, must be built first
    └──requires──> [AgentWalkState (path + frame counter)] — NEW field on AgentState
    └──requires──> [pathfinding crate v4.15.0 — NEW dependency]
    └──enhances──> [Redesigned Sprites] (walk frames are additional poses)
    └──enhances──> [Fade animations — EXISTING] (compose cleanly)

[Project Directory Filter]
    └──requires──> [cwd stored in SessionInfo — EXISTING]
    └──requires──> [std::env::current_dir() — stdlib, no new dep]
    └──enhances──> [--watch-dir CLI flag — EXISTING] (filter is downstream of discovery)
    └──conflicts-with──> [MAX_AGENTS cap at 8] (filtering may show fewer than 8; that is correct behaviour)
```

### Dependency Notes

- **Walking requires OfficeGrid first:** The A* pathfinder needs a walkable/blocked map. This must be derived from the same furniture layout constants in office.rs (CLUSTER_WIDTH, desk positions, etc.). Build OfficeGrid before wiring pathfinding.
- **Redesigned sprites are independent:** The sprite arrays in sprites.rs have no dependencies on walking or filtering. They can be redesigned and shipped independently before the other two features land.
- **Project filter is independent:** It operates at the discovery/scan level in jsonl.rs, before any rendering or animation. It adds a filter step to scan_claude_projects or to the App's agent list — no coupling to sprites or walking.
- **Walking enhances redesigned sprites:** Walk poses (left-foot, right-foot) are additional entries in the POSES array. Redesigning sprites first means walk frames get the new color palette automatically.
- **Walking must not break fade:** AgentState.fade_progress and the new walk_state are orthogonal fields. An agent can be walking and fading in simultaneously (new agent spawned and immediately assigned a task).

---

## MVP Definition

This is a subsequent milestone (v1.1), not an initial MVP. "MVP" here means the minimum that makes v1.1 shippable.

### Ship with v1.1

- [x] Redesigned sprites — all 6 personas with clearer silhouettes and brighter palettes (MEDIUM)
- [x] Walk animation on Idle↔Working transitions only — 4-frame cycle, A* on OfficeGrid (HIGH)
- [x] Project directory filter via `--project <PATH>` flag with `$CWD` as the default auto-detect (LOW)

### Add After v1.1 Ships (v1.2 candidates)

- [ ] Sub-pixel vertical walk interpolation via half-block trick — add if walk looks choppy in practice
- [ ] Per-persona preferred working destination — low complexity, nice polish, not critical
- [ ] Runtime filter toggle (`p` key) — add when users report needing to switch context without restart
- [ ] Walk animation on Waiting state (agent walks to "waiting" spot near whiteboard) — extends the narrative but adds complexity

### Future Consideration (v2+)

- [ ] 7x7 or 9x9 sprite variants — requires desk geometry refactor; demand must be validated first
- [ ] Sub-agent spawn walking (parent→child linked movement) — depends on sub-agent tracking from v1.0 which is already present but complex to animate
- [ ] Cooperative multi-agent pathfinding — research-grade problem, defer indefinitely

---

## Feature Prioritization Matrix

| Feature | User Value | Implementation Cost | Priority |
|---------|------------|---------------------|----------|
| Redesigned sprites | HIGH — core visual quality | MEDIUM — sprite array replacement, no architecture change | P1 |
| Walking animations (basic, 4-frame) | HIGH — makes office feel alive | HIGH — OfficeGrid + A* + new AgentState fields + walk pose frames | P1 |
| Project directory filter (--project flag + CWD auto) | HIGH — eliminates noise for focused work | LOW — add filter step in discovery + one CLI arg | P1 |
| Walk animation for Waiting state | MEDIUM — adds richness | MEDIUM — same infrastructure, additional destination logic | P2 |
| Sub-pixel walk interpolation | LOW — marginal visual improvement | HIGH — custom renderer complexity | P3 |
| Runtime filter toggle | MEDIUM — UX convenience | MEDIUM — key handler + state toggle | P2 |
| Per-persona preferred working spots | LOW — polish | LOW — single lookup array | P2 |

**Priority key:**
- P1: Must have for v1.1 launch
- P2: Should have, add when P1 is solid
- P3: Nice to have, future consideration

---

## Implementation Notes by Feature

### Feature 1: Redesigned Sprites

**What changes:** Replace the 6 × 3 POSES and BLINK_POSES const arrays in `src/render/sprites.rs`. The type aliases (`SpriteCell`, `Sprite`) remain identical. The rendering call site in `office.rs` does not change.

**Key design constraint:** 5x5 grid uses 5 columns × 5 rows of terminal cells. In a monospaced terminal, cells are ~2:1 height:width ratio, making them appear taller than wide. Design sprites on a canvas that reflects this (10px wide × 5px tall if treating each row as a double-height pixel). Row 0 = hair/hat, rows 1-2 = face, row 3 = torso, row 4 = legs/base.

**Silhouette differentiation:** Each persona needs at least one unique cell in the top row (hair shape) or a visible accessory (hat adds 1 cell height above hair). At 5x5, the top row is the highest-information position. Vary: tall hair vs. short hair, hat vs. no hat vs. hair colour alone is insufficient.

**Colour brightness:** Current palette uses mid-range RGB (e.g., `SKIN_A: 0xFF,0xCC,0x99` is fine, but `SHIRT_BLUE: 0x30,0x60,0xC0` is quite dark). Brighter shirt colors (values closer to `0x80`-`0xFF`) read better against the floor background (`FLOOR_LIGHT` / `FLOOR_DARK`) which uses subtle neutrals.

**Walk frames:** Two walk poses per persona per activity are sufficient (stride-left, stride-right). These are added as additional POSES array entries indexed by walk frame (0 or 1). No blink variants needed for walk frames — the walk duration is short enough that blinking mid-walk is not visible.

---

### Feature 2: Walking Animations with A* Pathfinding

**OfficeGrid construction:** Derive a `[[bool; W]; H]` grid from the same constants used in office.rs. Blocked cells: wall columns (WALL_COLS from each side), wall rows (WALL_ROWS), each desk footprint (5 cells wide × 2 cells tall per the render_desk function), meeting table footprint. Walkable: floor cells in the aisle.

**A* node type:** `(u16, u16)` — terminal column and row. Must implement `Eq + Hash + Clone`. Manhattan distance heuristic: `(dx.abs() + dy.abs()) as u16`. Cost per step: 1.

**Pathfinding crate:** `pathfinding = "4"` in Cargo.toml. Use `pathfinding::directed::astar::astar`. No new major dependencies beyond this one crate. The crate is pure Rust, no_std compatible, and has no transitive dependencies.

**AgentState changes:** Add `walk_state: Option<WalkState>` where `WalkState` holds the A*-computed path (`Vec<(u16, u16)>`), the current path index, and the per-step tick counter. When `walk_state` is `Some`, render the agent at the current path position instead of the desk position.

**Trigger:** On `ToolActivity` transition from `Idle → Working` or `Working → Idle`, compute a path from the current position to the destination (a "working spot" or the desk slot). Set `walk_state`. On `Tick`, advance the path position by 1 cell per N ticks (e.g. 2 ticks per cell = 5 cells/second at 10Hz = walks across the office in ~2-3 seconds for a typical path). On path completion, clear `walk_state`.

**Working destinations:** Define 3-4 fixed destinations in the office coordinate space (e.g., whiteboard area, left of meeting table, right of meeting table, near the plant). Assign by `persona % destinations.len()` for determinism.

**Render change:** In `render_agents`, if `agent.walk_state.is_some()`, use the walk position instead of the desk slot position for sprite rendering. The desk slot still draws the desk furniture (static), just no agent sprite at it.

---

### Feature 3: Project Directory Filter

**How Claude Code stores the cwd:** Each JSONL entry has a `cwd` field with the absolute path of the project directory at the time of writing. The v1.0 `extract_project_name_from_file` function already reads this. The `project_name` stored in `AgentState` is just the last path component (e.g., `"my-project"`). For filtering, the full `cwd` path is needed, not just the display name.

**Filter logic:** On discovery (in `scan_claude_projects`), after extracting the `cwd`, check if it matches the filter path. "Matches" should be an exact string equality on the canonical absolute path (both paths canonicalized with `std::fs::canonicalize` to resolve symlinks). Prefix matching risks false positives (e.g., `/projects/foo` matching `/projects/foobar`).

**CLI interface:** Add `--project <PATH>` argument to `CliArgs`. When `Some(path)` is provided, use it as the filter. When `None`, use `std::env::current_dir()` as the default to auto-detect the project. Add a `--all` flag to disable filtering entirely (show all agents, the v1.0 default behaviour).

**Backward compatibility:** The `--all` flag preserves v1.0 behaviour. Users who do not pass `--project` get CWD-based auto-filtering, which is the intended v1.1 default. Users who explicitly want all agents pass `--all`.

**SessionInfo change:** Add `cwd_path: PathBuf` to `SessionInfo` to carry the raw cwd before it's collapsed into a display name. The filter runs on this field.

---

## Competitor Feature Analysis

| Feature | pixel-agents (VS Code ext) | office-minions v1.0 | office-minions v1.1 target |
|---------|---------------------------|---------------------|---------------------------|
| Sprite detail | Multiple activity poses, fixed art | 6 personas × 3 poses + blink variants, 5x5 | Same structure, improved colour palette + silhouette variety |
| Walking / movement | Agents move between office zones | Agents fixed at desk positions | A* pathfinding with 4-frame walk cycle |
| Project filtering | Not applicable (VS Code workspace is the filter) | Shows all discovered agents | `--project` flag + CWD auto-detect |
| Animation smoothness | ~60fps in VS Code's Canvas renderer | 30fps render / 10Hz sim | Same; walk frames at 10Hz sim look smooth |
| Pathfinding quality | Not disclosed (pixel-agents is closed source) | N/A (no movement) | A* on OfficeGrid, furniture-aware routes |

---

## Sources

- [pathfinding crate v4.15.0 — docs.rs/pathfinding](https://docs.rs/pathfinding/latest/pathfinding/index.html) — HIGH confidence (official docs)
- [astar function signature — docs.rs/pathfinding/latest/pathfinding/directed/astar](https://docs.rs/pathfinding/latest/pathfinding/directed/astar/fn.astar.html) — HIGH confidence (official docs)
- [libtsprites — Unicode terminal sprite techniques](https://github.com/renerocksai/libtsprites) — MEDIUM confidence (reference implementation, C++ not Rust)
- [Claude Code JSONL format — cwd field structure](https://gist.github.com/samkeen/dc6a9771a78d1ecee7eb9ec1307f1b52) — MEDIUM confidence (community gist, cross-referenced with existing codebase)
- [ratatui v0.30 highlights](https://ratatui.rs/highlights/v030/) — HIGH confidence (official ratatui docs)
- Existing codebase: `src/app.rs`, `src/render/office.rs`, `src/render/sprites.rs`, `src/jsonl.rs` — HIGH confidence (source of truth for what v1.0 built)

---

*Feature research for: Office Minions v1.1 Sprite Improvements*
*Researched: 2026-03-14*
