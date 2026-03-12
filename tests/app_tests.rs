use crossterm::event::{Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers};
use office_minions::app::{App, AppState};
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
