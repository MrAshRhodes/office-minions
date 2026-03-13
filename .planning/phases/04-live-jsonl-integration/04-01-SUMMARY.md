---
phase: 04-live-jsonl-integration
plan: "01"
subsystem: data
tags: [rust, serde_json, jsonl, filesystem, parsing, tdd]

# Dependency graph
requires:
  - phase: 03-animation-and-state-machine
    provides: ToolActivity enum (Idle/Reading/Coding/Running/Waiting) used as mapping target

provides:
  - src/jsonl.rs with scan_claude_projects, read_new_lines, parse_tool_event, map_tool, project_name_from_cwd, is_subagent_path, is_recent, SessionInfo
  - Incremental tail-follow byte-offset JSONL reading
  - Tool-name-to-ToolActivity mapping with speech bubble text
  - Subagent path detection via directory pattern
  - mtime-based session freshness filtering

affects:
  - 04-02: watcher integration imports SessionInfo and ToolActivity from this module
  - 04-03: App integration uses all exported functions for live session monitoring

# Tech tracking
tech-stack:
  added:
    - serde_json 1.0 (flexible untyped JSON parsing via serde_json::Value)
  patterns:
    - Incremental tail-follow reads using HashMap<PathBuf, u64> byte offsets
    - serde_json::Value for JSONL lines (avoids brittle typed structs for evolving schema)
    - Path pattern matching for subagent detection (not field-based, avoiding sessionId collision)
    - project_name_from_cwd: use cwd JSONL field + Path::file_name(), NOT encoded directory name

key-files:
  created:
    - src/jsonl.rs
    - tests/jsonl_tests.rs
  modified:
    - src/lib.rs (added pub mod jsonl)

key-decisions:
  - "serde_json::Value for JSONL parsing — avoids struct maintenance as Claude Code schema evolves"
  - "File path as primary agent identity key, not sessionId — parent and subagent share sessionId (Pitfall 5)"
  - "project_name_from_cwd reads cwd field from JSONL, not encoded directory name (Pitfall 4)"
  - "Depth-4 recursive scan captures subagent paths at encoded-cwd/session-uuid/subagents/agent-*.jsonl"
  - "read_new_lines resets offset to 0 on file size < stored offset to handle JSONL rotation (Pitfall 2)"

patterns-established:
  - "JSONL tail-follow: HashMap<PathBuf, u64> offset map, SeekFrom::Start on each read, update after reading"
  - "Tool-to-activity: match on tool name string, extract path/command from input Value, truncate for bubble"
  - "TDD with cargo test: RED (failing imports), GREEN (implementation), verify with --test <file>"

requirements-completed: [AGENT-01, TUI-03]

# Metrics
duration: 15min
completed: 2026-03-13
---

# Phase 04 Plan 01: JSONL Parsing Module Summary

**Pure data layer for Claude Code session JSONL: scan ~/.claude/projects/ recursively, read files incrementally by byte offset, map tool events to ToolActivity with speech bubble text**

## Performance

- **Duration:** ~15 min
- **Started:** 2026-03-13T07:28:00Z
- **Completed:** 2026-03-13T07:43:02Z
- **Tasks:** 1 (TDD: RED + GREEN)
- **Files modified:** 4

## Accomplishments

- Created `src/jsonl.rs` with all 8 exported symbols from plan must_haves: `scan_claude_projects`, `read_new_lines`, `parse_tool_event`, `map_tool`, `project_name_from_cwd`, `is_recent`, `SessionInfo`, `is_subagent_path`
- Implemented incremental tail-follow reading using `HashMap<PathBuf, u64>` byte offsets — O(1) for active sessions vs O(n) re-read
- Full tool-to-activity mapping: Read/Grep/Glob → Reading, Edit/Write/MultiEdit → Coding, Bash → Running, Task → Coding (spawning:), Agent → Coding (delegating...), unknown → Coding (busy...)
- 13 unit tests in `tests/jsonl_tests.rs` covering all behavior specs from the plan
- Full suite passes: 83 tests (30 app + 13 jsonl + 36 render + 4 watcher), zero regressions

## Task Commits

1. **Task 1: Create JSONL parsing module with tests** - `c3f878a` (feat)

## Files Created/Modified

- `src/jsonl.rs` — SessionInfo struct, scan_claude_projects, read_new_lines, parse_tool_event, map_tool, project_name_from_cwd, is_subagent_path, is_recent, last_segment, last_two_segments helpers
- `tests/jsonl_tests.rs` — 13 unit tests: parse_tool_event variants (read/edit/bash/unknown/no-tool/user/progress), map_tool all variants, project_name_from_cwd, is_subagent_path, read_new_lines incremental, is_recent, scan_claude_projects
- `src/lib.rs` — added `pub mod jsonl;`
- `Cargo.toml` — serde_json 1.0 was already present (added by prior Plan 04-02 work)

## Decisions Made

- Used `serde_json::Value` (untyped) instead of typed Deserialize structs — JSONL schema evolves with Claude Code versions; untyped access survives new unknown fields without crashing
- `file_path` takes priority over `path` in Read/Grep/Glob input matching (different tools use different field names per research schema)
- `scan_claude_projects` caps results at 8 to match office desk capacity — consistent with existing render constraint
- `last_two_segments` helper for Read/Grep/Glob bubbles (shows "parent/file.rs" context, more useful than just filename)
- depth-4 walk covers the full `encoded-cwd/session-uuid/subagents/agent-*.jsonl` nesting without going deeper

## Deviations from Plan

None - plan executed exactly as written. The `tests/jsonl_tests.rs` file and `src/watcher.rs` were found pre-created from Plan 04-02 (per deferred-items.md context). This plan's TDD RED phase started with compilation failure (jsonl module missing), GREEN phase achieved all 13 tests passing.

## Issues Encountered

None — watcher.rs and watcher_tests.rs were already present (created by Plan 04-02), so the full suite compiled immediately once jsonl.rs was written.

## Next Phase Readiness

- `src/jsonl.rs` exports exactly the interface specified in plan must_haves — Plan 04-03 can import and wire into App without changes
- `use office_minions::jsonl::*` import pattern confirmed working via test compilation
- `ToolActivity` import chain `use crate::app::ToolActivity` works correctly from within `src/jsonl.rs`

---
*Phase: 04-live-jsonl-integration*
*Completed: 2026-03-13*
