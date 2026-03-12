use office_minions::app::{App, AppState};
use ratatui::{buffer::Buffer, layout::Rect, widgets::Widget};
use std::time::Instant;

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
        text.contains("80") && text.contains("24"),
        "too_small should show required dimensions '80x24', got: {text:?}"
    );
}

// ---------------------------------------------------------------------------
// office renderer tests
// ---------------------------------------------------------------------------

#[test]
fn test_office_checkerboard_alternates_colors() {
    let mut buf = make_buf(80, 24);
    office_minions::render::office::render_office(*buf.area(), &mut buf);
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
    office_minions::render::office::render_office(*buf.area(), &mut buf);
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
// Sprite / persona tests (Phase 2)
// ---------------------------------------------------------------------------

#[test]
fn test_persona_count() {
    use office_minions::render::sprites::PERSONAS;
    assert_eq!(PERSONAS.len(), 6, "Must have exactly 6 persona sprites");
}

#[test]
fn test_sprite_5x5_coverage() {
    use office_minions::render::sprites::{render_sprite, PERSONAS};
    let mut buf = make_buf(10, 10);
    render_sprite(&PERSONAS[0], 0, 0, &mut buf);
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
        "Sprite 0 should have at least 5 non-space symbols in 5x5 area, got {non_space}"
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
fn test_personas_visually_distinct() {
    use office_minions::render::sprites::PERSONAS;

    // For each pair of personas, count cells that differ
    for i in 0..6 {
        for j in (i + 1)..6 {
            let mut diff_count = 0usize;
            for row in 0..5 {
                for col in 0..5 {
                    let (sym_i, fg_i, _bg_i) = PERSONAS[i][row][col];
                    let (sym_j, fg_j, _bg_j) = PERSONAS[j][row][col];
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
