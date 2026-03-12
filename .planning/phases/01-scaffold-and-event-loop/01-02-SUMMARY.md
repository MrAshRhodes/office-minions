---
phase: 01-scaffold-and-event-loop
plan: 02
subsystem: ui
tags: [ratatui, rust, ascii-art, tui, pixel-art, render]

# Dependency graph
requires:
  - phase: 01-scaffold-and-event-loop/01-01
    provides: AppState enum, App struct, render module stubs, palette constants skeleton, dual-tick event loop
provides:
  - Fully rendered ASCII art splash screen with "Office Minions" pixel-art branding
  - Scalable office skeleton with checkerboard floor (FLOOR_LIGHT/FLOOR_DARK) and Unicode block walls
  - Playful in-character "too cramped" terminal-too-small guard with live dimensions
  - Widget dispatch in render/mod.rs routing size-guard → splash/office by AppState
  - 9 render unit tests validating buffer output for all three renderers and dispatch
affects:
  - Phase 2 (Office Rendering and Static Agents) — inherits office.rs as base canvas for desks/furniture
  - Phase 3 (Animation) — splash/office/too_small renderers are the surface agents animate on top of

# Tech tracking
tech-stack:
  added: []
  patterns:
    - "TDD RED/GREEN with ratatui Buffer::empty for render unit tests"
    - "Size guard checked first in Widget render before state dispatch (Pitfall 3 prevention)"
    - "Direct cell manipulation via buf.get_mut(x,y).set_symbol().set_style() for office tiles"
    - "Checkerboard floor via (x + y) % 2 == 0 on FLOOR_LIGHT/FLOOR_DARK"
    - "Back wall (3 rows: WALL_TOP/WALL_FACE/WALL_SHADOW) + side walls (WALL_COLS=2) + 1-row status bar placeholder"

key-files:
  created:
    - tests/render_tests.rs — 9 unit tests for all renderers and Widget dispatch
  modified:
    - src/render/splash.rs — pixel-art block logo (ACCENT teal) + SPLASH_TEXT title + dim tagline
    - src/render/office.rs — checkerboard floor + Unicode block walls, scales with terminal
    - src/render/too_small.rs — "office too cramped" message with current/required dimensions
    - src/render/mod.rs — size guard + AppState dispatch (was stub)
    - src/palette.rs — added ACCENT, SPLASH_TEXT, BG_DARK constants

key-decisions:
  - "Render tests use ratatui Buffer::empty(Rect::new(0,0,w,h)) — direct buffer assertion, no terminal"
  - "Size guard triggers at 60x20 in code but display message says 'Need at least: 80x24' (user decision)"
  - "Office fills full terminal area, leaving 1 bottom row reserved as status bar placeholder for Phase 2"
  - "No furniture or sprites in Phase 1 — checkerboard floor + walls is deliberately the complete visual"
  - "splash.rs pixel-art logo uses full-block U+2588 characters with ACCENT teal color, title in SPLASH_TEXT yellow"

patterns-established:
  - "Pattern: render tests use Buffer::empty not terminal — fast, deterministic, no I/O"
  - "Pattern: size guard in Widget::render fires before state match — always first check"
  - "Pattern: office.rs reserves bottom row for status bar (Phase 2 will write into it)"

requirements-completed: [OFFICE-02, OFFICE-04]

# Metrics
duration: 15min
completed: 2026-03-12
---

# Phase 1 Plan 02: Visual Renderers Summary

**ASCII art splash screen + scalable office skeleton (checkerboard floor + Unicode block walls) + terminal size guard, all tested via ratatui Buffer assertions**

## Performance

- **Duration:** ~15 min
- **Started:** 2026-03-12T18:52:00Z
- **Completed:** 2026-03-12T19:10:00Z
- **Tasks:** 2 (Task 1: TDD RED + GREEN; Task 2: Human visual approval checkpoint)
- **Files modified:** 6

## Accomplishments
- Implemented all three renderers (splash, office, too_small) with full test coverage — 9 render tests added, all passing
- Office skeleton renders a genuinely charming checkerboard floor with SNES-era saturated colors and 3-layer Unicode block walls, scaling with terminal size
- Splash screen displays "Office Minions" in pixel-art block letter style (U+2588 full-block characters) with retro teal/yellow palette
- Visual experience received human approval — the empty office with checkerboard floor was confirmed as "looking like a game level before characters spawn"

## Task Commits

Each task was committed atomically:

1. **Task 1 (RED): Failing render tests** - `6c1d5be` (test)
2. **Task 1 (GREEN): Implement all three renderers** - `a3c9a41` (feat)

_Note: Task 2 was a human-verify checkpoint requiring no code changes — approved by user._

## Files Created/Modified
- `tests/render_tests.rs` — 9 render unit tests using Buffer::empty for too_small, office checkerboard, splash, and Widget dispatch
- `src/render/splash.rs` — pixel-art block logo in ACCENT teal + "Office Minions" title in SPLASH_TEXT yellow + "watching your agents work" tagline in DarkGray, centered on BG_DARK background
- `src/render/office.rs` — back wall (3 rows: WALL_TOP/WALL_FACE/WALL_SHADOW), side walls (WALL_COLS=2, WALL_FACE/WALL_SHADOW), checkerboard floor (FLOOR_LIGHT/FLOOR_DARK alternating via (x+y)%2), 1-row status bar placeholder reserved at bottom
- `src/render/too_small.rs` — "The office is too cramped!" message with current dimensions and "Need at least: 80x24" hint, centered via ratatui Paragraph
- `src/render/mod.rs` — replaced placeholder stub with size guard (< 60x20) dispatching to too_small, then AppState match routing to splash or office
- `src/palette.rs` — added ACCENT (teal), SPLASH_TEXT (yellow), BG_DARK constants needed by renderers

## Decisions Made
- Size guard code threshold is 60x20 but display message reads "Need at least: 80x24" — user decision to give comfortable headroom in the message while keeping a tighter technical trigger
- Office fills full terminal area, leaving exactly 1 bottom row reserved for Phase 2 status bar — future plans write into this reserved row without modifying office.rs
- No furniture or sprites in Phase 1; the checkerboard floor + walls is complete and intentional — "looks like a game level before characters spawn"
- Splash pixel-art uses ACCENT (teal) for the logo block letters and SPLASH_TEXT (yellow) for the text title beneath it

## Deviations from Plan

None — plan executed exactly as written.

## Issues Encountered

None — TDD RED/GREEN cycle worked cleanly. All 9 render tests passed on first GREEN commit. Cargo clippy -D warnings: zero warnings.

## User Setup Required

None — no external service configuration required.

## Next Phase Readiness
- Office rendering foundation is solid: checkerboard floor and walls scale correctly, size guard handles edge cases
- office.rs reserves a 1-row status bar slot at bottom — Phase 2 can write into it without restructuring
- render/mod.rs dispatch pattern is extensible — Phase 2 can add new AppState variants cleanly
- All Phase 1 success criteria met and human-approved: binary launches, renders office, exits cleanly, handles resize, CPU idle at <5%

## Self-Check: PASSED

- SUMMARY.md: FOUND at .planning/phases/01-scaffold-and-event-loop/01-02-SUMMARY.md
- Commit 6c1d5be (TDD RED): FOUND
- Commit a3c9a41 (TDD GREEN): FOUND

---
*Phase: 01-scaffold-and-event-loop*
*Completed: 2026-03-12*
