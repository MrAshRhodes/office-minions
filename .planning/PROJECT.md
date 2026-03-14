# Office Minions

## What This Is

A terminal-based (TUI) application that visualizes Claude Code agents as animated ASCII characters working in a pixel-art style virtual office. It monitors real Claude Code JSONL transcript files to display live agent activity — typing, reading, thinking, idle — all rendered with Unicode block characters in a fixed office layout. Built in Rust with ratatui for a fast, polished, installable binary.

## Core Value

Users can see at a glance what every running Claude Code agent is doing, represented as animated characters in a charming ASCII office — turning invisible background processes into an observable, delightful experience.

## Current State

**Version:** v1.1 in progress (v1.0 shipped 2026-03-14)
**Rust LOC:** 5,713 across 81 files
**Tech stack:** Rust 1.86, ratatui 0.30, crossterm 0.28, notify 8.2, clap 4.6
**Tests:** 158 passing

Fully functional TUI binary with live JSONL integration, current-project filtering, a 40-persona 7x7 sprite roster, speech bubbles, fade animations, and a clap CLI. Ready for Phase 8 walking work and eventual `cargo publish`.

## Current Milestone: v1.1 Sprite Improvements

**Goal:** Transform the office from static desk-bound agents into a lively scene with detailed, colourful sprites that walk between locations, plus filter agents to the current project directory.

**Target features:**
- Redesigned sprites with more detailed, colourful character art
- Walking animations with A* pathfinding between office locations on state change
- Filter agents to only show those relevant to the current project directory

## Requirements

### Validated

- ASCII pixel-art office rendered in terminal with Unicode block characters — v1.0
- Fixed office layout with desks, walls, floors, and furniture — v1.0
- 5x5 medium sprite characters representing each agent — v1.0
- Real-time discovery and monitoring of Claude Code agents via JSONL transcript files — v1.0
- Activity-based animations (typing, reading, thinking, idle) — v1.0
- Speech bubbles showing current agent activity — v1.0
- Status indicators via color/icon changes (idle, working, waiting for input) — v1.0
- View-only monitoring panel (no interaction needed) — v1.0
- Polished, installable via `cargo install` — v1.0
- Performant native binary built with Rust + ratatui — v1.0

### Active

- [ ] Agent walking animations with A* pathfinding between locations
- [x] Redesigned sprites with detailed colourful characters
- [x] Filter agents to current project directory only

### Out of Scope

- Interactive controls (clicking agents, sending commands) — view-only tool
- Configurable office layouts — fixed layout sufficient for monitoring
- VS Code integration — terminal-only is the core differentiator
- Sound/audio notifications — visual only
- Multi-monitor/multi-window support — tmux panes work naturally
- Agent-to-agent communication visualization — JSONL doesn't expose cross-session messaging

## Context

- Inspired by [pixel-agents](https://github.com/pablodelucca/pixel-agents), a VS Code extension that renders pixel-art characters mapped to Claude Code instances
- Claude Code writes JSONL transcript files containing tool calls, outputs, and state changes — these are the data source (read-only, no modification to Claude Code)
- Target audience: developers running multiple Claude Code agents who want to monitor them at a glance
- Requires a true-color terminal (iTerm2, Warp, kitty, VS Code terminal, Alacritty). macOS Terminal.app may display color artifacts.

## Constraints

- **Platform**: macOS (Darwin) primary target, Linux secondary
- **Tech stack**: Rust + ratatui — non-negotiable, chosen for performance and single-binary distribution
- **Rendering**: Terminal Unicode — must work in true-color terminal emulators
- **Data source**: Claude Code JSONL transcript files — read-only, no modification to Claude Code
- **Terminal size**: Minimum 60x20, scales up gracefully

## Key Decisions

| Decision | Rationale | Outcome |
|----------|-----------|---------|
| Rust + ratatui over Python/Node/Go | Performance, single binary, strong TUI ecosystem | Good — 5.7k LOC, 117 tests, zero dependencies surprises |
| Fixed layout over configurable | Simpler v1, consistent experience | Good — 8 desk slots with furniture, scales with terminal |
| View-only over interactive | Focused scope, monitoring is the core value | Good — keeps scope tight |
| 5x5 sprites over 3x3 | Enough room for recognizable poses and activity states | Good — 6 personas x 3 poses + blink variants |
| Real transcripts over simulated | Core value is observing real agents | Revisited — added --debug flag for demo mode in v1.0 |
| Runtime --debug over #[cfg(debug_assertions)] | Allows demo mode in release builds for screenshots | Good — cleaner than compile-time gates |
| clap derive for CLI | Validated arg parsing, auto --help/--version | Good — 6 flags with range validation |
| f32 fade_progress over tick counter | Enables future sub-tick interpolation | Good — smooth fade-in/fade-out |

---
*Last updated: 2026-03-14 after v1.1 milestone start*
