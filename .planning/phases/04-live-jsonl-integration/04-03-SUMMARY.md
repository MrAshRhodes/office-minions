---
phase: 04-live-jsonl-integration
plan: "03"
subsystem: app
tags: [rust, app-integration, lifecycle, watcher, jsonl, tdd, tui]

# Dependency graph
requires:
  - phase: 04-live-jsonl-integration
    plan: "01"
    provides: jsonl::scan_claude_projects, read_new_lines, parse_tool_event, SessionInfo, project_name_from_cwd, is_subagent_path
  - phase: 04-live-jsonl-integration
    plan: "02"
    provides: watcher::spawn_watcher, WatcherGuard, Receiver<PathBuf>

provides:
  - "App struct with _watcher, fs_rx, file_offsets, name_counts for live JSONL integration"
  - "AgentState::from_session() constructor for JSONL-discovered agents (subagent prefix, dedup suffix)"
  - "App::handle_fs_event() — updates existing agents or creates new with overflow eviction"
  - "App::tick() — drains watcher events, manages inactivity timeouts, removes stale agents"
  - "IDLE_TIMEOUT_TICKS=600, REMOVAL_TIMEOUT_TICKS=3000, MAX_AGENTS=8 constants"
  - "14 agent lifecycle tests covering timeout, eviction, prefix, suffix, and fs events"

affects:
  - "Phase 5 (any future phases building on live JSONL integration)"

# Tech tracking
tech-stack:
  added: []
  patterns:
    - "Drain+deduplicate watcher channel in tick() before inactivity timeout — correct ordering avoids false timeouts"
    - "JSONL path as agent identity key — same path = update existing; new path = create new agent"
    - "advance_mock_events skips JSONL-tracked agents (jsonl_path.is_some()) — debug mocks don't override real data"
    - "Inactivity timeout checked AFTER increment (saturating_add) — prevents off-by-one in timeout detection"
    - "Retain predicate a.jsonl_path.is_none() || a.idle_ticks < REMOVAL_TIMEOUT_TICKS — preserves debug agents"

key-files:
  created:
    - tests/agent_lifecycle_tests.rs
  modified:
    - src/app.rs
    - tests/render_tests.rs

key-decisions:
  - "advance_mock_events skips agents with jsonl_path — real JSONL agents must not have debug mock cycles override their live activity state"
  - "Watcher events drained before inactivity timeout increment in tick() — avoids race where event resets idle_ticks but timeout already fired"
  - "from_session() derives persona from base_name (before subagent prefix and dedup suffix) — consistent persona assignment regardless of session number"
  - "Struct literal in render_tests.rs updated rather than switching to with_splash_start — test explicitly validates office state rendering"

patterns-established:
  - "TDD debug-guard pattern: use #[cfg(debug_assertions)] { agent.mock_tick = N; } to pin mock_tick in lifecycle tests"
  - "handle_fs_event: read lines first, then find-or-create agent — single read pass for both update and create paths"

requirements-completed: [AGENT-01, AGENT-05, TUI-03]

# Metrics
duration: 35min
completed: 2026-03-13
---

# Phase 04 Plan 03: Live JSONL Integration Summary

**End-to-end live agent lifecycle: App auto-discovers real Claude Code sessions from ~/.claude/projects/, displays them as animated sprites, manages inactivity timeouts (dim at 60s, remove at 5min), and evicts longest-idle agent when desk is full**

## Performance

- **Duration:** ~30 min
- **Started:** 2026-03-13T09:30:00Z
- **Completed:** 2026-03-13T10:00:00Z
- **Tasks:** 2 completed (TDD: RED + GREEN, human-verify checkpoint approved)
- **Files modified:** 3

## Accomplishments

- Wired `jsonl` and `watcher` modules into `App` struct — complete live session monitoring pipeline
- `AgentState::from_session()` constructor handles subagent "sub:" prefix, "#N" dedup suffix, and JSONL path binding
- `App::handle_fs_event()` does unified path-keyed find-or-create with MAX_AGENTS overflow eviction
- `App::tick()` drains watcher channel, manages idle_ticks increment, dims agents at IDLE_TIMEOUT_TICKS, removes at REMOVAL_TIMEOUT_TICKS
- Debug `advance_mock_events` restricted to agents without `jsonl_path` — prevents mock cycle from overriding live JSONL activity
- 97 total tests pass: 14 lifecycle + 30 app + 13 jsonl + 36 render + 4 watcher
- Release binary compiles clean with zero warnings

## Task Commits

1. **RED — Failing lifecycle tests** - `71de2e3` (test)
2. **GREEN — App lifecycle integration** - `9e7ccd5` (feat)
3. **Human-verify checkpoint** - approved (Task 2: visual verification of live JSONL integration confirmed)

## Files Created/Modified

- `src/app.rs` — Added `IDLE_TIMEOUT_TICKS`, `REMOVAL_TIMEOUT_TICKS`, `MAX_AGENTS` constants; `jsonl_path`, `idle_ticks`, `is_subagent` to `AgentState`; `from_session()` constructor; `_watcher`, `fs_rx`, `file_offsets`, `name_counts` to `App`; `handle_fs_event()` method; updated `tick()` with watcher drain + lifecycle management; updated `advance_mock_events` to skip JSONL-tracked agents
- `tests/agent_lifecycle_tests.rs` — 14 integration tests covering all lifecycle behaviors
- `tests/render_tests.rs` — Updated App struct literal to include new Phase 4 fields

## Decisions Made

- **advance_mock_events skips JSONL-tracked agents**: Real Claude Code sessions should show real activity. The debug mock cycle (reading→coding→running→waiting) would override activity updated by live JSONL events, creating confusing visual noise. Fixed by checking `agent.jsonl_path.is_some()` at the top of the loop.

- **Watcher drain before inactivity tick**: Events are drained first in `tick()` before `idle_ticks` is incremented. This ensures that a file change event resets `idle_ticks = 0` before the increment, preventing a tick from counting as idle time immediately after real activity.

- **from_session persona from base_name**: The persona (0..5 sprite index) is computed from the base project name before adding "sub:" or "#N" suffixes. This ensures consistent persona assignment: a project always gets the same sprite regardless of whether it's the 1st or 2nd session.

- **render_tests.rs struct literal update**: The test used a direct App struct literal to set state=AppState::Office. Updated to include the new fields rather than switching to with_splash_start, preserving explicit state control needed by that test.

## Deviations from Plan

### Auto-fixed Issues

**1. [Rule 1 - Bug] advance_mock_events overrode JSONL-tracked agent activity**
- **Found during:** Task 1 (GREEN phase — test_idle_timeout_dims_agent failing)
- **Issue:** In debug builds, `advance_mock_events` ran after the inactivity timeout set agent to Idle, then set it back to Coding based on mock_tick cycle. All JSONL-tracked agents were affected.
- **Fix:** Added `if agent.jsonl_path.is_some() { continue; }` guard at start of advance_mock_events loop. Demo agents (no jsonl_path) still get mock events; JSONL-tracked agents don't.
- **Files modified:** src/app.rs
- **Verification:** test_idle_timeout_dims_agent passes; test_mock_event_cycle still passes (demo agents unaffected)
- **Committed in:** 9e7ccd5 (Task 1 GREEN commit)

**2. [Rule 3 - Blocking] render_tests.rs App struct literal missing new fields**
- **Found during:** Task 1 (compile error after extending App struct)
- **Issue:** test_widget_large_area_office_state_shows_office used a struct literal `App { state, should_quit, agents, tick_counter }` that failed to compile after adding _watcher, fs_rx, file_offsets, name_counts.
- **Fix:** Added the four new fields (all None/empty) to the struct literal.
- **Files modified:** tests/render_tests.rs
- **Verification:** All 36 render tests still pass
- **Committed in:** 9e7ccd5 (Task 1 GREEN commit)

---

**Total deviations:** 2 auto-fixed (1 bug, 1 blocking compile error)
**Impact on plan:** Both fixes required for correctness and compilation. No scope creep.

## Issues Encountered

- `test_idle_timeout_does_not_fire_early` initially failed because the test agent started as Idle (from_session default) and the assertion `ne Idle` was always false. Fixed by adding `#[cfg(debug_assertions)] { agent.mock_tick = 45; }` guard to keep mock_tick in the Coding range during the test — same pattern already used in `test_bubble_timer_countdown`.

## User Setup Required

None — no external service configuration required.

## Next Phase Readiness

- Release binary (`target/release/office-minions`) built clean and visually verified
- All 97 tests pass — full regression suite green
- Task 2 (checkpoint:human-verify) approved — live Claude Code sessions appear as animated sprites with real tool speech bubbles confirmed
- Phase 4 complete: full end-to-end live JSONL integration working

---
*Phase: 04-live-jsonl-integration*
*Completed: 2026-03-13*
