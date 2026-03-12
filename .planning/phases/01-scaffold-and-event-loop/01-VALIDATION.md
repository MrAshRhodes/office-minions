---
phase: 1
slug: scaffold-and-event-loop
status: draft
nyquist_compliant: false
wave_0_complete: false
created: 2026-03-12
---

# Phase 1 — Validation Strategy

> Per-phase validation contract for feedback sampling during execution.

---

## Test Infrastructure

| Property | Value |
|----------|-------|
| **Framework** | Rust built-in `#[test]` (cargo test) |
| **Config file** | none — cargo test works without config |
| **Quick run command** | `cargo test` |
| **Full suite command** | `cargo test -- --include-ignored` |
| **Estimated runtime** | ~5 seconds |

---

## Sampling Rate

- **After every task commit:** Run `cargo test`
- **After every plan wave:** Run `cargo test -- --include-ignored`
- **Before `/gsd:verify-work`:** Full suite must be green
- **Max feedback latency:** 10 seconds

---

## Per-Task Verification Map

| Task ID | Plan | Wave | Requirement | Test Type | Automated Command | File Exists | Status |
|---------|------|------|-------------|-----------|-------------------|-------------|--------|
| 01-01-01 | 01 | 0 | TUI-01 | unit | `cargo test test_quit_key` | ❌ W0 | ⬜ pending |
| 01-01-02 | 01 | 0 | TUI-01 | unit | `cargo test test_ctrl_c` | ❌ W0 | ⬜ pending |
| 01-01-03 | 01 | 0 | TUI-04 | manual | manual verify (ratatui::run handles) | ❌ W0 | ⬜ pending |
| 01-01-04 | 01 | 0 | OFFICE-02 | unit | `cargo test test_initial_render` | ❌ W0 | ⬜ pending |
| 01-01-05 | 01 | 0 | OFFICE-03 | unit | `cargo test test_resize_event` | ❌ W0 | ⬜ pending |
| 01-01-06 | 01 | 0 | OFFICE-04 | unit | `cargo test test_too_small_guard` | ❌ W0 | ⬜ pending |
| 01-01-07 | 01 | 0 | OFFICE-05 | unit | `cargo test test_sim_tick_decoupled` | ❌ W0 | ⬜ pending |

*Status: ⬜ pending · ✅ green · ❌ red · ⚠️ flaky*

---

## Wave 0 Requirements

- [ ] `tests/app_tests.rs` — unit tests for App event handling and state transitions (TUI-01, OFFICE-03, OFFICE-05)
- [ ] `tests/render_tests.rs` — unit tests for Buffer output of office and too-small renderers (OFFICE-02, OFFICE-04)
- [ ] Greenfield project — `cargo new office-minions --bin` creates initial structure

*All gaps are Wave 0 because this is a greenfield project. No existing test infrastructure.*

---

## Manual-Only Verifications

| Behavior | Requirement | Why Manual | Test Instructions |
|----------|-------------|------------|-------------------|
| Terminal restored after panic | TUI-04 | Requires actual terminal state inspection; `ratatui::run()` handles automatically | 1. Add `panic!("test")` in tick(), 2. Run binary, 3. Verify terminal is usable after crash |
| Visual office rendering quality | OFFICE-02 | Subjective visual quality check | 1. Run binary, 2. Verify walls and checkerboard floor are visible and aesthetically correct |
| Resize redraws correctly | OFFICE-03 | Requires physical terminal resize | 1. Run binary, 2. Resize terminal window, 3. Verify no corruption or crash |

---

## Validation Sign-Off

- [ ] All tasks have `<automated>` verify or Wave 0 dependencies
- [ ] Sampling continuity: no 3 consecutive tasks without automated verify
- [ ] Wave 0 covers all MISSING references
- [ ] No watch-mode flags
- [ ] Feedback latency < 10s
- [ ] `nyquist_compliant: true` set in frontmatter

**Approval:** pending
