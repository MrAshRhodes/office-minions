---
phase: 08-walking-animations
plan: 03
subsystem: ui
tags: [walking, renderer, ratatui, bubbles, labels, rust]

# Dependency graph
requires:
  - phase: 08-walking-animations
    provides: OfficeMap anchor helpers, desk anchors, and activity pads from plan 01
  - phase: 08-walking-animations
    provides: live walk_anchor state, walk frames, and fade-out anchor preservation from plan 02
provides:
  - anchor-based agent rendering driven by walk_anchor instead of enumerate() desk order
  - moving labels and speech bubbles that stay clamped inside office bounds
  - walk-frame rendering with blink suppression and preserved tint/fade/flash treatment
  - approved live-scene verification for walking readability in debug mode
affects: [phase-08-closeout, v1.1-milestone-closeout]

# Tech tracking
tech-stack:
  added: []
  patterns:
    - renderer position derives from AgentState.walk_anchor with desk_slot only used for stable identity/fallback
    - overlay placement shares the same anchor transform and office-bound clamping rules as the sprite

key-files:
  created:
    - .planning/phases/08-walking-animations/08-03-SUMMARY.md
  modified:
    - src/render/office.rs
    - tests/render_tests.rs
    - tests/agent_lifecycle_tests.rs
    - .planning/STATE.md
    - .planning/ROADMAP.md
    - .planning/REQUIREMENTS.md

key-decisions:
  - "Walking sprites, labels, and bubbles render from the live walk anchor so desk-slot vector order no longer controls on-screen position"
  - "Bubble and label clamping stay inside the office interior and avoid the wall rows/status bar while following moving agents"
  - "Human debug verification on 2026-03-14 approved the nearest-pad routing fix and final walking readability"

patterns-established:
  - "Any future moving overlay should derive placement from anchor_to_sprite_origin()/anchor_to_label_row() instead of desk-slot math"
  - "Visual verification for terminal animation closes the loop after automated render tests, because cadence/readability are human-judged"

requirements-completed: [WALK-04, WALK-05]

# Metrics
duration: 4min
completed: 2026-03-14
---

# Phase 8 Plan 03: Anchor-Based Walking Render Summary

**Walking agents now render from their live path anchor with attached labels and speech bubbles, and the debug office scene has human approval for movement readability**

## Performance

- **Duration:** 4 min
- **Started:** 2026-03-14T16:19:16Z
- **Completed:** 2026-03-14T16:22:35Z
- **Tasks:** 2
- **Files modified:** 7

## Accomplishments
- Switched sprite placement, label placement, and bubble attachment onto the live `walk_anchor` render path in `src/render/office.rs`
- Covered the moved render path with focused render/lifecycle tests for walk-anchor placement, overlay following, walk-frame selection, and fade-out-from-anchor behavior
- Closed the blocking checkpoint with human approval of the live debug scene after the nearest-pad routing fix

## Task Commits

1. **Task 1: Render sprites, labels, and bubbles from the live walk anchor** - `n/a` (git writes blocked in this sandbox)
2. **Task 2: Visually verify walking readability in debug mode** - `n/a` (human-verify approval; no code change to commit)

**Plan metadata:** `n/a` (git writes blocked in this sandbox)

## Files Created/Modified
- `src/render/office.rs` - Renders moving agents, labels, and speech bubbles from `walk_anchor`, uses walk frames during transit, and keeps fade/tint behavior anchored away from desks
- `tests/render_tests.rs` - Verifies sprite placement at live anchors, moving overlay clamping, and walk-frame-over-blink rendering
- `tests/agent_lifecycle_tests.rs` - Verifies fade-out stays at the last walked anchor instead of snapping back to desk
- `.planning/phases/08-walking-animations/08-03-SUMMARY.md` - Captures the final Phase 8 closeout and sandbox limitations
- `.planning/STATE.md` - Advances project state to Phase 8 complete with updated progress, metrics, and blockers
- `.planning/ROADMAP.md` - Marks Phase 8 and milestone v1.1 complete
- `.planning/REQUIREMENTS.md` - Marks all walking requirements complete

## Decisions Made
- Kept `desk_slot` as stable identity/fallback data while making `walk_anchor` the single render-position source
- Preserved the Phase 7 palette by adding walking emphasis without flattening sprite foreground colours
- Treated the user’s approved checkpoint as the required Task 2 verification signal and completed closeout without rerunning the interactive TUI loop

## Deviations from Plan

None - plan executed as written for the approved checkpoint continuation.

## Issues Encountered
- `cargo test` still reports the pre-existing watcher timeouts in `tests/watcher_tests.rs` (`test_watcher_detects_new_jsonl`, `test_watcher_detects_append`). Those failures are unrelated to the Phase 08-03 renderer changes and remain deferred.
- Git writes are blocked in this sandbox, so task commits and the final docs commit could not be created here.

## User Setup Required

None - no external service configuration required.

## Next Phase Readiness
- Phase 8 is complete and the roadmap/requirements can close out milestone v1.1 Sprite Improvements
- Remaining non-phase blockers are the sandbox git-write restriction and the unrelated watcher-test timeouts already logged in `deferred-items.md`

## Self-Check: PASSED

- Confirmed `.planning/phases/08-walking-animations/08-03-SUMMARY.md` exists on disk.
- Commit hashes were intentionally not claimed because `.git` is not writable in this sandbox.

---
*Phase: 08-walking-animations*
*Completed: 2026-03-14*
