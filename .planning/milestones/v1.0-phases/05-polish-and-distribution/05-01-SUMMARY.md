---
phase: 05-polish-and-distribution
plan: 01
subsystem: cli
tags: [clap, rust, cli, args, config, runtime-flags]

# Dependency graph
requires:
  - phase: 04-live-jsonl-integration
    provides: App struct with watcher, JSONL scanning, agent lifecycle management
provides:
  - clap CLI with --watch-dir, --no-splash, --max-agents (1-16), and --debug flags
  - AppConfig struct for runtime configuration injection into App::new()
  - App::new(config) constructor replacing App::default() compile-time gates
  - Runtime --debug flag usable in release builds (replaces #[cfg(debug_assertions)])
affects: [05-02-animations, cargo-publish, distribution]

# Tech tracking
tech-stack:
  added: [clap 4.6 with derive feature]
  patterns:
    - AppConfig struct separates CLI arg parsing from App construction
    - parse_max_agents custom validator fn for usize range validation (clap value_parser)
    - CliArgs in app.rs (not main.rs) for integration test accessibility
    - Runtime config.debug flag replaces compile-time #[cfg(debug_assertions)] gates
    - Data-layer cap (handle_fs_event) + render-layer safety cap (slots.len())

key-files:
  created: []
  modified:
    - Cargo.toml
    - src/app.rs
    - src/main.rs
    - src/render/office.rs
    - tests/app_tests.rs
    - tests/render_tests.rs

key-decisions:
  - "CliArgs placed in src/app.rs (not main.rs) so integration tests can import via office_minions::app::CliArgs"
  - "Custom parse_max_agents validator fn used instead of clap::value_parser!(usize).range() — usize does not have RangedI64ValueParser"
  - "mock_tick field made unconditionally present (no #[cfg(debug_assertions)]) so --debug works in release builds"
  - "render_agents uses slots.len() cap as safety bound; data layer enforces config.max_agents in handle_fs_event"
  - "App::default() delegates to App::new(AppConfig::default()) — backward compatible, no test changes needed"

patterns-established:
  - "Pattern: Runtime config struct (AppConfig) injected at construction — enables testing without recompile"
  - "Pattern: CliArgs.try_parse_from() in tests to verify clap flag acceptance/rejection"

requirements-completed: [DIST-03]

# Metrics
duration: 6min
completed: 2026-03-13
---

# Phase 5 Plan 01: CLI Flags and AppConfig Summary

**clap CLI with --watch-dir, --no-splash, --max-agents (1-16), --debug flags wired through AppConfig to App::new(), replacing all #[cfg(debug_assertions)] compile-time gates with runtime config.debug**

## Performance

- **Duration:** 6 min
- **Started:** 2026-03-13T08:35:14Z
- **Completed:** 2026-03-13T08:41:43Z
- **Tasks:** 1
- **Files modified:** 6

## Accomplishments

- Full CLI with 6 flags (--help, --version auto-generated; --watch-dir, --no-splash, --max-agents, --debug explicit)
- AppConfig struct enables runtime configuration injection — no more compile-time guards for demo mode
- `--debug` flag works in release builds, making it useful for demos, screenshots, and CI screenshots
- `--max-agents 17` rejected with a clear error; `1..=16` range enforced via custom validator
- All 108 tests pass (13 new CLI/AppConfig tests added)

## Task Commits

Each task was committed atomically:

1. **Task 1: Add clap CLI args, AppConfig, App::new()** - `35bf747` (feat)

**Plan metadata:** *(see final commit below)*

## Files Created/Modified

- `Cargo.toml` - Added clap 4.6 with derive feature
- `src/app.rs` - Added CliArgs, AppConfig, parse_max_agents, App::new(config), removed #[cfg(debug_assertions)] from mock_tick/advance_mock_events
- `src/main.rs` - Updated to parse CliArgs and build AppConfig before App::new()
- `src/render/office.rs` - Updated render_agents to use slots.len() cap instead of hard-coded 8
- `tests/app_tests.rs` - Added 13 new CLI/AppConfig tests; updated existing tests to remove #[cfg(debug_assertions)] from mock_tick assignments; updated mock_event_cycle and bubble_reset tests to use config.debug=true
- `tests/render_tests.rs` - Added config field to App struct literal in test

## Decisions Made

- **CliArgs in app.rs:** Placed in `src/app.rs` (not `main.rs`) so integration tests can import it as `office_minions::app::CliArgs`. The `#[derive(Parser)]` derive approach requires the type to be in a public module.
- **Custom range validator:** `clap::value_parser!(usize).range(1..=16)` does not compile because `usize` lacks `RangedI64ValueParser`. Used a simple `parse_max_agents` validator function instead.
- **Unconditional mock_tick:** Removed `#[cfg(debug_assertions)]` from the `mock_tick` field on `AgentState` and all struct initializers. Field is now always present, enabling `--debug` to work in `--release` builds.
- **Render vs data layer caps:** `handle_fs_event` enforces `config.max_agents` at the data layer. `render_agents` uses `slots.len()` as a safety cap at the render layer to prevent index-out-of-bounds if agents slice exceeds physical desk count.

## Deviations from Plan

### Auto-fixed Issues

**1. [Rule 1 - Bug] Fixed clap value_parser usize range compilation error**
- **Found during:** Task 1 (implement CliArgs)
- **Issue:** `clap::value_parser!(usize).range(1..=16)` fails to compile — `usize` does not implement `RangedI64ValueParser`; only primitive int types (i8, u16, etc.) support `.range()`
- **Fix:** Added `parse_max_agents(s: &str) -> Result<usize, String>` custom validator function; used `value_parser = parse_max_agents` in the `#[arg]` attribute
- **Files modified:** src/app.rs
- **Verification:** cargo test passes; `--max-agents 17` correctly rejected with error message
- **Committed in:** 35bf747

**2. [Rule 1 - Bug] Fixed render_agents panic with agents > 8 after removing .take(8)**
- **Found during:** Task 1 (verify tests after implementation)
- **Issue:** After changing `agents.iter().take(8)` to `agents.iter().take(agents.len())`, the `test_status_bar_overflow` test panicked with "index out of bounds: the len is 8 but the index is 8" — the slots array has exactly 8 entries
- **Fix:** Changed render_agents to use `agents.len().min(slots.len())` as the displayed count, which is safe regardless of how many agents are passed in. The original plan guidance ("cap is enforced at data layer") is correct for production code but render needs the safety bound.
- **Files modified:** src/render/office.rs
- **Verification:** test_status_bar_overflow passes; render_agents handles >8 agents gracefully
- **Committed in:** 35bf747

**3. [Rule 3 - Blocking] Removed #[cfg(debug_assertions)] guards from test mock_tick assignments**
- **Found during:** Task 1 (updating existing tests)
- **Issue:** Two existing bubble tests guarded `agent.mock_tick = N` with `#[cfg(debug_assertions)]`. Since mock_tick is now unconditional, the guards were obsolete but harmless. However, `test_mock_event_cycle` and `test_bubble_reset_on_activity_change` were gated by `#[cfg(debug_assertions)]` at the test level — these needed `app.config.debug = true` to actually run advance_mock_events under the new runtime-flag design.
- **Fix:** Removed `#[cfg(debug_assertions)]` gates from test functions; added `app.config.debug = true` in tests that require mock event advancement; updated comments to explain new runtime behavior.
- **Files modified:** tests/app_tests.rs
- **Verification:** All 41 app_tests pass including mock_event_cycle and bubble_reset tests
- **Committed in:** 35bf747

---

**Total deviations:** 3 auto-fixed (2 bugs, 1 blocking)
**Impact on plan:** All auto-fixes required for correct compilation and test coverage. No scope creep.

## Issues Encountered

None beyond the auto-fixed deviations above.

## User Setup Required

None - no external service configuration required.

## Next Phase Readiness

- CLI is fully functional — ready for packaging/distribution (cargo publish, README)
- `--debug --no-splash` enables instant demo mode in any build
- `--watch-dir` enables custom project directories
- Phase 05-02 (entry/exit animations) can proceed independently of this plan

---
*Phase: 05-polish-and-distribution*
*Completed: 2026-03-13*
