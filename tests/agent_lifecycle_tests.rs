/// Agent lifecycle integration tests for Phase 4 Plan 03.
///
/// Tests exercise:
/// - Inactivity timeout: agent dims to Idle after IDLE_TIMEOUT_TICKS
/// - Removal timeout: agent removed after REMOVAL_TIMEOUT_TICKS
/// - Desk overflow eviction: longest-idle agent evicted when > MAX_AGENTS
/// - Subagent label prefix: "sub:" prefix on subagent sessions
/// - Duplicate name suffix: "#N" suffix for duplicate project names
/// - handle_fs_event updates existing agent
/// - handle_fs_event creates new agent
use std::collections::HashMap;
use std::path::PathBuf;
use std::time::{Duration, Instant, SystemTime};

use office_minions::app::{
    AgentState, AgentStatus, App, AppState, FilterMode, ToolActivity, IDLE_TIMEOUT_TICKS,
    MAX_AGENTS, REMOVAL_TIMEOUT_TICKS,
};
use office_minions::jsonl::SessionInfo;
use office_minions::render::office::{AnchorTarget, activity_pads, desk_anchor};
use office_minions::render::sprites;
use ratatui::{buffer::Buffer, layout::Rect};

// ---------------------------------------------------------------------------
// Helpers
// ---------------------------------------------------------------------------

/// Build an App in Office state with no watcher (unit-test safe).
/// Uses FilterMode::All so handle_fs_event tests are not gated by the CWD filter.
fn make_office_app(agents: Vec<AgentState>) -> App {
    let past = Instant::now() - Duration::from_millis(800);
    let mut app = App::with_splash_start(past);
    app.tick(); // transition to SplashFade
    // Force directly to Office state (avoids waiting for SPLASH_FADE_DURATION in tests)
    app.state = AppState::Office;
    assert!(matches!(app.state, AppState::Office));
    app.tick_counter = 0;
    app.agents = agents;
    // Use FilterMode::All so tests creating agents with arbitrary cwds pass the filter
    app.config.filter_mode = FilterMode::All;
    app
}

/// Build a minimal SessionInfo for use in from_session tests.
fn fake_session(project_name: &str, is_subagent: bool) -> SessionInfo {
    SessionInfo {
        jsonl_path: PathBuf::from(format!("/fake/.claude/projects/{project_name}/session.jsonl")),
        project_name: project_name.to_string(),
        cwd: None,
        is_subagent,
        last_modified: SystemTime::now(),
    }
}

/// Write a JSONL line to a temp file, returning the path.
/// Used for handle_fs_event tests that need a readable file.
fn write_temp_jsonl(content: &str) -> (tempfile::NamedTempFile, PathBuf) {
    use std::io::Write;
    let mut f = tempfile::NamedTempFile::new().unwrap();
    writeln!(f, "{content}").unwrap();
    let path = f.path().to_path_buf();
    (f, path)
}

fn append_jsonl(file: &mut tempfile::NamedTempFile, content: &str) {
    use std::io::Write;
    writeln!(file, "{content}").unwrap();
    file.flush().unwrap();
}

fn make_buf(w: u16, h: u16) -> Buffer {
    Buffer::empty(Rect::new(0, 0, w, h))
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
// Inactivity timeout
// ---------------------------------------------------------------------------

#[test]
fn test_idle_timeout_dims_agent() {
    // Agent has idle_ticks just below the threshold.
    // After one tick it should cross IDLE_TIMEOUT_TICKS and transition to Idle.
    let info = fake_session("my-proj", false);
    let mut agent = AgentState::from_session(&info, None);
    // Force it to a working state
    agent.activity = ToolActivity::Coding;
    agent.status = AgentStatus::Working;
    // Set idle_ticks to threshold - 1 so next tick crosses the boundary
    agent.idle_ticks = IDLE_TIMEOUT_TICKS - 1;
    // In debug builds, keep mock_tick in the Coding range so advance_mock_events
    // does not independently trigger a transition (we want the inactivity timeout to).
    #[cfg(debug_assertions)]
    { agent.mock_tick = 45; }

    let mut app = make_office_app(vec![agent]);
    app.tick();

    assert_eq!(
        app.agents[0].activity,
        ToolActivity::Idle,
        "Agent should dim to Idle after IDLE_TIMEOUT_TICKS ticks"
    );
    assert_eq!(
        app.agents[0].status,
        AgentStatus::Idle,
        "Agent status should become Idle after timeout"
    );
    assert!(
        app.agents[0].bubble_text.is_none(),
        "Bubble should be cleared when agent goes idle"
    );
}

#[test]
fn test_idle_timeout_does_not_fire_early() {
    // Agent at threshold - 2 should NOT transition yet.
    let info = fake_session("my-proj", false);
    let mut agent = AgentState::from_session(&info, None);
    agent.activity = ToolActivity::Coding;
    agent.status = AgentStatus::Working;
    agent.idle_ticks = IDLE_TIMEOUT_TICKS - 2;
    // In debug builds, keep mock_tick in the Coding range (35..=59) so
    // advance_mock_events does not override the activity before we can assert.
    #[cfg(debug_assertions)]
    { agent.mock_tick = 45; }

    let mut app = make_office_app(vec![agent]);
    app.tick();

    assert_ne!(
        app.agents[0].activity,
        ToolActivity::Idle,
        "Agent should NOT dim before IDLE_TIMEOUT_TICKS"
    );
}

// ---------------------------------------------------------------------------
// Removal timeout
// ---------------------------------------------------------------------------

#[test]
fn test_removal_timeout_removes_agent() {
    // Agent with idle_ticks at REMOVAL_TIMEOUT_TICKS should be removed after tick().
    let info = fake_session("dead-proj", false);
    let mut agent = AgentState::from_session(&info, None);
    agent.idle_ticks = REMOVAL_TIMEOUT_TICKS;

    let mut app = make_office_app(vec![agent]);
    assert_eq!(app.agents.len(), 1, "Should start with 1 agent");
    app.tick();
    assert_eq!(
        app.agents.len(),
        0,
        "Agent with idle_ticks >= REMOVAL_TIMEOUT_TICKS should be removed"
    );
}

#[test]
fn test_removal_timeout_preserves_demo_agents() {
    // Agents without a jsonl_path (debug demo agents) should never be removed.
    let agent = AgentState::new("demo-agent".to_string(), AgentStatus::Idle);
    // demo agents have jsonl_path = None
    assert!(agent.jsonl_path.is_none());

    let mut app = make_office_app(vec![agent]);
    // Manually bump idle_ticks past the removal threshold
    app.agents[0].idle_ticks = REMOVAL_TIMEOUT_TICKS + 1000;
    app.tick();
    assert_eq!(
        app.agents.len(),
        1,
        "Demo agents (no jsonl_path) should never be removed by the removal timeout"
    );
}

// ---------------------------------------------------------------------------
// Desk overflow eviction
// ---------------------------------------------------------------------------

#[test]
fn test_desk_overflow_eviction() {
    // Fill the office with MAX_AGENTS agents, each with varying idle_ticks.
    // Then call handle_fs_event with a new (unknown) JSONL path.
    // The agent with the highest idle_ticks should be evicted; new agent should be added.

    let (temp_file, new_path) = write_temp_jsonl(
        r#"{"type":"assistant","cwd":"/projects/newcomer","message":{"content":[{"type":"tool_use","name":"Bash","input":{"command":"ls"}}]}}"#,
    );

    let agents: Vec<AgentState> = (0..MAX_AGENTS)
        .map(|i| {
            let info = fake_session(&format!("proj-{i}"), false);
            let mut a = AgentState::from_session(&info, None);
            a.idle_ticks = i as u32 * 100; // proj-7 has highest idle_ticks
            a
        })
        .collect();

    // Mark the agent with highest idle_ticks so we can verify eviction
    let expected_evict_name = agents
        .iter()
        .max_by_key(|a| a.idle_ticks)
        .map(|a| a.project_name.clone())
        .unwrap();

    let mut app = make_office_app(agents);
    assert_eq!(app.agents.len(), MAX_AGENTS, "Should start at MAX_AGENTS");

    app.handle_fs_event(new_path.clone());

    assert_eq!(
        app.agents.len(),
        MAX_AGENTS,
        "Agent count should remain MAX_AGENTS after eviction + add"
    );

    // The evicted agent should no longer be present
    let still_has_evicted = app
        .agents
        .iter()
        .any(|a| a.project_name == expected_evict_name);
    assert!(
        !still_has_evicted,
        "Longest-idle agent ({expected_evict_name}) should have been evicted"
    );

    // The new agent should be present (path matches)
    let new_agent = app
        .agents
        .iter()
        .find(|a| a.jsonl_path.as_deref() == Some(&new_path));
    assert!(
        new_agent.is_some(),
        "New agent for {new_path:?} should have been added after eviction"
    );

    drop(temp_file); // keep file alive until after handle_fs_event
}

// ---------------------------------------------------------------------------
// Subagent label prefix
// ---------------------------------------------------------------------------

#[test]
fn test_subagent_label_prefix() {
    let info = fake_session("my-proj", true); // is_subagent = true
    let agent = AgentState::from_session(&info, None);
    assert!(
        agent.project_name.starts_with("sub:"),
        "Subagent should have 'sub:' prefix, got: {:?}",
        agent.project_name
    );
}

#[test]
fn test_non_subagent_no_prefix() {
    let info = fake_session("my-proj", false);
    let agent = AgentState::from_session(&info, None);
    assert!(
        !agent.project_name.starts_with("sub:"),
        "Regular agent should NOT have 'sub:' prefix, got: {:?}",
        agent.project_name
    );
    assert_eq!(agent.project_name, "my-proj");
}

// ---------------------------------------------------------------------------
// Duplicate name suffix
// ---------------------------------------------------------------------------

#[test]
fn test_duplicate_name_suffix() {
    // Two sessions with same project_name get suffixed labels
    let info1 = fake_session("shared-proj", false);
    let info2 = fake_session("shared-proj", false);

    let agent1 = AgentState::from_session(&info1, None); // first — no suffix
    let agent2 = AgentState::from_session(&info2, Some(2)); // second — "#2" suffix

    assert_eq!(
        agent1.project_name, "shared-proj",
        "First agent should have no suffix"
    );
    assert!(
        agent2.project_name.contains("#2"),
        "Second agent should have '#2' suffix, got: {:?}",
        agent2.project_name
    );
}

#[test]
fn test_first_instance_has_no_suffix() {
    let info = fake_session("solo-proj", false);
    let agent = AgentState::from_session(&info, None);
    assert_eq!(agent.project_name, "solo-proj");
    assert!(
        !agent.project_name.contains('#'),
        "First instance should not have '#' suffix"
    );
}

// ---------------------------------------------------------------------------
// handle_fs_event: update existing agent
// ---------------------------------------------------------------------------

#[test]
fn test_handle_fs_event_updates_existing() {
    // Agent with a known jsonl_path. handle_fs_event should update its activity.
    let (temp_file, path) = write_temp_jsonl(
        r#"{"type":"assistant","cwd":"/projects/known","message":{"content":[{"type":"tool_use","name":"Bash","input":{"command":"cargo test"}}]}}"#,
    );

    let info = fake_session("known", false);
    let mut agent = AgentState::from_session(&info, None);
    agent.jsonl_path = Some(path.clone());
    agent.activity = ToolActivity::Idle;
    agent.idle_ticks = 500; // Has been idle

    let mut app = make_office_app(vec![agent]);
    assert_eq!(app.agents.len(), 1);

    app.handle_fs_event(path.clone());

    assert_eq!(app.agents.len(), 1, "Should still have 1 agent (updated, not added)");
    assert_eq!(
        app.agents[0].activity,
        ToolActivity::Running,
        "Activity should update to Running for Bash tool"
    );
    assert_eq!(
        app.agents[0].idle_ticks, 0,
        "idle_ticks should reset to 0 on activity event"
    );
    assert!(
        app.agents[0].bubble_text.is_some(),
        "Bubble text should be set after activity update"
    );

    drop(temp_file);
}

// ---------------------------------------------------------------------------
// handle_fs_event: create new agent
// ---------------------------------------------------------------------------

#[test]
fn test_handle_fs_event_creates_new() {
    // Unknown path creates a new agent
    let (temp_file, path) = write_temp_jsonl(
        r#"{"type":"assistant","cwd":"/projects/brand-new","message":{"content":[{"type":"tool_use","name":"Read","input":{"file_path":"/projects/brand-new/src/main.rs"}}]}}"#,
    );

    let mut app = make_office_app(vec![]);
    assert_eq!(app.agents.len(), 0);

    app.handle_fs_event(path.clone());

    assert_eq!(app.agents.len(), 1, "New agent should be created for unknown path");
    let new_agent = &app.agents[0];
    assert_eq!(
        new_agent.jsonl_path.as_deref(),
        Some(path.as_path()),
        "New agent should have the jsonl_path set"
    );

    drop(temp_file);
}

#[test]
fn walking_route_created_on_state_change() {
    let (temp_file, path) = write_temp_jsonl(
        r#"{"type":"assistant","cwd":"/projects/walker","message":{"content":[{"type":"tool_use","name":"Bash","input":{"command":"cargo test"}}]}}"#,
    );

    let info = fake_session("walker", false);
    let mut agent = AgentState::from_session(&info, None);
    agent.jsonl_path = Some(path.clone());
    agent.desk_slot = 0;
    agent.walk_anchor = desk_anchor(0);
    agent.preferred_activity_pad = 2;

    let mut app = make_office_app(vec![agent]);
    app.handle_fs_event(path.clone());

    let agent = &app.agents[0];
    let walk = agent.walk.as_ref().expect("expected a walking route");
    assert_eq!(agent.activity, ToolActivity::Running);
    assert_eq!(walk.target, AnchorTarget::ActivityPad(2));
    assert_eq!(walk.path.first(), Some(&desk_anchor(0)));
    assert_eq!(walk.path.last(), Some(&activity_pads()[2]));
    assert!(walk.path.len() > 1, "route should leave the desk");

    drop(temp_file);
}

#[test]
fn walking_reroute_after_stability_window() {
    let (mut temp_file, path) = write_temp_jsonl(
        r#"{"type":"assistant","cwd":"/projects/walker","message":{"content":[{"type":"tool_use","name":"Bash","input":{"command":"cargo test"}}]}}"#,
    );

    let info = fake_session("walker", false);
    let mut agent = AgentState::from_session(&info, None);
    agent.jsonl_path = Some(path.clone());
    agent.desk_slot = 0;
    agent.walk_anchor = desk_anchor(0);
    agent.preferred_activity_pad = 0;

    let mut app = make_office_app(vec![agent]);
    app.handle_fs_event(path.clone());
    let original_target = app.agents[0].walk.as_ref().unwrap().target;

    app.tick();
    append_jsonl(&mut temp_file, r#"{"type":"user","cwd":"/projects/walker"}"#);
    app.handle_fs_event(path.clone());

    let walk = app.agents[0].walk.as_ref().expect("walk should still be active");
    assert_eq!(walk.target, original_target);
    assert_eq!(walk.pending_target, Some(AnchorTarget::Desk));
    assert_eq!(walk.pending_ticks, 1);

    app.tick();
    assert_eq!(app.agents[0].walk.as_ref().unwrap().target, original_target);
    app.tick();
    assert_eq!(app.agents[0].walk.as_ref().unwrap().target, original_target);

    let anchor_after_step = app.agents[0].walk_anchor;
    app.tick();

    let rerouted = app.agents[0].walk.as_ref().expect("expected rerouted walk");
    assert_eq!(rerouted.target, AnchorTarget::Desk);
    assert_eq!(rerouted.path.first(), Some(&anchor_after_step));
}

#[test]
fn fade_out_from_walk_position() {
    let walk_anchor = activity_pads()[4];
    let mut agent = AgentState::new("fade-walk".to_string(), AgentStatus::Working);
    agent.persona = 4;
    agent.desk_slot = 0;
    agent.walk_anchor = walk_anchor;
    agent.activity = ToolActivity::Coding;
    agent.fade_progress = 0.5;
    agent.fading_out = true;

    let mut buf = make_buf(80, 24);
    office_minions::render::office::render_office(*buf.area(), &mut buf, &[agent], None);

    let sprite = sprites::pose_sprite(4, ToolActivity::Coding.pose_index(), false);
    let (walk_x, walk_y) =
        office_minions::render::office::anchor_to_sprite_origin(*buf.area(), walk_anchor);
    let (desk_x, desk_y) =
        office_minions::render::office::anchor_to_sprite_origin(*buf.area(), desk_anchor(0));
    let walk_matches = count_sprite_symbol_matches(&buf, sprite, walk_x, walk_y);
    let desk_matches = count_sprite_symbol_matches(&buf, sprite, desk_x, desk_y);

    assert!(
        walk_matches >= 10,
        "Expected the fading sprite at the last walk anchor, found only {walk_matches} matching cells"
    );
    assert!(
        walk_matches > desk_matches + 4,
        "Fade-out should stay at the current walk position, not snap back to desk ({walk_matches} vs {desk_matches})"
    );
}

// ---------------------------------------------------------------------------
// App struct fields (compile-time validation)
// ---------------------------------------------------------------------------

#[test]
fn test_app_has_watcher_fields() {
    // Verify App has all required fields from the plan (compile-time test)
    let app = App::with_splash_start(Instant::now());
    // These field accesses will fail to compile if fields are missing
    let _ = &app.agents;
    let _ = &app.tick_counter;
    let _ = &app.should_quit;
    // The following are the new Phase 4 fields:
    let _: &Option<_> = &app._watcher;
    let _: &Option<_> = &app.fs_rx;
    let _: &HashMap<PathBuf, u64> = &app.file_offsets;
    let _: &HashMap<String, usize> = &app.name_counts;
}

#[test]
fn test_agent_state_has_lifecycle_fields() {
    // Verify AgentState has the new Phase 4 fields (compile-time test)
    let agent = AgentState::new("test".to_string(), AgentStatus::Idle);
    let _: &Option<PathBuf> = &agent.jsonl_path;
    let _: &u32 = &agent.idle_ticks;
    let _: &bool = &agent.is_subagent;
    let _: &usize = &agent.desk_slot;
    let _: &_ = &agent.walk_anchor;
    let _: &usize = &agent.preferred_activity_pad;
    let _: &Option<_> = &agent.walk;
}

// ---------------------------------------------------------------------------
// Constants
// ---------------------------------------------------------------------------

#[test]
fn test_lifecycle_constants() {
    // Sanity check on constant values documented in the plan
    assert_eq!(IDLE_TIMEOUT_TICKS, 600, "IDLE_TIMEOUT_TICKS should be 600 (~60s at 10Hz)");
    assert_eq!(
        REMOVAL_TIMEOUT_TICKS, 3000,
        "REMOVAL_TIMEOUT_TICKS should be 3000 (~5 min at 10Hz)"
    );
    assert_eq!(MAX_AGENTS, 8, "MAX_AGENTS should be 8 (desk capacity)");
}
