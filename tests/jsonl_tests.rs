/// Unit tests for JSONL parsing and session discovery (Plan 04-01, 06-01)
///
/// Covers: parse_tool_event, map_tool, project_name_from_cwd, is_subagent_path,
/// read_new_lines, is_recent, scan_claude_projects, extract_cwd_from_file, FilterMode filtering.
use std::io::Write as IoWrite;
use std::time::Duration;

use office_minions::app::{FilterMode, ToolActivity};
use office_minions::jsonl::{
    extract_cwd_from_file, is_recent, is_subagent_path, map_tool, parse_tool_event,
    project_name_from_cwd, read_new_lines, scan_claude_projects,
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
    // Use FilterMode::All to match v1.0 behavior for this existing test
    let sessions = scan_claude_projects(base, Duration::from_secs(300), &FilterMode::All);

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
    let sessions_stale = scan_claude_projects(base, Duration::from_secs(0), &FilterMode::All);
    assert!(
        sessions_stale.is_empty(),
        "Expected no sessions with 0-second max age"
    );
}

// ---------------------------------------------------------------------------
// Phase 6 Plan 01: extract_cwd_from_file and FilterMode-aware scan (Task 1)
// ---------------------------------------------------------------------------

#[test]
fn test_extract_cwd_from_file_finds_cwd() {
    use std::fs;
    let tmpdir = tempfile::TempDir::new().expect("tempdir");
    let path = tmpdir.path().join("session.jsonl");
    let line = r#"{"type":"assistant","cwd":"/Users/ashley/my-project","sessionId":"abc"}"#;
    fs::write(&path, format!("{line}\n")).unwrap();

    let cwd = extract_cwd_from_file(&path);
    assert!(cwd.is_some(), "extract_cwd_from_file should return Some when cwd field is present");
    let cwd_path = cwd.unwrap();
    assert_eq!(
        cwd_path,
        std::path::PathBuf::from("/Users/ashley/my-project"),
        "Extracted cwd should match the JSON cwd field"
    );
}

#[test]
fn test_extract_cwd_from_file_scans_all_lines() {
    // cwd is in the FIRST line, not the last — function must scan all lines backwards
    use std::fs;
    let tmpdir = tempfile::TempDir::new().expect("tempdir");
    let path = tmpdir.path().join("session.jsonl");
    // First line has cwd, later lines do not
    let content = concat!(
        r#"{"type":"user","cwd":"/Users/ashley/scan-test","sessionId":"abc"}"#, "\n",
        r#"{"type":"progress","toolUseId":"x"}"#, "\n",
        r#"{"type":"result","output":"done"}"#, "\n",
    );
    fs::write(&path, content).unwrap();

    let cwd = extract_cwd_from_file(&path);
    assert!(cwd.is_some(), "extract_cwd_from_file should find cwd even if not in last line");
}

#[test]
fn test_extract_cwd_from_file_returns_none_when_missing() {
    use std::fs;
    let tmpdir = tempfile::TempDir::new().expect("tempdir");
    let path = tmpdir.path().join("no_cwd.jsonl");
    let content = concat!(
        r#"{"type":"progress","toolUseId":"x"}"#, "\n",
        r#"{"type":"result","output":"done"}"#, "\n",
    );
    fs::write(&path, content).unwrap();

    let cwd = extract_cwd_from_file(&path);
    assert!(cwd.is_none(), "extract_cwd_from_file should return None when no cwd field exists");
}

#[test]
fn test_session_info_has_cwd_field() {
    use std::fs;
    let tmpdir = tempfile::TempDir::new().expect("tempdir");
    let base = tmpdir.path();
    let proj_dir = base.join("-Users-ashley-my-project");
    fs::create_dir_all(&proj_dir).unwrap();
    let jsonl_path = proj_dir.join("abc.jsonl");
    let line = r#"{"type":"assistant","cwd":"/Users/ashley/my-project","sessionId":"abc","message":{"role":"assistant","content":[]}}"#;
    fs::write(&jsonl_path, format!("{line}\n")).unwrap();

    let sessions = scan_claude_projects(base, Duration::from_secs(300), &FilterMode::All);
    assert!(!sessions.is_empty(), "Should find at least one session");
    // The cwd field should be populated
    let session = &sessions[0];
    assert!(
        session.cwd.is_some(),
        "SessionInfo.cwd should be populated when cwd is present in JSONL"
    );
}

#[test]
fn test_scan_filtermode_all_returns_all_sessions() {
    use std::fs;
    let tmpdir = tempfile::TempDir::new().expect("tempdir");
    let base = tmpdir.path();

    // Create two sessions with different cwd paths
    let proj_a = base.join("-Users-ashley-project-a");
    let proj_b = base.join("-Users-ashley-project-b");
    fs::create_dir_all(&proj_a).unwrap();
    fs::create_dir_all(&proj_b).unwrap();

    let line_a = r#"{"type":"assistant","cwd":"/Users/ashley/project-a","sessionId":"aaa","message":{"role":"assistant","content":[]}}"#;
    let line_b = r#"{"type":"assistant","cwd":"/Users/ashley/project-b","sessionId":"bbb","message":{"role":"assistant","content":[]}}"#;
    fs::write(proj_a.join("aaa.jsonl"), format!("{line_a}\n")).unwrap();
    fs::write(proj_b.join("bbb.jsonl"), format!("{line_b}\n")).unwrap();

    // FilterMode::All should return both sessions
    let sessions = scan_claude_projects(base, Duration::from_secs(300), &FilterMode::All);
    assert_eq!(sessions.len(), 2, "FilterMode::All should return all sessions");
}

#[test]
fn test_scan_filtermode_cwd_matches_exact_path() {
    use std::fs;
    let tmpdir = tempfile::TempDir::new().expect("tempdir");
    let base = tmpdir.path();

    // Create a real directory that we can canonicalize
    let real_project = tmpdir.path().join("my-real-project");
    fs::create_dir_all(&real_project).unwrap();

    // Create two sessions: one matching the canonical cwd, one with a different path
    let proj_dir = base.join("-enc-proj");
    fs::create_dir_all(&proj_dir).unwrap();

    // Session A matches the canonical path of real_project
    let canonical_path = std::fs::canonicalize(&real_project).expect("canonicalize");
    let cwd_a = canonical_path.to_str().unwrap();
    let line_a = format!(r#"{{"type":"assistant","cwd":"{cwd_a}","sessionId":"aaa","message":{{"role":"assistant","content":[]}}}}"#);
    fs::write(proj_dir.join("aaa.jsonl"), format!("{line_a}\n")).unwrap();

    // Session B has a completely different cwd
    let line_b = r#"{"type":"assistant","cwd":"/Users/different/other-project","sessionId":"bbb","message":{"role":"assistant","content":[]}}"#;
    fs::write(proj_dir.join("bbb.jsonl"), format!("{line_b}\n")).unwrap();

    // Filter to only real_project — should return only session A
    let filter = FilterMode::Cwd(canonical_path.clone());
    let sessions = scan_claude_projects(base, Duration::from_secs(300), &filter);
    assert_eq!(
        sessions.len(), 1,
        "FilterMode::Cwd should return only sessions matching the canonical path, got {:?}",
        sessions.iter().map(|s| &s.project_name).collect::<Vec<_>>()
    );
}

#[test]
fn test_scan_filtermode_cwd_excludes_missing_cwd_sessions() {
    use std::fs;
    let tmpdir = tempfile::TempDir::new().expect("tempdir");
    let base = tmpdir.path();

    // Create a filter path
    let real_project = tmpdir.path().join("filter-project");
    fs::create_dir_all(&real_project).unwrap();
    let canonical_path = std::fs::canonicalize(&real_project).expect("canonicalize");

    // Create a session WITHOUT a cwd field
    let proj_dir = base.join("-enc-missing-cwd");
    fs::create_dir_all(&proj_dir).unwrap();
    let line_no_cwd = r#"{"type":"progress","toolUseId":"x"}"#;
    fs::write(proj_dir.join("nocwd.jsonl"), format!("{line_no_cwd}\n")).unwrap();

    // With FilterMode::Cwd active, sessions with missing cwd should be excluded
    let filter = FilterMode::Cwd(canonical_path);
    let sessions = scan_claude_projects(base, Duration::from_secs(300), &filter);
    assert!(
        sessions.is_empty(),
        "Sessions with missing cwd should be excluded when FilterMode::Cwd is active"
    );
}

#[test]
fn test_scan_same_basename_different_paths_distinguished() {
    use std::fs;
    let tmpdir = tempfile::TempDir::new().expect("tempdir");
    let base = tmpdir.path();

    // Two sessions with same basename "myapp" but different full paths
    let real_project = tmpdir.path().join("real-myapp");
    fs::create_dir_all(&real_project).unwrap();
    let canonical_path = std::fs::canonicalize(&real_project).expect("canonicalize");

    let proj_dir = base.join("-enc-projects");
    fs::create_dir_all(&proj_dir).unwrap();

    // Session A: cwd matches canonical_path (e.g., /tmp/xyz/real-myapp)
    let cwd_a = canonical_path.to_str().unwrap();
    let line_a = format!(r#"{{"type":"assistant","cwd":"{cwd_a}","sessionId":"aaa","message":{{"role":"assistant","content":[]}}}}"#);
    fs::write(proj_dir.join("aaa.jsonl"), format!("{line_a}\n")).unwrap();

    // Session B: cwd is /some/other/myapp (same basename, different parent)
    let line_b = r#"{"type":"assistant","cwd":"/some/other/myapp","sessionId":"bbb","message":{"role":"assistant","content":[]}}"#;
    fs::write(proj_dir.join("bbb.jsonl"), format!("{line_b}\n")).unwrap();

    // Filter to canonical_path — only session A should match (not session B despite same basename)
    let filter = FilterMode::Cwd(canonical_path);
    let sessions = scan_claude_projects(base, Duration::from_secs(300), &filter);
    assert_eq!(
        sessions.len(), 1,
        "Sessions with same basename but different canonical paths must NOT be conflated"
    );
}
