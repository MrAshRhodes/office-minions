use crossterm::event::{Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers};
use office_minions::app::{select_phrase, App, AppConfig, AppState, AgentState, AgentStatus, CliArgs, FilterMode, ToolActivity, WalkState, FRAME_RATE, SIM_TICK, FADE_TICKS, FLASH_TICKS, WALK_TICKS_PER_CELL};
use office_minions::render::office::{
    AnchorTarget, OfficeMap, activity_pads, desk_anchor, manhattan_distance,
};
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
fn test_splash_transitions_to_splash_fade_after_750ms() {
    use std::time::Instant;
    // Create an app with a started time 800ms in the past
    let past = Instant::now() - Duration::from_millis(800);
    let mut app = App::with_splash_start(past);
    // tick() should transition to SplashFade (not directly to Office)
    app.tick();
    assert!(
        matches!(app.state, AppState::SplashFade { .. }),
        "App should transition to SplashFade after 750ms, got: {:?}",
        app.state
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
    // Test the full tick cycle: app starts in Splash, ticks to SplashFade,
    // then to Office once SPLASH_FADE_DURATION has elapsed.
    let past = Instant::now() - Duration::from_millis(760);
    let mut app = App::with_splash_start(past);

    // Should still be Splash before tick
    assert!(
        matches!(app.state, AppState::Splash { .. }),
        "Should be in Splash before tick"
    );

    // First tick transitions to SplashFade (not directly to Office)
    app.tick();
    assert!(
        matches!(app.state, AppState::SplashFade { .. }),
        "Should be in SplashFade after first tick with elapsed > 750ms"
    );

    // Force state to Office to verify subsequent ticks don't break things
    app.state = AppState::Office;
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
    let agent = AgentState::new("short".to_string(), AgentStatus::Idle);
    assert_eq!(agent.label(), "short");
}

#[test]
fn test_label_truncation() {
    let agent = AgentState::new("vibe-agent-office".to_string(), AgentStatus::Idle);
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
    let agent = AgentState::new("cafe\u{0301}shop".to_string(), AgentStatus::Idle);
    // Should not panic
    let _label = agent.label();
}

// ---------------------------------------------------------------------------
// Phase 3: FSM / ToolActivity tests
// ---------------------------------------------------------------------------

#[test]
fn test_activity_to_status() {
    assert_eq!(ToolActivity::Idle.to_status(), AgentStatus::Idle, "Idle->Idle");
    assert_eq!(ToolActivity::Coding.to_status(), AgentStatus::Working, "Coding->Working");
    assert_eq!(ToolActivity::Reading.to_status(), AgentStatus::Working, "Reading->Working");
    assert_eq!(ToolActivity::Running.to_status(), AgentStatus::Working, "Running->Working");
    assert_eq!(ToolActivity::Waiting.to_status(), AgentStatus::Waiting, "Waiting->Waiting");
}

#[test]
fn test_pose_index_range() {
    let activities = [
        ToolActivity::Idle,
        ToolActivity::Coding,
        ToolActivity::Reading,
        ToolActivity::Running,
        ToolActivity::Waiting,
    ];
    for activity in &activities {
        let idx = activity.pose_index();
        assert!(
            idx < 3,
            "pose_index() for {activity:?} = {idx}, expected 0..3"
        );
    }
}

#[test]
fn test_fsm_status_sync() {
    // When activity changes, status should sync
    let mut agent = AgentState::new("test-proj".to_string(), AgentStatus::Idle);
    assert_eq!(agent.activity, ToolActivity::Idle);
    assert_eq!(agent.status, AgentStatus::Idle);

    agent.activity = ToolActivity::Coding;
    agent.status = agent.activity.to_status();
    assert_eq!(agent.status, AgentStatus::Working, "Coding activity should sync to Working status");

    agent.activity = ToolActivity::Waiting;
    agent.status = agent.activity.to_status();
    assert_eq!(agent.status, AgentStatus::Waiting, "Waiting activity should sync to Waiting status");
}

#[test]
fn test_blink_offset_range() {
    let names = [
        "project-a", "alpha", "beta-long-name", "z", "workspace-123",
        "vibe-agent", "office-minions", "rust-tui", "my-project", "test",
    ];
    for name in &names {
        let offset = AgentState::blink_offset_from_name(name);
        assert!(
            offset < 40,
            "blink_offset_from_name({name:?}) = {offset}, expected 0..40"
        );
    }
}

#[test]
fn test_blink_offset_deterministic() {
    let first = AgentState::blink_offset_from_name("my-project");
    let second = AgentState::blink_offset_from_name("my-project");
    assert_eq!(first, second, "blink_offset_from_name must be deterministic");
}

// ---------------------------------------------------------------------------
// Phase 3: Blink cycle tests (Task 2)
// ---------------------------------------------------------------------------

/// Create an App in Office state with a given list of agents.
fn make_office_app(agents: Vec<AgentState>) -> App {
    use std::time::Instant;
    let mut app = App::with_splash_start(Instant::now() - Duration::from_millis(800));
    // Tick once to transition to SplashFade, then force to Office state
    // (avoids waiting for SPLASH_FADE_DURATION in tests)
    app.tick();
    app.state = AppState::Office;
    assert!(
        matches!(app.state, AppState::Office),
        "App should be in Office state for tests"
    );
    // Reset tick_counter to 0 and set agents
    app.tick_counter = 0;
    app.config.filter_mode = FilterMode::All;
    app.agents = agents;
    app
}

fn simple_walk_path(desk_slot: usize) -> Vec<office_minions::render::office::GridPos> {
    let map = OfficeMap::from_layout();
    let start = desk_anchor(desk_slot);
    let first = map
        .neighbors(start)
        .into_iter()
        .map(|(next, _)| next)
        .find(|next| manhattan_distance(start, *next) == 1)
        .expect("expected at least one walkable neighbor from desk");
    let second = map
        .neighbors(first)
        .into_iter()
        .map(|(next, _)| next)
        .find(|next| *next != start && manhattan_distance(first, *next) == 1)
        .expect("expected a second walkable step");
    vec![start, first, second]
}

#[test]
fn test_blink_cycle_activates() {
    // Agent with blink_offset=0: blinks when (tick_counter + 0) % 40 == 0
    // At tick_counter=0 initially (before any tick), phase = 0 which is 0 % 40 == 0 → blink
    // But we need to verify the cycle over 40 ticks
    let mut agent = AgentState::new("test-blink".to_string(), AgentStatus::Idle);
    // Force blink_offset to 0 for predictable test
    agent.blink_offset = 0;

    let mut app = make_office_app(vec![agent]);
    // tick_counter starts at 0; first tick will check phase = 0+0 = 0 → blink=true, then counter becomes 1
    let mut blink_count = 0usize;
    for _ in 0..40 {
        app.tick();
        if app.agents[0].is_blinking {
            blink_count += 1;
        }
    }
    // Should blink exactly once in 40 ticks
    assert_eq!(
        blink_count, 1,
        "Agent should blink exactly once in 40 ticks, blinked {blink_count} times"
    );
}

#[test]
fn test_blink_offset_staggers_agents() {
    // Two agents with different offsets should blink at different times
    let mut agent_a = AgentState::new("agent-alpha".to_string(), AgentStatus::Idle);
    let mut agent_b = AgentState::new("agent-beta".to_string(), AgentStatus::Idle);
    // Force different offsets that are guaranteed to differ
    agent_a.blink_offset = 0;
    agent_b.blink_offset = 20; // 20 apart, will never coincide in same 40-tick window

    let mut app = make_office_app(vec![agent_a, agent_b]);

    let mut blink_ticks_a: Vec<u8> = Vec::new();
    let mut blink_ticks_b: Vec<u8> = Vec::new();

    for _ in 0..80 {
        app.tick();
        let tc = app.tick_counter.wrapping_sub(1); // counter after this tick
        if app.agents[0].is_blinking {
            blink_ticks_a.push(tc);
        }
        if app.agents[1].is_blinking {
            blink_ticks_b.push(tc);
        }
    }

    // Agents with offsets 0 and 20 must never blink at the same tick
    for &ta in &blink_ticks_a {
        assert!(
            !blink_ticks_b.contains(&ta),
            "Agents with offset 0 and 20 should not blink at same tick {ta}"
        );
    }
    assert!(
        !blink_ticks_a.is_empty(),
        "Agent A should blink at least once in 80 ticks"
    );
    assert!(
        !blink_ticks_b.is_empty(),
        "Agent B should blink at least once in 80 ticks"
    );
}

#[test]
fn walking_advances_every_three_ticks() {
    let path = simple_walk_path(0);
    let mut agent = AgentState::new("walker".to_string(), AgentStatus::Working);
    agent.desk_slot = 0;
    agent.walk_anchor = path[0];
    agent.walk = Some(WalkState {
        target: AnchorTarget::ActivityPad(0),
        path: path.clone(),
        next_idx: 1,
        ticks_until_step: WALK_TICKS_PER_CELL,
        frame: 0,
        pending_target: None,
        pending_ticks: 0,
    });

    let mut app = make_office_app(vec![agent]);
    app.tick();
    assert_eq!(app.agents[0].walk_anchor, path[0]);
    app.tick();
    assert_eq!(app.agents[0].walk_anchor, path[0]);
    app.tick();
    assert_eq!(app.agents[0].walk_anchor, path[1]);
    assert_eq!(manhattan_distance(path[0], path[1]), 1);

    app.tick();
    assert_eq!(app.agents[0].walk_anchor, path[1]);
    app.tick();
    assert_eq!(app.agents[0].walk_anchor, path[1]);
    app.tick();
    assert_eq!(app.agents[0].walk_anchor, path[2]);
    assert_eq!(manhattan_distance(path[1], path[2]), 1);
    assert!(app.agents[0].walk.is_none(), "walk should complete at the goal");
}

#[test]
fn blink_resumes_after_walk_completion() {
    let path = simple_walk_path(0);

    let mut moving_agent = AgentState::new("mid-walk".to_string(), AgentStatus::Working);
    moving_agent.desk_slot = 0;
    moving_agent.walk_anchor = path[0];
    moving_agent.blink_offset = 39;
    moving_agent.walk = Some(WalkState {
        target: AnchorTarget::ActivityPad(0),
        path: path[..2].to_vec(),
        next_idx: 1,
        ticks_until_step: 2,
        frame: 0,
        pending_target: None,
        pending_ticks: 0,
    });

    let mut moving_app = make_office_app(vec![moving_agent]);
    moving_app.tick_counter = 1;
    moving_app.tick();
    assert!(moving_app.agents[0].walk.is_some(), "agent should still be moving");
    assert!(
        !moving_app.agents[0].is_blinking,
        "blink should stay suppressed while the walk is in flight"
    );

    let mut arriving_agent = AgentState::new("arriving".to_string(), AgentStatus::Working);
    arriving_agent.desk_slot = 0;
    arriving_agent.walk_anchor = path[0];
    arriving_agent.blink_offset = 39;
    arriving_agent.walk = Some(WalkState {
        target: AnchorTarget::ActivityPad(0),
        path: path[..2].to_vec(),
        next_idx: 1,
        ticks_until_step: 1,
        frame: 0,
        pending_target: None,
        pending_ticks: 0,
    });

    let mut arriving_app = make_office_app(vec![arriving_agent]);
    arriving_app.tick_counter = 1;
    arriving_app.tick();
    assert!(arriving_app.agents[0].walk.is_none(), "walk should complete on this tick");
    assert!(
        arriving_app.agents[0].is_blinking,
        "normal blink cadence should resume once the walk completes"
    );
}

#[test]
fn test_blink_only_in_office_state() {
    use std::time::Instant;
    // Create App in Splash state
    let mut app = App::with_splash_start(Instant::now() + Duration::from_millis(5000));
    let mut agent = AgentState::new("splash-test".to_string(), AgentStatus::Idle);
    agent.blink_offset = 0;
    app.agents = vec![agent];

    // Tick while still in Splash — blink logic should not run
    app.tick();
    assert!(
        !app.agents[0].is_blinking,
        "Agent should not blink during Splash state"
    );
    assert_eq!(
        app.tick_counter, 0,
        "tick_counter should stay 0 during Splash state"
    );
}

// ---------------------------------------------------------------------------
// Phase 3 Plan 02: Bubble timer tests (Task 1)
// ---------------------------------------------------------------------------

use office_minions::app::BUBBLE_TICKS;

#[test]
fn test_bubble_timer_countdown() {
    // Agent with bubble_ticks=5; call tick() once; bubble_ticks becomes 4
    let mut agent = AgentState::new("timer-test".to_string(), AgentStatus::Working);
    agent.bubble_text = Some("test".to_string());
    agent.bubble_ticks = 5;
    // Set mock_tick to the middle of the Coding range (35..=59).
    // advance_mock_events only runs when config.debug=true; make_office_app uses
    // App::with_splash_start which defaults to debug=false, so mock_tick won't advance.
    // Setting it here is harmless and keeps the test intention clear.
    agent.mock_tick = 45;

    let mut app = make_office_app(vec![agent]);
    app.tick();
    assert_eq!(
        app.agents[0].bubble_ticks, 4,
        "bubble_ticks should decrement from 5 to 4 after one tick"
    );
    assert!(
        app.agents[0].bubble_text.is_some(),
        "bubble_text should still be Some when ticks > 0"
    );
}

#[test]
fn test_bubble_auto_clear() {
    // Agent with bubble_ticks=1 and bubble_text=Some("hi"); call tick(); ticks->0 and text->None
    let mut agent = AgentState::new("auto-clear".to_string(), AgentStatus::Idle);
    agent.bubble_text = Some("hi".to_string());
    agent.bubble_ticks = 1;
    // Keep mock_tick in Idle range (0..=19).
    // advance_mock_events only runs when config.debug=true; make_office_app defaults
    // to debug=false, so mock_tick won't advance during tick(). Setting here for clarity.
    agent.mock_tick = 5;

    let mut app = make_office_app(vec![agent]);
    app.tick();
    assert_eq!(
        app.agents[0].bubble_ticks, 0,
        "bubble_ticks should become 0 after ticking from 1"
    );
    assert!(
        app.agents[0].bubble_text.is_none(),
        "bubble_text should be cleared (None) when ticks reach 0"
    );
}

#[test]
fn test_bubble_no_countdown_when_ticks_zero() {
    // Agent with bubble_ticks=0; tick should not underflow
    let mut agent = AgentState::new("no-underflow".to_string(), AgentStatus::Idle);
    agent.bubble_text = None;
    agent.bubble_ticks = 0;

    let mut app = make_office_app(vec![agent]);
    app.tick();
    assert_eq!(
        app.agents[0].bubble_ticks, 0,
        "bubble_ticks should remain 0 when already 0 (no underflow)"
    );
}

// ---------------------------------------------------------------------------
// Phase 3 Plan 02: Mock event system and phrase selection tests (Task 2)
// ---------------------------------------------------------------------------

#[test]
fn test_phrase_idle_returns_none() {
    let result = select_phrase(&ToolActivity::Idle, 0, 0);
    assert!(
        result.is_none(),
        "select_phrase for Idle should return None, got: {result:?}"
    );
}

#[test]
fn test_phrase_selection_varies() {
    // Calling select_phrase with same activity but different persona values
    // should return at least 2 different phrases across persona 0..5
    let mut phrases = std::collections::HashSet::new();
    for persona in 0..6 {
        if let Some(phrase) = select_phrase(&ToolActivity::Coding, persona, 0) {
            phrases.insert(phrase);
        }
    }
    assert!(
        phrases.len() >= 2,
        "select_phrase should return at least 2 distinct phrases across personas 0..5, got: {phrases:?}"
    );
}

#[test]
fn test_phrase_non_idle_returns_some() {
    let activities = [
        ToolActivity::Coding,
        ToolActivity::Reading,
        ToolActivity::Running,
        ToolActivity::Waiting,
    ];
    for activity in &activities {
        let result = select_phrase(activity, 0, 0);
        assert!(
            result.is_some(),
            "select_phrase for {activity:?} should return Some, got None"
        );
    }
}

#[test]
fn test_mock_event_cycle() {
    // Create App in Office state with one agent (activity=Idle, mock_tick=0)
    // Call tick() 110 times and track activity changes.
    // advance_mock_events runs when config.debug=true (runtime flag, not compile-time).
    let mut agent = AgentState::new("cycle-test".to_string(), AgentStatus::Idle);
    agent.mock_tick = 0;

    let mut app = make_office_app(vec![agent]);
    app.config.debug = true; // Enable mock event advancement
    let mut activities_seen = std::collections::HashSet::new();
    activities_seen.insert(app.agents[0].activity);

    for _ in 0..110 {
        app.tick();
        activities_seen.insert(app.agents[0].activity);
    }

    assert!(
        activities_seen.len() >= 3,
        "Agent should cycle through at least 3 different ToolActivity variants in 110 ticks, got: {activities_seen:?}"
    );
}

// ---------------------------------------------------------------------------
// Phase 5 Plan 01: CliArgs and AppConfig tests (Task 1)
// ---------------------------------------------------------------------------

#[test]
fn test_cli_help_succeeds() {
    // --help is captured by clap and returns an Err(clap::error::Error) with kind DisplayHelp
    // try_parse_from returns Err for --help (clap design), but it should not panic
    use clap::Parser;
    let result = CliArgs::try_parse_from(["office-minions", "--help"]);
    // clap returns an error for --help (it exits normally in real runs)
    // The important thing is it doesn't panic and returns the help error variant
    assert!(
        result.is_err(),
        "clap returns Err for --help (this is expected behavior)"
    );
    let err = result.unwrap_err();
    assert_eq!(
        err.kind(),
        clap::error::ErrorKind::DisplayHelp,
        "Expected DisplayHelp error kind for --help"
    );
}

#[test]
fn test_cli_help_text_contains_flags() {
    use clap::CommandFactory;
    let mut cmd = CliArgs::command();
    let help_text = format!("{}", cmd.render_help());
    assert!(
        help_text.contains("watch-dir"),
        "Help text should contain --watch-dir, got: {help_text}"
    );
    assert!(
        help_text.contains("max-agents"),
        "Help text should contain --max-agents, got: {help_text}"
    );
    assert!(
        help_text.contains("no-splash"),
        "Help text should contain --no-splash, got: {help_text}"
    );
    assert!(
        help_text.contains("debug"),
        "Help text should contain --debug, got: {help_text}"
    );
}

#[test]
fn test_cli_max_agents_valid() {
    use clap::Parser;
    let result = CliArgs::try_parse_from(["office-minions", "--max-agents", "16"]);
    assert!(
        result.is_ok(),
        "--max-agents 16 should be valid (max allowed), got: {:?}",
        result.err()
    );
    let args = result.unwrap();
    assert_eq!(args.max_agents, 16);
}

#[test]
fn test_cli_max_agents_too_large() {
    use clap::Parser;
    let result = CliArgs::try_parse_from(["office-minions", "--max-agents", "17"]);
    assert!(
        result.is_err(),
        "--max-agents 17 should be rejected (exceeds range 1..=16)"
    );
}

#[test]
fn test_cli_max_agents_zero() {
    use clap::Parser;
    let result = CliArgs::try_parse_from(["office-minions", "--max-agents", "0"]);
    assert!(
        result.is_err(),
        "--max-agents 0 should be rejected (minimum is 1)"
    );
}

#[test]
fn test_cli_min_max_agents_valid() {
    use clap::Parser;
    let result = CliArgs::try_parse_from(["office-minions", "--max-agents", "1"]);
    assert!(
        result.is_ok(),
        "--max-agents 1 should be valid (minimum allowed)"
    );
}

#[test]
fn test_appconfig_default() {
    let config = AppConfig::default();
    assert!(config.watch_dir.is_none(), "Default watch_dir should be None");
    assert!(!config.no_splash, "Default no_splash should be false");
    assert_eq!(config.max_agents, 8, "Default max_agents should be 8");
    assert!(!config.debug, "Default debug should be false");
}

#[test]
fn test_app_new_no_splash_starts_in_office() {
    let config = AppConfig {
        no_splash: true,
        debug: true, // also enable debug so we don't start real watcher
        ..AppConfig::default()
    };
    let app = App::new(config);
    assert!(
        matches!(app.state, AppState::Office),
        "App::new with no_splash=true should start in Office state, got: {:?}",
        app.state
    );
}

#[test]
fn test_app_new_debug_has_agents() {
    let config = AppConfig {
        debug: true,
        ..AppConfig::default()
    };
    let app = App::new(config);
    assert!(
        !app.agents.is_empty(),
        "App::new with debug=true should produce demo agents, got empty agents vec"
    );
}

#[test]
fn test_app_new_debug_prefers_nearest_activity_pad_per_desk() {
    let config = AppConfig {
        debug: true,
        ..AppConfig::default()
    };
    let app = App::new(config);
    let pads = activity_pads();

    for agent in &app.agents {
        let desk = desk_anchor(agent.desk_slot);
        let nearest_idx = pads
            .iter()
            .enumerate()
            .min_by_key(|(idx, pad)| (manhattan_distance(desk, **pad), *idx))
            .map(|(idx, _)| idx)
            .expect("expected at least one activity pad");
        assert_eq!(
            agent.preferred_activity_pad,
            nearest_idx,
            "desk slot {} should prefer nearest pad {nearest_idx}, got {}",
            agent.desk_slot,
            agent.preferred_activity_pad
        );
    }
}

#[test]
fn test_app_new_default_config_splash_state() {
    let app = App::new(AppConfig::default());
    assert!(
        matches!(app.state, AppState::Splash { .. }),
        "App::new(AppConfig::default()) should start in Splash state"
    );
}

#[test]
fn test_app_default_delegates_to_new() {
    // App::default() should behave the same as App::new(AppConfig::default())
    let app = App::default();
    assert!(
        matches!(app.state, AppState::Splash { .. }),
        "App::default() should start in Splash state (delegates to App::new(AppConfig::default()))"
    );
}

#[test]
fn test_bubble_reset_on_activity_change() {
    // Agent with Coding activity and bubble_ticks=10
    // Advance mock_tick to a point that triggers transition to a different activity
    // Then call tick() and verify bubble_ticks resets to BUBBLE_TICKS and text changed.
    // advance_mock_events runs when config.debug=true (runtime flag, not compile-time).
    let mut agent = AgentState::new("reset-test".to_string(), AgentStatus::Working);
    agent.activity = ToolActivity::Coding;
    agent.bubble_text = Some("old text".to_string());
    agent.bubble_ticks = 10;
    // mock_tick=19 → next tick will move to 20 → Reading (transition from Idle which is 0..=19)
    // Actually we need to set the agent to be in Idle state at mock_tick=19 so next tick goes to Reading
    agent.activity = ToolActivity::Idle;
    agent.status = AgentStatus::Idle;
    agent.mock_tick = 19; // next advance_mock_events call: mock_tick becomes 20 → Reading

    let mut app = make_office_app(vec![agent]);
    app.config.debug = true; // Enable mock event advancement
    // The tick() call will: run bubble timer (10→9), run blink, then run advance_mock_events
    // advance_mock_events: mock_tick 19→20 → Reading → sets new bubble
    app.tick();

    assert_eq!(
        app.agents[0].bubble_ticks, BUBBLE_TICKS,
        "bubble_ticks should reset to BUBBLE_TICKS ({BUBBLE_TICKS}) on activity transition"
    );
    let text = app.agents[0].bubble_text.as_deref().unwrap_or("");
    assert!(
        text != "old text",
        "bubble_text should change on activity transition"
    );
}

// ---------------------------------------------------------------------------
// Phase 5 Plan 03: Fade-in, fade-out, flash, and SplashFade tests (Task 1)
// ---------------------------------------------------------------------------

#[test]
fn test_new_agent_has_default_fade_fields() {
    // New agent starts with fade_progress=0.0, fading_out=false, flash_ticks=0
    let agent = AgentState::new("fade-test".to_string(), AgentStatus::Idle);
    assert_eq!(agent.fade_progress, 0.0, "New agent fade_progress should be 0.0");
    assert!(!agent.fading_out, "New agent fading_out should be false");
    assert_eq!(agent.flash_ticks, 0, "New agent flash_ticks should be 0");
}

#[test]
fn test_fade_in_progress_increments_each_tick() {
    // After 1 tick, fade_progress should increase by 1/FADE_TICKS
    let agent = AgentState::new("fade-in".to_string(), AgentStatus::Idle);
    let mut app = make_office_app(vec![agent]);
    let initial = app.agents[0].fade_progress;
    app.tick();
    let after = app.agents[0].fade_progress;
    assert!(
        after > initial,
        "fade_progress should increase after one tick, initial={initial}, after={after}"
    );
    let expected = (1.0_f32 / FADE_TICKS).min(1.0);
    assert!(
        (after - expected).abs() < 0.001,
        "Expected fade_progress ~{expected}, got {after}"
    );
}

#[test]
fn test_fade_in_reaches_1_after_fade_ticks() {
    // After FADE_TICKS ticks, fade_progress should be exactly 1.0
    let agent = AgentState::new("fade-full".to_string(), AgentStatus::Working);
    let mut app = make_office_app(vec![agent]);
    for _ in 0..(FADE_TICKS as usize) {
        app.tick();
    }
    assert_eq!(
        app.agents[0].fade_progress, 1.0,
        "fade_progress should reach 1.0 after FADE_TICKS ticks"
    );
}

#[test]
fn test_fade_progress_does_not_exceed_1() {
    // Ticking beyond FADE_TICKS should not push fade_progress above 1.0
    let agent = AgentState::new("fade-cap".to_string(), AgentStatus::Idle);
    let mut app = make_office_app(vec![agent]);
    // Tick many more times than needed
    for _ in 0..(FADE_TICKS as usize + 20) {
        app.tick();
    }
    assert_eq!(
        app.agents[0].fade_progress, 1.0,
        "fade_progress must never exceed 1.0"
    );
}

#[test]
fn test_fading_out_decrements_fade_progress() {
    // Agent with fading_out=true should have fade_progress decrease each tick
    let mut agent = AgentState::new("fade-out".to_string(), AgentStatus::Idle);
    agent.fade_progress = 1.0;
    agent.fading_out = true;
    let mut app = make_office_app(vec![agent]);
    let initial = app.agents[0].fade_progress;
    app.tick();
    let after = app.agents[0].fade_progress;
    assert!(
        after < initial,
        "fading_out agent: fade_progress should decrease, initial={initial}, after={after}"
    );
}

#[test]
fn test_fading_out_agent_removed_when_fully_faded() {
    // Agent with fading_out=true and fade_progress=0.1 (nearly gone) should be removed
    // after enough ticks to bring fade_progress to 0.0
    let mut agent = AgentState::new("fade-remove".to_string(), AgentStatus::Idle);
    // Give it a real jsonl_path so it's treated as a real JSONL-tracked agent (won't be demo)
    agent.fading_out = true;
    agent.fade_progress = 0.05; // Will hit 0 on the next tick (0.05 - 0.1 < 0)
    let mut app = make_office_app(vec![agent]);
    assert_eq!(app.agents.len(), 1, "Should have 1 agent before fading completes");
    app.tick();
    assert_eq!(
        app.agents.len(), 0,
        "Fully faded-out agent (fade_progress=0.0) should be removed"
    );
}

#[test]
fn test_flash_ticks_decrements_each_tick() {
    // Agent with flash_ticks=3 should have 2 after one tick, then 1, then 0
    let mut agent = AgentState::new("flash-test".to_string(), AgentStatus::Working);
    agent.flash_ticks = FLASH_TICKS;
    let mut app = make_office_app(vec![agent]);

    app.tick();
    assert_eq!(
        app.agents[0].flash_ticks,
        FLASH_TICKS - 1,
        "flash_ticks should decrement from FLASH_TICKS to FLASH_TICKS-1 after one tick"
    );
    app.tick();
    assert_eq!(
        app.agents[0].flash_ticks,
        FLASH_TICKS - 2,
        "flash_ticks should continue decrementing"
    );
    // Tick until 0
    while app.agents[0].flash_ticks > 0 {
        app.tick();
    }
    assert_eq!(
        app.agents[0].flash_ticks, 0,
        "flash_ticks should reach 0"
    );
    // One more tick — should stay at 0, not underflow
    app.tick();
    assert_eq!(
        app.agents[0].flash_ticks, 0,
        "flash_ticks should remain 0 (no underflow)"
    );
}

#[test]
fn test_splash_fade_intermediate_state() {
    // After SPLASH_DURATION, App should transition to SplashFade (not immediately to Office)
    use std::time::Instant;
    // Create an app with a started time just over SPLASH_DURATION in the past
    let past = Instant::now() - Duration::from_millis(800); // > 750ms SPLASH_DURATION
    let mut app = App::with_splash_start(past);
    app.tick();
    assert!(
        matches!(app.state, AppState::SplashFade { .. }),
        "App should transition to SplashFade after SPLASH_DURATION, got: {:?}",
        app.state
    );
}

#[test]
fn test_splash_fade_transitions_to_office() {
    // After SplashFade duration, App should transition to Office.
    // We directly set state to SplashFade with a past timestamp to avoid
    // relying on real elapsed time in a fast test loop.
    use std::time::Instant;
    let mut app = App::with_splash_start(Instant::now() + Duration::from_millis(5000));
    // Manually set to SplashFade with a started time 600ms in the past (> 500ms fade duration)
    app.state = AppState::SplashFade {
        started: Instant::now() - Duration::from_millis(600),
    };
    app.tick();
    assert!(
        matches!(app.state, AppState::Office),
        "App should transition to Office after SplashFade duration, got: {:?}",
        app.state
    );
}

// ---------------------------------------------------------------------------
// Phase 6 Plan 01: FilterMode CLI flags and AppConfig tests (Task 1)
// ---------------------------------------------------------------------------

#[test]
fn test_cli_no_flags_default_mode() {
    use clap::Parser;
    let result = CliArgs::try_parse_from(["office-minions"]);
    assert!(result.is_ok(), "Default invocation (no flags) should succeed");
    let args = result.unwrap();
    assert!(!args.all, "Default: --all should be false");
    assert!(args.project_dir.is_none(), "Default: --project-dir should be None");
}

#[test]
fn test_cli_all_flag_sets_all_true() {
    use clap::Parser;
    let result = CliArgs::try_parse_from(["office-minions", "--all"]);
    assert!(result.is_ok(), "--all flag should be accepted, got: {:?}", result.err());
    let args = result.unwrap();
    assert!(args.all, "--all flag should set all=true");
}

#[test]
fn test_cli_project_dir_flag_sets_path() {
    use clap::Parser;
    let result = CliArgs::try_parse_from(["office-minions", "--project-dir", "/tmp"]);
    assert!(result.is_ok(), "--project-dir /tmp should be accepted, got: {:?}", result.err());
    let args = result.unwrap();
    assert!(args.project_dir.is_some(), "--project-dir should set project_dir to Some");
}

#[test]
fn test_cli_all_and_project_dir_conflict() {
    use clap::Parser;
    let result = CliArgs::try_parse_from(["office-minions", "--all", "--project-dir", "/tmp"]);
    assert!(
        result.is_err(),
        "--all and --project-dir should conflict and return an error, but succeeded"
    );
}

#[test]
fn test_filter_mode_enum_exists() {
    // FilterMode::All variant
    let mode_all = FilterMode::All;
    assert!(matches!(mode_all, FilterMode::All));

    // FilterMode::Cwd variant
    let path = std::path::PathBuf::from("/tmp");
    let mode_cwd = FilterMode::Cwd(path);
    assert!(matches!(mode_cwd, FilterMode::Cwd(_)));
}

#[test]
fn test_appconfig_has_filter_mode() {
    // AppConfig default should have FilterMode set (Cwd or All variant)
    let config = AppConfig::default();
    // Just verify the field exists and is either Cwd or All
    match &config.filter_mode {
        FilterMode::Cwd(_) => {} // expected default
        FilterMode::All => {} // also acceptable
    }
}

#[test]
fn test_help_text_contains_all_and_project_dir() {
    use clap::CommandFactory;
    let mut cmd = CliArgs::command();
    let help_text = format!("{}", cmd.render_help());
    assert!(
        help_text.contains("all"),
        "Help text should contain --all flag, got: {help_text}"
    );
    assert!(
        help_text.contains("project-dir"),
        "Help text should contain --project-dir flag, got: {help_text}"
    );
}
