---
phase: 01-scaffold-and-event-loop
plan: 01
subsystem: tui
tags: [rust, ratatui, crossterm, event-loop, state-machine]

# Dependency graph
requires: []
provides:
  - Compiling office-minions binary using ratatui 0.30 + crossterm 0.28
  - Dual-tick event loop (33ms render / 100ms sim) with poll-based timeout
  - AppState enum (Splash -> Office at 750ms) and App struct
  - Key event handling (q and Ctrl+C quit) with KeyEventKind::Press filter
  - Widget dispatch in render/mod.rs with 60x20 size guard
  - Retro pixel color palette constants in palette.rs
  - Stub renderers for splash, office, too_small views
  - 8 passing unit tests covering quit, state transitions, resize, timing
affects:
  - 01-scaffold-and-event-loop/01-02 (Plan 02 rendering builds on these stubs)
  - All future phases (event loop, module structure, and Widget impl are the foundation)

# Tech tracking
tech-stack:
  added:
    - ratatui 0.30.0 (TUI framework — layout, widgets, buffer, lifecycle)
    - crossterm 0.28.1 (cross-platform terminal backend)
  patterns:
    - ratatui::run() entry point (handles init/restore/panic hook automatically)
    - Dual-tick synchronous loop with crossterm::event::poll(timeout)
    - impl Widget for &App pattern (ratatui 0.30 canonical direction)
    - Size guard at top of Widget::render before layout math
    - AppState enum for multi-view state machine dispatch
    - Binary + lib split (src/main.rs + src/lib.rs) for integration testability

key-files:
  created:
    - Cargo.toml
    - src/main.rs
    - src/lib.rs
    - src/app.rs
    - src/events.rs
    - src/palette.rs
    - src/render/mod.rs
    - src/render/splash.rs
    - src/render/office.rs
    - src/render/too_small.rs
    - tests/app_tests.rs
  modified: []

key-decisions:
  - "Used binary + lib split so integration tests can access crate types via office_minions::app"
  - "FRAME_RATE and SIM_TICK made pub for testability without breaking encapsulation"
  - "AppState::Splash carries started: Instant inline (not on App) to enable easy testing via App::with_splash_start()"
  - "render/mod.rs size guard uses 60x20 minimum, displays 80x24 as recommended — matches CONTEXT.md spec"

patterns-established:
  - "Pattern: ratatui::run() for terminal lifecycle — never call enable_raw_mode manually"
  - "Pattern: poll(FRAME_RATE.saturating_sub(last_frame.elapsed())) for zero-CPU idle loop"
  - "Pattern: impl Widget for &App dispatches to sub-renderers based on AppState"
  - "Pattern: buf[(x, y)].set_symbol().set_style() for direct cell manipulation"
  - "Pattern: App::with_splash_start(Instant) constructor for deterministic time-based tests"

requirements-completed: [TUI-01, TUI-04, OFFICE-03, OFFICE-05]

# Metrics
duration: 4min
completed: 2026-03-12
---

# Phase 1 Plan 01: Scaffold and Event Loop Summary

**Rust binary scaffold with ratatui 0.30 dual-tick event loop, AppState machine (Splash->Office at 750ms), key-event handling with Press-filter, retro color palette, and stub render dispatch — 8 unit tests passing, clippy clean.**

## Performance

- **Duration:** 4 min
- **Started:** 2026-03-12T17:44:04Z
- **Completed:** 2026-03-12T17:48:14Z
- **Tasks:** 2
- **Files modified:** 13

## Accomplishments

- Compiling Rust binary with full module structure (app.rs, events.rs, palette.rs, render/) built from scratch
- Dual-tick event loop at 30fps/10Hz using poll-based timeout — zero CPU at idle
- AppState machine (Splash -> Office) tested with deterministic `App::with_splash_start()` constructor
- 8 unit tests passing: quit on q/Ctrl+C, KeyEventKind::Release filter, Splash->Office transition, resize no-crash, timing constants

## Task Commits

Each task was committed atomically:

1. **Task 1: Create Rust project scaffold, App struct, and event handling with tests** - `0e2ddd9` (feat)
2. **Task 2: Verify runtime behavior — quit, CPU usage, and splash transition** - `39c86eb` (feat)

## Files Created/Modified

- `Cargo.toml` - Package definition with ratatui 0.30 + crossterm 0.28, binary + lib targets
- `src/main.rs` - Entry point: `ratatui::run(|t| app::App::default().run(t))`
- `src/lib.rs` - Library root exposing pub modules for integration test access
- `src/app.rs` - App struct, AppState enum, dual-tick run() loop, handle_event(), tick()
- `src/events.rs` - handle_key() with KeyEventKind::Press filter for q and Ctrl+C
- `src/palette.rs` - Retro pixel color constants using Color::Rgb (SNES/GBA-era saturated palette)
- `src/render/mod.rs` - impl Widget for &App with 60x20 size guard, dispatches to sub-renderers
- `src/render/splash.rs` - Splash screen renderer stub with ASCII art logo placeholder
- `src/render/office.rs` - Office renderer stub (checkerboard floor placeholder)
- `src/render/too_small.rs` - "Too cramped" message renderer with current/required dimensions
- `tests/app_tests.rs` - 8 unit tests covering all plan behavior requirements

## Decisions Made

- Used `src/lib.rs` + `src/main.rs` binary+lib split so integration tests in `tests/` can use `office_minions::app::App` — without this, `tests/app_tests.rs` cannot access App type.
- Made `FRAME_RATE` and `SIM_TICK` public constants so the timing tests can assert the exact values without magic numbers.
- `AppState::Splash { started: Instant }` carries the start time inline (not on App struct) — enables `App::with_splash_start()` for deterministic time-based tests without sleeping.
- Followed ratatui 0.30 `impl Widget for &App` pattern (not `WidgetRef`) per research Pitfall 6.

## Deviations from Plan

None - plan executed exactly as written. The binary+lib split and `App::with_splash_start()` constructor were implied by the test requirements and executed as planned.

## Issues Encountered

None.

## User Setup Required

None - no external service configuration required.

## Next Phase Readiness

- Event loop, state machine, and render dispatch are fully operational
- Plan 02 can immediately implement the full office renderer (checkerboard floor, walls) in the stub files
- Binary launches, shows placeholder content, and quits cleanly on `q` or Ctrl+C
- All 8 tests passing, clippy clean — solid foundation for Plan 02

---
*Phase: 01-scaffold-and-event-loop*
*Completed: 2026-03-12*
