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
