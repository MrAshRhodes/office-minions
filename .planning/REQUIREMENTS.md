# Requirements: Vibe Agent Office

**Defined:** 2026-03-12
**Core Value:** Users can see at a glance what every running Claude Code agent is doing, represented as animated characters in a charming ASCII office

## v1 Requirements

### Office Rendering

- [x] **OFFICE-01**: Office tile map renders with walls, floors, desks, and furniture using Unicode block characters
- [x] **OFFICE-02**: Office renders immediately at startup, even with zero agents (empty desks visible)
- [x] **OFFICE-03**: Terminal resize is handled gracefully — recalculates layout without crash or corruption
- [x] **OFFICE-04**: Displays "terminal too small" message when below minimum size (~60x20)
- [x] **OFFICE-05**: Render loop runs at 30fps with decoupled 10Hz simulation tick

### Agent Discovery

- [x] **AGENT-01**: Auto-discovers Claude Code agents by scanning `~/.claude/projects/` for JSONL transcript files
- [x] **AGENT-02**: Agents rendered as 5x5 medium sprites at assigned desk positions
- [x] **AGENT-03**: Each agent displays identification label (truncated project directory or session ID)
- [x] **AGENT-04**: Agent status is color-coded (idle=dim white, working=green, waiting=yellow, error=red)
- [x] **AGENT-05**: New agents appear when new JSONL files are discovered; agents marked idle/gone when sessions end
- [x] **AGENT-06**: 3-6 persona variants assigned by session hash for visual variety

### Animation & Activity

- [x] **ANIM-01**: Agent state machine with Idle, Working, and Waiting states
- [x] **ANIM-02**: Activity-mapped sprite poses — distinct visual for typing, reading, thinking, idle, waiting
- [x] **ANIM-03**: Speech bubbles appear on activity change showing current tool ("writing code", "searching files")
- [x] **ANIM-04**: Speech bubbles are transient — appear for 3-4 seconds then fade

### TUI Fundamentals

- [x] **TUI-01**: User can quit with `q` or `Ctrl+C` with clean terminal restoration (raw mode + alternate screen cleanup)
- [x] **TUI-02**: Status bar at bottom shows agent list, states, and keyboard shortcut hints
- [x] **TUI-03**: Starts without configuration — auto-discovers agents, no config file required
- [x] **TUI-04**: Panic hook installed for terminal cleanup on crash

### Distribution

- [x] **DIST-01**: Installable via `cargo install` as a single native binary
- [x] **DIST-02**: Works on macOS (primary) and Linux (secondary)
- [x] **DIST-03**: CLI with `--help` flag and optional `--watch-dir` override

## v2 Requirements

### Movement

- **MOVE-01**: Walking animation with A* pathfinding between locations on state change
- **MOVE-02**: Agents walk to activity zone when working, return to desk when idle

### Polish

- **POLISH-01**: Agent entry/exit animations (fade in on spawn, fade out on session end)
- **POLISH-02**: tachyonfx transition effects on state changes
- **POLISH-03**: Sub-agent spawning visualization (Task tool child characters near parent)

### Interaction

- **INTERACT-01**: Keyboard focus cycling (Tab to cycle agents, Enter to expand detail)
- **INTERACT-02**: Configurable office layouts via config file or editor

## Out of Scope

| Feature | Reason |
|---------|--------|
| Interactive agent control (send commands) | Claude Code has no external command API; 3-5x scope multiplier |
| Sound/audio notifications | No reliable cross-platform terminal audio; complicates binary distribution |
| Mouse click interaction | View-only tool; keyboard focus achieves same outcome with less complexity |
| Demo/simulation mode | Core value is real observability; demo mode doubles test surface |
| Multi-monitor support | TUI works naturally in tmux panes; no special support needed |
| Agent-to-agent communication lines | JSONL doesn't expose cross-session messaging; very high complexity |
| Real-time per-byte updates | Causes frame stutter; 200ms debounce is imperceptible to users |
| VS Code integration | Terminal-only is the core differentiator vs pixel-agents |

## Traceability

| Requirement | Phase | Status |
|-------------|-------|--------|
| OFFICE-01 | Phase 2 | Complete |
| OFFICE-02 | Phase 1 | Complete |
| OFFICE-03 | Phase 1 | Complete |
| OFFICE-04 | Phase 1 | Complete |
| OFFICE-05 | Phase 1 | Complete |
| AGENT-01 | Phase 4 | Complete |
| AGENT-02 | Phase 2 | Complete |
| AGENT-03 | Phase 2 | Complete |
| AGENT-04 | Phase 2 | Complete |
| AGENT-05 | Phase 4 | Complete |
| AGENT-06 | Phase 2 | Complete |
| ANIM-01 | Phase 3 | Complete |
| ANIM-02 | Phase 3 | Complete |
| ANIM-03 | Phase 3 | Complete |
| ANIM-04 | Phase 3 | Complete |
| TUI-01 | Phase 1 | Complete |
| TUI-02 | Phase 2 | Complete |
| TUI-03 | Phase 4 | Complete |
| TUI-04 | Phase 1 | Complete |
| DIST-01 | Phase 5 | Complete |
| DIST-02 | Phase 5 | Complete |
| DIST-03 | Phase 5 | Complete |

**Coverage:**
- v1 requirements: 22 total
- Mapped to phases: 22
- Unmapped: 0

---
*Requirements defined: 2026-03-12*
*Last updated: 2026-03-12 after roadmap creation*
