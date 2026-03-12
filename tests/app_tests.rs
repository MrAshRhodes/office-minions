use crossterm::event::{Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers};
use office_minions::app::{App, AppState, AgentState, AgentStatus, FRAME_RATE, SIM_TICK};
use std::time::Duration;

#[test]
fn test_quit_on_q_key_press() {
    let mut app = App::default();
    assert!(!app.should_quit, "App should not quit initially");
    let key = KeyEvent {
        code: KeyCode::Char('q'),
        modifiers: KeyModifiers::NONE,
        kind: KeyEventKind::Press,
        state: crossterm::event::KeyEventState::NONE,
    };
    app.handle_event(Event::Key(key));
    assert!(app.should_quit, "App should quit after pressing 'q'");
}

#[test]
fn test_quit_on_ctrl_c() {
    let mut app = App::default();
    assert!(!app.should_quit, "App should not quit initially");
    let key = KeyEvent {
        code: KeyCode::Char('c'),
        modifiers: KeyModifiers::CONTROL,
        kind: KeyEventKind::Press,
        state: crossterm::event::KeyEventState::NONE,
    };
    app.handle_event(Event::Key(key));
    assert!(app.should_quit, "App should quit on Ctrl+C");
}

#[test]
fn test_release_key_does_not_quit() {
    let mut app = App::default();
    let key = KeyEvent {
        code: KeyCode::Char('q'),
        modifiers: KeyModifiers::NONE,
        kind: KeyEventKind::Release,
        state: crossterm::event::KeyEventState::NONE,
    };
    app.handle_event(Event::Key(key));
    assert!(
        !app.should_quit,
        "KeyEventKind::Release should NOT trigger quit"
    );
}

#[test]
fn test_app_starts_in_splash_state() {
    let app = App::default();
    assert!(
        matches!(app.state, AppState::Splash { .. }),
        "App should start in Splash state"
    );
}

#[test]
fn test_splash_transitions_to_office_after_750ms() {
    use std::time::Instant;
    // Create an app with a started time 800ms in the past
    let past = Instant::now() - Duration::from_millis(800);
    let mut app = App::with_splash_start(past);
    // tick() should transition to Office
    app.tick();
    assert!(
        matches!(app.state, AppState::Office),
        "App should transition to Office after 750ms"
    );
}

#[test]
fn test_resize_event_does_not_panic_or_quit() {
    let mut app = App::default();
    app.handle_event(Event::Resize(120, 40));
    assert!(!app.should_quit, "Resize event should not set should_quit");
}

#[test]
fn test_dual_tick_constants() {
    // Verify FRAME_RATE = 33ms (~30fps) and SIM_TICK = 100ms (10Hz)
    assert_eq!(
        FRAME_RATE,
        Duration::from_millis(33),
        "FRAME_RATE must be 33ms for ~30fps"
    );
    assert_eq!(
        SIM_TICK,
        Duration::from_millis(100),
        "SIM_TICK must be 100ms for 10Hz"
    );
    // SIM_TICK should be ~3x slower than FRAME_RATE (decoupled rates)
    assert!(
        SIM_TICK > FRAME_RATE,
        "Simulation tick must be slower than render frame rate"
    );
}

#[test]
fn test_tick_cycle_splash_to_office() {
    use std::time::Instant;
    // Test the full tick cycle: app starts in Splash, ticks multiple times,
    // transitions to Office once 750ms have elapsed.
    let past = Instant::now() - Duration::from_millis(760);
    let mut app = App::with_splash_start(past);

    // Should still be Splash before tick
    assert!(
        matches!(app.state, AppState::Splash { .. }),
        "Should be in Splash before tick"
    );

    // First tick transitions to Office
    app.tick();
    assert!(
        matches!(app.state, AppState::Office),
        "Should be in Office after tick with elapsed > 750ms"
    );

    // Subsequent ticks don't break anything
    app.tick();
    app.tick();
    assert!(
        matches!(app.state, AppState::Office),
        "Should remain in Office after additional ticks"
    );
}

// ---------------------------------------------------------------------------
// AgentState / AgentStatus tests (Phase 2)
// ---------------------------------------------------------------------------

#[test]
fn test_persona_range() {
    let names = [
        "my-project",
        "alpha",
        "beta",
        "gamma",
        "delta",
        "epsilon",
        "zeta",
        "eta",
        "theta",
        "iota",
        "kappa",
        "lambda",
    ];
    for name in &names {
        let idx = AgentState::persona_from_name(name);
        assert!(
            idx < 6,
            "persona_from_name({name:?}) = {idx}, expected 0..6"
        );
    }
}

#[test]
fn test_persona_stable() {
    let first = AgentState::persona_from_name("my-project");
    let second = AgentState::persona_from_name("my-project");
    assert_eq!(first, second, "persona_from_name must be deterministic");
}

#[test]
fn test_persona_coverage() {
    // Use carefully chosen names to cover all 6 values (0..=5).
    // We generate enough names that all 6 buckets are hit.
    let names = [
        "a", "b", "c", "d", "e", "f", "g", "h", "i", "j",
        "k", "l", "m", "n", "o", "p", "q", "r", "s", "t",
        "alpha", "beta", "gamma", "delta", "epsilon", "zeta",
        "my-project", "office-minions", "vibe-agent", "rust-tui",
    ];
    let mut seen = std::collections::HashSet::new();
    for name in &names {
        seen.insert(AgentState::persona_from_name(name));
    }
    assert_eq!(
        seen.len(),
        6,
        "All 6 persona values (0-5) must be reachable. Got: {seen:?}"
    );
}

#[test]
fn test_label_short_unchanged() {
    let agent = AgentState {
        project_name: "short".to_string(),
        status: AgentStatus::Idle,
        persona: 0,
    };
    assert_eq!(agent.label(), "short");
}

#[test]
fn test_label_truncation() {
    let agent = AgentState {
        project_name: "vibe-agent-office".to_string(),
        status: AgentStatus::Idle,
        persona: 0,
    };
    let label = agent.label();
    assert_eq!(
        label.len(),
        8,
        "label() should return exactly 8 chars for long names, got: {label:?}"
    );
}

#[test]
fn test_label_utf8_safe() {
    // "cafe\u{0301}shop" — the combining accent makes byte length > char length
    let agent = AgentState {
        project_name: "cafe\u{0301}shop".to_string(),
        status: AgentStatus::Idle,
        persona: 0,
    };
    // Should not panic
    let _label = agent.label();
}
