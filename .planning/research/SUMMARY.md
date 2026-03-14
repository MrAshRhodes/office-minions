# Project Research Summary

**Project:** Office Minions v1.1 — Sprite Improvements
**Domain:** Rust TUI — pixel-art agent visualizer with real-time Claude Code JSONL monitoring
**Researched:** 2026-03-14
**Confidence:** HIGH

## Executive Summary

Office Minions v1.1 adds three self-contained features to a validated v1.0 Rust TUI: redesigned pixel-art sprites, A* walking animations between office locations, and a project directory filter to scope the display to the current working directory. The codebase is the primary source of truth — all integration points are exact, not estimated — and the v1.0 architecture (10Hz sim tick, 30fps ratatui render, crossterm event loop, notify-rs file watcher) can absorb all three features without structural rewrites. The single new dependency is `pathfinding = "4"` for A* pathfinding; everything else uses the existing stack.

The recommended build order is: project filtering first (zero render risk, immediately useful), sprite redesign second (isolated to `sprites.rs`, no logic changes), A* walking third (most moving parts, benefits from sprites and filter being settled). This sequencing lets each feature ship and be validated independently. The most important architectural decision is keeping sprite dimensions at 5x5 for v1.1 — upgrading to 7x7 has a wide blast radius (desk slot geometry, speech bubble positioning, status tint loops) and should only happen after user demand is confirmed.

The highest-risk pitfall is the render coupling between agent position and desk-slot index: v1.0 implicitly assumes `agents[i]` renders at `slots[i]` with no explicit position field on `AgentState`. Walking breaks this assumption and must be resolved by adding an explicit `walk_pos` field before any pathfinding work begins. A secondary risk is Claude Code's project directory path encoding scheme: session directories under `~/.claude/projects/` use slash-to-dash encoding with an optional 4-char hex suffix, and a naive `current_dir()` suffix match will silently produce false-positive agent matches across unrelated projects sharing the same folder basename.

---

## Key Findings

### Recommended Stack

The v1.0 stack (Rust 1.86, ratatui 0.30, crossterm 0.28, notify 8.2, clap 4.6, serde_json) is fully intact and requires no changes. The only addition is `pathfinding = "4"` (v4.15.0, MSRV 1.77.2 — well within the project's 1.86 baseline). Sprite redesign and project filtering require zero new dependencies: sprite work extends existing `const Sprite` arrays using `Color::Rgb` already in use, and filtering uses `std::path::Path::starts_with()` from stable stdlib since Rust 1.0. Explicitly ruled out as unnecessary: `rayon`, `tokio`, `tachyonfx`, `globset`, and `ratatui-image` — all add complexity without benefit at this scale.

**Core technologies:**
- `ratatui 0.30` + `crossterm 0.28`: existing TUI framework — 30fps render, 10Hz sim tick; no change needed
- `pathfinding = "4"` (`astar` function): canonical Rust A* — closure-based API, returns `Option<(Vec<N>, C)>`, zero pre-allocation at definition time; MSRV 1.77.2 compatible with project's 1.86
- `std::path::Path::starts_with()`: project path prefix matching — exact, zero-overhead, no glob crate needed; stable since Rust 1.0
- `notify 8.2` + `clap 4.6` + `serde_json`: existing deps — all unchanged

### Expected Features

**Must have for v1.1 (table stakes for new features):**
- Redesigned sprites — all 6 personas with clearer silhouettes (accessory variety: hat, glasses, headphones, etc.) and brighter RGB color palettes; must remain recognizable at 5x5
- Walk animation on Idle/Working transitions only — 4-frame cycle, A* on `OfficeGrid`, agents return to desk slot on Idle
- Project directory filter via `--project <PATH>` flag — `--all-projects` to restore v1.0 show-all behavior; empty-office state must show a distinguishable filter-active message

**Must keep working from v1.0 (regression risk):**
- Fade-in / fade-out on agent entry and exit
- Speech bubbles triggered by activity changes
- Blink animation (staggered per agent) — walk frames must compose with blink, not override it
- Status bar agent count and activity labels

**Should have — add when P1 is solid (P2):**
- Per-persona preferred working destinations (whiteboard, meeting table, aisle zone) — low complexity, makes office feel inhabited
- Runtime filter toggle (`p` key) — UX convenience for context switching without restart
- Walk animation for Waiting state (agent walks to a waiting spot near the whiteboard)

**Defer to v1.2+:**
- Sub-pixel vertical walk interpolation via half-block trick — marginal visual gain, high implementation complexity
- 7x7 or 9x9 sprite variants — requires full desk geometry refactor; defer until user demand is confirmed

**Defer to v2+:**
- Cooperative multi-agent pathfinding (agents avoid each other) — research-grade problem at scale; not worth it for ≤8 agents
- Configurable sprite sizes as user-adjustable runtime flag — tightly coupled to entire render pipeline

### Architecture Approach

The integration strategy is additive and minimally invasive: one new file (`src/walk.rs`), three fields added to `AgentState` (`walk_pos`, `walk_path`, `walk_step`), one field added to `AppConfig` (`project_filter`), and a render change in `render_agents()` to use `agent.walk_pos` instead of fixed desk-slot coordinates. Sprite work touches only the data arrays inside `render/sprites.rs` — no interface changes. Five files remain completely untouched: `watcher.rs`, `render/mod.rs`, `render/splash.rs`, `render/too_small.rs`, `events.rs`.

**Major components:**
1. `src/walk.rs` (NEW) — `OfficeMap` walkable-cell grid derived from existing layout constants; `plan_path()` A* wrapper; `tick_walking()` called once per sim tick; isolated for testability; no render or JSONL concerns
2. `AgentState` in `app.rs` (MODIFIED) — adds `walk_pos: (u16, u16)`, `walk_path: Vec<(u16, u16)>`, `walk_step: usize`; `walk_pos` initialized to desk slot coordinates at agent spawn
3. `render/office.rs` `render_agents()` (MODIFIED) — reads `agent.walk_pos` as the single source of position truth for sprite placement; adds walk-pose branch in pose dispatch; desk slot is now the "home position" written to `walk_pos`, not a fixed render coordinate
4. `render/sprites.rs` (MODIFIED — data only) — replaces POSES and BLINK_POSES const arrays with redesigned sprites; adds walk-frame pose variants; type aliases (`SpriteCell`, `Sprite`) and all function signatures remain identical
5. `jsonl.rs` (MODIFIED — additive) — new `matches_project_filter()` pure function; `SessionInfo` gains `cwd_path: PathBuf`; filter applied in startup scan and `handle_fs_event()`

### Critical Pitfalls

1. **Walking position breaks the implicit desk-slot render coupling** — Add `walk_pos: (u16, u16)` to `AgentState` and update `render_agents` to use it as the single source of position truth before writing any pathfinding logic. Never have two code paths writing the same agent's sprite in a single frame. Warning sign: `AgentState` has `walk_path` but no `current_position` field.

2. **Claude Code path encoding causes false-positive project filter matches** — Implement `cwd_to_encoded_dir(cwd: &str) -> String` that replicates the `/` → `-` encoding (e.g. `/Users/x/proj` → `-Users-x-proj`); handle the optional 4-char hex suffix present on git worktree paths. Test against live `~/.claude/projects/` output, not synthetic paths. A filter on last path segment alone will silently match unrelated projects sharing the same folder basename.

3. **Sprite `apply_status_tint` EMPTY cell detection will break with redesigned sprites** — Redesigned sprites may use `(" ", bg_color, fg_color)` SpriteCell values for clothing details. The current skip condition only checks `symbol != " "`; update it to `symbol != " " || bg != Color::Reset` as part of the sprite redesign work, not after.

4. **Walk destination coordinates become stale after terminal resize** — Store walk destinations as desk slot indices (0–7), not absolute `(u16, u16)` coordinates. Resolve absolute position from the slot index at render time using the current `Rect`. Storing a pre-computed `(u16, u16)` path terminus will place the agent one cell off after any resize.

5. **Walk frame selection conflicts with the existing blink cycle** — Walking frames must integrate into the single `pose_sprite()` selection call, not be added as a second `render_sprite()` call. An agent mid-walk must continue to blink correctly. One render call per agent per frame — no exceptions.

---

## Implications for Roadmap

The three v1.1 features have a clear dependency graph. Project filtering has no dependencies on the other two. Sprite redesign has no dependencies on filtering or walking. A* walking depends on walk-pose sprite variants existing (Phase 2) but not on filtering (Phase 1). The recommended phases follow this dependency order exactly, with each phase independently shippable.

### Phase 1: Project Directory Filter

**Rationale:** Lowest risk of all three features — zero render changes, zero animation changes, immediately useful for focused work. Resolves user-facing noise (seeing all agents globally) before adding visual polish. Can ship as a standalone point release.

**Delivers:** `--project <PATH>` CLI flag, `--all-projects` override to preserve v1.0 behavior, CWD-based path matching via `Path::starts_with()`, empty-office UX with "Filtering to: [path] — no agents found" status message (not the generic "No active agents").

**Addresses:** Project filtering table-stakes feature; backward compatibility for existing `--all` users.

**Avoids:** Path encoding false-positive pitfall (implement `cwd_to_encoded_dir` with unit tests against live `~/.claude/projects/` before wiring into scan); zero-match silent empty office pitfall (explicit status bar message when filter is active and matched zero sessions).

**Research flag:** Standard pattern — path prefix matching and clap flag extension are well-documented. No additional research phase needed.

---

### Phase 2: Sprite Redesign

**Rationale:** Isolated to `render/sprites.rs` data arrays — no logic coupling, no architecture changes. Walking depends on walk-pose variants existing, so sprite work must precede walking. Settling sprite dimensions (keep 5x5) in this phase eliminates the highest-blast-radius risk from the most complex downstream phase.

**Delivers:** All 6 personas redesigned with brighter RGB palettes, silhouette-differentiating accessories (hat, glasses, headphones, crown, tie), and walk-frame pose variants (stride-left, stride-right) per persona; `apply_status_tint` updated to correctly detect EMPTY cells with non-Reset backgrounds; `SPRITE_W`/`SPRITE_H` constants locked to 5 to prevent dimension drift.

**Uses:** Existing `SpriteCell`, `Sprite` type aliases unchanged; `Color::Rgb` already in active use; `POSES`, `BLINK_POSES`, `pose_sprite()`, `render_sprite()`, `apply_status_tint()` interfaces unchanged.

**Avoids:** `apply_status_tint` EMPTY detection regression (fix detection logic in this phase as part of the redesign, not after); sprite dimension creep (lock dimensions before writing any walking code).

**Research flag:** Standard pattern — const array replacement within existing type system. No research needed. Visual design iteration is the primary work.

---

### Phase 3: A* Walking Animations

**Rationale:** Most complex feature. Depends on walk-pose sprite variants (Phase 2) and a stable codebase (Phase 1). Building `OfficeMap`, wiring pathfinding, and modifying `render_agents` all touch the same files — doing this last minimizes merge surface with earlier phases.

**Delivers:** `src/walk.rs` with `OfficeMap` (derived from existing layout constants) and `plan_path()`; `AgentState` walk fields (`walk_pos`, `walk_path`, `walk_step`); `tick_walking()` called in `App::tick()`; `render_agents()` updated to read `agent.walk_pos` for sprite placement; walk triggered on Idle/Working activity transitions only (not on every tool sub-call); walk routes avoid furniture (desks, meeting table, wall cells).

**Uses:** `pathfinding = "4"` (`astar` with `(u16, u16)` nodes, Manhattan heuristic, cardinal-only movement at cost 1 per step).

**Implements:** `walk.rs` module (new), `AgentState` modifications, `AppConfig` `office_map` field, `render/office.rs` position-override render pattern.

**Avoids:** Desk-slot coupling pitfall (add `walk_pos` field first, before any pathfinding code); terminal aspect-ratio distortion (cardinal-only movement, no diagonals, vertical step cost optionally 2 to account for 2:1 cell aspect ratio); stale coordinate pitfall (destinations stored as slot indices, resolved at render time); blink-cycle conflict (walk frame integrated into single `pose_sprite()` call); fade-in composition regression (gate walk trigger on `fade_progress >= 1.0`); speech bubble detachment (bubble position sourced from `agent.walk_pos`, not the home desk slot).

**Research flag:** A design spike is recommended before full implementation to validate `OfficeMap::from_layout(area: Rect)` construction from the existing constants in `render/office.rs`. The furniture footprints (desk 5×2 cells, meeting table, wall column/row widths) should be verified against actual render output before the collision grid is committed to. A `--debug` mode that draws walkable cells on the floor would confirm correctness cheaply.

---

### Phase Ordering Rationale

- Filtering first: it has zero dependencies on the other two features, carries no render risk, and can ship and provide user value before any animation work starts.
- Sprites before walking: walk-frame pose data must exist before the walk animator can reference it; locking sprite dimensions in Phase 2 eliminates the highest-blast-radius change from Phase 3.
- Walking last: it is the only feature that requires a new module, new fields on a hot-path struct (`AgentState`), and modifications to the render loop; doing this last gives the most stable base and reduces debugging surface.
- Each phase is independently shippable, which reduces the risk of a long-lived integration branch and allows user feedback between milestones.

### Research Flags

Phases likely needing deeper research during planning:
- **Phase 3 (Walking):** `OfficeMap` derivation from existing layout constants in `render/office.rs` warrants a design spike to validate walkable cell bounds match the actual rendered layout. Verify furniture footprints (desk pixel extents, meeting table, wall columns/rows) against real render output before building the collision grid.

Phases with standard patterns (skip research-phase):
- **Phase 1 (Filtering):** Pure stdlib path operations and clap flag extension — well-documented, no research needed.
- **Phase 2 (Sprites):** Const array replacement within the existing type system — no new patterns, no research needed. Visual design iteration only.

---

## Confidence Assessment

| Area | Confidence | Notes |
|------|------------|-------|
| Stack | HIGH | Only one new dependency (`pathfinding 4.15.0`); verified on docs.rs; MSRV 1.77.2 confirmed compatible with Rust 1.86; all other features use stdlib only |
| Features | HIGH | Based on direct first-party codebase analysis; v1.0 feature set is fully known; v1.1 scope is tightly bounded to three additions with clear P1/P2/defer categorization |
| Architecture | HIGH | Integration points are exact, not estimated — codebase is the primary source; all modified files and call sites named with confirmed line-level detail; v1.0 architecture supplement, not a ground-up design |
| Pitfalls | HIGH (codebase-derived) / MEDIUM (A* integration specifics) | Desk-slot coupling, path encoding, and tint detection pitfalls verified from live code analysis; A* walking animation composition patterns draw from roguelike conventions rather than prior art specifically in ratatui TUIs |

**Overall confidence:** HIGH

### Gaps to Address

- **`OfficeMap` walkable cell bounds:** The exact furniture footprints (wall column counts, desk pixel extents, meeting table cell bounds) need to be cross-referenced against `render/office.rs` constants before building the collision grid. A debug render mode that highlights walkable cells would confirm correctness before pathfinding is integrated.
- **Worktree hex suffix edge case:** The path encoding pitfall documents a 4-character hex suffix on some `~/.claude/projects/` directory names (for git worktrees). The project filter must be tested against at least one real worktree path. The suffix may not appear in all environments; the test must be explicit, not inferred.
- **Walk-pose blink variants:** Whether walk-frame poses need full blink variants or whether blinking can be suppressed during the short walk duration is an open design question for Phase 3. At 10Hz, a typical walk is 8–15 ticks; blink probability in that window is roughly 25–40%. A decision is needed before writing sprite selection logic.

---

## Sources

### Primary (HIGH confidence)
- `src/app.rs`, `src/render/office.rs`, `src/render/sprites.rs`, `src/jsonl.rs`, `src/watcher.rs` — first-party codebase; exact integration points verified by direct read on 2026-03-14
- https://docs.rs/pathfinding/latest/pathfinding/ — pathfinding 4.15.0, MSRV 1.77.2 confirmed
- https://docs.rs/pathfinding/latest/pathfinding/directed/astar/fn.astar.html — full `astar()` function signature and example verified
- https://docs.rs/pathfinding/latest/pathfinding/grid/struct.Grid.html — Grid struct methods verified; decision to use `HashSet` instead confirmed
- https://ratatui.rs/highlights/v030/ — ratatui 0.30 crossterm_0_28 feature flag confirmed
- https://doc.rust-lang.org/std/path/struct.Path.html#method.starts_with — `Path::starts_with` stable since Rust 1.0

### Secondary (MEDIUM confidence)
- https://github.com/renerocksai/libtsprites — Unicode terminal sprite techniques (C++ reference; sprite design principles applied)
- https://gist.github.com/gwpl/e0b78a711b4a6b2fc4b594c9b9fa2c4c — Claude Code `/` → `-` path encoding and hex suffix behavior on worktree paths
- https://gist.github.com/samkeen/dc6a9771a78d1ecee7eb9ec1307f1b52 — Claude Code JSONL `cwd` field structure (cross-referenced with existing codebase)
- https://annoraaq.github.io/grid-engine/p/pathfinding-performance/index.html — cardinal vs diagonal movement cost tradeoffs
- https://code.tutsplus.com/a-pathfinding-for-2d-grid-based-platformers-different-character-sizes--cms-24912t — pathfinding with non-square movement grids
- Live observation of `~/.claude/projects/` directory naming convention (direct filesystem inspection, 2026-03-14)
- https://github.com/ratatui/ratatui/issues/1298 — crossterm version compatibility advisory

### Tertiary (LOW confidence)
- Roguelike convention for 4-frame walk cycles — inferred from genre norms; 2-frame minimum is sufficient for v1.1; 4 frames is the standard polish target

---

*Research completed: 2026-03-14*
*Ready for roadmap: yes*
