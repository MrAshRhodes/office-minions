# Roadmap: Office Minions

## Milestones

- **v1.0 MVP** — Phases 1-5 (shipped 2026-03-14)
- **v1.1 Sprite Improvements** — Phases 6-8 (in progress)

## Phases

<details>
<summary>v1.0 MVP (Phases 1-5) — SHIPPED 2026-03-14</summary>

- [x] Phase 1: Scaffold and Event Loop (2/2 plans) — completed 2026-03-12
- [x] Phase 2: Office Rendering and Static Agents (2/2 plans) — completed 2026-03-12
- [x] Phase 3: Animation and State Machine (2/2 plans) — completed 2026-03-13
- [x] Phase 4: Live JSONL Integration (3/3 plans) — completed 2026-03-13
- [x] Phase 5: Polish and Distribution (3/3 plans) — completed 2026-03-13

Full details: `.planning/milestones/v1.0-ROADMAP.md`

</details>

### v1.1 Sprite Improvements (In Progress)

**Milestone Goal:** Transform the office from static desk-bound agents into a lively scene with detailed, colourful sprites that walk between locations, scoped to the current project directory.

## Phase Summary

- [x] **Phase 6: Project Directory Filter** - Scope the office display to the current working directory by default (completed 2026-03-14)
- [x] **Phase 7: Sprite Redesign** - Replace the old persona set with a full 30-worker + Easter egg 7x7 sprite roster (completed 2026-03-14)
- [ ] **Phase 8: Walking Animations** - Agents walk between desk and activity zones via A* pathfinding on state change

## Phase Details

### Phase 6: Project Directory Filter
**Goal**: Users can scope the office to only show agents from their current project, eliminating noise from unrelated sessions
**Depends on**: Nothing (additive to v1.0, no render changes)
**Requirements**: FILTER-01, FILTER-02, FILTER-03, FILTER-04, FILTER-05
**Success Criteria** (what must be TRUE):
  1. Running `office-minions` in a project directory shows only agents from that project (cwd-matched by default)
  2. Running `office-minions --all` shows all agents across all projects (v1.0 behavior preserved)
  3. Running `office-minions --project-dir /some/path` shows only agents from the specified path
  4. When the filter matches zero sessions, a clear "Filtering to: [path] — no agents found" message appears instead of a silent empty office
  5. Filter correctly matches paths using full JSONL cwd encoding, not just the folder basename (no false positives from projects sharing the same directory name)
**Plans:** 2/2 plans complete
Plans:
- [x] 06-01-PLAN.md — CLI flags, FilterMode enum, SessionInfo.cwd, scan/event filtering (data layer)
- [x] 06-02-PLAN.md — Empty state overlay, filter-aware status bar (render layer)

### Phase 7: Sprite Redesign
**Goal**: The old persona set is replaced with a detailed 30-worker + Easter egg 7x7 roster that remains visually distinct without relying on colour alone
**Depends on**: Phase 6 (stable codebase; filter settled before adding visual complexity)
**Requirements**: SPRITE-01, SPRITE-02, SPRITE-03, SPRITE-04, SPRITE-05, SPRITE-06, SPRITE-07
**Success Criteria** (what must be TRUE):
  1. All regular personas render as 7x7 sprites with visually distinct silhouettes (different accessories — hat, glasses, headphones, crown, etc.) recognizable even without colour
  2. Each persona displays 3 activity poses (idle, working, waiting) and blink variants for all 3 poses
  3. Each persona has 2 walk-cycle pose frames available for use by Phase 8
  4. Desk slot layout, speech bubble offsets, and status tint loops all function correctly at 7x7 dimensions (no clipping, misalignment, or blank-cell detection failures)
  5. Existing fade-in, fade-out, and status flash animations continue to work correctly with the redesigned sprites
  6. Rare Easter egg sprites (inspired by Sonic, Mario, etc.) are randomly assigned with low probability — a hidden delight for users
**Plans:** 4/4 plans complete
Plans:
- [x] 07-01-PLAN.md — 7x7 type infrastructure, layout constants, blink macro, tests, persona pool shuffle
- [x] 07-02-PLAN.md — Sprite art for personas 0-14 (15 office workers, all poses + walk frames)
- [x] 07-03-PLAN.md — Sprite art for personas 15-29 + Easter eggs, final POSES/BLINK_POSES/WALK_POSES arrays
- [x] 07-04-PLAN.md — Integration test fixes, palette-preserving render corrections, and approved visual verification checkpoint

### Phase 8: Walking Animations
**Goal**: Agents visually walk between their desk and activity zones when their state changes, with A* pathfinding that routes around furniture
**Depends on**: Phase 7 (walk-frame pose variants must exist before the walk animator references them)
**Requirements**: WALK-01, WALK-02, WALK-03, WALK-04, WALK-05
**Success Criteria** (what must be TRUE):
  1. When an agent transitions from Idle to Working (or back), the sprite visibly moves across the office floor from its desk to a working zone, stepping around walls and desks
  2. Walking uses cardinal-only movement (no diagonal steps) at approximately 2-3 ticks per cell — motion is smooth and readable
  3. Walking agents render at their current path position, not frozen at the desk slot, with their position updating each tick
  4. The blink cycle is suppressed during walking so walk frames display cleanly; after arriving, blink resumes
  5. Speech bubbles and fade animations follow the agent's walk position correctly — no detachment from the sprite during movement
**Plans**: TBD

## Progress

**Execution Order:** 6 -> 7 -> 8

| Phase | Milestone | Plans Complete | Status | Completed |
|-------|-----------|----------------|--------|-----------|
| 1. Scaffold and Event Loop | v1.0 | 2/2 | Complete | 2026-03-12 |
| 2. Office Rendering and Static Agents | v1.0 | 2/2 | Complete | 2026-03-12 |
| 3. Animation and State Machine | v1.0 | 2/2 | Complete | 2026-03-13 |
| 4. Live JSONL Integration | v1.0 | 3/3 | Complete | 2026-03-13 |
| 5. Polish and Distribution | v1.0 | 3/3 | Complete | 2026-03-13 |
| 6. Project Directory Filter | v1.1 | 2/2 | Complete | 2026-03-14 |
| 7. Sprite Redesign | v1.1 | 4/4 | Complete | 2026-03-14 |
| 8. Walking Animations | v1.1 | 0/? | Not started | - |
