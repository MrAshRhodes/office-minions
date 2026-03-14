---
phase: 08-walking-animations
plan: 01
subsystem: ui
tags: [walking, pathfinding, office-map, ratatui, rust]

# Dependency graph
requires:
  - phase: 07-sprite-redesign
    provides: 7x7 sprites, walk frames, and the current office render constants
provides:
  - pathfinding crate dependency ready for A* route planning
  - GridPos, AnchorTarget, OfficeMap geometry seam in office.rs
  - desk_anchor(), activity_pads(), anchor_to_sprite_origin(), anchor_to_label_row()
  - canonical office blocker coverage for desks, table, plants, and cooler
  - render tests covering blocked cells, walkable anchors, and cardinal neighbors
affects: [08-02-routing, 08-03-anchor-rendering]

# Tech tracking
tech-stack:
  added: [pathfinding]
  patterns:
    - Office-local foot-anchor coordinates relative to the centered desk cluster
    - OfficeMap::from_layout() derives blockers from existing office constants/helpers
    - Manhattan helper + cardinal-only neighbors for later A* routing

key-files:
  created:
    - .planning/phases/08-walking-animations/08-01-SUMMARY.md
  modified:
    - Cargo.toml
    - Cargo.lock
    - src/render/office.rs
    - tests/render_tests.rs

key-decisions:
  - "Office-local X coordinates stay relative to the centered desk cluster so later render transforms remain resize-safe"
  - "Desk anchors use foot-anchor cells above/below desks even when the top-row sprite render is clipped by the wall"
  - "Shared activity pads ship as one deterministic six-pad row in the central aisle / meeting-table band"
  - "OfficeMap keeps blocker coverage explicit for desks, meeting table, left/right plants, and water cooler before any app state changes land"

patterns-established:
  - "Walking geometry lives in render/office.rs beside the existing layout constants; app.rs should consume helpers instead of duplicating map math"
  - "Anchor transforms should always flow through anchor_to_sprite_origin()/anchor_to_label_row() rather than ad hoc desk-slot math"

requirements-completed: [WALK-03]

# Metrics
duration: 24min
completed: 2026-03-14
---

# Phase 8 Plan 01: Office Geometry Seam Summary

**Shared office-local walk geometry, canonical blocker coverage, and anchor helpers now exist ahead of the movement-state and render rewrites**

## Performance

- **Duration:** 24 min
- **Started:** 2026-03-14T~14:59Z
- **Completed:** 2026-03-14T15:22:58Z
- **Tasks:** 1
- **Files modified:** 4

## Accomplishments
- Added `pathfinding = "4"` so the next plan can wire A* without another dependency pass
- Introduced `GridPos`, `AnchorTarget`, `OfficeMap`, and shared anchor transforms in `src/render/office.rs`
- Derived desk anchors, activity pads, and blocker rectangles from the existing office constants rather than a second hardcoded map
- Landed render tests proving blocked furniture cells, walkable anchors, and cardinal-only neighbor expansion

## Task Commits

1. **Task 1: Add office-local anchor geometry and collision map** - `c58b896` (feat)

## Files Created/Modified
- `Cargo.toml` - Added the `pathfinding` dependency required for upcoming A* route planning
- `Cargo.lock` - Locked the new `pathfinding` dependency tree for Rust 1.86
- `src/render/office.rs` - Added office-local anchor types, `OfficeMap`, blocker derivation, anchor transforms, and Manhattan helper
- `tests/render_tests.rs` - Added Phase 8 geometry assertions for blockers, anchors, and cardinal neighbors

## Decisions Made
- Kept office-local coordinates relative to the centered desk cluster so walking state remains independent of terminal width
- Used desk foot-anchor cells instead of sprite top-left coordinates to keep future pathfinding simple and readable
- Fixed the shared activity pads to one deterministic aisle row for clarity and stable tests

## Deviations from Plan

### Auto-fixed Issues

**1. [Rule 3 - Blocking] Phase 8 geometry tests already existed in the working tree before implementation**
- **Found during:** Task 1 (adding the OfficeMap seam)
- **Issue:** The new `office_map_*` tests were already authored in `tests/render_tests.rs`, so the plan’s required test changes were present but the production geometry layer was missing
- **Fix:** Implemented the geometry seam against those existing tests instead of re-adding a duplicate test block
- **Files modified:** src/render/office.rs, Cargo.toml, Cargo.lock
- **Verification:** `cargo test office_map_` and `cargo test --test app_tests --test render_tests`
- **Committed in:** c58b896

---

**Total deviations:** 1 auto-fixed (1 Rule 3 blocker)
**Impact on plan:** No scope creep. The blocker was the missing production map layer, not the tests.

## Issues Encountered
- An initial compile failed because `desk_anchor()` moved a `DeskSlot` out of the returned array; deriving `Clone, Copy` on the internal slot struct resolved it cleanly.

## Next Phase Readiness
- `08-02` can now consume `08-01-SUMMARY.md`, `OfficeMap`, `desk_anchor()`, `activity_pads()`, and `manhattan_distance()` directly
- The pathfinding crate is locked and ready for routing work in `src/app.rs`
- Render transforms for live anchors are available before the renderer switches away from desk-slot indexing

---
*Phase: 08-walking-animations*
*Completed: 2026-03-14*
