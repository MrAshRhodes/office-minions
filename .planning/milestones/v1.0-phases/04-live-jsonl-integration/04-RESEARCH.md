# Phase 4: Live JSONL Integration - Research

**Researched:** 2026-03-13
**Domain:** Rust filesystem watching, JSONL parsing, async-to-sync event bridging, Claude Code session schema
**Confidence:** HIGH

<user_constraints>
## User Constraints (from CONTEXT.md)

### Locked Decisions

- Scan `~/.claude/projects/` recursively for JSONL files — zero configuration required (TUI-03)
- Use filesystem watcher (notify/notify-debouncer crate via FSEvents on macOS) for instant detection of new/changed files, with fallback to 2-second polling if watcher fails
- Subagent JSONL files (in `/subagents/` subdirectories) each get their own sprite — shows real parallelism
- On startup, only display sessions whose JSONL was modified within the last ~5 minutes — avoids flooding the office with stale ghosts from past sessions
- Semantic grouping of JSONL tool names to existing ToolActivity enum:
  - Read, Grep, Glob → Reading (hand-on-chin pose)
  - Edit, Write → Coding (hands-on-keyboard pose)
  - Bash → Running (working pose)
  - Agent → Coding
  - Text-only assistant responses (no tool_use) → Reading/thinking pose
  - User messages → Waiting
  - No recent activity → Idle
- Speech bubbles show tool-specific real information extracted from JSONL: "reading src/app.rs", "editing office.rs", "running cargo test" — uses actual file/command from tool_use input
- Unknown/new tool names default to Coding/Working status with a generic "busy..." bubble — safe fallback, no crashes on new Claude Code features
- Session end detected by inactivity timeout: JSONL not modified for ~60 seconds → agent dims to idle tint; ~5 minutes of silence → sprite removed from office
- Visual transition: agent dims immediately on idle timeout, then simply disappears when removed (Phase 5 adds fade-out polish)
- Desk overflow (>8 agents): evict the longest-idle agent to make room; if all active, show "+N more" in status bar
- Sticky desk assignments: agent keeps its desk position while it exists, even when idle/dimmed — only loses desk when fully removed
- Display label derived from JSONL `cwd` field — last path segment, truncated to 8 chars (matches existing AgentState::label())
- Multiple sessions in same project: append numbered suffix — "vibe-ag", "vibe-a#2", "vibe-a#3"
- Subagents labeled with parent context prefix: "sub:vibe" or similar visual indicator to distinguish from parent sessions
- Persona assignment deterministic from project name (existing persona_from_name() byte-sum mod 6) — same project always gets same character

### Claude's Discretion

- Exact inactivity timeout thresholds (suggested ~60s for idle, ~5min for removal — tune as needed)
- notify crate configuration and debounce interval
- JSONL parsing strategy (tail-follow vs periodic re-read)
- Exact speech bubble text formatting for tool-specific info (truncation, path shortening)
- How to bridge async filesystem events into the synchronous crossterm event loop
- Subagent label prefix format details

### Deferred Ideas (OUT OF SCOPE)

None — discussion stayed within phase scope
</user_constraints>

<phase_requirements>
## Phase Requirements

| ID | Description | Research Support |
|----|-------------|-----------------|
| AGENT-01 | Auto-discovers Claude Code agents by scanning `~/.claude/projects/` for JSONL transcript files | Confirmed JSONL schema, directory layout, recursive scan pattern using walkdir or std::fs::read_dir |
| AGENT-05 | New agents appear when new JSONL files are discovered; agents marked idle/gone when sessions end | notify 8.2.0 watcher + mpsc channel bridge + inactivity timer in App::tick() |
| TUI-03 | Starts without configuration — auto-discovers agents, no config file required | Initial scan at startup via App::default() in release builds replaces #[cfg(debug_assertions)] demo agents |
</phase_requirements>

## Summary

Phase 4 introduces real observability by reading Claude Code's JSONL transcript files from `~/.claude/projects/`. The JSONL schema has been directly verified against live files on this machine — field names are confirmed. The directory layout has a two-level structure: `~/.claude/projects/{encoded-cwd}/{session-id}.jsonl` for parent sessions, and `~/.claude/projects/{encoded-cwd}/{session-id}/subagents/agent-{id}.jsonl` for subagents.

The integration has two distinct mechanisms: an initial startup scan (reads mtime-filtered JSONL files synchronously) and a live watcher (notify 8.2.0 with std::sync::mpsc channel, injected into App::tick() via try_recv). The crossterm event loop already uses poll() with timeout which naturally yields time for try_recv() checks on each SIM_TICK — no async runtime is needed. A background thread running the notify watcher sends `PathBuf` change notifications through a channel; the main thread drains the channel on each 100ms simulation tick.

JSONL parsing strategy is incremental tail-follow: track last byte offset per file, seek to offset, read only new lines on each change event. This avoids re-parsing the entire file on every modification. serde_json's `from_str` is used to parse each line into `serde_json::Value` for flexible access without needing full Deserialize structs.

**Primary recommendation:** Use notify 8.2.0 with std::sync::mpsc sender as the EventHandler; bridge to App::tick() via try_recv in the simulation loop; parse JSONL incrementally by tracking byte offsets; derive all display state from the last `type: "assistant"` entry with `tool_use` content blocks.

## Standard Stack

### Core
| Library | Version | Purpose | Why Standard |
|---------|---------|---------|--------------|
| notify | 8.2.0 | Filesystem watcher (FSEvents on macOS, inotify on Linux) | Official cross-platform watcher; mpsc::Sender implements EventHandler directly |
| serde_json | 1.0.149 | Parse JSONL lines into Value | Flexible untyped access; no struct needed for deeply nested content; used by the whole Rust ecosystem |

### Supporting
| Library | Version | Purpose | When to Use |
|---------|---------|---------|-------------|
| notify-debouncer-mini | 0.7.0 | Debounced events (suppress rapid fire) | If raw notify produces too many spurious events; JSONL files append ~100ms intervals so debouncing may not be needed |

### Alternatives Considered
| Instead of | Could Use | Tradeoff |
|------------|-----------|----------|
| notify 8.2.0 | notify 6.1.1 | 6.x still compiles but is unmaintained; 8.x added crossbeam removal, MSRV 1.77 which this project already targets (rust-version = "1.86") |
| serde_json | serde-jsonlines | serde-jsonlines adds convenience for reading whole files but JSONL tail-follow needs manual BufRead anyway |
| Background thread + try_recv | tokio + async EventStream | Tokio adds heavy async dependency; the current synchronous event loop is simpler and sufficient |

**Installation:**
```bash
cargo add notify@8.2.0 serde_json@1.0
```

## Architecture Patterns

### Recommended Project Structure
```
src/
├── app.rs           # Add: watcher field, fs_rx channel receiver, scan/tick logic
├── jsonl.rs         # New: JSONL scanning, incremental reading, tool-to-activity mapping
├── watcher.rs       # New: spawn_watcher() — starts notify watcher in background thread
├── events.rs        # Existing: key handling (unchanged)
├── render/          # Existing: unchanged
└── lib.rs           # Export new modules
```

### Pattern 1: notify with std::sync::mpsc Sender as EventHandler

**What:** Pass an mpsc::Sender directly to `notify::recommended_watcher()` — the Sender implements EventHandler, no custom callback needed.

**When to use:** Always — this is the canonical synchronous pattern.

**Example:**
```rust
// Source: https://docs.rs/notify/8.0.0/notify/
use notify::{recommended_watcher, Event, RecursiveMode, Result as NotifyResult, Watcher};
use std::sync::mpsc;

let (tx, rx) = mpsc::channel::<NotifyResult<Event>>();
let mut watcher = recommended_watcher(tx)?;
watcher.watch(Path::new(&watch_dir), RecursiveMode::Recursive)?;
// rx.try_recv() in App::tick() — non-blocking drain
```

### Pattern 2: Bridge to Synchronous Event Loop via try_recv

**What:** Watcher runs in a background OS thread (created internally by notify). Main thread drains the mpsc channel via try_recv() during each SIM_TICK.

**When to use:** When using a synchronous crossterm event loop (no tokio). This is the correct approach for this project.

**Example:**
```rust
// In App::tick() — runs every 100ms
if let AppState::Office = &self.state {
    // Drain all pending filesystem events
    if let Some(rx) = &self.fs_rx {
        while let Ok(Ok(event)) = rx.try_recv() {
            self.handle_fs_event(event);
        }
    }
    // existing blink/bubble logic follows...
}
```

### Pattern 3: Incremental JSONL Tail-Follow

**What:** Track last byte offset per JSONL file. On change event, open file, seek to stored offset, read new lines only. Update stored offset after reading.

**When to use:** Always — avoids O(n) re-parse of entire session history on every file write.

**Example:**
```rust
// Source: std::io::{BufRead, BufReader, Seek, SeekFrom}
use std::io::{BufRead, BufReader, Seek, SeekFrom};
use std::collections::HashMap;

let mut file_offsets: HashMap<PathBuf, u64> = HashMap::new();

fn read_new_lines(path: &Path, offsets: &mut HashMap<PathBuf, u64>)
    -> std::io::Result<Vec<String>>
{
    let mut file = File::open(path)?;
    let offset = *offsets.get(path).unwrap_or(&0);
    file.seek(SeekFrom::Start(offset))?;
    let mut reader = BufReader::new(&file);
    let mut lines = Vec::new();
    let mut line = String::new();
    while reader.read_line(&mut line)? > 0 {
        lines.push(line.trim_end().to_string());
        line.clear();
    }
    let new_offset = file.seek(SeekFrom::Current(0))?;
    offsets.insert(path.to_path_buf(), new_offset);
    Ok(lines)
}
```

### Pattern 4: JSONL Tool-to-Activity Mapping

**What:** Parse `serde_json::Value` from each new line. Check `type` field, then `message.content[].type == "tool_use"` for assistant entries. Map tool name to ToolActivity.

**Example:**
```rust
// Source: verified against live JSONL files on this machine
fn parse_tool_event(line: &str) -> Option<(ToolActivity, String)> {
    let v: serde_json::Value = serde_json::from_str(line).ok()?;
    match v["type"].as_str()? {
        "assistant" => {
            let content = v["message"]["content"].as_array()?;
            // Find first tool_use block
            for block in content {
                if block["type"].as_str() == Some("tool_use") {
                    let tool_name = block["name"].as_str().unwrap_or("");
                    let input = &block["input"];
                    let (activity, bubble) = map_tool(tool_name, input);
                    return Some((activity, bubble));
                }
            }
            // Assistant message with no tool_use = thinking/reading
            Some((ToolActivity::Reading, "thinking...".to_string()))
        }
        "user" => Some((ToolActivity::Waiting, "waiting...".to_string())),
        _ => None,
    }
}

fn map_tool(name: &str, input: &serde_json::Value) -> (ToolActivity, String) {
    match name {
        "Read" | "Grep" | "Glob" => {
            let path = input["file_path"].as_str()
                .or(input["path"].as_str())
                .unwrap_or("...");
            let short = last_two_segments(path);
            (ToolActivity::Reading, format!("reading {}", short))
        }
        "Edit" | "Write" | "MultiEdit" => {
            let path = input["file_path"].as_str().unwrap_or("...");
            (ToolActivity::Coding, format!("editing {}", last_segment(path)))
        }
        "Bash" => {
            let cmd = input["command"].as_str().unwrap_or("...");
            let short = cmd.split_whitespace().take(3).collect::<Vec<_>>().join(" ");
            (ToolActivity::Running, format!("$ {}", short))
        }
        "Task" => {
            let desc = input["description"].as_str().unwrap_or("spawning agent");
            (ToolActivity::Coding, format!("spawning: {}", &desc[..desc.len().min(12)]))
        }
        _ => (ToolActivity::Coding, "busy...".to_string()),
    }
}
```

### Pattern 5: Startup Scan (Release Builds Only)

**What:** Replace `Vec::new()` in `App::default()` release build path with a scan of `~/.claude/projects/`. Only include files modified within the last 5 minutes.

**Example:**
```rust
// In App::default(), #[cfg(not(debug_assertions))] branch
let agents = scan_claude_projects()
    .into_iter()
    .filter(|s| s.last_modified.elapsed().unwrap_or(Duration::MAX) < Duration::from_secs(300))
    .map(|s| AgentState::from_session(s))
    .take(8)
    .collect();
```

### Pattern 6: Subagent Discovery via Directory Walk

**What:** The subagent JSONL files live at:
`~/.claude/projects/{encoded-cwd}/{session-uuid}/subagents/agent-{id}.jsonl`

Parent JSONL lives at: `~/.claude/projects/{encoded-cwd}/{session-uuid}.jsonl`

To find all JSONL files, walk `~/.claude/projects/` to depth 3, collecting `*.jsonl` files. This captures both parent and subagent files.

**Example layout:**
```
~/.claude/projects/
  -Users-ashley-projectname/
    abc123.jsonl                        ← parent session
    abc123/
      subagents/
        agent-def456.jsonl             ← subagent session
        agent-def456.meta.json         ← (ignore: metadata only)
```

The `sessionId` field in every JSONL entry is the same UUID as the parent session. Subagent entries have extra fields: `agentId`, `slug`, and `isSidechain`.

### Anti-Patterns to Avoid

- **Re-read entire JSONL on every change:** JSONL files grow continuously; re-reading from the start is O(n) and causes lag for long sessions. Use byte-offset tracking.
- **Blocking on filesystem events in the render loop:** notify's callback fires in a background OS thread. Never block in the event handler — always use a channel.
- **Using notify inside tokio without disabling crossbeam feature:** notify 8.x removed crossbeam from internal use, but if crossbeam feature is enabled it can deadlock inside tokio. Not applicable here since no tokio is used.
- **Parsing with fully-typed serde structs:** The JSONL schema has many optional fields and evolves with Claude Code versions. Use `serde_json::Value` for robust parsing that survives new/unknown fields without crashing.
- **Watching individual files instead of directory:** Watch `~/.claude/projects/` recursively. New session files are created dynamically; only directory watching captures new file creation.

## Don't Hand-Roll

| Problem | Don't Build | Use Instead | Why |
|---------|-------------|-------------|-----|
| Filesystem change detection | inotify/kqueue/FSEvents bindings | notify 8.2.0 | Platform-specific, event deduplication, debouncing, recursive watching all handled |
| JSON parsing | Manual string scanning | serde_json | Handles Unicode, escapes, nested structures, error recovery |
| Cross-thread message passing | Mutex<Vec<Event>> | std::sync::mpsc | Lock-free ring buffer semantics, already in std, Sender implements EventHandler |

**Key insight:** The JSONL parsing itself is straightforward (one JSON object per line) but the file watching infrastructure has many platform-specific edge cases (file creation vs modify events, FSEvents coalescing, Linux inotify watch limits) that notify handles transparently.

## Common Pitfalls

### Pitfall 1: File Modification Events vs Creation Events
**What goes wrong:** On some platforms/backends, appending to a JSONL file triggers `EventKind::Modify(ModifyKind::Data(_))`. On others it may trigger `EventKind::Access` or even `EventKind::Any`. Filtering too narrowly causes missed updates.
**Why it happens:** FSEvents on macOS coalesces events differently than inotify on Linux.
**How to avoid:** Match on `EventKind::Any | EventKind::Modify(_) | EventKind::Create(_)` — accept all event kinds and filter by file extension (`.jsonl`) and mtime instead.
**Warning signs:** Agent state freezes despite Claude Code being active.

### Pitfall 2: JSONL Offset Invalidation on File Rotation
**What goes wrong:** If Claude Code ever truncates or replaces a JSONL file (rather than appending), the stored byte offset points past the new end-of-file, causing empty reads or seeking past EOF.
**Why it happens:** File identity is tracked by path, not inode. If the file is replaced, the offset cache is stale.
**How to avoid:** On any `EventKind::Create` event for a tracked path, reset the stored offset to 0 (re-read from beginning). On `EventKind::Modify`, check that file length >= stored offset before seeking.
**Warning signs:** Agent stuck at last known state while JSONL has been rewritten.

### Pitfall 3: Watcher Drop Stops Events
**What goes wrong:** The `RecommendedWatcher` value is dropped at end of a function scope, which stops all watching.
**Why it happens:** notify stops the watcher thread when the Watcher is dropped. If the watcher is created in a function that returns, it gets dropped.
**How to avoid:** Store the watcher in `App` struct (not a local variable): `pub _watcher: Option<RecommendedWatcher>`. The underscore prefix suppresses "unused" warnings while keeping it alive.
**Warning signs:** Watcher works briefly then stops (first few events arrive, then silence).

### Pitfall 4: CWD Encoding → Project Name Extraction
**What goes wrong:** The `~/.claude/projects/` subdirectory names are the absolute path with `/` replaced by `-` (e.g., `/Users/ashley/my-project` → `-Users-ashley-my-project`). Reversing this is ambiguous if path segments contain `-`.
**Why it happens:** Directory names can't contain `/`, so Claude Code encodes the path.
**How to avoid:** Do NOT try to reverse the encoding. Instead, extract the project name from the `cwd` field inside the JSONL file itself — it is the actual filesystem path. Use `Path::new(cwd).file_name()` to get the last segment.
**Warning signs:** Agent labels showing path separator artifacts.

### Pitfall 5: Subagent vs Parent Session Confusion
**What goes wrong:** Both parent and subagent JSONL files share the same `sessionId` field value. Treating `sessionId` as a unique agent identity creates collisions.
**Why it happens:** Subagents are attached to a parent session; their `sessionId` reflects the parent.
**How to avoid:** Use the JSONL file path as the primary key for agent identity, not `sessionId`. Subagent files are detectable by path pattern (`*/subagents/agent-*.jsonl`) and by presence of the `agentId` field.
**Warning signs:** Multiple agents appearing to share identity / fighting over desk position.

### Pitfall 6: Startup Flooding with Stale Sessions
**What goes wrong:** The projects directory accumulates hundreds of old JSONL files from past sessions. Without filtering, Office Minions starts showing agents from weeks ago.
**Why it happens:** Claude Code never deletes JSONL files.
**How to avoid:** Use `fs::metadata(path)?.modified()?` to check mtime at startup. Only include files modified within the last 5 minutes (300 seconds). For the live watcher, any new modification event from an older file can promote it back to active.
**Warning signs:** Office floods with agents on startup.

### Pitfall 7: notify 8.x MSRV and Features
**What goes wrong:** notify 8.0 raised MSRV to 1.77. The project already uses `edition = "2024"` and `rust-version = "1.86"`, so this is compatible. However, `notify-debouncer-mini 0.7.0` may have its own MSRV — verify before adding.
**Why it happens:** Sub-crate MSRV differs from main crate.
**How to avoid:** `cargo add notify@8.2.0` then `cargo check` verifies compatibility immediately.
**Warning signs:** `cargo check` error about minimum Rust version.

## Code Examples

Verified patterns from official sources and live JSONL inspection:

### Verified JSONL Schema (observed on this machine)

```
Top-level fields (all entries):
  parentUuid, isSidechain, userType, cwd, sessionId, version, gitBranch, type, uuid, timestamp

Assistant entries also have:
  message.role = "assistant"
  message.content = array of blocks, e.g.:
    { "type": "tool_use", "id": "toolu_...", "name": "Bash", "input": {"command": "...", "description": "..."} }
    { "type": "tool_use", "name": "Read",   "input": {"file_path": "/path/to/file"} }
    { "type": "tool_use", "name": "Edit",   "input": {"file_path": "...", "old_string": "...", "new_string": "..."} }
    { "type": "tool_use", "name": "Write",  "input": {"file_path": "...", "content": "..."} }
    { "type": "tool_use", "name": "Glob",   "input": {"pattern": "...", "path": "..."} }
    { "type": "tool_use", "name": "Grep",   "input": {"pattern": "...", "path": "...", "output_mode": "..."} }
    { "type": "tool_use", "name": "Task",   "input": {"description": "...", "prompt": "...", "subagent_type": "..."} }

Subagent entries additionally have:
  agentId: "a7b6e0f"   (short hex, distinct from sessionId)
  slug: "polymorphic-strolling-popcorn"

User entries have:
  message.role = "user"
  message.content = string OR array with tool_result blocks

Progress entries (type = "progress") exist — safe to skip.
file-history-snapshot entries exist — safe to skip.
```

### Notify Watcher Setup (no tokio required)

```rust
// Source: https://docs.rs/notify/8.0.0/notify/
use notify::{recommended_watcher, Event, RecursiveMode, Result as NotifyResult, Watcher};
use std::sync::mpsc::{self, Receiver};

/// Start filesystem watcher for ~/.claude/projects/
/// Returns (watcher_guard, event_receiver).
/// MUST keep watcher_guard alive in App struct — dropping it stops the watcher.
pub fn spawn_watcher(
    watch_path: &Path,
) -> NotifyResult<(impl Watcher, Receiver<NotifyResult<Event>>)> {
    let (tx, rx) = mpsc::channel::<NotifyResult<Event>>();
    let mut watcher = recommended_watcher(tx)?;
    watcher.watch(watch_path, RecursiveMode::Recursive)?;
    Ok((watcher, rx))
}
```

### PollWatcher Fallback

```rust
// Source: https://docs.rs/notify/6.1.1/notify/struct.Config.html
use notify::{Config, PollWatcher, RecursiveMode, Watcher};

let config = Config::default()
    .with_poll_interval(Duration::from_secs(2));
let mut watcher = PollWatcher::new(tx, config)?;
watcher.watch(path, RecursiveMode::Recursive)?;
```

### serde_json Line Parsing

```rust
// Source: https://docs.rs/serde_json/latest/serde_json/
use serde_json::Value;

fn parse_jsonl_line(line: &str) -> Option<Value> {
    if line.trim().is_empty() {
        return None;
    }
    serde_json::from_str(line).ok()
}
```

### Extracting cwd Last Segment for Agent Label

```rust
// Derives project name from cwd field in JSONL
fn project_name_from_cwd(cwd: &str) -> String {
    Path::new(cwd)
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("unknown")
        .to_string()
}
```

### Mtime-Based Startup Filter

```rust
// Filter JSONL files to recent sessions only
use std::time::{Duration, SystemTime};

fn is_recent(path: &Path, max_age: Duration) -> bool {
    std::fs::metadata(path)
        .and_then(|m| m.modified())
        .map(|mtime| SystemTime::now()
            .duration_since(mtime)
            .unwrap_or(Duration::MAX) < max_age)
        .unwrap_or(false)
}
```

## State of the Art

| Old Approach | Current Approach | When Changed | Impact |
|--------------|------------------|--------------|--------|
| notify with crossbeam internal channels | notify 7+ uses std channels internally; crossbeam-channel is optional feature | notify 7.0 (2024) | No longer deadlocks inside tokio; simpler dependency |
| notify 6.x event types in main crate | event types in separate `notify-types` crate | notify 7.0 | Import paths unchanged from user perspective |
| `instant` crate for timing | `web-time` feature (optional) | notify 8.0 | Transparent for non-WASM targets |
| Re-reading entire JSONL on every check | Byte-offset seek (SeekFrom::Start) | Established pattern | O(1) vs O(n) for large session files |

**Deprecated/outdated:**
- notify 6.1.x: No longer receiving updates; 7.x and 8.x are the maintained line. Compatible but would require downgrading from 8.x if added later.
- `notify::poll_interval()`: Deprecated in favor of `poll_interval_v2()` which returns `Option<Duration>`.

## Open Questions

1. **notify PollWatcher fallback trigger condition**
   - What we know: notify's `recommended_watcher()` will error on some minimal Linux environments or network filesystems
   - What's unclear: Whether PollWatcher should be tried immediately on error, or only after a certain type of error
   - Recommendation: In the watcher spawn function, match on the error type; if it contains "inotify" or "watch" in the message, retry with PollWatcher at 2-second interval

2. **Agent identity for suffix numbering**
   - What we know: Multiple sessions in the same project (same `cwd` last segment) need deduplication ("vibe-ag", "vibe-a#2")
   - What's unclear: Whether `sessionId` is stable across Claude Code restarts for the same project
   - Recommendation: Treat `jsonl_path` as the canonical identity; maintain a `HashMap<String, usize>` keyed by project name to count active sessions and assign suffixes at startup and on new file creation

3. **"progress" and "file-history-snapshot" entry types**
   - What we know: These exist in real JSONL files; they carry no tool activity information
   - What's unclear: Whether there are other undocumented entry types
   - Recommendation: Skip any entry whose `type` is not "assistant" or "user"; the fallback to `ToolActivity::Coding` with "busy..." handles unknown assistant entries safely

## Validation Architecture

### Test Framework
| Property | Value |
|----------|-------|
| Framework | Rust built-in `cargo test` (no external framework) |
| Config file | none — cargo discovers tests in `tests/` and `#[test]` blocks |
| Quick run command | `cargo test 2>&1 \| tail -5` |
| Full suite command | `cargo test` |

### Phase Requirements → Test Map

| Req ID | Behavior | Test Type | Automated Command | File Exists? |
|--------|----------|-----------|-------------------|-------------|
| AGENT-01 | scan_claude_projects() finds JSONL files, extracts cwd/sessionId | unit | `cargo test test_scan_discovers_jsonl` | Wave 0 |
| AGENT-01 | project_name_from_cwd() extracts last path segment correctly | unit | `cargo test test_project_name_from_cwd` | Wave 0 |
| AGENT-01 | is_recent() filters by mtime correctly | unit | `cargo test test_mtime_filter` | Wave 0 |
| AGENT-01 | parse_tool_event() maps tool names to ToolActivity correctly | unit | `cargo test test_tool_to_activity_mapping` | Wave 0 |
| AGENT-01 | subagent detection via path pattern `*/subagents/agent-*.jsonl` | unit | `cargo test test_subagent_path_detection` | Wave 0 |
| AGENT-05 | App::tick() drains fs_rx channel and updates agent state | unit | `cargo test test_tick_drains_fs_channel` | Wave 0 |
| AGENT-05 | Inactivity timeout dims agent to Idle after ~60s | unit | `cargo test test_inactivity_idle_timeout` | Wave 0 |
| AGENT-05 | Removal timeout removes agent after ~5min | unit | `cargo test test_removal_timeout` | Wave 0 |
| AGENT-05 | Desk overflow evicts longest-idle agent | unit | `cargo test test_desk_overflow_eviction` | Wave 0 |
| TUI-03 | App::default() in release populates agents from JSONL (not empty Vec) | integration | `cargo test --release test_release_auto_discovers` | Wave 0 |

### Sampling Rate
- **Per task commit:** `cargo test 2>&1 | tail -5`
- **Per wave merge:** `cargo test`
- **Phase gate:** Full suite green before `/gsd:verify-work`

### Wave 0 Gaps
- [ ] `tests/jsonl_tests.rs` — covers AGENT-01 (parse, scan, mtime filter, tool mapping, subagent detection)
- [ ] `tests/agent_lifecycle_tests.rs` — covers AGENT-05 (inactivity timeout, removal, overflow eviction)
- [ ] No framework install needed — `cargo test` already works (36 tests pass)

## Sources

### Primary (HIGH confidence)
- Live JSONL files at `~/.claude/projects/` — direct schema inspection on this machine; field names `type`, `cwd`, `sessionId`, `agentId`, `slug`, `message.content[].type`, `message.content[].name`, `message.content[].input` confirmed
- https://docs.rs/notify/8.0.0/notify/ — API for recommended_watcher, EventHandler, RecursiveMode, EventKind
- https://docs.rs/notify/8.0.0/notify/event/enum.EventKind.html — EventKind variants confirmed
- https://docs.rs/notify/8.0.0/notify/event/enum.ModifyKind.html — ModifyKind::Data variant for file writes
- https://docs.rs/serde_json/latest/serde_json/ — from_str, Value API

### Secondary (MEDIUM confidence)
- https://docs.rs/notify/6.1.1/notify/ — Config struct methods, PollWatcher API (also applicable to 8.x)
- https://ratatui.rs/recipes/apps/terminal-and-event-handler/ — EventHandler + mpsc channel pattern for ratatui
- https://github.com/notify-rs/notify/releases — notify 7.0 and 8.0 changelog entries

### Tertiary (LOW confidence)
- WebSearch results on ratatui + background thread + mpsc pattern (community articles, consistent with official docs)

## Metadata

**Confidence breakdown:**
- JSONL schema: HIGH — directly verified from live Claude Code session files on this machine
- Standard stack (notify 8.2.0 + serde_json): HIGH — confirmed from docs.rs
- Architecture (try_recv bridge, offset tracking): HIGH — standard Rust patterns, verified conceptually
- Pitfalls: MEDIUM-HIGH — most derived from direct inspection; pitfall 7 (MSRV) is LOW until cargo check run
- Test strategy: HIGH — cargo test framework already established, 36 tests passing

**Research date:** 2026-03-13
**Valid until:** 2026-06-13 (stable — notify 8.x is stable; JSONL schema unlikely to change without major Claude Code version)
