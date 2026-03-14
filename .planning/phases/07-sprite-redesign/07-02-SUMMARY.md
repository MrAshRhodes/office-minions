---
phase: 07-sprite-redesign
plan: 02
subsystem: ui
tags: [sprites, ratatui, rust, personas, pixel-art, walk-animation]

# Dependency graph
requires:
  - phase: 07-sprite-redesign
    plan: 01
    provides: 7x7 Sprite type, eye position constants, colour palette
provides:
  - PERSONA_0_IDLE through PERSONA_14_WALK2 (75 sprite const arrays)
  - PERSONA_0_WALK1/WALK2 through PERSONA_5_WALK1/WALK2 wired into WALK_POSES
  - 3 inline colour constants: MUG, PEN, EARBUD
affects: [07-03-persona-pool-assembly, 08-walking-agents]

# Tech tracking
tech-stack:
  added: []
  patterns:
    - Body-differentiated poses: idle/working/waiting use distinct rows 4-6 geometry (not just eye changes)
    - Walk cycle: left-leg-forward at col 1 vs col 5, arm swing at row 4/5 asymmetry
    - Accessory-as-silhouette: accessories occupy distinct sprite cells (headset band row 0, badge col 3, pen row 0 col 5)

key-files:
  created: []
  modified:
    - src/render/sprites.rs

key-decisions:
  - "Personas 0-5 completely redesigned per plan 02 character concepts — no carry-over from placeholder art"
  - "WALK_POSES updated to use real WALK1/WALK2 frames for personas 0-5 (previously idle copies)"
  - "POSES/BLINK_POSES/TOTAL_PERSONA_COUNT unchanged — plan 03 assembles the 30-persona final arrays"
  - "Inline colour constants MUG/PEN/EARBUD defined at point of use — persona-specific accessories that don't belong in global palette"
  - "Sunglasses persona (13): eye cells use SUNGLASSES bg colour so blink_sprite! macro still works correctly"

# Metrics
duration: 17min
completed: 2026-03-14
---

# Phase 7 Plan 02: Persona Sprite Art Summary

**75 sprite definitions covering personas 0-14 (IDLE/WORKING/WAITING/WALK1/WALK2), with 3 art style groups, 6 skin tones, and unique accessory silhouettes for each character**

## Performance

- **Duration:** ~17 min
- **Completed:** 2026-03-14
- **Tasks:** 1
- **Files modified:** 1

## Accomplishments

- 15 persona sprite sets (75 const arrays) defined with full IDLE/WORKING/WAITING/WALK1/WALK2 poses
- Art style groups implemented: personas 0-4 SNES/GBA chibi, 5-9 Genesis/Mega Drive bold, 10-14 Pokemon/Earthbound quirky
- 6 distinct skin tones across the pool: SKIN_A (p0), SKIN_B (p2, p6), SKIN_C (p9, p11, p14), SKIN_D (p1, p8, p10, p12, p13), SKIN_E (p4), SKIN_F (p5)
- 8 distinct hair colours: black, brown, blonde, red, purple, cyan, grey, auburn
- Unique accessories per persona: headset, round glasses/bob, red tie, coffee mug, over-ear headphones, badge lanyard, suspenders, bandana, bow tie, rolled sleeves, scarf, pen-behind-ear, beanie, sunglasses, earbuds
- Walk frames show leg alternation (col 1 vs col 5 in row 6) and arm swing (asymmetric rows 4-5)
- WALK_POSES wired to real WALK1/WALK2 frames for personas 0-5 (was idle placeholder copies)
- cargo build and all 155 tests pass

## Task Commits

1. **Task 1: Create personas 0-14 with all poses and walk frames** - `8829663` (feat)

## Files Created/Modified

- `src/render/sprites.rs` - 75 persona sprite consts + WALK_POSES updated (4556 lines added, 692 removed)

## Decisions Made

- Personas 0-5 completely redesigned to match the new character concepts in the plan (headset dev, blonde bob designer, PM with red tie, intern with mug, senior with headphones, engineer with badge)
- WALK_POSES now uses real walk art for personas 0-5 — this was previously placeholder idle copies
- POSES/BLINK_POSES/TOTAL_PERSONA_COUNT remain at 6 so the build stays clean; plan 03 expands to all 30
- Inline colour constants (MUG, PEN, EARBUD) declared at point-of-use rather than in the global palette — they are persona-specific and would be confusing in the shared section

## Deviations from Plan

None — plan executed exactly as written. The "replace 6 placeholders, add 6-14, don't touch POSES arrays" approach was followed precisely.

---

## Self-Check

### Files

- `src/render/sprites.rs`: FOUND (75 persona consts confirmed by `grep -c`)
- `PERSONA_14_WALK2`: FOUND

### Commits

- `8829663`: FOUND

## Self-Check: PASSED

---

*Phase: 07-sprite-redesign*
*Completed: 2026-03-14*
