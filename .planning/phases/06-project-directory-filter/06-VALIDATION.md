---
phase: 6
slug: project-directory-filter
status: draft
nyquist_compliant: false
wave_0_complete: false
created: 2026-03-14
---

# Phase 6 — Validation Strategy

> Per-phase validation contract for feedback sampling during execution.

---

## Test Infrastructure

| Property | Value |
|----------|-------|
| **Framework** | Rust built-in test runner (cargo test) |
| **Config file** | Cargo.toml `[dev-dependencies]` |
| **Quick run command** | `cargo test --test app_tests 2>&1 \| tail -20` |
| **Full suite command** | `cargo test 2>&1 \| tail -30` |
| **Estimated runtime** | ~15 seconds |

---

## Sampling Rate

- **After every task commit:** Run `cargo test --test app_tests 2>&1 | tail -20`
- **After every plan wave:** Run `cargo test 2>&1 | tail -30`
- **Before `/gsd:verify-work`:** Full suite must be green
- **Max feedback latency:** 15 seconds

---

## Per-Task Verification Map

| Task ID | Plan | Wave | Requirement | Test Type | Automated Command | File Exists | Status |
|---------|------|------|-------------|-----------|-------------------|-------------|--------|
| 6-01-01 | 01 | 1 | FILTER-01 | unit | `cargo test --test app_tests test_filter_default_is_cwd -x` | ❌ W0 | ⬜ pending |
| 6-01-02 | 01 | 1 | FILTER-02 | unit | `cargo test --test app_tests test_cli_all_flag -x` | ❌ W0 | ⬜ pending |
| 6-01-03 | 01 | 1 | FILTER-03 | unit | `cargo test --test app_tests test_cli_project_dir_flag -x` | ❌ W0 | ⬜ pending |
| 6-01-04 | 01 | 1 | FILTER-03 | unit | `cargo test --test app_tests test_cli_all_and_project_dir_conflict -x` | ❌ W0 | ⬜ pending |
| 6-02-01 | 02 | 1 | FILTER-05 | unit | `cargo test --test jsonl_tests test_scan_filter_by_cwd -x` | ❌ W0 | ⬜ pending |
| 6-02-02 | 02 | 1 | FILTER-05 | unit | `cargo test --test jsonl_tests test_scan_filter_excludes_missing_cwd -x` | ❌ W0 | ⬜ pending |
| 6-02-03 | 02 | 1 | FILTER-05 | unit | `cargo test --test jsonl_tests test_scan_filter_no_false_positive_same_basename -x` | ❌ W0 | ⬜ pending |
| 6-03-01 | 03 | 2 | FILTER-04 | unit | `cargo test --test render_tests test_empty_state_overlay -x` | ❌ W0 | ⬜ pending |

*Status: ⬜ pending · ✅ green · ❌ red · ⚠️ flaky*

---

## Wave 0 Requirements

- [ ] `tests/app_tests.rs` — add FILTER-01/02/03 test stubs (file exists, add new functions)
- [ ] `tests/jsonl_tests.rs` — add FILTER-05 test stubs (file exists, add new functions)
- [ ] `tests/render_tests.rs` — add FILTER-04 empty state test stub (file exists, add new function)

*All test files exist; only new test functions need to be added within them.*

---

## Manual-Only Verifications

| Behavior | Requirement | Why Manual | Test Instructions |
|----------|-------------|------------|-------------------|
| Empty state overlay visual appearance | FILTER-04 | Rendering pixel-level appearance requires visual inspection | Run `office-minions --project-dir /nonexistent/but/valid` in a directory with no matching sessions; verify centered overlay text |
| Status bar live agent count updates | FILTER-01 | Requires real-time filesystem events from Claude sessions | Run `office-minions` in a project dir, start/stop Claude sessions, verify count updates |

---

## Validation Sign-Off

- [ ] All tasks have `<automated>` verify or Wave 0 dependencies
- [ ] Sampling continuity: no 3 consecutive tasks without automated verify
- [ ] Wave 0 covers all MISSING references
- [ ] No watch-mode flags
- [ ] Feedback latency < 15s
- [ ] `nyquist_compliant: true` set in frontmatter

**Approval:** pending
