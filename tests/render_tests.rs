use office_minions::app::{AgentState, AgentStatus, App, AppState, ToolActivity, WalkState};
use office_minions::render::office::{
    anchor_to_label_row, anchor_to_sprite_origin, activity_pads, desk_anchor, AnchorTarget,
    GridPos,
};
use office_minions::render::sprites;
use ratatui::{buffer::Buffer, layout::Rect, widgets::Widget};
use std::time::Instant;

// ---------------------------------------------------------------------------
// Speech bubble rendering tests (Phase 3 Plan 02)
// ---------------------------------------------------------------------------

/// Collect all symbols in a rectangular region of the buffer
fn buf_region_symbols(buf: &Buffer, x0: u16, y0: u16, x1: u16, y1: u16) -> Vec<String> {
    let mut syms = Vec::new();
    for y in y0..y1 {
        for x in x0..x1 {
            syms.push(buf[(x, y)].symbol().to_string());
        }
    }
    syms
}

/// Create a 5-agent array where the 5th (index 4) is the one with the bubble.
/// Index 4 is a bottom-row agent (sprite_y ~14 in 24-row buffer), so the bubble
/// has room to render above it without hitting wall rows.
fn make_agents_with_bubble_at_slot4(text: &str, ticks: u8) -> Vec<AgentState> {
    // Fill slots 0-3 with dummy agents, bubble agent at slot 4
    let mut agents: Vec<AgentState> = (0..4)
        .map(|i| AgentState::new(format!("dummy-{i}"), AgentStatus::Idle))
        .collect();
    let mut bubble_agent = AgentState::new("proj".to_string(), AgentStatus::Working);
    bubble_agent.bubble_text = Some(text.to_string());
    bubble_agent.bubble_ticks = ticks;
    agents.push(bubble_agent);
    agents
}

#[test]
fn test_bubble_renders_frame() {
    // Agent at bottom-row slot (index 4) with a bubble should render box-drawing frame chars
    let agents = make_agents_with_bubble_at_slot4("hacking away!", 30);

    let mut buf = make_buf(80, 24);
    office_minions::render::office::render_office(*buf.area(), &mut buf, &agents, None);
    let text = buf_text(&buf);
    // Box-drawing chars: ┌ ┐ ─ │ (vertical bar is bubble-specific; whiteboard uses ┌┐└┘─ but not │)
    let has_vertical_bar = text.contains('\u{2502}'); // │
    assert!(has_vertical_bar, "Buffer should contain vertical bar │ from speech bubble frame");
}

#[test]
fn test_bubble_text_above_sprite() {
    let agents = make_agents_with_bubble_at_slot4("hacking away!", 30);

    let mut buf = make_buf(80, 24);
    office_minions::render::office::render_office(*buf.area(), &mut buf, &agents, None);
    let text = buf_text(&buf);
    assert!(
        text.contains("hacking away!"),
        "Buffer should contain the bubble text 'hacking away!'"
    );
}

#[test]
fn test_bubble_truncation() {
    // Text longer than 16 chars — only first 16 chars should appear
    let long_text = "abcdefghijklmnopqrstuvwxyz"; // 26 chars
    let agents = make_agents_with_bubble_at_slot4(long_text, 30);

    let mut buf = make_buf(80, 24);
    office_minions::render::office::render_office(*buf.area(), &mut buf, &agents, None);
    let text = buf_text(&buf);
    // Should contain first 16 chars but not the 17th onward
    assert!(
        text.contains("abcdefghijklmnop"),
        "Buffer should contain first 16 chars of truncated text"
    );
    assert!(
        !text.contains("abcdefghijklmnopq"),
        "Buffer should NOT contain text beyond 16 chars"
    );
}

#[test]
fn test_bubble_no_wall_corruption() {
    // Bubble on top-row agent (slot 0) — should not corrupt wall rows.
    // The vertical bar │ (U+2502) is NOT used by the whiteboard, so its presence
    // in wall rows would indicate bubble corruption.
    let mut agent = AgentState::new("proj".to_string(), AgentStatus::Working);
    agent.bubble_text = Some("hacking!".to_string());
    agent.bubble_ticks = 30;

    let mut buf = make_buf(80, 24);
    office_minions::render::office::render_office(*buf.area(), &mut buf, &[agent], None);

    // Check rows 0..3 (WALL_ROWS) for vertical bar which only bubbles would write
    let area = *buf.area();
    let wall_rows_end = area.top() + 3;
    let syms = buf_region_symbols(&buf, area.left(), area.top(), area.right(), wall_rows_end);
    let has_vertical_bar = syms.iter().any(|s| s == "\u{2502}");
    assert!(
        !has_vertical_bar,
        "Wall rows (y 0..3) should not contain bubble vertical bar chars (would indicate bubble corruption)"
    );
}

#[test]
fn test_bubble_tail_char() {
    // The tail character ▼ (U+25BC) should appear in the buffer (bottom-row agent)
    let agents = make_agents_with_bubble_at_slot4("testing!", 30);

    let mut buf = make_buf(80, 24);
    office_minions::render::office::render_office(*buf.area(), &mut buf, &agents, None);
    let text = buf_text(&buf);
    assert!(
        text.contains('\u{25BC}'),
        "Buffer should contain the bubble tail char ▼ (U+25BC)"
    );
}

#[test]
fn test_bubble_not_rendered_when_ticks_zero() {
    // Bubble with ticks=0 should not render any bubble chars
    // Use bottom-row agent so the only reason no bubble shows is ticks=0
    let agents = make_agents_with_bubble_at_slot4("should not show", 0);

    let mut buf = make_buf(80, 24);
    office_minions::render::office::render_office(*buf.area(), &mut buf, &agents, None);
    let text = buf_text(&buf);
    assert!(
        !text.contains("should not show"),
        "Bubble text should not render when bubble_ticks is 0"
    );
}

// Helper: create an empty buffer of a given size
fn make_buf(w: u16, h: u16) -> Buffer {
    Buffer::empty(Rect::new(0, 0, w, h))
}

// Helper: collect all text from a buffer into a single string
fn buf_text(buf: &Buffer) -> String {
    let area = *buf.area();
    let mut out = String::new();
    for y in area.top()..area.bottom() {
        for x in area.left()..area.right() {
            out.push_str(buf[(x, y)].symbol());
        }
    }
    out
}

fn row_text(buf: &Buffer, y: u16) -> String {
    let area = *buf.area();
    let mut out = String::new();
    for x in area.left()..area.right() {
        out.push_str(buf[(x, y)].symbol());
    }
    out
}

fn find_text(buf: &Buffer, needle: &str) -> Vec<(u16, u16)> {
    let area = *buf.area();
    let mut matches = Vec::new();
    for y in area.top()..area.bottom() {
        let text = row_text(buf, y);
        let mut start = 0usize;
        while let Some(offset) = text[start..].find(needle) {
            matches.push((start as u16 + offset as u16, y));
            start += offset + 1;
        }
    }
    matches
}

fn count_sprite_symbol_matches(
    buf: &Buffer,
    sprite: &sprites::Sprite,
    x0: u16,
    y0: u16,
) -> usize {
    let area = *buf.area();
    let mut matches = 0usize;
    for (row, cells) in sprite.iter().enumerate() {
        for (col, (sym, _, _)) in cells.iter().enumerate() {
            if *sym == " " {
                continue;
            }
            let x = x0 + col as u16;
            let y = y0 + row as u16;
            if x >= area.right() || y >= area.bottom() {
                continue;
            }
            if buf[(x, y)].symbol() == *sym {
                matches += 1;
            }
        }
    }
    matches
}

// ---------------------------------------------------------------------------
// too_small renderer tests
// ---------------------------------------------------------------------------

#[test]
fn test_too_small_contains_cramped() {
    let mut buf = make_buf(40, 15);
    office_minions::render::too_small::render_too_small(*buf.area(), &mut buf, 40, 15);
    let text = buf_text(&buf);
    assert!(
        text.contains("cramped"),
        "too_small should contain 'cramped', got: {text:?}"
    );
}

#[test]
fn test_too_small_shows_current_dimensions() {
    let mut buf = make_buf(40, 15);
    office_minions::render::too_small::render_too_small(*buf.area(), &mut buf, 40, 15);
    let text = buf_text(&buf);
    assert!(
        text.contains("40"),
        "too_small should show current width '40', got: {text:?}"
    );
    assert!(
        text.contains("15"),
        "too_small should show current height '15', got: {text:?}"
    );
}

#[test]
fn test_too_small_shows_required_dimensions() {
    let mut buf = make_buf(40, 15);
    office_minions::render::too_small::render_too_small(*buf.area(), &mut buf, 40, 15);
    let text = buf_text(&buf);
    assert!(
        text.contains("60") && text.contains("20"),
        "too_small should show required dimensions '60x20', got: {text:?}"
    );
}

// ---------------------------------------------------------------------------
// office renderer tests
// ---------------------------------------------------------------------------

#[test]
fn test_office_checkerboard_alternates_colors() {
    let mut buf = make_buf(80, 24);
    office_minions::render::office::render_office(*buf.area(), &mut buf, &[], None);
    // Check the floor area — pick a row well inside the floor (row 3 from top)
    // Adjacent floor cells must have different background colors
    let area = *buf.area();
    let floor_y = area.top() + 3;
    let floor_x_start = area.left() + 2;
    let cell_a = buf[(floor_x_start, floor_y)].style();
    let cell_b = buf[(floor_x_start + 1, floor_y)].style();
    assert_ne!(
        cell_a.bg, cell_b.bg,
        "Adjacent checkerboard cells must have different background colors"
    );
}

#[test]
fn test_office_floor_uses_palette_colors() {
    use office_minions::palette;
    use ratatui::style::Color;

    let mut buf = make_buf(80, 24);
    office_minions::render::office::render_office(*buf.area(), &mut buf, &[], None);
    // Gather all unique background colors used in the floor area
    let area = *buf.area();
    let floor_y = area.top() + 3;
    let mut colors_found: Vec<Option<Color>> = Vec::new();
    for x in (area.left() + 2)..(area.right() - 2) {
        let bg = buf[(x, floor_y)].style().bg;
        if !colors_found.contains(&bg) {
            colors_found.push(bg);
        }
    }
    assert!(
        colors_found.contains(&Some(palette::FLOOR_LIGHT)),
        "Floor must use FLOOR_LIGHT color, found: {colors_found:?}"
    );
    assert!(
        colors_found.contains(&Some(palette::FLOOR_DARK)),
        "Floor must use FLOOR_DARK color, found: {colors_found:?}"
    );
}

// ---------------------------------------------------------------------------
// splash renderer tests
// ---------------------------------------------------------------------------

#[test]
fn test_splash_contains_office_minions() {
    let mut buf = make_buf(80, 24);
    office_minions::render::splash::render_splash(*buf.area(), &mut buf);
    let text = buf_text(&buf);
    assert!(
        text.contains("Office") || text.contains("OFFICE"),
        "Splash should contain 'Office', got some text in buffer"
    );
    assert!(
        text.contains("Minions") || text.contains("MINIONS"),
        "Splash should contain 'Minions', got some text in buffer"
    );
}

// ---------------------------------------------------------------------------
// Widget dispatch tests
// ---------------------------------------------------------------------------

#[test]
fn test_widget_small_area_shows_too_small() {
    // 40x15 is below the 60x20 size guard
    let mut buf = make_buf(40, 15);
    let app = App::default(); // Splash state
    let widget: &App = &app;
    widget.render(*buf.area(), &mut buf);
    let text = buf_text(&buf);
    assert!(
        text.contains("cramped"),
        "Widget with small area should show too_small content, got: {text:?}"
    );
}

#[test]
fn test_widget_large_area_office_state_shows_office() {
    // 80x24 is above the 60x20 size guard — should show office content, not too_small
    let mut buf = make_buf(80, 24);
    let mut app = App::default();
    app.state = AppState::Office;
    let widget: &App = &app;
    widget.render(*buf.area(), &mut buf);
    let text = buf_text(&buf);
    assert!(
        !text.contains("cramped"),
        "Widget with large area in Office state should NOT show too_small, got: {text:?}"
    );
}

#[test]
fn test_widget_large_area_splash_state_does_not_show_too_small() {
    // 80x24 with Splash state — should render splash, not too_small
    let mut buf = make_buf(80, 24);
    let app = App::with_splash_start(Instant::now());
    let widget: &App = &app;
    widget.render(*buf.area(), &mut buf);
    let text = buf_text(&buf);
    assert!(
        !text.contains("cramped"),
        "Widget with large area in Splash state should NOT show too_small"
    );
}

// ---------------------------------------------------------------------------
// Sprite / pose tests (Phase 3 — replaces PERSONAS with POSES)
// ---------------------------------------------------------------------------

#[test]
fn test_pose_count() {
    use office_minions::render::sprites::{POSES, TOTAL_PERSONA_COUNT};
    assert_eq!(
        POSES.len(),
        TOTAL_PERSONA_COUNT,
        "Must have one pose set per persona"
    );
    assert_eq!(POSES[0].len(), 3, "Each persona must have exactly 3 poses");
}

#[test]
fn test_blink_pose_count() {
    use office_minions::render::sprites::{BLINK_POSES, TOTAL_PERSONA_COUNT};
    assert_eq!(
        BLINK_POSES.len(),
        TOTAL_PERSONA_COUNT,
        "Must have one blink pose set per persona"
    );
    assert_eq!(BLINK_POSES[0].len(), 3, "Each persona must have exactly 3 blink poses");
}

#[test]
fn test_sprite_7x7_coverage() {
    use office_minions::render::sprites::{render_sprite, POSES, SPRITE_DIM};
    let mut buf = make_buf(10, 10);
    render_sprite(&POSES[0][0], 0, 0, &mut buf);
    // Count non-space symbols in the full 7x7 region
    let mut non_space = 0usize;
    for y in 0..SPRITE_DIM as u16 {
        for x in 0..SPRITE_DIM as u16 {
            if buf[(x, y)].symbol() != " " {
                non_space += 1;
            }
        }
    }
    assert!(
        non_space >= 12,
        "Sprite 0/0 should have at least 12 non-space symbols in the 7x7 area, got {non_space}"
    );
}

#[test]
fn test_status_tint_working() {
    use office_minions::app::AgentStatus;
    use office_minions::palette;
    use office_minions::render::sprites::status_style;
    use ratatui::style::Color;

    let style = status_style(&AgentStatus::Working);
    assert_eq!(
        style.fg,
        Some(Color::Rgb(0x40, 0xE0, 0x60)),
        "Working status should have STATUS_WORKING green fg"
    );
    // Verify it matches the palette constant
    assert_eq!(
        style.fg,
        Some(palette::STATUS_WORKING),
        "Working status fg must match palette::STATUS_WORKING"
    );
}

#[test]
fn test_status_tint_idle() {
    use office_minions::app::AgentStatus;
    use office_minions::render::sprites::status_style;
    use ratatui::style::Modifier;

    let style = status_style(&AgentStatus::Idle);
    assert!(
        style.add_modifier.contains(Modifier::DIM),
        "Idle status must include Modifier::DIM"
    );
}

#[test]
fn test_status_tint_error() {
    use office_minions::app::AgentStatus;
    use office_minions::palette;
    use office_minions::render::sprites::status_style;
    use ratatui::style::Color;

    let style = status_style(&AgentStatus::Error);
    assert_eq!(
        style.fg,
        Some(Color::Rgb(0xE0, 0x40, 0x40)),
        "Error status should have STATUS_ERROR red fg"
    );
    assert_eq!(
        style.fg,
        Some(palette::STATUS_ERROR),
        "Error status fg must match palette::STATUS_ERROR"
    );
}

#[test]
fn test_poses_distinct() {
    use office_minions::render::sprites::{POSES, SPRITE_DIM, TOTAL_PERSONA_COUNT};
    // For each persona, each pose pair must differ in at least 2 cells
    for persona in 0..TOTAL_PERSONA_COUNT {
        for pose_a in 0..3 {
            for pose_b in (pose_a + 1)..3 {
                let mut diff_count = 0usize;
                for row in 0..SPRITE_DIM {
                    for col in 0..SPRITE_DIM {
                        let (sym_a, fg_a, _) = POSES[persona][pose_a][row][col];
                        let (sym_b, fg_b, _) = POSES[persona][pose_b][row][col];
                        if sym_a != sym_b || fg_a != fg_b {
                            diff_count += 1;
                        }
                    }
                }
                assert!(
                    diff_count >= 2,
                    "Persona {persona} poses {pose_a} and {pose_b} must differ in at least 2 cells, got {diff_count}"
                );
            }
        }
    }
}

#[test]
fn test_blink_pose_differs() {
    use office_minions::render::sprites::{
        BLINK_POSES, EYE_COL_L, EYE_COL_R, EYE_ROW, POSES, TOTAL_PERSONA_COUNT,
    };
    // Blink poses should differ from base poses in eye cells at EYE_ROW, EYE_COL_L and EYE_COL_R (7x7 layout)
    for persona in 0..TOTAL_PERSONA_COUNT {
        for pose in 0..3 {
            let base_eye_l = POSES[persona][pose][EYE_ROW][EYE_COL_L];
            let blink_eye_l = BLINK_POSES[persona][pose][EYE_ROW][EYE_COL_L];
            let base_eye_r = POSES[persona][pose][EYE_ROW][EYE_COL_R];
            let blink_eye_r = BLINK_POSES[persona][pose][EYE_ROW][EYE_COL_R];
            let left_differs = base_eye_l.0 != blink_eye_l.0;
            let right_differs = base_eye_r.0 != blink_eye_r.0;
            assert!(
                left_differs || right_differs,
                "Persona {persona} pose {pose}: blink pose must differ from base in eye cells (row {EYE_ROW}, col {EYE_COL_L} or col {EYE_COL_R})"
            );
        }
    }
}

#[test]
fn test_pose_sprite_helper() {
    use office_minions::render::sprites::{pose_sprite, BLINK_POSES, POSES, TOTAL_PERSONA_COUNT};
    // Non-blinking returns same content as POSES
    let sprite = pose_sprite(0, 0, false);
    assert_eq!(sprite, &POSES[0][0], "Non-blinking pose_sprite should return POSES[0][0]");
    // Blinking returns same content as BLINK_POSES
    let blink_sprite = pose_sprite(0, 0, true);
    assert_eq!(blink_sprite, &BLINK_POSES[0][0], "Blinking pose_sprite should return BLINK_POSES[0][0]");
    // Out-of-bounds clamping
    let clamped = pose_sprite(999, 10, false);
    assert_eq!(
        clamped,
        &POSES[TOTAL_PERSONA_COUNT - 1][2],
        "Out-of-bounds pose_sprite should clamp to the last persona and pose"
    );
}

#[test]
fn test_personas_visually_distinct() {
    use office_minions::render::sprites::{POSES, SPRITE_DIM, TOTAL_PERSONA_COUNT};

    // For each pair of personas (using idle pose 0), count cells that differ
    for i in 0..TOTAL_PERSONA_COUNT {
        for j in (i + 1)..TOTAL_PERSONA_COUNT {
            let mut diff_count = 0usize;
            for row in 0..SPRITE_DIM {
                for col in 0..SPRITE_DIM {
                    let (sym_i, fg_i, _bg_i) = POSES[i][0][row][col];
                    let (sym_j, fg_j, _bg_j) = POSES[j][0][row][col];
                    if sym_i != sym_j || fg_i != fg_j {
                        diff_count += 1;
                    }
                }
            }
            assert!(
                diff_count >= 3,
                "Persona {i} and persona {j} must differ in at least 3 cells, got {diff_count}"
            );
        }
    }
}

// ---------------------------------------------------------------------------
// Phase 2: Furniture, agent placement, labels, status bar tests
// ---------------------------------------------------------------------------

// Helper: create an AgentState for tests
fn make_agent(name: &str, status: AgentStatus) -> AgentState {
    AgentState::new(name.to_string(), status)
}

#[test]
fn moving_agent_renders_at_walk_anchor() {
    let walk_anchor = activity_pads()[5];
    let mut agent = make_agent("walk-render", AgentStatus::Working);
    agent.persona = 0;
    agent.desk_slot = 0;
    agent.walk_anchor = walk_anchor;
    agent.activity = ToolActivity::Running;
    agent.status = AgentStatus::Working;
    agent.walk = Some(WalkState {
        target: AnchorTarget::ActivityPad(5),
        path: vec![desk_anchor(0), walk_anchor],
        next_idx: 1,
        ticks_until_step: 2,
        frame: 1,
        pending_target: None,
        pending_ticks: 0,
    });

    let mut buf = make_buf(80, 24);
    office_minions::render::office::render_office(*buf.area(), &mut buf, &[agent], None);

    let sprite = sprites::walk_sprite(0, 1);
    let (walk_x, walk_y) = anchor_to_sprite_origin(*buf.area(), walk_anchor);
    let (desk_x, desk_y) = anchor_to_sprite_origin(*buf.area(), desk_anchor(0));
    let walk_matches = count_sprite_symbol_matches(&buf, sprite, walk_x, walk_y);
    let desk_matches = count_sprite_symbol_matches(&buf, sprite, desk_x, desk_y);

    assert!(
        walk_matches >= 10,
        "Expected the walking sprite at the live anchor, found only {walk_matches} matching cells"
    );
    assert!(
        walk_matches > desk_matches + 4,
        "Expected more sprite matches at walk anchor ({walk_matches}) than the desk slot ({desk_matches})"
    );
}

#[test]
fn moving_bubble_and_label_follow_anchor() {
    let walk_anchor = GridPos { x: -11, y: 10 };
    let mut agent = make_agent("edge-case", AgentStatus::Working);
    agent.desk_slot = 7;
    agent.walk_anchor = walk_anchor;
    agent.activity = ToolActivity::Running;
    agent.status = AgentStatus::Working;
    agent.bubble_text = Some("follow-anchor".to_string());
    agent.bubble_ticks = 10;
    agent.walk = Some(WalkState {
        target: AnchorTarget::ActivityPad(0),
        path: vec![desk_anchor(7), walk_anchor],
        next_idx: 1,
        ticks_until_step: 2,
        frame: 0,
        pending_target: None,
        pending_ticks: 0,
    });

    let mut buf = make_buf(80, 24);
    office_minions::render::office::render_office(*buf.area(), &mut buf, &[agent], None);

    let label = "edge-cas";
    let label_matches = find_text(&buf, label);
    assert_eq!(label_matches.len(), 1, "Expected one visible moving label");
    let (label_x, label_y) = label_matches[0];
    assert_eq!(
        label_y,
        anchor_to_label_row(*buf.area(), walk_anchor),
        "Label should render on the live anchor row"
    );
    assert!(
        label_x >= 2 && label_x + label.len() as u16 <= buf.area().right().saturating_sub(2),
        "Label should stay inside the office interior, found at x={label_x}"
    );

    let bubble_matches = find_text(&buf, "follow-anchor");
    assert_eq!(bubble_matches.len(), 1, "Expected one visible moving speech bubble");
    let (bubble_x, bubble_y) = bubble_matches[0];
    let (_, sprite_y) = anchor_to_sprite_origin(*buf.area(), walk_anchor);
    assert!(
        bubble_y + 2 < sprite_y || bubble_y > sprite_y + 7,
        "Bubble text should stay attached above or below the moved sprite, got row {bubble_y} for sprite_y {sprite_y}"
    );
    assert!(
        bubble_x >= 2
            && bubble_x + "follow-anchor".len() as u16 <= buf.area().right().saturating_sub(2),
        "Bubble should stay inside the office interior, found at x={bubble_x}"
    );
    assert!(
        bubble_y >= 3 && bubble_y < buf.area().bottom().saturating_sub(1),
        "Bubble should stay off the wall rows and status bar, found at y={bubble_y}"
    );
}

#[test]
fn walking_uses_walk_sprite_and_no_blink() {
    let walk_anchor = activity_pads()[2];
    let mut agent = make_agent("walk-blink", AgentStatus::Working);
    agent.persona = 3;
    agent.desk_slot = 1;
    agent.walk_anchor = walk_anchor;
    agent.activity = ToolActivity::Running;
    agent.status = AgentStatus::Working;
    agent.is_blinking = true;
    agent.walk = Some(WalkState {
        target: AnchorTarget::ActivityPad(2),
        path: vec![desk_anchor(1), walk_anchor],
        next_idx: 1,
        ticks_until_step: 2,
        frame: 1,
        pending_target: None,
        pending_ticks: 0,
    });

    let mut buf = make_buf(80, 24);
    office_minions::render::office::render_office(*buf.area(), &mut buf, &[agent], None);

    let (sprite_x, sprite_y) = anchor_to_sprite_origin(*buf.area(), walk_anchor);
    let walk_matches =
        count_sprite_symbol_matches(&buf, sprites::walk_sprite(3, 1), sprite_x, sprite_y);
    let blink_matches =
        count_sprite_symbol_matches(&buf, sprites::pose_sprite(3, 1, true), sprite_x, sprite_y);

    assert!(
        walk_matches >= 10,
        "Expected to match the walk frame at the live anchor, found only {walk_matches} cells"
    );
    assert!(
        walk_matches > blink_matches,
        "Walking render should prefer walk frames over blink pose frames ({walk_matches} vs {blink_matches})"
    );
}

#[test]
fn test_full_office_render_7x7_multiple_agents() {
    let mut agents = vec![
        make_agent("alpha-one", AgentStatus::Working),
        make_agent("bravo-two", AgentStatus::Idle),
        make_agent("charlie-three", AgentStatus::Waiting),
    ];
    agents[0].persona = 0;
    agents[1].persona = 15;
    agents[2].persona = 30;

    let mut buf = make_buf(80, 24);
    office_minions::render::office::render_office(*buf.area(), &mut buf, &agents, None);

    let sprite_x_positions = [14u16, 27u16, 40u16];
    for sprite_x in sprite_x_positions {
        let mut non_space = 0usize;
        for y in 0..7u16 {
            for x in sprite_x..(sprite_x + 7) {
                if buf[(x, y)].symbol() != " " {
                    non_space += 1;
                }
            }
        }
        assert!(
            non_space >= 12,
            "Expected a visible 7x7 sprite near x={sprite_x}, found {non_space} non-space cells"
        );
    }

    let text = buf_text(&buf);
    assert!(text.contains("alpha-on"));
    assert!(text.contains("bravo-tw"));
    assert!(text.contains("charlie-"));
}

#[test]
fn test_furniture_renders_desks() {
    use office_minions::palette;

    let mut buf = make_buf(80, 24);
    office_minions::render::office::render_office(*buf.area(), &mut buf, &[], None);
    // Scan the full buffer for any cell with DESK_SURFACE bg color
    let area = *buf.area();
    let mut desk_cells = 0usize;
    for y in area.top()..area.bottom() {
        for x in area.left()..area.right() {
            if buf[(x, y)].style().bg == Some(palette::DESK_SURFACE) {
                desk_cells += 1;
            }
        }
    }
    assert!(
        desk_cells >= 4,
        "Office should have at least 4 cells with DESK_SURFACE background, found {desk_cells}"
    );
}

#[test]
fn test_furniture_renders_whiteboard() {
    use office_minions::palette;

    let mut buf = make_buf(80, 24);
    office_minions::render::office::render_office(*buf.area(), &mut buf, &[], None);
    // Scan the back wall rows for WHITEBOARD color (bg or fg)
    let area = *buf.area();
    let mut wb_cells = 0usize;
    for y in area.top()..area.top() + 4 {
        for x in area.left()..area.right() {
            let style = buf[(x, y)].style();
            if style.bg == Some(palette::WHITEBOARD) || style.fg == Some(palette::WHITEBOARD) {
                wb_cells += 1;
            }
        }
    }
    assert!(
        wb_cells >= 4,
        "Whiteboard should occupy at least 4 cells in the back wall area, found {wb_cells}"
    );
}

#[test]
fn test_furniture_renders_plant() {
    use office_minions::palette;

    let mut buf = make_buf(80, 24);
    office_minions::render::office::render_office(*buf.area(), &mut buf, &[], None);
    // Scan buffer for any cell with PLANT_GREEN fg
    let area = *buf.area();
    let mut plant_cells = 0usize;
    for y in area.top()..area.bottom() {
        for x in area.left()..area.right() {
            if buf[(x, y)].style().fg == Some(palette::PLANT_GREEN) {
                plant_cells += 1;
            }
        }
    }
    assert!(
        plant_cells >= 1,
        "Office should have at least 1 cell with PLANT_GREEN fg, found {plant_cells}"
    );
}

#[test]
fn test_agent_sprite_at_desk() {
    let agent = make_agent("my-project", AgentStatus::Working);
    let mut buf = make_buf(80, 24);
    office_minions::render::office::render_office(*buf.area(), &mut buf, &[agent], None);
    // Scan the entire buffer for non-space symbols (sprite was rendered somewhere)
    let area = *buf.area();
    let mut non_space = 0usize;
    for y in area.top()..area.bottom() {
        for x in area.left()..area.right() {
            if buf[(x, y)].symbol() != " " {
                non_space += 1;
            }
        }
    }
    // With an agent present, there should be non-space sprite characters visible
    assert!(
        non_space >= 5,
        "Office with an agent should have at least 5 non-space cells (sprite), found {non_space}"
    );
}

#[test]
fn test_agent_label_rendered() {
    let agent = make_agent("my-project", AgentStatus::Working);
    let mut buf = make_buf(80, 24);
    office_minions::render::office::render_office(*buf.area(), &mut buf, &[agent], None);
    // Scan buffer text for label (truncated to 8 chars = "my-proje")
    let text = buf_text(&buf);
    assert!(
        text.contains("my-proje"),
        "Buffer should contain truncated agent label 'my-proje', text snippet: {:?}",
        &text[..text.len().min(200)]
    );
}

#[test]
fn test_agent_working_tint() {
    use office_minions::render::sprites::status_glow_color;

    let agent = make_agent("test-proj", AgentStatus::Working);
    let mut buf = make_buf(80, 24);
    office_minions::render::office::render_office(*buf.area(), &mut buf, &[agent], None);
    let expected_glow = status_glow_color(&AgentStatus::Working);
    let area = *buf.area();
    let mut glowing_cells = 0usize;
    for y in area.top()..area.bottom() {
        for x in area.left()..area.right() {
            if buf[(x, y)].style().bg == expected_glow {
                glowing_cells += 1;
            }
        }
    }
    assert!(
        glowing_cells >= 1,
        "Working agent should produce at least 1 cell with the working glow background, found {glowing_cells}"
    );
}

#[test]
fn test_agent_idle_tint() {
    use ratatui::style::Modifier;

    let agent = make_agent("idle-proj", AgentStatus::Idle);
    let mut buf = make_buf(80, 24);
    office_minions::render::office::render_office(*buf.area(), &mut buf, &[agent], None);
    // Find cells with DIM modifier anywhere in the buffer
    let area = *buf.area();
    let mut dim_cells = 0usize;
    for y in area.top()..area.bottom() {
        for x in area.left()..area.right() {
            if buf[(x, y)].style().add_modifier.contains(Modifier::DIM) {
                dim_cells += 1;
            }
        }
    }
    assert!(
        dim_cells >= 1,
        "Idle agent should produce at least 1 cell with DIM modifier, found {dim_cells}"
    );
}

#[test]
fn test_status_bar_quit_hint() {
    let mut buf = make_buf(80, 24);
    office_minions::render::office::render_office(*buf.area(), &mut buf, &[], None);
    // Check the last row for "q:quit"
    let area = *buf.area();
    let last_y = area.bottom() - 1;
    let mut row_text = String::new();
    for x in area.left()..area.right() {
        row_text.push_str(buf[(x, last_y)].symbol());
    }
    assert!(
        row_text.contains("q:quit"),
        "Status bar should contain 'q:quit', got: {row_text:?}"
    );
}

#[test]
fn test_status_bar_working_count() {
    let agents = vec![
        make_agent("proj-a", AgentStatus::Working),
        make_agent("proj-b", AgentStatus::Working),
    ];
    let mut buf = make_buf(80, 24);
    office_minions::render::office::render_office(*buf.area(), &mut buf, &agents, None);
    // Check the last row for "2 working"
    let area = *buf.area();
    let last_y = area.bottom() - 1;
    let mut row_text = String::new();
    for x in area.left()..area.right() {
        row_text.push_str(buf[(x, last_y)].symbol());
    }
    assert!(
        row_text.contains("2 working"),
        "Status bar should contain '2 working', got: {row_text:?}"
    );
}

#[test]
fn test_status_bar_overflow() {
    // 10 agents — only first 8 are rendered, so "+2 more" appears
    let agents: Vec<AgentState> = (0..10)
        .map(|i| make_agent(&format!("project-{i:02}"), AgentStatus::Working))
        .collect();
    let mut buf = make_buf(80, 24);
    office_minions::render::office::render_office(*buf.area(), &mut buf, &agents, None);
    // Check the last row for "+2 more"
    let area = *buf.area();
    let last_y = area.bottom() - 1;
    let mut row_text = String::new();
    for x in area.left()..area.right() {
        row_text.push_str(buf[(x, last_y)].symbol());
    }
    assert!(
        row_text.contains("+2 more"),
        "Status bar should contain '+2 more' when 10 agents provided, got: {row_text:?}"
    );
}

#[test]
fn test_floor_not_tinted_under_sprite() {
    use office_minions::palette;

    let agent = make_agent("floor-test", AgentStatus::Idle);
    let mut buf = make_buf(80, 24);
    office_minions::render::office::render_office(*buf.area(), &mut buf, &[agent], None);
    // Floor cells should still be FLOOR_LIGHT or FLOOR_DARK somewhere in the floor area
    let area = *buf.area();
    let mut floor_correct = 0usize;
    for y in (area.top() + 3)..(area.bottom() - 1) {
        for x in (area.left() + 2)..(area.right() - 2) {
            let style = buf[(x, y)].style();
            if style.bg == Some(palette::FLOOR_LIGHT) || style.bg == Some(palette::FLOOR_DARK) {
                floor_correct += 1;
            }
        }
    }
    assert!(
        floor_correct >= 10,
        "Floor should have at least 10 cells with correct FLOOR_LIGHT/FLOOR_DARK colors even with agent present, found {floor_correct}"
    );
}

#[test]
fn office_map_blocks_furniture_cells() {
    use office_minions::render::office::{GridPos, OfficeMap};

    let map = OfficeMap::from_layout();

    for blocked in [
        GridPos { x: -12, y: 0 },
        GridPos { x: 0, y: 2 },
        GridPos { x: 28, y: 5 },
        GridPos { x: -11, y: 1 },
        GridPos { x: -11, y: 16 },
    ] {
        assert!(
            !map.walkable.contains(&blocked),
            "Expected {blocked:?} to be blocked by office geometry"
        );
    }
}

#[test]
fn office_map_anchors_walkable() {
    use office_minions::render::office::{activity_pads, desk_anchor, OfficeMap};

    let map = OfficeMap::from_layout();

    for slot_idx in 0..8 {
        let anchor = desk_anchor(slot_idx);
        assert!(
            map.walkable.contains(&anchor),
            "Desk anchor {slot_idx} at {anchor:?} should be walkable"
        );
        assert_eq!(map.desk_anchors[slot_idx], anchor);
    }

    for (pad_idx, pad) in activity_pads().into_iter().enumerate() {
        assert!(
            map.walkable.contains(&pad),
            "Activity pad {pad_idx} at {pad:?} should be walkable"
        );
        assert_eq!(map.activity_pads[pad_idx], pad);
    }
}

#[test]
fn office_map_neighbors_cardinal_only() {
    use office_minions::render::office::{activity_pads, manhattan_distance, OfficeMap};

    let map = OfficeMap::from_layout();
    let origin = activity_pads()[2];
    let neighbors = map.neighbors(origin);

    assert!(
        !neighbors.is_empty(),
        "Expected a walkable activity pad to have cardinal neighbors"
    );

    for (next, cost) in neighbors {
        assert_eq!(cost, 1, "Neighbors should all use uniform step cost");
        assert_eq!(
            manhattan_distance(origin, next),
            1,
            "Neighbor {next:?} must be exactly one cardinal step from {origin:?}"
        );
    }
}

// ---------------------------------------------------------------------------
// Phase 6 Plan 02: Filter empty state overlay and status bar tests
// ---------------------------------------------------------------------------

/// Helper to get the last row of the buffer as a string (status bar)
fn status_bar_text(buf: &Buffer) -> String {
    let area = *buf.area();
    let last_y = area.bottom() - 1;
    let mut row_text = String::new();
    for x in area.left()..area.right() {
        row_text.push_str(buf[(x, last_y)].symbol());
    }
    row_text
}

#[test]
fn test_filter_empty_state_overlay_renders_when_no_agents_and_filter_active() {
    use std::path::Path;
    let filter_path = Path::new("/Users/x/proj/my-app");
    let mut buf = make_buf(80, 24);
    office_minions::render::office::render_office(*buf.area(), &mut buf, &[], Some(filter_path));
    let text = buf_text(&buf);
    assert!(
        text.contains("Filtering:"),
        "Empty state overlay should contain 'Filtering:', got text snippet: {:?}",
        &text[..text.len().min(300)]
    );
    assert!(
        text.contains("my-app"),
        "Empty state overlay should contain 'my-app' (project basename), got text snippet: {:?}",
        &text[..text.len().min(300)]
    );
    assert!(
        text.contains("No agents found"),
        "Empty state overlay should contain 'No agents found', got text snippet: {:?}",
        &text[..text.len().min(300)]
    );
    assert!(
        text.contains("--all"),
        "Empty state overlay should contain '--all' hint, got text snippet: {:?}",
        &text[..text.len().min(300)]
    );
}

#[test]
fn test_filter_empty_state_not_shown_when_filter_is_none() {
    // filter_path is None (--all mode) — no overlay
    let mut buf = make_buf(80, 24);
    office_minions::render::office::render_office(*buf.area(), &mut buf, &[], None);
    let text = buf_text(&buf);
    assert!(
        !text.contains("No agents found"),
        "No overlay should render when filter_path is None, but found 'No agents found'"
    );
    assert!(
        !text.contains("Filtering:"),
        "No overlay should render when filter_path is None, but found 'Filtering:'"
    );
}

#[test]
fn test_filter_empty_state_not_shown_when_agents_present() {
    use std::path::Path;
    // Agents are present — overlay should NOT show even if filter is active
    let filter_path = Path::new("/Users/x/proj/my-app");
    let agent = make_agent("my-app", AgentStatus::Working);
    let mut buf = make_buf(80, 24);
    office_minions::render::office::render_office(*buf.area(), &mut buf, &[agent], Some(filter_path));
    let text = buf_text(&buf);
    assert!(
        !text.contains("No agents found"),
        "Overlay should NOT render when agents are present, but found 'No agents found'"
    );
}

#[test]
fn test_status_bar_shows_project_basename_when_filter_active() {
    use std::path::Path;
    let filter_path = Path::new("/Users/x/proj/my-app");
    let agents = vec![
        make_agent("agent-1", AgentStatus::Working),
        make_agent("agent-2", AgentStatus::Idle),
    ];
    let mut buf = make_buf(80, 24);
    office_minions::render::office::render_office(*buf.area(), &mut buf, &agents, Some(filter_path));
    let row = status_bar_text(&buf);
    assert!(
        row.contains("my-app"),
        "Status bar should contain project basename 'my-app' when filter active, got: {row:?}"
    );
    // Should show count: "2 agents"
    assert!(
        row.contains("2 agent"),
        "Status bar should contain '2 agent' count when 2 agents and filter active, got: {row:?}"
    );
}

#[test]
fn test_status_bar_shows_office_minions_when_no_filter() {
    let agents = vec![make_agent("agent-1", AgentStatus::Working)];
    let mut buf = make_buf(80, 24);
    office_minions::render::office::render_office(*buf.area(), &mut buf, &agents, None);
    let row = status_bar_text(&buf);
    assert!(
        row.contains("Office Minions"),
        "Status bar should contain 'Office Minions' when no filter, got: {row:?}"
    );
}

#[test]
fn test_abbreviate_home_replaces_home_prefix() {
    use office_minions::render::office::abbreviate_home;
    use std::path::Path;

    // Set a known HOME for this test via env (may be already set; we just verify behavior)
    let home = std::env::var("HOME").unwrap_or_else(|_| "/home/user".to_string());
    let path_with_home = format!("{home}/projects/my-app");
    let result = abbreviate_home(Path::new(&path_with_home));
    assert!(
        result.starts_with('~'),
        "abbreviate_home should replace HOME prefix with ~, got: {result:?}"
    );
    assert!(
        result.contains("projects/my-app"),
        "abbreviate_home should preserve path suffix, got: {result:?}"
    );
}

#[test]
fn test_abbreviate_home_no_change_when_no_home_prefix() {
    use office_minions::render::office::abbreviate_home;
    use std::path::Path;

    let path = Path::new("/tmp/not/under/home");
    let result = abbreviate_home(path);
    assert!(
        result.contains("/tmp/not/under/home"),
        "abbreviate_home should return full path when no HOME prefix, got: {result:?}"
    );
}
