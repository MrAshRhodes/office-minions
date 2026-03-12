use ratatui::style::Color;

/// Warm tan for light checkerboard floor tiles
pub const FLOOR_LIGHT: Color = Color::Rgb(0xC8, 0xA8, 0x60);
/// Dark tan for dark checkerboard floor tiles
pub const FLOOR_DARK: Color = Color::Rgb(0x98, 0x78, 0x40);
/// Slate blue for wall face
pub const WALL_FACE: Color = Color::Rgb(0x60, 0x80, 0xA0);
/// Light slate for wall top
pub const WALL_TOP: Color = Color::Rgb(0x90, 0xB0, 0xD0);
/// Dark slate for wall shadow
pub const WALL_SHADOW: Color = Color::Rgb(0x30, 0x50, 0x70);
/// Saturated teal for accent highlights
pub const ACCENT: Color = Color::Rgb(0x40, 0xC0, 0xA0);
/// Bright retro yellow-green for splash text
pub const SPLASH_TEXT: Color = Color::Rgb(0xF0, 0xE0, 0x40);
/// Dark background for splash and too-small screens
pub const BG_DARK: Color = Color::Rgb(0x18, 0x18, 0x28);

// ---------------------------------------------------------------------------
// Agent status colors
// ---------------------------------------------------------------------------

/// Bright green — agent is actively working
pub const STATUS_WORKING: Color = Color::Rgb(0x40, 0xE0, 0x60);
/// Bright yellow — agent is waiting for input or a resource
pub const STATUS_WAITING: Color = Color::Rgb(0xF0, 0xC0, 0x20);
/// Bright red — agent has encountered an error
pub const STATUS_ERROR: Color = Color::Rgb(0xE0, 0x40, 0x40);
/// Gray — agent is idle / not active
pub const STATUS_IDLE: Color = Color::Gray;

// ---------------------------------------------------------------------------
// Furniture colors (retro pixel-art palette)
// ---------------------------------------------------------------------------

/// Warm brown desk surface
pub const DESK_SURFACE: Color = Color::Rgb(0x80, 0x60, 0x30);
/// Darker brown desk front panel
pub const DESK_FRONT: Color = Color::Rgb(0x60, 0x48, 0x20);
/// Off-white whiteboard surface
pub const WHITEBOARD: Color = Color::Rgb(0xE8, 0xE8, 0xF0);
/// Dark gray whiteboard frame
pub const WHITEBOARD_FRAME: Color = Color::Rgb(0x50, 0x50, 0x58);
/// Medium brown meeting table
pub const MEETING_TBL: Color = Color::Rgb(0x70, 0x50, 0x28);
/// Leaf green for plant foliage
pub const PLANT_GREEN: Color = Color::Rgb(0x30, 0xA0, 0x40);
/// Terracotta brown for plant pot
pub const PLANT_POT: Color = Color::Rgb(0x90, 0x60, 0x30);
/// Purple rug / carpet accent
pub const FLOOR_RUG: Color = Color::Rgb(0x80, 0x40, 0x80);
/// Light blue water cooler
pub const WATER_COOLER: Color = Color::Rgb(0x80, 0xC0, 0xE0);
/// Dark navy status bar background
pub const STATUS_BAR_BG: Color = Color::Rgb(0x20, 0x20, 0x30);
