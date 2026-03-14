# Phase 1: Scaffold and Event Loop - Research

**Researched:** 2026-03-12
**Domain:** Rust TUI — ratatui 0.30 + crossterm, event loop architecture, terminal lifecycle
**Confidence:** HIGH

---

<user_constraints>
## User Constraints (from CONTEXT.md)

### Locked Decisions
- Brief ASCII art splash screen showing "Office Minions" in stylized block letters — sets the retro pixel-art tone
- Splash holds briefly (~0.5-1s), then quick fade transition to the office view
- After fade, the empty office renders immediately — no loading state needed since Phase 1 has no agent discovery
- Full walls and checkerboard floor rendered in Phase 1 — not just a bordered rectangle
- Checkerboard tiles: alternating light/dark squares for the classic pixel-art office floor
- Retro pixel color palette: saturated colors reminiscent of 8/16-bit game palettes (think SNES/GBA era)
- No furniture or sprites in Phase 1 — just the structural shell (walls, floor, room boundaries)
- Office should feel like a room you could put things in, even empty
- Office scales with terminal size — bigger terminal = bigger visible office area
- Playful in-character "too small" message: something like "The office is too cramped! Resize to at least 80x24" — stays in the Office Minions theme
- Show current dimensions alongside minimum required so user knows how much to resize
- Minimum usable size: ~60x20 (from requirements), display as ~80x24 recommendation
- Product name: **Office Minions** (not "Vibe Agent Office")
- Binary name: `office-minions` — what users type to launch
- Crate name: `office-minions` — matches binary for `cargo install office-minions`
- ASCII splash art uses "Office Minions" branding

### Claude's Discretion
- Office fill behavior (fill terminal vs centered with margin) — pick what looks best at common terminal sizes
- Exact wall rendering characters (which Unicode blocks for walls, corners, etc.)
- Specific retro palette color values — pick what reads well across terminal themes
- Splash screen ASCII art design
- Fade transition implementation approach

### Deferred Ideas (OUT OF SCOPE)
None — discussion stayed within phase scope
</user_constraints>

---

<phase_requirements>
## Phase Requirements

| ID | Description | Research Support |
|----|-------------|-----------------|
| TUI-01 | User can quit with `q` or Ctrl+C with clean terminal restoration (raw mode + alternate screen cleanup) | `ratatui::run()` / `ratatui::init()` + `ratatui::restore()` handles this; panic hook included automatically |
| TUI-04 | Panic hook installed for terminal cleanup on crash | `ratatui::init()` installs panic hook automatically; also available via manual `set_hook` pattern |
| OFFICE-02 | Office renders immediately at startup, even with zero agents (empty desks visible) | Immediate-mode render on first `terminal.draw()` call; no agent data needed |
| OFFICE-03 | Terminal resize is handled gracefully — recalculates layout without crash or corruption | `Event::Resize(w, h)` from crossterm; ratatui `terminal.draw()` re-queries size each frame |
| OFFICE-04 | Displays "terminal too small" message when below minimum size (~60x20) | Guard in render function checks `frame.area()` dimensions before drawing full UI |
| OFFICE-05 | Render loop runs at 30fps with decoupled 10Hz simulation tick | `crossterm::event::poll(timeout)` with `Instant` tracking; two independent `Duration` counters |
</phase_requirements>

---

## Summary

Phase 1 establishes the foundational Rust binary for Office Minions: terminal lifecycle management, a fixed-rate event loop, and a pixel-art office renderer. The standard stack is `ratatui 0.30` (the current stable release) paired with `crossterm 0.28`. Ratatui's `ratatui::run()` API (new in 0.30) is the simplest entry point — it calls `init()` before and `restore()` after your closure, and installs a panic hook automatically. This directly satisfies TUI-01 and TUI-04 without any custom setup.

The event loop follows the **synchronous poll-with-timeout** pattern: `crossterm::event::poll(Duration)` waits up to a deadline, consuming events when available, then falls through to render and simulation logic. Two independent `Instant` counters — one at 33ms cadence (30fps) and one at 100ms cadence (10Hz) — drive rendering and simulation respectively. This avoids both busy-polling (no CPU peg) and an async runtime dependency (no tokio needed for Phase 1's simple loop).

The office renderer is a custom `Widget` implementation that writes directly to the ratatui `Buffer` — setting `Cell` symbols and styles cell-by-cell. Walls use Unicode box-drawing and block characters; the checkerboard floor alternates two `Color::Rgb` cells. A minimal state machine (`AppState` enum: `Splash → Office`) handles the splash-then-office transition. The "terminal too small" guard checks `frame.area()` width/height before attempting to draw and renders an in-character message if below 60x20.

**Primary recommendation:** Use `ratatui::run()` as the entry point, implement a synchronous dual-tick loop with `crossterm::event::poll`, and render via a custom `Widget` impl on `&App` that reads an `AppState` enum to dispatch between splash, office, and too-small views.

---

## Standard Stack

### Core
| Library | Version | Purpose | Why Standard |
|---------|---------|---------|--------------|
| ratatui | 0.30.0 | TUI framework — layout, widgets, buffer, terminal lifecycle | Current stable; `ratatui::run()` simplifies lifecycle; active maintainership |
| crossterm | 0.28.x | Cross-platform terminal backend — raw mode, alternate screen, events | Bundled as ratatui's default backend; re-exported from `ratatui::crossterm` |

### Supporting
| Library | Version | Purpose | When to Use |
|---------|---------|---------|-------------|
| figlet-rs | 0.1.x | FIGlet ASCII art text generation for "Office Minions" splash | If splash font variety is desired; alternatively hard-code ASCII art as a `const &str` |

### Alternatives Considered
| Instead of | Could Use | Tradeoff |
|------------|-----------|----------|
| `ratatui::run()` | `ratatui::init()` + `ratatui::restore()` | `run()` is strictly simpler; `init/restore` allows more control — not needed here |
| Synchronous event loop | tokio + async EventStream | Tokio adds compile overhead and complexity for a loop that's not I/O-bound; avoid in Phase 1 |
| Hard-coded ASCII art | figlet-rs | Hard-coded const is zero-dependency, zero-runtime cost, and gives precise pixel-art control |
| `Color::Rgb` for palette | `Color::Indexed(u8)` 256-color | Rgb is the most expressive and most terminals support it; Indexed is a fallback |

**Installation:**
```bash
cargo new office-minions --bin
cd office-minions
cargo add ratatui
cargo add crossterm
```

**Cargo.toml `[package]` section:**
```toml
[package]
name = "office-minions"
version = "0.1.0"
edition = "2024"
rust-version = "1.86"

[[bin]]
name = "office-minions"
path = "src/main.rs"
```

Note: Cargo auto-converts hyphens to underscores for the crate name internally (`office_minions`), but the binary artifact name and `cargo install` name will be `office-minions` as declared.

---

## Architecture Patterns

### Recommended Project Structure
```
src/
├── main.rs          # Entry point: ratatui::run(|t| App::default().run(t))
├── app.rs           # App struct, AppState enum, run() loop, event dispatch
├── events.rs        # EventResult enum, handle_key(), handle_resize()
├── render/
│   ├── mod.rs       # Widget impl for &App dispatches to sub-renderers
│   ├── splash.rs    # ASCII art splash screen renderer
│   ├── office.rs    # Checkerboard floor + walls renderer
│   └── too_small.rs # "Office too cramped" message renderer
└── palette.rs       # Retro color constants (Color::Rgb values)
```

### Pattern 1: Lifecycle via `ratatui::run()`
**What:** Single-call entry point that init, runs closure, restores terminal, handles panics.
**When to use:** Always for Phase 1 — no reason to reach for lower-level API.
**Example:**
```rust
// Source: https://ratatui.rs/highlights/v030/
fn main() -> std::io::Result<()> {
    ratatui::run(|terminal| App::default().run(terminal))
}
```

### Pattern 2: Dual-Tick Synchronous Loop
**What:** `crossterm::event::poll(timeout)` where timeout is the remaining time until the next render frame. An independent `Instant` + `Duration` tracks the 10Hz simulation tick.
**When to use:** Fixed-rate loops without async runtime. Handles OFFICE-05 directly.
**Example:**
```rust
// Source: verified via ratatui DeepWiki event-handling docs + community discussion
use std::time::{Duration, Instant};
use crossterm::event;

const FRAME_RATE: Duration = Duration::from_millis(33);    // ~30fps
const SIM_TICK:   Duration = Duration::from_millis(100);   // 10Hz

impl App {
    pub fn run(&mut self, terminal: &mut ratatui::DefaultTerminal) -> std::io::Result<()> {
        let mut last_frame = Instant::now();
        let mut last_sim   = Instant::now();

        while !self.should_quit {
            // Wait until the next frame deadline, handling any events that arrive first
            let timeout = FRAME_RATE.saturating_sub(last_frame.elapsed());
            if event::poll(timeout)? {
                self.handle_event(event::read()?)?;
            }

            // Simulation tick (decoupled from render rate)
            if last_sim.elapsed() >= SIM_TICK {
                self.tick();
                last_sim = Instant::now();
            }

            // Render frame
            if last_frame.elapsed() >= FRAME_RATE {
                terminal.draw(|frame| frame.render_widget(&*self, frame.area()))?;
                last_frame = Instant::now();
            }
        }
        Ok(())
    }
}
```

This loop blocks at most `timeout` milliseconds per iteration, spending idle time sleeping in the OS kernel rather than spinning. CPU use at idle is negligible.

### Pattern 3: App State Machine
**What:** `AppState` enum drives which renderer the `Widget` impl dispatches to. Splash holds for a wall-clock duration then transitions to `Office`.
**When to use:** Any time distinct visual phases exist (splash, main view, error view).
**Example:**
```rust
#[derive(Default)]
enum AppState {
    #[default]
    Splash { started: std::time::Instant },
    Office,
    TooSmall,
}

impl App {
    fn tick(&mut self) {
        match &self.state {
            AppState::Splash { started } => {
                if started.elapsed() >= Duration::from_millis(750) {
                    self.state = AppState::Office;
                }
            }
            _ => {}
        }
    }
}
```

### Pattern 4: Terminal Size Guard
**What:** Check `frame.area()` at the top of `Widget::render`; if below 60x20, render the "too cramped" view instead of the office.
**When to use:** In the top-level `Widget` impl before any layout math. Prevents panics from zero-size rects.
**Example:**
```rust
// Source: https://github.com/ratatui/ratatui/issues/1379 (panic on small terminal)
impl Widget for &App {
    fn render(self, area: ratatui::layout::Rect, buf: &mut ratatui::buffer::Buffer) {
        const MIN_WIDTH: u16  = 60;
        const MIN_HEIGHT: u16 = 20;
        if area.width < MIN_WIDTH || area.height < MIN_HEIGHT {
            render_too_small(area, buf, area.width, area.height);
            return;
        }
        match &self.state {
            AppState::Splash { .. } => render_splash(area, buf),
            AppState::Office       => render_office(area, buf),
            AppState::TooSmall     => render_too_small(area, buf, area.width, area.height),
        }
    }
}
```

### Pattern 5: Buffer Direct Cell Manipulation for Custom Rendering
**What:** `buf.get_mut(x, y).set_symbol("█").set_style(style)` for pixel-precise office drawing.
**When to use:** Checkerboard floor, walls, ASCII art — anything not covered by built-in widgets.
**Example:**
```rust
// Source: https://kdheepak.com/blog/the-basic-building-blocks-of-ratatui-part-1/
use ratatui::{buffer::Buffer, layout::Rect, style::{Color, Style}};

fn render_checkerboard(area: Rect, buf: &mut Buffer, light: Style, dark: Style) {
    for y in area.top()..area.bottom() {
        for x in area.left()..area.right() {
            let style = if (x + y) % 2 == 0 { light } else { dark };
            buf.get_mut(x, y)
                .set_symbol(" ")      // space with background color = solid tile
                .set_style(style);
        }
    }
}
```

### Pattern 6: Resize Event Handling
**What:** `Event::Resize(w, h)` from crossterm — ratatui automatically re-queries terminal size on every `terminal.draw()` call, so most resize handling is implicit.
**When to use:** You can explicitly reset the `AppState` to `TooSmall` or `Office` on resize if needed, or just let the size guard in `Widget::render` handle it naturally.
**Example:**
```rust
fn handle_event(&mut self, event: crossterm::event::Event) -> std::io::Result<()> {
    match event {
        Event::Key(key) if key.kind == KeyEventKind::Press => self.handle_key(key.code),
        Event::Resize(_, _) => { /* ratatui handles buffer resize; state guard handles too-small */ }
        _ => {}
    }
    Ok(())
}
```

### Anti-Patterns to Avoid
- **Busy-polling `event::read()` in a tight loop without `poll` timeout:** Burns CPU. Always use `event::poll(timeout)` with a deadline.
- **Calling `terminal.draw()` on every event:** Causes GPU thrash on mouse-heavy input. Gate draws on the frame-rate interval.
- **Attempting layout math before size guard:** Small terminal sizes (e.g., 1x1) will cause divide-by-zero or out-of-bounds buffer panics. Always guard first.
- **Separate `enable_raw_mode` / `execute!(EnterAlternateScreen)` calls without `ratatui::run()`:** Requires manually pairing with a panic hook. `ratatui::run()` handles all three atomically.
- **Forgetting `KeyEventKind::Press` filter:** Crossterm fires `Press`, `Repeat`, and `Release` events. Without the filter, `q` registers three times.

---

## Don't Hand-Roll

| Problem | Don't Build | Use Instead | Why |
|---------|-------------|-------------|-----|
| Terminal raw mode + alternate screen lifecycle | Custom `enable_raw_mode` / drop guards | `ratatui::run()` | Panic safety, correct ordering, less code |
| Panic hook for terminal restore | Custom `std::panic::set_hook` | Included in `ratatui::init()` | Official impl handles edge cases (hook chaining, reentrancy) |
| Diff-based terminal output | Custom ANSI output | `ratatui` `Buffer` + `terminal.draw()` | Ratatui diffs buffers and only writes changed cells — efficient and flicker-free |
| ASCII art fonts | Custom block-letter renderer | Hard-coded `const &str` for Phase 1 (or `figlet-rs`) | Pre-computed art is zero-cost; figlet handles font lookup and proportioning |
| Unicode width calculation | `str.len()` for cell occupancy | Ratatui's `Cell` / `unicode-width` crate (bundled) | Wide chars (CJK, emoji) occupy 2 columns — hand-roll gets this wrong on non-ASCII |

---

## Common Pitfalls

### Pitfall 1: Terminal Not Restored on Panic
**What goes wrong:** App panics mid-draw, terminal left in raw mode / alternate screen. Shell is unusable; user must type `reset` blindly.
**Why it happens:** `ratatui::init()` / `ratatui::run()` installs a panic hook, but older examples show manual `enable_raw_mode` without it.
**How to avoid:** Always use `ratatui::run()` or call `ratatui::init()` (which installs the hook). Never use raw crossterm calls directly without pairing a panic hook.
**Warning signs:** If you see `enable_raw_mode()` in `main.rs` without a subsequent `ratatui::init()` call, the hook is likely missing.

### Pitfall 2: CPU Peg from Busy Render Loop
**What goes wrong:** 100% CPU on one core even when no events occur.
**Why it happens:** `event::read()` blocks forever (good) or `event::poll(Duration::ZERO)` spins (bad). Some naive examples call `terminal.draw()` unconditionally in a tight loop.
**How to avoid:** Use `event::poll(remaining_frame_time)` as the blocking call. The loop sleeps in the OS scheduler during the timeout. At 30fps, each iteration sleeps up to 33ms.
**Warning signs:** `top` / Activity Monitor shows `office-minions` at >5% CPU when idle.

### Pitfall 3: Out-of-Bounds Buffer Panic on Small Terminal
**What goes wrong:** Layout constraint math produces zero-height rects; widget tries to draw at negative or out-of-range coordinates; panic.
**Why it happens:** `Layout::split` returns rects based on available space. If the terminal is 10 columns wide and you request a 20-column layout, sizes clamp or underflow.
**How to avoid:** Always check `area.width >= MIN_WIDTH && area.height >= MIN_HEIGHT` at the top of `Widget::render` before any layout math.
**Warning signs:** Ratatui has a documented issue (issue #1379) where certain widgets panic on resize to very small sizes.

### Pitfall 4: `KeyEventKind` Not Filtered
**What goes wrong:** Pressing `q` triggers quit three times, or holding a key causes multiple unintended actions.
**Why it happens:** Crossterm emits `Press`, `Repeat`, and `Release` key events. Most examples only show `Press`.
**How to avoid:** Match on `key.kind == KeyEventKind::Press` in the event handler.
**Warning signs:** Actions fire more than once per physical keypress.

### Pitfall 5: Cargo Crate Name Hyphen Confusion
**What goes wrong:** `use office_minions::...` fails; or binary is named `office_minions` not `office-minions`.
**Why it happens:** Cargo converts hyphens to underscores for Rust module names automatically, but the binary artifact name is controlled by `[[bin]] name`.
**How to avoid:** Set `[[bin]] name = "office-minions"` explicitly in Cargo.toml. The crate root (`src/main.rs`) is discovered by convention; Rust code uses `office_minions` as the internal module name.

### Pitfall 6: ratatui 0.30 `WidgetRef` Reversal
**What goes wrong:** Code from ratatui 0.28/0.29 tutorials that implements `WidgetRef` directly on a type fails to compile on 0.30.
**Why it happens:** In 0.30 the blanket impl direction reversed: implement `Widget for &MyType`, not `WidgetRef for MyType`.
**How to avoid:** Use `impl Widget for &App { ... }` — this is the canonical pattern and works in 0.30+.
**Warning signs:** Compiler error about conflicting blanket impls or missing `WidgetRef` impl.

---

## Code Examples

Verified patterns from official sources:

### Entry Point (ratatui 0.30)
```rust
// Source: https://ratatui.rs/highlights/v030/
fn main() -> std::io::Result<()> {
    ratatui::run(|terminal| App::default().run(terminal))
}
```

### Widget Impl for App (0.30 canonical pattern)
```rust
// Source: https://ratatui.rs/tutorials/counter-app/basic-app/
use ratatui::{buffer::Buffer, layout::Rect, widgets::Widget};

impl Widget for &App {
    fn render(self, area: Rect, buf: &mut Buffer) {
        // dispatch to sub-renderers based on self.state
    }
}
```

### Manual Panic Hook (when NOT using ratatui::run())
```rust
// Source: https://ratatui.rs/recipes/apps/panic-hooks/
use std::panic::{set_hook, take_hook};

pub fn install_panic_hook() {
    let original_hook = take_hook();
    set_hook(Box::new(move |panic_info| {
        let _ = ratatui::restore(); // restore terminal before printing panic
        original_hook(panic_info);
    }));
}
```

### Retro Color Palette Constants
```rust
// Source: Claude's Discretion — retro SNES/GBA-era saturated palette
// Verified: ratatui Color::Rgb(u8, u8, u8) is HIGH confidence
use ratatui::style::Color;

pub const FLOOR_LIGHT: Color = Color::Rgb(0xC8, 0xA8, 0x60); // warm tan
pub const FLOOR_DARK:  Color = Color::Rgb(0x98, 0x78, 0x40); // dark tan
pub const WALL_FACE:   Color = Color::Rgb(0x60, 0x80, 0xA0); // slate blue
pub const WALL_TOP:    Color = Color::Rgb(0x90, 0xB0, 0xD0); // light slate
pub const WALL_SHADOW: Color = Color::Rgb(0x30, 0x50, 0x70); // dark slate
```

### "Too Small" Renderer
```rust
// Source: pattern derived from https://ratatui.rs/concepts/layout/
use ratatui::{buffer::Buffer, layout::{Alignment, Rect}, style::{Color, Style}, text::{Line, Span}, widgets::{Paragraph, Widget}};

pub fn render_too_small(area: Rect, buf: &mut Buffer, w: u16, h: u16) {
    let msg = vec![
        Line::from(""),
        Line::from(Span::styled(
            "The office is too cramped!",
            Style::default().fg(Color::Yellow),
        )),
        Line::from(format!("Current: {}x{}  |  Need at least: 80x24", w, h)),
        Line::from(""),
        Line::from(Span::styled(
            "Resize your terminal to continue.",
            Style::default().fg(Color::DarkGray),
        )),
    ];
    Paragraph::new(msg)
        .alignment(Alignment::Center)
        .render(area, buf);
}
```

---

## State of the Art

| Old Approach | Current Approach | When Changed | Impact |
|--------------|------------------|--------------|--------|
| Manual `enable_raw_mode` + panic hook | `ratatui::run()` one-liner | ratatui 0.30.0 (2025) | Eliminates boilerplate lifecycle code |
| `ratatui::init()` + `ratatui::restore()` pattern | `ratatui::run()` closure | ratatui 0.30.0 | `run()` preferred for new apps; `init/restore` still valid |
| `impl WidgetRef for Type` | `impl Widget for &Type` | ratatui 0.30.0 | Blanket impl reversed; old code breaks at compile time |
| `tui-rs` crate | `ratatui` crate | ~2022 fork | `tui-rs` archived; ratatui is the active successor |
| `Rect::area()` returns `u16` | Returns `u32` | ratatui 0.29 | Wide terminals no longer overflow u16 |

**Deprecated/outdated:**
- `tui-rs`: Archived. Use `ratatui` only.
- `block::Title`: Deprecated in 0.29. Use `Line` directly for block titles.
- `Table::highlight_style()`: Deprecated in 0.29. Use `Table::row_highlight_style()`.
- Implementing `WidgetRef` directly on owned types (not references): Reversed in 0.30.

---

## Open Questions

1. **Exact splash ASCII art content**
   - What we know: The splash uses "Office Minions" branding in stylized block letters; retro pixel-art tone
   - What's unclear: Specific font (figlet "Big", "Block", hand-crafted?) and exact art — this is Claude's Discretion
   - Recommendation: Hand-craft a compact 5-7 line ASCII art block as a `const &str` in Phase 1; no figlet dependency needed

2. **Fade transition mechanism**
   - What we know: Splash holds ~0.5-1s then transitions; this is Claude's Discretion
   - What's unclear: Whether "fade" means color interpolation (complex) or a simple swap
   - Recommendation: Implement as a simple state transition in the `AppState` enum at ~750ms; leave color-fade animation (tachyonfx) for v2 polish per REQUIREMENTS.md

3. **Terminal capability for `Color::Rgb`**
   - What we know: Most modern terminals (iTerm2, Alacritty, Warp, macOS Terminal.app 2020+) support 24-bit color
   - What's unclear: Whether older Linux terminals in scope need `Color::Indexed` fallback
   - Recommendation: Use `Color::Rgb` for the retro palette (primary target is macOS); document in README that 24-bit color is required for correct colors

---

## Validation Architecture

### Test Framework
| Property | Value |
|----------|-------|
| Framework | Rust's built-in `#[test]` (cargo test) |
| Config file | none — cargo test works without config |
| Quick run command | `cargo test` |
| Full suite command | `cargo test -- --include-ignored` |

### Phase Requirements → Test Map
| Req ID | Behavior | Test Type | Automated Command | File Exists? |
|--------|----------|-----------|-------------------|-------------|
| TUI-01 | `q` key sets `should_quit = true` | unit | `cargo test test_quit_key` | ❌ Wave 0 |
| TUI-01 | Ctrl+C sets `should_quit = true` | unit | `cargo test test_ctrl_c` | ❌ Wave 0 |
| TUI-04 | Panic hook is installed before run | unit | `cargo test test_panic_hook_installed` | ❌ Wave 0 (manual-verify; ratatui::run() handles it) |
| OFFICE-02 | App renders without panicking on first draw | unit | `cargo test test_initial_render` | ❌ Wave 0 |
| OFFICE-03 | Resize event updates state without panic | unit | `cargo test test_resize_event` | ❌ Wave 0 |
| OFFICE-04 | Area below 60x20 renders too-small view | unit | `cargo test test_too_small_guard` | ❌ Wave 0 |
| OFFICE-05 | Simulation tick is decoupled from render | unit | `cargo test test_sim_tick_decoupled` | ❌ Wave 0 |

**Note on TUI-04:** `ratatui::run()` installs the panic hook automatically. The unit test can verify the hook is set (via `std::panic::take_hook` / `set_hook` round-trip) but cannot easily test terminal restoration. Mark as manually verified during implementation.

### Sampling Rate
- **Per task commit:** `cargo test`
- **Per wave merge:** `cargo test -- --include-ignored`
- **Phase gate:** Full suite green before `/gsd:verify-work`

### Wave 0 Gaps
- [ ] `src/main.rs` — crate entry point (none exists yet; greenfield)
- [ ] `tests/app_tests.rs` — unit tests for App event handling and state transitions
- [ ] `tests/render_tests.rs` — unit tests for Buffer output of office and too-small renderers

*(All gaps are Wave 0 because this is a greenfield project. No existing test infrastructure.)*

---

## Sources

### Primary (HIGH confidence)
- https://ratatui.rs/highlights/v030/ — `ratatui::run()` API, MSRV 1.86, WidgetRef reversal, Rust 2024 edition
- https://docs.rs/ratatui/latest/ratatui/fn.init.html — `init()` function behavior (panic hook, raw mode, alternate screen)
- https://docs.rs/ratatui/latest/ratatui/style/enum.Color.html — Color::Rgb, Color::Indexed variants
- https://ratatui.rs/recipes/apps/panic-hooks/ — Manual panic hook pattern with crossterm
- https://ratatui.rs/tutorials/counter-app/basic-app/ — `Widget for &App` pattern, `handle_events`, `run()` loop

### Secondary (MEDIUM confidence)
- https://ratatui.github.io/async-template/02-structure.html — Dual-tick architecture (render vs simulation intervals); verified dual-tick approach is standard
- https://ratatui.rs/concepts/rendering/under-the-hood/ — Immediate-mode buffer diffing
- https://deepwiki.com/ratatui/ratatui/4.3-handling-events — `event::poll(timeout)` pattern for synchronous frame rate limiting
- https://github.com/ratatui/ratatui-website/discussions/89 — CPU peg prevention strategies; dirty-flag and frame-rate gating
- https://kdheepak.com/blog/the-basic-building-blocks-of-ratatui-part-1/ — `buf.get_mut(x,y).set_symbol().set_style()` direct cell manipulation

### Tertiary (LOW confidence — flag for validation)
- WebSearch result: ratatui 0.30 MSRV = 1.86, Rust 2024 edition — cross-referenced with ratatui.rs highlights page (upgraded to HIGH)
- WebSearch claim: `ratatui::run()` introduced in 0.30 — confirmed via official highlights page (upgraded to HIGH)

---

## Metadata

**Confidence breakdown:**
- Standard stack: HIGH — verified against ratatui.rs official docs; current version confirmed as 0.30.0
- Architecture: HIGH — `ratatui::run()` pattern and `event::poll(timeout)` loop confirmed from official sources
- Pitfalls: HIGH — `WidgetRef` reversal from official changelog; size guard panic from documented issue #1379; CPU peg from official discussion
- Color palette values: MEDIUM — RGB values are Claude's Discretion choices, not verified against any spec; confirmed `Color::Rgb` is the correct API

**Research date:** 2026-03-12
**Valid until:** 2026-04-12 (ratatui is actively developed; check for 0.31 before coding)
