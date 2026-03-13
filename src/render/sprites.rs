/// Sprite rendering primitives and persona definitions for Office Minions.
///
/// Each persona is a 5x5 grid of `SpriteCell` values rendered as chibi-style
/// pixel-art characters (big round head rows 0-2, small body rows 3-4).
///
/// Unicode block characters create the retro pixel look:
///   FULL  (U+2588 █) — filled solid block
///   UPPER (U+2580 ▀) — upper-half block
///   LOWER (U+2584 ▄) — lower-half block
///
/// Phase 3: PERSONAS replaced by POSES[6][3] (6 personas × 3 poses: Idle/Working/Waiting)
/// plus BLINK_POSES[6][3] variants with closed eyes.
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

/// A 5×5 grid of sprite cells.
pub type Sprite = [[SpriteCell; 5]; 5];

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

// Skin tones
const SKIN_A: Color = Color::Rgb(0xFF, 0xCC, 0x99); // light peach
const SKIN_B: Color = Color::Rgb(0xD4, 0x9A, 0x6A); // medium tan
const SKIN_C: Color = Color::Rgb(0x8B, 0x5E, 0x3C); // warm brown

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
// Persona 0 — "Spectacles" — dark hair, glasses, blue shirt
// ---------------------------------------------------------------------------

const PERSONA_0_IDLE: Sprite = [
    // row 0: hair (identical across all poses)
    [
        EMPTY,
        (FULL, HAIR_BLACK, RESET),
        (FULL, HAIR_BLACK, RESET),
        (FULL, HAIR_BLACK, RESET),
        EMPTY,
    ],
    // row 1: eyes + glasses — IDLE: sleepy eyes
    [
        (FULL, SKIN_A, RESET),
        (EYE_IDLE, GLASSES, SKIN_A),
        (FULL, SKIN_A, RESET),
        (EYE_IDLE, GLASSES, SKIN_A),
        (FULL, SKIN_A, RESET),
    ],
    // row 2: chin (identical across all poses)
    [
        EMPTY,
        (FULL, SKIN_A, RESET),
        (FULL, SKIN_A, RESET),
        (FULL, SKIN_A, RESET),
        EMPTY,
    ],
    // row 3: shoulders — Idle: relaxed
    [
        (UPPER, SHIRT_BLUE, RESET),
        (FULL, SHIRT_BLUE, RESET),
        (FULL, SHIRT_BLUE, RESET),
        (FULL, SHIRT_BLUE, RESET),
        (UPPER, SHIRT_BLUE, RESET),
    ],
    // row 4: body
    [
        EMPTY,
        (FULL, SHIRT_BLUE, RESET),
        (FULL, SHIRT_BLUE, RESET),
        (FULL, SHIRT_BLUE, RESET),
        EMPTY,
    ],
];

const PERSONA_0_WORKING: Sprite = [
    // row 0: hair
    [
        EMPTY,
        (FULL, HAIR_BLACK, RESET),
        (FULL, HAIR_BLACK, RESET),
        (FULL, HAIR_BLACK, RESET),
        EMPTY,
    ],
    // row 1: eyes — WORKING: focused dot eyes
    [
        (FULL, SKIN_A, RESET),
        (EYE_WORKING, GLASSES, SKIN_A),
        (FULL, SKIN_A, RESET),
        (EYE_WORKING, GLASSES, SKIN_A),
        (FULL, SKIN_A, RESET),
    ],
    // row 2: chin
    [
        EMPTY,
        (FULL, SKIN_A, RESET),
        (FULL, SKIN_A, RESET),
        (FULL, SKIN_A, RESET),
        EMPTY,
    ],
    // row 3: shoulders — Working: arms forward (full blocks at edges)
    [
        (FULL, SHIRT_BLUE, RESET),
        (FULL, SHIRT_BLUE, RESET),
        (FULL, SHIRT_BLUE, RESET),
        (FULL, SHIRT_BLUE, RESET),
        (FULL, SHIRT_BLUE, RESET),
    ],
    // row 4: body
    [
        EMPTY,
        (FULL, SHIRT_BLUE, RESET),
        (FULL, SHIRT_BLUE, RESET),
        (FULL, SHIRT_BLUE, RESET),
        EMPTY,
    ],
];

const PERSONA_0_WAITING: Sprite = [
    // row 0: hair
    [
        EMPTY,
        (FULL, HAIR_BLACK, RESET),
        (FULL, HAIR_BLACK, RESET),
        (FULL, HAIR_BLACK, RESET),
        EMPTY,
    ],
    // row 1: eyes — WAITING: wide-open
    [
        (FULL, SKIN_A, RESET),
        (EYE_WAITING, GLASSES, SKIN_A),
        (FULL, SKIN_A, RESET),
        (EYE_WAITING, GLASSES, SKIN_A),
        (FULL, SKIN_A, RESET),
    ],
    // row 2: chin
    [
        EMPTY,
        (FULL, SKIN_A, RESET),
        (FULL, SKIN_A, RESET),
        (FULL, SKIN_A, RESET),
        EMPTY,
    ],
    // row 3: shoulders — Waiting: one arm down (asymmetric)
    [
        EMPTY,
        (FULL, SHIRT_BLUE, RESET),
        (FULL, SHIRT_BLUE, RESET),
        (FULL, SHIRT_BLUE, RESET),
        (UPPER, SHIRT_BLUE, RESET),
    ],
    // row 4: body
    [
        EMPTY,
        (FULL, SHIRT_BLUE, RESET),
        (FULL, SHIRT_BLUE, RESET),
        (FULL, SHIRT_BLUE, RESET),
        EMPTY,
    ],
];

// ---------------------------------------------------------------------------
// Persona 1 — "Red Cap" — brown hair under a red cap, red shirt
// ---------------------------------------------------------------------------

const PERSONA_1_IDLE: Sprite = [
    // row 0: red cap
    [
        (UPPER, HAT_RED, RESET),
        (FULL, HAT_RED, RESET),
        (FULL, HAT_RED, RESET),
        (FULL, HAT_RED, RESET),
        (UPPER, HAT_RED, RESET),
    ],
    // row 1: eyes — IDLE: sleepy
    [
        (FULL, SKIN_B, RESET),
        (EYE_IDLE, HAIR_BROWN, SKIN_B),
        (FULL, SKIN_B, RESET),
        (EYE_IDLE, HAIR_BROWN, SKIN_B),
        (FULL, SKIN_B, RESET),
    ],
    // row 2: chin
    [
        EMPTY,
        (FULL, SKIN_B, RESET),
        (FULL, SKIN_B, RESET),
        (FULL, SKIN_B, RESET),
        EMPTY,
    ],
    // row 3: shoulders
    [
        (UPPER, SHIRT_RED, RESET),
        (FULL, SHIRT_RED, RESET),
        (FULL, SHIRT_RED, RESET),
        (FULL, SHIRT_RED, RESET),
        (UPPER, SHIRT_RED, RESET),
    ],
    // row 4: body
    [
        EMPTY,
        (FULL, SHIRT_RED, RESET),
        (FULL, SHIRT_RED, RESET),
        (FULL, SHIRT_RED, RESET),
        EMPTY,
    ],
];

const PERSONA_1_WORKING: Sprite = [
    // row 0: red cap
    [
        (UPPER, HAT_RED, RESET),
        (FULL, HAT_RED, RESET),
        (FULL, HAT_RED, RESET),
        (FULL, HAT_RED, RESET),
        (UPPER, HAT_RED, RESET),
    ],
    // row 1: eyes — WORKING: focused
    [
        (FULL, SKIN_B, RESET),
        (EYE_WORKING, HAIR_BROWN, SKIN_B),
        (FULL, SKIN_B, RESET),
        (EYE_WORKING, HAIR_BROWN, SKIN_B),
        (FULL, SKIN_B, RESET),
    ],
    // row 2: chin
    [
        EMPTY,
        (FULL, SKIN_B, RESET),
        (FULL, SKIN_B, RESET),
        (FULL, SKIN_B, RESET),
        EMPTY,
    ],
    // row 3: shoulders — arms forward
    [
        (FULL, SHIRT_RED, RESET),
        (FULL, SHIRT_RED, RESET),
        (FULL, SHIRT_RED, RESET),
        (FULL, SHIRT_RED, RESET),
        (FULL, SHIRT_RED, RESET),
    ],
    // row 4: body
    [
        EMPTY,
        (FULL, SHIRT_RED, RESET),
        (FULL, SHIRT_RED, RESET),
        (FULL, SHIRT_RED, RESET),
        EMPTY,
    ],
];

const PERSONA_1_WAITING: Sprite = [
    // row 0: red cap
    [
        (UPPER, HAT_RED, RESET),
        (FULL, HAT_RED, RESET),
        (FULL, HAT_RED, RESET),
        (FULL, HAT_RED, RESET),
        (UPPER, HAT_RED, RESET),
    ],
    // row 1: eyes — WAITING: wide-open
    [
        (FULL, SKIN_B, RESET),
        (EYE_WAITING, HAIR_BROWN, SKIN_B),
        (FULL, SKIN_B, RESET),
        (EYE_WAITING, HAIR_BROWN, SKIN_B),
        (FULL, SKIN_B, RESET),
    ],
    // row 2: chin
    [
        EMPTY,
        (FULL, SKIN_B, RESET),
        (FULL, SKIN_B, RESET),
        (FULL, SKIN_B, RESET),
        EMPTY,
    ],
    // row 3: shoulders — one arm down
    [
        EMPTY,
        (FULL, SHIRT_RED, RESET),
        (FULL, SHIRT_RED, RESET),
        (FULL, SHIRT_RED, RESET),
        (UPPER, SHIRT_RED, RESET),
    ],
    // row 4: body
    [
        EMPTY,
        (FULL, SHIRT_RED, RESET),
        (FULL, SHIRT_RED, RESET),
        (FULL, SHIRT_RED, RESET),
        EMPTY,
    ],
];

// ---------------------------------------------------------------------------
// Persona 2 — "Blonde Professional" — blonde hair, tie, green shirt
// ---------------------------------------------------------------------------

const PERSONA_2_IDLE: Sprite = [
    // row 0: blonde hair
    [
        EMPTY,
        (FULL, HAIR_BLONDE, RESET),
        (FULL, HAIR_BLONDE, RESET),
        (FULL, HAIR_BLONDE, RESET),
        EMPTY,
    ],
    // row 1: eyes — IDLE: sleepy
    [
        (FULL, SKIN_A, RESET),
        (EYE_IDLE, HAIR_BROWN, SKIN_A),
        (FULL, SKIN_A, RESET),
        (EYE_IDLE, HAIR_BROWN, SKIN_A),
        (FULL, SKIN_A, RESET),
    ],
    // row 2: chin
    [
        EMPTY,
        (FULL, SKIN_A, RESET),
        (FULL, SKIN_A, RESET),
        (FULL, SKIN_A, RESET),
        EMPTY,
    ],
    // row 3: shoulders + tie
    [
        (UPPER, SHIRT_GREEN, RESET),
        (FULL, SHIRT_GREEN, RESET),
        (FULL, TIE_RED, RESET),
        (FULL, SHIRT_GREEN, RESET),
        (UPPER, SHIRT_GREEN, RESET),
    ],
    // row 4: body + tie
    [
        EMPTY,
        (FULL, SHIRT_GREEN, RESET),
        (LOWER, TIE_RED, SHIRT_GREEN),
        (FULL, SHIRT_GREEN, RESET),
        EMPTY,
    ],
];

const PERSONA_2_WORKING: Sprite = [
    // row 0: blonde hair
    [
        EMPTY,
        (FULL, HAIR_BLONDE, RESET),
        (FULL, HAIR_BLONDE, RESET),
        (FULL, HAIR_BLONDE, RESET),
        EMPTY,
    ],
    // row 1: eyes — WORKING: focused
    [
        (FULL, SKIN_A, RESET),
        (EYE_WORKING, HAIR_BROWN, SKIN_A),
        (FULL, SKIN_A, RESET),
        (EYE_WORKING, HAIR_BROWN, SKIN_A),
        (FULL, SKIN_A, RESET),
    ],
    // row 2: chin
    [
        EMPTY,
        (FULL, SKIN_A, RESET),
        (FULL, SKIN_A, RESET),
        (FULL, SKIN_A, RESET),
        EMPTY,
    ],
    // row 3: shoulders + tie — arms forward
    [
        (FULL, SHIRT_GREEN, RESET),
        (FULL, SHIRT_GREEN, RESET),
        (FULL, TIE_RED, RESET),
        (FULL, SHIRT_GREEN, RESET),
        (FULL, SHIRT_GREEN, RESET),
    ],
    // row 4: body + tie
    [
        EMPTY,
        (FULL, SHIRT_GREEN, RESET),
        (LOWER, TIE_RED, SHIRT_GREEN),
        (FULL, SHIRT_GREEN, RESET),
        EMPTY,
    ],
];

const PERSONA_2_WAITING: Sprite = [
    // row 0: blonde hair
    [
        EMPTY,
        (FULL, HAIR_BLONDE, RESET),
        (FULL, HAIR_BLONDE, RESET),
        (FULL, HAIR_BLONDE, RESET),
        EMPTY,
    ],
    // row 1: eyes — WAITING: wide-open
    [
        (FULL, SKIN_A, RESET),
        (EYE_WAITING, HAIR_BROWN, SKIN_A),
        (FULL, SKIN_A, RESET),
        (EYE_WAITING, HAIR_BROWN, SKIN_A),
        (FULL, SKIN_A, RESET),
    ],
    // row 2: chin
    [
        EMPTY,
        (FULL, SKIN_A, RESET),
        (FULL, SKIN_A, RESET),
        (FULL, SKIN_A, RESET),
        EMPTY,
    ],
    // row 3: shoulders + tie — one arm down
    [
        EMPTY,
        (FULL, SHIRT_GREEN, RESET),
        (FULL, TIE_RED, RESET),
        (FULL, SHIRT_GREEN, RESET),
        (UPPER, SHIRT_GREEN, RESET),
    ],
    // row 4: body + tie
    [
        EMPTY,
        (FULL, SHIRT_GREEN, RESET),
        (LOWER, TIE_RED, SHIRT_GREEN),
        (FULL, SHIRT_GREEN, RESET),
        EMPTY,
    ],
];

// ---------------------------------------------------------------------------
// Persona 3 — "Headphones" — cyan hair, headphones, purple shirt
// ---------------------------------------------------------------------------

const PERSONA_3_IDLE: Sprite = [
    // row 0: headphones over cyan hair
    [
        (FULL, HEADPHONE, RESET),
        (UPPER, HAIR_CYAN, HEADPHONE),
        (FULL, HAIR_CYAN, RESET),
        (UPPER, HAIR_CYAN, HEADPHONE),
        (FULL, HEADPHONE, RESET),
    ],
    // row 1: eyes — IDLE: sleepy
    [
        (FULL, SKIN_B, RESET),
        (EYE_IDLE, HAIR_BLACK, SKIN_B),
        (FULL, SKIN_B, RESET),
        (EYE_IDLE, HAIR_BLACK, SKIN_B),
        (FULL, SKIN_B, RESET),
    ],
    // row 2: chin
    [
        EMPTY,
        (FULL, SKIN_B, RESET),
        (FULL, SKIN_B, RESET),
        (FULL, SKIN_B, RESET),
        EMPTY,
    ],
    // row 3: shoulders
    [
        (UPPER, SHIRT_PURPLE, RESET),
        (FULL, SHIRT_PURPLE, RESET),
        (FULL, SHIRT_PURPLE, RESET),
        (FULL, SHIRT_PURPLE, RESET),
        (UPPER, SHIRT_PURPLE, RESET),
    ],
    // row 4: body
    [
        EMPTY,
        (FULL, SHIRT_PURPLE, RESET),
        (FULL, SHIRT_PURPLE, RESET),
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
        (UPPER, HAIR_CYAN, HEADPHONE),
        (FULL, HEADPHONE, RESET),
    ],
    // row 1: eyes — WORKING: focused
    [
        (FULL, SKIN_B, RESET),
        (EYE_WORKING, HAIR_BLACK, SKIN_B),
        (FULL, SKIN_B, RESET),
        (EYE_WORKING, HAIR_BLACK, SKIN_B),
        (FULL, SKIN_B, RESET),
    ],
    // row 2: chin
    [
        EMPTY,
        (FULL, SKIN_B, RESET),
        (FULL, SKIN_B, RESET),
        (FULL, SKIN_B, RESET),
        EMPTY,
    ],
    // row 3: shoulders — arms forward
    [
        (FULL, SHIRT_PURPLE, RESET),
        (FULL, SHIRT_PURPLE, RESET),
        (FULL, SHIRT_PURPLE, RESET),
        (FULL, SHIRT_PURPLE, RESET),
        (FULL, SHIRT_PURPLE, RESET),
    ],
    // row 4: body
    [
        EMPTY,
        (FULL, SHIRT_PURPLE, RESET),
        (FULL, SHIRT_PURPLE, RESET),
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
        (UPPER, HAIR_CYAN, HEADPHONE),
        (FULL, HEADPHONE, RESET),
    ],
    // row 1: eyes — WAITING: wide-open
    [
        (FULL, SKIN_B, RESET),
        (EYE_WAITING, HAIR_BLACK, SKIN_B),
        (FULL, SKIN_B, RESET),
        (EYE_WAITING, HAIR_BLACK, SKIN_B),
        (FULL, SKIN_B, RESET),
    ],
    // row 2: chin
    [
        EMPTY,
        (FULL, SKIN_B, RESET),
        (FULL, SKIN_B, RESET),
        (FULL, SKIN_B, RESET),
        EMPTY,
    ],
    // row 3: shoulders — one arm down
    [
        EMPTY,
        (FULL, SHIRT_PURPLE, RESET),
        (FULL, SHIRT_PURPLE, RESET),
        (FULL, SHIRT_PURPLE, RESET),
        (UPPER, SHIRT_PURPLE, RESET),
    ],
    // row 4: body
    [
        EMPTY,
        (FULL, SHIRT_PURPLE, RESET),
        (FULL, SHIRT_PURPLE, RESET),
        (FULL, SHIRT_PURPLE, RESET),
        EMPTY,
    ],
];

// ---------------------------------------------------------------------------
// Persona 4 — "Redhead" — red hair, warm brown skin, orange shirt
// ---------------------------------------------------------------------------

const PERSONA_4_IDLE: Sprite = [
    // row 0: red hair
    [
        (LOWER, HAIR_RED, RESET),
        (FULL, HAIR_RED, RESET),
        (FULL, HAIR_RED, RESET),
        (FULL, HAIR_RED, RESET),
        (LOWER, HAIR_RED, RESET),
    ],
    // row 1: eyes — IDLE: sleepy
    [
        (FULL, SKIN_C, RESET),
        (EYE_IDLE, HAIR_BLACK, SKIN_C),
        (FULL, SKIN_C, RESET),
        (EYE_IDLE, HAIR_BLACK, SKIN_C),
        (FULL, SKIN_C, RESET),
    ],
    // row 2: chin
    [
        EMPTY,
        (FULL, SKIN_C, RESET),
        (FULL, SKIN_C, RESET),
        (FULL, SKIN_C, RESET),
        EMPTY,
    ],
    // row 3: shoulders
    [
        (UPPER, SHIRT_ORANGE, RESET),
        (FULL, SHIRT_ORANGE, RESET),
        (FULL, SHIRT_ORANGE, RESET),
        (FULL, SHIRT_ORANGE, RESET),
        (UPPER, SHIRT_ORANGE, RESET),
    ],
    // row 4: body
    [
        EMPTY,
        (FULL, SHIRT_ORANGE, RESET),
        (FULL, SHIRT_ORANGE, RESET),
        (FULL, SHIRT_ORANGE, RESET),
        EMPTY,
    ],
];

const PERSONA_4_WORKING: Sprite = [
    // row 0: red hair
    [
        (LOWER, HAIR_RED, RESET),
        (FULL, HAIR_RED, RESET),
        (FULL, HAIR_RED, RESET),
        (FULL, HAIR_RED, RESET),
        (LOWER, HAIR_RED, RESET),
    ],
    // row 1: eyes — WORKING: focused
    [
        (FULL, SKIN_C, RESET),
        (EYE_WORKING, HAIR_BLACK, SKIN_C),
        (FULL, SKIN_C, RESET),
        (EYE_WORKING, HAIR_BLACK, SKIN_C),
        (FULL, SKIN_C, RESET),
    ],
    // row 2: chin
    [
        EMPTY,
        (FULL, SKIN_C, RESET),
        (FULL, SKIN_C, RESET),
        (FULL, SKIN_C, RESET),
        EMPTY,
    ],
    // row 3: shoulders — arms forward
    [
        (FULL, SHIRT_ORANGE, RESET),
        (FULL, SHIRT_ORANGE, RESET),
        (FULL, SHIRT_ORANGE, RESET),
        (FULL, SHIRT_ORANGE, RESET),
        (FULL, SHIRT_ORANGE, RESET),
    ],
    // row 4: body
    [
        EMPTY,
        (FULL, SHIRT_ORANGE, RESET),
        (FULL, SHIRT_ORANGE, RESET),
        (FULL, SHIRT_ORANGE, RESET),
        EMPTY,
    ],
];

const PERSONA_4_WAITING: Sprite = [
    // row 0: red hair
    [
        (LOWER, HAIR_RED, RESET),
        (FULL, HAIR_RED, RESET),
        (FULL, HAIR_RED, RESET),
        (FULL, HAIR_RED, RESET),
        (LOWER, HAIR_RED, RESET),
    ],
    // row 1: eyes — WAITING: wide-open
    [
        (FULL, SKIN_C, RESET),
        (EYE_WAITING, HAIR_BLACK, SKIN_C),
        (FULL, SKIN_C, RESET),
        (EYE_WAITING, HAIR_BLACK, SKIN_C),
        (FULL, SKIN_C, RESET),
    ],
    // row 2: chin
    [
        EMPTY,
        (FULL, SKIN_C, RESET),
        (FULL, SKIN_C, RESET),
        (FULL, SKIN_C, RESET),
        EMPTY,
    ],
    // row 3: shoulders — one arm down
    [
        EMPTY,
        (FULL, SHIRT_ORANGE, RESET),
        (FULL, SHIRT_ORANGE, RESET),
        (FULL, SHIRT_ORANGE, RESET),
        (UPPER, SHIRT_ORANGE, RESET),
    ],
    // row 4: body
    [
        EMPTY,
        (FULL, SHIRT_ORANGE, RESET),
        (FULL, SHIRT_ORANGE, RESET),
        (FULL, SHIRT_ORANGE, RESET),
        EMPTY,
    ],
];

// ---------------------------------------------------------------------------
// Persona 5 — "Purple Hair" — purple hair, blue hat, teal shirt
// ---------------------------------------------------------------------------

const PERSONA_5_IDLE: Sprite = [
    // row 0: blue hat over purple hair
    [
        (UPPER, HAT_BLUE, RESET),
        (FULL, HAT_BLUE, RESET),
        (FULL, HAT_BLUE, RESET),
        (FULL, HAT_BLUE, RESET),
        (UPPER, HAT_BLUE, RESET),
    ],
    // row 1: purple hair + eyes — IDLE: sleepy
    [
        (FULL, HAIR_PURPLE, RESET),
        (EYE_IDLE, HAIR_BLACK, SKIN_A),
        (FULL, SKIN_A, RESET),
        (EYE_IDLE, HAIR_BLACK, SKIN_A),
        (FULL, HAIR_PURPLE, RESET),
    ],
    // row 2: chin with hair on sides
    [
        (LOWER, HAIR_PURPLE, RESET),
        (FULL, SKIN_A, RESET),
        (FULL, SKIN_A, RESET),
        (FULL, SKIN_A, RESET),
        (LOWER, HAIR_PURPLE, RESET),
    ],
    // row 3: shoulders
    [
        (UPPER, SHIRT_TEAL, RESET),
        (FULL, SHIRT_TEAL, RESET),
        (FULL, SHIRT_TEAL, RESET),
        (FULL, SHIRT_TEAL, RESET),
        (UPPER, SHIRT_TEAL, RESET),
    ],
    // row 4: body
    [
        EMPTY,
        (FULL, SHIRT_TEAL, RESET),
        (FULL, SHIRT_TEAL, RESET),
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
        (UPPER, HAT_BLUE, RESET),
    ],
    // row 1: purple hair + eyes — WORKING: focused
    [
        (FULL, HAIR_PURPLE, RESET),
        (EYE_WORKING, HAIR_BLACK, SKIN_A),
        (FULL, SKIN_A, RESET),
        (EYE_WORKING, HAIR_BLACK, SKIN_A),
        (FULL, HAIR_PURPLE, RESET),
    ],
    // row 2: chin with hair on sides
    [
        (LOWER, HAIR_PURPLE, RESET),
        (FULL, SKIN_A, RESET),
        (FULL, SKIN_A, RESET),
        (FULL, SKIN_A, RESET),
        (LOWER, HAIR_PURPLE, RESET),
    ],
    // row 3: shoulders — arms forward
    [
        (FULL, SHIRT_TEAL, RESET),
        (FULL, SHIRT_TEAL, RESET),
        (FULL, SHIRT_TEAL, RESET),
        (FULL, SHIRT_TEAL, RESET),
        (FULL, SHIRT_TEAL, RESET),
    ],
    // row 4: body
    [
        EMPTY,
        (FULL, SHIRT_TEAL, RESET),
        (FULL, SHIRT_TEAL, RESET),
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
        (UPPER, HAT_BLUE, RESET),
    ],
    // row 1: purple hair + eyes — WAITING: wide-open
    [
        (FULL, HAIR_PURPLE, RESET),
        (EYE_WAITING, HAIR_BLACK, SKIN_A),
        (FULL, SKIN_A, RESET),
        (EYE_WAITING, HAIR_BLACK, SKIN_A),
        (FULL, HAIR_PURPLE, RESET),
    ],
    // row 2: chin with hair on sides
    [
        (LOWER, HAIR_PURPLE, RESET),
        (FULL, SKIN_A, RESET),
        (FULL, SKIN_A, RESET),
        (FULL, SKIN_A, RESET),
        (LOWER, HAIR_PURPLE, RESET),
    ],
    // row 3: shoulders — one arm down
    [
        EMPTY,
        (FULL, SHIRT_TEAL, RESET),
        (FULL, SHIRT_TEAL, RESET),
        (FULL, SHIRT_TEAL, RESET),
        (UPPER, SHIRT_TEAL, RESET),
    ],
    // row 4: body
    [
        EMPTY,
        (FULL, SHIRT_TEAL, RESET),
        (FULL, SHIRT_TEAL, RESET),
        (FULL, SHIRT_TEAL, RESET),
        EMPTY,
    ],
];

// ---------------------------------------------------------------------------
// POSES and BLINK_POSES arrays
// ---------------------------------------------------------------------------

/// All 6 personas × 3 poses (Idle=0, Working=1, Waiting=2).
/// Index with POSES[persona][pose_index].
pub const POSES: [[Sprite; 3]; 6] = [
    [PERSONA_0_IDLE, PERSONA_0_WORKING, PERSONA_0_WAITING],
    [PERSONA_1_IDLE, PERSONA_1_WORKING, PERSONA_1_WAITING],
    [PERSONA_2_IDLE, PERSONA_2_WORKING, PERSONA_2_WAITING],
    [PERSONA_3_IDLE, PERSONA_3_WORKING, PERSONA_3_WAITING],
    [PERSONA_4_IDLE, PERSONA_4_WORKING, PERSONA_4_WAITING],
    [PERSONA_5_IDLE, PERSONA_5_WORKING, PERSONA_5_WAITING],
];

// ---------------------------------------------------------------------------
// BLINK_POSES: identical to POSES but with EYE_BLINK in row 1 cols 1 and 3
// ---------------------------------------------------------------------------

/// Helper macro to create a blink variant of a sprite.
/// Replaces row 1 col 1 and col 3 symbols with EYE_BLINK, keeping same fg/bg.
macro_rules! blink_sprite {
    ($base:expr) => {{
        let mut s = $base;
        // row 1 col 1: replace symbol with EYE_BLINK
        s[1][1].0 = EYE_BLINK;
        // row 1 col 3: replace symbol with EYE_BLINK
        s[1][3].0 = EYE_BLINK;
        s
    }};
}

/// Blink variants of all poses. Only eye cells (row 1, col 1 and col 3) differ.
pub const BLINK_POSES: [[Sprite; 3]; 6] = [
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
// Pose sprite helper
// ---------------------------------------------------------------------------

/// Return a reference to the sprite for the given persona, pose, and blink state.
///
/// - `persona`: 0..6, clamped to max 5
/// - `pose`: 0..3 (0=Idle, 1=Working, 2=Waiting), clamped to max 2
/// - `is_blinking`: if true, returns the blink variant (eyes closed)
pub fn pose_sprite(persona: usize, pose: usize, is_blinking: bool) -> &'static Sprite {
    let p = persona.min(5);
    let q = pose.min(2);
    if is_blinking {
        &BLINK_POSES[p][q]
    } else {
        &POSES[p][q]
    }
}

// ---------------------------------------------------------------------------
// Rendering utilities
// ---------------------------------------------------------------------------

/// Render a 5×5 sprite into a buffer at position (x0, y0).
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

/// Apply status tint to all non-space cells in a 5×5 region.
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

    for row in 0..5u16 {
        for col in 0..5u16 {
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
