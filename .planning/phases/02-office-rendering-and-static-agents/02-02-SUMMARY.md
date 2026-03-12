---
phase: 02-office-rendering-and-static-agents
plan: 02
subsystem: ui
tags: [rust, ratatui, pixel-art, tui, office-layout, status-bar]

# Dependency graph
requires:
  - phase: 02-office-rendering-and-static-agents
    plan: 01
    provides: AgentStatus/AgentState types, PERSONAS sprites, render_sprite(), apply_status_tint(), 14 palette constants

provides:
  - render_office(area, buf, agents) - fully furnished office scene with agents
  - render_furniture() - whiteboard, desks, meeting table, plants, water cooler
  - render_agents() - sprite placement at 8 desk positions with status tinting and labels
  - render_status_bar() - colored span line with counts, overflow indicator, q:quit hint
  - STATUS_BAR_ROWS pub const for test access
  - 11 new Phase 2 render tests covering all furniture/agent/status bar behaviors

affects:
  - 02-03: visual-verify checkpoint — this is the checkpoint that requires human sign-off
  - 03-animation: animation system updates AgentStatus on App.agents, rendered each frame
  - 04-jsonl-watcher: watcher populates App.agents from JSONL, rendered via same pipeline

# Tech tracking
tech-stack:
  added: []
  patterns:
    - render_office() accepts &[AgentState] — widget dispatch passes self.agents
    - Horizontal centering via (interior_width - CLUSTER_WIDTH) / 2 cluster x0
    - DeskSlot struct computed once, shared between render_furniture and render_agents
    - Status bar built as Vec<Span> Line and rendered via Line::render() onto reserved row
    - "#[cfg(debug_assertions)] demo agents in App::default()" for visual inspection

key-files:
  created: []
  modified:
    - src/render/office.rs
    - src/render/mod.rs
    - src/app.rs
    - tests/render_tests.rs

key-decisions:
  - "render_office signature extended to accept &[AgentState] — updates all existing call sites"
  - "DeskSlot struct precomputes all 8 desk/sprite/label positions to avoid coordinate arithmetic duplication"
  - "Top-row agents (0-3) sprite rendered above desk; bottom-row agents (4-7) sprite below desk"
  - "Status bar uses ratatui Line::from(Vec<Span>) for multi-color inline text — no manual cell writes"
  - "Demo agents added under #[cfg(debug_assertions)] in App::default() for visual verification; not compiled in release"

patterns-established:
  - "Cluster centering: x0 = wall_edge + (interior_width - CLUSTER_WIDTH) / 2"
  - "DeskSlot precompute pattern: compute all positions once, index by agent slot"
  - "Status bar: fill row with bg first, then render Line::from(spans) over it"

requirements-completed: [OFFICE-01, AGENT-02, AGENT-03, AGENT-04, AGENT-06, TUI-02]

# Metrics
duration: 7min
completed: 2026-03-12
---

# Phase 02 Plan 02: Office Layout Rendering, Agent Sprites, and Status Bar Summary

**Fully furnished 8-desk office scene with clustered furniture, agent sprites at desk positions with status-color tinting and 8-char labels, and a retro span-based status bar — all implemented TDD with 26 passing tests**

## Performance

- **Duration:** ~7 min
- **Started:** 2026-03-12T18:55:22Z
- **Completed:** 2026-03-12T19:02:00Z
- **Tasks:** 2 complete (Task 1 TDD + Task 2 visual approval)
- **Files modified:** 4

## Accomplishments

- `render_office()` signature extended to take `&[AgentState]` — widget dispatch and all test call sites updated
- `render_furniture()`: whiteboard centered on back wall with box-drawing frame, two rows of 4 desks (block chars in DESK_SURFACE/DESK_FRONT), meeting table in aisle, potted plants in corners, water cooler decoration
- `render_agents()`: sprites at 8 desk positions (top row above desk, bottom row below), status tinting via `apply_status_tint()`, labels truncated to 8 chars and centered in slot width using `ACCENT` fg
- `render_status_bar()`: colored `Span`-based `Line` showing working/waiting/idle/error counts with palette colors, `+N more` overflow indicator, `| q:quit` hint — all on `STATUS_BAR_BG` row
- 11 new tests added (RED committed first, GREEN implementation passes all 26 tests)
- `cargo clippy -- -D warnings` clean

## Task Commits

Each task was committed atomically:

1. **Task 1 RED: Failing tests for furniture/agents/status bar** - `2dfd0f0` (test)
2. **Task 1 GREEN: Implement render_furniture, render_agents, render_status_bar** - `be7942b` (feat)
3. **Task 2 iteration: Fix agent label contrast and boldness** - `90f1355` (fix)
4. **Task 2: Visual approval checkpoint docs** - `32a8c81` (docs)
5. **Post-approval: Remove debug demo agents** - `cf8a1f1` (chore)

## Files Created/Modified

- `src/render/office.rs` — Major rewrite: render_office() now takes agents, added render_furniture(), render_agents(), render_status_bar(), DeskSlot, desk_slots(), helper fns
- `src/render/mod.rs` — Updated Widget dispatch: passes `&self.agents` to render_office()
- `src/app.rs` — Demo agents added under `#[cfg(debug_assertions)]` for visual inspection, then removed post-approval; App::default() now returns empty Vec::new()
- `tests/render_tests.rs` — Added 11 new tests; updated 2 existing render_office calls to 3-arg signature

## Decisions Made

- `render_office()` extended (not wrapped) to take `&[AgentState]` directly — avoids an extra function layer, keeps existing Phase 1 wall/floor code intact
- `DeskSlot` precomputes all 8 positions once — avoids repeating coordinate arithmetic in render_agents and potential drift between furniture and agent placement
- Top-row desk agents (0-3) have sprite above desk with label below sprite; bottom-row (4-7) have sprite below desk with label below sprite — creates natural "seated at desk" visual
- Status bar uses `Line::from(Vec<Span>)` + `line.render(rect, buf)` — leverages ratatui's span layout engine rather than manual char placement
- Demo agents under `#[cfg(debug_assertions)]` — visible during `cargo run` dev builds but compiled out in `--release` (Phase 4 will populate agents from JSONL)

## Deviations from Plan

### Auto-fixed Issues

**1. [Rule 3 - Blocking] Fixed needless range loop (clippy::needless_range_loop)**
- **Found during:** Task 1 GREEN (clippy run)
- **Issue:** `for i in 0..4usize` with `slots[i]` indexing triggered `-D warnings` error
- **Fix:** Refactored to `for (i, slot) in slots.iter_mut().enumerate().take(4)` iterator pattern and `for (j, slot) in slots[4..].iter_mut().enumerate()` for second half
- **Files modified:** src/render/office.rs
- **Verification:** `cargo clippy -- -D warnings` clean
- **Committed in:** be7942b (Task 1 GREEN commit)

**2. [Rule 3 - Blocking] Fixed implicit_saturating_sub (clippy::implicit_saturating_sub)**
- **Found during:** Task 1 GREEN (clippy run)
- **Issue:** `if top_desk_y >= 5 { top_desk_y - 5 } else { 0 }` pattern
- **Fix:** Replaced with `top_desk_y.saturating_sub(5)`
- **Files modified:** src/render/office.rs
- **Verification:** `cargo clippy -- -D warnings` clean
- **Committed in:** be7942b (Task 1 GREEN commit)

---

**Total deviations:** 2 auto-fixed (both Rule 3 — blocking clippy errors)
**Impact on plan:** Both required for correctness and clean compilation. No scope creep.

## Issues Encountered

None — compilation succeeded after clippy fixes, all 26 tests passed.

## User Setup Required

None - no external service configuration required.

## Next Phase Readiness

- Complete office scene with furniture, agents, labels, and status bar is fully rendered and human-approved
- Demo agents removed — App::default() returns empty Vec::new(); Phase 4 will populate from JSONL
- Phase 3 (animation) can begin — all rendering hooks (DeskSlot positions, AgentStatus tinting, 6 PERSONAS) are in place
- Open concern: final sprite character set (full-block + half-blocks) should be cross-terminal validated during Phase 3 before committing to full animation frame sets

## Self-Check: PASSED

- src/render/office.rs: FOUND
- src/render/mod.rs: FOUND
- tests/render_tests.rs: FOUND
- src/app.rs: FOUND (demo agents removed)
- 02-02-SUMMARY.md: FOUND
- Commit be7942b (GREEN): FOUND
- Commit 2dfd0f0 (RED): FOUND
- Commit 90f1355 (fix label contrast): FOUND
- Commit cf8a1f1 (remove demo agents): FOUND

---
*Phase: 02-office-rendering-and-static-agents*
*Completed: 2026-03-12*
