---
phase: 07-sprite-redesign
plan: 01
subsystem: ui
tags: [sprites, ratatui, rust, personas, animation, pixel-art]

# Dependency graph
requires:
  - phase: 06-project-directory-filter
    provides: Stable render layer and app.rs structure to build on
provides:
  - 7x7 Sprite type alias (was 5x5), all layout constants updated
  - EYE_ROW=2, EYE_COL_L=1, EYE_COL_R=5, SPRITE_DIM=7 constants
  - TOTAL_PERSONA_COUNT=6 constant
  - blink_sprite! macro targeting 7x7 eye positions
  - apply_status_tint loop covering full 7x7 region
  - walk_sprite() function with WALK_POSES placeholder array
  - SLOT_WIDTH=13, CLUSTER_WIDTH=52, LABEL_OFFSET=7, SPRITE_HEIGHT=7 in office.rs
  - shuffled persona pool (Fisher-Yates + seeded LCG) on App struct
  - App::next_persona() for pool-based persona assignment
  - 6 expanded colour palette constants (SKIN_D/E/F, additional hair/clothing)
  - 16 unit tests covering all sprite invariants + shuffle pool
affects: [08-walking-agents, any phase using sprites or persona assignment]

# Tech tracking
tech-stack:
  added: []
  patterns:
    - Fisher-Yates shuffle with seeded LCG (no external RNG crate)
    - Const eye position constants (EYE_ROW, EYE_COL_L, EYE_COL_R) used in macro and tests
    - blink_sprite! macro mutates const sprite at eye cells only (idiomatic const in Rust)
    - Private rng_state field on App prevents external mutation of LCG state

key-files:
  created: []
  modified:
    - src/render/sprites.rs
    - src/render/office.rs
    - src/app.rs
    - tests/render_tests.rs

key-decisions:
  - "Sprite type upgraded from [[SpriteCell; 5]; 5] to [[SpriteCell; 7]; 7] — all downstream constants (SLOT_WIDTH, CLUSTER_WIDTH, LABEL_OFFSET, SPRITE_HEIGHT) updated atomically"
  - "EYE_ROW=2, EYE_COL_L=1, EYE_COL_R=5 codified as public constants so blink macro and tests share single source of truth"
  - "WALK_POSES uses idle pose as placeholder — plans 02/03 replace with actual walk art"
  - "Persona pool uses Fisher-Yates with seeded LCG (no new crate dependency); debug mode uses fixed seed 42 for deterministic demos"
  - "rng_state is private on App to prevent external mutation; draw_persona inline function mirrors next_persona() pre-construction"
  - "handle_fs_event now calls self.next_persona() for new agent creation (was missing, Rule 1 fix)"

patterns-established:
  - "Eye position constants: use EYE_ROW/EYE_COL_L/EYE_COL_R everywhere, never hard-code [2][1]/[2][5]"
  - "Pool pattern: shuffled Vec<usize> on App with wrapping index; Easter egg pool is secondary drain before normal pool"
  - "Integration test compatibility: use App::default() or App::new() instead of struct literals when App gains private fields"

requirements-completed: [SPRITE-01, SPRITE-06]

# Metrics
duration: 24min
completed: 2026-03-14
---

# Phase 7 Plan 01: Sprite Infrastructure Upgrade Summary

**7x7 Sprite type alias, updated layout constants, Fisher-Yates persona pool shuffle, and 16 invariant-covering tests establishing the 7x7 foundation**

## Performance

- **Duration:** 24 min
- **Started:** 2026-03-14T~10:50Z
- **Completed:** 2026-03-14T~11:14Z
- **Tasks:** 2
- **Files modified:** 4

## Accomplishments
- Sprite type alias upgraded from 5x5 to 7x7 with eye position constants (EYE_ROW=2, EYE_COL_L=1, EYE_COL_R=5)
- All layout constants updated: SLOT_WIDTH=13, CLUSTER_WIDTH=52, LABEL_OFFSET=7, SPRITE_HEIGHT=7
- blink_sprite! macro retargeted to [2][1] and [2][5]; apply_status_tint loops cover full 7x7 region
- walk_sprite() function with WALK_POSES placeholder array (plans 02/03 will replace with final art)
- Fisher-Yates persona pool shuffle with seeded LCG added to App; handle_fs_event now draws from pool
- 16 unit tests across sprites.rs, office.rs, and app.rs covering all SPRITE requirement invariants

## Task Commits

1. **Task 1: Upgrade Sprite type to 7x7 and update all layout constants** - `cbfaf42` (feat)
2. **Task 2: Implement persona pool shuffle and Easter egg roll in app.rs** - `4f7f12d` (feat)

## Files Created/Modified
- `src/render/sprites.rs` - 7x7 Sprite type, eye constants, SPRITE_DIM, TOTAL_PERSONA_COUNT, blink_sprite! macro, 7x7 persona sprites, WALK_POSES, walk_sprite(), 6 new tests
- `src/render/office.rs` - SLOT_WIDTH=13, CLUSTER_WIDTH=52, LABEL_OFFSET=7, SPRITE_HEIGHT=7, sprite_y saturating_sub(7), speech bubble center col 3, 2 new tests
- `src/app.rs` - shuffle_pool(), persona_pool/next_persona_idx/easter_egg_pool/rng_state on App, App::next_persona(), handle_fs_event pool draw, with_splash_start pool init, 6 new tests
- `tests/render_tests.rs` - Updated 5x5 eye/dimension references to 7x7 (EYE_ROW/EYE_COL_L/EYE_COL_R, SPRITE_DIM), App struct literal fixed to App::default()

## Decisions Made
- Codified eye position as public constants (EYE_ROW, EYE_COL_L, EYE_COL_R) — blink macro and tests share a single source of truth
- WALK_POSES copies idle pose as placeholder — final walk art deferred to plans 02/03
- Fisher-Yates LCG uses no external crate; debug mode uses seed 42 for deterministic demos
- rng_state is a private field on App to prevent external mutation

## Deviations from Plan

### Auto-fixed Issues

**1. [Rule 1 - Bug] handle_fs_event was not assigning persona from pool for new agents**
- **Found during:** Task 2 (persona pool implementation)
- **Issue:** App::new() correctly called draw_persona() for initial agents, but handle_fs_event() created new agents via AgentState::from_session() without overriding persona with next_persona()
- **Fix:** Added `agent.persona = self.next_persona();` after from_session() call in handle_fs_event
- **Files modified:** src/app.rs
- **Verification:** All 155 tests pass including agent lifecycle tests
- **Committed in:** 4f7f12d (Task 2 commit)

**2. [Rule 1 - Bug] Integration tests using 5x5 sprite dimensions and eye positions**
- **Found during:** Task 2 (running full test suite)
- **Issue:** tests/render_tests.rs test_blink_pose_differs used hardcoded `[1][1]` and `[1][3]` (5x5 positions); test_poses_distinct and test_personas_visually_distinct looped over `0..5` instead of SPRITE_DIM
- **Fix:** Updated all three tests to use EYE_ROW/EYE_COL_L/EYE_COL_R constants and SPRITE_DIM
- **Files modified:** tests/render_tests.rs
- **Verification:** All 43 render_tests pass
- **Committed in:** 4f7f12d (Task 2 commit)

**3. [Rule 1 - Bug] Integration test constructing App with struct literal (private rng_state field)**
- **Found during:** Task 2 (running full test suite)
- **Issue:** test_widget_large_area_office_state_shows_office used App struct literal syntax; new private rng_state field caused compile error
- **Fix:** Replaced struct literal with `App::default()` + `app.state = AppState::Office`
- **Files modified:** tests/render_tests.rs
- **Verification:** test_widget_large_area_office_state_shows_office passes
- **Committed in:** 4f7f12d (Task 2 commit)

---

**Total deviations:** 3 auto-fixed (3 Rule 1 bugs)
**Impact on plan:** All fixes were necessary for correctness and compilation. No scope creep.

## Issues Encountered
- sprites.rs and office.rs were already implemented (pre-populated in the working tree) when plan execution began — Task 1 was committed before this session started. Verified all existing tests pass, then proceeded directly to Task 2.

## Next Phase Readiness
- 7x7 foundation is complete and fully tested
- Plans 02 and 03 can now add the 30-persona artwork and Easter egg sprites
- Phase 8 walking animation can use WALK_POSES (currently placeholder idle copies)

---
*Phase: 07-sprite-redesign*
*Completed: 2026-03-14*
