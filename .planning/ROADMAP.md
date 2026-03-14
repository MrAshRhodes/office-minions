# Roadmap: Office Minions

## Milestones

- **v1.0 MVP** — Phases 1-5 (shipped 2026-03-14)
- **v1.1 Sprite Improvements** — Phases 6-10 (archive gap closure shipped 2026-03-14)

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

### v1.1 Sprite Improvements (Shipped 2026-03-14)

**Milestone Goal:** Transform the office from static desk-bound agents into a lively scene with detailed, colourful sprites that walk between locations, scoped to the current project directory, with archive-ready verification coverage.

## Phase Summary

- [x] **Phase 6: Project Directory Filter** - Scope the office display to the current working directory by default (completed 2026-03-14)
- [x] **Phase 7: Sprite Redesign** - Replace the old persona set with a full 30-worker + Easter egg 7x7 sprite roster (completed 2026-03-14)
- [x] **Phase 8: Walking Animations** - Agents walk between desk and activity zones via A* pathfinding on state change (completed 2026-03-14)
- [x] **Phase 9: Sprite Verification Closure** - Restore phase-level verification evidence for the sprite redesign requirements (completed 2026-03-14)
- [x] **Phase 10: Walking Verification and Live Proof** - Restore walking verification evidence and archive a real filtered-session proof (completed 2026-03-14)

## Phase Details

**Audit status:** The 2026-03-14 milestone audit reopened v1.1 because Phases 7 and 8 were closed without phase-level `VERIFICATION.md` artifacts and there was no archived live proof of filtered walking outside debug mode. Phase 10 restored that verification chain and the refreshed milestone audit now passes.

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
**Plans:** 3/3 plans complete
Plans:
- [x] 08-01-PLAN.md — Office geometry seam, walkable anchors, and canonical collision map
- [x] 08-02-PLAN.md — Walking state, desk/activity target routing, cadence, and blink suppression
- [x] 08-03-PLAN.md — Anchor-based renderer, moving overlays, and approved live debug verification

### Phase 9: Sprite Verification Closure
**Goal**: Rebuild the missing audit evidence for Phase 7 so sprite requirements are backed by phase-level verification instead of summary claims alone
**Depends on**: Phase 7 (implementation exists but verification is missing)
**Requirements**: SPRITE-01, SPRITE-02, SPRITE-03, SPRITE-04, SPRITE-05, SPRITE-06, SPRITE-07
**Gap Closure**: Closes the audit requirement gaps for `SPRITE-01` through `SPRITE-07` and restores the sprite half of the milestone archive evidence chain
**Success Criteria** (what must be TRUE):
  1. `.planning/phases/07-sprite-redesign/07-VERIFICATION.md` exists and records passing verification for all seven sprite requirements
  2. Verification evidence ties the Phase 7 summaries to concrete render, test, and manual proof rather than relying on summary frontmatter alone
  3. Any missing or stale proof uncovered during verification is repaired before sign-off
  4. A fresh milestone audit can trace each sprite requirement from roadmap to verification artifact without gaps
**Plans:** 2/2 plans complete
Plans:
- [x] 09-01-PLAN.md — working sprite evidence matrix and proof-hardening audit
- [x] 09-02-PLAN.md — final verdicts, live debug review, and milestone trace refresh

### Phase 10: Walking Verification and Live Proof
**Goal**: Rebuild the missing Phase 8 verification record and archive a real filtered-session proof that combines filters, sprites, walking, and moving overlays
**Depends on**: Phase 6, Phase 8, Phase 9
**Requirements**: WALK-01, WALK-02, WALK-03, WALK-04, WALK-05
**Gap Closure**: Closes the audit requirement gaps for `WALK-01` through `WALK-05`, the Phase 6 -> Phase 8 integration gap, and the missing live filtered office scene proof
**Success Criteria** (what must be TRUE):
  1. `.planning/phases/08-walking-animations/08-VERIFICATION.md` exists and records passing verification for all five walking requirements
  2. Archived proof exercises a real filtered-session office scene outside debug mode and covers filter path, walking motion, and moving overlays together
  3. Verification evidence confirms speech bubbles and fade behavior stay attached during movement in the live filtered scenario
  4. A fresh milestone audit can trace Phases 6 through 8 through a complete requirements-to-verification chain
**Plans:** 2/2 plans complete
Plans:
- [x] 10-01-PLAN.md — working walking evidence matrix and proof-hardening audit
- [x] 10-02-PLAN.md — non-debug live proof, final verdicts, and milestone trace refresh

## Progress

**Execution Order:** 6 -> 7 -> 8 -> 9 -> 10

| Phase | Milestone | Plans Complete | Status | Completed |
|-------|-----------|----------------|--------|-----------|
| 1. Scaffold and Event Loop | v1.0 | 2/2 | Complete | 2026-03-12 |
| 2. Office Rendering and Static Agents | v1.0 | 2/2 | Complete | 2026-03-12 |
| 3. Animation and State Machine | v1.0 | 2/2 | Complete | 2026-03-13 |
| 4. Live JSONL Integration | v1.0 | 3/3 | Complete | 2026-03-13 |
| 5. Polish and Distribution | v1.0 | 3/3 | Complete | 2026-03-13 |
| 6. Project Directory Filter | v1.1 | 2/2 | Complete | 2026-03-14 |
| 7. Sprite Redesign | v1.1 | 4/4 | Complete | 2026-03-14 |
| 8. Walking Animations | v1.1 | 3/3 | Complete | 2026-03-14 |
| 9. Sprite Verification Closure | v1.1 | 2/2 | Complete | 2026-03-14 |
| 10. Walking Verification and Live Proof | v1.1 | 2/2 | Complete | 2026-03-14 |
