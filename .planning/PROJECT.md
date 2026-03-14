# Office Minions

## What This Is

A terminal TUI that visualizes live Claude Code agents as animated ASCII office workers. It watches Claude Code JSONL transcripts, filters the view to the current project when needed, renders a 7x7 persona roster in a fixed pixel-art office, and animates agents walking between desks and activity pads with attached labels and speech bubbles.

## Core Value

Users can see at a glance what every running Claude Code agent is doing, represented as animated characters in a charming ASCII office — turning invisible background processes into an observable, delightful experience.

## Current State

**Version:** v1.1 shipped 2026-03-14  
**Rust/Test LOC:** 13,234 across `src/` and `tests/`  
**Tech stack:** Rust 1.86, ratatui 0.30, crossterm 0.28, notify 8.2, clap 4.6  
**Verification:** targeted build + render/app/lifecycle suites green; watcher tests still have deferred timeout failures

Fully functional TUI binary with live JSONL integration, current-project filtering, a 40-persona 7x7 sprite roster, speech bubbles, fade animations, walking pathfinding, and archived milestone-grade verification for filter/sprite/walking behavior.

## Next Milestone Goals

- Publish `office-minions` cleanly via crates.io and tighten the release/distribution path.
- Add polish features that enhance observability without overcomplicating the TUI, especially transitions and spawn visualization.
- Explore higher-fidelity rendering paths such as Kitty/Sixel without sacrificing the terminal-native fallback.
- Introduce lightweight interaction features only if they preserve the view-first product shape.

## Requirements

### Validated

- ASCII pixel-art office rendered in terminal with Unicode block characters — v1.0
- Fixed office layout with desks, walls, floors, and furniture — v1.0
- Real-time discovery and monitoring of Claude Code agents via JSONL transcript files — v1.0
- Activity-based animations (typing, reading, thinking, idle) — v1.0
- Speech bubbles showing current agent activity — v1.0
- Status indicators via color/icon changes (idle, working, waiting for input) — v1.0
- View-only monitoring panel — v1.0
- Installable native Rust + ratatui binary — v1.0
- Current-project filtering with explicit `--all` / `--project-dir` behavior — v1.1
- 7x7 sprite roster with distinct silhouettes, blink variants, walk frames, and rare Easter eggs — v1.1
- Walking between desks and activity pads with A* routing, live anchor rendering, and moving overlays — v1.1

### Active

None. Define the next milestone with `$gsd-new-milestone`.

### Candidate Next

- [ ] Publish to crates.io for public `cargo install`
- [ ] Transition effects for entry/exit and state changes
- [ ] Sub-agent spawning visualization near parent agents
- [ ] Keyboard focus cycling and expanded detail views
- [ ] Optional higher-fidelity image renderer with text fallback

## Out of Scope

- Interactive controls (clicking agents, sending commands) — view-only tool
- Configurable office layouts — fixed layout sufficient for monitoring
- VS Code integration — terminal-only is the core differentiator
- Sound/audio notifications — visual only
- Multi-monitor/multi-window support — tmux panes work naturally
- Agent-to-agent communication visualization — JSONL does not expose cross-session messaging

## Context

- Inspired by [pixel-agents](https://github.com/pablodelucca/pixel-agents), a VS Code extension that renders pixel-art characters mapped to Claude Code instances
- Claude Code writes JSONL transcript files containing tool calls, outputs, and state changes — these are the data source (read-only, no modification to Claude Code)
- Target audience: developers running multiple Claude Code agents who want to monitor them at a glance without leaving the terminal
- Requires a true-color terminal (iTerm2, Warp, kitty, VS Code terminal, Alacritty). macOS Terminal.app may display color artifacts.

## Constraints

- **Platform**: macOS primary target, Linux secondary
- **Tech stack**: Rust + ratatui
- **Rendering**: Terminal Unicode in a true-color terminal emulator
- **Data source**: Claude Code JSONL transcript files (read-only)
- **Terminal size**: Minimum 60x20, scales up gracefully

## Key Decisions

| Decision | Rationale | Outcome |
|----------|-----------|---------|
| Rust + ratatui over Python/Node/Go | Performance, single binary, strong TUI ecosystem | Good — the product remains fast and distribution-friendly |
| Fixed layout over configurable | Simpler v1, consistent experience | Good — 8 desk slots and shared activity pads stay readable |
| View-only over interactive | Monitoring is the core value | Good — scope stayed tight while the display became richer |
| 7x7 sprites over smaller glyph art | Better silhouette readability and richer walk frames | Good — shipped 40-persona roster without abandoning terminal-native rendering |
| Real transcripts over simulated | Core value is observing real agents | Revisited — `--debug` remains useful for demos, but milestone proof now relies on real filtered sessions |
| `walk_anchor` as the render source | Prevent desk-slot coupling and keep moving overlays attached | Good — walking, labels, bubbles, and fades now share one live position model |
| Verification-first gap closure | Rebuild evidence from code/tests instead of trusting summary frontmatter | Good — Phase 7 and Phase 8 archive gaps closed cleanly |

## Previous Snapshot

<details>
<summary>Pre-archive v1.1 planning snapshot</summary>

- v1.1 goal: add current-project filtering, richer sprites, and walking motion.
- Phase 9 and Phase 10 were inserted as verification-closure work after the first implementation pass shipped without archive-ready evidence.
- The milestone closed only after a non-debug filtered live proof and refreshed milestone audit were recorded.

</details>

---
*Last updated: 2026-03-14 after v1.1 milestone archive*
