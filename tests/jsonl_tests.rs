/// Unit tests for JSONL parsing and session discovery (Plan 04-01)
///
/// Covers: parse_tool_event, map_tool, project_name_from_cwd, is_subagent_path,
/// read_new_lines, is_recent, and scan_claude_projects.
use std::io::Write as IoWrite;
use std::time::Duration;

use office_minions::app::ToolActivity;
use office_minions::jsonl::{
    is_recent, is_subagent_path, map_tool, parse_tool_event, project_name_from_cwd, read_new_lines,
    scan_claude_projects,
};

// ---------------------------------------------------------------------------
// parse_tool_event — assistant with tool_use
// ---------------------------------------------------------------------------

#[test]
fn test_parse_tool_event_read() {
    let line = r#"{"type":"assistant","cwd":"/Users/a/proj","sessionId":"abc","message":{"role":"assistant","content":[{"type":"tool_use","name":"Read","input":{"file_path":"src/app.rs"}}]}}"#;
    let result = parse_tool_event(line);
    assert!(result.is_some(), "Expected Some for assistant Read event");
    let (activity, bubble) = result.unwrap();
    assert_eq!(activity, ToolActivity::Reading);
    assert!(bubble.contains("reading"), "Expected 'reading' in bubble: {bubble}");
}

#[test]
fn test_parse_tool_event_edit() {
    let line = r#"{"type":"assistant","cwd":"/Users/a/proj","sessionId":"abc","message":{"role":"assistant","content":[{"type":"tool_use","name":"Edit","input":{"file_path":"src/office.rs","old_string":"foo","new_string":"bar"}}]}}"#;
    let result = parse_tool_event(line);
    assert!(result.is_some(), "Expected Some for assistant Edit event");
    let (activity, bubble) = result.unwrap();
    assert_eq!(activity, ToolActivity::Coding);
    assert!(bubble.contains("editing"), "Expected 'editing' in bubble: {bubble}");
}

#[test]
fn test_parse_tool_event_bash() {
    let line = r#"{"type":"assistant","cwd":"/Users/a/proj","sessionId":"abc","message":{"role":"assistant","content":[{"type":"tool_use","name":"Bash","input":{"command":"cargo test --all","description":"run all tests"}}]}}"#;
    let result = parse_tool_event(line);
    assert!(result.is_some(), "Expected Some for assistant Bash event");
    let (activity, bubble) = result.unwrap();
    assert_eq!(activity, ToolActivity::Running);
    assert!(bubble.starts_with("$ "), "Expected '$ ' prefix in bubble: {bubble}");
    assert!(
        bubble.contains("cargo"),
        "Expected command start in bubble: {bubble}"
    );
}

#[test]
fn test_parse_tool_event_unknown_tool() {
    let line = r#"{"type":"assistant","cwd":"/Users/a/proj","sessionId":"abc","message":{"role":"assistant","content":[{"type":"tool_use","name":"SomeFutureTool","input":{"x":"y"}}]}}"#;
    let result = parse_tool_event(line);
    assert!(result.is_some(), "Expected Some for unknown tool");
    let (activity, bubble) = result.unwrap();
    assert_eq!(activity, ToolActivity::Coding);
    assert_eq!(bubble, "busy...");
}

#[test]
fn test_parse_tool_event_no_tool_use() {
    // Assistant text-only message — no tool_use block
    let line = r#"{"type":"assistant","cwd":"/Users/a/proj","sessionId":"abc","message":{"role":"assistant","content":[{"type":"text","text":"I'll help you with that."}]}}"#;
    let result = parse_tool_event(line);
    assert!(result.is_some(), "Expected Some for text-only assistant message");
    let (activity, bubble) = result.unwrap();
    assert_eq!(activity, ToolActivity::Reading);
    assert_eq!(bubble, "thinking...");
}

#[test]
fn test_parse_tool_event_user() {
    let line = r#"{"type":"user","cwd":"/Users/a/proj","sessionId":"abc","message":{"role":"user","content":"please fix the bug"}}"#;
    let result = parse_tool_event(line);
    assert!(result.is_some(), "Expected Some for user entry");
    let (activity, bubble) = result.unwrap();
    assert_eq!(activity, ToolActivity::Waiting);
    assert_eq!(bubble, "waiting...");
}

#[test]
fn test_parse_tool_event_progress() {
    let line = r#"{"type":"progress","cwd":"/Users/a/proj","sessionId":"abc","content":{}}"#;
    let result = parse_tool_event(line);
    assert!(result.is_none(), "Expected None for progress entry");
}

// ---------------------------------------------------------------------------
// map_tool — direct mapping tests
// ---------------------------------------------------------------------------

#[test]
fn test_map_tool_all_variants() {
    let empty_input = serde_json::json!({});

    // Read -> Reading
    let (act, bubble) = map_tool("Read", &serde_json::json!({"file_path": "src/main.rs"}));
    assert_eq!(act, ToolActivity::Reading);
    assert!(bubble.starts_with("reading"), "Read bubble: {bubble}");

    // Grep -> Reading
    let (act, bubble) = map_tool("Grep", &serde_json::json!({"pattern": "fn test", "path": "src/app.rs"}));
    assert_eq!(act, ToolActivity::Reading);
    assert!(bubble.starts_with("reading"), "Grep bubble: {bubble}");

    // Glob -> Reading
    let (act, bubble) = map_tool("Glob", &serde_json::json!({"pattern": "**/*.rs", "path": "src"}));
    assert_eq!(act, ToolActivity::Reading);
    assert!(bubble.starts_with("reading"), "Glob bubble: {bubble}");

    // Edit -> Coding
    let (act, bubble) = map_tool("Edit", &serde_json::json!({"file_path": "src/lib.rs"}));
    assert_eq!(act, ToolActivity::Coding);
    assert!(bubble.starts_with("editing"), "Edit bubble: {bubble}");

    // Write -> Coding
    let (act, bubble) = map_tool("Write", &serde_json::json!({"file_path": "output.txt"}));
    assert_eq!(act, ToolActivity::Coding);
    assert!(bubble.starts_with("editing"), "Write bubble: {bubble}");

    // Bash -> Running
    let (act, bubble) = map_tool("Bash", &serde_json::json!({"command": "cargo build --release"}));
    assert_eq!(act, ToolActivity::Running);
    assert!(bubble.starts_with("$ "), "Bash bubble: {bubble}");

    // Task -> Coding, spawning prefix
    let (act, bubble) = map_tool("Task", &serde_json::json!({"description": "implement the feature", "prompt": "..."}));
    assert_eq!(act, ToolActivity::Coding);
    assert!(bubble.starts_with("spawning:"), "Task bubble: {bubble}");

    // Agent -> Coding
    let (act, bubble) = map_tool("Agent", &empty_input);
    assert_eq!(act, ToolActivity::Coding);
    assert_eq!(bubble, "delegating...");

    // Unknown -> Coding, busy...
    let (act, bubble) = map_tool("CompletelyUnknownTool", &empty_input);
    assert_eq!(act, ToolActivity::Coding);
    assert_eq!(bubble, "busy...");
}

// ---------------------------------------------------------------------------
// project_name_from_cwd
// ---------------------------------------------------------------------------

#[test]
fn test_project_name_from_cwd() {
    assert_eq!(project_name_from_cwd("/Users/ashley/my-project"), "my-project");
    assert_eq!(project_name_from_cwd("/Users/ashley/proj"), "proj");
    assert_eq!(project_name_from_cwd("/simple"), "simple");
    assert_eq!(project_name_from_cwd(""), "unknown");
    assert_eq!(project_name_from_cwd("/"), "unknown");
}

// ---------------------------------------------------------------------------
// is_subagent_path
// ---------------------------------------------------------------------------

#[test]
fn test_is_subagent_path() {
    use std::path::Path;

    // Positive cases: path contains "subagents/" and filename starts with "agent-"
    assert!(
        is_subagent_path(Path::new(
            "/home/user/.claude/projects/enc-proj/abc123/subagents/agent-def456.jsonl"
        )),
        "Expected subagent path to be detected"
    );
    assert!(
        is_subagent_path(Path::new("foo/subagents/agent-abc.jsonl")),
        "Relative subagent path"
    );

    // Negative cases
    assert!(
        !is_subagent_path(Path::new(
            "/home/user/.claude/projects/enc-proj/abc123.jsonl"
        )),
        "Parent JSONL should not be flagged as subagent"
    );
    assert!(
        !is_subagent_path(Path::new("foo/abc.jsonl")),
        "Plain JSONL should not be flagged as subagent"
    );
    assert!(
        !is_subagent_path(Path::new("subagents/regular.jsonl")),
        "File in subagents dir but not starting with agent- should not be flagged"
    );
}

// ---------------------------------------------------------------------------
// read_new_lines — incremental offset tracking
// ---------------------------------------------------------------------------

#[test]
fn test_read_new_lines_incremental() {
    use std::collections::HashMap;
    use std::path::PathBuf;

    let mut tmpfile = tempfile::NamedTempFile::new().expect("tempfile");
    let path = tmpfile.path().to_path_buf();
    let mut offsets: HashMap<PathBuf, u64> = HashMap::new();

    // Write two lines to the file
    writeln!(tmpfile, r#"{{"type":"user"}}"#).unwrap();
    writeln!(tmpfile, r#"{{"type":"assistant"}}"#).unwrap();
    tmpfile.flush().unwrap();

    // First read: offset 0 → should return both lines
    let lines1 = read_new_lines(&path, &mut offsets).expect("first read");
    assert_eq!(lines1.len(), 2, "Expected 2 lines on first read, got: {lines1:?}");

    // Second read with no new data: should return empty
    let lines2 = read_new_lines(&path, &mut offsets).expect("second read");
    assert_eq!(lines2.len(), 0, "Expected 0 new lines after no append");

    // Append a new line
    writeln!(tmpfile, r#"{{"type":"progress"}}"#).unwrap();
    tmpfile.flush().unwrap();

    // Third read: only the newly appended line should come back
    let lines3 = read_new_lines(&path, &mut offsets).expect("third read");
    assert_eq!(lines3.len(), 1, "Expected 1 new line after append, got: {lines3:?}");
    assert!(lines3[0].contains("progress"), "Expected progress line: {}", lines3[0]);
}

// ---------------------------------------------------------------------------
// is_recent
// ---------------------------------------------------------------------------

#[test]
fn test_is_recent() {
    let tmpfile = tempfile::NamedTempFile::new().expect("tempfile");
    let path = tmpfile.path();

    // A file just created should be very recent
    assert!(
        is_recent(path, Duration::from_secs(300)),
        "Newly created file should be recent (within 300s)"
    );

    // A very short max_age of 0 — should not be recent
    // (file was modified "now" but 0 seconds have elapsed tolerance)
    // We check Duration::ZERO behavior: now() - mtime < 0 is always false
    // So is_recent with Duration::ZERO: elapsed > 0 which is >= 0 but our check is < max_age.
    // Duration::ZERO: elapsed may be ~0ns so this is a race, skip this assertion.

    // Non-existent path should return false
    assert!(
        !is_recent(std::path::Path::new("/nonexistent/path/file.jsonl"), Duration::from_secs(300)),
        "Non-existent file should return false"
    );
}

// ---------------------------------------------------------------------------
// scan_claude_projects
// ---------------------------------------------------------------------------

#[test]
fn test_scan_claude_projects() {
    use std::fs;
    use std::path::PathBuf;

    let tmpdir = tempfile::TempDir::new().expect("tempdir");
    let base = tmpdir.path();

    // Create mock project directory structure
    let proj_dir = base.join("-Users-ashley-my-project");
    fs::create_dir_all(&proj_dir).unwrap();

    // Parent session JSONL
    let parent_jsonl: PathBuf = proj_dir.join("abc123.jsonl");
    let parent_line = r#"{"type":"assistant","cwd":"/Users/ashley/my-project","sessionId":"abc123","message":{"role":"assistant","content":[]}}"#;
    fs::write(&parent_jsonl, format!("{parent_line}\n")).unwrap();

    // Subagent JSONL
    let sub_dir = proj_dir.join("abc123").join("subagents");
    fs::create_dir_all(&sub_dir).unwrap();
    let sub_jsonl = sub_dir.join("agent-def456.jsonl");
    let sub_line = r#"{"type":"assistant","cwd":"/Users/ashley/my-project","sessionId":"abc123","agentId":"def456","message":{"role":"assistant","content":[]}}"#;
    fs::write(&sub_jsonl, format!("{sub_line}\n")).unwrap();

    // Scan with 5-minute max age — both files were just written so should be found
    let sessions = scan_claude_projects(base, Duration::from_secs(300));

    assert!(
        !sessions.is_empty(),
        "Expected at least one session in scan results"
    );

    // Check project_name extracted from cwd
    for session in &sessions {
        assert_eq!(
            session.project_name, "my-project",
            "project_name should be last cwd segment"
        );
    }

    // At least one should be detected as subagent
    let has_subagent = sessions.iter().any(|s| s.is_subagent);
    assert!(has_subagent, "Expected at least one subagent session");

    // Parent session should not be subagent
    let has_parent = sessions.iter().any(|s| !s.is_subagent);
    assert!(has_parent, "Expected at least one non-subagent session");

    // Scan with 0 seconds max age — nothing should be returned
    let sessions_stale = scan_claude_projects(base, Duration::from_secs(0));
    assert!(
        sessions_stale.is_empty(),
        "Expected no sessions with 0-second max age"
    );
}
