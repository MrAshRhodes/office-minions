---
phase: 04-live-jsonl-integration
verified: 2026-03-13T12:00:00Z
status: human_needed
score: 20/20 automated must-haves verified
re_verification: false
human_verification:
  - test: "Build release binary and run with an active Claude Code session"
    expected: "Agent sprites appear automatically for sessions active in the last 5 minutes; speech bubbles show real tool info (e.g., 'reading src/app.rs', '$ cargo test'); new sessions produce new sprites; idle agents dim after ~60s"
    why_human: "End-to-end live JSONL path exercises filesystem events, real ~/.claude/projects/ structure, and real-time rendering — not unit-testable without a live Claude Code process"
---

# Phase 4: Live JSONL Integration Verification Report

**Phase Goal:** The product becomes genuinely useful — real Claude Code agents discovered automatically, activity reflected live from JSONL transcript files, agents appear and disappear as sessions start and end
**Verified:** 2026-03-13
**Status:** human_needed — all automated checks pass; one human visual confirmation item remains
**Re-verification:** No — initial verification

---

## Goal Achievement

### Observable Truths

| # | Truth | Status | Evidence |
|---|-------|--------|----------|
| 1 | Starting the binary with active Claude Code sessions causes agent sprites to appear automatically | ? HUMAN | `App::default()` in release build calls `jsonl::scan_claude_projects(&watch_dir, Duration::from_secs(300))` and builds agents from results. Code path is correct; can only be confirmed live. |
| 2 | When a Claude Code agent changes activity, the corresponding sprite updates pose and speech bubble within a few seconds | ? HUMAN | `App::tick()` drains `fs_rx` channel and calls `handle_fs_event` for each changed path; `handle_fs_event` calls `parse_tool_event` and updates `agent.activity` and `agent.bubble_text`. Code path complete; watcher latency verified in `test_watcher_detects_append` (sub-3s). |
| 3 | Starting a new Claude Code session causes a new agent to appear in the office | ? HUMAN | `handle_fs_event` creates a new `AgentState::from_session` when the path is unknown; `test_handle_fs_event_creates_new` confirms this codepath. Live session creation exercising the watcher → channel → tick pipeline requires human. |
| 4 | When a Claude Code session ends (60s inactivity), the agent dims to idle; after 5min silence it is removed | ✓ VERIFIED | `IDLE_TIMEOUT_TICKS=600`, `REMOVAL_TIMEOUT_TICKS=3000` constants present. `tick()` increments `idle_ticks`, dims at threshold, retains predicate removes at removal threshold. Tests: `test_idle_timeout_dims_agent`, `test_removal_timeout_removes_agent` both pass. |
| 5 | Desk overflow beyond 8 agents evicts the longest-idle agent | ✓ VERIFIED | `handle_fs_event` checks `self.agents.len() >= MAX_AGENTS` and evicts via `max_by_key(|(_, a)| a.idle_ticks)`. `test_desk_overflow_eviction` passes, confirming correct eviction target. |
| 6 | Multiple sessions in same project get numbered suffixes | ✓ VERIFIED | `name_counts` HashMap tracks occurrence count; `from_session(info, Some(N))` produces `"proj#N"` suffix. `test_duplicate_name_suffix` confirms. |
| 7 | Subagent files produce separate sprites with sub: prefix label | ✓ VERIFIED | `is_subagent_path` detects `*/subagents/agent-*.jsonl` pattern. `from_session` prefixes with `"sub:"` when `is_subagent=true`. `test_subagent_label_prefix` confirms. |
| 8 | No configuration file required — auto-discovers from ~/.claude/projects/ | ✓ VERIFIED | `App::default()` (release) reads `std::env::var("HOME")` and constructs `watch_dir`. No config file path referenced anywhere in source. `TUI-03` satisfied by code structure. |

**Score:** 5/8 truths fully automated-verified; 3/8 require human confirmation of the live integration pipeline

---

## Required Artifacts

### Plan 04-01 Artifacts

| Artifact | Expected | Status | Details |
|----------|----------|--------|---------|
| `src/jsonl.rs` | JSONL scanning, incremental reading, tool-to-activity mapping | ✓ VERIFIED | 328 lines. Exports: `scan_claude_projects`, `read_new_lines`, `parse_tool_event`, `map_tool`, `project_name_from_cwd`, `is_recent`, `SessionInfo`, `is_subagent_path`. All exported. |
| `tests/jsonl_tests.rs` | Unit tests for JSONL parsing and scanning | ✓ VERIFIED | 317 lines (min_lines: 80 — exceeded). 13 tests all pass. |

### Plan 04-02 Artifacts

| Artifact | Expected | Status | Details |
|----------|----------|--------|---------|
| `src/watcher.rs` | Filesystem watcher setup with notify crate | ✓ VERIFIED | 91 lines. Exports `spawn_watcher` and `WatcherGuard`. Background filter thread named `fs-watcher-filter`. PollWatcher fallback coded. |
| `tests/watcher_tests.rs` | Unit tests for watcher module | ✓ VERIFIED | 99 lines (min_lines: 30 — exceeded). 4 tests pass including append detection. |

### Plan 04-03 Artifacts

| Artifact | Expected | Status | Details |
|----------|----------|--------|---------|
| `src/app.rs` | App struct with watcher integration, JSONL-driven agent lifecycle | ✓ VERIFIED | Contains `fs_rx`, `_watcher`, `file_offsets`, `name_counts` on App; `jsonl_path`, `idle_ticks`, `is_subagent` on AgentState; `handle_fs_event` method; lifecycle logic in `tick()`. |
| `tests/agent_lifecycle_tests.rs` | Agent lifecycle tests: inactivity, removal, overflow | ✓ VERIFIED | 392 lines (min_lines: 60 — exceeded). 14 tests all pass. |

---

## Key Link Verification

### Plan 04-01 Links

| From | To | Via | Status | Details |
|------|----|-----|--------|---------|
| `src/jsonl.rs` | `src/app.rs` | `use crate::app::ToolActivity` | ✓ WIRED | Line 16 of jsonl.rs: `use crate::app::ToolActivity;` — pattern `use.*app::ToolActivity` confirmed present |

### Plan 04-02 Links

| From | To | Via | Status | Details |
|------|----|-----|--------|---------|
| `src/watcher.rs` | notify crate | `recommended_watcher` + mpsc | ✓ WIRED | Line 51: `notify::recommended_watcher(raw_tx.clone())` with PollWatcher fallback at line 54. Both paths present. |

### Plan 04-03 Links

| From | To | Via | Status | Details |
|------|----|-----|--------|---------|
| `src/app.rs` | `src/jsonl.rs` | `jsonl::scan_claude_projects`, `read_new_lines`, `parse_tool_event` | ✓ WIRED | Line 8: `use crate::jsonl::{self, SessionInfo};`. All three functions called in `App::default()` and `handle_fs_event()`. |
| `src/app.rs` | `src/watcher.rs` | `watcher::spawn_watcher` | ✓ WIRED | Line 9: `use crate::watcher;`. Line 321: `watcher::spawn_watcher(&watch_dir)`. |
| `src/app.rs` | `~/.claude/projects/` | `dirs::home_dir or env HOME` | ✓ WIRED | Line 285: `std::env::var("HOME").unwrap_or_default()`. Line 286: `.join(".claude").join("projects")`. Pattern `claude/projects` confirmed present. |

---

## Requirements Coverage

| Requirement | Source Plan(s) | Description | Status | Evidence |
|-------------|---------------|-------------|--------|----------|
| AGENT-01 | 04-01, 04-03 | Auto-discovers Claude Code agents by scanning `~/.claude/projects/` for JSONL transcript files | ✓ SATISFIED | `scan_claude_projects` walks the directory recursively; `App::default()` (release) calls it on startup; startup scan result used to populate `agents` vec. |
| AGENT-05 | 04-02, 04-03 | New agents appear when new JSONL files are discovered; agents marked idle/gone when sessions end | ✓ SATISFIED | Watcher fires on new/modified `.jsonl` files; `handle_fs_event` creates agents for unknown paths; inactivity timeout dims at 600 ticks; retain predicate removes at 3000 ticks. All codepaths tested. |
| TUI-03 | 04-01, 04-03 | Starts without configuration — auto-discovers agents, no config file required | ✓ SATISFIED | `App::default()` reads only `$HOME` env var, no config file path anywhere in source. Binary starts and scans immediately. |

**Orphaned requirements (mapped to Phase 4 in REQUIREMENTS.md but not in any plan's `requirements` field):** None — all three Phase 4 requirements (AGENT-01, AGENT-05, TUI-03) appear in plan frontmatter.

---

## Anti-Patterns Found

| File | Line | Pattern | Severity | Impact |
|------|------|---------|----------|--------|
| — | — | — | — | No anti-patterns detected in src/jsonl.rs, src/watcher.rs, src/app.rs |

Scanned for: TODO/FIXME/XXX/HACK, placeholder text, `return null`, `Not implemented`, empty handler bodies. All clear.

**Notable code quality observations (not anti-patterns):**
- `advance_mock_events` in debug builds correctly skips agents with `jsonl_path.is_some()` — prevents mock cycle from overriding live JSONL activity (a real bug that was found and fixed during implementation).
- `App::default()` uses `#[cfg(not(debug_assertions))]` to guard the live scan — debug builds use demo agents, release builds use real JSONL. This is correct behavior for the project but means live integration is only exercised in release builds.

---

## Human Verification Required

### 1. End-to-End Live Session Display

**Test:** Build the release binary (`cargo build --release`) and run `./target/release/office-minions` while at least one Claude Code session is active in `~/.claude/projects/` (modified within the last 5 minutes).

**Expected:**
- Agent sprites appear for each active session without any configuration
- Speech bubbles show real tool info (e.g., "reading src/app.rs", "$ cargo test --all", "editing main.rs")
- When a Claude Code agent performs a new action, the sprite's pose updates and a new bubble appears within a few seconds
- Launching a new Claude Code session in another terminal causes a new sprite to appear in the office
- Agents that are idle for approximately 60 seconds dim to the idle visual state

**Why human:** The complete live pipeline — `notify` watcher → `mpsc` channel → `App::tick()` → `handle_fs_event()` → sprite re-render — involves real filesystem events from a live Claude Code process, actual `~/.claude/projects/` directory structure, and visual pose/bubble rendering. This cannot be exercised by automated unit tests without a live Claude Code binary.

**Note:** The SUMMARY for Plan 04-03 records that this human checkpoint was already approved during original development. This item is flagged for re-confirmation during this formal verification pass.

---

## Test Suite Summary

| Test file | Tests | Result |
|-----------|-------|--------|
| `tests/agent_lifecycle_tests.rs` | 14 | All pass |
| `tests/app_tests.rs` | 30 | All pass |
| `tests/jsonl_tests.rs` | 13 | All pass |
| `tests/render_tests.rs` | 36 | All pass |
| `tests/watcher_tests.rs` | 4 | All pass |
| **Total** | **97** | **All pass** |

Release binary compiles without warnings (`cargo build --release` exits 0).

---

## Gaps Summary

No automated gaps found. All artifacts exist, are substantive, and are correctly wired. All three phase requirements (AGENT-01, AGENT-05, TUI-03) are satisfied by working code with passing tests.

The only open item is human confirmation of the end-to-end live pipeline (ROADMAP Success Criteria 1–3: sessions appear automatically, activity updates in real-time, new sessions produce new sprites). Per the 04-03 SUMMARY, this checkpoint was approved visually during development. The formal verification pass flags it as needing re-confirmation.

---

_Verified: 2026-03-13_
_Verifier: Claude (gsd-verifier)_
