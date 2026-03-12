# Pitfalls Research

**Domain:** Rust TUI — game-loop rendering, ASCII sprite animation, real-time file monitoring
**Researched:** 2026-03-12
**Confidence:** HIGH (ratatui official docs + community discussions) / MEDIUM (file monitoring, JSONL specifics)

---

## Critical Pitfalls

### Pitfall 1: Terminal Left in Raw Mode After Panic

**What goes wrong:**
The application crashes (panic) while the terminal is in raw mode and alternate screen. The terminal remains stuck — no cursor, no scrollback, keypresses not echoed, shell appears broken. Users have to run `reset` to recover. The panic message itself is invisible because it printed to the alternate screen.

**Why it happens:**
`ratatui::init()` enters raw mode and alternate screen. If no panic hook is installed, Rust's default panic handler prints the backtrace but does not call the teardown code. The terminal cleanup only runs on normal exit (via `Drop`), not on panics — unless explicitly configured.

**How to avoid:**
Call `ratatui::init()` which installs a panic hook automatically (ratatui 0.28+). If constructing the terminal manually, install the hook explicitly:
```rust
let original_hook = std::panic::take_hook();
std::panic::set_hook(Box::new(move |info| {
    let _ = crossterm::terminal::disable_raw_mode();
    let _ = crossterm::execute!(std::io::stdout(), crossterm::terminal::LeaveAlternateScreen);
    original_hook(info);
}));
```
Also implement signal handling for SIGTERM/SIGINT via the `ctrlc` or `signal-hook` crates.

**Warning signs:**
- Running the binary in a terminal session that survives a crash and the prompt looks garbled
- Any `unwrap()` or `expect()` call anywhere in the rendering path without this hook installed

**Phase to address:** Phase 1 (Project scaffold / rendering foundation) — install panic hook before writing any other code.

---

### Pitfall 2: Spin-Loop Rendering Pegs CPU at 100%

**What goes wrong:**
The game loop renders unconditionally every iteration with no sleep or rate limiting. On a system with active agents, the application consumes an entire CPU core just drawing characters. The ratatui async-template pattern shows static content at 60 FPS using 50% of a core in debug builds, 7% in release. With animation ticks plus file events, this is worse.

**Why it happens:**
Ratatui is immediate mode: it redraws everything every call. Developers port the "while true: draw()" pattern from simple examples into production. There is no built-in frame rate cap. Mouse movement events alone can cause 100+ redraws per second if not filtered.

**How to avoid:**
Decouple the render tick from the event tick. Use a fixed render interval (e.g., 50ms = 20fps for TUI animation, or 33ms = 30fps) via `tokio::time::interval` or a dedicated render-event approach:
```rust
// Send a Render event only every 50ms on a separate task
tokio::spawn(async move {
    let mut interval = tokio::time::interval(Duration::from_millis(50));
    loop {
        interval.tick().await;
        let _ = tx.send(AppEvent::Render).await;
    }
});
```
Do not call `terminal.draw()` on every keypress or file-change event. Separate "state update" from "render".

**Warning signs:**
- `htop` showing the binary at >20% CPU when no agents are active
- The render loop has no `sleep` or `interval.tick().await`
- `terminal.draw()` is called inside the event handler rather than in a separate render phase

**Phase to address:** Phase 1 (Rendering foundation) — build the loop correctly from the start. Retrofitting rate-limiting after the fact requires restructuring the entire event loop.

---

### Pitfall 3: Unicode Block Character Width Misalignment Breaks Sprite Layout

**What goes wrong:**
The 5x5 sprites use Unicode block characters (U+2580–U+259F, Braille U+2800–U+28FF, or similar). Different terminal emulators disagree on whether these characters are 1 or 2 columns wide. Sprites render correctly in iTerm2 but appear squished or offset in Terminal.app. Braille characters specifically — their rendered width depends on the font and terminal.

**Why it happens:**
The Unicode standard does not definitively assign display widths to all block/Braille characters. The `unicode-width` crate (which ratatui uses) may report 1 column for a character that a font renders at 2 columns. Ratatui has had multiple bug reports on this: Issues #75, #1271, #1396 (Korean), and a fix in v0.26.3 rewrote line/span rendering for multi-byte wide characters. Even after fixes, cross-terminal consistency is not guaranteed.

**How to avoid:**
- Restrict the sprite palette to characters with unambiguous width: full-block U+2588, half-blocks U+2580/U+2584, and standard ASCII. Avoid Braille and emoji in sprites.
- Test on iTerm2, Terminal.app, and Alacritty during the sprite design phase.
- Represent each sprite as a `&[[char; 5]; 5]` array and write a test that renders a known sprite into a ratatui `Buffer` and asserts exact cell positions — catching width regressions early.
- Keep sprites entirely within the standard block elements range (U+2580–U+259F) where ratatui's handling is well-tested.

**Warning signs:**
- Sprite looks correct in one terminal but columns are shifted in another
- Using Braille or emoji characters in sprites
- No cross-terminal integration test for the sprite renderer

**Phase to address:** Phase 2 (Sprite / office rendering) — validate character choices against all target terminals before building the full sprite system.

---

### Pitfall 4: JSONL Transcript Events Are Missed Due to File-Read Race

**What goes wrong:**
The file watcher fires a modify event for a JSONL file, the code seeks to the last-read offset, reads new lines — but Claude Code wrote multiple lines in a single flush between the previous read and this one. If the read happens before Claude Code finishes writing all lines of a single turn, you get partial lines (truncated JSON), causing parse errors. Alternatively, if the watcher fires late, you miss the event entirely and only catch up on the next poll.

**Why it happens:**
The `notify` crate on macOS uses FSEvents, which can batch and delay filesystem events. Claude Code appends multiple JSONL records per turn (tool_use, tool_result, turn_duration). These arrive close together in time. A single FSEvents callback may represent several writes. Reading only "new bytes since last position" with a single `BufReader` pass can catch a write mid-line.

**How to avoid:**
- Store a byte offset per watched file. On each notify event, read all complete lines (ending in `\n`) from the last offset. Stop at any partial line; do not attempt to parse it.
- Use `notify-debouncer-full` to coalesce rapid successive events into a single callback with a 100–200ms debounce window — this gives Claude Code time to finish writing a complete turn before you read.
- Fall back to a 2-second poll interval as a backstop (the pixel-agents reference project uses this exact hybrid approach).
- Never parse JSONL lines that lack a trailing newline; buffer them for the next read cycle.

**Warning signs:**
- `serde_json::from_str` returning errors for `unexpected end of input`
- Agent state flickering between active/idle rapidly
- Missing tool-start events with corresponding tool-done events arriving

**Phase to address:** Phase 3 (JSONL file monitoring) — implement the byte-offset + debounce pattern from day one, not after seeing flicker in practice.

---

### Pitfall 5: Agent Discovery Misses New Sessions or Stales on Dead Sessions

**What goes wrong:**
The watcher is set up once at startup pointing at `~/.claude/projects/`. New agent sessions that start after the binary launches are never discovered. Dead sessions (agents that exited) continue showing as present. The office ends up with phantom agents or missing new arrivals.

**Why it happens:**
Watching a directory for new files requires recursive watching or watching the parent. `notify::RecommendedWatcher` with a non-recursive watch on `~/.claude/projects/` will see `Create` events for new project subdirectories but not for new `.jsonl` files created inside new subdirectories (because those aren't watched yet). Developers often set up watches on known files only.

**How to avoid:**
- Use recursive directory watching (`RecursiveMode::Recursive`) on `~/.claude/projects/` from the start.
- On a `Create` event for a new `.jsonl` file, add it to the tracked set and begin tailing it.
- On a `Remove` or after N seconds of no activity (e.g., 30s), mark an agent as offline and after a further timeout remove its character from the office.
- Perform an initial directory scan at startup to discover pre-existing sessions before setting up the watcher (the watcher won't emit events for files that already exist).

**Warning signs:**
- Starting a new agent instance while the binary is running and no new character appears
- Agents that stopped hours ago still appearing as active
- Startup scan and watch setup are in different code paths with no reconciliation

**Phase to address:** Phase 3 (JSONL file monitoring) — design agent lifecycle (discovery, active, stale, removed) as a state machine before implementing watch logic.

---

### Pitfall 6: Activity State Derived from Incomplete JSONL Signal Set

**What goes wrong:**
The application derives agent state (idle, typing, reading, thinking) by checking for `tool_use` records. It correctly shows "working" when a tool is active, but misses: text-only turns (no tool calls), turns where Claude is "thinking" (extended thinking blocks), and the transition back to idle. The result is agents stuck in "working" animation or snapping incorrectly to idle.

**Why it happens:**
The JSONL format does not have an explicit "agent is idle, waiting for user" record. The pixel-agents project discovered this empirically: `turn_duration` records are reliable (~98%) for tool-using turns but are never emitted for text-only turns. This requires a separate idle timeout (pixel-agents uses 5 seconds). Without this, text-only turns keep the agent in "working" state indefinitely.

**How to avoid:**
Implement a two-signal idle detection strategy matching what pixel-agents uses:
1. `system` record with `subtype: "turn_duration"` → agent completed a tool-using turn → set idle
2. Text-idle timer (5 seconds after last `assistant` record with no tool calls) → set idle
Also handle `progress` records for subagent detection. Build this as a typed state machine, not an ad-hoc flag.

**Warning signs:**
- Agents stuck in "typing" or "working" animation after their command completes
- No idle timer logic visible in the JSONL parser
- Agent state transitions handled with boolean flags rather than an explicit state enum

**Phase to address:** Phase 3 (JSONL monitoring) + Phase 4 (activity-to-animation mapping). The state machine design must precede animation binding.

---

### Pitfall 7: Multiple `terminal.draw()` Calls Per Loop Iteration

**What goes wrong:**
A developer attempts to render the office layout in one draw call and sprites in a second draw call within the same loop iteration. Only the final call renders. Everything drawn in the first call is silently discarded. The office background never appears, or sprites never appear, depending on call order.

**Why it happens:**
Ratatui uses double buffering. Each `terminal.draw()` creates a fresh buffer, renders into it, diffs against the previous frame, and flushes the diff. The second call starts with a buffer that reflects the first call's output as the "previous state," meaning the first call's changes are treated as already present and not re-emitted. The result is only the second call's content is visible.

**How to avoid:**
All widgets for a frame — background, walls, floors, sprites, speech bubbles, status bar — must be rendered inside a single `terminal.draw(|frame| { ... })` closure. Compose rendering by calling sub-render functions with sub-areas, not by calling `terminal.draw()` multiple times.

**Warning signs:**
- More than one `terminal.draw(` anywhere in the event loop
- A "layer" or "background" rendering function that calls draw separately from "sprite" rendering

**Phase to address:** Phase 2 (Office rendering) — establish the single-draw-call architecture before adding any layers.

---

## Technical Debt Patterns

| Shortcut | Immediate Benefit | Long-term Cost | When Acceptable |
|----------|-------------------|----------------|-----------------|
| `unwrap()` all JSONL parse results | Fast to write | Crashes on malformed lines; Claude Code occasionally writes progress records that don't match expected schema | Never in file-watch path; always return `Option`/`Result` |
| Hardcode `~/.claude/projects` path | Simpler startup | Fails for non-default Claude Code installs; won't work if Anthropic changes the path | MVP only if documented; expose as CLI arg by Phase 3 |
| Single `Arc<Mutex<AppState>>` for all shared state | Simple mental model | Render thread holds lock while file-watcher tries to update; deadlock or dropped frames at high agent counts | Acceptable in Phase 1; refactor to message-passing channels before Phase 4 |
| Skip agent removal logic | Fewer states to handle | Dead agents accumulate; office fills with zombie characters over long sessions | Never; implement stale-detection in the same phase as discovery |
| Re-scan entire JSONL file on each change event | Simplest implementation | O(n) re-read of potentially large files (long Claude sessions); causes lag with older sessions | Only acceptable for initial prototype (Phase 1 demo). Switch to byte-offset tracking in Phase 3 |
| Static tick rate regardless of terminal size | Simpler loop | Large terminals (200+ cols) take longer to diff and flush; 60fps becomes unachievable on big screens | Use adaptive tick rate or cap at 20fps as the default |

---

## Integration Gotchas

| Integration | Common Mistake | Correct Approach |
|-------------|----------------|------------------|
| `notify` crate on macOS | Using `RecommendedWatcher` and assuming all writes fire immediate events | FSEvents coalesces events; use `notify-debouncer-full` with 100-200ms debounce + poll fallback |
| Claude Code JSONL files | Watching only files present at startup | Use recursive watch on the projects root; handle `Create` events to add new session files dynamically |
| Claude Code JSONL schema | Parsing all records as the same struct | Records have different types (`user`, `assistant`, `system`, `progress`); use a tagged enum; unknown types must be silently ignored to survive future Claude Code updates |
| `crossterm` raw mode + `tokio` | Spawning the render loop as a normal `tokio::spawn` task and doing blocking I/O in it | Use `tokio::task::spawn_blocking` for anything touching raw terminal I/O, or keep the render loop on the main thread |
| Terminal resize events | Not handling `Event::Resize(w, h)` | Ratatui automatically adjusts its internal buffer on resize, but app-level layout calculations using stored width/height become stale; always re-derive layout from `frame.size()` inside `terminal.draw()` |

---

## Performance Traps

| Trap | Symptoms | Prevention | When It Breaks |
|------|----------|------------|----------------|
| Uncapped render loop | Binary pegs one CPU core; fan noise with 0 agents | Decouple render tick (≤20fps) from event processing | Immediately on first run |
| Full JSONL re-scan on every file event | Noticeable UI stutter when a session file is >1MB (long sessions) | Maintain byte offset per file; only read appended bytes | Sessions > ~500 turns |
| `Arc<Mutex<AppState>>` held across render | Render frame drops if file-watcher updates state mid-draw | Use mpsc channel: watcher sends `AgentEvent` messages; render loop drains channel before drawing | Scales to ~5 concurrent agents; breaks with 10+ |
| Allocating new `String`s for every sprite frame | High GC pressure at 20fps × N agents | Pre-compute static sprite frames as `&'static str` constants; index by animation state | Visible with 8+ animated agents |
| Rebuilding the entire office buffer from scratch every frame | High diffing overhead for static elements | Mark the static office layout as a "background" computed once; only update cells that change (sprite positions, speech bubbles) | Large terminals (>150 cols wide) |

---

## UX Pitfalls

| Pitfall | User Impact | Better Approach |
|---------|-------------|-----------------|
| No agents visible at launch (empty office) | User thinks the app is broken; no feedback on what JSONL path is being watched | Show the watched directory path and "No active agents found" message in the office; display agent count in status bar |
| Agent character teleports from desk to desk instantly | Jarring, breaks the "alive" feel that is the core value prop | Implement walking animation between positions; use A* or simple direct-path movement over multiple frames |
| All agents look identical | Impossible to tell agents apart when 3+ are running | Assign distinct colors or distinct sprite variants per agent; seed variant from session ID hash |
| Speech bubble shows raw JSONL tool names (e.g., `computer`) | Confusing to users who don't know Claude's internal tool names | Map tool names to human-readable labels: `computer` → "browsing web", `bash` → "running command", `write_file` → "writing code" |
| Application exits silently on terminal resize below minimum | User loses monitoring without knowing why | Enforce minimum size (80x24) with a visible message: "Terminal too small — resize to continue" rather than panicking or exiting |
| No indication the app is connected to live data | User unsure if they're seeing real activity or a frozen state | Show a "last updated" timestamp or a subtle heartbeat animation in the status bar |

---

## "Looks Done But Isn't" Checklist

- [ ] **Panic hook:** Terminal cleanup installed via `ratatui::init()` or explicit panic hook — verify by intentionally panicking and checking shell state
- [ ] **CPU idle test:** `htop` shows <5% CPU when no agents are running and no file changes are occurring — verify with `perf` or Activity Monitor
- [ ] **New agent discovery:** Start the binary, then launch a new Claude Code session in a different terminal — verify a new character appears within ~5 seconds
- [ ] **Agent removal:** Kill a Claude Code session that was being tracked — verify the character eventually disappears (within stale timeout)
- [ ] **Partial line safety:** Truncate a JSONL file mid-line in a test — verify no panic, no corrupted state, recovery on next read
- [ ] **Unicode width cross-terminal:** Display the full office with sprites in iTerm2, Terminal.app, and Alacritty — verify no misalignment
- [ ] **Terminal resize:** Drag terminal to minimum size then back — verify no panic, layout re-adapts correctly
- [ ] **Long session file:** Test with a 10,000-line JSONL file (long Claude session) — verify no lag spike on subsequent appends
- [ ] **`cargo install` smoke test:** Install from a clean environment, run without arguments — verify it finds the correct transcript directory and shows a useful empty state

---

## Recovery Strategies

| Pitfall | Recovery Cost | Recovery Steps |
|---------|---------------|----------------|
| Spin-loop CPU pegging | MEDIUM | Restructure event loop to separate render interval from event handling; requires touching the core loop |
| Terminal stuck in raw mode | LOW | Add panic hook; one-time change to initialization code |
| Unicode sprite misalignment | HIGH | Must audit and redesign sprite character set; affects all sprite definitions if widespread |
| JSONL race / partial-line crashes | MEDIUM | Add byte-offset tracking and line-completeness check to file reader; isolated module change |
| Agent discovery not working | MEDIUM | Switch from file-specific watch to recursive directory watch; requires changing watcher setup and add/remove logic |
| Activity state machine bugs | HIGH | Requires logging real JSONL sessions, manually tracing state, and rewriting state machine; hard to unit-test without real Claude Code output |

---

## Pitfall-to-Phase Mapping

| Pitfall | Prevention Phase | Verification |
|---------|------------------|--------------|
| Terminal left in raw mode after panic | Phase 1: Scaffold & rendering foundation | Intentional panic test in dev; `reset` not needed after crash |
| Spin-loop CPU pegging | Phase 1: Rendering foundation | `top`/Activity Monitor shows <5% idle CPU |
| Multiple `terminal.draw()` calls | Phase 2: Office rendering | Code review: single draw closure per loop iteration |
| Unicode block character width misalignment | Phase 2: Sprite design | Cross-terminal visual test with all target emulators |
| JSONL partial-line race condition | Phase 3: File monitoring | Unit test with truncated files; no parse errors |
| Agent discovery misses new sessions | Phase 3: File monitoring | Integration test: start binary, launch new session, verify detection |
| Activity state machine incompleteness | Phase 3 + Phase 4: Monitoring + Animation | Test against recorded JSONL captures including text-only turns |
| Full JSONL re-scan on every event | Phase 3: File monitoring | Benchmark with 10k-line file; measure read latency |
| `Arc<Mutex>` contention causing dropped frames | Phase 4: Multi-agent + animation | Load test with 8 simulated agents; measure frame rate |
| Zombie agents accumulating | Phase 3: File monitoring | Run for 2 hours; verify agent count matches active sessions |

---

## Sources

- [ratatui FAQ — official gotchas](https://ratatui.rs/faq/)
- [ratatui rendering concepts — immediate mode, blocking pitfalls](https://ratatui.rs/concepts/rendering/)
- [ratatui best practices discussion #220](https://github.com/ratatui/ratatui/discussions/220)
- [ratatui rendering best practices discussion #579 — manual cursor vs frame-based](https://github.com/ratatui/ratatui/discussions/579)
- [ratatui panic hooks recipe](https://ratatui.rs/recipes/apps/panic-hooks/)
- [ratatui CPU usage discussion #89 — spin loop, render throttling](https://github.com/ratatui/ratatui-website/discussions/89)
- [ratatui CPU usage issue #1338 — 50% CPU from 60fps static](https://github.com/ratatui/ratatui/issues/1338)
- [ratatui Unicode width issue #1271](https://github.com/ratatui/ratatui/issues/1271)
- [ratatui Unicode width issue #75 — emojis and buffer](https://github.com/ratatui/ratatui/issues/75)
- [ratatui Korean char rendering issue #1396](https://github.com/ratatui/ratatui/issues/1396)
- [notify crate — debounce, FSEvents, kqueue](https://github.com/notify-rs/notify)
- [notify-debouncer-full docs](https://docs.rs/notify-debouncer-full)
- [Rust notify crate: missed events discussion](https://users.rust-lang.org/t/how-to-make-good-usage-of-the-notify-crate-for-responsive-events/55891)
- [pixel-agents DeepWiki — JSONL parsing, idle detection, race conditions](https://deepwiki.com/pablodelucca/pixel-agents)
- [Claude Code JSONL session format — Inside Claude Code](https://databunny.medium.com/inside-claude-code-the-session-file-format-and-how-to-inspect-it-b9998e66d56b)
- [Fix Your Timestep — canonical game loop reference](https://gafferongames.com/post/fix_your_timestep/)
- [Effective Rust — deadlock warnings with Arc<Mutex>](https://effective-rust.com/deadlock.html)
- [ratatui async event stream tutorial](https://ratatui.rs/tutorials/counter-async-app/async-event-stream/)

---
*Pitfalls research for: Rust TUI game-loop rendering, ASCII sprite animation, JSONL file monitoring (vibe-agent-office)*
*Researched: 2026-03-12*
