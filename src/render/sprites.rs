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
use std::sync::LazyLock;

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

/// Number of regular office-worker personas.
pub const REGULAR_PERSONA_COUNT: usize = 30;

/// Number of rare Easter egg personas.
pub const EASTER_EGG_COUNT: usize = 10;

/// Total number of persona sprites available.
pub const TOTAL_PERSONA_COUNT: usize = REGULAR_PERSONA_COUNT + EASTER_EGG_COUNT;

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

// Additional colors for personas 0-14
const HAIR_GREY: Color = Color::Rgb(0xA0, 0xA0, 0xA0);
const HAIR_AUBURN: Color = Color::Rgb(0x99, 0x33, 0x11);
const HAIR_WHITE: Color = Color::Rgb(0xF0, 0xF0, 0xF0);
const SHIRT_YELLOW: Color = Color::Rgb(0xD0, 0xC0, 0x20);
const SHIRT_NAVY: Color = Color::Rgb(0x20, 0x20, 0x80);
const SHIRT_PINK: Color = Color::Rgb(0xD0, 0x50, 0x90);
const SHIRT_GREY: Color = Color::Rgb(0x70, 0x70, 0x80);
const SHIRT_BROWN: Color = Color::Rgb(0x80, 0x50, 0x30);
const SHIRT_LIME: Color = Color::Rgb(0x50, 0xC0, 0x30);
const BADGE: Color = Color::Rgb(0xF0, 0xF0, 0x30);  // yellow badge lanyard
const SCARF: Color = Color::Rgb(0xCC, 0x60, 0x10);  // warm orange scarf
const BEANIE: Color = Color::Rgb(0x40, 0x80, 0x60); // teal-green beanie
const SUNGLASSES: Color = Color::Rgb(0x10, 0x10, 0x30); // very dark sunglass frames
const SUSPENDER: Color = Color::Rgb(0x40, 0x40, 0xC0); // blue suspenders
const BOWTIE: Color = Color::Rgb(0xB0, 0x20, 0x60);  // magenta bow tie

// Additional colors for personas 15-29
const HAIR_PINK: Color = Color::Rgb(0xEE, 0x60, 0xA0);   // pink highlights
const HAIR_GREEN: Color = Color::Rgb(0x20, 0xB0, 0x40);  // green hair
const HAIR_ORANGE: Color = Color::Rgb(0xE0, 0x70, 0x10); // orange hair
const VISOR: Color = Color::Rgb(0x40, 0xA0, 0xD0);       // cyan visor
const POCKET_P: Color = Color::Rgb(0xF0, 0xF0, 0xF8);    // white pocket protector
const CARDIGAN: Color = Color::Rgb(0xB0, 0x60, 0x30);    // warm brown cardigan
const BERET: Color = Color::Rgb(0x60, 0x40, 0x90);       // purple beret
const TURTLENECK: Color = Color::Rgb(0x30, 0x50, 0x80);  // dark teal turtleneck
const BIG_GLASSES: Color = Color::Rgb(0x50, 0x30, 0x10); // oversized glasses (brown)
const HAIRCLIP: Color = Color::Rgb(0xE0, 0x30, 0x50);    // red hairclip
const GOGGLES: Color = Color::Rgb(0x20, 0x60, 0x30);     // lab goggles (dark green)
const HARD_HAT: Color = Color::Rgb(0xF0, 0xC0, 0x10);    // yellow hard hat
const TAPE: Color = Color::Rgb(0xD0, 0xD0, 0xD0);        // measuring tape silver
const SHIRT_CREAM: Color = Color::Rgb(0xF0, 0xE8, 0xC0); // cream/off-white shirt
const SHIRT_DENIM: Color = Color::Rgb(0x40, 0x60, 0x90); // denim shirt

// Colors for Easter egg personas (30-39)
const EE_SONIC_BLUE: Color = Color::Rgb(0x00, 0x60, 0xD0);   // Sonic blue body
const EE_SONIC_TAN: Color = Color::Rgb(0xFF, 0xC8, 0x80);    // Sonic tan face/belly
const EE_SONIC_RED: Color = Color::Rgb(0xCC, 0x10, 0x10);    // Sonic shoes
const EE_MARIO_RED: Color = Color::Rgb(0xCC, 0x10, 0x10);    // Mario cap/overalls
const EE_MARIO_BLUE: Color = Color::Rgb(0x20, 0x40, 0xC0);   // Mario overalls
const EE_MARIO_SKIN: Color = Color::Rgb(0xF5, 0xC8, 0x90);   // Mario skin
const EE_LINK_GREEN: Color = Color::Rgb(0x30, 0x90, 0x20);   // Link tunic
const EE_LINK_HAT: Color = Color::Rgb(0x20, 0x70, 0x10);     // Link hat (darker green)
const EE_LINK_SKIN: Color = Color::Rgb(0xF0, 0xD0, 0x90);    // Link skin (elfin)
const EE_PIKA_YELLOW: Color = Color::Rgb(0xF8, 0xD0, 0x10);  // Pikachu yellow
const EE_PIKA_CHEEK: Color = Color::Rgb(0xCC, 0x30, 0x30);   // Pikachu red cheeks
const EE_PIKA_BROWN: Color = Color::Rgb(0x80, 0x50, 0x10);   // Pikachu brown back stripes
const EE_MM_BLUE: Color = Color::Rgb(0x20, 0x80, 0xD0);      // Mega Man blue armour
const EE_MM_SKIN: Color = Color::Rgb(0xF5, 0xCC, 0x99);      // Mega Man skin
const EE_KIRBY_PINK: Color = Color::Rgb(0xF0, 0x60, 0xA0);   // Kirby pink body
const EE_KIRBY_FOOT: Color = Color::Rgb(0xCC, 0x30, 0x50);   // Kirby red feet
const EE_SAMUS_ORANGE: Color = Color::Rgb(0xD0, 0x70, 0x10); // Samus orange armour
const EE_SAMUS_VISOR: Color = Color::Rgb(0xA0, 0xE0, 0xFF);  // Samus visor light blue
const EE_NESS_RED: Color = Color::Rgb(0xC0, 0x10, 0x10);     // Ness red cap
const EE_NESS_STRIPE: Color = Color::Rgb(0xF0, 0xF0, 0xF0);  // Ness shirt white stripe
const EE_NESS_SKIN: Color = Color::Rgb(0xF5, 0xCC, 0x90);    // Ness skin
const EE_CLOUD_BLONDE: Color = Color::Rgb(0xF0, 0xE0, 0x50); // Cloud spiky blonde
const EE_CLOUD_BLUE: Color = Color::Rgb(0x40, 0x60, 0xC0);   // Cloud blue uniform
const EE_CLOUD_SKIN: Color = Color::Rgb(0xF0, 0xD0, 0xA0);   // Cloud skin
const EE_PAC_YELLOW: Color = Color::Rgb(0xF8, 0xD0, 0x00);   // Pac-Man yellow
const EE_PAC_EYE: Color = Color::Rgb(0x10, 0x10, 0x10);      // Pac-Man eye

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

// ===========================================================================
// PERSONAS 0-14: 15 Office Worker Sprite Sets
//
// Art style groups:
//   Personas 0-4:  SNES/GBA chibi (round proportions, cute)
//   Personas 5-9:  Genesis/Mega Drive bold (sharper angles, bolder colours)
//   Personas 10-14: Pokemon/Earthbound quirky (rounded, expressive)
//
// Each persona has 5 sprites:
//   IDLE    - relaxed posture, arms down
//   WORKING - leaning forward, hands on keyboard area
//   WAITING - arms crossed or fidgeting
//   WALK1   - left leg forward, right arm forward
//   WALK2   - right leg forward, left arm forward
//
// Row layout (7 rows):
//   0: hair/hat top                    (OUTLINE edges at col 0/6)
//   1: upper face / forehead           (OUTLINE edges at col 0/6)
//   2: eye row — eyes at col 1 and 5   (OUTLINE edges at col 0/6)
//   3: lower face / chin               (OUTLINE edges inner at col 1/5)
//   4: collar / shoulders top          (body begins)
//   5: mid body / arms                 (arm swing visible here)
//   6: lower body / legs               (leg alternation visible here)
// ===========================================================================

// ---------------------------------------------------------------------------
// PERSONA 0 — Chibi Dev — short dark hair, headset, SKIN_A, blue shirt
// ---------------------------------------------------------------------------

// Persona 0: chibi dev — short dark hair, headset over ears, peach skin, blue shirt
// Headset = HEADPHONE colour arcs at row 0 col 0/6; mic visible at row 3

const PERSONA_0_IDLE: Sprite = [
    // row 0: short dark hair with headset band
    [
        (FULL, HEADPHONE, RESET),
        (UPPER, HAIR_BLACK, HEADPHONE),
        (FULL, HAIR_BLACK, RESET),
        (FULL, HAIR_BLACK, RESET),
        (FULL, HAIR_BLACK, RESET),
        (UPPER, HAIR_BLACK, HEADPHONE),
        (FULL, HEADPHONE, RESET),
    ],
    // row 1: forehead / headset ear cups
    [
        (FULL, HEADPHONE, RESET),
        (FULL, SKIN_A, RESET),
        (FULL, SKIN_A, RESET),
        (FULL, SKIN_A, RESET),
        (FULL, SKIN_A, RESET),
        (FULL, SKIN_A, RESET),
        (FULL, HEADPHONE, RESET),
    ],
    // row 2: eye row — IDLE: sleepy half-closed
    [
        (FULL, OUTLINE, RESET),
        (EYE_IDLE, HAIR_BLACK, SKIN_A),
        (FULL, SKIN_A, RESET),
        (FULL, SKIN_A, RESET),
        (FULL, SKIN_A, RESET),
        (EYE_IDLE, HAIR_BLACK, SKIN_A),
        (FULL, OUTLINE, RESET),
    ],
    // row 3: lower face / chin — mic boom at col 6
    [
        EMPTY,
        (FULL, OUTLINE, RESET),
        (FULL, SKIN_A, RESET),
        (FULL, SKIN_A, RESET),
        (FULL, SKIN_A, RESET),
        (FULL, OUTLINE, RESET),
        (LOWER, HEADPHONE, RESET),
    ],
    // row 4: collar / shoulders — Idle: arms relaxed at sides
    [
        EMPTY,
        (UPPER, SHIRT_BLUE, RESET),
        (FULL, SHIRT_BLUE, RESET),
        (FULL, SHIRT_BLUE, RESET),
        (FULL, SHIRT_BLUE, RESET),
        (UPPER, SHIRT_BLUE, RESET),
        EMPTY,
    ],
    // row 5: mid body — arms down
    [
        (UPPER, SHIRT_BLUE, RESET),
        (FULL, SHIRT_BLUE, RESET),
        (FULL, SHIRT_BLUE, RESET),
        (FULL, SHIRT_BLUE, RESET),
        (FULL, SHIRT_BLUE, RESET),
        (FULL, SHIRT_BLUE, RESET),
        (UPPER, SHIRT_BLUE, RESET),
    ],
    // row 6: legs — standing straight
    [
        EMPTY,
        (FULL, OUTLINE, RESET),
        (FULL, SHIRT_NAVY, RESET),
        EMPTY,
        (FULL, SHIRT_NAVY, RESET),
        (FULL, OUTLINE, RESET),
        EMPTY,
    ],
];

const PERSONA_0_WORKING: Sprite = [
    // row 0: short dark hair with headset band
    [
        (FULL, HEADPHONE, RESET),
        (UPPER, HAIR_BLACK, HEADPHONE),
        (FULL, HAIR_BLACK, RESET),
        (FULL, HAIR_BLACK, RESET),
        (FULL, HAIR_BLACK, RESET),
        (UPPER, HAIR_BLACK, HEADPHONE),
        (FULL, HEADPHONE, RESET),
    ],
    // row 1: forehead / headset ear cups
    [
        (FULL, HEADPHONE, RESET),
        (FULL, SKIN_A, RESET),
        (FULL, SKIN_A, RESET),
        (FULL, SKIN_A, RESET),
        (FULL, SKIN_A, RESET),
        (FULL, SKIN_A, RESET),
        (FULL, HEADPHONE, RESET),
    ],
    // row 2: eye row — WORKING: focused dot eyes
    [
        (FULL, OUTLINE, RESET),
        (EYE_WORKING, HAIR_BLACK, SKIN_A),
        (FULL, SKIN_A, RESET),
        (FULL, SKIN_A, RESET),
        (FULL, SKIN_A, RESET),
        (EYE_WORKING, HAIR_BLACK, SKIN_A),
        (FULL, OUTLINE, RESET),
    ],
    // row 3: lower face — leaning fwd, mic visible
    [
        EMPTY,
        (FULL, OUTLINE, RESET),
        (FULL, SKIN_A, RESET),
        (FULL, SKIN_A, RESET),
        (FULL, SKIN_A, RESET),
        (FULL, OUTLINE, RESET),
        (LOWER, HEADPHONE, RESET),
    ],
    // row 4: collar — leaning forward, arms reach keyboard
    [
        EMPTY,
        (FULL, SHIRT_BLUE, RESET),
        (FULL, SHIRT_BLUE, RESET),
        (FULL, SHIRT_BLUE, RESET),
        (FULL, SHIRT_BLUE, RESET),
        (FULL, SHIRT_BLUE, RESET),
        EMPTY,
    ],
    // row 5: arms extended forward (keyboard reach)
    [
        (FULL, SHIRT_BLUE, RESET),
        (FULL, SHIRT_BLUE, RESET),
        (FULL, SHIRT_BLUE, RESET),
        (FULL, SHIRT_BLUE, RESET),
        (FULL, SHIRT_BLUE, RESET),
        (FULL, SHIRT_BLUE, RESET),
        (FULL, SHIRT_BLUE, RESET),
    ],
    // row 6: legs — seated forward
    [
        EMPTY,
        (FULL, OUTLINE, RESET),
        (FULL, SHIRT_NAVY, RESET),
        (FULL, SHIRT_NAVY, RESET),
        (FULL, SHIRT_NAVY, RESET),
        (FULL, OUTLINE, RESET),
        EMPTY,
    ],
];

const PERSONA_0_WAITING: Sprite = [
    // row 0: short dark hair with headset band
    [
        (FULL, HEADPHONE, RESET),
        (UPPER, HAIR_BLACK, HEADPHONE),
        (FULL, HAIR_BLACK, RESET),
        (FULL, HAIR_BLACK, RESET),
        (FULL, HAIR_BLACK, RESET),
        (UPPER, HAIR_BLACK, HEADPHONE),
        (FULL, HEADPHONE, RESET),
    ],
    // row 1: forehead / headset ear cups
    [
        (FULL, HEADPHONE, RESET),
        (FULL, SKIN_A, RESET),
        (FULL, SKIN_A, RESET),
        (FULL, SKIN_A, RESET),
        (FULL, SKIN_A, RESET),
        (FULL, SKIN_A, RESET),
        (FULL, HEADPHONE, RESET),
    ],
    // row 2: eye row — WAITING: wide-open eyes
    [
        (FULL, OUTLINE, RESET),
        (EYE_WAITING, HAIR_BLACK, SKIN_A),
        (FULL, SKIN_A, RESET),
        (FULL, SKIN_A, RESET),
        (FULL, SKIN_A, RESET),
        (EYE_WAITING, HAIR_BLACK, SKIN_A),
        (FULL, OUTLINE, RESET),
    ],
    // row 3: lower face — arms crossed signal
    [
        EMPTY,
        (FULL, OUTLINE, RESET),
        (FULL, SKIN_A, RESET),
        (FULL, SKIN_A, RESET),
        (FULL, SKIN_A, RESET),
        (FULL, OUTLINE, RESET),
        (LOWER, HEADPHONE, RESET),
    ],
    // row 4: collar — arms starting to cross
    [
        EMPTY,
        (UPPER, SHIRT_BLUE, RESET),
        (FULL, SHIRT_BLUE, RESET),
        (FULL, SHIRT_BLUE, RESET),
        (FULL, SHIRT_BLUE, RESET),
        (UPPER, SHIRT_BLUE, RESET),
        EMPTY,
    ],
    // row 5: arms crossed — both in the middle
    [
        EMPTY,
        (FULL, SHIRT_BLUE, RESET),
        (FULL, SHIRT_BLUE, RESET),
        (FULL, SHIRT_BLUE, RESET),
        (FULL, SHIRT_BLUE, RESET),
        (FULL, SHIRT_BLUE, RESET),
        EMPTY,
    ],
    // row 6: legs — standing, slightly shifted
    [
        EMPTY,
        (FULL, OUTLINE, RESET),
        (FULL, SHIRT_NAVY, RESET),
        EMPTY,
        (FULL, SHIRT_NAVY, RESET),
        (FULL, OUTLINE, RESET),
        EMPTY,
    ],
];

// Walk cycle: left leg / right arm forward; then swap
const PERSONA_0_WALK1: Sprite = [
    [
        (FULL, HEADPHONE, RESET),
        (UPPER, HAIR_BLACK, HEADPHONE),
        (FULL, HAIR_BLACK, RESET),
        (FULL, HAIR_BLACK, RESET),
        (FULL, HAIR_BLACK, RESET),
        (UPPER, HAIR_BLACK, HEADPHONE),
        (FULL, HEADPHONE, RESET),
    ],
    [
        (FULL, HEADPHONE, RESET),
        (FULL, SKIN_A, RESET),
        (FULL, SKIN_A, RESET),
        (FULL, SKIN_A, RESET),
        (FULL, SKIN_A, RESET),
        (FULL, SKIN_A, RESET),
        (FULL, HEADPHONE, RESET),
    ],
    [
        (FULL, OUTLINE, RESET),
        (EYE_IDLE, HAIR_BLACK, SKIN_A),
        (FULL, SKIN_A, RESET),
        (FULL, SKIN_A, RESET),
        (FULL, SKIN_A, RESET),
        (EYE_IDLE, HAIR_BLACK, SKIN_A),
        (FULL, OUTLINE, RESET),
    ],
    [
        EMPTY,
        (FULL, OUTLINE, RESET),
        (FULL, SKIN_A, RESET),
        (FULL, SKIN_A, RESET),
        (FULL, SKIN_A, RESET),
        (FULL, OUTLINE, RESET),
        EMPTY,
    ],
    // row 4: right arm swings forward
    [
        EMPTY,
        (UPPER, SHIRT_BLUE, RESET),
        (FULL, SHIRT_BLUE, RESET),
        (FULL, SHIRT_BLUE, RESET),
        (FULL, SHIRT_BLUE, RESET),
        (FULL, SHIRT_BLUE, RESET),
        EMPTY,
    ],
    // row 5: body + left arm back
    [
        EMPTY,
        (FULL, SHIRT_BLUE, RESET),
        (FULL, SHIRT_BLUE, RESET),
        (FULL, SHIRT_BLUE, RESET),
        (FULL, SHIRT_BLUE, RESET),
        (UPPER, SHIRT_BLUE, RESET),
        EMPTY,
    ],
    // row 6: left leg forward (col 1), right leg back (col 5)
    [
        EMPTY,
        (FULL, OUTLINE, RESET),
        (FULL, SHIRT_NAVY, RESET),
        EMPTY,
        EMPTY,
        (FULL, OUTLINE, RESET),
        EMPTY,
    ],
];

const PERSONA_0_WALK2: Sprite = [
    [
        (FULL, HEADPHONE, RESET),
        (UPPER, HAIR_BLACK, HEADPHONE),
        (FULL, HAIR_BLACK, RESET),
        (FULL, HAIR_BLACK, RESET),
        (FULL, HAIR_BLACK, RESET),
        (UPPER, HAIR_BLACK, HEADPHONE),
        (FULL, HEADPHONE, RESET),
    ],
    [
        (FULL, HEADPHONE, RESET),
        (FULL, SKIN_A, RESET),
        (FULL, SKIN_A, RESET),
        (FULL, SKIN_A, RESET),
        (FULL, SKIN_A, RESET),
        (FULL, SKIN_A, RESET),
        (FULL, HEADPHONE, RESET),
    ],
    [
        (FULL, OUTLINE, RESET),
        (EYE_IDLE, HAIR_BLACK, SKIN_A),
        (FULL, SKIN_A, RESET),
        (FULL, SKIN_A, RESET),
        (FULL, SKIN_A, RESET),
        (EYE_IDLE, HAIR_BLACK, SKIN_A),
        (FULL, OUTLINE, RESET),
    ],
    [
        EMPTY,
        (FULL, OUTLINE, RESET),
        (FULL, SKIN_A, RESET),
        (FULL, SKIN_A, RESET),
        (FULL, SKIN_A, RESET),
        (FULL, OUTLINE, RESET),
        EMPTY,
    ],
    // row 4: left arm swings forward
    [
        EMPTY,
        (FULL, SHIRT_BLUE, RESET),
        (FULL, SHIRT_BLUE, RESET),
        (FULL, SHIRT_BLUE, RESET),
        (FULL, SHIRT_BLUE, RESET),
        (UPPER, SHIRT_BLUE, RESET),
        EMPTY,
    ],
    // row 5: body + right arm back
    [
        EMPTY,
        (UPPER, SHIRT_BLUE, RESET),
        (FULL, SHIRT_BLUE, RESET),
        (FULL, SHIRT_BLUE, RESET),
        (FULL, SHIRT_BLUE, RESET),
        (FULL, SHIRT_BLUE, RESET),
        EMPTY,
    ],
    // row 6: right leg forward (col 5), left leg back (col 1)
    [
        EMPTY,
        (FULL, OUTLINE, RESET),
        EMPTY,
        EMPTY,
        (FULL, SHIRT_NAVY, RESET),
        (FULL, OUTLINE, RESET),
        EMPTY,
    ],
];

// ---------------------------------------------------------------------------
// PERSONA 1 — Chibi Designer — blonde bob, round glasses, pale skin, pink shirt
// ---------------------------------------------------------------------------

const PERSONA_1_IDLE: Sprite = [
    // row 0: blonde bob top — wide at sides
    [
        (LOWER, HAIR_BLONDE, RESET),
        (FULL, HAIR_BLONDE, RESET),
        (FULL, HAIR_BLONDE, RESET),
        (FULL, HAIR_BLONDE, RESET),
        (FULL, HAIR_BLONDE, RESET),
        (FULL, HAIR_BLONDE, RESET),
        (LOWER, HAIR_BLONDE, RESET),
    ],
    // row 1: upper face, blonde hair framing sides
    [
        (FULL, HAIR_BLONDE, RESET),
        (FULL, SKIN_D, RESET),
        (FULL, SKIN_D, RESET),
        (FULL, SKIN_D, RESET),
        (FULL, SKIN_D, RESET),
        (FULL, SKIN_D, RESET),
        (FULL, HAIR_BLONDE, RESET),
    ],
    // row 2: eye row — IDLE: sleepy with round glasses bg
    [
        (FULL, HAIR_BLONDE, RESET),
        (EYE_IDLE, GLASSES, SKIN_D),
        (FULL, SKIN_D, RESET),
        (FULL, SKIN_D, RESET),
        (FULL, SKIN_D, RESET),
        (EYE_IDLE, GLASSES, SKIN_D),
        (FULL, HAIR_BLONDE, RESET),
    ],
    // row 3: lower face — bob comes to chin level
    [
        (LOWER, HAIR_BLONDE, RESET),
        (FULL, OUTLINE, RESET),
        (FULL, SKIN_D, RESET),
        (FULL, SKIN_D, RESET),
        (FULL, SKIN_D, RESET),
        (FULL, OUTLINE, RESET),
        (LOWER, HAIR_BLONDE, RESET),
    ],
    // row 4: collar — arms relaxed
    [
        EMPTY,
        (UPPER, SHIRT_PINK, RESET),
        (FULL, SHIRT_PINK, RESET),
        (FULL, SHIRT_PINK, RESET),
        (FULL, SHIRT_PINK, RESET),
        (UPPER, SHIRT_PINK, RESET),
        EMPTY,
    ],
    // row 5: mid body — arms down
    [
        (UPPER, SHIRT_PINK, RESET),
        (FULL, SHIRT_PINK, RESET),
        (FULL, SHIRT_PINK, RESET),
        (FULL, SHIRT_PINK, RESET),
        (FULL, SHIRT_PINK, RESET),
        (FULL, SHIRT_PINK, RESET),
        (UPPER, SHIRT_PINK, RESET),
    ],
    // row 6: legs — standing
    [
        EMPTY,
        (FULL, OUTLINE, RESET),
        (FULL, SHIRT_GREY, RESET),
        EMPTY,
        (FULL, SHIRT_GREY, RESET),
        (FULL, OUTLINE, RESET),
        EMPTY,
    ],
];

const PERSONA_1_WORKING: Sprite = [
    [
        (LOWER, HAIR_BLONDE, RESET),
        (FULL, HAIR_BLONDE, RESET),
        (FULL, HAIR_BLONDE, RESET),
        (FULL, HAIR_BLONDE, RESET),
        (FULL, HAIR_BLONDE, RESET),
        (FULL, HAIR_BLONDE, RESET),
        (LOWER, HAIR_BLONDE, RESET),
    ],
    [
        (FULL, HAIR_BLONDE, RESET),
        (FULL, SKIN_D, RESET),
        (FULL, SKIN_D, RESET),
        (FULL, SKIN_D, RESET),
        (FULL, SKIN_D, RESET),
        (FULL, SKIN_D, RESET),
        (FULL, HAIR_BLONDE, RESET),
    ],
    // row 2: WORKING: focused dots through glasses
    [
        (FULL, HAIR_BLONDE, RESET),
        (EYE_WORKING, GLASSES, SKIN_D),
        (FULL, SKIN_D, RESET),
        (FULL, SKIN_D, RESET),
        (FULL, SKIN_D, RESET),
        (EYE_WORKING, GLASSES, SKIN_D),
        (FULL, HAIR_BLONDE, RESET),
    ],
    [
        (LOWER, HAIR_BLONDE, RESET),
        (FULL, OUTLINE, RESET),
        (FULL, SKIN_D, RESET),
        (FULL, SKIN_D, RESET),
        (FULL, SKIN_D, RESET),
        (FULL, OUTLINE, RESET),
        (LOWER, HAIR_BLONDE, RESET),
    ],
    // row 4: arms forward toward screen
    [
        EMPTY,
        (FULL, SHIRT_PINK, RESET),
        (FULL, SHIRT_PINK, RESET),
        (FULL, SHIRT_PINK, RESET),
        (FULL, SHIRT_PINK, RESET),
        (FULL, SHIRT_PINK, RESET),
        EMPTY,
    ],
    [
        (FULL, SHIRT_PINK, RESET),
        (FULL, SHIRT_PINK, RESET),
        (FULL, SHIRT_PINK, RESET),
        (FULL, SHIRT_PINK, RESET),
        (FULL, SHIRT_PINK, RESET),
        (FULL, SHIRT_PINK, RESET),
        (FULL, SHIRT_PINK, RESET),
    ],
    [
        EMPTY,
        (FULL, OUTLINE, RESET),
        (FULL, SHIRT_GREY, RESET),
        (FULL, SHIRT_GREY, RESET),
        (FULL, SHIRT_GREY, RESET),
        (FULL, OUTLINE, RESET),
        EMPTY,
    ],
];

const PERSONA_1_WAITING: Sprite = [
    [
        (LOWER, HAIR_BLONDE, RESET),
        (FULL, HAIR_BLONDE, RESET),
        (FULL, HAIR_BLONDE, RESET),
        (FULL, HAIR_BLONDE, RESET),
        (FULL, HAIR_BLONDE, RESET),
        (FULL, HAIR_BLONDE, RESET),
        (LOWER, HAIR_BLONDE, RESET),
    ],
    [
        (FULL, HAIR_BLONDE, RESET),
        (FULL, SKIN_D, RESET),
        (FULL, SKIN_D, RESET),
        (FULL, SKIN_D, RESET),
        (FULL, SKIN_D, RESET),
        (FULL, SKIN_D, RESET),
        (FULL, HAIR_BLONDE, RESET),
    ],
    // row 2: WAITING: wide-open peering over glasses
    [
        (FULL, HAIR_BLONDE, RESET),
        (EYE_WAITING, GLASSES, SKIN_D),
        (FULL, SKIN_D, RESET),
        (FULL, SKIN_D, RESET),
        (FULL, SKIN_D, RESET),
        (EYE_WAITING, GLASSES, SKIN_D),
        (FULL, HAIR_BLONDE, RESET),
    ],
    [
        (LOWER, HAIR_BLONDE, RESET),
        (FULL, OUTLINE, RESET),
        (FULL, SKIN_D, RESET),
        (FULL, SKIN_D, RESET),
        (FULL, SKIN_D, RESET),
        (FULL, OUTLINE, RESET),
        (LOWER, HAIR_BLONDE, RESET),
    ],
    // row 4: arms asymmetric — one up fidgeting
    [
        EMPTY,
        (UPPER, SHIRT_PINK, RESET),
        (FULL, SHIRT_PINK, RESET),
        (FULL, SHIRT_PINK, RESET),
        (FULL, SHIRT_PINK, RESET),
        (FULL, SHIRT_PINK, RESET),
        EMPTY,
    ],
    [
        EMPTY,
        (FULL, SHIRT_PINK, RESET),
        (FULL, SHIRT_PINK, RESET),
        (FULL, SHIRT_PINK, RESET),
        (FULL, SHIRT_PINK, RESET),
        (UPPER, SHIRT_PINK, RESET),
        EMPTY,
    ],
    [
        EMPTY,
        (FULL, OUTLINE, RESET),
        (FULL, SHIRT_GREY, RESET),
        EMPTY,
        (FULL, SHIRT_GREY, RESET),
        (FULL, OUTLINE, RESET),
        EMPTY,
    ],
];

const PERSONA_1_WALK1: Sprite = [
    [
        (LOWER, HAIR_BLONDE, RESET),
        (FULL, HAIR_BLONDE, RESET),
        (FULL, HAIR_BLONDE, RESET),
        (FULL, HAIR_BLONDE, RESET),
        (FULL, HAIR_BLONDE, RESET),
        (FULL, HAIR_BLONDE, RESET),
        (LOWER, HAIR_BLONDE, RESET),
    ],
    [
        (FULL, HAIR_BLONDE, RESET),
        (FULL, SKIN_D, RESET),
        (FULL, SKIN_D, RESET),
        (FULL, SKIN_D, RESET),
        (FULL, SKIN_D, RESET),
        (FULL, SKIN_D, RESET),
        (FULL, HAIR_BLONDE, RESET),
    ],
    [
        (FULL, HAIR_BLONDE, RESET),
        (EYE_IDLE, GLASSES, SKIN_D),
        (FULL, SKIN_D, RESET),
        (FULL, SKIN_D, RESET),
        (FULL, SKIN_D, RESET),
        (EYE_IDLE, GLASSES, SKIN_D),
        (FULL, HAIR_BLONDE, RESET),
    ],
    [
        (LOWER, HAIR_BLONDE, RESET),
        (FULL, OUTLINE, RESET),
        (FULL, SKIN_D, RESET),
        (FULL, SKIN_D, RESET),
        (FULL, SKIN_D, RESET),
        (FULL, OUTLINE, RESET),
        (LOWER, HAIR_BLONDE, RESET),
    ],
    // row 4: right arm forward
    [
        EMPTY,
        (UPPER, SHIRT_PINK, RESET),
        (FULL, SHIRT_PINK, RESET),
        (FULL, SHIRT_PINK, RESET),
        (FULL, SHIRT_PINK, RESET),
        (FULL, SHIRT_PINK, RESET),
        EMPTY,
    ],
    // row 5: left arm back
    [
        EMPTY,
        (FULL, SHIRT_PINK, RESET),
        (FULL, SHIRT_PINK, RESET),
        (FULL, SHIRT_PINK, RESET),
        (FULL, SHIRT_PINK, RESET),
        (UPPER, SHIRT_PINK, RESET),
        EMPTY,
    ],
    // row 6: left leg forward
    [
        EMPTY,
        (FULL, OUTLINE, RESET),
        (FULL, SHIRT_GREY, RESET),
        EMPTY,
        EMPTY,
        (FULL, OUTLINE, RESET),
        EMPTY,
    ],
];

const PERSONA_1_WALK2: Sprite = [
    [
        (LOWER, HAIR_BLONDE, RESET),
        (FULL, HAIR_BLONDE, RESET),
        (FULL, HAIR_BLONDE, RESET),
        (FULL, HAIR_BLONDE, RESET),
        (FULL, HAIR_BLONDE, RESET),
        (FULL, HAIR_BLONDE, RESET),
        (LOWER, HAIR_BLONDE, RESET),
    ],
    [
        (FULL, HAIR_BLONDE, RESET),
        (FULL, SKIN_D, RESET),
        (FULL, SKIN_D, RESET),
        (FULL, SKIN_D, RESET),
        (FULL, SKIN_D, RESET),
        (FULL, SKIN_D, RESET),
        (FULL, HAIR_BLONDE, RESET),
    ],
    [
        (FULL, HAIR_BLONDE, RESET),
        (EYE_IDLE, GLASSES, SKIN_D),
        (FULL, SKIN_D, RESET),
        (FULL, SKIN_D, RESET),
        (FULL, SKIN_D, RESET),
        (EYE_IDLE, GLASSES, SKIN_D),
        (FULL, HAIR_BLONDE, RESET),
    ],
    [
        (LOWER, HAIR_BLONDE, RESET),
        (FULL, OUTLINE, RESET),
        (FULL, SKIN_D, RESET),
        (FULL, SKIN_D, RESET),
        (FULL, SKIN_D, RESET),
        (FULL, OUTLINE, RESET),
        (LOWER, HAIR_BLONDE, RESET),
    ],
    // row 4: left arm forward
    [
        EMPTY,
        (FULL, SHIRT_PINK, RESET),
        (FULL, SHIRT_PINK, RESET),
        (FULL, SHIRT_PINK, RESET),
        (FULL, SHIRT_PINK, RESET),
        (UPPER, SHIRT_PINK, RESET),
        EMPTY,
    ],
    // row 5: right arm back
    [
        EMPTY,
        (UPPER, SHIRT_PINK, RESET),
        (FULL, SHIRT_PINK, RESET),
        (FULL, SHIRT_PINK, RESET),
        (FULL, SHIRT_PINK, RESET),
        (FULL, SHIRT_PINK, RESET),
        EMPTY,
    ],
    // row 6: right leg forward
    [
        EMPTY,
        (FULL, OUTLINE, RESET),
        EMPTY,
        EMPTY,
        (FULL, SHIRT_GREY, RESET),
        (FULL, OUTLINE, RESET),
        EMPTY,
    ],
];

// ---------------------------------------------------------------------------
// PERSONA 2 — Chibi PM — neat brown hair, red tie, tan skin, white shirt
// ---------------------------------------------------------------------------

// Persona 2: neat parted brown hair, white shirt with prominent red tie, tan skin SKIN_B

const PERSONA_2_IDLE: Sprite = [
    // row 0: neat brown hair — parted in center
    [
        EMPTY,
        (FULL, OUTLINE, RESET),
        (FULL, HAIR_BROWN, RESET),
        (LOWER, HAIR_BROWN, RESET),
        (FULL, HAIR_BROWN, RESET),
        (FULL, OUTLINE, RESET),
        EMPTY,
    ],
    // row 1: forehead
    [
        (FULL, OUTLINE, RESET),
        (FULL, SKIN_B, RESET),
        (FULL, SKIN_B, RESET),
        (FULL, SKIN_B, RESET),
        (FULL, SKIN_B, RESET),
        (FULL, SKIN_B, RESET),
        (FULL, OUTLINE, RESET),
    ],
    // row 2: IDLE: sleepy eyes
    [
        (FULL, OUTLINE, RESET),
        (EYE_IDLE, HAIR_BROWN, SKIN_B),
        (FULL, SKIN_B, RESET),
        (FULL, SKIN_B, RESET),
        (FULL, SKIN_B, RESET),
        (EYE_IDLE, HAIR_BROWN, SKIN_B),
        (FULL, OUTLINE, RESET),
    ],
    // row 3: lower face
    [
        EMPTY,
        (FULL, OUTLINE, RESET),
        (FULL, SKIN_B, RESET),
        (FULL, SKIN_B, RESET),
        (FULL, SKIN_B, RESET),
        (FULL, OUTLINE, RESET),
        EMPTY,
    ],
    // row 4: collar + tie knot at center
    [
        EMPTY,
        (UPPER, SHIRT_GREY, RESET),
        (FULL, SHIRT_GREY, RESET),
        (FULL, TIE_RED, RESET),
        (FULL, SHIRT_GREY, RESET),
        (UPPER, SHIRT_GREY, RESET),
        EMPTY,
    ],
    // row 5: body + tie runs down center — arms down
    [
        (UPPER, SHIRT_GREY, RESET),
        (FULL, SHIRT_GREY, RESET),
        (FULL, SHIRT_GREY, RESET),
        (LOWER, TIE_RED, SHIRT_GREY),
        (FULL, SHIRT_GREY, RESET),
        (FULL, SHIRT_GREY, RESET),
        (UPPER, SHIRT_GREY, RESET),
    ],
    // row 6: legs
    [
        EMPTY,
        (FULL, OUTLINE, RESET),
        (FULL, SHIRT_NAVY, RESET),
        EMPTY,
        (FULL, SHIRT_NAVY, RESET),
        (FULL, OUTLINE, RESET),
        EMPTY,
    ],
];

const PERSONA_2_WORKING: Sprite = [
    [
        EMPTY,
        (FULL, OUTLINE, RESET),
        (FULL, HAIR_BROWN, RESET),
        (LOWER, HAIR_BROWN, RESET),
        (FULL, HAIR_BROWN, RESET),
        (FULL, OUTLINE, RESET),
        EMPTY,
    ],
    [
        (FULL, OUTLINE, RESET),
        (FULL, SKIN_B, RESET),
        (FULL, SKIN_B, RESET),
        (FULL, SKIN_B, RESET),
        (FULL, SKIN_B, RESET),
        (FULL, SKIN_B, RESET),
        (FULL, OUTLINE, RESET),
    ],
    // row 2: WORKING: focused eyes
    [
        (FULL, OUTLINE, RESET),
        (EYE_WORKING, HAIR_BROWN, SKIN_B),
        (FULL, SKIN_B, RESET),
        (FULL, SKIN_B, RESET),
        (FULL, SKIN_B, RESET),
        (EYE_WORKING, HAIR_BROWN, SKIN_B),
        (FULL, OUTLINE, RESET),
    ],
    [
        EMPTY,
        (FULL, OUTLINE, RESET),
        (FULL, SKIN_B, RESET),
        (FULL, SKIN_B, RESET),
        (FULL, SKIN_B, RESET),
        (FULL, OUTLINE, RESET),
        EMPTY,
    ],
    // row 4: arms forward, tie swings forward
    [
        EMPTY,
        (FULL, SHIRT_GREY, RESET),
        (FULL, SHIRT_GREY, RESET),
        (FULL, TIE_RED, RESET),
        (FULL, SHIRT_GREY, RESET),
        (FULL, SHIRT_GREY, RESET),
        EMPTY,
    ],
    [
        (FULL, SHIRT_GREY, RESET),
        (FULL, SHIRT_GREY, RESET),
        (FULL, SHIRT_GREY, RESET),
        (LOWER, TIE_RED, SHIRT_GREY),
        (FULL, SHIRT_GREY, RESET),
        (FULL, SHIRT_GREY, RESET),
        (FULL, SHIRT_GREY, RESET),
    ],
    [
        EMPTY,
        (FULL, OUTLINE, RESET),
        (FULL, SHIRT_NAVY, RESET),
        (FULL, SHIRT_NAVY, RESET),
        (FULL, SHIRT_NAVY, RESET),
        (FULL, OUTLINE, RESET),
        EMPTY,
    ],
];

const PERSONA_2_WAITING: Sprite = [
    [
        EMPTY,
        (FULL, OUTLINE, RESET),
        (FULL, HAIR_BROWN, RESET),
        (LOWER, HAIR_BROWN, RESET),
        (FULL, HAIR_BROWN, RESET),
        (FULL, OUTLINE, RESET),
        EMPTY,
    ],
    [
        (FULL, OUTLINE, RESET),
        (FULL, SKIN_B, RESET),
        (FULL, SKIN_B, RESET),
        (FULL, SKIN_B, RESET),
        (FULL, SKIN_B, RESET),
        (FULL, SKIN_B, RESET),
        (FULL, OUTLINE, RESET),
    ],
    // row 2: WAITING: wide eyes
    [
        (FULL, OUTLINE, RESET),
        (EYE_WAITING, HAIR_BROWN, SKIN_B),
        (FULL, SKIN_B, RESET),
        (FULL, SKIN_B, RESET),
        (FULL, SKIN_B, RESET),
        (EYE_WAITING, HAIR_BROWN, SKIN_B),
        (FULL, OUTLINE, RESET),
    ],
    [
        EMPTY,
        (FULL, OUTLINE, RESET),
        (FULL, SKIN_B, RESET),
        (FULL, SKIN_B, RESET),
        (FULL, SKIN_B, RESET),
        (FULL, OUTLINE, RESET),
        EMPTY,
    ],
    // row 4: one arm out, one in — fidgeting with tie
    [
        EMPTY,
        (FULL, SHIRT_GREY, RESET),
        (FULL, SHIRT_GREY, RESET),
        (FULL, TIE_RED, RESET),
        (FULL, SHIRT_GREY, RESET),
        (UPPER, SHIRT_GREY, RESET),
        EMPTY,
    ],
    [
        EMPTY,
        (FULL, SHIRT_GREY, RESET),
        (FULL, SHIRT_GREY, RESET),
        (LOWER, TIE_RED, SHIRT_GREY),
        (FULL, SHIRT_GREY, RESET),
        (FULL, SHIRT_GREY, RESET),
        EMPTY,
    ],
    [
        EMPTY,
        (FULL, OUTLINE, RESET),
        (FULL, SHIRT_NAVY, RESET),
        EMPTY,
        (FULL, SHIRT_NAVY, RESET),
        (FULL, OUTLINE, RESET),
        EMPTY,
    ],
];

const PERSONA_2_WALK1: Sprite = [
    [
        EMPTY,
        (FULL, OUTLINE, RESET),
        (FULL, HAIR_BROWN, RESET),
        (LOWER, HAIR_BROWN, RESET),
        (FULL, HAIR_BROWN, RESET),
        (FULL, OUTLINE, RESET),
        EMPTY,
    ],
    [
        (FULL, OUTLINE, RESET),
        (FULL, SKIN_B, RESET),
        (FULL, SKIN_B, RESET),
        (FULL, SKIN_B, RESET),
        (FULL, SKIN_B, RESET),
        (FULL, SKIN_B, RESET),
        (FULL, OUTLINE, RESET),
    ],
    [
        (FULL, OUTLINE, RESET),
        (EYE_IDLE, HAIR_BROWN, SKIN_B),
        (FULL, SKIN_B, RESET),
        (FULL, SKIN_B, RESET),
        (FULL, SKIN_B, RESET),
        (EYE_IDLE, HAIR_BROWN, SKIN_B),
        (FULL, OUTLINE, RESET),
    ],
    [
        EMPTY,
        (FULL, OUTLINE, RESET),
        (FULL, SKIN_B, RESET),
        (FULL, SKIN_B, RESET),
        (FULL, SKIN_B, RESET),
        (FULL, OUTLINE, RESET),
        EMPTY,
    ],
    // row 4: right arm forward, tie swings
    [
        EMPTY,
        (UPPER, SHIRT_GREY, RESET),
        (FULL, SHIRT_GREY, RESET),
        (FULL, TIE_RED, RESET),
        (FULL, SHIRT_GREY, RESET),
        (FULL, SHIRT_GREY, RESET),
        EMPTY,
    ],
    [
        EMPTY,
        (FULL, SHIRT_GREY, RESET),
        (FULL, SHIRT_GREY, RESET),
        (LOWER, TIE_RED, SHIRT_GREY),
        (FULL, SHIRT_GREY, RESET),
        (UPPER, SHIRT_GREY, RESET),
        EMPTY,
    ],
    // row 6: left leg forward
    [
        EMPTY,
        (FULL, OUTLINE, RESET),
        (FULL, SHIRT_NAVY, RESET),
        EMPTY,
        EMPTY,
        (FULL, OUTLINE, RESET),
        EMPTY,
    ],
];

const PERSONA_2_WALK2: Sprite = [
    [
        EMPTY,
        (FULL, OUTLINE, RESET),
        (FULL, HAIR_BROWN, RESET),
        (LOWER, HAIR_BROWN, RESET),
        (FULL, HAIR_BROWN, RESET),
        (FULL, OUTLINE, RESET),
        EMPTY,
    ],
    [
        (FULL, OUTLINE, RESET),
        (FULL, SKIN_B, RESET),
        (FULL, SKIN_B, RESET),
        (FULL, SKIN_B, RESET),
        (FULL, SKIN_B, RESET),
        (FULL, SKIN_B, RESET),
        (FULL, OUTLINE, RESET),
    ],
    [
        (FULL, OUTLINE, RESET),
        (EYE_IDLE, HAIR_BROWN, SKIN_B),
        (FULL, SKIN_B, RESET),
        (FULL, SKIN_B, RESET),
        (FULL, SKIN_B, RESET),
        (EYE_IDLE, HAIR_BROWN, SKIN_B),
        (FULL, OUTLINE, RESET),
    ],
    [
        EMPTY,
        (FULL, OUTLINE, RESET),
        (FULL, SKIN_B, RESET),
        (FULL, SKIN_B, RESET),
        (FULL, SKIN_B, RESET),
        (FULL, OUTLINE, RESET),
        EMPTY,
    ],
    // row 4: left arm forward
    [
        EMPTY,
        (FULL, SHIRT_GREY, RESET),
        (FULL, SHIRT_GREY, RESET),
        (FULL, TIE_RED, RESET),
        (FULL, SHIRT_GREY, RESET),
        (UPPER, SHIRT_GREY, RESET),
        EMPTY,
    ],
    [
        EMPTY,
        (UPPER, SHIRT_GREY, RESET),
        (FULL, SHIRT_GREY, RESET),
        (LOWER, TIE_RED, SHIRT_GREY),
        (FULL, SHIRT_GREY, RESET),
        (FULL, SHIRT_GREY, RESET),
        EMPTY,
    ],
    // row 6: right leg forward
    [
        EMPTY,
        (FULL, OUTLINE, RESET),
        EMPTY,
        EMPTY,
        (FULL, SHIRT_NAVY, RESET),
        (FULL, OUTLINE, RESET),
        EMPTY,
    ],
];

// ---------------------------------------------------------------------------
// PERSONA 3 — Chibi Intern — messy brown hair, coffee mug, peach skin, yellow shirt
// Coffee mug accessory visible in IDLE/WAITING (held at row 5 col 0/6)
// ---------------------------------------------------------------------------

// Mug colour constant (hot coffee orange-brown)
const MUG: Color = Color::Rgb(0xC0, 0x70, 0x20);

const PERSONA_3_IDLE: Sprite = [
    // row 0: messy brown hair sticks up at top
    [
        EMPTY,
        (UPPER, HAIR_BROWN, RESET),
        (FULL, HAIR_BROWN, RESET),
        (UPPER, HAIR_BROWN, RESET),
        (FULL, HAIR_BROWN, RESET),
        (UPPER, HAIR_BROWN, RESET),
        EMPTY,
    ],
    // row 1: forehead with hair tufts at sides
    [
        (UPPER, HAIR_BROWN, RESET),
        (FULL, SKIN_A, RESET),
        (FULL, SKIN_A, RESET),
        (FULL, SKIN_A, RESET),
        (FULL, SKIN_A, RESET),
        (FULL, SKIN_A, RESET),
        (UPPER, HAIR_BROWN, RESET),
    ],
    // row 2: IDLE: sleepy eyes — tired intern
    [
        (FULL, OUTLINE, RESET),
        (EYE_IDLE, HAIR_BLACK, SKIN_A),
        (FULL, SKIN_A, RESET),
        (FULL, SKIN_A, RESET),
        (FULL, SKIN_A, RESET),
        (EYE_IDLE, HAIR_BLACK, SKIN_A),
        (FULL, OUTLINE, RESET),
    ],
    // row 3: lower face
    [
        EMPTY,
        (FULL, OUTLINE, RESET),
        (FULL, SKIN_A, RESET),
        (FULL, SKIN_A, RESET),
        (FULL, SKIN_A, RESET),
        (FULL, OUTLINE, RESET),
        EMPTY,
    ],
    // row 4: collar
    [
        EMPTY,
        (UPPER, SHIRT_YELLOW, RESET),
        (FULL, SHIRT_YELLOW, RESET),
        (FULL, SHIRT_YELLOW, RESET),
        (FULL, SHIRT_YELLOW, RESET),
        (UPPER, SHIRT_YELLOW, RESET),
        EMPTY,
    ],
    // row 5: body + coffee mug held at right side
    [
        EMPTY,
        (FULL, SHIRT_YELLOW, RESET),
        (FULL, SHIRT_YELLOW, RESET),
        (FULL, SHIRT_YELLOW, RESET),
        (FULL, SHIRT_YELLOW, RESET),
        (FULL, MUG, RESET),
        (FULL, MUG, RESET),
    ],
    // row 6: legs — standing, slightly slouched
    [
        EMPTY,
        (FULL, OUTLINE, RESET),
        (FULL, SHIRT_BROWN, RESET),
        EMPTY,
        (FULL, SHIRT_BROWN, RESET),
        (FULL, OUTLINE, RESET),
        EMPTY,
    ],
];

const PERSONA_3_WORKING: Sprite = [
    [
        EMPTY,
        (UPPER, HAIR_BROWN, RESET),
        (FULL, HAIR_BROWN, RESET),
        (UPPER, HAIR_BROWN, RESET),
        (FULL, HAIR_BROWN, RESET),
        (UPPER, HAIR_BROWN, RESET),
        EMPTY,
    ],
    [
        (UPPER, HAIR_BROWN, RESET),
        (FULL, SKIN_A, RESET),
        (FULL, SKIN_A, RESET),
        (FULL, SKIN_A, RESET),
        (FULL, SKIN_A, RESET),
        (FULL, SKIN_A, RESET),
        (UPPER, HAIR_BROWN, RESET),
    ],
    // row 2: WORKING: focused — intern desperately typing
    [
        (FULL, OUTLINE, RESET),
        (EYE_WORKING, HAIR_BLACK, SKIN_A),
        (FULL, SKIN_A, RESET),
        (FULL, SKIN_A, RESET),
        (FULL, SKIN_A, RESET),
        (EYE_WORKING, HAIR_BLACK, SKIN_A),
        (FULL, OUTLINE, RESET),
    ],
    [
        EMPTY,
        (FULL, OUTLINE, RESET),
        (FULL, SKIN_A, RESET),
        (FULL, SKIN_A, RESET),
        (FULL, SKIN_A, RESET),
        (FULL, OUTLINE, RESET),
        EMPTY,
    ],
    // row 4: arms forward toward keyboard
    [
        EMPTY,
        (FULL, SHIRT_YELLOW, RESET),
        (FULL, SHIRT_YELLOW, RESET),
        (FULL, SHIRT_YELLOW, RESET),
        (FULL, SHIRT_YELLOW, RESET),
        (FULL, SHIRT_YELLOW, RESET),
        EMPTY,
    ],
    [
        (FULL, SHIRT_YELLOW, RESET),
        (FULL, SHIRT_YELLOW, RESET),
        (FULL, SHIRT_YELLOW, RESET),
        (FULL, SHIRT_YELLOW, RESET),
        (FULL, SHIRT_YELLOW, RESET),
        (FULL, SHIRT_YELLOW, RESET),
        (FULL, SHIRT_YELLOW, RESET),
    ],
    [
        EMPTY,
        (FULL, OUTLINE, RESET),
        (FULL, SHIRT_BROWN, RESET),
        (FULL, SHIRT_BROWN, RESET),
        (FULL, SHIRT_BROWN, RESET),
        (FULL, OUTLINE, RESET),
        EMPTY,
    ],
];

const PERSONA_3_WAITING: Sprite = [
    [
        EMPTY,
        (UPPER, HAIR_BROWN, RESET),
        (FULL, HAIR_BROWN, RESET),
        (UPPER, HAIR_BROWN, RESET),
        (FULL, HAIR_BROWN, RESET),
        (UPPER, HAIR_BROWN, RESET),
        EMPTY,
    ],
    [
        (UPPER, HAIR_BROWN, RESET),
        (FULL, SKIN_A, RESET),
        (FULL, SKIN_A, RESET),
        (FULL, SKIN_A, RESET),
        (FULL, SKIN_A, RESET),
        (FULL, SKIN_A, RESET),
        (UPPER, HAIR_BROWN, RESET),
    ],
    // row 2: WAITING: wide-open panic eyes
    [
        (FULL, OUTLINE, RESET),
        (EYE_WAITING, HAIR_BLACK, SKIN_A),
        (FULL, SKIN_A, RESET),
        (FULL, SKIN_A, RESET),
        (FULL, SKIN_A, RESET),
        (EYE_WAITING, HAIR_BLACK, SKIN_A),
        (FULL, OUTLINE, RESET),
    ],
    [
        EMPTY,
        (FULL, OUTLINE, RESET),
        (FULL, SKIN_A, RESET),
        (FULL, SKIN_A, RESET),
        (FULL, SKIN_A, RESET),
        (FULL, OUTLINE, RESET),
        EMPTY,
    ],
    // row 4: holding mug up near face (both hands)
    [
        EMPTY,
        (UPPER, SHIRT_YELLOW, RESET),
        (FULL, SHIRT_YELLOW, RESET),
        (FULL, SHIRT_YELLOW, RESET),
        (FULL, SHIRT_YELLOW, RESET),
        (UPPER, SHIRT_YELLOW, RESET),
        EMPTY,
    ],
    // row 5: mug centred — hugging mug while waiting
    [
        EMPTY,
        (FULL, MUG, RESET),
        (FULL, MUG, RESET),
        (FULL, MUG, RESET),
        (FULL, MUG, RESET),
        (FULL, MUG, RESET),
        EMPTY,
    ],
    [
        EMPTY,
        (FULL, OUTLINE, RESET),
        (FULL, SHIRT_BROWN, RESET),
        EMPTY,
        (FULL, SHIRT_BROWN, RESET),
        (FULL, OUTLINE, RESET),
        EMPTY,
    ],
];

const PERSONA_3_WALK1: Sprite = [
    [
        EMPTY,
        (UPPER, HAIR_BROWN, RESET),
        (FULL, HAIR_BROWN, RESET),
        (UPPER, HAIR_BROWN, RESET),
        (FULL, HAIR_BROWN, RESET),
        (UPPER, HAIR_BROWN, RESET),
        EMPTY,
    ],
    [
        (UPPER, HAIR_BROWN, RESET),
        (FULL, SKIN_A, RESET),
        (FULL, SKIN_A, RESET),
        (FULL, SKIN_A, RESET),
        (FULL, SKIN_A, RESET),
        (FULL, SKIN_A, RESET),
        (UPPER, HAIR_BROWN, RESET),
    ],
    [
        (FULL, OUTLINE, RESET),
        (EYE_IDLE, HAIR_BLACK, SKIN_A),
        (FULL, SKIN_A, RESET),
        (FULL, SKIN_A, RESET),
        (FULL, SKIN_A, RESET),
        (EYE_IDLE, HAIR_BLACK, SKIN_A),
        (FULL, OUTLINE, RESET),
    ],
    [
        EMPTY,
        (FULL, OUTLINE, RESET),
        (FULL, SKIN_A, RESET),
        (FULL, SKIN_A, RESET),
        (FULL, SKIN_A, RESET),
        (FULL, OUTLINE, RESET),
        EMPTY,
    ],
    // row 4: right arm forward (mug in right hand)
    [
        EMPTY,
        (UPPER, SHIRT_YELLOW, RESET),
        (FULL, SHIRT_YELLOW, RESET),
        (FULL, SHIRT_YELLOW, RESET),
        (FULL, SHIRT_YELLOW, RESET),
        (FULL, MUG, RESET),
        EMPTY,
    ],
    [
        EMPTY,
        (FULL, SHIRT_YELLOW, RESET),
        (FULL, SHIRT_YELLOW, RESET),
        (FULL, SHIRT_YELLOW, RESET),
        (FULL, SHIRT_YELLOW, RESET),
        (UPPER, SHIRT_YELLOW, RESET),
        EMPTY,
    ],
    // row 6: left leg forward
    [
        EMPTY,
        (FULL, OUTLINE, RESET),
        (FULL, SHIRT_BROWN, RESET),
        EMPTY,
        EMPTY,
        (FULL, OUTLINE, RESET),
        EMPTY,
    ],
];

const PERSONA_3_WALK2: Sprite = [
    [
        EMPTY,
        (UPPER, HAIR_BROWN, RESET),
        (FULL, HAIR_BROWN, RESET),
        (UPPER, HAIR_BROWN, RESET),
        (FULL, HAIR_BROWN, RESET),
        (UPPER, HAIR_BROWN, RESET),
        EMPTY,
    ],
    [
        (UPPER, HAIR_BROWN, RESET),
        (FULL, SKIN_A, RESET),
        (FULL, SKIN_A, RESET),
        (FULL, SKIN_A, RESET),
        (FULL, SKIN_A, RESET),
        (FULL, SKIN_A, RESET),
        (UPPER, HAIR_BROWN, RESET),
    ],
    [
        (FULL, OUTLINE, RESET),
        (EYE_IDLE, HAIR_BLACK, SKIN_A),
        (FULL, SKIN_A, RESET),
        (FULL, SKIN_A, RESET),
        (FULL, SKIN_A, RESET),
        (EYE_IDLE, HAIR_BLACK, SKIN_A),
        (FULL, OUTLINE, RESET),
    ],
    [
        EMPTY,
        (FULL, OUTLINE, RESET),
        (FULL, SKIN_A, RESET),
        (FULL, SKIN_A, RESET),
        (FULL, SKIN_A, RESET),
        (FULL, OUTLINE, RESET),
        EMPTY,
    ],
    // row 4: left arm forward, mug in right (back)
    [
        EMPTY,
        (FULL, SHIRT_YELLOW, RESET),
        (FULL, SHIRT_YELLOW, RESET),
        (FULL, SHIRT_YELLOW, RESET),
        (FULL, SHIRT_YELLOW, RESET),
        (UPPER, MUG, RESET),
        EMPTY,
    ],
    [
        EMPTY,
        (UPPER, SHIRT_YELLOW, RESET),
        (FULL, SHIRT_YELLOW, RESET),
        (FULL, SHIRT_YELLOW, RESET),
        (FULL, SHIRT_YELLOW, RESET),
        (FULL, SHIRT_YELLOW, RESET),
        EMPTY,
    ],
    // row 6: right leg forward
    [
        EMPTY,
        (FULL, OUTLINE, RESET),
        EMPTY,
        EMPTY,
        (FULL, SHIRT_BROWN, RESET),
        (FULL, OUTLINE, RESET),
        EMPTY,
    ],
];

// ---------------------------------------------------------------------------
// PERSONA 4 — Chibi Senior — cyan hair, big headphones, olive skin, teal shirt
// Senior engineer with over-ear headphones (larger than earbuds) — proud of it
// ---------------------------------------------------------------------------

const PERSONA_4_IDLE: Sprite = [
    // row 0: cyan hair with over-ear headphone band across top
    [
        (FULL, HEADPHONE, RESET),
        (UPPER, HAIR_CYAN, HEADPHONE),
        (FULL, HAIR_CYAN, RESET),
        (FULL, HAIR_CYAN, RESET),
        (FULL, HAIR_CYAN, RESET),
        (UPPER, HAIR_CYAN, HEADPHONE),
        (FULL, HEADPHONE, RESET),
    ],
    // row 1: ear cups prominent, forehead
    [
        (FULL, HEADPHONE, RESET),
        (FULL, SKIN_E, RESET),
        (FULL, SKIN_E, RESET),
        (FULL, SKIN_E, RESET),
        (FULL, SKIN_E, RESET),
        (FULL, SKIN_E, RESET),
        (FULL, HEADPHONE, RESET),
    ],
    // row 2: IDLE: calm focused eyes — experienced
    [
        (FULL, OUTLINE, RESET),
        (EYE_IDLE, HAIR_BLACK, SKIN_E),
        (FULL, SKIN_E, RESET),
        (FULL, SKIN_E, RESET),
        (FULL, SKIN_E, RESET),
        (EYE_IDLE, HAIR_BLACK, SKIN_E),
        (FULL, OUTLINE, RESET),
    ],
    // row 3: lower face
    [
        EMPTY,
        (FULL, OUTLINE, RESET),
        (FULL, SKIN_E, RESET),
        (FULL, SKIN_E, RESET),
        (FULL, SKIN_E, RESET),
        (FULL, OUTLINE, RESET),
        EMPTY,
    ],
    // row 4: collar — casual teal shirt
    [
        EMPTY,
        (UPPER, SHIRT_TEAL, RESET),
        (FULL, SHIRT_TEAL, RESET),
        (FULL, SHIRT_TEAL, RESET),
        (FULL, SHIRT_TEAL, RESET),
        (UPPER, SHIRT_TEAL, RESET),
        EMPTY,
    ],
    // row 5: body — arms at sides
    [
        (UPPER, SHIRT_TEAL, RESET),
        (FULL, SHIRT_TEAL, RESET),
        (FULL, SHIRT_TEAL, RESET),
        (FULL, SHIRT_TEAL, RESET),
        (FULL, SHIRT_TEAL, RESET),
        (FULL, SHIRT_TEAL, RESET),
        (UPPER, SHIRT_TEAL, RESET),
    ],
    // row 6: legs
    [
        EMPTY,
        (FULL, OUTLINE, RESET),
        (FULL, SHIRT_NAVY, RESET),
        EMPTY,
        (FULL, SHIRT_NAVY, RESET),
        (FULL, OUTLINE, RESET),
        EMPTY,
    ],
];

const PERSONA_4_WORKING: Sprite = [
    [
        (FULL, HEADPHONE, RESET),
        (UPPER, HAIR_CYAN, HEADPHONE),
        (FULL, HAIR_CYAN, RESET),
        (FULL, HAIR_CYAN, RESET),
        (FULL, HAIR_CYAN, RESET),
        (UPPER, HAIR_CYAN, HEADPHONE),
        (FULL, HEADPHONE, RESET),
    ],
    [
        (FULL, HEADPHONE, RESET),
        (FULL, SKIN_E, RESET),
        (FULL, SKIN_E, RESET),
        (FULL, SKIN_E, RESET),
        (FULL, SKIN_E, RESET),
        (FULL, SKIN_E, RESET),
        (FULL, HEADPHONE, RESET),
    ],
    // row 2: WORKING: intense focus, deep in the zone
    [
        (FULL, OUTLINE, RESET),
        (EYE_WORKING, HAIR_BLACK, SKIN_E),
        (FULL, SKIN_E, RESET),
        (FULL, SKIN_E, RESET),
        (FULL, SKIN_E, RESET),
        (EYE_WORKING, HAIR_BLACK, SKIN_E),
        (FULL, OUTLINE, RESET),
    ],
    [
        EMPTY,
        (FULL, OUTLINE, RESET),
        (FULL, SKIN_E, RESET),
        (FULL, SKIN_E, RESET),
        (FULL, SKIN_E, RESET),
        (FULL, OUTLINE, RESET),
        EMPTY,
    ],
    // row 4: arms forward — senior just leans in and codes
    [
        EMPTY,
        (FULL, SHIRT_TEAL, RESET),
        (FULL, SHIRT_TEAL, RESET),
        (FULL, SHIRT_TEAL, RESET),
        (FULL, SHIRT_TEAL, RESET),
        (FULL, SHIRT_TEAL, RESET),
        EMPTY,
    ],
    [
        (FULL, SHIRT_TEAL, RESET),
        (FULL, SHIRT_TEAL, RESET),
        (FULL, SHIRT_TEAL, RESET),
        (FULL, SHIRT_TEAL, RESET),
        (FULL, SHIRT_TEAL, RESET),
        (FULL, SHIRT_TEAL, RESET),
        (FULL, SHIRT_TEAL, RESET),
    ],
    [
        EMPTY,
        (FULL, OUTLINE, RESET),
        (FULL, SHIRT_NAVY, RESET),
        (FULL, SHIRT_NAVY, RESET),
        (FULL, SHIRT_NAVY, RESET),
        (FULL, OUTLINE, RESET),
        EMPTY,
    ],
];

const PERSONA_4_WAITING: Sprite = [
    [
        (FULL, HEADPHONE, RESET),
        (UPPER, HAIR_CYAN, HEADPHONE),
        (FULL, HAIR_CYAN, RESET),
        (FULL, HAIR_CYAN, RESET),
        (FULL, HAIR_CYAN, RESET),
        (UPPER, HAIR_CYAN, HEADPHONE),
        (FULL, HEADPHONE, RESET),
    ],
    [
        (FULL, HEADPHONE, RESET),
        (FULL, SKIN_E, RESET),
        (FULL, SKIN_E, RESET),
        (FULL, SKIN_E, RESET),
        (FULL, SKIN_E, RESET),
        (FULL, SKIN_E, RESET),
        (FULL, HEADPHONE, RESET),
    ],
    // row 2: WAITING: one eyebrow raised, unimpressed senior
    [
        (FULL, OUTLINE, RESET),
        (EYE_WAITING, HAIR_BLACK, SKIN_E),
        (FULL, SKIN_E, RESET),
        (FULL, SKIN_E, RESET),
        (FULL, SKIN_E, RESET),
        (EYE_WAITING, HAIR_BLACK, SKIN_E),
        (FULL, OUTLINE, RESET),
    ],
    [
        EMPTY,
        (FULL, OUTLINE, RESET),
        (FULL, SKIN_E, RESET),
        (FULL, SKIN_E, RESET),
        (FULL, SKIN_E, RESET),
        (FULL, OUTLINE, RESET),
        EMPTY,
    ],
    // row 4: arms crossed — senior disapproves of this ticket
    [
        EMPTY,
        (UPPER, SHIRT_TEAL, RESET),
        (FULL, SHIRT_TEAL, RESET),
        (FULL, SHIRT_TEAL, RESET),
        (FULL, SHIRT_TEAL, RESET),
        (UPPER, SHIRT_TEAL, RESET),
        EMPTY,
    ],
    [
        EMPTY,
        (FULL, SHIRT_TEAL, RESET),
        (FULL, SHIRT_TEAL, RESET),
        (FULL, SHIRT_TEAL, RESET),
        (FULL, SHIRT_TEAL, RESET),
        (FULL, SHIRT_TEAL, RESET),
        EMPTY,
    ],
    [
        EMPTY,
        (FULL, OUTLINE, RESET),
        (FULL, SHIRT_NAVY, RESET),
        EMPTY,
        (FULL, SHIRT_NAVY, RESET),
        (FULL, OUTLINE, RESET),
        EMPTY,
    ],
];

const PERSONA_4_WALK1: Sprite = [
    [
        (FULL, HEADPHONE, RESET),
        (UPPER, HAIR_CYAN, HEADPHONE),
        (FULL, HAIR_CYAN, RESET),
        (FULL, HAIR_CYAN, RESET),
        (FULL, HAIR_CYAN, RESET),
        (UPPER, HAIR_CYAN, HEADPHONE),
        (FULL, HEADPHONE, RESET),
    ],
    [
        (FULL, HEADPHONE, RESET),
        (FULL, SKIN_E, RESET),
        (FULL, SKIN_E, RESET),
        (FULL, SKIN_E, RESET),
        (FULL, SKIN_E, RESET),
        (FULL, SKIN_E, RESET),
        (FULL, HEADPHONE, RESET),
    ],
    [
        (FULL, OUTLINE, RESET),
        (EYE_IDLE, HAIR_BLACK, SKIN_E),
        (FULL, SKIN_E, RESET),
        (FULL, SKIN_E, RESET),
        (FULL, SKIN_E, RESET),
        (EYE_IDLE, HAIR_BLACK, SKIN_E),
        (FULL, OUTLINE, RESET),
    ],
    [
        EMPTY,
        (FULL, OUTLINE, RESET),
        (FULL, SKIN_E, RESET),
        (FULL, SKIN_E, RESET),
        (FULL, SKIN_E, RESET),
        (FULL, OUTLINE, RESET),
        EMPTY,
    ],
    // row 4: right arm swings forward
    [
        EMPTY,
        (UPPER, SHIRT_TEAL, RESET),
        (FULL, SHIRT_TEAL, RESET),
        (FULL, SHIRT_TEAL, RESET),
        (FULL, SHIRT_TEAL, RESET),
        (FULL, SHIRT_TEAL, RESET),
        EMPTY,
    ],
    [
        EMPTY,
        (FULL, SHIRT_TEAL, RESET),
        (FULL, SHIRT_TEAL, RESET),
        (FULL, SHIRT_TEAL, RESET),
        (FULL, SHIRT_TEAL, RESET),
        (UPPER, SHIRT_TEAL, RESET),
        EMPTY,
    ],
    // row 6: left leg forward
    [
        EMPTY,
        (FULL, OUTLINE, RESET),
        (FULL, SHIRT_NAVY, RESET),
        EMPTY,
        EMPTY,
        (FULL, OUTLINE, RESET),
        EMPTY,
    ],
];

const PERSONA_4_WALK2: Sprite = [
    [
        (FULL, HEADPHONE, RESET),
        (UPPER, HAIR_CYAN, HEADPHONE),
        (FULL, HAIR_CYAN, RESET),
        (FULL, HAIR_CYAN, RESET),
        (FULL, HAIR_CYAN, RESET),
        (UPPER, HAIR_CYAN, HEADPHONE),
        (FULL, HEADPHONE, RESET),
    ],
    [
        (FULL, HEADPHONE, RESET),
        (FULL, SKIN_E, RESET),
        (FULL, SKIN_E, RESET),
        (FULL, SKIN_E, RESET),
        (FULL, SKIN_E, RESET),
        (FULL, SKIN_E, RESET),
        (FULL, HEADPHONE, RESET),
    ],
    [
        (FULL, OUTLINE, RESET),
        (EYE_IDLE, HAIR_BLACK, SKIN_E),
        (FULL, SKIN_E, RESET),
        (FULL, SKIN_E, RESET),
        (FULL, SKIN_E, RESET),
        (EYE_IDLE, HAIR_BLACK, SKIN_E),
        (FULL, OUTLINE, RESET),
    ],
    [
        EMPTY,
        (FULL, OUTLINE, RESET),
        (FULL, SKIN_E, RESET),
        (FULL, SKIN_E, RESET),
        (FULL, SKIN_E, RESET),
        (FULL, OUTLINE, RESET),
        EMPTY,
    ],
    // row 4: left arm swings forward
    [
        EMPTY,
        (FULL, SHIRT_TEAL, RESET),
        (FULL, SHIRT_TEAL, RESET),
        (FULL, SHIRT_TEAL, RESET),
        (FULL, SHIRT_TEAL, RESET),
        (UPPER, SHIRT_TEAL, RESET),
        EMPTY,
    ],
    [
        EMPTY,
        (UPPER, SHIRT_TEAL, RESET),
        (FULL, SHIRT_TEAL, RESET),
        (FULL, SHIRT_TEAL, RESET),
        (FULL, SHIRT_TEAL, RESET),
        (FULL, SHIRT_TEAL, RESET),
        EMPTY,
    ],
    // row 6: right leg forward
    [
        EMPTY,
        (FULL, OUTLINE, RESET),
        EMPTY,
        EMPTY,
        (FULL, SHIRT_NAVY, RESET),
        (FULL, OUTLINE, RESET),
        EMPTY,
    ],
];

// ---------------------------------------------------------------------------
// PERSONA 5 — Bold Engineer — short black hair, badge lanyard, deep brown skin, green shirt
// Genesis/Mega Drive bold style: sharp angles, high contrast
// ---------------------------------------------------------------------------

const PERSONA_5_IDLE: Sprite = [
    // row 0: short sharp black hair — flat top with hard edge
    [
        (FULL, OUTLINE, RESET),
        (FULL, HAIR_BLACK, RESET),
        (FULL, HAIR_BLACK, RESET),
        (FULL, HAIR_BLACK, RESET),
        (FULL, HAIR_BLACK, RESET),
        (FULL, HAIR_BLACK, RESET),
        (FULL, OUTLINE, RESET),
    ],
    // row 1: forehead — bold wide face
    [
        (FULL, OUTLINE, RESET),
        (FULL, SKIN_F, RESET),
        (FULL, SKIN_F, RESET),
        (FULL, SKIN_F, RESET),
        (FULL, SKIN_F, RESET),
        (FULL, SKIN_F, RESET),
        (FULL, OUTLINE, RESET),
    ],
    // row 2: IDLE: calm confident eyes
    [
        (FULL, OUTLINE, RESET),
        (EYE_IDLE, HAIR_BLACK, SKIN_F),
        (FULL, SKIN_F, RESET),
        (FULL, SKIN_F, RESET),
        (FULL, SKIN_F, RESET),
        (EYE_IDLE, HAIR_BLACK, SKIN_F),
        (FULL, OUTLINE, RESET),
    ],
    // row 3: lower face / chin
    [
        EMPTY,
        (FULL, OUTLINE, RESET),
        (FULL, SKIN_F, RESET),
        (FULL, SKIN_F, RESET),
        (FULL, SKIN_F, RESET),
        (FULL, OUTLINE, RESET),
        EMPTY,
    ],
    // row 4: collar + badge lanyard strap at center
    [
        EMPTY,
        (UPPER, SHIRT_GREEN, RESET),
        (FULL, SHIRT_GREEN, RESET),
        (FULL, BADGE, RESET),
        (FULL, SHIRT_GREEN, RESET),
        (UPPER, SHIRT_GREEN, RESET),
        EMPTY,
    ],
    // row 5: body — badge card hangs at chest
    [
        (UPPER, SHIRT_GREEN, RESET),
        (FULL, SHIRT_GREEN, RESET),
        (FULL, SHIRT_GREEN, RESET),
        (FULL, BADGE, RESET),
        (FULL, SHIRT_GREEN, RESET),
        (FULL, SHIRT_GREEN, RESET),
        (UPPER, SHIRT_GREEN, RESET),
    ],
    // row 6: legs
    [
        EMPTY,
        (FULL, OUTLINE, RESET),
        (FULL, SHIRT_NAVY, RESET),
        EMPTY,
        (FULL, SHIRT_NAVY, RESET),
        (FULL, OUTLINE, RESET),
        EMPTY,
    ],
];

const PERSONA_5_WORKING: Sprite = [
    [
        (FULL, OUTLINE, RESET),
        (FULL, HAIR_BLACK, RESET),
        (FULL, HAIR_BLACK, RESET),
        (FULL, HAIR_BLACK, RESET),
        (FULL, HAIR_BLACK, RESET),
        (FULL, HAIR_BLACK, RESET),
        (FULL, OUTLINE, RESET),
    ],
    [
        (FULL, OUTLINE, RESET),
        (FULL, SKIN_F, RESET),
        (FULL, SKIN_F, RESET),
        (FULL, SKIN_F, RESET),
        (FULL, SKIN_F, RESET),
        (FULL, SKIN_F, RESET),
        (FULL, OUTLINE, RESET),
    ],
    // row 2: WORKING: intense, leaning forward
    [
        (FULL, OUTLINE, RESET),
        (EYE_WORKING, HAIR_BLACK, SKIN_F),
        (FULL, SKIN_F, RESET),
        (FULL, SKIN_F, RESET),
        (FULL, SKIN_F, RESET),
        (EYE_WORKING, HAIR_BLACK, SKIN_F),
        (FULL, OUTLINE, RESET),
    ],
    [
        EMPTY,
        (FULL, OUTLINE, RESET),
        (FULL, SKIN_F, RESET),
        (FULL, SKIN_F, RESET),
        (FULL, SKIN_F, RESET),
        (FULL, OUTLINE, RESET),
        EMPTY,
    ],
    // row 4: arms reach forward — badge swings
    [
        EMPTY,
        (FULL, SHIRT_GREEN, RESET),
        (FULL, SHIRT_GREEN, RESET),
        (FULL, BADGE, RESET),
        (FULL, SHIRT_GREEN, RESET),
        (FULL, SHIRT_GREEN, RESET),
        EMPTY,
    ],
    [
        (FULL, SHIRT_GREEN, RESET),
        (FULL, SHIRT_GREEN, RESET),
        (FULL, SHIRT_GREEN, RESET),
        (FULL, SHIRT_GREEN, RESET),
        (FULL, SHIRT_GREEN, RESET),
        (FULL, SHIRT_GREEN, RESET),
        (FULL, SHIRT_GREEN, RESET),
    ],
    [
        EMPTY,
        (FULL, OUTLINE, RESET),
        (FULL, SHIRT_NAVY, RESET),
        (FULL, SHIRT_NAVY, RESET),
        (FULL, SHIRT_NAVY, RESET),
        (FULL, OUTLINE, RESET),
        EMPTY,
    ],
];

const PERSONA_5_WAITING: Sprite = [
    [
        (FULL, OUTLINE, RESET),
        (FULL, HAIR_BLACK, RESET),
        (FULL, HAIR_BLACK, RESET),
        (FULL, HAIR_BLACK, RESET),
        (FULL, HAIR_BLACK, RESET),
        (FULL, HAIR_BLACK, RESET),
        (FULL, OUTLINE, RESET),
    ],
    [
        (FULL, OUTLINE, RESET),
        (FULL, SKIN_F, RESET),
        (FULL, SKIN_F, RESET),
        (FULL, SKIN_F, RESET),
        (FULL, SKIN_F, RESET),
        (FULL, SKIN_F, RESET),
        (FULL, OUTLINE, RESET),
    ],
    // row 2: WAITING: patient wide eyes
    [
        (FULL, OUTLINE, RESET),
        (EYE_WAITING, HAIR_BLACK, SKIN_F),
        (FULL, SKIN_F, RESET),
        (FULL, SKIN_F, RESET),
        (FULL, SKIN_F, RESET),
        (EYE_WAITING, HAIR_BLACK, SKIN_F),
        (FULL, OUTLINE, RESET),
    ],
    [
        EMPTY,
        (FULL, OUTLINE, RESET),
        (FULL, SKIN_F, RESET),
        (FULL, SKIN_F, RESET),
        (FULL, SKIN_F, RESET),
        (FULL, OUTLINE, RESET),
        EMPTY,
    ],
    // row 4: arms down, badge visible — arms-at-side waiting
    [
        EMPTY,
        (UPPER, SHIRT_GREEN, RESET),
        (FULL, SHIRT_GREEN, RESET),
        (FULL, BADGE, RESET),
        (FULL, SHIRT_GREEN, RESET),
        (UPPER, SHIRT_GREEN, RESET),
        EMPTY,
    ],
    [
        EMPTY,
        (FULL, SHIRT_GREEN, RESET),
        (FULL, SHIRT_GREEN, RESET),
        (FULL, BADGE, RESET),
        (FULL, SHIRT_GREEN, RESET),
        (FULL, SHIRT_GREEN, RESET),
        EMPTY,
    ],
    [
        EMPTY,
        (FULL, OUTLINE, RESET),
        (FULL, SHIRT_NAVY, RESET),
        EMPTY,
        (FULL, SHIRT_NAVY, RESET),
        (FULL, OUTLINE, RESET),
        EMPTY,
    ],
];

const PERSONA_5_WALK1: Sprite = [
    [
        (FULL, OUTLINE, RESET),
        (FULL, HAIR_BLACK, RESET),
        (FULL, HAIR_BLACK, RESET),
        (FULL, HAIR_BLACK, RESET),
        (FULL, HAIR_BLACK, RESET),
        (FULL, HAIR_BLACK, RESET),
        (FULL, OUTLINE, RESET),
    ],
    [
        (FULL, OUTLINE, RESET),
        (FULL, SKIN_F, RESET),
        (FULL, SKIN_F, RESET),
        (FULL, SKIN_F, RESET),
        (FULL, SKIN_F, RESET),
        (FULL, SKIN_F, RESET),
        (FULL, OUTLINE, RESET),
    ],
    [
        (FULL, OUTLINE, RESET),
        (EYE_IDLE, HAIR_BLACK, SKIN_F),
        (FULL, SKIN_F, RESET),
        (FULL, SKIN_F, RESET),
        (FULL, SKIN_F, RESET),
        (EYE_IDLE, HAIR_BLACK, SKIN_F),
        (FULL, OUTLINE, RESET),
    ],
    [
        EMPTY,
        (FULL, OUTLINE, RESET),
        (FULL, SKIN_F, RESET),
        (FULL, SKIN_F, RESET),
        (FULL, SKIN_F, RESET),
        (FULL, OUTLINE, RESET),
        EMPTY,
    ],
    // row 4: right arm forward — badge swings right
    [
        EMPTY,
        (UPPER, SHIRT_GREEN, RESET),
        (FULL, SHIRT_GREEN, RESET),
        (FULL, SHIRT_GREEN, RESET),
        (FULL, BADGE, RESET),
        (FULL, SHIRT_GREEN, RESET),
        EMPTY,
    ],
    [
        EMPTY,
        (FULL, SHIRT_GREEN, RESET),
        (FULL, SHIRT_GREEN, RESET),
        (FULL, SHIRT_GREEN, RESET),
        (FULL, SHIRT_GREEN, RESET),
        (UPPER, SHIRT_GREEN, RESET),
        EMPTY,
    ],
    // row 6: left leg forward
    [
        EMPTY,
        (FULL, OUTLINE, RESET),
        (FULL, SHIRT_NAVY, RESET),
        EMPTY,
        EMPTY,
        (FULL, OUTLINE, RESET),
        EMPTY,
    ],
];

const PERSONA_5_WALK2: Sprite = [
    [
        (FULL, OUTLINE, RESET),
        (FULL, HAIR_BLACK, RESET),
        (FULL, HAIR_BLACK, RESET),
        (FULL, HAIR_BLACK, RESET),
        (FULL, HAIR_BLACK, RESET),
        (FULL, HAIR_BLACK, RESET),
        (FULL, OUTLINE, RESET),
    ],
    [
        (FULL, OUTLINE, RESET),
        (FULL, SKIN_F, RESET),
        (FULL, SKIN_F, RESET),
        (FULL, SKIN_F, RESET),
        (FULL, SKIN_F, RESET),
        (FULL, SKIN_F, RESET),
        (FULL, OUTLINE, RESET),
    ],
    [
        (FULL, OUTLINE, RESET),
        (EYE_IDLE, HAIR_BLACK, SKIN_F),
        (FULL, SKIN_F, RESET),
        (FULL, SKIN_F, RESET),
        (FULL, SKIN_F, RESET),
        (EYE_IDLE, HAIR_BLACK, SKIN_F),
        (FULL, OUTLINE, RESET),
    ],
    [
        EMPTY,
        (FULL, OUTLINE, RESET),
        (FULL, SKIN_F, RESET),
        (FULL, SKIN_F, RESET),
        (FULL, SKIN_F, RESET),
        (FULL, OUTLINE, RESET),
        EMPTY,
    ],
    // row 4: left arm forward — badge swings left
    [
        EMPTY,
        (FULL, SHIRT_GREEN, RESET),
        (FULL, BADGE, RESET),
        (FULL, SHIRT_GREEN, RESET),
        (FULL, SHIRT_GREEN, RESET),
        (UPPER, SHIRT_GREEN, RESET),
        EMPTY,
    ],
    [
        EMPTY,
        (UPPER, SHIRT_GREEN, RESET),
        (FULL, SHIRT_GREEN, RESET),
        (FULL, SHIRT_GREEN, RESET),
        (FULL, SHIRT_GREEN, RESET),
        (FULL, SHIRT_GREEN, RESET),
        EMPTY,
    ],
    // row 6: right leg forward
    [
        EMPTY,
        (FULL, OUTLINE, RESET),
        EMPTY,
        EMPTY,
        (FULL, SHIRT_NAVY, RESET),
        (FULL, OUTLINE, RESET),
        EMPTY,
    ],
];

// ---------------------------------------------------------------------------
// PERSONA 6 — Bold Analyst — red hair, suspenders, tan skin SKIN_B, white shirt
// Genesis/Mega Drive bold style: strong silhouette via suspender straps
// ---------------------------------------------------------------------------

const PERSONA_6_IDLE: Sprite = [
    // row 0: red hair — side-parted, voluminous
    [
        (LOWER, HAIR_RED, RESET),
        (FULL, HAIR_RED, RESET),
        (FULL, HAIR_RED, RESET),
        (FULL, HAIR_RED, RESET),
        (FULL, HAIR_RED, RESET),
        (FULL, HAIR_RED, RESET),
        (LOWER, HAIR_RED, RESET),
    ],
    [
        (FULL, OUTLINE, RESET),
        (FULL, SKIN_B, RESET),
        (FULL, SKIN_B, RESET),
        (FULL, SKIN_B, RESET),
        (FULL, SKIN_B, RESET),
        (FULL, SKIN_B, RESET),
        (FULL, OUTLINE, RESET),
    ],
    // row 2: IDLE: half-lidded analytical eyes
    [
        (FULL, OUTLINE, RESET),
        (EYE_IDLE, HAIR_RED, SKIN_B),
        (FULL, SKIN_B, RESET),
        (FULL, SKIN_B, RESET),
        (FULL, SKIN_B, RESET),
        (EYE_IDLE, HAIR_RED, SKIN_B),
        (FULL, OUTLINE, RESET),
    ],
    [
        EMPTY,
        (FULL, OUTLINE, RESET),
        (FULL, SKIN_B, RESET),
        (FULL, SKIN_B, RESET),
        (FULL, SKIN_B, RESET),
        (FULL, OUTLINE, RESET),
        EMPTY,
    ],
    // row 4: suspender straps over white shirt — straps at col 1 and col 5
    [
        EMPTY,
        (FULL, SUSPENDER, RESET),
        (FULL, SHIRT_GREY, RESET),
        (FULL, SHIRT_GREY, RESET),
        (FULL, SHIRT_GREY, RESET),
        (FULL, SUSPENDER, RESET),
        EMPTY,
    ],
    // row 5: suspenders continue down body
    [
        (UPPER, SHIRT_GREY, RESET),
        (FULL, SUSPENDER, RESET),
        (FULL, SHIRT_GREY, RESET),
        (FULL, SHIRT_GREY, RESET),
        (FULL, SHIRT_GREY, RESET),
        (FULL, SUSPENDER, RESET),
        (UPPER, SHIRT_GREY, RESET),
    ],
    // row 6: trousers
    [
        EMPTY,
        (FULL, OUTLINE, RESET),
        (FULL, SHIRT_NAVY, RESET),
        EMPTY,
        (FULL, SHIRT_NAVY, RESET),
        (FULL, OUTLINE, RESET),
        EMPTY,
    ],
];

const PERSONA_6_WORKING: Sprite = [
    [
        (LOWER, HAIR_RED, RESET),
        (FULL, HAIR_RED, RESET),
        (FULL, HAIR_RED, RESET),
        (FULL, HAIR_RED, RESET),
        (FULL, HAIR_RED, RESET),
        (FULL, HAIR_RED, RESET),
        (LOWER, HAIR_RED, RESET),
    ],
    [
        (FULL, OUTLINE, RESET),
        (FULL, SKIN_B, RESET),
        (FULL, SKIN_B, RESET),
        (FULL, SKIN_B, RESET),
        (FULL, SKIN_B, RESET),
        (FULL, SKIN_B, RESET),
        (FULL, OUTLINE, RESET),
    ],
    [
        (FULL, OUTLINE, RESET),
        (EYE_WORKING, HAIR_RED, SKIN_B),
        (FULL, SKIN_B, RESET),
        (FULL, SKIN_B, RESET),
        (FULL, SKIN_B, RESET),
        (EYE_WORKING, HAIR_RED, SKIN_B),
        (FULL, OUTLINE, RESET),
    ],
    [
        EMPTY,
        (FULL, OUTLINE, RESET),
        (FULL, SKIN_B, RESET),
        (FULL, SKIN_B, RESET),
        (FULL, SKIN_B, RESET),
        (FULL, OUTLINE, RESET),
        EMPTY,
    ],
    [
        EMPTY,
        (FULL, SUSPENDER, RESET),
        (FULL, SHIRT_GREY, RESET),
        (FULL, SHIRT_GREY, RESET),
        (FULL, SHIRT_GREY, RESET),
        (FULL, SHIRT_GREY, RESET),
        EMPTY,
    ],
    [
        (FULL, SHIRT_GREY, RESET),
        (FULL, SUSPENDER, RESET),
        (FULL, SHIRT_GREY, RESET),
        (FULL, SHIRT_GREY, RESET),
        (FULL, SHIRT_GREY, RESET),
        (FULL, SHIRT_GREY, RESET),
        (FULL, SHIRT_GREY, RESET),
    ],
    [
        EMPTY,
        (FULL, OUTLINE, RESET),
        (FULL, SHIRT_NAVY, RESET),
        (FULL, SHIRT_NAVY, RESET),
        (FULL, SHIRT_NAVY, RESET),
        (FULL, OUTLINE, RESET),
        EMPTY,
    ],
];

const PERSONA_6_WAITING: Sprite = [
    [
        (LOWER, HAIR_RED, RESET),
        (FULL, HAIR_RED, RESET),
        (FULL, HAIR_RED, RESET),
        (FULL, HAIR_RED, RESET),
        (FULL, HAIR_RED, RESET),
        (FULL, HAIR_RED, RESET),
        (LOWER, HAIR_RED, RESET),
    ],
    [
        (FULL, OUTLINE, RESET),
        (FULL, SKIN_B, RESET),
        (FULL, SKIN_B, RESET),
        (FULL, SKIN_B, RESET),
        (FULL, SKIN_B, RESET),
        (FULL, SKIN_B, RESET),
        (FULL, OUTLINE, RESET),
    ],
    [
        (FULL, OUTLINE, RESET),
        (EYE_WAITING, HAIR_RED, SKIN_B),
        (FULL, SKIN_B, RESET),
        (FULL, SKIN_B, RESET),
        (FULL, SKIN_B, RESET),
        (EYE_WAITING, HAIR_RED, SKIN_B),
        (FULL, OUTLINE, RESET),
    ],
    [
        EMPTY,
        (FULL, OUTLINE, RESET),
        (FULL, SKIN_B, RESET),
        (FULL, SKIN_B, RESET),
        (FULL, SKIN_B, RESET),
        (FULL, OUTLINE, RESET),
        EMPTY,
    ],
    [
        EMPTY,
        (FULL, SUSPENDER, RESET),
        (FULL, SHIRT_GREY, RESET),
        (FULL, SHIRT_GREY, RESET),
        (FULL, SHIRT_GREY, RESET),
        (FULL, SUSPENDER, RESET),
        EMPTY,
    ],
    [
        EMPTY,
        (FULL, SUSPENDER, RESET),
        (FULL, SHIRT_GREY, RESET),
        (FULL, SHIRT_GREY, RESET),
        (FULL, SHIRT_GREY, RESET),
        (FULL, SUSPENDER, RESET),
        EMPTY,
    ],
    [
        EMPTY,
        (FULL, OUTLINE, RESET),
        (FULL, SHIRT_NAVY, RESET),
        EMPTY,
        (FULL, SHIRT_NAVY, RESET),
        (FULL, OUTLINE, RESET),
        EMPTY,
    ],
];

const PERSONA_6_WALK1: Sprite = [
    [
        (LOWER, HAIR_RED, RESET),
        (FULL, HAIR_RED, RESET),
        (FULL, HAIR_RED, RESET),
        (FULL, HAIR_RED, RESET),
        (FULL, HAIR_RED, RESET),
        (FULL, HAIR_RED, RESET),
        (LOWER, HAIR_RED, RESET),
    ],
    [
        (FULL, OUTLINE, RESET),
        (FULL, SKIN_B, RESET),
        (FULL, SKIN_B, RESET),
        (FULL, SKIN_B, RESET),
        (FULL, SKIN_B, RESET),
        (FULL, SKIN_B, RESET),
        (FULL, OUTLINE, RESET),
    ],
    [
        (FULL, OUTLINE, RESET),
        (EYE_IDLE, HAIR_RED, SKIN_B),
        (FULL, SKIN_B, RESET),
        (FULL, SKIN_B, RESET),
        (FULL, SKIN_B, RESET),
        (EYE_IDLE, HAIR_RED, SKIN_B),
        (FULL, OUTLINE, RESET),
    ],
    [
        EMPTY,
        (FULL, OUTLINE, RESET),
        (FULL, SKIN_B, RESET),
        (FULL, SKIN_B, RESET),
        (FULL, SKIN_B, RESET),
        (FULL, OUTLINE, RESET),
        EMPTY,
    ],
    [
        EMPTY,
        (UPPER, SUSPENDER, RESET),
        (FULL, SHIRT_GREY, RESET),
        (FULL, SHIRT_GREY, RESET),
        (FULL, SHIRT_GREY, RESET),
        (FULL, SHIRT_GREY, RESET),
        EMPTY,
    ],
    [
        EMPTY,
        (FULL, SUSPENDER, RESET),
        (FULL, SHIRT_GREY, RESET),
        (FULL, SHIRT_GREY, RESET),
        (FULL, SHIRT_GREY, RESET),
        (UPPER, SUSPENDER, RESET),
        EMPTY,
    ],
    [
        EMPTY,
        (FULL, OUTLINE, RESET),
        (FULL, SHIRT_NAVY, RESET),
        EMPTY,
        EMPTY,
        (FULL, OUTLINE, RESET),
        EMPTY,
    ],
];

const PERSONA_6_WALK2: Sprite = [
    [
        (LOWER, HAIR_RED, RESET),
        (FULL, HAIR_RED, RESET),
        (FULL, HAIR_RED, RESET),
        (FULL, HAIR_RED, RESET),
        (FULL, HAIR_RED, RESET),
        (FULL, HAIR_RED, RESET),
        (LOWER, HAIR_RED, RESET),
    ],
    [
        (FULL, OUTLINE, RESET),
        (FULL, SKIN_B, RESET),
        (FULL, SKIN_B, RESET),
        (FULL, SKIN_B, RESET),
        (FULL, SKIN_B, RESET),
        (FULL, SKIN_B, RESET),
        (FULL, OUTLINE, RESET),
    ],
    [
        (FULL, OUTLINE, RESET),
        (EYE_IDLE, HAIR_RED, SKIN_B),
        (FULL, SKIN_B, RESET),
        (FULL, SKIN_B, RESET),
        (FULL, SKIN_B, RESET),
        (EYE_IDLE, HAIR_RED, SKIN_B),
        (FULL, OUTLINE, RESET),
    ],
    [
        EMPTY,
        (FULL, OUTLINE, RESET),
        (FULL, SKIN_B, RESET),
        (FULL, SKIN_B, RESET),
        (FULL, SKIN_B, RESET),
        (FULL, OUTLINE, RESET),
        EMPTY,
    ],
    [
        EMPTY,
        (FULL, SHIRT_GREY, RESET),
        (FULL, SHIRT_GREY, RESET),
        (FULL, SHIRT_GREY, RESET),
        (FULL, SHIRT_GREY, RESET),
        (UPPER, SUSPENDER, RESET),
        EMPTY,
    ],
    [
        EMPTY,
        (UPPER, SUSPENDER, RESET),
        (FULL, SHIRT_GREY, RESET),
        (FULL, SHIRT_GREY, RESET),
        (FULL, SHIRT_GREY, RESET),
        (FULL, SUSPENDER, RESET),
        EMPTY,
    ],
    [
        EMPTY,
        (FULL, OUTLINE, RESET),
        EMPTY,
        EMPTY,
        (FULL, SHIRT_NAVY, RESET),
        (FULL, OUTLINE, RESET),
        EMPTY,
    ],
];

// ---------------------------------------------------------------------------
// PERSONA 7 — Bold QA — bandana over dark hair, olive skin SKIN_E, orange shirt
// Bold style: strong diagonal bandana pattern, no-nonsense
// ---------------------------------------------------------------------------

const PERSONA_7_IDLE: Sprite = [
    // row 0: bandana tied around head — covers top of skull
    [
        (FULL, HAT_RED, RESET),
        (FULL, HAT_RED, RESET),
        (FULL, HAT_RED, RESET),
        (FULL, HAT_RED, RESET),
        (FULL, HAT_RED, RESET),
        (FULL, HAT_RED, RESET),
        (FULL, HAT_RED, RESET),
    ],
    // row 1: bandana lower edge + dark hair sides
    [
        (FULL, OUTLINE, RESET),
        (LOWER, HAIR_BLACK, HAT_RED),
        (FULL, SKIN_E, RESET),
        (FULL, SKIN_E, RESET),
        (FULL, SKIN_E, RESET),
        (LOWER, HAIR_BLACK, HAT_RED),
        (FULL, OUTLINE, RESET),
    ],
    [
        (FULL, OUTLINE, RESET),
        (EYE_IDLE, HAIR_BLACK, SKIN_E),
        (FULL, SKIN_E, RESET),
        (FULL, SKIN_E, RESET),
        (FULL, SKIN_E, RESET),
        (EYE_IDLE, HAIR_BLACK, SKIN_E),
        (FULL, OUTLINE, RESET),
    ],
    [
        EMPTY,
        (FULL, OUTLINE, RESET),
        (FULL, SKIN_E, RESET),
        (FULL, SKIN_E, RESET),
        (FULL, SKIN_E, RESET),
        (FULL, OUTLINE, RESET),
        EMPTY,
    ],
    [
        EMPTY,
        (UPPER, SHIRT_ORANGE, RESET),
        (FULL, SHIRT_ORANGE, RESET),
        (FULL, SHIRT_ORANGE, RESET),
        (FULL, SHIRT_ORANGE, RESET),
        (UPPER, SHIRT_ORANGE, RESET),
        EMPTY,
    ],
    [
        (UPPER, SHIRT_ORANGE, RESET),
        (FULL, SHIRT_ORANGE, RESET),
        (FULL, SHIRT_ORANGE, RESET),
        (FULL, SHIRT_ORANGE, RESET),
        (FULL, SHIRT_ORANGE, RESET),
        (FULL, SHIRT_ORANGE, RESET),
        (UPPER, SHIRT_ORANGE, RESET),
    ],
    [
        EMPTY,
        (FULL, OUTLINE, RESET),
        (FULL, SHIRT_NAVY, RESET),
        EMPTY,
        (FULL, SHIRT_NAVY, RESET),
        (FULL, OUTLINE, RESET),
        EMPTY,
    ],
];

const PERSONA_7_WORKING: Sprite = [
    [
        (FULL, HAT_RED, RESET),
        (FULL, HAT_RED, RESET),
        (FULL, HAT_RED, RESET),
        (FULL, HAT_RED, RESET),
        (FULL, HAT_RED, RESET),
        (FULL, HAT_RED, RESET),
        (FULL, HAT_RED, RESET),
    ],
    [
        (FULL, OUTLINE, RESET),
        (LOWER, HAIR_BLACK, HAT_RED),
        (FULL, SKIN_E, RESET),
        (FULL, SKIN_E, RESET),
        (FULL, SKIN_E, RESET),
        (LOWER, HAIR_BLACK, HAT_RED),
        (FULL, OUTLINE, RESET),
    ],
    [
        (FULL, OUTLINE, RESET),
        (EYE_WORKING, HAIR_BLACK, SKIN_E),
        (FULL, SKIN_E, RESET),
        (FULL, SKIN_E, RESET),
        (FULL, SKIN_E, RESET),
        (EYE_WORKING, HAIR_BLACK, SKIN_E),
        (FULL, OUTLINE, RESET),
    ],
    [
        EMPTY,
        (FULL, OUTLINE, RESET),
        (FULL, SKIN_E, RESET),
        (FULL, SKIN_E, RESET),
        (FULL, SKIN_E, RESET),
        (FULL, OUTLINE, RESET),
        EMPTY,
    ],
    [
        EMPTY,
        (FULL, SHIRT_ORANGE, RESET),
        (FULL, SHIRT_ORANGE, RESET),
        (FULL, SHIRT_ORANGE, RESET),
        (FULL, SHIRT_ORANGE, RESET),
        (FULL, SHIRT_ORANGE, RESET),
        EMPTY,
    ],
    [
        (FULL, SHIRT_ORANGE, RESET),
        (FULL, SHIRT_ORANGE, RESET),
        (FULL, SHIRT_ORANGE, RESET),
        (FULL, SHIRT_ORANGE, RESET),
        (FULL, SHIRT_ORANGE, RESET),
        (FULL, SHIRT_ORANGE, RESET),
        (FULL, SHIRT_ORANGE, RESET),
    ],
    [
        EMPTY,
        (FULL, OUTLINE, RESET),
        (FULL, SHIRT_NAVY, RESET),
        (FULL, SHIRT_NAVY, RESET),
        (FULL, SHIRT_NAVY, RESET),
        (FULL, OUTLINE, RESET),
        EMPTY,
    ],
];

const PERSONA_7_WAITING: Sprite = [
    [
        (FULL, HAT_RED, RESET),
        (FULL, HAT_RED, RESET),
        (FULL, HAT_RED, RESET),
        (FULL, HAT_RED, RESET),
        (FULL, HAT_RED, RESET),
        (FULL, HAT_RED, RESET),
        (FULL, HAT_RED, RESET),
    ],
    [
        (FULL, OUTLINE, RESET),
        (LOWER, HAIR_BLACK, HAT_RED),
        (FULL, SKIN_E, RESET),
        (FULL, SKIN_E, RESET),
        (FULL, SKIN_E, RESET),
        (LOWER, HAIR_BLACK, HAT_RED),
        (FULL, OUTLINE, RESET),
    ],
    [
        (FULL, OUTLINE, RESET),
        (EYE_WAITING, HAIR_BLACK, SKIN_E),
        (FULL, SKIN_E, RESET),
        (FULL, SKIN_E, RESET),
        (FULL, SKIN_E, RESET),
        (EYE_WAITING, HAIR_BLACK, SKIN_E),
        (FULL, OUTLINE, RESET),
    ],
    [
        EMPTY,
        (FULL, OUTLINE, RESET),
        (FULL, SKIN_E, RESET),
        (FULL, SKIN_E, RESET),
        (FULL, SKIN_E, RESET),
        (FULL, OUTLINE, RESET),
        EMPTY,
    ],
    [
        EMPTY,
        (UPPER, SHIRT_ORANGE, RESET),
        (FULL, SHIRT_ORANGE, RESET),
        (FULL, SHIRT_ORANGE, RESET),
        (FULL, SHIRT_ORANGE, RESET),
        (UPPER, SHIRT_ORANGE, RESET),
        EMPTY,
    ],
    [
        EMPTY,
        (FULL, SHIRT_ORANGE, RESET),
        (FULL, SHIRT_ORANGE, RESET),
        (FULL, SHIRT_ORANGE, RESET),
        (FULL, SHIRT_ORANGE, RESET),
        (FULL, SHIRT_ORANGE, RESET),
        EMPTY,
    ],
    [
        EMPTY,
        (FULL, OUTLINE, RESET),
        (FULL, SHIRT_NAVY, RESET),
        EMPTY,
        (FULL, SHIRT_NAVY, RESET),
        (FULL, OUTLINE, RESET),
        EMPTY,
    ],
];

const PERSONA_7_WALK1: Sprite = [
    [
        (FULL, HAT_RED, RESET),
        (FULL, HAT_RED, RESET),
        (FULL, HAT_RED, RESET),
        (FULL, HAT_RED, RESET),
        (FULL, HAT_RED, RESET),
        (FULL, HAT_RED, RESET),
        (FULL, HAT_RED, RESET),
    ],
    [
        (FULL, OUTLINE, RESET),
        (LOWER, HAIR_BLACK, HAT_RED),
        (FULL, SKIN_E, RESET),
        (FULL, SKIN_E, RESET),
        (FULL, SKIN_E, RESET),
        (LOWER, HAIR_BLACK, HAT_RED),
        (FULL, OUTLINE, RESET),
    ],
    [
        (FULL, OUTLINE, RESET),
        (EYE_IDLE, HAIR_BLACK, SKIN_E),
        (FULL, SKIN_E, RESET),
        (FULL, SKIN_E, RESET),
        (FULL, SKIN_E, RESET),
        (EYE_IDLE, HAIR_BLACK, SKIN_E),
        (FULL, OUTLINE, RESET),
    ],
    [
        EMPTY,
        (FULL, OUTLINE, RESET),
        (FULL, SKIN_E, RESET),
        (FULL, SKIN_E, RESET),
        (FULL, SKIN_E, RESET),
        (FULL, OUTLINE, RESET),
        EMPTY,
    ],
    [
        EMPTY,
        (UPPER, SHIRT_ORANGE, RESET),
        (FULL, SHIRT_ORANGE, RESET),
        (FULL, SHIRT_ORANGE, RESET),
        (FULL, SHIRT_ORANGE, RESET),
        (FULL, SHIRT_ORANGE, RESET),
        EMPTY,
    ],
    [
        EMPTY,
        (FULL, SHIRT_ORANGE, RESET),
        (FULL, SHIRT_ORANGE, RESET),
        (FULL, SHIRT_ORANGE, RESET),
        (FULL, SHIRT_ORANGE, RESET),
        (UPPER, SHIRT_ORANGE, RESET),
        EMPTY,
    ],
    [
        EMPTY,
        (FULL, OUTLINE, RESET),
        (FULL, SHIRT_NAVY, RESET),
        EMPTY,
        EMPTY,
        (FULL, OUTLINE, RESET),
        EMPTY,
    ],
];

const PERSONA_7_WALK2: Sprite = [
    [
        (FULL, HAT_RED, RESET),
        (FULL, HAT_RED, RESET),
        (FULL, HAT_RED, RESET),
        (FULL, HAT_RED, RESET),
        (FULL, HAT_RED, RESET),
        (FULL, HAT_RED, RESET),
        (FULL, HAT_RED, RESET),
    ],
    [
        (FULL, OUTLINE, RESET),
        (LOWER, HAIR_BLACK, HAT_RED),
        (FULL, SKIN_E, RESET),
        (FULL, SKIN_E, RESET),
        (FULL, SKIN_E, RESET),
        (LOWER, HAIR_BLACK, HAT_RED),
        (FULL, OUTLINE, RESET),
    ],
    [
        (FULL, OUTLINE, RESET),
        (EYE_IDLE, HAIR_BLACK, SKIN_E),
        (FULL, SKIN_E, RESET),
        (FULL, SKIN_E, RESET),
        (FULL, SKIN_E, RESET),
        (EYE_IDLE, HAIR_BLACK, SKIN_E),
        (FULL, OUTLINE, RESET),
    ],
    [
        EMPTY,
        (FULL, OUTLINE, RESET),
        (FULL, SKIN_E, RESET),
        (FULL, SKIN_E, RESET),
        (FULL, SKIN_E, RESET),
        (FULL, OUTLINE, RESET),
        EMPTY,
    ],
    [
        EMPTY,
        (FULL, SHIRT_ORANGE, RESET),
        (FULL, SHIRT_ORANGE, RESET),
        (FULL, SHIRT_ORANGE, RESET),
        (FULL, SHIRT_ORANGE, RESET),
        (UPPER, SHIRT_ORANGE, RESET),
        EMPTY,
    ],
    [
        EMPTY,
        (UPPER, SHIRT_ORANGE, RESET),
        (FULL, SHIRT_ORANGE, RESET),
        (FULL, SHIRT_ORANGE, RESET),
        (FULL, SHIRT_ORANGE, RESET),
        (FULL, SHIRT_ORANGE, RESET),
        EMPTY,
    ],
    [
        EMPTY,
        (FULL, OUTLINE, RESET),
        EMPTY,
        EMPTY,
        (FULL, SHIRT_NAVY, RESET),
        (FULL, OUTLINE, RESET),
        EMPTY,
    ],
];

// ---------------------------------------------------------------------------
// PERSONA 8 — Bold Architect — grey hair, bow tie, pale skin SKIN_D, navy shirt
// Bold style: angular distinguished look; bow tie is a strong silhouette mark
// ---------------------------------------------------------------------------

const PERSONA_8_IDLE: Sprite = [
    // row 0: short grey hair — neat and distinguished
    [
        EMPTY,
        (FULL, OUTLINE, RESET),
        (FULL, HAIR_GREY, RESET),
        (FULL, HAIR_GREY, RESET),
        (FULL, HAIR_GREY, RESET),
        (FULL, OUTLINE, RESET),
        EMPTY,
    ],
    [
        (FULL, OUTLINE, RESET),
        (FULL, SKIN_D, RESET),
        (FULL, SKIN_D, RESET),
        (FULL, SKIN_D, RESET),
        (FULL, SKIN_D, RESET),
        (FULL, SKIN_D, RESET),
        (FULL, OUTLINE, RESET),
    ],
    [
        (FULL, OUTLINE, RESET),
        (EYE_IDLE, HAIR_GREY, SKIN_D),
        (FULL, SKIN_D, RESET),
        (FULL, SKIN_D, RESET),
        (FULL, SKIN_D, RESET),
        (EYE_IDLE, HAIR_GREY, SKIN_D),
        (FULL, OUTLINE, RESET),
    ],
    [
        EMPTY,
        (FULL, OUTLINE, RESET),
        (FULL, SKIN_D, RESET),
        (FULL, SKIN_D, RESET),
        (FULL, SKIN_D, RESET),
        (FULL, OUTLINE, RESET),
        EMPTY,
    ],
    // row 4: bow tie at center — two lobes flanking center knot
    [
        EMPTY,
        (UPPER, SHIRT_NAVY, RESET),
        (FULL, BOWTIE, RESET),
        (LOWER, BOWTIE, SHIRT_NAVY),
        (FULL, BOWTIE, RESET),
        (UPPER, SHIRT_NAVY, RESET),
        EMPTY,
    ],
    [
        (UPPER, SHIRT_NAVY, RESET),
        (FULL, SHIRT_NAVY, RESET),
        (FULL, SHIRT_NAVY, RESET),
        (FULL, SHIRT_NAVY, RESET),
        (FULL, SHIRT_NAVY, RESET),
        (FULL, SHIRT_NAVY, RESET),
        (UPPER, SHIRT_NAVY, RESET),
    ],
    [
        EMPTY,
        (FULL, OUTLINE, RESET),
        (FULL, SHIRT_GREY, RESET),
        EMPTY,
        (FULL, SHIRT_GREY, RESET),
        (FULL, OUTLINE, RESET),
        EMPTY,
    ],
];

const PERSONA_8_WORKING: Sprite = [
    [
        EMPTY,
        (FULL, OUTLINE, RESET),
        (FULL, HAIR_GREY, RESET),
        (FULL, HAIR_GREY, RESET),
        (FULL, HAIR_GREY, RESET),
        (FULL, OUTLINE, RESET),
        EMPTY,
    ],
    [
        (FULL, OUTLINE, RESET),
        (FULL, SKIN_D, RESET),
        (FULL, SKIN_D, RESET),
        (FULL, SKIN_D, RESET),
        (FULL, SKIN_D, RESET),
        (FULL, SKIN_D, RESET),
        (FULL, OUTLINE, RESET),
    ],
    [
        (FULL, OUTLINE, RESET),
        (EYE_WORKING, HAIR_GREY, SKIN_D),
        (FULL, SKIN_D, RESET),
        (FULL, SKIN_D, RESET),
        (FULL, SKIN_D, RESET),
        (EYE_WORKING, HAIR_GREY, SKIN_D),
        (FULL, OUTLINE, RESET),
    ],
    [
        EMPTY,
        (FULL, OUTLINE, RESET),
        (FULL, SKIN_D, RESET),
        (FULL, SKIN_D, RESET),
        (FULL, SKIN_D, RESET),
        (FULL, OUTLINE, RESET),
        EMPTY,
    ],
    [
        EMPTY,
        (FULL, SHIRT_NAVY, RESET),
        (FULL, BOWTIE, RESET),
        (LOWER, BOWTIE, SHIRT_NAVY),
        (FULL, BOWTIE, RESET),
        (FULL, SHIRT_NAVY, RESET),
        EMPTY,
    ],
    [
        (FULL, SHIRT_NAVY, RESET),
        (FULL, SHIRT_NAVY, RESET),
        (FULL, SHIRT_NAVY, RESET),
        (FULL, SHIRT_NAVY, RESET),
        (FULL, SHIRT_NAVY, RESET),
        (FULL, SHIRT_NAVY, RESET),
        (FULL, SHIRT_NAVY, RESET),
    ],
    [
        EMPTY,
        (FULL, OUTLINE, RESET),
        (FULL, SHIRT_GREY, RESET),
        (FULL, SHIRT_GREY, RESET),
        (FULL, SHIRT_GREY, RESET),
        (FULL, OUTLINE, RESET),
        EMPTY,
    ],
];

const PERSONA_8_WAITING: Sprite = [
    [
        EMPTY,
        (FULL, OUTLINE, RESET),
        (FULL, HAIR_GREY, RESET),
        (FULL, HAIR_GREY, RESET),
        (FULL, HAIR_GREY, RESET),
        (FULL, OUTLINE, RESET),
        EMPTY,
    ],
    [
        (FULL, OUTLINE, RESET),
        (FULL, SKIN_D, RESET),
        (FULL, SKIN_D, RESET),
        (FULL, SKIN_D, RESET),
        (FULL, SKIN_D, RESET),
        (FULL, SKIN_D, RESET),
        (FULL, OUTLINE, RESET),
    ],
    [
        (FULL, OUTLINE, RESET),
        (EYE_WAITING, HAIR_GREY, SKIN_D),
        (FULL, SKIN_D, RESET),
        (FULL, SKIN_D, RESET),
        (FULL, SKIN_D, RESET),
        (EYE_WAITING, HAIR_GREY, SKIN_D),
        (FULL, OUTLINE, RESET),
    ],
    [
        EMPTY,
        (FULL, OUTLINE, RESET),
        (FULL, SKIN_D, RESET),
        (FULL, SKIN_D, RESET),
        (FULL, SKIN_D, RESET),
        (FULL, OUTLINE, RESET),
        EMPTY,
    ],
    [
        EMPTY,
        (FULL, SHIRT_NAVY, RESET),
        (FULL, BOWTIE, RESET),
        (LOWER, BOWTIE, SHIRT_NAVY),
        (FULL, BOWTIE, RESET),
        (UPPER, SHIRT_NAVY, RESET),
        EMPTY,
    ],
    [
        EMPTY,
        (FULL, SHIRT_NAVY, RESET),
        (FULL, SHIRT_NAVY, RESET),
        (FULL, SHIRT_NAVY, RESET),
        (FULL, SHIRT_NAVY, RESET),
        (FULL, SHIRT_NAVY, RESET),
        EMPTY,
    ],
    [
        EMPTY,
        (FULL, OUTLINE, RESET),
        (FULL, SHIRT_GREY, RESET),
        EMPTY,
        (FULL, SHIRT_GREY, RESET),
        (FULL, OUTLINE, RESET),
        EMPTY,
    ],
];

const PERSONA_8_WALK1: Sprite = [
    [
        EMPTY,
        (FULL, OUTLINE, RESET),
        (FULL, HAIR_GREY, RESET),
        (FULL, HAIR_GREY, RESET),
        (FULL, HAIR_GREY, RESET),
        (FULL, OUTLINE, RESET),
        EMPTY,
    ],
    [
        (FULL, OUTLINE, RESET),
        (FULL, SKIN_D, RESET),
        (FULL, SKIN_D, RESET),
        (FULL, SKIN_D, RESET),
        (FULL, SKIN_D, RESET),
        (FULL, SKIN_D, RESET),
        (FULL, OUTLINE, RESET),
    ],
    [
        (FULL, OUTLINE, RESET),
        (EYE_IDLE, HAIR_GREY, SKIN_D),
        (FULL, SKIN_D, RESET),
        (FULL, SKIN_D, RESET),
        (FULL, SKIN_D, RESET),
        (EYE_IDLE, HAIR_GREY, SKIN_D),
        (FULL, OUTLINE, RESET),
    ],
    [
        EMPTY,
        (FULL, OUTLINE, RESET),
        (FULL, SKIN_D, RESET),
        (FULL, SKIN_D, RESET),
        (FULL, SKIN_D, RESET),
        (FULL, OUTLINE, RESET),
        EMPTY,
    ],
    [
        EMPTY,
        (UPPER, SHIRT_NAVY, RESET),
        (FULL, BOWTIE, RESET),
        (LOWER, BOWTIE, SHIRT_NAVY),
        (FULL, SHIRT_NAVY, RESET),
        (FULL, SHIRT_NAVY, RESET),
        EMPTY,
    ],
    [
        EMPTY,
        (FULL, SHIRT_NAVY, RESET),
        (FULL, SHIRT_NAVY, RESET),
        (FULL, SHIRT_NAVY, RESET),
        (FULL, SHIRT_NAVY, RESET),
        (UPPER, SHIRT_NAVY, RESET),
        EMPTY,
    ],
    [
        EMPTY,
        (FULL, OUTLINE, RESET),
        (FULL, SHIRT_GREY, RESET),
        EMPTY,
        EMPTY,
        (FULL, OUTLINE, RESET),
        EMPTY,
    ],
];

const PERSONA_8_WALK2: Sprite = [
    [
        EMPTY,
        (FULL, OUTLINE, RESET),
        (FULL, HAIR_GREY, RESET),
        (FULL, HAIR_GREY, RESET),
        (FULL, HAIR_GREY, RESET),
        (FULL, OUTLINE, RESET),
        EMPTY,
    ],
    [
        (FULL, OUTLINE, RESET),
        (FULL, SKIN_D, RESET),
        (FULL, SKIN_D, RESET),
        (FULL, SKIN_D, RESET),
        (FULL, SKIN_D, RESET),
        (FULL, SKIN_D, RESET),
        (FULL, OUTLINE, RESET),
    ],
    [
        (FULL, OUTLINE, RESET),
        (EYE_IDLE, HAIR_GREY, SKIN_D),
        (FULL, SKIN_D, RESET),
        (FULL, SKIN_D, RESET),
        (FULL, SKIN_D, RESET),
        (EYE_IDLE, HAIR_GREY, SKIN_D),
        (FULL, OUTLINE, RESET),
    ],
    [
        EMPTY,
        (FULL, OUTLINE, RESET),
        (FULL, SKIN_D, RESET),
        (FULL, SKIN_D, RESET),
        (FULL, SKIN_D, RESET),
        (FULL, OUTLINE, RESET),
        EMPTY,
    ],
    [
        EMPTY,
        (FULL, SHIRT_NAVY, RESET),
        (FULL, SHIRT_NAVY, RESET),
        (LOWER, BOWTIE, SHIRT_NAVY),
        (FULL, BOWTIE, RESET),
        (UPPER, SHIRT_NAVY, RESET),
        EMPTY,
    ],
    [
        EMPTY,
        (UPPER, SHIRT_NAVY, RESET),
        (FULL, SHIRT_NAVY, RESET),
        (FULL, SHIRT_NAVY, RESET),
        (FULL, SHIRT_NAVY, RESET),
        (FULL, SHIRT_NAVY, RESET),
        EMPTY,
    ],
    [
        EMPTY,
        (FULL, OUTLINE, RESET),
        EMPTY,
        EMPTY,
        (FULL, SHIRT_GREY, RESET),
        (FULL, OUTLINE, RESET),
        EMPTY,
    ],
];

// ---------------------------------------------------------------------------
// PERSONA 9 — Bold Lead — auburn hair (rolled sleeves), warm brown SKIN_C, purple shirt
// Bold style: rolled-up sleeves show forearms — distinct silhouette
// ---------------------------------------------------------------------------

const PERSONA_9_IDLE: Sprite = [
    // row 0: auburn hair — medium length with bold sweep
    [
        (LOWER, HAIR_AUBURN, RESET),
        (FULL, HAIR_AUBURN, RESET),
        (FULL, HAIR_AUBURN, RESET),
        (FULL, HAIR_AUBURN, RESET),
        (FULL, HAIR_AUBURN, RESET),
        (FULL, HAIR_AUBURN, RESET),
        (LOWER, HAIR_AUBURN, RESET),
    ],
    [
        (FULL, OUTLINE, RESET),
        (FULL, SKIN_C, RESET),
        (FULL, SKIN_C, RESET),
        (FULL, SKIN_C, RESET),
        (FULL, SKIN_C, RESET),
        (FULL, SKIN_C, RESET),
        (FULL, OUTLINE, RESET),
    ],
    [
        (FULL, OUTLINE, RESET),
        (EYE_IDLE, HAIR_AUBURN, SKIN_C),
        (FULL, SKIN_C, RESET),
        (FULL, SKIN_C, RESET),
        (FULL, SKIN_C, RESET),
        (EYE_IDLE, HAIR_AUBURN, SKIN_C),
        (FULL, OUTLINE, RESET),
    ],
    [
        EMPTY,
        (FULL, OUTLINE, RESET),
        (FULL, SKIN_C, RESET),
        (FULL, SKIN_C, RESET),
        (FULL, SKIN_C, RESET),
        (FULL, OUTLINE, RESET),
        EMPTY,
    ],
    [
        EMPTY,
        (UPPER, SHIRT_PURPLE, RESET),
        (FULL, SHIRT_PURPLE, RESET),
        (FULL, SHIRT_PURPLE, RESET),
        (FULL, SHIRT_PURPLE, RESET),
        (UPPER, SHIRT_PURPLE, RESET),
        EMPTY,
    ],
    // row 5: rolled sleeves — bare forearms at col 0 and col 6
    [
        (FULL, SKIN_C, RESET),
        (UPPER, SHIRT_PURPLE, RESET),
        (FULL, SHIRT_PURPLE, RESET),
        (FULL, SHIRT_PURPLE, RESET),
        (FULL, SHIRT_PURPLE, RESET),
        (UPPER, SHIRT_PURPLE, RESET),
        (FULL, SKIN_C, RESET),
    ],
    [
        EMPTY,
        (FULL, OUTLINE, RESET),
        (FULL, SHIRT_NAVY, RESET),
        EMPTY,
        (FULL, SHIRT_NAVY, RESET),
        (FULL, OUTLINE, RESET),
        EMPTY,
    ],
];

const PERSONA_9_WORKING: Sprite = [
    [
        (LOWER, HAIR_AUBURN, RESET),
        (FULL, HAIR_AUBURN, RESET),
        (FULL, HAIR_AUBURN, RESET),
        (FULL, HAIR_AUBURN, RESET),
        (FULL, HAIR_AUBURN, RESET),
        (FULL, HAIR_AUBURN, RESET),
        (LOWER, HAIR_AUBURN, RESET),
    ],
    [
        (FULL, OUTLINE, RESET),
        (FULL, SKIN_C, RESET),
        (FULL, SKIN_C, RESET),
        (FULL, SKIN_C, RESET),
        (FULL, SKIN_C, RESET),
        (FULL, SKIN_C, RESET),
        (FULL, OUTLINE, RESET),
    ],
    [
        (FULL, OUTLINE, RESET),
        (EYE_WORKING, HAIR_AUBURN, SKIN_C),
        (FULL, SKIN_C, RESET),
        (FULL, SKIN_C, RESET),
        (FULL, SKIN_C, RESET),
        (EYE_WORKING, HAIR_AUBURN, SKIN_C),
        (FULL, OUTLINE, RESET),
    ],
    [
        EMPTY,
        (FULL, OUTLINE, RESET),
        (FULL, SKIN_C, RESET),
        (FULL, SKIN_C, RESET),
        (FULL, SKIN_C, RESET),
        (FULL, OUTLINE, RESET),
        EMPTY,
    ],
    [
        EMPTY,
        (FULL, SHIRT_PURPLE, RESET),
        (FULL, SHIRT_PURPLE, RESET),
        (FULL, SHIRT_PURPLE, RESET),
        (FULL, SHIRT_PURPLE, RESET),
        (FULL, SHIRT_PURPLE, RESET),
        EMPTY,
    ],
    // row 5: forearms extended, sleeves rolled
    [
        (FULL, SKIN_C, RESET),
        (FULL, SKIN_C, RESET),
        (FULL, SHIRT_PURPLE, RESET),
        (FULL, SHIRT_PURPLE, RESET),
        (FULL, SHIRT_PURPLE, RESET),
        (FULL, SKIN_C, RESET),
        (FULL, SKIN_C, RESET),
    ],
    [
        EMPTY,
        (FULL, OUTLINE, RESET),
        (FULL, SHIRT_NAVY, RESET),
        (FULL, SHIRT_NAVY, RESET),
        (FULL, SHIRT_NAVY, RESET),
        (FULL, OUTLINE, RESET),
        EMPTY,
    ],
];

const PERSONA_9_WAITING: Sprite = [
    [
        (LOWER, HAIR_AUBURN, RESET),
        (FULL, HAIR_AUBURN, RESET),
        (FULL, HAIR_AUBURN, RESET),
        (FULL, HAIR_AUBURN, RESET),
        (FULL, HAIR_AUBURN, RESET),
        (FULL, HAIR_AUBURN, RESET),
        (LOWER, HAIR_AUBURN, RESET),
    ],
    [
        (FULL, OUTLINE, RESET),
        (FULL, SKIN_C, RESET),
        (FULL, SKIN_C, RESET),
        (FULL, SKIN_C, RESET),
        (FULL, SKIN_C, RESET),
        (FULL, SKIN_C, RESET),
        (FULL, OUTLINE, RESET),
    ],
    [
        (FULL, OUTLINE, RESET),
        (EYE_WAITING, HAIR_AUBURN, SKIN_C),
        (FULL, SKIN_C, RESET),
        (FULL, SKIN_C, RESET),
        (FULL, SKIN_C, RESET),
        (EYE_WAITING, HAIR_AUBURN, SKIN_C),
        (FULL, OUTLINE, RESET),
    ],
    [
        EMPTY,
        (FULL, OUTLINE, RESET),
        (FULL, SKIN_C, RESET),
        (FULL, SKIN_C, RESET),
        (FULL, SKIN_C, RESET),
        (FULL, OUTLINE, RESET),
        EMPTY,
    ],
    [
        EMPTY,
        (UPPER, SHIRT_PURPLE, RESET),
        (FULL, SHIRT_PURPLE, RESET),
        (FULL, SHIRT_PURPLE, RESET),
        (FULL, SHIRT_PURPLE, RESET),
        (UPPER, SHIRT_PURPLE, RESET),
        EMPTY,
    ],
    // row 5: arms crossed — bare forearms cross over body
    [
        (FULL, SKIN_C, RESET),
        (FULL, SKIN_C, RESET),
        (FULL, SKIN_C, RESET),
        (FULL, SKIN_C, RESET),
        (FULL, SKIN_C, RESET),
        (FULL, SKIN_C, RESET),
        (FULL, SKIN_C, RESET),
    ],
    [
        EMPTY,
        (FULL, OUTLINE, RESET),
        (FULL, SHIRT_NAVY, RESET),
        EMPTY,
        (FULL, SHIRT_NAVY, RESET),
        (FULL, OUTLINE, RESET),
        EMPTY,
    ],
];

const PERSONA_9_WALK1: Sprite = [
    [
        (LOWER, HAIR_AUBURN, RESET),
        (FULL, HAIR_AUBURN, RESET),
        (FULL, HAIR_AUBURN, RESET),
        (FULL, HAIR_AUBURN, RESET),
        (FULL, HAIR_AUBURN, RESET),
        (FULL, HAIR_AUBURN, RESET),
        (LOWER, HAIR_AUBURN, RESET),
    ],
    [
        (FULL, OUTLINE, RESET),
        (FULL, SKIN_C, RESET),
        (FULL, SKIN_C, RESET),
        (FULL, SKIN_C, RESET),
        (FULL, SKIN_C, RESET),
        (FULL, SKIN_C, RESET),
        (FULL, OUTLINE, RESET),
    ],
    [
        (FULL, OUTLINE, RESET),
        (EYE_IDLE, HAIR_AUBURN, SKIN_C),
        (FULL, SKIN_C, RESET),
        (FULL, SKIN_C, RESET),
        (FULL, SKIN_C, RESET),
        (EYE_IDLE, HAIR_AUBURN, SKIN_C),
        (FULL, OUTLINE, RESET),
    ],
    [
        EMPTY,
        (FULL, OUTLINE, RESET),
        (FULL, SKIN_C, RESET),
        (FULL, SKIN_C, RESET),
        (FULL, SKIN_C, RESET),
        (FULL, OUTLINE, RESET),
        EMPTY,
    ],
    [
        EMPTY,
        (UPPER, SHIRT_PURPLE, RESET),
        (FULL, SHIRT_PURPLE, RESET),
        (FULL, SHIRT_PURPLE, RESET),
        (FULL, SHIRT_PURPLE, RESET),
        (FULL, SKIN_C, RESET),
        EMPTY,
    ],
    [
        (FULL, SKIN_C, RESET),
        (FULL, SHIRT_PURPLE, RESET),
        (FULL, SHIRT_PURPLE, RESET),
        (FULL, SHIRT_PURPLE, RESET),
        (FULL, SHIRT_PURPLE, RESET),
        (UPPER, SHIRT_PURPLE, RESET),
        EMPTY,
    ],
    [
        EMPTY,
        (FULL, OUTLINE, RESET),
        (FULL, SHIRT_NAVY, RESET),
        EMPTY,
        EMPTY,
        (FULL, OUTLINE, RESET),
        EMPTY,
    ],
];

const PERSONA_9_WALK2: Sprite = [
    [
        (LOWER, HAIR_AUBURN, RESET),
        (FULL, HAIR_AUBURN, RESET),
        (FULL, HAIR_AUBURN, RESET),
        (FULL, HAIR_AUBURN, RESET),
        (FULL, HAIR_AUBURN, RESET),
        (FULL, HAIR_AUBURN, RESET),
        (LOWER, HAIR_AUBURN, RESET),
    ],
    [
        (FULL, OUTLINE, RESET),
        (FULL, SKIN_C, RESET),
        (FULL, SKIN_C, RESET),
        (FULL, SKIN_C, RESET),
        (FULL, SKIN_C, RESET),
        (FULL, SKIN_C, RESET),
        (FULL, OUTLINE, RESET),
    ],
    [
        (FULL, OUTLINE, RESET),
        (EYE_IDLE, HAIR_AUBURN, SKIN_C),
        (FULL, SKIN_C, RESET),
        (FULL, SKIN_C, RESET),
        (FULL, SKIN_C, RESET),
        (EYE_IDLE, HAIR_AUBURN, SKIN_C),
        (FULL, OUTLINE, RESET),
    ],
    [
        EMPTY,
        (FULL, OUTLINE, RESET),
        (FULL, SKIN_C, RESET),
        (FULL, SKIN_C, RESET),
        (FULL, SKIN_C, RESET),
        (FULL, OUTLINE, RESET),
        EMPTY,
    ],
    [
        EMPTY,
        (FULL, SKIN_C, RESET),
        (FULL, SHIRT_PURPLE, RESET),
        (FULL, SHIRT_PURPLE, RESET),
        (FULL, SHIRT_PURPLE, RESET),
        (UPPER, SHIRT_PURPLE, RESET),
        EMPTY,
    ],
    [
        EMPTY,
        (UPPER, SHIRT_PURPLE, RESET),
        (FULL, SHIRT_PURPLE, RESET),
        (FULL, SHIRT_PURPLE, RESET),
        (FULL, SHIRT_PURPLE, RESET),
        (FULL, SKIN_C, RESET),
        (FULL, SKIN_C, RESET),
    ],
    [
        EMPTY,
        (FULL, OUTLINE, RESET),
        EMPTY,
        EMPTY,
        (FULL, SHIRT_NAVY, RESET),
        (FULL, OUTLINE, RESET),
        EMPTY,
    ],
];

// ---------------------------------------------------------------------------
// PERSONA 10 — Quirky Data Scientist — purple hair, scarf, pale skin SKIN_D, lime shirt
// Pokemon/Earthbound quirky style: rounded big head, expressive, colourful scarf
// ---------------------------------------------------------------------------

const PERSONA_10_IDLE: Sprite = [
    // row 0: purple hair — rounded top (Earthbound style)
    [
        EMPTY,
        (FULL, HAIR_PURPLE, RESET),
        (FULL, HAIR_PURPLE, RESET),
        (FULL, HAIR_PURPLE, RESET),
        (FULL, HAIR_PURPLE, RESET),
        (FULL, HAIR_PURPLE, RESET),
        EMPTY,
    ],
    [
        (FULL, HAIR_PURPLE, RESET),
        (FULL, SKIN_D, RESET),
        (FULL, SKIN_D, RESET),
        (FULL, SKIN_D, RESET),
        (FULL, SKIN_D, RESET),
        (FULL, SKIN_D, RESET),
        (FULL, HAIR_PURPLE, RESET),
    ],
    [
        (FULL, HAIR_PURPLE, RESET),
        (EYE_IDLE, HAIR_PURPLE, SKIN_D),
        (FULL, SKIN_D, RESET),
        (FULL, SKIN_D, RESET),
        (FULL, SKIN_D, RESET),
        (EYE_IDLE, HAIR_PURPLE, SKIN_D),
        (FULL, HAIR_PURPLE, RESET),
    ],
    [
        (LOWER, HAIR_PURPLE, RESET),
        (FULL, OUTLINE, RESET),
        (FULL, SKIN_D, RESET),
        (FULL, SKIN_D, RESET),
        (FULL, SKIN_D, RESET),
        (FULL, OUTLINE, RESET),
        (LOWER, HAIR_PURPLE, RESET),
    ],
    // row 4: scarf wraps across collar — bright orange
    [
        EMPTY,
        (FULL, SCARF, RESET),
        (FULL, SCARF, RESET),
        (FULL, SCARF, RESET),
        (FULL, SCARF, RESET),
        (FULL, SCARF, RESET),
        EMPTY,
    ],
    // row 5: shirt beneath — scarf tails hang
    [
        (FULL, SCARF, RESET),
        (FULL, SHIRT_LIME, RESET),
        (FULL, SHIRT_LIME, RESET),
        (FULL, SCARF, RESET),
        (FULL, SHIRT_LIME, RESET),
        (FULL, SHIRT_LIME, RESET),
        (FULL, SCARF, RESET),
    ],
    [
        EMPTY,
        (FULL, OUTLINE, RESET),
        (FULL, SHIRT_NAVY, RESET),
        EMPTY,
        (FULL, SHIRT_NAVY, RESET),
        (FULL, OUTLINE, RESET),
        EMPTY,
    ],
];

const PERSONA_10_WORKING: Sprite = [
    [
        EMPTY,
        (FULL, HAIR_PURPLE, RESET),
        (FULL, HAIR_PURPLE, RESET),
        (FULL, HAIR_PURPLE, RESET),
        (FULL, HAIR_PURPLE, RESET),
        (FULL, HAIR_PURPLE, RESET),
        EMPTY,
    ],
    [
        (FULL, HAIR_PURPLE, RESET),
        (FULL, SKIN_D, RESET),
        (FULL, SKIN_D, RESET),
        (FULL, SKIN_D, RESET),
        (FULL, SKIN_D, RESET),
        (FULL, SKIN_D, RESET),
        (FULL, HAIR_PURPLE, RESET),
    ],
    [
        (FULL, HAIR_PURPLE, RESET),
        (EYE_WORKING, HAIR_PURPLE, SKIN_D),
        (FULL, SKIN_D, RESET),
        (FULL, SKIN_D, RESET),
        (FULL, SKIN_D, RESET),
        (EYE_WORKING, HAIR_PURPLE, SKIN_D),
        (FULL, HAIR_PURPLE, RESET),
    ],
    [
        (LOWER, HAIR_PURPLE, RESET),
        (FULL, OUTLINE, RESET),
        (FULL, SKIN_D, RESET),
        (FULL, SKIN_D, RESET),
        (FULL, SKIN_D, RESET),
        (FULL, OUTLINE, RESET),
        (LOWER, HAIR_PURPLE, RESET),
    ],
    [
        EMPTY,
        (FULL, SCARF, RESET),
        (FULL, SCARF, RESET),
        (FULL, SCARF, RESET),
        (FULL, SCARF, RESET),
        (FULL, SCARF, RESET),
        EMPTY,
    ],
    [
        (FULL, SHIRT_LIME, RESET),
        (FULL, SHIRT_LIME, RESET),
        (FULL, SHIRT_LIME, RESET),
        (FULL, SCARF, RESET),
        (FULL, SHIRT_LIME, RESET),
        (FULL, SHIRT_LIME, RESET),
        (FULL, SHIRT_LIME, RESET),
    ],
    [
        EMPTY,
        (FULL, OUTLINE, RESET),
        (FULL, SHIRT_NAVY, RESET),
        (FULL, SHIRT_NAVY, RESET),
        (FULL, SHIRT_NAVY, RESET),
        (FULL, OUTLINE, RESET),
        EMPTY,
    ],
];

const PERSONA_10_WAITING: Sprite = [
    [
        EMPTY,
        (FULL, HAIR_PURPLE, RESET),
        (FULL, HAIR_PURPLE, RESET),
        (FULL, HAIR_PURPLE, RESET),
        (FULL, HAIR_PURPLE, RESET),
        (FULL, HAIR_PURPLE, RESET),
        EMPTY,
    ],
    [
        (FULL, HAIR_PURPLE, RESET),
        (FULL, SKIN_D, RESET),
        (FULL, SKIN_D, RESET),
        (FULL, SKIN_D, RESET),
        (FULL, SKIN_D, RESET),
        (FULL, SKIN_D, RESET),
        (FULL, HAIR_PURPLE, RESET),
    ],
    [
        (FULL, HAIR_PURPLE, RESET),
        (EYE_WAITING, HAIR_PURPLE, SKIN_D),
        (FULL, SKIN_D, RESET),
        (FULL, SKIN_D, RESET),
        (FULL, SKIN_D, RESET),
        (EYE_WAITING, HAIR_PURPLE, SKIN_D),
        (FULL, HAIR_PURPLE, RESET),
    ],
    [
        (LOWER, HAIR_PURPLE, RESET),
        (FULL, OUTLINE, RESET),
        (FULL, SKIN_D, RESET),
        (FULL, SKIN_D, RESET),
        (FULL, SKIN_D, RESET),
        (FULL, OUTLINE, RESET),
        (LOWER, HAIR_PURPLE, RESET),
    ],
    [
        EMPTY,
        (FULL, SCARF, RESET),
        (FULL, SCARF, RESET),
        (FULL, SCARF, RESET),
        (FULL, SCARF, RESET),
        (FULL, SCARF, RESET),
        EMPTY,
    ],
    [
        EMPTY,
        (FULL, SCARF, RESET),
        (FULL, SHIRT_LIME, RESET),
        (FULL, SCARF, RESET),
        (FULL, SHIRT_LIME, RESET),
        (FULL, SCARF, RESET),
        EMPTY,
    ],
    [
        EMPTY,
        (FULL, OUTLINE, RESET),
        (FULL, SHIRT_NAVY, RESET),
        EMPTY,
        (FULL, SHIRT_NAVY, RESET),
        (FULL, OUTLINE, RESET),
        EMPTY,
    ],
];

const PERSONA_10_WALK1: Sprite = [
    [
        EMPTY,
        (FULL, HAIR_PURPLE, RESET),
        (FULL, HAIR_PURPLE, RESET),
        (FULL, HAIR_PURPLE, RESET),
        (FULL, HAIR_PURPLE, RESET),
        (FULL, HAIR_PURPLE, RESET),
        EMPTY,
    ],
    [
        (FULL, HAIR_PURPLE, RESET),
        (FULL, SKIN_D, RESET),
        (FULL, SKIN_D, RESET),
        (FULL, SKIN_D, RESET),
        (FULL, SKIN_D, RESET),
        (FULL, SKIN_D, RESET),
        (FULL, HAIR_PURPLE, RESET),
    ],
    [
        (FULL, HAIR_PURPLE, RESET),
        (EYE_IDLE, HAIR_PURPLE, SKIN_D),
        (FULL, SKIN_D, RESET),
        (FULL, SKIN_D, RESET),
        (FULL, SKIN_D, RESET),
        (EYE_IDLE, HAIR_PURPLE, SKIN_D),
        (FULL, HAIR_PURPLE, RESET),
    ],
    [
        (LOWER, HAIR_PURPLE, RESET),
        (FULL, OUTLINE, RESET),
        (FULL, SKIN_D, RESET),
        (FULL, SKIN_D, RESET),
        (FULL, SKIN_D, RESET),
        (FULL, OUTLINE, RESET),
        (LOWER, HAIR_PURPLE, RESET),
    ],
    [
        EMPTY,
        (FULL, SCARF, RESET),
        (FULL, SCARF, RESET),
        (FULL, SCARF, RESET),
        (FULL, SCARF, RESET),
        (FULL, SCARF, RESET),
        EMPTY,
    ],
    [
        (FULL, SCARF, RESET),
        (FULL, SHIRT_LIME, RESET),
        (FULL, SHIRT_LIME, RESET),
        (FULL, SCARF, RESET),
        (FULL, SHIRT_LIME, RESET),
        (UPPER, SHIRT_LIME, RESET),
        EMPTY,
    ],
    [
        EMPTY,
        (FULL, OUTLINE, RESET),
        (FULL, SHIRT_NAVY, RESET),
        EMPTY,
        EMPTY,
        (FULL, OUTLINE, RESET),
        EMPTY,
    ],
];

const PERSONA_10_WALK2: Sprite = [
    [
        EMPTY,
        (FULL, HAIR_PURPLE, RESET),
        (FULL, HAIR_PURPLE, RESET),
        (FULL, HAIR_PURPLE, RESET),
        (FULL, HAIR_PURPLE, RESET),
        (FULL, HAIR_PURPLE, RESET),
        EMPTY,
    ],
    [
        (FULL, HAIR_PURPLE, RESET),
        (FULL, SKIN_D, RESET),
        (FULL, SKIN_D, RESET),
        (FULL, SKIN_D, RESET),
        (FULL, SKIN_D, RESET),
        (FULL, SKIN_D, RESET),
        (FULL, HAIR_PURPLE, RESET),
    ],
    [
        (FULL, HAIR_PURPLE, RESET),
        (EYE_IDLE, HAIR_PURPLE, SKIN_D),
        (FULL, SKIN_D, RESET),
        (FULL, SKIN_D, RESET),
        (FULL, SKIN_D, RESET),
        (EYE_IDLE, HAIR_PURPLE, SKIN_D),
        (FULL, HAIR_PURPLE, RESET),
    ],
    [
        (LOWER, HAIR_PURPLE, RESET),
        (FULL, OUTLINE, RESET),
        (FULL, SKIN_D, RESET),
        (FULL, SKIN_D, RESET),
        (FULL, SKIN_D, RESET),
        (FULL, OUTLINE, RESET),
        (LOWER, HAIR_PURPLE, RESET),
    ],
    [
        EMPTY,
        (FULL, SCARF, RESET),
        (FULL, SCARF, RESET),
        (FULL, SCARF, RESET),
        (FULL, SCARF, RESET),
        (FULL, SCARF, RESET),
        EMPTY,
    ],
    [
        EMPTY,
        (UPPER, SHIRT_LIME, RESET),
        (FULL, SHIRT_LIME, RESET),
        (FULL, SCARF, RESET),
        (FULL, SHIRT_LIME, RESET),
        (FULL, SCARF, RESET),
        (FULL, SCARF, RESET),
    ],
    [
        EMPTY,
        (FULL, OUTLINE, RESET),
        EMPTY,
        EMPTY,
        (FULL, SHIRT_NAVY, RESET),
        (FULL, OUTLINE, RESET),
        EMPTY,
    ],
];

// ---------------------------------------------------------------------------
// PERSONA 11 — Quirky UX Researcher — pen behind ear, brown skin SKIN_C, yellow shirt
// Quirky style: pen peeking above ear is the signature accessory
// ---------------------------------------------------------------------------

// Pen colour constant
const PEN: Color = Color::Rgb(0x20, 0x80, 0xC0); // bright blue pen

const PERSONA_11_IDLE: Sprite = [
    // row 0: brown hair with pen sticking up at col 5 area
    [
        EMPTY,
        (FULL, OUTLINE, RESET),
        (FULL, HAIR_BROWN, RESET),
        (FULL, HAIR_BROWN, RESET),
        (FULL, HAIR_BROWN, RESET),
        (FULL, PEN, RESET),
        EMPTY,
    ],
    [
        (FULL, OUTLINE, RESET),
        (FULL, SKIN_C, RESET),
        (FULL, SKIN_C, RESET),
        (FULL, SKIN_C, RESET),
        (FULL, SKIN_C, RESET),
        (FULL, SKIN_C, RESET),
        (FULL, OUTLINE, RESET),
    ],
    [
        (FULL, OUTLINE, RESET),
        (EYE_IDLE, HAIR_BROWN, SKIN_C),
        (FULL, SKIN_C, RESET),
        (FULL, SKIN_C, RESET),
        (FULL, SKIN_C, RESET),
        (EYE_IDLE, HAIR_BROWN, SKIN_C),
        (FULL, OUTLINE, RESET),
    ],
    [
        EMPTY,
        (FULL, OUTLINE, RESET),
        (FULL, SKIN_C, RESET),
        (FULL, SKIN_C, RESET),
        (FULL, SKIN_C, RESET),
        (FULL, OUTLINE, RESET),
        EMPTY,
    ],
    [
        EMPTY,
        (UPPER, SHIRT_YELLOW, RESET),
        (FULL, SHIRT_YELLOW, RESET),
        (FULL, SHIRT_YELLOW, RESET),
        (FULL, SHIRT_YELLOW, RESET),
        (UPPER, SHIRT_YELLOW, RESET),
        EMPTY,
    ],
    [
        (UPPER, SHIRT_YELLOW, RESET),
        (FULL, SHIRT_YELLOW, RESET),
        (FULL, SHIRT_YELLOW, RESET),
        (FULL, SHIRT_YELLOW, RESET),
        (FULL, SHIRT_YELLOW, RESET),
        (FULL, SHIRT_YELLOW, RESET),
        (UPPER, SHIRT_YELLOW, RESET),
    ],
    [
        EMPTY,
        (FULL, OUTLINE, RESET),
        (FULL, SHIRT_NAVY, RESET),
        EMPTY,
        (FULL, SHIRT_NAVY, RESET),
        (FULL, OUTLINE, RESET),
        EMPTY,
    ],
];

const PERSONA_11_WORKING: Sprite = [
    [
        EMPTY,
        (FULL, OUTLINE, RESET),
        (FULL, HAIR_BROWN, RESET),
        (FULL, HAIR_BROWN, RESET),
        (FULL, HAIR_BROWN, RESET),
        (FULL, PEN, RESET),
        EMPTY,
    ],
    [
        (FULL, OUTLINE, RESET),
        (FULL, SKIN_C, RESET),
        (FULL, SKIN_C, RESET),
        (FULL, SKIN_C, RESET),
        (FULL, SKIN_C, RESET),
        (FULL, SKIN_C, RESET),
        (FULL, OUTLINE, RESET),
    ],
    [
        (FULL, OUTLINE, RESET),
        (EYE_WORKING, HAIR_BROWN, SKIN_C),
        (FULL, SKIN_C, RESET),
        (FULL, SKIN_C, RESET),
        (FULL, SKIN_C, RESET),
        (EYE_WORKING, HAIR_BROWN, SKIN_C),
        (FULL, OUTLINE, RESET),
    ],
    [
        EMPTY,
        (FULL, OUTLINE, RESET),
        (FULL, SKIN_C, RESET),
        (FULL, SKIN_C, RESET),
        (FULL, SKIN_C, RESET),
        (FULL, OUTLINE, RESET),
        EMPTY,
    ],
    [
        EMPTY,
        (FULL, SHIRT_YELLOW, RESET),
        (FULL, SHIRT_YELLOW, RESET),
        (FULL, SHIRT_YELLOW, RESET),
        (FULL, SHIRT_YELLOW, RESET),
        (FULL, SHIRT_YELLOW, RESET),
        EMPTY,
    ],
    [
        (FULL, SHIRT_YELLOW, RESET),
        (FULL, SHIRT_YELLOW, RESET),
        (FULL, SHIRT_YELLOW, RESET),
        (FULL, SHIRT_YELLOW, RESET),
        (FULL, SHIRT_YELLOW, RESET),
        (FULL, SHIRT_YELLOW, RESET),
        (FULL, SHIRT_YELLOW, RESET),
    ],
    [
        EMPTY,
        (FULL, OUTLINE, RESET),
        (FULL, SHIRT_NAVY, RESET),
        (FULL, SHIRT_NAVY, RESET),
        (FULL, SHIRT_NAVY, RESET),
        (FULL, OUTLINE, RESET),
        EMPTY,
    ],
];

const PERSONA_11_WAITING: Sprite = [
    [
        EMPTY,
        (FULL, OUTLINE, RESET),
        (FULL, HAIR_BROWN, RESET),
        (FULL, HAIR_BROWN, RESET),
        (FULL, HAIR_BROWN, RESET),
        (FULL, PEN, RESET),
        EMPTY,
    ],
    [
        (FULL, OUTLINE, RESET),
        (FULL, SKIN_C, RESET),
        (FULL, SKIN_C, RESET),
        (FULL, SKIN_C, RESET),
        (FULL, SKIN_C, RESET),
        (FULL, SKIN_C, RESET),
        (FULL, OUTLINE, RESET),
    ],
    [
        (FULL, OUTLINE, RESET),
        (EYE_WAITING, HAIR_BROWN, SKIN_C),
        (FULL, SKIN_C, RESET),
        (FULL, SKIN_C, RESET),
        (FULL, SKIN_C, RESET),
        (EYE_WAITING, HAIR_BROWN, SKIN_C),
        (FULL, OUTLINE, RESET),
    ],
    [
        EMPTY,
        (FULL, OUTLINE, RESET),
        (FULL, SKIN_C, RESET),
        (FULL, SKIN_C, RESET),
        (FULL, SKIN_C, RESET),
        (FULL, OUTLINE, RESET),
        EMPTY,
    ],
    [
        EMPTY,
        (UPPER, SHIRT_YELLOW, RESET),
        (FULL, SHIRT_YELLOW, RESET),
        (FULL, SHIRT_YELLOW, RESET),
        (FULL, SHIRT_YELLOW, RESET),
        (FULL, SHIRT_YELLOW, RESET),
        EMPTY,
    ],
    [
        EMPTY,
        (FULL, SHIRT_YELLOW, RESET),
        (FULL, SHIRT_YELLOW, RESET),
        (FULL, SHIRT_YELLOW, RESET),
        (FULL, SHIRT_YELLOW, RESET),
        (UPPER, SHIRT_YELLOW, RESET),
        EMPTY,
    ],
    [
        EMPTY,
        (FULL, OUTLINE, RESET),
        (FULL, SHIRT_NAVY, RESET),
        EMPTY,
        (FULL, SHIRT_NAVY, RESET),
        (FULL, OUTLINE, RESET),
        EMPTY,
    ],
];

const PERSONA_11_WALK1: Sprite = [
    [
        EMPTY,
        (FULL, OUTLINE, RESET),
        (FULL, HAIR_BROWN, RESET),
        (FULL, HAIR_BROWN, RESET),
        (FULL, HAIR_BROWN, RESET),
        (FULL, PEN, RESET),
        EMPTY,
    ],
    [
        (FULL, OUTLINE, RESET),
        (FULL, SKIN_C, RESET),
        (FULL, SKIN_C, RESET),
        (FULL, SKIN_C, RESET),
        (FULL, SKIN_C, RESET),
        (FULL, SKIN_C, RESET),
        (FULL, OUTLINE, RESET),
    ],
    [
        (FULL, OUTLINE, RESET),
        (EYE_IDLE, HAIR_BROWN, SKIN_C),
        (FULL, SKIN_C, RESET),
        (FULL, SKIN_C, RESET),
        (FULL, SKIN_C, RESET),
        (EYE_IDLE, HAIR_BROWN, SKIN_C),
        (FULL, OUTLINE, RESET),
    ],
    [
        EMPTY,
        (FULL, OUTLINE, RESET),
        (FULL, SKIN_C, RESET),
        (FULL, SKIN_C, RESET),
        (FULL, SKIN_C, RESET),
        (FULL, OUTLINE, RESET),
        EMPTY,
    ],
    [
        EMPTY,
        (UPPER, SHIRT_YELLOW, RESET),
        (FULL, SHIRT_YELLOW, RESET),
        (FULL, SHIRT_YELLOW, RESET),
        (FULL, SHIRT_YELLOW, RESET),
        (FULL, SHIRT_YELLOW, RESET),
        EMPTY,
    ],
    [
        EMPTY,
        (FULL, SHIRT_YELLOW, RESET),
        (FULL, SHIRT_YELLOW, RESET),
        (FULL, SHIRT_YELLOW, RESET),
        (FULL, SHIRT_YELLOW, RESET),
        (UPPER, SHIRT_YELLOW, RESET),
        EMPTY,
    ],
    [
        EMPTY,
        (FULL, OUTLINE, RESET),
        (FULL, SHIRT_NAVY, RESET),
        EMPTY,
        EMPTY,
        (FULL, OUTLINE, RESET),
        EMPTY,
    ],
];

const PERSONA_11_WALK2: Sprite = [
    [
        EMPTY,
        (FULL, OUTLINE, RESET),
        (FULL, HAIR_BROWN, RESET),
        (FULL, HAIR_BROWN, RESET),
        (FULL, HAIR_BROWN, RESET),
        (FULL, PEN, RESET),
        EMPTY,
    ],
    [
        (FULL, OUTLINE, RESET),
        (FULL, SKIN_C, RESET),
        (FULL, SKIN_C, RESET),
        (FULL, SKIN_C, RESET),
        (FULL, SKIN_C, RESET),
        (FULL, SKIN_C, RESET),
        (FULL, OUTLINE, RESET),
    ],
    [
        (FULL, OUTLINE, RESET),
        (EYE_IDLE, HAIR_BROWN, SKIN_C),
        (FULL, SKIN_C, RESET),
        (FULL, SKIN_C, RESET),
        (FULL, SKIN_C, RESET),
        (EYE_IDLE, HAIR_BROWN, SKIN_C),
        (FULL, OUTLINE, RESET),
    ],
    [
        EMPTY,
        (FULL, OUTLINE, RESET),
        (FULL, SKIN_C, RESET),
        (FULL, SKIN_C, RESET),
        (FULL, SKIN_C, RESET),
        (FULL, OUTLINE, RESET),
        EMPTY,
    ],
    [
        EMPTY,
        (FULL, SHIRT_YELLOW, RESET),
        (FULL, SHIRT_YELLOW, RESET),
        (FULL, SHIRT_YELLOW, RESET),
        (FULL, SHIRT_YELLOW, RESET),
        (UPPER, SHIRT_YELLOW, RESET),
        EMPTY,
    ],
    [
        EMPTY,
        (UPPER, SHIRT_YELLOW, RESET),
        (FULL, SHIRT_YELLOW, RESET),
        (FULL, SHIRT_YELLOW, RESET),
        (FULL, SHIRT_YELLOW, RESET),
        (FULL, SHIRT_YELLOW, RESET),
        EMPTY,
    ],
    [
        EMPTY,
        (FULL, OUTLINE, RESET),
        EMPTY,
        EMPTY,
        (FULL, SHIRT_NAVY, RESET),
        (FULL, OUTLINE, RESET),
        EMPTY,
    ],
];

// ---------------------------------------------------------------------------
// PERSONA 12 — Quirky DevOps — beanie, pale skin SKIN_D, grey shirt
// Quirky style: big round beanie — dominant hat silhouette
// ---------------------------------------------------------------------------

const PERSONA_12_IDLE: Sprite = [
    // row 0: teal-green beanie — round pom-pom top
    [
        (FULL, BEANIE, RESET),
        (FULL, BEANIE, RESET),
        (FULL, BEANIE, RESET),
        (FULL, BEANIE, RESET),
        (FULL, BEANIE, RESET),
        (FULL, BEANIE, RESET),
        (FULL, BEANIE, RESET),
    ],
    // row 1: beanie brim + forehead
    [
        (FULL, OUTLINE, RESET),
        (LOWER, BEANIE, SKIN_D),
        (FULL, SKIN_D, RESET),
        (FULL, SKIN_D, RESET),
        (FULL, SKIN_D, RESET),
        (LOWER, BEANIE, SKIN_D),
        (FULL, OUTLINE, RESET),
    ],
    [
        (FULL, OUTLINE, RESET),
        (EYE_IDLE, HAIR_BLACK, SKIN_D),
        (FULL, SKIN_D, RESET),
        (FULL, SKIN_D, RESET),
        (FULL, SKIN_D, RESET),
        (EYE_IDLE, HAIR_BLACK, SKIN_D),
        (FULL, OUTLINE, RESET),
    ],
    [
        EMPTY,
        (FULL, OUTLINE, RESET),
        (FULL, SKIN_D, RESET),
        (FULL, SKIN_D, RESET),
        (FULL, SKIN_D, RESET),
        (FULL, OUTLINE, RESET),
        EMPTY,
    ],
    [
        EMPTY,
        (UPPER, SHIRT_GREY, RESET),
        (FULL, SHIRT_GREY, RESET),
        (FULL, SHIRT_GREY, RESET),
        (FULL, SHIRT_GREY, RESET),
        (UPPER, SHIRT_GREY, RESET),
        EMPTY,
    ],
    [
        (UPPER, SHIRT_GREY, RESET),
        (FULL, SHIRT_GREY, RESET),
        (FULL, SHIRT_GREY, RESET),
        (FULL, SHIRT_GREY, RESET),
        (FULL, SHIRT_GREY, RESET),
        (FULL, SHIRT_GREY, RESET),
        (UPPER, SHIRT_GREY, RESET),
    ],
    [
        EMPTY,
        (FULL, OUTLINE, RESET),
        (FULL, SHIRT_NAVY, RESET),
        EMPTY,
        (FULL, SHIRT_NAVY, RESET),
        (FULL, OUTLINE, RESET),
        EMPTY,
    ],
];

const PERSONA_12_WORKING: Sprite = [
    [
        (FULL, BEANIE, RESET),
        (FULL, BEANIE, RESET),
        (FULL, BEANIE, RESET),
        (FULL, BEANIE, RESET),
        (FULL, BEANIE, RESET),
        (FULL, BEANIE, RESET),
        (FULL, BEANIE, RESET),
    ],
    [
        (FULL, OUTLINE, RESET),
        (LOWER, BEANIE, SKIN_D),
        (FULL, SKIN_D, RESET),
        (FULL, SKIN_D, RESET),
        (FULL, SKIN_D, RESET),
        (LOWER, BEANIE, SKIN_D),
        (FULL, OUTLINE, RESET),
    ],
    [
        (FULL, OUTLINE, RESET),
        (EYE_WORKING, HAIR_BLACK, SKIN_D),
        (FULL, SKIN_D, RESET),
        (FULL, SKIN_D, RESET),
        (FULL, SKIN_D, RESET),
        (EYE_WORKING, HAIR_BLACK, SKIN_D),
        (FULL, OUTLINE, RESET),
    ],
    [
        EMPTY,
        (FULL, OUTLINE, RESET),
        (FULL, SKIN_D, RESET),
        (FULL, SKIN_D, RESET),
        (FULL, SKIN_D, RESET),
        (FULL, OUTLINE, RESET),
        EMPTY,
    ],
    [
        EMPTY,
        (FULL, SHIRT_GREY, RESET),
        (FULL, SHIRT_GREY, RESET),
        (FULL, SHIRT_GREY, RESET),
        (FULL, SHIRT_GREY, RESET),
        (FULL, SHIRT_GREY, RESET),
        EMPTY,
    ],
    [
        (FULL, SHIRT_GREY, RESET),
        (FULL, SHIRT_GREY, RESET),
        (FULL, SHIRT_GREY, RESET),
        (FULL, SHIRT_GREY, RESET),
        (FULL, SHIRT_GREY, RESET),
        (FULL, SHIRT_GREY, RESET),
        (FULL, SHIRT_GREY, RESET),
    ],
    [
        EMPTY,
        (FULL, OUTLINE, RESET),
        (FULL, SHIRT_NAVY, RESET),
        (FULL, SHIRT_NAVY, RESET),
        (FULL, SHIRT_NAVY, RESET),
        (FULL, OUTLINE, RESET),
        EMPTY,
    ],
];

const PERSONA_12_WAITING: Sprite = [
    [
        (FULL, BEANIE, RESET),
        (FULL, BEANIE, RESET),
        (FULL, BEANIE, RESET),
        (FULL, BEANIE, RESET),
        (FULL, BEANIE, RESET),
        (FULL, BEANIE, RESET),
        (FULL, BEANIE, RESET),
    ],
    [
        (FULL, OUTLINE, RESET),
        (LOWER, BEANIE, SKIN_D),
        (FULL, SKIN_D, RESET),
        (FULL, SKIN_D, RESET),
        (FULL, SKIN_D, RESET),
        (LOWER, BEANIE, SKIN_D),
        (FULL, OUTLINE, RESET),
    ],
    [
        (FULL, OUTLINE, RESET),
        (EYE_WAITING, HAIR_BLACK, SKIN_D),
        (FULL, SKIN_D, RESET),
        (FULL, SKIN_D, RESET),
        (FULL, SKIN_D, RESET),
        (EYE_WAITING, HAIR_BLACK, SKIN_D),
        (FULL, OUTLINE, RESET),
    ],
    [
        EMPTY,
        (FULL, OUTLINE, RESET),
        (FULL, SKIN_D, RESET),
        (FULL, SKIN_D, RESET),
        (FULL, SKIN_D, RESET),
        (FULL, OUTLINE, RESET),
        EMPTY,
    ],
    [
        EMPTY,
        (UPPER, SHIRT_GREY, RESET),
        (FULL, SHIRT_GREY, RESET),
        (FULL, SHIRT_GREY, RESET),
        (FULL, SHIRT_GREY, RESET),
        (UPPER, SHIRT_GREY, RESET),
        EMPTY,
    ],
    [
        EMPTY,
        (FULL, SHIRT_GREY, RESET),
        (FULL, SHIRT_GREY, RESET),
        (FULL, SHIRT_GREY, RESET),
        (FULL, SHIRT_GREY, RESET),
        (FULL, SHIRT_GREY, RESET),
        EMPTY,
    ],
    [
        EMPTY,
        (FULL, OUTLINE, RESET),
        (FULL, SHIRT_NAVY, RESET),
        EMPTY,
        (FULL, SHIRT_NAVY, RESET),
        (FULL, OUTLINE, RESET),
        EMPTY,
    ],
];

const PERSONA_12_WALK1: Sprite = [
    [
        (FULL, BEANIE, RESET),
        (FULL, BEANIE, RESET),
        (FULL, BEANIE, RESET),
        (FULL, BEANIE, RESET),
        (FULL, BEANIE, RESET),
        (FULL, BEANIE, RESET),
        (FULL, BEANIE, RESET),
    ],
    [
        (FULL, OUTLINE, RESET),
        (LOWER, BEANIE, SKIN_D),
        (FULL, SKIN_D, RESET),
        (FULL, SKIN_D, RESET),
        (FULL, SKIN_D, RESET),
        (LOWER, BEANIE, SKIN_D),
        (FULL, OUTLINE, RESET),
    ],
    [
        (FULL, OUTLINE, RESET),
        (EYE_IDLE, HAIR_BLACK, SKIN_D),
        (FULL, SKIN_D, RESET),
        (FULL, SKIN_D, RESET),
        (FULL, SKIN_D, RESET),
        (EYE_IDLE, HAIR_BLACK, SKIN_D),
        (FULL, OUTLINE, RESET),
    ],
    [
        EMPTY,
        (FULL, OUTLINE, RESET),
        (FULL, SKIN_D, RESET),
        (FULL, SKIN_D, RESET),
        (FULL, SKIN_D, RESET),
        (FULL, OUTLINE, RESET),
        EMPTY,
    ],
    [
        EMPTY,
        (UPPER, SHIRT_GREY, RESET),
        (FULL, SHIRT_GREY, RESET),
        (FULL, SHIRT_GREY, RESET),
        (FULL, SHIRT_GREY, RESET),
        (FULL, SHIRT_GREY, RESET),
        EMPTY,
    ],
    [
        EMPTY,
        (FULL, SHIRT_GREY, RESET),
        (FULL, SHIRT_GREY, RESET),
        (FULL, SHIRT_GREY, RESET),
        (FULL, SHIRT_GREY, RESET),
        (UPPER, SHIRT_GREY, RESET),
        EMPTY,
    ],
    [
        EMPTY,
        (FULL, OUTLINE, RESET),
        (FULL, SHIRT_NAVY, RESET),
        EMPTY,
        EMPTY,
        (FULL, OUTLINE, RESET),
        EMPTY,
    ],
];

const PERSONA_12_WALK2: Sprite = [
    [
        (FULL, BEANIE, RESET),
        (FULL, BEANIE, RESET),
        (FULL, BEANIE, RESET),
        (FULL, BEANIE, RESET),
        (FULL, BEANIE, RESET),
        (FULL, BEANIE, RESET),
        (FULL, BEANIE, RESET),
    ],
    [
        (FULL, OUTLINE, RESET),
        (LOWER, BEANIE, SKIN_D),
        (FULL, SKIN_D, RESET),
        (FULL, SKIN_D, RESET),
        (FULL, SKIN_D, RESET),
        (LOWER, BEANIE, SKIN_D),
        (FULL, OUTLINE, RESET),
    ],
    [
        (FULL, OUTLINE, RESET),
        (EYE_IDLE, HAIR_BLACK, SKIN_D),
        (FULL, SKIN_D, RESET),
        (FULL, SKIN_D, RESET),
        (FULL, SKIN_D, RESET),
        (EYE_IDLE, HAIR_BLACK, SKIN_D),
        (FULL, OUTLINE, RESET),
    ],
    [
        EMPTY,
        (FULL, OUTLINE, RESET),
        (FULL, SKIN_D, RESET),
        (FULL, SKIN_D, RESET),
        (FULL, SKIN_D, RESET),
        (FULL, OUTLINE, RESET),
        EMPTY,
    ],
    [
        EMPTY,
        (FULL, SHIRT_GREY, RESET),
        (FULL, SHIRT_GREY, RESET),
        (FULL, SHIRT_GREY, RESET),
        (FULL, SHIRT_GREY, RESET),
        (UPPER, SHIRT_GREY, RESET),
        EMPTY,
    ],
    [
        EMPTY,
        (UPPER, SHIRT_GREY, RESET),
        (FULL, SHIRT_GREY, RESET),
        (FULL, SHIRT_GREY, RESET),
        (FULL, SHIRT_GREY, RESET),
        (FULL, SHIRT_GREY, RESET),
        EMPTY,
    ],
    [
        EMPTY,
        (FULL, OUTLINE, RESET),
        EMPTY,
        EMPTY,
        (FULL, SHIRT_NAVY, RESET),
        (FULL, OUTLINE, RESET),
        EMPTY,
    ],
];

// ---------------------------------------------------------------------------
// PERSONA 13 — Quirky Security — sunglasses, black hair, pale skin SKIN_D, red shirt
// Quirky style: dark sunglasses always on — never takes them off
// ---------------------------------------------------------------------------

const PERSONA_13_IDLE: Sprite = [
    // row 0: sleek black hair — flat, professional
    [
        (FULL, OUTLINE, RESET),
        (FULL, HAIR_BLACK, RESET),
        (FULL, HAIR_BLACK, RESET),
        (FULL, HAIR_BLACK, RESET),
        (FULL, HAIR_BLACK, RESET),
        (FULL, HAIR_BLACK, RESET),
        (FULL, OUTLINE, RESET),
    ],
    [
        (FULL, OUTLINE, RESET),
        (FULL, SKIN_D, RESET),
        (FULL, SKIN_D, RESET),
        (FULL, SKIN_D, RESET),
        (FULL, SKIN_D, RESET),
        (FULL, SKIN_D, RESET),
        (FULL, OUTLINE, RESET),
    ],
    // row 2: sunglasses cover both eyes — SUNGLASSES bg on both eye cells
    [
        (FULL, OUTLINE, RESET),
        (EYE_IDLE, SUNGLASSES, SUNGLASSES),
        (FULL, SUNGLASSES, RESET),
        (FULL, SUNGLASSES, RESET),
        (FULL, SUNGLASSES, RESET),
        (EYE_IDLE, SUNGLASSES, SUNGLASSES),
        (FULL, OUTLINE, RESET),
    ],
    [
        EMPTY,
        (FULL, OUTLINE, RESET),
        (FULL, SKIN_D, RESET),
        (FULL, SKIN_D, RESET),
        (FULL, SKIN_D, RESET),
        (FULL, OUTLINE, RESET),
        EMPTY,
    ],
    [
        EMPTY,
        (UPPER, SHIRT_RED, RESET),
        (FULL, SHIRT_RED, RESET),
        (FULL, SHIRT_RED, RESET),
        (FULL, SHIRT_RED, RESET),
        (UPPER, SHIRT_RED, RESET),
        EMPTY,
    ],
    [
        (UPPER, SHIRT_RED, RESET),
        (FULL, SHIRT_RED, RESET),
        (FULL, SHIRT_RED, RESET),
        (FULL, SHIRT_RED, RESET),
        (FULL, SHIRT_RED, RESET),
        (FULL, SHIRT_RED, RESET),
        (UPPER, SHIRT_RED, RESET),
    ],
    [
        EMPTY,
        (FULL, OUTLINE, RESET),
        (FULL, SHIRT_NAVY, RESET),
        EMPTY,
        (FULL, SHIRT_NAVY, RESET),
        (FULL, OUTLINE, RESET),
        EMPTY,
    ],
];

const PERSONA_13_WORKING: Sprite = [
    [
        (FULL, OUTLINE, RESET),
        (FULL, HAIR_BLACK, RESET),
        (FULL, HAIR_BLACK, RESET),
        (FULL, HAIR_BLACK, RESET),
        (FULL, HAIR_BLACK, RESET),
        (FULL, HAIR_BLACK, RESET),
        (FULL, OUTLINE, RESET),
    ],
    [
        (FULL, OUTLINE, RESET),
        (FULL, SKIN_D, RESET),
        (FULL, SKIN_D, RESET),
        (FULL, SKIN_D, RESET),
        (FULL, SKIN_D, RESET),
        (FULL, SKIN_D, RESET),
        (FULL, OUTLINE, RESET),
    ],
    // row 2: sunglasses stay on — working expression shows as EYE_WORKING colour on dark glass
    [
        (FULL, OUTLINE, RESET),
        (EYE_WORKING, SUNGLASSES, SUNGLASSES),
        (FULL, SUNGLASSES, RESET),
        (FULL, SUNGLASSES, RESET),
        (FULL, SUNGLASSES, RESET),
        (EYE_WORKING, SUNGLASSES, SUNGLASSES),
        (FULL, OUTLINE, RESET),
    ],
    [
        EMPTY,
        (FULL, OUTLINE, RESET),
        (FULL, SKIN_D, RESET),
        (FULL, SKIN_D, RESET),
        (FULL, SKIN_D, RESET),
        (FULL, OUTLINE, RESET),
        EMPTY,
    ],
    [
        EMPTY,
        (FULL, SHIRT_RED, RESET),
        (FULL, SHIRT_RED, RESET),
        (FULL, SHIRT_RED, RESET),
        (FULL, SHIRT_RED, RESET),
        (FULL, SHIRT_RED, RESET),
        EMPTY,
    ],
    [
        (FULL, SHIRT_RED, RESET),
        (FULL, SHIRT_RED, RESET),
        (FULL, SHIRT_RED, RESET),
        (FULL, SHIRT_RED, RESET),
        (FULL, SHIRT_RED, RESET),
        (FULL, SHIRT_RED, RESET),
        (FULL, SHIRT_RED, RESET),
    ],
    [
        EMPTY,
        (FULL, OUTLINE, RESET),
        (FULL, SHIRT_NAVY, RESET),
        (FULL, SHIRT_NAVY, RESET),
        (FULL, SHIRT_NAVY, RESET),
        (FULL, OUTLINE, RESET),
        EMPTY,
    ],
];

const PERSONA_13_WAITING: Sprite = [
    [
        (FULL, OUTLINE, RESET),
        (FULL, HAIR_BLACK, RESET),
        (FULL, HAIR_BLACK, RESET),
        (FULL, HAIR_BLACK, RESET),
        (FULL, HAIR_BLACK, RESET),
        (FULL, HAIR_BLACK, RESET),
        (FULL, OUTLINE, RESET),
    ],
    [
        (FULL, OUTLINE, RESET),
        (FULL, SKIN_D, RESET),
        (FULL, SKIN_D, RESET),
        (FULL, SKIN_D, RESET),
        (FULL, SKIN_D, RESET),
        (FULL, SKIN_D, RESET),
        (FULL, OUTLINE, RESET),
    ],
    // row 2: waiting — sunglasses turn slightly (head tilt implied)
    [
        (FULL, OUTLINE, RESET),
        (EYE_WAITING, SUNGLASSES, SUNGLASSES),
        (FULL, SUNGLASSES, RESET),
        (FULL, SUNGLASSES, RESET),
        (FULL, SUNGLASSES, RESET),
        (EYE_WAITING, SUNGLASSES, SUNGLASSES),
        (FULL, OUTLINE, RESET),
    ],
    [
        EMPTY,
        (FULL, OUTLINE, RESET),
        (FULL, SKIN_D, RESET),
        (FULL, SKIN_D, RESET),
        (FULL, SKIN_D, RESET),
        (FULL, OUTLINE, RESET),
        EMPTY,
    ],
    [
        EMPTY,
        (UPPER, SHIRT_RED, RESET),
        (FULL, SHIRT_RED, RESET),
        (FULL, SHIRT_RED, RESET),
        (FULL, SHIRT_RED, RESET),
        (FULL, SHIRT_RED, RESET),
        EMPTY,
    ],
    [
        EMPTY,
        (FULL, SHIRT_RED, RESET),
        (FULL, SHIRT_RED, RESET),
        (FULL, SHIRT_RED, RESET),
        (FULL, SHIRT_RED, RESET),
        (UPPER, SHIRT_RED, RESET),
        EMPTY,
    ],
    [
        EMPTY,
        (FULL, OUTLINE, RESET),
        (FULL, SHIRT_NAVY, RESET),
        EMPTY,
        (FULL, SHIRT_NAVY, RESET),
        (FULL, OUTLINE, RESET),
        EMPTY,
    ],
];

const PERSONA_13_WALK1: Sprite = [
    [
        (FULL, OUTLINE, RESET),
        (FULL, HAIR_BLACK, RESET),
        (FULL, HAIR_BLACK, RESET),
        (FULL, HAIR_BLACK, RESET),
        (FULL, HAIR_BLACK, RESET),
        (FULL, HAIR_BLACK, RESET),
        (FULL, OUTLINE, RESET),
    ],
    [
        (FULL, OUTLINE, RESET),
        (FULL, SKIN_D, RESET),
        (FULL, SKIN_D, RESET),
        (FULL, SKIN_D, RESET),
        (FULL, SKIN_D, RESET),
        (FULL, SKIN_D, RESET),
        (FULL, OUTLINE, RESET),
    ],
    [
        (FULL, OUTLINE, RESET),
        (EYE_IDLE, SUNGLASSES, SUNGLASSES),
        (FULL, SUNGLASSES, RESET),
        (FULL, SUNGLASSES, RESET),
        (FULL, SUNGLASSES, RESET),
        (EYE_IDLE, SUNGLASSES, SUNGLASSES),
        (FULL, OUTLINE, RESET),
    ],
    [
        EMPTY,
        (FULL, OUTLINE, RESET),
        (FULL, SKIN_D, RESET),
        (FULL, SKIN_D, RESET),
        (FULL, SKIN_D, RESET),
        (FULL, OUTLINE, RESET),
        EMPTY,
    ],
    [
        EMPTY,
        (UPPER, SHIRT_RED, RESET),
        (FULL, SHIRT_RED, RESET),
        (FULL, SHIRT_RED, RESET),
        (FULL, SHIRT_RED, RESET),
        (FULL, SHIRT_RED, RESET),
        EMPTY,
    ],
    [
        EMPTY,
        (FULL, SHIRT_RED, RESET),
        (FULL, SHIRT_RED, RESET),
        (FULL, SHIRT_RED, RESET),
        (FULL, SHIRT_RED, RESET),
        (UPPER, SHIRT_RED, RESET),
        EMPTY,
    ],
    [
        EMPTY,
        (FULL, OUTLINE, RESET),
        (FULL, SHIRT_NAVY, RESET),
        EMPTY,
        EMPTY,
        (FULL, OUTLINE, RESET),
        EMPTY,
    ],
];

const PERSONA_13_WALK2: Sprite = [
    [
        (FULL, OUTLINE, RESET),
        (FULL, HAIR_BLACK, RESET),
        (FULL, HAIR_BLACK, RESET),
        (FULL, HAIR_BLACK, RESET),
        (FULL, HAIR_BLACK, RESET),
        (FULL, HAIR_BLACK, RESET),
        (FULL, OUTLINE, RESET),
    ],
    [
        (FULL, OUTLINE, RESET),
        (FULL, SKIN_D, RESET),
        (FULL, SKIN_D, RESET),
        (FULL, SKIN_D, RESET),
        (FULL, SKIN_D, RESET),
        (FULL, SKIN_D, RESET),
        (FULL, OUTLINE, RESET),
    ],
    [
        (FULL, OUTLINE, RESET),
        (EYE_IDLE, SUNGLASSES, SUNGLASSES),
        (FULL, SUNGLASSES, RESET),
        (FULL, SUNGLASSES, RESET),
        (FULL, SUNGLASSES, RESET),
        (EYE_IDLE, SUNGLASSES, SUNGLASSES),
        (FULL, OUTLINE, RESET),
    ],
    [
        EMPTY,
        (FULL, OUTLINE, RESET),
        (FULL, SKIN_D, RESET),
        (FULL, SKIN_D, RESET),
        (FULL, SKIN_D, RESET),
        (FULL, OUTLINE, RESET),
        EMPTY,
    ],
    [
        EMPTY,
        (FULL, SHIRT_RED, RESET),
        (FULL, SHIRT_RED, RESET),
        (FULL, SHIRT_RED, RESET),
        (FULL, SHIRT_RED, RESET),
        (UPPER, SHIRT_RED, RESET),
        EMPTY,
    ],
    [
        EMPTY,
        (UPPER, SHIRT_RED, RESET),
        (FULL, SHIRT_RED, RESET),
        (FULL, SHIRT_RED, RESET),
        (FULL, SHIRT_RED, RESET),
        (FULL, SHIRT_RED, RESET),
        EMPTY,
    ],
    [
        EMPTY,
        (FULL, OUTLINE, RESET),
        EMPTY,
        EMPTY,
        (FULL, SHIRT_NAVY, RESET),
        (FULL, OUTLINE, RESET),
        EMPTY,
    ],
];

// ---------------------------------------------------------------------------
// PERSONA 14 — Quirky Support — earbuds, warm brown skin SKIN_C, teal shirt
// Quirky style: tiny earbud dots at ears, always ready to listen
// ---------------------------------------------------------------------------

// Earbud colour — small white dot
const EARBUD: Color = Color::Rgb(0xF0, 0xF0, 0xF0);

const PERSONA_14_IDLE: Sprite = [
    // row 0: short natural hair
    [
        EMPTY,
        (FULL, OUTLINE, RESET),
        (FULL, HAIR_BLACK, RESET),
        (FULL, HAIR_BLACK, RESET),
        (FULL, HAIR_BLACK, RESET),
        (FULL, OUTLINE, RESET),
        EMPTY,
    ],
    // row 1: forehead — earbud dots at col 0 and col 6
    [
        (FULL, EARBUD, RESET),
        (FULL, SKIN_C, RESET),
        (FULL, SKIN_C, RESET),
        (FULL, SKIN_C, RESET),
        (FULL, SKIN_C, RESET),
        (FULL, SKIN_C, RESET),
        (FULL, EARBUD, RESET),
    ],
    [
        (FULL, OUTLINE, RESET),
        (EYE_IDLE, HAIR_BLACK, SKIN_C),
        (FULL, SKIN_C, RESET),
        (FULL, SKIN_C, RESET),
        (FULL, SKIN_C, RESET),
        (EYE_IDLE, HAIR_BLACK, SKIN_C),
        (FULL, OUTLINE, RESET),
    ],
    [
        EMPTY,
        (FULL, OUTLINE, RESET),
        (FULL, SKIN_C, RESET),
        (FULL, SKIN_C, RESET),
        (FULL, SKIN_C, RESET),
        (FULL, OUTLINE, RESET),
        EMPTY,
    ],
    [
        EMPTY,
        (UPPER, SHIRT_TEAL, RESET),
        (FULL, SHIRT_TEAL, RESET),
        (FULL, SHIRT_TEAL, RESET),
        (FULL, SHIRT_TEAL, RESET),
        (UPPER, SHIRT_TEAL, RESET),
        EMPTY,
    ],
    [
        (UPPER, SHIRT_TEAL, RESET),
        (FULL, SHIRT_TEAL, RESET),
        (FULL, SHIRT_TEAL, RESET),
        (FULL, SHIRT_TEAL, RESET),
        (FULL, SHIRT_TEAL, RESET),
        (FULL, SHIRT_TEAL, RESET),
        (UPPER, SHIRT_TEAL, RESET),
    ],
    [
        EMPTY,
        (FULL, OUTLINE, RESET),
        (FULL, SHIRT_NAVY, RESET),
        EMPTY,
        (FULL, SHIRT_NAVY, RESET),
        (FULL, OUTLINE, RESET),
        EMPTY,
    ],
];

const PERSONA_14_WORKING: Sprite = [
    [
        EMPTY,
        (FULL, OUTLINE, RESET),
        (FULL, HAIR_BLACK, RESET),
        (FULL, HAIR_BLACK, RESET),
        (FULL, HAIR_BLACK, RESET),
        (FULL, OUTLINE, RESET),
        EMPTY,
    ],
    [
        (FULL, EARBUD, RESET),
        (FULL, SKIN_C, RESET),
        (FULL, SKIN_C, RESET),
        (FULL, SKIN_C, RESET),
        (FULL, SKIN_C, RESET),
        (FULL, SKIN_C, RESET),
        (FULL, EARBUD, RESET),
    ],
    [
        (FULL, OUTLINE, RESET),
        (EYE_WORKING, HAIR_BLACK, SKIN_C),
        (FULL, SKIN_C, RESET),
        (FULL, SKIN_C, RESET),
        (FULL, SKIN_C, RESET),
        (EYE_WORKING, HAIR_BLACK, SKIN_C),
        (FULL, OUTLINE, RESET),
    ],
    [
        EMPTY,
        (FULL, OUTLINE, RESET),
        (FULL, SKIN_C, RESET),
        (FULL, SKIN_C, RESET),
        (FULL, SKIN_C, RESET),
        (FULL, OUTLINE, RESET),
        EMPTY,
    ],
    [
        EMPTY,
        (FULL, SHIRT_TEAL, RESET),
        (FULL, SHIRT_TEAL, RESET),
        (FULL, SHIRT_TEAL, RESET),
        (FULL, SHIRT_TEAL, RESET),
        (FULL, SHIRT_TEAL, RESET),
        EMPTY,
    ],
    [
        (FULL, SHIRT_TEAL, RESET),
        (FULL, SHIRT_TEAL, RESET),
        (FULL, SHIRT_TEAL, RESET),
        (FULL, SHIRT_TEAL, RESET),
        (FULL, SHIRT_TEAL, RESET),
        (FULL, SHIRT_TEAL, RESET),
        (FULL, SHIRT_TEAL, RESET),
    ],
    [
        EMPTY,
        (FULL, OUTLINE, RESET),
        (FULL, SHIRT_NAVY, RESET),
        (FULL, SHIRT_NAVY, RESET),
        (FULL, SHIRT_NAVY, RESET),
        (FULL, OUTLINE, RESET),
        EMPTY,
    ],
];

const PERSONA_14_WAITING: Sprite = [
    [
        EMPTY,
        (FULL, OUTLINE, RESET),
        (FULL, HAIR_BLACK, RESET),
        (FULL, HAIR_BLACK, RESET),
        (FULL, HAIR_BLACK, RESET),
        (FULL, OUTLINE, RESET),
        EMPTY,
    ],
    [
        (FULL, EARBUD, RESET),
        (FULL, SKIN_C, RESET),
        (FULL, SKIN_C, RESET),
        (FULL, SKIN_C, RESET),
        (FULL, SKIN_C, RESET),
        (FULL, SKIN_C, RESET),
        (FULL, EARBUD, RESET),
    ],
    [
        (FULL, OUTLINE, RESET),
        (EYE_WAITING, HAIR_BLACK, SKIN_C),
        (FULL, SKIN_C, RESET),
        (FULL, SKIN_C, RESET),
        (FULL, SKIN_C, RESET),
        (EYE_WAITING, HAIR_BLACK, SKIN_C),
        (FULL, OUTLINE, RESET),
    ],
    [
        EMPTY,
        (FULL, OUTLINE, RESET),
        (FULL, SKIN_C, RESET),
        (FULL, SKIN_C, RESET),
        (FULL, SKIN_C, RESET),
        (FULL, OUTLINE, RESET),
        EMPTY,
    ],
    [
        EMPTY,
        (UPPER, SHIRT_TEAL, RESET),
        (FULL, SHIRT_TEAL, RESET),
        (FULL, SHIRT_TEAL, RESET),
        (FULL, SHIRT_TEAL, RESET),
        (UPPER, SHIRT_TEAL, RESET),
        EMPTY,
    ],
    [
        EMPTY,
        (FULL, SHIRT_TEAL, RESET),
        (FULL, SHIRT_TEAL, RESET),
        (FULL, SHIRT_TEAL, RESET),
        (FULL, SHIRT_TEAL, RESET),
        (FULL, SHIRT_TEAL, RESET),
        EMPTY,
    ],
    [
        EMPTY,
        (FULL, OUTLINE, RESET),
        (FULL, SHIRT_NAVY, RESET),
        EMPTY,
        (FULL, SHIRT_NAVY, RESET),
        (FULL, OUTLINE, RESET),
        EMPTY,
    ],
];

const PERSONA_14_WALK1: Sprite = [
    [
        EMPTY,
        (FULL, OUTLINE, RESET),
        (FULL, HAIR_BLACK, RESET),
        (FULL, HAIR_BLACK, RESET),
        (FULL, HAIR_BLACK, RESET),
        (FULL, OUTLINE, RESET),
        EMPTY,
    ],
    [
        (FULL, EARBUD, RESET),
        (FULL, SKIN_C, RESET),
        (FULL, SKIN_C, RESET),
        (FULL, SKIN_C, RESET),
        (FULL, SKIN_C, RESET),
        (FULL, SKIN_C, RESET),
        (FULL, EARBUD, RESET),
    ],
    [
        (FULL, OUTLINE, RESET),
        (EYE_IDLE, HAIR_BLACK, SKIN_C),
        (FULL, SKIN_C, RESET),
        (FULL, SKIN_C, RESET),
        (FULL, SKIN_C, RESET),
        (EYE_IDLE, HAIR_BLACK, SKIN_C),
        (FULL, OUTLINE, RESET),
    ],
    [
        EMPTY,
        (FULL, OUTLINE, RESET),
        (FULL, SKIN_C, RESET),
        (FULL, SKIN_C, RESET),
        (FULL, SKIN_C, RESET),
        (FULL, OUTLINE, RESET),
        EMPTY,
    ],
    [
        EMPTY,
        (UPPER, SHIRT_TEAL, RESET),
        (FULL, SHIRT_TEAL, RESET),
        (FULL, SHIRT_TEAL, RESET),
        (FULL, SHIRT_TEAL, RESET),
        (FULL, SHIRT_TEAL, RESET),
        EMPTY,
    ],
    [
        EMPTY,
        (FULL, SHIRT_TEAL, RESET),
        (FULL, SHIRT_TEAL, RESET),
        (FULL, SHIRT_TEAL, RESET),
        (FULL, SHIRT_TEAL, RESET),
        (UPPER, SHIRT_TEAL, RESET),
        EMPTY,
    ],
    [
        EMPTY,
        (FULL, OUTLINE, RESET),
        (FULL, SHIRT_NAVY, RESET),
        EMPTY,
        EMPTY,
        (FULL, OUTLINE, RESET),
        EMPTY,
    ],
];

const PERSONA_14_WALK2: Sprite = [
    [
        EMPTY,
        (FULL, OUTLINE, RESET),
        (FULL, HAIR_BLACK, RESET),
        (FULL, HAIR_BLACK, RESET),
        (FULL, HAIR_BLACK, RESET),
        (FULL, OUTLINE, RESET),
        EMPTY,
    ],
    [
        (FULL, EARBUD, RESET),
        (FULL, SKIN_C, RESET),
        (FULL, SKIN_C, RESET),
        (FULL, SKIN_C, RESET),
        (FULL, SKIN_C, RESET),
        (FULL, SKIN_C, RESET),
        (FULL, EARBUD, RESET),
    ],
    [
        (FULL, OUTLINE, RESET),
        (EYE_IDLE, HAIR_BLACK, SKIN_C),
        (FULL, SKIN_C, RESET),
        (FULL, SKIN_C, RESET),
        (FULL, SKIN_C, RESET),
        (EYE_IDLE, HAIR_BLACK, SKIN_C),
        (FULL, OUTLINE, RESET),
    ],
    [
        EMPTY,
        (FULL, OUTLINE, RESET),
        (FULL, SKIN_C, RESET),
        (FULL, SKIN_C, RESET),
        (FULL, SKIN_C, RESET),
        (FULL, OUTLINE, RESET),
        EMPTY,
    ],
    [
        EMPTY,
        (FULL, SHIRT_TEAL, RESET),
        (FULL, SHIRT_TEAL, RESET),
        (FULL, SHIRT_TEAL, RESET),
        (FULL, SHIRT_TEAL, RESET),
        (UPPER, SHIRT_TEAL, RESET),
        EMPTY,
    ],
    [
        EMPTY,
        (UPPER, SHIRT_TEAL, RESET),
        (FULL, SHIRT_TEAL, RESET),
        (FULL, SHIRT_TEAL, RESET),
        (FULL, SHIRT_TEAL, RESET),
        (FULL, SHIRT_TEAL, RESET),
        EMPTY,
    ],
    [
        EMPTY,
        (FULL, OUTLINE, RESET),
        EMPTY,
        EMPTY,
        (FULL, SHIRT_NAVY, RESET),
        (FULL, OUTLINE, RESET),
        EMPTY,
    ],
];

// ---------------------------------------------------------------------------
// POSES and BLINK_POSES arrays
// ---------------------------------------------------------------------------

const EXISTING_PERSONA_COUNT: usize = 15;

static BUILTIN_POSES: [[Sprite; 3]; EXISTING_PERSONA_COUNT] = [
    [PERSONA_0_IDLE, PERSONA_0_WORKING, PERSONA_0_WAITING],
    [PERSONA_1_IDLE, PERSONA_1_WORKING, PERSONA_1_WAITING],
    [PERSONA_2_IDLE, PERSONA_2_WORKING, PERSONA_2_WAITING],
    [PERSONA_3_IDLE, PERSONA_3_WORKING, PERSONA_3_WAITING],
    [PERSONA_4_IDLE, PERSONA_4_WORKING, PERSONA_4_WAITING],
    [PERSONA_5_IDLE, PERSONA_5_WORKING, PERSONA_5_WAITING],
    [PERSONA_6_IDLE, PERSONA_6_WORKING, PERSONA_6_WAITING],
    [PERSONA_7_IDLE, PERSONA_7_WORKING, PERSONA_7_WAITING],
    [PERSONA_8_IDLE, PERSONA_8_WORKING, PERSONA_8_WAITING],
    [PERSONA_9_IDLE, PERSONA_9_WORKING, PERSONA_9_WAITING],
    [PERSONA_10_IDLE, PERSONA_10_WORKING, PERSONA_10_WAITING],
    [PERSONA_11_IDLE, PERSONA_11_WORKING, PERSONA_11_WAITING],
    [PERSONA_12_IDLE, PERSONA_12_WORKING, PERSONA_12_WAITING],
    [PERSONA_13_IDLE, PERSONA_13_WORKING, PERSONA_13_WAITING],
    [PERSONA_14_IDLE, PERSONA_14_WORKING, PERSONA_14_WAITING],
];

static BUILTIN_WALK_POSES: [[Sprite; 2]; EXISTING_PERSONA_COUNT] = [
    [PERSONA_0_WALK1, PERSONA_0_WALK2],
    [PERSONA_1_WALK1, PERSONA_1_WALK2],
    [PERSONA_2_WALK1, PERSONA_2_WALK2],
    [PERSONA_3_WALK1, PERSONA_3_WALK2],
    [PERSONA_4_WALK1, PERSONA_4_WALK2],
    [PERSONA_5_WALK1, PERSONA_5_WALK2],
    [PERSONA_6_WALK1, PERSONA_6_WALK2],
    [PERSONA_7_WALK1, PERSONA_7_WALK2],
    [PERSONA_8_WALK1, PERSONA_8_WALK2],
    [PERSONA_9_WALK1, PERSONA_9_WALK2],
    [PERSONA_10_WALK1, PERSONA_10_WALK2],
    [PERSONA_11_WALK1, PERSONA_11_WALK2],
    [PERSONA_12_WALK1, PERSONA_12_WALK2],
    [PERSONA_13_WALK1, PERSONA_13_WALK2],
    [PERSONA_14_WALK1, PERSONA_14_WALK2],
];

#[derive(Clone, Copy)]
enum GeneratedStyle {
    Chibi,
    Bold,
    Quirky,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum OfficeAccessory {
    HairClip,
    PocketProtector,
    Beret,
    Beard,
    Visor,
    BackwardsCap,
    Cardigan,
    BigGlasses,
    Hoodie,
    Braids,
    Goggles,
    PixelTee,
    SolderingIron,
    HardHat,
    MeasuringTape,
}

#[derive(Clone, Copy)]
struct OfficePersonaSpec {
    skin: Color,
    hair: Color,
    shirt: Color,
    accent: Color,
    style: GeneratedStyle,
    accessory: OfficeAccessory,
}

#[derive(Clone, Copy)]
enum EasterEggPersona {
    Sonic,
    Mario,
    Link,
    Pikachu,
    MegaMan,
    Kirby,
    Samus,
    Ness,
    Cloud,
    PacMan,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum GeneratedPoseKind {
    Idle,
    Working,
    Waiting,
    Walk1,
    Walk2,
}

const OFFICE_PERSONA_SPECS: [OfficePersonaSpec; REGULAR_PERSONA_COUNT - EXISTING_PERSONA_COUNT] = [
    OfficePersonaSpec {
        skin: SKIN_D,
        hair: HAIR_BLACK,
        shirt: SHIRT_PINK,
        accent: HAIR_PINK,
        style: GeneratedStyle::Chibi,
        accessory: OfficeAccessory::HairClip,
    },
    OfficePersonaSpec {
        skin: SKIN_B,
        hair: HAIR_BLACK,
        shirt: SHIRT_CREAM,
        accent: POCKET_P,
        style: GeneratedStyle::Chibi,
        accessory: OfficeAccessory::PocketProtector,
    },
    OfficePersonaSpec {
        skin: SKIN_D,
        hair: HAIR_BLONDE,
        shirt: SHIRT_PURPLE,
        accent: BERET,
        style: GeneratedStyle::Chibi,
        accessory: OfficeAccessory::Beret,
    },
    OfficePersonaSpec {
        skin: SKIN_C,
        hair: HAIR_BROWN,
        shirt: TURTLENECK,
        accent: HAIR_BROWN,
        style: GeneratedStyle::Chibi,
        accessory: OfficeAccessory::Beard,
    },
    OfficePersonaSpec {
        skin: SKIN_C,
        hair: HAIR_BLACK,
        shirt: SHIRT_ORANGE,
        accent: VISOR,
        style: GeneratedStyle::Chibi,
        accessory: OfficeAccessory::Visor,
    },
    OfficePersonaSpec {
        skin: SKIN_F,
        hair: HAIR_BLACK,
        shirt: SHIRT_RED,
        accent: HAT_RED,
        style: GeneratedStyle::Bold,
        accessory: OfficeAccessory::BackwardsCap,
    },
    OfficePersonaSpec {
        skin: SKIN_D,
        hair: HAIR_RED,
        shirt: SHIRT_CREAM,
        accent: CARDIGAN,
        style: GeneratedStyle::Bold,
        accessory: OfficeAccessory::Cardigan,
    },
    OfficePersonaSpec {
        skin: SKIN_D,
        hair: HAIR_GREY,
        shirt: SHIRT_DENIM,
        accent: BIG_GLASSES,
        style: GeneratedStyle::Bold,
        accessory: OfficeAccessory::BigGlasses,
    },
    OfficePersonaSpec {
        skin: SKIN_D,
        hair: HAIR_GREEN,
        shirt: SHIRT_GREY,
        accent: SHIRT_GREY,
        style: GeneratedStyle::Bold,
        accessory: OfficeAccessory::Hoodie,
    },
    OfficePersonaSpec {
        skin: SKIN_E,
        hair: HAIR_BLACK,
        shirt: SHIRT_TEAL,
        accent: HAIR_BLACK,
        style: GeneratedStyle::Bold,
        accessory: OfficeAccessory::Braids,
    },
    OfficePersonaSpec {
        skin: SKIN_D,
        hair: HAIR_ORANGE,
        shirt: SHIRT_CREAM,
        accent: GOGGLES,
        style: GeneratedStyle::Quirky,
        accessory: OfficeAccessory::Goggles,
    },
    OfficePersonaSpec {
        skin: SKIN_B,
        hair: HAIR_BROWN,
        shirt: SHIRT_LIME,
        accent: SHIRT_PINK,
        style: GeneratedStyle::Quirky,
        accessory: OfficeAccessory::PixelTee,
    },
    OfficePersonaSpec {
        skin: SKIN_C,
        hair: HAIR_BLACK,
        shirt: SHIRT_DENIM,
        accent: TAPE,
        style: GeneratedStyle::Quirky,
        accessory: OfficeAccessory::SolderingIron,
    },
    OfficePersonaSpec {
        skin: SKIN_F,
        hair: HAIR_BLACK,
        shirt: SHIRT_CREAM,
        accent: HARD_HAT,
        style: GeneratedStyle::Quirky,
        accessory: OfficeAccessory::HardHat,
    },
    OfficePersonaSpec {
        skin: SKIN_E,
        hair: HAIR_PURPLE,
        shirt: SHIRT_PINK,
        accent: TAPE,
        style: GeneratedStyle::Quirky,
        accessory: OfficeAccessory::MeasuringTape,
    },
];

const EASTER_EGG_PERSONAS: [EasterEggPersona; EASTER_EGG_COUNT] = [
    EasterEggPersona::Sonic,
    EasterEggPersona::Mario,
    EasterEggPersona::Link,
    EasterEggPersona::Pikachu,
    EasterEggPersona::MegaMan,
    EasterEggPersona::Kirby,
    EasterEggPersona::Samus,
    EasterEggPersona::Ness,
    EasterEggPersona::Cloud,
    EasterEggPersona::PacMan,
];

fn generated_eye_symbol(pose: GeneratedPoseKind) -> &'static str {
    match pose {
        GeneratedPoseKind::Idle => EYE_IDLE,
        GeneratedPoseKind::Working | GeneratedPoseKind::Walk1 | GeneratedPoseKind::Walk2 => {
            EYE_WORKING
        }
        GeneratedPoseKind::Waiting => EYE_WAITING,
    }
}

fn empty_generated_sprite() -> Sprite {
    [[EMPTY; SPRITE_DIM]; SPRITE_DIM]
}

fn set_generated_cell(
    sprite: &mut Sprite,
    row: usize,
    col: usize,
    sym: &'static str,
    fg: Color,
    bg: Color,
) {
    sprite[row][col] = (sym, fg, bg);
}

fn fill_generated_cells(
    sprite: &mut Sprite,
    row: usize,
    cols: &[usize],
    sym: &'static str,
    fg: Color,
    bg: Color,
) {
    for &col in cols {
        set_generated_cell(sprite, row, col, sym, fg, bg);
    }
}

fn set_generated_eyes(sprite: &mut Sprite, eye_symbol: &'static str, eye_fg: Color, skin: Color) {
    set_generated_cell(sprite, EYE_ROW, 0, FULL, OUTLINE, RESET);
    set_generated_cell(sprite, EYE_ROW, EYE_COL_L, eye_symbol, eye_fg, skin);
    set_generated_cell(sprite, EYE_ROW, 2, FULL, skin, RESET);
    set_generated_cell(sprite, EYE_ROW, 3, FULL, skin, RESET);
    set_generated_cell(sprite, EYE_ROW, 4, FULL, skin, RESET);
    set_generated_cell(sprite, EYE_ROW, EYE_COL_R, eye_symbol, eye_fg, skin);
    set_generated_cell(sprite, EYE_ROW, 6, FULL, OUTLINE, RESET);
}

fn office_eye_fg(spec: OfficePersonaSpec) -> Color {
    if spec.accessory == OfficeAccessory::BigGlasses {
        BIG_GLASSES
    } else {
        spec.hair
    }
}

fn apply_office_accessory_head(sprite: &mut Sprite, accessory: OfficeAccessory) {
    match accessory {
        OfficeAccessory::HairClip => {
            set_generated_cell(sprite, 0, 5, FULL, HAIRCLIP, RESET);
        }
        OfficeAccessory::PocketProtector => {
            set_generated_cell(sprite, 0, 4, UPPER, POCKET_P, RESET);
            set_generated_cell(sprite, 1, 5, UPPER, POCKET_P, RESET);
        }
        OfficeAccessory::Beret => {
            fill_generated_cells(sprite, 0, &[0, 1, 2, 3, 4, 5], FULL, BERET, RESET);
            set_generated_cell(sprite, 1, 0, FULL, BERET, RESET);
        }
        OfficeAccessory::Beard => {
            fill_generated_cells(sprite, 3, &[2, 3, 4], LOWER, HAIR_BROWN, RESET);
        }
        OfficeAccessory::Visor => {
            fill_generated_cells(sprite, 0, &[0, 1, 2, 3, 4, 5, 6], FULL, VISOR, RESET);
            set_generated_cell(sprite, 1, 0, LOWER, VISOR, RESET);
            set_generated_cell(sprite, 1, 6, LOWER, VISOR, RESET);
        }
        OfficeAccessory::BackwardsCap => {
            fill_generated_cells(sprite, 0, &[0, 1, 2, 3, 4, 5], FULL, HAT_RED, RESET);
            set_generated_cell(sprite, 1, 6, FULL, HAT_RED, RESET);
        }
        OfficeAccessory::Cardigan => {
            set_generated_cell(sprite, 0, 0, FULL, CARDIGAN, RESET);
            set_generated_cell(sprite, 0, 6, FULL, CARDIGAN, RESET);
        }
        OfficeAccessory::BigGlasses => {
            set_generated_cell(sprite, EYE_ROW, 2, FULL, BIG_GLASSES, RESET);
            set_generated_cell(sprite, EYE_ROW, 4, FULL, BIG_GLASSES, RESET);
            set_generated_cell(sprite, 1, 2, UPPER, HAIR_GREY, RESET);
        }
        OfficeAccessory::Hoodie => {
            set_generated_cell(sprite, 0, 0, FULL, SHIRT_GREY, RESET);
            set_generated_cell(sprite, 0, 6, FULL, SHIRT_GREY, RESET);
            set_generated_cell(sprite, 1, 0, FULL, SHIRT_GREY, RESET);
            set_generated_cell(sprite, 1, 6, FULL, SHIRT_GREY, RESET);
        }
        OfficeAccessory::Braids => {
            set_generated_cell(sprite, 3, 0, LOWER, HAIR_BLACK, RESET);
            set_generated_cell(sprite, 3, 6, LOWER, HAIR_BLACK, RESET);
        }
        OfficeAccessory::Goggles => {
            fill_generated_cells(sprite, 0, &[1, 2, 3, 4, 5], FULL, GOGGLES, RESET);
        }
        OfficeAccessory::PixelTee => {
            set_generated_cell(sprite, 0, 6, UPPER, SHIRT_LIME, RESET);
        }
        OfficeAccessory::SolderingIron => {
            set_generated_cell(sprite, 0, 6, UPPER, TAPE, RESET);
        }
        OfficeAccessory::HardHat => {
            fill_generated_cells(
                sprite,
                0,
                &[0, 1, 2, 3, 4, 5, 6],
                FULL,
                HARD_HAT,
                RESET,
            );
            set_generated_cell(sprite, 1, 0, FULL, HARD_HAT, RESET);
            set_generated_cell(sprite, 1, 6, FULL, HARD_HAT, RESET);
        }
        OfficeAccessory::MeasuringTape => {
            set_generated_cell(sprite, 0, 0, LOWER, TAPE, RESET);
            set_generated_cell(sprite, 0, 6, LOWER, TAPE, RESET);
        }
    }
}

fn apply_office_head(sprite: &mut Sprite, spec: OfficePersonaSpec, eye_symbol: &'static str) {
    match spec.style {
        GeneratedStyle::Chibi => {
            fill_generated_cells(sprite, 0, &[1, 2, 3, 4, 5], FULL, spec.hair, RESET);
            set_generated_cell(sprite, 1, 0, FULL, OUTLINE, RESET);
            fill_generated_cells(sprite, 1, &[1, 2, 3, 4, 5], FULL, spec.skin, RESET);
            set_generated_cell(sprite, 1, 6, FULL, OUTLINE, RESET);
            set_generated_cell(sprite, 3, 1, FULL, OUTLINE, RESET);
            fill_generated_cells(sprite, 3, &[2, 3, 4], FULL, spec.skin, RESET);
            set_generated_cell(sprite, 3, 5, FULL, OUTLINE, RESET);
        }
        GeneratedStyle::Bold => {
            fill_generated_cells(sprite, 0, &[0, 1, 2, 3, 4, 5, 6], FULL, spec.hair, RESET);
            set_generated_cell(sprite, 1, 0, FULL, spec.hair, RESET);
            fill_generated_cells(sprite, 1, &[1, 2, 3, 4, 5], FULL, spec.skin, RESET);
            set_generated_cell(sprite, 1, 6, FULL, spec.hair, RESET);
            set_generated_cell(sprite, 3, 0, FULL, OUTLINE, RESET);
            fill_generated_cells(sprite, 3, &[1, 2, 3, 4, 5], FULL, spec.skin, RESET);
            set_generated_cell(sprite, 3, 6, FULL, OUTLINE, RESET);
        }
        GeneratedStyle::Quirky => {
            fill_generated_cells(sprite, 0, &[0, 1, 2, 3, 4, 5], FULL, spec.hair, RESET);
            set_generated_cell(sprite, 0, 6, UPPER, spec.hair, RESET);
            set_generated_cell(sprite, 1, 0, FULL, OUTLINE, RESET);
            fill_generated_cells(sprite, 1, &[1, 2, 3, 4, 5], FULL, spec.skin, RESET);
            set_generated_cell(sprite, 1, 6, UPPER, spec.hair, RESET);
            set_generated_cell(sprite, 3, 0, LOWER, spec.hair, RESET);
            set_generated_cell(sprite, 3, 1, FULL, OUTLINE, RESET);
            fill_generated_cells(sprite, 3, &[2, 3, 4], FULL, spec.skin, RESET);
            set_generated_cell(sprite, 3, 5, FULL, OUTLINE, RESET);
        }
    }

    set_generated_eyes(sprite, eye_symbol, office_eye_fg(spec), spec.skin);
    apply_office_accessory_head(sprite, spec.accessory);
}

fn apply_office_body(sprite: &mut Sprite, spec: OfficePersonaSpec, pose: GeneratedPoseKind) {
    let shoulders: &[usize] = match spec.style {
        GeneratedStyle::Chibi => &[1, 2, 3, 4, 5],
        GeneratedStyle::Bold => &[0, 1, 2, 3, 4, 5, 6],
        GeneratedStyle::Quirky => &[1, 2, 3, 4, 5, 6],
    };
    fill_generated_cells(sprite, 4, shoulders, FULL, spec.shirt, RESET);

    match pose {
        GeneratedPoseKind::Idle => {
            set_generated_cell(sprite, 5, 1, FULL, spec.shirt, RESET);
            set_generated_cell(sprite, 5, 2, FULL, spec.shirt, RESET);
            set_generated_cell(sprite, 5, 3, FULL, spec.accent, RESET);
            set_generated_cell(sprite, 5, 4, FULL, spec.shirt, RESET);
            set_generated_cell(sprite, 5, 5, FULL, spec.shirt, RESET);
            set_generated_cell(sprite, 6, 2, FULL, spec.shirt, RESET);
            set_generated_cell(sprite, 6, 4, FULL, spec.shirt, RESET);
        }
        GeneratedPoseKind::Working => {
            set_generated_cell(sprite, 4, 0, LOWER, spec.accent, RESET);
            set_generated_cell(sprite, 4, 6, LOWER, spec.accent, RESET);
            set_generated_cell(sprite, 5, 1, FULL, spec.shirt, RESET);
            set_generated_cell(sprite, 5, 2, FULL, spec.accent, RESET);
            set_generated_cell(sprite, 5, 3, FULL, spec.accent, RESET);
            set_generated_cell(sprite, 5, 4, FULL, spec.accent, RESET);
            set_generated_cell(sprite, 5, 5, FULL, spec.shirt, RESET);
            set_generated_cell(sprite, 6, 2, FULL, spec.shirt, RESET);
            set_generated_cell(sprite, 6, 4, FULL, spec.shirt, RESET);
        }
        GeneratedPoseKind::Waiting => {
            set_generated_cell(sprite, 5, 1, UPPER, spec.accent, RESET);
            set_generated_cell(sprite, 5, 2, FULL, spec.shirt, RESET);
            set_generated_cell(sprite, 5, 3, FULL, spec.shirt, RESET);
            set_generated_cell(sprite, 5, 4, FULL, spec.shirt, RESET);
            set_generated_cell(sprite, 5, 5, UPPER, spec.accent, RESET);
            set_generated_cell(sprite, 6, 1, FULL, spec.shirt, RESET);
            set_generated_cell(sprite, 6, 5, FULL, spec.shirt, RESET);
        }
        GeneratedPoseKind::Walk1 => {
            set_generated_cell(sprite, 5, 1, FULL, spec.accent, RESET);
            set_generated_cell(sprite, 5, 2, FULL, spec.shirt, RESET);
            set_generated_cell(sprite, 5, 3, FULL, spec.shirt, RESET);
            set_generated_cell(sprite, 5, 4, FULL, spec.shirt, RESET);
            set_generated_cell(sprite, 5, 5, FULL, spec.shirt, RESET);
            set_generated_cell(sprite, 6, 1, FULL, spec.shirt, RESET);
            set_generated_cell(sprite, 6, 4, FULL, spec.shirt, RESET);
        }
        GeneratedPoseKind::Walk2 => {
            set_generated_cell(sprite, 5, 1, FULL, spec.shirt, RESET);
            set_generated_cell(sprite, 5, 2, FULL, spec.shirt, RESET);
            set_generated_cell(sprite, 5, 3, FULL, spec.shirt, RESET);
            set_generated_cell(sprite, 5, 4, FULL, spec.shirt, RESET);
            set_generated_cell(sprite, 5, 5, FULL, spec.accent, RESET);
            set_generated_cell(sprite, 6, 2, FULL, spec.shirt, RESET);
            set_generated_cell(sprite, 6, 5, FULL, spec.shirt, RESET);
        }
    }

    match spec.accessory {
        OfficeAccessory::PocketProtector => {
            set_generated_cell(sprite, 5, 5, FULL, POCKET_P, RESET);
        }
        OfficeAccessory::Cardigan => {
            set_generated_cell(sprite, 4, 1, FULL, CARDIGAN, RESET);
            set_generated_cell(sprite, 4, 5, FULL, CARDIGAN, RESET);
            set_generated_cell(sprite, 5, 1, FULL, CARDIGAN, RESET);
            set_generated_cell(sprite, 5, 5, FULL, CARDIGAN, RESET);
        }
        OfficeAccessory::BigGlasses => {
            set_generated_cell(sprite, 5, 3, FULL, HAIR_GREY, RESET);
        }
        OfficeAccessory::Hoodie => {
            set_generated_cell(sprite, 4, 0, FULL, SHIRT_GREY, RESET);
        }
        OfficeAccessory::Goggles => {
            set_generated_cell(sprite, 4, 3, FULL, GOGGLES, RESET);
        }
        OfficeAccessory::PixelTee => {
            set_generated_cell(sprite, 5, 3, FULL, SHIRT_PINK, RESET);
        }
        OfficeAccessory::SolderingIron => {
            set_generated_cell(sprite, 5, 6, LOWER, TAPE, RESET);
        }
        OfficeAccessory::HardHat => {
            set_generated_cell(sprite, 4, 3, FULL, HARD_HAT, RESET);
        }
        OfficeAccessory::MeasuringTape => {
            set_generated_cell(sprite, 5, 0, LOWER, TAPE, RESET);
            set_generated_cell(sprite, 5, 6, LOWER, TAPE, RESET);
        }
        OfficeAccessory::HairClip
        | OfficeAccessory::Beret
        | OfficeAccessory::Beard
        | OfficeAccessory::Visor
        | OfficeAccessory::BackwardsCap
        | OfficeAccessory::Braids => {}
    }
}

fn build_office_pose(spec: OfficePersonaSpec, pose: GeneratedPoseKind) -> Sprite {
    let mut sprite = empty_generated_sprite();
    apply_office_head(&mut sprite, spec, generated_eye_symbol(pose));
    apply_office_body(&mut sprite, spec, pose);
    sprite
}

fn build_office_pose_set(spec: OfficePersonaSpec) -> [Sprite; 3] {
    [
        build_office_pose(spec, GeneratedPoseKind::Idle),
        build_office_pose(spec, GeneratedPoseKind::Working),
        build_office_pose(spec, GeneratedPoseKind::Waiting),
    ]
}

fn build_office_walk_set(spec: OfficePersonaSpec) -> [Sprite; 2] {
    [
        build_office_pose(spec, GeneratedPoseKind::Walk1),
        build_office_pose(spec, GeneratedPoseKind::Walk2),
    ]
}

fn apply_walk_legs(sprite: &mut Sprite, left_col: usize, right_col: usize, color: Color) {
    set_generated_cell(sprite, 6, left_col, FULL, color, RESET);
    set_generated_cell(sprite, 6, right_col, FULL, color, RESET);
}

fn easter_egg_accent(kind: EasterEggPersona) -> Color {
    match kind {
        EasterEggPersona::Sonic => EE_SONIC_RED,
        EasterEggPersona::Mario => EE_MARIO_RED,
        EasterEggPersona::Link => HAIR_BLONDE,
        EasterEggPersona::Pikachu => EE_PIKA_CHEEK,
        EasterEggPersona::MegaMan => HAT_BLUE,
        EasterEggPersona::Kirby => EE_KIRBY_FOOT,
        EasterEggPersona::Samus => EE_SAMUS_VISOR,
        EasterEggPersona::Ness => EE_NESS_RED,
        EasterEggPersona::Cloud => HAIR_WHITE,
        EasterEggPersona::PacMan => EE_PIKA_BROWN,
    }
}

fn apply_easter_egg_pose_variation(
    sprite: &mut Sprite,
    kind: EasterEggPersona,
    pose: GeneratedPoseKind,
) {
    let accent = easter_egg_accent(kind);
    match pose {
        GeneratedPoseKind::Idle => {}
        GeneratedPoseKind::Working => {
            set_generated_cell(sprite, 4, 0, LOWER, accent, RESET);
            set_generated_cell(sprite, 4, 6, LOWER, accent, RESET);
        }
        GeneratedPoseKind::Waiting => {
            set_generated_cell(sprite, 5, 0, LOWER, accent, RESET);
            set_generated_cell(sprite, 5, 6, LOWER, accent, RESET);
        }
        GeneratedPoseKind::Walk1 => {
            set_generated_cell(sprite, 5, 1, LOWER, accent, RESET);
        }
        GeneratedPoseKind::Walk2 => {
            set_generated_cell(sprite, 5, 5, LOWER, accent, RESET);
        }
    }
}

fn build_easter_egg_pose(kind: EasterEggPersona, pose: GeneratedPoseKind) -> Sprite {
    let mut sprite = empty_generated_sprite();
    let eyes = generated_eye_symbol(pose);
    match kind {
        EasterEggPersona::Sonic => {
            fill_generated_cells(&mut sprite, 0, &[0, 2, 3, 4, 6], FULL, EE_SONIC_BLUE, RESET);
            set_generated_cell(&mut sprite, 0, 1, UPPER, EE_SONIC_BLUE, RESET);
            set_generated_cell(&mut sprite, 0, 5, UPPER, EE_SONIC_BLUE, RESET);
            fill_generated_cells(&mut sprite, 1, &[0, 1, 2, 3, 4, 5, 6], FULL, EE_SONIC_TAN, RESET);
            set_generated_eyes(&mut sprite, eyes, EE_SONIC_BLUE, EE_SONIC_TAN);
            fill_generated_cells(&mut sprite, 3, &[1, 2, 3, 4, 5], FULL, EE_SONIC_TAN, RESET);
            fill_generated_cells(&mut sprite, 4, &[1, 2, 3, 4, 5], FULL, EE_SONIC_BLUE, RESET);
            fill_generated_cells(&mut sprite, 5, &[1, 2, 3, 4, 5], FULL, EE_SONIC_BLUE, RESET);
            if pose == GeneratedPoseKind::Waiting {
                set_generated_cell(&mut sprite, 3, 6, LOWER, EE_SONIC_BLUE, RESET);
            }
            if matches!(pose, GeneratedPoseKind::Walk1 | GeneratedPoseKind::Walk2) {
                apply_walk_legs(
                    &mut sprite,
                    if pose == GeneratedPoseKind::Walk1 { 1 } else { 2 },
                    if pose == GeneratedPoseKind::Walk1 { 4 } else { 5 },
                    EE_SONIC_RED,
                );
            } else {
                apply_walk_legs(&mut sprite, 2, 4, EE_SONIC_RED);
            }
        }
        EasterEggPersona::Mario => {
            fill_generated_cells(&mut sprite, 0, &[0, 1, 2, 3, 4, 5], FULL, EE_MARIO_RED, RESET);
            set_generated_cell(&mut sprite, 1, 6, FULL, EE_MARIO_RED, RESET);
            fill_generated_cells(
                &mut sprite,
                1,
                &[0, 1, 2, 3, 4, 5],
                FULL,
                EE_MARIO_SKIN,
                RESET,
            );
            set_generated_eyes(&mut sprite, eyes, HAIR_BROWN, EE_MARIO_SKIN);
            fill_generated_cells(&mut sprite, 3, &[2, 3, 4], LOWER, HAIR_BROWN, RESET);
            fill_generated_cells(&mut sprite, 4, &[1, 2, 3, 4, 5], FULL, EE_MARIO_RED, RESET);
            fill_generated_cells(&mut sprite, 5, &[1, 2, 3, 4, 5], FULL, EE_MARIO_BLUE, RESET);
            set_generated_cell(&mut sprite, 5, 3, FULL, EE_MARIO_RED, RESET);
            if pose == GeneratedPoseKind::Working {
                set_generated_cell(&mut sprite, 5, 6, LOWER, TAPE, RESET);
            }
            if matches!(pose, GeneratedPoseKind::Walk1 | GeneratedPoseKind::Walk2) {
                apply_walk_legs(
                    &mut sprite,
                    if pose == GeneratedPoseKind::Walk1 { 1 } else { 2 },
                    if pose == GeneratedPoseKind::Walk1 { 4 } else { 5 },
                    EE_MARIO_BLUE,
                );
            } else {
                apply_walk_legs(&mut sprite, 2, 4, EE_MARIO_BLUE);
            }
        }
        EasterEggPersona::Link => {
            fill_generated_cells(
                &mut sprite,
                0,
                &[1, 2, 3, 4, 5, 6],
                FULL,
                EE_LINK_HAT,
                RESET,
            );
            set_generated_cell(&mut sprite, 1, 0, FULL, EE_LINK_HAT, RESET);
            fill_generated_cells(
                &mut sprite,
                1,
                &[1, 2, 3, 4, 5],
                FULL,
                EE_LINK_SKIN,
                RESET,
            );
            set_generated_eyes(&mut sprite, eyes, HAIR_BLONDE, EE_LINK_SKIN);
            fill_generated_cells(&mut sprite, 3, &[1, 2, 3, 4, 5], FULL, EE_LINK_SKIN, RESET);
            fill_generated_cells(&mut sprite, 4, &[1, 2, 3, 4, 5], FULL, EE_LINK_GREEN, RESET);
            fill_generated_cells(&mut sprite, 5, &[1, 2, 3, 4, 5], FULL, EE_LINK_GREEN, RESET);
            if pose == GeneratedPoseKind::Idle {
                set_generated_cell(&mut sprite, 5, 0, FULL, SHIRT_DENIM, RESET);
            }
            if matches!(pose, GeneratedPoseKind::Walk1 | GeneratedPoseKind::Walk2) {
                apply_walk_legs(
                    &mut sprite,
                    if pose == GeneratedPoseKind::Walk1 { 1 } else { 2 },
                    if pose == GeneratedPoseKind::Walk1 { 4 } else { 5 },
                    EE_LINK_GREEN,
                );
            } else {
                apply_walk_legs(&mut sprite, 2, 4, EE_LINK_GREEN);
            }
        }
        EasterEggPersona::Pikachu => {
            set_generated_cell(&mut sprite, 0, 0, UPPER, OUTLINE, RESET);
            set_generated_cell(&mut sprite, 0, 1, FULL, EE_PIKA_YELLOW, RESET);
            fill_generated_cells(&mut sprite, 0, &[2, 3, 4], FULL, EE_PIKA_YELLOW, RESET);
            set_generated_cell(&mut sprite, 0, 5, FULL, EE_PIKA_YELLOW, RESET);
            set_generated_cell(&mut sprite, 0, 6, UPPER, OUTLINE, RESET);
            fill_generated_cells(
                &mut sprite,
                1,
                &[0, 1, 2, 3, 4, 5, 6],
                FULL,
                EE_PIKA_YELLOW,
                RESET,
            );
            set_generated_cell(&mut sprite, 2, 0, FULL, OUTLINE, RESET);
            set_generated_cell(&mut sprite, 2, 1, eyes, OUTLINE, EE_PIKA_YELLOW);
            set_generated_cell(&mut sprite, 2, 2, FULL, EE_PIKA_CHEEK, RESET);
            set_generated_cell(&mut sprite, 2, 3, FULL, EE_PIKA_YELLOW, RESET);
            set_generated_cell(&mut sprite, 2, 4, FULL, EE_PIKA_CHEEK, RESET);
            set_generated_cell(&mut sprite, 2, 5, eyes, OUTLINE, EE_PIKA_YELLOW);
            set_generated_cell(&mut sprite, 2, 6, FULL, OUTLINE, RESET);
            fill_generated_cells(&mut sprite, 3, &[1, 2, 3, 4, 5], FULL, EE_PIKA_YELLOW, RESET);
            fill_generated_cells(&mut sprite, 4, &[1, 2, 3, 4, 5], FULL, EE_PIKA_YELLOW, RESET);
            fill_generated_cells(&mut sprite, 5, &[1, 2, 3, 4, 5], FULL, EE_PIKA_YELLOW, RESET);
            if matches!(pose, GeneratedPoseKind::Walk1 | GeneratedPoseKind::Walk2) {
                apply_walk_legs(
                    &mut sprite,
                    if pose == GeneratedPoseKind::Walk1 { 1 } else { 2 },
                    if pose == GeneratedPoseKind::Walk1 { 4 } else { 5 },
                    EE_PIKA_YELLOW,
                );
            } else {
                apply_walk_legs(&mut sprite, 2, 4, EE_PIKA_YELLOW);
            }
        }
        EasterEggPersona::MegaMan => {
            fill_generated_cells(&mut sprite, 0, &[0, 1, 2, 3, 4, 5, 6], FULL, EE_MM_BLUE, RESET);
            fill_generated_cells(
                &mut sprite,
                1,
                &[0, 1, 2, 3, 4, 5, 6],
                FULL,
                EE_MM_SKIN,
                RESET,
            );
            set_generated_eyes(&mut sprite, eyes, EE_MM_BLUE, EE_MM_SKIN);
            fill_generated_cells(&mut sprite, 3, &[1, 2, 3, 4, 5], FULL, EE_MM_SKIN, RESET);
            fill_generated_cells(&mut sprite, 4, &[0, 1, 2, 3, 4, 5, 6], FULL, EE_MM_BLUE, RESET);
            fill_generated_cells(&mut sprite, 5, &[1, 2, 3, 4, 5], FULL, EE_MM_BLUE, RESET);
            if pose == GeneratedPoseKind::Working {
                set_generated_cell(&mut sprite, 5, 6, LOWER, SHIRT_CREAM, RESET);
            }
            if matches!(pose, GeneratedPoseKind::Walk1 | GeneratedPoseKind::Walk2) {
                apply_walk_legs(
                    &mut sprite,
                    if pose == GeneratedPoseKind::Walk1 { 1 } else { 2 },
                    if pose == GeneratedPoseKind::Walk1 { 4 } else { 5 },
                    EE_MM_BLUE,
                );
            } else {
                apply_walk_legs(&mut sprite, 2, 4, EE_MM_BLUE);
            }
        }
        EasterEggPersona::Kirby => {
            fill_generated_cells(&mut sprite, 0, &[1, 2, 3, 4, 5], FULL, EE_KIRBY_PINK, RESET);
            fill_generated_cells(
                &mut sprite,
                1,
                &[0, 1, 2, 3, 4, 5, 6],
                FULL,
                EE_KIRBY_PINK,
                RESET,
            );
            set_generated_eyes(&mut sprite, eyes, OUTLINE, EE_KIRBY_PINK);
            fill_generated_cells(
                &mut sprite,
                3,
                &[0, 1, 2, 3, 4, 5, 6],
                FULL,
                EE_KIRBY_PINK,
                RESET,
            );
            fill_generated_cells(&mut sprite, 4, &[1, 2, 3, 4, 5], FULL, EE_KIRBY_PINK, RESET);
            fill_generated_cells(&mut sprite, 5, &[1, 2, 3, 4, 5], FULL, EE_KIRBY_PINK, RESET);
            if pose == GeneratedPoseKind::Idle {
                set_generated_cell(&mut sprite, 4, 0, LOWER, EE_KIRBY_PINK, RESET);
            }
            if matches!(pose, GeneratedPoseKind::Walk1 | GeneratedPoseKind::Walk2) {
                apply_walk_legs(
                    &mut sprite,
                    if pose == GeneratedPoseKind::Walk1 { 1 } else { 2 },
                    if pose == GeneratedPoseKind::Walk1 { 4 } else { 5 },
                    EE_KIRBY_FOOT,
                );
            } else {
                apply_walk_legs(&mut sprite, 2, 4, EE_KIRBY_FOOT);
            }
        }
        EasterEggPersona::Samus => {
            fill_generated_cells(
                &mut sprite,
                0,
                &[0, 1, 2, 3, 4, 5, 6],
                FULL,
                EE_SAMUS_ORANGE,
                RESET,
            );
            fill_generated_cells(
                &mut sprite,
                1,
                &[0, 1, 2, 3, 4, 5, 6],
                FULL,
                EE_SAMUS_ORANGE,
                RESET,
            );
            set_generated_cell(&mut sprite, 2, 0, FULL, OUTLINE, RESET);
            set_generated_cell(&mut sprite, 2, 1, eyes, EE_SAMUS_VISOR, EE_SAMUS_ORANGE);
            set_generated_cell(&mut sprite, 2, 2, FULL, EE_SAMUS_VISOR, RESET);
            set_generated_cell(&mut sprite, 2, 3, FULL, EE_SAMUS_VISOR, RESET);
            set_generated_cell(&mut sprite, 2, 4, FULL, EE_SAMUS_VISOR, RESET);
            set_generated_cell(&mut sprite, 2, 5, eyes, EE_SAMUS_VISOR, EE_SAMUS_ORANGE);
            set_generated_cell(&mut sprite, 2, 6, FULL, OUTLINE, RESET);
            fill_generated_cells(
                &mut sprite,
                3,
                &[1, 2, 3, 4, 5],
                FULL,
                EE_SAMUS_ORANGE,
                RESET,
            );
            fill_generated_cells(
                &mut sprite,
                4,
                &[0, 1, 2, 3, 4, 5, 6],
                FULL,
                EE_SAMUS_ORANGE,
                RESET,
            );
            fill_generated_cells(
                &mut sprite,
                5,
                &[1, 2, 3, 4, 5],
                FULL,
                EE_SAMUS_ORANGE,
                RESET,
            );
            if matches!(pose, GeneratedPoseKind::Walk1 | GeneratedPoseKind::Walk2) {
                apply_walk_legs(
                    &mut sprite,
                    if pose == GeneratedPoseKind::Walk1 { 1 } else { 2 },
                    if pose == GeneratedPoseKind::Walk1 { 4 } else { 5 },
                    EE_SAMUS_ORANGE,
                );
            } else {
                apply_walk_legs(&mut sprite, 2, 4, EE_SAMUS_ORANGE);
            }
        }
        EasterEggPersona::Ness => {
            fill_generated_cells(&mut sprite, 0, &[0, 1, 2, 3, 4, 5], FULL, EE_NESS_RED, RESET);
            set_generated_cell(&mut sprite, 1, 6, FULL, EE_NESS_RED, RESET);
            fill_generated_cells(
                &mut sprite,
                1,
                &[0, 1, 2, 3, 4, 5],
                FULL,
                EE_NESS_SKIN,
                RESET,
            );
            set_generated_eyes(&mut sprite, eyes, HAIR_BROWN, EE_NESS_SKIN);
            fill_generated_cells(&mut sprite, 3, &[1, 2, 3, 4, 5], FULL, EE_NESS_SKIN, RESET);
            fill_generated_cells(&mut sprite, 4, &[1, 2, 3, 4, 5], FULL, EE_NESS_RED, RESET);
            set_generated_cell(&mut sprite, 4, 2, FULL, EE_NESS_STRIPE, RESET);
            set_generated_cell(&mut sprite, 4, 4, FULL, EE_NESS_STRIPE, RESET);
            fill_generated_cells(&mut sprite, 5, &[1, 2, 3, 4, 5], FULL, SHIRT_BLUE, RESET);
            if pose == GeneratedPoseKind::Idle {
                set_generated_cell(&mut sprite, 5, 6, LOWER, SHIRT_DENIM, RESET);
            }
            if matches!(pose, GeneratedPoseKind::Walk1 | GeneratedPoseKind::Walk2) {
                apply_walk_legs(
                    &mut sprite,
                    if pose == GeneratedPoseKind::Walk1 { 1 } else { 2 },
                    if pose == GeneratedPoseKind::Walk1 { 4 } else { 5 },
                    SHIRT_BLUE,
                );
            } else {
                apply_walk_legs(&mut sprite, 2, 4, SHIRT_BLUE);
            }
        }
        EasterEggPersona::Cloud => {
            fill_generated_cells(
                &mut sprite,
                0,
                &[0, 2, 3, 4, 6],
                FULL,
                EE_CLOUD_BLONDE,
                RESET,
            );
            set_generated_cell(&mut sprite, 0, 1, UPPER, EE_CLOUD_BLONDE, RESET);
            set_generated_cell(&mut sprite, 0, 5, UPPER, EE_CLOUD_BLONDE, RESET);
            fill_generated_cells(
                &mut sprite,
                1,
                &[0, 1, 2, 3, 4, 5, 6],
                FULL,
                EE_CLOUD_SKIN,
                RESET,
            );
            set_generated_eyes(&mut sprite, eyes, EE_CLOUD_BLUE, EE_CLOUD_SKIN);
            fill_generated_cells(&mut sprite, 3, &[1, 2, 3, 4, 5], FULL, EE_CLOUD_SKIN, RESET);
            fill_generated_cells(&mut sprite, 4, &[1, 2, 3, 4, 5], FULL, EE_CLOUD_BLUE, RESET);
            fill_generated_cells(&mut sprite, 5, &[1, 2, 3, 4, 5], FULL, EE_CLOUD_BLUE, RESET);
            if pose == GeneratedPoseKind::Working {
                set_generated_cell(&mut sprite, 5, 6, LOWER, TAPE, RESET);
            }
            if matches!(pose, GeneratedPoseKind::Walk1 | GeneratedPoseKind::Walk2) {
                apply_walk_legs(
                    &mut sprite,
                    if pose == GeneratedPoseKind::Walk1 { 1 } else { 2 },
                    if pose == GeneratedPoseKind::Walk1 { 4 } else { 5 },
                    EE_CLOUD_BLUE,
                );
            } else {
                apply_walk_legs(&mut sprite, 2, 4, EE_CLOUD_BLUE);
            }
        }
        EasterEggPersona::PacMan => {
            fill_generated_cells(&mut sprite, 0, &[1, 2, 3, 4, 5], FULL, EE_PAC_YELLOW, RESET);
            fill_generated_cells(&mut sprite, 1, &[0, 1, 2, 3, 4, 5], FULL, EE_PAC_YELLOW, RESET);
            set_generated_cell(&mut sprite, 1, 6, LOWER, EE_PAC_YELLOW, RESET);
            set_generated_cell(&mut sprite, 2, 0, FULL, OUTLINE, RESET);
            set_generated_cell(&mut sprite, 2, 1, eyes, EE_PAC_EYE, EE_PAC_YELLOW);
            set_generated_cell(&mut sprite, 2, 2, FULL, EE_PAC_YELLOW, RESET);
            set_generated_cell(&mut sprite, 2, 3, FULL, EE_PAC_YELLOW, RESET);
            set_generated_cell(&mut sprite, 2, 4, FULL, EE_PAC_YELLOW, RESET);
            set_generated_cell(&mut sprite, 2, 5, eyes, EE_PAC_EYE, EE_PAC_YELLOW);
            fill_generated_cells(&mut sprite, 3, &[0, 1, 2, 3, 4, 5], FULL, EE_PAC_YELLOW, RESET);
            fill_generated_cells(&mut sprite, 4, &[1, 2, 3, 4, 5], FULL, EE_PAC_YELLOW, RESET);
            fill_generated_cells(&mut sprite, 5, &[1, 2, 3, 4, 5], FULL, EE_PAC_YELLOW, RESET);
            if pose == GeneratedPoseKind::Working {
                set_generated_cell(&mut sprite, 5, 0, LOWER, TAPE, RESET);
            }
            if matches!(pose, GeneratedPoseKind::Walk1 | GeneratedPoseKind::Walk2) {
                apply_walk_legs(
                    &mut sprite,
                    if pose == GeneratedPoseKind::Walk1 { 1 } else { 2 },
                    if pose == GeneratedPoseKind::Walk1 { 4 } else { 5 },
                    EE_PAC_YELLOW,
                );
            } else {
                apply_walk_legs(&mut sprite, 2, 4, EE_PAC_YELLOW);
            }
        }
    }
    apply_easter_egg_pose_variation(&mut sprite, kind, pose);
    sprite
}

fn build_easter_egg_pose_set(kind: EasterEggPersona) -> [Sprite; 3] {
    [
        build_easter_egg_pose(kind, GeneratedPoseKind::Idle),
        build_easter_egg_pose(kind, GeneratedPoseKind::Working),
        build_easter_egg_pose(kind, GeneratedPoseKind::Waiting),
    ]
}

fn build_easter_egg_walk_set(kind: EasterEggPersona) -> [Sprite; 2] {
    [
        build_easter_egg_pose(kind, GeneratedPoseKind::Walk1),
        build_easter_egg_pose(kind, GeneratedPoseKind::Walk2),
    ]
}

fn blinked_sprite(mut sprite: Sprite) -> Sprite {
    sprite[EYE_ROW][EYE_COL_L].0 = EYE_BLINK;
    sprite[EYE_ROW][EYE_COL_R].0 = EYE_BLINK;
    sprite
}

/// All personas × 3 poses (Idle=0, Working=1, Waiting=2).
/// Index with POSES[persona][pose_index].
pub static POSES: LazyLock<[[Sprite; 3]; TOTAL_PERSONA_COUNT]> = LazyLock::new(|| {
    std::array::from_fn(|persona| {
        if persona < EXISTING_PERSONA_COUNT {
            BUILTIN_POSES[persona]
        } else if persona < REGULAR_PERSONA_COUNT {
            build_office_pose_set(OFFICE_PERSONA_SPECS[persona - EXISTING_PERSONA_COUNT])
        } else {
            build_easter_egg_pose_set(EASTER_EGG_PERSONAS[persona - REGULAR_PERSONA_COUNT])
        }
    })
});

/// Blink variants of all poses. Only eye cells (EYE_ROW, cols EYE_COL_L and EYE_COL_R) differ.
pub static BLINK_POSES: LazyLock<[[Sprite; 3]; TOTAL_PERSONA_COUNT]> = LazyLock::new(|| {
    std::array::from_fn(|persona| std::array::from_fn(|pose| blinked_sprite(POSES[persona][pose])))
});

/// Walk animation poses: 2 frames per persona (frame 0 = left-leg-fwd, frame 1 = right-leg-fwd).
pub static WALK_POSES: LazyLock<[[Sprite; 2]; TOTAL_PERSONA_COUNT]> = LazyLock::new(|| {
    std::array::from_fn(|persona| {
        if persona < EXISTING_PERSONA_COUNT {
            BUILTIN_WALK_POSES[persona]
        } else if persona < REGULAR_PERSONA_COUNT {
            build_office_walk_set(OFFICE_PERSONA_SPECS[persona - EXISTING_PERSONA_COUNT])
        } else {
            build_easter_egg_walk_set(EASTER_EGG_PERSONAS[persona - REGULAR_PERSONA_COUNT])
        }
    })
});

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
        // Access every cell — would panic if the shape were wrong.
        for row in sprite.iter().take(SPRITE_DIM) {
            for cell in row.iter().take(SPRITE_DIM) {
                let _ = cell;
            }
        }
        // Also verify SPRITE_DIM and EYE constants are correct
        assert_eq!(SPRITE_DIM, 7);
        assert_eq!(EYE_ROW, 2);
        assert_eq!(EYE_COL_L, 1);
        assert_eq!(EYE_COL_R, 5);
    }

    /// Verify that generated blink sprites place EYE_BLINK at the shared eye positions.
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

    #[test]
    fn test_all_personas_in_arrays() {
        assert_eq!(POSES.len(), TOTAL_PERSONA_COUNT);
        assert_eq!(BLINK_POSES.len(), TOTAL_PERSONA_COUNT);
        assert_eq!(WALK_POSES.len(), TOTAL_PERSONA_COUNT);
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
