---
gsd_state_version: 1.0
milestone: v1.0
milestone_name: milestone
status: completed
stopped_at: Checkpoint reached in 05-polish-and-distribution/05-03-PLAN.md (Task 3: human-verify)
last_updated: "2026-03-13T09:30:00.000Z"
last_activity: 2026-03-13 — Plan 03 animated: fade-in/fade-out, flash, SplashFade implemented
progress:
  total_phases: 5
  completed_phases: 4
  total_plans: 12
  completed_plans: 11
  percent: 100
---

# Project State

## Project Reference

See: .planning/PROJECT.md (updated 2026-03-12)

**Core value:** Users can see at a glance what every running Claude Code agent is doing, represented as animated characters in a charming ASCII office
**Current focus:** Phase 2 — Office Rendering and Static Agents

## Current Position

Phase: 5 of 5 (Polish and Distribution) — IN PROGRESS
Plan: 3 of 3 in phase 5 (awaiting human-verify checkpoint at Task 3)
Status: Tasks 1 and 2 complete; awaiting human visual approval of animations
Last activity: 2026-03-13 — Plan 03 automated tasks complete; animations implemented

Progress: [██████████] ~97% (pending human-verify checkpoint)

## Performance Metrics

**Velocity:**
- Total plans completed: 2
- Average duration: ~10min
- Total execution time: ~0.3 hours

**By Phase:**

| Phase | Plans | Total | Avg/Plan |
|-------|-------|-------|----------|
| 01-scaffold-and-event-loop | 2 | ~19min | ~10min |

**Recent Trend:**
- Last 5 plans: 4min, 15min
- Trend: —

*Updated after each plan completion*
| Phase 02-office-rendering-and-static-agents P01 | 3 | 1 tasks | 7 files |
| Phase 02-office-rendering-and-static-agents P02 | 7 | 1 tasks | 4 files |
| Phase 02-office-rendering-and-static-agents P02 | 30 | 2 tasks | 4 files |
| Phase 03-animation-and-state-machine P01 | 6 | 2 tasks | 5 files |
| Phase 03-animation-and-state-machine P02 | 25 | 3 tasks | 4 files |
| Phase 04-live-jsonl-integration P02 | 15 | 1 tasks | 4 files |
| Phase 04-live-jsonl-integration P01 | 15 | 1 tasks | 4 files |
| Phase 04-live-jsonl-integration P03 | 30 | 1 tasks | 3 files |
| Phase 05-polish-and-distribution P02 | 10 | 1 tasks | 4 files |
| Phase 05-polish-and-distribution P01 | 6 | 1 tasks | 6 files |
| Phase 05-polish-and-distribution P03 | 30 | 2 tasks | 6 files |

## Accumulated Context

### Decisions

Decisions are logged in PROJECT.md Key Decisions table.
Recent decisions affecting current work:

- [Pre-build]: Rust + ratatui chosen for performance and single-binary distribution
- [Pre-build]: Fixed office layout (not configurable) for v1 simplicity
- [Pre-build]: View-only (no interactive controls) for v1 focused scope
- [Pre-build]: 5x5 sprites for recognizable poses; real JSONL only (no demo mode)
- [Phase 1]: Product renamed to "Office Minions" — binary: office-minions, crate: office-minions
- [Phase 1]: Retro pixel color palette (saturated 8/16-bit era), checkerboard floor tiles
- [Phase 1]: Brief ASCII splash screen with fade transition to office
- [Phase 1]: Office scales with terminal size, playful in-character "too small" message
- [01-01]: Binary+lib split (src/lib.rs + src/main.rs) required for integration test access to crate types
- [01-01]: FRAME_RATE=33ms and SIM_TICK=100ms are pub constants for testability
- [01-01]: AppState::Splash carries started: Instant inline; App::with_splash_start() for deterministic time tests
- [01-01]: ratatui 0.30 impl Widget for &App pattern (not WidgetRef) per Pitfall 6
- [Phase 01-02]: Size guard code threshold is 60x20 but display message reads 'Need at least: 80x24' for comfortable headroom in the user-facing message
- [Phase 01-02]: office.rs reserves bottom row for Phase 2 status bar; render tests use Buffer::empty for fast deterministic assertions without terminal I/O
- [Phase 02-01]: SpriteCell as (&'static str, Color, Color) tuple keeps sprite data as pure const with no heap allocation
- [Phase 02-01]: EMPTY sentinel (space + Color::Reset) skipped in render_sprite() to prevent floor tile corruption when drawing sprites
- [Phase 02-01]: persona_from_name: byte-sum mod 6 for deterministic cross-platform persona assignment
- [Phase 02-01]: label() uses char_indices().nth(8) for UTF-8-safe truncation at char boundaries
- [Phase 02-02]: render_office() extended to accept &[AgentState] — all call sites updated, widget dispatch passes self.agents
- [Phase 02-02]: DeskSlot struct precomputes 8 positions once; top-row sprites above desk, bottom-row sprites below desk
- [Phase 02-02]: Status bar uses Line::from(Vec<Span>) + render() for multi-color inline text — no manual cell writes
- [Phase 02-02]: Demo agents under #[cfg(debug_assertions)] in App::default() — compiled out in --release; Phase 4 populates from JSONL
- [Phase 02-02]: Demo agents under #[cfg(debug_assertions)] in App::default() for visual verification — removed post-approval; Phase 4 populates from JSONL
- [Phase 03-01]: ToolActivity separates coarse status (for tinting) from fine pose (for sprite selection) — status stays in sync via to_status()
- [Phase 03-01]: BLINK_POSES generated by const macro mutating base sprite copies — avoids duplicating 18 sprite array literals
- [Phase 03-01]: AgentState::new() constructor is canonical for AgentState construction — never use struct literals in tests
- [Phase 03-02]: Speech bubble renders below sprite with upward tail when top-row agents have no headroom above (sprite_y - 3 < WALL_ROWS)
- [Phase 03-02]: SPRITE_HEIGHT=5 const added for explicit below-sprite offset calculation in render_speech_bubble
- [Phase 04-02]: Box<dyn Watcher+Send> for WatcherGuard enables PollWatcher fallback without enum dispatch at call sites
- [Phase 04-02]: Accept EventKind::Any|Create|Modify in watcher filter — macOS FSEvents coalesces events; narrower filter drops appends
- [Phase 04-02]: Pre-filter .jsonl in background thread not in App::tick() — keeps consumer hot loop free of EventKind matching
- [Phase 04-01]: serde_json::Value for JSONL parsing — avoids struct maintenance as Claude Code schema evolves
- [Phase 04-01]: File path as primary agent identity key, not sessionId — parent and subagent share sessionId (Pitfall 5)
- [Phase 04-01]: project_name_from_cwd reads cwd JSONL field, not encoded directory name — unambiguous last-segment extraction (Pitfall 4)
- [Phase 04-03]: advance_mock_events skips JSONL-tracked agents (jsonl_path.is_some()) — real activity must not be overridden by debug mock cycle
- [Phase 04-03]: from_session persona derived from base_name before prefix/suffix — consistent sprite per project regardless of session count
- [Phase 04-03]: Watcher drain before idle_ticks increment in tick() — prevents ticking as idle immediately after real JSONL activity
- [Phase 05-polish-and-distribution]: README omits screenshot (placeholder note) — tool must be stable before capturing
- [Phase 05-polish-and-distribution]: README documents requires a true-color terminal to address known macOS Terminal.app RGB artifact issue
- [Phase 05-01]: CliArgs placed in app.rs (not main.rs) for integration test access via office_minions::app::CliArgs
- [Phase 05-01]: Runtime config.debug flag replaces all #[cfg(debug_assertions)] gates — --debug works in release builds
- [Phase 05-01]: AppConfig struct separates CLI parsing from App construction; App::new(config) replaces App::default() as primary constructor
- [Phase 05-03]: fade_progress is f32 (0.0..=1.0): enables future sub-tick interpolation; FADE_TICKS=10 (1s at 10Hz)
- [Phase 05-03]: SplashFade as intermediate AppState: 500ms DIM overlay avoids hard-cut transition from splash to office
- [Phase 05-03]: Deferred removal pattern: set fading_out=true at REMOVAL_TIMEOUT_TICKS, retain() removes when fade_progress==0.0
- [Phase 05-03]: apply_status_tint extended with fade_progress/flash_ticks params; flash removes DIM and adds BOLD for both Idle and Working agents

### Pending Todos

1. Redesign sprites with detailed colourful characters (area: ui)
2. Animate sprites walking around office when working (area: ui)
3. Filter agents to current project directory only (area: general)

### Blockers/Concerns

- [Phase 4]: JSONL schema field names need validation against a real Claude Code session file before implementation — pixel-agents reference may use outdated field names
- [Phase 4]: notify-debouncer-full async tokio bridge pattern needs verification during implementation
- [Phase 2]: Final sprite character set (full-block + half-blocks only) should be cross-terminal validated during Phase 2 before full sprite set is committed

## Session Continuity

Last session: 2026-03-13T08:43:06.659Z
Stopped at: Completed 05-polish-and-distribution/05-01-PLAN.md
Resume file: None
