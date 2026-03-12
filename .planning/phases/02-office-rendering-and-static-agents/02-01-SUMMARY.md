---
phase: 02-office-rendering-and-static-agents
plan: 01
subsystem: ui
tags: [rust, ratatui, sprites, pixel-art, data-model]

# Dependency graph
requires:
  - phase: 01-scaffold-and-event-loop
    provides: App/AppState types, palette.rs constants, render module structure, test helpers

provides:
  - AgentStatus enum (Idle, Working, Waiting, Error) in src/app.rs
  - AgentState struct with persona_from_name() and label() in src/app.rs
  - agents: Vec<AgentState> field on App struct
  - STATUS_WORKING/WAITING/ERROR/IDLE palette constants
  - 10 furniture palette constants (DESK_SURFACE, DESK_FRONT, WHITEBOARD, etc.)
  - 6 visually distinct 5x5 chibi persona sprite const arrays in src/render/sprites.rs
  - render_sprite(), status_style(), apply_status_tint() utilities

affects:
  - 02-02: Office layout rendering uses AgentState, PERSONAS, render_sprite, status_style
  - 03-animation: Animation system updates AgentStatus on agents Vec
  - 04-jsonl-watcher: Watcher populates App.agents with real AgentState values

# Tech tracking
tech-stack:
  added: []
  patterns:
    - SpriteCell = (&'static str, Color, Color) type alias for sprite cells
    - Sprite = [[SpriteCell; 5]; 5] const array pattern for pixel-art characters
    - EMPTY sentinel for transparent sprite cells (skip rendering to preserve floor)
    - persona_from_name: byte-sum mod 6 hash for deterministic persona assignment
    - label(): char_indices().nth(N) for safe UTF-8-aware truncation

key-files:
  created:
    - src/render/sprites.rs
  modified:
    - src/app.rs
    - src/palette.rs
    - src/render/mod.rs
    - tests/app_tests.rs
    - tests/render_tests.rs

key-decisions:
  - "SpriteCell tuple (&'static str, Color, Color) keeps sprite data as pure const — no heap allocation"
  - "EMPTY sentinel (space + Reset/Reset) signals skip-cell in render_sprite() to preserve floor color"
  - "persona_from_name uses byte-sum mod 6 — simple, deterministic, zero dependencies"
  - "label() uses char_indices().nth(8) for UTF-8-safe truncation at char boundaries, not byte offsets"
  - "Eye symbol uses middle dot (U+00B7) as Phase 2 placeholder; Phase 3 will swap by status"

patterns-established:
  - "Sprite transparency: EMPTY cells are skipped in render_sprite() to preserve background floor tiles"
  - "Status tinting: apply_status_tint() only patches cells with non-space symbols"
  - "Persona hash: project_name bytes summed, mod 6 — consistent across platforms"

requirements-completed: [AGENT-02, AGENT-03, AGENT-04, AGENT-06]

# Metrics
duration: 3min
completed: 2026-03-12
---

# Phase 02 Plan 01: Data Model, Palette, and Sprite Definitions Summary

**AgentStatus/AgentState data model, 6 chibi 5x5 persona sprites as const arrays, status tinting utilities, and 14 new palette constants — full foundation for Phase 2 rendering**

## Performance

- **Duration:** 3 min
- **Started:** 2026-03-12T18:49:29Z
- **Completed:** 2026-03-12T18:53:02Z
- **Tasks:** 1
- **Files modified:** 6 (+ 1 created)

## Accomplishments

- Defined `AgentStatus` enum and `AgentState` struct with `persona_from_name()` (byte-sum mod 6) and UTF-8-safe `label()` truncation; added `agents: Vec<AgentState>` field to App
- Created `src/render/sprites.rs` with 6 visually distinct chibi persona sprites as pure `const` 5x5 arrays plus `render_sprite()`, `status_style()`, and `apply_status_tint()` utilities
- Extended `palette.rs` with 4 STATUS colors and 10 furniture colors needed for Phase 2 rendering
- All 29 tests pass (14 app_tests + 15 render_tests); `cargo clippy -- -D warnings` clean

## Task Commits

Each task was committed atomically:

1. **Task 1: Data model, palette, and sprite definitions with tests** - `d2e843b` (feat)

_Note: TDD task — RED (failing tests written first) then GREEN (implementation to pass)._

## Files Created/Modified

- `src/app.rs` - Added AgentStatus enum, AgentState struct, agents Vec field on App
- `src/palette.rs` - Appended STATUS_WORKING/WAITING/ERROR/IDLE and 10 furniture constants
- `src/render/sprites.rs` - New file: 6 persona sprites, render_sprite(), status_style(), apply_status_tint()
- `src/render/mod.rs` - Added `pub mod sprites`
- `tests/app_tests.rs` - Added 7 new tests: persona range/stable/coverage, label short/truncation/utf8
- `tests/render_tests.rs` - Added 6 new tests: persona count, sprite coverage, status tints x3, visually distinct

## Decisions Made

- `SpriteCell` as `(&'static str, Color, Color)` tuple type alias keeps all sprite data as zero-cost `const` with no heap allocation
- `EMPTY` sentinel (space + Color::Reset/Reset) used for transparent cells — `render_sprite()` skips these to prevent floor tile corruption (Pitfall 1 from research)
- `persona_from_name` uses `bytes().map(|b| b as usize).sum() % 6` — simple, deterministic, cross-platform stable
- `label()` uses `char_indices().nth(8)` to truncate at char boundaries, not byte offsets — safe for multi-byte UTF-8 like combining characters
- Eye symbol is middle dot U+00B7 (·) as Phase 2 working-pose placeholder; Phase 3 will swap expressions by status
- `apply_status_tint()` only patches non-space cells, avoiding floor color corruption when rendering status overlays

## Deviations from Plan

None — plan executed exactly as written. TDD flow followed: RED (failing tests) committed first, then GREEN (implementation).

## Issues Encountered

None — compilation succeeded on first attempt, all 29 tests passed immediately after implementation.

## User Setup Required

None - no external service configuration required.

## Next Phase Readiness

- All contracts needed by Plan 02 (office layout with agents) are now in place: `AgentStatus`, `AgentState`, `PERSONAS`, `render_sprite()`, `status_style()`
- Plan 02 can immediately begin placing agents on office desks and rendering the static layout
- Blocker from STATE.md still applies: cross-terminal validation of block characters (FULL/UPPER/LOWER) recommended before finalizing sprite set

---
*Phase: 02-office-rendering-and-static-agents*
*Completed: 2026-03-12*
