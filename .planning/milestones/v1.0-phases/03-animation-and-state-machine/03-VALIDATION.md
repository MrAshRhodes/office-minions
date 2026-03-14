---
phase: 3
slug: animation-and-state-machine
status: draft
nyquist_compliant: false
wave_0_complete: false
created: 2026-03-12
---

# Phase 3 — Validation Strategy

> Per-phase validation contract for feedback sampling during execution.

---

## Test Infrastructure

| Property | Value |
|----------|-------|
| **Framework** | Rust built-in test harness (cargo test) |
| **Config file** | None — standard `[lib]` + `[[bin]]` in Cargo.toml |
| **Quick run command** | `cargo test 2>&1` |
| **Full suite command** | `cargo test 2>&1` |
| **Estimated runtime** | ~5 seconds |

---

## Sampling Rate

- **After every task commit:** Run `cargo test 2>&1`
- **After every plan wave:** Run `cargo test 2>&1`
- **Before `/gsd:verify-work`:** Full suite must be green
- **Max feedback latency:** 5 seconds

---

## Per-Task Verification Map

| Task ID | Plan | Wave | Requirement | Test Type | Automated Command | File Exists | Status |
|---------|------|------|-------------|-----------|-------------------|-------------|--------|
| 03-01-01 | 01 | 0 | ANIM-01 | unit | `cargo test test_fsm` | ❌ W0 | ⬜ pending |
| 03-01-02 | 01 | 0 | ANIM-01 | unit | `cargo test test_mock_event_cycle` | ❌ W0 | ⬜ pending |
| 03-01-03 | 01 | 0 | ANIM-01 | unit | `cargo test test_activity_to_status` | ❌ W0 | ⬜ pending |
| 03-02-01 | 02 | 0 | ANIM-02 | unit | `cargo test test_pose_index_range` | ❌ W0 | ⬜ pending |
| 03-02-02 | 02 | 0 | ANIM-02 | unit | `cargo test test_pose_count` | ❌ W0 | ⬜ pending |
| 03-02-03 | 02 | 0 | ANIM-02 | unit | `cargo test test_poses_distinct` | ❌ W0 | ⬜ pending |
| 03-02-04 | 02 | 0 | ANIM-02 | unit | `cargo test test_blink_pose_differs` | ❌ W0 | ⬜ pending |
| 03-03-01 | 03 | 0 | ANIM-03 | unit | `cargo test test_bubble_renders_frame` | ❌ W0 | ⬜ pending |
| 03-03-02 | 03 | 0 | ANIM-03 | unit | `cargo test test_bubble_text_above_sprite` | ❌ W0 | ⬜ pending |
| 03-03-03 | 03 | 0 | ANIM-03 | unit | `cargo test test_bubble_truncation` | ❌ W0 | ⬜ pending |
| 03-03-04 | 03 | 0 | ANIM-03 | unit | `cargo test test_bubble_no_wall_corruption` | ❌ W0 | ⬜ pending |
| 03-04-01 | 04 | 0 | ANIM-04 | unit | `cargo test test_bubble_timer_countdown` | ❌ W0 | ⬜ pending |
| 03-04-02 | 04 | 0 | ANIM-04 | unit | `cargo test test_bubble_auto_clear` | ❌ W0 | ⬜ pending |
| 03-04-03 | 04 | 0 | ANIM-04 | unit | `cargo test test_bubble_reset_on_transition` | ❌ W0 | ⬜ pending |

*Status: ⬜ pending · ✅ green · ❌ red · ⚠️ flaky*

---

## Wave 0 Requirements

- [ ] `tests/app_tests.rs` — stubs for ANIM-01 FSM tests (test_fsm, test_mock_event_cycle, test_activity_to_status)
- [ ] `tests/render_tests.rs` — stubs for ANIM-02, ANIM-03, ANIM-04 render tests (pose, bubble, timer tests)
- [ ] No new test files or framework install needed — extend existing integration test files

*Wave 0: add test function stubs with `todo!()` or `assert!(true)` placeholder bodies so compilation confirms the API shape before implementation*

---

## Manual-Only Verifications

| Behavior | Requirement | Why Manual | Test Instructions |
|----------|-------------|------------|-------------------|
| Agents blink at staggered times | ANIM-02 | Visual timing perception | Run debug build, observe 6 agents over 10 seconds — no synchronized blink |
| Speech bubbles readable above sprites | ANIM-03 | Visual readability | Run debug build, verify bubble text is legible and positioned correctly |
| Mock event cycle demos full variety | ANIM-01 | Visual flow check | Run debug build ~30 seconds — all agents cycle through all states |

---

## Validation Sign-Off

- [ ] All tasks have `<automated>` verify or Wave 0 dependencies
- [ ] Sampling continuity: no 3 consecutive tasks without automated verify
- [ ] Wave 0 covers all MISSING references
- [ ] No watch-mode flags
- [ ] Feedback latency < 5s
- [ ] `nyquist_compliant: true` set in frontmatter

**Approval:** pending
