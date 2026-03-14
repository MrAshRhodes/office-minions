---
phase: 06-project-directory-filter
plan: 02
subsystem: ui
tags: [ratatui, tui, filter, overlay, status-bar, tdd, render]

# Dependency graph
requires:
  - phase: 06-project-directory-filter
    plan: 01
    provides: FilterMode enum (Cwd/All) in AppConfig
affects:
  - 07-sprites
  - 08-walking

provides:
  - render_office accepts filter_path: Option<&Path>
  - render_filter_empty_state function (centered 3-line empty state overlay)
  - abbreviate_home helper (pub, replaces $HOME prefix with ~)
  - filter-aware render_status_bar (project basename + count when filtering)
  - render/mod.rs extracts Option<&Path> from FilterMode and passes to render_office

# Tech tracking
tech-stack:
  added: []
  patterns:
    - Option<&Path> threaded from render/mod.rs (FilterMode extraction) down to render_office and render_status_bar
    - Centered overlay rendered via direct buffer cell writes (consistent with existing codebase style)
    - abbreviate_home is pub for testability; uses std::env::var("HOME") + strip_prefix
    - Status bar branching on filter_path Some/None preserves v1.0 branding when --all

key-files:
  created: []
  modified:
    - src/render/office.rs
    - src/render/mod.rs
    - tests/render_tests.rs

key-decisions:
  - "render_filter_empty_state only hints --all (not --project-dir) per locked CONTEXT.md decision"
  - "abbreviate_home is pub so render_tests can call it directly without going through render_office"
  - "Overlay renders AFTER render_agents so it appears on top of floor/furniture but does not interfere with desk layout"
  - "Status bar pluralizes agent/agents correctly (1 agent, 2 agents) using count == 1 check"

patterns-established:
  - "Filter path thread-through: mod.rs extracts Option<&Path> from FilterMode, passes as extra param to render_office"
  - "Empty state overlay: checked after render_agents (agents.is_empty() + filter_path.is_some())"

requirements-completed: [FILTER-04]

# Metrics
duration: 8min
completed: 2026-03-14
---

# Phase 6 Plan 02: Project Directory Filter — Render Layer Summary

**TUI empty-state overlay (Filtering:/No agents found/--all hint) and filter-aware status bar (project basename + count) wired through render_office via Option<&Path> extracted from FilterMode in mod.rs**

## Performance

- **Duration:** 8 min
- **Started:** 2026-03-14T10:00:22Z
- **Completed:** 2026-03-14T10:08:00Z
- **Tasks:** 1 (TDD)
- **Files modified:** 3

## Accomplishments

- `render_office` signature updated to accept `filter_path: Option<&std::path::Path>` as fourth parameter
- `render_filter_empty_state` renders three centered lines over office background when filtering active and agents empty: `Filtering: ~/path` (ACCENT+BOLD), `No agents found` (DarkGray), `Tip: use --all to see all projects` (DarkGray+DIM)
- `abbreviate_home` helper (pub) replaces $HOME prefix with `~` for compact display
- `render_status_bar` shows `project-name | N agent(s)` when filter_path is Some, original `Office Minions` branding when None
- `render/mod.rs` extracts `Option<&Path>` from `FilterMode::Cwd(p)` / `FilterMode::All` and passes to render_office
- All 30 existing render tests updated to pass `None` for filter_path (preserves v1.0 behavior)
- 7 new filter-specific render tests added; 140 total tests all passing

## Task Commits

1. **Task 1: Add empty state overlay and filter-aware status bar (TDD)** - `9e7145d` (feat)

## Files Created/Modified

- `src/render/office.rs` - Added `filter_path` param to `render_office` and `render_status_bar`, added `render_filter_empty_state` and `abbreviate_home` functions
- `src/render/mod.rs` - Added `FilterMode` import, updated `AppState::Office` arm to extract `filter_path` from `self.config.filter_mode`
- `tests/render_tests.rs` - Updated all 30 existing `render_office` calls with `None`, added 7 new filter tests

## Decisions Made

- `render_filter_empty_state` hints only `--all` (not `--project-dir`) per locked decision in CONTEXT.md — keeps the overlay copy clean and unambiguous
- `abbreviate_home` is `pub` to allow direct unit testing without going through the full render pipeline
- Overlay is rendered after `render_agents` so it visually layers on top of floor/furniture/desks without affecting their draw order
- Status bar pluralization: `"agent"` for count==1, `"agents"` otherwise

## Deviations from Plan

None - plan executed exactly as written.

## Issues Encountered

None.

## User Setup Required

None - no external service configuration required.

## Next Phase Readiness

- Phase 6 is now complete: data layer (Plan 01) + render layer (Plan 02) both done
- `--all` shows unfiltered v1.0-identical office; `--project-dir` / default CWD shows filtered view with overlay
- Phase 7 (Sprites) can proceed without any Phase 6 blockers

## Self-Check: PASSED

- src/render/office.rs: FOUND
- src/render/mod.rs: FOUND
- tests/render_tests.rs: FOUND
- 06-02-SUMMARY.md: FOUND
- commit 9e7145d: FOUND

---
*Phase: 06-project-directory-filter*
*Completed: 2026-03-14*
