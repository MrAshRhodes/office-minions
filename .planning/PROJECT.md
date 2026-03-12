# Vibe Agent Office

## What This Is

A terminal-based (TUI) application that visualizes Claude Code agents as animated ASCII characters working in a pixel-art style virtual office. It monitors real Claude Code JSONL transcript files to display live agent activity — walking between desks, typing, reading, thinking — all rendered with Unicode block characters in a fixed office layout. Built in Rust with ratatui for a fast, polished, installable binary.

## Core Value

Users can see at a glance what every running Claude Code agent is doing, represented as animated characters in a charming ASCII office — turning invisible background processes into an observable, delightful experience.

## Requirements

### Validated

(None yet — ship to validate)

### Active

- [ ] ASCII pixel-art office rendered in terminal with Unicode block characters
- [ ] Fixed office layout with desks, walls, floors, and furniture
- [ ] 5x5 medium sprite characters representing each agent
- [ ] Real-time discovery and monitoring of Claude Code agents via JSONL transcript files
- [ ] Agent walking animations with pathfinding between locations
- [ ] Activity-based animations (typing, reading, thinking, idle)
- [ ] Speech bubbles showing current agent activity (e.g., "writing code", "searching files")
- [ ] Status indicators via color/icon changes (idle, working, waiting for input)
- [ ] View-only monitoring panel (no interaction needed)
- [ ] Polished, installable via `cargo install`
- [ ] Performant native binary built with Rust + ratatui

### Out of Scope

- Interactive controls (clicking agents, sending commands) — view-only for v1
- Configurable office layouts — fixed layout for v1
- Simulated/demo agents — real transcript monitoring only
- VS Code integration — terminal-only
- Sound/audio notifications — visual only
- Multi-monitor/multi-window support
- Agent-to-agent communication visualization

## Context

- Inspired by [pixel-agents](https://github.com/pablodelucca/pixel-agents), a VS Code extension that renders pixel-art characters mapped to Claude Code instances
- pixel-agents monitors Claude Code's JSONL transcript files (no modifications to Claude needed) to track agent activity
- Claude Code writes transcript files that contain tool calls, outputs, and state changes — these are the data source
- The office should feel alive — agents moving, working, and showing what they're up to
- Target audience: developers running multiple Claude Code agents who want to monitor them at a glance

## Constraints

- **Platform**: macOS (Darwin) primary target, Linux secondary
- **Tech stack**: Rust + ratatui — non-negotiable, chosen for performance and single-binary distribution
- **Rendering**: Terminal Unicode — must work in standard terminal emulators (iTerm2, Terminal.app, Alacritty, kitty)
- **Data source**: Claude Code JSONL transcript files — read-only, no modification to Claude Code
- **Terminal size**: Must handle reasonable terminal sizes (minimum ~80x24, scales up gracefully)

## Key Decisions

| Decision | Rationale | Outcome |
|----------|-----------|---------|
| Rust + ratatui over Python/Node/Go | Performance, single binary, strong TUI ecosystem | — Pending |
| Fixed layout over configurable | Simpler v1, consistent experience, can add config later | — Pending |
| View-only over interactive | Focused scope, monitoring is the core value | — Pending |
| 5x5 sprites over 3x3 | Enough room for recognizable poses and activity states | — Pending |
| Real transcripts over simulated | Core value is observing real agents, not demos | — Pending |

---
*Last updated: 2026-03-12 after initialization*
