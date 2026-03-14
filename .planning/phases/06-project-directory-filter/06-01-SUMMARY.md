---
phase: 06-project-directory-filter
plan: 01
subsystem: cli
tags: [clap, filtermode, pathbuf, cwd, jsonl, filtering]

# Dependency graph
requires:
  - phase: 04-live-jsonl-integration
    provides: SessionInfo, scan_claude_projects, handle_fs_event data path
  - phase: 05-cli-config
    provides: CliArgs, AppConfig pattern via clap derive
provides:
  - FilterMode enum (Cwd/All) in app.rs
  - --all and --project-dir CLI flags with mutual exclusion
  - AppConfig.filter_mode field
  - SessionInfo.cwd: Option<PathBuf> field
  - extract_cwd_from_file() helper
  - FilterMode-aware scan_claude_projects (filters before truncate)
  - handle_fs_event admission guard for new agents
  - main.rs canonicalization at startup
affects:
  - 06-02 (render layer: needs FilterMode from AppConfig for status bar and empty overlay)

# Tech tracking
tech-stack:
  added: []
  patterns:
    - FilterMode enum stored in AppConfig, threaded through scan and event handler
    - Filtering before truncate(8) to prevent filtered sessions stealing desk slots
    - Canonicalize both sides (filter path and JSONL cwd) for symlink-safe comparison
    - extract_cwd_from_file scans all lines backwards to find cwd field (Pitfall 4 defense)

key-files:
  created: []
  modified:
    - src/app.rs
    - src/jsonl.rs
    - src/main.rs
    - tests/app_tests.rs
    - tests/jsonl_tests.rs
    - tests/agent_lifecycle_tests.rs

key-decisions:
  - "FilterMode::Cwd is the default (current_dir at startup), NOT FilterMode::All — avoids showing all projects by default"
  - "Filtering happens in scan_claude_projects BEFORE sort_by and truncate(8) — filtered sessions never steal desk slots"
  - "Sessions with missing cwd are excluded when FilterMode::Cwd is active (unwrap_or(false))"
  - "handle_fs_event admission guard mirrors scan filter — both paths must be guarded to prevent filter bypass"
  - "extract_cwd_from_file scans ALL lines backwards (not just last parseable) to handle progress-trailing JSONL files"
  - "Agent lifecycle tests use FilterMode::All to preserve pre-Phase-6 test behavior for handle_fs_event"

patterns-established:
  - "FilterMode thread-through: enum at app.rs, constructed in main.rs, stored in AppConfig, consumed by jsonl.rs and handle_fs_event"
  - "extract_cwd_from_file as standalone pub fn for testability separate from scan"

requirements-completed: [FILTER-01, FILTER-02, FILTER-03, FILTER-05]

# Metrics
duration: 7min
completed: 2026-03-14
---

# Phase 6 Plan 01: Project Directory Filter — Data Layer Summary

**FilterMode enum with Cwd/All variants wired through CliArgs, AppConfig, scan_claude_projects (filter-before-truncate), and handle_fs_event admission guard, with canonical path comparison and backwards-scanning cwd extraction**

## Performance

- **Duration:** 7 min
- **Started:** 2026-03-14T09:50:04Z
- **Completed:** 2026-03-14T09:57:29Z
- **Tasks:** 1 (TDD)
- **Files modified:** 6

## Accomplishments

- FilterMode enum (`Cwd(PathBuf)` / `All`) added to app.rs with Debug+Clone derives
- `--all` and `--project-dir` CLI flags added to CliArgs with `conflicts_with` mutual exclusion (clap enforced)
- `AppConfig.filter_mode` field added; default is `FilterMode::Cwd(current_dir())` not `All` (FILTER-01)
- `SessionInfo.cwd: Option<PathBuf>` field added for full path filtering (not just basename)
- `extract_cwd_from_file()` scans all lines backwards to find cwd field, handling JSONL files where last line is a cwd-free `progress` entry (Pitfall 4)
- `scan_claude_projects` accepts `&FilterMode` as third parameter, applies Cwd filter before sort and truncate (FILTER-02, locked decision)
- `handle_fs_event` admission guard rejects new agents whose cwd does not match active filter (FILTER-03)
- `main.rs` canonicalizes filter path at startup with exit-code-1 error for invalid `--project-dir`
- 28 new tests covering all filter behaviors; all 132 tests pass

## Task Commits

1. **Task 1: FilterMode, CLI flags, SessionInfo.cwd, scan filtering** - `1f8c5f1` (feat + test: TDD)

## Files Created/Modified

- `src/app.rs` - Added FilterMode enum, --all/--project-dir flags, AppConfig.filter_mode, handle_fs_event guard
- `src/jsonl.rs` - Added SessionInfo.cwd field, extract_cwd_from_file(), updated scan_claude_projects signature
- `src/main.rs` - Constructs FilterMode from CliArgs with canonicalization and error handling
- `tests/app_tests.rs` - Added 7 tests: CLI flags, FilterMode enum existence, AppConfig.filter_mode field
- `tests/jsonl_tests.rs` - Added 8 tests: extract_cwd_from_file, SessionInfo.cwd, FilterMode::All, Cwd match/mismatch, missing cwd exclusion, same-basename disambiguation
- `tests/agent_lifecycle_tests.rs` - Updated make_office_app to use FilterMode::All for handle_fs_event test isolation

## Decisions Made

- FilterMode::Cwd is the default (not FilterMode::All) — per FILTER-01: default invocation uses current_dir
- Filtering before truncate(8) — locked decision from CONTEXT.md to prevent filtered sessions stealing desk slots
- extract_cwd_from_file scans all lines (not just last parseable) — defense against Pitfall 4 (progress entries trailing cwd lines)
- Agent lifecycle tests updated to FilterMode::All to preserve pre-Phase-6 behavior isolation

## Deviations from Plan

### Auto-fixed Issues

**1. [Rule 1 - Bug] Fixed agent lifecycle test isolation after handle_fs_event gained filter guard**

- **Found during:** Task 1 (running tests after implementation)
- **Issue:** `test_handle_fs_event_creates_new` and `test_desk_overflow_eviction` in `agent_lifecycle_tests.rs` write JSONL files with `cwd: "/projects/newcomer"` etc., which do not match the current working directory. The new filter guard in `handle_fs_event` (FilterMode::Cwd) correctly rejected these, causing pre-existing tests to fail.
- **Fix:** Updated `make_office_app()` helper in `agent_lifecycle_tests.rs` to set `app.config.filter_mode = FilterMode::All` after construction, preserving pre-Phase-6 test behavior where handle_fs_event was project-agnostic.
- **Files modified:** `tests/agent_lifecycle_tests.rs`
- **Verification:** All 14 agent lifecycle tests pass
- **Committed in:** `1f8c5f1` (Task 1 commit)

---

**Total deviations:** 1 auto-fixed (Rule 1 — bug in test isolation)
**Impact on plan:** Necessary correctness fix — the filter guard was correct, but tests needed to opt into FilterMode::All to test handle_fs_event behavior independent of the filter.

## Issues Encountered

- Stale binary cache showed old help output without --all/--project-dir; `cargo clean` resolved the issue, confirming the flags were correctly implemented.

## Next Phase Readiness

- FilterMode enum and AppConfig.filter_mode are fully wired through the data layer
- Plan 06-02 (render layer) can read `app.config.filter_mode` to render the status bar and empty overlay
- No blockers

---
*Phase: 06-project-directory-filter*
*Completed: 2026-03-14*
