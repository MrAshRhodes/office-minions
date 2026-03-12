# Project State

## Project Reference

See: .planning/PROJECT.md (updated 2026-03-12)

**Core value:** Users can see at a glance what every running Claude Code agent is doing, represented as animated characters in a charming ASCII office
**Current focus:** Phase 1 — Scaffold and Event Loop

## Current Position

Phase: 1 of 5 (Scaffold and Event Loop)
Plan: 0 of ? in current phase
Status: Context gathered, ready to plan
Last activity: 2026-03-12 — Phase 1 context gathered

Progress: [░░░░░░░░░░] 0%

## Performance Metrics

**Velocity:**
- Total plans completed: 0
- Average duration: —
- Total execution time: 0.0 hours

**By Phase:**

| Phase | Plans | Total | Avg/Plan |
|-------|-------|-------|----------|
| - | - | - | - |

**Recent Trend:**
- Last 5 plans: —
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

### Pending Todos

None yet.

### Blockers/Concerns

- [Phase 4]: JSONL schema field names need validation against a real Claude Code session file before implementation — pixel-agents reference may use outdated field names
- [Phase 4]: notify-debouncer-full async tokio bridge pattern needs verification during implementation
- [Phase 2]: Final sprite character set (full-block + half-blocks only) should be cross-terminal validated during Phase 2 before full sprite set is committed

## Session Continuity

Last session: 2026-03-12
Stopped at: Phase 1 context gathered, ready to plan
Resume file: .planning/phases/01-scaffold-and-event-loop/01-CONTEXT.md
