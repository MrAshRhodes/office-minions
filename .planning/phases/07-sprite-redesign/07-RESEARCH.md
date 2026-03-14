# Phase 7: Sprite Redesign - Research

**Researched:** 2026-03-14
**Domain:** Rust const sprite art, ASCII pixel-art techniques, terminal rendering layout math
**Confidence:** HIGH

## Summary

Phase 7 replaces the 6 existing 5x5 sprites with 30 office-worker personas (plus Easter eggs) at 7x7 resolution. Every sprite is authored as a Rust `const` array of `SpriteCell` triples — a `(&'static str, Color, Color)` encoding a Unicode block character, foreground colour, and background colour. The project has a mature, well-understood rendering pipeline; this phase is primarily an art expansion + layout recalculation, not an architectural change.

The existing codebase is the authoritative reference for this phase. All patterns are established (type aliases, macros, array layout, rendering functions) and simply need to scale from `[5; 5]` to `[7; 7]` dimensions. The persona assignment mechanism changes from a deterministic hash `% 6` to a shuffled-pool draw at session start, keeping determinism within a session via session-seeded shuffle.

The dominant risk is compilation cost and compile-time array size: 30 personas × 5 pose variants (idle, working, waiting, walk-1, walk-2) × 8 blink-eligible poses (idle+blink, working+blink, waiting+blink) = a large but fully const data section. Rust const evaluation handles this well; the main concern is that `sprites.rs` will grow to ~3,000–5,000 lines. This is acceptable per the locked decision to keep all sprites in one file.

**Primary recommendation:** Extend the existing patterns exactly — `Sprite` alias expands to `[[SpriteCell; 7]; 7]`, `blink_sprite!` macro eye positions update to row 2 col 2 and col 4 (see grid layout below), layout constants recalculate from 5→7 width/height, persona pool expands to 30 + Easter eggs. No new libraries required.

---

<user_constraints>
## User Constraints (from CONTEXT.md)

### Locked Decisions

**Persona pool & assignment**
- 30 pre-baked office worker personas (up from 6), all reimagined from scratch — no carry-over from v1.0 designs
- Diverse skin tones, hair styles, and body types across the pool — feels like a real team
- Office worker accessories for silhouette distinctness: headsets, coffee mugs, ties, badge lanyards, rolled sleeves, messenger bags, etc.
- Random unique assignment per session: shuffle the 30-persona pool at launch, assign from it so no two agents get the same persona within a session
- Deterministic within a session (seed from session state) so agents keep their look while running

**Art style**
- Mix of three 32-bit game console styles across the 30 personas: ~10 SNES/GBA chibi, ~10 Genesis/Mega Drive bold, ~10 Pokemon/Earthbound quirky
- Vibrant & saturated colour palette — sprites should pop against the muted office floor/wall tones
- Dark 1-cell outlines around every sprite silhouette — uses edge columns/rows for border, classic game-sprite technique
- All sprites in a single sprites.rs file (will be large but all compile-time const data)

**Pose design**
- Full body changes across the 3 activity poses (not just eyes):
  - Idle: relaxed posture, arms down
  - Working: leaning forward, hands on keyboard area
  - Waiting: arms crossed or fidgeting
- Each pose clearly different at a glance
- Blink variants for all 3 poses (eye cells swapped to closed, same as v1.0 blink_sprite! macro approach but adapted for 7x7 eye positions)

**Walk frame design**
- 2 front-facing walk-cycle frames per persona: leg alternation + arm swings
- Frame 1: left leg forward, right arm forward. Frame 2: right leg forward, left arm forward
- Front-facing only (same camera angle as desk poses) — one set of walk frames works for all movement directions
- Consistent dark outlines matching standing poses
- No blink variants during walking — blink suppressed during walk (Phase 8 spec), saves 60 sprite definitions

**Easter egg sprites**
- ~5% chance per agent slot of being an Easter egg instead of a regular persona
- Mix of classic mascots and RPG heroes: Sonic, Mario, Link, Pikachu, Mega Man, Pac-Man, Ness, Cloud, Samus, Kirby, etc.
- "Inspired by" designs (silhouette + signature colours) rather than pixel-perfect copies
- Office-worker poses — game characters doing desk work (Mario typing, Sonic waiting impatiently, Link idling with shield by keyboard). Same 3 activity poses + 2 walk frames
- Silent surprise: no visual hint or indicator that an Easter egg is present. Users discover organically
- No duplicate Easter eggs per session — once a character is assigned, removed from the Easter egg pool for that session
- Claude decides the exact count of Easter egg personas based on what's recognizable at 7x7

**Layout updates (SPRITE-06)**
- All hardcoded 5x5 references updated to 7x7: `Sprite` type alias, `render_sprite()` loop bounds, `apply_status_tint()` loop bounds
- `SPRITE_HEIGHT` constant in speech bubble code updated from 5 to 7
- Desk slot math updated: `sprite_y_top = top_desk_y.saturating_sub(7)`, `LABEL_OFFSET` from 5 to 7
- `SLOT_WIDTH`, `CLUSTER_WIDTH`, and related spacing constants recalculated for 7-wide sprites
- `blink_sprite!` macro updated for new eye cell positions in the 7x7 grid
- `pose_sprite()` updated to index into the larger persona pool (30 + Easter eggs)

### Claude's Discretion
- Exact head-to-body proportions at 7x7 (whatever maximizes both accessory visibility and facial expression)
- Specific character concepts for all 30 office worker personas and all Easter egg personas
- Exact number of Easter egg characters (guided by what's recognizable at 7x7)
- Unicode block character usage per cell (FULL/UPPER/LOWER/EMPTY choices)
- Colour palette specifics per persona (RGB values)
- `blink_sprite!` macro eye position adaptation for 7x7

### Deferred Ideas (OUT OF SCOPE)

None — discussion stayed within phase scope
</user_constraints>

---

<phase_requirements>
## Phase Requirements

| ID | Description | Research Support |
|----|-------------|-----------------|
| SPRITE-01 | All 6 persona sprites redesigned in 32-bit game console style at 7x7 cell dimensions with per-cell RGB colours | Extend `Sprite` type alias to `[[SpriteCell; 7]; 7]`; expand to 30+ personas in `POSES` array |
| SPRITE-02 | Each persona has visually distinct silhouette (hair shape, accessory) recognizable without colour | Dark 1-cell outline pattern (FULL border cells) in edge row 0/6 and col 0/6 guarantees silhouette; accessories in rows 0-2 |
| SPRITE-03 | 3 activity poses per persona (idle, working, waiting) redesigned | Same `POSES[persona][pose]` indexing; existing `ToolActivity::pose_index()` mapping unchanged |
| SPRITE-04 | Blink variants for all 3 poses per persona | `blink_sprite!` macro extended for 7x7 eye positions; `BLINK_POSES` array scales with persona count |
| SPRITE-05 | 2 walk-cycle pose frames per persona for walking animation | New `WALK_POSES[persona][frame]` array added alongside `POSES`; no blink variants for walk frames |
| SPRITE-06 | Desk slot layout, tint loops, speech bubble offsets, and size guard updated for 7x7 dimensions | Precise constants documented in Architecture Patterns section below |
| SPRITE-07 | Rare Easter egg sprites randomly assigned with low probability (~5%) | Easter eggs stored as additional indices in the persona pool; `pose_sprite()` clamp updated |
</phase_requirements>

---

## Standard Stack

### Core

| Library | Version | Purpose | Why Standard |
|---------|---------|---------|--------------|
| ratatui | existing | Buffer/Cell rendering, Style, Color | Already the rendering engine; `Color::Rgb(r,g,b)` provides 24-bit colour |
| Rust std | — | const arrays, shuffle via session seed | All sprite data is compile-time const; shuffle needs no extra library |

### Supporting

| Library | Version | Purpose | When to Use |
|---------|---------|---------|-------------|
| None | — | — | No new dependencies required for this phase |

**Installation:**
No new packages. All sprite work is pure Rust const data in `src/render/sprites.rs`.

---

## Architecture Patterns

### 7x7 Grid Layout (Reference)

```
col:  0   1   2   3   4   5   6
row 0: [OUT][   ][   ][   ][   ][   ][OUT]   ← hair top / hat / outline
row 1: [   ][ L ][ f ][mid][ f ][ R ][   ]   ← upper face (hair sides)
row 2: [   ][eye][brw][nos][brw][eye][   ]   ← eye row ← blink_sprite! targets: [2][1] and [2][5]
row 3: [   ][   ][ m ][ u ][ t ][ h ][   ]   ← lower face / mouth
row 4: [   ][shd][   ][bdy][   ][shd][   ]   ← collar / upper body
row 5: [arm][shd][bdy][bdy][bdy][shd][arm]   ← mid body / arms
row 6: [   ][   ][ l ][ e ][ g ][ s ][   ]   ← lower body / legs (walk variants here)
```

**Key insight:** With 7 columns (0-6), edge columns 0 and 6 form the outline border. Eye cells are at `[2][1]` and `[2][5]` (symmetric). The `blink_sprite!` macro must swap those positions. Row 0 is the accessory/hair row. Rows 4-6 carry pose differentiation (arms position, leg stance).

### Recommended File Structure

```
src/render/sprites.rs          — all sprite data (single large file, per locked decision)
  ├── Type aliases & constants  — Sprite = [[SpriteCell; 7]; 7], EMPTY, FULL, UPPER, LOWER
  ├── Colour palette constants  — skin tones, hair colours, clothing, outline colours
  ├── blink_sprite! macro       — updated eye positions for 7x7
  ├── Per-persona const blocks  — PERSONA_N_IDLE / WORKING / WAITING / WALK1 / WALK2
  ├── POSES[30+E][3]            — 30 office workers + E Easter eggs × 3 activity poses
  ├── BLINK_POSES[30+E][3]      — blink variants for all 3 activity poses
  ├── WALK_POSES[30+E][2]       — 2 walk frames per persona (no blink needed)
  └── pose_sprite() / walk_sprite() — lookup helpers
```

### Pattern 1: Sprite Type Alias (Change from 5→7)

**What:** The core `Sprite` type alias and related constants must change size.
**When to use:** Everywhere `Sprite` appears — one change, all usages update.

```rust
// Source: existing src/render/sprites.rs (adapted)

/// A 7×7 grid of sprite cells.
pub type Sprite = [[SpriteCell; 7]; 7];
```

### Pattern 2: blink_sprite! Macro (Updated Eye Positions)

**What:** Macro now targets row 2 (not row 1) and columns 1 and 5 (not 1 and 3) for 7x7 eyes.
**When to use:** All BLINK_POSES definitions.

```rust
// Source: existing src/render/sprites.rs (adapted for 7x7)

macro_rules! blink_sprite {
    ($base:expr) => {{
        let mut s = $base;
        // row 2 col 1: left eye
        s[2][1].0 = EYE_BLINK;
        // row 2 col 5: right eye
        s[2][5].0 = EYE_BLINK;
        s
    }};
}
```

### Pattern 3: render_sprite Loop Bounds (5→7)

**What:** The inner loops in `render_sprite` and `apply_status_tint` are driven by the array dimension, not hardcoded numbers — but `apply_status_tint` explicitly uses `0..5u16`. Both must update.
**When to use:** These two functions in `sprites.rs`.

```rust
// render_sprite: no change needed — sprite.iter().enumerate() adapts automatically

// apply_status_tint: change hardcoded 5 to 7
for row in 0..7u16 {
    for col in 0..7u16 {
        // ...
    }
}
```

### Pattern 4: Layout Constants (office.rs)

**What:** All desk slot math derives from sprite width and height. Changing 5→7 requires recalculating every dependent constant.
**When to use:** `src/render/office.rs` constants block.

Current values → required new values:

| Constant | Current | New | Formula |
|----------|---------|-----|---------|
| `SLOT_WIDTH` | 11 | 13 | sprite_width(7) + gap(6) — keeps label centering room |
| `CLUSTER_WIDTH` | 44 | 52 | 4 desks × SLOT_WIDTH(13) = 52 |
| `LABEL_OFFSET` | 5 | 7 | = sprite height (render label below 7-row sprite) |
| `sprite_y_top` calculation | `.saturating_sub(5)` | `.saturating_sub(7)` | sprite now 7 rows tall |
| `SPRITE_HEIGHT` in render_speech_bubble | 5 | 7 | const inside the function |

**Note on SLOT_WIDTH:** The current formula is `sprite_width(5) + gap(6) = 11`. For 7-wide sprites, bumping gap to 6 gives `SLOT_WIDTH = 13`. The gap is not strictly required to equal 6; it only needs to accommodate the label text (max 8 chars). A gap of 6 still provides centering headroom. Verify against terminal width minimum (`MIN_WIDTH = 60`): 4 slots × 13 = 52 + 2×WALL_COLS(2) = 56. Still fits with room to spare.

```rust
// Source: src/render/office.rs (existing, adapted)
const CLUSTER_WIDTH: u16 = 52;   // 4 × 13
const SLOT_WIDTH: u16 = 13;      // 7 + 6
const LABEL_OFFSET: u16 = 7;     // matches sprite height
// sprite_y_top = top_desk_y.saturating_sub(7);   ← in desk_slots()
// SPRITE_HEIGHT const inside render_speech_bubble = 7
```

### Pattern 5: Persona Pool Shuffle (app.rs)

**What:** Replace `persona_from_name(name) % 6` with a session-seeded shuffle of the 30-element pool. The `AgentState.persona` field stays as `usize` — just expands its range.
**When to use:** `App::new()` initialization, `AgentState::from_session()`.

```rust
// Seed the shuffle from a stable session property (e.g. current UNIX timestamp truncated,
// or a hash of the watch_dir path). Produce a Vec<usize> of shuffled indices 0..30.
// Store the shuffled pool in App; assign from it sequentially as agents appear.
// Easter egg roll: before assigning from the office worker pool, roll a random u8;
// if < 13 (5% of 255), pull from Easter egg pool instead (no duplicate per session).

// AgentState.persona field: range 0..30 for regular, 30..30+E for Easter eggs.
// pose_sprite() clamp updates from .min(5) to .min(TOTAL_PERSONA_COUNT - 1)
```

### Pattern 6: WALK_POSES Array (New)

**What:** Two walk frames per persona, no blink variants. Separate array alongside `POSES`.
**When to use:** Phase 8 walk animator will call `walk_sprite(persona, frame)`. Phase 7 just defines the data.

```rust
/// Walk frame index: 0 = left leg forward, 1 = right leg forward.
pub const WALK_POSES: [[Sprite; 2]; TOTAL_PERSONA_COUNT] = [
    [PERSONA_0_WALK1, PERSONA_0_WALK2],
    // ...
];

pub fn walk_sprite(persona: usize, frame: usize) -> &'static Sprite {
    let p = persona.min(TOTAL_PERSONA_COUNT - 1);
    let f = frame.min(1);
    &WALK_POSES[p][f]
}
```

### Anti-Patterns to Avoid

- **Hardcoding row/col counts in loop bounds:** `apply_status_tint` currently hardcodes `0..5u16`. If you add a generic sprite size constant, use it. But the simplest fix is to update the literal 5→7 in that one function.
- **Carrying forward v1.0 persona designs:** The decision says "no carry-over from v1.0 designs." Build all 30 from scratch; don't resize existing 5x5 art.
- **Blink variants for walk frames:** Locked decision says no blink during walking. Don't define `BLINK_WALK_POSES`.
- **Changing `AgentState.persona` to an enum:** Keep it as `usize`. The lookup arrays already handle index validation via `.min()` clamping.
- **Using UPPER/LOWER block tricks for sub-cell detail:** These halving tricks use bg colour to create a second pixel in one terminal cell. They work, but the bg colour will be overwritten by the floor pattern if the cell is EMPTY-adjacent. Always use bg=RESET for cells that might overlap the floor edge.

---

## Don't Hand-Roll

| Problem | Don't Build | Use Instead | Why |
|---------|-------------|-------------|-----|
| Shuffle with session seed | Custom LFSR / shuffle impl | Use `persona_idx_pool.rotate_left(seed % 30)` or a simple Fisher-Yates with a seeded counter | No external RNG needed; the session seed drives a deterministic permutation |
| Compile-time sprite verification | A custom build script | Rust's type system + const arrays | `[[SpriteCell; 7]; 7]` size is enforced at compile time; any wrong-dimension sprite is a compile error |
| Per-persona colour constant files | Splitting sprites across multiple files | One `sprites.rs` file (locked decision) | Easier to cross-reference and edit adjacent personas |
| Runtime sprite loading | File-based sprite format, serde | Rust `const` arrays | Compile-time const avoids runtime I/O entirely; sprites are zero-cost at startup |

**Key insight:** The terminal rendering pipeline cares only about `(symbol, fg, bg)` per cell. Every sprite complexity problem reduces to: "what character and what colours go in this cell?" Keep the mental model simple.

---

## Common Pitfalls

### Pitfall 1: Floor Colour Bleeding Through bg=Reset Cells

**What goes wrong:** A sprite cell with `bg = Color::Reset` positioned over a dark floor tile shows the floor dark tile colour as the background. On light tiles the same cell looks different. This is intentional for EMPTY cells but accidental for drawn cells.
**Why it happens:** `render_sprite` skips EMPTY cells, but non-EMPTY cells with `bg=Reset` write their symbol without a background, so the terminal cell's previous background (the floor tile) shows through.
**How to avoid:** Every visible cell in the sprite that should have an opaque background must have an explicit `bg` colour. Only truly transparent cells should be `EMPTY`. For the dark outline, use `(FULL, OUTLINE_DARK, Color::Reset)` — this is fine because the FULL block character fills the entire cell visually with the fg colour.
**Warning signs:** Sprite looks different on checkerboard light vs dark tiles.

### Pitfall 2: Blink Macro Targeting Wrong Eye Cells

**What goes wrong:** `blink_sprite!` replaces the wrong cells, creating double-blink or no-blink.
**Why it happens:** In the 5x5 layout, eyes were at row 1, cols 1 and 3. The 7x7 layout places eyes at row 2, cols 1 and 5. Getting this wrong silently compiles — no type error.
**How to avoid:** Define the eye positions as constants:
```rust
const EYE_ROW: usize = 2;
const EYE_COL_L: usize = 1;
const EYE_COL_R: usize = 5;
```
Then reference them in the macro and in all persona definitions. Cross-check by running `cargo run -- --debug` and watching the blink cycle.
**Warning signs:** Characters never blink, or eyebrow/hair row flickers instead.

### Pitfall 3: SLOT_WIDTH Too Narrow for 7-Wide Sprites

**What goes wrong:** Sprite pixels overflow horizontally into the adjacent desk slot, corrupting the neighbour's rendering.
**Why it happens:** `sprite_x = cluster_x0 + slot.desk_x` and the sprite is 7 wide but SLOT_WIDTH is still 11 (5+6).
**How to avoid:** Update SLOT_WIDTH to 13 before writing any sprite rendering code. Verify with `cluster_x0 + 4*SLOT_WIDTH + WALL_COLS*2 < MIN_WIDTH`.
**Warning signs:** Rightmost sprite columns overlap left edge of neighbouring desk slot.

### Pitfall 4: Speech Bubble Appearing Behind Sprite

**What goes wrong:** For top-row agents, `render_above` returns false (bubble rendered below), then `tail_y = sprite_y + SPRITE_HEIGHT` uses the old SPRITE_HEIGHT=5 and calculates the wrong tail position.
**Why it happens:** `SPRITE_HEIGHT` const inside `render_speech_bubble` is a local const not derived from the Sprite type alias — it must be manually updated to 7.
**How to avoid:** Update the `SPRITE_HEIGHT` const inside `render_speech_bubble` from 5 to 7 as part of the SPRITE-06 task. Verify by running with a bubble-triggering activity.
**Warning signs:** Speech bubble tail floats above the sprite or clips into it.

### Pitfall 5: Persona Pool Shuffle Producing Duplicates Within Session

**What goes wrong:** Two visible agents get the same persona sprite.
**Why it happens:** A naive `persona % 30` hash still produces deterministic but potentially colliding assignments when two projects have similar names.
**How to avoid:** Implement a proper shuffle: at `App::new()`, generate a shuffled permutation of `0..30`. Pop from the front for each agent as it appears. The shuffle is seeded once per session. If more than 30 agents somehow appear (unlikely: max 8 desk slots), cycle or reuse from the beginning.
**Warning signs:** Two desk occupants share identical sprites.

### Pitfall 6: Compile Times Balloon with 30+ Large Const Arrays

**What goes wrong:** `cargo build` becomes noticeably slow (~30+ seconds) on the sprites.rs file.
**Why it happens:** Large const array initialization can be slow for the Rust const evaluator. 30 personas × 5 sprite variants × 7×7 = 7,350 cells, each a tuple of 3 values. This is very manageable.
**How to avoid:** Keep sprite definitions as simple direct array literals (no complex const expressions). Avoid const fn that does heavy computation per cell. The existing v1.0 approach (plain literal arrays) scales fine.
**Warning signs:** Incremental builds of sprites.rs take >10 seconds.

---

## Code Examples

Verified patterns from existing codebase (all HIGH confidence — read directly from source):

### Existing Sprite Type and EMPTY Constant

```rust
// Source: src/render/sprites.rs (lines 27-37)
pub type SpriteCell = (&'static str, Color, Color);
pub type Sprite = [[SpriteCell; 5]; 5];   // ← change inner dims to 7
pub const EMPTY: SpriteCell = (" ", Color::Reset, Color::Reset);
const FULL: &str = "\u{2588}";  // █  full block
const UPPER: &str = "\u{2580}"; // ▀  upper-half block
const LOWER: &str = "\u{2584}"; // ▄  lower-half block
```

### Existing blink_sprite! Macro (to be updated)

```rust
// Source: src/render/sprites.rs (lines 910-919)
macro_rules! blink_sprite {
    ($base:expr) => {{
        let mut s = $base;
        s[1][1].0 = EYE_BLINK;  // ← row 1, col 1 in 5x5
        s[1][3].0 = EYE_BLINK;  // ← row 1, col 3 in 5x5
        s                        //   update to [2][1] and [2][5] for 7x7
    }};
}
```

### Existing pose_sprite() Function (to be updated)

```rust
// Source: src/render/sprites.rs (lines 964-972)
pub fn pose_sprite(persona: usize, pose: usize, is_blinking: bool) -> &'static Sprite {
    let p = persona.min(5);   // ← update clamp to TOTAL_PERSONA_COUNT - 1
    let q = pose.min(2);
    if is_blinking {
        &BLINK_POSES[p][q]
    } else {
        &POSES[p][q]
    }
}
```

### Existing apply_status_tint Loop Bounds (to be updated)

```rust
// Source: src/render/sprites.rs (lines 1053-1066)
for row in 0..5u16 {     // ← change to 7u16
    for col in 0..5u16 { // ← change to 7u16
        // ...
    }
}
```

### Existing desk_slots Sprite Height Reference (to be updated)

```rust
// Source: src/render/office.rs (line 77)
let sprite_y_top = top_desk_y.saturating_sub(5);  // ← change to 7
```

### Existing SPRITE_HEIGHT const (to be updated)

```rust
// Source: src/render/office.rs (line 556)
const SPRITE_HEIGHT: u16 = 5;  // ← change to 7 (inside render_speech_bubble)
```

### Existing AgentState.persona_from_name (to be replaced)

```rust
// Source: src/app.rs (lines 329-332)
// Current: hash % 6 — replace with shuffled pool assignment
pub fn persona_from_name(name: &str) -> usize {
    let sum: usize = name.bytes().map(|b| b as usize).sum();
    sum % 6   // ← this approach replaced by shuffled pool in Phase 7
}
```

### Outline Pattern Example (7x7)

```rust
// Dark outline: col 0 and col 6 use FULL with OUTLINE colour; same for row 0 and row 6.
// Interior cells draw the actual character detail.
const OUTLINE: Color = Color::Rgb(0x10, 0x10, 0x10); // near-black

// Example row 0 (hair/hat row with outline edges):
[
    (FULL, OUTLINE, Color::Reset),   // col 0: left outline
    (FULL, HAIR_X, Color::Reset),    // col 1: hair
    (FULL, HAIR_X, Color::Reset),    // col 2: hair
    (FULL, HAIR_X, Color::Reset),    // col 3: hair centre
    (FULL, HAIR_X, Color::Reset),    // col 4: hair
    (FULL, HAIR_X, Color::Reset),    // col 5: hair
    (FULL, OUTLINE, Color::Reset),   // col 6: right outline
],
```

---

## State of the Art

| Old Approach | Current Approach | When Changed | Impact |
|--------------|------------------|--------------|--------|
| 5×5 sprites | 7×7 sprites | Phase 7 | More detail rows for body poses and accessories |
| 6 deterministic personas (% 6) | 30-persona shuffled pool | Phase 7 | No two agents in same session share a persona |
| Static persona assignment | Session-seeded shuffle | Phase 7 | Unique team feel per run |
| No walk frames | 2 walk frames per persona | Phase 7 | Provides data for Phase 8 walk animator |

**Deprecated/outdated:**
- `persona_from_name() % 6`: replaced by shuffled pool draw
- `POSES[6][3]` / `BLINK_POSES[6][3]`: dimensions expand to `[30+E][3]`
- `pose_sprite()` clamp `.min(5)`: updates to `.min(TOTAL_PERSONA_COUNT - 1)`

---

## Open Questions

1. **Exact Easter egg count**
   - What we know: ~5% chance per slot; "inspired by" designs only; recognizability at 7x7 is the limiting factor
   - What's unclear: How many characters are recognizable at 7x7? Sonic (blue spiky hair + red shoes), Mario (cap + overalls + moustache), Pikachu (yellow + ear tips), Pac-Man (yellow circle with mouth) — likely 8-12 characters are clearly identifiable
   - Recommendation: Claude should target 10 Easter egg personas. Iconic silhouettes at 7x7: Sonic, Mario, Link, Pikachu, Mega Man, Kirby, Samus (helmet), Ness (cap + backpack), Cloud (sword), Pac-Man. Each must have 3 activity poses + 2 walk frames like regular personas.

2. **Session seed for persona shuffle**
   - What we know: Must be deterministic within a session so agents keep their look
   - What's unclear: What property is stable across ticks but unique per session launch?
   - Recommendation: Use the UNIX timestamp at `App::new()` truncated to seconds, mod by a large prime, as the shuffle seed. Store the shuffled `Vec<usize>` in `App` alongside agents. For tests, use a fixed seed of 0.

3. **SLOT_WIDTH gap with 7-wide sprites**
   - What we know: Current is 11 (5+6); new should be 13 (7+6); total cluster = 52
   - What's unclear: Whether 52-wide cluster still fits with minimum terminal width 60
   - Recommendation: 52 + 4 (wall cols) + margins = fine. MIN_WIDTH of 60 still leaves 8 cols spare. No change to MIN_WIDTH needed.

4. **Shuffled pool when fewer than 8 agents use desks**
   - What we know: Office has 8 desk slots; pool has 30 personas
   - What's unclear: Whether unused pool assignments persist if new agents join later
   - Recommendation: Pre-shuffle the full 30-item pool at session start. Track a `next_persona_idx: usize` cursor. Each new agent draws the next index. If the session ever gains/loses agents dynamically, agents keep their assigned index permanently (it's stored on `AgentState.persona`). This is already how it works — just the pool that changes.

---

## Validation Architecture

### Test Framework

| Property | Value |
|----------|-------|
| Framework | Rust built-in (`cargo test`) |
| Config file | none (uses Cargo.toml test discovery) |
| Quick run command | `cargo test --lib 2>&1` |
| Full suite command | `cargo test 2>&1` |

### Phase Requirements → Test Map

| Req ID | Behavior | Test Type | Automated Command | File Exists? |
|--------|----------|-----------|-------------------|-------------|
| SPRITE-01 | `Sprite` type alias is 7×7 | unit (compile) | `cargo build` | ✅ sprites.rs |
| SPRITE-02 | All personas have non-EMPTY edge cells (outline) | unit | `cargo test sprite_outline_not_empty` | Wave 0 |
| SPRITE-03 | All 3 poses differ in at least body rows (4-6) | unit | `cargo test sprites_poses_distinct` | Wave 0 |
| SPRITE-04 | Blink variant has EYE_BLINK at [2][1] and [2][5] | unit | `cargo test blink_macro_eye_positions` | Wave 0 |
| SPRITE-05 | walk_sprite() returns valid 7×7 sprite | unit | `cargo test walk_sprite_dimensions` | Wave 0 |
| SPRITE-06 | SLOT_WIDTH=13, CLUSTER_WIDTH=52, LABEL_OFFSET=7 | unit | `cargo test layout_constants_7x7` | Wave 0 |
| SPRITE-07 | Easter egg indices are in valid range | unit | `cargo test easter_egg_pool_bounds` | Wave 0 |

### Sampling Rate
- **Per task commit:** `cargo build` (compile-time type checking catches most sprite errors)
- **Per wave merge:** `cargo test --lib`
- **Phase gate:** Full suite green + `cargo run -- --debug` visual smoke test before `/gsd:verify-work`

### Wave 0 Gaps
- [ ] `tests/sprites_tests.rs` — covers SPRITE-02, SPRITE-03, SPRITE-04, SPRITE-05, SPRITE-07
- [ ] `tests/layout_tests.rs` — covers SPRITE-06 constant assertions
- [ ] Framework install: none needed — `cargo test` is built-in

---

## Sources

### Primary (HIGH confidence)
- `src/render/sprites.rs` — Full read of existing sprite implementation (5×5 type alias, blink_sprite! macro, eye positions, render_sprite, apply_status_tint)
- `src/render/office.rs` — Full read of desk slot layout math, SPRITE_HEIGHT const, SLOT_WIDTH, CLUSTER_WIDTH, LABEL_OFFSET
- `src/app.rs` — Full read of AgentState, persona_from_name, persona field type and usage
- `src/render/mod.rs` — MIN_WIDTH=60, MIN_HEIGHT=20 size guard

### Secondary (MEDIUM confidence)
- `.planning/phases/07-sprite-redesign/07-CONTEXT.md` — locked user decisions for persona pool, art style, poses, walk frames, Easter eggs, layout constants
- `.planning/REQUIREMENTS.md` — SPRITE-01 through SPRITE-07 requirement text
- `.planning/STATE.md` — v1.1 accumulated decisions and blast-radius notes

### Tertiary (LOW confidence)
- None — all critical findings come from direct code reads

---

## Metadata

**Confidence breakdown:**
- Standard stack: HIGH — no new dependencies; all tooling is existing Rust stdlib + ratatui
- Architecture: HIGH — patterns read directly from source; layout math derived from actual constants
- Pitfalls: HIGH — derived from studying actual code paths that will be modified
- Sprite art design guidance: MEDIUM — 7x7 grid layout is reasoned from terminal rendering constraints; specific RGB values are at Claude's discretion per locked decisions

**Research date:** 2026-03-14
**Valid until:** 2026-06-14 (stable domain — pure Rust const data, no external APIs)
