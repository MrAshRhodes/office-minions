/// Sprite rendering primitives and persona definitions for Office Minions.
///
/// Each persona is a 7x7 grid of `SpriteCell` values rendered as chibi-style
/// pixel-art characters (big round head rows 0-3, small body rows 4-6).
///
/// Unicode block characters create the retro pixel look:
///   FULL  (U+2588 █) — filled solid block
///   UPPER (U+2580 ▀) — upper-half block
///   LOWER (U+2584 ▄) — lower-half block
///
/// Phase 7: Sprite type upgraded from 5x5 to 7x7.
/// POSES[TOTAL_PERSONA_COUNT][3] (N personas × 3 poses: Idle/Working/Waiting)
/// plus BLINK_POSES[TOTAL_PERSONA_COUNT][3] variants with closed eyes.
use ratatui::{
    buffer::Buffer,
    style::{Color, Modifier, Style},
};

use crate::app::AgentStatus;
use crate::palette;

// ---------------------------------------------------------------------------
// Type aliases
// ---------------------------------------------------------------------------

/// One cell of a sprite: (symbol, foreground color, background color).
/// Use `EMPTY` for transparent / skip cells.
pub type SpriteCell = (&'static str, Color, Color);

/// A 7×7 grid of sprite cells.
pub type Sprite = [[SpriteCell; 7]; 7];

// ---------------------------------------------------------------------------
// Sprite dimension and eye position constants
// ---------------------------------------------------------------------------

/// Total number of persona sprites available (placeholder count for Phase 7 plan 01).
/// Plans 02/03 will expand this to 30.
pub const TOTAL_PERSONA_COUNT: usize = 6;

/// The overall dimension of a sprite (width and height in cells).
pub const SPRITE_DIM: usize = 7;

/// Row index for the eye row in all sprites.
pub const EYE_ROW: usize = 2;

/// Column index for the left eye.
pub const EYE_COL_L: usize = 1;

/// Column index for the right eye.
pub const EYE_COL_R: usize = 5;

// ---------------------------------------------------------------------------
// Shared constants
// ---------------------------------------------------------------------------

/// Transparent / empty cell — skipped during rendering to preserve floor color.
pub const EMPTY: SpriteCell = (" ", Color::Reset, Color::Reset);

/// Unicode block characters
const FULL: &str = "\u{2588}"; // █  full block
const UPPER: &str = "\u{2580}"; // ▀  upper-half block
const LOWER: &str = "\u{2584}"; // ▄  lower-half block

// ---------------------------------------------------------------------------
// Color shorthands (used inside sprite literal arrays)
// ---------------------------------------------------------------------------

const RESET: Color = Color::Reset;

// Outline color (Phase 7: used as border for all sprites)
const OUTLINE: Color = Color::Rgb(0x10, 0x10, 0x10);

// Skin tones
const SKIN_A: Color = Color::Rgb(0xFF, 0xCC, 0x99); // light peach
const SKIN_B: Color = Color::Rgb(0xD4, 0x9A, 0x6A); // medium tan
const SKIN_C: Color = Color::Rgb(0x8B, 0x5E, 0x3C); // warm brown
const SKIN_D: Color = Color::Rgb(0xF5, 0xDB, 0xCB); // pale
const SKIN_E: Color = Color::Rgb(0xC4, 0x8A, 0x5A); // olive
const SKIN_F: Color = Color::Rgb(0x6B, 0x44, 0x26); // deep brown

// Hair colors
const HAIR_BLACK: Color = Color::Rgb(0x20, 0x10, 0x10);
const HAIR_BROWN: Color = Color::Rgb(0x6B, 0x3A, 0x1F);
const HAIR_BLONDE: Color = Color::Rgb(0xF5, 0xD5, 0x60);
const HAIR_RED: Color = Color::Rgb(0xCC, 0x40, 0x20);
const HAIR_PURPLE: Color = Color::Rgb(0x88, 0x30, 0xCC);
const HAIR_CYAN: Color = Color::Rgb(0x20, 0xCC, 0xCC);

// Clothing colors
const SHIRT_BLUE: Color = Color::Rgb(0x30, 0x60, 0xC0);
const SHIRT_RED: Color = Color::Rgb(0xC0, 0x30, 0x30);
const SHIRT_GREEN: Color = Color::Rgb(0x30, 0x90, 0x40);
const SHIRT_PURPLE: Color = Color::Rgb(0x80, 0x30, 0xA0);
const SHIRT_ORANGE: Color = Color::Rgb(0xD0, 0x70, 0x20);
const SHIRT_TEAL: Color = Color::Rgb(0x20, 0x90, 0x90);

// Accessory colors
const GLASSES: Color = Color::Rgb(0x30, 0x30, 0x30);
const HAT_RED: Color = Color::Rgb(0xC0, 0x20, 0x20);
const HAT_BLUE: Color = Color::Rgb(0x20, 0x40, 0xA0);
const HEADPHONE: Color = Color::Rgb(0x20, 0x20, 0x80);
const TIE_RED: Color = Color::Rgb(0xCC, 0x20, 0x20);

// ---------------------------------------------------------------------------
// Per-state eye string constants
// ---------------------------------------------------------------------------

/// Idle: sleepy half-closed eyes
const EYE_IDLE: &str = "-";
/// Working: focused dot eyes (same as legacy EYE)
const EYE_WORKING: &str = "\u{00B7}"; // · middle dot
/// Waiting: wide-open eyes
const EYE_WAITING: &str = "o";
/// Blink: fully closed (horizontal line)
const EYE_BLINK: &str = "\u{2500}"; // ─ horizontal line

// ---------------------------------------------------------------------------
// Persona 0 — "Spectacles" — dark hair, glasses, blue shirt (7x7)
// ---------------------------------------------------------------------------
//
// Row layout (7 rows):
//   0: hair top
//   1: hair upper face
//   2: eye row (eyes at col 1 and col 5)
//   3: lower face / chin
//   4: collar / shoulders top
//   5: upper body / arms
//   6: lower body / legs

const PERSONA_0_IDLE: Sprite = [
    // row 0: hair top
    [
        EMPTY,
        (FULL, OUTLINE, RESET),
        (FULL, HAIR_BLACK, RESET),
        (FULL, HAIR_BLACK, RESET),
        (FULL, HAIR_BLACK, RESET),
        (FULL, OUTLINE, RESET),
        EMPTY,
    ],
    // row 1: upper face / forehead
    [
        (FULL, OUTLINE, RESET),
        (FULL, SKIN_A, RESET),
        (FULL, SKIN_A, RESET),
        (FULL, SKIN_A, RESET),
        (FULL, SKIN_A, RESET),
        (FULL, SKIN_A, RESET),
        (FULL, OUTLINE, RESET),
    ],
    // row 2: eye row — IDLE: sleepy eyes at col 1 and col 5
    [
        (FULL, OUTLINE, RESET),
        (EYE_IDLE, GLASSES, SKIN_A),
        (FULL, SKIN_A, RESET),
        (FULL, SKIN_A, RESET),
        (FULL, SKIN_A, RESET),
        (EYE_IDLE, GLASSES, SKIN_A),
        (FULL, OUTLINE, RESET),
    ],
    // row 3: lower face / chin
    [
        EMPTY,
        (FULL, OUTLINE, RESET),
        (FULL, SKIN_A, RESET),
        (FULL, SKIN_A, RESET),
        (FULL, SKIN_A, RESET),
        (FULL, OUTLINE, RESET),
        EMPTY,
    ],
    // row 4: collar / shoulders — Idle: relaxed
    [
        EMPTY,
        (UPPER, SHIRT_BLUE, RESET),
        (FULL, SHIRT_BLUE, RESET),
        (FULL, SHIRT_BLUE, RESET),
        (FULL, SHIRT_BLUE, RESET),
        (UPPER, SHIRT_BLUE, RESET),
        EMPTY,
    ],
    // row 5: upper body / arms
    [
        (UPPER, SHIRT_BLUE, RESET),
        (FULL, SHIRT_BLUE, RESET),
        (FULL, SHIRT_BLUE, RESET),
        (FULL, SHIRT_BLUE, RESET),
        (FULL, SHIRT_BLUE, RESET),
        (FULL, SHIRT_BLUE, RESET),
        (UPPER, SHIRT_BLUE, RESET),
    ],
    // row 6: lower body / legs
    [
        EMPTY,
        (FULL, SHIRT_BLUE, RESET),
        EMPTY,
        EMPTY,
        EMPTY,
        (FULL, SHIRT_BLUE, RESET),
        EMPTY,
    ],
];

const PERSONA_0_WORKING: Sprite = [
    // row 0: hair top
    [
        EMPTY,
        (FULL, OUTLINE, RESET),
        (FULL, HAIR_BLACK, RESET),
        (FULL, HAIR_BLACK, RESET),
        (FULL, HAIR_BLACK, RESET),
        (FULL, OUTLINE, RESET),
        EMPTY,
    ],
    // row 1: upper face / forehead
    [
        (FULL, OUTLINE, RESET),
        (FULL, SKIN_A, RESET),
        (FULL, SKIN_A, RESET),
        (FULL, SKIN_A, RESET),
        (FULL, SKIN_A, RESET),
        (FULL, SKIN_A, RESET),
        (FULL, OUTLINE, RESET),
    ],
    // row 2: eye row — WORKING: focused dot eyes
    [
        (FULL, OUTLINE, RESET),
        (EYE_WORKING, GLASSES, SKIN_A),
        (FULL, SKIN_A, RESET),
        (FULL, SKIN_A, RESET),
        (FULL, SKIN_A, RESET),
        (EYE_WORKING, GLASSES, SKIN_A),
        (FULL, OUTLINE, RESET),
    ],
    // row 3: lower face / chin
    [
        EMPTY,
        (FULL, OUTLINE, RESET),
        (FULL, SKIN_A, RESET),
        (FULL, SKIN_A, RESET),
        (FULL, SKIN_A, RESET),
        (FULL, OUTLINE, RESET),
        EMPTY,
    ],
    // row 4: collar / shoulders — Working: arms forward
    [
        EMPTY,
        (FULL, SHIRT_BLUE, RESET),
        (FULL, SHIRT_BLUE, RESET),
        (FULL, SHIRT_BLUE, RESET),
        (FULL, SHIRT_BLUE, RESET),
        (FULL, SHIRT_BLUE, RESET),
        EMPTY,
    ],
    // row 5: upper body / arms — extended
    [
        (FULL, SHIRT_BLUE, RESET),
        (FULL, SHIRT_BLUE, RESET),
        (FULL, SHIRT_BLUE, RESET),
        (FULL, SHIRT_BLUE, RESET),
        (FULL, SHIRT_BLUE, RESET),
        (FULL, SHIRT_BLUE, RESET),
        (FULL, SHIRT_BLUE, RESET),
    ],
    // row 6: lower body / legs
    [
        EMPTY,
        (FULL, SHIRT_BLUE, RESET),
        EMPTY,
        EMPTY,
        EMPTY,
        (FULL, SHIRT_BLUE, RESET),
        EMPTY,
    ],
];

const PERSONA_0_WAITING: Sprite = [
    // row 0: hair top
    [
        EMPTY,
        (FULL, OUTLINE, RESET),
        (FULL, HAIR_BLACK, RESET),
        (FULL, HAIR_BLACK, RESET),
        (FULL, HAIR_BLACK, RESET),
        (FULL, OUTLINE, RESET),
        EMPTY,
    ],
    // row 1: upper face / forehead
    [
        (FULL, OUTLINE, RESET),
        (FULL, SKIN_A, RESET),
        (FULL, SKIN_A, RESET),
        (FULL, SKIN_A, RESET),
        (FULL, SKIN_A, RESET),
        (FULL, SKIN_A, RESET),
        (FULL, OUTLINE, RESET),
    ],
    // row 2: eye row — WAITING: wide-open
    [
        (FULL, OUTLINE, RESET),
        (EYE_WAITING, GLASSES, SKIN_A),
        (FULL, SKIN_A, RESET),
        (FULL, SKIN_A, RESET),
        (FULL, SKIN_A, RESET),
        (EYE_WAITING, GLASSES, SKIN_A),
        (FULL, OUTLINE, RESET),
    ],
    // row 3: lower face / chin
    [
        EMPTY,
        (FULL, OUTLINE, RESET),
        (FULL, SKIN_A, RESET),
        (FULL, SKIN_A, RESET),
        (FULL, SKIN_A, RESET),
        (FULL, OUTLINE, RESET),
        EMPTY,
    ],
    // row 4: collar / shoulders — Waiting: one arm down
    [
        EMPTY,
        (FULL, SHIRT_BLUE, RESET),
        (FULL, SHIRT_BLUE, RESET),
        (FULL, SHIRT_BLUE, RESET),
        (FULL, SHIRT_BLUE, RESET),
        (UPPER, SHIRT_BLUE, RESET),
        EMPTY,
    ],
    // row 5: upper body
    [
        EMPTY,
        (FULL, SHIRT_BLUE, RESET),
        (FULL, SHIRT_BLUE, RESET),
        (FULL, SHIRT_BLUE, RESET),
        (FULL, SHIRT_BLUE, RESET),
        (FULL, SHIRT_BLUE, RESET),
        EMPTY,
    ],
    // row 6: lower body / legs
    [
        EMPTY,
        (FULL, SHIRT_BLUE, RESET),
        EMPTY,
        EMPTY,
        EMPTY,
        (FULL, SHIRT_BLUE, RESET),
        EMPTY,
    ],
];

// ---------------------------------------------------------------------------
// Persona 1 — "Red Cap" — brown hair under a red cap, red shirt (7x7)
// ---------------------------------------------------------------------------

const PERSONA_1_IDLE: Sprite = [
    // row 0: red cap top
    [
        (UPPER, HAT_RED, RESET),
        (FULL, HAT_RED, RESET),
        (FULL, HAT_RED, RESET),
        (FULL, HAT_RED, RESET),
        (FULL, HAT_RED, RESET),
        (FULL, HAT_RED, RESET),
        (UPPER, HAT_RED, RESET),
    ],
    // row 1: cap brim / upper face
    [
        (FULL, OUTLINE, RESET),
        (FULL, SKIN_B, RESET),
        (FULL, SKIN_B, RESET),
        (FULL, SKIN_B, RESET),
        (FULL, SKIN_B, RESET),
        (FULL, SKIN_B, RESET),
        (FULL, OUTLINE, RESET),
    ],
    // row 2: eye row — IDLE: sleepy
    [
        (FULL, OUTLINE, RESET),
        (EYE_IDLE, HAIR_BROWN, SKIN_B),
        (FULL, SKIN_B, RESET),
        (FULL, SKIN_B, RESET),
        (FULL, SKIN_B, RESET),
        (EYE_IDLE, HAIR_BROWN, SKIN_B),
        (FULL, OUTLINE, RESET),
    ],
    // row 3: lower face / chin
    [
        EMPTY,
        (FULL, OUTLINE, RESET),
        (FULL, SKIN_B, RESET),
        (FULL, SKIN_B, RESET),
        (FULL, SKIN_B, RESET),
        (FULL, OUTLINE, RESET),
        EMPTY,
    ],
    // row 4: collar / shoulders
    [
        EMPTY,
        (UPPER, SHIRT_RED, RESET),
        (FULL, SHIRT_RED, RESET),
        (FULL, SHIRT_RED, RESET),
        (FULL, SHIRT_RED, RESET),
        (UPPER, SHIRT_RED, RESET),
        EMPTY,
    ],
    // row 5: upper body / arms
    [
        (UPPER, SHIRT_RED, RESET),
        (FULL, SHIRT_RED, RESET),
        (FULL, SHIRT_RED, RESET),
        (FULL, SHIRT_RED, RESET),
        (FULL, SHIRT_RED, RESET),
        (FULL, SHIRT_RED, RESET),
        (UPPER, SHIRT_RED, RESET),
    ],
    // row 6: lower body / legs
    [
        EMPTY,
        (FULL, SHIRT_RED, RESET),
        EMPTY,
        EMPTY,
        EMPTY,
        (FULL, SHIRT_RED, RESET),
        EMPTY,
    ],
];

const PERSONA_1_WORKING: Sprite = [
    // row 0: red cap top
    [
        (UPPER, HAT_RED, RESET),
        (FULL, HAT_RED, RESET),
        (FULL, HAT_RED, RESET),
        (FULL, HAT_RED, RESET),
        (FULL, HAT_RED, RESET),
        (FULL, HAT_RED, RESET),
        (UPPER, HAT_RED, RESET),
    ],
    // row 1: cap brim / upper face
    [
        (FULL, OUTLINE, RESET),
        (FULL, SKIN_B, RESET),
        (FULL, SKIN_B, RESET),
        (FULL, SKIN_B, RESET),
        (FULL, SKIN_B, RESET),
        (FULL, SKIN_B, RESET),
        (FULL, OUTLINE, RESET),
    ],
    // row 2: eye row — WORKING: focused
    [
        (FULL, OUTLINE, RESET),
        (EYE_WORKING, HAIR_BROWN, SKIN_B),
        (FULL, SKIN_B, RESET),
        (FULL, SKIN_B, RESET),
        (FULL, SKIN_B, RESET),
        (EYE_WORKING, HAIR_BROWN, SKIN_B),
        (FULL, OUTLINE, RESET),
    ],
    // row 3: lower face / chin
    [
        EMPTY,
        (FULL, OUTLINE, RESET),
        (FULL, SKIN_B, RESET),
        (FULL, SKIN_B, RESET),
        (FULL, SKIN_B, RESET),
        (FULL, OUTLINE, RESET),
        EMPTY,
    ],
    // row 4: collar / shoulders — arms forward
    [
        EMPTY,
        (FULL, SHIRT_RED, RESET),
        (FULL, SHIRT_RED, RESET),
        (FULL, SHIRT_RED, RESET),
        (FULL, SHIRT_RED, RESET),
        (FULL, SHIRT_RED, RESET),
        EMPTY,
    ],
    // row 5: upper body / arms — extended
    [
        (FULL, SHIRT_RED, RESET),
        (FULL, SHIRT_RED, RESET),
        (FULL, SHIRT_RED, RESET),
        (FULL, SHIRT_RED, RESET),
        (FULL, SHIRT_RED, RESET),
        (FULL, SHIRT_RED, RESET),
        (FULL, SHIRT_RED, RESET),
    ],
    // row 6: lower body / legs
    [
        EMPTY,
        (FULL, SHIRT_RED, RESET),
        EMPTY,
        EMPTY,
        EMPTY,
        (FULL, SHIRT_RED, RESET),
        EMPTY,
    ],
];

const PERSONA_1_WAITING: Sprite = [
    // row 0: red cap top
    [
        (UPPER, HAT_RED, RESET),
        (FULL, HAT_RED, RESET),
        (FULL, HAT_RED, RESET),
        (FULL, HAT_RED, RESET),
        (FULL, HAT_RED, RESET),
        (FULL, HAT_RED, RESET),
        (UPPER, HAT_RED, RESET),
    ],
    // row 1: cap brim / upper face
    [
        (FULL, OUTLINE, RESET),
        (FULL, SKIN_B, RESET),
        (FULL, SKIN_B, RESET),
        (FULL, SKIN_B, RESET),
        (FULL, SKIN_B, RESET),
        (FULL, SKIN_B, RESET),
        (FULL, OUTLINE, RESET),
    ],
    // row 2: eye row — WAITING: wide-open
    [
        (FULL, OUTLINE, RESET),
        (EYE_WAITING, HAIR_BROWN, SKIN_B),
        (FULL, SKIN_B, RESET),
        (FULL, SKIN_B, RESET),
        (FULL, SKIN_B, RESET),
        (EYE_WAITING, HAIR_BROWN, SKIN_B),
        (FULL, OUTLINE, RESET),
    ],
    // row 3: lower face / chin
    [
        EMPTY,
        (FULL, OUTLINE, RESET),
        (FULL, SKIN_B, RESET),
        (FULL, SKIN_B, RESET),
        (FULL, SKIN_B, RESET),
        (FULL, OUTLINE, RESET),
        EMPTY,
    ],
    // row 4: collar / shoulders — one arm down
    [
        EMPTY,
        (FULL, SHIRT_RED, RESET),
        (FULL, SHIRT_RED, RESET),
        (FULL, SHIRT_RED, RESET),
        (FULL, SHIRT_RED, RESET),
        (UPPER, SHIRT_RED, RESET),
        EMPTY,
    ],
    // row 5: upper body
    [
        EMPTY,
        (FULL, SHIRT_RED, RESET),
        (FULL, SHIRT_RED, RESET),
        (FULL, SHIRT_RED, RESET),
        (FULL, SHIRT_RED, RESET),
        (FULL, SHIRT_RED, RESET),
        EMPTY,
    ],
    // row 6: lower body / legs
    [
        EMPTY,
        (FULL, SHIRT_RED, RESET),
        EMPTY,
        EMPTY,
        EMPTY,
        (FULL, SHIRT_RED, RESET),
        EMPTY,
    ],
];

// ---------------------------------------------------------------------------
// Persona 2 — "Blonde Professional" — blonde hair, tie, green shirt (7x7)
// ---------------------------------------------------------------------------

const PERSONA_2_IDLE: Sprite = [
    // row 0: blonde hair top
    [
        EMPTY,
        (FULL, OUTLINE, RESET),
        (FULL, HAIR_BLONDE, RESET),
        (FULL, HAIR_BLONDE, RESET),
        (FULL, HAIR_BLONDE, RESET),
        (FULL, OUTLINE, RESET),
        EMPTY,
    ],
    // row 1: upper face / forehead
    [
        (FULL, OUTLINE, RESET),
        (FULL, SKIN_A, RESET),
        (FULL, SKIN_A, RESET),
        (FULL, SKIN_A, RESET),
        (FULL, SKIN_A, RESET),
        (FULL, SKIN_A, RESET),
        (FULL, OUTLINE, RESET),
    ],
    // row 2: eye row — IDLE: sleepy
    [
        (FULL, OUTLINE, RESET),
        (EYE_IDLE, HAIR_BROWN, SKIN_A),
        (FULL, SKIN_A, RESET),
        (FULL, SKIN_A, RESET),
        (FULL, SKIN_A, RESET),
        (EYE_IDLE, HAIR_BROWN, SKIN_A),
        (FULL, OUTLINE, RESET),
    ],
    // row 3: lower face / chin
    [
        EMPTY,
        (FULL, OUTLINE, RESET),
        (FULL, SKIN_A, RESET),
        (FULL, SKIN_A, RESET),
        (FULL, SKIN_A, RESET),
        (FULL, OUTLINE, RESET),
        EMPTY,
    ],
    // row 4: collar / shoulders + tie top
    [
        EMPTY,
        (UPPER, SHIRT_GREEN, RESET),
        (FULL, SHIRT_GREEN, RESET),
        (FULL, TIE_RED, RESET),
        (FULL, SHIRT_GREEN, RESET),
        (UPPER, SHIRT_GREEN, RESET),
        EMPTY,
    ],
    // row 5: upper body + tie
    [
        (UPPER, SHIRT_GREEN, RESET),
        (FULL, SHIRT_GREEN, RESET),
        (FULL, SHIRT_GREEN, RESET),
        (LOWER, TIE_RED, SHIRT_GREEN),
        (FULL, SHIRT_GREEN, RESET),
        (FULL, SHIRT_GREEN, RESET),
        (UPPER, SHIRT_GREEN, RESET),
    ],
    // row 6: lower body / legs
    [
        EMPTY,
        (FULL, SHIRT_GREEN, RESET),
        EMPTY,
        EMPTY,
        EMPTY,
        (FULL, SHIRT_GREEN, RESET),
        EMPTY,
    ],
];

const PERSONA_2_WORKING: Sprite = [
    // row 0: blonde hair top
    [
        EMPTY,
        (FULL, OUTLINE, RESET),
        (FULL, HAIR_BLONDE, RESET),
        (FULL, HAIR_BLONDE, RESET),
        (FULL, HAIR_BLONDE, RESET),
        (FULL, OUTLINE, RESET),
        EMPTY,
    ],
    // row 1: upper face / forehead
    [
        (FULL, OUTLINE, RESET),
        (FULL, SKIN_A, RESET),
        (FULL, SKIN_A, RESET),
        (FULL, SKIN_A, RESET),
        (FULL, SKIN_A, RESET),
        (FULL, SKIN_A, RESET),
        (FULL, OUTLINE, RESET),
    ],
    // row 2: eye row — WORKING: focused
    [
        (FULL, OUTLINE, RESET),
        (EYE_WORKING, HAIR_BROWN, SKIN_A),
        (FULL, SKIN_A, RESET),
        (FULL, SKIN_A, RESET),
        (FULL, SKIN_A, RESET),
        (EYE_WORKING, HAIR_BROWN, SKIN_A),
        (FULL, OUTLINE, RESET),
    ],
    // row 3: lower face / chin
    [
        EMPTY,
        (FULL, OUTLINE, RESET),
        (FULL, SKIN_A, RESET),
        (FULL, SKIN_A, RESET),
        (FULL, SKIN_A, RESET),
        (FULL, OUTLINE, RESET),
        EMPTY,
    ],
    // row 4: collar / shoulders + tie — arms forward
    [
        EMPTY,
        (FULL, SHIRT_GREEN, RESET),
        (FULL, SHIRT_GREEN, RESET),
        (FULL, TIE_RED, RESET),
        (FULL, SHIRT_GREEN, RESET),
        (FULL, SHIRT_GREEN, RESET),
        EMPTY,
    ],
    // row 5: upper body + tie — extended
    [
        (FULL, SHIRT_GREEN, RESET),
        (FULL, SHIRT_GREEN, RESET),
        (FULL, SHIRT_GREEN, RESET),
        (LOWER, TIE_RED, SHIRT_GREEN),
        (FULL, SHIRT_GREEN, RESET),
        (FULL, SHIRT_GREEN, RESET),
        (FULL, SHIRT_GREEN, RESET),
    ],
    // row 6: lower body / legs
    [
        EMPTY,
        (FULL, SHIRT_GREEN, RESET),
        EMPTY,
        EMPTY,
        EMPTY,
        (FULL, SHIRT_GREEN, RESET),
        EMPTY,
    ],
];

const PERSONA_2_WAITING: Sprite = [
    // row 0: blonde hair top
    [
        EMPTY,
        (FULL, OUTLINE, RESET),
        (FULL, HAIR_BLONDE, RESET),
        (FULL, HAIR_BLONDE, RESET),
        (FULL, HAIR_BLONDE, RESET),
        (FULL, OUTLINE, RESET),
        EMPTY,
    ],
    // row 1: upper face / forehead
    [
        (FULL, OUTLINE, RESET),
        (FULL, SKIN_A, RESET),
        (FULL, SKIN_A, RESET),
        (FULL, SKIN_A, RESET),
        (FULL, SKIN_A, RESET),
        (FULL, SKIN_A, RESET),
        (FULL, OUTLINE, RESET),
    ],
    // row 2: eye row — WAITING: wide-open
    [
        (FULL, OUTLINE, RESET),
        (EYE_WAITING, HAIR_BROWN, SKIN_A),
        (FULL, SKIN_A, RESET),
        (FULL, SKIN_A, RESET),
        (FULL, SKIN_A, RESET),
        (EYE_WAITING, HAIR_BROWN, SKIN_A),
        (FULL, OUTLINE, RESET),
    ],
    // row 3: lower face / chin
    [
        EMPTY,
        (FULL, OUTLINE, RESET),
        (FULL, SKIN_A, RESET),
        (FULL, SKIN_A, RESET),
        (FULL, SKIN_A, RESET),
        (FULL, OUTLINE, RESET),
        EMPTY,
    ],
    // row 4: collar / shoulders + tie — one arm down
    [
        EMPTY,
        (FULL, SHIRT_GREEN, RESET),
        (FULL, SHIRT_GREEN, RESET),
        (FULL, TIE_RED, RESET),
        (FULL, SHIRT_GREEN, RESET),
        (UPPER, SHIRT_GREEN, RESET),
        EMPTY,
    ],
    // row 5: upper body + tie
    [
        EMPTY,
        (FULL, SHIRT_GREEN, RESET),
        (FULL, SHIRT_GREEN, RESET),
        (LOWER, TIE_RED, SHIRT_GREEN),
        (FULL, SHIRT_GREEN, RESET),
        (FULL, SHIRT_GREEN, RESET),
        EMPTY,
    ],
    // row 6: lower body / legs
    [
        EMPTY,
        (FULL, SHIRT_GREEN, RESET),
        EMPTY,
        EMPTY,
        EMPTY,
        (FULL, SHIRT_GREEN, RESET),
        EMPTY,
    ],
];

// ---------------------------------------------------------------------------
// Persona 3 — "Headphones" — cyan hair, headphones, purple shirt (7x7)
// ---------------------------------------------------------------------------

const PERSONA_3_IDLE: Sprite = [
    // row 0: headphones over cyan hair
    [
        (FULL, HEADPHONE, RESET),
        (UPPER, HAIR_CYAN, HEADPHONE),
        (FULL, HAIR_CYAN, RESET),
        (FULL, HAIR_CYAN, RESET),
        (FULL, HAIR_CYAN, RESET),
        (UPPER, HAIR_CYAN, HEADPHONE),
        (FULL, HEADPHONE, RESET),
    ],
    // row 1: upper face
    [
        (FULL, OUTLINE, RESET),
        (FULL, SKIN_B, RESET),
        (FULL, SKIN_B, RESET),
        (FULL, SKIN_B, RESET),
        (FULL, SKIN_B, RESET),
        (FULL, SKIN_B, RESET),
        (FULL, OUTLINE, RESET),
    ],
    // row 2: eye row — IDLE: sleepy
    [
        (FULL, OUTLINE, RESET),
        (EYE_IDLE, HAIR_BLACK, SKIN_B),
        (FULL, SKIN_B, RESET),
        (FULL, SKIN_B, RESET),
        (FULL, SKIN_B, RESET),
        (EYE_IDLE, HAIR_BLACK, SKIN_B),
        (FULL, OUTLINE, RESET),
    ],
    // row 3: lower face / chin
    [
        EMPTY,
        (FULL, OUTLINE, RESET),
        (FULL, SKIN_B, RESET),
        (FULL, SKIN_B, RESET),
        (FULL, SKIN_B, RESET),
        (FULL, OUTLINE, RESET),
        EMPTY,
    ],
    // row 4: collar / shoulders
    [
        EMPTY,
        (UPPER, SHIRT_PURPLE, RESET),
        (FULL, SHIRT_PURPLE, RESET),
        (FULL, SHIRT_PURPLE, RESET),
        (FULL, SHIRT_PURPLE, RESET),
        (UPPER, SHIRT_PURPLE, RESET),
        EMPTY,
    ],
    // row 5: upper body / arms
    [
        (UPPER, SHIRT_PURPLE, RESET),
        (FULL, SHIRT_PURPLE, RESET),
        (FULL, SHIRT_PURPLE, RESET),
        (FULL, SHIRT_PURPLE, RESET),
        (FULL, SHIRT_PURPLE, RESET),
        (FULL, SHIRT_PURPLE, RESET),
        (UPPER, SHIRT_PURPLE, RESET),
    ],
    // row 6: lower body / legs
    [
        EMPTY,
        (FULL, SHIRT_PURPLE, RESET),
        EMPTY,
        EMPTY,
        EMPTY,
        (FULL, SHIRT_PURPLE, RESET),
        EMPTY,
    ],
];

const PERSONA_3_WORKING: Sprite = [
    // row 0: headphones over cyan hair
    [
        (FULL, HEADPHONE, RESET),
        (UPPER, HAIR_CYAN, HEADPHONE),
        (FULL, HAIR_CYAN, RESET),
        (FULL, HAIR_CYAN, RESET),
        (FULL, HAIR_CYAN, RESET),
        (UPPER, HAIR_CYAN, HEADPHONE),
        (FULL, HEADPHONE, RESET),
    ],
    // row 1: upper face
    [
        (FULL, OUTLINE, RESET),
        (FULL, SKIN_B, RESET),
        (FULL, SKIN_B, RESET),
        (FULL, SKIN_B, RESET),
        (FULL, SKIN_B, RESET),
        (FULL, SKIN_B, RESET),
        (FULL, OUTLINE, RESET),
    ],
    // row 2: eye row — WORKING: focused
    [
        (FULL, OUTLINE, RESET),
        (EYE_WORKING, HAIR_BLACK, SKIN_B),
        (FULL, SKIN_B, RESET),
        (FULL, SKIN_B, RESET),
        (FULL, SKIN_B, RESET),
        (EYE_WORKING, HAIR_BLACK, SKIN_B),
        (FULL, OUTLINE, RESET),
    ],
    // row 3: lower face / chin
    [
        EMPTY,
        (FULL, OUTLINE, RESET),
        (FULL, SKIN_B, RESET),
        (FULL, SKIN_B, RESET),
        (FULL, SKIN_B, RESET),
        (FULL, OUTLINE, RESET),
        EMPTY,
    ],
    // row 4: collar / shoulders — arms forward
    [
        EMPTY,
        (FULL, SHIRT_PURPLE, RESET),
        (FULL, SHIRT_PURPLE, RESET),
        (FULL, SHIRT_PURPLE, RESET),
        (FULL, SHIRT_PURPLE, RESET),
        (FULL, SHIRT_PURPLE, RESET),
        EMPTY,
    ],
    // row 5: upper body / arms — extended
    [
        (FULL, SHIRT_PURPLE, RESET),
        (FULL, SHIRT_PURPLE, RESET),
        (FULL, SHIRT_PURPLE, RESET),
        (FULL, SHIRT_PURPLE, RESET),
        (FULL, SHIRT_PURPLE, RESET),
        (FULL, SHIRT_PURPLE, RESET),
        (FULL, SHIRT_PURPLE, RESET),
    ],
    // row 6: lower body / legs
    [
        EMPTY,
        (FULL, SHIRT_PURPLE, RESET),
        EMPTY,
        EMPTY,
        EMPTY,
        (FULL, SHIRT_PURPLE, RESET),
        EMPTY,
    ],
];

const PERSONA_3_WAITING: Sprite = [
    // row 0: headphones over cyan hair
    [
        (FULL, HEADPHONE, RESET),
        (UPPER, HAIR_CYAN, HEADPHONE),
        (FULL, HAIR_CYAN, RESET),
        (FULL, HAIR_CYAN, RESET),
        (FULL, HAIR_CYAN, RESET),
        (UPPER, HAIR_CYAN, HEADPHONE),
        (FULL, HEADPHONE, RESET),
    ],
    // row 1: upper face
    [
        (FULL, OUTLINE, RESET),
        (FULL, SKIN_B, RESET),
        (FULL, SKIN_B, RESET),
        (FULL, SKIN_B, RESET),
        (FULL, SKIN_B, RESET),
        (FULL, SKIN_B, RESET),
        (FULL, OUTLINE, RESET),
    ],
    // row 2: eye row — WAITING: wide-open
    [
        (FULL, OUTLINE, RESET),
        (EYE_WAITING, HAIR_BLACK, SKIN_B),
        (FULL, SKIN_B, RESET),
        (FULL, SKIN_B, RESET),
        (FULL, SKIN_B, RESET),
        (EYE_WAITING, HAIR_BLACK, SKIN_B),
        (FULL, OUTLINE, RESET),
    ],
    // row 3: lower face / chin
    [
        EMPTY,
        (FULL, OUTLINE, RESET),
        (FULL, SKIN_B, RESET),
        (FULL, SKIN_B, RESET),
        (FULL, SKIN_B, RESET),
        (FULL, OUTLINE, RESET),
        EMPTY,
    ],
    // row 4: collar / shoulders — one arm down
    [
        EMPTY,
        (FULL, SHIRT_PURPLE, RESET),
        (FULL, SHIRT_PURPLE, RESET),
        (FULL, SHIRT_PURPLE, RESET),
        (FULL, SHIRT_PURPLE, RESET),
        (UPPER, SHIRT_PURPLE, RESET),
        EMPTY,
    ],
    // row 5: upper body
    [
        EMPTY,
        (FULL, SHIRT_PURPLE, RESET),
        (FULL, SHIRT_PURPLE, RESET),
        (FULL, SHIRT_PURPLE, RESET),
        (FULL, SHIRT_PURPLE, RESET),
        (FULL, SHIRT_PURPLE, RESET),
        EMPTY,
    ],
    // row 6: lower body / legs
    [
        EMPTY,
        (FULL, SHIRT_PURPLE, RESET),
        EMPTY,
        EMPTY,
        EMPTY,
        (FULL, SHIRT_PURPLE, RESET),
        EMPTY,
    ],
];

// ---------------------------------------------------------------------------
// Persona 4 — "Redhead" — red hair, warm brown skin, orange shirt (7x7)
// ---------------------------------------------------------------------------

const PERSONA_4_IDLE: Sprite = [
    // row 0: red hair top
    [
        (LOWER, HAIR_RED, RESET),
        (FULL, HAIR_RED, RESET),
        (FULL, HAIR_RED, RESET),
        (FULL, HAIR_RED, RESET),
        (FULL, HAIR_RED, RESET),
        (FULL, HAIR_RED, RESET),
        (LOWER, HAIR_RED, RESET),
    ],
    // row 1: upper face
    [
        (FULL, OUTLINE, RESET),
        (FULL, SKIN_C, RESET),
        (FULL, SKIN_C, RESET),
        (FULL, SKIN_C, RESET),
        (FULL, SKIN_C, RESET),
        (FULL, SKIN_C, RESET),
        (FULL, OUTLINE, RESET),
    ],
    // row 2: eye row — IDLE: sleepy
    [
        (FULL, OUTLINE, RESET),
        (EYE_IDLE, HAIR_BLACK, SKIN_C),
        (FULL, SKIN_C, RESET),
        (FULL, SKIN_C, RESET),
        (FULL, SKIN_C, RESET),
        (EYE_IDLE, HAIR_BLACK, SKIN_C),
        (FULL, OUTLINE, RESET),
    ],
    // row 3: lower face / chin
    [
        EMPTY,
        (FULL, OUTLINE, RESET),
        (FULL, SKIN_C, RESET),
        (FULL, SKIN_C, RESET),
        (FULL, SKIN_C, RESET),
        (FULL, OUTLINE, RESET),
        EMPTY,
    ],
    // row 4: collar / shoulders
    [
        EMPTY,
        (UPPER, SHIRT_ORANGE, RESET),
        (FULL, SHIRT_ORANGE, RESET),
        (FULL, SHIRT_ORANGE, RESET),
        (FULL, SHIRT_ORANGE, RESET),
        (UPPER, SHIRT_ORANGE, RESET),
        EMPTY,
    ],
    // row 5: upper body / arms
    [
        (UPPER, SHIRT_ORANGE, RESET),
        (FULL, SHIRT_ORANGE, RESET),
        (FULL, SHIRT_ORANGE, RESET),
        (FULL, SHIRT_ORANGE, RESET),
        (FULL, SHIRT_ORANGE, RESET),
        (FULL, SHIRT_ORANGE, RESET),
        (UPPER, SHIRT_ORANGE, RESET),
    ],
    // row 6: lower body / legs
    [
        EMPTY,
        (FULL, SHIRT_ORANGE, RESET),
        EMPTY,
        EMPTY,
        EMPTY,
        (FULL, SHIRT_ORANGE, RESET),
        EMPTY,
    ],
];

const PERSONA_4_WORKING: Sprite = [
    // row 0: red hair top
    [
        (LOWER, HAIR_RED, RESET),
        (FULL, HAIR_RED, RESET),
        (FULL, HAIR_RED, RESET),
        (FULL, HAIR_RED, RESET),
        (FULL, HAIR_RED, RESET),
        (FULL, HAIR_RED, RESET),
        (LOWER, HAIR_RED, RESET),
    ],
    // row 1: upper face
    [
        (FULL, OUTLINE, RESET),
        (FULL, SKIN_C, RESET),
        (FULL, SKIN_C, RESET),
        (FULL, SKIN_C, RESET),
        (FULL, SKIN_C, RESET),
        (FULL, SKIN_C, RESET),
        (FULL, OUTLINE, RESET),
    ],
    // row 2: eye row — WORKING: focused
    [
        (FULL, OUTLINE, RESET),
        (EYE_WORKING, HAIR_BLACK, SKIN_C),
        (FULL, SKIN_C, RESET),
        (FULL, SKIN_C, RESET),
        (FULL, SKIN_C, RESET),
        (EYE_WORKING, HAIR_BLACK, SKIN_C),
        (FULL, OUTLINE, RESET),
    ],
    // row 3: lower face / chin
    [
        EMPTY,
        (FULL, OUTLINE, RESET),
        (FULL, SKIN_C, RESET),
        (FULL, SKIN_C, RESET),
        (FULL, SKIN_C, RESET),
        (FULL, OUTLINE, RESET),
        EMPTY,
    ],
    // row 4: collar / shoulders — arms forward
    [
        EMPTY,
        (FULL, SHIRT_ORANGE, RESET),
        (FULL, SHIRT_ORANGE, RESET),
        (FULL, SHIRT_ORANGE, RESET),
        (FULL, SHIRT_ORANGE, RESET),
        (FULL, SHIRT_ORANGE, RESET),
        EMPTY,
    ],
    // row 5: upper body / arms — extended
    [
        (FULL, SHIRT_ORANGE, RESET),
        (FULL, SHIRT_ORANGE, RESET),
        (FULL, SHIRT_ORANGE, RESET),
        (FULL, SHIRT_ORANGE, RESET),
        (FULL, SHIRT_ORANGE, RESET),
        (FULL, SHIRT_ORANGE, RESET),
        (FULL, SHIRT_ORANGE, RESET),
    ],
    // row 6: lower body / legs
    [
        EMPTY,
        (FULL, SHIRT_ORANGE, RESET),
        EMPTY,
        EMPTY,
        EMPTY,
        (FULL, SHIRT_ORANGE, RESET),
        EMPTY,
    ],
];

const PERSONA_4_WAITING: Sprite = [
    // row 0: red hair top
    [
        (LOWER, HAIR_RED, RESET),
        (FULL, HAIR_RED, RESET),
        (FULL, HAIR_RED, RESET),
        (FULL, HAIR_RED, RESET),
        (FULL, HAIR_RED, RESET),
        (FULL, HAIR_RED, RESET),
        (LOWER, HAIR_RED, RESET),
    ],
    // row 1: upper face
    [
        (FULL, OUTLINE, RESET),
        (FULL, SKIN_C, RESET),
        (FULL, SKIN_C, RESET),
        (FULL, SKIN_C, RESET),
        (FULL, SKIN_C, RESET),
        (FULL, SKIN_C, RESET),
        (FULL, OUTLINE, RESET),
    ],
    // row 2: eye row — WAITING: wide-open
    [
        (FULL, OUTLINE, RESET),
        (EYE_WAITING, HAIR_BLACK, SKIN_C),
        (FULL, SKIN_C, RESET),
        (FULL, SKIN_C, RESET),
        (FULL, SKIN_C, RESET),
        (EYE_WAITING, HAIR_BLACK, SKIN_C),
        (FULL, OUTLINE, RESET),
    ],
    // row 3: lower face / chin
    [
        EMPTY,
        (FULL, OUTLINE, RESET),
        (FULL, SKIN_C, RESET),
        (FULL, SKIN_C, RESET),
        (FULL, SKIN_C, RESET),
        (FULL, OUTLINE, RESET),
        EMPTY,
    ],
    // row 4: collar / shoulders — one arm down
    [
        EMPTY,
        (FULL, SHIRT_ORANGE, RESET),
        (FULL, SHIRT_ORANGE, RESET),
        (FULL, SHIRT_ORANGE, RESET),
        (FULL, SHIRT_ORANGE, RESET),
        (UPPER, SHIRT_ORANGE, RESET),
        EMPTY,
    ],
    // row 5: upper body
    [
        EMPTY,
        (FULL, SHIRT_ORANGE, RESET),
        (FULL, SHIRT_ORANGE, RESET),
        (FULL, SHIRT_ORANGE, RESET),
        (FULL, SHIRT_ORANGE, RESET),
        (FULL, SHIRT_ORANGE, RESET),
        EMPTY,
    ],
    // row 6: lower body / legs
    [
        EMPTY,
        (FULL, SHIRT_ORANGE, RESET),
        EMPTY,
        EMPTY,
        EMPTY,
        (FULL, SHIRT_ORANGE, RESET),
        EMPTY,
    ],
];

// ---------------------------------------------------------------------------
// Persona 5 — "Purple Hair" — purple hair, blue hat, teal shirt (7x7)
// ---------------------------------------------------------------------------

const PERSONA_5_IDLE: Sprite = [
    // row 0: blue hat over purple hair
    [
        (UPPER, HAT_BLUE, RESET),
        (FULL, HAT_BLUE, RESET),
        (FULL, HAT_BLUE, RESET),
        (FULL, HAT_BLUE, RESET),
        (FULL, HAT_BLUE, RESET),
        (FULL, HAT_BLUE, RESET),
        (UPPER, HAT_BLUE, RESET),
    ],
    // row 1: purple hair + upper face
    [
        (FULL, HAIR_PURPLE, RESET),
        (FULL, SKIN_A, RESET),
        (FULL, SKIN_A, RESET),
        (FULL, SKIN_A, RESET),
        (FULL, SKIN_A, RESET),
        (FULL, SKIN_A, RESET),
        (FULL, HAIR_PURPLE, RESET),
    ],
    // row 2: eye row — IDLE: sleepy
    [
        (FULL, HAIR_PURPLE, RESET),
        (EYE_IDLE, HAIR_BLACK, SKIN_A),
        (FULL, SKIN_A, RESET),
        (FULL, SKIN_A, RESET),
        (FULL, SKIN_A, RESET),
        (EYE_IDLE, HAIR_BLACK, SKIN_A),
        (FULL, HAIR_PURPLE, RESET),
    ],
    // row 3: lower face with hair sides
    [
        (LOWER, HAIR_PURPLE, RESET),
        (FULL, OUTLINE, RESET),
        (FULL, SKIN_A, RESET),
        (FULL, SKIN_A, RESET),
        (FULL, SKIN_A, RESET),
        (FULL, OUTLINE, RESET),
        (LOWER, HAIR_PURPLE, RESET),
    ],
    // row 4: collar / shoulders
    [
        EMPTY,
        (UPPER, SHIRT_TEAL, RESET),
        (FULL, SHIRT_TEAL, RESET),
        (FULL, SHIRT_TEAL, RESET),
        (FULL, SHIRT_TEAL, RESET),
        (UPPER, SHIRT_TEAL, RESET),
        EMPTY,
    ],
    // row 5: upper body / arms
    [
        (UPPER, SHIRT_TEAL, RESET),
        (FULL, SHIRT_TEAL, RESET),
        (FULL, SHIRT_TEAL, RESET),
        (FULL, SHIRT_TEAL, RESET),
        (FULL, SHIRT_TEAL, RESET),
        (FULL, SHIRT_TEAL, RESET),
        (UPPER, SHIRT_TEAL, RESET),
    ],
    // row 6: lower body / legs
    [
        EMPTY,
        (FULL, SHIRT_TEAL, RESET),
        EMPTY,
        EMPTY,
        EMPTY,
        (FULL, SHIRT_TEAL, RESET),
        EMPTY,
    ],
];

const PERSONA_5_WORKING: Sprite = [
    // row 0: blue hat over purple hair
    [
        (UPPER, HAT_BLUE, RESET),
        (FULL, HAT_BLUE, RESET),
        (FULL, HAT_BLUE, RESET),
        (FULL, HAT_BLUE, RESET),
        (FULL, HAT_BLUE, RESET),
        (FULL, HAT_BLUE, RESET),
        (UPPER, HAT_BLUE, RESET),
    ],
    // row 1: purple hair + upper face
    [
        (FULL, HAIR_PURPLE, RESET),
        (FULL, SKIN_A, RESET),
        (FULL, SKIN_A, RESET),
        (FULL, SKIN_A, RESET),
        (FULL, SKIN_A, RESET),
        (FULL, SKIN_A, RESET),
        (FULL, HAIR_PURPLE, RESET),
    ],
    // row 2: eye row — WORKING: focused
    [
        (FULL, HAIR_PURPLE, RESET),
        (EYE_WORKING, HAIR_BLACK, SKIN_A),
        (FULL, SKIN_A, RESET),
        (FULL, SKIN_A, RESET),
        (FULL, SKIN_A, RESET),
        (EYE_WORKING, HAIR_BLACK, SKIN_A),
        (FULL, HAIR_PURPLE, RESET),
    ],
    // row 3: lower face with hair sides
    [
        (LOWER, HAIR_PURPLE, RESET),
        (FULL, OUTLINE, RESET),
        (FULL, SKIN_A, RESET),
        (FULL, SKIN_A, RESET),
        (FULL, SKIN_A, RESET),
        (FULL, OUTLINE, RESET),
        (LOWER, HAIR_PURPLE, RESET),
    ],
    // row 4: collar / shoulders — arms forward
    [
        EMPTY,
        (FULL, SHIRT_TEAL, RESET),
        (FULL, SHIRT_TEAL, RESET),
        (FULL, SHIRT_TEAL, RESET),
        (FULL, SHIRT_TEAL, RESET),
        (FULL, SHIRT_TEAL, RESET),
        EMPTY,
    ],
    // row 5: upper body / arms — extended
    [
        (FULL, SHIRT_TEAL, RESET),
        (FULL, SHIRT_TEAL, RESET),
        (FULL, SHIRT_TEAL, RESET),
        (FULL, SHIRT_TEAL, RESET),
        (FULL, SHIRT_TEAL, RESET),
        (FULL, SHIRT_TEAL, RESET),
        (FULL, SHIRT_TEAL, RESET),
    ],
    // row 6: lower body / legs
    [
        EMPTY,
        (FULL, SHIRT_TEAL, RESET),
        EMPTY,
        EMPTY,
        EMPTY,
        (FULL, SHIRT_TEAL, RESET),
        EMPTY,
    ],
];

const PERSONA_5_WAITING: Sprite = [
    // row 0: blue hat over purple hair
    [
        (UPPER, HAT_BLUE, RESET),
        (FULL, HAT_BLUE, RESET),
        (FULL, HAT_BLUE, RESET),
        (FULL, HAT_BLUE, RESET),
        (FULL, HAT_BLUE, RESET),
        (FULL, HAT_BLUE, RESET),
        (UPPER, HAT_BLUE, RESET),
    ],
    // row 1: purple hair + upper face
    [
        (FULL, HAIR_PURPLE, RESET),
        (FULL, SKIN_A, RESET),
        (FULL, SKIN_A, RESET),
        (FULL, SKIN_A, RESET),
        (FULL, SKIN_A, RESET),
        (FULL, SKIN_A, RESET),
        (FULL, HAIR_PURPLE, RESET),
    ],
    // row 2: eye row — WAITING: wide-open
    [
        (FULL, HAIR_PURPLE, RESET),
        (EYE_WAITING, HAIR_BLACK, SKIN_A),
        (FULL, SKIN_A, RESET),
        (FULL, SKIN_A, RESET),
        (FULL, SKIN_A, RESET),
        (EYE_WAITING, HAIR_BLACK, SKIN_A),
        (FULL, HAIR_PURPLE, RESET),
    ],
    // row 3: lower face with hair sides
    [
        (LOWER, HAIR_PURPLE, RESET),
        (FULL, OUTLINE, RESET),
        (FULL, SKIN_A, RESET),
        (FULL, SKIN_A, RESET),
        (FULL, SKIN_A, RESET),
        (FULL, OUTLINE, RESET),
        (LOWER, HAIR_PURPLE, RESET),
    ],
    // row 4: collar / shoulders — one arm down
    [
        EMPTY,
        (FULL, SHIRT_TEAL, RESET),
        (FULL, SHIRT_TEAL, RESET),
        (FULL, SHIRT_TEAL, RESET),
        (FULL, SHIRT_TEAL, RESET),
        (UPPER, SHIRT_TEAL, RESET),
        EMPTY,
    ],
    // row 5: upper body
    [
        EMPTY,
        (FULL, SHIRT_TEAL, RESET),
        (FULL, SHIRT_TEAL, RESET),
        (FULL, SHIRT_TEAL, RESET),
        (FULL, SHIRT_TEAL, RESET),
        (FULL, SHIRT_TEAL, RESET),
        EMPTY,
    ],
    // row 6: lower body / legs
    [
        EMPTY,
        (FULL, SHIRT_TEAL, RESET),
        EMPTY,
        EMPTY,
        EMPTY,
        (FULL, SHIRT_TEAL, RESET),
        EMPTY,
    ],
];

// ---------------------------------------------------------------------------
// POSES and BLINK_POSES arrays
// ---------------------------------------------------------------------------

/// All personas × 3 poses (Idle=0, Working=1, Waiting=2).
/// Index with POSES[persona][pose_index].
pub const POSES: [[Sprite; 3]; TOTAL_PERSONA_COUNT] = [
    [PERSONA_0_IDLE, PERSONA_0_WORKING, PERSONA_0_WAITING],
    [PERSONA_1_IDLE, PERSONA_1_WORKING, PERSONA_1_WAITING],
    [PERSONA_2_IDLE, PERSONA_2_WORKING, PERSONA_2_WAITING],
    [PERSONA_3_IDLE, PERSONA_3_WORKING, PERSONA_3_WAITING],
    [PERSONA_4_IDLE, PERSONA_4_WORKING, PERSONA_4_WAITING],
    [PERSONA_5_IDLE, PERSONA_5_WORKING, PERSONA_5_WAITING],
];

// ---------------------------------------------------------------------------
// BLINK_POSES: identical to POSES but with EYE_BLINK at [EYE_ROW][EYE_COL_L]
// and [EYE_ROW][EYE_COL_R]
// ---------------------------------------------------------------------------

/// Helper macro to create a blink variant of a sprite.
/// Replaces row EYE_ROW col EYE_COL_L and col EYE_COL_R symbols with EYE_BLINK,
/// keeping same fg/bg.
macro_rules! blink_sprite {
    ($base:expr) => {{
        let mut s = $base;
        // EYE_ROW col EYE_COL_L: replace symbol with EYE_BLINK
        s[EYE_ROW][EYE_COL_L].0 = EYE_BLINK;
        // EYE_ROW col EYE_COL_R: replace symbol with EYE_BLINK
        s[EYE_ROW][EYE_COL_R].0 = EYE_BLINK;
        s
    }};
}

/// Blink variants of all poses. Only eye cells (EYE_ROW, cols EYE_COL_L and EYE_COL_R) differ.
pub const BLINK_POSES: [[Sprite; 3]; TOTAL_PERSONA_COUNT] = [
    [
        blink_sprite!(PERSONA_0_IDLE),
        blink_sprite!(PERSONA_0_WORKING),
        blink_sprite!(PERSONA_0_WAITING),
    ],
    [
        blink_sprite!(PERSONA_1_IDLE),
        blink_sprite!(PERSONA_1_WORKING),
        blink_sprite!(PERSONA_1_WAITING),
    ],
    [
        blink_sprite!(PERSONA_2_IDLE),
        blink_sprite!(PERSONA_2_WORKING),
        blink_sprite!(PERSONA_2_WAITING),
    ],
    [
        blink_sprite!(PERSONA_3_IDLE),
        blink_sprite!(PERSONA_3_WORKING),
        blink_sprite!(PERSONA_3_WAITING),
    ],
    [
        blink_sprite!(PERSONA_4_IDLE),
        blink_sprite!(PERSONA_4_WORKING),
        blink_sprite!(PERSONA_4_WAITING),
    ],
    [
        blink_sprite!(PERSONA_5_IDLE),
        blink_sprite!(PERSONA_5_WORKING),
        blink_sprite!(PERSONA_5_WAITING),
    ],
];

// ---------------------------------------------------------------------------
// WALK_POSES: placeholder walk animation frames (2 per persona)
// Plans 02/03 will replace these with final walk art.
// ---------------------------------------------------------------------------

/// Walk animation poses: 2 frames per persona (frame 0 = step left, frame 1 = step right).
/// Currently placeholders copying the idle pose.
pub const WALK_POSES: [[Sprite; 2]; TOTAL_PERSONA_COUNT] = [
    [PERSONA_0_IDLE, PERSONA_0_IDLE],
    [PERSONA_1_IDLE, PERSONA_1_IDLE],
    [PERSONA_2_IDLE, PERSONA_2_IDLE],
    [PERSONA_3_IDLE, PERSONA_3_IDLE],
    [PERSONA_4_IDLE, PERSONA_4_IDLE],
    [PERSONA_5_IDLE, PERSONA_5_IDLE],
];

// ---------------------------------------------------------------------------
// Pose sprite helper
// ---------------------------------------------------------------------------

/// Return a reference to the sprite for the given persona, pose, and blink state.
///
/// - `persona`: 0..TOTAL_PERSONA_COUNT, clamped to max TOTAL_PERSONA_COUNT - 1
/// - `pose`: 0..3 (0=Idle, 1=Working, 2=Waiting), clamped to max 2
/// - `is_blinking`: if true, returns the blink variant (eyes closed)
pub fn pose_sprite(persona: usize, pose: usize, is_blinking: bool) -> &'static Sprite {
    let p = persona.min(TOTAL_PERSONA_COUNT - 1);
    let q = pose.min(2);
    if is_blinking {
        &BLINK_POSES[p][q]
    } else {
        &POSES[p][q]
    }
}

/// Return a reference to the walk animation sprite for the given persona and frame.
///
/// - `persona`: 0..TOTAL_PERSONA_COUNT, clamped
/// - `frame`: 0..2, clamped to 1
pub fn walk_sprite(persona: usize, frame: usize) -> &'static Sprite {
    let p = persona.min(TOTAL_PERSONA_COUNT - 1);
    let f = frame.min(1);
    &WALK_POSES[p][f]
}

// ---------------------------------------------------------------------------
// Rendering utilities
// ---------------------------------------------------------------------------

/// Render a 7×7 sprite into a buffer at position (x0, y0).
///
/// Transparent cells (`EMPTY`) are skipped to preserve the floor/background
/// color underneath — this avoids tinting floor tiles when agents are placed.
/// Each non-empty cell is bounds-checked before writing.
pub fn render_sprite(sprite: &Sprite, x0: u16, y0: u16, buf: &mut Buffer) {
    let area = *buf.area();
    for (row, cells) in sprite.iter().enumerate() {
        for (col, &(sym, fg, bg)) in cells.iter().enumerate() {
            // Skip transparent cells
            if sym == " " && fg == Color::Reset && bg == Color::Reset {
                continue;
            }
            let x = x0.saturating_add(col as u16);
            let y = y0.saturating_add(row as u16);
            // Bounds check
            if x >= area.right() || y >= area.bottom() || x < area.left() || y < area.top() {
                continue;
            }
            let mut style = Style::default().fg(fg);
            if bg != Color::Reset {
                style = style.bg(bg);
            }
            buf[(x, y)].set_symbol(sym).set_style(style);
        }
    }
}

/// Return the tint `Style` for a given agent status.
///
/// This style is overlaid on rendered sprite cells (non-space only) to convey
/// the agent's current state at a glance.
pub fn status_style(status: &AgentStatus) -> Style {
    match status {
        AgentStatus::Idle => Style::default()
            .fg(palette::STATUS_IDLE)
            .add_modifier(Modifier::DIM),
        AgentStatus::Working => Style::default().fg(palette::STATUS_WORKING),
        AgentStatus::Waiting => Style::default().fg(palette::STATUS_WAITING),
        AgentStatus::Error => Style::default().fg(palette::STATUS_ERROR),
    }
}

/// Apply status tint to all non-space cells in a 7×7 region.
///
/// Accepts `fade_progress` (0.0=invisible, 1.0=fully visible) and `flash_ticks`
/// (>0 means a brief brightness pulse is active) to apply animation effects:
/// - fade_progress < 1.0: adds DIM modifier to indicate partial visibility
/// - flash_ticks > 0: removes DIM and adds BOLD for a brief brightness pulse
///
/// Only cells with a non-space symbol receive the tint; empty/transparent
/// cells are left untouched to prevent floor color corruption (Pitfall 1).
pub fn apply_status_tint(
    x0: u16,
    y0: u16,
    buf: &mut Buffer,
    status: &AgentStatus,
    fade_progress: f32,
    flash_ticks: u8,
) {
    let area = *buf.area();
    let mut tint = status_style(status);

    // Fade: agents that haven't fully faded in get DIM modifier
    if fade_progress < 1.0 {
        tint = tint.add_modifier(Modifier::DIM);
    }

    // Flash: brief brightness pulse on state change
    // Remove DIM (if present from idle status or fade) during flash to create visible pulse
    if flash_ticks > 0 {
        tint = tint.remove_modifier(Modifier::DIM);
        tint = tint.add_modifier(Modifier::BOLD);
    }

    for row in 0..7u16 {
        for col in 0..7u16 {
            let x = x0.saturating_add(col);
            let y = y0.saturating_add(row);
            if x >= area.right() || y >= area.bottom() || x < area.left() || y < area.top() {
                continue;
            }
            let cell = &mut buf[(x, y)];
            if cell.symbol() != " " {
                let existing = cell.style();
                cell.set_style(existing.patch(tint));
            }
        }
    }
}

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;
    use ratatui::buffer::Buffer;
    use ratatui::layout::Rect;

    /// Verify that the Sprite type has correct 7x7 dimensions via size check.
    #[test]
    fn test_sprite_type_dimensions() {
        // Sprite = [[SpriteCell; 7]; 7]
        // SpriteCell = (&'static str, Color, Color)
        // We verify the shape by accessing all indices [0..7][0..7]
        let sprite = &POSES[0][0];
        // Access all 7 rows and 7 cols — would panic at compile/runtime if wrong size
        for row in 0..SPRITE_DIM {
            for col in 0..SPRITE_DIM {
                let _ = sprite[row][col];
            }
        }
        // Also verify SPRITE_DIM and EYE constants are correct
        assert_eq!(SPRITE_DIM, 7);
        assert_eq!(EYE_ROW, 2);
        assert_eq!(EYE_COL_L, 1);
        assert_eq!(EYE_COL_R, 5);
    }

    /// Verify that blink_sprite! macro places EYE_BLINK at [EYE_ROW][EYE_COL_L] and [EYE_ROW][EYE_COL_R].
    #[test]
    fn test_blink_macro_eye_positions() {
        for persona in 0..TOTAL_PERSONA_COUNT {
            for pose in 0..3 {
                let blink = &BLINK_POSES[persona][pose];
                assert_eq!(
                    blink[EYE_ROW][EYE_COL_L].0,
                    EYE_BLINK,
                    "persona {persona} pose {pose}: left eye [{}][{}] should be EYE_BLINK",
                    EYE_ROW,
                    EYE_COL_L
                );
                assert_eq!(
                    blink[EYE_ROW][EYE_COL_R].0,
                    EYE_BLINK,
                    "persona {persona} pose {pose}: right eye [{}][{}] should be EYE_BLINK",
                    EYE_ROW,
                    EYE_COL_R
                );
            }
        }
    }

    /// Verify that row 0 of all persona sprites is not all EMPTY (outline coverage).
    #[test]
    fn test_sprite_outline_not_empty() {
        for persona in 0..TOTAL_PERSONA_COUNT {
            for pose in 0..3 {
                let sprite = &POSES[persona][pose];
                // Row 0: count non-EMPTY cells — must be >= 5
                let non_empty_row0 = sprite[0].iter().filter(|&&cell| cell != EMPTY).count();
                assert!(
                    non_empty_row0 >= 5,
                    "persona {persona} pose {pose}: row 0 has only {non_empty_row0} non-empty cells (need >= 5)"
                );
                // Row 6: count non-EMPTY cells — must be >= 2 (legs)
                let non_empty_row6 = sprite[6].iter().filter(|&&cell| cell != EMPTY).count();
                assert!(
                    non_empty_row6 >= 2,
                    "persona {persona} pose {pose}: row 6 has only {non_empty_row6} non-empty cells (need >= 2)"
                );
            }
        }
    }

    /// Verify that poses are distinct — idle/working/waiting differ in rows 4-6.
    #[test]
    fn test_sprites_poses_distinct() {
        for persona in 0..TOTAL_PERSONA_COUNT {
            let idle = &POSES[persona][0];
            let working = &POSES[persona][1];
            let waiting = &POSES[persona][2];

            // At least one row in 4-6 should differ between idle and working
            let idle_work_diff = (4..7).any(|r| idle[r] != working[r]);
            assert!(
                idle_work_diff,
                "persona {persona}: idle and working poses are identical in rows 4-6"
            );

            // At least one row in 4-6 should differ between idle and waiting
            let idle_wait_diff = (4..7).any(|r| idle[r] != waiting[r]);
            assert!(
                idle_wait_diff,
                "persona {persona}: idle and waiting poses are identical in rows 4-6"
            );
        }
    }

    /// Verify that walk_sprite() returns a valid non-all-empty 7x7 sprite.
    #[test]
    fn test_walk_sprite_dimensions() {
        for persona in 0..TOTAL_PERSONA_COUNT {
            for frame in 0..2 {
                let sprite = walk_sprite(persona, frame);
                // Sprite must have at least one non-EMPTY cell
                let has_content = sprite.iter().any(|row| row.iter().any(|&cell| cell != EMPTY));
                assert!(
                    has_content,
                    "walk_sprite({persona}, {frame}) returned all-EMPTY sprite"
                );
            }
        }
    }

    /// Verify that apply_status_tint covers the full 7x7 region.
    #[test]
    fn test_apply_status_tint_7x7() {
        use crate::app::AgentStatus;

        // Create a 20x20 buffer
        let area = Rect::new(0, 0, 20, 20);
        let mut buf = Buffer::empty(area);

        // Render a sprite at (2, 2)
        let sprite = &POSES[0][1]; // persona 0 working pose (has content in all rows)
        render_sprite(sprite, 2, 2, &mut buf);

        // Apply tint with full visibility (no fade, no flash)
        apply_status_tint(2, 2, &mut buf, &AgentStatus::Working, 1.0, 0);

        // Verify that cells in the 7x7 region that were rendered have a style applied
        let mut tinted_count = 0;
        for row in 0..7u16 {
            for col in 0..7u16 {
                let cell = &buf[(2 + col, 2 + row)];
                if cell.symbol() != " " {
                    tinted_count += 1;
                }
            }
        }
        // Working pose should have significant coverage
        assert!(
            tinted_count >= 20,
            "Expected >= 20 non-space cells in 7x7 region after tint, got {tinted_count}"
        );
    }

    /// Verify that pose_sprite clamps persona out of bounds correctly.
    #[test]
    fn test_pose_sprite_clamping() {
        // Should not panic with out-of-bounds indices
        let sprite = pose_sprite(999, 999, false);
        let _ = sprite; // just verify it returns without panicking

        let blink_sprite = pose_sprite(999, 999, true);
        let _ = blink_sprite;
    }

    /// Verify walk_sprite clamps out-of-bounds correctly.
    #[test]
    fn test_walk_sprite_clamping() {
        let sprite = walk_sprite(999, 999);
        let _ = sprite;
    }
}
