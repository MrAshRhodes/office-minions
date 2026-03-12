# Phase 2: Office Rendering and Static Agents - Research

**Researched:** 2026-03-12
**Domain:** Rust TUI — ratatui 0.30 buffer manipulation, Unicode block characters, sprite design, status bar rendering
**Confidence:** HIGH

---

<user_constraints>
## User Constraints (from CONTEXT.md)

### Locked Decisions
- Full office scene: desks plus break area, whiteboard on back wall, meeting table, plants/decorations
- Two rows of 4 desks facing each other across a center aisle (8 desks total, fixed)
- Simple table-top desks (3-4 char wide) using block/box-drawing characters — clean, doesn't compete with sprites
- Office layout is fixed (not dynamic) — centered in terminal with margins when terminal is larger than needed
- Walls extend to fill terminal, but the furniture cluster has a fixed max width and stays centered
- Chibi pixel characters (round heads, small bodies) — classic RPG overworld style (Pokemon/Stardew Valley era)
- 5x5 character grid using full-block + half-block Unicode characters
- Terminal colors used to enhance character detail (hair color, shirt color, accessories)
- 6 distinct persona variants, differentiated by a mix of: different body/hair colors, different head/body shapes (tall/short, round/square head), accessories (hats, glasses, ties, headphones)
- Single static pose per persona for Phase 2 (Phase 3 adds activity-based poses)
- Whole-sprite tint for status indication: Idle=dim/greyed out, Working=green tint, Waiting=yellow tint, Error=red tint
- Expressive eyes that match status: Idle=sleepy (--), Working=focused (middle dots), Error=XX eyes, Waiting=open eyes (oo)
- Double readability: status visible from both color tint AND eye expression
- Agents positioned behind their desks, facing the viewer (classic overhead RPG perspective)
- Top-row agents above their desks looking down; bottom-row agents below their desks looking up
- Truncated project directory name displayed below each sprite (max ~8 chars, centered)
- Label shows last segment of project path (e.g., "vibe-ag" from "vibe-agent-office")
- When more than 8 active agents: first 8 get desks, overflow shown as "+N more" in status bar
- Compact summary format: agent count + state breakdown + keyboard shortcuts
- Full retro styled status bar — matches the office's pixel-art aesthetic (accent colors, retro borders/styling)
- Status counts use corresponding state colors (green for working, yellow for idle, red for error)
- Only `q:quit` shortcut shown for Phase 2
- Overflow indicator ("+N more agents") appears dynamically only when desks are full

### Claude's Discretion
- Exact decoration items and their placement within the office
- Specific Unicode characters for furniture rendering
- Persona variant designs (specific color combos, accessories, shapes)
- Exact retro styling for the status bar (borders, separators, font weight)
- How to handle the whiteboard visual on the back wall
- Meeting table design and placement
- Eye character choices for each status state
- Spacing between desks and between rows

### Deferred Ideas (OUT OF SCOPE)
None — discussion stayed within phase scope
</user_constraints>

---

<phase_requirements>
## Phase Requirements

| ID | Description | Research Support |
|----|-------------|-----------------|
| OFFICE-01 | Office tile map renders with walls, floors, desks, and furniture using Unicode block characters | Direct buf[(x,y)] cell manipulation; Unicode block elements (U+2580-U+259F) + box-drawing chars (U+2500-U+257F) for furniture |
| AGENT-02 | Agents rendered as 5x5 medium sprites at assigned desk positions | 5x5 grid of buf[(x,y)] cells; full-block (U+2588) + half-block (U+2580, U+2584) characters; sprite data as 2D arrays |
| AGENT-03 | Each agent displays identification label (truncated project directory or session ID) | Render label below sprite as styled text; truncate to 8 chars using Rust string slicing on char boundaries |
| AGENT-04 | Agent status is color-coded (idle=dim white, working=green, waiting=yellow, error=red) | buf.set_style(sprite_area, status_style) for whole-area tint; Modifier::DIM for idle; Color::Rgb for status colors |
| AGENT-06 | 3-6 persona variants assigned by session hash for visual variety | 6 persona variants as const arrays; session_id.as_bytes() simple hash mod 6 for deterministic assignment |
| TUI-02 | Status bar at bottom shows agent list, states, and keyboard shortcut hints | STATUS_BAR_ROWS=1 already reserved; render styled Line spans into buf at status row; existing BG_DARK background |
</phase_requirements>

---

## Summary

Phase 2 transforms the empty office skeleton into a furnished, populated room using the same `buf[(x, y)]` direct cell manipulation pattern already established in Phase 1. No new library dependencies are required — everything is achievable with ratatui 0.30's existing buffer and style APIs.

The key technical insight is that sprites, furniture, and the status bar are all rendered as direct buffer writes. Each sprite is a 5x5 const array of `(symbol: &str, fg: Color, bg: Color)` tuples rendered cell-by-cell. Status tinting uses `buf.set_style(area, Style)` — a single call that overwrites all foreground colors in a rectangular area, enabling whole-sprite color-coding without re-drawing the sprite. The status bar is a pre-computed `Line` of styled `Span` segments written into the reserved bottom row.

The office layout uses a fixed inner cluster (approximately 60 characters wide) centered horizontally within the terminal. Furniture characters come from the Unicode Block Elements range (U+2580-U+259F) and Box Drawing range (U+2500-U+257F). The 6 persona variants are static const arrays selected deterministically from the session's string hash modulo 6, ensuring the same agent always gets the same sprite across restarts.

**Primary recommendation:** Extend `render_office()` with three new sub-calls — `render_furniture()`, `render_agents()`, and `render_status_bar()` — each taking `(area: Rect, buf: &mut Buffer, agents: &[AgentState])`. Add an `AgentState` struct and `AgentStatus` enum to `app.rs`, with a `Vec<AgentState>` field on `App`. Persona variants are defined as module-level const arrays in a new `render/sprites.rs` file.

---

## Standard Stack

### Core
| Library | Version | Purpose | Why Standard |
|---------|---------|---------|--------------|
| ratatui | 0.30.0 | Buffer cell manipulation, style/color, Line/Span text rendering | Already a dependency; all required APIs confirmed present |
| crossterm | 0.28.x | Terminal backend (no changes needed for Phase 2) | Already a dependency; no new events needed |

### Supporting
| Library | Version | Purpose | When to Use |
|---------|---------|---------|-------------|
| (none new) | — | Phase 2 requires zero new Cargo dependencies | All rendering via ratatui's existing buffer API |

### Alternatives Considered
| Instead of | Could Use | Tradeoff |
|------------|-----------|----------|
| Direct buf cell writes for sprites | Paragraph/Block widgets | Widgets can't render pixel-level block art; direct cell write is the only correct approach |
| `buf.set_style(area, style)` for tinting | Re-render sprite with tint baked in | set_style is a single O(w*h) pass over the sprite rect; re-rendering would duplicate all sprite data |
| Simple `str.as_bytes()` hash mod 6 for persona | sha2/md5 crate | Stdlib byte sum hash is deterministic, fast, and requires no dependencies; cryptographic hashing is overkill |

**No new dependencies needed.**

---

## Architecture Patterns

### Recommended Project Structure
```
src/
├── app.rs           # Add: AgentStatus enum, AgentState struct, Vec<AgentState> on App
├── palette.rs       # Add: STATUS_WORKING, STATUS_WAITING, STATUS_ERROR, STATUS_IDLE + furniture colors
├── render/
│   ├── mod.rs       # Pass agents slice into office::render_office()
│   ├── office.rs    # Add: render_furniture(), render_agents(), render_status_bar()
│   ├── sprites.rs   # New: PERSONA array of 6 sprite definitions (5x5 const arrays)
│   ├── splash.rs    # Unchanged
│   └── too_small.rs # Unchanged
└── lib.rs           # Unchanged
```

### Pattern 1: AgentState Data Model
**What:** Lightweight plain data struct — no arc/mutex needed since Phase 2 is single-threaded static data.
**When to use:** Defined in `app.rs`, passed by reference into render functions. Field layout matches requirements exactly.
**Example:**
```rust
// src/app.rs
use ratatui::style::Color;

#[derive(Debug, Clone, PartialEq)]
pub enum AgentStatus {
    Idle,
    Working,
    Waiting,
    Error,
}

#[derive(Debug, Clone)]
pub struct AgentState {
    /// Last segment of project path, e.g. "vibe-agent-office"
    pub project_name: String,
    /// Current visual status
    pub status: AgentStatus,
    /// Persona index (0-5), derived from project_name hash mod 6
    pub persona: usize,
}

impl AgentState {
    /// Derive persona index deterministically from project name.
    /// Simple byte-sum hash mod 6 — stable, no dependencies.
    pub fn persona_from_name(name: &str) -> usize {
        let sum: usize = name.bytes().map(|b| b as usize).sum();
        sum % 6
    }

    /// Truncated label for display below sprite (max 8 chars, char-boundary safe).
    pub fn label(&self) -> &str {
        let s = &self.project_name;
        let max = 8;
        if s.chars().count() <= max {
            s
        } else {
            // Find byte position of 8th char boundary
            let end = s.char_indices().nth(max).map(|(i, _)| i).unwrap_or(s.len());
            &s[..end]
        }
    }
}
```

### Pattern 2: Sprite Definition as Const Data
**What:** Each persona is a 5x5 array of cell descriptors. A cell descriptor is a `(symbol, persona_fg, persona_bg)` tuple. Status tinting is applied as a post-render pass using `buf.set_style`.
**When to use:** All 6 personas defined as module-level data in `render/sprites.rs`. Rendering iterates over the 2D array.
**Example:**
```rust
// src/render/sprites.rs
use ratatui::style::Color;

/// A single sprite cell: (symbol, foreground, background)
pub type SpriteCell = (&'static str, Color, Color);

/// 5 rows x 5 columns per sprite
pub type Sprite = [[SpriteCell; 5]; 5];

/// Transparent cell — floor shows through
pub const EMPTY: SpriteCell = (" ", Color::Reset, Color::Reset);

// Full block (U+2588), half blocks (U+2580 upper, U+2584 lower)
pub const FULL: &str  = "\u{2588}"; // █
pub const UPPER: &str = "\u{2580}"; // ▀
pub const LOWER: &str = "\u{2584}"; // ▄

/// Render sprite at (x0, y0) in buffer
pub fn render_sprite(sprite: &Sprite, x0: u16, y0: u16, buf: &mut ratatui::buffer::Buffer) {
    for (row, cells) in sprite.iter().enumerate() {
        for (col, (sym, fg, bg)) in cells.iter().enumerate() {
            let x = x0 + col as u16;
            let y = y0 + row as u16;
            if buf.area().contains(ratatui::layout::Position::new(x, y)) {
                buf[(x, y)]
                    .set_symbol(sym)
                    .set_style(ratatui::style::Style::default().fg(*fg).bg(*bg));
            }
        }
    }
}
```

### Pattern 3: Whole-Sprite Status Tinting via buf.set_style
**What:** After rendering the sprite, call `buf.set_style(sprite_rect, status_style)` to overwrite only the foreground color of all non-empty cells in the sprite area. This is the single most important pattern for AGENT-04.
**When to use:** After every sprite render call. The tint overwrites fg but leaves bg and symbol intact.
**Example:**
```rust
// Source: https://docs.rs/ratatui/latest/ratatui/buffer/struct.Buffer.html
use ratatui::{layout::Rect, style::{Color, Modifier, Style}};

pub fn status_style(status: &AgentStatus) -> Style {
    match status {
        AgentStatus::Idle    => Style::default().fg(Color::Gray).add_modifier(Modifier::DIM),
        AgentStatus::Working => Style::default().fg(Color::Rgb(0x40, 0xE0, 0x60)), // bright green
        AgentStatus::Waiting => Style::default().fg(Color::Rgb(0xF0, 0xC0, 0x20)), // warm yellow
        AgentStatus::Error   => Style::default().fg(Color::Rgb(0xE0, 0x40, 0x40)), // bright red
    }
}

// After render_sprite(sprite, x0, y0, buf):
let sprite_rect = Rect::new(x0, y0, 5, 5);
buf.set_style(sprite_rect, status_style(&agent.status));
// Note: set_style only changes fg on cells that already have a symbol set;
// transparent (EMPTY) cells should use Color::Reset so they aren't tinted.
```

**Important caveat:** `buf.set_style` overwrites fg on ALL cells in the rect including background floor cells. Transparent sprite cells must be rendered as `Color::Reset` fg so tinting doesn't corrupt the checkerboard beneath. Alternatively, skip cells where `symbol == " "` by not rendering EMPTY cells at all.

### Pattern 4: Fixed-Width Office Furniture Cluster
**What:** The furniture cluster has a fixed logical width (~60 chars). It is horizontally centered in the terminal area. This keeps sprites at predictable coordinates regardless of terminal width.
**When to use:** Calculate `cluster_x0 = area.x + (area.width.saturating_sub(CLUSTER_WIDTH)) / 2` once per frame.
**Example:**
```rust
// src/render/office.rs (new constant)
const CLUSTER_WIDTH: u16  = 62;  // fixed width of furniture zone
const CLUSTER_HEIGHT: u16 = 16;  // fixed height of furniture zone

pub fn render_furniture(area: Rect, buf: &mut Buffer) {
    // Center the furniture cluster horizontally, position below back wall
    let x0 = area.x + (area.width.saturating_sub(CLUSTER_WIDTH)) / 2;
    let y0 = area.y + 3; // below 3-row back wall
    // ... render desks, meeting table, whiteboard at offsets from x0, y0
}
```

### Pattern 5: Status Bar with Styled Spans
**What:** The reserved bottom row is filled with a `Line` of styled `Span` segments. Render the `Line` using `Line::render(rect, buf)` (since ratatui 0.26, `Line` implements `Widget`).
**When to use:** In a new `render_status_bar()` function called from `render_office()`.
**Example:**
```rust
// Source: https://docs.rs/ratatui/latest/ratatui/text/struct.Line.html
use ratatui::{
    layout::Rect,
    style::{Color, Style, Modifier},
    text::{Line, Span},
    widgets::Widget,
};
use crate::palette;

pub fn render_status_bar(area: Rect, buf: &mut Buffer, agents: &[AgentState]) {
    let working = agents.iter().filter(|a| a.status == AgentStatus::Working).count();
    let waiting = agents.iter().filter(|a| a.status == AgentStatus::Waiting).count();
    let idle    = agents.iter().filter(|a| a.status == AgentStatus::Idle).count();
    let error   = agents.iter().filter(|a| a.status == AgentStatus::Error).count();

    let overflow = agents.len().saturating_sub(8);

    let mut spans = vec![
        Span::styled(" Office Minions ", Style::default().fg(palette::ACCENT).add_modifier(Modifier::BOLD)),
        Span::raw("| "),
        Span::styled(format!("{} working", working), Style::default().fg(Color::Rgb(0x40, 0xE0, 0x60))),
        Span::raw("  "),
        Span::styled(format!("{} waiting", waiting), Style::default().fg(Color::Rgb(0xF0, 0xC0, 0x20))),
        Span::raw("  "),
        Span::styled(format!("{} idle", idle),    Style::default().fg(Color::Gray)),
        Span::raw("  "),
    ];

    if error > 0 {
        spans.push(Span::styled(format!("{} error", error), Style::default().fg(Color::Rgb(0xE0, 0x40, 0x40))));
        spans.push(Span::raw("  "));
    }

    if overflow > 0 {
        spans.push(Span::styled(format!("+{} more", overflow), Style::default().fg(Color::DarkGray)));
        spans.push(Span::raw("  "));
    }

    spans.push(Span::raw("| "));
    spans.push(Span::styled("q:quit", Style::default().fg(Color::DarkGray)));

    let line = Line::from(spans);
    let status_rect = Rect::new(area.x, area.bottom().saturating_sub(1), area.width, 1);
    line.render(status_rect, buf);
}
```

### Pattern 6: Desk Layout Coordinate System
**What:** Two rows of 4 desks, facing each other. Top row at `y_top`, bottom row at `y_bottom`. 8 desk slots with fixed horizontal stride. Agent sprites are rendered on the opposite side of the desk from the aisle.
**When to use:** Pre-compute all 8 desk positions as `(desk_x, desk_y, sprite_x, sprite_y)` tuples at the start of `render_agents()`.

```
Layout diagram (y increases downward):

  y_wall: [back wall - 3 rows]
  y_deco: [whiteboard on back wall, meeting table centered]
  y_sprite_top: [top-row sprites]    <- sprite row (agent faces DOWN toward desk)
  y_desk_top:   [top-row desks]
  y_aisle:      [center aisle]
  y_desk_bot:   [bottom-row desks]
  y_sprite_bot: [bottom-row sprites] <- sprite row (agent faces UP toward desk)
  y_label_bot:  [bottom-row labels]
  y_floor_end:  [break area / plants]
  y_status:     [status bar - 1 row]
```

### Anti-Patterns to Avoid
- **Rendering sprites with absolute terminal coordinates:** Always compute sprite position relative to the centered cluster origin (`x0`, `y0`). Hard-coded coordinates break on terminal resize.
- **Applying status tint before rendering sprite:** The sprite must be rendered first so cells have symbols, then `buf.set_style` overwrites fg. Order matters.
- **Using `String::len()` for label truncation:** Byte length != char count for Unicode. Use `chars().count()` and `char_indices()` for safe 8-char truncation.
- **Storing persona colors inside AgentState:** Persona is an index (0-5); the actual colors are looked up from the PERSONA const array at render time. This keeps `AgentState` data-only.
- **One giant `render_office()` function:** Phase 1's `render_office()` is already 105 lines. Phase 2 adds significant complexity — split into `render_furniture()`, `render_agents()`, `render_status_bar()` called from `render_office()`.

---

## Don't Hand-Roll

| Problem | Don't Build | Use Instead | Why |
|---------|-------------|-------------|-----|
| Whole-area color tinting | Loop over cells manually setting fg | `buf.set_style(rect, Style)` | Built-in, O(w*h), handles boundary clipping |
| Text-with-styles at position | Raw cell writes char-by-char | `Line::render(rect, buf)` | Handles wide chars, Unicode width, alignment |
| Status color enum | Color strings/maps | `Color::Rgb(r, g, b)` constants in palette.rs | Central, type-safe, already the project pattern |
| Session ID -> persona mapping | uuid or hash crate | Byte-sum mod 6 using stdlib | Zero dependencies, deterministic, sufficient |

**Key insight:** The entire sprite system is table-driven const data. Complex procedural rendering is unnecessary — 6 const sprite arrays cover all personas.

---

## Common Pitfalls

### Pitfall 1: buf.set_style Tints Floor Cells Under Transparent Sprite Pixels
**What goes wrong:** After applying the idle `Modifier::DIM` tint to the 5x5 sprite rect, floor checkerboard cells that "show through" empty sprite pixels also get dimmed.
**Why it happens:** `buf.set_style(rect, style)` applies unconditionally to all cells in the rect, including floor cells beneath transparent sprite positions.
**How to avoid:** Two options: (A) Skip rendering EMPTY sprite cells entirely — leave floor cells untouched, then only tint non-empty cells individually. (B) Apply tinting per-cell inside `render_sprite()` rather than as a post-pass. Option A (selective rendering) is simpler.
**Warning signs:** Checkerboard pattern shows dim artifacts in 5x5 blocks where idle agents sit.

### Pitfall 2: Sprite Width Collides With Adjacent Sprites or Walls
**What goes wrong:** 5x5 sprites at 8 desks in a ~60-char cluster require minimum: `8 * (5 sprite + 1 gap) = 48` chars plus padding. If the cluster width is too narrow, sprites overlap.
**Why it happens:** Desk spacing arithmetic error — padding between desks must account for label width (8 chars) wider than sprite width (5 chars).
**How to avoid:** Desk stride = `max(sprite_width, label_width) + gap = max(5, 8) + 2 = 10` chars per desk slot. 4 desks per row = `4 * 10 = 40` chars min per row. Cluster width of 62 gives comfortable margins.
**Warning signs:** Visual overlap between adjacent sprites; sprite cells written outside buffer bounds (will panic with out-of-bounds check or silently wrap).

### Pitfall 3: Label Truncation Breaks on Multi-byte UTF-8 Characters
**What goes wrong:** Rust `&str[..8]` panics if byte index 8 falls inside a multi-byte character (e.g., a project name with accented chars).
**Why it happens:** Project directory names can contain non-ASCII characters (uncommon but valid on all platforms).
**How to avoid:** Always use `char_indices()` to find the byte boundary of the Nth character. The `AgentState::label()` pattern shown above handles this correctly.
**Warning signs:** Thread panic with "byte index N is not a char boundary".

### Pitfall 4: Persona Hash Not Stable Across Data Structure Changes
**What goes wrong:** Adding fields to `AgentState` or changing hashing logic causes agents to be re-assigned different personas between runs.
**Why it happens:** If persona is computed from `AgentState` struct hash rather than just the project name string.
**How to avoid:** Always derive persona exclusively from `project_name` string bytes (the stable identifier), never from the full struct.
**Warning signs:** Same agent gets different sprite on restart.

### Pitfall 5: Status Bar Row Off-by-One Overwrites Last Floor Row
**What goes wrong:** Status bar is rendered at `area.bottom() - 1` but Phase 1's `render_office()` uses `y1 = area.bottom().saturating_sub(STATUS_BAR_ROWS)` as the floor's exclusive end. If `STATUS_BAR_ROWS` is not consistently `1`, the floor renders over the status bar or vice versa.
**Why it happens:** Both functions independently calculate the status bar row. A mismatch creates overlap.
**How to avoid:** Make `STATUS_BAR_ROWS` a `pub const` in `office.rs` used by both the floor loop and `render_status_bar()`. It is already defined in Phase 1 — just make it `pub`.
**Warning signs:** Status bar text is overwritten by floor tiles, or bottom floor row is blank.

---

## Code Examples

Verified patterns from official sources:

### buf.set_style Area Tinting (Confirmed in ratatui docs)
```rust
// Source: https://docs.rs/ratatui/latest/ratatui/buffer/struct.Buffer.html
// "Set the style of all cells in the given area"
buf.set_style(Rect::new(x0, y0, 5, 5), Style::default().fg(Color::Rgb(0x40, 0xE0, 0x60)));
```

### Modifier::DIM for Idle Agents
```rust
// Source: https://docs.rs/ratatui/latest/ratatui/style/struct.Modifier.html
use ratatui::style::{Modifier, Style};
let idle_style = Style::default().add_modifier(Modifier::DIM).fg(ratatui::style::Color::Gray);
// Or using Stylize trait:
// let idle_style = Style::default().dim().fg(Color::Gray);
```

### Line::render for Status Bar
```rust
// Source: https://docs.rs/ratatui/latest/ratatui/text/struct.Line.html
// Line implements Widget since ratatui 0.26
use ratatui::{text::Line, widgets::Widget};
let line = Line::from(vec![span1, span2, span3]);
line.render(status_rect, buf);
```

### buf[(x, y)] Index Operator
```rust
// Source: https://docs.rs/ratatui/latest/ratatui/buffer/struct.Buffer.html
// Panics if out of bounds — always check buf.area().contains(pos) first
buf[(x, y)].set_symbol("█").set_style(Style::default().fg(Color::Rgb(0x80, 0x60, 0x40)));
```

### Unicode Block Characters Reference
```rust
// Block Elements (U+2580-U+259F) — confirmed from Unicode standard
const UPPER_HALF:  &str = "\u{2580}"; // ▀ foreground = top pixel, bg = bottom pixel
const LOWER_HALF:  &str = "\u{2584}"; // ▄ foreground = bottom pixel, bg = top pixel
const FULL_BLOCK:  &str = "\u{2588}"; // █ solid fill
const LIGHT_SHADE: &str = "\u{2591}"; // ░ 25% fill — good for dim/idle visual
const MED_SHADE:   &str = "\u{2592}"; // ▒ 50% fill
const DARK_SHADE:  &str = "\u{2593}"; // ▓ 75% fill
const LOWER_QTR:   &str = "\u{2582}"; // ▂ lower quarter block — good for desk surfaces
const QUAD_LL:     &str = "\u{2596}"; // ▖ quadrant lower-left
const QUAD_LR:     &str = "\u{2597}"; // ▗ quadrant lower-right
const QUAD_UL:     &str = "\u{2598}"; // ▘ quadrant upper-left
const QUAD_UR:     &str = "\u{259D}"; // ▝ quadrant upper-right

// Box Drawing (U+2500-U+257F) — useful for desk frames and whiteboard borders
const H_LIGHT:  &str = "\u{2500}"; // ─ horizontal light
const V_LIGHT:  &str = "\u{2502}"; // │ vertical light
const TL_LIGHT: &str = "\u{250C}"; // ┌ top-left corner
const TR_LIGHT: &str = "\u{2510}"; // ┐ top-right corner
const BL_LIGHT: &str = "\u{2514}"; // └ bottom-left corner
const BR_LIGHT: &str = "\u{2518}"; // ┘ bottom-right corner
const H_DOUBLE: &str = "\u{2550}"; // ═ horizontal double — retro/boxy feel
const V_DOUBLE: &str = "\u{2551}"; // ║ vertical double
```

### Persona Selection Pattern
```rust
// src/render/sprites.rs
pub fn select_persona(project_name: &str) -> usize {
    // Stable byte-sum hash — no dependencies, deterministic
    let sum: usize = project_name.bytes().map(|b| b as usize).sum();
    sum % 6
}
```

---

## Office Layout Design

### Spatial Budget (80x24 terminal, minimum supported)
```
Row 0:    Back wall top edge (▀ in WALL_TOP over WALL_FACE bg)
Row 1:    Back wall face (█ WALL_FACE)
Row 2:    Back wall shadow / transition row
Row 3:    Whiteboard on back wall + decorations (clock, sign)
Row 4-5:  Top-row sprites (5 tall) + meeting table area
Row 5-8:  Top-row sprites continued / desks
Row 9:    Top-row desk surfaces
Row 10:   Center aisle
Row 11:   Bottom-row desk surfaces
Row 12-16: Bottom-row sprites (5 tall)
Row 17:   Bottom-row labels
Row 18-21: Break area (plants, water cooler, rug)
Row 22:   Floor bottom margin / decorations
Row 23:   Status bar
```

### Desk Slot Stride Calculation
- Sprite width: 5 chars
- Label width: 8 chars (max)
- Slot width = max(5, 8) + 2 gap = 10 chars per slot
- 4 slots per row = 40 chars
- Cluster padded to 62 chars: `(62 - 40) / 2 = 11` chars padding each side
- Aisle center at x = 31 relative to cluster origin

### Desk Visual (4 chars wide, 1 row tall)
```
┌──┐   (box-drawing corners + horizontal)
```
Or simpler solid desk using block chars:
```
████   (4 full blocks in desk color, e.g., warm brown)
```

---

## Sprite Design Reference

### 5x5 Grid Convention
```
Row 0: ....  <- top (above head or hat)
Row 1: .██.  <- head (full/half blocks, hair color in fg)
Row 2: .()  <- face row (eyes as text chars in fg)
Row 3: .██.  <- body/shirt (shirt color in fg)
Row 4: ████  <- bottom / legs (pants color)
```

Each cell = 1 terminal character = 1 column wide, 1 row tall.

### Half-Block Technique for 2-Tone Rows
Using `▀` (U+2580): fg color = top half pixel, bg color = bottom half pixel.
This allows two distinct colors within a single terminal row — useful for hair-over-forehead or shirt-over-belt details.

### Status Eye Characters
| Status | Eye Symbol | Notes |
|--------|-----------|-------|
| Idle | `--` | Two hyphens — sleepy, half-closed |
| Working | `··` | Middle dots (U+00B7) or period chars — focused |
| Waiting | `oo` | Lowercase o — wide open, alert |
| Error | `XX` | Uppercase X — distressed / crossed out |

Eye characters are rendered as the symbol of specific face-row cells, with fg color matching the sprite's skin tone color.

### Palette Additions Needed (palette.rs)
```rust
// Agent status colors
pub const STATUS_WORKING: Color = Color::Rgb(0x40, 0xE0, 0x60); // bright green
pub const STATUS_WAITING: Color = Color::Rgb(0xF0, 0xC0, 0x20); // warm yellow
pub const STATUS_ERROR:   Color = Color::Rgb(0xE0, 0x40, 0x40); // bright red
pub const STATUS_IDLE:    Color = Color::Gray;                   // dim gray

// Furniture colors (Claude's discretion — retro palette)
pub const DESK_SURFACE: Color = Color::Rgb(0x80, 0x60, 0x30);   // warm brown desk
pub const DESK_FRONT:   Color = Color::Rgb(0x60, 0x48, 0x20);   // darker desk edge
pub const WHITEBOARD:   Color = Color::Rgb(0xE8, 0xE8, 0xF0);   // near-white board
pub const MEETING_TBL:  Color = Color::Rgb(0x70, 0x50, 0x28);   // medium brown table
pub const PLANT_GREEN:  Color = Color::Rgb(0x30, 0xA0, 0x40);   // saturated plant green
pub const FLOOR_RUG:    Color = Color::Rgb(0x80, 0x40, 0x80);   // retro purple rug
```

---

## State of the Art

| Old Approach | Current Approach | When Changed | Impact |
|--------------|------------------|--------------|--------|
| Sprite as string slice array | Sprite as typed const 2D array | Phase 2 design | Type-safe, IDE-navigable, no parsing |
| Color in AgentState struct | Color in palette.rs constants, index in AgentState | Phase 2 design | Single source of truth for colors |
| Status bar via Paragraph widget | Status bar via Line::render (line implements Widget directly) | ratatui 0.26 | Simpler, no Paragraph wrapper needed |

**Relevant deprecations from Phase 1 research (still applies):**
- `block::Title`: Deprecated in ratatui 0.29. Use `Line` for block titles.
- `impl WidgetRef for Type`: Reversed in ratatui 0.30. Use `impl Widget for &Type`.

---

## Open Questions

1. **Half-block cross-terminal rendering fidelity**
   - What we know: STATE.md flags this as a known concern — "Final sprite character set (full-block + half-blocks only) should be cross-terminal validated during Phase 2 before full sprite set is committed"
   - What's unclear: Whether half-block (▀, ▄) characters render cleanly in macOS Terminal.app, iTerm2, and Warp with correct vertical alignment relative to font metrics
   - Recommendation: Validate all 6 persona sprites in at least 2 terminals (macOS Terminal.app + iTerm2) before finalizing. Fallback to full-block-only sprites if half-blocks show pixel gaps.

2. **CLUSTER_WIDTH vs. actual minimum terminal width**
   - What we know: Min terminal guard is 60x20 (code) / 80x24 (user-facing). Furniture cluster is designed for ~62 chars wide.
   - What's unclear: Whether 62-char cluster fits comfortably at 60-char minimum terminal width with side walls (2 cols each = 4 total) consuming `60 - 4 = 56` chars of interior space.
   - Recommendation: Set CLUSTER_WIDTH = 52 to fit within 56-char interior at minimum terminal size. Recheck with a 62-wide terminal against the 80-wide design target.

3. **Modifier::DIM behavior across terminal emulators**
   - What we know: DIM is a standard ANSI modifier but its visual effect (brightness reduction) varies by terminal.
   - What's unclear: Whether DIM alone is sufficiently visible for "idle" status, or whether a grayer fg color is also needed.
   - Recommendation: Combine both: `Style::default().fg(Color::Gray).add_modifier(Modifier::DIM)` for maximum idle readability. The double-encoding (DIM modifier + gray fg) ensures idle is visible even in terminals where DIM has no effect.

---

## Validation Architecture

### Test Framework
| Property | Value |
|----------|-------|
| Framework | Rust built-in `#[test]` (cargo test) |
| Config file | none — cargo discovers tests in `tests/` automatically |
| Quick run command | `cargo test` |
| Full suite command | `cargo test -- --include-ignored` |

### Phase Requirements -> Test Map
| Req ID | Behavior | Test Type | Automated Command | File Exists? |
|--------|----------|-----------|-------------------|-------------|
| OFFICE-01 | Furniture cells appear in expected positions after render | unit | `cargo test test_furniture_renders` | ❌ Wave 0 |
| OFFICE-01 | Desk cells use desk-color palette constants | unit | `cargo test test_desk_colors` | ❌ Wave 0 |
| AGENT-02 | Sprite rendered at correct (x, y) from desk position | unit | `cargo test test_sprite_position` | ❌ Wave 0 |
| AGENT-02 | All 5x5 sprite cells are non-empty after render | unit | `cargo test test_sprite_5x5_coverage` | ❌ Wave 0 |
| AGENT-03 | Label truncated to max 8 chars | unit | `cargo test test_label_truncation` | ❌ Wave 0 |
| AGENT-03 | Label appears below sprite in buffer | unit | `cargo test test_label_position` | ❌ Wave 0 |
| AGENT-04 | Working status applies green fg to sprite area | unit | `cargo test test_status_tint_working` | ❌ Wave 0 |
| AGENT-04 | Idle status applies DIM modifier to sprite area | unit | `cargo test test_status_tint_idle` | ❌ Wave 0 |
| AGENT-04 | Error status applies red fg to sprite area | unit | `cargo test test_status_tint_error` | ❌ Wave 0 |
| AGENT-06 | persona_from_name returns 0-5 for all inputs | unit | `cargo test test_persona_range` | ❌ Wave 0 |
| AGENT-06 | Same name always returns same persona (stability) | unit | `cargo test test_persona_stable` | ❌ Wave 0 |
| AGENT-06 | All 6 persona values reachable across varied inputs | unit | `cargo test test_persona_coverage` | ❌ Wave 0 |
| TUI-02 | Status bar row contains "q:quit" text | unit | `cargo test test_status_bar_quit_hint` | ❌ Wave 0 |
| TUI-02 | Status bar shows working count in green | unit | `cargo test test_status_bar_working_color` | ❌ Wave 0 |
| TUI-02 | Overflow indicator appears when agents > 8 | unit | `cargo test test_status_bar_overflow` | ❌ Wave 0 |

### Sampling Rate
- **Per task commit:** `cargo test`
- **Per wave merge:** `cargo test -- --include-ignored`
- **Phase gate:** Full suite green before `/gsd:verify-work`

### Wave 0 Gaps
- [ ] `tests/render_tests.rs` — extend with furniture, sprite, and status bar tests (file exists from Phase 1; add new test functions)
- [ ] `src/render/sprites.rs` — new file; test coverage via render_tests.rs integration tests
- [ ] `src/app.rs` — AgentState struct and AgentStatus enum (add to existing file; covered by new tests)

*(Existing `tests/render_tests.rs` and `tests/app_tests.rs` from Phase 1 remain valid. Wave 0 work is additive.)*

---

## Sources

### Primary (HIGH confidence)
- https://docs.rs/ratatui/latest/ratatui/buffer/struct.Buffer.html — `set_style(area, style)` API confirmed; index operator `buf[(x,y)]` confirmed
- https://docs.rs/ratatui/latest/ratatui/style/struct.Modifier.html — `Modifier::DIM`, `BOLD` and bitflag combination confirmed
- https://docs.rs/ratatui/latest/ratatui/style/enum.Color.html — `Color::Rgb(u8,u8,u8)`, `Color::Gray`, `Color::Reset` variants confirmed
- https://docs.rs/ratatui/latest/ratatui/text/struct.Line.html — `Line` implements `Widget`; `line.render(rect, buf)` confirmed since ratatui 0.26
- https://symbl.cc/en/unicode/blocks/block-elements/ — Full Unicode Block Elements U+2580-U+259F character listing with code points

### Secondary (MEDIUM confidence)
- https://ratatui.rs/recipes/render/display-text/ — Line/Span/Text hierarchy and rendering patterns
- https://docs.rs/ratatui/latest/ratatui/style/trait.Stylize.html — `.dim()` shorthand on Style confirmed

### Tertiary (LOW confidence — flag for validation)
- Half-block character rendering fidelity across macOS terminal emulators — unverified across terminals, flagged in Open Questions
- Modifier::DIM visual effect consistency across terminal emulators — behavioral variation noted; mitigation documented

---

## Metadata

**Confidence breakdown:**
- Standard stack: HIGH — no new dependencies; all ratatui 0.30 APIs confirmed from official docs
- Architecture: HIGH — direct extension of Phase 1 patterns (buf cell writes, Widget impl, palette module)
- Unicode characters: HIGH — code points verified from Unicode standard charts
- Sprite design approach: HIGH — 2D const array pattern is idiomatic Rust; half-block technique confirmed from ratatui examples
- Status tinting via buf.set_style: HIGH — API confirmed from official docs
- Layout arithmetic: MEDIUM — cluster width / desk stride math is logical but must be validated visually during implementation
- Pitfall about half-block rendering: LOW/MEDIUM — noted as cross-terminal concern in STATE.md; must validate during implementation

**Research date:** 2026-03-12
**Valid until:** 2026-04-12 (ratatui is actively developed; recheck if 0.31 releases)
