---
gsd_state_version: 1.0
milestone: v1.1
milestone_name: Sprite Improvements
status: in_progress
stopped_at: Completed 09-01-PLAN.md; Phase 9 Plan 02 manual sprite review remains
last_updated: "2026-03-14T17:19:44Z"
last_activity: "2026-03-14 — Phase 9 Plan 01 built the sprite verification matrix; Plan 02 manual review remains"
progress:
  total_phases: 5
  completed_phases: 3
  total_plans: 11
  completed_plans: 10
  percent: 91
---

# Project State

## Project Reference

See: .planning/PROJECT.md (updated 2026-03-14)

**Core value:** Users can see at a glance what every running Claude Code agent is doing, represented as animated characters in a charming ASCII office
**Current focus:** v1.1 Sprite Improvements gap closure — Phase 9 manual sprite review remains before the milestone can be re-archived

## Current Position

Phase: 9 of 10 (Sprite Verification Closure) — in progress
Plan: 01 complete; 02 pending
Status: Phase 9 in progress; waiting on the final live sprite review in 09-02
Last activity: 2026-03-14 — built the Phase 7 verification matrix and hardened walk-frame proof

Progress: [█████████░] 91%

## Performance Metrics

**Velocity (v1.0 baseline):**
- Total plans completed: 12
- Average duration: ~30 min
- Total execution time: ~6 hours

**By Phase (v1.0):**

| Phase | Plans | Notes |
|-------|-------|-------|
| 1-5 (v1.0) | 12/12 | All complete |

*v1.1 metrics will accumulate as plans complete*
| Phase 06-project-directory-filter P01 | 7 | 1 tasks | 6 files |
| Phase 06-project-directory-filter P02 | 8 | 1 tasks | 3 files |
| Phase 07-sprite-redesign P01 | 24 | 2 tasks | 4 files |
| Phase 07-sprite-redesign P02 | 17 | 1 tasks | 1 files |
| Phase 07-sprite-redesign P03 | 60 | 2 tasks | 2 files |
| Phase 07-sprite-redesign P04 | 36 | 1 task complete + visual checkpoint | 4 files |
| Phase 08-walking-animations P01 | 24 | 1 tasks | 4 files |
| Phase 08-walking-animations P02 | 33 | 2 tasks | 3 files |
| Phase 08-walking-animations P03 | 3 | 2 tasks | 6 files |
| Phase 09-sprite-verification-closure P01 | 7 | 1 tasks | 2 files |

## Accumulated Context

### Decisions

- [v1.1 Roadmap]: Build order is Filter → Sprites → Walking; filter first (zero render risk), sprites before walking (walk frames must exist before walk animator)
- [v1.1 Research]: Keep sprites at 7x7 (upgrade from 5x5); blast radius includes desk slots, tint loops, speech bubble offsets — all must update in Phase 7
- [v1.1 Research]: `pathfinding = "4"` is the only new dependency; everything else is stdlib or existing stack
- [v1.1 Research]: Walking requires `walk_pos` field on `AgentState` added before any pathfinding code — prevents implicit desk-slot render coupling pitfall
- [Phase 06]: FilterMode::Cwd is the default (not All) — default invocation uses current_dir per FILTER-01
- [Phase 06]: Filtering in scan_claude_projects happens BEFORE truncate(8) — filtered sessions never steal desk slots
- [Phase 06]: extract_cwd_from_file scans ALL lines backwards — defends against progress-trailing JSONL files (Pitfall 4)
- [Phase 06]: render_filter_empty_state hints only --all (not --project-dir) per locked CONTEXT.md decision
- [Phase 06]: Filter path thread-through: mod.rs extracts Option<&Path> from FilterMode, passes to render_office and render_status_bar
- [Phase 07-sprite-redesign]: Sprite type upgraded from [[SpriteCell; 5]; 5] to [[SpriteCell; 7]; 7]; all downstream constants (SLOT_WIDTH, CLUSTER_WIDTH, LABEL_OFFSET, SPRITE_HEIGHT) updated atomically
- [Phase 07-sprite-redesign]: EYE_ROW=2, EYE_COL_L=1, EYE_COL_R=5 codified as public constants so blink macro and tests share single source of truth
- [Phase 07-sprite-redesign]: Persona pool uses Fisher-Yates with seeded LCG (no new crate); debug mode uses fixed seed 42; rng_state private field prevents external LCG mutation
- [Phase 07-sprite-redesign]: Personas 0-5 redesigned per plan 02 character concepts; WALK_POSES wired to real walk frames; POSES/BLINK_POSES unchanged until plan 03
- [Phase 07-sprite-redesign]: Remaining personas and Easter eggs are generated into `POSES`/`BLINK_POSES`/`WALK_POSES` via metadata-driven `LazyLock` tables instead of hand-writing 125 extra const sprites
- [Phase 07-sprite-redesign]: Regular persona pool and Easter egg pool are shuffled separately; regular assignments never consume Easter egg indices and Easter eggs stay unique until their pool is exhausted
- [Phase 07-sprite-redesign]: Automated validation now covers the 40-persona roster end-to-end, including a multi-agent 7x7 office render test and a clippy-clean codebase
- [Phase 07-sprite-redesign]: Status tint now preserves sprite foreground colours and uses a subtle background glow/modifier pass instead of flattening characters into monochrome blocks
- [Phase 07-sprite-redesign]: Phase 7 was accepted as the terminal-native implementation; higher-fidelity Kitty/Sixel renderer exploration is deferred to a tracked ui todo
- [Phase 08-walking-animations]: `walk_anchor` is now the render-position source; `desk_slot` remains only the stable identity/fallback for desk ownership
- [Phase 08-walking-animations]: Labels and speech bubbles clamp inside office bounds while following the moving anchor, avoiding wall rows and the status bar
- [Phase 08-walking-animations]: Human verification on 2026-03-14 approved the final walking cadence/readability after the nearest-pad routing fix
- [Phase 09-sprite-verification-closure]: Phase 09-01 keeps SPRITE-01, SPRITE-02, SPRITE-06, and SPRITE-07 as PARTIAL until 09-02 completes the live debug review.
- [Phase 09-sprite-verification-closure]: Phase 09-01 adds only a walk-frame distinctness unit test; existing dirty Phase 8 files remain untouched and out of scope for the sprite verification closure.

### Pending Todos

1. Create crates.io account and publish office-minions (area: distribution) — deferred to v2
2. Improve terminal sprite fidelity with kitty/sixel image rendering (area: ui) — investigate a higher-fidelity renderer path with text fallback

### Blockers/Concerns

- [Sandbox]: `.git` is not writable in this environment, so Phase 08-03 and Phase 09-01 task commits, plus the final metadata commits, could not be created
- [Deferred]: `cargo test` still has timeout failures in `tests/watcher_tests.rs` (`test_watcher_detects_new_jsonl`, `test_watcher_detects_append`); these are unrelated to Phase 08-03 render work

## Session Continuity

Last session: 2026-03-14T17:19:44Z
Stopped at: Completed 09-01-PLAN.md; Phase 9 Plan 02 manual sprite review remains
Resume file: None
