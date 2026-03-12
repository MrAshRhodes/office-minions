# Project Research Summary

**Project:** vibe-agent-office
**Domain:** Rust TUI — ASCII pixel-art agent office visualization with real-time JSONL monitoring
**Researched:** 2026-03-12
**Confidence:** HIGH

## Executive Summary

This project is a terminal UI application that renders a charming ASCII pixel-art office where animated characters represent live Claude Code agents. Experts building this type of application use ratatui as the canonical Rust TUI framework, pair it with a tokio async runtime for a decoupled tick/render game loop, and drive agent state from Claude Code's JSONL transcript files using notify-rs file watching. The pixel-agents VS Code extension is a proven reference implementation for this exact domain: it validates that BFS pathfinding, JSONL-to-activity-state mapping, and 5x5 sprite animation are the right primitives, and the architecture maps directly to Rust idioms.

The recommended approach is to build in strict dependency order: office tile map and sprite store first (no dependencies), then the event loop skeleton and renderer, then the agent state machine with pathfinding, and finally the file watcher and JSONL parser wired to the live state. This order allows visual verification at every phase before adding data complexity. The core value proposition — animated characters that make abstract agent activity emotionally legible — requires walking animation and activity-mapped sprites to be in v1; without them, the tool is just a colored list, indistinguishable from agent-deck or btop.

The highest risks are all in the file monitoring and rendering infrastructure. Terminal cleanup on panic, render loop CPU pegging, JSONL partial-line race conditions, and Unicode sprite width misalignment are all well-documented gotchas with known fixes, but each one must be addressed in its corresponding phase — they are expensive to retrofit. The architecture research is unambiguous: a single tokio::select! event broker, decoupled 10 Hz tick / 30 Hz render intervals, offset-based JSONL tailing, and a single terminal.draw() closure per frame are non-negotiable foundations.

---

## Key Findings

### Recommended Stack

The core stack is tightly defined and well-validated. Ratatui 0.30 is the unambiguous choice for Rust TUI work — it is the maintained successor to archived tui-rs, its Canvas widget supports the HalfBlock marker type needed for 2x-density sprite rendering, and the 0.30 release introduced modular crates that stabilize the crossterm dependency. Tokio 1.50 (LTS) drives the async event loop. Serde + serde_json handle JSONL deserialization with a StreamDeserializer that avoids loading entire files. notify 8.2 + notify-debouncer-full 0.7 provide FSEvents-backed file watching with 200ms debounce. The pathfinding crate 4.15 supplies A* with a closure-based API that fits grid traversal cleanly.

Supporting libraries are optional additions post-Phase 1: tachyonfx 0.25 for cell-level animation effects, clap 4 for CLI flags, tracing for file-appended debug logging (never stdout in a TUI), and color-eyre for ergonomic terminal cleanup on panic.

**Core technologies:**
- ratatui 0.30: TUI rendering — Canvas + HalfBlock markers for sprite density, immediate-mode diffed rendering
- tokio 1.50: Async runtime — multiplexes tick timer, render timer, keyboard input, and file events via tokio::select!
- serde + serde_json 1.0.149: JSONL deserialization — StreamDeserializer reads transcript files without full-file loads
- notify 8.2 + notify-debouncer-full 0.7: File watching — FSEvents on macOS, inotify on Linux, 200ms debounce prevents parse-on-every-keystroke
- pathfinding 4.15: A*/BFS grid pathfinding — clean closure API; no graph construction required for office grid

### Expected Features

The feature research draws on analysis of pixel-agents (direct inspiration), agent-deck (terminal competitor), htop/btop (TUI benchmark), and lazygit (multi-panel TUI benchmark). Table stakes are the survival floor; the differentiators are the product's entire reason for existing.

**Must have (table stakes):**
- `q` / Ctrl+C quit with clean terminal restoration — trust-destroying omission if missing
- Contextual keyboard shortcut hints in status bar — TUI users do not read manuals
- Color-coded agent status (idle=dim, working=green, waiting=yellow, error=red) — primary signal in all monitoring tools
- Terminal resize handling without crash or corruption — users resize constantly
- Auto-discovery of JSONL files in `~/.claude/projects/` with no required configuration — zero-tolerance for setup friction
- Visible office tile map at startup, even with no agents — empty desks are a meaningful state
- Agent identification labels (session ID or project directory) — without this, multi-agent offices are unreadable
- Status bar footer with agent list and activity legend — fallback when sprites are too small
- Graceful "terminal too small" message at minimum size (~60x20) — no crash, no corruption

**Should have (competitive differentiators):**
- Activity-mapped sprite animations (typing, reading, thinking, waiting poses) — the core delight; static dots are not enough
- Walking animation with A* pathfinding between desk and activity zone — makes the office feel inhabited
- Speech bubbles showing current tool activity in human-readable text (not raw tool names) — context without leaving TUI
- Charming pixel-art office tile map with desks, walls, plants, furniture — transforms process monitoring into something you want open
- Smooth 30fps render — feels like a game, not a system tool
- Persona variety: 3-6 sprite variants assigned by session ID hash — team feeling, not fleet feeling

**Defer (v2+):**
- Configurable office layout editor — a second product inside the first; only justified after v1 validates the concept
- Sub-agent spawning visualization (parentUuid-based child characters) — additive complexity; defer until multi-agent Claude Code usage is common
- Mouse click interaction — view-only is a feature; Tab+Enter keyboard focus is sufficient substitute
- Keyboard focus cycling with expandable agent inspector — only justified if speech bubbles don't provide enough detail
- Audio notifications — cross-platform audio adds 5-10 crates and complicates binary distribution

### Architecture Approach

The architecture is a layered game-loop design with three distinct tiers: an input/event layer that fans multiple async sources into a single AppEvent enum via tokio::select!, a state/logic layer containing AgentRegistry (FSM per agent), OfficeWorld (tile map + collision grid), and CharacterSimulator (pathfinding + animation tick), and a render layer that makes one terminal.draw() call per Render event reading state immutably. This is the same architecture as ratatui's official async-template, validated by the pixel-agents reference implementation.

**Major components:**
1. EventBroker — tokio::select! fan-in of crossterm input, 10 Hz tick interval, 30 Hz render interval, notify file events
2. AgentRegistry — HashMap<SessionId, Agent> with enum-based FSM; owns speech bubble queue; applies AgentEvents from TranscriptParser
3. OfficeWorld — static tile map, desk seat assignments, collision grid for pathfinding; everything else reads from it
4. CharacterSimulator — per-tick advancement of walking paths, animation frame counters; calls pathfinder for new destinations
5. TranscriptParser — offset-based JSONL tail reads; emits typed AgentEvents; never re-reads from byte 0
6. Renderer — single terminal.draw() closure decomposed into OfficeRenderer, CharacterRenderer, BubbleRenderer, StatusBarRenderer

### Critical Pitfalls

1. **Terminal left in raw mode after panic** — Install panic hook via `ratatui::init()` or explicit `set_hook` before writing any other code; use color-eyre for additional cleanup. Must be Phase 1 day-one.
2. **Spin-loop rendering pegs CPU at 100%** — Decouple render tick (30 Hz) from simulation tick (10 Hz) via separate tokio::time::interval timers; never call terminal.draw() inside an event handler. Must be Phase 1.
3. **JSONL partial-line race condition causes parse panics** — Maintain byte offset per watched file; read only complete newline-terminated lines; buffer partial lines for the next cycle; use notify-debouncer-full with 200ms debounce. Phase 3.
4. **Agent discovery misses new sessions / accumulates zombie agents** — Use RecursiveMode::Recursive on ~/.claude/projects/; initial scan at startup; stale-agent timeout (30s no activity → offline, further timeout → remove). Phase 3.
5. **Activity state machine incompleteness from JSONL signal gaps** — Implement two-signal idle detection: turn_duration system record (reliable ~98%) AND a 5-second text-idle timer for text-only turns. Phase 3 + Phase 4.
6. **Unicode block character width misalignment across terminals** — Restrict sprite palette to unambiguous-width characters: full-block U+2588, half-blocks U+2580/U+2584; avoid Braille and emoji; validate against iTerm2, Terminal.app, and Alacritty. Phase 2.
7. **Multiple terminal.draw() calls per frame silently discards layers** — All rendering (background, sprites, bubbles, status bar) must be inside one terminal.draw() closure. Phase 2.

---

## Implications for Roadmap

Based on combined research, the build order is determined by hard data dependencies: OfficeWorld is the foundation everything reads from; the event loop skeleton must be proven before any real data is wired; the FSM and pathfinding must be validated with mock events before JSONL is connected; and JSONL parsing is the final integration layer. This order follows both the ARCHITECTURE.md suggested build order and the FEATURES.md dependency graph.

### Phase 1: Scaffold, Event Loop, and Rendering Foundation

**Rationale:** The event loop architecture (decoupled tick/render, panic hook, terminal cleanup) is the hardest thing to retrofit. It must be correct from day one. OfficeWorld and SpriteStore have no dependencies and must exist before anything can render. This phase proves the visual target — a static office with furniture renders correctly — before any live data.

**Delivers:** Binary that launches, renders a static office tile map with empty desks, runs at 30fps without pegging CPU, and exits cleanly with `q` or Ctrl+C. Verifiable against the rendering pitfalls.

**Addresses features:** Visible office at startup, `q` quit with clean teardown, graceful "too small" handling, terminal resize handling, status bar skeleton with keyboard hints.

**Avoids pitfalls:** Terminal left in raw mode (panic hook Phase 1), spin-loop CPU pegging (decoupled intervals Phase 1), multiple draw() calls (single closure established Phase 1).

**Research flag:** Standard patterns — ratatui async-template is the exact reference; no additional research needed.

### Phase 2: Sprite System, Office Rendering, and Static Agent Display

**Rationale:** Sprites and the office tile map are pure static data — no async plumbing, no file I/O. This phase validates the visual design and Unicode character choices before any complexity is added. Misaligned sprites are expensive to fix after the sprite system is fully integrated.

**Delivers:** Agents rendered as 5x5 sprites at assigned desks with color-coded states, agent identification labels, persona variety via session ID hash, office tile map with walls/desks/furniture, status bar with agent list.

**Addresses features:** 5x5 sprite rendering, color-coded agent status, agent identification labels, persona variety (3-6 skins), charming pixel-art office environment.

**Avoids pitfalls:** Unicode block character width misalignment (validate character set here), multiple terminal.draw() calls per frame (established in Phase 1, enforced here).

**Research flag:** May benefit from a short cross-terminal character-width validation test. Standard sprite rendering patterns are well-documented in ratatui.

### Phase 3: Agent State Machine, Pathfinding, and Walking Animation

**Rationale:** Walking animation is the core differentiator that separates this from a colored list. It requires both the FSM (states: Idle, Walking, Working, Waiting) and pathfinding (A* on OfficeWorld's collision grid) and CharacterSimulator. This phase uses mock AgentEvents — no real JSONL yet — to validate the animation system independently before introducing file I/O complexity.

**Delivers:** Agents that walk between desk and activity zones on state transitions, with 4-frame walk cycle animation at 10 Hz tick rate, speech bubbles triggered by state changes.

**Addresses features:** Activity-mapped animations (typing/reading/thinking/waiting poses), walking animation with pathfinding, speech bubbles with human-readable activity text, smooth 30fps render.

**Avoids pitfalls:** Arc<Mutex> contention (message-passing channels already established), pathfinding CPU spike (cache path on arrival, recompute only on block).

**Research flag:** Standard patterns — pathfinding crate docs and ratatui async-template cover this well. No additional research needed.

### Phase 4: JSONL File Monitoring and Live Agent Integration

**Rationale:** File monitoring is the highest-risk phase due to the JSONL race conditions, agent discovery lifecycle, and activity state machine completeness issues. All the animation infrastructure from Phase 3 must be working first so that JSONL events connect to a stable FSM rather than an evolving one. This is the phase where the product becomes genuinely useful.

**Delivers:** Real-time discovery and monitoring of Claude Code agents from ~/.claude/projects/. New agents appear as new characters spawn. Activity states reflect live JSONL tool_use events. Agents go offline when sessions end. Binary works end-to-end with a real Claude Code session.

**Addresses features:** JSONL agent discovery (auto, no config), agent entry/exit observability, activity-to-animation mapping from real tool_use events.

**Avoids pitfalls:** JSONL partial-line race (byte-offset + debounce from day one of this phase), agent discovery misses new sessions (RecursiveMode::Recursive + initial scan + Create event handling), activity state machine incompleteness (two-signal idle detection: turn_duration + 5s text-idle timer), full JSONL re-scan (offset-based tail reads only).

**Research flag:** Needs deeper research — JSONL schema details (tool_use field names, turn_duration subtype, parentUuid format) should be validated against real Claude Code session files before implementation. The pixel-agents reference implementation is a useful but potentially outdated guide.

### Phase 5: Polish, CLI, and Distribution

**Rationale:** Once the core is validated end-to-end, polish features (tachyonfx transition effects, agent entry/exit animations, `--watch-dir` and `--fps` CLI flags, `cargo install` packaging) complete the product for public distribution.

**Delivers:** Installable binary (`cargo install vibe-agent-office`), polished state transition effects via tachyonfx, agent spawn/despawn animations, `--watch-dir` override flag, `--fps` flag for low-power machines. "Looks done but isn't" checklist from PITFALLS.md fully cleared.

**Addresses features:** tachyonfx state transitions, agent entry/exit animations, `--fps` CLI flag, `--watch-dir` CLI override, distribution quality.

**Avoids pitfalls:** Full "looks done but isn't" checklist (all 9 items verified before release).

**Research flag:** Standard patterns — clap derive macro and cargo publish docs are well-documented. tachyonfx integration needs a brief review of its 0.25 API against ratatui 0.30 for compatibility.

### Phase Ordering Rationale

- **OfficeWorld before everything:** The tile map and collision grid are the foundation. AgentRegistry reads desk positions from it. Pathfinder queries its collision grid. Renderer draws it. Building it first eliminates circular dependencies.
- **Renderer before live data:** Building the render layer against static/mock data catches visual bugs (Unicode width, layer ordering, sprite positioning) cheaply. These are expensive to debug when JSONL parsing is also in flight.
- **FSM + pathfinding before JSONL:** The state machine must be stable before real events are wired to it. JSONL events are hard to control in tests; mock AgentEvents are not.
- **JSONL last:** File monitoring is the most complex integration point (race conditions, discovery lifecycle, schema gaps). Deferring it until all consumers are stable reduces debugging surface.
- **Polish after validation:** tachyonfx and distribution only add value once the core monitoring concept is confirmed working.

### Research Flags

Phases likely needing `/gsd:research-phase` during planning:
- **Phase 4:** JSONL schema validation — the `tool_use` field names, `turn_duration` subtype format, `parentUuid` structure, and `progress` record handling need validation against real Claude Code session files. The pixel-agents reference may not reflect the current Claude Code format.

Phases with standard patterns (skip research-phase):
- **Phase 1:** ratatui async-template is the exact reference implementation; patterns are fully documented.
- **Phase 2:** Ratatui Canvas rendering and sprite const arrays are well-documented; only cross-terminal character testing needed (can be done in-phase).
- **Phase 3:** pathfinding crate docs and FSM patterns are unambiguous; no unknowns.
- **Phase 5:** clap, cargo publish, and tachyonfx are well-documented; minor API verification only.

---

## Confidence Assessment

| Area | Confidence | Notes |
|------|------------|-------|
| Stack | HIGH | All core crates verified via docs.rs with exact versions. ratatui 0.30, tokio 1.50, notify 8.2, pathfinding 4.15, serde_json 1.0.149 all confirmed. clap version from search snippet only (MEDIUM). |
| Features | HIGH | pixel-agents feature set from official marketplace + GitHub (HIGH). TUI table stakes from htop/btop/lazygit analysis (HIGH). Differentiators from comparative analysis (MEDIUM). MVP scope is well-defined. |
| Architecture | HIGH | ratatui official async-template is the direct reference. Patterns (decoupled tick/render, single draw closure, offset-based JSONL tail) are verified from official docs and pixel-agents DeepWiki. |
| Pitfalls | HIGH (ratatui) / MEDIUM (JSONL) | ratatui pitfalls sourced from official ratatui docs and multiple GitHub issues. JSONL race conditions sourced from pixel-agents DeepWiki and community discussions — valid but less formally documented. |

**Overall confidence:** HIGH

### Gaps to Address

- **JSONL schema field names:** The exact `tool_use` field names used by current Claude Code (particularly for tools like computer, bash, write_file) need validation against a real session file before Phase 4 implementation. The pixel-agents reference uses field names that may have changed.
- **parentUuid format and reliability:** Sub-agent spawning detection (Phase 5 or v1.x) depends on the parentUuid field being present and consistently populated. This was documented in the JSONL DuckDB analysis source but not formally verified.
- **notify-debouncer-full async bridge:** The exact tokio bridge pattern for notify-debouncer-full (which uses its own channel type) needs to be validated during Phase 4 implementation. The ARCHITECTURE.md shows the std::sync::mpsc bridge pattern; debouncer-full has a slightly different API.
- **Terminal emulator character width variance:** Braille and Octant markers from ratatui's Canvas API may render at unpredictable widths. Final sprite character choices (full-block + half-blocks only) should be tested against all three target terminals (iTerm2, Terminal.app, Alacritty) during Phase 2 before the full sprite set is defined.

---

## Sources

### Primary (HIGH confidence)

- https://docs.rs/ratatui/latest/ratatui/ — ratatui 0.30.0 API, Canvas widget, HalfBlock markers
- https://ratatui.rs/highlights/v030/ — 0.30.0 feature set and breaking changes
- https://ratatui.rs/concepts/rendering/ — Immediate-mode rendering, blocking pitfalls, single draw closure
- https://ratatui.rs/tutorials/counter-async-app/ — tokio::select! fan-in, decoupled tick/render pattern
- https://ratatui.github.io/async-template/ — Reference async app structure (used as canonical architecture reference)
- https://ratatui.rs/recipes/apps/panic-hooks/ — Panic hook installation
- https://docs.rs/notify/latest/notify/ — notify 8.2.0, FSEvents/inotify backends
- https://docs.rs/notify-debouncer-full/latest/notify_debouncer_full/ — debounce integration
- https://docs.rs/pathfinding/latest/pathfinding/ — pathfinding 4.15.0, A* API
- https://docs.rs/tokio/latest/tokio/ — tokio 1.50.0 LTS
- https://marketplace.visualstudio.com/items?itemName=pablodelucca.pixel-agents — pixel-agents full feature list
- https://github.com/pablodelucca/pixel-agents — pixel-agents implementation reference (BFS, JSONL parsing, state machine)
- https://deepwiki.com/pablodelucca/pixel-agents — pixel-agents architecture: fileWatcher, transcriptParser, officeState
- https://github.com/asheshgoplani/agent-deck — Direct terminal-native competitor reference

### Secondary (MEDIUM confidence)

- https://github.com/ratatui/ratatui/issues/1338 — CPU usage at 60fps static (spin-loop pitfall documented)
- https://github.com/ratatui/ratatui/issues/1271 — Unicode width misalignment
- https://liambx.com/blog/claude-code-log-analysis-with-duckdb — JSONL field structure: type, tool_use, parentUuid, sessionId
- https://databunny.medium.com/inside-claude-code-the-session-file-format-and-how-to-inspect-it-b9998e66d56b — Claude Code session file format
- https://hoverbear.org/blog/rust-state-machine-pattern/ — Enum FSM design patterns in Rust
- https://gafferongames.com/post/fix_your_timestep/ — Canonical game loop reference (decoupled tick/render)
- https://www.fastcompany.com/91497413/this-charming-pixel-art-game-solves-one-of-ai-codings-most-annoying-ux-problems — pixel-agents user reception

### Tertiary (LOW confidence)

- https://crates.io search snippet — clap 4.5.60 version (JS-gated, version from search snippet; pin to `4` in Cargo.toml to be safe)

---

*Research completed: 2026-03-12*
*Ready for roadmap: yes*
