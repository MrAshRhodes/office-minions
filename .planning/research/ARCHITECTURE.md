# Architecture Research

**Domain:** Rust TUI application — game-loop rendering, ASCII animation, pathfinding, real-time file monitoring
**Researched:** 2026-03-12
**Confidence:** HIGH (ratatui patterns), MEDIUM (file watcher integration), HIGH (pathfinding), HIGH (state machines)

## Standard Architecture

### System Overview

```
┌──────────────────────────────────────────────────────────────────────┐
│                         INPUT / EVENT LAYER                           │
├──────────────────────────────────────────────────────────────────────┤
│  ┌──────────────────┐  ┌──────────────────┐  ┌──────────────────┐    │
│  │  Crossterm Input  │  │  Tick Interval   │  │  File Watcher    │    │
│  │  (keyboard/mouse) │  │  (game logic Hz) │  │  (notify-rs)     │    │
│  └────────┬─────────┘  └────────┬─────────┘  └────────┬─────────┘    │
│           │                     │                      │              │
│           └─────────────────────┴──────────────────────┘              │
│                                 │ tokio::select!                       │
│                    ┌────────────▼────────────┐                        │
│                    │     AppEvent enum        │                        │
│                    │  Key | Tick | Render |   │                        │
│                    │  FileChanged(path)       │                        │
│                    └────────────┬────────────┘                        │
│                                 │ tokio::sync::mpsc                    │
├─────────────────────────────────┼────────────────────────────────────┤
│                          STATE / LOGIC LAYER                          │
├─────────────────────────────────┼────────────────────────────────────┤
│                    ┌────────────▼────────────┐                        │
│                    │         App             │                        │
│                    │  update(event) → Cmd    │                        │
│                    └─────────┬───────────────┘                        │
│                              │                                        │
│  ┌───────────────────────────┼──────────────────────────────┐        │
│  │            ┌──────────────┴──────────────┐               │        │
│  │            │                             │               │        │
│  │  ┌─────────▼──────────┐  ┌──────────────▼────────────┐  │        │
│  │  │  AgentRegistry     │  │  OfficeWorld              │  │        │
│  │  │  - parse JSONL     │  │  - tile map               │  │        │
│  │  │  - AgentState fsm  │  │  - desk/furniture layout  │  │        │
│  │  │  - speech bubbles  │  │  - collision grid         │  │        │
│  │  └─────────┬──────────┘  └──────────────┬────────────┘  │        │
│  │            │                             │               │        │
│  │  ┌─────────▼──────────────────────────────────────────┐  │        │
│  │  │  CharacterSimulator                                 │  │        │
│  │  │  - pathfinding (A* via pathfinding crate)          │  │        │
│  │  │  - walk animation ticks                            │  │        │
│  │  │  - activity animation state per agent              │  │        │
│  │  └─────────────────────────────────────────────────────┘  │        │
│  └───────────────────────────────────────────────────────────┘        │
├──────────────────────────────────────────────────────────────────────┤
│                         RENDER LAYER                                  │
├──────────────────────────────────────────────────────────────────────┤
│  ┌──────────────────────────────────────────────────────────────┐    │
│  │  Renderer (ratatui Terminal::draw)                            │    │
│  │   ├── OfficeRenderer    — tile map + furniture Unicode chars  │    │
│  │   ├── CharacterRenderer — 5x5 sprite overlays                 │    │
│  │   ├── BubbleRenderer    — speech bubble overlays              │    │
│  │   └── StatusBarRenderer — agent list + activity legend        │    │
│  └──────────────────────────────────────────────────────────────┘    │
└──────────────────────────────────────────────────────────────────────┘
```

### Component Responsibilities

| Component | Responsibility | Typical Implementation |
|-----------|----------------|------------------------|
| EventBroker | Fan-in multiple async sources into a single AppEvent stream | `tokio::select!` loop over crossterm EventStream, tick interval, render interval, notify-rs rx |
| FileWatcher | Discover and tail Claude Code JSONL files under `~/.claude/projects/` | `notify::recommended_watcher` + `tokio::sync::mpsc` Sender; tail new bytes on modify events |
| TranscriptParser | Parse JSONL lines into typed AgentEvents (tool_use, tool_result, turn_duration) | Serde JSON, newline-scan of file offset since last read |
| AgentRegistry | Map session IDs to AgentState; manage add/remove agents; own speech bubble queue | `HashMap<SessionId, Agent>` with FSM transitions driven by AgentEvents |
| AgentState FSM | Track each agent's current activity (Idle, Walking, Typing, Reading, Thinking, Waiting) | Rust enum + match-based transitions, carries per-state data |
| OfficeWorld | Static tile map and desk seat assignments; collision mask for pathfinding | Fixed 2D array of TileKind; seat → agent assignments |
| CharacterSimulator | Per-agent movement tick: advance along path, update animation frame | Called on every Tick event; calls pathfinding when agent needs new destination |
| Pathfinder | A* on the office collision grid | `pathfinding::directed::astar` with Manhattan heuristic |
| Renderer | Immediate-mode draw of entire scene each Render event | `terminal.draw(|f| { ... })` decomposed into sub-renderers |
| SpriteStore | Lookup table of 5x5 Unicode block art per (ActivityState, AnimationFrame) | Const arrays; no heap allocation at draw time |

## Recommended Project Structure

```
src/
├── main.rs                  # Entry point: tokio runtime, terminal setup, run loop
├── app.rs                   # App struct, update() dispatcher, Cmd enum
├── events/
│   ├── mod.rs               # AppEvent enum definition
│   ├── broker.rs            # tokio::select! fan-in of all event sources
│   └── types.rs             # Key, Mouse, Resize re-exports
├── watcher/
│   ├── mod.rs               # FileWatcher: discover + watch JSONL files
│   └── parser.rs            # TranscriptParser: JSONL → AgentEvent
├── agents/
│   ├── mod.rs               # AgentRegistry: HashMap<SessionId, Agent>
│   ├── agent.rs             # Agent struct + AgentState FSM
│   ├── state.rs             # AgentState enum (Idle, Walking, Typing, etc.)
│   └── bubble.rs            # SpeechBubble: text + display timer
├── world/
│   ├── mod.rs               # OfficeWorld: tile map, desk assignments
│   ├── tiles.rs             # TileKind enum + Unicode character mapping
│   ├── layout.rs            # Hard-coded office layout constants
│   └── pathfinding.rs       # A* wrapper over pathfinding crate
├── simulation/
│   └── mod.rs               # CharacterSimulator: advance movement + animation per tick
├── render/
│   ├── mod.rs               # Renderer: terminal.draw orchestration
│   ├── office.rs            # OfficeRenderer: tile map pass
│   ├── characters.rs        # CharacterRenderer: sprite overlay pass
│   ├── bubbles.rs           # BubbleRenderer: speech bubble overlay
│   └── status_bar.rs        # StatusBarRenderer: agent list footer
└── sprites/
    └── mod.rs               # SpriteStore: const 5x5 arrays per state+frame
```

### Structure Rationale

- **events/**: Isolates all async plumbing. Nothing else in the codebase needs to know about tokio::select!, crossterm EventStream, or interval timers.
- **watcher/**: Claude JSONL discovery and parsing are decoupled from agent state. Parser emits typed events; watcher handles file system mechanics.
- **agents/**: Everything about what an agent *is* (state, bubbles). Registry is the only owner of Agent values.
- **world/**: Static data about the environment. Pathfinding lives here because it requires the collision grid.
- **simulation/**: Orchestrates change over time. Called on Tick, reads from agents + world, writes new positions/frames back.
- **render/**: Pure read-only pass over state. Sub-renderers each own one visual concern.
- **sprites/**: Zero-cost const data; compiled in. No file I/O or heap at runtime.

## Architectural Patterns

### Pattern 1: Decoupled Tick / Render Intervals

**What:** Separate `tokio::time::interval` timers for game-logic ticks (e.g., 10 Hz) and render frames (e.g., 30 Hz) flow as distinct `AppEvent::Tick` and `AppEvent::Render` variants through the same channel.

**When to use:** Whenever animation must be smooth but logic updates are cheaper. Avoids re-running pathfinding or JSONL parsing every frame.

**Trade-offs:** Render rate can exceed tick rate, which is fine — renders are pure reads. Tick rate controls animation speed; lower tick rates reduce CPU at the cost of animation smoothness.

**Example:**
```rust
// In EventBroker
tokio::select! {
    _ = tick_interval.tick() => tx.send(AppEvent::Tick).await?,
    _ = render_interval.tick() => tx.send(AppEvent::Render).await?,
    maybe_ev = crossterm_stream.next() => {
        if let Some(Ok(ev)) = maybe_ev {
            tx.send(AppEvent::Key(ev)).await?;
        }
    },
    Some(file_ev) = file_rx.recv() => {
        tx.send(AppEvent::FileChanged(file_ev.paths)).await?;
    },
}
```

### Pattern 2: Enum-Based Agent State Machine

**What:** `AgentState` is a Rust enum with per-state payload. Transitions are explicit `match` arms that produce the next state from an input event. All invalid transitions are unreachable at the transition site.

**When to use:** Any entity whose behavior depends on its current mode and transitions predictably. Walking agents are a textbook case: Idle → Walking(path, step) → Idle, with Typing/Reading/Thinking as parallel overlays driven by JSONL events.

**Trade-offs:** Flat enum transitions scale well for <10 states. If state count grows beyond ~15, consider a crate like `statig` for hierarchical state machines. For this project, plain enum is sufficient.

**Example:**
```rust
pub enum AgentState {
    Idle { desk: DeskId, idle_frame: u8 },
    Walking { path: Vec<(u16, u16)>, step: usize, anim_frame: u8 },
    Working { activity: WorkActivity, anim_frame: u8 },
    Waiting { reason: WaitReason },
}

impl Agent {
    pub fn on_tick(&mut self) {
        self.state = match std::mem::take(&mut self.state) {
            AgentState::Walking { mut path, mut step, .. } => {
                step += 1;
                if step >= path.len() { AgentState::Idle { desk: self.home_desk, idle_frame: 0 } }
                else { AgentState::Walking { path, step, anim_frame: (step % 4) as u8 } }
            }
            other => other,
        };
    }
}
```

### Pattern 3: Immediate-Mode Rendering with SpriteStore Lookups

**What:** Each `Render` event calls `terminal.draw(|frame| { ... })` which reconstructs the entire scene. Renderers read state immutably. Sprites are looked up from const arrays — no allocation.

**When to use:** Always in ratatui. Immediate mode eliminates stale widget state bugs. With double-buffering built into ratatui, only changed cells are written to the terminal.

**Trade-offs:** Every Render pass touches all agents even if nothing changed. For ~20 agents on a ~120x40 canvas this is negligible. If the office grows to hundreds of agents, consider dirty-rect tracking — but not for v1.

**Example:**
```rust
terminal.draw(|frame| {
    let area = frame.area();
    render_office(frame, area, &world);
    for agent in registry.agents() {
        render_character(frame, area, agent, &sprites);
        if let Some(bubble) = agent.active_bubble() {
            render_bubble(frame, area, bubble);
        }
    }
    render_status_bar(frame, area, registry);
})?;
```

### Pattern 4: File Watcher → Channel → Parser Pipeline

**What:** `notify::recommended_watcher` runs in a blocking OS thread and sends raw `notify::Event` values to a `std::sync::mpsc::Sender` (notify-rs's native channel type). A thin bridge task converts these into async `tokio::sync::mpsc` messages that feed the EventBroker.

**When to use:** Mandatory for JSONL transcript monitoring. File system events are synchronous OS callbacks — they must be bridged into the async world via a channel.

**Trade-offs:** notify-rs fires on *any* write to a watched file, including partial flushes. The parser must maintain a byte offset per file and only parse complete newline-terminated lines. Debouncing (notify's `debouncer-full` feature) prevents redundant events on rapid writes.

**Example:**
```rust
let (std_tx, std_rx) = std::sync::mpsc::channel();
let mut watcher = notify::recommended_watcher(std_tx)?;
watcher.watch(&transcripts_dir, RecursiveMode::Recursive)?;

// Bridge into tokio
tokio::spawn(async move {
    loop {
        let ev = tokio::task::spawn_blocking({
            let rx = std_rx.clone();
            move || rx.recv()
        }).await??;
        async_tx.send(AppEvent::FileChanged(ev.paths)).await?;
    }
});
```

## Data Flow

### Primary Loop: Tick-Driven Simulation

```
tokio::time::interval (10 Hz)
    │
    ▼ AppEvent::Tick
App::update(Tick)
    │
    ├── CharacterSimulator::tick_all(&mut agents, &world)
    │       ├── advance walk path for each Walking agent
    │       ├── call pathfinder if agent needs new destination
    │       └── increment animation frame counters
    │
    └── AgentRegistry::tick_bubbles()
            └── decrement bubble display timers, expire old ones
```

### Primary Loop: File-Driven Agent Updates

```
OS filesystem event (Claude Code writes JSONL line)
    │
    ▼ notify::Event → std::mpsc → tokio::mpsc
AppEvent::FileChanged(path)
    │
    ▼ App::update(FileChanged)
TranscriptParser::parse_new_lines(path)
    │ returns Vec<AgentEvent>
    ▼
AgentRegistry::apply_events(events)
    │
    ├── tool_use line → agent.set_activity(Typing/Reading/etc)
    ├── tool_result line → agent.clear_activity()
    ├── turn_duration line → agent.set_idle()
    └── new session discovered → AgentRegistry::add_agent(session_id)
```

### Primary Loop: Render Pass

```
tokio::time::interval (30 Hz)
    │
    ▼ AppEvent::Render
terminal.draw(|frame| {
    │
    ├── OfficeRenderer::draw(frame, &world)           -- tile layer
    ├── CharacterRenderer::draw(frame, &agents, &sprites) -- sprite layer
    ├── BubbleRenderer::draw(frame, &agents)           -- overlay layer
    └── StatusBarRenderer::draw(frame, &agents)        -- HUD layer
})
```

### Key Data Flows

1. **JSONL → Agent State:** File watcher detects file modification → parser reads new bytes → AgentEvent emitted → AgentRegistry transitions agent FSM → next Render reflects new animation state.
2. **Tick → Position:** Each Tick, CharacterSimulator advances each Walking agent one step along its A* path. Animation frame cycles 0-3 matching walk cycle.
3. **Agent arrival → pathfinder request:** When an agent reaches its destination (Idle), CharacterSimulator may assign a new destination (e.g., wander to another desk) and invoke pathfinding to compute the new path.
4. **Terminal resize → re-layout:** On AppEvent::Resize, the App recalculates the drawable office area and resets any out-of-bounds agents to their home desks.

## Scaling Considerations

This is a single-user desktop utility. Scaling to "more users" is not a concern. Scaling means: more concurrent agents, larger office canvas.

| Scale | Architecture Adjustments |
|-------|--------------------------|
| 1-5 agents | Current architecture is sufficient, no optimizations needed |
| 6-20 agents | Watch for pathfinding calls per tick. Cache paths; don't recompute unless blocked. Still fine. |
| 20+ agents | Amortize pathfinding across ticks (one agent per tick, not all). Consider hierarchical pathfinding crate. Likely unnecessary for realistic Claude Code usage. |

### Scaling Priorities

1. **First bottleneck:** Pathfinding per tick. Fix: compute path once on arrival, cache until destination changes. Only recompute if blocked.
2. **Second bottleneck:** Render overdraw. Fix: ratatui's double-buffering handles this automatically — only changed cells reach the terminal.

## Anti-Patterns

### Anti-Pattern 1: Blocking in the Async Event Loop

**What people do:** Call `std::fs::read` or `notify::recommended_watcher` with a blocking receiver directly inside a `tokio::spawn` task.

**Why it's wrong:** Blocks the tokio thread pool. The render interval stops firing, causing visible frame stalls when JSONL files are written.

**Do this instead:** Use `tokio::task::spawn_blocking` for the std mpsc receive call, or use the `async-watcher` crate that provides a native tokio-compatible file watcher.

### Anti-Pattern 2: Rendering on Every Tick

**What people do:** Call `terminal.draw()` inside the Tick handler (conflating simulation update with display update).

**Why it's wrong:** Wastes CPU — ratatui must diff the entire buffer even when nothing visible changed. Also couples simulation rate to display rate.

**Do this instead:** Handle `AppEvent::Tick` for state mutation only. Handle `AppEvent::Render` for terminal.draw(). Run them at independent rates (10 Hz tick, 30 Hz render is a good starting point).

### Anti-Pattern 3: Parsing JSONL on Every File Notify Event

**What people do:** Re-read the entire JSONL file from byte 0 each time notify fires.

**Why it's wrong:** Claude Code transcripts grow unboundedly during a session. Re-reading the whole file on every write event becomes O(n) per event.

**Do this instead:** Maintain a `HashMap<PathBuf, u64>` of file → last read byte offset. On a file modify event, open the file, seek to the stored offset, read only the new bytes, advance the offset. This is O(new lines), not O(total lines).

### Anti-Pattern 4: Storing Sprites as Runtime-Allocated Strings

**What people do:** Build 5x5 sprite frames as `String` or `Vec<Vec<char>>` values computed at startup.

**Why it's wrong:** Every render frame triggers allocations during the draw closure, which runs at 30 Hz. Allocator pressure shows up as jitter on slower hardware.

**Do this instead:** Represent each sprite as a `[[&'static str; 5]; N_FRAMES]` const, where each row is a static string slice. Zero allocation at render time.

## Integration Points

### External Services

| Service | Integration Pattern | Notes |
|---------|---------------------|-------|
| Claude Code JSONL files | File watching (notify-rs) + offset-based tail reads | Files live at `~/.claude/projects/<project-hash>/<session-id>.jsonl`. New sessions appear as new files; use `RecursiveMode::Recursive` on the projects dir. |
| Terminal emulator | Crossterm backend (ratatui default) | Crossterm handles raw mode, alternate screen, Unicode output. Works on iTerm2, Terminal.app, Alacritty, kitty. |

### Internal Boundaries

| Boundary | Communication | Notes |
|----------|---------------|-------|
| EventBroker → App | `tokio::sync::mpsc::Receiver<AppEvent>` | One-way. App owns the receive end; broker owns the send end. |
| FileWatcher → EventBroker | `std::sync::mpsc` bridged to tokio | notify-rs callback is sync; bridge with `spawn_blocking` or `async-watcher`. |
| App → AgentRegistry | Direct method calls (same thread/task) | No channels needed — all state lives in App. App calls `registry.apply_events()` and `registry.tick()`. |
| App → CharacterSimulator | Direct function calls | Simulator is stateless; takes `&mut agents` + `&world`. |
| App → Renderer | Pass `&AppState` into `terminal.draw()` closure | Read-only borrow; renderer never mutates state. |
| AgentRegistry → Pathfinder | Direct call: `pathfinder.find_path(start, goal, &world.collision_grid)` | Pathfinder is pure; no side effects. |

## Suggested Build Order

Dependencies determine order:

1. **OfficeWorld + TileMap** — No dependencies. Static data. Everything else reads from it.
2. **SpriteStore** — No dependencies. Static const data.
3. **Renderer skeleton** — Depends on OfficeWorld + SpriteStore. Build rendering early to verify the visual target before wiring live data.
4. **EventBroker + App loop** — Core event plumbing. Tick + Render intervals only (no file watcher yet). Proves game loop works.
5. **AgentState FSM + CharacterSimulator + Pathfinder** — Depends on OfficeWorld. Add walking agents driven by hardcoded events to verify animation and movement.
6. **FileWatcher + TranscriptParser** — Depends on AgentState. Wire real JSONL → AgentEvents. Verify transcript parsing with actual Claude Code sessions.
7. **AgentRegistry full integration** — Connect file watcher output to FSM transitions. Full end-to-end path.
8. **Speech bubbles + StatusBar** — Polish layer. Add after core monitoring is working.

## Sources

- [Ratatui Concepts: Rendering](https://ratatui.rs/concepts/rendering/) — Immediate-mode rendering pipeline
- [Ratatui: Async Event Stream](https://ratatui.rs/tutorials/counter-async-app/async-event-stream/) — tokio::select! event fan-in pattern
- [Ratatui: Full Async Events](https://ratatui.rs/tutorials/counter-async-app/full-async-events/) — Decoupled tick/render intervals
- [Ratatui: The Elm Architecture](https://ratatui.rs/concepts/application-patterns/the-elm-architecture/) — Model/Update/View pattern
- [Ratatui: Component Architecture](https://ratatui.rs/concepts/application-patterns/component-architecture/) — Component trait, Action enum
- [Ratatui async-template structure](https://ratatui.github.io/async-template/02-structure.html) — Reference async app layout
- [pathfinding crate docs](https://docs.rs/pathfinding/latest/pathfinding/) — A*, BFS, Grid API
- [notify-rs docs](https://docs.rs/notify/latest/notify/) — recommended_watcher, channel integration
- [pixel-agents DeepWiki](https://deepwiki.com/pablodelucca/pixel-agents) — Reference implementation: fileWatcher.ts, transcriptParser.ts, officeState.ts architecture
- [Pretty State Machine Patterns in Rust](https://hoverbear.org/blog/rust-state-machine-pattern/) — Enum FSM design
- [Building a 2048 Game in Rust with Ratatui](https://www.thomasdeconinck.fr/blog/2026-03-04-building-2048-game-rust-tui) — Game loop in ratatui

---
*Architecture research for: Rust TUI agent office visualization*
*Researched: 2026-03-12*
