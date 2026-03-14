---
phase: 08-walking-animations
plan: 02
subsystem: ui
tags: [walking, pathfinding, app-state, lifecycle, rust]

# Dependency graph
requires:
  - phase: 08-walking-animations
    provides: OfficeMap geometry seam, desk anchors, activity pads, and Manhattan helper from plan 01
provides:
  - WalkState on AgentState with stable desk slots and current walk anchors
  - target selection between Desk and shared ActivityPad destinations
  - A* route planning with reroute stability window and tick-driven step cadence
  - blink suppression during walking with normal blink resuming after arrival
  - lifecycle/app tests covering route creation, reroute stability, cadence, and blink recovery
affects: [08-03-anchor-rendering]

# Tech tracking
tech-stack:
  added: []
  patterns:
    - App-level sync_walking_targets() pass normalizes route planning after any activity change
    - advance_walking() moves one cell every WALK_TICKS_PER_CELL ticks and reroutes only at step boundaries
    - desk_slot and walk_anchor are now the stable identity source for agent placement

key-files:
  created:
    - .planning/phases/08-walking-animations/08-02-SUMMARY.md
  modified:
    - src/app.rs
    - tests/agent_lifecycle_tests.rs
    - tests/app_tests.rs

key-decisions:
  - "Working activities map to exclusive shared activity pads; Idle and Waiting map back to the agent's desk anchor"
  - "Preferred activity pads are sticky per agent session and fall back to nearest free pad with lowest-index tie-break"
  - "Reroutes wait for four stable ticks and only rebuild at a completed step boundary"
  - "When a session starts fading out, walking stops immediately but the current walk_anchor is preserved for later render/fade work"

patterns-established:
  - "Route planning should happen through sync_walking_targets() rather than ad hoc per-call pathfinding"
  - "Tests that only care about blink cadence should keep agents stationary; Working agents now legitimately start walking"

requirements-completed: [WALK-01, WALK-02, WALK-05]

# Metrics
duration: 33min
completed: 2026-03-14
---

# Phase 8 Plan 02: Walking State and Routing Summary

**Stable desk ownership, A*-planned desk/activity walks, and 3-tick movement cadence now exist in app state ahead of the anchor-based renderer rewrite**

## Performance

- **Duration:** 33 min
- **Started:** 2026-03-14T~15:03Z
- **Completed:** 2026-03-14T15:36:03Z
- **Tasks:** 2
- **Files modified:** 3

## Accomplishments
- Added stable `desk_slot`, `walk_anchor`, `preferred_activity_pad`, and `WalkState` fields to `AgentState`
- Implemented `sync_walking_targets()`, desk/activity target selection, and `pathfinding::astar` route planning over `OfficeMap`
- Added `advance_walking()` with 3 ticks per cell, 4-tick reroute stability, and blink suppression while moving
- Covered the new behavior with lifecycle and app tests for route creation, reroute timing, cadence, and blink recovery

## Task Commits

1. **Task 1: Add stable desk slots, walk state, and target selection** - `aa574ea` (feat)
2. **Task 2: Advance walking on ticks and suppress blink during transit** - `aa574ea` (feat)

## Files Created/Modified
- `src/app.rs` - Added movement state, desk-slot allocation, route planning, reroute handling, tick-driven walking, and fade-out walk preservation
- `tests/agent_lifecycle_tests.rs` - Added route-creation and reroute-stability integration tests plus compile-time coverage for the new movement fields
- `tests/app_tests.rs` - Added cadence and blink-resume tests, updated helpers for All-mode office apps, and tightened old blink tests to avoid movement noise

## Decisions Made
- Target planning now runs in one app-level reconciliation pass after activity updates so live JSONL, debug mock events, and inactivity timeouts all share the same policy
- Working agents keep an existing pad reservation if they are already on it or walking toward it, which prevents unnecessary churn
- Fade-out clears `walk` but preserves `walk_anchor`, setting up the renderer work in plan 03 without snapping agents back to their desks

## Deviations from Plan

### Auto-fixed Issues

**1. [Rule 1 - Bug] Bubble refresh countdown regressed when mock activity updates moved earlier in the tick**
- **Found during:** Task 2 (full app test sampling)
- **Issue:** `test_bubble_reset_on_activity_change` dropped from `35` to `34` because the new debug activity ordering caused refreshed bubbles to lose a tick immediately
- **Fix:** Moved mock activity advancement back to the end of the tick and re-synced walking targets afterward
- **Files modified:** src/app.rs
- **Verification:** `cargo test --test app_tests test_bubble_reset_on_activity_change`
- **Committed in:** aa574ea

**2. [Rule 1 - Bug] Existing blink staggering test started measuring walking suppression instead of blink offsets**
- **Found during:** Task 2 (app/render sampling)
- **Issue:** The old test used two `Working` agents, which now correctly start walking and suppress blink, so it was no longer isolating blink-offset behavior
- **Fix:** Updated the test to use stationary `Idle` agents while preserving the staggered-offset assertion
- **Files modified:** tests/app_tests.rs
- **Verification:** `cargo test --test app_tests test_blink_offset_staggers_agents`
- **Committed in:** aa574ea

---

**Total deviations:** 2 auto-fixed (2 Rule 1 bugs)
**Impact on plan:** Both fixes preserved existing non-walking behavior while keeping the new walking model intact.

## Issues Encountered
- The first implementation of `advance_walking()` hit a borrow-checker conflict when updating `walk_anchor` while mutably borrowing `walk`; restructuring the loop around a single mutable agent borrow resolved it cleanly.

## Next Phase Readiness
- `08-03` can render from `agent.walk_anchor` and inspect `agent.walk.frame` directly
- Fade-out now preserves in-world position, so the remaining renderer work can keep disappearing agents anchored to their last walked cell
- Manual verification is still pending because the anchor-based render path has not been switched on yet

---
*Phase: 08-walking-animations*
*Completed: 2026-03-14*
