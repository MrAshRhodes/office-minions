---
phase: 03-animation-and-state-machine
plan: 02
subsystem: ui
tags: [ratatui, animation, speech-bubble, state-machine, mock-events]

# Dependency graph
requires:
  - phase: 03-01
    provides: ToolActivity FSM, pose sprites, blink cycle infrastructure
provides:
  - render_speech_bubble() with box-drawing frame, adaptive positioning (above/below), truncation
  - Bubble timer countdown in tick() with auto-clear at 0
  - advance_mock_events() cycling agents through Idle/Reading/Coding/Running/Waiting in debug builds
  - select_phrase() returning playful activity text with persona-based variety
  - Debug demo agents with staggered mock_tick offsets
affects:
  - 03-03
  - phase-04-event-parsing

# Tech tracking
tech-stack:
  added: []
  patterns:
    - Speech bubble rendering with adaptive above/below positioning based on available headroom
    - Bubble timer as u8 countdown field on agent state, cleared to None on expiry
    - Mock event system under #[cfg(debug_assertions)] for demo without real JSONL
    - Phrase selection via (persona + tick) % phrases.len() for deterministic variety

key-files:
  created: []
  modified:
    - src/render/office.rs
    - src/app.rs
    - tests/render_tests.rs
    - tests/app_tests.rs

key-decisions:
  - "Speech bubble renders below sprite (with upward ▲ tail) when top-row agents leave no room above — prevents off-screen clipping"
  - "Bubble render_above check uses sprite_y - 3 >= area.top() + WALL_ROWS (3 rows needed for frame + text + tail)"
  - "render_speech_bubble skips bottom border to keep bubble compact — tail serves as visual anchor"
  - "SPRITE_HEIGHT = 5 const used for below-sprite offset calculation"

patterns-established:
  - "Adaptive layout: check headroom before choosing render direction, fallback gracefully"
  - "Speech bubble tests use slot 4 (bottom-row) for positive tests, slot 0 (top-row) for no-wall-corruption test"

requirements-completed: [ANIM-03, ANIM-04]

# Metrics
duration: 25min
completed: 2026-03-13
---

# Phase 3 Plan 02: Speech Bubbles and Mock Events Summary

**Speech bubbles with box-drawing frames and adaptive above/below positioning, plus a 110-tick mock event cycle cycling debug agents through Idle/Reading/Coding/Running/Waiting with playful phrase text**

## Performance

- **Duration:** ~25 min
- **Started:** 2026-03-13T07:00:00Z
- **Completed:** 2026-03-13T07:25:00Z
- **Tasks:** 3 (including fix)
- **Files modified:** 4

## Accomplishments

- `render_speech_bubble()` draws box-drawing framed bubbles with truncation at 16 chars and a pointed tail connecting to the agent
- Bubbles auto-disappear after 35 ticks (~3.5s at 10Hz) via countdown in `tick()`
- `advance_mock_events()` cycles agents through a realistic 110-tick work sequence in debug builds
- `select_phrase()` returns varied playful phrases keyed by activity type and persona
- 3 debug demo agents initialised with staggered `mock_tick` offsets (0, 37, 73) to avoid synchronised state changes
- Fixed off-screen bubble clipping: top-row agents now render bubbles BELOW their sprite with an upward-pointing tail

## Task Commits

1. **Task 1: Speech bubble rendering and bubble timer logic** - `423addd` (feat)
   - TDD RED commit: `eb63207`
2. **Task 2: Mock event system and phrase selection** - `0de1017` (feat)
3. **Fix: Speech bubble below-sprite fallback** - `c690ee4` (fix)

## Files Created/Modified

- `src/render/office.rs` - Added `render_speech_bubble()` with adaptive above/below positioning; wired into `render_agents()`
- `src/app.rs` - Bubble timer countdown in `tick()`, `advance_mock_events()`, `select_phrase()`, phrase constants, staggered debug agents
- `tests/render_tests.rs` - Bubble frame, text, truncation, wall corruption, tail char, and no-render-at-zero tests
- `tests/app_tests.rs` - Bubble countdown, auto-clear, mock event cycle, phrase variety, idle-returns-None tests

## Decisions Made

- **Below-sprite fallback:** When `sprite_y - 3 < area.top() + WALL_ROWS`, the bubble renders below the sprite (starting at `sprite_y + 5`) with an upward ▲ tail instead of being silently skipped. This ensures top-row agents always show their speech bubbles.
- **No bottom border on below-bubble:** The below path renders tail + top border + text row only (no bottom border) to keep the bubble visually tight and avoid overwriting desk rows.
- **SPRITE_HEIGHT constant:** Added as `5` to make the below-offset calculation explicit and self-documenting.

## Deviations from Plan

### Auto-fixed Issues

**1. [Rule 1 - Bug] Speech bubbles silently skipped for top-row agents**
- **Found during:** Task 3 (Visual verification checkpoint)
- **Issue:** Top-row agents have `sprite_y = 0`, so `bubble_y = sprite_y.saturating_sub(3) = 0`, which is less than `area.top() + WALL_ROWS = 3`. The original code silently returned early, rendering no bubble at all. User reported "not seeing speech bubbles" and identified minions are at the top of the screen.
- **Fix:** Added a fallback render path that places the bubble BELOW the sprite when there is insufficient headroom above. The below path uses an upward-pointing tail (▲) to connect the bubble to the agent.
- **Files modified:** `src/render/office.rs`
- **Verification:** All 66 tests pass; clippy clean; visual verification pending re-run
- **Committed in:** `c690ee4`

---

**Total deviations:** 1 auto-fixed (Rule 1 - bug: off-screen bubble clipping)
**Impact on plan:** Fix was essential for correct visual output. No scope creep.

## Issues Encountered

- The original `render_speech_bubble()` had a single render path (above only) and silently bailed when the bubble would clip into wall rows. This was correct for overflow protection but too aggressive — top-row agents always triggered the bail condition since `sprite_y = 0`. The fix adds a second render path rather than adjusting the skip condition.

## User Setup Required

None - no external service configuration required.

## Next Phase Readiness

- Complete animation system is operational in debug builds: agents cycle through states, display speech bubbles with playful text, and blink periodically with staggered timing
- Phase 4 (JSONL event parsing) can wire real events by calling `agent.activity = ...`, `agent.bubble_text = Some(phrase)`, `agent.bubble_ticks = BUBBLE_TICKS` — the same fields mock events already drive
- Demo agents under `#[cfg(debug_assertions)]` in `App::default()` remain for ongoing debug convenience; Phase 4 will replace with JSONL-driven agents in release builds

---
*Phase: 03-animation-and-state-machine*
*Completed: 2026-03-13*
