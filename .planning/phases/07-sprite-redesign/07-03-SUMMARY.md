---
phase: 07-sprite-redesign
plan: 03
subsystem: ui
tags: [sprites, ratatui, rust, personas, easter-eggs, validation]

# Dependency graph
requires:
  - phase: 07-sprite-redesign
    plan: 02
    provides: Personas 0-14 and the 7x7 sprite infrastructure
provides:
  - Full 40-persona roster (30 regular office workers + 10 Easter eggs)
  - Final `POSES`, `BLINK_POSES`, and `WALK_POSES` tables covering every persona index
  - Separate shuffled regular/easter-egg pools in `App`
  - Sprite validation for the completed roster (`cargo test --lib`, `cargo build`)
affects: [07-04-validation-checkpoint, 08-walking-agents]

# Tech tracking
tech-stack:
  added: []
  patterns:
    - Metadata-driven sprite generation for personas 15-39 via `LazyLock`
    - Separate regular/easter-egg assignment pools with deterministic session shuffles
    - Full-array lookup pattern retained for `pose_sprite()` / `walk_sprite()`

key-files:
  created: []
  modified:
    - src/render/sprites.rs
    - src/app.rs

key-decisions:
  - "Expanded the persona roster to 30 regular workers plus 10 Easter egg personas while keeping a single indexed sprite API"
  - "Used metadata-driven sprite builders and `LazyLock` arrays instead of hand-maintaining 125 extra const sprite blocks"
  - "Regular persona assignment now shuffles only indices 0..29; Easter egg assignment draws from a separate shuffled 30..39 pool"

requirements-completed: [SPRITE-01, SPRITE-02, SPRITE-03, SPRITE-04, SPRITE-05, SPRITE-07]

# Metrics
duration: 60min
completed: 2026-03-14
---

# Phase 7 Plan 03: Full Persona Roster Summary

**Completed the sprite roster with personas 15-29, 10 Easter egg characters, final pose lookup tables, and deterministic regular/easter-egg assignment pools**

## Performance

- **Duration:** ~60 min
- **Completed:** 2026-03-14
- **Tasks:** 2
- **Files modified:** 2

## Accomplishments

- Expanded the sprite roster from the first 15 workers to the full 40-persona pool: 30 regular office workers plus 10 rare Easter egg characters
- Replaced the placeholder lookup tables with final `POSES`, `BLINK_POSES`, and `WALK_POSES` coverage for every valid persona index
- Added generated office-worker and mascot pose builders behind `LazyLock`, keeping the runtime API unchanged while avoiding a giant manual sprite block
- Split persona assignment into two deterministic shuffled pools: regular workers in `0..30`, Easter eggs in `30..40`
- Verified the completed roster with `cargo test --lib` and `cargo build`

## Task Commits

1. **Task 1 + Task 2: Complete the remaining roster and wire final lookup tables** - `d9580ce` (feat)

## Files Created/Modified

- `src/render/sprites.rs` - generated persona builders, final `POSES` / `BLINK_POSES` / `WALK_POSES`, 40-persona coverage tests
- `src/app.rs` - separate regular/easter-egg pools and updated pool-bound tests

## Decisions Made

- Kept the public sprite API stable (`pose_sprite`, `walk_sprite`, `TOTAL_PERSONA_COUNT`) while switching the backing storage to metadata-generated tables
- Reserved indices `0..29` for regular workers and `30..39` for Easter eggs so downstream walking/render logic can treat the full pool uniformly
- Used deterministic shuffle seeds for both pools so debug mode stays reproducible and live sessions stay stable

## Deviations from Plan

- Instead of writing all remaining sprite const arrays by hand, the final roster is generated from metadata at startup through `LazyLock`. This preserved the single-source-of-truth API while keeping the sprite data maintainable.

## Issues Encountered

- The initial render tests still assumed a 6-persona world; that integration cleanup was moved into plan 04’s validation commit after the sprite roster itself was complete.

---
*Phase: 07-sprite-redesign*
*Completed: 2026-03-14*
