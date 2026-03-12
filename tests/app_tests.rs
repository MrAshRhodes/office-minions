use crossterm::event::{Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers};
use office_minions::app::{App, AppState, FRAME_RATE, SIM_TICK};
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
