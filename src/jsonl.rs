/// JSONL scanning, incremental reading, and tool-to-activity mapping.
///
/// This module provides the data layer for live Claude Code session monitoring:
/// - Discovery of JSONL session files under a base directory
/// - Incremental tail-follow reading (byte-offset tracking)
/// - Parsing JSONL entries to ToolActivity states and speech bubble text
///
/// All functions in this module are pure (no side effects beyond filesystem I/O)
/// and can be tested independently from the App integration.
use std::collections::HashMap;
use std::fs::{self, File};
use std::io::{self, BufRead, BufReader, Seek, SeekFrom};
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use crate::app::ToolActivity;

// ---------------------------------------------------------------------------
// Types
// ---------------------------------------------------------------------------

/// Metadata about a discovered Claude Code session JSONL file.
#[derive(Debug, Clone)]
pub struct SessionInfo {
    /// Absolute path to the JSONL file
    pub jsonl_path: PathBuf,
    /// Project name derived from the `cwd` field in the JSONL (basename only, for display)
    pub project_name: String,
    /// Full working directory path extracted from the JSONL (for filtering)
    pub cwd: Option<PathBuf>,
    /// Whether this is a subagent session (path pattern: */subagents/agent-*.jsonl)
    pub is_subagent: bool,
    /// File modification time (from filesystem metadata)
    pub last_modified: SystemTime,
}

// ---------------------------------------------------------------------------
// Session Discovery
// ---------------------------------------------------------------------------

/// Walk `base` directory recursively (depth ≤ 4) and return all JSONL session files
/// whose modification time is within `max_age` of now.
///
/// Skips `*.meta.json` files. Results are filtered by `filter_mode` (canonical cwd
/// comparison) BEFORE the sort and truncate — so filtered-out sessions never steal
/// desk slots. Results are sorted by last_modified descending and limited to 8 entries.
///
/// The project name for each session is extracted from the `cwd` field in the
/// JSONL file — see Pitfall 4 in RESEARCH.md.
pub fn scan_claude_projects(
    base: &Path,
    max_age: Duration,
    filter_mode: &crate::app::FilterMode,
) -> Vec<SessionInfo> {
    let mut sessions: Vec<SessionInfo> = Vec::new();
    collect_jsonl_files(base, 0, 4, max_age, &mut sessions);

    // Filter by cwd BEFORE sort and truncate (locked decision: filter before truncate(8))
    if let crate::app::FilterMode::Cwd(filter_path) = filter_mode {
        sessions.retain(|s| {
            s.cwd
                .as_ref()
                .and_then(|p| std::fs::canonicalize(p).ok())
                .map(|canonical| &canonical == filter_path)
                .unwrap_or(false) // missing cwd = exclude
        });
    }

    // Sort by last_modified descending (most recently active first)
    sessions.sort_by(|a, b| b.last_modified.cmp(&a.last_modified));

    // Cap at 8 (desk capacity)
    sessions.truncate(8);
    sessions
}

/// Recursive helper: walk `dir` up to `max_depth` levels, collecting JSONL files.
fn collect_jsonl_files(
    dir: &Path,
    depth: usize,
    max_depth: usize,
    max_age: Duration,
    out: &mut Vec<SessionInfo>,
) {
    if depth > max_depth {
        return;
    }
    let entries = match fs::read_dir(dir) {
        Ok(e) => e,
        Err(_) => return,
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            collect_jsonl_files(&path, depth + 1, max_depth, max_age, out);
        } else if let Some(name) = path.file_name().and_then(|n| n.to_str()) {
            // Skip meta files; only process .jsonl files
            if name.ends_with(".meta.json") || !name.ends_with(".jsonl") {
                continue;
            }
            // Filter by mtime
            if !is_recent(&path, max_age) {
                continue;
            }
            let last_modified = match fs::metadata(&path).and_then(|m| m.modified()) {
                Ok(t) => t,
                Err(_) => continue,
            };
            // Extract cwd and project name from inside the file
            let cwd = extract_cwd_from_file(&path);
            let project_name = cwd
                .as_ref()
                .and_then(|p| p.to_str())
                .map(|s| project_name_from_cwd(s))
                .unwrap_or_else(|| "unknown".to_string());
            let is_subagent = is_subagent_path(&path);
            out.push(SessionInfo {
                jsonl_path: path,
                project_name,
                cwd,
                is_subagent,
                last_modified,
            });
        }
    }
}

/// Scan ALL lines of a JSONL file (backwards) looking for a `cwd` field.
///
/// Returns `Some(PathBuf)` from the first line (scanning back-to-front) that
/// contains a parseable JSON object with a `cwd` string field. Returns `None`
/// if the file is unreadable or no line contains a `cwd` field.
///
/// Scanning all lines (not just the last parseable one) avoids Pitfall 4 from
/// RESEARCH.md: the last line of a session file may be a `progress` entry that
/// does not carry a `cwd` field.
pub fn extract_cwd_from_file(path: &Path) -> Option<PathBuf> {
    let content = fs::read_to_string(path).ok()?;
    for line in content.lines().rev() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        if let Ok(v) = serde_json::from_str::<serde_json::Value>(trimmed) {
            if let Some(cwd_str) = v["cwd"].as_str() {
                return Some(PathBuf::from(cwd_str));
            }
        }
    }
    None
}

// ---------------------------------------------------------------------------
// Path Helpers
// ---------------------------------------------------------------------------

/// Extract the project name from an absolute path by returning the last segment.
///
/// `/Users/ashley/my-project` → `"my-project"`
/// `""` or `"/"` → `"unknown"`
pub fn project_name_from_cwd(cwd: &str) -> String {
    Path::new(cwd)
        .file_name()
        .and_then(|n| n.to_str())
        .filter(|s| !s.is_empty())
        .unwrap_or("unknown")
        .to_string()
}

/// Return true if the JSONL file lives in a `subagents/` directory AND its
/// filename starts with `"agent-"`. This distinguishes subagent sessions from
/// parent sessions — see Pitfall 5 in RESEARCH.md.
pub fn is_subagent_path(path: &Path) -> bool {
    let has_subagents_component = path.components().any(|c| {
        c.as_os_str()
            .to_str()
            .map(|s| s == "subagents")
            .unwrap_or(false)
    });
    let starts_with_agent = path
        .file_name()
        .and_then(|n| n.to_str())
        .map(|name| name.starts_with("agent-"))
        .unwrap_or(false);
    has_subagents_component && starts_with_agent
}

/// Return true if `path` was modified within `max_age` of now.
///
/// Returns false on any I/O error (missing file, permission denied, etc.).
pub fn is_recent(path: &Path, max_age: Duration) -> bool {
    fs::metadata(path)
        .and_then(|m| m.modified())
        .map(|mtime| {
            SystemTime::now()
                .duration_since(mtime)
                .unwrap_or(Duration::MAX)
                < max_age
        })
        .unwrap_or(false)
}

// ---------------------------------------------------------------------------
// Incremental Tail-Follow Reading
// ---------------------------------------------------------------------------

/// Read only the lines appended to `path` since the last call.
///
/// `offsets` maps each file path to its last read byte position. On first call
/// (no entry in `offsets`), reads from the beginning and records the final offset.
/// On subsequent calls, seeks to the stored offset and reads new lines only.
///
/// **File rotation safety (Pitfall 2):** If the stored offset is larger than the
/// current file size (file was replaced/truncated), the offset is reset to 0 and
/// the file is re-read from the start.
///
/// Empty lines are skipped in the returned vec.
pub fn read_new_lines(
    path: &Path,
    offsets: &mut HashMap<PathBuf, u64>,
) -> io::Result<Vec<String>> {
    let mut file = File::open(path)?;
    let file_len = file.seek(SeekFrom::End(0))?;

    let stored_offset = *offsets.get(path).unwrap_or(&0);
    let seek_to = if stored_offset > file_len {
        // File was rotated / truncated — reset to beginning
        0
    } else {
        stored_offset
    };

    file.seek(SeekFrom::Start(seek_to))?;
    let mut reader = BufReader::new(&file);
    let mut lines: Vec<String> = Vec::new();
    let mut line = String::new();

    loop {
        line.clear();
        let n = reader.read_line(&mut line)?;
        if n == 0 {
            break;
        }
        let trimmed = line.trim_end().to_string();
        if !trimmed.is_empty() {
            lines.push(trimmed);
        }
    }

    // Record new position (after all reads)
    let new_offset = reader.into_inner().seek(SeekFrom::Current(0))?;
    offsets.insert(path.to_path_buf(), new_offset);

    Ok(lines)
}

// ---------------------------------------------------------------------------
// JSONL Event Parsing
// ---------------------------------------------------------------------------

/// Parse a single JSONL line and return the corresponding `(ToolActivity, bubble_text)`.
///
/// Returns `None` for non-actionable entries (progress, file-history-snapshot, etc.)
///
/// Mapping:
/// - `type: "assistant"` with tool_use → `map_tool()` result
/// - `type: "assistant"` with no tool_use → `(Reading, "thinking...")`
/// - `type: "user"` → `(Waiting, "waiting...")`
/// - anything else → `None`
pub fn parse_tool_event(line: &str) -> Option<(ToolActivity, String)> {
    let v: serde_json::Value = serde_json::from_str(line).ok()?;
    match v["type"].as_str()? {
        "assistant" => {
            // Look for first tool_use block in message.content
            if let Some(content) = v["message"]["content"].as_array() {
                for block in content {
                    if block["type"].as_str() == Some("tool_use") {
                        let tool_name = block["name"].as_str().unwrap_or("");
                        let input = &block["input"];
                        return Some(map_tool(tool_name, input));
                    }
                }
            }
            // No tool_use found — assistant is thinking/composing a text response
            Some((ToolActivity::Reading, "thinking...".to_string()))
        }
        "user" => Some((ToolActivity::Waiting, "waiting...".to_string())),
        // progress, file-history-snapshot, and any other types are non-actionable
        _ => None,
    }
}

/// Map a tool name and its input to a `(ToolActivity, bubble_text)` pair.
///
/// Tool-to-activity mapping (per CONTEXT.md locked decisions):
/// - Read / Grep / Glob → `Reading`, bubble shows abbreviated path
/// - Edit / Write / MultiEdit → `Coding`, bubble shows filename
/// - Bash → `Running`, bubble shows first 3 words of command
/// - Task → `Coding`, bubble shows first 12 chars of description
/// - Agent → `Coding`, bubble shows "delegating..."
/// - Unknown tools → `Coding`, bubble shows "busy..."  (safe fallback, no crash)
pub fn map_tool(name: &str, input: &serde_json::Value) -> (ToolActivity, String) {
    match name {
        "Read" | "Grep" | "Glob" => {
            let path = input["file_path"]
                .as_str()
                .or_else(|| input["path"].as_str())
                .unwrap_or("...");
            let short = last_two_segments(path);
            (ToolActivity::Reading, format!("reading {short}"))
        }
        "Edit" | "Write" | "MultiEdit" => {
            let path = input["file_path"].as_str().unwrap_or("...");
            (ToolActivity::Coding, format!("editing {}", last_segment(path)))
        }
        "Bash" => {
            let cmd = input["command"].as_str().unwrap_or("...");
            let short: String = cmd.split_whitespace().take(3).collect::<Vec<_>>().join(" ");
            (ToolActivity::Running, format!("$ {short}"))
        }
        "Task" => {
            let desc = input["description"].as_str().unwrap_or("spawning agent");
            let truncated = &desc[..desc.len().min(12)];
            (ToolActivity::Coding, format!("spawning: {truncated}"))
        }
        "Agent" => (ToolActivity::Coding, "delegating...".to_string()),
        _ => (ToolActivity::Coding, "busy...".to_string()),
    }
}

// ---------------------------------------------------------------------------
// Private path-shortening helpers
// ---------------------------------------------------------------------------

/// Return the last segment (filename) from a path string.
///
/// `/foo/bar/baz.rs` → `"baz.rs"`. Falls back to the full string.
fn last_segment(path: &str) -> &str {
    path.rsplit('/').next().unwrap_or(path)
}

/// Return the last two segments of a path string, joined by `/`.
///
/// `/foo/bar/baz/qux.rs` → `"baz/qux.rs"`. Falls back gracefully.
fn last_two_segments(path: &str) -> String {
    let parts: Vec<&str> = path.split('/').filter(|s| !s.is_empty()).collect();
    match parts.len() {
        0 => path.to_string(),
        1 => parts[0].to_string(),
        n => format!("{}/{}", parts[n - 2], parts[n - 1]),
    }
}
