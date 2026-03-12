# Feature Research

**Domain:** TUI agent/process visualization — ASCII pixel-art office with real-time JSONL monitoring
**Researched:** 2026-03-12
**Confidence:** HIGH (pixel-agents feature set from official marketplace + GitHub), HIGH (TUI table stakes from htop/btop/lazygit analysis), MEDIUM (differentiators from comparative analysis)

---

## Feature Landscape

Reference tools analyzed:
- **pixel-agents** — VS Code extension, the direct inspiration (animated pixel characters, office layout editor, speech bubbles, audio alerts)
- **htop / btop++** — Process visualization benchmark: color meters, scrollable lists, keyboard hints, mouse support
- **lazygit** — Multi-panel TUI benchmark: consistent keybindings, always-visible panels, vim-style navigation
- **btop++** — Modern monitoring benchmark: graphed data, pane toggling, per-resource focus
- **agent-deck** — Direct competitor: terminal session manager with smart status detection for AI coding agents
- **ASCII roguelikes** — Animation benchmark: tile maps, character movement, sprite-based state visualization

---

### Table Stakes (Users Expect These)

Features users assume exist. Missing these = product feels incomplete or broken.

| Feature | Why Expected | Complexity | Notes |
|---------|--------------|------------|-------|
| Quit with `q` or `Ctrl+C` | Every TUI has a quit key. Missing one means users cannot exit without killing the terminal. This is a trust-destroying omission — especially critical on remote/SSH sessions. | LOW | Must be wired before any other keyboard handling. Clean up raw mode + alternate screen on exit. Use `color-eyre` for panic cleanup too. |
| Contextual keyboard shortcut hints | htop, btop, lazygit all display hotkeys adjacent to or below the interface. TUI users do not read manuals — hints are discovered at the interface. | LOW | Render a one-line help bar at the bottom showing `q quit  r refresh  ?help`. This is the status bar's secondary job. |
| Color-coded agent status | htop uses color for CPU load; btop uses color for resource state; lazygit uses color for staged/unstaged. Color is the primary signal in terminal monitoring tools. Users expect idle vs. active vs. waiting to be visually distinct without reading labels. | LOW | Map AgentState variants to a consistent color scheme: idle=dim white, working=green, waiting=yellow, error=red. Apply to sprite tint, status bar icons, and speech bubble borders. |
| Terminal resize handling | btop and htop both handle terminal resize gracefully, reflowing content. TUI users resize windows frequently; a tool that breaks on resize or freezes is immediately untrustworthy. | MEDIUM | Crossterm fires `Event::Resize(w, h)` events. Handle as `AppEvent::Resize`. Recalculate office canvas bounds and re-home any out-of-bounds agents. The office may shrink to a smaller visible area — that is acceptable. |
| Starts working without configuration | htop and btop just run. lazygit just runs. pixel-agents just watches. Terminal tool users have zero tolerance for "configure X before launch." The agent discovery must work out-of-the-box by scanning `~/.claude/projects/`. | LOW | Auto-discover JSONL files in `~/.claude/projects/` on startup. No config file required for v1. `--watch-dir` flag as optional override. |
| Visible office/world at startup | ASCII game-like TUIs (roguelikes, btop, htop) render immediately and present something to look at. A blank or loading screen is disorienting. The office should render even with zero agents. | LOW | Render the full tile map and furniture on first draw, before any agents appear. Empty desks are a meaningful visual state — "no agents running yet." |
| Agent entry and exit are observable | In htop, processes appear and disappear as they start/stop. Agent-deck shows session state changes in real time. Users monitoring agents need to see when new agents spawn and when sessions end. | MEDIUM | On JSONL file discovery, spawn a new agent character with an entry animation (fade in or walk from edge). On session end (no new lines for a timeout), mark agent as idle/gone. |
| Agents are identified | htop shows PID and process name. lazygit shows branch names. Agent-deck shows session labels. Without identification, users cannot tell which character represents which Claude Code session. | LOW | Display a truncated session ID or project directory name as a label above or below each agent's sprite. Show full path on hover or in the status bar when an agent is focused. |
| Status bar / legend | btop displays a keyboard reference at the bottom. htop has the function key bar. lazygit has a permanent status area. A footer showing agent list + state summary is expected in any monitoring tool. | LOW | Render a horizontal bar at the bottom of the screen. Show each agent as a colored icon + name + current activity. This is the fallback when the office view is too small to read sprite state. |
| Graceful "too small" terminal handling | btop and htop both degrade gracefully when the terminal is tiny — they show what they can, not a crash or garbled output. | LOW | If the terminal is below the minimum usable size (~60x20), render a "terminal too small — resize to continue" message in the center. Do not crash or corrupt output. |

---

### Differentiators (Competitive Advantage)

Features that set this product apart. Not required by convention, but create the "delightful" experience that is the core value proposition.

| Feature | Value Proposition | Complexity | Notes |
|---------|-------------------|------------|-------|
| Activity-mapped animations (typing, reading, thinking) | pixel-agents does this; htop does not. No other terminal tool maps process state to character pose. Seeing a character "lean forward typing" vs. "staring at screen thinking" makes abstract states emotionally legible. This is the core delight. | HIGH | Requires 3-5 distinct 5x5 sprite poses per agent (idle, walk, type, read, think, wait). Walk pose needs 4 frames for cycle animation. Each activity maps to a JSONL tool_use type: `Write`→typing, `Read/Grep/Glob`→reading, `Bash`→working, no new events→thinking/idle. |
| Walking between desks on state change | ASCII roguelikes and pixel-agents both show characters moving through space. Static characters with color changes are less engaging. Walking creates a sense of time passing and activity transitions. | HIGH | Requires pathfinding (A* via `pathfinding` crate), a tile-based collision grid (from `OfficeWorld`), and walk animation frames. Character walks to a "working" area when tool_use starts, returns to desk when idle. The movement itself communicates "something changed." |
| Speech bubbles showing current activity | pixel-agents uses speech bubbles to surface what agents need (input, permission). This project uses them to show what agents are doing ("searching files", "writing code"). Makes the office feel inhabited and communicates intent without requiring the user to read the status bar. | MEDIUM | Implement as a transient overlay: bubble appears for 3-4 seconds on activity change, then fades. Content is derived from the tool_use `name` field in the JSONL: `Read` → "reading files", `Write` → "writing code", `Bash` → "running command", `WebSearch` → "searching web". |
| Charming pixel-art office environment | htop and btop use functional meter-and-list layouts. This tool uses a fixed office environment with desks, walls, plants, and a coffee machine. The aesthetic transforms invisible process monitoring into something you want to keep open. This is pure differentiation — no terminal monitoring tool has this. | HIGH | Requires a tile map renderer with Unicode block characters for walls/floors/furniture. Fixed layout removes complexity. The office feeling comes from: non-uniform floor tiles, desk furniture, wall decorations, and agents clustering near their desks. |
| Sub-agent spawning visualization | pixel-agents shows Task tool sub-agents as linked characters. If Claude Code spawns a sub-agent, it should appear as a new smaller character near the parent. This is unique to the AI agent context and has no equivalent in htop/btop. | HIGH | Requires tracking parent-child session relationships in the JSONL (parentUuid field). When a Task tool invocation is detected, spawn a sub-agent character near the parent's desk position. High complexity because Task sub-agent JSONL paths need discovery. Defer to v1.x. |
| "Empty office" meaningful state | btop shows zeros when there's no activity. This tool can show a genuinely empty office — desks waiting, maybe a blinking cursor somewhere. Makes the "no agents" state feel intentional, not broken. | LOW | Just ensure the startup render includes furniture and empty desks. No agents = quiet office. Very low implementation cost, high perceived quality. |
| Smooth 30fps animation | htop refreshes at ~1Hz. btop at 1-2Hz. This tool runs at 30fps render / 10Hz simulation tick. The smoothness is itself a differentiator — it feels like a game, not a system tool. | MEDIUM | Already part of the tick/render architecture. The cost is maintaining double-buffered rendering in ratatui. The visual payoff is substantial: walk animations and speech bubble fades look polished at 30fps. |
| Persona variety across agents | pixel-agents offers 6 character skins. Different characters for different agents make a multi-agent office feel like a team, not a fleet of identical workers. Developers naturally anthropomorphize agents; variety feeds that. | LOW | Define 3-6 sprite variants using different Unicode block color palettes. Assign variant by hashing session ID so the same session always gets the same character. Zero config required. |

---

### Anti-Features (Commonly Requested, Often Problematic)

Features that seem reasonable but create scope, complexity, or UX problems that undermine the core value.

| Feature | Why Requested | Why Problematic | Alternative |
|---------|---------------|-----------------|-------------|
| Interactive agent control (send commands, cancel tasks) | Users monitoring agents naturally want to intervene — click an agent to cancel it, or send it a new prompt. pixel-agents intentionally skips this; PROJECT.md explicitly rules it out for v1. | Adds bi-directional communication with Claude Code sessions, which requires either ptrace-level process control or a separate IPC channel. Claude Code does not expose an API for external command injection. Attempting this is a 3-5x scope multiplier. Security risk: arbitrary command injection into running sessions. | The view-only constraint is a feature, not a limitation. Frame it as "like security cameras for your agents — observe without interfering." Add interactive control only after the observation value is validated. |
| Configurable office layouts (user-designed floors/walls) | pixel-agents has a full office layout editor (64x64 grid, paint/erase/selection tools, import/export JSON). It's charming and viral-worthy. | The layout editor is a second product inside the first. pixel-agents' editor took significant development effort. A configurable layout requires a separate editing mode, keyboard shortcuts for paint/erase/select, collision grid recomputation, and layout persistence. This is 2-3 phases of work before the core monitoring is validated. | Ship with a single polished fixed layout for v1. Make the layout a const in `world/layout.rs`. After v1 validates the concept, a layout editor becomes a worthwhile v2 investment. |
| Sound/audio notifications | pixel-agents has optional audio alerts for task completion. Users watching multiple agents might want an audible ping when one completes. | Terminal applications do not have reliable cross-platform audio APIs. Terminal bells (`\x07`) are often disabled or ignored. Adding a proper audio library (rodio, cpal) is a non-trivial dependency that adds 5-10 crates and platform-specific audio subsystem requirements. The binary distribution story gets complicated. | Use the visual speech bubble and status bar color changes as the primary notification channel. These are always visible if the user has the TUI open. |
| Mouse click interaction on agents | btop has full mouse support for clicking metrics panels. Users accustomed to btop will expect to be able to click on an agent to get more info. | Mouse event handling in crossterm is straightforward, but hit-testing on animated sprites with floating coordinates is fiddly. Character positions change per-frame. Mouse support implies click targets, tooltips, hover states — each a UI concern. For a view-only tool, mouse support adds complexity with marginal value. | Keyboard focus cycling (Tab to cycle focused agent, Enter to expand detail in status bar) achieves the same "look at one agent in detail" outcome with far less complexity. |
| Demo/simulation mode with fake agents | Some tools offer a demo mode to show off the UI without real data. Useful for screenshots and demos. | PROJECT.md explicitly rules out simulated agents. The core value is real observability — a demo mode trains users to accept fake data. It also doubles the test surface (real path + demo path must both be maintained). | Use a test fixture: a script that generates a JSONL file with realistic tool_use entries at intervals. This tests real code paths and produces a realistic demo. |
| Multi-monitor or split-window support | Power users running many agents might want the office on a second monitor or in a tmux split. | Multiple rendering targets means the app needs to be aware of display context, window management, and possibly multiplexing. Rust TUI apps are inherently single-terminal. This is the domain of tmux/kitty/iTerm2 — not a single binary. | The TUI should work inside a tmux pane by design (it already will). Users who want multi-monitor put the TUI in a dedicated tmux window and the TUI Just Works. No special support needed. |
| Agent-to-agent communication visualization (message passing lines) | In a multi-agent system, seeing which agent dispatched which sub-agent, or which agents are communicating, would be compelling. | Drawing connection lines between sprites in a ratatui Canvas requires computing valid paths between positions that avoid furniture. The JSONL format does not expose cross-session messaging. The `parentUuid` field only captures spawning, not ongoing communication. Scope is very high for uncertain payoff. | Sub-agent spawning visualization (parent → child visual link at spawn time) captures 80% of the value. The parent-child relationship is recorded in JSONL. Full communication graphs require a monitoring infrastructure Claude Code does not expose. |
| "Real-time everything" — update on every JSONL byte | Polling the JSONL file on every filesystem event and re-rendering immediately maximizes freshness. | Claude Code writes JSONL lines rapidly during tool execution. notify-rs can fire dozens of events per second on active sessions. Processing every event synchronously means the render loop competes with file I/O, causing frame stutter. This is the pathological case from PITFALLS.md. | Debounce file events with notify-debouncer-full (200ms window). The simulation tick advances at 10Hz; agent state is stable between ticks. A 200ms debounce is imperceptible to the user but prevents parse-every-keystroke thrash. |

---

## Feature Dependencies

```
[Terminal Resize Handling]
    └──requires──> [Office Canvas with Dynamic Bounds]
                       └──requires──> [OfficeWorld tile map]

[Activity-Mapped Animations]
    └──requires──> [AgentState FSM]
                       └──requires──> [JSONL Parsing → AgentEvents]
                                          └──requires──> [FileWatcher discovery]

[Walking Animations]
    └──requires──> [Pathfinding (A*)]
                       └──requires──> [OfficeWorld collision grid]
    └──requires──> [AgentState Walking variant]
                       └──requires──> [AgentState FSM]

[Speech Bubbles]
    └──requires──> [Activity-Mapped Animations] (bubbles are triggered by state change)
    └──requires──> [AgentState FSM] (bubble content derived from current state)

[Sub-agent Spawning Visualization]
    └──requires──> [Agent entry animation]
    └──requires──> [JSONL parentUuid tracking]
                       └──requires──> [JSONL Parsing → AgentEvents]

[Status Bar]
    └──enhances──> [Color-coded agent status] (duplicates sprite colors for legibility)
    └──enhances──> [Agent identification] (shows session name/path in text)

[Keyboard hints in status bar]
    └──requires──> [Status Bar]

[Persona variety]
    └──requires──> [SpriteStore with multiple sprite variants]
    └──enhances──> [Agent entry] (character assigned at spawn, stable after)

[Graceful "too small" handling]
    └──requires──> [Terminal Resize Handling]

[Smooth 30fps animation]
    └──requires──> [Decoupled tick/render intervals]
    └──enhances──> [Walking Animations] (walk cycle looks smooth)
    └──enhances──> [Speech Bubbles] (fade transitions visible)
```

### Dependency Notes

- **Walking requires pathfinding requires OfficeWorld**: Build the tile map and collision grid first. Pathfinding tests against it. Walking animation tests against pathfinding. This is the longest critical path and must be Phase 1.
- **Activity animations require JSONL parsing**: Cannot test realistic animations without a working file watcher and parser. Mock AgentEvents are sufficient for Phase 1 animation work; real JSONL integration is Phase 2.
- **Speech bubbles require state transitions**: Bubbles are triggered by state changes, not by states. The FSM transition logic must be working before bubbles make sense.
- **Status bar is independent from sprites**: The status bar can render text-based agent status even before sprites are wired up. Good fallback for Phase 1 while sprite work is in progress.
- **Sub-agent spawning conflicts with simple agent discovery**: Sub-agents require tracking parentUuid across sessions and managing parent-child rendering relationships. This is additive complexity on top of basic session discovery. Keep isolated until core is working.

---

## MVP Definition

### Launch With (v1)

Minimum viable product — validates "is an animated ASCII office useful for monitoring Claude Code agents?"

- [ ] Office tile map renders (walls, floor, desks, furniture) — establishes the visual context before any agents
- [ ] Agent discovery from `~/.claude/projects/` JSONL files — core data pipe; nothing else works without it
- [ ] Agents rendered as 5x5 sprites at their assigned desks — the central visual claim
- [ ] AgentState FSM with Idle / Walking / Working / Waiting states — enables activity differentiation
- [ ] Activity-mapped sprite poses (idle, typing, reading, thinking, waiting) — the core delight; static dots are not enough
- [ ] Walking animation between desk and activity zone — makes the office feel alive; critical for the "game-like" feel
- [ ] Speech bubbles with current tool activity — readable context without leaving the TUI
- [ ] Color-coded status (idle=dim, working=green, waiting=yellow) — legibility at a glance
- [ ] Agent identification label (session ID or project directory) — without this, users can't identify who is who
- [ ] Status bar with agent list and keyboard hints — navigation without a manual; quit key prominently shown
- [ ] Terminal resize handling — non-negotiable for any TUI; must not crash or corrupt on window resize
- [ ] Graceful "too small" terminal handling — displays a legible message, does not corrupt output
- [ ] `q` / `Ctrl+C` quit with clean terminal restoration — table stakes; without this, users won't trust the tool

### Add After Validation (v1.x)

Add once core monitoring concept is confirmed working and users are reporting delight.

- [ ] Persona variety (3-6 character skins assigned by session hash) — visual richness, low risk once sprite system is working
- [ ] Sub-agent spawning visualization (Task tool child characters) — requires parentUuid tracking; add when multi-agent Claude Code usage is common
- [ ] Agent entry/exit animations (fade in on spawn, fade out on session end) — polish that reinforces observability; add after core states are stable
- [ ] tachyonfx transition effects (color fades on state change) — visual polish; add after core is working, requires tachyonfx crate

### Future Consideration (v2+)

Defer until product-market fit established and user feedback justifies.

- [ ] Configurable office layouts (layout editor) — high complexity second product; only justified if users outgrow the fixed layout
- [ ] Keyboard focus cycling to inspect individual agents (Tab + Enter to expand) — interactive enhancement; only justified if users need more detail than speech bubbles provide
- [ ] `--fps` CLI flag for adjustable render rate — useful for low-power machines or high-density agent counts; premature until performance issues reported
- [ ] Multiple office rooms / larger canvas — only needed if users regularly run >12 agents simultaneously

---

## Feature Prioritization Matrix

| Feature | User Value | Implementation Cost | Priority |
|---------|------------|---------------------|----------|
| Office tile map rendering | HIGH | MEDIUM | P1 |
| JSONL agent discovery | HIGH | MEDIUM | P1 |
| 5x5 sprite rendering at desk | HIGH | MEDIUM | P1 |
| AgentState FSM | HIGH | MEDIUM | P1 |
| Activity-mapped sprite poses | HIGH | HIGH | P1 |
| Walking animation + pathfinding | HIGH | HIGH | P1 |
| Speech bubbles | HIGH | MEDIUM | P1 |
| Color-coded status | HIGH | LOW | P1 |
| Agent identification label | HIGH | LOW | P1 |
| Status bar + keyboard hints | HIGH | LOW | P1 |
| `q` quit + clean teardown | HIGH | LOW | P1 |
| Terminal resize handling | HIGH | LOW | P1 |
| Graceful too-small handling | MEDIUM | LOW | P1 |
| Persona variety (3-6 skins) | MEDIUM | LOW | P2 |
| Agent entry/exit animations | MEDIUM | MEDIUM | P2 |
| tachyonfx state transitions | MEDIUM | LOW | P2 |
| Sub-agent spawning visualization | MEDIUM | HIGH | P2 |
| Keyboard focus / agent inspector | LOW | MEDIUM | P3 |
| `--fps` CLI flag | LOW | LOW | P3 |
| Configurable office layout editor | MEDIUM | HIGH | P3 |

**Priority key:**
- P1: Must have for launch
- P2: Should have, add when possible
- P3: Nice to have, future consideration

---

## Competitor Feature Analysis

| Feature | pixel-agents (VS Code) | agent-deck (terminal, Go) | htop/btop++ | Our Approach |
|---------|------------------------|--------------------------|-------------|--------------|
| Activity visualization | Animated characters, pose per tool use | Color-coded status dots (running/waiting/idle/error) | Color-coded bars, no activity concept | Animated 5x5 sprites with per-pose animations; combines pixel-agents' charm with terminal-native rendering |
| Agent identification | Character label + VS Code tab context | Session name + project label | PID + process name | Session ID truncated to project directory name; always visible below sprite |
| Status notifications | Speech bubbles + optional audio | tmux status bar badge | None | Speech bubbles only; no audio (anti-feature for terminal binary) |
| Agent count support | Multiple, one per VS Code terminal | Many (tmux session list), 10+ in grid view | Hundreds (scrollable process list) | Office-sized: 8-12 agents comfortably, degrades gracefully to larger counts via scroll |
| Pathfinding/movement | BFS grid pathfinding per agent | No movement concept | No movement concept | A* pathfinding via `pathfinding` crate; walk to activity zone on state change, return to desk on idle |
| Configurability | Full layout editor (64x64 grid, import/export JSON) | Config.toml for session management | Color theme, column selection | Fixed layout v1; layout editor v2+ |
| Sub-agent support | Task tool sub-agents as linked characters | Session forking with context inheritance | Not applicable | v1.x: parentUuid tracking; child agents appear near parent desk |
| Keyboard navigation | VS Code panel interactions | Full keyboard TUI (vim-style) | Function keys + arrow navigation | `q` quit, `Tab` cycle agents (v1.x), hotkey bar always visible |
| Mouse support | VS Code mouse passthrough | Yes (bubbletea supports mouse) | Yes (btop has full mouse) | v1: none (view-only TUI). v2: Tab+Enter agent focus is sufficient substitute |
| Distribution | VS Code Marketplace (npm package) | GitHub releases (Go binary) | Package manager / apt / brew | `cargo install` single binary; macOS primary, Linux secondary |
| Data source | Claude Code JSONL files (read-only) | tmux session state (active process monitoring) | OS process table (kernel API) | Claude Code JSONL files (read-only); same approach as pixel-agents, proven by reference implementation |

---

## Sources

- [pixel-agents VS Code Marketplace](https://marketplace.visualstudio.com/items?itemName=pablodelucca.pixel-agents) — Full feature list confirmed (HIGH confidence)
- [pixel-agents GitHub](https://github.com/pablodelucca/pixel-agents) — Implementation reference: BFS pathfinding, canvas rendering, character state machine (HIGH confidence)
- [Fast Company: pixel-agents article](https://www.fastcompany.com/91497413/this-charming-pixel-art-game-solves-one-of-ai-codings-most-annoying-ux-problems) — User reception and core value framing (MEDIUM confidence)
- [agent-deck GitHub](https://github.com/asheshgoplani/agent-deck) — Direct terminal-native competitor; smart status detection pattern (HIGH confidence)
- [btop++ HowToGeek review](https://www.howtogeek.com/heres-why-btop-became-my-favorite-linux-terminal-resource-monitor/) — What makes modern monitoring TUIs compelling (MEDIUM confidence)
- [htop features analysis — machaddr substack](https://machaddr.substack.com/p/a-guide-to-linux-process-monitoring) — Comparison of htop/btop table stakes (MEDIUM confidence)
- [TUI Design principles — jensroemer.com](https://jensroemer.com/writing/tui-design/) — Keyboard hint placement, contextual help, quit key as table stakes (MEDIUM confidence)
- [Lazygit 5-year retrospective — jesseduffield.com](https://jesseduffield.com/Lazygit-5-Years-On/) — TUI design philosophy, consistency as differentiator (MEDIUM confidence)
- [Claude Code JSONL DuckDB analysis](https://liambx.com/blog/claude-code-log-analysis-with-duckdb) — JSONL field structure: type, tool_use, parentUuid, sessionId (MEDIUM confidence)
- [btop++ ItsFoss review](https://itsfoss.com/btop-plus-plus/) — Pane toggling, filtering, visual meters as expected modern TUI features (MEDIUM confidence)

---

*Feature research for: Rust TUI ASCII pixel-art agent office visualization*
*Researched: 2026-03-12*
