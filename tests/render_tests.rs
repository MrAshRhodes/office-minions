use office_minions::app::{AgentState, AgentStatus, App, AppState};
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
    let app = App {
        state: AppState::Office,
        should_quit: false,
        agents: vec![],
        tick_counter: 0,
        _watcher: None,
        fs_rx: None,
        file_offsets: std::collections::HashMap::new(),
        name_counts: std::collections::HashMap::new(),
        config: office_minions::app::AppConfig::default(),
    };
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
    use office_minions::render::sprites::POSES;
    assert_eq!(POSES.len(), 6, "Must have exactly 6 persona pose sets");
    assert_eq!(POSES[0].len(), 3, "Each persona must have exactly 3 poses");
}

#[test]
fn test_blink_pose_count() {
    use office_minions::render::sprites::BLINK_POSES;
    assert_eq!(BLINK_POSES.len(), 6, "Must have exactly 6 persona blink pose sets");
    assert_eq!(BLINK_POSES[0].len(), 3, "Each persona must have exactly 3 blink poses");
}

#[test]
fn test_sprite_5x5_coverage() {
    use office_minions::render::sprites::{render_sprite, POSES};
    let mut buf = make_buf(10, 10);
    render_sprite(&POSES[0][0], 0, 0, &mut buf);
    // Count non-space symbols in the 5x5 region
    let mut non_space = 0usize;
    for y in 0..5u16 {
        for x in 0..5u16 {
            if buf[(x, y)].symbol() != " " {
                non_space += 1;
            }
        }
    }
    assert!(
        non_space >= 5,
        "Sprite 0/0 should have at least 5 non-space symbols in 5x5 area, got {non_space}"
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
    use office_minions::render::sprites::POSES;
    // For each persona, each pose pair must differ in at least 2 cells
    for persona in 0..6 {
        for pose_a in 0..3 {
            for pose_b in (pose_a + 1)..3 {
                let mut diff_count = 0usize;
                for row in 0..5 {
                    for col in 0..5 {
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
    use office_minions::render::sprites::{BLINK_POSES, POSES};
    // Blink poses should differ from base poses in eye cells (row 1, col 1 and/or col 3)
    for persona in 0..6 {
        for pose in 0..3 {
            let base_eye_l = POSES[persona][pose][1][1];
            let blink_eye_l = BLINK_POSES[persona][pose][1][1];
            let base_eye_r = POSES[persona][pose][1][3];
            let blink_eye_r = BLINK_POSES[persona][pose][1][3];
            let left_differs = base_eye_l.0 != blink_eye_l.0;
            let right_differs = base_eye_r.0 != blink_eye_r.0;
            assert!(
                left_differs || right_differs,
                "Persona {persona} pose {pose}: blink pose must differ from base in eye cells (row 1, col 1 or col 3)"
            );
        }
    }
}

#[test]
fn test_pose_sprite_helper() {
    use office_minions::render::sprites::{pose_sprite, BLINK_POSES, POSES};
    // Non-blinking returns same content as POSES
    let sprite = pose_sprite(0, 0, false);
    assert_eq!(sprite, &POSES[0][0], "Non-blinking pose_sprite should return POSES[0][0]");
    // Blinking returns same content as BLINK_POSES
    let blink_sprite = pose_sprite(0, 0, true);
    assert_eq!(blink_sprite, &BLINK_POSES[0][0], "Blinking pose_sprite should return BLINK_POSES[0][0]");
    // Out-of-bounds clamping
    let clamped = pose_sprite(10, 10, false);
    assert_eq!(clamped, &POSES[5][2], "Out-of-bounds pose_sprite should clamp to max indices");
}

#[test]
fn test_personas_visually_distinct() {
    use office_minions::render::sprites::POSES;

    // For each pair of personas (using idle pose 0), count cells that differ
    for i in 0..6 {
        for j in (i + 1)..6 {
            let mut diff_count = 0usize;
            for row in 0..5 {
                for col in 0..5 {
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
    use office_minions::palette;

    let agent = make_agent("test-proj", AgentStatus::Working);
    let mut buf = make_buf(80, 24);
    office_minions::render::office::render_office(*buf.area(), &mut buf, &[agent], None);
    // Find cells with STATUS_WORKING green fg anywhere in the buffer
    let area = *buf.area();
    let mut green_cells = 0usize;
    for y in area.top()..area.bottom() {
        for x in area.left()..area.right() {
            if buf[(x, y)].style().fg == Some(palette::STATUS_WORKING) {
                green_cells += 1;
            }
        }
    }
    assert!(
        green_cells >= 1,
        "Working agent should produce at least 1 cell with STATUS_WORKING green fg, found {green_cells}"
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
