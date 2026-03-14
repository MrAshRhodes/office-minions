---
gsd_state_version: 1.0
milestone: v1.1
milestone_name: Sprite Improvements
status: planning
stopped_at: Completed 07-sprite-redesign-02-PLAN.md
last_updated: "2026-03-14T12:50:15.230Z"
last_activity: "2026-03-14 — v1.1 roadmap created; 3 phases defined (6: Filter, 7: Sprites, 8: Walking)"
progress:
  total_phases: 3
  completed_phases: 1
  total_plans: 6
  completed_plans: 4
  percent: 0
---

# Project State

## Project Reference

See: .planning/PROJECT.md (updated 2026-03-14)

**Core value:** Users can see at a glance what every running Claude Code agent is doing, represented as animated characters in a charming ASCII office
**Current focus:** v1.1 Sprite Improvements — Phase 6 ready to plan

## Current Position

Phase: 6 of 8 (Project Directory Filter) — ready to plan
Plan: —
Status: Ready to plan
Last activity: 2026-03-14 — v1.1 roadmap created; 3 phases defined (6: Filter, 7: Sprites, 8: Walking)

Progress: [░░░░░░░░░░] 0%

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

### Pending Todos

1. Create crates.io account and publish office-minions (area: distribution) — deferred to v2

### Blockers/Concerns

- [Phase 8 pre-condition]: OfficeMap walkable cell bounds must be verified against actual `render/office.rs` constants before building collision grid — a debug render mode (draw walkable cells) is the recommended validation approach

## Session Continuity

Last session: 2026-03-14T12:50:15.228Z
Stopped at: Completed 07-sprite-redesign-02-PLAN.md
Resume file: None
