---
phase: 05-polish-and-distribution
plan: 03
subsystem: ui
tags: [ratatui, animations, fade, flash, SplashFade, terminal-ui, rust]

# Dependency graph
requires:
  - phase: 05-01
    provides: AppConfig, CliArgs, App::new(config), runtime debug flag
  - phase: 03-02
    provides: speech bubbles, blink cycle, ToolActivity/AgentState structure
  - phase: 02-02
    provides: render_agents, apply_status_tint, office layout

provides:
  - "Fade-in animation: new agents appear over ~1 second (FADE_TICKS=10)"
  - "Fade-out animation: departing agents dim to invisible then are removed"
  - "State-change flash: brief BOLD brightness pulse on activity change"
  - "SplashFade state: splash dims via DIM overlay before transitioning to Office"
  - "fade_progress, fading_out, flash_ticks fields on AgentState"
  - "Extended apply_status_tint with fade_progress and flash_ticks parameters"
affects: [distribution, future-phases]

# Tech tracking
tech-stack:
  added: []
  patterns:
    - "Tick-based f32 animation: fade_progress increments by 1/FADE_TICKS per tick"
    - "Deferred removal: set fading_out=true, remove when fade_progress reaches 0.0"
    - "SplashFade as intermediate AppState: avoids hard-cut transition"

key-files:
  created: []
  modified:
    - src/app.rs
    - src/render/sprites.rs
    - src/render/office.rs
    - src/render/mod.rs
    - tests/app_tests.rs
    - tests/agent_lifecycle_tests.rs

key-decisions:
  - "fade_progress is f32 (0.0..=1.0): enables smooth sub-tick interpolation in future"
  - "FADE_TICKS=10 (1 second at 10Hz): feels natural, long enough to notice, short enough not to annoy"
  - "FLASH_TICKS=3 (~0.3s at 10Hz): brief enough to feel snappy, visible enough to notice"
  - "SplashFade duration is 500ms: imperceptibly short but visually polished"
  - "apply_status_tint extended (not replaced): backward-compatible signature change"
  - "Fading agents use DIM on both sprite and label: consistent visual language"
  - "Flash removes DIM and adds BOLD: works for both Idle (already DIM) and Working agents"

patterns-established:
  - "Animation via tick counter: increment/decrement per tick, clamp to [0.0, 1.0]"
  - "Deferred removal pattern: mark fading_out=true, retain() removes when fully faded"

requirements-completed: [DIST-01, DIST-02]

# Metrics
duration: 30min
completed: 2026-03-13
---

# Phase 5 Plan 3: Polish and Distribution - Animation Effects Summary

**Fade-in/fade-out agent animations, state-change flash effects, and smooth SplashFade transition using tick-based f32 progress fields on AgentState**

## Performance

- **Duration:** ~30 min
- **Started:** 2026-03-13T09:00:00Z
- **Completed:** 2026-03-13T09:30:00Z
- **Tasks:** 3 (2 automated + 1 human-verify checkpoint, approved)
- **Files modified:** 6

## Accomplishments
- New agents fade in from invisible (fade_progress=0.0) to full color over ~1 second (FADE_TICKS=10)
- Departing agents fade out over ~1 second and are removed when fully faded (fade_progress=0.0)
- Activity changes trigger a 3-tick BOLD flash effect (FLASH_TICKS=3) visible on any status
- Splash screen now transitions through SplashFade (DIM overlay, 500ms) before showing the office
- All 117 tests pass including 9 new fade/flash/SplashFade tests

## Task Commits

Each task was committed atomically:

1. **TDD RED - Failing tests for fade/flash/SplashFade** - `c7d7b85` (test)
2. **Task 1: Add fade/flash fields and SplashFade logic** - `92ec717` (feat)
3. **Task 2: Extend render path with fade_progress and flash_ticks** - `5076e25` (feat)
4. **Task 3: Visual verification checkpoint** - approved by human

## Files Created/Modified
- `src/app.rs` - Added FADE_TICKS, FLASH_TICKS, SPLASH_FADE_DURATION constants; SplashFade variant to AppState; fade_progress/fading_out/flash_ticks to AgentState; tick-based animation logic; handle_fs_event sets flash_ticks on activity change
- `src/render/sprites.rs` - Extended apply_status_tint to accept fade_progress and flash_ticks parameters
- `src/render/office.rs` - Updated render_agents to pass fade/flash state, added DIM to label when fading
- `src/render/mod.rs` - Added SplashFade match arm with DIM overlay on splash buffer
- `tests/app_tests.rs` - 9 new animation tests, updated make_office_app helper for SplashFade
- `tests/agent_lifecycle_tests.rs` - Updated make_office_app helper for SplashFade intermediate state

## Decisions Made
- `fade_progress` is `f32` (0.0..=1.0): enables future sub-tick interpolation
- `FADE_TICKS=10.0` (1 second at 10Hz): natural pacing
- `FLASH_TICKS=3` (~0.3s): snappy and noticeable
- `SplashFade` duration is 500ms: adds polish without delay
- `apply_status_tint` extended with new params (not replaced): avoids API break
- Flash removes DIM and adds BOLD: works uniformly for Idle and Working states

## Deviations from Plan

### Auto-fixed Issues

**1. [Rule 3 - Blocking] Updated render/mod.rs to handle SplashFade state**
- **Found during:** Task 1 (compiling after adding SplashFade variant)
- **Issue:** Non-exhaustive patterns error — AppState::SplashFade not covered in Widget render match
- **Fix:** Added SplashFade arm in render/mod.rs with DIM overlay (same as Task 2 spec)
- **Files modified:** src/render/mod.rs
- **Verification:** Compile succeeds, all tests pass
- **Committed in:** 92ec717 (Task 1 feat commit)

**2. [Rule 3 - Blocking] Updated test helpers for SplashFade intermediate state**
- **Found during:** Task 1 (running tests after adding SplashFade)
- **Issue:** `make_office_app` in both test files ticked once expecting Office state, but now gets SplashFade
- **Fix:** Updated helpers to force `app.state = AppState::Office` after tick
- **Files modified:** tests/app_tests.rs, tests/agent_lifecycle_tests.rs
- **Verification:** All 117 tests pass
- **Committed in:** 92ec717 (Task 1 feat commit)

---

**Total deviations:** 2 auto-fixed (both Rule 3 - blocking compile/test errors)
**Impact on plan:** Both fixes were required consequences of adding the new AppState variant. No scope creep.

## Issues Encountered

- `test_splash_fade_transitions_to_office` required direct state manipulation (`app.state = AppState::SplashFade { started: past }`) because the tick loop runs in zero real time — the `started: Instant::now()` set during the Splash→SplashFade transition never elapsed 500ms in the test loop. Direct state assignment is the correct pattern for Instant-based timing tests.

## User Setup Required

None - no external service configuration required.

## Next Phase Readiness

- All animations implemented, tested, and visually approved
- Task 3 (visual verification) approved by human — fade-in, fade-out, flash, and splash transition confirmed
- Phase 5 is complete; project is ready for distribution (`cargo publish`)

---
*Phase: 05-polish-and-distribution*
*Completed: 2026-03-13*
