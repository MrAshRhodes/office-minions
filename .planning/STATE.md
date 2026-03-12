# Project State

## Project Reference

See: .planning/PROJECT.md (updated 2026-03-12)

**Core value:** Users can see at a glance what every running Claude Code agent is doing, represented as animated characters in a charming ASCII office
**Current focus:** Phase 1 — Scaffold and Event Loop

## Current Position

Phase: 1 of 5 (Scaffold and Event Loop)
Plan: 1 of 1 in current phase
Status: Plan 01 complete
Last activity: 2026-03-12 — Plan 01 executed

Progress: [█░░░░░░░░░] 10%

## Performance Metrics

**Velocity:**
- Total plans completed: 1
- Average duration: 4min
- Total execution time: 0.1 hours

**By Phase:**

| Phase | Plans | Total | Avg/Plan |
|-------|-------|-------|----------|
| 01-scaffold-and-event-loop | 1 | 4min | 4min |

**Recent Trend:**
- Last 5 plans: 4min
- Trend: —

*Updated after each plan completion*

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

### Pending Todos

None.

### Blockers/Concerns

- [Phase 4]: JSONL schema field names need validation against a real Claude Code session file before implementation — pixel-agents reference may use outdated field names
- [Phase 4]: notify-debouncer-full async tokio bridge pattern needs verification during implementation
- [Phase 2]: Final sprite character set (full-block + half-blocks only) should be cross-terminal validated during Phase 2 before full sprite set is committed

## Session Continuity

Last session: 2026-03-12
Stopped at: Completed 01-scaffold-and-event-loop/01-01-PLAN.md
Resume file: .planning/phases/01-scaffold-and-event-loop/01-01-SUMMARY.md
