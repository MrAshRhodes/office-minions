# Roadmap: Vibe Agent Office

## Overview

Build a terminal-based ASCII pixel-art office where animated characters represent live Claude Code agents, monitoring JSONL transcript files in real time. The build order is dictated by hard data dependencies: the rendering foundation must be correct before sprites are placed, sprites must exist before they are animated, animations must be stable before live JSONL events are wired in, and the product must be fully working before distribution polish is added. Five phases deliver one coherent capability each, verifiable at every step.

## Phases

**Phase Numbering:**
- Integer phases (1, 2, 3): Planned milestone work
- Decimal phases (2.1, 2.2): Urgent insertions (marked with INSERTED)

Decimal phases appear between their surrounding integers in numeric order.

- [x] **Phase 1: Scaffold and Event Loop** - Proven binary with decoupled render loop, panic safety, and static office skeleton
- [x] **Phase 2: Office Rendering and Static Agents** - Charming pixel-art office with sprite characters at desks, all visual primitives validated (completed 2026-03-12)
- [x] **Phase 3: Animation and State Machine** - Agents animate with activity-mapped poses and speech bubbles driven by mock events (completed 2026-03-13)
- [x] **Phase 4: Live JSONL Integration** - Real Claude Code sessions discovered and displayed; product is genuinely useful (completed 2026-03-13)
- [x] **Phase 5: Polish and Distribution** - Installable binary with CLI flags and polished entry/exit animations (completed 2026-03-13)

## Phase Details

### Phase 1: Scaffold and Event Loop
**Goal**: A running binary that renders a static office skeleton at 30fps, exits cleanly, and handles terminal edge cases correctly from day one
**Depends on**: Nothing (first phase)
**Requirements**: TUI-01, TUI-04, OFFICE-02, OFFICE-03, OFFICE-04, OFFICE-05
**Success Criteria** (what must be TRUE):
  1. Binary launches and renders a visible (even if minimal) office canvas within the terminal
  2. Pressing `q` or Ctrl+C exits cleanly with the terminal fully restored (no raw mode residue)
  3. Resizing the terminal redraws correctly without corruption or crash
  4. When the terminal is smaller than ~60x20, a readable "terminal too small" message appears instead of corrupted output
  5. The process does not peg a CPU core at idle — render loop is decoupled at 30Hz with a 10Hz simulation tick
**Plans:** 2/2 plans executed

Plans:
- [x] 01-01-PLAN.md — Rust project scaffold, dual-tick event loop, state machine, and event handling
- [x] 01-02-PLAN.md — Visual renderers (splash, office skeleton, too-small) and human approval

### Phase 2: Office Rendering and Static Agents
**Goal**: The office looks like an office — walls, desks, and furniture rendered in Unicode block characters with placeholder agent sprites at assigned seats, color-coded and labeled
**Depends on**: Phase 1
**Requirements**: OFFICE-01, AGENT-02, AGENT-03, AGENT-04, AGENT-06, TUI-02
**Success Criteria** (what must be TRUE):
  1. The office tile map renders with recognizable walls, floors, desks, and furniture using Unicode block characters
  2. Placeholder agent sprites (5x5 characters) appear at desk positions with color-coded status (dim=idle, green=working, yellow=waiting, red=error)
  3. Each agent sprite has an identification label visible beneath or beside it
  4. At least 3 distinct persona variants exist and are visually distinguishable from one another
  5. A status bar at the bottom shows agent list, current states, and keyboard shortcut hints
**Plans:** 2/2 plans complete

Plans:
- [x] 02-01-PLAN.md — Data model (AgentStatus/AgentState), palette extensions, 6 chibi persona sprites, and unit tests
- [x] 02-02-PLAN.md — Office furniture rendering, agent placement with tinting/labels, status bar, and visual approval

### Phase 3: Animation and State Machine
**Goal**: Agents come alive — activity-mapped sprite poses and speech bubbles respond to state transitions, validated against mock events before any file I/O is introduced
**Depends on**: Phase 2
**Requirements**: ANIM-01, ANIM-02, ANIM-03, ANIM-04
**Success Criteria** (what must be TRUE):
  1. Agents display visually distinct poses for at least three states: typing/working, reading/thinking, and idle/waiting
  2. When an agent changes state, a speech bubble appears showing human-readable activity text (e.g., "writing code", "searching files")
  3. Speech bubbles disappear automatically after 3-4 seconds without user interaction
  4. State transitions are driven by an explicit FSM — agents move through Idle, Working, and Waiting states in response to events
**Plans:** 2/2 plans complete

Plans:
- [x] 03-01-PLAN.md — FSM data model (ToolActivity enum), pose sprite arrays (6 personas x 3 poses + blink variants), blink cycle
- [x] 03-02-PLAN.md — Speech bubble rendering, bubble timers, mock event system, phrase selection, and visual approval

### Phase 4: Live JSONL Integration
**Goal**: The product becomes genuinely useful — real Claude Code agents discovered automatically, activity reflected live from JSONL transcript files, agents appear and disappear as sessions start and end
**Depends on**: Phase 3
**Requirements**: AGENT-01, AGENT-05, TUI-03
**Success Criteria** (what must be TRUE):
  1. Starting the binary with active Claude Code sessions causes agent sprites to appear automatically with no configuration required
  2. When a Claude Code agent changes activity (e.g., starts writing a file, runs a bash command), the corresponding sprite updates its pose and speech bubble within a few seconds
  3. Starting a new Claude Code session in another terminal causes a new agent to appear in the office
  4. When a Claude Code session ends, the corresponding agent is marked as idle or removed from the office
**Plans:** 3/3 plans complete

Plans:
- [x] 04-01-PLAN.md — JSONL parsing module: scanning, incremental reading, tool-to-activity mapping, unit tests
- [x] 04-02-PLAN.md — Filesystem watcher module: notify crate setup, mpsc channel bridge, event filtering
- [x] 04-03-PLAN.md — App integration: watcher + JSONL wiring, agent lifecycle (inactivity/removal/overflow), visual verification

### Phase 5: Polish and Distribution
**Goal**: The binary is installable via `cargo install office-minions`, works on macOS and Linux, and has the CLI flags and visual polish expected of a public tool
**Depends on**: Phase 4
**Requirements**: DIST-01, DIST-02, DIST-03
**Success Criteria** (what must be TRUE):
  1. Running `cargo install office-minions` produces a working binary without manual setup steps
  2. The binary runs correctly on both macOS (primary) and a Linux environment
  3. Running `office-minions --help` prints a readable usage message including the `--watch-dir` flag
  4. Passing `--watch-dir /custom/path` causes the binary to monitor that directory instead of `~/.claude/projects/`
**Plans:** 3/3 plans complete

Plans:
- [ ] 05-01-PLAN.md — CLI argument parsing (clap derive), AppConfig struct, App::new(config) refactor, --debug runtime flag
- [ ] 05-02-PLAN.md — Cargo.toml package metadata, README.md, LICENSE, cargo publish --dry-run validation
- [ ] 05-03-PLAN.md — Fade-in/fade-out animations, state-change flash, splash fade transition, visual verification

## Progress

**Execution Order:**
Phases execute in numeric order: 1 → 2 → 3 → 4 → 5

| Phase | Plans Complete | Status | Completed |
|-------|----------------|--------|-----------|
| 1. Scaffold and Event Loop | 2/2 | Complete | 2026-03-12 |
| 2. Office Rendering and Static Agents | 2/2 | Complete   | 2026-03-12 |
| 3. Animation and State Machine | 2/2 | Complete   | 2026-03-13 |
| 4. Live JSONL Integration | 3/3 | Complete   | 2026-03-13 |
| 5. Polish and Distribution | 3/3 | Complete   | 2026-03-13 |
