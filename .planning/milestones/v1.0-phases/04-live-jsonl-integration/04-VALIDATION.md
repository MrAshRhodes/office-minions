---
phase: 4
slug: live-jsonl-integration
status: draft
nyquist_compliant: false
wave_0_complete: false
created: 2026-03-13
---

# Phase 4 — Validation Strategy

> Per-phase validation contract for feedback sampling during execution.

---

## Test Infrastructure

| Property | Value |
|----------|-------|
| **Framework** | Rust built-in `cargo test` (no external framework) |
| **Config file** | none — cargo discovers tests in `tests/` and `#[test]` blocks |
| **Quick run command** | `cargo test 2>&1 \| tail -5` |
| **Full suite command** | `cargo test` |
| **Estimated runtime** | ~5 seconds |

---

## Sampling Rate

- **After every task commit:** Run `cargo test 2>&1 | tail -5`
- **After every plan wave:** Run `cargo test`
- **Before `/gsd:verify-work`:** Full suite must be green
- **Max feedback latency:** 5 seconds

---

## Per-Task Verification Map

| Task ID | Plan | Wave | Requirement | Test Type | Automated Command | File Exists | Status |
|---------|------|------|-------------|-----------|-------------------|-------------|--------|
| 04-01-01 | 01 | 1 | AGENT-01 | unit | `cargo test test_scan_discovers_jsonl` | ❌ W0 | ⬜ pending |
| 04-01-02 | 01 | 1 | AGENT-01 | unit | `cargo test test_project_name_from_cwd` | ❌ W0 | ⬜ pending |
| 04-01-03 | 01 | 1 | AGENT-01 | unit | `cargo test test_mtime_filter` | ❌ W0 | ⬜ pending |
| 04-01-04 | 01 | 1 | AGENT-01 | unit | `cargo test test_tool_to_activity_mapping` | ❌ W0 | ⬜ pending |
| 04-01-05 | 01 | 1 | AGENT-01 | unit | `cargo test test_subagent_path_detection` | ❌ W0 | ⬜ pending |
| 04-02-01 | 02 | 1 | AGENT-05 | unit | `cargo test test_tick_drains_fs_channel` | ❌ W0 | ⬜ pending |
| 04-02-02 | 02 | 1 | AGENT-05 | unit | `cargo test test_inactivity_idle_timeout` | ❌ W0 | ⬜ pending |
| 04-02-03 | 02 | 1 | AGENT-05 | unit | `cargo test test_removal_timeout` | ❌ W0 | ⬜ pending |
| 04-02-04 | 02 | 1 | AGENT-05 | unit | `cargo test test_desk_overflow_eviction` | ❌ W0 | ⬜ pending |
| 04-03-01 | 03 | 2 | TUI-03 | integration | `cargo test --release test_release_auto_discovers` | ❌ W0 | ⬜ pending |

*Status: ⬜ pending · ✅ green · ❌ red · ⚠️ flaky*

---

## Wave 0 Requirements

- [ ] `tests/jsonl_tests.rs` — stubs for AGENT-01 (parse, scan, mtime filter, tool mapping, subagent detection)
- [ ] `tests/agent_lifecycle_tests.rs` — stubs for AGENT-05 (inactivity timeout, removal, overflow eviction)
- [ ] No framework install needed — `cargo test` already works (36 tests pass)

*Existing infrastructure covers framework requirements.*

---

## Manual-Only Verifications

| Behavior | Requirement | Why Manual | Test Instructions |
|----------|-------------|------------|-------------------|
| Agent sprite appears when Claude Code session is active | AGENT-01 | Requires live Claude Code session running | Start Claude Code in another terminal, launch Office Minions, verify sprite appears |
| Speech bubble updates within seconds of tool change | AGENT-05 | Timing-sensitive with real JSONL writes | While Claude Code runs a command, verify sprite pose and bubble update |
| Agent dims/disappears on session end | AGENT-05 | Requires terminating a real session | Exit Claude Code, wait ~60s for dim, ~5min for removal |

---

## Validation Sign-Off

- [ ] All tasks have `<automated>` verify or Wave 0 dependencies
- [ ] Sampling continuity: no 3 consecutive tasks without automated verify
- [ ] Wave 0 covers all MISSING references
- [ ] No watch-mode flags
- [ ] Feedback latency < 5s
- [ ] `nyquist_compliant: true` set in frontmatter

**Approval:** pending
