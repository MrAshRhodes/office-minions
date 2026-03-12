# Stack Research

**Domain:** Rust TUI — ASCII pixel-art agent visualization with file monitoring and pathfinding
**Researched:** 2026-03-12
**Confidence:** HIGH (core stack verified via docs.rs; supporting libraries verified via official docs and crates.io)

---

## Recommended Stack

### Core Technologies

| Technology | Version | Purpose | Why Recommended |
|------------|---------|---------|-----------------|
| ratatui | 0.30.0 | TUI rendering framework | The definitive Rust TUI library. Active community, 0.30.0 introduces modular crates (ratatui-core, ratatui-crossterm) for stability. Direct successor to archived tui-rs. Canvas widget supports Braille/HalfBlock/Octant/Sextant marker types for pixel-art-density rendering. |
| crossterm | 0.29.x | Terminal backend (bundled with ratatui) | Default ratatui backend. Cross-platform (macOS, Linux, Windows). Handles raw mode, ANSI escape sequences, Unicode. Ships as `ratatui-crossterm` in ratatui 0.30. No configuration required — just enable the default feature. |
| tokio | 1.50.0 | Async runtime | Enables the tick/render/event tripartite loop that animated TUI apps require. Ratatui's official async template is built on tokio. LTS release (1.47.x supported until Sept 2026). Use `tokio::select!` to multiplex timer ticks, render ticks, file events, and keyboard input. |
| serde + serde_json | 1.0.149 | JSONL deserialization | Industry standard for JSON in Rust. `serde_json::StreamDeserializer` handles newline-delimited JSON without loading the whole file. `#[derive(Deserialize)]` maps Claude Code transcript entries to typed Rust structs with zero boilerplate. |
| notify + notify-debouncer-full | 8.2.0 / 0.7.0 | Filesystem event watching | Cross-platform file watching. `notify` uses FSEvents on macOS (kqueue fallback), inotify on Linux — the right native backend per platform. `notify-debouncer-full` deduplicates rapid write events and stitches rename events, which matters for JSONL append patterns. Used by alacritty, zed, rust-analyzer, and deno. |
| pathfinding | 4.15.0 | A* grid pathfinding for agent movement | The canonical Rust pathfinding crate. Provides `astar()`, `bfs()`, and `dijkstra()` with a clean callback-based API — no graph construction required. MSRV 1.77.2. BFS is sufficient for grid pathfinding in an office layout; fall back to A* if obstacles justify heuristics. |

### Supporting Libraries

| Library | Version | Purpose | When to Use |
|---------|---------|---------|-------------|
| tachyonfx | 0.25.0 | Cell-level animation effects for ratatui | Use for polish effects: fade-in on agent spawn, color transitions on state change (idle → working → waiting). Operates post-render on terminal cells. Optional — add in Phase 2+ after core rendering works. 50+ composable effects. |
| clap | 4.5.60 | CLI argument parsing | Use for `--help`, optional `--watch-dir` override, and `--fps` flags. The derive macro pattern keeps boilerplate minimal. Required to meet `cargo install` distribution quality. |
| tracing | 0.1.44 | Structured application logging | Use `tracing` + `tracing-subscriber` with a file appender (not stdout — stdout is the TUI). Essential for debugging file watch events and pathfinding state without corrupting the TUI display. |
| color-eyre | 0.6.x | Ergonomic error reporting | Ratatui's async-template uses this. Provides context-rich error chains and terminal cleanup on panic. Use in `main.rs` to ensure raw mode is restored on crash. |
| serde-jsonlines | 0.5.x | Typed JSONL reader (alternative) | Use if the streaming `serde_json::StreamDeserializer` approach becomes complex. Provides a `JsonLinesReader` that handles line buffering internally. Also has async tokio variant. Optional — `serde_json` alone is sufficient for the tail-file pattern. |

### Development Tools

| Tool | Purpose | Notes |
|------|---------|-------|
| cargo-watch | Hot reloading during development | `cargo install cargo-watch`, then `cargo watch -x run`. Essential for iterating on animations and layout. |
| rust-analyzer | IDE support | Standard Rust LSP. ratatui's type system is complex; rust-analyzer's inline type hints are practically required. |
| cargo-flamegraph | CPU profiling | Animation loops at 30fps + file watching can spike CPU. Profile before optimizing render logic. |

---

## Installation

```toml
# Cargo.toml

[dependencies]
ratatui = "0.30"
tokio = { version = "1", features = ["full"] }
crossterm = "0.29"   # transitively pulled by ratatui; pin if you use crossterm APIs directly
serde = { version = "1", features = ["derive"] }
serde_json = "1"
notify = "8"
notify-debouncer-full = "0.7"
pathfinding = "4"
clap = { version = "4", features = ["derive"] }
tracing = "0.1"
tracing-subscriber = { version = "0.3", features = ["env-filter"] }
color-eyre = "0.6"

# Optional — add after Phase 1
tachyonfx = "0.25"
```

```bash
# Verify toolchain
rustup update stable
rustc --version   # should be >= 1.85 (notify MSRV)

# Dev tooling
cargo install cargo-watch
```

---

## Alternatives Considered

| Recommended | Alternative | When to Use Alternative |
|-------------|-------------|-------------------------|
| ratatui 0.30 | cursive | If you need pre-built dialog/input widgets and don't need animation. cursive is event-loop-based (blocking) which makes animation awkward. Not suitable here. |
| ratatui 0.30 | tui-rs | Never — tui-rs is archived and unmaintained. ratatui is its direct successor. |
| ratatui Canvas + custom sprites | ratatui-image | If you need to render actual PNG/JPEG images in terminals (kitty/iTerm2 image protocol). For Unicode block sprites, Canvas is the right choice. |
| tokio | async-std | tokio is the de facto standard; ratatui's official async-template, notify, and tracing all assume tokio. No reason to use async-std here. |
| notify (native events) | polling watcher | notify's polling backend is a fallback for environments without OS event support. Not needed on macOS or Linux. Use `RecommendedWatcher` which auto-selects FSEvents/inotify. |
| pathfinding::astar / bfs | Writing your own BFS | The `pathfinding` crate's interface (successor function as closure) fits grid traversal naturally. No benefit to implementing BFS from scratch. |
| serde_json StreamDeserializer | json_lines crate | serde_json is already in the dependency tree. StreamDeserializer handles JSONL by iterating over `\n`-terminated JSON values. Only reach for `json_lines` if you need the extra API ergonomics. |

---

## What NOT to Use

| Avoid | Why | Use Instead |
|-------|-----|-------------|
| tui-rs | Archived by original author in 2023. No security fixes, no new Rust edition support, accumulates incompatibilities. | ratatui 0.30 |
| termion backend | Linux/macOS only, no Windows. Ratatui 0.30 ships it as a separate crate but the ecosystem (notify, crossterm events) assumes crossterm. Mixing backends fragments event handling. | crossterm (default ratatui backend) |
| println! / eprintln! for debug output | Will corrupt the TUI display when the terminal is in raw mode. Output lands inside the rendered buffer. | tracing with file appender |
| bevy_ratatui (Bevy ECS + ratatui) | Experimental, adds entire game engine dependency for ECS which is unnecessary at this scale. The office has ~10 agents max. | Plain Rust structs + Vec for agents; ECS is overkill |
| tuirealm / tui-realm framework | Adds an opinionated component framework on top of ratatui. The abstraction cost is not worth it for a single-screen, view-only app. Direct ratatui usage is simpler and easier to animate. | Raw ratatui with a manual Component trait |
| rayon (data parallelism) | Pathfinding and sprite updates are sequential and fast (microseconds). rayon adds complexity with no benefit for ~10 agents doing A* on a small grid. | Single-threaded game loop with tokio for I/O concurrency |

---

## Stack Patterns by Variant

**For the core animation loop:**
- Use a `tokio::time::interval` at 30fps for render ticks and a separate interval at 10fps for world-state ticks
- The render loop calls `terminal.draw()`, the tick loop advances agent positions and animation frames
- Keyboard/stdin events come in via `crossterm::event::EventStream` polled with `tokio::select!`

**For file monitoring:**
- Use `notify-debouncer-full::new_debouncer` with a 200ms debounce window
- Send events over a `tokio::sync::mpsc` channel into the main app loop
- Only re-parse JSONL on `EventKind::Modify(ModifyKind::Data(_))` events — skip create/delete noise on agent discovery scan

**For agent discovery:**
- Scan `~/.claude/projects/*/` on startup for `.jsonl` files
- Watch the `~/.claude/projects/` directory with notify for new directories/files
- Match session IDs in filenames to running agents

**For sprite rendering:**
- Define 5x5 sprites as `[[&str; 5]; 5]` constant arrays — one per animation frame per state
- Render into ratatui `Canvas` using the `HalfBlock` marker for 2x vertical resolution (effectively 5x10 effective pixels per sprite)
- Use `Color::Rgb(r, g, b)` for per-pixel coloring via `canvas.paint()`

---

## Version Compatibility

| Package | Compatible With | Notes |
|---------|-----------------|-------|
| ratatui 0.30 | crossterm 0.29 | ratatui 0.30 ships crossterm 0.29 as `ratatui-crossterm`. Pin crossterm to 0.29 if you use crossterm APIs directly to avoid version conflicts. |
| notify 8.2 | tokio 1.x | notify-debouncer-full uses tokio's `mpsc` channel. Feature-flag: `notify = { version = "8", features = ["macos_fsevent"] }` for explicit FSEvents on macOS. |
| tokio 1.50 | tracing 0.1.44 | tokio-tracing integration is via `tracing` crate. Enable tokio's `tracing` feature for async task instrumentation: `tokio = { version = "1", features = ["full", "tracing"] }`. |
| pathfinding 4.15 | Rust stable 1.77.2+ | MSRV is 1.77.2. Compatible with all other crates in this stack (notify requires 1.85, which exceeds pathfinding's MSRV). |
| tachyonfx 0.25 | ratatui 0.30 | tachyonfx 0.24+ targets ratatui 0.29+. Verify in Cargo.lock that versions resolve without conflict. |

---

## Sources

- https://docs.rs/ratatui/latest/ratatui/ — version 0.30.0 confirmed (HIGH confidence)
- https://ratatui.rs/highlights/v030/ — 0.30.0 feature set and breaking changes (HIGH confidence)
- https://docs.rs/notify/latest/notify/ — version 8.2.0 confirmed, FSEvents/inotify backends (HIGH confidence)
- https://docs.rs/notify-debouncer-full/latest/notify_debouncer_full/ — version 0.7.0 confirmed (HIGH confidence)
- https://docs.rs/pathfinding/latest/pathfinding/ — version 4.15.0 confirmed, MSRV 1.77.2 (HIGH confidence)
- https://docs.rs/tokio/latest/tokio/ — version 1.50.0 confirmed, LTS (HIGH confidence)
- https://docs.rs/serde_json/latest/serde_json/ — version 1.0.149 confirmed (HIGH confidence)
- https://docs.rs/tachyonfx/latest/tachyonfx/ — version 0.25.0 confirmed (HIGH confidence)
- https://docs.rs/tracing/latest/tracing/ — version 0.1.44 confirmed (HIGH confidence)
- WebSearch: clap 4.5.60 from crates.io metadata (MEDIUM confidence — crates.io JS-gated, version from search snippet)
- https://github.com/ratatui/async-template — component pattern and tokio event loop architecture (HIGH confidence)
- https://github.com/pablodelucca/pixel-agents — JSONL location `~/.claude/projects/<hash>/<session>.jsonl`, tool_use/tool_result parsing pattern (MEDIUM confidence — implementation reference, may differ from current Claude Code format)

---

*Stack research for: Rust TUI ASCII pixel-art agent visualization*
*Researched: 2026-03-12*
