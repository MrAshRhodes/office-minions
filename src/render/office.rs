use ratatui::{
    buffer::Buffer,
    layout::Rect,
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::Widget,
};
use std::collections::HashSet;

use crate::app::{AgentState, AgentStatus};
use crate::palette;
use crate::render::sprites;

// Unicode box-drawing and block characters for walls
/// Horizontal wall top edge (solid line along the top of the back wall)
const WALL_TOP_CHAR: &str = "\u{2580}"; // upper half block ▀
/// Wall face — full block used for the back wall surface
const WALL_FACE_CHAR: &str = "\u{2588}"; // full block █
/// Floor tile — space character with colored background
const FLOOR_CHAR: &str = " ";

/// Wall height (rows) at the top of the office (back wall depth illusion)
const WALL_ROWS: u16 = 3;
/// Vertical wall column width on left and right sides
const WALL_COLS: u16 = 2;
/// Reserved rows at the bottom for the status bar
pub const STATUS_BAR_ROWS: u16 = 1;

// ---------------------------------------------------------------------------
// Furniture / desk layout constants
// ---------------------------------------------------------------------------

/// Total width of the furniture cluster (4 desks × 11 chars + 2 padding on each side)
const CLUSTER_WIDTH: u16 = 52;
/// Width of one desk slot (sprite width 7 + gap 6 for label centering)
const SLOT_WIDTH: u16 = 13;
/// Width of a desk visual element in cells
const DESK_WIDTH: u16 = 5;
/// Sprite height in cells
const SPRITE_HEIGHT: i16 = 7;
/// Foot anchor offset inside the 7x7 sprite
const FOOT_ANCHOR_X: i16 = 3;
const FOOT_ANCHOR_Y: i16 = 6;
/// Row offset (from WALL_ROWS) where the top desk row sits
const TOP_DESK_ROW_OFFSET: u16 = 2;
/// Row offset for the bottom desk row (additional offset below top desks)
const BOT_DESK_ROW_OFFSET: u16 = 10;
/// Vertical offset of the sprite below the desk (for bottom row agents)
const SPRITE_BELOW_OFFSET: u16 = 1;
/// Offset for the label relative to the sprite row
const LABEL_OFFSET: u16 = 7;
/// Canonical office-local bounds used by walking/pathfinding.
const OFFICE_MIN_X: i16 = -11;
const OFFICE_MAX_X: i16 = 61;
const OFFICE_MIN_Y: i16 = 0;
const OFFICE_MAX_Y: i16 = 19;
const MEETING_TABLE_WIDTH: i16 = 6;
const PLANT_WIDTH: i16 = 2;
const PLANT_HEIGHT: i16 = 2;
const WATER_COOLER_WIDTH: i16 = 2;
const WATER_COOLER_HEIGHT: i16 = 3;
const ACTIVITY_PAD_ROW: i16 = 8;
const ACTIVITY_PAD_XS: [i16; 6] = [10, 16, 22, 28, 34, 40];

/// Computed desk slot position: (desk_x, desk_y, sprite_y_offset, label_below_sprite)
/// desk_x and desk_y are relative to cluster origin (x0, y0)
#[derive(Clone, Copy)]
struct DeskSlot {
    /// X position of desk (relative to cluster x0)
    desk_x: u16,
    /// Y position of desk (relative to cluster y0)
    desk_y: u16,
    /// Y position of sprite (relative to cluster y0) — can precede desk
    sprite_y: u16,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct GridPos {
    pub x: i16,
    pub y: i16,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AnchorTarget {
    Desk,
    ActivityPad(usize),
}

#[derive(Debug, Clone)]
pub struct OfficeMap {
    pub walkable: HashSet<GridPos>,
    pub desk_anchors: [GridPos; 8],
    pub activity_pads: [GridPos; 6],
}

impl OfficeMap {
    pub fn from_layout() -> Self {
        let mut walkable = HashSet::new();
        for y in OFFICE_MIN_Y..=OFFICE_MAX_Y {
            for x in OFFICE_MIN_X..=OFFICE_MAX_X {
                walkable.insert(GridPos { x, y });
            }
        }

        for slot in desk_slots(0) {
            remove_blocker_rect(
                &mut walkable,
                slot.desk_x as i16,
                slot.desk_y as i16,
                DESK_WIDTH as i16,
                2,
            );
        }

        let meeting_table_x = CLUSTER_WIDTH as i16 / 2 - 3;
        let meeting_table_y = TOP_DESK_ROW_OFFSET as i16 + 2;
        remove_blocker_rect(
            &mut walkable,
            meeting_table_x,
            meeting_table_y,
            MEETING_TABLE_WIDTH,
            2,
        );

        let left_plant = GridPos { x: -11, y: 1 };
        remove_blocker_rect(
            &mut walkable,
            left_plant.x,
            left_plant.y,
            PLANT_WIDTH,
            PLANT_HEIGHT,
        );

        let right_plant = GridPos { x: 60, y: 1 };
        remove_blocker_rect(
            &mut walkable,
            right_plant.x,
            right_plant.y,
            PLANT_WIDTH,
            PLANT_HEIGHT,
        );

        let water_cooler = GridPos { x: -11, y: 16 };
        remove_blocker_rect(
            &mut walkable,
            water_cooler.x,
            water_cooler.y,
            WATER_COOLER_WIDTH,
            WATER_COOLER_HEIGHT,
        );

        let desk_anchors = core::array::from_fn(desk_anchor);
        let activity_pads = activity_pads();

        for anchor in desk_anchors.iter().chain(activity_pads.iter()) {
            walkable.insert(*anchor);
        }

        Self {
            walkable,
            desk_anchors,
            activity_pads,
        }
    }

    pub fn neighbors(&self, pos: GridPos) -> Vec<(GridPos, u32)> {
        const CARDINAL: [(i16, i16); 4] = [(0, -1), (1, 0), (0, 1), (-1, 0)];

        CARDINAL
            .into_iter()
            .filter_map(|(dx, dy)| {
                let next = GridPos {
                    x: pos.x + dx,
                    y: pos.y + dy,
                };
                self.walkable.contains(&next).then_some((next, 1))
            })
            .collect()
    }
}

/// Compute the 8 desk slot positions relative to the cluster origin.
/// Desks 0-3: top row facing down (agent sprite above desk)
/// Desks 4-7: bottom row facing up (agent sprite below desk)
fn desk_slots(cluster_y0: u16) -> [DeskSlot; 8] {
    // Top row: desks at row WALL_ROWS + TOP_DESK_ROW_OFFSET (y relative to buffer)
    let top_desk_y = cluster_y0 + TOP_DESK_ROW_OFFSET;
    // Bottom row desk Y
    let bot_desk_y = cluster_y0 + BOT_DESK_ROW_OFFSET;

    let mut slots = core::array::from_fn(|_| DeskSlot {
        desk_x: 0,
        desk_y: 0,
        sprite_y: 0,
    });

    // Top row: sprite is above the desk
    let sprite_y_top = top_desk_y.saturating_sub(7);
    for (i, slot) in slots.iter_mut().enumerate().take(4) {
        let desk_x = i as u16 * SLOT_WIDTH;
        *slot = DeskSlot {
            desk_x,
            desk_y: top_desk_y,
            sprite_y: sprite_y_top,
        };
    }

    // Bottom row: sprite is below the desk
    let sprite_y_bot = bot_desk_y + SPRITE_BELOW_OFFSET;
    for (j, slot) in slots[4..].iter_mut().enumerate() {
        let desk_x = j as u16 * SLOT_WIDTH;
        *slot = DeskSlot {
            desk_x,
            desk_y: bot_desk_y,
            sprite_y: sprite_y_bot,
        };
    }

    slots
}

fn remove_blocker_rect(walkable: &mut HashSet<GridPos>, x: i16, y: i16, width: i16, height: i16) {
    for dy in 0..height {
        for dx in 0..width {
            walkable.remove(&GridPos {
                x: x + dx,
                y: y + dy,
            });
        }
    }
}

pub fn desk_anchor(slot_idx: usize) -> GridPos {
    let slot = desk_slots(0)[slot_idx.min(7)];
    GridPos {
        x: slot.desk_x as i16 + FOOT_ANCHOR_X,
        y: if slot_idx < 4 {
            TOP_DESK_ROW_OFFSET as i16 - 1
        } else {
            slot.sprite_y as i16 + FOOT_ANCHOR_Y
        },
    }
}

pub fn activity_pads() -> [GridPos; 6] {
    core::array::from_fn(|idx| GridPos {
        x: ACTIVITY_PAD_XS[idx],
        y: ACTIVITY_PAD_ROW,
    })
}

pub fn anchor_to_sprite_origin(area: Rect, anchor: GridPos) -> (u16, u16) {
    let x0 = area.left() + WALL_COLS;
    let x1 = area.right().saturating_sub(WALL_COLS);
    let interior_width = x1.saturating_sub(x0);
    let cluster_x0 = x0 + interior_width.saturating_sub(CLUSTER_WIDTH) / 2;
    let cluster_y0 = area.top() + WALL_ROWS;

    let sprite_x = cluster_x0.saturating_add_signed(anchor.x - FOOT_ANCHOR_X);
    let sprite_y = cluster_y0.saturating_add_signed(anchor.y - FOOT_ANCHOR_Y);
    (sprite_x, sprite_y)
}

pub fn anchor_to_label_row(area: Rect, anchor: GridPos) -> u16 {
    let (_, sprite_y) = anchor_to_sprite_origin(area, anchor);
    sprite_y.saturating_add(LABEL_OFFSET)
}

pub fn manhattan_distance(a: GridPos, b: GridPos) -> u32 {
    a.x.abs_diff(b.x) as u32 + a.y.abs_diff(b.y) as u32
}

/// Render the office skeleton: back wall, side walls, checkerboard floor,
/// furniture (desks, whiteboard, meeting table, plants, decorations),
/// agent sprites at desk positions with status tinting and labels,
/// and a retro-styled status bar.
///
/// When `filter_path` is `Some`, the status bar shows the project basename and
/// agent count instead of "Office Minions". When agents is empty and filter_path
/// is Some, renders the empty-state overlay above the normal office background.
pub fn render_office(
    area: Rect,
    buf: &mut Buffer,
    agents: &[AgentState],
    filter_path: Option<&std::path::Path>,
) {
    let x0 = area.left();
    let y0 = area.top();
    let x1 = area.right(); // exclusive
    let y1 = area.bottom().saturating_sub(STATUS_BAR_ROWS); // exclusive, leaves status row

    // ------------------------------------------------------------------
    // Back wall (top rows): WALL_TOP_CHAR on very top row, WALL_FACE below
    // ------------------------------------------------------------------
    for y in y0..y0.saturating_add(WALL_ROWS).min(y1) {
        for x in x0..x1 {
            let (ch, fg, bg) = if y == y0 {
                // Top row: upper-half-block in WALL_TOP colour over WALL_FACE bg
                (WALL_TOP_CHAR, palette::WALL_TOP, palette::WALL_FACE)
            } else if y == y0 + 1 {
                // Second row: solid wall face
                (WALL_FACE_CHAR, palette::WALL_FACE, palette::WALL_FACE)
            } else {
                // Third row (transition): shadow colour at bottom of back wall
                (WALL_FACE_CHAR, palette::WALL_SHADOW, palette::WALL_SHADOW)
            };
            buf[(x, y)]
                .set_symbol(ch)
                .set_style(Style::default().fg(fg).bg(bg));
        }
    }

    // ------------------------------------------------------------------
    // Side walls (left and right columns, below back wall down to y1)
    // ------------------------------------------------------------------
    let floor_y0 = y0.saturating_add(WALL_ROWS).min(y1);
    for y in floor_y0..y1 {
        // Left wall
        for x in x0..x0.saturating_add(WALL_COLS).min(x1) {
            let style = Style::default()
                .fg(palette::WALL_SHADOW)
                .bg(palette::WALL_FACE);
            buf[(x, y)].set_symbol(WALL_FACE_CHAR).set_style(style);
        }
        // Right wall
        for x in x1.saturating_sub(WALL_COLS)..x1 {
            let style = Style::default()
                .fg(palette::WALL_SHADOW)
                .bg(palette::WALL_FACE);
            buf[(x, y)].set_symbol(WALL_FACE_CHAR).set_style(style);
        }
    }

    // ------------------------------------------------------------------
    // Floor (checkerboard) — inside the walls
    // ------------------------------------------------------------------
    let floor_x0 = x0.saturating_add(WALL_COLS);
    let floor_x1 = x1.saturating_sub(WALL_COLS);

    for y in floor_y0..y1 {
        for x in floor_x0..floor_x1 {
            let bg = if (x + y) % 2 == 0 {
                palette::FLOOR_LIGHT
            } else {
                palette::FLOOR_DARK
            };
            buf[(x, y)]
                .set_symbol(FLOOR_CHAR)
                .set_style(Style::default().fg(bg).bg(bg));
        }
    }

    // ------------------------------------------------------------------
    // Furniture layer
    // ------------------------------------------------------------------
    render_furniture(area, buf);

    // ------------------------------------------------------------------
    // Agent sprites and labels
    // ------------------------------------------------------------------
    render_agents(area, buf, agents);

    // ------------------------------------------------------------------
    // Empty state overlay (when filtering active and no agents match)
    // ------------------------------------------------------------------
    if agents.is_empty() {
        if let Some(fp) = filter_path {
            render_filter_empty_state(area, buf, fp);
        }
    }

    // ------------------------------------------------------------------
    // Status bar
    // ------------------------------------------------------------------
    render_status_bar(area, buf, agents, filter_path);
}

// ---------------------------------------------------------------------------
// render_furniture
// ---------------------------------------------------------------------------

/// Render all office furniture: whiteboard, desks, meeting table, plants,
/// water cooler, and decorations. All positions are computed relative to
/// a horizontally-centered cluster origin.
fn render_furniture(area: Rect, buf: &mut Buffer) {
    let x0 = area.left() + WALL_COLS;
    let x1 = area.right().saturating_sub(WALL_COLS);
    let interior_width = x1.saturating_sub(x0);

    // Cluster x origin: centered in the interior
    let cluster_x0 = x0 + interior_width.saturating_sub(CLUSTER_WIDTH) / 2;
    let cluster_y0 = area.top() + WALL_ROWS;

    // --- Whiteboard on the back wall (row y0+1, the wall face row) ---
    render_whiteboard(area, buf);

    // --- Two rows of 4 desks ---
    let slots = desk_slots(cluster_y0);
    for slot in &slots {
        let dx = cluster_x0 + slot.desk_x;
        let dy = slot.desk_y;
        render_desk(dx, dy, buf, area);
    }

    // --- Meeting table: centered in the aisle between desk rows ---
    let aisle_y = cluster_y0 + TOP_DESK_ROW_OFFSET + 2; // just below top desks
    let mtbl_x = cluster_x0 + CLUSTER_WIDTH / 2 - 3;
    render_meeting_table(mtbl_x, aisle_y, buf, area);

    // --- Plants in corners of the floor area ---
    let floor_y0 = area.top() + WALL_ROWS;
    // Left plant (just inside left wall, below side wall)
    render_plant(x0 + 1, floor_y0 + 1, buf, area);
    // Right plant (just inside right wall)
    render_plant(x1.saturating_sub(4), floor_y0 + 1, buf, area);

    // --- Water cooler: near bottom-left ---
    let wc_y = area.bottom().saturating_sub(STATUS_BAR_ROWS + 4);
    render_water_cooler(x0 + 1, wc_y, buf, area);
}

/// Draw a desk (4 wide, 2 tall) at the given buffer position.
/// Row 0: desk surface, Row 1: desk front panel.
fn render_desk(x: u16, y: u16, buf: &mut Buffer, area: Rect) {
    // Surface row
    for dx in 0..DESK_WIDTH {
        let cx = x + dx;
        let cy = y;
        if in_bounds(cx, cy, area) {
            buf[(cx, cy)]
                .set_symbol("\u{2588}") // full block
                .set_style(Style::default().fg(palette::DESK_SURFACE).bg(palette::DESK_SURFACE));
        }
    }
    // Front panel row
    for dx in 0..DESK_WIDTH {
        let cx = x + dx;
        let cy = y + 1;
        if in_bounds(cx, cy, area) {
            buf[(cx, cy)]
                .set_symbol("\u{2584}") // lower half block
                .set_style(Style::default().fg(palette::DESK_FRONT).bg(palette::DESK_SURFACE));
        }
    }
}

/// Draw the whiteboard on the back wall, centered horizontally.
fn render_whiteboard(area: Rect, buf: &mut Buffer) {
    let wb_width: u16 = 16;
    let wb_height: u16 = 2;
    let x0 = area.left() + (area.width.saturating_sub(wb_width)) / 2;
    let y0 = area.top() + 1; // wall face row

    // Frame: top/bottom borders using box-drawing chars
    for dx in 0..wb_width {
        let cx = x0 + dx;
        // Top border
        if in_bounds(cx, y0, area) {
            let sym = if dx == 0 {
                "\u{250C}" // ┌
            } else if dx == wb_width - 1 {
                "\u{2510}" // ┐
            } else {
                "\u{2500}" // ─
            };
            buf[(cx, y0)]
                .set_symbol(sym)
                .set_style(Style::default().fg(palette::WHITEBOARD_FRAME).bg(palette::WALL_FACE));
        }
        // Content row (wb surface)
        if wb_height >= 2 {
            let cy = y0 + wb_height - 1;
            if in_bounds(cx, cy, area) {
                if dx == 0 {
                    buf[(cx, cy)]
                        .set_symbol("\u{2514}") // └
                        .set_style(
                            Style::default().fg(palette::WHITEBOARD_FRAME).bg(palette::WALL_FACE),
                        );
                } else if dx == wb_width - 1 {
                    buf[(cx, cy)]
                        .set_symbol("\u{2518}") // ┘
                        .set_style(
                            Style::default().fg(palette::WHITEBOARD_FRAME).bg(palette::WALL_FACE),
                        );
                } else {
                    // Whiteboard surface with some scribbles
                    let sym = match dx % 5 {
                        1 => "\u{2500}", // ─ (scribble line)
                        3 => "\u{00B7}", // · (dot note)
                        _ => " ",
                    };
                    buf[(cx, cy)]
                        .set_symbol(sym)
                        .set_style(
                            Style::default()
                                .fg(palette::WHITEBOARD_FRAME)
                                .bg(palette::WHITEBOARD),
                        );
                }
            }
        }
    }
}

/// Draw a small potted plant (2 wide, 2 tall) at (x, y).
fn render_plant(x: u16, y: u16, buf: &mut Buffer, area: Rect) {
    // Row 0: leaves
    if in_bounds(x, y, area) {
        buf[(x, y)]
            .set_symbol("\u{25B2}") // ▲ triangle (leaf shape)
            .set_style(Style::default().fg(palette::PLANT_GREEN).bg(if (x + y) % 2 == 0 {
                palette::FLOOR_LIGHT
            } else {
                palette::FLOOR_DARK
            }));
    }
    if in_bounds(x + 1, y, area) {
        buf[(x + 1, y)]
            .set_symbol("\u{25B2}")
            .set_style(Style::default().fg(palette::PLANT_GREEN).bg(if (x + 1 + y) % 2 == 0 {
                palette::FLOOR_LIGHT
            } else {
                palette::FLOOR_DARK
            }));
    }
    // Row 1: pot
    if in_bounds(x, y + 1, area) {
        buf[(x, y + 1)]
            .set_symbol("\u{2584}") // ▄ lower block (pot)
            .set_style(Style::default().fg(palette::PLANT_POT).bg(if (x + y + 1) % 2 == 0 {
                palette::FLOOR_LIGHT
            } else {
                palette::FLOOR_DARK
            }));
    }
    if in_bounds(x + 1, y + 1, area) {
        buf[(x + 1, y + 1)]
            .set_symbol("\u{2584}")
            .set_style(
                Style::default().fg(palette::PLANT_POT).bg(if (x + 1 + y + 1) % 2 == 0 {
                    palette::FLOOR_LIGHT
                } else {
                    palette::FLOOR_DARK
                }),
            );
    }
}

/// Draw a small meeting table (6 wide, 2 tall) centered at (x, y).
fn render_meeting_table(x: u16, y: u16, buf: &mut Buffer, area: Rect) {
    let width: u16 = 6;
    for dx in 0..width {
        let cx = x + dx;
        if in_bounds(cx, y, area) {
            buf[(cx, y)]
                .set_symbol("\u{2580}") // ▀ top half block (table surface)
                .set_style(Style::default().fg(palette::MEETING_TBL).bg(palette::MEETING_TBL));
        }
        if in_bounds(cx, y + 1, area) {
            buf[(cx, y + 1)]
                .set_symbol("\u{2584}") // ▄ lower half block (table leg / shadow)
                .set_style(
                    Style::default()
                        .fg(Color::Rgb(0x50, 0x38, 0x18))
                        .bg(if (cx + y + 1) % 2 == 0 {
                            palette::FLOOR_LIGHT
                        } else {
                            palette::FLOOR_DARK
                        }),
                );
        }
    }
}

/// Draw a water cooler (2 wide, 3 tall) at (x, y).
fn render_water_cooler(x: u16, y: u16, buf: &mut Buffer, area: Rect) {
    // Jug on top
    if in_bounds(x, y, area) {
        buf[(x, y)]
            .set_symbol("\u{25A0}") // ■ small square (water jug)
            .set_style(Style::default().fg(palette::WATER_COOLER).bg(if (x + y) % 2 == 0 {
                palette::FLOOR_LIGHT
            } else {
                palette::FLOOR_DARK
            }));
    }
    // Body
    if in_bounds(x, y + 1, area) {
        buf[(x, y + 1)]
            .set_symbol("\u{2588}") // █
            .set_style(Style::default().fg(palette::WATER_COOLER).bg(palette::WATER_COOLER));
    }
    if in_bounds(x + 1, y + 1, area) {
        buf[(x + 1, y + 1)]
            .set_symbol("\u{2588}")
            .set_style(Style::default().fg(palette::WATER_COOLER).bg(palette::WATER_COOLER));
    }
    // Base
    if in_bounds(x, y + 2, area) {
        buf[(x, y + 2)]
            .set_symbol("\u{2584}") // ▄
            .set_style(Style::default().fg(Color::Rgb(0x50, 0x50, 0x58)).bg(
                if (x + y + 2) % 2 == 0 {
                    palette::FLOOR_LIGHT
                } else {
                    palette::FLOOR_DARK
                },
            ));
    }
    if in_bounds(x + 1, y + 2, area) {
        buf[(x + 1, y + 2)]
            .set_symbol("\u{2584}")
            .set_style(Style::default().fg(Color::Rgb(0x50, 0x50, 0x58)).bg(
                if (x + 1 + y + 2) % 2 == 0 {
                    palette::FLOOR_LIGHT
                } else {
                    palette::FLOOR_DARK
                },
            ));
    }
}

// ---------------------------------------------------------------------------
// render_agents
// ---------------------------------------------------------------------------

/// Render agent sprites, status tinting, and labels at desk positions.
/// Renders up to `slots.len()` (8) agents — the physical desk layout limit.
/// The data layer (handle_fs_event) enforces config.max_agents; this function
/// is a safe fallback using the actual slot count rather than the old hard-coded 8.
fn render_agents(area: Rect, buf: &mut Buffer, agents: &[AgentState]) {
    let max_displayed = desk_slots(0).len();
    if agents.is_empty() {
        return;
    }

    let mut used_slots = [false; 8];
    for agent in agents.iter().take(max_displayed) {
        let slot_idx = if agent.desk_slot < max_displayed && !used_slots[agent.desk_slot] {
            agent.desk_slot
        } else {
            used_slots
                .iter()
                .position(|used| !*used)
                .unwrap_or(max_displayed.saturating_sub(1))
        };
        used_slots[slot_idx] = true;

        let render_anchor = agent_render_anchor(agent, slot_idx);
        let (sprite_x, sprite_y) = anchor_to_sprite_origin(area, render_anchor);
        let label_y = anchor_to_label_row(area, render_anchor)
            .min(area.bottom().saturating_sub(STATUS_BAR_ROWS + 1));
        let sprite = if let Some(walk) = &agent.walk {
            sprites::walk_sprite(agent.persona, walk.frame)
        } else {
            let pose = agent.activity.pose_index();
            sprites::pose_sprite(agent.persona, pose, agent.is_blinking)
        };
        sprites::render_sprite(sprite, sprite_x, sprite_y, buf);

        // Apply status tint over the sprite, passing fade and flash state
        sprites::apply_status_tint(
            sprite,
            sprite_x,
            sprite_y,
            buf,
            &agent.status,
            agent.fade_progress,
            agent.flash_ticks,
        );
        if agent.walk.is_some() {
            apply_walk_emphasis(sprite, sprite_x, sprite_y, buf);
        }

        // Speech bubble (if active and agent is fully visible)
        if let Some(text) = &agent.bubble_text {
            if agent.bubble_ticks > 0 {
                let border_color = sprites::status_style(&agent.status)
                    .fg
                    .unwrap_or(Color::White);
                render_speech_bubble(text, sprite_x, sprite_y, border_color, buf, area);
            }
        }

        // Render the label centered within SLOT_WIDTH.
        // Use bright white + BOLD on a dark background for maximum readability
        // regardless of which floor tile colour sits beneath.
        // DIM the label when agent is fading in/out.
        let label = agent.label();
        let label_len = label.chars().count() as u16;
        let label_x = clamp_label_x(area, sprite_x, label_len);
        let mut label_style = Style::default()
            .fg(Color::White)
            .bg(palette::BG_DARK)
            .add_modifier(Modifier::BOLD);
        if agent.fade_progress < 1.0 {
            label_style = label_style.add_modifier(Modifier::DIM);
        }
        for (ci, ch) in label.chars().enumerate() {
            let cx = label_x + ci as u16;
            let cy = label_y;
            if in_bounds(cx, cy, area) {
                buf[(cx, cy)]
                    .set_symbol(&ch.to_string())
                    .set_style(label_style);
            }
        }
    }
}

fn agent_render_anchor(agent: &AgentState, resolved_slot_idx: usize) -> GridPos {
    let declared_desk_anchor = desk_anchor(agent.desk_slot);
    if agent.walk.is_some() || agent.fading_out || agent.walk_anchor != declared_desk_anchor {
        agent.walk_anchor
    } else {
        desk_anchor(resolved_slot_idx)
    }
}

fn clamp_label_x(area: Rect, sprite_x: u16, label_len: u16) -> u16 {
    let desired = sprite_x
        .saturating_add(FOOT_ANCHOR_X as u16)
        .saturating_sub(label_len / 2);
    let min_x = area.left() + WALL_COLS;
    let max_x = area
        .right()
        .saturating_sub(WALL_COLS)
        .saturating_sub(label_len);
    desired.clamp(min_x, max_x)
}

fn apply_walk_emphasis(sprite: &sprites::Sprite, x0: u16, y0: u16, buf: &mut Buffer) {
    let area = *buf.area();
    let emphasis = Style::default().add_modifier(Modifier::BOLD);
    for row in 0..7u16 {
        for col in 0..7u16 {
            let x = x0.saturating_add(col);
            let y = y0.saturating_add(row);
            if x >= area.right() || y >= area.bottom() || x < area.left() || y < area.top() {
                continue;
            }
            if sprite[row as usize][col as usize].0 == " " || buf[(x, y)].symbol() == " " {
                continue;
            }
            let style = buf[(x, y)].style().patch(emphasis);
            buf[(x, y)].set_style(style);
        }
    }
}

// ---------------------------------------------------------------------------
// render_speech_bubble
// ---------------------------------------------------------------------------

/// Render a speech bubble near a sprite position.
///
/// Prefers rendering above the sprite with a down-pointing tail (▼).
/// Falls back to rendering below the sprite with an up-pointing tail (▲)
/// when the above position would clip into wall rows (e.g. top-row agents).
/// Text is truncated at MAX_BUBBLE_WIDTH chars.
fn render_speech_bubble(
    text: &str,
    sprite_x: u16,
    sprite_y: u16,
    border_color: Color,
    buf: &mut Buffer,
    area: Rect,
) {
    const MAX_BUBBLE_WIDTH: usize = 16;

    // Truncate text at char boundary
    let text = match text.char_indices().nth(MAX_BUBBLE_WIDTH) {
        Some((byte_idx, _)) => &text[..byte_idx],
        None => text,
    };

    let inner_w = text.chars().count() as u16;
    let bubble_w = inner_w + 2; // left + right border
    // bubble_h = 3: tail row + top border row + text row (above), or
    //               tail row + top border row + text row (below)

    // Center bubble over sprite col 3 (middle of the 7-wide sprite)
    let min_x = area.left() + WALL_COLS;
    let max_x = area
        .right()
        .saturating_sub(WALL_COLS)
        .saturating_sub(bubble_w);
    let bubble_x = sprite_x
        .saturating_add(FOOT_ANCHOR_X as u16)
        .saturating_sub(bubble_w / 2)
        .clamp(min_x, max_x);

    // Determine whether to render above or below.
    // Above: tail is at sprite_y - 1, top border at sprite_y - 3, text at sprite_y - 2.
    // Below: tail is at sprite_y + SPRITE_HEIGHT, top border at sprite_y + SPRITE_HEIGHT + 1,
    //        text at sprite_y + SPRITE_HEIGHT + 2.
    let above_y = sprite_y.saturating_sub(4); // top border row when rendering above (4 rows: border+text+border+tail)
    let above_fits = above_y >= area.top().saturating_add(WALL_ROWS);
    let below_bottom = sprite_y
        .saturating_add(SPRITE_HEIGHT as u16)
        .saturating_add(3);
    let below_fits = below_bottom < area.bottom().saturating_sub(STATUS_BAR_ROWS);
    let render_above = above_fits || !below_fits;

    let border_style = Style::default().fg(border_color).bg(palette::BG_DARK);
    let text_style = Style::default().fg(Color::White).bg(palette::BG_DARK);
    let tail_style = Style::default().fg(border_color);

    if render_above {
        let bubble_y = above_y;

        // Row 0: top border ┌──...──┐
        for dx in 0..bubble_w {
            let cx = bubble_x + dx;
            let cy = bubble_y;
            if in_bounds(cx, cy, area) {
                let sym = if dx == 0 {
                    "\u{250C}" // ┌
                } else if dx == bubble_w - 1 {
                    "\u{2510}" // ┐
                } else {
                    "\u{2500}" // ─
                };
                buf[(cx, cy)].set_symbol(sym).set_style(border_style);
            }
        }

        // Row 1: text row │text│
        {
            let cy = bubble_y + 1;
            if in_bounds(bubble_x, cy, area) {
                buf[(bubble_x, cy)]
                    .set_symbol("\u{2502}") // │
                    .set_style(border_style);
            }
            for (ci, ch) in text.chars().enumerate() {
                let cx = bubble_x + 1 + ci as u16;
                if in_bounds(cx, cy, area) {
                    buf[(cx, cy)]
                        .set_symbol(&ch.to_string())
                        .set_style(text_style);
                }
            }
            let cx_right = bubble_x + bubble_w - 1;
            if in_bounds(cx_right, cy, area) {
                buf[(cx_right, cy)]
                    .set_symbol("\u{2502}") // │
                    .set_style(border_style);
            }
        }

        // Row 2: bottom border └──...──┘
        for dx in 0..bubble_w {
            let cx = bubble_x + dx;
            let cy = bubble_y + 2;
            if in_bounds(cx, cy, area) {
                let sym = if dx == 0 {
                    "\u{2514}" // └
                } else if dx == bubble_w - 1 {
                    "\u{2518}" // ┘
                } else {
                    "\u{2500}" // ─
                };
                buf[(cx, cy)].set_symbol(sym).set_style(border_style);
            }
        }

        // Row 3: tail row — ▼ centered under the bubble, points down toward sprite
        {
            let cy = bubble_y + 3;
            let tail_x = bubble_x + bubble_w / 2;
            if in_bounds(tail_x, cy, area) {
                buf[(tail_x, cy)]
                    .set_symbol("\u{25BC}") // ▼
                    .set_style(tail_style);
            }
        }
    } else {
        // Render below the sprite: tail (▲) at sprite_y + SPRITE_HEIGHT,
        // top border one row below that, text row below border.
        let tail_y = sprite_y + SPRITE_HEIGHT as u16;
        let top_border_y = tail_y + 1;
        let text_y = tail_y + 2;

        // Tail row — ▲ centered, points up toward sprite
        {
            let tail_x = bubble_x + bubble_w / 2;
            if in_bounds(tail_x, tail_y, area) {
                buf[(tail_x, tail_y)]
                    .set_symbol("\u{25B2}") // ▲
                    .set_style(tail_style);
            }
        }

        // Top border row ┌──...──┐
        for dx in 0..bubble_w {
            let cx = bubble_x + dx;
            if in_bounds(cx, top_border_y, area) {
                let sym = if dx == 0 {
                    "\u{250C}" // ┌
                } else if dx == bubble_w - 1 {
                    "\u{2510}" // ┐
                } else {
                    "\u{2500}" // ─
                };
                buf[(cx, top_border_y)].set_symbol(sym).set_style(border_style);
            }
        }

        // Text row │text│
        {
            if in_bounds(bubble_x, text_y, area) {
                buf[(bubble_x, text_y)]
                    .set_symbol("\u{2502}") // │
                    .set_style(border_style);
            }
            for (ci, ch) in text.chars().enumerate() {
                let cx = bubble_x + 1 + ci as u16;
                if in_bounds(cx, text_y, area) {
                    buf[(cx, text_y)]
                        .set_symbol(&ch.to_string())
                        .set_style(text_style);
                }
            }
            let cx_right = bubble_x + bubble_w - 1;
            if in_bounds(cx_right, text_y, area) {
                buf[(cx_right, text_y)]
                    .set_symbol("\u{2502}") // │
                    .set_style(border_style);
            }
        }

        // Bottom border row └──...──┘
        let bottom_y = text_y + 1;
        for dx in 0..bubble_w {
            let cx = bubble_x + dx;
            if in_bounds(cx, bottom_y, area) {
                let sym = if dx == 0 {
                    "\u{2514}" // └
                } else if dx == bubble_w - 1 {
                    "\u{2518}" // ┘
                } else {
                    "\u{2500}" // ─
                };
                buf[(cx, bottom_y)].set_symbol(sym).set_style(border_style);
            }
        }
    }
}

// ---------------------------------------------------------------------------
// abbreviate_home / render_filter_empty_state
// ---------------------------------------------------------------------------

/// Replace the $HOME prefix in a path with `~` for compact display.
///
/// If the path does not start with the home directory (or $HOME is unset),
/// returns the full path as a string.
pub fn abbreviate_home(path: &std::path::Path) -> String {
    if let Ok(home) = std::env::var("HOME") {
        let home_path = std::path::Path::new(&home);
        if let Ok(stripped) = path.strip_prefix(home_path) {
            return format!("~/{}", stripped.display());
        }
    }
    path.display().to_string()
}

/// Render the empty-state overlay centered in the office interior.
///
/// Called when filtering is active (filter_path is Some) and the agent list is empty.
/// Renders three centered lines:
///   Line 1: "Filtering: ~/path/to/project" (ACCENT color)
///   Line 2: "No agents found" (DarkGray)
///   Line 3: "Tip: use --all to see all projects" (DarkGray, DIM)
fn render_filter_empty_state(area: Rect, buf: &mut Buffer, filter_path: &std::path::Path) {
    let abbreviated = abbreviate_home(filter_path);
    let line1 = format!("Filtering: {abbreviated}");
    let line2 = "No agents found";
    let line3 = "Tip: use --all to see all projects";

    // Interior: below back wall, above status bar, inside side walls
    let interior_y0 = area.top() + WALL_ROWS;
    let interior_y1 = area.bottom().saturating_sub(STATUS_BAR_ROWS);
    let interior_x0 = area.left() + WALL_COLS;
    let interior_x1 = area.right().saturating_sub(WALL_COLS);

    let interior_height = interior_y1.saturating_sub(interior_y0);
    let interior_width = interior_x1.saturating_sub(interior_x0);

    // Center the 3-line block vertically
    let center_y = interior_y0 + interior_height / 2;
    let line1_y = center_y.saturating_sub(1);
    let line2_y = center_y;
    let line3_y = center_y.saturating_add(1);

    let render_centered_line = |text: &str, y: u16, style: Style, buf: &mut Buffer| {
        let text_len = text.chars().count() as u16;
        let x0 = if text_len < interior_width {
            interior_x0 + (interior_width - text_len) / 2
        } else {
            interior_x0
        };
        for (ci, ch) in text.chars().enumerate() {
            let cx = x0 + ci as u16;
            if in_bounds(cx, y, area) {
                buf[(cx, y)].set_symbol(&ch.to_string()).set_style(style);
            }
        }
    };

    render_centered_line(
        &line1,
        line1_y,
        Style::default().fg(palette::ACCENT).add_modifier(Modifier::BOLD),
        buf,
    );
    render_centered_line(
        line2,
        line2_y,
        Style::default().fg(Color::DarkGray),
        buf,
    );
    render_centered_line(
        line3,
        line3_y,
        Style::default().fg(Color::DarkGray).add_modifier(Modifier::DIM),
        buf,
    );
}

// ---------------------------------------------------------------------------
// render_status_bar
// ---------------------------------------------------------------------------

/// Render the status bar in the bottom reserved row with agent counts,
/// status colors, and keyboard hint.
///
/// When `filter_path` is `Some`, shows project basename + agent count instead
/// of "Office Minions". When `filter_path` is `None`, renders v1.0 branding.
fn render_status_bar(
    area: Rect,
    buf: &mut Buffer,
    agents: &[AgentState],
    filter_path: Option<&std::path::Path>,
) {
    let status_y = area.bottom().saturating_sub(STATUS_BAR_ROWS);
    let x0 = area.left();
    let x1 = area.right();

    // Fill the entire row with STATUS_BAR_BG
    for x in x0..x1 {
        buf[(x, status_y)]
            .set_symbol(" ")
            .set_style(Style::default().bg(palette::STATUS_BAR_BG));
    }

    // Count agents by status
    let working = agents.iter().filter(|a| a.status == AgentStatus::Working).count();
    let waiting = agents.iter().filter(|a| a.status == AgentStatus::Waiting).count();
    let idle = agents.iter().filter(|a| a.status == AgentStatus::Idle).count();
    let error = agents.iter().filter(|a| a.status == AgentStatus::Error).count();
    let overflow = agents.len().saturating_sub(8);

    // Build spans
    let mut spans: Vec<Span> = Vec::new();

    // Title / branding span: project basename + count when filtering, "Office Minions" otherwise
    if let Some(fp) = filter_path {
        let basename = fp.file_name().and_then(|n| n.to_str()).unwrap_or("?");
        let count = agents.len();
        let agent_word = if count == 1 { "agent" } else { "agents" };
        spans.push(Span::styled(
            format!(" {basename} | {count} {agent_word} "),
            Style::default()
                .fg(palette::ACCENT)
                .add_modifier(Modifier::BOLD),
        ));
    } else {
        spans.push(Span::styled(
            " Office Minions ",
            Style::default()
                .fg(palette::ACCENT)
                .add_modifier(Modifier::BOLD),
        ));
    }
    spans.push(Span::styled("| ", Style::default().fg(Color::DarkGray)));
    spans.push(Span::styled(
        format!("{working} working"),
        Style::default().fg(palette::STATUS_WORKING),
    ));
    spans.push(Span::styled("  ", Style::default()));
    spans.push(Span::styled(
        format!("{waiting} waiting"),
        Style::default().fg(palette::STATUS_WAITING),
    ));
    spans.push(Span::styled("  ", Style::default()));
    spans.push(Span::styled(
        format!("{idle} idle"),
        Style::default().fg(palette::STATUS_IDLE),
    ));
    if error > 0 {
        spans.push(Span::styled("  ", Style::default()));
        spans.push(Span::styled(
            format!("{error} error"),
            Style::default().fg(palette::STATUS_ERROR),
        ));
    }
    if overflow > 0 {
        spans.push(Span::styled("  ", Style::default()));
        spans.push(Span::styled(
            format!("+{overflow} more"),
            Style::default().fg(Color::DarkGray),
        ));
    }
    spans.push(Span::styled("  ", Style::default()));
    spans.push(Span::styled("| q:quit", Style::default().fg(Color::DarkGray)));

    let line = Line::from(spans);
    let status_rect = Rect {
        x: x0,
        y: status_y,
        width: x1 - x0,
        height: 1,
    };
    line.render(status_rect, buf);
}

// ---------------------------------------------------------------------------
// Utility
// ---------------------------------------------------------------------------

/// Check if (x, y) is inside the buffer area bounds.
#[inline]
fn in_bounds(x: u16, y: u16, area: Rect) -> bool {
    x >= area.left() && x < area.right() && y >= area.top() && y < area.bottom()
}

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    /// Verify that the layout constants are set to the correct 7x7 values.
    #[test]
    fn test_layout_constants_7x7() {
        assert_eq!(SLOT_WIDTH, 13, "SLOT_WIDTH should be 13 for 7-wide sprites");
        assert_eq!(CLUSTER_WIDTH, 52, "CLUSTER_WIDTH should be 52 for 7-wide sprites");
        assert_eq!(LABEL_OFFSET, 7, "LABEL_OFFSET should be 7 for 7-tall sprites");
    }

    /// Verify that the cluster fits within MIN_WIDTH (60 cols) when side walls are accounted for.
    #[test]
    fn test_cluster_fits_min_width() {
        // MIN_WIDTH = 60, WALL_COLS = 2 on each side => interior = 56 cols
        // CLUSTER_WIDTH = 52 must fit in 56 (with 2 padding on each side in render_furniture)
        const MIN_WIDTH: u16 = 60;
        let cluster_total = std::hint::black_box(CLUSTER_WIDTH + 2 * WALL_COLS);
        assert!(
            cluster_total <= MIN_WIDTH,
            "CLUSTER_WIDTH ({CLUSTER_WIDTH}) + 2*WALL_COLS ({}) = {} exceeds MIN_WIDTH ({MIN_WIDTH})",
            2 * WALL_COLS,
            cluster_total
        );
    }
}
